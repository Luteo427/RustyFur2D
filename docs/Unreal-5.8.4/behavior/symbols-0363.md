# Записи 362001–363000

[По модулям](README.md) · [Предыдущий том](symbols-0362.md) · [Следующий том](symbols-0364.md)

<a id="sym-362001"></a>

## CalcTangentBasis

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 520 · function

```
float3x3 CalcTangentBasis(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float3x3 с аргументами Intermediates.Current.TangentX, Intermediates.Current.TangentY, Intermediates.Current.TangentZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает float3x3(Intermediates.Current.TangentX, Intermediates.Current.TangentY, Intermediates.Current.TangentZ)
```

<a id="sym-362002"></a>

## GetTangentAndDistanceComponent

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 525 · function

```
float GetTangentAndDistanceComponent(int RawParticleID,int ElementIndex)
```

AST · строки 525–528

```
527 Возвращает NiagaraRibbonVFLooseParameters.TangentsAndDistances[RawParticleID * 4 + ElementIndex]
```

<a id="sym-362003"></a>

## GetRibbonPositionIntermediates

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 535 · function

```
FRibbonPositionIntermediates GetRibbonPositionIntermediates(FInterpVtxData InterpVtxData,int PositionDataOffset,int FacingDataOffset,int TwistDataOffset,int WidthDataOffset,float2 SliceVertexNormals,FLWCMatrix LocalToWorld,float3 InvScale)
```

AST с фрагментами · строки 535–643

```
545 Объявляет — FRibbonPositionIntermediates Intermediates = (FRibbonPositionIntermediates) 0;
547 Объявляет — BRANCH // Also acts as ISOLATE if (PositionDataOffset != -1)
550 Объявляет — const float3 Pos0 = GetVec3(PositionDataOffset, InterpVtxData.ParticleId0);
551 Объявляет — const float3 Pos1 = GetVec3(PositionDataOffset, InterpVtxData.ParticleId1);
552 Объявляет — const float4 TangentAndDist0 = float4( GetTangentAndDistanceComponent(InterpVtxData.RawParticleId0, 0), GetTangentAndDistanceComponent(InterpVtxData.RawParticleId0, 1), GetTangentAndDistanceComponent(InterpVtxData.RawParticleId0, 2), GetTangentAndDistanceComponent(InterpVtxData.RawParticleId0, 3));
557 Объявляет — const float4 TangentAndDist1 = float4( GetTangentAndDistanceComponent(InterpVtxData.RawParticleId1, 0), GetTangentAndDistanceComponent(InterpVtxData.RawParticleId1, 1), GetTangentAndDistanceComponent(InterpVtxData.RawParticleId1, 2), GetTangentAndDistanceComponent(InterpVtxData.RawParticleId1, 3));
563 Объявляет — const float3 LocalPosition = CubicInterp(Pos0, TangentAndDist0.xyz, Pos1, TangentAndDist1.xyz, InterpVtxData.Alpha, TangentAndDist1.w - TangentAndDist0.w);
564 Записывает в Intermediates.LocalPosition значение LocalPosition
565 Записывает в Intermediates.Position значение TransformPosition(LocalToWorld, LocalPosition)
566 Записывает в Intermediates.Direction значение SafeNormalize(TransformVector(LocalToWorld, InvScale, lerp(TangentAndDist0.xyz, TangentAndDist1.xyz, InterpVtxData.Alpha)), float3(0, 0, 0))
567 Записывает в Intermediates.DistanceOnSegment значение lerp(TangentAndDist0.w, TangentAndDist1.w, InterpVtxData.Alpha)
570 Объявляет — float3 Facing;
572 Объявляет — BRANCH if(FacingDataOffset != -1)
575 Объявляет — const float3 Facing0 = GetVec3(FacingDataOffset, InterpVtxData.ParticleId0);
576 Объявляет — const float3 Facing1 = GetVec3(FacingDataOffset, InterpVtxData.ParticleId1);
577 Записывает в Facing значение TransformVector(LocalToWorld, InvScale, lerp(Facing0, Facing1, InterpVtxData.Alpha))
579 Операция — else { Facing = LWCToFloat(LWCSubtract(ResolvedView.TileOffset.WorldCameraOrigin, Intermediates.Position))
```

<a id="sym-362004"></a>

## GetVertexFactoryIntermediates

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 645 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 645–859

```
647 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
648 Объявляет — FInterpVtxData InterpVtxData = (FInterpVtxData)0;
649 Объявляет — FSegmentData SegmentData = (FSegmentData)0;
650 Вызывает GetInterpVtxAndRibbonDataData(Input, InterpVtxData, SegmentData)
652 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
654 Объявляет — const float2 SliceVertexNormals = UnpackParticleVertexNormal(Input.InterpVtxId);
656 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveDataFromUniformBuffer();
657 Объявляет — FLWCMatrix LocalToWorld = DFFastToTileOffset(GetPrimitiveDataFromUniformBuffer().LocalToWorld);
658 Объявляет — float3 InvScale = PrimitiveData.InvNonUniformScale;
660 Записывает в Intermediates.Current значение GetRibbonPositionIntermediates( InterpVtxData, NiagaraRibbonVF.PositionDataOffset, NiagaraRibbonVF.FacingDataOffset, NiagaraRibbonVF.TwistDataOffset, NiagaraRibbonVF.WidthDataOffset, SliceVertexNormals, LocalToWorld, InvScale)
670 Объявляет — BRANCH if(NiagaraRibbonVF.VelocityDataOffset != -1)
673 Объявляет — const float3 Velocity0 = GetVec3(NiagaraRibbonVF.VelocityDataOffset, InterpVtxData.ParticleId0);
674 Объявляет — const float3 Velocity1 = GetVec3(NiagaraRibbonVF.VelocityDataOffset, InterpVtxData.ParticleId1);
675 Объявляет — const float3 Velocity = TransformVector(LocalToWorld, InvScale, lerp(Velocity0, Velocity1, InterpVtxData.Alpha));
677 Записывает в Intermediates.ParticleVelocity значение GetDirectionAndMagnitude(Velocity)
680 Объявляет — BRANCH if (NiagaraRibbonVFLooseParameters.NeedsPreciseMotionVectors)
683 Объявляет — FLWCMatrix PreviousLocalToWorld = DFFastToTileOffset(PrimitiveData.PreviousLocalToWorld);
686 Объявляет — float3x3 PreviousTransform = LWCToFloat3x3(PreviousLocalToWorld);
687 Объявляет — const float3 PreviousXAxis = float3(PreviousTransform[0][0], PreviousTransform[0][1], PreviousTransform[0][2]);
688 Объявляет — const float3 PreviousYAxis = float3(PreviousTransform[1][0], PreviousTransform[1][1], PreviousTransform[1][2]);
689 Объявляет — const float3 PreviousZAxis = float3(PreviousTransform[2][0], PreviousTransform[2][1], PreviousTransform[2][2]);
691 Объявляет — float3 PreviousInvScale = float3( rsqrt(max(0.0001f, dot(PreviousXAxis, PreviousXAxis))), rsqrt(max(0.0001f, dot(PreviousYAxis, PreviousYAxis))), rsqrt(max(0.0001f, dot(PreviousZAxis, PreviousZAxis))) );
697 Записывает в Intermediates.Previous значение GetRibbonPositionIntermediates( InterpVtxData, NiagaraRibbonVF.PrevPositionDataOffset, NiagaraRibbonVF.PrevFacingDataOffset, NiagaraRibbonVF.PrevTwistDataOffset, NiagaraRibbonVF.PrevWidthDataOffset, SliceVertexNormals, PreviousLocalToWorld, PreviousInvScale)
707 Операция — else { const float3 VelocityOffset = TransformVector(LocalToWorld, InvScale, -Intermediates.ParticleVelocity.xyz * (Intermediates.ParticleVelocity.w * NiagaraRibbonVF.DeltaSeconds)); Intermediates.Previous = Intermediates.Current; Intermediates.Previous.Position = LWCAdd(Intermediates.Current.Position, LWCPromote(VelocityOffset))
```

<a id="sym-362005"></a>

## ConstructWorldPositionLWC

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 861 · function

```
FLWCVector3 ConstructWorldPositionLWC(FVertexFactoryInput Input,FRibbonPositionIntermediates Intermediates)
```

AST · строки 861–866

```
863 Объявляет — const float2 SliceVertexPositions = UnpackParticleVertexPosition(Input.InterpVtxId);
864 Объявляет — const float3 Offset = ((Intermediates.GeoRight * SliceVertexPositions.xxx) + (Intermediates.GeoUp * SliceVertexPositions.yyy)) * Intermediates.RibbonWidth.xxx;
865 Возвращает LWCAdd(Intermediates.Position, LWCPromote(Offset))
```

<a id="sym-362006"></a>

## ConstructWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 868 · function

```
float3 ConstructWorldPosition(FVertexFactoryInput Input,FRibbonPositionIntermediates Intermediates,FLWCVector3 PreViewTranslation)
```

AST · строки 868–873

```
870 Объявляет — const FLWCVector3 WorldPosition = ConstructWorldPositionLWC(Input, Intermediates);
871 Объявляет — const FLWCVector3 TranslatedPosition = LWCAdd(WorldPosition, PreViewTranslation);
872 Возвращает LWCToFloat(TranslatedPosition)
```

<a id="sym-362007"></a>

## VertexFactoryGetWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 875 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 875–878

```
877 Возвращает float4(ConstructWorldPosition(Input, Intermediates.Current, ResolvedView.TileOffset.PreViewTranslation), 1)
```

<a id="sym-362008"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 880 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 880–883

```
882 Возвращает Intermediates.Current.LocalPosition
```

<a id="sym-362009"></a>

## VertexFactoryGetPreviousWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 885 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 885–888

```
887 Возвращает float4(ConstructWorldPosition(Input, Intermediates.Previous, ResolvedView.TileOffset.PrevPreViewTranslation), 1)
```

<a id="sym-362010"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 891 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 891–894

```
893 Возвращает Intermediates.Previous.LocalPosition
```

<a id="sym-362011"></a>

## VertexFactoryGetWorldNormal

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 896 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 896–899

```
898 Возвращает Intermediates.Current.TangentZ
```

<a id="sym-362012"></a>

## VertexFactoryGetRasterizedWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 902 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 902–905

```
904 Возвращает InWorldPosition
```

<a id="sym-362013"></a>

## VertexFactoryGetPositionForVertexLighting

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 907 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 907–910

```
909 Возвращает TranslatedWorldPosition
```

<a id="sym-362014"></a>

## VertexFactoryGetInterpolantsVSToPS

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 912 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 912–973

```
914 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
915 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
917 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
918   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
919   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
920   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
922   Объявляет — UNROLL for (int CoordinateIndex = 0;
923   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
923   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
925   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
929 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
930   Записывает в Interpolants.Color значение Intermediates.Color
933 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
934   Записывает в Interpolants.DynamicParameter значение Intermediates.DynamicParameter
936 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
937   Записывает в Interpolants.DynamicParameter1 значение Intermediates.DynamicParameter1
939 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
940   Записывает в Interpolants.DynamicParameter2 значение Intermediates.DynamicParameter2
942 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
943   Записывает в Interpolants.DynamicParameter3 значение Intermediates.DynamicParameter3
946 Ветка препроцессора — #if USE_PARTICLE_POSITION
947   Записывает в Interpolants.TranslatedWorldPositionAndSize значение Intermediates.TranslatedWorldPositionAndSize
950 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
951   Записывает в Interpolants.ParticleVelocity значение Intermediates.ParticleVelocity
954 Ветка препроцессора — #if USE_PARTICLE_TIME
955   Записывает в Interpolants.RelativeTime значение Intermediates.RelativeTime
958 Ветка препроцессора — #if USE_PARTICLE_SIZE
959   Записывает в Interpolants.ParticleSize значение Intermediates.ParticleSize
962 Ветка препроцессора — #if USE_PARTICLE_RANDOM
963   Записывает в Interpolants.ParticleRandom значение Intermediates.ParticleRandom
966 Объявляет — float3x3 TangentToWorld = CalcTangentBasis(Input, Intermediates);
967 Записывает в Interpolants.TangentToWorld0.xyz значение TangentToWorld[0]
968 Записывает в Interpolants.TangentToWorld0.w значение 0
970 Записывает в Interpolants.TangentToWorld2 значение float4(TangentToWorld[2], 1 /*sign(determinant(TangentToWorld))*/)
972 Возвращает Interpolants
```

<a id="sym-362015"></a>

## VertexFactoryGetTangentToLocal

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 981 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат CalcTangentBasis с аргументами Input, Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–984

```
983 Возвращает CalcTangentBasis(Input, Intermediates)
```

<a id="sym-362016"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 986 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 986–989

```
988 Возвращает 0
```

<a id="sym-362017"></a>

## VertexFactoryGetPrimitiveId

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 991 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 991–994

```
993 Возвращает 0
```

<a id="sym-362018"></a>

## LoadVertexFactoryInputForDynamicUpdate

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 998 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 998–1012

```
1000 Объявляет — FVertexFactoryInput Input;
1002 Записывает в Input.InterpVtxId значение TriangleIndex * 3 + VertexIndex
1003 Если ( NiagaraRibbonVFLooseParameters.UseIndexBufferForRayTracing != 0 )
1005   Записывает в Input.InterpVtxId значение NiagaraRibbonVFLooseParameters.IndexBuffer[Input.InterpVtxId]
1008 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4 && SUPPORT_SHADOW_DEPTH_POINT && USING_VERTEX_SHADER_LAYER
1009   Записывает в Input.InstanceId значение 0
1011 Возвращает Input
```

<a id="sym-362019"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1014 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 1014–1017

```
1016 Возвращает NiagaraRibbonVFLooseParameters.IndirectDrawOutput[NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset + INDEX_GEN_DRAW_INDIRECT_OFFSET + 0]
```

<a id="sym-362020"></a>

## LoadVertexFactoryInputForHGS

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1021 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 1021–1032

```
1023 Объявляет — FVertexFactoryInput Input;
1025 Объявляет — FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(TriangleIndex);
1026 Объявляет — uint VertexId = Tri.Indices[VertexIndex];
1027 Записывает в Input.InterpVtxId значение VertexId
1028 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4 && SUPPORT_SHADOW_DEPTH_POINT && USING_VERTEX_SHADER_LAYER
1029   Записывает в Input.InstanceId значение 0
1031 Возвращает Input
```

<a id="sym-362021"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1034 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 1034–1037

```
1036 Возвращает NiagaraRibbonVFLooseParameters.IndirectDrawOutput[NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset + INDEX_GEN_DRAW_INDIRECT_OFFSET + 0]
```

<a id="sym-362022"></a>

## VertexFactoryGetRayTracingInterpolants

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1049 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 1049–1056

```
1051 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
1053 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
1055 Возвращает Interpolants
```

<a id="sym-362023"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1058 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 1058–1065

```
1060 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1061   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
1062   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
1063     Возвращает float2(0,0)
```

<a id="sym-362024"></a>

## VertexFactoryInterpolate

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1067 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 1067–1120

```
1069 Объявляет — FVertexFactoryRayTracingInterpolants O;
1071 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1072   Объявляет — UNROLL for(int tc = 0;
1073   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS+1)/2
1073   Фрагмент с неоднозначным синтаксисом — ++tc)
1075   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
1079 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0)
1080 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
1082 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
1083   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
1086 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
1087   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter)
1089 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
1090   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter1)
1092 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
1093   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter2)
1095 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
1096   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter3)
1099 Ветка препроцессора — #if USE_PARTICLE_POSITION
1100   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TranslatedWorldPositionAndSize)
1103 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
1104   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleVelocity)
1107 Ветка препроцессора — #if USE_PARTICLE_TIME
1108   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.RelativeTime)
1111 Ветка препроцессора — #if USE_PARTICLE_SIZE
1112   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleSize)
1115 Ветка препроцессора — #if USE_PARTICLE_RANDOM
1116   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleRandom)
1119 Возвращает O
```

<a id="sym-362025"></a>

## VertexFactoryAssignInterpolants

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1122 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 1122–1125

```
1124 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-362026"></a>

## NiagaraVertexFactoryExport_InitVertexFactoryInput

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1130 · function

```
FVertexFactoryInput NiagaraVertexFactoryExport_InitVertexFactoryInput(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 1130–1141

```
1132 Объявляет — FVertexFactoryInput Input;
1134 Записывает в Input.InterpVtxId значение TriangleIndex * 3 + VertexIndex
1135 Записывает в Input.InterpVtxId значение NiagaraRibbonVFLooseParameters.IndexBuffer[Input.InterpVtxId]
1137 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4 && SUPPORT_SHADOW_DEPTH_POINT && USING_VERTEX_SHADER_LAYER
1138   Записывает в Input.InstanceId значение 0
1140 Возвращает Input
```

<a id="sym-362027"></a>

## NiagaraVertexFactoryExport_GetIndirectVertexCount

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1143 · function

```
uint NiagaraVertexFactoryExport_GetIndirectVertexCount()
```

AST · строки 1143–1146

```
1145 Возвращает NiagaraRibbonVFLooseParameters.IndirectDrawOutput[NiagaraRibbonVFLooseParameters.IndirectDrawOutputOffset + INDEX_GEN_DRAW_INDIRECT_OFFSET + 0]
```

<a id="sym-362028"></a>

## NiagaraVertexFactoryExport_GetPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1148 · function

```
FLWCVector3 NiagaraVertexFactoryExport_GetPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат ConstructWorldPositionLWC с аргументами Input, Intermediates.Current. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1148–1151

```
1150 Возвращает ConstructWorldPositionLWC(Input, Intermediates.Current)
```

<a id="sym-362029"></a>

## NiagaraVertexFactoryExport_GetColor

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1153 · function

```
float4 NiagaraVertexFactoryExport_GetColor(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1153–1156

```
1155 Возвращает Intermediates.Color
```

<a id="sym-362030"></a>

## NiagaraVertexFactoryExport_GetTangentBasis

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1158 · function

```
float3x3 NiagaraVertexFactoryExport_GetTangentBasis(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float3x3 с аргументами Intermediates.Current.TangentX, Intermediates.Current.TangentY, Intermediates.Current.TangentZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1158–1161

```
1160 Возвращает float3x3(Intermediates.Current.TangentX, Intermediates.Current.TangentY, Intermediates.Current.TangentZ)
```

<a id="sym-362031"></a>

## NiagaraVertexFactoryExport_GetTexCoord

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1163 · function

```
float2 NiagaraVertexFactoryExport_GetTexCoord(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,uint CoordIndex)
```

AST · строки 1163–1175

```
1165 Выбор ветви — switch (CoordIndex)
1167   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 0
1168     Ветка 0
1168       Возвращает Intermediates.TexCoord.xy
1170   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
1171     Ветка 1
1171       Возвращает Intermediates.TexCoord.zw
1173   Ветка default
1173     Возвращает float2(0,0)
```

<a id="sym-362032"></a>

## NiagaraVertexFactoryExport_GetDynamicParameter

Plugins/FX/Niagara/Shaders/Private/NiagaraRibbonVertexFactory.ush, строка 1177 · function

```
float4 NiagaraVertexFactoryExport_GetDynamicParameter(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,uint ParameterIndex)
```

AST · строки 1177–1208

```
1179 Объявляет — float4 Value = 1.0f;
1180 Если ( ParameterIndex == 0 )
1182   Записывает в Value значение Intermediates.DynamicParameter
1184 Иначе
1184   Если ( ParameterIndex == 1 )
1186     Записывает в Value значение Intermediates.DynamicParameter1
1188   Иначе
1188     Если ( ParameterIndex == 2 )
1190       Записывает в Value значение Intermediates.DynamicParameter2
1192     Иначе
1192       Если ( ParameterIndex == 3 )
1194         Записывает в Value значение Intermediates.DynamicParameter3
1196       Иначе
1198         Возвращает 1.0f
1201 Объявляет — uint MaskBit = ParameterIndex * 4u;
1202 Цикл — for ( int i=0; i < 4; ++i )
1204   Записывает в Value[i] значение ((NiagaraRibbonVF.MaterialParamValidMask & (1u << MaskBit)) != 0u) ? Value[i] : 1.0f
1205   Операция — ++MaskBit
1207 Возвращает Value
```

<a id="sym-362033"></a>

## ResolveNiagaraManagedReferenceID_StaticMesh

Plugins/FX/Niagara/Shaders/Private/NiagaraSharedDataGPU_StaticMesh.ush, строка 25 · function

```
int ResolveNiagaraManagedReferenceID_StaticMesh(NiagaraSharedDataID_StaticMesh StaticMeshID)
```

AST · строки 25–40

```
27 Объявляет — int Slot = StaticMeshID.Index;
28 Объявляет — int Tag = StaticMeshID.AcquireTag;
30 Объявляет — int DFIndex = -1;
31 Если (Slot >= 0 && Slot < NiagaraSharedData_StaticMesh_NumSlots)
33   Объявляет — FNiagaraSharedDataGPU_StaticMesh StaticMeshInfo = NiagaraSharedData_StaticMesh_Buffer[Slot];
34   Если (StaticMeshInfo.IDTag == Tag)
36     Записывает в DFIndex значение StaticMeshInfo.DistanceFieldIndex
39 Возвращает DFIndex
```

<a id="sym-362034"></a>

## ComputeClosestPointMeshDistanceField_LWCTiled

Plugins/FX/Niagara/Shaders/Private/NiagaraSharedDataGPU_StaticMesh.ush, строка 46 · function

```
void ComputeClosestPointMeshDistanceField_LWCTiled(int DFIndex,const float3 WorldPosition,const float GridSampledDistance,out float3 OutClosestPosition,out float3 OutClosestNormal,out float MaxEncodedDistance,out bool bNormalIsValid)
```

AST · строки 46–87

```
48 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(DFIndex);
50 Объявляет — const FLWCVector3 TiledLWCPos = MakeLWCVector3(GetEngineOwnerLWCTile(), WorldPosition);
51 Объявляет — const FDFVector3 LWCWorldPosition = DFFromTileOffset_Hack(TiledLWCPos);
53 Объявляет — const float3 VolumePosition = DFMultiplyAffineDemote(LWCWorldPosition, DFObjectData.WorldToVolume);
54 Объявляет — const float3 ClampedVolumePosition = clamp(VolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
56 Объявляет — uint NumMips = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips;
57 Объявляет — FDFAssetData DFAssetData = LoadDFAssetData(DFObjectData.AssetIndex, NumMips - 1);
59 Записывает в MaxEncodedDistance значение (DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y) * DFObjectData.VolumeScale
61 Объявляет — float3 VolumeGradient = CalculateMeshSDFGradient(ClampedVolumePosition, DFAssetData);
62 Объявляет — float VolumeGradientLength = length(VolumeGradient);
63 Объявляет — float3 VolumeNormal = VolumeGradientLength > 0.0f ? VolumeGradient / VolumeGradientLength : 0;
66 Объявляет — float4x4 WorldToVolume = DFHackToFloat(DFObjectData.WorldToVolume);
67 Объявляет — float3 WorldGradient = mul(VolumeNormal, transpose((float3x3) WorldToVolume));
68 Объявляет — float WorldGradientLength = length(WorldGradient);
71 Записывает в bNormalIsValid значение WorldGradientLength > 0.0f && (MaxEncodedDistance - abs(GridSampledDistance) > 1e-8)
74 Если (bNormalIsValid)
76   Записывает в OutClosestNormal значение WorldGradient / WorldGradientLength
78   Объявляет — const FDFVector3 WorldClampedPosition = DFMultiplyAffine(ClampedVolumePosition, DFObjectData.VolumeToWorld);
79   Объявляет — const float3 TiledWorldClampedPosition = DFSubtractDemote(WorldClampedPosition, LWCGetTileOffset(TiledLWCPos));
80   Записывает в OutClosestPosition значение TiledWorldClampedPosition - OutClosestNormal * GridSampledDistance
82 Иначе
84   Записывает в OutClosestPosition значение WorldPosition
85   Записывает в OutClosestNormal значение float3(0, 0, 1)
```

<a id="sym-362035"></a>

## GetFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 64 · function

```
float GetFloat(uint RegisterIdx,uint InstanceID)
```

AST с фрагментами · строки 64–76

```
66 Объявляет — BRANCH if (RegisterIdx & (1u << 31U))
69 Обновляет RegisterIdx операцией &= с ~(1u << 31U)
70 Возвращает NiagaraParticleDataHalf[RegisterIdx * HalfDataStride + InstanceID]
72 Операция — else { return NiagaraParticleDataFloat[RegisterIdx * FloatDataStride + InstanceID]; }
```

<a id="sym-362036"></a>

## GetInt

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 78 · function

```
int GetInt(uint RegisterIdx,uint InstanceID)
```

AST · строки 78–81

```
80 Возвращает NiagaraParticleDataInt[RegisterIdx * IntDataStride + InstanceID]
```

<a id="sym-362037"></a>

## GetVec2

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 83 · function

```
float2 GetVec2(uint RegisterIndex,uint InstanceID)
```

AST · строки 83–86

```
85 Возвращает float2(GetFloat(RegisterIndex, InstanceID), GetFloat(RegisterIndex + 1, InstanceID))
```

<a id="sym-362038"></a>

## GetVec3

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 88 · function

```
float3 GetVec3(uint RegisterIndex,uint InstanceID)
```

AST · строки 88–91

```
90 Возвращает float3(GetFloat(RegisterIndex, InstanceID), GetFloat(RegisterIndex + 1, InstanceID), GetFloat(RegisterIndex + 2, InstanceID))
```

<a id="sym-362039"></a>

## GetVec4

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 93 · function

```
float4 GetVec4(uint RegisterIndex,uint InstanceID)
```

AST · строки 93–96

```
95 Возвращает float4(GetFloat(RegisterIndex, InstanceID), GetFloat(RegisterIndex + 1, InstanceID), GetFloat(RegisterIndex + 2, InstanceID), GetFloat(RegisterIndex + 3, InstanceID))
```

<a id="sym-362040"></a>

## RotateVectorByQuat

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 98 · function

```
float3 RotateVectorByQuat(in float3 Vector,in float4 Quat)
```

AST · строки 98–102

```
100 Объявляет — float3 T = 2.0 * cross(Quat.xyz, Vector);
101 Возвращает Vector + Quat.w * T + cross(Quat.xyz, T)
```

<a id="sym-362041"></a>

## CullingPrologue

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 104 · function

```
void CullingPrologue(in uint GroupTID)
```

AST · строки 104–114

```
106 Ветка препроцессора — #if ENABLE_CULLING && !USE_WAVE_INTRINSICS
107   Если (GroupTID == 0)
109     Записывает в CullGroupCount значение 0
112   Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-362042"></a>

## CullingEpilogue

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 116 · function

```
void CullingEpilogue(in bool bCulled,in uint GroupTID)
```

AST · строки 116–137

```
118 Ветка препроцессора — #if ENABLE_CULLING
119   Объявляет — uint CountOffset = CulledGPUParticleCountOffset;
121   Ветка препроцессора — #if USE_WAVE_INTRINSICS
122     Объявляет — uint CullWaveCount = WaveActiveCountBits(!bCulled);
123     Если (WaveIsFirstLane())
125       Вызывает InterlockedAdd(OutCulledParticleCounts[CountOffset], CullWaveCount)
127     Ветка препроцессора — #else
128       Вызывает InterlockedAdd(CullGroupCount, bCulled ? 0 : 1)
129       Вызывает GroupMemoryBarrierWithGroupSync()
131       Если (GroupTID == 0)
133         Вызывает InterlockedAdd(OutCulledParticleCounts[CountOffset], CullGroupCount)
```

<a id="sym-362043"></a>

## CullParticle

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 139 · function

```
bool CullParticle(in uint ParticleIndex)
```

AST · строки 139–217

```
141 Ветка препроцессора — #if ENABLE_CULLING
142   Объявляет — float3 Pos = 0;
143   Если (CullPositionAttributeOffset != -1)
145     Записывает в Pos значение GetVec3(CullPositionAttributeOffset, ParticleIndex)
148   Объявляет — float4 Quat = { 0, 0, 0, 1 };
149   Если (CullOrientationAttributeOffset != -1)
151     Записывает в Quat значение GetVec4(CullOrientationAttributeOffset, ParticleIndex)
154   Объявляет — float3 Scale = 1;
155   Если (CullScaleAttributeOffset != -1)
157     Записывает в Scale значение GetVec3(CullScaleAttributeOffset, ParticleIndex)
161   Объявляет — float4 BSphere = LocalBoundingSphere;
162   Записывает в BSphere.xyz значение RotateVectorByQuat(BSphere.xyz * Scale, Quat) + Pos + CullingWorldSpaceOffset
163   Обновляет BSphere.w операцией *= с max(abs(Scale.x), max(abs(Scale.y), abs(Scale.z)))
166   Объявляет — float3 CamVec = BSphere.xyz - CameraPosition;
167   Объявляет — float CamDistSq = dot(CamVec, CamVec);
168   Если (CamDistSq < CullDistanceRangeSquared.x || CamDistSq > CullDistanceRangeSquared.y)
171     Возвращает true
175   Объявляет — const float ScreenRadius = saturate(LODScreenSize.z / max(1.0f, CamDistSq * LODScreenSize.w));
176   Если ( ScreenRadius < LODScreenSize.x || ScreenRadius >= LODScreenSize.y )
178     Возвращает true
182   Если (RendererVisTagAttributeOffset != -1)
184     Объявляет — int Category = GetInt(RendererVisTagAttributeOffset, ParticleIndex);
185     Если (Category != RendererVisibility)
188       Возвращает true
193   Если (MeshIndexAttributeOffset != -1)
195     Объявляет — int Index = GetInt(MeshIndexAttributeOffset, ParticleIndex);
196     Если (Index != MeshIndex)
199       Возвращает true
204   Объявляет — int NumCullPlanesToCheck = min(NumCullPlanes, NIAGARA_KEY_GEN_MAX_CULL_PLANES);
205   Объявляет — bool Found = false;
206   Объявляет — int i = 0;
207   Цикл с условием — while (!Found && (i < NumCullPlanesToCheck))
209     Объявляет — float4 Plane = CullPlanes[i];
210     Записывает в Found значение ((dot(Plane.xyz, BSphere.xyz) - Plane.w) > BSphere.w)
211     Записывает в i значение i + 1
213   Возвращает Found
214   Ветка препроцессора — #else
215     Возвращает false
```

<a id="sym-362044"></a>

## CullingPrologue

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 224 · prototype

```
CullingPrologue(GroupThreadIndex)
```

Вхождение вызова · строки 224–224

```
224 В теле другой функции вызывается CullingPrologue(GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-362045"></a>

## CullingEpilogue

Plugins/FX/Niagara/Shaders/Private/NiagaraSortKeyGen.usf, строка 293 · prototype

```
CullingEpilogue(bCulled,GroupThreadIndex)
```

Вхождение вызова · строки 293–293

```
293 В теле другой функции вызывается CullingEpilogue(bCulled, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-362046"></a>

## GetCutoutNumVertices

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 50 · function

```
uint GetCutoutNumVertices()
```

AST · строки 50–53

```
52 Возвращает NiagaraSpriteVFLooseParameters.CutoutParameters & ~0x1
```

<a id="sym-362047"></a>

## GetCutoutUseSubImage

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 55 · function

```
bool GetCutoutUseSubImage()
```

AST · строки 55–58

```
57 Возвращает (NiagaraSpriteVFLooseParameters.CutoutParameters & 0x1) != 0
```

<a id="sym-362048"></a>

## NoneZeroSign

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 60 · function

```
float2 NoneZeroSign(float2 v)
```

Возвращает результат float2 с аргументами v.x >= 0.0f ? 1.0f : -1.0f, v.y >= 0.0f ? 1.0f : -1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает float2(v.x >= 0.0f ? 1.0f : -1.0f, v.y >= 0.0f ? 1.0f : -1.0f)
```

<a id="sym-362049"></a>

## LoadVertexFactoryInputForHGS

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 67 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 67–105

```
71 Если (GetCutoutNumVertices() == 8)
73   Объявляет — FVertexFactoryInput Input;
76   Объявляет — uint IndexBuffer[18] = { 0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 5, 0, 5, 6, 0, 6, 7 };
77   Объявляет — uint VertexId = IndexBuffer[(TriangleIndex * 3 + VertexIndex) % 18];
78   Записывает в Input.TexCoord значение NiagaraSpriteVFLooseParameters.CutoutGeometry[VertexId]
79   Записывает в Input.VertexId значение VertexId
80   Записывает в Input.InstanceId значение TriangleIndex / 6
82   Возвращает Input
84 Иначе
87   Объявляет — FVertexFactoryInput Input;
89   Объявляет — uint IndexBuffer[6] = { 0, 2, 3, 0, 1, 2 };
90   Объявляет — uint VertexId = IndexBuffer[(TriangleIndex * 3 + VertexIndex) % 6];
91   Если (GetCutoutNumVertices() > 0)
93     Записывает в Input.TexCoord значение NiagaraSpriteVFLooseParameters.CutoutGeometry[VertexId]
95   Иначе
97     Объявляет — float2 TexCoords[4] = { float2(0.0f, 0.0f), float2(0.0f, 1.0f), float2(1.0f, 1.0f), float2(1.0f, 0.0f) };
98     Записывает в Input.TexCoord значение TexCoords[VertexId]
100   Записывает в Input.VertexId значение VertexId
101   Записывает в Input.InstanceId значение TriangleIndex / 2
103   Возвращает Input
```

<a id="sym-362050"></a>

## LoadVertexFactoryInputForDynamicUpdate

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 107 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

Возвращает результат LoadVertexFactoryInputForHGS с аргументами TriangleIndex, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает LoadVertexFactoryInputForHGS(TriangleIndex, VertexIndex)
```

<a id="sym-362051"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 111 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 111–116

```
113 Объявляет — const uint NumVertices = NiagaraSpriteVFLooseParameters.IndirectArgsBuffer[NiagaraSpriteVFLooseParameters.IndirectArgsOffset + 0];
114 Объявляет — const uint NumInstances = NiagaraSpriteVFLooseParameters.IndirectArgsBuffer[NiagaraSpriteVFLooseParameters.IndirectArgsOffset + 1];
115 Возвращает NumVertices * NumInstances
```

<a id="sym-362052"></a>

## GetPrimitiveData

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 269 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 269–272

```
271 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-362053"></a>

## GetUV

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 274 · function

```
float2 GetUV(FVertexFactoryIntermediates Intermediates,uint CoordIndex)
```

AST · строки 274–292

```
276 Выбор ветви — switch (CoordIndex)
278   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 4
279     Ветка 3
279       Возвращает Intermediates.TexCoord_Unflipped.zw
281   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 3
282     Ветка 2
282       Возвращает Intermediates.TexCoord_Unflipped.xy
284   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 2
285     Ветка 1
285       Возвращает Intermediates.TexCoord.zw
287   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 1
288     Ветка 0
288       Возвращает Intermediates.TexCoord.xy
290   Ветка default
290     Возвращает float2(0,0)
```

<a id="sym-362054"></a>

## UVIndexUseZW

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 295 · function

```
bool UVIndexUseZW(int UVIndex)
```

AST · строки 295–298

```
297 Возвращает (UVIndex % 2) != 0
```

<a id="sym-362055"></a>

## GetUV

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 300 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 300–304

```
302 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
303 Возвращает UVIndexUseZW(UVIndex) ? UVVector.zw : UVVector.xy
```

<a id="sym-362056"></a>

## SetUV

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 306 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 306–317

```
308 Вложенное определение — FLATTEN
313 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-362057"></a>

## GetMaterialPixelParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 321 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 321–422

```
324 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
326 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
327   Объявляет — UNROLL for (int CoordinateIndex = 0;
328   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
328   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
330   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
334 Записывает в Result.VertexColor значение 1
336 Объявляет — half4 TangentToWorld0 = Interpolants.TangentToWorld0AndInterp_Sizer;
337 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
338 Объявляет — float SubImageLerp = Interpolants.TangentToWorld0AndInterp_Sizer.w;
340 Ветка препроцессора — #if GENERATE_SPHERICAL_PARTICLE_NORMALS && USE_PARTICLE_POSITION
343   Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(SvPosition);
344   Объявляет — float3 SphereCenter = Interpolants.DisplacedParticleCenterForNormal;
345   Записывает в Result.TangentToWorld значение GetSphericalParticleNormal(TranslatedWorldPosition, SphereCenter, Interpolants.ParticleTranslatedWorldPositionAndSize.w)
347   Ветка препроцессора — #else
348     Записывает в Result.TangentToWorld значение AssembleTangentToWorld(TangentToWorld0.xyz, TangentToWorld2)
351 Записывает в Result.UnMirrored значение 1
352 Записывает в Result.Particle.MacroUV значение NiagaraSpriteVF.MacroUVParameters
354 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
355   Записывает в Result.Particle.Color значение Interpolants.Color
358 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK != 0)
359   Записывает в Result.Particle.DynamicParameterValidMask значение NiagaraSpriteVF.MaterialParamValidMask
361 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
362   Записывает в Result.Particle.DynamicParameter значение Interpolants.DynamicParameter
364 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
365   Записывает в Result.Particle.DynamicParameter1 значение Interpolants.DynamicParameter1
367 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
368   Записывает в Result.Particle.DynamicParameter2 значение Interpolants.DynamicParameter2
370 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
371   Записывает в Result.Particle.DynamicParameter3 значение Interpolants.DynamicParameter3
374 Ветка препроцессора — #if USE_PARTICLE_POSITION
375   Записывает в Result.Particle.TranslatedWorldPositionAndSize значение Interpolants.ParticleTranslatedWorldPositionAndSize
376   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
379 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
380   Записывает в Result.Particle.Velocity значение Interpolants.ParticleVelocity
383 Ветка препроцессора — #if USE_PARTICLE_TIME
384   Записывает в Result.Particle.RelativeTime значение Interpolants.RelativeTime
387 Записывает в Result.Particle.MotionBlurFade значение 1.0f
390 Ветка препроцессора — #if USE_PARTICLE_LIGHTING_OFFSET
391   Записывает в Result.LightingPositionOffset значение Interpolants.LightingPositionOffset
394 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
395   Записывает в Result.Particle.SubUVCoords[0] значение Interpolants.ParticleSubUVs.xy
396   Записывает в Result.Particle.SubUVCoords[1] значение Interpolants.ParticleSubUVs.zw
397   Записывает в Result.Particle.SubUVLerp значение SubImageLerp
400 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
401   Записывает в Result.LightmapUVs значение Interpolants.LightMapUVs
404 Ветка препроцессора — #if USE_PARTICLE_SIZE
405   Записывает в Result.Particle.Size значение Interpolants.ParticleSize
408 Ветка препроцессора — #if USE_PARTICLE_SPRITE_ROTATION
409   Записывает в Result.Particle.SpriteRotation значение Interpolants.ParticleSpriteRotation
410   Ветка препроцессора — #else
411     Записывает в Result.Particle.SpriteRotation значение 0.0f
414 Ветка препроцессора — #if USE_PARTICLE_RANDOM
415   Записывает в Result.Particle.Random значение Interpolants.ParticleRandom
416   Ветка препроцессора — #else
417     Записывает в Result.Particle.Random значение 0.0f
420 Записывает в Result.TwoSidedSign значение 1
421 Возвращает Result
```

<a id="sym-362058"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 424 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0363.md#sym-362109)

<a id="sym-362059"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 425 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0363.md#sym-362099)

<a id="sym-362060"></a>

## GetMaterialVertexParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 428 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 428–532

```
435 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
436 Записывает в Result.SceneData значение Intermediates.SceneData
438 Записывает в Result.WorldPosition значение WorldPosition
439 Если (bIsPreviousFrame)
441   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
443 Иначе
445   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
447 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
449 Записывает в Result.VertexColor значение Intermediates.Color
450 Записывает в Result.TangentToWorld значение mul(TangentToLocal, GetLocalToWorld3x3())
451 Записывает в Result.Particle.MacroUV значение NiagaraSpriteVF.MacroUVParameters
452 Записывает в Result.Particle.Color значение Intermediates.Color
453 Записывает в Result.Particle.MotionBlurFade значение 1.0f
454 Записывает в Result.PreSkinnedPosition значение LWCToFloat(Intermediates.Position)
455 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2].xyz
459 Записывает в Result.PrevFrameLocalToWorld значение DFPromote(float4x4(float4(1.0f, 0.0f, 0.0f, 0.0f), float4(0.0f, 1.0f, 0.0f, 0.0f), float4(0.0f, 0.0f, 1.0f, 0.0f), float4(0.0f, 0.0f, 0.0f, 1.0f)))
461 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK != 0)
462   Записывает в Result.Particle.DynamicParameterValidMask значение NiagaraSpriteVF.MaterialParamValidMask
464 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
465   Записывает в Result.Particle.DynamicParameter значение Intermediates.DynamicParameter
467 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
468   Записывает в Result.Particle.DynamicParameter1 значение Intermediates.DynamicParameter1
470 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
471   Записывает в Result.Particle.DynamicParameter2 значение Intermediates.DynamicParameter2
473 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
474   Записывает в Result.Particle.DynamicParameter3 значение Intermediates.DynamicParameter3
477 Ветка препроцессора — #if USE_PARTICLE_POSITION
478   Записывает в Result.Particle.TranslatedWorldPositionAndSize значение Intermediates.TranslatedWorldPositionAndSize
479   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
482 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
483   Записывает в Result.Particle.Velocity значение Intermediates.ParticleVelocity
486 Ветка препроцессора — #if USE_PARTICLE_TIME
487   Записывает в Result.Particle.RelativeTime значение Intermediates.RelativeTime
490 Ветка препроцессора — #if USE_PARTICLE_SPRITE_ROTATION
491   Записывает в Result.Particle.SpriteRotation значение Intermediates.ParticleSpriteRotation
492   Ветка препроцессора — #else
493     Записывает в Result.Particle.SpriteRotation значение 0.0f
496 Ветка препроцессора — #if USE_PARTICLE_RANDOM
497   Записывает в Result.Particle.Random значение Intermediates.ParticleRandom
498   Ветка препроцессора — #else
499     Записывает в Result.Particle.Random значение 0.0f
502 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 1
503   Записывает в Result.TexCoords[0] значение GetUV(Intermediates, 0)
505 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 2
506   Записывает в Result.TexCoords[1] значение GetUV(Intermediates, 1)
508 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 3
509   Записывает в Result.TexCoords[2] значение GetUV(Intermediates, 2)
511 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 4
512   Записывает в Result.TexCoords[3] значение GetUV(Intermediates, 3)
515 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
516   Записывает в Result.Particle.SubUVCoords[0] значение Intermediates.TexCoord.xy
517   Записывает в Result.Particle.SubUVCoords[1] значение Intermediates.TexCoord.zw
520 Ветка препроцессора — #if USE_PARTICLE_SIZE
521   Записывает в Result.Particle.Size значение Intermediates.ParticleSize
524 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
526 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
528   Вызывает EvaluateVertexMaterialAttributes(Result)
531 Возвращает Result
```

<a id="sym-362061"></a>

## SafeNormalize

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 534 · function

```
float3 SafeNormalize(float3 V)
```

AST · строки 534–541

```
539 Объявляет — float L = length(V);
540 Возвращает V = V / max(L, 0.000001)
```

<a id="sym-362062"></a>

## SafeNormalizeWithFallback

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 543 · function

```
float3 SafeNormalizeWithFallback(float3 V,float3 Fallback)
```

AST · строки 543–547

```
545 Объявляет — float L = length(V);
546 Возвращает L > 0.000001 ? V / L : Fallback
```

<a id="sym-362063"></a>

## GetTangents

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 549 · function

```
void GetTangents(FVertexFactoryInput Input,float3 ParticleTranslatedPosition,float Rotation,float3 CustomFacing,float3 CustomAlignment,float3 ParticleDirection,out float3 OutRight,out float3 OutUp)
```

AST с фрагментами · строки 549–641

```
552 Объявляет — float3 ResolvedViewRight = lerp(ResolvedView.ViewRight, ResolvedView.HMDViewNoRollRight, NiagaraSpriteVF.RemoveHMDRoll);
553 Объявляет — float3 ResolvedViewUp = lerp(ResolvedView.ViewUp, ResolvedView.HMDViewNoRollUp, NiagaraSpriteVF.RemoveHMDRoll);
556 Объявляет — float3 CameraRight = ResolvedViewRight;
557 Объявляет — float3 CameraUp = -ResolvedViewUp;
558 Объявляет — float3 CameraFacingVector = -ResolvedView.ViewForward;
561 Объявляет — const float3 CameraVector = ResolvedView.TranslatedWorldCameraOrigin - ParticleTranslatedPosition;
562 Объявляет — const float3 CameraDirection = SafeNormalize(CameraVector);
564 Объявляет — float3 CustomFacingVector = NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_CUSTOMFACINGVECTOR ? CustomFacing : CameraDirection;
567 Объявляет — float3 DirectionVector = lerp(ParticleDirection, CustomAlignment, NiagaraSpriteVFLooseParameters.ParticleAlignmentMode == ALIGNMENT_MODE_CUSTOMALIGNMENT);
570 Объявляет — float3 CameraRightAligned = SafeNormalize(cross(CustomFacingVector, DirectionVector));
571 Объявляет — float3 CameraUpAligned = lerp(-DirectionVector, cross(CustomFacingVector, CameraRightAligned), NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_CUSTOMFACINGVECTOR);
574 Объявляет — float3 CameraRightPlaneFacing = SafeNormalize(cross(CameraFacingVector,ResolvedViewUp));
575 Объявляет — float3 CameraUpPlaneFacing = cross(CameraFacingVector, CameraRightPlaneFacing);
578 Объявляет — float3 CameraRightCustomFacing = SafeNormalize(cross(CustomFacingVector,ResolvedViewUp));
579 Объявляет — float3 CameraUpCustomFacing = cross(CustomFacingVector, CameraRightCustomFacing);
582 Объявляет — float3 CameraRightPosition = SafeNormalize(cross(CameraDirection,float3(0,0,1)));
583 Объявляет — float3 CameraUpPosition = cross(CameraDirection, CameraRightPosition);
585 Объявляет — float3 Right;
586 Объявляет — float3 Up;
589 Объявляет — BRANCH if(NiagaraSpriteVFLooseParameters.ParticleAlignmentMode == ALIGNMENT_MODE_UNALIGNED)
592 Объявляет — FLATTEN if (NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_FACECAMERADISTANCEBLEND)
595 Объявляет — float CameraDistanceSq = dot(CameraVector, CameraVector);
596 Объявляет — float Interp = saturate(CameraDistanceSq * NiagaraSpriteVF.CameraFacingBlend.y - NiagaraSpriteVF.CameraFacingBlend.z);
597 Записывает в Right значение cross(CameraDirection,float3(0,0,1))
598 Записывает в Up значение cross(CameraDirection, Right)
599 Записывает в Right значение lerp(Right, CameraRight.xyz, Interp)
600 Записывает в Up значение lerp(Up, CameraUp.xyz, Interp)
602 Объявляет — else if(NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_FACECAMERA)
604 Записывает в Right значение CameraRight.xyz
605 Записывает в Up значение CameraUp.xyz
607 Объявляет — else if(NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_FACECAMERAPLANE)
609 Записывает в Right значение CameraRightPlaneFacing
610 Записывает в Up значение CameraUpPlaneFacing
612 Объявляет — else if(NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_CUSTOMFACINGVECTOR)
614 Записывает в Right значение CameraRightCustomFacing
615 Записывает в Up значение CameraUpCustomFacing
617 Операция — else//(NiagaraSpriteVFLooseParameters.ParticleFacingMode == FACING_MODE_FACECAMERAPOSITION) { Right = CameraRightPosition
620 Записывает в Up значение CameraUpPosition
```

<a id="sym-362064"></a>

## CalcTangentBasis

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 644 · function

```
float3x3 CalcTangentBasis(FVertexFactoryIntermediates Intermediates)
```

AST · строки 644–681

```
649 Объявляет — float3x3 Result;
650 Объявляет — const float2 UVSign = NoneZeroSign(Intermediates.UVScale);
651 Записывает в Result[0] значение Intermediates.TangentRight * UVSign.x
652 Записывает в Result[1] значение Intermediates.TangentUp * UVSign.y
656 Если (NiagaraSpriteVF.NormalsType < .5f)
658   Записывает в Result[2] значение normalize(cross(Result[0],Result[1]))
660   Если (UVSign.x != UVSign.y)
662     Обновляет Result[2] операцией *= с -1.0f
667 Иначе
667   Если (NiagaraSpriteVF.NormalsType < 1.5f)
669     Объявляет — float3 TangentZ = normalize(LWCToFloat(LWCSubtract(Intermediates.Position, NiagaraSpriteVF.NormalsSphereCenter.xyz)));
670     Записывает в Result[2] значение TangentZ
673   Иначе
675     Объявляет — float3 ClosestPointOnCylinder = NiagaraSpriteVF.NormalsSphereCenter.xyz + dot(NiagaraSpriteVF.NormalsCylinderUnitDirection.xyz, LWCToFloat(LWCSubtract(Intermediates.Position, NiagaraSpriteVF.NormalsSphereCenter.xyz))) * NiagaraSpriteVF.NormalsCylinderUnitDirection.xyz;
676     Объявляет — float3 TangentZ = normalize(LWCToFloat(LWCSubtract(Intermediates.Position, ClosestPointOnCylinder)));
677     Записывает в Result[2] значение TangentZ
680 Возвращает Result
```

<a id="sym-362065"></a>

## ComputeBillboardUVs

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 683 · function

```
void ComputeBillboardUVs(FVertexFactoryInput Input,float2 ParticleSize,float SubImageIndex,float2 UVScale,out float2 UVForPosition,out float2 UVForTexturing,out float2 UVForTexturingUnflipped)
```

AST с фрагментами · строки 683–726

```
685 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_ES3_1
686   Объявляет — const uint NumCutOutVertices = GetCutoutNumVertices();
688   Объявляет — BRANCH if (NumCutOutVertices > 0)
692   Объявляет — const uint VertexIndexMask = NumCutOutVertices == 8 ? 7 : 3;
693   Объявляет — uint CutoutVertexIndex = Input.VertexId & VertexIndexMask;
694   Объявляет — const float NumFrames = NiagaraSpriteVF.SubImageSize.x * NiagaraSpriteVF.SubImageSize.y;
695   Объявляет — const uint SubImageIndexInt = (uint)fmod(SubImageIndex, NumFrames);
697   Объявляет — const float2 UVFlip = NoneZeroSign(ParticleSize) * NoneZeroSign(UVScale);
700   Объявляет — FLATTEN if (UVFlip.x * UVFlip.y < 0.0f)
703   Записывает в CutoutVertexIndex значение NumCutOutVertices - 1 - CutoutVertexIndex
707   Записывает в UVForPosition значение NiagaraSpriteVFLooseParameters.CutoutGeometry[SubImageIndexInt * NumCutOutVertices + CutoutVertexIndex]
708   Записывает в UVForTexturingUnflipped значение UVForPosition
709   Записывает в UVForTexturing значение UVForPosition
713   Записывает в UVForPosition.x значение UVFlip.x < 0.0f ? 1.0f - UVForTexturing.x : UVForTexturing.x
714   Записывает в UVForPosition.y значение UVFlip.y < 0.0f ? 1.0f - UVForTexturing.y : UVForTexturing.y
716   Записывает в UVForTexturing значение float2(0.5f, 0.5f) + ((UVForPosition - float2(0.5f, 0.5f)) * UVScale * NoneZeroSign(ParticleSize))
718   Операция — else
722 Записывает в UVForPosition значение Input.TexCoord.xy
723 Записывает в UVForTexturingUnflipped значение UVForPosition
724 Записывает в UVForTexturing значение float2(0.5f, 0.5f) + ((UVForTexturingUnflipped - float2(0.5f, 0.5f)) * UVScale * NoneZeroSign(ParticleSize))
```

<a id="sym-362066"></a>

## SimToWorldPos

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 728 · function

```
FLWCVector3 SimToWorldPos(float3 SimSpacePos,FLWCMatrix LocalToWorld)
```

AST · строки 728–736

```
730 Если (NiagaraSpriteVF.bLocalSpace)
732   Возвращает LWCMultiply(SimSpacePos, LocalToWorld)
735 Возвращает MakeLWCVector3(NiagaraSpriteVF.SystemLWCTile, SimSpacePos)
```

<a id="sym-362067"></a>

## LocalToWorldVec

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 738 · function

```
float3 LocalToWorldVec(float3 LocalSpaceVec,float3x3 LocalToWorld)
```

AST · строки 738–745

```
740 Объявляет — const float3 InvScale = GetPrimitiveDataFromUniformBuffer().InvNonUniformScale;
741 Возвращает InvScale.x * LocalToWorld[0] * LocalSpaceVec.xxx + InvScale.y * LocalToWorld[1] * LocalSpaceVec.yyy + InvScale.z * LocalToWorld[2] * LocalSpaceVec.zzz
```

<a id="sym-362068"></a>

## SimToWorldVec

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 747 · function

```
float3 SimToWorldVec(float3 SimSpaceVec,float3x3 LocalToWorld)
```

AST · строки 747–755

```
749 Если (NiagaraSpriteVF.bLocalSpace)
751   Возвращает LocalToWorldVec(SimSpaceVec, LocalToWorld)
754 Возвращает SimSpaceVec
```

<a id="sym-362069"></a>

## GetNiagaraParticleSimPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 761 · function

```
float3 GetNiagaraParticleSimPosition(uint InstanceID)
```

Возвращает результат SafeGetVec3 с аргументами NiagaraSpriteVF.PositionDataOffset, InstanceID, NiagaraSpriteVF.DefaultPos.xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает SafeGetVec3(NiagaraSpriteVF.PositionDataOffset, InstanceID, NiagaraSpriteVF.DefaultPos.xyz)
```

<a id="sym-362070"></a>

## GetNiagaraParticlePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 766 · function

```
FLWCVector3 GetNiagaraParticlePosition(uint InstanceID)
```

AST · строки 766–770

```
768 Объявляет — float3 ParticlePos = GetNiagaraParticleSimPosition(InstanceID);
769 Возвращает SimToWorldPos(ParticlePos, DFFastToTileOffset(GetPrimitiveDataFromUniformBuffer().LocalToWorld))
```

<a id="sym-362071"></a>

## GetNiagaraParticleTranslatedWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 772 · function

```
float3 GetNiagaraParticleTranslatedWorldPosition(uint InstanceID)
```

AST · строки 772–776

```
774 Объявляет — FLWCVector3 WorldPos = GetNiagaraParticlePosition(InstanceID);
775 Возвращает LWCToFloat(LWCAdd(WorldPos, ResolvedView.TileOffset.PreViewTranslation))
```

<a id="sym-362072"></a>

## GetNiagaraPreviousParticlePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 778 · function

```
FLWCVector3 GetNiagaraPreviousParticlePosition(uint InstanceID)
```

AST · строки 778–782

```
780 Объявляет — float3 PrevParticlePos = SafeGetVec3(NiagaraSpriteVF.PrevPositionDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevPos.xyz);
781 Возвращает SimToWorldPos(PrevParticlePos, DFFastToTileOffset(GetPrimitiveDataFromUniformBuffer().PreviousLocalToWorld))
```

<a id="sym-362073"></a>

## GetNiagaraPreviousParticleTranslatedWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 784 · function

```
float3 GetNiagaraPreviousParticleTranslatedWorldPosition(uint InstanceID)
```

AST · строки 784–788

```
786 Объявляет — FLWCVector3 WorldPos = GetNiagaraPreviousParticlePosition(InstanceID);
787 Возвращает LWCToFloat(LWCAdd(WorldPos, ResolvedView.TileOffset.PrevPreViewTranslation))
```

<a id="sym-362074"></a>

## GetNiagaraParticleVelocity

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 790 · function

```
float3 GetNiagaraParticleVelocity(uint InstanceID)
```

AST · строки 790–793

```
792 Возвращает SimToWorldVec(SafeGetVec3(NiagaraSpriteVF.VelocityDataOffset, InstanceID, NiagaraSpriteVF.DefaultVelocity.xyz), DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().LocalToWorld))
```

<a id="sym-362075"></a>

## GetNiagaraPreviousParticleVelocity

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 795 · function

```
float3 GetNiagaraPreviousParticleVelocity(uint InstanceID)
```

AST · строки 795–798

```
797 Возвращает SimToWorldVec(SafeGetVec3(NiagaraSpriteVF.PrevVelocityDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevVelocity.xyz), DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().PreviousLocalToWorld))
```

<a id="sym-362076"></a>

## GetNiagaraParticleSize

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 800 · function

```
float2 GetNiagaraParticleSize(uint InstanceID)
```

Возвращает результат SafeGetVec2 с аргументами NiagaraSpriteVF.SizeDataOffset, InstanceID, NiagaraSpriteVF.DefaultSize.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает SafeGetVec2(NiagaraSpriteVF.SizeDataOffset, InstanceID, NiagaraSpriteVF.DefaultSize.xy)
```

<a id="sym-362077"></a>

## GetNiagaraPreviousParticleSize

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 805 · function

```
float2 GetNiagaraPreviousParticleSize(uint InstanceID)
```

Возвращает результат SafeGetVec2 с аргументами NiagaraSpriteVF.PrevSizeDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevSize.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает SafeGetVec2(NiagaraSpriteVF.PrevSizeDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevSize.xy)
```

<a id="sym-362078"></a>

## GetNiagaraParticleRotation

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 810 · function

```
float GetNiagaraParticleRotation(uint InstanceID)
```

AST · строки 810–815

```
813 Объявляет — const float Rotation = (SafeGetFloat(NiagaraSpriteVF.RotationDataOffset, InstanceID, NiagaraSpriteVF.DefaultRotation) / 180.0f) * PI;
814 Возвращает Rotation * NiagaraSpriteVF.RotationScale + NiagaraSpriteVF.RotationBias
```

<a id="sym-362079"></a>

## GetNiagaraPreviousParticleRotation

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 817 · function

```
float GetNiagaraPreviousParticleRotation(uint InstanceID)
```

AST · строки 817–822

```
820 Объявляет — const float PrevRotation = (SafeGetFloat(NiagaraSpriteVF.PrevRotationDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevRotation) / 180.0f) * PI;
821 Возвращает PrevRotation * NiagaraSpriteVF.RotationScale + NiagaraSpriteVF.RotationBias
```

<a id="sym-362080"></a>

## GetNiagaraParticleColor

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 824 · function

```
float4 GetNiagaraParticleColor(uint InstanceID)
```

Возвращает результат SafeGetVec4 с аргументами NiagaraSpriteVF.ColorDataOffset, InstanceID, NiagaraSpriteVF.DefaultColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает SafeGetVec4(NiagaraSpriteVF.ColorDataOffset, InstanceID, NiagaraSpriteVF.DefaultColor)
```

<a id="sym-362081"></a>

## GetNiagaraUVScale

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 829 · function

```
float2 GetNiagaraUVScale(uint InstanceID)
```

Возвращает результат SafeGetVec2 с аргументами NiagaraSpriteVF.UVScaleDataOffset, InstanceID, NiagaraSpriteVF.DefaultUVScale.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает SafeGetVec2(NiagaraSpriteVF.UVScaleDataOffset, InstanceID, NiagaraSpriteVF.DefaultUVScale.xy)
```

<a id="sym-362082"></a>

## GetNiagaraPivotOffset

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 834 · function

```
float2 GetNiagaraPivotOffset(uint InstanceID)
```

Возвращает результат SafeGetVec2 с аргументами NiagaraSpriteVF.PivotOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultPivotOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает SafeGetVec2(NiagaraSpriteVF.PivotOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultPivotOffset)
```

<a id="sym-362083"></a>

## GetNiagaraPreviousPivotOffset

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 839 · function

```
float2 GetNiagaraPreviousPivotOffset(uint InstanceID)
```

Возвращает результат SafeGetVec2 с аргументами NiagaraSpriteVF.PrevPivotOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevPivotOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает SafeGetVec2(NiagaraSpriteVF.PrevPivotOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevPivotOffset)
```

<a id="sym-362084"></a>

## GetNiagaraParticleRandom

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 844 · function

```
float GetNiagaraParticleRandom(uint InstanceID)
```

Возвращает результат SafeGetFloat с аргументами NiagaraSpriteVF.MaterialRandomDataOffset, InstanceID, NiagaraSpriteVF.DefaultMatRandom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает SafeGetFloat(NiagaraSpriteVF.MaterialRandomDataOffset, InstanceID, NiagaraSpriteVF.DefaultMatRandom)
```

<a id="sym-362085"></a>

## GetNiagaraCameraOffset

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 849 · function

```
float GetNiagaraCameraOffset(uint InstanceID)
```

Возвращает результат SafeGetFloat с аргументами NiagaraSpriteVF.CameraOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultCamOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает SafeGetFloat(NiagaraSpriteVF.CameraOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultCamOffset)
```

<a id="sym-362086"></a>

## GetNiagaraPreviousCameraOffset

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 854 · function

```
float GetNiagaraPreviousCameraOffset(uint InstanceID)
```

Возвращает результат SafeGetFloat с аргументами NiagaraSpriteVF.PrevCameraOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevCamOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает SafeGetFloat(NiagaraSpriteVF.PrevCameraOffsetDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevCamOffset)
```

<a id="sym-362087"></a>

## GetNiagaraNormalizedAge

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 860 · function

```
float GetNiagaraNormalizedAge(uint InstanceID)
```

Возвращает результат SafeGetFloat с аргументами NiagaraSpriteVF.NormalizedAgeDataOffset, InstanceID, NiagaraSpriteVF.DefaultNormAge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–863

```
862 Возвращает SafeGetFloat(NiagaraSpriteVF.NormalizedAgeDataOffset, InstanceID, NiagaraSpriteVF.DefaultNormAge)
```

<a id="sym-362088"></a>

## GetNiagaraParticleDynamicParameters

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 867 · function

```
float4 GetNiagaraParticleDynamicParameters(uint InstanceID)
```

Возвращает результат SafeGetVec4 с аргументами NiagaraSpriteVF.MaterialParamDataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает SafeGetVec4(NiagaraSpriteVF.MaterialParamDataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter0)
```

<a id="sym-362089"></a>

## GetNiagaraParticleDynamicParameters1

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 873 · function

```
float4 GetNiagaraParticleDynamicParameters1(uint InstanceID)
```

Возвращает результат SafeGetVec4 с аргументами NiagaraSpriteVF.MaterialParam1DataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–876

```
875 Возвращает SafeGetVec4(NiagaraSpriteVF.MaterialParam1DataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter1)
```

<a id="sym-362090"></a>

## GetNiagaraParticleDynamicParameters2

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 879 · function

```
float4 GetNiagaraParticleDynamicParameters2(uint InstanceID)
```

Возвращает результат SafeGetVec4 с аргументами NiagaraSpriteVF.MaterialParam2DataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает SafeGetVec4(NiagaraSpriteVF.MaterialParam2DataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter2)
```

<a id="sym-362091"></a>

## GetNiagaraParticleDynamicParameters3

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 885 · function

```
float4 GetNiagaraParticleDynamicParameters3(uint InstanceID)
```

Возвращает результат SafeGetVec4 с аргументами NiagaraSpriteVF.MaterialParam3DataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–888

```
887 Возвращает SafeGetVec4(NiagaraSpriteVF.MaterialParam3DataOffset, InstanceID, NiagaraSpriteVF.DefaultDynamicMaterialParameter3)
```

<a id="sym-362092"></a>

## GetNiagaraParticleSubimage

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 891 · function

```
float GetNiagaraParticleSubimage(uint InstanceID)
```

Возвращает результат SafeGetFloat с аргументами NiagaraSpriteVF.SubimageDataOffset, InstanceID, NiagaraSpriteVF.DefaultSubImage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–895

```
894 Возвращает SafeGetFloat(NiagaraSpriteVF.SubimageDataOffset, InstanceID, NiagaraSpriteVF.DefaultSubImage)
```

<a id="sym-362093"></a>

## GetNiagaraParticleFacingVector

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 897 · function

```
float3 GetNiagaraParticleFacingVector(uint InstanceID)
```

AST · строки 897–901

```
900 Возвращает SimToWorldVec(SafeGetVec3(NiagaraSpriteVF.FacingDataOffset, InstanceID, NiagaraSpriteVF.DefaultFacing.xyz), DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().LocalToWorld))
```

<a id="sym-362094"></a>

## GetNiagaraPreviousParticleFacingVector

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 903 · function

```
float3 GetNiagaraPreviousParticleFacingVector(uint InstanceID)
```

AST · строки 903–907

```
906 Возвращает SimToWorldVec(SafeGetVec3(NiagaraSpriteVF.PrevFacingDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevFacing.xyz), DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().PreviousLocalToWorld))
```

<a id="sym-362095"></a>

## GetNiagaraParticleAlignmentVector

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 909 · function

```
float3 GetNiagaraParticleAlignmentVector(uint InstanceID)
```

AST · строки 909–912

```
911 Возвращает SimToWorldVec(SafeGetVec3(NiagaraSpriteVF.AlignmentDataOffset, InstanceID, NiagaraSpriteVF.DefaultAlignment.xyz), DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().LocalToWorld))
```

<a id="sym-362096"></a>

## GetNiagaraPreviousParticleAlignmentVector

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 914 · function

```
float3 GetNiagaraPreviousParticleAlignmentVector(uint InstanceID)
```

AST · строки 914–917

```
916 Возвращает SimToWorldVec(SafeGetVec3(NiagaraSpriteVF.PrevAlignmentDataOffset, InstanceID, NiagaraSpriteVF.DefaultPrevAlignment.xyz), DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().PreviousLocalToWorld))
```

<a id="sym-362097"></a>

## GetVertexFactoryIntermediates

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 919 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 919–1105

```
921 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
922 Объявляет — uint ParticleID = GetInstanceId(GetInstanceIdFromVF(Input));
924 Если (NiagaraSpriteVFLooseParameters.SortedIndicesOffset != 0xFFFFFFFF)
926   Записывает в ParticleID значение NiagaraSpriteVFLooseParameters.SortedIndices[NiagaraSpriteVFLooseParameters.SortedIndicesOffset + ParticleID]
929 Объявляет — const FLWCVector3 ParticlePosition = GetNiagaraParticlePosition(ParticleID);
930 Объявляет — const float3 ParticleTranslatedWorldPosition = LWCToFloat(LWCAdd(ParticlePosition, ResolvedView.TileOffset.PreViewTranslation));
932 Объявляет — const float ParticleRotation = GetNiagaraParticleRotation(ParticleID);
933 Объявляет — const float2 ParticleSize = GetNiagaraParticleSize(ParticleID);
934 Объявляет — const float3 ParticleVelocity = GetNiagaraParticleVelocity(ParticleID);
935 Объявляет — const float SubImageIndex = GetNiagaraParticleSubimage(ParticleID);
936 Объявляет — const float3 CustomFacing = SafeNormalize(GetNiagaraParticleFacingVector(ParticleID));
937 Объявляет — const float3 CustomAlignment = SafeNormalize(GetNiagaraParticleAlignmentVector(ParticleID));
938 Объявляет — const float2 PivotOffset = GetNiagaraPivotOffset(ParticleID);
939 Объявляет — const float2 UVScale = GetNiagaraUVScale(ParticleID);
940 Объявляет — const float3 CameraOffset = SafeNormalize(ResolvedView.TranslatedWorldCameraOrigin - ParticleTranslatedWorldPosition) * GetNiagaraCameraOffset(ParticleID);
942 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
943 Записывает в Intermediates.Position значение ParticlePosition
944 Записывает в Intermediates.TranslatedWorldPosition значение ParticleTranslatedWorldPosition
945 Записывает в Intermediates.Size значение ParticleSize
946 Записывает в Intermediates.Color значение GetNiagaraParticleColor(ParticleID)
947 Записывает в Intermediates.CustomFacingVector значение CustomFacing
948 Записывает в Intermediates.CustomAlignmentVector значение SafeNormalize(GetNiagaraParticleAlignmentVector(ParticleID))
949 Записывает в Intermediates.UVScale значение UVScale
951 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1) || WITH_NIAGARA_VERTEX_FACTORY_EXPORT
952   Записывает в Intermediates.DynamicParameter значение GetNiagaraParticleDynamicParameters(ParticleID)
954 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2) || WITH_NIAGARA_VERTEX_FACTORY_EXPORT
955   Записывает в Intermediates.DynamicParameter1 значение GetNiagaraParticleDynamicParameters1(ParticleID)
957 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4) || WITH_NIAGARA_VERTEX_FACTORY_EXPORT
958   Записывает в Intermediates.DynamicParameter2 значение GetNiagaraParticleDynamicParameters2(ParticleID)
960 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8) || WITH_NIAGARA_VERTEX_FACTORY_EXPORT
961   Записывает в Intermediates.DynamicParameter3 значение GetNiagaraParticleDynamicParameters3(ParticleID)
964 Ветка препроцессора — #if USE_PARTICLE_SPRITE_ROTATION
965   Записывает в Intermediates.ParticleSpriteRotation значение ParticleRotation
970 Объявляет — const float3 ParticleDirection = SafeNormalizeWithFallback(ParticleVelocity, float3(0,0,1));
971 Объявляет — float3 Right,Up;
973 Вызывает GetTangents(Input, ParticleTranslatedWorldPosition, ParticleRotation, CustomFacing, CustomAlignment, ParticleDirection, Right, Up)
974 Записывает в Intermediates.TangentUp значение Up
975 Записывает в Intermediates.TangentRight значение Right
978 Объявляет — float2 UVForPosition;
979 Объявляет — float2 UVForTexturing;
980 Объявляет — float2 UVForTexturingUnflipped;
981 Вызывает ComputeBillboardUVs(Input, ParticleSize, SubImageIndex, UVScale, UVForPosition, UVForTexturing, UVForTexturingUnflipped)
983 Объявляет — const float2 Size = abs(Intermediates.Size.xy);
990 Объявляет — float PixelSizeRatio = 1.0f;
991 Если ( NiagaraSpriteVF.PixelCoverageEnabled != 0 )
993   Объявляет — const float Depth = dot(ParticleTranslatedWorldPosition - ResolvedView.TranslatedWorldCameraOrigin, ResolvedView.ViewForward);
994   Объявляет — const float HalfSize = max(Size.x, Size.y) * 0.5f;
995   Объявляет — const float PixelSize = max(View.ViewSizeAndInvSize.z * GetTanHalfFieldOfView().x * Depth * 2.0f, HalfSize);
996   Записывает в PixelSizeRatio значение PixelSize / HalfSize
998   Объявляет — float Coverage = saturate(HalfSize * 2.0f / PixelSize);
999   Записывает в Coverage значение Coverage * Coverage
1000   Записывает в Intermediates.Color значение (Intermediates.Color * Coverage * NiagaraSpriteVF.PixelCoverageColorBlend) + (Intermediates.Color * (1 - NiagaraSpriteVF.PixelCoverageColorBlend))
1004 Объявляет — const float2x3 Tangents = float2x3(Intermediates.TangentRight, Intermediates.TangentUp);
1005 Объявляет — const float3 VertexOffset = CameraOffset + mul(Size * PixelSizeRatio * (UVForPosition - PivotOffset), Tangents);
1007 Записывает в Intermediates.VertexWorldPosition значение LWCAdd(ParticlePosition, VertexOffset)
1010 Объявляет — FLWCVector3 PrevParticlePosition;
1011 Объявляет — float3 PrevCameraOffset = CameraOffset;
1012 Если ( NiagaraSpriteVF.AccurateMotionVectors != 0 )
1014   Записывает в PrevParticlePosition значение GetNiagaraPreviousParticlePosition(ParticleID)
1015   Объявляет — const float3 PrevParticleTranslatedWorldPosition = LWCToFloat(LWCAdd(PrevParticlePosition, ResolvedView.TileOffset.PrevPreViewTranslation));
1016   Объявляет — const float PrevParticleRotation = GetNiagaraPreviousParticleRotation(ParticleID);
1017   Объявляет — const float2 PrevParticleSize = GetNiagaraPreviousParticleSize(ParticleID);
1018   Объявляет — const float3 PrevParticleVelocity = GetNiagaraPreviousParticleVelocity(ParticleID);
1019   Объявляет — const float3 PrevCustomFacing = SafeNormalize(GetNiagaraPreviousParticleFacingVector(ParticleID));
1020   Объявляет — const float3 PrevCustomAlignment = SafeNormalize(GetNiagaraPreviousParticleAlignmentVector(ParticleID));
1021   Объявляет — const float2 PrevPivotOffset = GetNiagaraPreviousPivotOffset(ParticleID);
1022   Записывает в PrevCameraOffset значение SafeNormalize(LWCToFloat(LWCSubtract(ResolvedView.TileOffset.PrevWorldCameraOrigin, PrevParticlePosition))) * GetNiagaraPreviousCameraOffset(ParticleID)
1023   Объявляет — const float3 PrevParticleDirection = SafeNormalizeWithFallback(PrevParticleVelocity, float3(0,0,1));
1025   Объявляет — float3 PrevRight, PrevUp;
1026   Вызывает GetTangents(Input, PrevParticleTranslatedWorldPosition, PrevParticleRotation, PrevCustomFacing, PrevCustomAlignment, PrevParticleDirection, PrevRight, PrevUp)
1029   Объявляет — float2 PrevUVForPosition;
1030   Объявляет — float2 PrevUVForTexturing;
1031   Объявляет — float2 PrevUVForTexturingUnflipped;
1032   Вызывает ComputeBillboardUVs(Input, PrevParticleSize, SubImageIndex, UVScale, PrevUVForPosition, PrevUVForTexturing, PrevUVForTexturingUnflipped)
1034   Объявляет — const float2x3 PrevTangents = float2x3(PrevRight, PrevUp);
1035   Объявляет — const float3 PrevVertexOffset = PrevCameraOffset + mul(abs(PrevParticleSize) * (PrevUVForPosition - PivotOffset), PrevTangents);
1037   Записывает в Intermediates.PreviousVertexWorldPosition значение LWCAdd(PrevParticlePosition, PrevVertexOffset)
1039 Иначе
1041   Записывает в Intermediates.PreviousVertexWorldPosition значение LWCSubtract(Intermediates.VertexWorldPosition, LWCPromote(ParticleVelocity * NiagaraSpriteVF.DeltaSeconds))
1042   Записывает в PrevParticlePosition значение LWCSubtract(Intermediates.Position, LWCPromote(ParticleVelocity * NiagaraSpriteVF.DeltaSeconds))
1045 Ветка препроцессора — #if USE_PARTICLE_POSITION
1047   Записывает в Intermediates.TranslatedWorldPositionAndSize.xyz значение LWCToFloat(LWCAdd(Intermediates.Position, ResolvedView.TileOffset.PreViewTranslation)) + CameraOffset
1048   Записывает в Intermediates.TranslatedWorldPositionAndSize.w значение .5f * min(Size.x, Size.y)
1050   Записывает в Intermediates.PrevTranslatedWorldPositionAndSize.xyz значение LWCToFloat(LWCAdd(PrevParticlePosition, ResolvedView.TileOffset.PrevPreViewTranslation)) + PrevCameraOffset
1051   Записывает в Intermediates.PrevTranslatedWorldPositionAndSize.w значение .5f * min(Size.x, Size.y)
1052   Ветка препроцессора — #if GENERATE_SPHERICAL_PARTICLE_NORMALS
1054     Обновляет Intermediates.TranslatedWorldPositionAndSize.xyz операцией += с mul(Size * (float2(.5, .5) - PivotOffset), Tangents)
1059 Объявляет — float SubImageLerp = frac(SubImageIndex);
1062 Объявляет — float SubImageA = SubImageIndex - SubImageLerp + 0.5f;
1063 Объявляет — float SubImageB = SubImageA + 1;
1064 Объявляет — float SubImageAH = floor( fmod( SubImageA, NiagaraSpriteVF.SubImageSize.x ) );
1065 Объявляет — float SubImageBH = floor( fmod( SubImageB, NiagaraSpriteVF.SubImageSize.x ) );
1066 Объявляет — float SubImageAV = floor( SubImageA * NiagaraSpriteVF.SubImageSize.z );
1067 Объявляет — float SubImageBV = floor( SubImageB * NiagaraSpriteVF.SubImageSize.z );
1068 Записывает в Intermediates.TexCoord.xy значение (float2( SubImageAH, SubImageAV ) + UVForTexturing) * NiagaraSpriteVF.SubImageSize.zw
1069 Записывает в Intermediates.TexCoord.zw значение (float2(SubImageBH, SubImageBV) + UVForTexturing) * NiagaraSpriteVF.SubImageSize.zw
1070 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX >= 3
1071   Записывает в Intermediates.TexCoord_Unflipped.xy значение (float2(SubImageAH, SubImageAV) + UVForTexturingUnflipped) * NiagaraSpriteVF.SubImageSize.zw
1072   Записывает в Intermediates.TexCoord_Unflipped.zw значение (float2(SubImageBH, SubImageBV) + UVForTexturingUnflipped) * NiagaraSpriteVF.SubImageSize.zw
1074 Записывает в Intermediates.SubImageLerp значение (NiagaraSpriteVF.SubImageBlendMode == 1) ? SubImageLerp : 0.0f
1076 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
1078   Объявляет — const float3 DirectionVector = NiagaraSpriteVFLooseParameters.ParticleAlignmentMode == ALIGNMENT_MODE_CUSTOMALIGNMENT ? Intermediates.CustomAlignmentVector : ParticleVelocity;
1079   Записывает в Intermediates.ParticleVelocity.xyz значение normalize(DirectionVector)
1080   Записывает в Intermediates.ParticleVelocity.w значение length(DirectionVector)
1084 Ветка препроцессора — #if USE_PARTICLE_TIME
1085   Записывает в Intermediates.RelativeTime значение GetNiagaraNormalizedAge(ParticleID)
1088 Ветка препроцессора — #if USE_PARTICLE_RANDOM
1089   Записывает в Intermediates.ParticleRandom значение GetNiagaraParticleRandom(ParticleID)
1092 Записывает в Intermediates.TangentToLocal значение CalcTangentBasis(Intermediates)
1094 Ветка препроцессора — #if USE_PARTICLE_LIGHTING_OFFSET && USE_PARTICLE_RANDOM
1096   Объявляет — float3 RandomParticleOffset = frac(Square(Intermediates.ParticleRandom * 47 + 10) * float3(1361.456345, 2333.578, 3623.983)) * 2 - 1;
1097   Записывает в Intermediates.LightingPositionOffset значение .5f * RandomParticleOffset
1100 Ветка препроцессора — #if USE_PARTICLE_SIZE
1101   Записывает в Intermediates.ParticleSize значение Size
1104 Возвращает Intermediates
```

<a id="sym-362098"></a>

## VertexFactoryGetWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1107 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1107–1110

```
1109 Возвращает float4(LWCToFloat(LWCAdd(Intermediates.VertexWorldPosition, ResolvedView.TileOffset.PreViewTranslation)), 1.0f)
```

<a id="sym-362099"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1112 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1112–1116

```
1115 Возвращает LWCToFloat(LWCMultiply(Intermediates.VertexWorldPosition, DFToTileOffset(GetPrimitiveDataFromUniformBuffer().WorldToLocal)))
```

<a id="sym-362100"></a>

## VertexFactoryGetWorldNormal

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1118 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1118–1121

```
1120 Возвращает CalcTangentBasis(Intermediates)[2].xyz
```

<a id="sym-362101"></a>

## VertexFactoryGetRasterizedWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1123 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 TranslatedWorldPosition)
```

AST · строки 1123–1135

```
1125 Ветка препроцессора — #if SPHERICAL_PARTICLE_OPACITY
1130   Объявляет — float Radius = .5f * min(Intermediates.Size.x, Intermediates.Size.y);
1131   Возвращает ReprojectPosition(TranslatedWorldPosition, Radius)
1132   Ветка препроцессора — #else
1133     Возвращает TranslatedWorldPosition
```

<a id="sym-362102"></a>

## VertexFactoryGetPositionForVertexLighting

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1137 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 1137–1145

```
1139 Ветка препроцессора — #if (TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL || TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL)
1141   Возвращает GetCutoutUseSubImage() ? Intermediates.TranslatedWorldPosition : TranslatedWorldPosition
1142   Ветка препроцессора — #else
1143     Возвращает TranslatedWorldPosition
```

<a id="sym-362103"></a>

## VertexFactoryGetInterpolantsVSToPS

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1147 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 1147–1233

```
1149 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
1152 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
1154 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1155   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
1156   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
1157   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
1159   Объявляет — UNROLL for (int CoordinateIndex = 0;
1160   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
1160   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
1162   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
1166 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
1167   Записывает в Interpolants.LightMapUVs значение Intermediates.TexCoord.xy
1170 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
1171   Записывает в Interpolants.ParticleSubUVs.xy значение VertexParameters.Particle.SubUVCoords[0]
1172   Записывает в Interpolants.ParticleSubUVs.zw значение VertexParameters.Particle.SubUVCoords[1]
1177 Объявляет — float3x3 TangentToWorld = Intermediates.TangentToLocal;
1179 Записывает в Interpolants.TangentToWorld0AndInterp_Sizer.xyz значение TangentToWorld[0]
1180 Записывает в Interpolants.TangentToWorld0AndInterp_Sizer.w значение Intermediates.SubImageLerp
1181 Записывает в Interpolants.TangentToWorld2 значение float4(TangentToWorld[2], sign(determinant(Intermediates.TangentToLocal)))
1183 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
1184   Записывает в Interpolants.Color значение Intermediates.Color
1187 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
1188   Записывает в Interpolants.DynamicParameter значение Intermediates.DynamicParameter
1190 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
1191   Записывает в Interpolants.DynamicParameter1 значение Intermediates.DynamicParameter1
1193 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
1194   Записывает в Interpolants.DynamicParameter2 значение Intermediates.DynamicParameter2
1196 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
1197   Записывает в Interpolants.DynamicParameter3 значение Intermediates.DynamicParameter3
1200 Ветка препроцессора — #if USE_PARTICLE_POSITION
1201   Записывает в Interpolants.ParticleTranslatedWorldPositionAndSize значение Intermediates.TranslatedWorldPositionAndSize
1202   Ветка препроцессора — #if GENERATE_SPHERICAL_PARTICLE_NORMALS
1204     Записывает в Interpolants.DisplacedParticleCenterForNormal значение Intermediates.TranslatedWorldPositionAndSize.xyz + GetMaterialWorldPositionOffset(VertexParameters)
1208 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
1209   Записывает в Interpolants.ParticleVelocity значение Intermediates.ParticleVelocity
1212 Ветка препроцессора — #if USE_PARTICLE_TIME
1213   Записывает в Interpolants.RelativeTime значение Intermediates.RelativeTime
1216 Ветка препроцессора — #if USE_PARTICLE_LIGHTING_OFFSET
1217   Записывает в Interpolants.LightingPositionOffset значение Intermediates.LightingPositionOffset
1220 Ветка препроцессора — #if USE_PARTICLE_SIZE
1221   Записывает в Interpolants.ParticleSize значение Intermediates.ParticleSize
1224 Ветка препроцессора — #if USE_PARTICLE_SPRITE_ROTATION
1225   Записывает в Interpolants.ParticleSpriteRotation значение Intermediates.ParticleSpriteRotation
1228 Ветка препроцессора — #if USE_PARTICLE_RANDOM
1229   Записывает в Interpolants.ParticleRandom значение Intermediates.ParticleRandom
1232 Возвращает Interpolants
```

<a id="sym-362104"></a>

## VertexFactoryGetRayTracingInterpolants

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1241 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 1241–1248

```
1243 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
1245 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
1247 Возвращает Interpolants
```

<a id="sym-362105"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1250 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 1250–1257

```
1252 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
1253   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
1254   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
1255     Возвращает float2(0, 0)
```

<a id="sym-362106"></a>

## VertexFactoryInterpolate

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1259 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 1259–1328

```
1261 Объявляет — FVertexFactoryRayTracingInterpolants O;
1263 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
1264   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightMapUVs)
1267 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1268   Объявляет — UNROLL for(int tc = 0;
1269   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS+1)/2
1269   Фрагмент с неоднозначным синтаксисом — ++tc)
1271   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
1275 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
1276   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleSubUVs)
1279 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0AndInterp_Sizer)
1280 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
1282 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
1283   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
1286 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
1287   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter)
1289 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
1290   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter1)
1292 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
1293   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter2)
1295 Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
1296   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter3)
1299 Ветка препроцессора — #if USE_PARTICLE_POSITION
1300   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleTranslatedWorldPositionAndSize)
1303 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
1304   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleVelocity)
1307 Ветка препроцессора — #if USE_PARTICLE_TIME
1308   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.RelativeTime)
1311 Ветка препроцессора — #if USE_PARTICLE_LIGHTING_OFFSET
1312   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightingPositionOffset)
1315 Ветка препроцессора — #if USE_PARTICLE_SIZE
1316   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleSize)
1319 Ветка препроцессора — #if USE_PARTICLE_SPRITE_ROTATION
1320   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleSpriteRotation)
1323 Ветка препроцессора — #if USE_PARTICLE_RANDOM
1324   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleRandom)
1327 Возвращает O
```

<a id="sym-362107"></a>

## VertexFactoryAssignInterpolants

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1330 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 1330–1333

```
1332 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-362108"></a>

## VertexFactoryGetPreviousWorldPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1336 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1336–1339

```
1338 Возвращает float4(LWCToFloat(LWCAdd(Intermediates.PreviousVertexWorldPosition, ResolvedView.TileOffset.PrevPreViewTranslation)), 1.0f)
```

<a id="sym-362109"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1342 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1342–1346

```
1345 Возвращает LWCToFloat(LWCMultiply(Intermediates.PreviousVertexWorldPosition, DFToTileOffset(GetPrimitiveDataFromUniformBuffer().PreviousWorldToLocal)))
```

<a id="sym-362110"></a>

## VertexFactoryGetTangentToLocal

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1354 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1354–1357

```
1356 Возвращает Intermediates.TangentToLocal
```

<a id="sym-362111"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1359 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 1359–1366

```
1361 Ветка препроцессора — #if USE_PARTICLE_POSITION
1362   Возвращает Interpolants.ParticleTranslatedWorldPositionAndSize
1363   Ветка препроцессора — #else
1364     Возвращает 0
```

<a id="sym-362112"></a>

## VertexFactoryGetPrimitiveId

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1368 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 1368–1371

```
1370 Возвращает 0
```

<a id="sym-362113"></a>

## NiagaraVertexFactoryExport_InitVertexFactoryInput

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1374 · function

```
FVertexFactoryInput NiagaraVertexFactoryExport_InitVertexFactoryInput(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 1374–1381

```
1376 Объявляет — const uint VertsPerInstance = GetCutoutNumVertices() == 0 ? 6 : ((GetCutoutNumVertices() - 2) * 3);
1377 Объявляет — const uint TrisPerInstance = VertsPerInstance / 3;
1378 Обновляет TriangleIndex операцией += с TrisPerInstance * DrawInstanceId
1379 Обновляет VertexIndex операцией += с VertsPerInstance * DrawInstanceId
1380 Возвращает LoadVertexFactoryInputForHGS(TriangleIndex, VertexIndex)
```

<a id="sym-362114"></a>

## NiagaraVertexFactoryExport_GetIndirectVertexCount

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1383 · function

```
uint NiagaraVertexFactoryExport_GetIndirectVertexCount()
```

AST · строки 1383–1388

```
1385 Объявляет — const uint NumVertices = NiagaraSpriteVFLooseParameters.IndirectArgsBuffer[NiagaraSpriteVFLooseParameters.IndirectArgsOffset + 0];
1386 Объявляет — const uint NumInstances = NiagaraSpriteVFLooseParameters.IndirectArgsBuffer[NiagaraSpriteVFLooseParameters.IndirectArgsOffset + 1];
1387 Возвращает NumVertices * NumInstances
```

<a id="sym-362115"></a>

## NiagaraVertexFactoryExport_GetPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1390 · function

```
FLWCVector3 NiagaraVertexFactoryExport_GetPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1390–1393

```
1392 Возвращает Intermediates.VertexWorldPosition
```

<a id="sym-362116"></a>

## NiagaraVertexFactoryExport_GetColor

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1395 · function

```
float4 NiagaraVertexFactoryExport_GetColor(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1395–1398

```
1397 Возвращает Intermediates.Color
```

<a id="sym-362117"></a>

## NiagaraVertexFactoryExport_GetTangentBasis

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1400 · function

```
float3x3 NiagaraVertexFactoryExport_GetTangentBasis(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат CalcTangentBasis с аргументами Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1403

```
1402 Возвращает CalcTangentBasis(Intermediates)
```

<a id="sym-362118"></a>

## NiagaraVertexFactoryExport_GetTexCoord

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1405 · function

```
float2 NiagaraVertexFactoryExport_GetTexCoord(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,uint CoordIndex)
```

Возвращает результат GetUV с аргументами Intermediates, CoordIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1408

```
1407 Возвращает GetUV(Intermediates, CoordIndex)
```

<a id="sym-362119"></a>

## NiagaraVertexFactoryExport_GetDynamicParameter

Plugins/FX/Niagara/Shaders/Private/NiagaraSpriteVertexFactory.ush, строка 1410 · function

```
float4 NiagaraVertexFactoryExport_GetDynamicParameter(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,uint ParameterIndex)
```

AST · строки 1410–1441

```
1412 Объявляет — float4 Value = 1.0f;
1413 Если ( ParameterIndex == 0 )
1415   Записывает в Value значение Intermediates.DynamicParameter
1417 Иначе
1417   Если ( ParameterIndex == 1 )
1419     Записывает в Value значение Intermediates.DynamicParameter1
1421   Иначе
1421     Если ( ParameterIndex == 2 )
1423       Записывает в Value значение Intermediates.DynamicParameter2
1425     Иначе
1425       Если ( ParameterIndex == 3 )
1427         Записывает в Value значение Intermediates.DynamicParameter3
1429       Иначе
1431         Возвращает 1.0f
1434 Объявляет — uint MaskBit = ParameterIndex * 4u;
1435 Цикл — for ( int i=0; i < 4; ++i )
1437   Записывает в Value[i] значение ((NiagaraSpriteVF.MaterialParamValidMask & (1u << MaskBit)) != 0u) ? Value[i] : 1.0f
1438   Операция — ++MaskBit
1440 Возвращает Value
```

<a id="sym-362120"></a>

## LoadTransform

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 15 · function

```
FNiagaraTransform LoadTransform(ByteAddressBuffer RawBufferData,uint Offset)
```

AST · строки 15–22

```
17 Объявляет — FNiagaraTransform R;
18 Записывает в R.Translation значение asfloat(RawBufferData.Load3(Offset + 0))
19 Записывает в R.Rotation значение asfloat(RawBufferData.Load4(Offset + 12))
20 Записывает в R.Scale значение asfloat(RawBufferData.Load3(Offset + 28))
21 Возвращает R
```

<a id="sym-362121"></a>

## MakeTransform

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 24 · function

```
FNiagaraTransform MakeTransform(float3 Translation,float4 Rotation,float3 Scale)
```

AST · строки 24–31

```
26 Объявляет — FNiagaraTransform R;
27 Записывает в R.Translation значение Translation
28 Записывает в R.Rotation значение Rotation
29 Записывает в R.Scale значение Scale
30 Возвращает R
```

<a id="sym-362122"></a>

## MultiplyTransform

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 33 · function

```
FNiagaraTransform MultiplyTransform(in FNiagaraTransform A,in FNiagaraTransform B)
```

AST · строки 33–40

```
35 Объявляет — FNiagaraTransform R;
36 Записывает в R.Translation значение RotateVectorByQuat(A.Translation * B.Scale, B.Rotation) + B.Translation
37 Записывает в R.Rotation значение MultiplyQuat(B.Rotation, A.Rotation)
38 Записывает в R.Scale значение A.Scale * B.Scale
39 Возвращает R
```

<a id="sym-362123"></a>

## TransformToMatrix44

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 42 · function

```
float4x4 TransformToMatrix44(FNiagaraTransform T)
```

AST · строки 42–52

```
44 Объявляет — const float3x3 Rotation = NiagaraQuatTo3x3(T.Rotation);
46 Возвращает float4x4( float4(Rotation[0] * T.Scale.x, 0.0f), float4(Rotation[1] * T.Scale.y, 0.0f), float4(Rotation[2] * T.Scale.z, 0.0f), float4(T.Translation, 1.0f) )
```

<a id="sym-362124"></a>

## TransformToMatrix33

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 54 · function

```
float3x3 TransformToMatrix33(FNiagaraTransform T)
```

AST · строки 54–58

```
56 Объявляет — const float3x3 Rotation = NiagaraQuatTo3x3(T.Rotation);
57 Возвращает float3x3(Rotation[0] * T.Scale.x, Rotation[1] * T.Scale.y, Rotation[2] * T.Scale.z)
```

<a id="sym-362125"></a>

## DecomposeMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 60 · function

```
FNiagaraTransform DecomposeMatrix(float4x4 InMatrix)
```

AST · строки 60–81

```
62 Объявляет — FNiagaraTransform R;
63 Записывает в R.Translation значение InMatrix._m30_m31_m32
65 Объявляет — float3 Col0 = InMatrix._m00_m10_m20;
66 Объявляет — float3 Col1 = InMatrix._m01_m11_m21;
67 Объявляет — float3 Col2 = InMatrix._m02_m12_m23;
69 Записывает в R.Scale значение float3(length(Col0), length(Col1), length(Col2))
70 Объявляет — float3x3 NormalizedRotationMatrix = transpose(float3x3(Col0 / R.Scale.x, Col1 / R.Scale.y, Col2 / R.Scale.z));
71 Объявляет — float3 RotationVectors[3] = { NormalizedRotationMatrix[0], NormalizedRotationMatrix[1], NormalizedRotationMatrix[2] };
78 Записывает в R.Rotation значение QuatFromMatrix(RotationVectors)
80 Возвращает R
```

<a id="sym-362126"></a>

## DecomposePackedMatrix

Plugins/FX/Niagara/Shaders/Private/NiagaraTransformUtils.ush, строка 84 · function

```
FNiagaraTransform DecomposePackedMatrix(float3x4 InPackedMatrix)
```

AST · строки 84–89

```
86 Объявляет — float4x4 Matrix = transpose(float4x4(InPackedMatrix, float4(0.0f, 0.0f, 0.0f, 1.0f)));
88 Возвращает DecomposeMatrix(Matrix)
```

<a id="sym-362127"></a>

## GetPayloadDataFlags

Plugins/FX/Niagara/Shaders/Private/NiagaraUpdateMeshGPUSceneInstances.usf, строка 64 · function

```
uint GetPayloadDataFlags()
```

AST · строки 64–72

```
66 Объявляет — uint Flags = INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA;
67 Если (bNeedsPrevTransform)
69   Обновляет Flags операцией |= с INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA
71 Возвращает Flags
```

<a id="sym-362128"></a>

## CullInstance

Plugins/FX/Niagara/Shaders/Private/NiagaraUpdateMeshGPUSceneInstances.usf, строка 74 · function

```
void CullInstance(uint InstanceId)
```

Передаёт управление WriteInstancePrimitiveIdAndFlags с аргументами InstanceId, PrimitiveId, INSTANCE_SCENE_DATA_FLAG_HIDDEN. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает WriteInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, INSTANCE_SCENE_DATA_FLAG_HIDDEN)
```

<a id="sym-362129"></a>

## CullInstance

Plugins/FX/Niagara/Shaders/Private/NiagaraUpdateMeshGPUSceneInstances.usf, строка 102 · prototype

```
CullInstance(InstanceId)
```

Комментарий исходника

```
Past the GPU particle count, flag the instance as culled
```

<a id="sym-362130"></a>

## CullInstance

Plugins/FX/Niagara/Shaders/Private/NiagaraUpdateMeshGPUSceneInstances.usf, строка 117 · prototype

```
CullInstance(InstanceId)
```

Комментарий исходника

```
Culled from either mesh index or visibility tag mismatch
```

<a id="sym-362131"></a>

## CullInstance

Plugins/FX/Niagara/Shaders/Private/NiagaraUpdateMeshGPUSceneInstances.usf, строка 178 · prototype

```
CullInstance(InstanceId)
```

Комментарий исходника

```
We are outside the distance ranges required
```

<a id="sym-362132"></a>

## CullInstance

Plugins/FX/Niagara/Shaders/Private/NiagaraUpdateMeshGPUSceneInstances.usf, строка 190 · prototype

```
CullInstance(InstanceId)
```

Вхождение вызова · строки 190–190

```
190 В теле другой функции вызывается CullInstance(InstanceId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-362133"></a>

## NiagaraGetFloatDataStride

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 11 · function

```
uint NiagaraGetFloatDataStride()
```

AST · строки 11–11

```
11 Возвращает NiagaraVFLooseParameters.NiagaraFloatDataStride
```

<a id="sym-362134"></a>

## GetFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 17 · function

```
float GetFloat(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetFloat с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NiagaraGetFloat(RegisterIdx, InstanceID)
```

<a id="sym-362135"></a>

## GetVec2

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 18 · function

```
float2 GetVec2(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetVec2 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NiagaraGetVec2(RegisterIdx, InstanceID)
```

<a id="sym-362136"></a>

## GetVec3

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 19 · function

```
float3 GetVec3(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetVec3 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NiagaraGetVec3(RegisterIdx, InstanceID)
```

<a id="sym-362137"></a>

## GetVec4

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 20 · function

```
float4 GetVec4(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetVec4 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NiagaraGetVec4(RegisterIdx, InstanceID)
```

<a id="sym-362138"></a>

## SafeGetFloat

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 21 · function

```
float SafeGetFloat(int RegisterIdx,uint InstanceID,float Default)
```

Возвращает результат NiagaraSafeGetFloat с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NiagaraSafeGetFloat(RegisterIdx, InstanceID, Default)
```

<a id="sym-362139"></a>

## SafeGetVec2

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 22 · function

```
float2 SafeGetVec2(int RegisterIdx,uint InstanceID,float2 Default)
```

Возвращает результат NiagaraSafeGetVec2 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NiagaraSafeGetVec2(RegisterIdx, InstanceID, Default)
```

<a id="sym-362140"></a>

## SafeGetVec3

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 23 · function

```
float3 SafeGetVec3(int RegisterIdx,uint InstanceID,float3 Default)
```

Возвращает результат NiagaraSafeGetVec3 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NiagaraSafeGetVec3(RegisterIdx, InstanceID, Default)
```

<a id="sym-362141"></a>

## SafeGetVec4

Plugins/FX/Niagara/Shaders/Private/NiagaraVFParticleAccess.usf, строка 24 · function

```
float4 SafeGetVec4(int RegisterIdx,uint InstanceID,float4 Default)
```

Возвращает результат NiagaraSafeGetVec4 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NiagaraSafeGetVec4(RegisterIdx, InstanceID, Default)
```

<a id="sym-362142"></a>

## OutputPosition

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 33 · function

```
void OutputPosition(uint VertexIndex,float3 Value)
```

AST · строки 33–41

```
35 Если ( VertexPositionOffset != INVALID_COMPONENT )
37   Объявляет — const uint OutputVertexIndex = VertexOutputOffset + VertexIndex;
38   Объявляет — const uint Offset = (OutputVertexIndex * VertexStride) + VertexPositionOffset;
39   Вызывает RWVertexData.Store3(Offset, asuint(Value))
```

<a id="sym-362143"></a>

## OutputColor

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 43 · function

```
void OutputColor(uint VertexIndex,float4 Value)
```

AST · строки 43–51

```
45 Если ( VertexColorOffset != INVALID_COMPONENT )
47   Объявляет — const uint OutputVertexIndex = VertexOutputOffset + VertexIndex;
48   Объявляет — const uint Offset = (OutputVertexIndex * VertexStride) + VertexColorOffset;
49   Вызывает RWVertexData.Store4(Offset, asuint(Value))
```

<a id="sym-362144"></a>

## OutputTangentBasis

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 53 · function

```
void OutputTangentBasis(uint VertexIndex,float3x3 Value)
```

AST · строки 53–63

```
55 Если ( VertexTangentBasisOffset != INVALID_COMPONENT )
57   Объявляет — const uint OutputVertexIndex = VertexOutputOffset + VertexIndex;
58   Объявляет — const uint Offset = (OutputVertexIndex * VertexStride) + VertexTangentBasisOffset;
59   Вызывает RWVertexData.Store3(Offset, asuint(Value[0]))
60   Вызывает RWVertexData.Store3(Offset + 12, asuint(Value[1]))
61   Вызывает RWVertexData.Store3(Offset + 24, asuint(Value[2]))
```

<a id="sym-362145"></a>

## OutputTexCoord

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 65 · function

```
void OutputTexCoord(uint VertexIndex,uint TexCoord,float2 Value)
```

AST · строки 65–73

```
67 Если ( VertexTexCoordOffset != INVALID_COMPONENT && TexCoord < VertexTexCoordNum )
69   Объявляет — const uint OutputVertexIndex = VertexOutputOffset + VertexIndex;
70   Объявляет — const uint Offset = (OutputVertexIndex * VertexStride) + VertexTexCoordOffset + (8 * TexCoord);
71   Вызывает RWVertexData.Store2(Offset, asuint(Value))
```

<a id="sym-362146"></a>

## Store

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 83 · prototype

```
RWVertexData. Store(SectionInfoOutputOffset,NumVertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-362147"></a>

## OutputTangentBasis

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 124 · prototype

```
OutputTangentBasis(VertexIndex,VertexTangentBasis)
```

Вхождение вызова · строки 124–124

```
124 В теле другой функции вызывается OutputTangentBasis(VertexIndex, VertexTangentBasis). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-362148"></a>

## OutputColor

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 132 · prototype

```
OutputColor(VertexIndex,VertexColor)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается OutputColor(VertexIndex, VertexColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-362149"></a>

## OutputTexCoord

Plugins/FX/Niagara/Shaders/Private/NiagaraVertexFactoryExport.usf, строка 156 · prototype

```
OutputTexCoord(VertexIndex,i,Value)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается OutputTexCoord(VertexIndex, i, Value). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-362150"></a>

## ContainsNaNInf

Plugins/FX/Niagara/Shaders/Private/NiagaraVisualizeTexture.usf, строка 32 · function

```
float4 ContainsNaNInf(float4 Color)
```

AST · строки 32–44

```
34 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4
35   Если ( DebugFlags & 0x1 )
37     Если (isfinite(Color.rgb).x == false)
39       Записывает в Color значение ((TickCounter >> 3) & 1) == 0 ? float4(1,0,0,1) : float4(1,1,1,1)
43 Возвращает Color
```

<a id="sym-362151"></a>

## GetAttributeUV

Plugins/FX/Niagara/Shaders/Private/NiagaraVisualizeTexture.usf, строка 46 · function

```
float2 GetAttributeUV(float2 UV,int AttributeIndex)
```

AST · строки 46–56

```
48 Записывает в AttributeIndex значение min(AttributeIndex, (NumTextureAttributes.x * NumTextureAttributes.y) - 1)
50 Записывает в UV значение UV / float2(NumTextureAttributes.xy)
52 Объявляет — int UIndex = AttributeIndex % NumTextureAttributes.x;
53 Объявляет — int VIndex = AttributeIndex / NumTextureAttributes.x;
55 Возвращает UV + float2(UIndex, VIndex) * 1.0f / NumTextureAttributes.xy
```

<a id="sym-362152"></a>

## ReadAttribute2D

Plugins/FX/Niagara/Shaders/Private/NiagaraVisualizeTexture.usf, строка 58 · function

```
float ReadAttribute2D(float2 UV,int AttributeIndex)
```

AST · строки 58–66

```
60 Ветка препроцессора — #if TEXTURE_INTEGER
61   Объявляет — int3 LoadLocation = int3(GetAttributeUV(UV, AttributeIndex) * TextureDimensions.xy, 0);
62   Возвращает Texture2DObject.Load(LoadLocation).r
63   Ветка препроцессора — #else
64     Возвращает Texture2DObject.Sample(TextureSampler, GetAttributeUV(UV, AttributeIndex)).r
```

<a id="sym-362153"></a>

## GetAttributeUVW

Plugins/FX/Niagara/Shaders/Private/NiagaraVisualizeTexture.usf, строка 68 · function

```
float3 GetAttributeUVW(float2 UV,int AttributeIndex)
```

AST · строки 68–84

```
70 Объявляет — int TileIndexX = AttributeIndex % NumTextureAttributes.x;
71 Объявляет — int TileIndexY = (AttributeIndex / NumTextureAttributes.x) % NumTextureAttributes.y;
72 Объявляет — int TileIndexZ = AttributeIndex / (NumTextureAttributes.x * NumTextureAttributes.y);
73 Объявляет — float W = 0.0f;
75 Объявляет — float3 UVW = { UV.x / NumTextureAttributes.x + 1.0*TileIndexX/NumTextureAttributes.x, UV.y / NumTextureAttributes.y + 1.0*TileIndexY/NumTextureAttributes.y, W / NumTextureAttributes.z + 1.0*TileIndexZ/NumTextureAttributes.y };
83 Возвращает UVW
```

<a id="sym-362154"></a>

## ReadAttribute3D

Plugins/FX/Niagara/Shaders/Private/NiagaraVisualizeTexture.usf, строка 86 · function

```
float ReadAttribute3D(float2 UV,int AttributeIndex)
```

AST · строки 86–94

```
88 Ветка препроцессора — #if TEXTURE_INTEGER
89   Объявляет — int4 LoadLocation = int4(GetAttributeUVW(UV, AttributeIndex) * TextureDimensions.xyz, 0);
90   Возвращает Texture3DObject.Load(LoadLocation).r
91   Ветка препроцессора — #else
92     Возвращает Texture3DObject.SampleLevel(TextureSampler, GetAttributeUVW(UV, AttributeIndex), 0).r
```

<a id="sym-362155"></a>

## GetTotalNumParticles

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 93 · function

```
int GetTotalNumParticles()
```

AST · строки 93–100

```
95 Если (EmitterParticleCountsBufferOffset != INDEX_NONE)
97   Возвращает EmitterParticleCountsBuffer[EmitterParticleCountsBufferOffset]
99 Возвращает TotalNumParticlesDirect
```

<a id="sym-362156"></a>

## NiagaraGetFloatDataStride

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 109 · function

```
uint NiagaraGetFloatDataStride()
```

AST · строки 109–109

```
109 Возвращает NiagaraFloatDataStride
```

<a id="sym-362157"></a>

## NiagaraGetIntDataStride

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 110 · function

```
uint NiagaraGetIntDataStride()
```

AST · строки 110–110

```
110 Возвращает NiagaraIntDataStride
```

<a id="sym-362158"></a>

## GetFloat

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 115 · function

```
float GetFloat(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetFloat с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает NiagaraGetFloat(RegisterIdx, InstanceID)
```

<a id="sym-362159"></a>

## GetVec2

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 116 · function

```
float2 GetVec2(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetVec2 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает NiagaraGetVec2(RegisterIdx, InstanceID)
```

<a id="sym-362160"></a>

## GetVec3

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 117 · function

```
float3 GetVec3(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetVec3 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает NiagaraGetVec3(RegisterIdx, InstanceID)
```

<a id="sym-362161"></a>

## GetVec4

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 118 · function

```
float4 GetVec4(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetVec4 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает NiagaraGetVec4(RegisterIdx, InstanceID)
```

<a id="sym-362162"></a>

## SafeGetFloat

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 119 · function

```
float SafeGetFloat(int RegisterIdx,uint InstanceID,float Default)
```

Возвращает результат NiagaraSafeGetFloat с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает NiagaraSafeGetFloat(RegisterIdx, InstanceID, Default)
```

<a id="sym-362163"></a>

## SafeGetVec2

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 120 · function

```
float2 SafeGetVec2(int RegisterIdx,uint InstanceID,float2 Default)
```

Возвращает результат NiagaraSafeGetVec2 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает NiagaraSafeGetVec2(RegisterIdx, InstanceID, Default)
```

<a id="sym-362164"></a>

## SafeGetVec3

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 121 · function

```
float3 SafeGetVec3(int RegisterIdx,uint InstanceID,float3 Default)
```

Возвращает результат NiagaraSafeGetVec3 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает NiagaraSafeGetVec3(RegisterIdx, InstanceID, Default)
```

<a id="sym-362165"></a>

## SafeGetVec4

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 122 · function

```
float4 SafeGetVec4(int RegisterIdx,uint InstanceID,float4 Default)
```

Возвращает результат NiagaraSafeGetVec4 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает NiagaraSafeGetVec4(RegisterIdx, InstanceID, Default)
```

<a id="sym-362166"></a>

## GetInt

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 124 · function

```
int GetInt(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetInt с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает NiagaraGetInt(RegisterIdx, InstanceID)
```

<a id="sym-362167"></a>

## GetInt2

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 125 · function

```
int2 GetInt2(int RegisterIdx,uint InstanceID)
```

Возвращает результат NiagaraGetInt2 с аргументами RegisterIdx, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает NiagaraGetInt2(RegisterIdx, InstanceID)
```

<a id="sym-362168"></a>

## SafeGetInt

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 126 · function

```
int SafeGetInt(int RegisterIdx,uint InstanceID,int Default)
```

Возвращает результат NiagaraSafeGetInt с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает NiagaraSafeGetInt(RegisterIdx, InstanceID, Default)
```

<a id="sym-362169"></a>

## SafeGetInt2

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 127 · function

```
int2 SafeGetInt2(int RegisterIdx,uint InstanceID,int2 Default)
```

Возвращает результат NiagaraSafeGetInt2 с аргументами RegisterIdx, InstanceID, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает NiagaraSafeGetInt2(RegisterIdx, InstanceID, Default)
```

<a id="sym-362170"></a>

## GetRibbonID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 139 · function

```
FRibbonID GetRibbonID(int InstanceID)
```

Возвращает результат GetInt2 с аргументами RibbonIdDataOffset, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GetInt2(RibbonIdDataOffset, InstanceID)
```

<a id="sym-362171"></a>

## ConvertRibbonIDToNiagaraID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 144 · function

```
FNiagaraID ConvertRibbonIDToNiagaraID(FRibbonID RibbonID)
```

AST · строки 144–147

```
146 Возвращает RibbonID
```

<a id="sym-362172"></a>

## GetRibbonIDAsNiagaraID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 149 · function

```
FNiagaraID GetRibbonIDAsNiagaraID(int InstanceID)
```

Возвращает результат GetRibbonID с аргументами InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает GetRibbonID(InstanceID)
```

<a id="sym-362173"></a>

## AreRibbonIDsEqual

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 154 · function

```
bool AreRibbonIDsEqual(FRibbonID Left,FRibbonID Right)
```

AST · строки 154–157

```
156 Возвращает Left.x == Right.x && Left.y == Right.y
```

<a id="sym-362174"></a>

## CompareRibbonIDs

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 159 · function

```
int CompareRibbonIDs(FRibbonID Left,FRibbonID Right)
```

AST · строки 159–180

```
161 Если (Left.x > Right.x)
163   Возвращает 1
166 Если (Left.x == Right.x)
168   Если (Left.y > Right.y)
170     Возвращает 1
173   Если (Left.y == Right.y)
175     Возвращает 0
179 Возвращает -1
```

<a id="sym-362175"></a>

## GetRibbonID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 187 · function

```
FRibbonID GetRibbonID(int InstanceID)
```

Возвращает результат GetInt с аргументами RibbonIdDataOffset, InstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает GetInt(RibbonIdDataOffset, InstanceID)
```

<a id="sym-362176"></a>

## ConvertRibbonIDToNiagaraID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 192 · function

```
FNiagaraID ConvertRibbonIDToNiagaraID(FRibbonID RibbonID)
```

Возвращает результат int2 с аргументами RibbonID.x, INT_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает int2(RibbonID.x, INT_MIN)
```

<a id="sym-362177"></a>

## GetRibbonIDAsNiagaraID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 197 · function

```
FNiagaraID GetRibbonIDAsNiagaraID(int InstanceID)
```

AST · строки 197–200

```
199 Возвращает ConvertRibbonIDToNiagaraID(GetRibbonID(InstanceID))
```

<a id="sym-362178"></a>

## AreRibbonIDsEqual

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 202 · function

```
bool AreRibbonIDsEqual(FRibbonID Left,FRibbonID Right)
```

Результат определяет оператор == для левого операнда Left и правого операнда Right.

AST · строки 202–205

```
204 Возвращает Left == Right
```

<a id="sym-362179"></a>

## CompareRibbonIDs

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 207 · function

```
int CompareRibbonIDs(FRibbonID Left,FRibbonID Right)
```

AST · строки 207–220

```
209 Если (Left > Right)
211   Возвращает 1
214 Если (Left == Right)
216   Возвращает 0
219 Возвращает -1
```

<a id="sym-362180"></a>

## GetRibbonLinkID

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 224 · function

```
float GetRibbonLinkID(int InstanceID)
```

AST · строки 224–234

```
226 Если ( RibbonLinkOrderIsFloat != 0 )
228   Возвращает GetFloat(RibbonLinkOrderDataOffset, InstanceID)
230 Иначе
232   Возвращает GetInt(RibbonLinkOrderDataOffset, InstanceID)
```

<a id="sym-362181"></a>

## RibbonHasTwist

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 236 · function

```
bool RibbonHasTwist()
```

Результат определяет оператор != для левого операнда TwistDataOffset и правого операнда -1.

AST · строки 236–239

```
238 Возвращает TwistDataOffset != -1
```

<a id="sym-362182"></a>

## RibbonWantsAutomaticTessellation

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 241 · function

```
bool RibbonWantsAutomaticTessellation()
```

Результат определяет оператор == для левого операнда RibbonTessellationMode и правого операнда ENiagaraGpuTessellationMode::Automatic.

AST · строки 241–244

```
243 Возвращает RibbonTessellationMode == ENiagaraGpuTessellationMode::Automatic
```

<a id="sym-362183"></a>

## RibbonWantsConstantTessellation

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 246 · function

```
bool RibbonWantsConstantTessellation()
```

Результат определяет оператор == для левого операнда RibbonTessellationMode и правого операнда ENiagaraGpuTessellationMode::Constant.

AST · строки 246–249

```
248 Возвращает RibbonTessellationMode == ENiagaraGpuTessellationMode::Constant
```

<a id="sym-362184"></a>

## GetTessellationDataStride

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 251 · function

```
uint GetTessellationDataStride()
```

AST · строки 251–254

```
253 Возвращает RibbonHasTwist() ? NIAGARA_RIBBON_TESSELLATION_FULL_STATS_NUM_ELEMENTS : NIAGARA_RIBBON_TESSELLATION_NO_TWIST_STATS_NUM_ELEMENTS
```

<a id="sym-362185"></a>

## GetVertexGenOutputDataStride

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 256 · function

```
uint GetVertexGenOutputDataStride()
```

AST · строки 256–260

```
259 Возвращает RibbonTessellationMode == ENiagaraGpuTessellationMode::Automatic ? VERTEX_GEN_OUTPUT_DATA_AUTO_TESSELLATION_NUM_ELEMENTS : VERTEX_GEN_OUTPUT_DATA_NUM_ELEMENTS
```

<a id="sym-362186"></a>

## AcosFast

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonCommon.ush, строка 265 · function

```
float AcosFast(float InX)
```

AST · строки 265–271

```
267 Объявляет — float X = abs(InX);
268 Объявляет — float Res = -0.156583f * X + (0.5 * PI);
269 Обновляет Res операцией *= с sqrt(max(0.f, 1.0f - X))
270 Возвращает (InX >= 0) ? Res : PI - Res
```

<a id="sym-362187"></a>

## PackIndex

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonGenerateIndices.usf, строка 40 · function

```
uint PackIndex(uint SortedIndex,uint SubSegmentID,uint SliceVertex)
```

AST · строки 40–45

```
42 Возвращает ((SortedIndex & SegmentBitMask) << SegmentBitShift) | ((SubSegmentID & SubSegmentBitMask) << SubSegmentBitShift) | ((SliceVertex & BitMaskForShape))
```

<a id="sym-362188"></a>

## GetUV0Params

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonRibbonUVParamCalculation.usf, строка 50 · function

```
FNiagaraRibbonUVSettings GetUV0Params()
```

AST · строки 50–62

```
52 Объявляет — FNiagaraRibbonUVSettings NewParams;
53 Записывает в NewParams.Offset значение UV0Settings_Offset
54 Записывает в NewParams.Scale значение UV0Settings_Scale
55 Записывает в NewParams.TilingLength значение UV0Settings_TilingLength
56 Записывает в NewParams.DistributionMode значение UV0Settings_DistributionMode
57 Записывает в NewParams.LeadingEdgeMode значение UV0Settings_LeadingEdgeMode
58 Записывает в NewParams.TrailingEdgeMode значение UV0Settings_TrailingEdgeMode
59 Записывает в NewParams.bEnablePerParticleUOverride значение UV0Settings_bEnablePerParticleUOverride
60 Записывает в NewParams.bEnablePerParticleVRangeOverride значение UV0Settings_bEnablePerParticleVRangeOverride
61 Возвращает NewParams
```

<a id="sym-362189"></a>

## GetUV1Params

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonRibbonUVParamCalculation.usf, строка 63 · function

```
FNiagaraRibbonUVSettings GetUV1Params()
```

AST · строки 63–75

```
65 Объявляет — FNiagaraRibbonUVSettings NewParams;
66 Записывает в NewParams.Offset значение UV1Settings_Offset
67 Записывает в NewParams.Scale значение UV1Settings_Scale
68 Записывает в NewParams.TilingLength значение UV1Settings_TilingLength
69 Записывает в NewParams.DistributionMode значение UV1Settings_DistributionMode
70 Записывает в NewParams.LeadingEdgeMode значение UV1Settings_LeadingEdgeMode
71 Записывает в NewParams.TrailingEdgeMode значение UV1Settings_TrailingEdgeMode
72 Записывает в NewParams.bEnablePerParticleUOverride значение UV1Settings_bEnablePerParticleUOverride
73 Записывает в NewParams.bEnablePerParticleVRangeOverride значение UV1Settings_bEnablePerParticleVRangeOverride
74 Возвращает NewParams
```

<a id="sym-362190"></a>

## LoadTangent

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonRibbonUVParamCalculation.usf, строка 92 · function

```
float3 LoadTangent(int Index)
```

Возвращает результат float3 с аргументами  TangentsAndDistances[Index * 4 + 0], TangentsAndDistances[Index * 4 + 1], TangentsAndDistances[Index * 4 + 2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–98

```
94 Возвращает float3( TangentsAndDistances[Index * 4 + 0], TangentsAndDistances[Index * 4 + 1], TangentsAndDistances[Index * 4 + 2])
```

<a id="sym-362191"></a>

## StoreTangent

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonRibbonUVParamCalculation.usf, строка 100 · function

```
void StoreTangent(int Index,float3 NewTangent)
```

AST · строки 100–105

```
102 Записывает в TangentsAndDistances[Index * 4 + 0] значение NewTangent.x
103 Записывает в TangentsAndDistances[Index * 4 + 1] значение NewTangent.y
104 Записывает в TangentsAndDistances[Index * 4 + 2] значение NewTangent.z
```

<a id="sym-362192"></a>

## GetSegmentDistance

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonRibbonUVParamCalculation.usf, строка 107 · function

```
float GetSegmentDistance(uint ParticleID)
```

AST · строки 107–110

```
109 Возвращает TangentsAndDistances[ParticleID * 4 + 3]
```

<a id="sym-362193"></a>

## CalculateUVScaleAndOffsets

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonRibbonUVParamCalculation.usf, строка 112 · function

```
FRibbonUVScaleAndOffsets CalculateUVScaleAndOffsets(const FNiagaraRibbonUVSettings UVSettings,uint FirstIndex,uint LastIndex,float TotalLength)
```

AST · строки 112–201

```
114 Объявляет — FRibbonUVScaleAndOffsets Output;
116 Объявляет — const uint NumSegments = (LastIndex - FirstIndex) + 1;
118 Объявляет — float NormalizedLeadingSegmentOffset;
119 Если (UVSettings.LeadingEdgeMode == UV_EDGE_MODE_SMOOTH_TRANSITION)
121   Объявляет — const float FirstAge = GetFloat(NormalizedAgeDataOffset, SortedIndices[FirstIndex]);
122   Объявляет — const float SecondAge = GetFloat(NormalizedAgeDataOffset, SortedIndices[FirstIndex + 1]);
124   Объявляет — const float StartTimeStep = SecondAge - FirstAge;
125   Объявляет — const float StartTimeOffset = FirstAge < StartTimeStep ? StartTimeStep - FirstAge : 0;
127   Записывает в NormalizedLeadingSegmentOffset значение StartTimeStep > 0 ? StartTimeOffset / StartTimeStep : 0.0f
129 Иначе
131   Записывает в NormalizedLeadingSegmentOffset значение 0
135 Объявляет — float NormalizedTrailingSegmentOffset;
136 Если (UVSettings.TrailingEdgeMode == UV_EDGE_MODE_SMOOTH_TRANSITION)
138   Объявляет — const float SecondToLastAge = GetFloat(NormalizedAgeDataOffset, SortedIndices[LastIndex - 1]);
139   Объявляет — const float LastAge = GetFloat(NormalizedAgeDataOffset, SortedIndices[LastIndex]);
141   Объявляет — const float EndTimeStep = LastAge - SecondToLastAge;
142   Объявляет — const float EndTimeOffset = 1 - LastAge < EndTimeStep ? EndTimeStep - (1 - LastAge) : 0;
144   Записывает в NormalizedTrailingSegmentOffset значение EndTimeStep > 0 ? EndTimeOffset / EndTimeStep : 0.0f
146 Иначе
148   Записывает в NormalizedTrailingSegmentOffset значение 0
151 Объявляет — float CalculatedUOffset;
152 Объявляет — float CalculatedUScale;
153 Если (UVSettings.DistributionMode == UV_DISTRIBUTION_MODE_SCALED_UNIFORMLY)
155   Объявляет — const float AvailableSegments = NumSegments - (NormalizedLeadingSegmentOffset + NormalizedTrailingSegmentOffset);
156   Записывает в CalculatedUScale значение NumSegments / AvailableSegments
157   Записывает в CalculatedUOffset значение -((NormalizedLeadingSegmentOffset / NumSegments) * CalculatedUScale)
158   Записывает в Output.UDistributionScalar значение 1.0f / NumSegments
160 Иначе
160   Если (UVSettings.DistributionMode == UV_DISTRIBUTION_MODE_SCALED_USING_RIBBON_SEGMENT_LENGTH)
162     Объявляет — const float SecondDistance = GetSegmentDistance(FirstIndex + 1);
163     Объявляет — const float LeadingDistanceOffset = SecondDistance * NormalizedLeadingSegmentOffset;
165     Объявляет — const float SecondToLastDistance = GetSegmentDistance(LastIndex - 1);
166     Объявляет — const float LastDistance = GetSegmentDistance(LastIndex);
167     Объявляет — const float TrailingDistanceOffset = (LastDistance - SecondToLastDistance) * NormalizedTrailingSegmentOffset;
169     Объявляет — const float AvailableLength = TotalLength - (LeadingDistanceOffset + TrailingDistanceOffset);
171     Записывает в CalculatedUScale значение TotalLength / AvailableLength
172     Записывает в CalculatedUOffset значение -((LeadingDistanceOffset / TotalLength) * CalculatedUScale)
173     Записывает в Output.UDistributionScalar значение 1.0f / TotalLength
175   Иначе
175     Если (UVSettings.DistributionMode == UV_DISTRIBUTION_MODE_TILED_OVER_RIBBON_LENGTH)
177       Объявляет — const float SecondDistance = GetSegmentDistance(FirstIndex + 1);
178       Объявляет — const float LeadingDistanceOffset = SecondDistance * NormalizedLeadingSegmentOffset;
180       Записывает в CalculatedUScale значение TotalLength / UVSettings.TilingLength
181       Записывает в CalculatedUOffset значение -(LeadingDistanceOffset / UVSettings.TilingLength)
182       Записывает в Output.UDistributionScalar значение 1.0f / TotalLength
184     Иначе
184       Если (UVSettings.DistributionMode == UV_DISTRIBUTION_MODE_TILED_FROM_START_OVER_RIBBON_LENGTH)
186         Записывает в CalculatedUScale значение TotalLength / UVSettings.TilingLength
187         Записывает в CalculatedUOffset значение 0
188         Записывает в Output.UDistributionScalar значение 1.0f / TotalLength
190       Иначе
192         Записывает в CalculatedUScale значение 1
193         Записывает в CalculatedUOffset значение 0
194         Записывает в Output.UDistributionScalar значение 1.0f
197 Записывает в Output.UScale значение CalculatedUScale * UVSettings.Scale.x
198 Записывает в Output.UOffset значение (CalculatedUOffset * UVSettings.Scale.x) + UVSettings.Offset.x
200 Возвращает Output
```

<a id="sym-362194"></a>

## CompareRibbonLink

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonSortParticles.usf, строка 15 · function

```
bool CompareRibbonLink(float Lhs,float Rhs)
```

AST · строки 15–15

```
15 Возвращает RibbonLinkOrderIsFloat != 0 ? (Lhs > Rhs) : (Lhs < Rhs)
```

<a id="sym-362195"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonSortParticles.usf, строка 44 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-362196"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonSortParticles.usf, строка 59 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-362197"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonSortParticles.usf, строка 76 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-362198"></a>

## MergeSortCompare

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonSortParticles.usf, строка 86 · function

```
int MergeSortCompare(FRibbonLink SearchLinkOrder,FRibbonLink TestLinkOrder)
```

AST · строки 86–99

```
88 Если (CompareRibbonLink(SearchLinkOrder, TestLinkOrder))
90   Возвращает 1
93 Если (SearchLinkOrder == TestLinkOrder)
95   Возвращает 0
98 Возвращает -1
```

<a id="sym-362199"></a>

## MergeSortCompare

Plugins/FX/Niagara/Shaders/Private/Ribbons/NiagaraRibbonSortParticles.usf, строка 102 · function

```
int MergeSortCompare(FRibbonID Left,FRibbonLink LeftLinkOrder,FRibbonID Right,FRibbonLink RightLinkOrder)
```

AST · строки 102–117

```
104 Объявляет — const int RibbonIDComparisonResult = CompareRibbonIDs(Left, Right);
106 Если (RibbonIDComparisonResult > 0)
108   Возвращает 1
111 Если (RibbonIDComparisonResult == 0)
113   Возвращает MergeSortCompare(LeftLinkOrder, RightLinkOrder)
116 Возвращает -1
```

<a id="sym-362200"></a>

## CalculateAccurateVelocity_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.ush, строка 3 · function

```
void CalculateAccurateVelocity_Simulate(inout FStatelessParticle Particle)
```

AST · строки 3–7

```
5 Записывает в Particle.Velocity значение (Particle.Position - Particle.PreviousPosition) * Particle.InvDeltaTime
6 Записывает в Particle.PreviousVelocity значение Particle.Velocity
```

<a id="sym-362201"></a>

## CameraOffset_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_CameraOffset.ush, строка 6 · function

```
void CameraOffset_Simulate(inout FStatelessParticle Particle)
```

AST · строки 6–14

```
8 Если (FNiagaraStatelessBuiltDistribution::IsValid(CameraOffset_Distribution))
10   Объявляет — const float2 CameraOffsets = SampleDistributionValuesFloat(CameraOffset_Distribution, 0, Particle.NormalizedAge, Particle.PreviousNormalizedAge);
11   Записывает в Particle.CameraOffset значение CameraOffsets[0] * CameraOffset_Scale
12   Записывает в Particle.PreviousCameraOffset значение CameraOffsets[1] * CameraOffset_Scale
```

<a id="sym-362202"></a>

## DynamicMaterialParameters_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.ush, строка 21 · function

```
void DynamicMaterialParameters_Simulate(inout FStatelessParticle Particle)
```

AST · строки 21–59

```
23 Записывает в Particle.DynamicMaterialParameter значение 0.0f
24 Записывает в Particle.DynamicMaterialParameter1 значение 0.0f
25 Записывает в Particle.DynamicMaterialParameter2 значение 0.0f
26 Записывает в Particle.DynamicMaterialParameter3 значение 0.0f
28 Если ((DynamicMaterialParameters_ChannelMask & 0x000f) != 0)
30   Записывает в Particle.DynamicMaterialParameter.x значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter0X, 0, Particle.NormalizedAge)
31   Записывает в Particle.DynamicMaterialParameter.y значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter0Y, 1, Particle.NormalizedAge)
32   Записывает в Particle.DynamicMaterialParameter.z значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter0Z, 2, Particle.NormalizedAge)
33   Записывает в Particle.DynamicMaterialParameter.w значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter0W, 3, Particle.NormalizedAge)
36 Если ((DynamicMaterialParameters_ChannelMask & 0x00f0) != 0)
38   Записывает в Particle.DynamicMaterialParameter1.x значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter1X, 4, Particle.NormalizedAge)
39   Записывает в Particle.DynamicMaterialParameter1.y значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter1Y, 5, Particle.NormalizedAge)
40   Записывает в Particle.DynamicMaterialParameter1.z значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter1Z, 6, Particle.NormalizedAge)
41   Записывает в Particle.DynamicMaterialParameter1.w значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter1W, 7, Particle.NormalizedAge)
44 Если ((DynamicMaterialParameters_ChannelMask & 0x0f00) != 0)
46   Записывает в Particle.DynamicMaterialParameter2.x значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter2X, 8, Particle.NormalizedAge)
47   Записывает в Particle.DynamicMaterialParameter2.y значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter2Y, 9, Particle.NormalizedAge)
48   Записывает в Particle.DynamicMaterialParameter2.z значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter2Z, 10, Particle.NormalizedAge)
49   Записывает в Particle.DynamicMaterialParameter2.w значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter2W, 11, Particle.NormalizedAge)
52 Если ((DynamicMaterialParameters_ChannelMask & 0xf000) != 0)
54   Записывает в Particle.DynamicMaterialParameter3.x значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter3X, 12, Particle.NormalizedAge)
55   Записывает в Particle.DynamicMaterialParameter3.y значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter3Y, 13, Particle.NormalizedAge)
56   Записывает в Particle.DynamicMaterialParameter3.z значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter3Z, 14, Particle.NormalizedAge)
57   Записывает в Particle.DynamicMaterialParameter3.w значение SampleDistributionValueFloat(DynamicMaterialParameters_Parameter3W, 15, Particle.NormalizedAge)
```

<a id="sym-362203"></a>

## InitialMeshOrientation_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.ush, строка 6 · function

```
void InitialMeshOrientation_Simulate(inout FStatelessParticle Particle)
```

AST · строки 6–11

```
8 Объявляет — const float3 InitialRotation = RandomScaleBiasFloat(0, InitialMeshOrientation_RotationScale, InitialMeshOrientation_RotationBias);
9 Записывает в Particle.MeshOrientation значение RotatorToQuat(InitialRotation)
10 Записывает в Particle.PreviousMeshOrientation значение Particle.MeshOrientation
```

<a id="sym-362204"></a>

## InitializeParticle_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.ush, строка 20 · function

```
void InitializeParticle_Simulate(inout FStatelessParticle Particle)
```

AST · строки 20–37

```
22 Объявляет — const bool bUniformSpriteSize = (InitializeParticle_ModuleFlags & EInitializeParticleModuleFlag_UniformSpriteSize) != 0;
23 Объявляет — const bool bUniformMeshScale = (InitializeParticle_ModuleFlags & EInitializeParticleModuleFlag_UniformMeshScale) != 0;
25 Записывает в Particle.Position значение SampleDistributionValueFloat3(InitializeParticle_InitialPosition, 0, float(Particle.UniqueID))
26 Записывает в Particle.Color значение SampleDistributionValueFloat4(InitializeParticle_InitialColor, 1, float(Particle.UniqueID))
27 Записывает в Particle.RibbonWidth значение RandomScaleBiasFloat(2, InitializeParticle_RibbonWidthScale, InitializeParticle_RibbonWidthBias)
28 Записывает в Particle.SpriteSize значение RandomScaleBiasFloat(3, InitializeParticle_SpriteSizeScale, InitializeParticle_SpriteSizeBias, bUniformSpriteSize)
29 Записывает в Particle.SpriteRotation значение RandomScaleBiasFloat(4, InitializeParticle_SpriteRotationScale, InitializeParticle_SpriteRotationBias)
30 Записывает в Particle.Scale значение RandomScaleBiasFloat(5, InitializeParticle_MeshScaleScale, InitializeParticle_MeshScaleBias, bUniformMeshScale)
32 Записывает в Particle.PreviousPosition значение Particle.Position
33 Записывает в Particle.PreviousRibbonWidth значение Particle.RibbonWidth
34 Записывает в Particle.PreviousSpriteSize значение Particle.SpriteSize
35 Записывает в Particle.PreviousScale значение Particle.Scale
36 Записывает в Particle.PreviousSpriteRotation значение Particle.SpriteRotation
```

<a id="sym-362205"></a>

## MeshIndex_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_MeshIndex.ush, строка 7 · function

```
void MeshIndex_Simulate(inout FStatelessParticle Particle)
```

AST · строки 7–30

```
9 Объявляет — const bool bIsParameter = (MeshIndex_Index & 0x80000000) != 0;
10 Объявляет — int MeshIndex = MeshIndex_Index & ~0x80000000u;
12 Если (bIsParameter)
14   Записывает в MeshIndex значение GetParameterBufferInt(MeshIndex, 0)
16 Иначе
18   Если ( MeshIndex_TableNumElements > 0 )
20     Объявляет — const float2 Rand = RandomFloat2(0);
21     Записывает в MeshIndex значение round(Rand.x * float(MeshIndex_TableNumElements))
22     Объявляет — const float Probability = GetStaticFloat(MeshIndex_TableOffset, (MeshIndex * 2) + 0);
23     Если (Rand.y > Probability)
25       Записывает в MeshIndex значение int(GetStaticFloat(MeshIndex_TableOffset, (MeshIndex * 2) + 1))
29 Записывает в Particle.MeshIndex значение MeshIndex
```

<a id="sym-362206"></a>

## MeshRotationRate_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.ush, строка 8 · function

```
void MeshRotationRate_Simulate(inout FStatelessParticle Particle)
```

AST · строки 8–20

```
10 Если ( MeshRotationRate_ModuleEnabled == 0 )
12   Завершает вызов без значения
14 Объявляет — const float3 RotationRate = RandomScaleBiasFloat(0, MeshRotationRate_Scale, MeshRotationRate_Bias);
15 Объявляет — const float3 MultiplyRate = SampleCurveFloat3(MeshRotationRate_RateScaleParameters, Particle.NormalizedAge);
16 Объявляет — const float3 PreviousMultiplyRate = SampleCurveFloat3(MeshRotationRate_RateScaleParameters, Particle.PreviousNormalizedAge);
18 Записывает в Particle.MeshOrientation значение MultiplyQuat(Particle.MeshOrientation, RotatorToQuat(Particle.Lifetime * RotationRate * MultiplyRate))
19 Записывает в Particle.PreviousMeshOrientation значение MultiplyQuat(Particle.PreviousMeshOrientation, RotatorToQuat(Particle.Lifetime * RotationRate * PreviousMultiplyRate))
```

<a id="sym-362207"></a>

## RotateAroundPoint_IntegratePosition

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.ush, строка 23 · function

```
void RotateAroundPoint_IntegratePosition(in FStatelessModule_RotateAroundPoint ModuleData,float Age,inout float3 Position)
```

AST · строки 23–29

```
25 Объявляет — const float Time = ModuleData.InitialPhase + Age * ModuleData.Rate;
26 Объявляет — const float3 Offset = float3(cos(Time), sin(Time), 0.0f) * ModuleData.Radius;
28 Обновляет Position операцией += с ModuleData.Center + RotateVectorByQuat(Offset, ModuleData.RotationQuat)
```

<a id="sym-362208"></a>

## RotateAroundPoint_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.ush, строка 31 · function

```
void RotateAroundPoint_Simulate(inout FStatelessParticle Particle)
```

AST · строки 31–42

```
33 Объявляет — FStatelessModule_RotateAroundPoint ModuleData;
34 Записывает в ModuleData.Rate значение RandomScaleBiasFloat(0, RotateAroundPoint_RateScale, RotateAroundPoint_RateBias)
35 Записывает в ModuleData.Radius значение RandomScaleBiasFloat(1, RotateAroundPoint_RadiusScale, RotateAroundPoint_RadiusBias)
36 Записывает в ModuleData.InitialPhase значение RandomScaleBiasFloat(2, RotateAroundPoint_InitialPhaseScale, RotateAroundPoint_InitialPhaseBias)
37 Записывает в ModuleData.Center значение RandomScaleBiasFloat(3, RotateAroundPoint_CenterScale, RotateAroundPoint_CenterBias)
38 Записывает в ModuleData.RotationQuat значение RotatorToQuat(RandomScaleBiasFloat(4, RotateAroundPoint_RotationAxisScale, RotateAroundPoint_RotationAxisBias))
40 Вызывает RotateAroundPoint_IntegratePosition(ModuleData, Particle.NormalizedAge, Particle.Position)
41 Вызывает RotateAroundPoint_IntegratePosition(ModuleData, Particle.PreviousNormalizedAge, Particle.PreviousPosition)
```

<a id="sym-362209"></a>

## ScaleColor_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ScaleColor.ush, строка 5 · function

```
void ScaleColor_Simulate(inout FStatelessParticle Particle)
```

AST · строки 5–11

```
7 Если (FNiagaraStatelessBuiltDistribution::IsValid(ScaleColor_Distribution))
9   Обновляет Particle.Color операцией *= с SampleDistributionValueFloat4(ScaleColor_Distribution, 0, Particle.NormalizedAge)
```

<a id="sym-362210"></a>

## ScaleMeshSize_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.ush, строка 7 · function

```
void ScaleMeshSize_Simulate(inout FStatelessParticle Particle)
```

AST · строки 7–17

```
9 Если (FNiagaraStatelessBuiltDistribution::IsValid(ScaleMeshSize_Distribution))
11   Объявляет — const float3 ScaleFactor = GetParameterBufferFloat3(ScaleMeshSize_CurveScaleOffset, 0, ScaleMeshSize_CurveScale);
12   Объявляет — const float2x3 Scales = SampleDistributionValuesFloat3(ScaleMeshSize_Distribution, 0, Particle.NormalizedAge, Particle.PreviousNormalizedAge);
14   Обновляет Particle.Scale операцией *= с Scales[0] * ScaleFactor
15   Обновляет Particle.PreviousScale операцией *= с Scales[1] * ScaleFactor
```

<a id="sym-362211"></a>

## ScaleMeshSizeBySpeed_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.ush, строка 8 · function

```
void ScaleMeshSizeBySpeed_Simulate(inout FStatelessParticle Particle)
```

AST · строки 8–21

```
10 Если (FNiagaraStatelessBuiltDistribution::IsValid(ScaleMeshSizeBySpeed_ScaleDistribution))
12   Объявляет — const float3 Velocity = (Particle.Position - Particle.PreviousPosition) * Particle.InvDeltaTime;
13   Объявляет — const float Speed = length2(Velocity);
14   Объявляет — const float NormSpeed = saturate(Speed * ScaleMeshSizeBySpeed_VelocityNorm);
15   Объявляет — const float Interp = saturate(SampleDistributionValueFloat(ScaleMeshSizeBySpeed_ScaleDistribution, 0, NormSpeed));
16   Объявляет — const float3 Scale = ScaleMeshSizeBySpeed_ScaleFactorBias + (ScaleMeshSizeBySpeed_ScaleFactorScale * Interp);
18   Обновляет Particle.Scale операцией *= с Scale
19   Обновляет Particle.PreviousScale операцией *= с Scale
```

<a id="sym-362212"></a>

## ScaleRibbonWidth_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.ush, строка 6 · function

```
void ScaleRibbonWidth_Simulate(inout FStatelessParticle Particle)
```

AST · строки 6–16

```
8 Если (FNiagaraStatelessBuiltDistribution::IsValid(ScaleRibbonWidth_Distribution))
10   Объявляет — const float ScaleFactor = ScaleRibbonWidth_CurveScale;
11   Объявляет — const float2 Scales = SampleDistributionValuesFloat(ScaleRibbonWidth_Distribution, 0, Particle.NormalizedAge, Particle.PreviousNormalizedAge);
13   Обновляет Particle.RibbonWidth операцией *= с Scales[0] * ScaleFactor
14   Обновляет Particle.PreviousRibbonWidth операцией *= с Scales[1] * ScaleFactor
```

<a id="sym-362213"></a>

## ScaleSpriteSize_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.ush, строка 6 · function

```
void ScaleSpriteSize_Simulate(inout FStatelessParticle Particle)
```

AST · строки 6–16

```
8 Если (FNiagaraStatelessBuiltDistribution::IsValid(ScaleSpriteSize_Distribution))
10   Объявляет — const float2 ScaleFactor = ScaleSpriteSize_CurveScale;
11   Объявляет — const float2x2 Scales = SampleDistributionValuesFloat2(ScaleSpriteSize_Distribution, 0, Particle.NormalizedAge, Particle.PreviousNormalizedAge);
13   Обновляет Particle.SpriteSize операцией *= с Scales[0] * ScaleFactor
14   Обновляет Particle.PreviousSpriteSize операцией *= с Scales[1] * ScaleFactor
```

<a id="sym-362214"></a>

## ScaleSpriteSizeBySpeed_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.ush, строка 8 · function

```
void ScaleSpriteSizeBySpeed_Simulate(inout FStatelessParticle Particle)
```

AST · строки 8–21

```
10 Если (FNiagaraStatelessBuiltDistribution::IsValid(ScaleSpriteSizeBySpeed_ScaleDistribution))
12   Объявляет — const float3 Velocity = (Particle.Position - Particle.PreviousPosition) * Particle.InvDeltaTime;
13   Объявляет — const float Speed = length2(Velocity);
14   Объявляет — const float NormSpeed = saturate(Speed * ScaleSpriteSizeBySpeed_VelocityNorm);
15   Объявляет — const float Interp = saturate(SampleDistributionValueFloat(ScaleSpriteSizeBySpeed_ScaleDistribution, 0, NormSpeed));
16   Объявляет — const float2 Scale = ScaleSpriteSizeBySpeed_ScaleFactorBias + (ScaleSpriteSizeBySpeed_ScaleFactorScale * Interp);
18   Обновляет Particle.SpriteSize операцией *= с Scale
19   Обновляет Particle.PreviousSpriteSize операцией *= с Scale
```

<a id="sym-362215"></a>

## ShapeLocation_GetLocation

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.ush, строка 10 · function

```
float3 ShapeLocation_GetLocation()
```

AST с фрагментами · строки 10–109

```
13 Объявляет — BRANCH if ( ShapeLocation_Mode.x == 0 )
16 Объявляет — const float3 BoxSize = ShapeLocation_Parameters0.xyz;
17 Объявляет — const float4 Rotation = ShapeLocation_Parameters2;
18 Объявляет — const bool bOnSurface = ShapeLocation_Mode.y == 1;
20 Объявляет — const float3 P0 = RandomFloat3(0) - 0.5f;
21 Если (bOnSurface)
23   Объявляет — const float3 FaceDirA[] = { float3(0.0f, 1.0f, 0.0f), float3( 0.0f, 1.0f, 0.0f), float3(0.0f, 0.0f, 1.0f), float3(0.0f, 0.0f, 1.0f), float3(1.0f, 0.0f, 0.0f), float3(1.0f, 0.0f, 0.0f) };
24   Объявляет — const float3 FaceDirB[] = { float3(0.0f, 0.0f, 1.0f), float3( 0.0f, 0.0f, 1.0f), float3(1.0f, 0.0f, 0.0f), float3(1.0f, 0.0f, 0.0f), float3(0.0f, 1.0f, 0.0f), float3(0.0f, 1.0f, 0.0f) };
25   Объявляет — const float3 FaceDirC[] = { float3(1.0f, 0.0f, 0.0f), float3(-1.0f, 0.0f, 0.0f), float3(0.0f, 1.0f, 0.0f), float3(0.0f,-1.0f, 0.0f), float3(0.0f, 0.0f, 1.0f), float3(0.0f, 0.0f,-1.0f) };
26   Объявляет — const uint NumFaces = ShapeLocation_Mode.z;
28   Объявляет — const float3 Thickness = ShapeLocation_Parameters1.xyz;
29   Объявляет — const float3 LocalBoxSize = BoxSize + (Thickness * P0.z);
31   Объявляет — const uint iAxis = RandomUInt(1) % NumFaces;
32   Объявляет — float3 Location;
33   Записывает в Location значение LocalBoxSize * FaceDirA[iAxis] * P0.x
34   Обновляет Location операцией += с LocalBoxSize * FaceDirB[iAxis] * P0.y
35   Обновляет Location операцией += с LocalBoxSize * FaceDirC[iAxis] * 0.5f
37   Возвращает RotateVectorByQuat(Location, Rotation)
39 Возвращает RotateVectorByQuat(P0 * BoxSize, Rotation)
43 Объявляет — BRANCH if ( ShapeLocation_Mode.x == 1 )
46 Объявляет — const float HeightScale = ShapeLocation_Parameters0.w;
47 Объявляет — const float HeightBias = ShapeLocation_Parameters1.w;
48 Объявляет — const float Radius = ShapeLocation_Parameters2.w;
50 Объявляет — const float3 AxisX = ShapeLocation_Parameters0.xyz;
51 Объявляет — const float3 AxisY = ShapeLocation_Parameters1.xyz;
52 Объявляет — const float3 AxisZ = ShapeLocation_Parameters2.xyz;
54 Объявляет — const bool bOnSurface = (ShapeLocation_Mode.y & 0x1) != 0;
55 Объявляет — const float4 Random = RandomFloat4(0);
57 Объявляет — float XYOffset = Radius * Random.z;
58 Объявляет — float ZOffset = Random.w * HeightScale + HeightBias;
59 Если (bOnSurface)
61   Объявляет — const bool bOnSurfaceIncludeEndCaps = (ShapeLocation_Mode.y & 0x2) != 0;
62   Объявляет — const float ThicknessScale = asfloat(ShapeLocation_Mode.z);
63   Объявляет — const float ThicknessBias = asfloat(ShapeLocation_Mode.w);
65   Объявляет — const uint Edge = (RandomUInt(1) & 0x3) + (bOnSurfaceIncludeEndCaps ? 0 : 2);
66   Записывает в ZOffset значение Edge == 0 ? HeightBias - ThicknessBias - (ThicknessScale * Random.w) : ZOffset
67   Записывает в ZOffset значение Edge == 1 ? HeightBias + HeightScale + ThicknessBias + (ThicknessScale * Random.w) : ZOffset
68   Записывает в XYOffset значение Edge >= 2 ? Radius + ThicknessBias + (ThicknessScale * Random.z) : (Radius + ThicknessBias + ThicknessScale) * Random.z
71 Объявляет — const float2 XYLocation = SafeNormalize(Random.xy - 0.5f) * XYOffset;
73 Объявляет — float3 Location;
74 Записывает в Location значение AxisX * XYLocation.x
75 Обновляет Location операцией += с AxisY * XYLocation.y
76 Обновляет Location операцией += с AxisZ * ZOffset
77 Возвращает Location
81 Объявляет — BRANCH if ( ShapeLocation_Mode.x == 2 )
84 Объявляет — const float RadiusScale = ShapeLocation_Parameters0.x;
85 Объявляет — const float RadiusBias = ShapeLocation_Parameters0.y;
86 Объявляет — const float UDistributionScale = ShapeLocation_Parameters0.z;
87 Объявляет — const float UDistributionBias = ShapeLocation_Parameters0.w;
88 Объявляет — const float3 AxisX = ShapeLocation_Parameters1.xyz;
89 Объявляет — const float3 AxisY = ShapeLocation_Parameters2.xyz;
91 Объявляет — const float Radius = RandomScaleBiasFloat(0, RadiusScale, RadiusBias);
92 Объявляет — const float U = RandomScaleBiasFloat(1, UDistributionScale, UDistributionBias);
94 Возвращает (AxisX * cos(U) * Radius) + (AxisY * sin(U) * Radius)
99 Объявляет — const float SphereScale = ShapeLocation_Parameters0.w;
100 Объявляет — const float SphereBias = ShapeLocation_Parameters1.w;
101 Объявляет — const float3 AxisX = ShapeLocation_Parameters0.xyz;
102 Объявляет — const float3 AxisY = ShapeLocation_Parameters1.xyz;
103 Объявляет — const float3 AxisZ = ShapeLocation_Parameters2.xyz;
105 Объявляет — const float3 Vector = RandomUnitFloat3(0);
106 Объявляет — const float3 Location = Vector * RandomScaleBiasFloat(1, SphereScale, SphereBias);
107 Возвращает (Location.x * AxisX) + (Location.y * AxisY) + (Location.z * AxisZ)
```

<a id="sym-362216"></a>

## ShapeLocation_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.ush, строка 111 · function

```
void ShapeLocation_Simulate(inout FStatelessParticle Particle)
```

AST · строки 111–117

```
113 Объявляет — const float3 Location = ShapeLocation_GetLocation();
114 Объявляет — const float2x3 PositionOffsets = SampleDistributionValuesFloat3(ShapeLocation_TransformOffset, 1, Particle.NormalizedAge, Particle.PreviousNormalizedAge);
115 Обновляет Particle.Position операцией += с (PositionOffsets[0] * ShapeLocation_TransformOffsetScale) + Location
116 Обновляет Particle.PreviousPosition операцией += с (PositionOffsets[1] * ShapeLocation_TransformOffsetScale) + Location
```

<a id="sym-362217"></a>

## SolveVelocitiesAndForces_EvaluateNoise

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.ush, строка 51 · function

```
void SolveVelocitiesAndForces_EvaluateNoise(in FStatelessModule_SolveVelocitiesAndForces ModuleData,float Lifetime,float NormalizedAge,float Age,float3 NoiseFieldOffset,inout float3 Position)
```

AST · строки 51–74

```
53 Объявляет — const float3 SamplePosition = (Position + NoiseFieldOffset) * SolveVelocitiesAndForces_NoiseFrequency;
55 Объявляет — const float fRow = dot(abs(SamplePosition), float3(1.0f / 8.0f, 2.0f / 8.0f, 5.0f / 8.0f));
56 Объявляет — const uint RowA = uint(floor(abs(fRow))) & SolveVelocitiesAndForces_NoiseLUTRowMask;
57 Объявляет — const uint RowB = (RowA + 1) & SolveVelocitiesAndForces_NoiseLUTRowMask;
59 Объявляет — const float TotalDistance = Lifetime * SolveVelocitiesAndForces_NoiseStrength;
60 Объявляет — const float EndColumn = clamp(TotalDistance * SolveVelocitiesAndForces_NoiseLUTNormalize, 1.0f, float(SolveVelocitiesAndForces_NoiseLUTRowWidth - 1));
62 Объявляет — const float fColumn = NormalizedAge * EndColumn;
63 Объявляет — const uint iColumnA = min(floor(fColumn), SolveVelocitiesAndForces_NoiseLUTRowWidth - 1);
64 Объявляет — const uint iColumnB = min(iColumnA + 1, SolveVelocitiesAndForces_NoiseLUTRowWidth - 1);
66 Объявляет — const float3 ValueA0 = asfloat(SolveVelocitiesAndForces_NoiseLUT.Load3(((SolveVelocitiesAndForces_NoiseLUTRowWidth * RowA) + iColumnA) * 12));
67 Объявляет — const float3 ValueA1 = asfloat(SolveVelocitiesAndForces_NoiseLUT.Load3(((SolveVelocitiesAndForces_NoiseLUTRowWidth * RowB) + iColumnA) * 12));
68 Объявляет — const float3 ValueB0 = asfloat(SolveVelocitiesAndForces_NoiseLUT.Load3(((SolveVelocitiesAndForces_NoiseLUTRowWidth * RowA) + iColumnB) * 12));
69 Объявляет — const float3 ValueB1 = asfloat(SolveVelocitiesAndForces_NoiseLUT.Load3(((SolveVelocitiesAndForces_NoiseLUTRowWidth * RowB) + iColumnB) * 12));
70 Объявляет — const float3 ValueA = lerp(ValueA0, ValueA1, frac(fRow));
71 Объявляет — const float3 ValueB = lerp(ValueB0, ValueB1, frac(fRow));
73 Обновляет Position операцией += с lerp(ValueA, ValueB, frac(fColumn)) * TotalDistance / EndColumn
```

<a id="sym-362218"></a>

## SolveVelocitiesAndForces_IntegratePosition

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.ush, строка 76 · function

```
void SolveVelocitiesAndForces_IntegratePosition(in FStatelessModule_SolveVelocitiesAndForces ModuleData,float Age,inout float3 Position)
```

AST · строки 76–90

```
78 Если (ModuleData.Drag > 0.0001f)
80   Объявляет — const float3 TerminalVelocity = ModuleData.Acceleration * rcp(ModuleData.Drag) + ModuleData.Wind;
81   Объявляет — const float3 IntVelocity = ModuleData.Velocity - TerminalVelocity;
82   Объявляет — const float LambdaAge = (1.0f - exp(-(Age * ModuleData.Drag))) * rcp(ModuleData.Drag);
83   Обновляет Position операцией += с IntVelocity * LambdaAge + TerminalVelocity * Age
85 Иначе
88   Обновляет Position операцией += с Age * (ModuleData.Velocity + ModuleData.Wind) + 0.5f * ModuleData.Acceleration * Age * Age
```

<a id="sym-362219"></a>

## SolveVelocitiesAndForces_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.ush, строка 92 · function

```
void SolveVelocitiesAndForces_Simulate(inout FStatelessParticle Particle)
```

AST · строки 92–154

```
95 Объявляет — FStatelessModule_SolveVelocitiesAndForces ModuleData;
96 Записывает в ModuleData.Mass значение RandomScaleBiasFloat(0, SolveVelocitiesAndForces_MassScale, SolveVelocitiesAndForces_MassBias)
97 Записывает в ModuleData.Drag значение RandomScaleBiasFloat(1, SolveVelocitiesAndForces_DragScale, SolveVelocitiesAndForces_DragBias)
98 Записывает в ModuleData.Velocity значение RandomScaleBiasFloat(2, SolveVelocitiesAndForces_VelocityScale, SolveVelocitiesAndForces_VelocityBias)
99 Записывает в ModuleData.Wind значение RandomScaleBiasFloat(3, SolveVelocitiesAndForces_WindScale, SolveVelocitiesAndForces_WindBias)
100 Объявляет — const float MassFactor = rcp(max(ModuleData.Mass, UE_KINDA_SMALL_NUMBER));
101 Записывает в ModuleData.Acceleration значение MassFactor * RandomScaleBiasFloat(4, SolveVelocitiesAndForces_AccelerationScale, SolveVelocitiesAndForces_AccelerationBias)
102 Обновляет ModuleData.Acceleration операцией += с RandomScaleBiasFloat(41, SolveVelocitiesAndForces_GravityScale, SolveVelocitiesAndForces_GravityBias)
104 Если ( SolveVelocitiesAndForces_ConeVelocityEnabled != 0 )
106   Объявляет — const float ConeAngle = RandomScaleBiasFloat(5, SolveVelocitiesAndForces_ConeAngleScale, SolveVelocitiesAndForces_ConeAngleBias);
107   Объявляет — const float ConeRotation = RandomFloat(6) * UE_TWO_PI;
109   Объявляет — float2 scAng = SinCos(ConeAngle);
110   Объявляет — float2 scRot = SinCos(ConeRotation);
111   Объявляет — const float3 Direction = float3(scRot.x * scAng.x, scRot.y * scAng.x, scAng.y);
113   Объявляет — float VelocityScale = RandomScaleBiasFloat(7, SolveVelocitiesAndForces_ConeVelocityScale, SolveVelocitiesAndForces_ConeVelocityBias);
114   Если ( SolveVelocitiesAndForces_ConeVelocityFalloff > 0.0f )
116     Объявляет — const float pf = pow(saturate(scAng.y), SolveVelocitiesAndForces_ConeVelocityFalloff * 10.0f);
117     Обновляет VelocityScale операцией *= с lerp(1.0f, pf, SolveVelocitiesAndForces_ConeVelocityFalloff)
120   Обновляет ModuleData.Velocity операцией += с RotateVectorByQuat(Direction, SolveVelocitiesAndForces_ConeQuat) * VelocityScale
123 Если ( SolveVelocitiesAndForces_PointVelocityEnabled != 0 )
125   Объявляет — const float3 FallbackDir = RandomUnitFloat3(8);
126   Объявляет — const float3 Delta = Particle.Position - SolveVelocitiesAndForces_PointOrigin;
127   Объявляет — const float3 Dir = SafeNormalize(Delta, FallbackDir);
129   Объявляет — const float VelocityScale = RandomScaleBiasFloat(9, SolveVelocitiesAndForces_PointVelocityScale, SolveVelocitiesAndForces_PointVelocityBias);
131   Обновляет ModuleData.Velocity операцией += с Dir * VelocityScale
134 Если ( SolveVelocitiesAndForces_NoiseEnabled != 0 )
136   Объявляет — const float3 NosieFieldBias = RandomScaleBiasFloat(10, SolveVelocitiesAndForces_NoiseFieldOffsetScale, SolveVelocitiesAndForces_NoiseFieldOffsetBias);
137   Вызывает SolveVelocitiesAndForces_EvaluateNoise(ModuleData, Particle.Lifetime, Particle.NormalizedAge, Particle.Age, NosieFieldBias, Particle.Position)
138   Вызывает SolveVelocitiesAndForces_EvaluateNoise(ModuleData, Particle.Lifetime, Particle.PreviousNormalizedAge, Particle.PreviousAge, NosieFieldBias, Particle.PreviousPosition)
143 Обновляет ModuleData.Velocity операцией *= с SolveVelocitiesAndForces_OwnerVelocityScale
144 Обновляет ModuleData.Wind операцией *= с SolveVelocitiesAndForces_OwnerAccelerationScale
145 Обновляет ModuleData.Acceleration операцией *= с SolveVelocitiesAndForces_OwnerAccelerationScale
149 Вызывает SolveVelocitiesAndForces_IntegratePosition(ModuleData, max(Particle.Age, UE_KINDA_SMALL_NUMBER), Particle.Position)
150 Вызывает SolveVelocitiesAndForces_IntegratePosition(ModuleData, Particle.PreviousAge, Particle.PreviousPosition)
152 Записывает в Particle.Velocity значение (Particle.Position - Particle.PreviousPosition) * Particle.InvDeltaTime
153 Записывает в Particle.PreviousVelocity значение Particle.Velocity
```

<a id="sym-362220"></a>

## SpriteFacingAndAlignment_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.ush, строка 6 · function

```
void SpriteFacingAndAlignment_Simulate(inout FStatelessParticle Particle)
```

AST · строки 6–13

```
8 Записывает в Particle.SpriteFacing значение SpriteFacingAndAlignment_SpriteFacing
9 Записывает в Particle.SpriteAlignment значение SpriteFacingAndAlignment_SpriteAlignment
11 Записывает в Particle.PreviousSpriteFacing значение SpriteFacingAndAlignment_SpriteFacing
12 Записывает в Particle.PreviousSpriteAlignment значение SpriteFacingAndAlignment_SpriteAlignment
```

<a id="sym-362221"></a>

## SpriteRotationRate_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.ush, строка 8 · function

```
void SpriteRotationRate_Simulate(inout FStatelessParticle Particle)
```

AST · строки 8–21

```
10 Если (SpriteRotationRate_Enabled == 0)
12   Завершает вызов без значения
15 Объявляет — const float RotationRate = RandomScaleBiasFloat(0, SpriteRotationRate_Scale, SpriteRotationRate_Bias);
16 Объявляет — const float MultiplyRate = SampleCurveFloat(SpriteRotationRate_RateScaleParameters, Particle.NormalizedAge);
17 Объявляет — const float PreviousMultiplyRate = SampleCurveFloat(SpriteRotationRate_RateScaleParameters, Particle.PreviousNormalizedAge);
19 Обновляет Particle.SpriteRotation операцией += с Particle.Lifetime * RotationRate * MultiplyRate
20 Обновляет Particle.PreviousSpriteRotation операцией += с Particle.Lifetime * RotationRate * PreviousMultiplyRate
```

<a id="sym-362222"></a>

## SubUVAnimation_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.ush, строка 12 · function

```
void SubUVAnimation_Simulate(inout FStatelessParticle Particle)
```

AST · строки 12–28

```
14 Объявляет — const uint SeedOffset = uint(Particle.Age * SubUVAnimation_InitialFrameRateChange);
15 Объявляет — float Frame = RandomFloat(SeedOffset) * SubUVAnimation_InitialFrameScale + SubUVAnimation_InitialFrameBias;
17 Если ( SubUVAnimation_Mode == 1 )
19   Объявляет — const float Interp = Particle.Age * SubUVAnimation_RateScale;
20   Записывает в Frame значение frac(Frame + SubUVAnimation_AnimFrameStart + (Interp * SubUVAnimation_AnimFrameRange))
22 Иначе
22   Если ( SubUVAnimation_Mode == 2 )
24     Объявляет — const float Interp = Particle.NormalizedAge * SubUVAnimation_RateScale;
25     Записывает в Frame значение saturate(Frame + SubUVAnimation_AnimFrameStart + (Interp * SubUVAnimation_AnimFrameRange))
27 Записывает в Particle.SubImageIndex значение Frame * SubUVAnimation_NumFrames
```

<a id="sym-362223"></a>

## IsValidComponent

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 23 · function

```
bool IsValidComponent(int ComponentOffset)
```

Результат определяет оператор != для левого операнда ComponentOffset и правого операнда INVALID_COMPONENT.

AST · строки 23–26

```
25 Возвращает ComponentOffset != INVALID_COMPONENT
```

<a id="sym-362224"></a>

## GetToSimulationRotation

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 37 · function

```
float4 GetToSimulationRotation(int SourceSpace)
```

Возвращает результат индексирования Common_ToSimulationRotations значением SourceSpace. Проверка допустимости индекса внутри оператора [] зависит от типа Common_ToSimulationRotations.

AST · строки 37–40

```
39 Возвращает Common_ToSimulationRotations[SourceSpace]
```

<a id="sym-362225"></a>

## SinCos

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 44 · function

```
float2 SinCos(float v)
```

AST · строки 44–49

```
46 Объявляет — float2 sc;
47 Вызывает sincos(v, sc.x, sc.y)
48 Возвращает sc
```

<a id="sym-362226"></a>

## SafeNormalize

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 51 · function

```
float2 SafeNormalize(float2 v,float2 Fallback)
```

AST · строки 51–55

```
53 Объявляет — const float l2 = length2(v);
54 Возвращает l2 < UE_KINDA_SMALL_NUMBER ? Fallback : v * rsqrt(l2)
```

<a id="sym-362227"></a>

## SafeNormalize

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 57 · function

```
float2 SafeNormalize(float2 v)
```

AST · строки 57–60

```
59 Возвращает SafeNormalize(v, float2(1.0f, 0.0f))
```

<a id="sym-362228"></a>

## SafeNormalize

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 62 · function

```
float3 SafeNormalize(float3 v,float3 Fallback)
```

AST · строки 62–66

```
64 Объявляет — const float l2 = length2(v);
65 Возвращает l2 < UE_KINDA_SMALL_NUMBER ? Fallback : v * rsqrt(l2)
```

<a id="sym-362229"></a>

## SafeNormalize

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 68 · function

```
float3 SafeNormalize(float3 v)
```

AST · строки 68–71

```
70 Возвращает SafeNormalize(v, float3(1.0f, 0.0f, 0.0f))
```

<a id="sym-362230"></a>

## RandomUInt4

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 75 · function

```
uint4 RandomUInt4(uint RandomSeedOffset)
```

AST · строки 75–79

```
77 Объявляет — uint4 RandomSeed = FNiagaraStatelessDefinitions::OffsetRandomSeedForCall(GRandomSeedInternal, RandomSeedOffset);
78 Возвращает Rand4DPCG32(RandomSeed)
```

<a id="sym-362231"></a>

## RandomUInt

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 80 · function

```
uint RandomUInt(uint RandomSeedOffset)
```

AST · строки 80–80

```
80 Возвращает RandomUInt4(RandomSeedOffset).x
```

<a id="sym-362232"></a>

## RandomUInt2

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 81 · function

```
uint2 RandomUInt2(uint RandomSeedOffset)
```

AST · строки 81–81

```
81 Возвращает RandomUInt4(RandomSeedOffset).xy
```

<a id="sym-362233"></a>

## RandomUInt3

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 82 · function

```
uint3 RandomUInt3(uint RandomSeedOffset)
```

AST · строки 82–82

```
82 Возвращает RandomUInt4(RandomSeedOffset).xyz
```

<a id="sym-362234"></a>

## RandomFloat4

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 84 · function

```
float4 RandomFloat4(uint RandomSeedOffset)
```

AST · строки 84–88

```
86 Объявляет — uint4 v = RandomUInt4(RandomSeedOffset);
87 Возвращает float4((v >> 8) & 0x00ffffff) / 16777216.0
```

<a id="sym-362235"></a>

## RandomFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 89 · function

```
float RandomFloat(uint RandomSeedOffset)
```

AST · строки 89–89

```
89 Возвращает RandomFloat4(RandomSeedOffset).x
```

<a id="sym-362236"></a>

## RandomFloat2

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 90 · function

```
float2 RandomFloat2(uint RandomSeedOffset)
```

AST · строки 90–90

```
90 Возвращает RandomFloat4(RandomSeedOffset).xy
```

<a id="sym-362237"></a>

## RandomFloat3

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 91 · function

```
float3 RandomFloat3(uint RandomSeedOffset)
```

AST · строки 91–91

```
91 Возвращает RandomFloat4(RandomSeedOffset).xyz
```

<a id="sym-362238"></a>

## RandomRangeFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 93 · function

```
float RandomRangeFloat(uint RandomSeedOffset,float Min,float Max)
```

AST · строки 93–93

```
93 Возвращает (RandomFloat(RandomSeedOffset) * (Max - Min)) + Min
```

<a id="sym-362239"></a>

## RandomRangeFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 94 · function

```
float2 RandomRangeFloat(uint RandomSeedOffset,float2 Min,float2 Max)
```

AST · строки 94–94

```
94 Возвращает (RandomFloat2(RandomSeedOffset) * (Max - Min)) + Min
```

<a id="sym-362240"></a>

## RandomRangeFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 95 · function

```
float3 RandomRangeFloat(uint RandomSeedOffset,float3 Min,float3 Max)
```

AST · строки 95–95

```
95 Возвращает (RandomFloat3(RandomSeedOffset) * (Max - Min)) + Min
```

<a id="sym-362241"></a>

## RandomRangeFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 96 · function

```
float4 RandomRangeFloat(uint RandomSeedOffset,float4 Min,float4 Max)
```

AST · строки 96–96

```
96 Возвращает (RandomFloat4(RandomSeedOffset) * (Max - Min)) + Min
```

<a id="sym-362242"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 98 · function

```
float RandomScaleBiasFloat(uint RandomSeedOffset,float Scale,float Bias)
```

AST · строки 98–98

```
98 Возвращает (RandomFloat(RandomSeedOffset) * Scale) + Bias
```

<a id="sym-362243"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 99 · function

```
float2 RandomScaleBiasFloat(uint RandomSeedOffset,float2 Scale,float2 Bias)
```

AST · строки 99–99

```
99 Возвращает (RandomFloat2(RandomSeedOffset) * Scale) + Bias
```

<a id="sym-362244"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 100 · function

```
float3 RandomScaleBiasFloat(uint RandomSeedOffset,float3 Scale,float3 Bias)
```

AST · строки 100–100

```
100 Возвращает (RandomFloat3(RandomSeedOffset) * Scale) + Bias
```

<a id="sym-362245"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 101 · function

```
float4 RandomScaleBiasFloat(uint RandomSeedOffset,float4 Scale,float4 Bias)
```

AST · строки 101–101

```
101 Возвращает (RandomFloat4(RandomSeedOffset) * Scale) + Bias
```

<a id="sym-362246"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 103 · function

```
float RandomScaleBiasFloat(uint RandomSeedOffset,float Scale,float Bias,bool bUniform)
```

AST · строки 103–103

```
103 Возвращает (RandomFloat(RandomSeedOffset) * Scale) + Bias
```

<a id="sym-362247"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 104 · function

```
float2 RandomScaleBiasFloat(uint RandomSeedOffset,float2 Scale,float2 Bias,bool bUniform)
```

AST · строки 104–104

```
104 Объявляет — float2 Random = (RandomFloat2(RandomSeedOffset) * Scale) + Bias;
104 Возвращает bUniform ? Random.xx : Random
```

<a id="sym-362248"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 105 · function

```
float3 RandomScaleBiasFloat(uint RandomSeedOffset,float3 Scale,float3 Bias,bool bUniform)
```

AST · строки 105–105

```
105 Объявляет — float3 Random = (RandomFloat3(RandomSeedOffset) * Scale) + Bias;
105 Возвращает bUniform ? Random.xxx : Random
```

<a id="sym-362249"></a>

## RandomScaleBiasFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 106 · function

```
float4 RandomScaleBiasFloat(uint RandomSeedOffset,float4 Scale,float4 Bias,bool bUniform)
```

AST · строки 106–106

```
106 Объявляет — float4 Random = (RandomFloat4(RandomSeedOffset) * Scale) + Bias;
106 Возвращает bUniform ? Random.xxxx : Random
```

<a id="sym-362250"></a>

## RandomUnitFloat2

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 108 · function

```
float2 RandomUnitFloat2(uint RandomSeedOffset)
```

AST · строки 108–108

```
108 Возвращает SafeNormalize(RandomFloat2(RandomSeedOffset) - 0.5f)
```

<a id="sym-362251"></a>

## RandomUnitFloat3

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 109 · function

```
float3 RandomUnitFloat3(uint RandomSeedOffset)
```

AST · строки 109–109

```
109 Возвращает SafeNormalize(RandomFloat3(RandomSeedOffset) - 0.5f)
```

<a id="sym-362252"></a>

## GetStaticUInt

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 111 · function

```
uint GetStaticUInt(int BaseOffset,int Element)
```

AST · строки 111–111

```
111 Возвращает asuint (Common_StaticDataBuffer.Load ((BaseOffset + Element) * 4))
```

<a id="sym-362253"></a>

## GetStaticInt

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 112 · function

```
int GetStaticInt(int BaseOffset,int Element)
```

AST · строки 112–112

```
112 Возвращает asint (Common_StaticDataBuffer.Load ((BaseOffset + Element) * 4))
```

<a id="sym-362254"></a>

## GetStaticFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 113 · function

```
float GetStaticFloat(int BaseOffset,int Element)
```

AST · строки 113–113

```
113 Возвращает asfloat(Common_StaticDataBuffer.Load ((BaseOffset + Element) * 4))
```

<a id="sym-362255"></a>

## GetStaticFloat2

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 114 · function

```
float2 GetStaticFloat2(int BaseOffset,int Element)
```

AST · строки 114–114

```
114 Возвращает asfloat(Common_StaticDataBuffer.Load2((BaseOffset + Element*2) * 4))
```

<a id="sym-362256"></a>

## GetStaticFloat3

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 115 · function

```
float3 GetStaticFloat3(int BaseOffset,int Element)
```

AST · строки 115–115

```
115 Возвращает asfloat(Common_StaticDataBuffer.Load3((BaseOffset + Element*3) * 4))
```

<a id="sym-362257"></a>

## GetStaticFloat4

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 116 · function

```
float4 GetStaticFloat4(int BaseOffset,int Element)
```

AST · строки 116–116

```
116 Возвращает asfloat(Common_StaticDataBuffer.Load4((BaseOffset + Element*4) * 4))
```

<a id="sym-362258"></a>

## GetParameterBufferUint

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 118 · function

```
uint GetParameterBufferUint(int BaseOffset,int Element)
```

AST · строки 118–118

```
118 Возвращает asuint (Common_DynamicDataBuffer.Load ((BaseOffset + Element) * 4))
```

<a id="sym-362259"></a>

## GetParameterBufferInt

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 119 · function

```
int GetParameterBufferInt(int BaseOffset,int Element)
```

AST · строки 119–119

```
119 Возвращает asint (Common_DynamicDataBuffer.Load ((BaseOffset + Element) * 4))
```

<a id="sym-362260"></a>

## GetParameterBufferFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 120 · function

```
float GetParameterBufferFloat(int BaseOffset,int Element)
```

AST · строки 120–120

```
120 Возвращает asfloat(Common_DynamicDataBuffer.Load ((BaseOffset + Element) * 4))
```

<a id="sym-362261"></a>

## GetParameterBufferFloat2

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 121 · function

```
float2 GetParameterBufferFloat2(int BaseOffset,int Element)
```

AST · строки 121–121

```
121 Возвращает asfloat(Common_DynamicDataBuffer.Load2((BaseOffset + Element*2) * 4))
```

<a id="sym-362262"></a>

## GetParameterBufferFloat3

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 122 · function

```
float3 GetParameterBufferFloat3(int BaseOffset,int Element)
```

AST · строки 122–122

```
122 Возвращает asfloat(Common_DynamicDataBuffer.Load3((BaseOffset + Element*3) * 4))
```

<a id="sym-362263"></a>

## GetParameterBufferFloat4

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 123 · function

```
float4 GetParameterBufferFloat4(int BaseOffset,int Element)
```

AST · строки 123–123

```
123 Возвращает asfloat(Common_DynamicDataBuffer.Load4((BaseOffset + Element*4) * 4))
```

<a id="sym-362264"></a>

## GetParameterBufferUint

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 125 · function

```
uint GetParameterBufferUint(int BaseOffset,int Element,uint DefaultValue)
```

AST · строки 125–125

```
125 Если ( BaseOffset >= 0 )
125   Возвращает asuint (Common_DynamicDataBuffer.Load ((BaseOffset + Element) * 4))
125 Возвращает DefaultValue
```

<a id="sym-362265"></a>

## GetParameterBufferInt

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 126 · function

```
int GetParameterBufferInt(int BaseOffset,int Element,int DefaultValue)
```

AST · строки 126–126

```
126 Если ( BaseOffset >= 0 )
126   Возвращает asint (Common_DynamicDataBuffer.Load ((BaseOffset + Element) * 4))
126 Возвращает DefaultValue
```

<a id="sym-362266"></a>

## GetParameterBufferFloat

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 127 · function

```
float GetParameterBufferFloat(int BaseOffset,int Element,float DefaultValue)
```

AST · строки 127–127

```
127 Если ( BaseOffset >= 0 )
127   Возвращает asfloat(Common_DynamicDataBuffer.Load ((BaseOffset + Element) * 4))
127 Возвращает DefaultValue
```

<a id="sym-362267"></a>

## GetParameterBufferFloat2

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 128 · function

```
float2 GetParameterBufferFloat2(int BaseOffset,int Element,float2 DefaultValue)
```

AST · строки 128–128

```
128 Если ( BaseOffset >= 0 )
128   Возвращает asfloat(Common_DynamicDataBuffer.Load2((BaseOffset + Element*2) * 4))
128 Возвращает DefaultValue
```

<a id="sym-362268"></a>

## GetParameterBufferFloat3

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 129 · function

```
float3 GetParameterBufferFloat3(int BaseOffset,int Element,float3 DefaultValue)
```

AST · строки 129–129

```
129 Если ( BaseOffset >= 0 )
129   Возвращает asfloat(Common_DynamicDataBuffer.Load3((BaseOffset + Element*3) * 4))
129 Возвращает DefaultValue
```

<a id="sym-362269"></a>

## GetParameterBufferFloat4

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 130 · function

```
float4 GetParameterBufferFloat4(int BaseOffset,int Element,float4 DefaultValue)
```

AST · строки 130–130

```
130 Если ( BaseOffset >= 0 )
130   Возвращает asfloat(Common_DynamicDataBuffer.Load4((BaseOffset + Element*4) * 4))
130 Возвращает DefaultValue
```

<a id="sym-362270"></a>

## StatelessLerp

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 132 · function

```
float StatelessLerp(float lhs,float rhs,float u,bool bUniform)
```

Возвращает результат lerp с аргументами lhs, rhs, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает lerp(lhs, rhs, u)
```

<a id="sym-362271"></a>

## StatelessLerp

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 133 · function

```
float2 StatelessLerp(float2 lhs,float2 rhs,float2 u,bool bUniform)
```

Возвращает результат lerp с аргументами lhs, rhs, bUniform ? u.xx : u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает lerp(lhs, rhs, bUniform ? u.xx : u)
```

<a id="sym-362272"></a>

## StatelessLerp

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 134 · function

```
float3 StatelessLerp(float3 lhs,float3 rhs,float3 u,bool bUniform)
```

Возвращает результат lerp с аргументами lhs, rhs, bUniform ? u.xxx : u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает lerp(lhs, rhs, bUniform ? u.xxx : u)
```

<a id="sym-362273"></a>

## StatelessLerp

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 135 · function

```
float4 StatelessLerp(float4 lhs,float4 rhs,float4 u,bool bUniform)
```

Возвращает результат lerp с аргументами lhs, rhs, bUniform ? u.xxxx : u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает lerp(lhs, rhs, bUniform ? u.xxxx : u)
```

<a id="sym-362274"></a>

## GetComponentOffset

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 137 · function

```
uint GetComponentOffset(uint OutputIndex,int ComponentOffset)
```

AST · строки 137–140

```
139 Возвращает ComponentOffset * Common_OutputBufferStride + OutputIndex
```

<a id="sym-362275"></a>

## OutputComponentData

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 142 · function

```
void OutputComponentData(uint OutputIndex,int ComponentOffset,float Value)
```

AST · строки 142–148

```
144 Если (IsValidComponent(ComponentOffset))
146   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset)] значение Value
```

<a id="sym-362276"></a>

## OutputComponentData

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 150 · function

```
void OutputComponentData(uint OutputIndex,int ComponentOffset,float2 Value)
```

AST · строки 150–157

```
152 Если (IsValidComponent(ComponentOffset))
154   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 0)] значение Value.x
155   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 1)] значение Value.y
```

<a id="sym-362277"></a>

## OutputComponentData

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 159 · function

```
void OutputComponentData(uint OutputIndex,int ComponentOffset,float3 Value)
```

AST · строки 159–167

```
161 Если (IsValidComponent(ComponentOffset))
163   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 0)] значение Value.x
164   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 1)] значение Value.y
165   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 2)] значение Value.z
```

<a id="sym-362278"></a>

## OutputComponentData

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 169 · function

```
void OutputComponentData(uint OutputIndex,int ComponentOffset,float4 Value)
```

AST · строки 169–178

```
171 Если (IsValidComponent(ComponentOffset))
173   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 0)] значение Value.x
174   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 1)] значение Value.y
175   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 2)] значение Value.z
176   Записывает в Common_FloatOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset + 3)] значение Value.w
```

<a id="sym-362279"></a>

## OutputComponentData

Plugins/FX/Niagara/Shaders/Private/Stateless/NiagaraStatelessCommon.ush, строка 180 · function

```
void OutputComponentData(uint OutputIndex,int ComponentOffset,int Value)
```

AST · строки 180–186

```
182 Если (IsValidComponent(ComponentOffset))
184   Записывает в Common_IntOutputBuffer[GetComponentOffset(OutputIndex, ComponentOffset)] значение Value
```

<a id="sym-362280"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 13 · prototype

```
DECLARE_SCALAR_ARRAY(uint,SpawnInfo_NumActive,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362281"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 14 · prototype

```
DECLARE_SCALAR_ARRAY(uint,SpawnInfo_ParticleOffset,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362282"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 15 · prototype

```
DECLARE_SCALAR_ARRAY(uint,SpawnInfo_UniqueOffset,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362283"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 16 · prototype

```
DECLARE_SCALAR_ARRAY(float,SpawnInfo_Time,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362284"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 17 · prototype

```
DECLARE_SCALAR_ARRAY(float,SpawnInfo_Rate,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362285"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 18 · prototype

```
DECLARE_SCALAR_ARRAY(float,SpawnInfo_Probability,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362286"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 19 · prototype

```
DECLARE_SCALAR_ARRAY(float,SpawnInfo_LifetimeScale,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362287"></a>

## DECLARE_SCALAR_ARRAY

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PostModules.ush, строка 20 · prototype

```
DECLARE_SCALAR_ARRAY(float,SpawnInfo_LifetimeBias,NIAGARA_MAX_GPU_SPAWN_INFOS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-362288"></a>

## Null_Simulate

Plugins/FX/Niagara/Shaders/Private/Stateless/Template/GenerateCS_PreModules.ush, строка 43 · function

```
PARTICLE_ATTRIBUTES void Null_Simulate(inout FStatelessParticle Particle)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-362289"></a>

## FNiagaraStatelessBuiltDistribution::IsValid

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 55 · function

```
bool FNiagaraStatelessBuiltDistribution::IsValid(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 55–55

```
55 Возвращает BuiltData[2] != 0
```

<a id="sym-362290"></a>

## FNiagaraStatelessBuiltDistribution::IsUniformRandomEnabled

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 57 · function

```
bool FNiagaraStatelessBuiltDistribution::IsUniformRandomEnabled(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 57–57

```
57 Возвращает (BuiltData[0] & EFlags::UniformRandom) != 0
```

<a id="sym-362291"></a>

## FNiagaraStatelessBuiltDistribution::IsAddressModeWrap

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 58 · function

```
bool FNiagaraStatelessBuiltDistribution::IsAddressModeWrap(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 58–58

```
58 Возвращает (BuiltData[0] & EFlags::AddressModeWrap) != 0
```

<a id="sym-362292"></a>

## FNiagaraStatelessBuiltDistribution::IsInterpolationModeLinear

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 59 · function

```
bool FNiagaraStatelessBuiltDistribution::IsInterpolationModeLinear(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 59–59

```
59 Возвращает (BuiltData[0] & EFlags::InterpolationModeLinear) != 0
```

<a id="sym-362293"></a>

## FNiagaraStatelessBuiltDistribution::IsBufferReadModeStatic

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 60 · function

```
bool FNiagaraStatelessBuiltDistribution::IsBufferReadModeStatic(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 60–60

```
60 Возвращает (BuiltData[0] & EFlags::BufferReadModeStatic) != 0
```

<a id="sym-362294"></a>

## FNiagaraStatelessBuiltDistribution::IsLookupValueModeRandom

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 61 · function

```
bool FNiagaraStatelessBuiltDistribution::IsLookupValueModeRandom(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 61–61

```
61 Объявляет — const uint Mask = EFlags::LookupValueModeMask << EFlags::LookupValueModeShift;
61 Возвращает (BuiltData[0] & Mask) == Mask
```

<a id="sym-362295"></a>

## FNiagaraStatelessBuiltDistribution::GetBufferOffset

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 63 · function

```
uint FNiagaraStatelessBuiltDistribution::GetBufferOffset(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 63–63

```
63 Возвращает (BuiltData[0] >> EFlags::BufferOffsetShift) & EFlags::BufferOffsetMask
```

<a id="sym-362296"></a>

## FNiagaraStatelessBuiltDistribution::GetTableLength

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 64 · function

```
uint FNiagaraStatelessBuiltDistribution::GetTableLength(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 64–64

```
64 Возвращает (BuiltData[0] >> EFlags::TableLengthShift) & EFlags::TableLengthMask
```

<a id="sym-362297"></a>

## FNiagaraStatelessBuiltDistribution::GetLookupValueMode

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 65 · function

```
uint FNiagaraStatelessBuiltDistribution::GetLookupValueMode(FNiagaraStatelessBuiltDistributionTypeIn BuiltData)
```

AST · строки 65–65

```
65 Возвращает (BuiltData[0] >> EFlags::LookupValueModeShift) & EFlags::LookupValueModeMask
```

<a id="sym-362298"></a>

## FNiagaraStatelessBuiltDistribution::ConvertRandomToLookup

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 67 · function

```
void FNiagaraStatelessBuiltDistribution::ConvertRandomToLookup(FNiagaraStatelessBuiltDistributionTypeIn BuiltData,float Random,UEOutParam (uint)OutIndexA,UEOutParam (uint)OutIndexB,UEOutParam (float)OutInterp)
```

AST · строки 67–83

```
69 Объявляет — const uint TableLength = GetTableLength(BuiltData);
70 Объявляет — const bool bInterpolate = IsInterpolationModeLinear(BuiltData);
71 Объявляет — const float Index = Random * float(TableLength);
72 Записывает в OutIndexA значение bInterpolate ? uint(Index) : UERoundToInt(Index)
73 Записывает в OutIndexB значение OutIndexA + 1
74 Записывает в OutInterp значение bInterpolate ? UEFrac(Index) : 0.0f
75 Если (IsAddressModeWrap(BuiltData))
77   Записывает в OutIndexB значение OutIndexB > TableLength ? 0 : OutIndexB
79 Иначе
81   Записывает в OutIndexB значение UEMin(OutIndexB, TableLength)
```

<a id="sym-362299"></a>

## FNiagaraStatelessBuiltDistribution::ConvertTimeToLookup

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 85 · function

```
void FNiagaraStatelessBuiltDistribution::ConvertTimeToLookup(FNiagaraStatelessBuiltDistributionTypeIn BuiltData,float Time,UEOutParam (uint)OutIndexA,UEOutParam (uint)OutIndexB,UEOutParam (float)OutInterp)
```

AST · строки 85–106

```
87 Объявляет — const float TimeBias = UEAsFloat(BuiltData[1]);
88 Объявляет — const float TimeScale = UEAsFloat(BuiltData[2]);
89 Объявляет — const uint TableLength = GetTableLength(BuiltData);
90 Объявляет — const bool bInterpolate = IsInterpolationModeLinear(BuiltData);
91 Записывает в Time значение UEMax((Time - TimeBias) * TimeScale, 0.0f)
93 Записывает в OutIndexA значение bInterpolate ? uint(Time) : UERoundToInt(Time)
94 Записывает в OutIndexB значение OutIndexA + 1
95 Если (IsAddressModeWrap(BuiltData))
97   Записывает в OutIndexA значение OutIndexA % (TableLength + 1)
98   Записывает в OutIndexB значение OutIndexB > TableLength ? 0 : OutIndexB
100 Иначе
102   Записывает в OutIndexA значение UEMin(OutIndexA, TableLength)
103   Записывает в OutIndexB значение UEMin(OutIndexB, TableLength)
105 Записывает в OutInterp значение bInterpolate ? UEFrac(Time) : 0.0f
```

<a id="sym-362300"></a>

## FNiagaraStatelessBuiltDistribution::GetDefault

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 109 · function

```
FNiagaraStatelessBuiltDistributionType FNiagaraStatelessBuiltDistribution::GetDefault()
```

AST · строки 109–109

```
109 Возвращает FNiagaraStatelessBuiltDistributionType::ZeroValue
```

<a id="sym-362301"></a>

## FNiagaraStatelessBuiltDistribution::SetInterpolationMode

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 111 · function

```
void FNiagaraStatelessBuiltDistribution::SetInterpolationMode(FNiagaraStatelessBuiltDistributionType & BuiltData,bool bLinearInterpolation)
```

AST · строки 111–115

```
113 Обновляет BuiltData[0] операцией &= с ~EFlags::InterpolationModeLinear
114 Обновляет BuiltData[0] операцией |= с bLinearInterpolation ? EFlags::InterpolationModeLinear : 0
```

<a id="sym-362302"></a>

## FNiagaraStatelessBuiltDistribution::SetAddressMode

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 117 · function

```
void FNiagaraStatelessBuiltDistribution::SetAddressMode(FNiagaraStatelessBuiltDistributionType & BuiltData,bool bClampAddress)
```

AST · строки 117–121

```
119 Обновляет BuiltData[0] операцией &= с ~EFlags::AddressModeWrap
120 Обновляет BuiltData[0] операцией |= с bClampAddress ? 0 : EFlags::AddressModeWrap
```

<a id="sym-362303"></a>

## FNiagaraStatelessBuiltDistribution::SetBufferReadMode

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 123 · function

```
void FNiagaraStatelessBuiltDistribution::SetBufferReadMode(FNiagaraStatelessBuiltDistributionType & BuiltData,bool bStaticBuffer)
```

AST · строки 123–127

```
125 Обновляет BuiltData[0] операцией &= с ~EFlags::BufferReadModeStatic
126 Обновляет BuiltData[0] операцией |= с bStaticBuffer ? EFlags::BufferReadModeStatic : 0
```

<a id="sym-362304"></a>

## FNiagaraStatelessBuiltDistribution::SetLookupValueMode

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 129 · function

```
void FNiagaraStatelessBuiltDistribution::SetLookupValueMode(FNiagaraStatelessBuiltDistributionType & BuiltData,uint8 ValueMode)
```

AST · строки 129–141

```
131 Обновляет BuiltData[0] операцией &= с ~(EFlags::LookupValueModeMask << EFlags::LookupValueModeShift)
132 Если (ValueMode == 0xff)
134   Обновляет BuiltData[0] операцией |= с EFlags::LookupValueModeMask << EFlags::LookupValueModeShift
136 Иначе
138   Вызывает checkf(ValueMode <= EFlags::LookupValueModeMask - 1, TEXT("ValueMode (%d) is out of range (0 - %d)"), ValueMode, EFlags::LookupValueModeMask - 1)
139   Обновляет BuiltData[0] операцией |= с ValueMode << EFlags::LookupValueModeShift
```

<a id="sym-362305"></a>

## FNiagaraStatelessBuiltDistribution::SetUniformRandom

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 143 · function

```
void FNiagaraStatelessBuiltDistribution::SetUniformRandom(FNiagaraStatelessBuiltDistributionType & BuiltData,bool bEnabled)
```

AST · строки 143–146

```
145 Записывает в BuiltData[0] значение (BuiltData[0] & ~EFlags::UniformRandom) | (bEnabled ? EFlags::UniformRandom : 0)
```

<a id="sym-362306"></a>

## FNiagaraStatelessBuiltDistribution::SetTimeScaleBias

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 148 · function

```
void FNiagaraStatelessBuiltDistribution::SetTimeScaleBias(FNiagaraStatelessBuiltDistributionType & BuiltData,float TimeScale,float TimeBias)
```

AST · строки 148–152

```
150 Записывает в reinterpret_cast<float&>(BuiltData[1]) значение TimeBias
151 Записывает в reinterpret_cast<float&>(BuiltData[2]) значение FMath::Max(TimeScale, UE_KINDA_SMALL_NUMBER)
```

<a id="sym-362307"></a>

## FNiagaraStatelessBuiltDistribution::SetLookupParameters

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 154 · function

```
void FNiagaraStatelessBuiltDistribution::SetLookupParameters(FNiagaraStatelessBuiltDistributionType & BuiltData,uint BufferOffset,uint TableLength)
```

AST · строки 154–166

```
156 Вызывает check(BufferOffset <= EFlags::BufferOffsetMask)
157 Вызывает check(TableLength > 0 && TableLength <= EFlags::TableLengthMask)
159 Обновляет BuiltData[0] операцией &= с ~(EFlags::BufferOffsetMask << EFlags::BufferOffsetShift)
160 Обновляет BuiltData[0] операцией |= с BufferOffset << EFlags::BufferOffsetShift
162 Обновляет BuiltData[0] операцией &= с ~(EFlags::TableLengthMask << EFlags::TableLengthShift)
163 Обновляет BuiltData[0] операцией |= с (TableLength - 1) << EFlags::TableLengthShift
165 Вызывает SetTimeScaleBias(BuiltData, float(TableLength - 1), 0.0f)
```

<a id="sym-362308"></a>

## FNiagaraStatelessBuiltDistribution::SetLookupParameters

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessBuiltDistribution.h, строка 168 · function

```
void FNiagaraStatelessBuiltDistribution::SetLookupParameters(FNiagaraStatelessBuiltDistributionType & BuiltData,uint BufferOffset,uint TableLength,float MinTime,float MaxTime)
```

AST · строки 168–178

```
170 Вызывает check(TableLength > 0)
172 Вызывает SetLookupParameters(BuiltData, BufferOffset, TableLength)
174 Объявляет — const uint TableLengthMinusOne = TableLength - 1;
175 Объявляет — const float TimeDuration = MaxTime - MinTime;
176 Объявляет — const float TimeScale = TableLengthMinusOne > 0 && TimeDuration > 0.0f ? float(TableLengthMinusOne) / TimeDuration : 0.0f;
177 Вызывает SetTimeScaleBias(BuiltData, TimeScale, MinTime)
```

<a id="sym-362309"></a>

## FNiagaraStatelessDefinitions::MakeRandomSeed

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessDefinitions.h, строка 12 · function

```
uint4 FNiagaraStatelessDefinitions::MakeRandomSeed(uint EmitterSeed,uint UniqueID,uint ModuleOffset,uint CallOffset)
```

Возвращает результат uint4 с аргументами 7123u + CallOffset, EmitterSeed, 3581u + UniqueID, 6405u + ModuleOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает uint4(7123u + CallOffset, EmitterSeed, 3581u + UniqueID, 6405u + ModuleOffset)
```

<a id="sym-362310"></a>

## FNiagaraStatelessDefinitions::OffsetRandomSeedForCall

Plugins/FX/Niagara/Shaders/Shared/NiagaraStatelessDefinitions.h, строка 13 · function

```
uint4 FNiagaraStatelessDefinitions::OffsetRandomSeedForCall(uint4 Seed,uint CallOffset)
```

AST · строки 13–13

```
13 Обновляет Seed[0] операцией += с CallOffset
13 Возвращает Seed
```

<a id="sym-362311"></a>

## FSkeletalMeshAccessorHelper::FSkeletalMeshAccessorHelper

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 25 · prototype

```
FSkeletalMeshAccessorHelper::FSkeletalMeshAccessorHelper()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-362312"></a>

## FSkeletalMeshAccessorHelper::~FSkeletalMeshAccessorHelper

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 26 · function

```
FSkeletalMeshAccessorHelper::~FSkeletalMeshAccessorHelper()
```

AST · строки 26–32

```
28 Если (SkinningData != nullptr)
30   Вызывает SkinningData->ExitRead()
```

<a id="sym-362313"></a>

## FSkeletalMeshAccessorHelper::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 34 · prototype

```
FSkeletalMeshAccessorHelper::UE_NONCOPYABLE(FSkeletalMeshAccessorHelper)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-362314"></a>

## FSkeletalMeshAccessorHelper::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 37 · function

```
void FSkeletalMeshAccessorHelper::Init(const FNDISkeletalMesh_InstanceData * InstData)
```

AST · строки 37–51

```
39 Записывает в Comp значение Cast<USkeletalMeshComponent>(InstData->WeakSceneComponent.Get())
40 Записывает в Mesh значение Cast<USkeletalMesh>(InstData->WeakSkinnedMesh.Get())
41 Записывает в LODData значение InstData->CachedLODData
42 Записывает в SkinWeightBuffer значение InstData->GetSkinWeights()
43 Записывает в IndexBuffer значение LODData ? LODData->MultiSizeIndexContainer.GetIndexBuffer() : nullptr
44 Записывает в SkinningData значение InstData->SkinningData.SkinningData.Get()
45 Записывает в Usage значение InstData->SkinningData.Usage
47 Если (SkinningData != nullptr)
49   Вызывает SkinningData->EnterRead()
```

<a id="sym-362315"></a>

## FSkeletalMeshAccessorHelper::AreBonesAccessible

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 53 · function

```
bool FSkeletalMeshAccessorHelper::AreBonesAccessible() const
```

Результат определяет оператор != для левого операнда Mesh и правого операнда nullptr.

AST · строки 53–56

```
55 Возвращает Mesh != nullptr
```

<a id="sym-362316"></a>

## FSkeletalMeshAccessorHelper::IsLODAccessible

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 58 · function

```
bool FSkeletalMeshAccessorHelper::IsLODAccessible() const
```

Результат определяет оператор != для левого операнда LODData и правого операнда nullptr.

AST · строки 58–61

```
60 Возвращает LODData != nullptr
```

<a id="sym-362317"></a>

## FSkeletalMeshAccessorHelper::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 76 · prototype

```
void FSkeletalMeshAccessorHelper::Init(const FNDISkeletalMesh_InstanceData * InstData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0363.md#sym-362314) · [вариант 2](symbols-0372.md#sym-371928) · [вариант 3](symbols-0372.md#sym-371929)

<a id="sym-362318"></a>

## FSkeletalMeshAccessorHelper::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 79 · prototype

```
void FSkeletalMeshAccessorHelper::Init(const FNDISkeletalMesh_InstanceData * InstData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0363.md#sym-362314) · [вариант 2](symbols-0372.md#sym-371928) · [вариант 3](symbols-0372.md#sym-371929)

<a id="sym-362319"></a>

## FSkinnedPositionAccessorHelper::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 86 · prototype

```
int32 FSkinnedPositionAccessorHelper::GetBoneCount(FSkeletalMeshAccessorHelper & Accessor,bool RequiresPrevious) const
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362320"></a>

## FSkinnedPositionAccessorHelper::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 87 · prototype

```
void FSkinnedPositionAccessorHelper::GetTriangleIndices(int32 Tri,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362321"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 88 · prototype

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions(FSkeletalMeshAccessorHelper & Accessor,int32 Tri,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2,FVector3f & OutPrev0,FVector3f & OutPrev1,FVector3f & OutPrev2,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362322"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 89 · prototype

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions(FSkeletalMeshAccessorHelper & Accessor,int32 Tri,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362323"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 90 · prototype

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362324"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 91 · prototype

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362325"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 92 · prototype

```
void FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362326"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 93 · prototype

```
void FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362327"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 94 · prototype

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362328"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 95 · prototype

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362329"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 96 · prototype

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362330"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 97 · prototype

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362331"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 98 · prototype

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBoneScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362332"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 99 · prototype

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362333"></a>

## FSkinnedPositionAccessorHelper::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 105 · function

```
int32 FSkinnedPositionAccessorHelper::GetBoneCount(FSkeletalMeshAccessorHelper & Accessor,bool RequiresPrevious) const
```

AST · строки 105–113

```
107 Если (const USkeletalMesh* Mesh = Accessor.Mesh)
109   Возвращает Mesh->GetRefSkeleton().GetNum()
112 Возвращает 0
```

<a id="sym-362334"></a>

## FSkinnedPositionAccessorHelper::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 115 · function

```
void FSkinnedPositionAccessorHelper::GetTriangleIndices(FSkeletalMeshAccessorHelper & Accessor,int32 Tri,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

AST · строки 115–118

```
117 Записывает в Idx0 значение Idx1 = Idx2 = -1
```

<a id="sym-362335"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 120 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 120–123

```
122 Записывает в OutPos0 значение OutPos1 = OutPos2 = FVector3f::ZeroVector
```

<a id="sym-362336"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 125 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 125–128

```
127 Записывает в OutPos0 значение OutPos1 = OutPos2 = FVector3f::ZeroVector
```

<a id="sym-362337"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 130 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 130–133

```
132 Возвращает FVector3f::ZeroVector
```

<a id="sym-362338"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 135 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 135–138

```
137 Возвращает FVector3f::ZeroVector
```

<a id="sym-362339"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 140 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 140–145

```
142 Записывает в OutTangentX значение FVector3f(1.0f, 0.0f, 0.0f)
143 Записывает в OutTangentY значение FVector3f(0.0f, 1.0f, 0.0f)
144 Записывает в OutTangentZ значение FVector3f(0.0f, 0.0f, 1.0f)
```

<a id="sym-362340"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 147 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 147–152

```
149 Записывает в OutTangentX значение FVector3f(1.0f, 0.0f, 0.0f)
150 Записывает в OutTangentY значение FVector3f(0.0f, 1.0f, 0.0f)
151 Записывает в OutTangentZ значение FVector3f(0.0f, 0.0f, 1.0f)
```

<a id="sym-362341"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 155 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 155–165

```
157 Объявляет — const int32 NumRealBones = Accessor.Mesh->GetRefSkeleton().GetRawBoneNum();
158 Если (BoneIndex < NumRealBones)
160   Возвращает (FVector3f)Accessor.Mesh->GetComposedRefPoseMatrix(BoneIndex).GetOrigin()
163 Объявляет — const FTransform& RefTransform = Accessor.Mesh->GetRefSkeleton().GetRefBonePose()[BoneIndex];
164 Возвращает (FVector3f)RefTransform.GetLocation()
```

<a id="sym-362342"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 167 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Возвращает результат GetSkinnedBonePosition с аргументами Accessor, BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GetSkinnedBonePosition(Accessor, BoneIndex)
```

<a id="sym-362343"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 172 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 172–182

```
174 Объявляет — const int32 NumRealBones = Accessor.Mesh->GetRefSkeleton().GetRawBoneNum();
175 Если (BoneIndex < NumRealBones)
177   Возвращает (FQuat4f)Accessor.Mesh->GetComposedRefPoseMatrix(BoneIndex).GetMatrixWithoutScale().ToQuat()
180 Объявляет — const FTransform& RefTransform = Accessor.Mesh->GetRefSkeleton().GetRefBonePose()[BoneIndex];
181 Возвращает (FQuat4f)RefTransform.GetRotation()
```

<a id="sym-362344"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 184 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Возвращает результат GetSkinnedBoneRotation с аргументами Accessor, BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает GetSkinnedBoneRotation(Accessor, BoneIndex)
```

<a id="sym-362345"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 189 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBoneScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 189–199

```
191 Объявляет — const int32 NumRealBones = Accessor.Mesh->GetRefSkeleton().GetRawBoneNum();
192 Если (BoneIndex < NumRealBones)
194   Возвращает (FVector3f)Accessor.Mesh->GetComposedRefPoseMatrix(BoneIndex).ExtractScaling()
197 Объявляет — const FTransform& RefTransform = Accessor.Mesh->GetRefSkeleton().GetRefBonePose()[BoneIndex];
198 Возвращает (FVector3f)RefTransform.GetScale3D()
```

<a id="sym-362346"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 201 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Возвращает результат GetSkinnedBoneScale с аргументами Accessor, BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает GetSkinnedBoneScale(Accessor, BoneIndex)
```

<a id="sym-362347"></a>

## FSkinnedPositionAccessorHelper::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 210 · function

```
int32 FSkinnedPositionAccessorHelper::GetBoneCount(FSkeletalMeshAccessorHelper & Accessor,bool RequiresPrevious) const
```

AST · строки 210–218

```
212 Если (const USkeletalMesh* Mesh = Accessor.Mesh)
214   Возвращает Mesh->GetRefSkeleton().GetNum()
217 Возвращает 0
```

<a id="sym-362348"></a>

## FSkinnedPositionAccessorHelper::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 220 · function

```
void FSkinnedPositionAccessorHelper::GetTriangleIndices(FSkeletalMeshAccessorHelper & Accessor,int32 Tri,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

AST · строки 220–227

```
222 Объявляет — const int32 BaseIndex = Tri * 3;
223 Вызывает check(BaseIndex + 2 < Accessor.IndexBuffer->Num())
224 Записывает в Idx0 значение Accessor.IndexBuffer->Get(BaseIndex)
225 Записывает в Idx1 значение Accessor.IndexBuffer->Get(BaseIndex + 1)
226 Записывает в Idx2 значение Accessor.IndexBuffer->Get(BaseIndex + 2)
```

<a id="sym-362349"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 229 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 229–234

```
231 Записывает в OutPos0 значение (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, Idx0)
232 Записывает в OutPos1 значение (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, Idx1)
233 Записывает в OutPos2 значение (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, Idx2)
```

<a id="sym-362350"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 236 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 236–241

```
238 Записывает в OutPos0 значение (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, Idx0)
239 Записывает в OutPos1 значение (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, Idx1)
240 Записывает в OutPos2 значение (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, Idx2)
```

<a id="sym-362351"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 243 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 243–246

```
245 Возвращает (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, VertexIndex)
```

<a id="sym-362352"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 248 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 248–251

```
250 Возвращает (FVector3f)GetSkeletalMeshRefVertLocation(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, VertexIndex)
```

<a id="sym-362353"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 253 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

Передаёт управление GetSkeletalMeshRefTangentBasis с аргументами Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, VertexIndex, OutTangentX, OutTangentY, OutTangentZ. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает GetSkeletalMeshRefTangentBasis(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, VertexIndex, OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-362354"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 258 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

Передаёт управление GetSkeletalMeshRefTangentBasis с аргументами Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, VertexIndex, OutTangentX, OutTangentY, OutTangentZ. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает GetSkeletalMeshRefTangentBasis(Accessor.Mesh, *Accessor.LODData, *Accessor.SkinWeightBuffer, VertexIndex, OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-362355"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 263 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 263–273

```
265 Объявляет — const int32 NumRealBones = Accessor.Mesh->GetRefSkeleton().GetRawBoneNum();
266 Если (BoneIndex < NumRealBones)
268   Возвращает (FVector3f)Accessor.Mesh->GetComposedRefPoseMatrix(BoneIndex).GetOrigin()
271 Объявляет — const FTransform& RefTransform = Accessor.Mesh->GetRefSkeleton().GetRefBonePose()[BoneIndex];
272 Возвращает (FVector3f)RefTransform.GetLocation()
```

<a id="sym-362356"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 275 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Возвращает результат GetSkinnedBonePosition с аргументами Accessor, BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает GetSkinnedBonePosition(Accessor, BoneIndex)
```

<a id="sym-362357"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 280 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 280–290

```
282 Объявляет — const int32 NumRealBones = Accessor.Mesh->GetRefSkeleton().GetRawBoneNum();
283 Если (BoneIndex < NumRealBones)
285   Возвращает (FQuat4f)Accessor.Mesh->GetComposedRefPoseMatrix(BoneIndex).GetMatrixWithoutScale().ToQuat()
288 Объявляет — const FTransform& RefTransform = Accessor.Mesh->GetRefSkeleton().GetRefBonePose()[BoneIndex];
289 Возвращает (FQuat4f)RefTransform.GetRotation()
```

<a id="sym-362358"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 292 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Возвращает результат GetSkinnedBoneRotation с аргументами Accessor, BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает GetSkinnedBoneRotation(Accessor, BoneIndex)
```

<a id="sym-362359"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 297 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBoneScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 297–307

```
299 Объявляет — const int32 NumRealBones = Accessor.Mesh->GetRefSkeleton().GetRawBoneNum();
300 Если (BoneIndex < NumRealBones)
302   Возвращает (FVector3f)Accessor.Mesh->GetComposedRefPoseMatrix(BoneIndex).ExtractScaling()
305 Объявляет — const FTransform& RefTransform = Accessor.Mesh->GetRefSkeleton().GetRefBonePose()[BoneIndex];
306 Возвращает (FVector3f)RefTransform.GetScale3D()
```

<a id="sym-362360"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 309 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

Возвращает результат GetSkinnedBoneScale с аргументами Accessor, BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает GetSkinnedBoneScale(Accessor, BoneIndex)
```

<a id="sym-362361"></a>

## FSkinnedPositionAccessorHelper::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 318 · function

```
int32 FSkinnedPositionAccessorHelper::GetBoneCount(FSkeletalMeshAccessorHelper & Accessor,bool RequiresPrevious) const
```

AST · строки 318–326

```
320 Если (const FSkeletalMeshSkinningData* SkinningData = Accessor.SkinningData)
322   Возвращает SkinningData->GetBoneCount(RequiresPrevious)
325 Возвращает 0
```

<a id="sym-362362"></a>

## FSkinnedPositionAccessorHelper::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 328 · function

```
void FSkinnedPositionAccessorHelper::GetTriangleIndices(FSkeletalMeshAccessorHelper & Accessor,int32 Tri,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

AST · строки 328–335

```
330 Объявляет — const int32 BaseIndex = Tri * 3;
331 Вызывает check(BaseIndex + 2 < Accessor.IndexBuffer->Num())
332 Записывает в Idx0 значение Accessor.IndexBuffer->Get(BaseIndex)
333 Записывает в Idx1 значение Accessor.IndexBuffer->Get(BaseIndex + 1)
334 Записывает в Idx2 значение Accessor.IndexBuffer->Get(BaseIndex + 2)
```

<a id="sym-362363"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 337 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 337–342

```
339 Записывает в OutPos0 значение USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, Idx0, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->CurrBoneRefToLocals())
340 Записывает в OutPos1 значение USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, Idx1, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->CurrBoneRefToLocals())
341 Записывает в OutPos2 значение USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, Idx2, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->CurrBoneRefToLocals())
```

<a id="sym-362364"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 344 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 344–349

```
346 Записывает в OutPos0 значение USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, Idx0, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->PrevBoneRefToLocals())
347 Записывает в OutPos1 значение USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, Idx1, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->PrevBoneRefToLocals())
348 Записывает в OutPos2 значение USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, Idx2, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->PrevBoneRefToLocals())
```

<a id="sym-362365"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 351 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 351–354

```
353 Возвращает USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, VertexIndex, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->CurrBoneRefToLocals())
```

<a id="sym-362366"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 356 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 356–359

```
358 Возвращает USkeletalMeshComponent::GetSkinnedVertexPosition(Accessor.Comp, VertexIndex, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->PrevBoneRefToLocals())
```

<a id="sym-362367"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 361 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 361–364

```
363 Вызывает USkeletalMeshComponent::GetSkinnedTangentBasis(Accessor.Comp, VertexIndex, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->CurrBoneRefToLocals(), OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-362368"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 366 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 366–369

```
368 Вызывает USkeletalMeshComponent::GetSkinnedTangentBasis(Accessor.Comp, VertexIndex, *Accessor.LODData, *Accessor.SkinWeightBuffer, Accessor.SkinningData->PrevBoneRefToLocals(), OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-362369"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 371 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 371–374

```
373 Возвращает (FVector3f)Accessor.SkinningData->CurrComponentTransforms()[BoneIndex].GetLocation()
```

<a id="sym-362370"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 376 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 376–379

```
378 Возвращает (FVector3f)Accessor.SkinningData->PrevComponentTransforms()[BoneIndex].GetLocation()
```

<a id="sym-362371"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 381 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 381–384

```
383 Возвращает (FQuat4f)Accessor.SkinningData->CurrComponentTransforms()[BoneIndex].GetRotation()
```

<a id="sym-362372"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 386 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 386–389

```
388 Возвращает (FQuat4f)Accessor.SkinningData->PrevComponentTransforms()[BoneIndex].GetRotation()
```

<a id="sym-362373"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 391 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBoneScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 391–394

```
393 Возвращает (FVector3f)Accessor.SkinningData->CurrComponentTransforms()[BoneIndex].GetScale3D()
```

<a id="sym-362374"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 396 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 396–399

```
398 Возвращает (FVector3f)Accessor.SkinningData->PrevComponentTransforms()[BoneIndex].GetScale3D()
```

<a id="sym-362375"></a>

## FSkinnedPositionAccessorHelper::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 405 · function

```
int32 FSkinnedPositionAccessorHelper::GetBoneCount(FSkeletalMeshAccessorHelper & Accessor,bool RequiresPrevious) const
```

AST · строки 405–413

```
407 Если (const FSkeletalMeshSkinningData* SkinningData = Accessor.SkinningData)
409   Возвращает SkinningData->GetBoneCount(RequiresPrevious)
412 Возвращает 0
```

<a id="sym-362376"></a>

## FSkinnedPositionAccessorHelper::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 415 · function

```
void FSkinnedPositionAccessorHelper::GetTriangleIndices(FSkeletalMeshAccessorHelper & Accessor,int32 Tri,int32 & Idx0,int32 & Idx1,int32 & Idx2)
```

AST · строки 415–422

```
417 Объявляет — const int32 BaseIndex = Tri * 3;
418 Вызывает check(BaseIndex + 2 < Accessor.IndexBuffer->Num())
419 Записывает в Idx0 значение Accessor.IndexBuffer->Get(BaseIndex)
420 Записывает в Idx1 значение Accessor.IndexBuffer->Get(BaseIndex + 1)
421 Записывает в Idx2 значение Accessor.IndexBuffer->Get(BaseIndex + 2)
```

<a id="sym-362377"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 424 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 424–429

```
426 Записывает в OutPos0 значение Accessor.SkinningData->GetPosition(Accessor.Usage.GetLODIndex(), Idx0)
427 Записывает в OutPos1 значение Accessor.SkinningData->GetPosition(Accessor.Usage.GetLODIndex(), Idx1)
428 Записывает в OutPos2 значение Accessor.SkinningData->GetPosition(Accessor.Usage.GetLODIndex(), Idx2)
```

<a id="sym-362378"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 431 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTrianglePreviousPositions(FSkeletalMeshAccessorHelper & Accessor,int32 Idx0,int32 Idx1,int32 Idx2,FVector3f & OutPos0,FVector3f & OutPos1,FVector3f & OutPos2)
```

AST · строки 431–436

```
433 Записывает в OutPos0 значение Accessor.SkinningData->GetPreviousPosition(Accessor.Usage.GetLODIndex(), Idx0)
434 Записывает в OutPos1 значение Accessor.SkinningData->GetPreviousPosition(Accessor.Usage.GetLODIndex(), Idx1)
435 Записывает в OutPos2 значение Accessor.SkinningData->GetPreviousPosition(Accessor.Usage.GetLODIndex(), Idx2)
```

<a id="sym-362379"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 438 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 438–441

```
440 Возвращает Accessor.SkinningData->GetPosition(Accessor.Usage.GetLODIndex(), VertexIndex)
```

<a id="sym-362380"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 443 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedVertexPreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex)
```

AST · строки 443–446

```
445 Возвращает Accessor.SkinningData->GetPreviousPosition(Accessor.Usage.GetLODIndex(), VertexIndex)
```

<a id="sym-362381"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 448 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 448–451

```
450 Вызывает Accessor.SkinningData->GetTangentBasis(Accessor.Usage.GetLODIndex(), VertexIndex, OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-362382"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 453 · function

```
void FSkinnedPositionAccessorHelper::GetSkinnedPreviousTangentBasis(FSkeletalMeshAccessorHelper & Accessor,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 453–456

```
455 Вызывает Accessor.SkinningData->GetPreviousTangentBasis(Accessor.Usage.GetLODIndex(), VertexIndex, OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-362383"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 458 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 458–461

```
460 Возвращает Accessor.SkinningData->CurrComponentTransforms()[BoneIndex].GetLocation()
```

<a id="sym-362384"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 463 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousPosition(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 463–466

```
465 Возвращает Accessor.SkinningData->PrevComponentTransforms()[BoneIndex].GetLocation()
```

<a id="sym-362385"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 468 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBoneRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 468–471

```
470 Возвращает (FQuat4f)Accessor.SkinningData->CurrComponentTransforms()[BoneIndex].GetRotation()
```

<a id="sym-362386"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 473 · function

```
FQuat4f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousRotation(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 473–476

```
475 Возвращает (FQuat4f)Accessor.SkinningData->PrevComponentTransforms()[BoneIndex].GetRotation()
```

<a id="sym-362387"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBoneScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 478 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBoneScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 478–481

```
480 Возвращает (FVector3f)Accessor.SkinningData->CurrComponentTransforms()[BoneIndex].GetScale3D()
```

<a id="sym-362388"></a>

## FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 483 · function

```
FVector3f FSkinnedPositionAccessorHelper::GetSkinnedBonePreviousScale(FSkeletalMeshAccessorHelper & Accessor,int32 BoneIndex)
```

AST · строки 483–486

```
485 Возвращает (FVector3f)Accessor.SkinningData->PrevComponentTransforms()[BoneIndex].GetScale3D()
```

<a id="sym-362389"></a>

## FSkelMeshVertexAccessor::GetVertexUV

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 494 · function

```
FVector2D FSkelMeshVertexAccessor::GetVertexUV(const FSkeletalMeshLODRenderData * LODData,int32 VertexIdx,int32 UVChannel) const
```

AST · строки 494–505

```
496 Вызывает check(LODData)
497 Если (bUseFullPrecisionUVs)
499   Возвращает FVector2D(LODData->StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV_Typed<EStaticMeshVertexUVType::HighPrecision>(VertexIdx, UVChannel))
501 Иначе
503   Возвращает FVector2D(LODData->StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV_Typed<EStaticMeshVertexUVType::Default>(VertexIdx, UVChannel))
```

<a id="sym-362390"></a>

## FSkelMeshVertexAccessor::GetVertexColor

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 507 · function

```
FLinearColor FSkelMeshVertexAccessor::GetVertexColor(FSkeletalMeshLODRenderData * LODData,int32 VertexIdx) const
```

AST · строки 507–511

```
509 Вызывает check(LODData)
510 Возвращает LODData->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIdx)
```

<a id="sym-362391"></a>

## FSkelMeshVertexAccessorNoop::GetVertexUV

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 516 · function

```
FVector2D FSkelMeshVertexAccessorNoop::GetVertexUV(const FSkeletalMeshLODRenderData * LODData,int32 VertexIdx,int32 UVChannel) const
```

Возвращает результат FVector2D с аргументами 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает FVector2D(0.0f, 0.0f)
```

<a id="sym-362392"></a>

## FSkelMeshVertexAccessorNoop::GetVertexColor

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 521 · function

```
FLinearColor FSkelMeshVertexAccessorNoop::GetVertexColor(const FSkeletalMeshLODRenderData * LODData,int32 VertexIdx) const
```

AST · строки 521–524

```
523 Возвращает FLinearColor::White
```

<a id="sym-362393"></a>

## TAreaWeightingModeBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 535 · function

```
void TAreaWeightingModeBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 535–601

```
537 Объявляет — FNDISkeletalMesh_InstanceData* InstData = (FNDISkeletalMesh_InstanceData*)InstanceData;
538 Вызывает check(InstData)
540 Объявляет — UNiagaraDataInterfaceSkeletalMesh* MeshInterface = CastChecked<UNiagaraDataInterfaceSkeletalMesh>(Interface);
542 Объявляет — bool bAreaWeighting = false;
543 Если (InstData->bAllowCPUMeshDataAccess)
545   Если (const USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InstData->WeakSkinnedMesh.Get()))
547     Если (InstData->SamplingRegionIndices.Num() > 1)
549       Если (InstData->SamplingRegionAreaWeightedSampler.IsValid())
551         Записывает в bAreaWeighting значение true
554         Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkeletalMesh->GetSamplingInfo();
556         Перебор — for (int32 RegionIndex : InstData->SamplingRegionIndices)
558           Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(RegionIndex);
559           Объявляет — const FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = SamplingInfo.GetRegionBuiltData(RegionIndex);
561           Если (RegionBuiltData.AreaWeightedSampler.GetNumEntries() == 0)
563             Записывает в bAreaWeighting значение false
568     Иначе
568       Если (InstData->SamplingRegionIndices.Num() == 1)
570         Объявляет — const int32 RegionIndex = InstData->SamplingRegionIndices[0];
572         Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkeletalMesh->GetSamplingInfo();
573         Объявляет — const FSkeletalMeshSamplingRegion& Region = SamplingInfo.GetRegion(RegionIndex);
575         Записывает в bAreaWeighting значение Region.bSupportUniformlyDistributedSampling && (SamplingInfo.GetRegionBuiltData(RegionIndex).AreaWeightedSampler.GetNumEntries() > 0)
578       Иначе
580         Объявляет — const int32 LODIndex = InstData->GetLODIndex();
582         Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = SkeletalMesh->GetSamplingInfo();
583         Объявляет — const FSkeletalMeshSamplingBuiltData& SamplingBuildData = SamplingInfo.GetBuiltData();
585         Записывает в bAreaWeighting значение SamplingBuildData.WholeMeshBuiltData.IsValidIndex(LODIndex) && (SamplingBuildData.WholeMeshBuiltData[LODIndex].AreaWeightedTriangleSampler.GetNumEntries() > 0) && SkeletalMesh->GetLODInfo(LODIndex)->bSupportUniformlyDistributedSampling
593 Если (bAreaWeighting)
595   Вызывает NextBinder::template Bind<ParamTypes..., TNDISkelMesh_AreaWeightingOn>(Interface, BindingInfo, InstanceData, OutFunc)
597 Иначе
599   Вызывает NextBinder::template Bind<ParamTypes..., TNDISkelMesh_AreaWeightingOff>(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362394"></a>

## TFilterModeBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 609 · function

```
void TFilterModeBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 609–626

```
611 Объявляет — FNDISkeletalMesh_InstanceData* InstData = (FNDISkeletalMesh_InstanceData*)InstanceData;
612 Вызывает check(InstData)
614 Если (InstData->SamplingRegionIndices.Num() == 1)
616   Вызывает NextBinder::template Bind<ParamTypes..., TNDISkelMesh_FilterModeSingle>(Interface, BindingInfo, InstanceData, OutFunc)
618 Иначе
618   Если (InstData->SamplingRegionIndices.Num() > 1)
620     Вызывает NextBinder::template Bind<ParamTypes..., TNDISkelMesh_FilterModeMulti>(Interface, BindingInfo, InstanceData, OutFunc)
622   Иначе
624     Вызывает NextBinder::template Bind<ParamTypes..., TNDISkelMesh_FilterModeNone>(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362395"></a>

## TVertexAccessorBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 634 · function

```
void TVertexAccessorBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 634–655

```
636 Объявляет — FNDISkeletalMesh_InstanceData* InstData = (FNDISkeletalMesh_InstanceData*)InstanceData;
637 Вызывает check(InstData)
639 Если (InstData->bAllowCPUMeshDataAccess)
641   Объявляет — const FSkeletalMeshLODRenderData* LODData = InstData->CachedLODData;
642   Если (LODData->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
644     Вызывает NextBinder::template Bind<ParamTypes..., FSkelMeshVertexAccessor<true>>(Interface, BindingInfo, InstanceData, OutFunc)
646   Иначе
648     Вызывает NextBinder::template Bind<ParamTypes..., FSkelMeshVertexAccessor<false>>(Interface, BindingInfo, InstanceData, OutFunc)
651 Иначе
653   Вызывает NextBinder::template Bind<ParamTypes..., FSkelMeshVertexAccessorNoop>(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362396"></a>

## TSkinningModeBinder::BindIgnoreCPUAccess

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 663 · function

```
void TSkinningModeBinder::BindIgnoreCPUAccess(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 663–686

```
665 Объявляет — FNDISkeletalMesh_InstanceData* InstData = (FNDISkeletalMesh_InstanceData*)InstanceData;
666 Объявляет — UNiagaraDataInterfaceSkeletalMesh* MeshInterface = CastChecked<UNiagaraDataInterfaceSkeletalMesh>(Interface);
667 Объявляет — USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InstData->WeakSceneComponent.Get());
668 Если (MeshInterface->SkinningMode == ENDISkeletalMesh_SkinningMode::None || !Component)
670   Вызывает NextBinder::template Bind<ParamTypes..., FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModeNone>>(Interface, BindingInfo, InstanceData, OutFunc)
672 Иначе
672   Если (MeshInterface->SkinningMode == ENDISkeletalMesh_SkinningMode::SkinOnTheFly)
674     Вызывает check(Component)
675     Вызывает NextBinder::template Bind<ParamTypes..., FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModeOnTheFly>>(Interface, BindingInfo, InstanceData, OutFunc)
677   Иначе
677     Если (MeshInterface->SkinningMode == ENDISkeletalMesh_SkinningMode::PreSkin)
679       Вызывает check(Component)
680       Вызывает NextBinder::template Bind<ParamTypes..., FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModePreSkin>>(Interface, BindingInfo, InstanceData, OutFunc)
682     Иначе
684       Вызывает checkf(false, TEXT("Invalid skinning mode in %s"), *Interface->GetPathName())
```

<a id="sym-362397"></a>

## TSkinningModeBinder::BindCheckCPUAccess

Plugins/FX/Niagara/Source/Niagara/Classes/NDISkeletalMeshCommon.h, строка 689 · function

```
void TSkinningModeBinder::BindCheckCPUAccess(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 689–700

```
691 Объявляет — FNDISkeletalMesh_InstanceData* InstData = (FNDISkeletalMesh_InstanceData*)InstanceData;
692 Если (!InstData->bAllowCPUMeshDataAccess)
694   Вызывает NextBinder::template Bind<ParamTypes..., FSkinnedPositionAccessorHelper<TNDISkelMesh_SkinningModeInvalid>>(Interface, BindingInfo, InstanceData, OutFunc)
696 Иначе
698   Вызывает BindIgnoreCPUAccess(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362398"></a>

## UNiagaraBakerOutput::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 35 · function

```
bool UNiagaraBakerOutput::Equals(const UNiagaraBakerOutput & Other) const
```

Результат определяет оператор == для левого операнда OutputName и правого операнда Other.OutputName.

AST · строки 35–35

```
35 Возвращает OutputName == Other.OutputName
```

<a id="sym-362399"></a>

## UNiagaraBakerOutput::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 38 · prototype

```
FString UNiagaraBakerOutput::MakeOutputName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369494)

Комментарий исходника

```
Make an OutputName used when creating a new output
```

<a id="sym-362400"></a>

## UNiagaraBakerOutput::SanitizeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 40 · prototype

```
FString UNiagaraBakerOutput::SanitizeOutputName(FString Name)
```

[Разбор связанной реализации](symbols-0370.md#sym-369495)

<a id="sym-362401"></a>

## UNiagaraBakerOutput::FindWarnings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 44 · prototype

```
void UNiagaraBakerOutput::FindWarnings(TArray<FText> & OutWarnings) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369496)

Комментарий исходника

```
Find any warnings about the output.
```

<a id="sym-362402"></a>

## UNiagaraBakerOutput::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 46 · prototype

```
FString UNiagaraBakerOutput::GetAssetPath(FString PathFormat,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369497)

<a id="sym-362403"></a>

## UNiagaraBakerOutput::GetAssetFolder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 47 · prototype

```
FString UNiagaraBakerOutput::GetAssetFolder(FString PathFormat,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369498)

<a id="sym-362404"></a>

## UNiagaraBakerOutput::GetExportPath

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 48 · prototype

```
FString UNiagaraBakerOutput::GetExportPath(FString PathFormat,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369499)

<a id="sym-362405"></a>

## UNiagaraBakerOutput::GetExportFolder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 49 · prototype

```
FString UNiagaraBakerOutput::GetExportFolder(FString PathFormat,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369500)

<a id="sym-362406"></a>

## UNiagaraBakerOutput::GetAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 52 · function

```
TObjectClass * UNiagaraBakerOutput::GetAsset(FString PathFormat,int32 FrameIndex)
```

AST · строки 52–58

```
54 Объявляет — const FString AssetFullName = GetAssetPath(PathFormat, FrameIndex);
55 Объявляет — const FString AssetName = FString(FPathViews::GetCleanFilename(AssetFullName));
56 Объявляет — const FString AssetPath = AssetFullName + "." + AssetName;
57 Возвращает TSoftObjectPtr<TObjectClass>(FSoftObjectPath(AssetPath)).LoadSynchronous()
```

<a id="sym-362407"></a>

## UNiagaraBakerOutput::GetOrCreateAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 60 · prototype

```
UObject * UNiagaraBakerOutput::GetOrCreateAsset(const FString & PackagePath,UClass * ObjectClass,UClass * FactoryClass)
```

[Разбор связанной реализации](symbols-0370.md#sym-369501)

<a id="sym-362408"></a>

## UNiagaraBakerOutput::GetOrCreateAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 63 · function

```
TObjectClass * UNiagaraBakerOutput::GetOrCreateAsset(const FString & PackagePath)
```

AST · строки 63–67

```
65 Объявляет — UObject* FoundObject = GetOrCreateAsset(PackagePath, TObjectClass::StaticClass(), TFactoryClass::StaticClass());
66 Возвращает FoundObject ? CastChecked<TObjectClass>(FoundObject) : nullptr
```

<a id="sym-362409"></a>

## UNiagaraBakerOutput::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutput.h, строка 70 · prototype

```
void UNiagaraBakerOutput::PostInitProperties()
```

[Разбор связанной реализации](symbols-0370.md#sym-369502)

<a id="sym-362410"></a>

## UNiagaraBakerOutputSimCache::UNiagaraBakerOutputSimCache

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSimCache.h, строка 15 · function

```
UNiagaraBakerOutputSimCache::UNiagaraBakerOutputSimCache(const FObjectInitializer & Init)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-362411"></a>

## UNiagaraBakerOutputSimCache::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSimCache.h, строка 25 · prototype

```
bool UNiagaraBakerOutputSimCache::Equals(const UNiagaraBakerOutput & Other) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369503)

<a id="sym-362412"></a>

## UNiagaraBakerOutputSimCache::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSimCache.h, строка 28 · prototype

```
FString UNiagaraBakerOutputSimCache::MakeOutputName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369504)

<a id="sym-362413"></a>

## UNiagaraBakerOutputSimCache::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSimCache.h, строка 32 · prototype

```
void UNiagaraBakerOutputSimCache::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369505)

<a id="sym-362414"></a>

## UNiagaraBakerOutputSparseVolumeTexture::UNiagaraBakerOutputSparseVolumeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSparseVolumeTexture.h, строка 15 · function

```
UNiagaraBakerOutputSparseVolumeTexture::UNiagaraBakerOutputSparseVolumeTexture(const FObjectInitializer & Init)
```

AST · строки 15–21

```
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Вызывает VolumeWorldSpaceSizeBinding.SetUsage(ENiagaraParameterBindingUsage::User)
19   Вызывает VolumeWorldSpaceSizeBinding.SetAllowedTypeDefinitions( { FNiagaraTypeDefinition::GetVec3Def() } )
```

<a id="sym-362415"></a>

## UNiagaraBakerOutputSparseVolumeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSparseVolumeTexture.h, строка 59 · prototype

```
bool UNiagaraBakerOutputSparseVolumeTexture::Equals(const UNiagaraBakerOutput & Other) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369506)

<a id="sym-362416"></a>

## UNiagaraBakerOutputSparseVolumeTexture::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSparseVolumeTexture.h, строка 62 · prototype

```
FString UNiagaraBakerOutputSparseVolumeTexture::MakeOutputName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369507)

<a id="sym-362417"></a>

## UNiagaraBakerOutputSparseVolumeTexture::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputSparseVolumeTexture.h, строка 66 · prototype

```
void UNiagaraBakerOutputSparseVolumeTexture::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369508)

<a id="sym-362418"></a>

## UNiagaraBakerOutputStaticMesh::UNiagaraBakerOutputStaticMesh

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputStaticMesh.h, строка 15 · function

```
UNiagaraBakerOutputStaticMesh::UNiagaraBakerOutputStaticMesh(const FObjectInitializer & Init)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-362419"></a>

## UNiagaraBakerOutputStaticMesh::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputStaticMesh.h, строка 25 · prototype

```
bool UNiagaraBakerOutputStaticMesh::Equals(const UNiagaraBakerOutput & Other) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369509)

<a id="sym-362420"></a>

## UNiagaraBakerOutputStaticMesh::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputStaticMesh.h, строка 28 · prototype

```
FString UNiagaraBakerOutputStaticMesh::MakeOutputName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369510)

<a id="sym-362421"></a>

## UNiagaraBakerOutputStaticMesh::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputStaticMesh.h, строка 32 · prototype

```
void UNiagaraBakerOutputStaticMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369511)

<a id="sym-362422"></a>

## UNiagaraBakerOutputTexture2D::UNiagaraBakerOutputTexture2D

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputTexture2D.h, строка 15 · function

```
UNiagaraBakerOutputTexture2D::UNiagaraBakerOutputTexture2D(const FObjectInitializer & Init)
```

AST · строки 15–20

```
16 Инициализирует — : bGenerateAtlas(true) , bSetTextureAddressX(true) , bSetTextureAddressY(true)
19 Пустое тело функции.
```

<a id="sym-362423"></a>

## UNiagaraBakerOutputTexture2D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputTexture2D.h, строка 78 · prototype

```
bool UNiagaraBakerOutputTexture2D::Equals(const UNiagaraBakerOutput & Other) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369512)

<a id="sym-362424"></a>

## UNiagaraBakerOutputTexture2D::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputTexture2D.h, строка 80 · prototype

```
void UNiagaraBakerOutputTexture2D::PostInitProperties()
```

[Разбор связанной реализации](symbols-0370.md#sym-369513)

<a id="sym-362425"></a>

## UNiagaraBakerOutputTexture2D::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputTexture2D.h, строка 83 · prototype

```
FString UNiagaraBakerOutputTexture2D::MakeOutputName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369514)

<a id="sym-362426"></a>

## UNiagaraBakerOutputTexture2D::FindWarnings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputTexture2D.h, строка 84 · prototype

```
void UNiagaraBakerOutputTexture2D::FindWarnings(TArray<FText> & OutWarnings) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369515)

<a id="sym-362427"></a>

## UNiagaraBakerOutputTexture2D::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputTexture2D.h, строка 88 · prototype

```
void UNiagaraBakerOutputTexture2D::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369516)

<a id="sym-362428"></a>

## UNiagaraBakerOutputVolumeTexture::UNiagaraBakerOutputVolumeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputVolumeTexture.h, строка 14 · function

```
UNiagaraBakerOutputVolumeTexture::UNiagaraBakerOutputVolumeTexture(const FObjectInitializer & Init)
```

AST · строки 14–17

```
15 Инициализирует — : bGenerateAtlas(true)
16 Пустое тело функции.
```

<a id="sym-362429"></a>

## UNiagaraBakerOutputVolumeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputVolumeTexture.h, строка 49 · prototype

```
bool UNiagaraBakerOutputVolumeTexture::Equals(const UNiagaraBakerOutput & Other) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369517)

<a id="sym-362430"></a>

## UNiagaraBakerOutputVolumeTexture::MakeOutputName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputVolumeTexture.h, строка 52 · prototype

```
FString UNiagaraBakerOutputVolumeTexture::MakeOutputName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369518)

<a id="sym-362431"></a>

## UNiagaraBakerOutputVolumeTexture::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerOutputVolumeTexture.h, строка 56 · prototype

```
void UNiagaraBakerOutputVolumeTexture::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369519)

<a id="sym-362432"></a>

## FNiagaraBakerCameraSettings::IsOrthographic

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 57 · function

```
bool FNiagaraBakerCameraSettings::IsOrthographic() const
```

Результат определяет оператор != для левого операнда ViewMode и правого операнда ENiagaraBakerViewMode::Perspective.

AST · строки 57–57

```
57 Возвращает ViewMode != ENiagaraBakerViewMode::Perspective
```

<a id="sym-362433"></a>

## FNiagaraBakerCameraSettings::IsPerspective

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 58 · function

```
bool FNiagaraBakerCameraSettings::IsPerspective() const
```

Результат определяет оператор == для левого операнда ViewMode и правого операнда ENiagaraBakerViewMode::Perspective.

AST · строки 58–58

```
58 Возвращает ViewMode == ENiagaraBakerViewMode::Perspective
```

<a id="sym-362434"></a>

## FNiagaraBakerCameraSettings::ResetToDefault

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 60 · function

```
void FNiagaraBakerCameraSettings::ResetToDefault()
```

AST · строки 60–77

```
62 Если (IsPerspective())
64   Записывает в ViewportLocation значение FVector(0.0f, -200.0f, 0.0f)
65   Записывает в ViewportRotation значение FRotator(180.0f, 0.0f, 90.0f)
67 Иначе
69   Записывает в ViewportLocation значение FVector::ZeroVector
70   Записывает в ViewportRotation значение FRotator::ZeroRotator
72 Записывает в OrbitDistance значение 200.0f
73 Записывает в FOV значение 90.0f
74 Записывает в OrthoWidth значение 512.0f
75 Записывает в bUseAspectRatio значение false
76 Записывает в AspectRatio значение 1.0f
```

<a id="sym-362435"></a>

## FNiagaraBakerCameraSettings::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 79 · function

```
bool FNiagaraBakerCameraSettings::operator ==(const FNiagaraBakerCameraSettings & Other) const
```

AST · строки 79–90

```
81 Возвращает ViewMode == Other.ViewMode && ViewportLocation.Equals(Other.ViewportLocation) && ViewportRotation.Equals(Other.ViewportRotation) && OrbitDistance == Other.OrbitDistance && FOV == Other.FOV && OrthoWidth == Other.OrthoWidth && bUseAspectRatio == Other.bUseAspectRatio && AspectRatio == Other.AspectRatio
```

<a id="sym-362436"></a>

## FNiagaraBakerTextureSettings::FNiagaraBakerTextureSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 98 · function

```
FNiagaraBakerTextureSettings::FNiagaraBakerTextureSettings()
```

AST · строки 98–101

```
99 Инициализирует — : bUseFrameSize(false)
100 Пустое тело функции.
```

<a id="sym-362437"></a>

## UNiagaraBakerSettings::UNiagaraBakerSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 146 · prototype

```
UNiagaraBakerSettings::UNiagaraBakerSettings(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0370.md#sym-369520)

<a id="sym-362438"></a>

## UNiagaraBakerSettings::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 203 · prototype

```
bool UNiagaraBakerSettings::Equals(const UNiagaraBakerSettings & Other) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369521)

<a id="sym-362439"></a>

## UNiagaraBakerSettings::GetSeekDelta

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 205 · function

```
float UNiagaraBakerSettings::GetSeekDelta() const
```

AST · строки 205–205

```
205 Возвращает 1.0f / float(FramesPerSecond)
```

<a id="sym-362440"></a>

## UNiagaraBakerSettings::GetCameraLocation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 207 · prototype

```
FVector UNiagaraBakerSettings::GetCameraLocation() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369523)

<a id="sym-362441"></a>

## UNiagaraBakerSettings::GetCameraRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 208 · prototype

```
FRotator UNiagaraBakerSettings::GetCameraRotation() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369524)

<a id="sym-362442"></a>

## UNiagaraBakerSettings::GetViewportMatrix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 209 · prototype

```
FMatrix UNiagaraBakerSettings::GetViewportMatrix() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369525)

<a id="sym-362443"></a>

## UNiagaraBakerSettings::GetViewMatrix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 210 · prototype

```
FMatrix UNiagaraBakerSettings::GetViewMatrix() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369526)

<a id="sym-362444"></a>

## UNiagaraBakerSettings::GetProjectionMatrix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 211 · prototype

```
FMatrix UNiagaraBakerSettings::GetProjectionMatrix() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369527)

<a id="sym-362445"></a>

## UNiagaraBakerSettings::GetCurrentCamera

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 213 · function

```
FNiagaraBakerCameraSettings & UNiagaraBakerSettings::GetCurrentCamera()
```

Возвращает результат индексирования CameraSettings значением CurrentCameraIndex. Проверка допустимости индекса внутри оператора [] зависит от типа CameraSettings.

Границы Ctags · строки 213–213

```
213 Возвращает CameraSettings[CurrentCameraIndex]
```

<a id="sym-362446"></a>

## UNiagaraBakerSettings::GetCurrentCamera

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 214 · function

```
const FNiagaraBakerCameraSettings & UNiagaraBakerSettings::GetCurrentCamera() const
```

Возвращает результат индексирования CameraSettings значением CurrentCameraIndex. Проверка допустимости индекса внутри оператора [] зависит от типа CameraSettings.

Границы Ctags · строки 214–214

```
214 Возвращает CameraSettings[CurrentCameraIndex]
```

<a id="sym-362447"></a>

## UNiagaraBakerSettings::GetOutputNumFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 216 · prototype

```
int UNiagaraBakerSettings::GetOutputNumFrames(UNiagaraBakerOutput * BakerOutput) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369528)

<a id="sym-362448"></a>

## UNiagaraBakerSettings::GetOutputFrameIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 217 · prototype

```
FNiagaraBakerOutputFrameIndices UNiagaraBakerSettings::GetOutputFrameIndices(UNiagaraBakerOutput * BakerOutput,float RelativeTime) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369529)

<a id="sym-362449"></a>

## UNiagaraBakerSettings::GetOutputNumFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 219 · prototype

```
int UNiagaraBakerSettings::GetOutputNumFrames(int OutputIndex) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369530)

<a id="sym-362450"></a>

## UNiagaraBakerSettings::GetOutputFrameIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 220 · prototype

```
FNiagaraBakerOutputFrameIndices UNiagaraBakerSettings::GetOutputFrameIndices(int OutputIndex,float RelativeTime) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369531)

<a id="sym-362451"></a>

## UNiagaraBakerSettings::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 222 · prototype

```
void UNiagaraBakerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0370.md#sym-369532)

<a id="sym-362452"></a>

## UNiagaraBakerSettings::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 224 · prototype

```
void UNiagaraBakerSettings::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0370.md#sym-369533)

<a id="sym-362453"></a>

## UNiagaraBakerSettings::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraBakerSettings.h, строка 228 · prototype

```
void UNiagaraBakerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369534)

<a id="sym-362454"></a>

## FNiagaraCollisionTrace::FNiagaraCollisionTrace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 23 · function

```
FNiagaraCollisionTrace::FNiagaraCollisionTrace(const FVector & InStartPos,const FVector & InEndPos,ECollisionChannel InChannel,const FCollisionQueryParams & InQueryParams)
```

AST · строки 23–29

```
24 Инициализирует — : HitIndex(INDEX_NONE) , CollisionQueryParams(InQueryParams) , StartPos(InStartPos) , EndPos(InEndPos) , Channel(InChannel)
29 Пустое тело функции.
```

<a id="sym-362455"></a>

## FNiagaraDICollisionQueryBatch::FNiagaraDICollisionQueryBatch

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 53 · function

```
FNiagaraDICollisionQueryBatch::FNiagaraDICollisionQueryBatch()
```

AST · строки 53–57

```
54 Инициализирует — : BatchID(0) , CurrBuffer(0)
56 Пустое тело функции.
```

<a id="sym-362456"></a>

## FNiagaraDICollisionQueryBatch::~FNiagaraDICollisionQueryBatch

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 59 · prototype

```
FNiagaraDICollisionQueryBatch::~FNiagaraDICollisionQueryBatch()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-362457"></a>

## FNiagaraDICollisionQueryBatch::GetWriteBufferIdx

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 61 · function

```
int32 FNiagaraDICollisionQueryBatch::GetWriteBufferIdx()
```

AST · строки 61–64

```
63 Возвращает CurrBuffer
```

<a id="sym-362458"></a>

## FNiagaraDICollisionQueryBatch::GetReadBufferIdx

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 66 · function

```
int32 FNiagaraDICollisionQueryBatch::GetReadBufferIdx()
```

AST · строки 66–69

```
68 Возвращает CurrBuffer ^ 0x1
```

<a id="sym-362459"></a>

## FNiagaraDICollisionQueryBatch::DispatchQueries

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 71 · prototype

```
void FNiagaraDICollisionQueryBatch::DispatchQueries()
```

[Разбор связанной реализации](symbols-0370.md#sym-369535)

<a id="sym-362460"></a>

## FNiagaraDICollisionQueryBatch::CollectResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 72 · prototype

```
void FNiagaraDICollisionQueryBatch::CollectResults()
```

[Разбор связанной реализации](symbols-0370.md#sym-369536)

<a id="sym-362461"></a>

## FNiagaraDICollisionQueryBatch::ClearWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 74 · function

```
void FNiagaraDICollisionQueryBatch::ClearWrite()
```

AST · строки 74–78

```
76 Объявляет — uint32 PrevNum = CollisionTraces[CurrBuffer].Num();
77 Вызывает CollisionTraces[CurrBuffer].Empty(PrevNum)
```

<a id="sym-362462"></a>

## FNiagaraDICollisionQueryBatch::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 81 · function

```
void FNiagaraDICollisionQueryBatch::Init(FNiagaraSystemInstanceID InBatchID,UWorld * InCollisionWorld,TStatId InStatId)
```

AST · строки 81–89

```
83 Записывает в BatchID значение InBatchID
84 Записывает в CollisionWorld значение InCollisionWorld
85 Записывает в StatId значение InStatId
86 Вызывает CollisionTraces[0].Empty()
87 Вызывает CollisionTraces[1].Empty()
88 Записывает в CurrBuffer значение 0
```

<a id="sym-362463"></a>

## FNiagaraDICollisionQueryBatch::SubmitQuery

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 91 · prototype

```
int32 FNiagaraDICollisionQueryBatch::SubmitQuery(FVector StartPos,FVector EndPos,ECollisionChannel TraceChannel,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369537)

<a id="sym-362464"></a>

## FNiagaraDICollisionQueryBatch::PerformQuery

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 92 · prototype

```
bool FNiagaraDICollisionQueryBatch::PerformQuery(FVector StartPos,FVector EndPos,FNiagaraDICollsionQueryResult & Result,ECollisionChannel TraceChannel,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369538)

<a id="sym-362465"></a>

## FNiagaraDICollisionQueryBatch::GetQueryResult

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 93 · prototype

```
bool FNiagaraDICollisionQueryBatch::GetQueryResult(uint32 TraceID,FNiagaraDICollsionQueryResult & Result)
```

[Разбор связанной реализации](symbols-0370.md#sym-369539)

<a id="sym-362466"></a>

## FNiagaraDICollisionQueryBatch::FlipBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraCollision.h, строка 96 · function

```
void FNiagaraDICollisionQueryBatch::FlipBuffers()
```

AST · строки 96–99

```
98 Записывает в CurrBuffer значение CurrBuffer ^ 0x1
```

<a id="sym-362467"></a>

## FNiagaraRHIUniformBufferLayout::FNiagaraRHIUniformBufferLayout

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 21 · function

```
FNiagaraRHIUniformBufferLayout::FNiagaraRHIUniformBufferLayout(const TCHAR * LayoutName,uint32 ConstantBufferSize)
```

AST · строки 21–24

```
22 Инициализирует — : FRHIUniformBufferLayout(FRHIUniformBufferLayoutInitializer(LayoutName, ConstantBufferSize))
23 Пустое тело функции.
```

<a id="sym-362468"></a>

## FNiagaraGpuSpawnInfo::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 43 · function

```
void FNiagaraGpuSpawnInfo::Reset()
```

AST · строки 43–57

```
45 Записывает в EventSpawnTotal значение 0
46 Записывает в SpawnRateInstances значение 0
47 Записывает в MaxParticleCount значение 0
48 Цикл — for (int32 i = 0; i < NIAGARA_MAX_GPU_SPAWN_INFOS; ++i)
50   Записывает в SpawnInfoStartOffsets[i] значение 0
52   Записывает в SpawnInfoParams[i].IntervalDt значение 0
53   Записывает в SpawnInfoParams[i].InterpStartDt значение 0
54   Записывает в SpawnInfoParams[i].SpawnGroup значение 0
55   Записывает в SpawnInfoParams[i].GroupSpawnStartIndex значение 0
```

<a id="sym-362469"></a>

## INiagaraComputeDataBufferInterface::~INiagaraComputeDataBufferInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 62 · prototype

```
INiagaraComputeDataBufferInterface::~INiagaraComputeDataBufferInterface()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-362470"></a>

## INiagaraComputeDataBufferInterface::HasTranslucentDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 63 · prototype

```
bool INiagaraComputeDataBufferInterface::HasTranslucentDataToRender() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362471"></a>

## INiagaraComputeDataBufferInterface::GetDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 64 · prototype

```
FNiagaraDataBuffer * INiagaraComputeDataBufferInterface::GetDataToRender(FRHICommandListBase & RHICmdList,bool bIsLowLatencyTranslucent) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362472"></a>

## FNiagaraComputeExecutionContext::FNiagaraComputeExecutionContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 69 · prototype

```
FNiagaraComputeExecutionContext::FNiagaraComputeExecutionContext()
```

[Разбор связанной реализации](symbols-0371.md#sym-370007)

<a id="sym-362473"></a>

## FNiagaraComputeExecutionContext::~FNiagaraComputeExecutionContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 70 · prototype

```
FNiagaraComputeExecutionContext::~FNiagaraComputeExecutionContext()
```

[Разбор связанной реализации](symbols-0371.md#sym-370008)

<a id="sym-362474"></a>

## FNiagaraComputeExecutionContext::HasTranslucentDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 73 · function

```
bool FNiagaraComputeExecutionContext::HasTranslucentDataToRender() const
```

Результат определяет оператор != для левого операнда TranslucentDataToRender и правого операнда nullptr.

AST · строки 73–73

```
73 Возвращает TranslucentDataToRender != nullptr
```

<a id="sym-362475"></a>

## FNiagaraComputeExecutionContext::GetDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 74 · function

```
FNiagaraDataBuffer * FNiagaraComputeExecutionContext::GetDataToRender(FRHICommandListBase & RHICmdList,bool bIsLowLatencyTranslucent) const
```

AST · строки 74–90

```
76 Если (bIsLowLatencyTranslucent)
79   Возвращает TranslucentDataToRender ? TranslucentDataToRender : DataToRender
81 Иначе
83   Ветка препроцессора — #if WITH_MGPU
85     Возвращает MultiViewPreviousDataToRender ? MultiViewPreviousDataToRender : DataToRender
86     Ветка препроцессора — #else //WITH_MGPU
87       Возвращает DataToRender
```

<a id="sym-362476"></a>

## FNiagaraComputeExecutionContext::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 93 · prototype

```
void FNiagaraComputeExecutionContext::Reset(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370009)

<a id="sym-362477"></a>

## FNiagaraComputeExecutionContext::InitParams

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 95 · prototype

```
void FNiagaraComputeExecutionContext::InitParams(UNiagaraScript * InGPUComputeScript,TSharedPtr<const FNiagaraScriptRuntimeData> InScriptRuntimeData,const FNiagaraSimStageExecutionDataPtr & InSimStageExecData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370011)

<a id="sym-362478"></a>

## FNiagaraComputeExecutionContext::DirtyDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 96 · prototype

```
void FNiagaraComputeExecutionContext::DirtyDataInterfaces()
```

[Разбор связанной реализации](symbols-0371.md#sym-370016)

<a id="sym-362479"></a>

## FNiagaraComputeExecutionContext::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 97 · prototype

```
bool FNiagaraComputeExecutionContext::Tick(FNiagaraSystemInstance * ParentSystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370017)

<a id="sym-362480"></a>

## FNiagaraComputeExecutionContext::OptionalContexInit

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 99 · prototype

```
bool FNiagaraComputeExecutionContext::OptionalContexInit(FNiagaraSystemInstance * ParentSystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370018)

<a id="sym-362481"></a>

## FNiagaraComputeExecutionContext::PostTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 101 · prototype

```
void FNiagaraComputeExecutionContext::PostTick()
```

[Разбор связанной реализации](symbols-0371.md#sym-370019)

<a id="sym-362482"></a>

## FNiagaraComputeExecutionContext::SetDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 103 · prototype

```
void FNiagaraComputeExecutionContext::SetDataToRender(FNiagaraDataBuffer * InDataToRender)
```

[Разбор связанной реализации](symbols-0371.md#sym-370021)

<a id="sym-362483"></a>

## FNiagaraComputeExecutionContext::SetTranslucentDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 104 · prototype

```
void FNiagaraComputeExecutionContext::SetTranslucentDataToRender(FNiagaraDataBuffer * InTranslucentDataToRender)
```

[Разбор связанной реализации](symbols-0371.md#sym-370022)

<a id="sym-362484"></a>

## FNiagaraComputeExecutionContext::SetMultiViewPreviousDataToRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 106 · prototype

```
void FNiagaraComputeExecutionContext::SetMultiViewPreviousDataToRender(FNiagaraDataBuffer * InMultiViewPreviousDataToRender)
```

[Разбор связанной реализации](symbols-0371.md#sym-370023)

<a id="sym-362485"></a>

## FNiagaraComputeExecutionContext::GetConstantBufferSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 109 · prototype

```
int32 FNiagaraComputeExecutionContext::GetConstantBufferSize() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370024)

<a id="sym-362486"></a>

## FNiagaraComputeExecutionContext::WriteConstantBufferInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 110 · prototype

```
uint8 * FNiagaraComputeExecutionContext::WriteConstantBufferInstanceData(uint8 * InTargetBuffer,FNiagaraComputeInstanceData & InstanceData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370025)

<a id="sym-362487"></a>

## FNiagaraComputeExecutionContext::GetScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 112 · function

```
const FNiagaraScriptRuntimeData * FNiagaraComputeExecutionContext::GetScriptRuntimeData() const
```

Возвращает результат ScriptRuntimeData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает ScriptRuntimeData.Get()
```

<a id="sym-362488"></a>

## FNiagaraComputeExecutionContext::GetDebugSimFName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 123 · function

```
FName FNiagaraComputeExecutionContext::GetDebugSimFName() const
```

AST · строки 123–123

```
123 Возвращает DebugSimFName
```

<a id="sym-362489"></a>

## FNiagaraComputeExecutionContext::GetDebugSimName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 124 · function

```
const TCHAR * FNiagaraComputeExecutionContext::GetDebugSimName() const
```

AST · строки 124–124

```
124 Возвращает *DebugSimName
```

<a id="sym-362490"></a>

## FNiagaraComputeExecutionContext::SetDebugSimName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 125 · function

```
void FNiagaraComputeExecutionContext::SetDebugSimName(const TCHAR * InDebugSimName,FName InDebugSimFName)
```

AST · строки 125–129

```
127 Записывает в DebugSimName значение InDebugSimName
128 Записывает в DebugSimFName значение InDebugSimFName
```

<a id="sym-362491"></a>

## FNiagaraComputeExecutionContext::GetDebugSimFName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 131 · function

```
FName FNiagaraComputeExecutionContext::GetDebugSimFName() const
```

AST · строки 131–131

```
131 Возвращает NAME_None
```

<a id="sym-362492"></a>

## FNiagaraComputeExecutionContext::GetDebugSimName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 132 · function

```
const TCHAR * FNiagaraComputeExecutionContext::GetDebugSimName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает TEXT("")
```

<a id="sym-362493"></a>

## FNiagaraComputeExecutionContext::SetDebugSimName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 133 · function

```
void FNiagaraComputeExecutionContext::SetDebugSimName(const TCHAR *,FName)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-362494"></a>

## FNiagaraComputeExecutionContext::ResetInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 142 · prototype

```
void FNiagaraComputeExecutionContext::ResetInternal(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370020)

Комментарий исходника

```
-TOOD:private:
```

<a id="sym-362495"></a>

## FNiagaraComputeExecutionContext::GetDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 154 · function

```
const TArray<UNiagaraDataInterface * > & FNiagaraComputeExecutionContext::GetDataInterfaces() const
```

Возвращает результат CombinedParamStore.GetDataInterfaces без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 154–154

```
154 Возвращает CombinedParamStore.GetDataInterfaces()
```

<a id="sym-362496"></a>

## FNiagaraComputeExecutionContext::GetPrevDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 203 · function

```
FNiagaraDataBuffer * FNiagaraComputeExecutionContext::GetPrevDataBuffer()
```

AST · строки 203–203

```
203 Вызывает check(IsInRenderingThread() && (BufferSwapsThisFrame_RT > 0))
203 Возвращает DataBuffers_RT[(BufferSwapsThisFrame_RT & 1) ^ 1]
```

<a id="sym-362497"></a>

## FNiagaraComputeExecutionContext::GetNextDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 204 · function

```
FNiagaraDataBuffer * FNiagaraComputeExecutionContext::GetNextDataBuffer()
```

AST · строки 204–204

```
204 Вызывает check(IsInRenderingThread())
204 Возвращает DataBuffers_RT[(BufferSwapsThisFrame_RT & 1)]
```

<a id="sym-362498"></a>

## FNiagaraComputeExecutionContext::AdvanceDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 205 · function

```
void FNiagaraComputeExecutionContext::AdvanceDataBuffer()
```

AST · строки 205–205

```
205 Операция — ++BufferSwapsThisFrame_RT
```

<a id="sym-362499"></a>

## FNiagaraComputeExecutionContext::SetCurrentNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 231 · function

```
void FNiagaraComputeExecutionContext::SetCurrentNumInstances(uint32 NumInstances)
```

AST с фрагментами · строки 231–236

```
233 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurrentNumInstances_RT.store(NumInstances, std::memory_order_relaxed);
235 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-362500"></a>

## FNiagaraComputeExecutionContext::GetCurrentNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 238 · function

```
uint32 FNiagaraComputeExecutionContext::GetCurrentNumInstances() const
```

AST с фрагментами · строки 238–243

```
240 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CurrentNumInstances_RT.load(std::memory_order_relaxed);
242 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-362501"></a>

## FNiagaraComputeExecutionContext::IsOutputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 245 · prototype

```
bool FNiagaraComputeExecutionContext::IsOutputStage(FNiagaraDataInterfaceProxy * DIProxy,uint32 SimulationStageIndex) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370012)

<a id="sym-362502"></a>

## FNiagaraComputeExecutionContext::IsInputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 246 · prototype

```
bool FNiagaraComputeExecutionContext::IsInputStage(FNiagaraDataInterfaceProxy * DIProxy,uint32 SimulationStageIndex) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370013)

<a id="sym-362503"></a>

## FNiagaraComputeExecutionContext::IsIterationStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 247 · prototype

```
bool FNiagaraComputeExecutionContext::IsIterationStage(FNiagaraDataInterfaceProxy * DIProxy,uint32 SimulationStageIndex) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370014)

<a id="sym-362504"></a>

## FNiagaraComputeExecutionContext::FindIterationInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraComputeExecutionContext.h, строка 248 · prototype

```
FNiagaraDataInterfaceProxyRW * FNiagaraComputeExecutionContext::FindIterationInterface(const TArray<FNiagaraDataInterfaceProxyRW * > & InProxies,uint32 SimulationStageIndex) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370015)

<a id="sym-362505"></a>

## FNiagaraKnownConstantInfo::FNiagaraKnownConstantInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 163 · function

```
FNiagaraKnownConstantInfo::FNiagaraKnownConstantInfo()
```

AST · строки 163–166

```
164 Инициализирует — : ConstantVar(nullptr) , ConstantType(ENiagaraKnownConstantType::Other)
166 Пустое тело функции.
```

<a id="sym-362506"></a>

## FNiagaraKnownConstantInfo::FNiagaraKnownConstantInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 168 · function

```
FNiagaraKnownConstantInfo::FNiagaraKnownConstantInfo(const FNiagaraVariable * InConstantVar,const ENiagaraKnownConstantType InConstantType)
```

AST · строки 168–171

```
169 Инициализирует — : ConstantVar(InConstantVar) , ConstantType(InConstantType)
171 Пустое тело функции.
```

<a id="sym-362507"></a>

## FNiagaraConstants::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 179 · prototype

```
void FNiagaraConstants::Init()
```

[Разбор связанной реализации](symbols-0371.md#sym-370031)

<a id="sym-362508"></a>

## FNiagaraConstants::GetEngineConstants

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 180 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraConstants::GetEngineConstants()
```

[Разбор связанной реализации](symbols-0371.md#sym-370032)

<a id="sym-362509"></a>

## FNiagaraConstants::GetTranslatorConstants

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 181 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraConstants::GetTranslatorConstants()
```

[Разбор связанной реализации](symbols-0371.md#sym-370033)

<a id="sym-362510"></a>

## FNiagaraConstants::GetStaticSwitchConstants

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 182 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraConstants::GetStaticSwitchConstants()
```

[Разбор связанной реализации](symbols-0371.md#sym-370034)

<a id="sym-362511"></a>

## FNiagaraConstants::UpdateEngineConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 183 · prototype

```
FNiagaraVariable FNiagaraConstants::UpdateEngineConstant(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370036)

<a id="sym-362512"></a>

## FNiagaraConstants::FindEngineConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 184 · prototype

```
const FNiagaraVariable * FNiagaraConstants::FindEngineConstant(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370037)

<a id="sym-362513"></a>

## FNiagaraConstants::GetEngineConstantDescription

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 185 · prototype

```
FText FNiagaraConstants::GetEngineConstantDescription(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370041)

<a id="sym-362514"></a>

## FNiagaraConstants::GetOldPositionTypeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 186 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraConstants::GetOldPositionTypeVariables()
```

[Разбор связанной реализации](symbols-0371.md#sym-370042)

<a id="sym-362515"></a>

## FNiagaraConstants::GetCommonParticleAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 188 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraConstants::GetCommonParticleAttributes()
```

[Разбор связанной реализации](symbols-0371.md#sym-370043)

<a id="sym-362516"></a>

## FNiagaraConstants::GetAttributeDescription

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 189 · prototype

```
FText FNiagaraConstants::GetAttributeDescription(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370045)

<a id="sym-362517"></a>

## FNiagaraConstants::GetAttributeDefaultValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 190 · prototype

```
FString FNiagaraConstants::GetAttributeDefaultValue(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370044)

<a id="sym-362518"></a>

## FNiagaraConstants::GetAttributeWithDefaultValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 191 · prototype

```
FNiagaraVariable FNiagaraConstants::GetAttributeWithDefaultValue(const FNiagaraVariableBase & InAttribute)
```

[Разбор связанной реализации](symbols-0371.md#sym-370048)

<a id="sym-362519"></a>

## FNiagaraConstants::GetAttributeAsParticleDataSetKey

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 192 · prototype

```
FNiagaraVariableBase FNiagaraConstants::GetAttributeAsParticleDataSetKey(const FNiagaraVariableBase & InAttribute)
```

[Разбор связанной реализации](symbols-0371.md#sym-370049)

<a id="sym-362520"></a>

## FNiagaraConstants::GetAttributeAsEmitterDataSetKey

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 193 · prototype

```
FNiagaraVariableBase FNiagaraConstants::GetAttributeAsEmitterDataSetKey(const FNiagaraVariableBase & InAttribute)
```

[Разбор связанной реализации](symbols-0371.md#sym-370050)

<a id="sym-362521"></a>

## FNiagaraConstants::GetAttributeDefaultBinding

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 194 · prototype

```
FNiagaraVariableAttributeBinding FNiagaraConstants::GetAttributeDefaultBinding(const FNiagaraVariableBase & InAttribute)
```

[Разбор связанной реализации](symbols-0371.md#sym-370051)

<a id="sym-362522"></a>

## FNiagaraConstants::IsNiagaraConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 196 · prototype

```
bool FNiagaraConstants::IsNiagaraConstant(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370046)

<a id="sym-362523"></a>

## FNiagaraConstants::GetConstantMetaData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 197 · prototype

```
const FNiagaraVariableMetaData * FNiagaraConstants::GetConstantMetaData(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370047)

<a id="sym-362524"></a>

## FNiagaraConstants::GetKnownConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 199 · prototype

```
const FNiagaraVariable * FNiagaraConstants::GetKnownConstant(const FName & InName,bool bAllowPartialNameMatch)
```

[Разбор связанной реализации](symbols-0371.md#sym-370052)

<a id="sym-362525"></a>

## FNiagaraConstants::GetKnownConstantInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 200 · prototype

```
const FNiagaraKnownConstantInfo FNiagaraConstants::GetKnownConstantInfo(const FName & InName,bool bAllowPartialNameMatch)
```

[Разбор связанной реализации](symbols-0371.md#sym-370053)

<a id="sym-362526"></a>

## FNiagaraConstants::FindStaticSwitchConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 201 · prototype

```
const FNiagaraVariable * FNiagaraConstants::FindStaticSwitchConstant(const FName & InName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370039)

<a id="sym-362527"></a>

## FNiagaraConstants::IsEngineManagedAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraConstants.h, строка 203 · prototype

```
bool FNiagaraConstants::IsEngineManagedAttribute(const FNiagaraVariableBase & Var)
```

[Разбор связанной реализации](symbols-0371.md#sym-370035)

<a id="sym-362528"></a>

## FNDITransformHandlerNoop::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 37 · function

```
void FNDITransformHandlerNoop::TransformPosition(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-362529"></a>

## FNDITransformHandlerNoop::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 38 · function

```
void FNDITransformHandlerNoop::TransformPosition(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-362530"></a>

## FNDITransformHandlerNoop::TransformUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 39 · function

```
void FNDITransformHandlerNoop::TransformUnitVector(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-362531"></a>

## FNDITransformHandlerNoop::TransformUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 40 · function

```
void FNDITransformHandlerNoop::TransformUnitVector(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-362532"></a>

## FNDITransformHandlerNoop::TransformNotUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 41 · function

```
void FNDITransformHandlerNoop::TransformNotUnitVector(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-362533"></a>

## FNDITransformHandlerNoop::TransformNotUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 42 · function

```
void FNDITransformHandlerNoop::TransformNotUnitVector(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-362534"></a>

## FNDITransformHandlerNoop::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 43 · function

```
void FNDITransformHandlerNoop::TransformRotation(FQuat4f & Q1,const FQuat4f & Q2) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-362535"></a>

## FNDITransformHandlerNoop::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 44 · function

```
void FNDITransformHandlerNoop::TransformRotation(FQuat4d & Q1,const FQuat4d & Q2) const
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-362536"></a>

## FNDITransformHandlerNoop::TransformVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 47 · function

```
void FNDITransformHandlerNoop::TransformVector(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-362537"></a>

## FNDITransformHandlerNoop::TransformVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 49 · function

```
void FNDITransformHandlerNoop::TransformVector(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-362538"></a>

## FNDITransformHandler::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 54 · function

```
void FNDITransformHandler::TransformPosition(FVector3f & P,const FMatrix44f & M) const
```

AST · строки 54–54

```
54 Записывает в P значение M.TransformPosition(P)
```

<a id="sym-362539"></a>

## FNDITransformHandler::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 55 · function

```
void FNDITransformHandler::TransformPosition(FVector3d & P,const FMatrix44d & M) const
```

AST · строки 55–55

```
55 Записывает в P значение M.TransformPosition(P)
```

<a id="sym-362540"></a>

## FNDITransformHandler::TransformUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 56 · function

```
void FNDITransformHandler::TransformUnitVector(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 56–56

```
56 Записывает в V значение M.TransformVector(V).GetUnsafeNormal3()
```

<a id="sym-362541"></a>

## FNDITransformHandler::TransformUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 57 · function

```
void FNDITransformHandler::TransformUnitVector(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 57–57

```
57 Записывает в V значение M.TransformVector(V).GetUnsafeNormal3()
```

<a id="sym-362542"></a>

## FNDITransformHandler::TransformNotUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 58 · function

```
void FNDITransformHandler::TransformNotUnitVector(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 58–58

```
58 Записывает в V значение M.TransformVector(V)
```

<a id="sym-362543"></a>

## FNDITransformHandler::TransformNotUnitVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 59 · function

```
void FNDITransformHandler::TransformNotUnitVector(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 59–59

```
59 Записывает в V значение M.TransformVector(V)
```

<a id="sym-362544"></a>

## FNDITransformHandler::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 60 · function

```
void FNDITransformHandler::TransformRotation(FQuat4f & Q1,const FQuat4f & Q2) const
```

AST · строки 60–60

```
60 Записывает в Q1 значение Q2 * Q1
```

<a id="sym-362545"></a>

## FNDITransformHandler::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 61 · function

```
void FNDITransformHandler::TransformRotation(FQuat4d & Q1,const FQuat4d & Q2) const
```

AST · строки 61–61

```
61 Записывает в Q1 значение Q2 * Q1
```

<a id="sym-362546"></a>

## FNDITransformHandler::TransformVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 64 · function

```
void FNDITransformHandler::TransformVector(FVector3f & V,const FMatrix44f & M) const
```

AST · строки 64–64

```
64 Записывает в V значение M.TransformVector(V).GetUnsafeNormal3()
```

<a id="sym-362547"></a>

## FNDITransformHandler::TransformVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 66 · function

```
void FNDITransformHandler::TransformVector(FVector3d & V,const FMatrix44d & M) const
```

AST · строки 66–66

```
66 Записывает в V значение M.TransformVector(V).GetUnsafeNormal3()
```

<a id="sym-362548"></a>

## TNDIExplicitBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 83 · function

```
void TNDIExplicitBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 83–86

```
85 Вызывает NextBinder::template Bind<ParamTypes..., DirectType>(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362549"></a>

## TNDIParamBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 94 · function

```
void TNDIParamBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 94–104

```
96 Если (BindingInfo.InputParamLocations[ParamIdx])
98   Вызывает NextBinder::template Bind<ParamTypes..., VectorVM::FExternalFuncConstHandler<DataType>>(Interface, BindingInfo, InstanceData, OutFunc)
100 Иначе
102   Вызывает NextBinder::template Bind<ParamTypes..., VectorVM::FExternalFuncRegisterHandler<DataType>>(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362550"></a>

## TNDIParamBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 111 · function

```
void TNDIParamBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-362551"></a>

## DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 150 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FNiagaraDataInterfaceFix)
```

Явное объявление · строки 150–150

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNiagaraDataInterfaceFix). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-362552"></a>

## FNiagaraDataInterfaceError::FNiagaraDataInterfaceError

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 154 · function

```
FNiagaraDataInterfaceError::FNiagaraDataInterfaceError(FText InErrorText,FText InErrorSummaryText,FNiagaraDataInterfaceFix InFix)
```

AST · строки 154–161

```
157 Инициализирует — : ErrorText(InErrorText) , ErrorSummaryText(InErrorSummaryText) , Fix(InFix)
161 Пустое тело функции.
```

<a id="sym-362553"></a>

## FNiagaraDataInterfaceError::FNiagaraDataInterfaceError

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 163 · function

```
FNiagaraDataInterfaceError::FNiagaraDataInterfaceError()
```

AST · строки 163–164

```
164 Пустое тело функции.
```

<a id="sym-362554"></a>

## FNiagaraDataInterfaceError::GetErrorFixable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 167 · function

```
bool FNiagaraDataInterfaceError::GetErrorFixable() const
```

Возвращает результат Fix.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Fix.IsBound()
```

<a id="sym-362555"></a>

## FNiagaraDataInterfaceError::TryFixError

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 173 · function

```
bool FNiagaraDataInterfaceError::TryFixError()
```

AST · строки 173–176

```
175 Возвращает Fix.IsBound() ? Fix.Execute() : false
```

<a id="sym-362556"></a>

## FNiagaraDataInterfaceError::GetErrorText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 179 · function

```
FText FNiagaraDataInterfaceError::GetErrorText() const
```

AST · строки 179–182

```
181 Возвращает ErrorText
```

<a id="sym-362557"></a>

## FNiagaraDataInterfaceError::GetErrorSummaryText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 185 · function

```
FText FNiagaraDataInterfaceError::GetErrorSummaryText() const
```

AST · строки 185–188

```
187 Возвращает ErrorSummaryText
```

<a id="sym-362558"></a>

## FNiagaraDataInterfaceError::operator !=

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 190 · function

```
bool FNiagaraDataInterfaceError::operator !=(const FNiagaraDataInterfaceError & Other) const
```

AST · строки 190–193

```
192 Возвращает !(*this == Other)
```

<a id="sym-362559"></a>

## FNiagaraDataInterfaceError::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 195 · function

```
bool FNiagaraDataInterfaceError::operator ==(const FNiagaraDataInterfaceError & Other) const
```

AST · строки 195–198

```
197 Возвращает ErrorText.EqualTo(Other.ErrorText) && ErrorSummaryText.EqualTo(Other.ErrorSummaryText)
```

<a id="sym-362560"></a>

## DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 207 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FNiagaraDataInterfaceFix)
```

Явное объявление · строки 207–207

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNiagaraDataInterfaceFix). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-362561"></a>

## FNiagaraDataInterfaceFeedback::FNiagaraDataInterfaceFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 211 · function

```
FNiagaraDataInterfaceFeedback::FNiagaraDataInterfaceFeedback(FText InFeedbackText,FText InFeedbackSummaryText,FNiagaraDataInterfaceFix InFix)
```

AST · строки 211–218

```
214 Инициализирует — : FeedbackText(InFeedbackText) , FeedbackSummaryText(InFeedbackSummaryText) , Fix(InFix)
218 Пустое тело функции.
```

<a id="sym-362562"></a>

## FNiagaraDataInterfaceFeedback::FNiagaraDataInterfaceFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 220 · function

```
FNiagaraDataInterfaceFeedback::FNiagaraDataInterfaceFeedback()
```

AST · строки 220–221

```
221 Пустое тело функции.
```

<a id="sym-362563"></a>

## FNiagaraDataInterfaceFeedback::GetFeedbackFixable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 224 · function

```
bool FNiagaraDataInterfaceFeedback::GetFeedbackFixable() const
```

Возвращает результат Fix.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Fix.IsBound()
```

<a id="sym-362564"></a>

## FNiagaraDataInterfaceFeedback::TryFixFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 230 · function

```
bool FNiagaraDataInterfaceFeedback::TryFixFeedback()
```

AST · строки 230–233

```
232 Возвращает Fix.IsBound() ? Fix.Execute() : false
```

<a id="sym-362565"></a>

## FNiagaraDataInterfaceFeedback::GetFeedbackText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 236 · function

```
FText FNiagaraDataInterfaceFeedback::GetFeedbackText() const
```

AST · строки 236–239

```
238 Возвращает FeedbackText
```

<a id="sym-362566"></a>

## FNiagaraDataInterfaceFeedback::GetFeedbackSummaryText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 242 · function

```
FText FNiagaraDataInterfaceFeedback::GetFeedbackSummaryText() const
```

AST · строки 242–245

```
244 Возвращает FeedbackSummaryText
```

<a id="sym-362567"></a>

## FNiagaraDataInterfaceFeedback::operator !=

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 247 · function

```
bool FNiagaraDataInterfaceFeedback::operator !=(const FNiagaraDataInterfaceFeedback & Other) const
```

AST · строки 247–250

```
249 Возвращает !(*this == Other)
```

<a id="sym-362568"></a>

## FNiagaraDataInterfaceFeedback::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 252 · function

```
bool FNiagaraDataInterfaceFeedback::operator ==(const FNiagaraDataInterfaceFeedback & Other) const
```

AST · строки 252–255

```
254 Возвращает FeedbackText.EqualTo(Other.FeedbackText) && FeedbackSummaryText.EqualTo(Other.FeedbackSummaryText)
```

<a id="sym-362569"></a>

## FNDIDrawDebugHudContext::FNDIDrawDebugHudContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 269 · function

```
FNDIDrawDebugHudContext::FNDIDrawDebugHudContext(bool bInVerbose,UWorld * InWorld,UCanvas * InCanvas,FNiagaraSystemInstance * InSystemInstance)
```

AST · строки 269–275

```
270 Инициализирует — : bVerbose(bInVerbose) , World(InWorld) , Canvas(InCanvas) , SystemInstance(InSystemInstance)
274 Пустое тело функции.
```

<a id="sym-362570"></a>

## FNDIDrawDebugHudContext::IsVerbose

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 277 · function

```
bool FNDIDrawDebugHudContext::IsVerbose() const
```

AST · строки 277–277

```
277 Возвращает bVerbose
```

<a id="sym-362571"></a>

## FNDIDrawDebugHudContext::GetWorld

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 278 · function

```
UWorld * FNDIDrawDebugHudContext::GetWorld() const
```

AST · строки 278–278

```
278 Возвращает World
```

<a id="sym-362572"></a>

## FNDIDrawDebugHudContext::GetCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 279 · function

```
UCanvas * FNDIDrawDebugHudContext::GetCanvas() const
```

AST · строки 279–279

```
279 Возвращает Canvas
```

<a id="sym-362573"></a>

## FNDIDrawDebugHudContext::GetSystemInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 280 · function

```
const FNiagaraSystemInstance * FNDIDrawDebugHudContext::GetSystemInstance() const
```

AST · строки 280–280

```
280 Возвращает SystemInstance
```

<a id="sym-362574"></a>

## FNDIDrawDebugHudContext::GetOutputString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 281 · function

```
FString & FNDIDrawDebugHudContext::GetOutputString()
```

Границы Ctags · строки 281–281

```
281 Возвращает OutputString
```

<a id="sym-362575"></a>

## FNDIGpuComputeContext::FNDIGpuComputeContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 296 · function

```
FNDIGpuComputeContext::FNDIGpuComputeContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface)
```

AST · строки 296–300

```
297 Инициализирует — : GraphBuilder(InGraphBuilder) , ComputeDispatchInterface(InComputeDispatchInterface)
299 Пустое тело функции.
```

<a id="sym-362576"></a>

## FNDIGpuComputeContext::GetGraphBuilder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 302 · function

```
FRDGBuilder & FNDIGpuComputeContext::GetGraphBuilder() const
```

Границы Ctags · строки 302–302

```
302 Возвращает GraphBuilder
```

<a id="sym-362577"></a>

## FNDIGpuComputeContext::GetRDGExternalAccessQueue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 303 · prototype

```
FRDGExternalAccessQueue & FNDIGpuComputeContext::GetRDGExternalAccessQueue() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370392)

<a id="sym-362578"></a>

## FNDIGpuComputeContext::GetComputeDispatchInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 307 · function

```
const FNiagaraGpuComputeDispatchInterface & FNDIGpuComputeContext::GetComputeDispatchInterface() const
```

Границы Ctags · строки 307–307

```
307 Возвращает ComputeDispatchInterface
```

<a id="sym-362579"></a>

## FNDIGpuComputeResetContext::FNDIGpuComputeResetContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 316 · function

```
FNDIGpuComputeResetContext::FNDIGpuComputeResetContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface,FNiagaraSystemInstanceID InSystemInstanceID)
```

AST · строки 316–320

```
317 Инициализирует — : FNDIGpuComputeContext(InGraphBuilder, InComputeDispatchInterface) , SystemInstanceID(InSystemInstanceID)
319 Пустое тело функции.
```

<a id="sym-362580"></a>

## FNDIGpuComputeResetContext::GetSystemInstanceID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 322 · function

```
FNiagaraSystemInstanceID FNDIGpuComputeResetContext::GetSystemInstanceID() const
```

AST · строки 322–322

```
322 Возвращает SystemInstanceID
```

<a id="sym-362581"></a>

## FNDIGpuComputePrePostStageContext::FNDIGpuComputePrePostStageContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 330 · function

```
FNDIGpuComputePrePostStageContext::FNDIGpuComputePrePostStageContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface,const FNiagaraGPUSystemTick & InSystemTick,const FNiagaraComputeInstanceData & InComputeInstanceData,const FNiagaraSimStageData & InSimStageData)
```

AST · строки 330–336

```
331 Инициализирует — : FNDIGpuComputeContext(InGraphBuilder, InComputeDispatchInterface) , SystemTick(InSystemTick) , ComputeInstanceData(InComputeInstanceData) , SimStageData(InSimStageData)
335 Пустое тело функции.
```

<a id="sym-362582"></a>

## FNDIGpuComputePrePostStageContext::GetComputeInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 338 · function

```
const FNiagaraComputeInstanceData & FNDIGpuComputePrePostStageContext::GetComputeInstanceData() const
```

Границы Ctags · строки 338–338

```
338 Возвращает ComputeInstanceData
```

<a id="sym-362583"></a>

## FNDIGpuComputePrePostStageContext::GetSimStageData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 339 · function

```
const FNiagaraSimStageData & FNDIGpuComputePrePostStageContext::GetSimStageData() const
```

Границы Ctags · строки 339–339

```
339 Возвращает SimStageData
```

<a id="sym-362584"></a>

## FNDIGpuComputePrePostStageContext::GetSystemInstanceID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 341 · prototype

```
FNiagaraSystemInstanceID FNDIGpuComputePrePostStageContext::GetSystemInstanceID() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370393)

<a id="sym-362585"></a>

## FNDIGpuComputePrePostStageContext::GetSystemLWCTile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 342 · prototype

```
FVector3f FNDIGpuComputePrePostStageContext::GetSystemLWCTile() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370394)

<a id="sym-362586"></a>

## FNDIGpuComputePrePostStageContext::IsOutputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 343 · prototype

```
bool FNDIGpuComputePrePostStageContext::IsOutputStage() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370395)

<a id="sym-362587"></a>

## FNDIGpuComputePrePostStageContext::IsInputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 344 · prototype

```
bool FNDIGpuComputePrePostStageContext::IsInputStage() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370396)

<a id="sym-362588"></a>

## FNDIGpuComputePrePostStageContext::IsIterationStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 345 · prototype

```
bool FNDIGpuComputePrePostStageContext::IsIterationStage() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370397)

<a id="sym-362589"></a>

## FNDIGpuComputePrePostStageContext::SetDataInterfaceProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 347 · function

```
void FNDIGpuComputePrePostStageContext::SetDataInterfaceProxy(FNiagaraDataInterfaceProxy * InDataInterfaceProxy)
```

Выполняет присваивание DataInterfaceProxy из InDataInterfaceProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–347

```
347 Записывает в DataInterfaceProxy значение InDataInterfaceProxy
```

<a id="sym-362590"></a>

## FNDIGpuComputePrePostStageContext::GetInstanceCountManager

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 349 · prototype

```
FNiagaraGPUInstanceCountManager & FNDIGpuComputePrePostStageContext::GetInstanceCountManager() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370398)

<a id="sym-362591"></a>

## FNDIGpuComputePreStageContext::FNDIGpuComputePreStageContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 360 · function

```
FNDIGpuComputePreStageContext::FNDIGpuComputePreStageContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface,const FNiagaraGPUSystemTick & InSystemTick,const FNiagaraComputeInstanceData & InComputeInstanceData,const FNiagaraSimStageData & InSimStageData)
```

AST · строки 360–363

```
361 Инициализирует — : FNDIGpuComputePrePostStageContext(InGraphBuilder, InComputeDispatchInterface, InSystemTick, InComputeInstanceData, InSimStageData)
362 Пустое тело функции.
```

<a id="sym-362592"></a>

## FNDIGpuComputePostStageContext::FNDIGpuComputePostStageContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 368 · function

```
FNDIGpuComputePostStageContext::FNDIGpuComputePostStageContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface,const FNiagaraGPUSystemTick & InSystemTick,const FNiagaraComputeInstanceData & InComputeInstanceData,const FNiagaraSimStageData & InSimStageData)
```

AST · строки 368–371

```
369 Инициализирует — : FNDIGpuComputePrePostStageContext(InGraphBuilder, InComputeDispatchInterface, InSystemTick, InComputeInstanceData, InSimStageData)
370 Пустое тело функции.
```

<a id="sym-362593"></a>

## FNDIGpuComputePostSimulateContext::FNDIGpuComputePostSimulateContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 376 · function

```
FNDIGpuComputePostSimulateContext::FNDIGpuComputePostSimulateContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface,FNiagaraSystemInstanceID InSystemInstanceID,bool InFinalPostSimulate)
```

AST · строки 376–381

```
377 Инициализирует — : FNDIGpuComputeContext(InGraphBuilder, InComputeDispatchInterface) , SystemInstanceID(InSystemInstanceID) , bFinalPostSimulate(InFinalPostSimulate)
380 Пустое тело функции.
```

<a id="sym-362594"></a>

## FNDIGpuComputePostSimulateContext::GetSystemInstanceID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 383 · function

```
FNiagaraSystemInstanceID FNDIGpuComputePostSimulateContext::GetSystemInstanceID() const
```

AST · строки 383–383

```
383 Возвращает SystemInstanceID
```

<a id="sym-362595"></a>

## FNDIGpuComputePostSimulateContext::IsFinalPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 384 · function

```
bool FNDIGpuComputePostSimulateContext::IsFinalPostSimulate() const
```

AST · строки 384–384

```
384 Возвращает bFinalPostSimulate
```

<a id="sym-362596"></a>

## FNDIGpuComputePostSimulateContext::GetInstanceCountManager

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 386 · prototype

```
FNiagaraGPUInstanceCountManager & FNDIGpuComputePostSimulateContext::GetInstanceCountManager() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370399)

<a id="sym-362597"></a>

## FNiagaraDataInterfaceProxy::FNiagaraDataInterfaceProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 397 · function

```
FNiagaraDataInterfaceProxy::FNiagaraDataInterfaceProxy()
```

AST · строки 397–397

```
397 Пустое тело функции.
```

<a id="sym-362598"></a>

## FNiagaraDataInterfaceProxy::~FNiagaraDataInterfaceProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 398 · function

```
FNiagaraDataInterfaceProxy::~FNiagaraDataInterfaceProxy()
```

AST · строки 398–403

```
400 Ветка препроцессора — #if NIAGARA_VALIDATE_NDIPROXY_REFS
401   Вызывает checkf(ProxyTickRefs == 0, TEXT("NiagaraDataInterfaceProxy(%p) is still referenced but being destroyed."))
```

<a id="sym-362599"></a>

## FNiagaraDataInterfaceProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 405 · prototype

```
int32 FNiagaraDataInterfaceProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362600"></a>

## FNiagaraDataInterfaceProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 406 · function

```
void FNiagaraDataInterfaceProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 406–406

```
406 Вызывает check(false)
```

<a id="sym-362601"></a>

## FNiagaraDataInterfaceProxy::ResetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 409 · function

```
void FNiagaraDataInterfaceProxy::ResetData(const FNDIGpuComputeResetContext & Context)
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-362602"></a>

## FNiagaraDataInterfaceProxy::PreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 410 · function

```
void FNiagaraDataInterfaceProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-362603"></a>

## FNiagaraDataInterfaceProxy::PostStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 411 · function

```
void FNiagaraDataInterfaceProxy::PostStage(const FNDIGpuComputePostStageContext & Context)
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-362604"></a>

## FNiagaraDataInterfaceProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 412 · function

```
void FNiagaraDataInterfaceProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 412–412

```
412 Пустое тело функции.
```

<a id="sym-362605"></a>

## FNiagaraDataInterfaceProxy::RequiresPreStageFinalize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 414 · function

```
bool FNiagaraDataInterfaceProxy::RequiresPreStageFinalize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 414–414

```
414 Возвращает false
```

<a id="sym-362606"></a>

## FNiagaraDataInterfaceProxy::FinalizePreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 415 · function

```
void FNiagaraDataInterfaceProxy::FinalizePreStage(FRDGBuilder & GraphBuilder,const FNiagaraGpuComputeDispatchInterface & ComputeDispatchInterface)
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-362607"></a>

## FNiagaraDataInterfaceProxy::RequiresPostStageFinalize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 417 · function

```
bool FNiagaraDataInterfaceProxy::RequiresPostStageFinalize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–417

```
417 Возвращает false
```

<a id="sym-362608"></a>

## FNiagaraDataInterfaceProxy::FinalizePostStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 418 · function

```
void FNiagaraDataInterfaceProxy::FinalizePostStage(FRDGBuilder & GraphBuilder,const FNiagaraGpuComputeDispatchInterface & ComputeDispatchInterface)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-362609"></a>

## FNiagaraDataInterfaceProxy::AsIterationProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 420 · function

```
FNiagaraDataInterfaceProxyRW * FNiagaraDataInterfaceProxy::AsIterationProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 420–420

```
420 Возвращает nullptr
```

<a id="sym-362610"></a>

## FNiagaraDataInterfaceProxy::GetSourceDIName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 422 · function

```
FName FNiagaraDataInterfaceProxy::GetSourceDIName() const
```

AST с фрагментами · строки 422–427

```
424 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsInGameThread() || IsInParallelGameThread() ? SourceDIName : SourceDIName_RT;
426 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-362611"></a>

## FNiagaraDataInterfaceProxy::SetSourceDIName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 429 · prototype

```
void FNiagaraDataInterfaceProxy::SetSourceDIName(FName InName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370363)

<a id="sym-362612"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::FNiagaraDataInterfaceSetShaderParametersContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 447 · function

```
FNiagaraDataInterfaceSetShaderParametersContext::FNiagaraDataInterfaceSetShaderParametersContext(FRDGBuilder & InGraphBuilder,const FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface,const FNiagaraGPUSystemTick & InSystemTick,const FNiagaraComputeInstanceData & InComputeInstanceData,const FNiagaraSimStageData & InSimStageData,const FNiagaraShaderRef & InShaderRef,const FNiagaraShaderScriptParametersMetadata & InShaderParametersMetadata,uint8 * InBaseParameters)
```

AST · строки 447–457

```
448 Инициализирует — : GraphBuilder(InGraphBuilder) , ComputeDispatchInterface(InComputeDispatchInterface) , SystemTick(InSystemTick) , ComputeInstanceData(InComputeInstanceData) , SimStageData(InSimStageData) , ShaderRef(InShaderRef) , ShaderParametersMetadata(InShaderParametersMetadata) , BaseParameters(InBaseParameters)
456 Пустое тело функции.
```

<a id="sym-362613"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetGraphBuilder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 459 · function

```
FRDGBuilder & FNiagaraDataInterfaceSetShaderParametersContext::GetGraphBuilder() const
```

Границы Ctags · строки 459–459

```
459 Возвращает GraphBuilder
```

<a id="sym-362614"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetRDGExternalAccessQueue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 460 · prototype

```
FRDGExternalAccessQueue & FNiagaraDataInterfaceSetShaderParametersContext::GetRDGExternalAccessQueue() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370400)

<a id="sym-362615"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 462 · function

```
T & FNiagaraDataInterfaceSetShaderParametersContext::GetProxy() const
```

Границы Ctags · строки 462–462

```
462 Вызывает check(DataInterfaceProxy)
462 Возвращает static_cast<T&>(*DataInterfaceProxy)
```

<a id="sym-362616"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetComputeDispatchInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 463 · function

```
const FNiagaraGpuComputeDispatchInterface & FNiagaraDataInterfaceSetShaderParametersContext::GetComputeDispatchInterface() const
```

Границы Ctags · строки 463–463

```
463 Возвращает ComputeDispatchInterface
```

<a id="sym-362617"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetSystemTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 464 · function

```
const FNiagaraGPUSystemTick & FNiagaraDataInterfaceSetShaderParametersContext::GetSystemTick() const
```

Границы Ctags · строки 464–464

```
464 Возвращает SystemTick
```

<a id="sym-362618"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetComputeInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 465 · function

```
const FNiagaraComputeInstanceData & FNiagaraDataInterfaceSetShaderParametersContext::GetComputeInstanceData() const
```

Границы Ctags · строки 465–465

```
465 Возвращает ComputeInstanceData
```

<a id="sym-362619"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetSimStageData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 466 · function

```
const FNiagaraSimStageData & FNiagaraDataInterfaceSetShaderParametersContext::GetSimStageData() const
```

Границы Ctags · строки 466–466

```
466 Возвращает SimStageData
```

<a id="sym-362620"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetSystemInstanceID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 468 · prototype

```
FNiagaraSystemInstanceID FNiagaraDataInterfaceSetShaderParametersContext::GetSystemInstanceID() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370401)

<a id="sym-362621"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetSystemLWCTile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 469 · prototype

```
FVector3f FNiagaraDataInterfaceSetShaderParametersContext::GetSystemLWCTile() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370402)

<a id="sym-362622"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsResourceBound

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 470 · prototype

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsResourceBound(const void * ResourceAddress) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370403)

<a id="sym-362623"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsParameterBound

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 471 · prototype

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsParameterBound(const void * ParameterAddress) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370404)

<a id="sym-362624"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsOutputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 472 · prototype

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsOutputStage() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370407)

<a id="sym-362625"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsIterationStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 473 · prototype

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsIterationStage() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370408)

<a id="sym-362626"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsStructBound

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 475 · function

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsStructBound(const T * StructAddress) const
```

AST · строки 475–478

```
477 Возвращает IsStructBoundInternal(StructAddress, sizeof(T))
```

<a id="sym-362627"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsStructBound

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 480 · function

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsStructBound(const uint8 * StructAddress,const FShaderParametersMetadata * StructMetadata) const
```

AST · строки 480–483

```
482 Возвращает IsStructBoundInternal(StructAddress, StructMetadata->GetSize())
```

<a id="sym-362628"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetParameterNestedStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 485 · function

```
T * FNiagaraDataInterfaceSetShaderParametersContext::GetParameterNestedStruct() const
```

AST · строки 485–491

```
487 Объявляет — const uint32 StructOffset = Align(ParametersOffset, TShaderParameterStructTypeInfo<T>::Alignment);
488 Записывает в ParametersOffset значение StructOffset + TShaderParameterStructTypeInfo<T>::GetStructMetadata()->GetSize()
490 Возвращает reinterpret_cast<T*>(BaseParameters + StructOffset)
```

<a id="sym-362629"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetParameterIncludedStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 492 · function

```
uint8 * FNiagaraDataInterfaceSetShaderParametersContext::GetParameterIncludedStruct(const FShaderParametersMetadata * StructMetadata) const
```

AST · строки 492–496

```
494 Объявляет — const uint16 StructOffset = GetParameterIncludedStructInternal(StructMetadata);
495 Возвращает BaseParameters + StructOffset
```

<a id="sym-362630"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetParameterIncludedStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 497 · function

```
T * FNiagaraDataInterfaceSetShaderParametersContext::GetParameterIncludedStruct() const
```

AST · строки 497–500

```
499 Возвращает reinterpret_cast<T*>(GetParameterIncludedStruct(TShaderParameterStructTypeInfo<T>::GetStructMetadata()))
```

<a id="sym-362631"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetParameterLooseArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 501 · function

```
TArrayView<T> FNiagaraDataInterfaceSetShaderParametersContext::GetParameterLooseArray(int32 NumElements) const
```

AST · строки 501–506

```
503 Объявляет — const uint32 ArrayOffset = Align(ParametersOffset, SHADER_PARAMETER_ARRAY_ELEMENT_ALIGNMENT);
504 Записывает в ParametersOffset значение ArrayOffset + (sizeof(T) * NumElements)
505 Возвращает TArrayView<T>(reinterpret_cast<T*>(BaseParameters + ArrayOffset), NumElements)
```

<a id="sym-362632"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetShaderStorage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 508 · function

```
const T & FNiagaraDataInterfaceSetShaderParametersContext::GetShaderStorage() const
```

Границы Ctags · строки 508–512

```
510 Вызывает check(ShaderStorage != nullptr)
511 Возвращает static_cast<const T&>(*ShaderStorage)
```

<a id="sym-362633"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::SetDataInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 514 · function

```
void FNiagaraDataInterfaceSetShaderParametersContext::SetDataInterface(FNiagaraDataInterfaceProxy * InDataInterfaceProxy,uint32 InParametersOffset,const FNiagaraDataInterfaceParametersCS * InShaderStorage)
```

AST · строки 514–519

```
516 Записывает в DataInterfaceProxy значение InDataInterfaceProxy
517 Записывает в ParametersOffset значение InParametersOffset
518 Записывает в ShaderStorage значение InShaderStorage
```

<a id="sym-362634"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetDebugString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 523 · prototype

```
FString FNiagaraDataInterfaceSetShaderParametersContext::GetDebugString() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370409)

Комментарий исходника

```
Formats a string with the simulation & stage name
```

<a id="sym-362635"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::IsStructBoundInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 527 · prototype

```
bool FNiagaraDataInterfaceSetShaderParametersContext::IsStructBoundInternal(const void * StructAddress,uint32 StructSize) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370405)

<a id="sym-362636"></a>

## FNiagaraDataInterfaceSetShaderParametersContext::GetParameterIncludedStructInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 528 · prototype

```
uint16 FNiagaraDataInterfaceSetShaderParametersContext::GetParameterIncludedStructInternal(const FShaderParametersMetadata * StructMetadata) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370406)

<a id="sym-362637"></a>

## FNDICpuPrePostStageContext::GetPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 556 · function

```
T * FNDICpuPrePostStageContext::GetPerInstanceData()
```

AST · строки 556–556

```
556 Возвращает reinterpret_cast<T*>(PerInstanceData)
```

<a id="sym-362638"></a>

## FNDIStageTickHandler::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 570 · prototype

```
void FNDIStageTickHandler::Init(ENiagaraScriptUsage ScriptUsage,const FNiagaraScriptRuntimeData * ScriptRuntimeData,FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370365)

<a id="sym-362639"></a>

## FNDIStageTickHandler::PreStageTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 571 · prototype

```
void FNDIStageTickHandler::PreStageTick(FNiagaraSystemInstance * Instance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370366)

<a id="sym-362640"></a>

## FNDIStageTickHandler::PostStageTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 572 · prototype

```
void FNDIStageTickHandler::PostStageTick(FNiagaraSystemInstance * Instance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370367)

<a id="sym-362641"></a>

## FNDIStageTickHandler::Empty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 573 · function

```
void FNDIStageTickHandler::Empty()
```

AST · строки 573–577

```
575 Вызывает PreStageTickList.Empty()
576 Вызывает PostStageTickList.Empty()
```

<a id="sym-362642"></a>

## UNiagaraDataInterface::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 593 · prototype

```
void UNiagaraDataInterface::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0371.md#sym-370374)

<a id="sym-362643"></a>

## UNiagaraDataInterface::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 595 · prototype

```
void UNiagaraDataInterface::PostLoad()
```

[Разбор связанной реализации](symbols-0371.md#sym-370375)

<a id="sym-362644"></a>

## UNiagaraDataInterface::SupportsSetupAndTeardownHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 600 · function

```
bool UNiagaraDataInterface::SupportsSetupAndTeardownHLSL() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 600–600

```
600 Возвращает false
```

<a id="sym-362645"></a>

## UNiagaraDataInterface::GenerateSetupHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 602 · function

```
bool UNiagaraDataInterface::GenerateSetupHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,TConstArrayView<FNiagaraVariable> InArguments,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 602–602

```
602 Возвращает false
```

<a id="sym-362646"></a>

## UNiagaraDataInterface::GenerateTeardownHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 604 · function

```
bool UNiagaraDataInterface::GenerateTeardownHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,TConstArrayView<FNiagaraVariable> InArguments,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 604–604

```
604 Возвращает false
```

<a id="sym-362647"></a>

## UNiagaraDataInterface::SupportsIterationSourceNamespaceAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 606 · function

```
bool UNiagaraDataInterface::SupportsIterationSourceNamespaceAttributesHLSL() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 606–606

```
606 Возвращает false
```

<a id="sym-362648"></a>

## UNiagaraDataInterface::GenerateIterationSourceNamespaceReadAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 608 · function

```
bool UNiagaraDataInterface::GenerateIterationSourceNamespaceReadAttributesHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,const FNiagaraVariable & InIterationSourceVariable,TConstArrayView<FNiagaraVariable> InArguments,TConstArrayView<FNiagaraVariable> InAttributes,TConstArrayView<FString> InAttributeHLSLNames,bool bInSetToDefaults,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 608–608

```
608 Возвращает false
```

<a id="sym-362649"></a>

## UNiagaraDataInterface::GenerateIterationSourceNamespaceWriteAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 610 · function

```
bool UNiagaraDataInterface::GenerateIterationSourceNamespaceWriteAttributesHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,const FNiagaraVariable & InIterationSourceVariable,TConstArrayView<FNiagaraVariable> InArguments,TConstArrayView<FNiagaraVariable> InAttributes,TConstArrayView<FString> InAttributeHLSLNames,TConstArrayView<FNiagaraVariable> InAllAttributes,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 610–610

```
610 Возвращает false
```

<a id="sym-362650"></a>

## UNiagaraDataInterface::GenerateCompilerTagPrefix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 612 · function

```
bool UNiagaraDataInterface::GenerateCompilerTagPrefix(const FNiagaraFunctionSignature & InSignature,FString & OutPrefix) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 612–612

```
612 Возвращает false
```

<a id="sym-362651"></a>

## UNiagaraDataInterface::GetGpuDispatchType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 614 · function

```
ENiagaraGpuDispatchType UNiagaraDataInterface::GetGpuDispatchType() const
```

AST · строки 614–614

```
614 Возвращает ENiagaraGpuDispatchType::OneD
```

<a id="sym-362652"></a>

## UNiagaraDataInterface::GetGpuDispatchNumThreads

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 615 · function

```
FIntVector UNiagaraDataInterface::GetGpuDispatchNumThreads() const
```

Возвращает результат FIntVector с аргументами 64, 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–615

```
615 Возвращает FIntVector(64, 1, 1)
```

<a id="sym-362653"></a>

## UNiagaraDataInterface::GetGpuUseIndirectDispatch

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 616 · function

```
bool UNiagaraDataInterface::GetGpuUseIndirectDispatch() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 616–616

```
616 Возвращает false
```

<a id="sym-362654"></a>

## UNiagaraDataInterface::CacheStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 620 · function

```
void UNiagaraDataInterface::CacheStaticBuffers(struct FNiagaraSystemStaticBuffers & StaticBuffers,bool bIsExternalDataInterface,bool bUsedByCPU,bool bUsedByGPU)
```

AST · строки 620–620

```
620 Пустое тело функции.
```

<a id="sym-362655"></a>

## UNiagaraDataInterface::NeedsGPUContextInit

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 622 · function

```
bool UNiagaraDataInterface::NeedsGPUContextInit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 622–622

```
622 Возвращает false
```

<a id="sym-362656"></a>

## UNiagaraDataInterface::GPUContextInit

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 623 · function

```
bool UNiagaraDataInterface::GPUContextInit(const FNiagaraScriptResolvedDataInterfaceInfo & ResolvedDataInterfaceData,const TArray<FVMExternalFunctionBindingInfo> & CalledFunctions,void * PerInstanceData,FNiagaraSystemInstance * SystemInstance) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 623–623

```
623 Возвращает false
```

<a id="sym-362657"></a>

## UNiagaraDataInterface::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 626 · function

```
bool UNiagaraDataInterface::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 626–626

```
626 Возвращает true
```

<a id="sym-362658"></a>

## UNiagaraDataInterface::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 629 · function

```
void UNiagaraDataInterface::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 629–629

```
629 Пустое тело функции.
```

<a id="sym-362659"></a>

## UNiagaraDataInterface::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 632 · function

```
bool UNiagaraDataInterface::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 632–632

```
632 Возвращает false
```

<a id="sym-362660"></a>

## UNiagaraDataInterface::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 633 · function

```
bool UNiagaraDataInterface::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 633–633

```
633 Возвращает false
```

<a id="sym-362661"></a>

## UNiagaraDataInterface::PreStageTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 636 · function

```
void UNiagaraDataInterface::PreStageTick(FNDICpuPreStageContext & Context)
```

AST · строки 636–636

```
636 Пустое тело функции.
```

<a id="sym-362662"></a>

## UNiagaraDataInterface::PostStageTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 639 · function

```
void UNiagaraDataInterface::PostStageTick(FNDICpuPostStageContext & Context)
```

AST · строки 639–639

```
639 Пустое тело функции.
```

<a id="sym-362663"></a>

## UNiagaraDataInterface::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 643 · prototype

```
bool UNiagaraDataInterface::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370371)

Комментарий исходника

```
Allows the generic class defaults version of this class to specify any dependencies/version/etc that might invalidate the compile. It should never depend on the value of specific properties.
```

<a id="sym-362664"></a>

## UNiagaraDataInterface::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 648 · prototype

```
void UNiagaraDataInterface::ModifyCompilationEnvironment(EShaderPlatform ShaderPlatform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370372)

Комментарий исходника

```
Allows data interfaces to influence the compilation of GPU shaders and is only called on the CDO object not the instance.
```

<a id="sym-362665"></a>

## UNiagaraDataInterface::ShouldCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 651 · function

```
bool UNiagaraDataInterface::ShouldCompile(EShaderPlatform ShaderPlatform) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 651–651

```
651 Возвращает true
```

<a id="sym-362666"></a>

## UNiagaraDataInterface::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 665 · function

```
void UNiagaraDataInterface::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает check(false)
```

<a id="sym-362667"></a>

## UNiagaraDataInterface::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 674 · function

```
int32 UNiagaraDataInterface::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 674–682

```
676 Если (!Proxy)
678   Возвращает 0
680 Вызывает check(Proxy)
681 Возвращает Proxy->PerInstanceDataPassedToRenderThreadSize()
```

<a id="sym-362668"></a>

## UNiagaraDataInterface::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 688 · function

```
int32 UNiagaraDataInterface::PerInstanceDataSize() const
```

AST · строки 688–688

```
688 Возвращает 0
```

<a id="sym-362669"></a>

## UNiagaraDataInterface::GetFunctionSignatures

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 694 · prototype

```
void UNiagaraDataInterface::GetFunctionSignatures(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370385)

Комментарий исходника

```
Gets all the available functions for this data interface.
```

<a id="sym-362670"></a>

## UNiagaraDataInterface::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 698 · function

```
void UNiagaraDataInterface::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

Границы Ctags · строки 698–698

```
698 Пустое тело функции.
```

<a id="sym-362671"></a>

## UNiagaraDataInterface::CopyTo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 701 · prototype

```
bool UNiagaraDataInterface::CopyTo(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370376)

Комментарий исходника

```
Copies the contents of this DataInterface to another.
```

<a id="sym-362672"></a>

## UNiagaraDataInterface::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 704 · prototype

```
bool UNiagaraDataInterface::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370377)

Комментарий исходника

```
Determines if this DataInterface is the same as another.
```

<a id="sym-362673"></a>

## UNiagaraDataInterface::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 706 · function

```
bool UNiagaraDataInterface::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 706–706

```
706 Возвращает false
```

<a id="sym-362674"></a>

## UNiagaraDataInterface::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 708 · function

```
bool UNiagaraDataInterface::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 708–708

```
708 Возвращает false
```

<a id="sym-362675"></a>

## UNiagaraDataInterface::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 709 · function

```
bool UNiagaraDataInterface::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 709–709

```
709 Возвращает false
```

<a id="sym-362676"></a>

## UNiagaraDataInterface::HasPreStageTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 710 · function

```
bool UNiagaraDataInterface::HasPreStageTick(ENiagaraScriptUsage Usage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 710–710

```
710 Возвращает false
```

<a id="sym-362677"></a>

## UNiagaraDataInterface::HasPostStageTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 711 · function

```
bool UNiagaraDataInterface::HasPostStageTick(ENiagaraScriptUsage Usage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 711–711

```
711 Возвращает false
```

<a id="sym-362678"></a>

## UNiagaraDataInterface::PostCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 714 · function

```
void UNiagaraDataInterface::PostCompile()
```

AST · строки 714–714

```
714 Пустое тело функции.
```

<a id="sym-362679"></a>

## UNiagaraDataInterface::PostCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 717 · function

```
void UNiagaraDataInterface::PostCompile(const UNiagaraSystem & OwningSystem)
```

AST с фрагментами · строки 717–722

```
719 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PostCompile();
721 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-362680"></a>

## UNiagaraDataInterface::PostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 728 · function

```
bool UNiagaraDataInterface::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 728–728

```
728 Возвращает true
```

<a id="sym-362681"></a>

## UNiagaraDataInterface::PostStageCanOverlapTickGroups

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 734 · function

```
bool UNiagaraDataInterface::PostStageCanOverlapTickGroups() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 734–734

```
734 Возвращает true
```

<a id="sym-362682"></a>

## UNiagaraDataInterface::RequiresDistanceFieldData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 737 · function

```
bool UNiagaraDataInterface::RequiresDistanceFieldData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 737–737

```
737 Возвращает false
```

<a id="sym-362683"></a>

## UNiagaraDataInterface::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 739 · function

```
bool UNiagaraDataInterface::RequiresGlobalDistanceField() const
```

AST с фрагментами · строки 739–744

```
741 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RequiresDistanceFieldData();
743 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-362684"></a>

## UNiagaraDataInterface::RequiresDepthBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 745 · function

```
bool UNiagaraDataInterface::RequiresDepthBuffer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 745–745

```
745 Возвращает false
```

<a id="sym-362685"></a>

## UNiagaraDataInterface::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 746 · function

```
bool UNiagaraDataInterface::RequiresEarlyViewData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 746–746

```
746 Возвращает false
```

<a id="sym-362686"></a>

## UNiagaraDataInterface::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 747 · function

```
bool UNiagaraDataInterface::RequiresRayTracingScene() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 747–747

```
747 Возвращает false
```

<a id="sym-362687"></a>

## UNiagaraDataInterface::RequiresCurrentFrameNDC

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 748 · function

```
bool UNiagaraDataInterface::RequiresCurrentFrameNDC() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 748–748

```
748 Возвращает false
```

<a id="sym-362688"></a>

## UNiagaraDataInterface::GetGpuCountBufferEstimate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 751 · function

```
uint32 UNiagaraDataInterface::GetGpuCountBufferEstimate() const
```

AST · строки 751–751

```
751 Возвращает 0
```

<a id="sym-362689"></a>

## UNiagaraDataInterface::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 753 · function

```
bool UNiagaraDataInterface::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 753–753

```
753 Возвращает false
```

<a id="sym-362690"></a>

## UNiagaraDataInterface::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 754 · function

```
ETickingGroup UNiagaraDataInterface::CalculateTickGroup(const void * PerInstanceData) const
```

AST · строки 754–754

```
754 Возвращает NiagaraFirstTickGroup
```

<a id="sym-362691"></a>

## UNiagaraDataInterface::HasTickGroupPostreqs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 755 · function

```
bool UNiagaraDataInterface::HasTickGroupPostreqs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 755–755

```
755 Возвращает false
```

<a id="sym-362692"></a>

## UNiagaraDataInterface::CalculateFinalTickGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 756 · function

```
ETickingGroup UNiagaraDataInterface::CalculateFinalTickGroup(const void * PerInstanceData) const
```

AST · строки 756–756

```
756 Возвращает NiagaraLastTickGroup
```

<a id="sym-362693"></a>

## UNiagaraDataInterface::IsDataInterfaceType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 759 · prototype

```
bool UNiagaraDataInterface::IsDataInterfaceType(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0371.md#sym-370378)

Комментарий исходника

```
Determines if this type definition matches to a known data interface type.
```

<a id="sym-362694"></a>

## UNiagaraDataInterface::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 763 · function

```
void UNiagaraDataInterface::GetCommonHLSL(FString & OutHLSL)
```

AST · строки 763–765

```
764 Пустое тело функции.
```

<a id="sym-362695"></a>

## UNiagaraDataInterface::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 767 · prototype

```
void UNiagaraDataInterface::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370381)

<a id="sym-362696"></a>

## UNiagaraDataInterface::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 769 · prototype

```
bool UNiagaraDataInterface::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370382)

<a id="sym-362697"></a>

## UNiagaraDataInterface::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 771 · function

```
void UNiagaraDataInterface::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 771–773

```
772 Пустое тело функции.
```

<a id="sym-362698"></a>

## UNiagaraDataInterface::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 775 · function

```
bool UNiagaraDataInterface::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 775–778

```
777 Возвращает false
```

<a id="sym-362699"></a>

## UNiagaraDataInterface::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 784 · function

```
bool UNiagaraDataInterface::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 784–787

```
786 Возвращает false
```

<a id="sym-362700"></a>

## UNiagaraDataInterface::AppendTemplateHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 790 · prototype

```
void UNiagaraDataInterface::AppendTemplateHLSL(FString & OutHLSL,const TCHAR * TemplateShaderFile,const TMap<FString,FStringFormatArg> & TemplateArgs) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370379)

Комментарий исходника

```
Formats and appends a template file onto the output HLSL
```

<a id="sym-362701"></a>

## UNiagaraDataInterface::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 800 · function

```
void UNiagaraDataInterface::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

AST с фрагментами · строки 800–805

```
802 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DrawDebugHud(DebugHudContext.GetCanvas(), const_cast<FNiagaraSystemInstance*>(DebugHudContext.GetSystemInstance()), DebugHudContext.GetOutputString(), DebugHudContext.IsVerbose());
804 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-362702"></a>

## UNiagaraDataInterface::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 809 · function

```
void UNiagaraDataInterface::DrawDebugHud(UCanvas * Canvas,FNiagaraSystemInstance * SystemInstance,FString & VariableDataString,bool bVerbose) const
```

AST · строки 809–809

```
809 Пустое тело функции.
```

<a id="sym-362703"></a>

## UNiagaraDataInterface::GetErrors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 814 · function

```
TArray<FNiagaraDataInterfaceError> UNiagaraDataInterface::GetErrors()
```

AST · строки 814–814

```
814 Возвращает TArray<FNiagaraDataInterfaceError>()
```

<a id="sym-362704"></a>

## UNiagaraDataInterface::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 822 · prototype

```
void UNiagaraDataInterface::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0371.md#sym-370383)

Комментарий исходника

```
Query the data interface to give feedback to the end user. 
Note that the default implementation, just calls GetErrors on the DataInterface, but derived classes can do much more.
Also, InAsset or InComponent may be null values, as the UI for DataInterfaces is displayed in a variety of locations. 
In these cases, only provide information that is relevant to that context.
```

<a id="sym-362705"></a>

## UNiagaraDataInterface::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 824 · prototype

```
void UNiagaraDataInterface::GetFeedback(UNiagaraDataInterface * DataInterface,TArray<FNiagaraDataInterfaceError> & Errors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0371.md#sym-370384)

<a id="sym-362706"></a>

## UNiagaraDataInterface::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 828 · prototype

```
void UNiagaraDataInterface::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0371.md#sym-370386)

Комментарий исходника

```
Validates a function being compiled and allows interface classes to post custom compile errors when their API changes.
```

<a id="sym-362707"></a>

## UNiagaraDataInterface::RefreshErrors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 830 · prototype

```
void UNiagaraDataInterface::RefreshErrors()
```

[Разбор связанной реализации](symbols-0371.md#sym-370389)

<a id="sym-362708"></a>

## UNiagaraDataInterface::OnErrorsRefreshed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 832 · prototype

```
FSimpleMulticastDelegate & UNiagaraDataInterface::OnErrorsRefreshed()
```

[Разбор связанной реализации](symbols-0371.md#sym-370390)

<a id="sym-362709"></a>

## UNiagaraDataInterface::GetAssetTagsForContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 837 · prototype

```
void UNiagaraDataInterface::GetAssetTagsForContext(const UObject * InAsset,FGuid AssetVersion,const TArray<const UNiagaraDataInterface * > & InProperties,TMap<FName,uint32> & NumericKeys,TMap<FName,FString> & StringKeys) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370373)

Комментарий исходника

```
Method to add asset tags that are specific to this data interface. By default we add in how many instances of this class exist in the list.
```

<a id="sym-362710"></a>

## UNiagaraDataInterface::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 838 · function

```
bool UNiagaraDataInterface::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 838–838

```
838 Возвращает false
```

<a id="sym-362711"></a>

## UNiagaraDataInterface::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 839 · function

```
void UNiagaraDataInterface::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

AST · строки 839–839

```
839 Пустое тело функции.
```

<a id="sym-362712"></a>

## UNiagaraDataInterface::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 840 · function

```
bool UNiagaraDataInterface::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 840–840

```
840 Возвращает false
```

<a id="sym-362713"></a>

## UNiagaraDataInterface::CanRenderVariablesToCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 842 · function

```
bool UNiagaraDataInterface::CanRenderVariablesToCanvas() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 842–842

```
842 Возвращает false
```

<a id="sym-362714"></a>

## UNiagaraDataInterface::GetCanvasVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 843 · function

```
void UNiagaraDataInterface::GetCanvasVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

AST · строки 843–843

```
843 Пустое тело функции.
```

<a id="sym-362715"></a>

## UNiagaraDataInterface::RenderVariableToCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 844 · function

```
bool UNiagaraDataInterface::RenderVariableToCanvas(FNiagaraSystemInstanceID SystemInstanceID,FName VariableName,class FCanvas * Canvas,const FIntRect & DrawRect) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 844–844

```
844 Возвращает false
```

<a id="sym-362716"></a>

## UNiagaraDataInterface::GetProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 846 · function

```
FNiagaraDataInterfaceProxy * UNiagaraDataInterface::GetProxy()
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает Proxy.Get()
```

<a id="sym-362717"></a>

## UNiagaraDataInterface::GetEmitterDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 855 · function

```
void UNiagaraDataInterface::GetEmitterDependencies(UNiagaraSystem * Asset,TArray<FVersionedNiagaraEmitter> & Dependencies) const
```

AST · строки 855–855

```
855 Пустое тело функции.
```

<a id="sym-362718"></a>

## UNiagaraDataInterface::ReadsEmitterParticleData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 858 · function

```
bool UNiagaraDataInterface::ReadsEmitterParticleData(const FString & EmitterName) const
```

AST · строки 858–864

```
860 Объявляет — TArray<FString> EmitterReferences;
861 Вызывает GetEmitterReferencesByName(EmitterReferences)
863 Возвращает EmitterReferences.Contains(EmitterName)
```

<a id="sym-362719"></a>

## UNiagaraDataInterface::GetEmitterReferencesByName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 866 · function

```
void UNiagaraDataInterface::GetEmitterReferencesByName(TArray<FString> & EmitterReferences) const
```

Границы Ctags · строки 866–866

```
866 Пустое тело функции.
```

<a id="sym-362720"></a>

## UNiagaraDataInterface::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 872 · function

```
void UNiagaraDataInterface::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 872–872

```
872 Пустое тело функции.
```

<a id="sym-362721"></a>

## UNiagaraDataInterface::BuildObjectFlagsForOwner

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 874 · prototype

```
EObjectFlags UNiagaraDataInterface::BuildObjectFlagsForOwner(UObject * OwnerObject,EObjectFlags DefaultFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0371.md#sym-370391)

<a id="sym-362722"></a>

## UNiagaraDataInterface::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 877 · function

```
void UNiagaraDataInterface::PushToRenderThreadImpl()
```

AST · строки 877–877

```
877 Пустое тело функции.
```

<a id="sym-362723"></a>

## UNiagaraDataInterface::GetFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 882 · function

```
void UNiagaraDataInterface::GetFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions)
```

AST · строки 882–887

```
884 Ветка препроцессора — #if WITH_EDITORONLY_DATA
885   Вызывает GetFunctionsInternal(OutFunctions)
```

<a id="sym-362724"></a>

## UNiagaraDataInterface::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 890 · function

```
void UNiagaraDataInterface::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

Границы Ctags · строки 890–890

```
890 Пустое тело функции.
```

<a id="sym-362725"></a>

## UNiagaraDataInterface::PushToRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 894 · function

```
void UNiagaraDataInterface::PushToRenderThread()
```

AST · строки 894–901

```
896 Если (bUsedWithGPUScript && bRenderDataDirty)
898   Вызывает PushToRenderThreadImpl()
899   Записывает в bRenderDataDirty значение false
```

<a id="sym-362726"></a>

## UNiagaraDataInterface::MarkRenderDataDirty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 903 · function

```
void UNiagaraDataInterface::MarkRenderDataDirty()
```

AST · строки 903–907

```
905 Записывает в bRenderDataDirty значение true
906 Вызывает PushToRenderThread()
```

<a id="sym-362727"></a>

## UNiagaraDataInterface::SetUsedWithCPUScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 909 · function

```
void UNiagaraDataInterface::SetUsedWithCPUScript(bool bUsed=true)
```

AST · строки 909–913

```
911 Вызывает check(IsInGameThread())
912 Записывает в bUsedWithCPUScript значение bUsed
```

<a id="sym-362728"></a>

## UNiagaraDataInterface::SetUsedWithGPUScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 915 · function

```
void UNiagaraDataInterface::SetUsedWithGPUScript(bool bUsed=true)
```

AST · строки 915–920

```
917 Вызывает check(IsInGameThread())
918 Записывает в bUsedWithGPUScript значение bUsed
919 Вызывает PushToRenderThread()
```

<a id="sym-362729"></a>

## UNiagaraDataInterface::IsUsedByCPUEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 923 · function

```
bool UNiagaraDataInterface::IsUsedByCPUEmitter() const
```

AST · строки 923–923

```
923 Возвращает bUsedWithCPUScript
```

<a id="sym-362730"></a>

## UNiagaraDataInterface::IsUsedByGPUEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 925 · function

```
bool UNiagaraDataInterface::IsUsedByGPUEmitter() const
```

AST · строки 925–925

```
925 Возвращает bUsedWithGPUScript
```

<a id="sym-362731"></a>

## UNiagaraDataInterface::IsUsedWithCPUEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 927 · function

```
bool UNiagaraDataInterface::IsUsedWithCPUEmitter() const
```

AST · строки 927–927

```
927 Возвращает bUsedWithCPUScript
```

<a id="sym-362732"></a>

## UNiagaraDataInterface::IsUsedWithGPUEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 929 · function

```
bool UNiagaraDataInterface::IsUsedWithGPUEmitter() const
```

AST · строки 929–929

```
929 Возвращает bUsedWithGPUScript
```

<a id="sym-362733"></a>

## UNiagaraDataInterface::IsUsedWithCPUScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 932 · function

```
bool UNiagaraDataInterface::IsUsedWithCPUScript() const
```

AST · строки 932–932

```
932 Возвращает bUsedWithCPUScript
```

<a id="sym-362734"></a>

## UNiagaraDataInterface::IsUsedWithGPUScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 934 · function

```
bool UNiagaraDataInterface::IsUsedWithGPUScript() const
```

AST · строки 934–934

```
934 Возвращает bUsedWithGPUScript
```

<a id="sym-362735"></a>

## UNiagaraDataInterface::GetProxyAs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 938 · function

```
T * UNiagaraDataInterface::GetProxyAs()
```

AST · строки 938–943

```
940 Объявляет — T* TypedProxy = static_cast<T*>(Proxy.Get());
941 Вызывает check(TypedProxy != nullptr)
942 Возвращает TypedProxy
```

<a id="sym-362736"></a>

## UNiagaraDataInterface::GetProxyAs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 946 · function

```
const T * UNiagaraDataInterface::GetProxyAs() const
```

AST · строки 946–951

```
948 Объявляет — const T* TypedProxy = static_cast<const T*>(Proxy.Get());
949 Вызывает check(TypedProxy != nullptr)
950 Возвращает TypedProxy
```

<a id="sym-362737"></a>

## UNiagaraDataInterface::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 953 · prototype

```
bool UNiagaraDataInterface::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370380)

<a id="sym-362738"></a>

## FNDIParameter::FNDIParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 976 · prototype

```
FNDIParameter::FNDIParameter(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0363.md#sym-362741)

<a id="sym-362739"></a>

## FNDIParameter::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 977 · prototype

```
void FNDIParameter::GetAndAdvance(T & OutValue)
```

Явное объявление · строки 977–977

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362740"></a>

## FNDIParameter::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 978 · prototype

```
bool FNDIParameter::IsConstant() const
```

[Разбор связанной реализации](symbols-0363.md#sym-362743)

<a id="sym-362741"></a>

## FNDIParameter::FNDIParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 990 · function

```
FNDIParameter::FNDIParameter(FVectorVMExternalFunctionContext & InContext)
```

AST · строки 990–996

```
991 Инициализирует — : Context(InContext)
993 Вызывает Seed1Param.Init(Context)
994 Вызывает Seed2Param.Init(Context)
995 Вызывает Seed3Param.Init(Context)
```

<a id="sym-362742"></a>

## FNDIParameter::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 998 · function

```
void FNDIParameter::GetAndAdvance(FNiagaraRandInfo & OutValue)
```

AST · строки 998–1003

```
1000 Записывает в OutValue.Seed1 значение Seed1Param.GetAndAdvance()
1001 Записывает в OutValue.Seed2 значение Seed2Param.GetAndAdvance()
1002 Записывает в OutValue.Seed3 значение Seed3Param.GetAndAdvance()
```

<a id="sym-362743"></a>

## FNDIParameter::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1006 · function

```
bool FNDIParameter::IsConstant() const
```

AST · строки 1006–1009

```
1008 Возвращает Seed1Param.IsConstant() && Seed2Param.IsConstant() && Seed3Param.IsConstant()
```

<a id="sym-362744"></a>

## FNDIRandomStreamPolicy::FNDIRandomStreamPolicy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1015 · function

```
FNDIRandomStreamPolicy::FNDIRandomStreamPolicy(FVectorVMExternalFunctionContext & InContext)
```

AST · строки 1015–1015

```
1015 Инициализирует — : Context(InContext)
1015 Пустое тело функции.
```

<a id="sym-362745"></a>

## FNDIRandomStreamPolicy::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1017 · function

```
void FNDIRandomStreamPolicy::GetAndAdvance()
```

AST · строки 1017–1017

```
1017 Пустое тело функции.
```

<a id="sym-362746"></a>

## FNDIRandomStreamPolicy::IsDeterministic

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1018 · function

```
bool FNDIRandomStreamPolicy::IsDeterministic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1018–1018

```
1018 Возвращает false
```

<a id="sym-362747"></a>

## FNDIRandomStreamPolicy::Rand4

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1019 · function

```
FVector4 FNDIRandomStreamPolicy::Rand4(int32 InstanceIndex) const
```

AST · строки 1019–1019

```
1019 Возвращает FVector4(Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction())
```

<a id="sym-362748"></a>

## FNDIRandomStreamPolicy::Rand3

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1020 · function

```
FVector FNDIRandomStreamPolicy::Rand3(int32 InstanceIndex) const
```

AST · строки 1020–1020

```
1020 Возвращает FVector(Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction())
```

<a id="sym-362749"></a>

## FNDIRandomStreamPolicy::Rand2

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1021 · function

```
FVector2D FNDIRandomStreamPolicy::Rand2(int32 InstanceIndex) const
```

AST · строки 1021–1021

```
1021 Возвращает FVector2D(Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction())
```

<a id="sym-362750"></a>

## FNDIRandomStreamPolicy::Rand

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1022 · function

```
float FNDIRandomStreamPolicy::Rand(int32 InstanceIndex) const
```

AST · строки 1022–1022

```
1022 Возвращает Context.GetRandStream().GetFraction()
```

<a id="sym-362751"></a>

## FNDIRandomInfoPolicy::FNDIRandomInfoPolicy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1030 · function

```
FNDIRandomInfoPolicy::FNDIRandomInfoPolicy(FVectorVMExternalFunctionContext & InContext)
```

AST · строки 1030–1033

```
1031 Инициализирует — : Context(InContext) , RandParam(InContext)
1033 Пустое тело функции.
```

<a id="sym-362752"></a>

## FNDIRandomInfoPolicy::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1035 · function

```
void FNDIRandomInfoPolicy::GetAndAdvance()
```

Передаёт управление RandParam.GetAndAdvance с аргументами RandInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1035–1035

```
1035 Вызывает RandParam.GetAndAdvance(RandInfo)
```

<a id="sym-362753"></a>

## FNDIRandomInfoPolicy::IsDeterministic

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1036 · function

```
bool FNDIRandomInfoPolicy::IsDeterministic() const
```

Результат определяет оператор != для левого операнда RandInfo.Seed3 и правого операнда INDEX_NONE.

AST · строки 1036–1036

```
1036 Возвращает RandInfo.Seed3 != INDEX_NONE
```

<a id="sym-362754"></a>

## FNDIRandomInfoPolicy::Rand4

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1039 · function

```
FVector4f FNDIRandomInfoPolicy::Rand4(int32 InstanceIndex) const
```

AST · строки 1039–1073

```
1041 Если (IsDeterministic())
1043   Объявляет — int32 RandomCounter = Context.GetRandCounters()[InstanceIndex]++;
1045   Объявляет — FIntVector4 v = FIntVector4(RandomCounter, RandInfo.Seed1, RandInfo.Seed2, RandInfo.Seed3) * 1664525 + FIntVector4(1013904223);
1047   Обновляет v.X операцией += с v.Y * v.W
1048   Обновляет v.Y операцией += с v.Z * v.X
1049   Обновляет v.Z операцией += с v.X * v.Y
1050   Обновляет v.W операцией += с v.Y * v.Z
1051   Обновляет v.X операцией += с v.Y * v.W
1052   Обновляет v.Y операцией += с v.Z * v.X
1053   Обновляет v.Z операцией += с v.X * v.Y
1054   Обновляет v.W операцией += с v.Y * v.Z
1061   Объявляет — FVector4f OutValue;
1062   Записывает в OutValue.X значение float((v.X >> 8) & 0x00ffffff) / 16777216.0f
1063   Записывает в OutValue.Y значение float((v.Y >> 8) & 0x00ffffff) / 16777216.0f
1064   Записывает в OutValue.Z значение float((v.Z >> 8) & 0x00ffffff) / 16777216.0f
1065   Записывает в OutValue.W значение float((v.W >> 8) & 0x00ffffff) / 16777216.0f
1066   Возвращает OutValue
1069 Иначе
1071   Возвращает FVector4f(Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction())
```

<a id="sym-362755"></a>

## FNDIRandomInfoPolicy::Rand3

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1075 · function

```
FVector3f FNDIRandomInfoPolicy::Rand3(int32 InstanceIndex) const
```

AST · строки 1075–1100

```
1077 Если (IsDeterministic())
1079   Объявляет — int32 RandomCounter = Context.GetRandCounters()[InstanceIndex]++;
1081   Объявляет — FIntVector v = FIntVector(RandInfo.Seed1, RandInfo.Seed2, RandomCounter | (RandInfo.Seed3 << 16)) * 1664525 + FIntVector(1013904223);
1083   Обновляет v.X операцией += с v.Y * v.Z
1084   Обновляет v.Y операцией += с v.Z * v.X
1085   Обновляет v.Z операцией += с v.X * v.Y
1086   Обновляет v.X операцией += с v.Y * v.Z
1087   Обновляет v.Y операцией += с v.Z * v.X
1088   Обновляет v.Z операцией += с v.X * v.Y
1090   Объявляет — FVector3f OutValue;
1091   Записывает в OutValue.X значение float((v.X >> 8) & 0x00ffffff) / 16777216.0f
1092   Записывает в OutValue.Y значение float((v.Y >> 8) & 0x00ffffff) / 16777216.0f
1093   Записывает в OutValue.Z значение float((v.Z >> 8) & 0x00ffffff) / 16777216.0f
1094   Возвращает OutValue
1096 Иначе
1098   Возвращает FVector3f(Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction())
```

<a id="sym-362756"></a>

## FNDIRandomInfoPolicy::Rand2

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1102 · function

```
FVector2f FNDIRandomInfoPolicy::Rand2(int32 InstanceIndex) const
```

AST · строки 1102–1113

```
1104 Если (IsDeterministic())
1106   Объявляет — FVector3f Rand3D = Rand3(InstanceIndex);
1107   Возвращает FVector2f(Rand3D.X, Rand3D.Y)
1109 Иначе
1111   Возвращает FVector2f(Context.GetRandStream().GetFraction(), Context.GetRandStream().GetFraction())
```

<a id="sym-362757"></a>

## FNDIRandomInfoPolicy::Rand

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1115 · function

```
float FNDIRandomInfoPolicy::Rand(int32 InstanceIndex) const
```

AST · строки 1115–1125

```
1117 Если (IsDeterministic())
1119   Возвращает Rand3(InstanceIndex).X
1121 Иначе
1123   Возвращает Context.GetRandStream().GetFraction()
```

<a id="sym-362758"></a>

## TNDIRandomHelper::TNDIRandomHelper

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1135 · function

```
TNDIRandomHelper::TNDIRandomHelper(FVectorVMExternalFunctionContext & InContext)
```

AST · строки 1135–1138

```
1136 Инициализирует — : TRandomPolicy(InContext)
1137 Пустое тело функции.
```

<a id="sym-362759"></a>

## TNDIRandomHelper::RandRange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1140 · function

```
FVector4 TNDIRandomHelper::RandRange(int32 InstanceIndex,FVector4 Min,FVector4 Max) const
```

AST · строки 1140–1144

```
1142 Объявляет — FVector4 Range = Max - Min;
1143 Возвращает Min + (TRandomPolicy::Rand(InstanceIndex) * Range)
```

<a id="sym-362760"></a>

## TNDIRandomHelper::RandRange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1146 · function

```
FVector TNDIRandomHelper::RandRange(int32 InstanceIndex,FVector Min,FVector Max) const
```

AST · строки 1146–1150

```
1148 Объявляет — FVector Range = Max - Min;
1149 Возвращает Min + (TRandomPolicy::Rand(InstanceIndex) * Range)
```

<a id="sym-362761"></a>

## TNDIRandomHelper::RandRange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1152 · function

```
FVector2D TNDIRandomHelper::RandRange(int32 InstanceIndex,FVector2D Min,FVector2D Max) const
```

AST · строки 1152–1156

```
1154 Объявляет — FVector2D Range = Max - Min;
1155 Возвращает Min + (TRandomPolicy::Rand(InstanceIndex) * Range)
```

<a id="sym-362762"></a>

## TNDIRandomHelper::RandRange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1158 · function

```
float TNDIRandomHelper::RandRange(int32 InstanceIndex,float Min,float Max) const
```

AST · строки 1158–1162

```
1160 Объявляет — float Range = Max - Min;
1161 Возвращает Min + (TRandomPolicy::Rand(InstanceIndex) * Range)
```

<a id="sym-362763"></a>

## TNDIRandomHelper::RandRange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1164 · function

```
int32 TNDIRandomHelper::RandRange(int32 InstanceIndex,int32 Min,int32 Max) const
```

AST · строки 1164–1171

```
1169 Объявляет — int32 Range = Max - Min;
1170 Возвращает Min + (int(TRandomPolicy::Rand(InstanceIndex) * (Range + 1)))
```

<a id="sym-362764"></a>

## TNDIRandomHelper::RandomBarycentricCoord

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1173 · function

```
FVector3f TNDIRandomHelper::RandomBarycentricCoord(int32 InstanceIndex) const
```

AST · строки 1173–1180

```
1177 Объявляет — FVector2f r = FVector2f(TRandomPolicy::Rand2(InstanceIndex));
1178 Объявляет — float sqrt0 = FMath::Sqrt(r.X);
1179 Возвращает FVector3f(1.0f - sqrt0, sqrt0 * (1.0f - r.Y), r.Y * sqrt0)
```

<a id="sym-362765"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1192 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1192–1192

```
1192 Инициализирует — : Data(Context)
1192 Пустое тело функции.
```

<a id="sym-362766"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1193 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1193–1193

```
1193 Пустое тело функции.
```

<a id="sym-362767"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1194 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1194–1194

```
1194 Операция — new(this)FNDIInputParam<T>(Context)
```

<a id="sym-362768"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1195 · function

```
T FNDIInputParam::GetAndAdvance()
```

Возвращает результат Data.GetAndAdvance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1195

```
1195 Возвращает Data.GetAndAdvance()
```

<a id="sym-362769"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1196 · function

```
T FNDIInputParam::Get()
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1196

```
1196 Возвращает Data.Get()
```

<a id="sym-362770"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1197 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

Возвращает результат Data.Advance с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1197

```
1197 Возвращает Data.Advance(Count)
```

<a id="sym-362771"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1198 · function

```
bool FNDIInputParam::IsConstant() const
```

Возвращает результат Data.IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1198

```
1198 Возвращает Data.IsConstant()
```

<a id="sym-362772"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1199 · function

```
void FNDIInputParam::Reset()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1199–1199

```
1199 Вызывает Data.Reset()
```

<a id="sym-362773"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1206 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1206–1206

```
1206 Инициализирует — : Data(Context)
1206 Пустое тело функции.
```

<a id="sym-362774"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1207 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1207–1207

```
1207 Пустое тело функции.
```

<a id="sym-362775"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1208 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1208–1208

```
1208 Операция — new(this)FNDIInputParam<FFloat16>(Context)
```

<a id="sym-362776"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1209 · function

```
FFloat16 FNDIInputParam::GetAndAdvance()
```

Возвращает результат Data.GetAndAdvance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1209–1209

```
1209 Возвращает Data.GetAndAdvance()
```

<a id="sym-362777"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1210 · function

```
FFloat16 FNDIInputParam::Get()
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1210

```
1210 Возвращает Data.Get()
```

<a id="sym-362778"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1211 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

Возвращает результат Data.Advance с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1211–1211

```
1211 Возвращает Data.Advance(Count)
```

<a id="sym-362779"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1212 · function

```
bool FNDIInputParam::IsConstant() const
```

Возвращает результат Data.IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1212

```
1212 Возвращает Data.IsConstant()
```

<a id="sym-362780"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1213 · function

```
void FNDIInputParam::Reset()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1213–1213

```
1213 Вызывает Data.Reset()
```

<a id="sym-362781"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1220 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1220–1220

```
1220 Инициализирует — : Data(Context)
1220 Пустое тело функции.
```

<a id="sym-362782"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1221 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1221–1221

```
1221 Пустое тело функции.
```

<a id="sym-362783"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1222 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1222–1222

```
1222 Операция — new(this)FNDIInputParam<FNiagaraBool>(Context)
```

<a id="sym-362784"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1223 · function

```
bool FNDIInputParam::GetAndAdvance()
```

AST · строки 1223–1223

```
1223 Возвращает Data.GetAndAdvance().GetValue()
```

<a id="sym-362785"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1224 · function

```
bool FNDIInputParam::Get()
```

AST · строки 1224–1224

```
1224 Возвращает Data.Get().GetValue()
```

<a id="sym-362786"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1225 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

Возвращает результат Data.Advance с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1225

```
1225 Возвращает Data.Advance(Count)
```

<a id="sym-362787"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1226 · function

```
bool FNDIInputParam::IsConstant() const
```

Возвращает результат Data.IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1226

```
1226 Возвращает Data.IsConstant()
```

<a id="sym-362788"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1227 · function

```
void FNDIInputParam::Reset()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1227–1227

```
1227 Вызывает Data.Reset()
```

<a id="sym-362789"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1234 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1234–1234

```
1234 Инициализирует — : Data(Context)
1234 Пустое тело функции.
```

<a id="sym-362790"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1235 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1235–1235

```
1235 Пустое тело функции.
```

<a id="sym-362791"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1236 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1236–1236

```
1236 Операция — new(this)FNDIInputParam<bool>(Context)
```

<a id="sym-362792"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1237 · function

```
bool FNDIInputParam::GetAndAdvance()
```

AST · строки 1237–1237

```
1237 Возвращает Data.GetAndAdvance().GetValue()
```

<a id="sym-362793"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1238 · function

```
bool FNDIInputParam::Get()
```

AST · строки 1238–1238

```
1238 Возвращает Data.Get().GetValue()
```

<a id="sym-362794"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1239 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

Возвращает результат Data.Advance с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1239

```
1239 Возвращает Data.Advance(Count)
```

<a id="sym-362795"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1240 · function

```
bool FNDIInputParam::IsConstant() const
```

Возвращает результат Data.IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1240

```
1240 Возвращает Data.IsConstant()
```

<a id="sym-362796"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1241 · function

```
void FNDIInputParam::Reset()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1241–1241

```
1241 Вызывает Data.Reset()
```

<a id="sym-362797"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1249 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1249–1249

```
1249 Инициализирует — : X(Context), Y(Context)
1249 Пустое тело функции.
```

<a id="sym-362798"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1250 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1250–1250

```
1250 Пустое тело функции.
```

<a id="sym-362799"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1251 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1251–1251

```
1251 Операция — new(this)FNDIInputParam<FVector2f>(Context)
```

<a id="sym-362800"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1252 · function

```
FVector2f FNDIInputParam::GetAndAdvance()
```

AST · строки 1252–1252

```
1252 Возвращает FVector2f(X.GetAndAdvance(), Y.GetAndAdvance())
```

<a id="sym-362801"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1253 · function

```
FVector2f FNDIInputParam::Get()
```

AST · строки 1253–1253

```
1253 Возвращает FVector2f(X.Get(), Y.Get())
```

<a id="sym-362802"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1254 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1254–1254

```
1254 Операция — X.Advance(Count), Y.Advance(Count)
```

<a id="sym-362803"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1255 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1255–1255

```
1255 Возвращает X.IsConstant() && Y.IsConstant()
```

<a id="sym-362804"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1256 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1256–1256

```
1256 Вызывает X.Reset()
1256 Вызывает Y.Reset()
```

<a id="sym-362805"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1265 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1265–1265

```
1265 Инициализирует — : X(Context), Y(Context), Z(Context)
1265 Пустое тело функции.
```

<a id="sym-362806"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1266 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1266–1266

```
1266 Пустое тело функции.
```

<a id="sym-362807"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1267 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1267–1267

```
1267 Операция — new(this)FNDIInputParam<FVector3f>(Context)
```

<a id="sym-362808"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1268 · function

```
FVector3f FNDIInputParam::GetAndAdvance()
```

AST · строки 1268–1268

```
1268 Возвращает FVector3f(X.GetAndAdvance(), Y.GetAndAdvance(), Z.GetAndAdvance())
```

<a id="sym-362809"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1269 · function

```
FVector3f FNDIInputParam::Get()
```

AST · строки 1269–1269

```
1269 Возвращает FVector3f(X.Get(), Y.Get(), Z.Get())
```

<a id="sym-362810"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1270 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1270–1270

```
1270 Вызывает X.Advance(Count)
1270 Вызывает Y.Advance(Count)
1270 Вызывает Z.Advance(Count)
```

<a id="sym-362811"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1271 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1271–1271

```
1271 Возвращает X.IsConstant() && Y.IsConstant() && Z.IsConstant()
```

<a id="sym-362812"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1272 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1272–1272

```
1272 Вызывает X.Reset()
1272 Вызывает Y.Reset()
1272 Вызывает Z.Reset()
```

<a id="sym-362813"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1281 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1281–1281

```
1281 Инициализирует — : X(Context), Y(Context), Z(Context)
1281 Пустое тело функции.
```

<a id="sym-362814"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1282 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1282–1282

```
1282 Пустое тело функции.
```

<a id="sym-362815"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1283 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1283–1283

```
1283 Операция — new(this)FNDIInputParam<FNiagaraPosition>(Context)
```

<a id="sym-362816"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1284 · function

```
FNiagaraPosition FNDIInputParam::GetAndAdvance()
```

AST · строки 1284–1284

```
1284 Возвращает FNiagaraPosition(X.GetAndAdvance(), Y.GetAndAdvance(), Z.GetAndAdvance())
```

<a id="sym-362817"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1285 · function

```
FNiagaraPosition FNDIInputParam::Get()
```

AST · строки 1285–1285

```
1285 Возвращает FNiagaraPosition(X.Get(), Y.Get(), Z.Get())
```

<a id="sym-362818"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1286 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1286–1286

```
1286 Вызывает X.Advance(Count)
1286 Вызывает Y.Advance(Count)
1286 Вызывает Z.Advance(Count)
```

<a id="sym-362819"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1287 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1287–1287

```
1287 Вызывает X.Reset()
1287 Вызывает Y.Reset()
1287 Вызывает Z.Reset()
```

<a id="sym-362820"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1296 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1296–1296

```
1296 Инициализирует — : X(Context), Y(Context), Z(Context), W(Context)
1296 Пустое тело функции.
```

<a id="sym-362821"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1297 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1297–1297

```
1297 Пустое тело функции.
```

<a id="sym-362822"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1298 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1298–1298

```
1298 Операция — new(this)FNDIInputParam<FVector4f>(Context)
```

<a id="sym-362823"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1299 · function

```
FVector4f FNDIInputParam::GetAndAdvance()
```

AST · строки 1299–1299

```
1299 Возвращает FVector4f(X.GetAndAdvance(), Y.GetAndAdvance(), Z.GetAndAdvance(), W.GetAndAdvance())
```

<a id="sym-362824"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1300 · function

```
FVector4f FNDIInputParam::Get()
```

AST · строки 1300–1300

```
1300 Возвращает FVector4f(X.Get(), Y.Get(), Z.Get(), W.Get())
```

<a id="sym-362825"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1301 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1301–1301

```
1301 Возвращает X.Advance(Count)
1301 Вызывает Y.Advance(Count)
1301 Вызывает Z.Advance(Count)
1301 Вызывает W.Advance(Count)
```

<a id="sym-362826"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1302 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1302–1302

```
1302 Возвращает X.IsConstant() && Y.IsConstant() && Z.IsConstant() && W.IsConstant()
```

<a id="sym-362827"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1303 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1303–1303

```
1303 Вызывает X.Reset()
1303 Вызывает Y.Reset()
1303 Вызывает Z.Reset()
1303 Вызывает W.Reset()
```

<a id="sym-362828"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1313 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1313–1313

```
1313 Инициализирует — : X(Context), Y(Context), Z(Context), W(Context)
1313 Пустое тело функции.
```

<a id="sym-362829"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1314 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1314–1314

```
1314 Пустое тело функции.
```

<a id="sym-362830"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1315 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1315–1315

```
1315 Операция — new(this)FNDIInputParam<FQuat4f>(Context)
```

<a id="sym-362831"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1316 · function

```
FQuat4f FNDIInputParam::GetAndAdvance()
```

AST · строки 1316–1316

```
1316 Возвращает FQuat4f(X.GetAndAdvance(), Y.GetAndAdvance(), Z.GetAndAdvance(), W.GetAndAdvance())
```

<a id="sym-362832"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1317 · function

```
FQuat4f FNDIInputParam::Get()
```

AST · строки 1317–1317

```
1317 Возвращает FQuat4f(X.Get(), Y.Get(), Z.Get(), W.Get())
```

<a id="sym-362833"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1318 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1318–1318

```
1318 Вызывает X.Advance(Count)
1318 Вызывает Y.Advance(Count)
1318 Вызывает Z.Advance(Count)
1318 Вызывает W.Advance(Count)
```

<a id="sym-362834"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1319 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1319–1319

```
1319 Возвращает X.IsConstant() && Y.IsConstant() && Z.IsConstant() && W.IsConstant()
```

<a id="sym-362835"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1320 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1320–1320

```
1320 Вызывает X.Reset()
1320 Вызывает Y.Reset()
1320 Вызывает Z.Reset()
1320 Вызывает W.Reset()
```

<a id="sym-362836"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1328 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1328–1328

```
1328 Пустое тело функции.
```

<a id="sym-362837"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1329 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

Передаёт управление Init с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 1329–1329

```
1329 Вызывает Init(Context)
```

<a id="sym-362838"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1330 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1330–1336

```
1332 Цикл — for (int32 i=0; i < 16; ++i)
1334   Вызывает M[i].Init(Context)
```

<a id="sym-362839"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1337 · function

```
FMatrix44f FNDIInputParam::GetAndAdvance()
```

AST · строки 1337–1345

```
1339 Объявляет — FMatrix44f Matrix;
1340 Цикл — for (int32 i=0; i < 16; ++i)
1342   Записывает в Matrix.M[i/4][i%4] значение M[i].GetAndAdvance()
1344 Возвращает Matrix
```

<a id="sym-362840"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1346 · function

```
FMatrix44f FNDIInputParam::Get()
```

AST · строки 1346–1354

```
1348 Объявляет — FMatrix44f Matrix;
1349 Цикл — for (int32 i = 0; i < 16; ++i)
1351   Записывает в Matrix.M[i / 4][i % 4] значение M[i].Get()
1353 Возвращает Matrix
```

<a id="sym-362841"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1355 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1355–1361

```
1357 Цикл — for (int32 i = 0; i < 16; ++i)
1359   Вызывает M[i].Advance(Count)
```

<a id="sym-362842"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1362 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1362–1370

```
1364 Объявляет — bool bConstant = true;
1365 Цикл — for (int32 i = 0; i < 16; ++i)
1367   Обновляет bConstant операцией &= с M[i].IsConstant()
1369 Возвращает bConstant
```

<a id="sym-362843"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1371 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1371–1377

```
1373 Цикл — for (int32 i = 0; i < 16; ++i)
1375   Вызывает M[i].Reset()
```

<a id="sym-362844"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1387 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1387–1387

```
1387 Инициализирует — : R(Context), G(Context), B(Context), A(Context)
1387 Пустое тело функции.
```

<a id="sym-362845"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1388 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1388–1388

```
1388 Пустое тело функции.
```

<a id="sym-362846"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1389 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1389–1389

```
1389 Операция — new(this)FNDIInputParam<FLinearColor>(Context)
```

<a id="sym-362847"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1390 · function

```
FLinearColor FNDIInputParam::GetAndAdvance()
```

AST · строки 1390–1390

```
1390 Возвращает FLinearColor(R.GetAndAdvance(), G.GetAndAdvance(), B.GetAndAdvance(), A.GetAndAdvance())
```

<a id="sym-362848"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1391 · function

```
FLinearColor FNDIInputParam::Get()
```

AST · строки 1391–1391

```
1391 Возвращает FLinearColor(R.Get(), G.Get(), B.Get(), A.Get())
```

<a id="sym-362849"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1392 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1392–1392

```
1392 Вызывает R.Advance(Count)
1392 Вызывает G.Advance(Count)
1392 Вызывает B.Advance(Count)
1392 Вызывает A.Advance(Count)
```

<a id="sym-362850"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1393 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1393–1393

```
1393 Возвращает R.IsConstant() && G.IsConstant() && B.IsConstant() && A.IsConstant()
```

<a id="sym-362851"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1394 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1394–1394

```
1394 Вызывает R.Reset()
1394 Вызывает G.Reset()
1394 Вызывает B.Reset()
1394 Вызывает A.Reset()
```

<a id="sym-362852"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1402 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1402–1402

```
1402 Инициализирует — : Index(Context), AcquireTag(Context)
1402 Пустое тело функции.
```

<a id="sym-362853"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1403 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1403–1403

```
1403 Пустое тело функции.
```

<a id="sym-362854"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1404 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1404–1404

```
1404 Операция — new(this)FNDIInputParam<FNiagaraID>(Context)
```

<a id="sym-362855"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1405 · function

```
FNiagaraID FNDIInputParam::GetAndAdvance()
```

AST · строки 1405–1405

```
1405 Возвращает FNiagaraID(Index.GetAndAdvance(), AcquireTag.GetAndAdvance())
```

<a id="sym-362856"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1406 · function

```
FNiagaraID FNDIInputParam::Get()
```

AST · строки 1406–1406

```
1406 Возвращает FNiagaraID(Index.Get(), AcquireTag.Get())
```

<a id="sym-362857"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1407 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

AST · строки 1407–1407

```
1407 Возвращает Index.Advance(Count)
1407 Вызывает AcquireTag.Advance(Count)
```

<a id="sym-362858"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1408 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1408–1408

```
1408 Возвращает Index.IsConstant() && AcquireTag.IsConstant()
```

<a id="sym-362859"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1409 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1409–1409

```
1409 Вызывает Index.Reset()
1409 Вызывает AcquireTag.Reset()
```

<a id="sym-362860"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1419 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1419–1419

```
1419 Инициализирует — : Count(Context), InterpStartDt(Context), IntervalDt(Context), SpawnGroup(Context)
1419 Пустое тело функции.
```

<a id="sym-362861"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1420 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1420–1420

```
1420 Пустое тело функции.
```

<a id="sym-362862"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1421 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1421–1421

```
1421 Операция — new(this)FNDIInputParam<FNiagaraSpawnInfo>(Context)
```

<a id="sym-362863"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1422 · function

```
FNiagaraSpawnInfo FNDIInputParam::GetAndAdvance()
```

AST · строки 1422–1422

```
1422 Возвращает FNiagaraSpawnInfo(Count.GetAndAdvance(), InterpStartDt.GetAndAdvance(),IntervalDt.GetAndAdvance(),SpawnGroup.GetAndAdvance())
```

<a id="sym-362864"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1423 · function

```
FNiagaraSpawnInfo FNDIInputParam::Get()
```

AST · строки 1423–1423

```
1423 Возвращает FNiagaraSpawnInfo(Count.Get(), InterpStartDt.Get(),IntervalDt.Get(),SpawnGroup.Get())
```

<a id="sym-362865"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1424 · function

```
void FNDIInputParam::Advance(int32 InCount=1)
```

AST · строки 1424–1424

```
1424 Возвращает Count.Advance(InCount)
1424 Вызывает InterpStartDt.Advance(InCount)
1424 Вызывает IntervalDt.Advance(InCount)
1424 Вызывает SpawnGroup.Advance(InCount)
```

<a id="sym-362866"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1425 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1425–1425

```
1425 Возвращает Count.IsConstant() && InterpStartDt.IsConstant() && IntervalDt.IsConstant() && SpawnGroup.IsConstant()
```

<a id="sym-362867"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1426 · function

```
void FNDIInputParam::Reset()
```

AST · строки 1426–1426

```
1426 Вызывает Count.Reset()
1426 Вызывает InterpStartDt.Reset()
1426 Вызывает IntervalDt.Reset()
1426 Вызывает SpawnGroup.Reset()
```

<a id="sym-362868"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1433 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1433–1433

```
1433 Инициализирует — : Index(Context)
1433 Пустое тело функции.
```

<a id="sym-362869"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1434 · function

```
FNDIInputParam::FNDIInputParam()
```

AST · строки 1434–1434

```
1434 Пустое тело функции.
```

<a id="sym-362870"></a>

## FNDIInputParam::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1435 · function

```
void FNDIInputParam::Init(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1435–1435

```
1435 Операция — new(this)FNDIInputParam<FNiagaraEmitterID>(Context)
```

<a id="sym-362871"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1436 · function

```
FNiagaraEmitterID FNDIInputParam::GetAndAdvance()
```

AST · строки 1436–1436

```
1436 Возвращает FNiagaraEmitterID(Index.GetAndAdvance())
```

<a id="sym-362872"></a>

## FNDIInputParam::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1437 · function

```
FNiagaraEmitterID FNDIInputParam::Get()
```

AST · строки 1437–1437

```
1437 Возвращает FNiagaraEmitterID(Index.Get())
```

<a id="sym-362873"></a>

## FNDIInputParam::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1438 · function

```
void FNDIInputParam::Advance(int32 Count=1)
```

Возвращает результат Index.Advance с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1438–1438

```
1438 Возвращает Index.Advance(Count)
```

<a id="sym-362874"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1439 · function

```
bool FNDIInputParam::IsConstant() const
```

Возвращает результат Index.IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1439–1439

```
1439 Возвращает Index.IsConstant()
```

<a id="sym-362875"></a>

## FNDIInputParam::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1440 · function

```
void FNDIInputParam::Reset()
```

Передаёт управление Index.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1440–1440

```
1440 Вызывает Index.Reset()
```

<a id="sym-362876"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1448 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1448–1448

```
1448 Инициализирует — : X(Context), Y(Context)
1448 Пустое тело функции.
```

<a id="sym-362877"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1449 · function

```
FIntVector2 FNDIInputParam::GetAndAdvance()
```

AST · строки 1449–1449

```
1449 Возвращает FIntVector2(X.GetAndAdvance(), Y.GetAndAdvance())
```

<a id="sym-362878"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1450 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1450–1450

```
1450 Возвращает X.IsConstant() && Y.IsConstant()
```

<a id="sym-362879"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1459 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1459–1459

```
1459 Инициализирует — : X(Context), Y(Context), Z(Context)
1459 Пустое тело функции.
```

<a id="sym-362880"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1460 · function

```
FIntVector3 FNDIInputParam::GetAndAdvance()
```

AST · строки 1460–1460

```
1460 Возвращает FIntVector3(X.GetAndAdvance(), Y.GetAndAdvance(), Z.GetAndAdvance())
```

<a id="sym-362881"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1461 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1461–1461

```
1461 Возвращает X.IsConstant() && Y.IsConstant() && Z.IsConstant()
```

<a id="sym-362882"></a>

## FNDIInputParam::FNDIInputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1471 · function

```
FNDIInputParam::FNDIInputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1471–1471

```
1471 Инициализирует — : X(Context), Y(Context), Z(Context), W(Context)
1471 Пустое тело функции.
```

<a id="sym-362883"></a>

## FNDIInputParam::GetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1472 · function

```
FIntVector4 FNDIInputParam::GetAndAdvance()
```

AST · строки 1472–1472

```
1472 Возвращает FIntVector4(X.GetAndAdvance(), Y.GetAndAdvance(), Z.GetAndAdvance(), W.GetAndAdvance())
```

<a id="sym-362884"></a>

## FNDIInputParam::IsConstant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1473 · function

```
bool FNDIInputParam::IsConstant() const
```

AST · строки 1473–1473

```
1473 Возвращает X.IsConstant() && Y.IsConstant() && Z.IsConstant() && W.IsConstant()
```

<a id="sym-362885"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1482 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1482–1482

```
1482 Инициализирует — : Data(Context)
1482 Пустое тело функции.
```

<a id="sym-362886"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1483 · function

```
bool FNDIOutputParam::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1483

```
1483 Возвращает Data.IsValid()
```

<a id="sym-362887"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1484 · function

```
void FNDIOutputParam::SetAndAdvance(T Val)
```

AST · строки 1484–1484

```
1484 Записывает в *Data.GetDestAndAdvance() значение Val
```

<a id="sym-362888"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1491 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1491–1491

```
1491 Инициализирует — : Data(Context)
1491 Пустое тело функции.
```

<a id="sym-362889"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1492 · function

```
bool FNDIOutputParam::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1492–1492

```
1492 Возвращает Data.IsValid()
```

<a id="sym-362890"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1493 · function

```
void FNDIOutputParam::SetAndAdvance(bool Val)
```

AST · строки 1493–1493

```
1493 Вызывает Data.GetDestAndAdvance()->SetValue(Val)
```

<a id="sym-362891"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1494 · function

```
void FNDIOutputParam::SetAndAdvance(FNiagaraBool Val)
```

AST · строки 1494–1494

```
1494 Записывает в *Data.GetDestAndAdvance() значение Val
```

<a id="sym-362892"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1501 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1501–1501

```
1501 Инициализирует — : Data(Context)
1501 Пустое тело функции.
```

<a id="sym-362893"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1502 · function

```
bool FNDIOutputParam::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1502–1502

```
1502 Возвращает Data.IsValid()
```

<a id="sym-362894"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1503 · function

```
void FNDIOutputParam::SetAndAdvance(bool Val)
```

AST · строки 1503–1503

```
1503 Вызывает Data.GetDestAndAdvance()->SetValue(Val)
```

<a id="sym-362895"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1511 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1511–1511

```
1511 Инициализирует — : X(Context), Y(Context)
1511 Пустое тело функции.
```

<a id="sym-362896"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1512 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1512–1512

```
1512 Возвращает X.IsValid() || Y.IsValid()
```

<a id="sym-362897"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1513 · function

```
void FNDIOutputParam::SetAndAdvance(FVector2f Val)
```

AST · строки 1513–1517

```
1515 Записывает в *X.GetDestAndAdvance() значение Val.X
1516 Записывает в *Y.GetDestAndAdvance() значение Val.Y
```

<a id="sym-362898"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1526 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1526–1526

```
1526 Инициализирует — : X(Context), Y(Context), Z(Context)
1526 Пустое тело функции.
```

<a id="sym-362899"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1527 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1527–1527

```
1527 Возвращает X.IsValid() || Y.IsValid() || Z.IsValid()
```

<a id="sym-362900"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1528 · function

```
void FNDIOutputParam::SetAndAdvance(FVector3f Val)
```

AST · строки 1528–1533

```
1530 Записывает в *X.GetDestAndAdvance() значение Val.X
1531 Записывает в *Y.GetDestAndAdvance() значение Val.Y
1532 Записывает в *Z.GetDestAndAdvance() значение Val.Z
```

<a id="sym-362901"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1542 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1542–1542

```
1542 Инициализирует — : X(Context), Y(Context), Z(Context)
1542 Пустое тело функции.
```

<a id="sym-362902"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1543 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1543–1543

```
1543 Возвращает X.IsValid() || Y.IsValid() || Z.IsValid()
```

<a id="sym-362903"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1544 · function

```
void FNDIOutputParam::SetAndAdvance(FNiagaraPosition Val)
```

AST · строки 1544–1549

```
1546 Записывает в *X.GetDestAndAdvance() значение Val.X
1547 Записывает в *Y.GetDestAndAdvance() значение Val.Y
1548 Записывает в *Z.GetDestAndAdvance() значение Val.Z
```

<a id="sym-362904"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1559 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1559–1559

```
1559 Инициализирует — : X(Context), Y(Context), Z(Context), W(Context)
1559 Пустое тело функции.
```

<a id="sym-362905"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1560 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1560–1560

```
1560 Возвращает X.IsValid() || Y.IsValid() || Z.IsValid() || W.IsValid()
```

<a id="sym-362906"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1561 · function

```
void FNDIOutputParam::SetAndAdvance(FVector4f Val)
```

AST · строки 1561–1567

```
1563 Записывает в *X.GetDestAndAdvance() значение Val.X
1564 Записывает в *Y.GetDestAndAdvance() значение Val.Y
1565 Записывает в *Z.GetDestAndAdvance() значение Val.Z
1566 Записывает в *W.GetDestAndAdvance() значение Val.W
```

<a id="sym-362907"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1577 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1577–1577

```
1577 Инициализирует — : X(Context), Y(Context), Z(Context), W(Context)
1577 Пустое тело функции.
```

<a id="sym-362908"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1578 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1578–1578

```
1578 Возвращает X.IsValid() || Y.IsValid() || Z.IsValid() || W.IsValid()
```

<a id="sym-362909"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1579 · function

```
void FNDIOutputParam::SetAndAdvance(FQuat4f Val)
```

AST · строки 1579–1585

```
1581 Записывает в *X.GetDestAndAdvance() значение Val.X
1582 Записывает в *Y.GetDestAndAdvance() значение Val.Y
1583 Записывает в *Z.GetDestAndAdvance() значение Val.Z
1584 Записывает в *W.GetDestAndAdvance() значение Val.W
```

<a id="sym-362910"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1608 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1608–1609

```
1608 Инициализирует — : Out00(Context), Out01(Context), Out02(Context), Out03(Context), Out04(Context), Out05(Context), Out06(Context), Out07(Context), Out08(Context), Out09(Context), Out10(Context), Out11(Context), Out12(Context), Out13(Context), Out14(Context), Out15(Context)
1609 Пустое тело функции.
```

<a id="sym-362911"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1610 · function

```
bool FNDIOutputParam::IsValid() const
```

Возвращает результат Out00.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1610–1610

```
1610 Возвращает Out00.IsValid()
```

<a id="sym-362912"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1611 · function

```
void FNDIOutputParam::SetAndAdvance(const FMatrix44f & Val)
```

AST · строки 1611–1629

```
1613 Записывает в *Out00.GetDestAndAdvance() значение Val.M[0][0]
1614 Записывает в *Out01.GetDestAndAdvance() значение Val.M[0][1]
1615 Записывает в *Out02.GetDestAndAdvance() значение Val.M[0][2]
1616 Записывает в *Out03.GetDestAndAdvance() значение Val.M[0][3]
1617 Записывает в *Out04.GetDestAndAdvance() значение Val.M[1][0]
1618 Записывает в *Out05.GetDestAndAdvance() значение Val.M[1][1]
1619 Записывает в *Out06.GetDestAndAdvance() значение Val.M[1][2]
1620 Записывает в *Out07.GetDestAndAdvance() значение Val.M[1][3]
1621 Записывает в *Out08.GetDestAndAdvance() значение Val.M[2][0]
1622 Записывает в *Out09.GetDestAndAdvance() значение Val.M[2][1]
1623 Записывает в *Out10.GetDestAndAdvance() значение Val.M[2][2]
1624 Записывает в *Out11.GetDestAndAdvance() значение Val.M[2][3]
1625 Записывает в *Out12.GetDestAndAdvance() значение Val.M[3][0]
1626 Записывает в *Out13.GetDestAndAdvance() значение Val.M[3][1]
1627 Записывает в *Out14.GetDestAndAdvance() значение Val.M[3][2]
1628 Записывает в *Out15.GetDestAndAdvance() значение Val.M[3][3]
```

<a id="sym-362913"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1639 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1639–1639

```
1639 Инициализирует — : R(Context), G(Context), B(Context), A(Context)
1639 Пустое тело функции.
```

<a id="sym-362914"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1640 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1640–1640

```
1640 Возвращает R.IsValid() || G.IsValid() || B.IsValid() || A.IsValid()
```

<a id="sym-362915"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1641 · function

```
void FNDIOutputParam::SetAndAdvance(FLinearColor Val)
```

AST · строки 1641–1647

```
1643 Записывает в *R.GetDestAndAdvance() значение Val.R
1644 Записывает в *G.GetDestAndAdvance() значение Val.G
1645 Записывает в *B.GetDestAndAdvance() значение Val.B
1646 Записывает в *A.GetDestAndAdvance() значение Val.A
```

<a id="sym-362916"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1655 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1655–1655

```
1655 Инициализирует — : Index(Context), AcquireTag(Context)
1655 Пустое тело функции.
```

<a id="sym-362917"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1656 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1656–1656

```
1656 Возвращает Index.IsValid() || AcquireTag.IsValid()
```

<a id="sym-362918"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1657 · function

```
void FNDIOutputParam::SetAndAdvance(FNiagaraID Val)
```

AST · строки 1657–1661

```
1659 Записывает в *Index.GetDestAndAdvance() значение Val.Index
1660 Записывает в *AcquireTag.GetDestAndAdvance() значение Val.AcquireTag
```

<a id="sym-362919"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1669 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1669–1669

```
1669 Инициализирует — : X(Context), Y(Context)
1669 Пустое тело функции.
```

<a id="sym-362920"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1670 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1670–1670

```
1670 Возвращает X.IsValid() || Y.IsValid()
```

<a id="sym-362921"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1671 · function

```
void FNDIOutputParam::SetAndAdvance(FIntVector2 Val)
```

AST · строки 1671–1675

```
1673 Записывает в *X.GetDestAndAdvance() значение Val.X
1674 Записывает в *Y.GetDestAndAdvance() значение Val.Y
```

<a id="sym-362922"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1684 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1684–1684

```
1684 Инициализирует — : X(Context), Y(Context), Z(Context)
1684 Пустое тело функции.
```

<a id="sym-362923"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1685 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1685–1685

```
1685 Возвращает X.IsValid() || Y.IsValid() || Z.IsValid()
```

<a id="sym-362924"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1686 · function

```
void FNDIOutputParam::SetAndAdvance(FIntVector3 Val)
```

AST · строки 1686–1691

```
1688 Записывает в *X.GetDestAndAdvance() значение Val.X
1689 Записывает в *Y.GetDestAndAdvance() значение Val.Y
1690 Записывает в *Z.GetDestAndAdvance() значение Val.Z
```

<a id="sym-362925"></a>

## FNDIOutputParam::FNDIOutputParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1701 · function

```
FNDIOutputParam::FNDIOutputParam(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1701–1701

```
1701 Инициализирует — : X(Context), Y(Context), Z(Context), W(Context)
1701 Пустое тело функции.
```

<a id="sym-362926"></a>

## FNDIOutputParam::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1702 · function

```
bool FNDIOutputParam::IsValid() const
```

AST · строки 1702–1702

```
1702 Возвращает X.IsValid() || Y.IsValid() || Z.IsValid() || W.IsValid()
```

<a id="sym-362927"></a>

## FNDIOutputParam::SetAndAdvance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1703 · function

```
void FNDIOutputParam::SetAndAdvance(FIntVector4 Val)
```

AST · строки 1703–1709

```
1705 Записывает в *X.GetDestAndAdvance() значение Val.X
1706 Записывает в *Y.GetDestAndAdvance() значение Val.Y
1707 Записывает в *Z.GetDestAndAdvance() значение Val.Z
1708 Записывает в *W.GetDestAndAdvance() значение Val.W
```

<a id="sym-362928"></a>

## FNDI_GeneratedData::~FNDI_GeneratedData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1715 · prototype

```
FNDI_GeneratedData::~FNDI_GeneratedData()
```

Явное объявление · строки 1715–1715

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-362929"></a>

## FNDI_GeneratedData::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1719 · prototype

```
void FNDI_GeneratedData::Tick(ETickingGroup TickGroup,float DeltaSeconds)
```

Явное объявление · строки 1719–1719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362930"></a>

## FNDI_SharedResourceUsage::FNDI_SharedResourceUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1725 · prototype

```
FNDI_SharedResourceUsage::FNDI_SharedResourceUsage()
```

Явное объявление · строки 1725–1725

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-362931"></a>

## FNDI_SharedResourceUsage::FNDI_SharedResourceUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1726 · function

```
FNDI_SharedResourceUsage::FNDI_SharedResourceUsage(bool InRequiresCpuAccess,bool InRequiresGpuAccess)
```

AST · строки 1726–1729

```
1727 Инициализирует — : RequiresCpuAccess(InRequiresCpuAccess) , RequiresGpuAccess(InRequiresGpuAccess)
1729 Пустое тело функции.
```

<a id="sym-362932"></a>

## FNDI_SharedResourceUsage::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1731 · function

```
bool FNDI_SharedResourceUsage::IsValid() const
```

AST · строки 1731–1731

```
1731 Возвращает RequiresCpuAccess || RequiresGpuAccess
```

<a id="sym-362933"></a>

## FNDI_SharedResourceHandle::FNDI_SharedResourceHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1743 · function

```
FNDI_SharedResourceHandle::FNDI_SharedResourceHandle()
```

AST · строки 1743–1745

```
1744 Инициализирует — : Resource(nullptr)
1745 Пустое тело функции.
```

<a id="sym-362934"></a>

## FNDI_SharedResourceHandle::FNDI_SharedResourceHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1747 · function

```
FNDI_SharedResourceHandle::FNDI_SharedResourceHandle(UsageType InUsage,const TSharedPtr<ResourceType> & InResource,bool bNeedsDataImmediately)
```

AST · строки 1747–1755

```
1748 Инициализирует — : Usage(InUsage) , Resource(InResource)
1751 Если (ResourceType* ResourceData = Resource.Get())
1753   Вызывает ResourceData->RegisterUser(Usage, bNeedsDataImmediately)
```

<a id="sym-362935"></a>

## FNDI_SharedResourceHandle::FNDI_SharedResourceHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1757 · prototype

```
FNDI_SharedResourceHandle::FNDI_SharedResourceHandle(const HandleType & Other)
```

Явное объявление · строки 1757–1757

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-362936"></a>

## FNDI_SharedResourceHandle::FNDI_SharedResourceHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1758 · function

```
FNDI_SharedResourceHandle::FNDI_SharedResourceHandle(HandleType && Other)
```

AST · строки 1758–1763

```
1759 Инициализирует — : Usage(Other.Usage) , Resource(Other.Resource)
1762 Записывает в Other.Resource значение nullptr
```

<a id="sym-362937"></a>

## FNDI_SharedResourceHandle::~FNDI_SharedResourceHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1765 · function

```
FNDI_SharedResourceHandle::~FNDI_SharedResourceHandle()
```

AST · строки 1765–1771

```
1767 Если (ResourceType* ResourceData = Resource.Get())
1769   Вызывает ResourceData->UnregisterUser(Usage)
```

<a id="sym-362938"></a>

## FNDI_SharedResourceHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1773 · prototype

```
FNDI_SharedResourceHandle & FNDI_SharedResourceHandle::operator =(const HandleType & Other)
```

Явное объявление · строки 1773–1773

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-362939"></a>

## FNDI_SharedResourceHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1774 · function

```
FNDI_SharedResourceHandle & FNDI_SharedResourceHandle::operator =(HandleType && Other)
```

Границы Ctags · строки 1774–1789

```
1776 Если (this != &Other)
1778   Если (ResourceType* ResourceData = Resource.Get())
1780     Вызывает ResourceData->UnregisterUser(Usage)
1783   Записывает в Usage значение Other.Usage
1784   Записывает в Resource значение Other.Resource
1785   Записывает в Other.Resource значение nullptr
1788 Возвращает *this
```

<a id="sym-362940"></a>

## FNDI_SharedResourceHandle::operator bool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1791 · function

```
FNDI_SharedResourceHandle::operator bool() const
```

Возвращает результат Resource.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1791–1794

```
1793 Возвращает Resource.IsValid()
```

<a id="sym-362941"></a>

## FNDI_SharedResourceHandle::ReadResource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface.h, строка 1796 · function

```
const ResourceType & FNDI_SharedResourceHandle::ReadResource() const
```

Границы Ctags · строки 1796–1799

```
1798 Возвращает *Resource
```

<a id="sym-362942"></a>

## UNiagaraDataInterface2DArrayTexture::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 32 · prototype

```
void UNiagaraDataInterface2DArrayTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370414)

Комментарий исходника

```
UObject Interface
```

<a id="sym-362943"></a>

## UNiagaraDataInterface2DArrayTexture::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 33 · function

```
bool UNiagaraDataInterface2DArrayTexture::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-362944"></a>

## UNiagaraDataInterface2DArrayTexture::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 37 · prototype

```
void UNiagaraDataInterface2DArrayTexture::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370418)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-362945"></a>

## UNiagaraDataInterface2DArrayTexture::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 38 · function

```
bool UNiagaraDataInterface2DArrayTexture::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 38–38

```
38 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-362946"></a>

## UNiagaraDataInterface2DArrayTexture::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 40 · prototype

```
int32 UNiagaraDataInterface2DArrayTexture::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370419)

<a id="sym-362947"></a>

## UNiagaraDataInterface2DArrayTexture::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 41 · prototype

```
bool UNiagaraDataInterface2DArrayTexture::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370420)

<a id="sym-362948"></a>

## UNiagaraDataInterface2DArrayTexture::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 42 · prototype

```
void UNiagaraDataInterface2DArrayTexture::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370421)

<a id="sym-362949"></a>

## UNiagaraDataInterface2DArrayTexture::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 44 · function

```
bool UNiagaraDataInterface2DArrayTexture::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-362950"></a>

## UNiagaraDataInterface2DArrayTexture::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 45 · prototype

```
bool UNiagaraDataInterface2DArrayTexture::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370423)

<a id="sym-362951"></a>

## UNiagaraDataInterface2DArrayTexture::GetTextureDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 48 · prototype

```
void UNiagaraDataInterface2DArrayTexture::GetTextureDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370425)

<a id="sym-362952"></a>

## UNiagaraDataInterface2DArrayTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 50 · prototype

```
bool UNiagaraDataInterface2DArrayTexture::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370416)

<a id="sym-362953"></a>

## UNiagaraDataInterface2DArrayTexture::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 54 · prototype

```
bool UNiagaraDataInterface2DArrayTexture::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370426)

<a id="sym-362954"></a>

## UNiagaraDataInterface2DArrayTexture::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 55 · prototype

```
void UNiagaraDataInterface2DArrayTexture::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370427)

<a id="sym-362955"></a>

## UNiagaraDataInterface2DArrayTexture::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 56 · prototype

```
bool UNiagaraDataInterface2DArrayTexture::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370428)

<a id="sym-362956"></a>

## UNiagaraDataInterface2DArrayTexture::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 58 · prototype

```
void UNiagaraDataInterface2DArrayTexture::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370429)

<a id="sym-362957"></a>

## UNiagaraDataInterface2DArrayTexture::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 59 · prototype

```
void UNiagaraDataInterface2DArrayTexture::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370430)

<a id="sym-362958"></a>

## UNiagaraDataInterface2DArrayTexture::SetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 61 · prototype

```
void UNiagaraDataInterface2DArrayTexture::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0371.md#sym-370431)

<a id="sym-362959"></a>

## UNiagaraDataInterface2DArrayTexture::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 64 · prototype

```
bool UNiagaraDataInterface2DArrayTexture::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370415)

<a id="sym-362960"></a>

## UNiagaraDataInterface2DArrayTexture::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterface2DArrayTexture.h, строка 67 · prototype

```
void UNiagaraDataInterface2DArrayTexture::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370417)

<a id="sym-362961"></a>

## INDIArrayProxyBase::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 52 · prototype

```
FShaderParameters, INDIArrayProxyBase::SHADER_PARAMETER(FIntPoint,ArrayBufferParams)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-362962"></a>

## INDIArrayProxyBase::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 58 · prototype

```
void INDIArrayProxyBase::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362963"></a>

## INDIArrayProxyBase::GetFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 60 · prototype

```
void INDIArrayProxyBase::GetFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362964"></a>

## INDIArrayProxyBase::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 62 · prototype

```
void INDIArrayProxyBase::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362965"></a>

## INDIArrayProxyBase::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 63 · prototype

```
bool INDIArrayProxyBase::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362966"></a>

## INDIArrayProxyBase::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 64 · prototype

```
bool INDIArrayProxyBase::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362967"></a>

## INDIArrayProxyBase::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 65 · prototype

```
bool INDIArrayProxyBase::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362968"></a>

## INDIArrayProxyBase::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 68 · prototype

```
void INDIArrayProxyBase::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362969"></a>

## INDIArrayProxyBase::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 70 · prototype

```
bool INDIArrayProxyBase::SimCacheWriteFrame(UNDIArraySimCacheData * CacheData,int FrameIndex,FNiagaraSystemInstance * SystemInstance) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362970"></a>

## INDIArrayProxyBase::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 71 · prototype

```
bool INDIArrayProxyBase::SimCacheReadFrame(UNDIArraySimCacheData * CacheData,int FrameIndex,FNiagaraSystemInstance * SystemInstance)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362971"></a>

## INDIArrayProxyBase::SimCacheCompareElement

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 72 · prototype

```
bool INDIArrayProxyBase::SimCacheCompareElement(const uint8 * LhsData,const uint8 * RhsData,int32 Element,float Tolerance) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362972"></a>

## INDIArrayProxyBase::SimCacheVisualizerRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 73 · prototype

```
FString INDIArrayProxyBase::SimCacheVisualizerRead(const UNDIArraySimCacheData * CacheData,const FNDIArraySimCacheDataFrame & FrameData,int Element) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362973"></a>

## INDIArrayProxyBase::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 75 · prototype

```
bool INDIArrayProxyBase::CopyToInternal(INDIArrayProxyBase * Destination) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362974"></a>

## INDIArrayProxyBase::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 76 · prototype

```
bool INDIArrayProxyBase::Equals(const INDIArrayProxyBase * Other) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362975"></a>

## INDIArrayProxyBase::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 77 · prototype

```
int32 INDIArrayProxyBase::PerInstanceDataSize() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362976"></a>

## INDIArrayProxyBase::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 78 · prototype

```
bool INDIArrayProxyBase::InitPerInstanceData(UNiagaraDataInterface * DataInterface,void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362977"></a>

## INDIArrayProxyBase::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 79 · prototype

```
void INDIArrayProxyBase::DestroyPerInstanceData(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362978"></a>

## INDIArrayProxyBase::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 80 · prototype

```
void INDIArrayProxyBase::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362979"></a>

## INDIArrayProxyBase::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 81 · prototype

```
void INDIArrayProxyBase::SetShaderParameters(FShaderParameters * ShaderParameters,FNiagaraSystemInstanceID SystemInstanceID) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-362980"></a>

## UNiagaraDataInterfaceArray::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 91 · prototype

```
void UNiagaraDataInterfaceArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370433)

Комментарий исходника

```
UObject Interface
```

<a id="sym-362981"></a>

## UNiagaraDataInterfaceArray::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 92 · prototype

```
void UNiagaraDataInterfaceArray::PostLoad()
```

[Разбор связанной реализации](symbols-0371.md#sym-370434)

<a id="sym-362982"></a>

## UNiagaraDataInterfaceArray::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 94 · prototype

```
void UNiagaraDataInterfaceArray::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0371.md#sym-370435)

<a id="sym-362983"></a>

## UNiagaraDataInterfaceArray::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 99 · function

```
void UNiagaraDataInterfaceArray::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 99–99

```
99 Вызывает GetProxyAs<INDIArrayProxyBase>()->GetVMExternalFunction(BindingInfo, InstanceData, OutFunc)
```

<a id="sym-362984"></a>

## UNiagaraDataInterfaceArray::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 101 · function

```
void UNiagaraDataInterfaceArray::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 101–101

```
101 Вызывает GetProxyAs<INDIArrayProxyBase>()->GetParameterDefinitionHLSL(ParamInfo, OutHLSL)
```

<a id="sym-362985"></a>

## UNiagaraDataInterfaceArray::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 102 · function

```
bool UNiagaraDataInterfaceArray::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 102–102

```
102 Возвращает GetProxyAs<INDIArrayProxyBase>()->GetFunctionHLSL(ParamInfo, FunctionInfo, FunctionInstanceIndex, OutHLSL)
```

<a id="sym-362986"></a>

## UNiagaraDataInterfaceArray::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 103 · prototype

```
bool UNiagaraDataInterfaceArray::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370438)

<a id="sym-362987"></a>

## UNiagaraDataInterfaceArray::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 104 · function

```
bool UNiagaraDataInterfaceArray::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 104–104

```
104 Возвращает GetProxyAs<INDIArrayProxyBase>()->UpgradeFunctionCall(FunctionSignature)
```

<a id="sym-362988"></a>

## UNiagaraDataInterfaceArray::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 106 · function

```
bool UNiagaraDataInterfaceArray::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-362989"></a>

## UNiagaraDataInterfaceArray::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 109 · function

```
void UNiagaraDataInterfaceArray::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

AST · строки 109–109

```
109 Вызывает GetProxyAs<INDIArrayProxyBase>()->DrawDebugHud(DebugHudContext)
```

<a id="sym-362990"></a>

## UNiagaraDataInterfaceArray::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 112 · prototype

```
bool UNiagaraDataInterfaceArray::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370436)

<a id="sym-362991"></a>

## UNiagaraDataInterfaceArray::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 113 · prototype

```
bool UNiagaraDataInterfaceArray::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370437)

<a id="sym-362992"></a>

## UNiagaraDataInterfaceArray::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 115 · function

```
int32 UNiagaraDataInterfaceArray::PerInstanceDataSize() const
```

AST · строки 115–115

```
115 Возвращает GetProxyAs<INDIArrayProxyBase>()->PerInstanceDataSize()
```

<a id="sym-362993"></a>

## UNiagaraDataInterfaceArray::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 116 · function

```
bool UNiagaraDataInterfaceArray::InitPerInstanceData(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 116–116

```
116 Возвращает GetProxyAs<INDIArrayProxyBase>()->InitPerInstanceData(this, InPerInstanceData, SystemInstance)
```

<a id="sym-362994"></a>

## UNiagaraDataInterfaceArray::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 117 · function

```
void UNiagaraDataInterfaceArray::DestroyPerInstanceData(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 117–117

```
117 Вызывает GetProxyAs<INDIArrayProxyBase>()->DestroyPerInstanceData(InPerInstanceData, SystemInstance)
```

<a id="sym-362995"></a>

## UNiagaraDataInterfaceArray::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 119 · function

```
void UNiagaraDataInterfaceArray::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 119–119

```
119 Вызывает GetProxyAs<INDIArrayProxyBase>()->ProvidePerInstanceDataForRenderThread(DataForRenderThread, PerInstanceData, SystemInstance)
```

<a id="sym-362996"></a>

## UNiagaraDataInterfaceArray::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 121 · prototype

```
void UNiagaraDataInterfaceArray::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370439)

<a id="sym-362997"></a>

## UNiagaraDataInterfaceArray::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 122 · prototype

```
void UNiagaraDataInterfaceArray::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370440)

<a id="sym-362998"></a>

## UNiagaraDataInterfaceArray::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 126 · prototype

```
UObject * UNiagaraDataInterfaceArray::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370441)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface BEGIN
```

<a id="sym-362999"></a>

## UNiagaraDataInterfaceArray::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 127 · prototype

```
bool UNiagaraDataInterfaceArray::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370442)

<a id="sym-363000"></a>

## UNiagaraDataInterfaceArray::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 129 · prototype

```
bool UNiagaraDataInterfaceArray::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0371.md#sym-370443)

Комментарий исходника

```
virtual bool SimCacheEndWrite(UObject* StorageObject) const override;
```

