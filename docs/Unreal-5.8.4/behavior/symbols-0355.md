# Записи 354001–355000

[По модулям](README.md) · [Предыдущий том](symbols-0354.md) · [Следующий том](symbols-0356.md)

<a id="sym-354001"></a>

## AWaterBrushManager::ApplyWeightmapSettings

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 935 · function

```
void AWaterBrushManager::ApplyWeightmapSettings(const FBrushRenderContext & BrushRenderContext,const FBrushActorRenderContext & BrushActorRenderContext,const FWaterBodyWeightmapSettings & WMSettings)
```

AST · строки 935–957

```
937 Вызывает check(::IsValid(WeightmapMID))
938 Вызывает check(::IsValid(BrushActorRenderContext.CacheContainer))
940 Объявляет — const float GradientWidth = FMath::Max(WMSettings.FalloffWidth, 0.1f);
941 Вызывает WeightmapMID->SetTextureParameterValue(FName(TEXT("CachedDistanceFieldHeight")), BrushActorRenderContext.CacheContainer->Cache.CacheRenderTarget)
942 Вызывает WeightmapMID->SetScalarParameterValue(FName(TEXT("GradientWidth")), GradientWidth)
944 Объявляет — float EdgeOffsetValue = WMSettings.EdgeOffset - (SplineMeshExtension / 2.0f);
945 Вызывает WeightmapMID->SetScalarParameterValue(FName(TEXT("EdgeOffset")), EdgeOffsetValue)
947 Вызывает WeightmapMID->SetTextureParameterValue(FName(TEXT("BrushRT")), WMSettings.ModulationTexture.Get())
948 Вызывает WeightmapMID->SetScalarParameterValue(FName(TEXT("T")), WMSettings.TextureTiling)
950 Объявляет — float WeightmapInfluenceValue = WMSettings.TextureInfluence * (float)!DisableBrushTextureEffects;
951 Вызывает WeightmapMID->SetScalarParameterValue(FName(TEXT("WeightmapInfluence")), WeightmapInfluenceValue)
953 Вызывает WeightmapMID->SetScalarParameterValue(FName(TEXT("Displacement Midpoint")), WMSettings.Midpoint)
954 Вызывает WeightmapMID->SetScalarParameterValue(FName(TEXT("Opacity")), WMSettings.FinalOpacity)
956 Вызывает WeightmapMID->SetTextureParameterValue(FName(TEXT("HeightRT")), WeightPingPongRead(BrushRenderContext))
```

<a id="sym-354002"></a>

## AWaterBrushManager::SetBrushMIDParams

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 959 · function

```
void AWaterBrushManager::SetBrushMIDParams(const FBrushRenderContext & BrushRenderContext,FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 959–1000

```
961 Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
962 Записывает в JumpFloodComponent2D->UseBlur значение HeightmapSettings.Effects.Blurring.bBlurShape
963 Записывает в JumpFloodComponent2D->BlurPasses значение HeightmapSettings.Effects.Blurring.Radius
965 Если (BrushActorRenderContext.TryGetActorAs<AWaterBodyIsland>() != nullptr)
967   Записывает в BrushActorRenderContext.MID значение IslandFalloffMID
969 Иначе
971   Если (HeightmapSettings.FalloffSettings.FalloffMode == EWaterBrushFalloffMode::Angle)
973     Записывает в BrushActorRenderContext.MID значение BrushAngleFalloffMID
975   Иначе
977     Записывает в BrushActorRenderContext.MID значение BrushWidthFalloffMID
981 Вызывает check(::IsValid(BrushActorRenderContext.MID))
983 Вызывает DistanceFieldCaching(BrushActorRenderContext)
984 Вызывает CurvesSmoothingAndTerracing(BrushActorRenderContext)
986 Если (BrushRenderContext.bHeightmapRender)
988   Вызывает BrushActorRenderContext.MID->UMaterialInstanceDynamic::SetTextureParameterValue(FName(TEXT("HeightRT")), HeightPingPongRead(BrushRenderContext))
989   Вызывает BrushActorRenderContext.MID->UMaterialInstanceDynamic::SetTextureParameterValue(FName(TEXT("CombinedAlphaAndHeightRT")), VelocityPingPongRead(BrushRenderContext))
991   Вызывает FalloffAndBlendMode(BrushActorRenderContext)
992   Вызывает DisplacementSettings(BrushActorRenderContext)
994 Иначе
996   Объявляет — const FWaterBodyWeightmapSettings* WMSettings = BrushActorRenderContext.WaterBrushActor->GetLayerWeightmapSettings().Find(BrushRenderContext.WeightmapLayerName);
997   Вызывает check(WMSettings != nullptr)
998   Вызывает ApplyWeightmapSettings(BrushRenderContext, BrushActorRenderContext, *WMSettings)
```

<a id="sym-354003"></a>

## AWaterBrushManager::PostEditChangeProperty

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1003 · function

```
void AWaterBrushManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1003–1012

```
1005 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1007 Объявляет — FName ChangedProperty = PropertyChangedEvent.GetPropertyName();
1008 Если (ChangedProperty == GET_MEMBER_NAME_CHECKED(AWaterBrushManager, RenderRiverSplineDepthMaterial))
1010   Вызывает RiverSplineMIDs.Reset()
```

<a id="sym-354004"></a>

## AWaterBrushManager::AllocateRTs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1014 · function

```
bool AWaterBrushManager::AllocateRTs()
```

AST · строки 1014–1078

```
1016 Объявляет — bool bSuccess = true;
1017 Записывает в HeightmapRTA значение FWaterUtils::GetOrCreateTransientRenderTarget2D(HeightmapRTA, TEXT("HeightmapRTA"), LandscapeRTRes, RTF_RGBA8)
1018 Записывает в HeightmapRTB значение FWaterUtils::GetOrCreateTransientRenderTarget2D(HeightmapRTB, TEXT("HeightmapRTB"), LandscapeRTRes, RTF_RGBA8)
1019 Если ((HeightmapRTA == nullptr) || (HeightmapRTB == nullptr))
1021   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Heightmap Render Target for Water Brush. Aborting AllocateRTs.")
1022   Записывает в bSuccess значение false
1025 Записывает в JumpFloodRTA значение FWaterUtils::GetOrCreateTransientRenderTarget2D(JumpFloodRTA, TEXT("JumpFloodRTA"), LandscapeRTRes, RTF_RGBA32f)
1026 Записывает в JumpFloodRTB значение FWaterUtils::GetOrCreateTransientRenderTarget2D(JumpFloodRTB, TEXT("JumpFloodRTB"), LandscapeRTRes, RTF_RGBA32f)
1027 Если ((JumpFloodRTA != nullptr) && (JumpFloodRTB != nullptr))
1029   Записывает в JumpFloodRTA->AddressX значение TextureAddress::TA_Clamp
1030   Записывает в JumpFloodRTA->AddressY значение TextureAddress::TA_Clamp
1032   Записывает в JumpFloodRTB->AddressX значение TextureAddress::TA_Clamp
1033   Записывает в JumpFloodRTB->AddressY значение TextureAddress::TA_Clamp
1035   Вызывает JumpFloodComponent2D->AssignRenderTargets(JumpFloodRTA, JumpFloodRTB)
1037 Иначе
1039   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid JumpFlood Render Target for Water Brush. Aborting AllocateRTs.")
1040   Записывает в bSuccess значение false
1043 Записывает в DepthAndShapeRT значение FWaterUtils::GetOrCreateTransientRenderTarget2D(DepthAndShapeRT, TEXT("DepthAndShapeRT"), LandscapeRTRes, RTF_RG32f)
1044 Если (DepthAndShapeRT != nullptr)
1046   Записывает в SceneCaptureComponent2D->TextureTarget значение DepthAndShapeRT
1048 Иначе
1050   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid DepthAndShape Render Target for Water Brush. Aborting AllocateRTs.")
1051   Записывает в bSuccess значение false
1054 Записывает в WaterDepthAndVelocityRT значение FWaterUtils::GetOrCreateTransientRenderTarget2D(WaterDepthAndVelocityRT, TEXT("WaterDepthAndVelocityRT"), LandscapeRTRes, RTF_RGBA32f)
1055 Если (WaterDepthAndVelocityRT == nullptr)
1057   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid WaterDepthAndVelocity Render Target for Water Brush. Aborting AllocateRTs.")
1058   Записывает в bSuccess значение false
1061 Записывает в WeightmapRTA значение FWaterUtils::GetOrCreateTransientRenderTarget2D(WeightmapRTA, TEXT("WeightmapRTA"), LandscapeRTRes, RTF_R8)
1062 Записывает в WeightmapRTB значение FWaterUtils::GetOrCreateTransientRenderTarget2D(WeightmapRTB, TEXT("WeightmapRTB"), LandscapeRTRes, RTF_R8)
1063 Если ((WeightmapRTA == nullptr) || (WeightmapRTB == nullptr))
1065   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Weightmap Render Target for Water Brush. Aborting AllocateRTs.")
1066   Записывает в bSuccess значение false
1069 Записывает в CombinedVelocityAndHeightRTA значение FWaterUtils::GetOrCreateTransientRenderTarget2D(CombinedVelocityAndHeightRTA, TEXT("CombinedVelocityAndHeightRTA"), LandscapeRTRes, RTF_RGBA16f)
1070 Записывает в CombinedVelocityAndHeightRTB значение FWaterUtils::GetOrCreateTransientRenderTarget2D(CombinedVelocityAndHeightRTB, TEXT("CombinedVelocityAndHeightRTB"), LandscapeRTRes, RTF_RGBA16f)
1071 Если ((CombinedVelocityAndHeightRTA == nullptr) || (CombinedVelocityAndHeightRTB == nullptr))
1073   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid CombinedVelocityAndHeight Render Target for Water Brush. Aborting AllocateRTs.")
1074   Записывает в bSuccess значение false
1077 Возвращает bSuccess
```

<a id="sym-354005"></a>

## AWaterBrushManager::OnConstruction

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1080 · function

```
void AWaterBrushManager::OnConstruction(const FTransform & Transform)
```

AST · строки 1080–1084

```
1082 Вызывает Super::OnConstruction(Transform)
1083 Вызывает SetMPCParams()
```

<a id="sym-354006"></a>

## AWaterBrushManager::BeginPlay

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1086 · function

```
void AWaterBrushManager::BeginPlay()
```

AST · строки 1086–1090

```
1088 Вызывает Super::BeginPlay()
1089 Вызывает SetMPCParams()
```

<a id="sym-354007"></a>

## AWaterBrushManager::ComputeWaterLandscapeInfo

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1092 · function

```
void AWaterBrushManager::ComputeWaterLandscapeInfo(FVector & OutRTWorldLocation,FVector & OutRTWorldSizeVector) const
```

AST · строки 1092–1099

```
1094 Объявляет — FVector LandscapeScale = LandscapeTransform.GetScale3D();
1095 Записывает в OutRTWorldSizeVector значение FVector(LandscapeRTRes) * LandscapeScale
1096 Записывает в OutRTWorldSizeVector.Z значение 1.0f
1097 Записывает в OutRTWorldLocation значение LandscapeTransform.GetLocation()
1098 Обновляет OutRTWorldLocation операцией -= с FVector(LandscapeScale.X, LandscapeScale.Y, 0.0f) * 0.5f
```

<a id="sym-354008"></a>

## AWaterBrushManager::DeprecateWaterLandscapeInfo

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1101 · function

```
bool AWaterBrushManager::DeprecateWaterLandscapeInfo(FVector & OutRTWorldLocation,FVector & OutRTWorldSizeVector)
```

AST · строки 1101–1116

```
1103 Ветка препроцессора — #if WITH_EDITOR
1104   Если (ALandscape* Landscape = GetOwningLandscape())
1106     Объявляет — FIntPoint LandscapeSize;
1107     Если (Landscape->ComputeLandscapeLayerBrushInfo(LandscapeTransform, LandscapeSize, LandscapeRTRes))
1109       Вызывает ComputeWaterLandscapeInfo(OutRTWorldLocation, OutRTWorldSizeVector)
1110       Возвращает true
1114   Возвращает false
```

<a id="sym-354009"></a>

## AWaterBrushManager::ShowForceUpdateMapCheckError

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1120 · function

```
void AWaterBrushManager::ShowForceUpdateMapCheckError()
```

AST · строки 1120–1132

```
1122 Объявляет — FFormatNamedArguments Arguments;
1123 Вызывает Arguments.Add(TEXT("WaterBrush"), FText::FromString(GetActorNameOrLabel()))
1124 Вызывает Arguments.Add(TEXT("Outer"), FText::FromString(GetPackage()->GetPathName()))
1126 Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("AWaterBrushManager_ShowForceUpdateMapCheckError_Message_ForceUpdateNeeded", "Water brush {WaterBrush} in package {Outer} is out of date and needs updating for water to render properly."), Arguments))) ->AddToken(FMapErrorToken::Create(TEXT("AWaterBrushManager_ShowForceUpdateMapCheckError_MapError_ForceUpdateNeeded"))) ->AddToken(FActionToken::Create(LOCTEXT("AWaterBrushManager_ShowForceUpdateMapCheckError_ActionName_ForceUpdateNeeded", "Update water brush"), FText(), FOnActionTokenExecuted::CreateUObject(this, &AWaterBrushManager::ForceUpdate), true))
```

<a id="sym-354010"></a>

## AWaterBrushManager::SetMPCParams

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1136 · function

```
void AWaterBrushManager::SetMPCParams()
```

AST · строки 1136–1218

```
1138 Объявляет — UWorld* World = GetWorld();
1139 Объявляет — UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(World);
1140 Если ((World != nullptr) && (WaterSubsystem != nullptr))
1142   Объявляет — FVector RTWorldLocation, RTWorldSizeVector;
1143   Вызывает ComputeWaterLandscapeInfo(RTWorldLocation, RTWorldSizeVector)
1145   Если (GEditor == nullptr)
1147     Вызывает UE_LOGF(LogWaterEditor, Error, "GEditor is null for AWaterBrushManager::SetMPCParams(): %ls", *GetFullName())
1148     Завершает вызов без значения
1151   Объявляет — UWaterEditorSubsystem* WaterEditorSubsystem = GEditor->GetEditorSubsystem<UWaterEditorSubsystem>();
1152   Вызывает check(WaterEditorSubsystem)
1153   Объявляет — UMaterialParameterCollection* LandscapeCollection = WaterEditorSubsystem->GetLandscapeMaterialParameterCollection();
1154   Если (LandscapeCollection == nullptr)
1156     Вызывает UE_LOGF(LogWaterEditor, Error, "No Landscape MaterialParameterCollection Assigned")
1157     Завершает вызов без значения
1160   Объявляет — UMaterialParameterCollectionInstance* LandscapeCollectionInstance = World->GetParameterCollectionInstance(CastChecked<UMaterialParameterCollection>(LandscapeCollection));
1161   Вызывает check(LandscapeCollectionInstance != nullptr)
1163   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("RTResX")), (float)LandscapeRTRes.X))
1165     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"RTResX\" on Landscape MaterialParameterCollection")
1168   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("RTResY")), (float)LandscapeRTRes.Y))
1170     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"RTResY\" on Landscape MaterialParameterCollection")
1173   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("LSQuadsX")), (float)LandscapeQuads.X))
1175     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"LSQuadsX\" on Landscape MaterialParameterCollection")
1177   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("LSQuadsY")), (float)LandscapeQuads.Y))
1179     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"LSQuadsY\" on Landscape MaterialParameterCollection")
1182   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("WorldSizeX")), WorldSize.X))
1184     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"WorldSizeX\" on Landscape MaterialParameterCollection")
1186   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("WorldSizeY")), WorldSize.Y))
1188     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"WorldSizeY\" on Landscape MaterialParameterCollection")
1191   Если (!LandscapeCollectionInstance->SetVectorParameterValue(FName(TEXT("LandscapeLocation")), FLinearColor(LandscapeTransform.GetLocation())))
1193     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"LandscapeLocation\" on Landscape MaterialParameterCollection")
1195   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("LandscapeZLocation")), LandscapeTransform.GetLocation().Z))
1197     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"LandscapeZLocation\" on Landscape MaterialParameterCollection")
1200   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("LandscapeZScale")), LandscapeTransform.GetScale3D().Z / 128.0f))
1202     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"LandscapeZScale\" on Landscape MaterialParameterCollection")
1204   Если (!LandscapeCollectionInstance->SetVectorParameterValue(FName(TEXT("RTWorldSize")), FLinearColor(RTWorldSizeVector)))
1206     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"RTWorldSize\" on Landscape MaterialParameterCollection")
1208   Если (!LandscapeCollectionInstance->SetVectorParameterValue(FName(TEXT("RTWorldLocation")), FLinearColor(RTWorldLocation)))
1210     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"RTWorldLocation\" on Landscape MaterialParameterCollection")
1212   Если (!LandscapeCollectionInstance->SetScalarParameterValue(FName(TEXT("WaterClearHeight")), WaterClearHeight))
1214     Вызывает UE_LOGF(LogWaterEditor, Error, "Failed to set \"WaterClearHeight\" on Landscape MaterialParameterCollection")
```

<a id="sym-354011"></a>

## AWaterBrushManager::ApplyToCompositeWaterBodyTexture

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1220 · function

```
void AWaterBrushManager::ApplyToCompositeWaterBodyTexture(FBrushRenderContext & BrushRenderContext,const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 1220–1241

```
1222 Объявляет — AWaterBody* WaterBody = BrushActorRenderContext.TryGetActorAs<AWaterBody>();
1223 Если (BrushRenderContext.bHeightmapRender && (WaterBody != nullptr))
1225   Вызывает check(::IsValid(BrushActorRenderContext.CacheContainer))
1226   Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
1228   Вызывает CompositeWaterBodyTextureMID->SetTextureParameterValue(FName(TEXT("CachedDistanceFieldHeight")), BrushActorRenderContext.CacheContainer->Cache.CacheRenderTarget)
1229   Вызывает CompositeWaterBodyTextureMID->SetTextureParameterValue(FName(TEXT("CombinedVelocityAndHeight")), VelocityPingPongRead(BrushRenderContext))
1230   Вызывает CompositeWaterBodyTextureMID->SetTextureParameterValue(FName(TEXT("LandscapeHeight")), HeightPingPongRead(BrushRenderContext))
1231   Вызывает CompositeWaterBodyTextureMID->SetScalarParameterValue(FName(TEXT("ZOffset")), HeightmapSettings.FalloffSettings.ZOffset)
1232   Вызывает CompositeWaterBodyTextureMID->SetScalarParameterValue(FName(TEXT("Shape Dilation")), WaterBody->GetWaterBodyComponent()->ShapeDilation)
1234   Вызывает UE_LOGF(LogWaterEditor, Verbose, "Rendering Water Body Velocity/Height to Combined Texture: %ls", *UKismetSystemLibrary::GetDisplayName(VelocityPingPongWrite(BrushRenderContext)))
1236   Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, VelocityPingPongWrite(BrushRenderContext), FLinearColor::Black)
1237   Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, VelocityPingPongWrite(BrushRenderContext), CompositeWaterBodyTextureMID)
1239   Операция — ++BrushRenderContext.VelocityRTIndex
```

<a id="sym-354012"></a>

## AWaterBrushManager::RenderBrushActorContext

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1243 · function

```
void AWaterBrushManager::RenderBrushActorContext(FBrushRenderContext & BrushRenderContext,FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 1243–1313

```
1245 Если (!BrushRenderContext.bHeightmapRender)
1247   Если (!(BrushActorRenderContext.WaterBrushActor->GetLayerWeightmapSettings().Find(BrushRenderContext.WeightmapLayerName)))
1249     Вызывает UE_LOGF(LogWaterEditor, Verbose, "Actor does NOT affect this layer, Skipping")
1250     Завершает вызов без значения
1254 Объявляет — UWaterBodyBrushCacheContainer* CacheContainer = nullptr;
1255 Объявляет — FWaterBodyBrushCache WaterBrushCache;
1256 Вызывает GetWaterCacheKey(BrushActorRenderContext.GetActor(), /*out*/ CacheContainer, /*out*/ WaterBrushCache)
1257 Записывает в BrushActorRenderContext.CacheContainer значение CacheContainer
1259 Вызывает SetBrushMIDParams(BrushRenderContext, BrushActorRenderContext)
1261 Вызывает UE_LOGF(LogWaterEditor, Verbose, "====================================")
1262 Вызывает UE_LOGF(LogWaterEditor, Verbose, "Current Actor: %ls", *UKismetSystemLibrary::GetDisplayName(BrushActorRenderContext.WaterBrushActor.GetObject()))
1263 Вызывает UE_LOGF(LogWaterEditor, Verbose, "Type: %ls", *BrushActorRenderContext.WaterBrushActor.GetObject()->GetClass()->GetName())
1264 Вызывает UE_LOGF(LogWaterEditor, Verbose, "Cache is Valid: %ls", (BrushActorRenderContext.CacheContainer->Cache.CacheIsValid ? TEXT("true") : TEXT("false")))
1266 Если (BrushActorRenderContext.CacheContainer->Cache.CacheIsValid)
1268   Если (bKillCache)
1270     Вызывает UE_LOGF(LogWaterEditor, Verbose, "Kill Cache Detected, running full render pass for Brush")
1273 Иначе
1275   Записывает в UseDynamicPreviewRT значение true
1278 Объявляет — AWaterBody* WaterBody = BrushActorRenderContext.TryGetActorAs<AWaterBody>();
1279 Если (!BrushActorRenderContext.CacheContainer->Cache.CacheIsValid || bKillCache)
1281   Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
1282   Объявляет — const FWaterBrushEffectCurlNoise& CurlNoise = HeightmapSettings.Effects.CurlNoise;
1283   Объявляет — FLinearColor CurlColor(CurlNoise.Curl1Tiling, CurlNoise.Curl1Amount, CurlNoise.Curl2Tiling, CurlNoise.Curl2Amount);
1284   Если ((WaterBody != nullptr) && (WaterBody->GetWaterBodyType() == EWaterBodyType::River))
1286     Вызывает UE_LOGF(LogWaterEditor, Verbose, "River depth and verlocity render")
1287     Вызывает CaptureRiverDepthAndVelocity(BrushActorRenderContext)
1288     Вызывает UE_LOGF(LogWaterEditor, Verbose, "Jump flood")
1289     Вызывает JumpFloodComponent2D->JumpFlood(DepthAndShapeRT, 50000.0f, CurlColor, true, 0.0f)
1291   Иначе
1293     Вызывает UE_LOGF(LogWaterEditor, Verbose, "Canvas shape render")
1294     Вызывает DrawCanvasShape(BrushActorRenderContext)
1295     Вызывает UE_LOGF(LogWaterEditor, Verbose, "Jump flood")
1296     Вызывает JumpFloodComponent2D->JumpFlood(DepthAndShapeRT, 50000.0f, CurlColor, false, BrushActorRenderContext.GetActor()->GetActorLocation().Z)
1299   Вызывает UE_LOGF(LogWaterEditor, Verbose, "Distance Field generation")
1300   Вызывает CacheBrushDistanceField(BrushActorRenderContext)
1303 Вызывает DrawBrushMaterial(BrushRenderContext, BrushActorRenderContext)
1305 Если (BrushRenderContext.bHeightmapRender)
1310 Операция — ++BrushRenderContext.RTIndex
1312 Вызывает ApplyToCompositeWaterBodyTexture(BrushRenderContext, BrushActorRenderContext)
```

<a id="sym-354013"></a>

## AWaterBrushManager::CreateMIDs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1315 · function

```
bool AWaterBrushManager::CreateMIDs()
```

AST · строки 1315–1338

```
1317 Записывает в BrushAngleFalloffMID значение FWaterUtils::GetOrCreateTransientMID(BrushAngleFalloffMID, TEXT("BrushAngleFalloffMID"), BrushAngleFalloffMaterial)
1318 Записывает в IslandFalloffMID значение FWaterUtils::GetOrCreateTransientMID(IslandFalloffMID, TEXT("IslandFalloffMID"), IslandFalloffMaterial)
1319 Записывает в BrushWidthFalloffMID значение FWaterUtils::GetOrCreateTransientMID(BrushWidthFalloffMID, TEXT("BrushWidthFalloffMID"), BrushWidthFalloffMaterial)
1320 Записывает в WeightmapMID значение FWaterUtils::GetOrCreateTransientMID(WeightmapMID, TEXT("WeightmapMID"), WeightmapMaterial)
1321 Записывает в DistanceFieldCacheMID значение FWaterUtils::GetOrCreateTransientMID(DistanceFieldCacheMID, TEXT("DistanceFieldCacheMID"), DistanceFieldCacheMaterial)
1322 Записывает в CompositeWaterBodyTextureMID значение FWaterUtils::GetOrCreateTransientMID(CompositeWaterBodyTextureMID, TEXT("CompositeWaterBodyTextureMID"), CompositeWaterBodyTextureMaterial)
1323 Записывает в DrawCanvasMID значение FWaterUtils::GetOrCreateTransientMID(DrawCanvasMID, TEXT("DrawCanvasMID"), DrawCanvasMaterial)
1325 Если ((BrushAngleFalloffMID == nullptr) || (IslandFalloffMID == nullptr) || (BrushWidthFalloffMID == nullptr) || (WeightmapMID == nullptr) || (DistanceFieldCacheMID == nullptr) || (CompositeWaterBodyTextureMID == nullptr) || (DrawCanvasMID == nullptr))
1333   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid water brush materials.")
1334   Возвращает false
1337 Возвращает JumpFloodComponent2D->CreateMIDs()
```

<a id="sym-354014"></a>

## AWaterBrushManager::SortWaterBodiesForBrushRender_Implementation

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1340 · function

```
void AWaterBrushManager::SortWaterBodiesForBrushRender_Implementation(TArray<AWaterBody * > & InOutWaterBodies) const
```

AST · строки 1340–1363

```
1342 Вызывает InOutWaterBodies.Sort([](const AWaterBody& LHS, const AWaterBody& RHS) { // Render the Ocean first, then the others, so as not to stomp the latter with the former static constexpr int32 WaterBrushPriorityByType[] = { 2, // EWaterBodyType::River 1, // EWaterBodyType::Lake 0, // EWaterBodyType::Ocean 3, // EWaterBodyType::Transition }; static_assert(sizeof(WaterBrushPriorityByType) / sizeof(WaterBrushPriorityByType[0]) == (size_t)EWaterBodyType::Num, "Invalid priority count"); int32 LHSPriority = WaterBrushPriorityByType[(int32)LHS.GetWaterBodyType()]; int32 RHSPriority = WaterBrushPriorityByType[(int32)RHS.GetWaterBodyType()]; if (LHSPriority == RHSPriority) { // Return a deterministic order based on their full names : return LHS.GetFullName() < RHS.GetFullName(); } return LHSPriority < RHSPriority; })
```

<a id="sym-354015"></a>

## AWaterBrushManager::SortWaterBodiesForBrushRender_Implementation::__anon4d38ea380502

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1343 · function

```
AWaterBrushManager::SortWaterBodiesForBrushRender_Implementation::__anon4d38ea380502(const AWaterBody& LHS, const AWaterBody& RHS)
```

Лямбда AST · строки 1343–1362

```
1342 Захват лямбды — []
1345 Объявляет — static constexpr int32 WaterBrushPriorityByType[] = { 2, // EWaterBodyType::River 1, // EWaterBodyType::Lake 0, // EWaterBodyType::Ocean 3, // EWaterBodyType::Transition };
1352 Операция — static_assert(sizeof(WaterBrushPriorityByType) / sizeof(WaterBrushPriorityByType[0]) == (size_t)EWaterBodyType::Num, "Invalid priority count");
1354 Объявляет — int32 LHSPriority = WaterBrushPriorityByType[(int32)LHS.GetWaterBodyType()];
1355 Объявляет — int32 RHSPriority = WaterBrushPriorityByType[(int32)RHS.GetWaterBodyType()];
1356 Если (LHSPriority == RHSPriority)
1359   Возвращает LHS.GetFullName() < RHS.GetFullName()
1361 Возвращает LHSPriority < RHSPriority
```

<a id="sym-354016"></a>

## AWaterBrushManager::SetupDefaultMaterials

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1365 · function

```
void AWaterBrushManager::SetupDefaultMaterials()
```

AST · строки 1365–1382

```
1367 Объявляет — const UWaterEditorSettings* WaterEditorSettings = GetDefault<UWaterEditorSettings>();
1368 Вызывает check(WaterEditorSettings != nullptr)
1370 Записывает в BrushAngleFalloffMaterial значение WaterEditorSettings->GetDefaultBrushAngleFalloffMaterial()
1371 Записывает в BrushWidthFalloffMaterial значение WaterEditorSettings->GetDefaultBrushWidthFalloffMaterial()
1372 Записывает в DistanceFieldCacheMaterial значение WaterEditorSettings->GetDefaultCacheDistanceFieldCacheMaterial()
1373 Записывает в RenderRiverSplineDepthMaterial значение WaterEditorSettings->GetDefaultRenderRiverSplineDepthsMaterial()
1374 Записывает в WeightmapMaterial значение WaterEditorSettings->GetDefaultBrushWeightmapMaterial()
1375 Записывает в DrawCanvasMaterial значение WaterEditorSettings->GetDefaultDrawCanvasMaterial()
1376 Записывает в CompositeWaterBodyTextureMaterial значение WaterEditorSettings->GetDefaultCompositeWaterBodyTextureMaterial()
1377 Записывает в IslandFalloffMaterial значение WaterEditorSettings->GetDefaultBrushIslandFalloffMaterial()
1379 Записывает в JumpStepMaterial значение WaterEditorSettings->GetDefaultJumpFloodStepMaterial()
1380 Записывает в BlurEdgesMaterial значение WaterEditorSettings->GetDefaultBlurEdgesMaterial()
1381 Записывает в FindEdgesMaterial значение WaterEditorSettings->GetDefaultFindEdgesMaterial()
```

<a id="sym-354017"></a>

## AWaterBrushManager::RenderLayer_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1384 · function

```
UTextureRenderTarget2D * AWaterBrushManager::RenderLayer_Native(const FLandscapeBrushParameters & InParameters)
```

AST · строки 1384–1449

```
1386 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AWaterBrushManager::RenderLayer_Native)
1388 Записывает в LandscapeRTRef значение InParameters.CombinedResult
1390 Объявляет — FBrushRenderContext BrushRenderContext;
1391 Записывает в BrushRenderContext.bHeightmapRender значение InParameters.LayerType == ELandscapeToolTargetType::Heightmap
1392 Записывает в BrushRenderContext.WeightmapLayerName значение InParameters.WeightmapLayerName
1394 Если (!BrushRenderSetup())
1396   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid setup for water brush. Aborting Render.")
1397   Возвращает nullptr
1400 Если (BrushRenderContext.bHeightmapRender)
1402   Объявляет — const FLinearColor ClearColor(0.000000, 0.000000, WaterClearHeight, 1.000000);
1403   Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, CombinedVelocityAndHeightRTA, ClearColor)
1404   Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, CombinedVelocityAndHeightRTB, ClearColor)
1407 Вызывает UE_LOGF(LogWaterEditor, Verbose, "====================================")
1409 Если (BrushRenderContext.bHeightmapRender)
1411   Вызывает UE_LOGF(LogWaterEditor, Verbose, "BrushManager: Heightmap Render Pass")
1413 Иначе
1415   Вызывает UE_LOGF(LogWaterEditor, Verbose, "Brush Manager Render: Weightmap Render Pass: %ls", *BrushRenderContext.WeightmapLayerName.ToString())
1418 Объявляет — TArray<AWaterBody*> WaterBodies;
1419 Вызывает AWaterLandscapeBrush::GetWaterBodies(AWaterBody::StaticClass(), WaterBodies)
1421 Вызывает SortWaterBodiesForBrushRender(WaterBodies)
1423 Перебор — for (AWaterBody* WaterBody : WaterBodies)
1425   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RenderWaterBody)
1426   Объявляет — FBrushActorRenderContext BrushActorRenderContext(WaterBody);
1427   Вызывает RenderBrushActorContext(BrushRenderContext, BrushActorRenderContext)
1431 Объявляет — TArray<AWaterBodyIsland*> WaterbodyIslands;
1432 Вызывает GetWaterBodyIslands(AWaterBodyIsland::StaticClass(), WaterbodyIslands)
1434 Перебор — for (AWaterBodyIsland* WaterBodyIsland : WaterbodyIslands)
1436   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RenderWaterIsland)
1437   Объявляет — FBrushActorRenderContext BrushActorRenderContext(WaterBodyIsland);
1438   Вызывает RenderBrushActorContext(BrushRenderContext, BrushActorRenderContext)
1442 Объявляет — UTextureRenderTarget2D* ReturnRT = (InParameters.LayerType == ELandscapeToolTargetType::Heightmap) ? HeightPingPongRead(BrushRenderContext) : WeightPingPongRead(BrushRenderContext);
1444 Записывает в bKillCache значение false
1446 Записывает в bNeedsForceUpdate значение false
1448 Возвращает ReturnRT
```

<a id="sym-354018"></a>

## AWaterBrushManager::UpdateBrushCacheKeys

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1451 · function

```
void AWaterBrushManager::UpdateBrushCacheKeys()
```

AST · строки 1451–1473

```
1453 Перебор — for (TWeakInterfacePtr<IWaterBrushActorInterface> BrushActor : GetActorsAffectingLandscape())
1455   Если (BrushActor.IsValid())
1457     Объявляет — ETextureRenderTargetFormat Format = BrushActor->GetBrushRenderTargetFormat();
1459     Объявляет — AActor* Actor = CastChecked<AActor>(BrushActor.GetObject());
1460     Объявляет — UWaterBodyBrushCacheContainer* WaterBrushCacheContainer = Cast<UWaterBodyBrushCacheContainer>(GetActorCache(Actor, UWaterBodyBrushCacheContainer::StaticClass()));
1462     Если (!::IsValid(WaterBrushCacheContainer))
1464       Записывает в WaterBrushCacheContainer значение NewObject<UWaterBodyBrushCacheContainer>(this, NAME_None, RF_Transactional)
1465       Вызывает check(!WaterBrushCacheContainer->Cache.CacheIsValid)
1466       Вызывает SetActorCache(Actor, WaterBrushCacheContainer)
1469     Записывает в WaterBrushCacheContainer->Cache.CacheRenderTarget значение FWaterUtils::GetOrCreateTransientRenderTarget2D(WaterBrushCacheContainer->Cache.CacheRenderTarget, FName(*FString::Printf(TEXT("BrushCacheRT_%s"), *Actor->GetActorNameOrLabel())), LandscapeRTRes, Format)
1470     Вызывает check(WaterBrushCacheContainer->Cache.CacheRenderTarget != nullptr)
```

<a id="sym-354019"></a>

## AWaterBrushManager::CheckForErrors

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 1478 · function

```
void AWaterBrushManager::CheckForErrors()
```

AST · строки 1478–1487

```
1480 Вызывает Super::CheckForErrors()
1483 Если (bNeedsForceUpdate)
1485   Вызывает ShowForceUpdateMapCheckError()
```

<a id="sym-354020"></a>

## AWaterBrushManager::AWaterBrushManager

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 197 · prototype

```
AWaterBrushManager::AWaterBrushManager(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0354.md#sym-353960)

<a id="sym-354021"></a>

## AWaterBrushManager::Serialize

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 199 · prototype

```
void AWaterBrushManager::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0354.md#sym-353961)

<a id="sym-354022"></a>

## AWaterBrushManager::PostLoad

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 200 · prototype

```
void AWaterBrushManager::PostLoad()
```

[Разбор связанной реализации](symbols-0354.md#sym-353962)

<a id="sym-354023"></a>

## AWaterBrushManager::BeginDestroy

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 201 · prototype

```
void AWaterBrushManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0354.md#sym-353965)

<a id="sym-354024"></a>

## AWaterBrushManager::OnConstruction

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 202 · prototype

```
void AWaterBrushManager::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0355.md#sym-354005)

<a id="sym-354025"></a>

## AWaterBrushManager::BeginPlay

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 203 · prototype

```
void AWaterBrushManager::BeginPlay()
```

[Разбор связанной реализации](symbols-0355.md#sym-354006)

<a id="sym-354026"></a>

## AWaterBrushManager::PostLoadSubobjects

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 204 · prototype

```
void AWaterBrushManager::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-0354.md#sym-353966)

<a id="sym-354027"></a>

## AWaterBrushManager::BlueprintOnRenderTargetTexturesUpdated_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 205 · prototype

```
void AWaterBrushManager::BlueprintOnRenderTargetTexturesUpdated_Native(UTexture2D * VelocityTexture)
```

[Разбор связанной реализации](symbols-0354.md#sym-353977)

<a id="sym-354028"></a>

## AWaterBrushManager::BlueprintWaterBodyChanged_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 206 · prototype

```
void AWaterBrushManager::BlueprintWaterBodyChanged_Native(AActor * Actor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353982)

<a id="sym-354029"></a>

## AWaterBrushManager::Initialize_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 207 · prototype

```
void AWaterBrushManager::Initialize_Native(FTransform const & InLandscapeTransform,FIntPoint const & InLandscapeSize,FIntPoint const & InLandscapeRenderTargetSize)
```

[Разбор связанной реализации](symbols-0354.md#sym-353983)

<a id="sym-354030"></a>

## AWaterBrushManager::RenderLayer_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 208 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::RenderLayer_Native(const FLandscapeBrushParameters & InParameters)
```

[Разбор связанной реализации](symbols-0355.md#sym-354017)

<a id="sym-354031"></a>

## AWaterBrushManager::GetRenderDependencies

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 210 · prototype

```
void AWaterBrushManager::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

[Разбор связанной реализации](symbols-0354.md#sym-353987)

<a id="sym-354032"></a>

## AWaterBrushManager::ForceUpdate

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 214 · prototype

```
void AWaterBrushManager::ForceUpdate()
```

[Разбор связанной реализации](symbols-0354.md#sym-353978)

Комментарий исходника

```
Debug Buttons
```

<a id="sym-354033"></a>

## AWaterBrushManager::SingleBlurStep

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 217 · prototype

```
void AWaterBrushManager::SingleBlurStep()
```

[Разбор связанной реализации](symbols-0354.md#sym-353980)

<a id="sym-354034"></a>

## AWaterBrushManager::FindEdges

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 220 · prototype

```
void AWaterBrushManager::FindEdges()
```

[Разбор связанной реализации](symbols-0354.md#sym-353981)

<a id="sym-354035"></a>

## AWaterBrushManager::SingleJumpStep

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 223 · prototype

```
void AWaterBrushManager::SingleJumpStep()
```

[Разбор связанной реализации](symbols-0354.md#sym-353979)

<a id="sym-354036"></a>

## AWaterBrushManager::GetWaterCacheKey

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 227 · prototype

```
void AWaterBrushManager::GetWaterCacheKey(AActor * WaterBrush,UWaterBodyBrushCacheContainer * & ContainerObject,FWaterBodyBrushCache & Value)
```

[Разбор связанной реализации](symbols-0354.md#sym-353985)

<a id="sym-354037"></a>

## AWaterBrushManager::SortWaterBodiesForBrushRender

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 234 · prototype

```
void AWaterBrushManager::SortWaterBodiesForBrushRender(TArray<AWaterBody * > & InOutWaterBodies) const
```

Явное объявление · строки 234–234

```
234 Событие AWaterBrushManager::SortWaterBodiesForBrushRender допускает переопределение в Blueprint. Нативная точка реализации — SortWaterBodiesForBrushRender_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0355.md#sym-354014)

<a id="sym-354038"></a>

## AWaterBrushManager::SetupDefaultMaterials

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 237 · prototype

```
void AWaterBrushManager::SetupDefaultMaterials()
```

[Разбор связанной реализации](symbols-0355.md#sym-354016)

<a id="sym-354039"></a>

## AWaterBrushManager::FBrushActorRenderContext::FBrushActorRenderContext

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 243 · function

```
AWaterBrushManager::FBrushActorRenderContext::FBrushActorRenderContext(const TWeakInterfacePtr<IWaterBrushActorInterface> & InWaterBrushActor)
```

AST · строки 243–245

```
244 Инициализирует — : WaterBrushActor(InWaterBrushActor)
245 Пустое тело функции.
```

<a id="sym-354040"></a>

## AWaterBrushManager::FBrushActorRenderContext::TryGetActorAs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 248 · function

```
T * AWaterBrushManager::FBrushActorRenderContext::TryGetActorAs() const
```

AST · строки 248–248

```
248 Возвращает Cast<T>(WaterBrushActor.GetObject())
```

<a id="sym-354041"></a>

## AWaterBrushManager::FBrushActorRenderContext::GetActorAs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 251 · function

```
T * AWaterBrushManager::FBrushActorRenderContext::GetActorAs() const
```

AST · строки 251–251

```
251 Возвращает CastChecked<T>(WaterBrushActor.GetObject())
```

<a id="sym-354042"></a>

## AWaterBrushManager::FBrushActorRenderContext::GetActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 253 · function

```
AActor * AWaterBrushManager::FBrushActorRenderContext::GetActor() const
```

AST · строки 253–253

```
253 Возвращает GetActorAs<AActor>()
```

<a id="sym-354043"></a>

## AWaterBrushManager::PostEditChangeProperty

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 270 · prototype

```
void AWaterBrushManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354003)

<a id="sym-354044"></a>

## AWaterBrushManager::AllocateRTs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 271 · prototype

```
bool AWaterBrushManager::AllocateRTs()
```

[Разбор связанной реализации](symbols-0355.md#sym-354004)

<a id="sym-354045"></a>

## AWaterBrushManager::SetMPCParams

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 272 · prototype

```
void AWaterBrushManager::SetMPCParams()
```

[Разбор связанной реализации](symbols-0355.md#sym-354010)

<a id="sym-354046"></a>

## AWaterBrushManager::SetupRiverSplineRenderMIDs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 274 · prototype

```
bool AWaterBrushManager::SetupRiverSplineRenderMIDs(const FBrushActorRenderContext & BrushActorRenderContext,bool bRestoreMIDs,TArray<UMaterialInterface * > & InOutMIDs)
```

[Разбор связанной реализации](symbols-0354.md#sym-353988)

<a id="sym-354047"></a>

## AWaterBrushManager::CaptureMeshDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 275 · prototype

```
void AWaterBrushManager::CaptureMeshDepth(const TArrayView<UStaticMeshComponent * > & MeshComponents)
```

[Разбор связанной реализации](symbols-0354.md#sym-353984)

<a id="sym-354048"></a>

## AWaterBrushManager::CacheBrushDistanceField

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 276 · prototype

```
void AWaterBrushManager::CacheBrushDistanceField(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353986)

<a id="sym-354049"></a>

## AWaterBrushManager::DrawCanvasShape

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 277 · prototype

```
void AWaterBrushManager::DrawCanvasShape(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353992)

<a id="sym-354050"></a>

## AWaterBrushManager::DrawBrushMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 278 · prototype

```
void AWaterBrushManager::DrawBrushMaterial(const FBrushRenderContext & BrushRenderContext,const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353993)

<a id="sym-354051"></a>

## AWaterBrushManager::CaptureRiverDepthAndVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 279 · prototype

```
void AWaterBrushManager::CaptureRiverDepthAndVelocity(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353990)

<a id="sym-354052"></a>

## AWaterBrushManager::UpdateCurves

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 280 · prototype

```
void AWaterBrushManager::UpdateCurves()
```

[Разбор связанной реализации](symbols-0354.md#sym-353995)

<a id="sym-354053"></a>

## AWaterBrushManager::BrushRenderSetup

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 281 · prototype

```
bool AWaterBrushManager::BrushRenderSetup()
```

[Разбор связанной реализации](symbols-0354.md#sym-353996)

<a id="sym-354054"></a>

## AWaterBrushManager::SetBrushMIDParams

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 282 · prototype

```
void AWaterBrushManager::SetBrushMIDParams(const FBrushRenderContext & BrushRenderContext,FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0355.md#sym-354002)

<a id="sym-354055"></a>

## AWaterBrushManager::UpdateCurveCacheKeys

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 283 · prototype

```
void AWaterBrushManager::UpdateCurveCacheKeys()
```

[Разбор связанной реализации](symbols-0354.md#sym-353994)

<a id="sym-354056"></a>

## AWaterBrushManager::UpdateBrushCacheKeys

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 284 · prototype

```
void AWaterBrushManager::UpdateBrushCacheKeys()
```

[Разбор связанной реализации](symbols-0355.md#sym-354018)

<a id="sym-354057"></a>

## AWaterBrushManager::RenderBrushActorContext

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 285 · prototype

```
void AWaterBrushManager::RenderBrushActorContext(FBrushRenderContext & BrushRenderContext,FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0355.md#sym-354012)

<a id="sym-354058"></a>

## AWaterBrushManager::CreateMIDs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 286 · prototype

```
bool AWaterBrushManager::CreateMIDs()
```

[Разбор связанной реализации](symbols-0355.md#sym-354013)

<a id="sym-354059"></a>

## AWaterBrushManager::DistanceFieldCaching

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 287 · prototype

```
void AWaterBrushManager::DistanceFieldCaching(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353997)

<a id="sym-354060"></a>

## AWaterBrushManager::CurvesSmoothingAndTerracing

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 288 · prototype

```
void AWaterBrushManager::CurvesSmoothingAndTerracing(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353998)

<a id="sym-354061"></a>

## AWaterBrushManager::FalloffAndBlendMode

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 289 · prototype

```
void AWaterBrushManager::FalloffAndBlendMode(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353999)

<a id="sym-354062"></a>

## AWaterBrushManager::DisplacementSettings

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 290 · prototype

```
void AWaterBrushManager::DisplacementSettings(const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-354000)

<a id="sym-354063"></a>

## AWaterBrushManager::ApplyWeightmapSettings

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 291 · prototype

```
void AWaterBrushManager::ApplyWeightmapSettings(const FBrushRenderContext & BrushRenderContext,const FBrushActorRenderContext & BrushActorRenderContext,const FWaterBodyWeightmapSettings & WMSettings)
```

[Разбор связанной реализации](symbols-0355.md#sym-354001)

<a id="sym-354064"></a>

## AWaterBrushManager::ApplyToCompositeWaterBodyTexture

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 292 · prototype

```
void AWaterBrushManager::ApplyToCompositeWaterBodyTexture(FBrushRenderContext & BrushRenderContext,const FBrushActorRenderContext & BrushActorRenderContext)
```

[Разбор связанной реализации](symbols-0355.md#sym-354011)

<a id="sym-354065"></a>

## AWaterBrushManager::CheckForErrors

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 295 · prototype

```
void AWaterBrushManager::CheckForErrors()
```

[Разбор связанной реализации](symbols-0355.md#sym-354019)

<a id="sym-354066"></a>

## AWaterBrushManager::GetElevationCurveAsset

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 298 · prototype

```
UCurveFloat * AWaterBrushManager::GetElevationCurveAsset(const FWaterCurveSettings & CurveSettings)
```

[Разбор связанной реализации](symbols-0354.md#sym-353967)

<a id="sym-354067"></a>

## AWaterBrushManager::ClearCurveCache

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 299 · prototype

```
void AWaterBrushManager::ClearCurveCache()
```

[Разбор связанной реализации](symbols-0354.md#sym-353975)

<a id="sym-354068"></a>

## AWaterBrushManager::OnCurveUpdated

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 300 · prototype

```
void AWaterBrushManager::OnCurveUpdated(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0354.md#sym-353976)

<a id="sym-354069"></a>

## AWaterBrushManager::ComputeWaterLandscapeInfo

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 301 · prototype

```
void AWaterBrushManager::ComputeWaterLandscapeInfo(FVector & OutRTWorldLocation,FVector & OutRTWorldSizeVector) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354007)

<a id="sym-354070"></a>

## AWaterBrushManager::DeprecateWaterLandscapeInfo

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 304 · prototype

```
bool AWaterBrushManager::DeprecateWaterLandscapeInfo(FVector & OutRTWorldLocation,FVector & OutRTWorldSizeVector)
```

[Разбор связанной реализации](symbols-0355.md#sym-354008)

Комментарий исходника

```
HACK [jonathan.bard] : this is only needed for data deprecation, when LandscapeTransform and LandscapeRTRes were not serialized:
```

<a id="sym-354071"></a>

## AWaterBrushManager::ShowForceUpdateMapCheckError

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 307 · prototype

```
void AWaterBrushManager::ShowForceUpdateMapCheckError()
```

[Разбор связанной реализации](symbols-0355.md#sym-354009)

<a id="sym-354072"></a>

## AWaterBrushManager::VelocityPingPongRead

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 310 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::VelocityPingPongRead(const FBrushRenderContext & BrushRenderContext) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353968)

<a id="sym-354073"></a>

## AWaterBrushManager::VelocityPingPongWrite

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 311 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::VelocityPingPongWrite(const FBrushRenderContext & BrushRenderContext) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353969)

<a id="sym-354074"></a>

## AWaterBrushManager::HeightPingPongRead

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 313 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::HeightPingPongRead(const FBrushRenderContext & BrushRenderContext) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353970)

<a id="sym-354075"></a>

## AWaterBrushManager::HeightPingPongWrite

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 314 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::HeightPingPongWrite(const FBrushRenderContext & BrushRenderContext) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353971)

<a id="sym-354076"></a>

## AWaterBrushManager::WeightPingPongRead

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 316 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::WeightPingPongRead(const FBrushRenderContext & BrushRenderContext) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353972)

<a id="sym-354077"></a>

## AWaterBrushManager::WeightPingPongWrite

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 317 · prototype

```
UTextureRenderTarget2D * AWaterBrushManager::WeightPingPongWrite(const FBrushRenderContext & BrushRenderContext) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353973)

<a id="sym-354078"></a>

## AWaterBrushManager::AddDependencyIfValid

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.h, строка 319 · prototype

```
void AWaterBrushManager::AddDependencyIfValid(UObject * Dependency,TSet<UObject * > & OutDependencies)
```

[Разбор связанной реализации](symbols-0354.md#sym-353974)

<a id="sym-354079"></a>

## UWaterBrushManagerFactory::UWaterBrushManagerFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManagerFactory.cpp, строка 13 · function

```
UWaterBrushManagerFactory::UWaterBrushManagerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в DisplayName значение LOCTEXT("WaterBrushManagerFactoryDisplayName", "Water Brush Manager")
17 Записывает в NewActorClass значение AWaterBrushManager::StaticClass()
```

<a id="sym-354080"></a>

## UWaterBrushManagerFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManagerFactory.cpp, строка 20 · function

```
void UWaterBrushManagerFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 20–26

```
22 Вызывает Super::PostSpawnActor(Asset, NewActor)
24 Объявляет — AWaterBrushManager* WaterBrushManager = CastChecked<AWaterBrushManager>(NewActor);
25 Вызывает WaterBrushManager->SetupDefaultMaterials()
```

<a id="sym-354081"></a>

## UWaterBrushManagerFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManagerFactory.h, строка 12 · prototype

```
void UWaterBrushManagerFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354080)

<a id="sym-354082"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogWaterEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-354083"></a>

## FWaterEditorModule::StartupModule

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 44 · function

```
void FWaterEditorModule::StartupModule()
```

AST · строки 44–75

```
46 Вызывает FWaterUIStyle::Initialize()
48 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
49 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("WaterBody"), FOnGetDetailCustomizationInstance::CreateStatic(&FWaterBodyActorDetailCustomization::MakeInstance))
51 Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FWaterEditorModule::OnLevelActorAddedToWorld)
53 Вызывает RegisterComponentVisualizer(UWaterSplineComponent::StaticClass()->GetFName(), MakeShareable(new FWaterSplineComponentVisualizer))
55 Если (GEditor)
57   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterZoneActorFactory>())
58   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterBodyIslandActorFactory>())
59   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterBodyRiverActorFactory>())
60   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterBodyLakeActorFactory>())
61   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterBodyOceanActorFactory>())
62   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterBodyCustomActorFactory>())
63   Вызывает GEditor->ActorFactories.Add(NewObject<UWaterBrushManagerFactory>())
66 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UWaterBodyBrushCacheContainer::StaticClass(), UWaterBodyBrushCacheContainerThumbnailRenderer::StaticClass())
68 Записывает в OnLoadCollisionProfileConfigHandle значение UCollisionProfile::Get()->OnLoadProfileConfig.AddLambda([this](UCollisionProfile* CollisionProfile) { check(UCollisionProfile::Get() == CollisionProfile); CheckForWaterCollisionProfile(); })
74 Вызывает CheckForWaterCollisionProfile()
```

<a id="sym-354084"></a>

## FWaterEditorModule::StartupModule::__anond6e13ac60102

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 69 · function

```
FWaterEditorModule::StartupModule::__anond6e13ac60102(UCollisionProfile* CollisionProfile)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [this]
70 Вызывает check(UCollisionProfile::Get() == CollisionProfile)
71 Вызывает CheckForWaterCollisionProfile()
```

<a id="sym-354085"></a>

## FWaterEditorModule::ShutdownModule

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 77 · function

```
void FWaterEditorModule::ShutdownModule()
```

AST · строки 77–106

```
79 Если (UObjectInitialized())
81   Вызывает UCollisionProfile::Get()->OnLoadProfileConfig.Remove(OnLoadCollisionProfileConfigHandle)
83   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UWaterBodyBrushCacheContainer::StaticClass())
86 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
88   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
89   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("WaterBody"))
92 Если (GEngine)
94   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
97   Перебор — for (FName ClassName : RegisteredComponentClassNames)
99     Вызывает GUnrealEd->UnregisterComponentVisualizer(ClassName)
103 Вызывает FEditorDelegates::OnMapOpened.RemoveAll(this)
105 Вызывает FWaterUIStyle::Shutdown()
```

<a id="sym-354086"></a>

## FWaterEditorModule::CreateWaterWaveAssetEditor

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 108 · function

```
TSharedRef<FWaterWavesEditorToolkit> FWaterEditorModule::CreateWaterWaveAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * WavesAsset)
```

AST · строки 108–113

```
110 Объявляет — TSharedRef<FWaterWavesEditorToolkit> NewWaterWaveAssetEditor(new FWaterWavesEditorToolkit());
111 Вызывает NewWaterWaveAssetEditor->InitWaterWavesEditor(Mode, InitToolkitHost, WavesAsset)
112 Возвращает NewWaterWaveAssetEditor
```

<a id="sym-354087"></a>

## FWaterEditorModule::RegisterComponentVisualizer

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 115 · function

```
void FWaterEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

AST · строки 115–128

```
117 Если (GUnrealEd != NULL)
119   Вызывает GUnrealEd->RegisterComponentVisualizer(ComponentClassName, Visualizer)
122 Вызывает RegisteredComponentClassNames.Add(ComponentClassName)
124 Если (Visualizer.IsValid())
126   Вызывает Visualizer->OnRegister()
```

<a id="sym-354088"></a>

## FWaterEditorModule::OnLevelActorAddedToWorld

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 130 · function

```
void FWaterEditorModule::OnLevelActorAddedToWorld(AActor * Actor)
```

AST · строки 130–331

```
132 Объявляет — UWorld* ActorWorld = Actor->GetWorld();
133 Объявляет — IWaterBrushActorInterface* WaterBrushActor = Cast<IWaterBrushActorInterface>(Actor);
134 Объявляет — AWaterBody* WaterBodyActor = Cast<AWaterBody>(Actor);
136 Если (!Actor->bIsEditorPreviewActor && !Actor->HasAnyFlags(RF_Transient) && ActorWorld && ActorWorld->IsEditorWorld() && ((WaterBrushActor != nullptr) || (WaterBodyActor != nullptr)))
143   Объявляет — FBox WaterZoneBounds(ForceInit);
144   Объявляет — TArray<ALandscape*> FoundLandscapes;
145   Объявляет — bool bFoundIntersectingLandscape = false;
147   Объявляет — const bool bNonColliding = true;
148   Объявляет — const bool bIncludeChildActors = false;
149   Объявляет — const FBox ActorBounds = Actor->GetComponentsBoundingBox(bNonColliding, bIncludeChildActors);
151   Объявляет — ALandscape* FallbackLandscape = nullptr;
152   Перебор — for (ALandscape* Landscape : TActorRange<ALandscape>(ActorWorld))
154     Вызывает check(Landscape)
160     Если (Landscape->GetLandscapeGuid().IsValid())
162       Если (FallbackLandscape == nullptr)
164         Записывает в FallbackLandscape значение Landscape
167       Объявляет — const FBox LandscapeBounds = Landscape->GetCompleteBounds();
168       Если (LandscapeBounds.Intersect(ActorBounds))
170         Вызывает FoundLandscapes.Add(Landscape)
172         Обновляет WaterZoneBounds операцией += с LandscapeBounds
173         Записывает в bFoundIntersectingLandscape значение true
179   Если (!bFoundIntersectingLandscape && FallbackLandscape != nullptr)
181     Вызывает FoundLandscapes.Add(FallbackLandscape)
182     Объявляет — const FBox LandscapeBounds = FallbackLandscape->GetCompleteBounds();
183     Обновляет WaterZoneBounds операцией += с LandscapeBounds
186   Объявляет — const FBox LandscapeBounds = WaterZoneBounds;
187   Объявляет — const UWaterEditorSettings* WaterEditorSettings = GetDefault<UWaterEditorSettings>();
188   Вызывает check(WaterEditorSettings != nullptr)
190   Если ((WaterBrushActor != nullptr) && WaterBrushActor->AffectsLandscape() && !FoundLandscapes.IsEmpty())
192     Объявляет — TSubclassOf<AWaterLandscapeBrush> WaterBrushClass = WaterEditorSettings->GetWaterManagerClass();
193     Если (UClass* WaterBrushClassPtr = WaterBrushClass.Get())
195       Если (!bFoundIntersectingLandscape)
197         Вызывает UE_LOGF(LogWaterEditor, Warning, "Could not find a suitable landscape to which to assign the water brush! Defaulting to the first landscape.")
201       Перебор — for (ALandscape* FoundLandscape : FoundLandscapes)
203         Вызывает check(IsValid(FoundLandscape))
205         Объявляет — bool bHasWaterManager = false;
206         Вызывает FoundLandscape->ForEachLayerConst([&bHasWaterManager](const FLandscapeLayer& Layer) { for (const FLandscapeLayerBrush& Brush : Layer.Brushes) { bHasWaterManager |= Cast<AWaterLandscapeBrush>(Brush.GetBrush()) != nullptr; if (bHasWaterManager) { // Stop iterating the moment we've found the brush manager : return false; } } return true; })
221         Если (!bHasWaterManager)
223           Объявляет — UActorFactory* WaterBrushActorFactory = GEditor->FindActorFactoryForActorClass(WaterBrushClassPtr);
226           Объявляет — FString BrushActorString = FString::Format(TEXT("{0}_{1}"), { FoundLandscape->GetActorLabel(), WaterBrushClassPtr->GetName() });
227           Объявляет — FName BrushActorName = MakeUniqueObjectName(FoundLandscape->GetOuter(), WaterBrushClassPtr, FName(BrushActorString));
228           Объявляет — FActorSpawnParameters SpawnParams;
229           Записывает в SpawnParams.Name значение BrushActorName
230           Записывает в SpawnParams.bAllowDuringConstructionScript значение true
231           Объявляет — AWaterLandscapeBrush* NewBrush = (WaterBrushActorFactory != nullptr) ? Cast<AWaterLandscapeBrush>(WaterBrushActorFactory->CreateActor(WaterBrushClassPtr, FoundLandscape->GetLevel(), FTransform(WaterZoneBounds.GetCenter()), SpawnParams)) : ActorWorld->SpawnActor<AWaterLandscapeBrush>(WaterBrushClassPtr, SpawnParams);
235           Если (NewBrush)
237             Если (!WaterBrushActorFactory)
239               Вызывает UE_LOGF(LogWaterEditor, Warning, "WaterManager Actor Factory could not be found! The newly spawned %ls may have incorrect defaults!", *NewBrush->GetActorLabel())
242             Записывает в bHasWaterManager значение true
243             Вызывает NewBrush->SetActorLabel(BrushActorString)
244             Вызывает NewBrush->SetTargetLandscape(FoundLandscape)
249     Иначе
251       Вызывает UE_LOGF(LogWaterEditor, Warning, "Could not find Water Manager class %ls to spawn", *WaterEditorSettings->GetWaterManagerClassPath().GetAssetPathString())
255   Если (WaterBodyActor != nullptr && (WaterBodyActor->CanEverAffectWaterInfo() || WaterBodyActor->CanEverAffectWaterMesh()))
257     Объявляет — const bool bHasZoneActor = !!TActorIterator<AWaterZone>(ActorWorld);
259     Если (!bHasZoneActor)
261       Объявляет — TSubclassOf<AWaterZone> WaterZoneClass = WaterEditorSettings->GetWaterZoneClass();
262       Если (UClass* WaterZoneClassPtr = WaterZoneClass.Get())
264         Объявляет — UActorFactory* WaterZoneActorFactory = GEditor->FindActorFactoryForActorClass(WaterZoneClassPtr);
266         Объявляет — FActorSpawnParameters SpawnParams;
267         Записывает в SpawnParams.OverrideLevel значение ActorWorld->PersistentLevel
268         Записывает в SpawnParams.bAllowDuringConstructionScript значение true
270         Объявляет — AWaterZone* WaterZoneActor = (WaterZoneActorFactory != nullptr) ? Cast<AWaterZone>(WaterZoneActorFactory->CreateActor(WaterZoneClassPtr, Actor->GetLevel(), FTransform(WaterZoneBounds.GetCenter()), SpawnParams)) : ActorWorld->SpawnActor<AWaterZone>(WaterZoneClassPtr, SpawnParams);
274         Если (WaterZoneActor)
276           Если (!WaterZoneActorFactory)
278             Вызывает UE_LOGF(LogWaterEditor, Warning, "WaterZone Actor Factory could not be found! The newly spawned %ls may have incorrect defaults!", *WaterZoneActor->GetActorLabel())
283           Если (WaterZoneBounds.IsValid)
285             Вызывает WaterZoneActor->SetActorLocation(WaterZoneBounds.GetCenter())
288             Объявляет — FVector2D NewExtent = 2 * FVector2D(WaterZoneBounds.GetExtent());
290             Объявляет — float ZoneExtentScale = WaterEditorModule::CVarOverrideNewWaterZoneScale.GetValueOnGameThread();
291             Объявляет — const float MinimumMargin = WaterEditorModule::CVarOverrideNewWaterZoneMinimumMargin.GetValueOnGameThread();
293             Если (ZoneExtentScale == 0)
295               Записывает в ZoneExtentScale значение GetDefault<UWaterEditorSettings>()->WaterZoneActorDefaults.NewWaterZoneScale
298             Если (ZoneExtentScale != 0)
300               Записывает в NewExtent значение FMath::Abs(ZoneExtentScale) * NewExtent
303             Если ((MinimumMargin > 0) && (LandscapeBounds.IsValid))
305               Объявляет — const FVector2D LandscapeBoundsDiameter = 2.f * FVector2D(LandscapeBounds.GetExtent());
306               Объявляет — const FVector2D MinimumWaterZoneExtent = LandscapeBoundsDiameter + 2.f * MinimumMargin;
308               Записывает в NewExtent.X значение (NewExtent.X < MinimumWaterZoneExtent.X) ? MinimumWaterZoneExtent.X : NewExtent.X
309               Записывает в NewExtent.Y значение (NewExtent.Y < MinimumWaterZoneExtent.Y) ? MinimumWaterZoneExtent.Y : NewExtent.Y
312             Вызывает WaterZoneActor->SetZoneExtent(NewExtent)
316       Иначе
318         Вызывает UE_LOGF(LogWaterEditor, Warning, "Could not find Water Zone class %ls to spawn", *WaterEditorSettings->GetWaterZoneClassPath().GetAssetPathString())
324     Вызывает check(WaterBodyActor->GetWaterBodyComponent())
325     Если (UWaterBodyOceanComponent* OceanComponent = Cast<UWaterBodyOceanComponent>(WaterBodyActor->GetWaterBodyComponent()))
327       Вызывает OceanComponent->FillWaterZoneWithOcean()
```

<a id="sym-354089"></a>

## FWaterEditorModule::OnLevelActorAddedToWorld::__anond6e13ac60202

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 207 · function

```
FWaterEditorModule::OnLevelActorAddedToWorld::__anond6e13ac60202(const FLandscapeLayer& Layer)
```

Лямбда AST · строки 207–219

```
206 Захват лямбды — [&bHasWaterManager]
208 Перебор — for (const FLandscapeLayerBrush& Brush : Layer.Brushes)
210   Обновляет bHasWaterManager операцией |= с Cast<AWaterLandscapeBrush>(Brush.GetBrush()) != nullptr
211   Если (bHasWaterManager)
214     Возвращает false
218 Возвращает true
```

<a id="sym-354090"></a>

## FWaterEditorModule::CheckForWaterCollisionProfile

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 333 · function

```
void FWaterEditorModule::CheckForWaterCollisionProfile()
```

AST · строки 333–349

```
336 Объявляет — const FName WaterCollisionProfileName = GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterCollisionProfileName();
337 Объявляет — FCollisionResponseTemplate WaterBodyCollisionProfile;
338 Если (!UCollisionProfile::Get()->GetProfileTemplate(WaterCollisionProfileName, WaterBodyCollisionProfile))
341   Если (FApp::HasProjectName())
343     Вызывает FMessageLog("LoadErrors").Error() ->AddToken(FTextToken::Create(LOCTEXT("MissingWaterCollisionProfile", "Collision Profile settings do not include an entry for the Water Body Collision profile, which is required for water collision to function."))) ->AddToken(FActionToken::Create(LOCTEXT("AddWaterCollisionProfile", "Add entry to DefaultEngine.ini?"), FText(), FOnActionTokenExecuted::CreateRaw(this, &FWaterEditorModule::AddWaterCollisionProfile), true))
```

<a id="sym-354091"></a>

## FWaterEditorModule::AddWaterCollisionProfile

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 351 · function

```
void FWaterEditorModule::AddWaterCollisionProfile()
```

AST · строки 351–375

```
354 Объявляет — const FName WaterCollisionProfileName = GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterCollisionProfileName();
355 Объявляет — FCollisionResponseTemplate WaterBodyCollisionProfile;
356 Если (FApp::HasProjectName() && !UCollisionProfile::Get()->GetProfileTemplate(WaterCollisionProfileName, WaterBodyCollisionProfile))
358   Записывает в WaterBodyCollisionProfile.Name значение WaterCollisionProfileName
359   Записывает в WaterBodyCollisionProfile.CollisionEnabled значение ECollisionEnabled::QueryOnly
360   Записывает в WaterBodyCollisionProfile.ObjectType значение ECollisionChannel::ECC_WorldStatic
361   Записывает в WaterBodyCollisionProfile.bCanModify значение false
362   Записывает в WaterBodyCollisionProfile.ResponseToChannels значение FCollisionResponseContainer::GetDefaultResponseContainer()
363   Записывает в WaterBodyCollisionProfile.ResponseToChannels.Camera значение ECR_Ignore
364   Записывает в WaterBodyCollisionProfile.ResponseToChannels.Visibility значение ECR_Ignore
365   Записывает в WaterBodyCollisionProfile.ResponseToChannels.WorldDynamic значение ECR_Overlap
366   Записывает в WaterBodyCollisionProfile.ResponseToChannels.Pawn значение ECR_Overlap
367   Записывает в WaterBodyCollisionProfile.ResponseToChannels.PhysicsBody значение ECR_Overlap
368   Записывает в WaterBodyCollisionProfile.ResponseToChannels.Destructible значение ECR_Overlap
369   Записывает в WaterBodyCollisionProfile.ResponseToChannels.Vehicle значение ECR_Overlap
370   Ветка препроцессора — #if WITH_EDITORONLY_DATA
371     Записывает в WaterBodyCollisionProfile.HelpMessage значение TEXT("Default Water Collision Profile (Created by Water Plugin)")
373   Вызывает FCollisionProfilePrivateAccessor::AddProfileTemplate(WaterBodyCollisionProfile)
```

<a id="sym-354092"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorModule.cpp, строка 378 · prototype

```
IMPLEMENT_MODULE(FWaterEditorModule,WaterEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-354093"></a>

## FWaterBrushActorDefaults::FWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 15 · function

```
FWaterBrushActorDefaults::FWaterBrushActorDefaults()
```

AST · строки 15–23

```
18 Объявляет — static ConstructorHelpers::FObjectFinder<UCurveFloat> WaterElevationCurveAssetRef(TEXT("/Water/Curves/FloatCurve.FloatCurve"));
19 Записывает в CurveSettings.ElevationCurveAsset значение WaterElevationCurveAssetRef.Object
20 Записывает в CurveSettings.bUseCurveChannel значение true
21 Записывает в CurveSettings.ChannelDepth значение 256.0f
22 Записывает в CurveSettings.CurveRampWidth значение 1024.0f
```

<a id="sym-354094"></a>

## FWaterZoneActorDefaults::FWaterZoneActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 25 · function

```
FWaterZoneActorDefaults::FWaterZoneActorDefaults()
```

AST · строки 25–27

```
26 Инициализирует — : FarDistanceMaterial(FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Water_FarMesh.Water_FarMesh")))
27 Пустое тело функции.
```

<a id="sym-354095"></a>

## FWaterZoneActorDefaults::GetFarDistanceMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 29 · function

```
UMaterialInterface * FWaterZoneActorDefaults::GetFarDistanceMaterial() const
```

Возвращает результат FarDistanceMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FarDistanceMaterial.LoadSynchronous()
```

<a id="sym-354096"></a>

## FWaterBodyDefaults::FWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 34 · function

```
FWaterBodyDefaults::FWaterBodyDefaults()
```

AST · строки 34–38

```
35 Инициализирует — : WaterMaterial(FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Water_Material.Water_Material"))) , WaterHLODMaterial(FSoftObjectPath(TEXT("/Water/Materials/HLOD/HLODWater.HLODWater"))) , UnderwaterPostProcessMaterial(FSoftObjectPath(TEXT("/Water/Materials/PostProcessing/M_UnderWater_PostProcess_Volume.M_UnderWater_PostProcess_Volume")))
38 Пустое тело функции.
```

<a id="sym-354097"></a>

## FWaterBodyDefaults::GetWaterMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 40 · function

```
UMaterialInterface * FWaterBodyDefaults::GetWaterMaterial() const
```

Возвращает результат WaterMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает WaterMaterial.LoadSynchronous()
```

<a id="sym-354098"></a>

## FWaterBodyDefaults::GetWaterStaticMeshMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 45 · function

```
UMaterialInterface * FWaterBodyDefaults::GetWaterStaticMeshMaterial() const
```

Возвращает результат WaterStaticMeshMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает WaterStaticMeshMaterial.LoadSynchronous()
```

<a id="sym-354099"></a>

## FWaterBodyDefaults::GetWaterHLODMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 50 · function

```
UMaterialInterface * FWaterBodyDefaults::GetWaterHLODMaterial() const
```

Возвращает результат WaterHLODMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает WaterHLODMaterial.LoadSynchronous()
```

<a id="sym-354100"></a>

## FWaterBodyDefaults::GetUnderwaterPostProcessMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 55 · function

```
UMaterialInterface * FWaterBodyDefaults::GetUnderwaterPostProcessMaterial() const
```

Возвращает результат UnderwaterPostProcessMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает UnderwaterPostProcessMaterial.LoadSynchronous()
```

<a id="sym-354101"></a>

## FWaterBodyRiverDefaults::FWaterBodyRiverDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 60 · function

```
FWaterBodyRiverDefaults::FWaterBodyRiverDefaults()
```

AST · строки 60–73

```
61 Инициализирует — : FWaterBodyDefaults() , RiverToOceanTransitionMaterial(FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Transitions/Water_Material_River_To_Ocean_Transition.Water_Material_River_To_Ocean_Transition"))) , RiverToLakeTransitionMaterial(FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Transitions/Water_Material_River_To_Lake_Transition.Water_Material_River_To_Lake_Transition")))
65 Записывает в BrushDefaults.CurveSettings.CurveRampWidth значение 512.0f
66 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.FalloffMode значение EWaterBrushFalloffMode::Width
68 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.EdgeOffset значение 256.0f
69 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.ZOffset значение 16.0f
71 Записывает в WaterMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Water_Material_River.Water_Material_River"))
72 Записывает в WaterStaticMeshMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/LODs/Water_Material_River_LOD.Water_Material_River_LOD"))
```

<a id="sym-354102"></a>

## FWaterBodyRiverDefaults::GetRiverToOceanTransitionMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 75 · function

```
UMaterialInterface * FWaterBodyRiverDefaults::GetRiverToOceanTransitionMaterial() const
```

Возвращает результат RiverToOceanTransitionMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает RiverToOceanTransitionMaterial.LoadSynchronous()
```

<a id="sym-354103"></a>

## FWaterBodyRiverDefaults::GetRiverToLakeTransitionMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 80 · function

```
UMaterialInterface * FWaterBodyRiverDefaults::GetRiverToLakeTransitionMaterial() const
```

Возвращает результат RiverToLakeTransitionMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает RiverToLakeTransitionMaterial.LoadSynchronous()
```

<a id="sym-354104"></a>

## FWaterBodyLakeDefaults::FWaterBodyLakeDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 85 · function

```
FWaterBodyLakeDefaults::FWaterBodyLakeDefaults()
```

AST · строки 85–97

```
86 Инициализирует — : FWaterBodyDefaults()
88 Записывает в BrushDefaults.CurveSettings.ChannelEdgeOffset значение 0.0f
89 Записывает в BrushDefaults.CurveSettings.ChannelDepth значение 500.0f
90 Записывает в BrushDefaults.CurveSettings.CurveRampWidth значение 2000.0f
92 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.EdgeOffset значение 500.0f
93 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.ZOffset значение 0.0f
95 Записывает в WaterMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Water_Material_Lake.Water_Material_Lake"))
96 Записывает в WaterStaticMeshMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/LODs/Water_Material_Lake_LOD.Water_Material_Lake_LOD"))
```

<a id="sym-354105"></a>

## FWaterBodyOceanDefaults::FWaterBodyOceanDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 99 · function

```
FWaterBodyOceanDefaults::FWaterBodyOceanDefaults()
```

AST · строки 99–111

```
100 Инициализирует — : FWaterBodyDefaults()
102 Записывает в BrushDefaults.CurveSettings.ChannelEdgeOffset значение -1000.0f
103 Записывает в BrushDefaults.CurveSettings.ChannelDepth значение 2000.0f
104 Записывает в BrushDefaults.CurveSettings.CurveRampWidth значение 8000.0f
106 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.EdgeOffset значение 1000.0f
107 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.ZOffset значение 32.0f
109 Записывает в WaterMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Water_Material_Ocean.Water_Material_Ocean"))
110 Записывает в WaterStaticMeshMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/LODs/Water_Material_Ocean_LOD.Water_Material_Ocean_LOD"))
```

<a id="sym-354106"></a>

## FWaterBodyCustomDefaults::FWaterBodyCustomDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 113 · function

```
FWaterBodyCustomDefaults::FWaterBodyCustomDefaults()
```

AST · строки 113–119

```
114 Инициализирует — : FWaterBodyDefaults() , WaterMesh(FSoftObjectPath(TEXT("/Water/Meshes/S_WaterPlane_256.S_WaterPlane_256")))
117 Записывает в WaterMaterial значение FSoftObjectPath(TEXT("/Water/Materials/WaterSurface/Water_Material_CustomMesh.Water_Material_CustomMesh"))
118 Записывает в UnderwaterPostProcessMaterial значение FSoftObjectPath(TEXT("/Water/Materials/PostProcessing/MI_UnderWater_PostProcess_Volume_Custom.MI_UnderWater_PostProcess_Volume_Custom"))
```

<a id="sym-354107"></a>

## FWaterBodyCustomDefaults::GetWaterMesh

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 121 · function

```
UStaticMesh * FWaterBodyCustomDefaults::GetWaterMesh() const
```

Возвращает результат WaterMesh.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает WaterMesh.LoadSynchronous()
```

<a id="sym-354108"></a>

## FWaterBodyIslandDefaults::FWaterBodyIslandDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 126 · function

```
FWaterBodyIslandDefaults::FWaterBodyIslandDefaults()
```

AST · строки 126–140

```
128 Объявляет — static ConstructorHelpers::FObjectFinder<UCurveFloat> IslandElevationCurveAssetRef(TEXT("/Water/Curves/FloatCurve_WaterBodyIsland.FloatCurve_WaterBodyIsland"));
129 Записывает в BrushDefaults.CurveSettings.ElevationCurveAsset значение IslandElevationCurveAssetRef.Object
130 Записывает в BrushDefaults.CurveSettings.bUseCurveChannel значение true
131 Записывает в BrushDefaults.CurveSettings.ChannelDepth значение 0.0f
132 Записывает в BrushDefaults.CurveSettings.CurveRampWidth значение 1024.0f
134 Записывает в BrushDefaults.HeightmapSettings.BlendMode значение EWaterBrushBlendType::AlphaBlend
135 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.FalloffMode значение EWaterBrushFalloffMode::Angle
136 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.FalloffAngle значение 45.0f
137 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.FalloffWidth значение 1024.0f
138 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.EdgeOffset значение 0
139 Записывает в BrushDefaults.HeightmapSettings.FalloffSettings.ZOffset значение 0
```

<a id="sym-354109"></a>

## UWaterEditorSettings::UWaterEditorSettings

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 142 · function

```
UWaterEditorSettings::UWaterEditorSettings()
```

AST · строки 142–176

```
143 Инициализирует — : TextureGroupForGeneratedTextures(TEXTUREGROUP_World) , MaxWaterVelocityAndHeightTextureSize(2048) , LandscapeMaterialParameterCollection(FSoftObjectPath(TEXT("/Landmass/Landscape/BlueprintBrushes/MPC/MPC_Landscape.MPC_Landscape"))) , WaterZoneClassPath(TEXT("/Script/Water.WaterZone")) , WaterManagerClassPath(TEXT("/Script/WaterEditor.WaterBrushManager")) , DefaultBrushAngleFalloffMaterial(FSoftObjectPath(TEXT("/Water/Materials/Brushes/MeshBrush_Angle.MeshBrush_Angle"))) , DefaultBrushIslandFalloffMaterial(FSoftObjectPath(TEXT("/Water/Materials/Brushes/MeshBrush_Island.MeshBrush_Island"))) , DefaultBrushWidthFalloffMaterial(FSoftObjectPath(TEXT("/Water/Materials/Brushes/MeshBrush_Width.MeshBrush_Width"))) , DefaultBrushWeightmapMaterial(FSoftObjectPath(TEXT("/Water/Materials/Brushes/MeshBrush_Weightmap.MeshBrush_Weightmap"))) , DefaultCacheDistanceFieldCacheMaterial(FSoftObjectPath(TEXT("/Landmass/Landscape/BlueprintBrushes/Materials/CacheDistanceField.CacheDistanceField"))) , DefaultCompositeWaterBodyTextureMaterial(FSoftObjectPath(TEXT("/Water/Materials/Brushes/CompositeWaterBodyTexture.CompositeWaterBodyTexture"))) , DefaultJumpFloodStepMaterial(FSoftObjectPath(TEXT("/Landmass/DistanceFields/Materials/JumpFloodStep.JumpFloodStep"))) , DefaultBlurEdgesMaterial(FSoftObjectPath(TEXT("/Landmass/DistanceFields/Materials/BlurEdges.BlurEdges"))) , DefaultFindEdgesMaterial(FSoftObjectPath(TEXT("/Landmass/DistanceFields/Materials/DetectEdges.DetectEdges"))) , DefaultDrawCanvasMaterial(FSoftObjectPath(TEXT("/Water/Materials/Brushes/CanvasDrawing.CanvasDrawing"))) , DefaultRenderRiverSplineDepthsMaterial(FSoftObjectPath(TEXT("/Landmass/Landscape/BlueprintBrushes/Materials/RenderSplineDepths.RenderSplineDepths")))
162 Если (UWaterWavesAssetReference* WaterWavesRef = CreateEditorOnlyDefaultSubobject<UWaterWavesAssetReference>(TEXT("DefaultLakeWaterWaves"), /* bTransient = */false))
164   Объявляет — static ConstructorHelpers::FObjectFinder<UWaterWavesAsset> WaterWavesAssetRef(TEXT("/Water/Waves/GerstnerWaves_Lake.GerstnerWaves_Lake"));
165   Вызывает WaterWavesRef->SetWaterWavesAsset(WaterWavesAssetRef.Object)
166   Записывает в WaterBodyLakeDefaults.WaterWaves значение WaterWavesRef
170 Если (UWaterWavesAssetReference* WaterWavesRef = CreateEditorOnlyDefaultSubobject<UWaterWavesAssetReference>(TEXT("DefaultOceanWaterWaves"), /* bTransient = */false))
172   Объявляет — static ConstructorHelpers::FObjectFinder<UWaterWavesAsset> WaterWavesAssetRef(TEXT("/Water/Waves/GerstnerWaves_Ocean.GerstnerWaves_Ocean"));
173   Вызывает WaterWavesRef->SetWaterWavesAsset(WaterWavesAssetRef.Object)
174   Записывает в WaterBodyOceanDefaults.WaterWaves значение WaterWavesRef
```

<a id="sym-354110"></a>

## UWaterEditorSettings::GetWaterZoneClass

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 178 · function

```
TSubclassOf<AWaterZone> UWaterEditorSettings::GetWaterZoneClass() const
```

AST · строки 178–181

```
180 Возвращает WaterZoneClassPath.TryLoadClass<AWaterZone>()
```

<a id="sym-354111"></a>

## UWaterEditorSettings::GetWaterManagerClass

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 183 · function

```
TSubclassOf<AWaterLandscapeBrush> UWaterEditorSettings::GetWaterManagerClass() const
```

AST · строки 183–186

```
185 Возвращает WaterManagerClassPath.TryLoadClass<AWaterLandscapeBrush>()
```

<a id="sym-354112"></a>

## UWaterEditorSettings::GetDefaultBrushAngleFalloffMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 188 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushAngleFalloffMaterial() const
```

Возвращает результат DefaultBrushAngleFalloffMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает DefaultBrushAngleFalloffMaterial.LoadSynchronous()
```

<a id="sym-354113"></a>

## UWaterEditorSettings::GetDefaultBrushIslandFalloffMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 193 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushIslandFalloffMaterial() const
```

Возвращает результат DefaultBrushIslandFalloffMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает DefaultBrushIslandFalloffMaterial.LoadSynchronous()
```

<a id="sym-354114"></a>

## UWaterEditorSettings::GetDefaultBrushWidthFalloffMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 198 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushWidthFalloffMaterial() const
```

Возвращает результат DefaultBrushWidthFalloffMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает DefaultBrushWidthFalloffMaterial.LoadSynchronous()
```

<a id="sym-354115"></a>

## UWaterEditorSettings::GetDefaultBrushWeightmapMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 203 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushWeightmapMaterial() const
```

Возвращает результат DefaultBrushWeightmapMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает DefaultBrushWeightmapMaterial.LoadSynchronous()
```

<a id="sym-354116"></a>

## UWaterEditorSettings::GetDefaultCacheDistanceFieldCacheMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 208 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultCacheDistanceFieldCacheMaterial() const
```

Возвращает результат DefaultCacheDistanceFieldCacheMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает DefaultCacheDistanceFieldCacheMaterial.LoadSynchronous()
```

<a id="sym-354117"></a>

## UWaterEditorSettings::GetDefaultCompositeWaterBodyTextureMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 213 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultCompositeWaterBodyTextureMaterial() const
```

Возвращает результат DefaultCompositeWaterBodyTextureMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает DefaultCompositeWaterBodyTextureMaterial.LoadSynchronous()
```

<a id="sym-354118"></a>

## UWaterEditorSettings::GetDefaultJumpFloodStepMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 218 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultJumpFloodStepMaterial() const
```

Возвращает результат DefaultJumpFloodStepMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает DefaultJumpFloodStepMaterial.LoadSynchronous()
```

<a id="sym-354119"></a>

## UWaterEditorSettings::GetDefaultBlurEdgesMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 223 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBlurEdgesMaterial() const
```

Возвращает результат DefaultBlurEdgesMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает DefaultBlurEdgesMaterial.LoadSynchronous()
```

<a id="sym-354120"></a>

## UWaterEditorSettings::GetDefaultFindEdgesMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 228 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultFindEdgesMaterial() const
```

Возвращает результат DefaultFindEdgesMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает DefaultFindEdgesMaterial.LoadSynchronous()
```

<a id="sym-354121"></a>

## UWaterEditorSettings::GetDefaultDrawCanvasMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 233 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultDrawCanvasMaterial() const
```

Возвращает результат DefaultDrawCanvasMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает DefaultDrawCanvasMaterial.LoadSynchronous()
```

<a id="sym-354122"></a>

## UWaterEditorSettings::GetDefaultRenderRiverSplineDepthsMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSettings.cpp, строка 238 · function

```
UMaterialInterface * UWaterEditorSettings::GetDefaultRenderRiverSplineDepthsMaterial() const
```

Возвращает результат DefaultRenderRiverSplineDepthsMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает DefaultRenderRiverSplineDepthsMaterial.LoadSynchronous()
```

<a id="sym-354123"></a>

## UE::Water::MarkOutdatedPackagesDirty

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 25 · function

```
void UE::Water::MarkOutdatedPackagesDirty()
```

AST · строки 25–32

```
27 Объявляет — const IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
28 Если (IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
30   Вызывает WaterEditorServices->DirtyAllModifiedPackages()
```

<a id="sym-354124"></a>

## UWaterEditorSubsystem::UWaterEditorSubsystem

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 35 · function

```
UWaterEditorSubsystem::UWaterEditorSubsystem()
```

AST · строки 35–52

```
37 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> DefaultWaterActorSprite; ConstructorHelpers::FObjectFinderOptional<UTexture2D> ErrorSprite; FConstructorStatics() : DefaultWaterActorSprite(TEXT("/Water/Icons/WaterSprite")) , ErrorSprite(TEXT("/Water/Icons/WaterErrorSprite")) { } }
48 Объявляет — static FConstructorStatics ConstructorStatics;
50 Записывает в DefaultWaterActorSprite значение ConstructorStatics.DefaultWaterActorSprite.Get()
51 Записывает в ErrorSprite значение ConstructorStatics.ErrorSprite.Get()
```

<a id="sym-354125"></a>

## UWaterEditorSubsystem::UWaterEditorSubsystem::FConstructorStatics::FConstructorStatics

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 42 · function

```
UWaterEditorSubsystem::UWaterEditorSubsystem::FConstructorStatics::FConstructorStatics()
```

AST · строки 42–46

```
43 Инициализирует — : DefaultWaterActorSprite(TEXT("/Water/Icons/WaterSprite")) , ErrorSprite(TEXT("/Water/Icons/WaterErrorSprite"))
45 Пустое тело функции.
```

<a id="sym-354126"></a>

## UWaterEditorSubsystem::Initialize

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 54 · function

```
void UWaterEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 54–66

```
56 Вызывает Super::Initialize(Collection)
58 Записывает в LandscapeMaterialParameterCollection значение GetDefault<UWaterEditorSettings>()->LandscapeMaterialParameterCollection.LoadSynchronous()
60 Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
61 Вызывает WaterModule.SetWaterEditorServices(this)
63 Вызывает UPackage::PackageDirtyStateChangedEvent.AddUObject(this, &UWaterEditorSubsystem::OnPackageDirtied)
64 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
65 Вызывает LevelEditor.OnMapChanged().AddUObject(this, &UWaterEditorSubsystem::OnMapChanged)
```

<a id="sym-354127"></a>

## UWaterEditorSubsystem::Deinitialize

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 68 · function

```
void UWaterEditorSubsystem::Deinitialize()
```

AST · строки 68–84

```
70 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
71 Вызывает LevelEditor.OnMapChanged().RemoveAll(this)
72 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
74 Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
75 Если (IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
77   Если (WaterEditorServices == this)
79     Вызывает WaterModule.SetWaterEditorServices(nullptr)
83 Вызывает Super::Deinitialize()
```

<a id="sym-354128"></a>

## UWaterEditorSubsystem::RegisterWaterActorSprite

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 86 · function

```
void UWaterEditorSubsystem::RegisterWaterActorSprite(UClass * InClass,UTexture2D * Texture)
```

Передаёт управление WaterActorSprites.Add с аргументами InClass, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает WaterActorSprites.Add(InClass, Texture)
```

<a id="sym-354129"></a>

## UWaterEditorSubsystem::GetWaterActorSprite

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 91 · function

```
UTexture2D * UWaterEditorSubsystem::GetWaterActorSprite(UClass * InClass) const
```

AST · строки 91–109

```
93 Объявляет — UClass const* Class = InClass;
94 Объявляет — typename decltype(WaterActorSprites)::ValueType const* SpritePtr = nullptr;
97 Цикл с условием — while (Class != nullptr && SpritePtr == nullptr)
99   Записывает в SpritePtr значение WaterActorSprites.Find(Class)
100   Записывает в Class значение Class->GetSuperClass()
103 Если (SpritePtr != nullptr)
105   Возвращает *SpritePtr
108 Возвращает DefaultWaterActorSprite
```

<a id="sym-354130"></a>

## UWaterEditorSubsystem::GetEditorWorld

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 111 · function

```
UWorld * UWaterEditorSubsystem::GetEditorWorld() const
```

AST · строки 111–114

```
113 Возвращает GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr
```

<a id="sym-354131"></a>

## UWaterEditorSubsystem::UpdateModifiedPackagesMessage

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 116 · function

```
void UWaterEditorSubsystem::UpdateModifiedPackagesMessage()
```

AST · строки 116–137

```
118 Если (UWorld* EditorWorld = GetEditorWorld())
120   Если (UActionableMessageSubsystem* ActionableMessageSubsystem = EditorWorld->GetSubsystem<UActionableMessageSubsystem>())
122     Если (PackagesNeedingDirtying.Num() > 0)
124       Объявляет — FActionableMessage Message;
125       Записывает в Message.Message значение LOCTEXT("WaterBodiesNeedSave_Message", "Some water bodies are not up to date")
126       Записывает в Message.Tooltip значение LOCTEXT("WaterBodiesNeedSave_Tooltip", "Some water bodies have some derived data that is being rebuilt on load. This is causing editor loading to slow down and can be resolved by simply resaving the water bodies.")
127       Записывает в Message.ActionMessage значение LOCTEXT("WaterBodiesNeedSave_ActionMsg", "Mark Dirty")
128       Записывает в Message.ActionCallback значение UE::Water::MarkOutdatedPackagesDirty
129       Вызывает ActionableMessageSubsystem->SetActionableMessage(UE::Water::WaterBodiesNeedSaveKey, Message)
131     Иначе
133       Вызывает ActionableMessageSubsystem->ClearActionableMessage(UE::Water::WaterBodiesNeedSaveKey)
```

<a id="sym-354132"></a>

## UWaterEditorSubsystem::OnPackageDirtied

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 139 · function

```
void UWaterEditorSubsystem::OnPackageDirtied(UPackage * Package)
```

AST · строки 139–152

```
141 Если (!bSuppressOnDirtyEvents)
143   Если (Package && Package->IsDirty())
146     Если (PackagesNeedingDirtying.Remove(Package) > 0)
148       Вызывает UpdateModifiedPackagesMessage()
```

<a id="sym-354133"></a>

## UWaterEditorSubsystem::OnMapChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 154 · function

```
void UWaterEditorSubsystem::OnMapChanged(UWorld * InWorld,EMapChangeType InChangeType)
```

AST · строки 154–161

```
157 Если (InChangeType == EMapChangeType::TearDownWorld)
159   Вызывает ClearModifiedPackages()
```

<a id="sym-354134"></a>

## UWaterEditorSubsystem::TryMarkPackageAsModified

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 163 · function

```
bool UWaterEditorSubsystem::TryMarkPackageAsModified(UPackage * InPackage)
```

AST · строки 163–188

```
166 Если (GIsTransacting)
168   Возвращает false
172 Если (InPackage->IsDirty())
174   Возвращает false
178 Если (FPackageName::IsTempPackage(InPackage->GetName()))
180   Возвращает false
183 Вызывает PackagesNeedingDirtying.Add(InPackage)
185 Вызывает UpdateModifiedPackagesMessage()
187 Возвращает true
```

<a id="sym-354135"></a>

## UWaterEditorSubsystem::HasAnyModifiedPackages

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 190 · function

```
bool UWaterEditorSubsystem::HasAnyModifiedPackages() const
```

AST · строки 190–193

```
192 Возвращает IntCastChecked<int32>(Algo::CountIf(PackagesNeedingDirtying, [](const TWeakObjectPtr<UPackage>& InWeakPackagePtr) { return InWeakPackagePtr.IsValid(); })) > 0
```

<a id="sym-354136"></a>

## UWaterEditorSubsystem::HasAnyModifiedPackages::__anon6d44f26f0102

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 192 · function

```
UWaterEditorSubsystem::HasAnyModifiedPackages::__anon6d44f26f0102(const TWeakObjectPtr<UPackage>& InWeakPackagePtr)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — []
192 Возвращает InWeakPackagePtr.IsValid()
```

<a id="sym-354137"></a>

## UWaterEditorSubsystem::ForEachModifiedPackage

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 195 · function

```
void UWaterEditorSubsystem::ForEachModifiedPackage(const TFunctionRef<bool (UPackage *)> & Func) const
```

AST · строки 195–207

```
197 Перебор — for (TWeakObjectPtr<UPackage> WeakPackage : PackagesNeedingDirtying)
199   Если (WeakPackage.IsValid())
201     Если (!Func(WeakPackage.Get()))
203       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-354138"></a>

## UWaterEditorSubsystem::ClearModifiedPackages

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 209 · function

```
void UWaterEditorSubsystem::ClearModifiedPackages()
```

AST · строки 209–213

```
211 Вызывает PackagesNeedingDirtying.Empty()
212 Вызывает UpdateModifiedPackagesMessage()
```

<a id="sym-354139"></a>

## UWaterEditorSubsystem::DirtyAllModifiedPackages

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 215 · function

```
void UWaterEditorSubsystem::DirtyAllModifiedPackages()
```

AST · строки 215–229

```
217 Объявляет — TGuardValue<bool> SuppressOnDirtyEvents(bSuppressOnDirtyEvents, true);
219 Вызывает ForEachModifiedPackage([](UPackage* Package) { if (!Package->IsDirty()) { Package->SetDirtyFlag(true); } return true; })
228 Вызывает ClearModifiedPackages()
```

<a id="sym-354140"></a>

## UWaterEditorSubsystem::DirtyAllModifiedPackages::__anon6d44f26f0202

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 220 · function

```
UWaterEditorSubsystem::DirtyAllModifiedPackages::__anon6d44f26f0202(UPackage* Package)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — []
221 Если (!Package->IsDirty())
223   Вызывает Package->SetDirtyFlag(true)
225 Возвращает true
```

<a id="sym-354141"></a>

## UWaterEditorSubsystem::GetShouldUpdateWaterMeshDuringInteractiveChanges

Plugins/Experimental/Water/Source/Editor/Private/WaterEditorSubsystem.cpp, строка 231 · function

```
bool UWaterEditorSubsystem::GetShouldUpdateWaterMeshDuringInteractiveChanges() const
```

AST · строки 231–234

```
233 Возвращает GetDefault<UWaterEditorSettings>()->GetShouldUpdateWaterMeshDuringInteractiveChanges()
```

<a id="sym-354142"></a>

## AWaterLandscapeBrush::AWaterLandscapeBrush

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 29 · function

```
AWaterLandscapeBrush::AWaterLandscapeBrush(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–34

```
31 Вызывает SetCanAffectHeightmap(true)
33 Записывает в ActorIcon значение FWaterIconHelper::EnsureSpriteComponentCreated(this, TEXT("/Water/Icons/WaterLandscapeBrushSprite"))
```

<a id="sym-354143"></a>

## AWaterLandscapeBrush::AddActorInternal

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 36 · function

```
void AWaterLandscapeBrush::AddActorInternal(AActor * Actor,const UWorld * ThisWorld,UObject * InCache,bool bTriggerEvent,bool bModify)
```

AST · строки 36–67

```
38 Если (IsActorAffectingLandscape(Actor) && !Actor->HasAnyFlags(RF_Transient | RF_ClassDefaultObject | RF_ArchetypeObject) && IsValidChecked(Actor) && !Actor->IsUnreachable() && Actor->GetLevel() != nullptr && !Actor->GetLevel()->bIsBeingRemoved && ThisWorld == Actor->GetWorld() && !ActorsAffectingLandscape.Contains(Cast<IWaterBrushActorInterface>(Actor)))
47   Если (bModify)
49     Объявляет — const bool bMarkPackageDirty = false;
50     Вызывает Modify(bMarkPackageDirty)
53   Объявляет — IWaterBrushActorInterface* WaterBrushActor = CastChecked<IWaterBrushActorInterface>(Actor);
54   Вызывает ActorsAffectingLandscape.Add(TWeakInterfacePtr<IWaterBrushActorInterface>(WaterBrushActor))
56   Если (InCache)
58     Вызывает Cache.Add(TSoftObjectPtr<AActor>(Actor), InCache)
61   Если (bTriggerEvent)
63     Вызывает UpdateAffectedWeightmaps()
64     Вызывает OnActorsAffectingLandscapeChanged()
```

<a id="sym-354144"></a>

## AWaterLandscapeBrush::RemoveActorInternal

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 69 · function

```
void AWaterLandscapeBrush::RemoveActorInternal(AActor * Actor)
```

AST · строки 69–85

```
71 Объявляет — IWaterBrushActorInterface* WaterBrushActor = CastChecked<IWaterBrushActorInterface>(Actor);
73 Объявляет — const bool bMarkPackageDirty = false;
74 Вызывает Modify(bMarkPackageDirty)
75 Объявляет — int32 Index = ActorsAffectingLandscape.IndexOfByKey(TWeakInterfacePtr<IWaterBrushActorInterface>(WaterBrushActor));
76 Если (Index != INDEX_NONE)
78   Вызывает ActorsAffectingLandscape.RemoveAt(Index)
79   Вызывает Cache.Remove(TSoftObjectPtr<AActor>(Actor))
81   Вызывает OnActorsAffectingLandscapeChanged()
83   Вызывает UpdateAffectedWeightmaps()
```

<a id="sym-354145"></a>

## AWaterLandscapeBrush::BlueprintWaterBodiesChanged_Implementation

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 87 · function

```
void AWaterLandscapeBrush::BlueprintWaterBodiesChanged_Implementation()
```

Передаёт управление BlueprintWaterBodiesChanged_Native без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает BlueprintWaterBodiesChanged_Native()
```

<a id="sym-354146"></a>

## AWaterLandscapeBrush::UpdateAffectedWeightmaps

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 92 · function

```
void AWaterLandscapeBrush::UpdateAffectedWeightmaps()
```

AST · строки 92–105

```
94 Вызывает AffectedWeightmapLayers.Empty()
95 Перебор — for (const TWeakInterfacePtr<IWaterBrushActorInterface>& WaterBrushActor : ActorsAffectingLandscape)
97   Если (WaterBrushActor.IsValid())
99     Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& Pair : WaterBrushActor->GetLayerWeightmapSettings())
101       Вызывает AffectedWeightmapLayers.AddUnique(Pair.Key)
```

<a id="sym-354147"></a>

## FGetActorsOfType::operator ()

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 111 · function

```
void FGetActorsOfType::operator ()(const AWaterLandscapeBrush * Brush,TSubclassOf<T> ActorClass,TArray<T * > & OutActors)
```

AST · строки 111–122

```
113 Вызывает OutActors.Empty()
114 Перебор — for (const TWeakInterfacePtr<IWaterBrushActorInterface>& WaterBrushActor : Brush->ActorsAffectingLandscape)
116   Объявляет — T* Actor = Cast<T>(WaterBrushActor.GetObject());
117   Если (Actor && Actor->IsA(ActorClass))
119     Вызывает OutActors.Add(Actor)
```

<a id="sym-354148"></a>

## AWaterLandscapeBrush::UpdateActors

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 125 · function

```
void AWaterLandscapeBrush::UpdateActors(bool bInTriggerEvents)
```

AST · строки 125–164

```
127 Если (IsTemplate())
129   Завершает вызов без значения
132 Вызывает check(!IsUnreachable())
134 Объявляет — const bool bMarkPackageDirty = false;
135 Вызывает Modify(bMarkPackageDirty)
137 Вызывает ClearActors()
140 Объявляет — TMap<TSoftObjectPtr<AActor>, TObjectPtr<UObject>> PreviousCache;
141 Вызывает Swap(Cache, PreviousCache)
143 Если (UWorld* World = GetWorld())
145   Цикл — for (FActorIterator It(World); It; ++It)
147     Объявляет — AActor* Actor = *It;
148     Если (IWaterBrushActorInterface* WaterBrushActor = Cast<IWaterBrushActorInterface>(Actor))
150       Объявляет — const TObjectPtr<UObject>* FoundCache = PreviousCache.Find(TSoftObjectPtr<AActor>(Actor));
151       Объявляет — const bool bTriggerEvent = false;
152       Объявляет — const bool bModify = false;
153       Вызывает AddActorInternal(Actor, World, FoundCache != nullptr ? *FoundCache : nullptr, bTriggerEvent, bModify)
158 Вызывает UpdateAffectedWeightmaps()
160 Если (bInTriggerEvents)
162   Вызывает OnActorsAffectingLandscapeChanged()
```

<a id="sym-354149"></a>

## AWaterLandscapeBrush::OnWaterBrushActorChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 166 · function

```
void AWaterLandscapeBrush::OnWaterBrushActorChanged(const IWaterBrushActorInterface::FWaterBrushActorChangedEventParams & InParams)
```

AST · строки 166–211

```
169 Если (IsUnreachable())
171   Завершает вызов без значения
174 Объявляет — AActor* Actor = CastChecked<AActor>(InParams.WaterBrushActor);
175 Объявляет — const bool bAffectsLandscape = InParams.WaterBrushActor->AffectsLandscape();
176 Объявляет — const bool bAffectsWaterMesh = InParams.WaterBrushActor->AffectsWaterMesh();
178 Объявляет — const bool bActorAlreadyAffectingLandscape = ActorsAffectingLandscape.Contains(InParams.WaterBrushActor);
180 Объявляет — bool bForceUpdateBrush = false;
182 Если (bAffectsLandscape != bActorAlreadyAffectingLandscape)
184   Если (bAffectsLandscape)
186     Вызывает AddActorInternal(Actor, GetWorld(), nullptr, /*bTriggerEvent = */true, /*bModify =*/true)
188   Иначе
190     Вызывает RemoveActorInternal(Actor)
193   Записывает в bForceUpdateBrush значение true
196 Если (InParams.bWeightmapSettingsChanged)
198   Вызывает UpdateAffectedWeightmaps()
201 Вызывает BlueprintWaterBodyChanged(Actor)
203 Объявляет — const ULandscapeSettings* LandscapeSettings = GetDefault<ULandscapeSettings>();
204 Вызывает check(LandscapeSettings != nullptr)
206 Объявляет — const bool bAllowLandscapeUpdate = (InParams.PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive) || LandscapeSettings->GetShouldUpdateEditLayersDuringInteractiveChanges();
207 Если (bForceUpdateBrush || (bAffectsLandscape && bAllowLandscapeUpdate))
209   Вызывает RequestLandscapeUpdate(/* bInUserTriggered = */ InParams.bUserTriggered)
```

<a id="sym-354150"></a>

## AWaterLandscapeBrush::OnActorsAffectingLandscapeChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 213 · function

```
void AWaterLandscapeBrush::OnActorsAffectingLandscapeChanged()
```

AST · строки 213–221

```
215 Вызывает BlueprintWaterBodiesChanged()
216 Вызывает RequestLandscapeUpdate()
217 Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
219   Вызывает WaterSubsystem->MarkAllWaterZonesForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
```

<a id="sym-354151"></a>

## AWaterLandscapeBrush::IsActorAffectingLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 223 · function

```
bool AWaterLandscapeBrush::IsActorAffectingLandscape(AActor * Actor) const
```

AST · строки 223–227

```
225 Объявляет — IWaterBrushActorInterface* WaterBrushActor = Cast<IWaterBrushActorInterface>(Actor);
226 Возвращает ((WaterBrushActor != nullptr) && WaterBrushActor->AffectsLandscape())
```

<a id="sym-354152"></a>

## AWaterLandscapeBrush::RegisterDelegates

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 229 · function

```
void AWaterLandscapeBrush::RegisterDelegates()
```

AST · строки 229–271

```
231 Если (!IsTemplate())
233   Записывает в OnWorldPostInitHandle значение FWorldDelegates::OnPostWorldInitialization.AddLambda([this](UWorld* World, const UWorld::InitializationValues IVS) { if (World == GetWorld()) { const bool bTriggerEvents = false; UpdateActors(bTriggerEvents); } })
242   Записывает в OnLevelAddedToWorldHandle значение FWorldDelegates::LevelAddedToWorld.AddLambda([this](ULevel* Level, UWorld* World) { if ((World == GetWorld()) && (World->IsEditorWorld() && (Level != nullptr) && !IsUnreachable() // It seems like we can receive this callback while being torn down && Algo::AnyOf(Level->Actors, [this](AActor* Actor) { return IsActorAffectingLandscape(Actor); }))) { UpdateActors(!UE::GetIsEditorLoadingPackage()); } })
254   Записывает в OnLevelRemovedFromWorldHandle значение FWorldDelegates::LevelRemovedFromWorld.AddLambda([this](ULevel* Level, UWorld* World) { if ((World == GetWorld()) && (World->IsEditorWorld() && (Level != nullptr) && !IsUnreachable() // It seems like we can receive this callback while being torn down && Algo::AnyOf(Level->Actors, [this](AActor* Actor) { return IsActorAffectingLandscape(Actor); }))) { UpdateActors(!UE::GetIsEditorLoadingPackage()); } })
266   Записывает в OnLevelActorAddedHandle значение GEngine->OnLevelActorAdded().AddUObject(this, &AWaterLandscapeBrush::OnLevelActorAdded)
267   Записывает в OnLevelActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddUObject(this, &AWaterLandscapeBrush::OnLevelActorRemoved)
269   Вызывает IWaterBrushActorInterface::GetOnWaterBrushActorChangedEvent().AddUObject(this, &AWaterLandscapeBrush::OnWaterBrushActorChanged)
```

<a id="sym-354153"></a>

## AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080102

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 234 · function

```
AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080102(UWorld* World, const UWorld::InitializationValues IVS)
```

Лямбда AST · строки 234–240

```
233 Захват лямбды — [this]
235 Если (World == GetWorld())
237   Объявляет — const bool bTriggerEvents = false;
238   Вызывает UpdateActors(bTriggerEvents)
```

<a id="sym-354154"></a>

## AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080202

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 243 · function

```
AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080202(ULevel* Level, UWorld* World)
```

Лямбда AST · строки 243–252

```
242 Захват лямбды — [this]
244 Если ((World == GetWorld()) && (World->IsEditorWorld() && (Level != nullptr) && !IsUnreachable() // It seems like we can receive this callback while being torn down && Algo::AnyOf(Level->Actors, [this](AActor* Actor) { return IsActorAffectingLandscape(Actor); })))
250   Вызывает UpdateActors(!UE::GetIsEditorLoadingPackage())
```

<a id="sym-354155"></a>

## AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080202::__anon4f2373080302

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 248 · function

```
AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080202::__anon4f2373080302(AActor* Actor)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Возвращает IsActorAffectingLandscape(Actor)
```

<a id="sym-354156"></a>

## AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080402

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 255 · function

```
AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080402(ULevel* Level, UWorld* World)
```

Лямбда AST · строки 255–264

```
254 Захват лямбды — [this]
256 Если ((World == GetWorld()) && (World->IsEditorWorld() && (Level != nullptr) && !IsUnreachable() // It seems like we can receive this callback while being torn down && Algo::AnyOf(Level->Actors, [this](AActor* Actor) { return IsActorAffectingLandscape(Actor); })))
262   Вызывает UpdateActors(!UE::GetIsEditorLoadingPackage())
```

<a id="sym-354157"></a>

## AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080402::__anon4f2373080502

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 260 · function

```
AWaterLandscapeBrush::RegisterDelegates::__anon4f2373080402::__anon4f2373080502(AActor* Actor)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this]
260 Возвращает IsActorAffectingLandscape(Actor)
```

<a id="sym-354158"></a>

## AWaterLandscapeBrush::PostActorCreated

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 273 · function

```
void AWaterLandscapeBrush::PostActorCreated()
```

AST · строки 273–281

```
275 Вызывает Super::PostActorCreated()
277 Вызывает RegisterDelegates()
279 Объявляет — constexpr bool bInTriggerEvents = true;
280 Вызывает UpdateActors(bInTriggerEvents)
```

<a id="sym-354159"></a>

## AWaterLandscapeBrush::PostLoad

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 283 · function

```
void AWaterLandscapeBrush::PostLoad()
```

AST · строки 283–292

```
285 Вызывает Super::PostLoad()
287 Вызывает RegisterDelegates()
290 Объявляет — constexpr bool bInTriggerEvents = false;
291 Вызывает UpdateActors(bInTriggerEvents)
```

<a id="sym-354160"></a>

## AWaterLandscapeBrush::OnLevelActorAdded

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 294 · function

```
void AWaterLandscapeBrush::OnLevelActorAdded(AActor * InActor)
```

AST · строки 294–301

```
296 Если ((InActor->GetWorld() == GetWorld()) && !IsUnreachable())
299   Вызывает AddActorInternal(InActor, GetWorld(), /*InCache = */nullptr, /*bTriggerEvent = */true, /*bModify = */true)
```

<a id="sym-354161"></a>

## AWaterLandscapeBrush::OnLevelActorRemoved

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 303 · function

```
void AWaterLandscapeBrush::OnLevelActorRemoved(AActor * InActor)
```

AST · строки 303–313

```
305 Если ((InActor->GetWorld() == GetWorld()) && !IsUnreachable())
308   Если (IsActorAffectingLandscape(InActor))
310     Вызывает RemoveActorInternal(InActor)
```

<a id="sym-354162"></a>

## AWaterLandscapeBrush::OnConstruction

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 315 · function

```
void AWaterLandscapeBrush::OnConstruction(const FTransform & Transform)
```

AST · строки 315–320

```
317 Вызывает Super::OnConstruction(Transform)
319 Вызывает UpdateActorIcon()
```

<a id="sym-354163"></a>

## AWaterLandscapeBrush::ClearActors

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 322 · function

```
void AWaterLandscapeBrush::ClearActors()
```

Передаёт управление ActorsAffectingLandscape.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает ActorsAffectingLandscape.Empty()
```

<a id="sym-354164"></a>

## AWaterLandscapeBrush::BeginDestroy

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 327 · function

```
void AWaterLandscapeBrush::BeginDestroy()
```

AST · строки 327–352

```
329 Вызывает Super::BeginDestroy()
331 Если (!IsTemplate())
333   Вызывает ClearActors()
335   Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnWorldPostInitHandle)
336   Вызывает OnWorldPostInitHandle.Reset()
338   Вызывает FWorldDelegates::LevelAddedToWorld.Remove(OnLevelAddedToWorldHandle)
339   Вызывает OnLevelAddedToWorldHandle.Reset()
341   Вызывает FWorldDelegates::LevelRemovedFromWorld.Remove(OnLevelRemovedFromWorldHandle)
342   Вызывает OnLevelRemovedFromWorldHandle.Reset()
344   Вызывает GEngine->OnLevelActorAdded().Remove(OnLevelActorAddedHandle)
345   Вызывает OnLevelActorAddedHandle.Reset()
347   Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedHandle)
348   Вызывает OnLevelActorDeletedHandle.Reset()
350   Вызывает IWaterBrushActorInterface::GetOnWaterBrushActorChangedEvent().RemoveAll(this)
```

<a id="sym-354165"></a>

## AWaterLandscapeBrush::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 354 · function

```
void AWaterLandscapeBrush::PostRegisterAllComponents()
```

AST · строки 354–375

```
356 Вызывает Super::PostRegisterAllComponents()
358 Ветка препроцессора — #if WITH_EDITOR
359   Если (!IsTemplate())
361     Если (!OnLoadedActorRemovedFromLevelEventHandle.IsValid())
365       Объявляет — UWorld* World = GetWorld();
366       Вызывает checkf((World != nullptr) && (World->PersistentLevel != nullptr), TEXT("This function should only be called when the world and level are accessible"))
367       Записывает в OnLoadedActorAddedToLevelEventHandle значение World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddLambda([this](AActor& InActor) { OnLevelActorAdded(&InActor); })
368       Записывает в OnLoadedActorRemovedFromLevelEventHandle значение World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.AddLambda([this](AActor& InActor) { OnLevelActorRemoved(&InActor); })
372     Вызывает UpdateActors()
```

<a id="sym-354166"></a>

## AWaterLandscapeBrush::PostRegisterAllComponents::__anon4f2373080602

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 367 · function

```
AWaterLandscapeBrush::PostRegisterAllComponents::__anon4f2373080602(AActor& InActor)
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [this]
367 Вызывает OnLevelActorAdded(&InActor)
```

<a id="sym-354167"></a>

## AWaterLandscapeBrush::PostRegisterAllComponents::__anon4f2373080702

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 368 · function

```
AWaterLandscapeBrush::PostRegisterAllComponents::__anon4f2373080702(AActor& InActor)
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [this]
368 Вызывает OnLevelActorRemoved(&InActor)
```

<a id="sym-354168"></a>

## AWaterLandscapeBrush::UnregisterAllComponents

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 377 · function

```
void AWaterLandscapeBrush::UnregisterAllComponents(bool bForReregister)
```

AST · строки 377–401

```
379 Вызывает Super::UnregisterAllComponents(bForReregister)
381 Ветка препроцессора — #if WITH_EDITOR
382   Если (!IsTemplate())
384     Если (OnLoadedActorAddedToLevelEventHandle.IsValid())
386       Вызывает check(OnLoadedActorRemovedFromLevelEventHandle.IsValid())
389       Если (UWorld* World = GetWorld())
392         Вызывает checkf(World->PersistentLevel != nullptr, TEXT("This function should only be called when the world and level are accessible"))
393         Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.Remove(OnLoadedActorAddedToLevelEventHandle)
394         Вызывает World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.Remove(OnLoadedActorRemovedFromLevelEventHandle)
396       Вызывает OnLoadedActorAddedToLevelEventHandle.Reset()
397       Вызывает OnLoadedActorRemovedFromLevelEventHandle.Reset()
```

<a id="sym-354169"></a>

## AWaterLandscapeBrush::AddReferencedObjects

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 403 · function

```
void AWaterLandscapeBrush::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 403–413

```
405 Объявляет — AWaterLandscapeBrush* This = CastChecked<AWaterLandscapeBrush>(InThis);
406 Вызывает Super::AddReferencedObjects(This, Collector)
409 Перебор — for (TPair<TSoftObjectPtr<AActor>, TObjectPtr<UObject>>& Pair : This->Cache)
411   Вызывает Collector.AddReferencedObject(Pair.Value)
```

<a id="sym-354170"></a>

## AWaterLandscapeBrush::GetRenderItems

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 416 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> AWaterLandscapeBrush::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 416–427

```
418 Объявляет — using namespace UE::Landscape::EditLayers;
420 Объявляет — TArray<FEditLayerRenderItem> RenderItems = Super::GetRenderItems(InMergeContext);
421 Вызывает check(RenderItems.Num() == 1)
424 Вызывает RenderItems[0].SetInputWorldArea(FInputWorldArea::CreateInfinite())
426 Возвращает RenderItems
```

<a id="sym-354171"></a>

## AWaterLandscapeBrush::GetWaterBodies

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 430 · function

```
void AWaterLandscapeBrush::GetWaterBodies(TSubclassOf<AWaterBody> WaterBodyClass,TArray<AWaterBody * > & OutWaterBodies) const
```

AST · строки 430–433

```
432 Вызывает FGetActorsOfType<AWaterBody>()(this, WaterBodyClass, OutWaterBodies)
```

<a id="sym-354172"></a>

## AWaterLandscapeBrush::GetWaterBodyIslands

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 435 · function

```
void AWaterLandscapeBrush::GetWaterBodyIslands(TSubclassOf<AWaterBodyIsland> WaterBodyIslandClass,TArray<AWaterBodyIsland * > & OutWaterBodyIslands) const
```

AST · строки 435–438

```
437 Вызывает FGetActorsOfType<AWaterBodyIsland>()(this, WaterBodyIslandClass, OutWaterBodyIslands)
```

<a id="sym-354173"></a>

## AWaterLandscapeBrush::GetActorsAffectingLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 440 · function

```
void AWaterLandscapeBrush::GetActorsAffectingLandscape(TArray<TScriptInterface<IWaterBrushActorInterface>> & OutWaterBrushActors) const
```

AST · строки 440–446

```
442 Вызывает OutWaterBrushActors.Reserve(ActorsAffectingLandscape.Num())
443 Вызывает Algo::TransformIf(ActorsAffectingLandscape, OutWaterBrushActors, [](const TWeakInterfacePtr<IWaterBrushActorInterface>& WeakPtr) { return WeakPtr.IsValid(); }, [](const TWeakInterfacePtr<IWaterBrushActorInterface>& WeakPtr) { return WeakPtr.ToScriptInterface(); })
```

<a id="sym-354174"></a>

## AWaterLandscapeBrush::GetActorsAffectingLandscape::__anon4f2373080802

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 444 · function

```
AWaterLandscapeBrush::GetActorsAffectingLandscape::__anon4f2373080802(const TWeakInterfacePtr<IWaterBrushActorInterface>& WeakPtr)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — []
444 Возвращает WeakPtr.IsValid()
```

<a id="sym-354175"></a>

## AWaterLandscapeBrush::GetActorsAffectingLandscape::__anon4f2373080902

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 445 · function

```
AWaterLandscapeBrush::GetActorsAffectingLandscape::__anon4f2373080902(const TWeakInterfacePtr<IWaterBrushActorInterface>& WeakPtr)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — []
445 Возвращает WeakPtr.ToScriptInterface()
```

<a id="sym-354176"></a>

## AWaterLandscapeBrush::BlueprintWaterBodyChanged_Implementation

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 448 · function

```
void AWaterLandscapeBrush::BlueprintWaterBodyChanged_Implementation(AActor * Actor)
```

Передаёт управление BlueprintWaterBodyChanged_Native с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает BlueprintWaterBodyChanged_Native(Actor)
```

<a id="sym-354177"></a>

## AWaterLandscapeBrush::SetActorCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 453 · function

```
void AWaterLandscapeBrush::SetActorCache(AActor * InActor,UObject * InCache)
```

AST · строки 453–462

```
455 Если (!InCache)
457   Завершает вызов без значения
460 Объявляет — TObjectPtr<UObject>& Value = Cache.FindOrAdd(TSoftObjectPtr<AActor>(InActor));
461 Записывает в Value значение InCache
```

<a id="sym-354178"></a>

## AWaterLandscapeBrush::GetActorCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 465 · function

```
UObject * AWaterLandscapeBrush::GetActorCache(AActor * InActor,TSubclassOf<UObject> CacheClass) const
```

AST · строки 465–473

```
467 Объявляет — TObjectPtr<UObject> const* ValuePtr = Cache.Find(TSoftObjectPtr<AActor>(InActor));
468 Если (ValuePtr && (*ValuePtr) && (*ValuePtr)->IsA(*CacheClass))
470   Возвращает *ValuePtr
472 Возвращает nullptr
```

<a id="sym-354179"></a>

## AWaterLandscapeBrush::ClearActorCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 475 · function

```
void AWaterLandscapeBrush::ClearActorCache(AActor * InActor)
```

AST · строки 475–478

```
477 Вызывает Cache.Remove(TSoftObjectPtr<AActor>(InActor))
```

<a id="sym-354180"></a>

## AWaterLandscapeBrush::BlueprintGetRenderTargets_Implementation

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 480 · function

```
void AWaterLandscapeBrush::BlueprintGetRenderTargets_Implementation(UTextureRenderTarget2D * InHeightRenderTarget,UTextureRenderTarget2D * & OutVelocityRenderTarget)
```

AST · строки 480–483

```
481 Пустое тело функции.
```

<a id="sym-354181"></a>

## AWaterLandscapeBrush::SetTargetLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 485 · function

```
void AWaterLandscapeBrush::SetTargetLandscape(ALandscape * InTargetLandscape)
```

AST · строки 485–508

```
487 Если (OwningLandscape != InTargetLandscape)
489   Если (OwningLandscape)
491     Вызывает OwningLandscape->RemoveBrush(this)
494   Если (InTargetLandscape && !InTargetLandscape->IsTemplate())
496     Объявляет — static const FName WaterLayerName = FName("Water");
498     Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
499     Объявляет — int32 WaterLayerIndex = LandscapeModule.GetLandscapeEditorServices()->GetOrCreateEditLayer(WaterLayerName, InTargetLandscape);
501     Вызывает InTargetLandscape->AddBrushToLayer(WaterLayerIndex, this)
505 Ветка препроцессора — #if WITH_EDITOR
506   Вызывает UpdateActorIcon()
```

<a id="sym-354182"></a>

## AWaterLandscapeBrush::OnEditLayersMerged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 510 · function

```
void AWaterLandscapeBrush::OnEditLayersMerged(const FOnLandscapeEditLayersMergedParams & InParams)
```

AST · строки 510–522

```
512 Если (!InParams.bIsHeightmapMerge)
514   Завершает вызов без значения
518 Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
520   Вызывает WaterSubsystem->MarkAllWaterZonesForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* DebugRequestingObject = */ this)
```

<a id="sym-354183"></a>

## AWaterLandscapeBrush::SetOwningLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 524 · function

```
void AWaterLandscapeBrush::SetOwningLandscape(ALandscape * InOwningLandscape)
```

AST · строки 524–537

```
526 Если (OwningLandscape != nullptr)
528   Вызывает OwningLandscape->OnEditLayersMerged().RemoveAll(this)
531 Вызывает Super::SetOwningLandscape(InOwningLandscape)
533 Если (OwningLandscape != nullptr)
535   Вызывает OwningLandscape->OnEditLayersMerged().AddUObject(this, &AWaterLandscapeBrush::OnEditLayersMerged)
```

<a id="sym-354184"></a>

## AWaterLandscapeBrush::GetRenderDependencies

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 539 · function

```
void AWaterLandscapeBrush::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

AST · строки 539–550

```
541 Вызывает Super::GetRenderDependencies(OutDependencies)
543 Перебор — for (const TWeakInterfacePtr<IWaterBrushActorInterface>& WaterBrushActor : ActorsAffectingLandscape)
545   Если (WaterBrushActor.IsValid())
547     Вызывает WaterBrushActor->GetBrushRenderDependencies(OutDependencies)
```

<a id="sym-354185"></a>

## AWaterLandscapeBrush::ForceUpdate

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 552 · function

```
void AWaterLandscapeBrush::ForceUpdate()
```

Передаёт управление OnActorsAffectingLandscapeChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает OnActorsAffectingLandscapeChanged()
```

<a id="sym-354186"></a>

## AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated_Implementation

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 558 · function

```
void AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated_Implementation(UTexture2D * VelocityTexture)
```

AST · строки 558–561

```
559 Пустое тело функции.
```

<a id="sym-354187"></a>

## AWaterLandscapeBrush::CheckWaterBrushStatus

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 565 · function

```
AWaterLandscapeBrush::EWaterBrushStatus AWaterLandscapeBrush::CheckWaterBrushStatus()
```

AST · строки 565–582

```
567 Если (GetWorld() && !IsTemplate())
569   Объявляет — ALandscape* Landscape = GetOwningLandscape();
570   Если (Landscape == nullptr)
572     Возвращает EWaterBrushStatus::MissingLandscapeWithEditLayers
575   Если (Landscape->GetBrushLayer(this) == INDEX_NONE)
577     Возвращает EWaterBrushStatus::MissingFromLandscapeEditLayers
581 Возвращает EWaterBrushStatus::Valid
```

<a id="sym-354188"></a>

## AWaterLandscapeBrush::CheckForErrors

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 584 · function

```
void AWaterLandscapeBrush::CheckForErrors()
```

AST · строки 584–602

```
586 Вызывает Super::CheckForErrors()
588 Выбор ветви — switch (CheckWaterBrushStatus())
590   Ветка EWaterBrushStatus::MissingLandscapeWithEditLayers
591     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_NoLandscape", "The water brush requires an edit layer Landscape."))) ->AddToken(FMapErrorToken::Create(TEXT("WaterBrushNoLandscape")))
595   Ветка EWaterBrushStatus::MissingFromLandscapeEditLayers
596     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_MissingFromLandscapeEditLayers", "The water brush is missing from the owning landscape edit layers."))) ->AddToken(FMapErrorToken::Create(TEXT("WaterBrushMissingFromLandscapeEditLayers")))
600     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-354189"></a>

## AWaterLandscapeBrush::UpdateActorIcon

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 604 · function

```
void AWaterLandscapeBrush::UpdateActorIcon()
```

AST · строки 604–624

```
606 Если (ActorIcon && !bIsEditorPreviewActor)
608   Объявляет — UTexture2D* IconTexture = ActorIcon->Sprite;
609   Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
610   Если (const IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
612     Если (CheckWaterBrushStatus() != EWaterBrushStatus::Valid)
614       Записывает в IconTexture значение WaterEditorServices->GetErrorSprite()
616     Иначе
618       Записывает в IconTexture значение WaterEditorServices->GetWaterActorSprite(GetClass())
622   Вызывает FWaterIconHelper::UpdateSpriteComponent(this, IconTexture)
```

<a id="sym-354190"></a>

## AWaterLandscapeBrush::CanEditChange

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.cpp, строка 626 · function

```
bool AWaterLandscapeBrush::CanEditChange(const FProperty * InProperty) const
```

AST · строки 626–640

```
628 Если (!Super::CanEditChange(InProperty))
630   Возвращает false
634 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(AWaterLandscapeBrush, AffectedWeightmapLayers))
636   Возвращает false
639 Возвращает true
```

<a id="sym-354191"></a>

## AWaterLandscapeBrush::AWaterLandscapeBrush

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 24 · prototype

```
AWaterLandscapeBrush::AWaterLandscapeBrush(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0355.md#sym-354142)

<a id="sym-354192"></a>

## AWaterLandscapeBrush::OnConstruction

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 26 · prototype

```
void AWaterLandscapeBrush::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0355.md#sym-354162)

<a id="sym-354193"></a>

## AWaterLandscapeBrush::BeginDestroy

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 27 · prototype

```
void AWaterLandscapeBrush::BeginDestroy()
```

[Разбор связанной реализации](symbols-0355.md#sym-354164)

<a id="sym-354194"></a>

## AWaterLandscapeBrush::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 28 · prototype

```
void AWaterLandscapeBrush::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354165)

<a id="sym-354195"></a>

## AWaterLandscapeBrush::UnregisterAllComponents

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 29 · prototype

```
void AWaterLandscapeBrush::UnregisterAllComponents(bool bForReregister)
```

[Разбор связанной реализации](symbols-0355.md#sym-354168)

<a id="sym-354196"></a>

## AWaterLandscapeBrush::AddReferencedObjects

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 30 · prototype

```
void AWaterLandscapeBrush::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0355.md#sym-354169)

<a id="sym-354197"></a>

## AWaterLandscapeBrush::GetRenderItems

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 34 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> AWaterLandscapeBrush::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354170)

Комментарий исходника

```
~ Begin ILandscapeEditLayerRenderer implementation
```

<a id="sym-354198"></a>

## AWaterLandscapeBrush::GetWaterBodies

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 39 · prototype

```
void AWaterLandscapeBrush::GetWaterBodies(TSubclassOf<AWaterBody> WaterBodyClass,TArray<AWaterBody * > & OutWaterBodies) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354171)

<a id="sym-354199"></a>

## AWaterLandscapeBrush::GetWaterBodyIslands

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 42 · prototype

```
void AWaterLandscapeBrush::GetWaterBodyIslands(TSubclassOf<AWaterBodyIsland> WaterBodyIslandClass,TArray<AWaterBodyIsland * > & OutWaterBodyIslands) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354172)

<a id="sym-354200"></a>

## AWaterLandscapeBrush::GetActorsAffectingLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 45 · prototype

```
void AWaterLandscapeBrush::GetActorsAffectingLandscape(TArray<TScriptInterface<IWaterBrushActorInterface>> & OutWaterBrushActors) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354173)

<a id="sym-354201"></a>

## AWaterLandscapeBrush::GetActorsAffectingLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 47 · function

```
const TArray<TWeakInterfacePtr<IWaterBrushActorInterface>> & AWaterLandscapeBrush::GetActorsAffectingLandscape() const
```

Границы Ctags · строки 47–47

```
47 Возвращает ActorsAffectingLandscape
```

<a id="sym-354202"></a>

## AWaterLandscapeBrush::BlueprintWaterBodiesChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 50 · prototype

```
void AWaterLandscapeBrush::BlueprintWaterBodiesChanged()
```

Явное объявление · строки 50–50

```
50 Событие AWaterLandscapeBrush::BlueprintWaterBodiesChanged допускает переопределение в Blueprint. Нативная точка реализации — BlueprintWaterBodiesChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0355.md#sym-354145)

<a id="sym-354203"></a>

## AWaterLandscapeBrush::BlueprintWaterBodiesChanged_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 51 · function

```
void AWaterLandscapeBrush::BlueprintWaterBodiesChanged_Native()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-354204"></a>

## AWaterLandscapeBrush::BlueprintWaterBodyChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 54 · prototype

```
void AWaterLandscapeBrush::BlueprintWaterBodyChanged(AActor * Actor)
```

Явное объявление · строки 54–54

```
54 Событие AWaterLandscapeBrush::BlueprintWaterBodyChanged допускает переопределение в Blueprint. Нативная точка реализации — BlueprintWaterBodyChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0355.md#sym-354176)

<a id="sym-354205"></a>

## AWaterLandscapeBrush::BlueprintWaterBodyChanged_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 55 · function

```
void AWaterLandscapeBrush::BlueprintWaterBodyChanged_Native(AActor * Actor)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-354206"></a>

## AWaterLandscapeBrush::SetWaterBodyCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 59 · function

```
void AWaterLandscapeBrush::SetWaterBodyCache(AWaterBody * WaterBody,UObject * InCache)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-354207"></a>

## AWaterLandscapeBrush::GetWaterBodyCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 63 · function

```
UObject * AWaterLandscapeBrush::GetWaterBodyCache(AWaterBody * WaterBody,TSubclassOf<UObject> CacheClass) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-354208"></a>

## AWaterLandscapeBrush::ClearWaterBodyCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 67 · function

```
void AWaterLandscapeBrush::ClearWaterBodyCache(AWaterBody * WaterBody)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-354209"></a>

## AWaterLandscapeBrush::SetActorCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 70 · prototype

```
void AWaterLandscapeBrush::SetActorCache(AActor * InActor,UObject * InCache)
```

[Разбор связанной реализации](symbols-0355.md#sym-354177)

<a id="sym-354210"></a>

## AWaterLandscapeBrush::GetActorCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 73 · prototype

```
UObject * AWaterLandscapeBrush::GetActorCache(AActor * InActor,TSubclassOf<UObject> CacheClass) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354178)

<a id="sym-354211"></a>

## AWaterLandscapeBrush::ClearActorCache

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 76 · prototype

```
void AWaterLandscapeBrush::ClearActorCache(AActor * InActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354179)

<a id="sym-354212"></a>

## AWaterLandscapeBrush::BlueprintGetRenderTargets

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 79 · prototype

```
void AWaterLandscapeBrush::BlueprintGetRenderTargets(UTextureRenderTarget2D * InHeightRenderTarget,UTextureRenderTarget2D * & OutVelocityRenderTarget)
```

Явное объявление · строки 79–79

```
79 Событие AWaterLandscapeBrush::BlueprintGetRenderTargets допускает переопределение в Blueprint. Нативная точка реализации — BlueprintGetRenderTargets_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0355.md#sym-354180)

<a id="sym-354213"></a>

## AWaterLandscapeBrush::BlueprintGetRenderTargets_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 81 · function

```
void AWaterLandscapeBrush::BlueprintGetRenderTargets_Native(UTextureRenderTarget2D * InHeightRenderTarget,UTextureRenderTarget2D * & OutVelocityRenderTarget)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-354214"></a>

## AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 84 · prototype

```
void AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated(UTexture2D * VelocityTexture)
```

Явное объявление · строки 84–84

```
84 Событие AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated допускает переопределение в Blueprint. Нативная точка реализации — BlueprintOnRenderTargetTexturesUpdated_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0355.md#sym-354186)

<a id="sym-354215"></a>

## AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 86 · function

```
void AWaterLandscapeBrush::BlueprintOnRenderTargetTexturesUpdated_Native(UTexture2D * VelocityTexture)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-354216"></a>

## AWaterLandscapeBrush::ForceWaterTextureUpdate

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 90 · function

```
void AWaterLandscapeBrush::ForceWaterTextureUpdate()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-354217"></a>

## AWaterLandscapeBrush::SetTargetLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 92 · prototype

```
void AWaterLandscapeBrush::SetTargetLandscape(ALandscape * InTargetLandscape)
```

[Разбор связанной реализации](symbols-0355.md#sym-354181)

<a id="sym-354218"></a>

## AWaterLandscapeBrush::SetOwningLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 94 · prototype

```
void AWaterLandscapeBrush::SetOwningLandscape(ALandscape * InOwningLandscape)
```

[Разбор связанной реализации](symbols-0355.md#sym-354183)

<a id="sym-354219"></a>

## AWaterLandscapeBrush::GetRenderDependencies

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 96 · prototype

```
void AWaterLandscapeBrush::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

[Разбор связанной реализации](symbols-0355.md#sym-354184)

<a id="sym-354220"></a>

## AWaterLandscapeBrush::PostLoad

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 98 · prototype

```
void AWaterLandscapeBrush::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354159)

<a id="sym-354221"></a>

## AWaterLandscapeBrush::PostActorCreated

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 99 · prototype

```
void AWaterLandscapeBrush::PostActorCreated()
```

[Разбор связанной реализации](symbols-0355.md#sym-354158)

<a id="sym-354222"></a>

## AWaterLandscapeBrush::ForceUpdate

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 101 · prototype

```
void AWaterLandscapeBrush::ForceUpdate()
```

[Разбор связанной реализации](symbols-0355.md#sym-354185)

<a id="sym-354223"></a>

## AWaterLandscapeBrush::CheckWaterBrushStatus

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 111 · prototype

```
EWaterBrushStatus AWaterLandscapeBrush::CheckWaterBrushStatus()
```

[Разбор связанной реализации](symbols-0355.md#sym-354187)

<a id="sym-354224"></a>

## AWaterLandscapeBrush::CheckForErrors

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 113 · prototype

```
void AWaterLandscapeBrush::CheckForErrors()
```

[Разбор связанной реализации](symbols-0355.md#sym-354188)

<a id="sym-354225"></a>

## AWaterLandscapeBrush::UpdateActorIcon

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 115 · prototype

```
void AWaterLandscapeBrush::UpdateActorIcon()
```

[Разбор связанной реализации](symbols-0355.md#sym-354189)

<a id="sym-354226"></a>

## AWaterLandscapeBrush::CanEditChange

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 117 · prototype

```
bool AWaterLandscapeBrush::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354190)

<a id="sym-354227"></a>

## AWaterLandscapeBrush::AddActorInternal

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 124 · prototype

```
void AWaterLandscapeBrush::AddActorInternal(AActor * Actor,const UWorld * ThisWorld,UObject * InCache,bool bTriggerEvent,bool bModify)
```

[Разбор связанной реализации](symbols-0355.md#sym-354143)

<a id="sym-354228"></a>

## AWaterLandscapeBrush::RemoveActorInternal

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 125 · prototype

```
void AWaterLandscapeBrush::RemoveActorInternal(AActor * Actor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354144)

<a id="sym-354229"></a>

## AWaterLandscapeBrush::UpdateActors

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 126 · prototype

```
void AWaterLandscapeBrush::UpdateActors(bool bTriggerEvents=true)
```

[Разбор связанной реализации](symbols-0355.md#sym-354148)

<a id="sym-354230"></a>

## AWaterLandscapeBrush::UpdateAffectedWeightmaps

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 127 · prototype

```
void AWaterLandscapeBrush::UpdateAffectedWeightmaps()
```

[Разбор связанной реализации](symbols-0355.md#sym-354146)

<a id="sym-354231"></a>

## AWaterLandscapeBrush::ClearActors

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 128 · prototype

```
void AWaterLandscapeBrush::ClearActors()
```

[Разбор связанной реализации](symbols-0355.md#sym-354163)

<a id="sym-354232"></a>

## AWaterLandscapeBrush::IsActorAffectingLandscape

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 129 · prototype

```
bool AWaterLandscapeBrush::IsActorAffectingLandscape(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354151)

<a id="sym-354233"></a>

## AWaterLandscapeBrush::RegisterDelegates

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 130 · prototype

```
void AWaterLandscapeBrush::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0355.md#sym-354152)

<a id="sym-354234"></a>

## AWaterLandscapeBrush::OnEditLayersMerged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 131 · prototype

```
void AWaterLandscapeBrush::OnEditLayersMerged(const struct FOnLandscapeEditLayersMergedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354182)

<a id="sym-354235"></a>

## AWaterLandscapeBrush::OnWaterBrushActorChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 132 · prototype

```
void AWaterLandscapeBrush::OnWaterBrushActorChanged(const IWaterBrushActorInterface::FWaterBrushActorChangedEventParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354149)

<a id="sym-354236"></a>

## AWaterLandscapeBrush::OnActorsAffectingLandscapeChanged

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 133 · prototype

```
void AWaterLandscapeBrush::OnActorsAffectingLandscapeChanged()
```

[Разбор связанной реализации](symbols-0355.md#sym-354150)

<a id="sym-354237"></a>

## AWaterLandscapeBrush::OnLevelActorAdded

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 134 · prototype

```
void AWaterLandscapeBrush::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354160)

<a id="sym-354238"></a>

## AWaterLandscapeBrush::OnLevelActorRemoved

Plugins/Experimental/Water/Source/Editor/Private/WaterLandscapeBrush.h, строка 135 · prototype

```
void AWaterLandscapeBrush::OnLevelActorRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354161)

<a id="sym-354239"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 13 · prototype

```
IMPLEMENT_HIT_PROXY(HWaterSplineVisProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-354240"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 14 · prototype

```
IMPLEMENT_HIT_PROXY(HWaterSplineKeyProxy,HWaterSplineVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-354241"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 15 · prototype

```
IMPLEMENT_HIT_PROXY(HWaterSplineWaterVelocityProxy,HWaterSplineKeyProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-354242"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 16 · prototype

```
IMPLEMENT_HIT_PROXY(HWaterSplineRiverWidthProxy,HWaterSplineKeyProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-354243"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 17 · prototype

```
IMPLEMENT_HIT_PROXY(HWaterSplineDepthProxy,HWaterSplineKeyProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-354244"></a>

## FWaterSplineComponentVisualizerCommands::FWaterSplineComponentVisualizerCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 28 · function

```
FWaterSplineComponentVisualizerCommands::FWaterSplineComponentVisualizerCommands()
```

AST · строки 28–36

```
28 Инициализирует — : TCommands <FWaterSplineComponentVisualizerCommands> ( "WaterSplineComponentVisualizer", // Context name for fast lookup LOCTEXT("WaterSplineComponentVisualizer", "WaterSpline Component Visualizer"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() )
35 Пустое тело функции.
```

<a id="sym-354245"></a>

## FWaterSplineComponentVisualizerCommands::RegisterCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 38 · function

```
void FWaterSplineComponentVisualizerCommands::RegisterCommands()
```

AST · строки 38–43

```
40 Вызывает UI_COMMAND(VisualizeWaterVelocity, "Visualize Water Velocity", "Whether the visualization should show water velocity on this spline.", EUserInterfaceActionType::ToggleButton, FInputChord())
41 Вызывает UI_COMMAND(VisualizeRiverWidth, "Visualize River Width", "Whether the visualization should show river width on this spline.", EUserInterfaceActionType::ToggleButton, FInputChord())
42 Вызывает UI_COMMAND(VisualizeDepth, "Visualize Depth", "Whether the visualization should show water depth on this spline.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-354246"></a>

## FWaterSplineComponentVisualizer::FWaterSplineComponentVisualizer

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 57 · function

```
FWaterSplineComponentVisualizer::FWaterSplineComponentVisualizer()
```

AST · строки 57–65

```
58 Инициализирует — : FSplineComponentVisualizer()
60 Вызывает FWaterSplineComponentVisualizerCommands::Register()
62 Записывает в WaterSplineComponentVisualizerActions значение MakeShareable(new FUICommandList)
64 Записывает в SelectionState значение NewObject<UWaterSplineComponentVisualizerSelectionState>(GetTransientPackage(), TEXT("WaterSelectionState"), RF_Transactional)
```

<a id="sym-354247"></a>

## FWaterSplineComponentVisualizer::OnRegister

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 67 · function

```
void FWaterSplineComponentVisualizer::OnRegister()
```

AST · строки 67–90

```
69 Вызывает FSplineComponentVisualizer::OnRegister()
71 Объявляет — const auto& Commands = FWaterSplineComponentVisualizerCommands::Get();
73 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizeWaterVelocity, FExecuteAction::CreateSP(this, &FWaterSplineComponentVisualizer::OnSetVisualizeWaterVelocity), FCanExecuteAction::CreateSP(this, &FWaterSplineComponentVisualizer::CanSetVisualizeWaterVelocity), FIsActionChecked::CreateSP(this, &FWaterSplineComponentVisualizer::IsVisualizingWaterVelocity))
79 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizeRiverWidth, FExecuteAction::CreateSP(this, &FWaterSplineComponentVisualizer::OnSetVisualizeRiverWidth), FCanExecuteAction::CreateSP(this, &FWaterSplineComponentVisualizer::CanSetVisualizeRiverWidth), FIsActionChecked::CreateSP(this, &FWaterSplineComponentVisualizer::IsVisualizingRiverWidth))
85 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizeDepth, FExecuteAction::CreateSP(this, &FWaterSplineComponentVisualizer::OnSetVisualizeDepth), FCanExecuteAction::CreateSP(this, &FWaterSplineComponentVisualizer::CanSetVisualizeDepth), FIsActionChecked::CreateSP(this, &FWaterSplineComponentVisualizer::IsVisualizingDepth))
```

<a id="sym-354248"></a>

## FWaterSplineComponentVisualizer::~FWaterSplineComponentVisualizer

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 92 · function

```
FWaterSplineComponentVisualizer::~FWaterSplineComponentVisualizer()
```

Передаёт управление FWaterSplineComponentVisualizerCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает FWaterSplineComponentVisualizerCommands::Unregister()
```

<a id="sym-354249"></a>

## FWaterSplineComponentVisualizer::DrawVisualization

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 97 · function

```
void FWaterSplineComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 97–225

```
99 Вызывает FSplineComponentVisualizer::DrawVisualization(Component, View, PDI)
101 Объявляет — const UWaterSplineComponentVisualizerSelectionState* WaterSelectionState = CastChecked<const UWaterSplineComponentVisualizerSelectionState>(SelectionState);
102 Вызывает check(WaterSelectionState)
104 Если (const UWaterSplineComponent* WaterSplineComp = Cast<const UWaterSplineComponent>(Component))
106   Если (WaterSplineComp == GetEditedWaterSplineComponent())
108     Если (const UWaterSplineMetadata* Metadata = Cast<const UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()))
110       Если (Metadata->bShouldVisualizeWaterVelocity || Metadata->bShouldVisualizeRiverWidth || Metadata->bShouldVisualizeDepth)
112         Объявляет — static const float GrabHandleSize = 10.0f;
113         Объявляет — static const float ArrowOffset = 300.0f;
114         Объявляет — static const float ArrowHeadForward = -100.0f;
115         Объявляет — static const float ArrowHeadSide = 50.0f;
117         Объявляет — const bool bIsSplineEditable = !WaterSplineComp->bModifiedByConstructionScript;
119         Объявляет — const FColor ReadOnlyColor = FColor(255, 0, 255, 255);
120         Объявляет — const FColor NormalColor = bIsSplineEditable ? FColor(WaterSplineComp->EditorUnselectedSplineSegmentColor.ToFColor(true)) : ReadOnlyColor;
121         Объявляет — const FColor SelectedColor = bIsSplineEditable ? FColor(WaterSplineComp->EditorSelectedSplineSegmentColor.ToFColor(true)) : ReadOnlyColor;
123         Объявляет — const FInterpCurveVector& SplinePosition = WaterSplineComp->GetSplinePointsPosition();
125         Цикл — for (int32 KeyIdx = 0; KeyIdx < SplinePosition.Points.Num(); KeyIdx++)
127           Объявляет — const FTransform SplineLocalToWorld = WaterSplineComp->GetComponentTransform();
128           Объявляет — const FVector KeyPos = SplinePosition.Points[KeyIdx].OutVal;
129           Объявляет — const FVector RightVector = WaterSplineComp->GetRightVectorAtSplinePoint(KeyIdx, ESplineCoordinateSpace::Local);
130           Объявляет — const FVector ForwardVector = SplinePosition.Points[KeyIdx].LeaveTangent.GetSafeNormal();
131           Объявляет — const FVector WorldKeyPos = SplineLocalToWorld.TransformPosition(KeyPos);
133           Объявляет — bool bKeyIsSelected = WaterSelectionState->GetSelectedKeys().Contains(KeyIdx);
135           Если (Metadata->bShouldVisualizeWaterVelocity)
137             Объявляет — const FColor WaterVelocityColor = bKeyIsSelected && WaterSelectionState->GetWaterVelocityIsSelected() ? SelectedColor : NormalColor;
139             Объявляет — const float HandleLength = Metadata->WaterVelocityScalar.Points[KeyIdx].OutVal * GetDefault<UWaterEditorSettings>()->VisualizeWaterVelocityScale;
140             Объявляет — const float Dir = HandleLength < 0.0f ? -1.0f : 1.0f;
142             Объявляет — const float HalfRiverWidth = Metadata->RiverWidth.Points[KeyIdx].OutVal * 0.5f;
143             Объявляет — int NumArrowsPerSide = HalfRiverWidth < ArrowOffset ? 0 : 1;
145             Объявляет — FVector EndPos = KeyPos + ForwardVector * HandleLength;
146             Объявляет — FVector WorldMidPos = SplineLocalToWorld.TransformPosition(KeyPos + ForwardVector * HandleLength * 0.5f);
147             Объявляет — FVector WorldEndPos = SplineLocalToWorld.TransformPosition(EndPos);
148             Объявляет — FVector WorldArrowLeftPos = SplineLocalToWorld.TransformPosition(EndPos + ForwardVector * ArrowHeadForward * Dir + RightVector * ArrowHeadSide);
149             Объявляет — FVector WorldArrowRightPos = SplineLocalToWorld.TransformPosition(EndPos + ForwardVector * ArrowHeadForward * Dir - RightVector * ArrowHeadSide);
151             Объявляет — auto DrawArrowFunc = [&](const FVector& WorldOffset) { // Draw arrow base closest to key pos but don't include in the hit proxy PDI->SetHitProxy(new HWaterSplineWaterVelocityProxy(WaterSplineComp, KeyIdx)); PDI->DrawLine(WorldMidPos + WorldOffset, WorldEndPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f); PDI->DrawLine(WorldEndPos + WorldOffset, WorldArrowLeftPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f); PDI->DrawLine(WorldEndPos + WorldOffset, WorldArrowRightPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f); PDI->SetHitProxy(NULL); PDI->DrawLine(WorldMidPos + WorldOffset, WorldKeyPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f); };
164             Цикл — for (int i = 0; i <= NumArrowsPerSide; i++)
166               Объявляет — FVector ShiftArrow = SplineLocalToWorld.TransformVector(RightVector * (i * ArrowOffset));
167               Вызывает DrawArrowFunc(ShiftArrow)
169               Если (i > 0)
171                 Вызывает DrawArrowFunc(ShiftArrow * -1.0f)
176           Объявляет — auto DrawHandleFunc = [&](HWaterSplineVisProxy* VisProxy, const FVector& LocalAxis, float HandleLength, float OffsetLength, EHandleType HandleType, bool bHandleIsSelected, bool bPositiveHandleIsSelected) { FColor HandleColorPos = bKeyIsSelected && bHandleIsSelected && bPositiveHandleIsSelected ? SelectedColor : NormalColor; FColor HandleColorNeg = bKeyIsSelected && bHandleIsSelected && !bPositiveHandleIsSelected ? SelectedColor : NormalColor; FVector WorldHandleVector = SplineLocalToWorld.TransformVector(LocalAxis * HandleLength); FVector WorldOffsetVector = OffsetLength > 0.0f ? SplineLocalToWorld.TransformVector(LocalAxis * OffsetLength) : FVector::ZeroVector; PDI->SetHitProxy(VisProxy); if (HandleType == EHandleType::Both || HandleType == EHandleType::PositiveAxis) { PDI->DrawPoint(WorldKeyPos + WorldOffsetVector + WorldHandleVector, HandleColorPos, GrabHandleSize, SDPG_Foreground); } if (HandleType == EHandleType::Both || HandleType == EHandleType::NegativeAxis) { PDI->DrawPoint(WorldKeyPos - WorldOffsetVector - WorldHandleVector, HandleColorNeg, GrabHandleSize, SDPG_Foreground); } PDI->SetHitProxy(NULL); if (HandleType == EHandleType::Both || HandleType == EHandleType::PositiveAxis) { PDI->DrawLine(WorldKeyPos + WorldOffsetVector, WorldKeyPos + WorldOffsetVector + WorldHandleVector, HandleColorPos, SDPG_Foreground, 0.0f); } if (HandleType == EHandleType::Both || HandleType == EHandleType::NegativeAxis) { PDI->DrawLine(WorldKeyPos - WorldOffsetVector, WorldKeyPos - WorldOffsetVector - WorldHandleVector, HandleColorNeg, SDPG_Foreground, 0.0f); } };
204           Если (Metadata->bShouldVisualizeRiverWidth)
206             Объявляет — HWaterSplineRiverWidthProxy* RiverWidthProxy = new HWaterSplineRiverWidthProxy(WaterSplineComp, KeyIdx);
207             Вызывает DrawHandleFunc(RiverWidthProxy, RightVector, Metadata->RiverWidth.Points[KeyIdx].OutVal * 0.5f, 0.0f, EHandleType::Both, WaterSelectionState->GetRiverWidthIsSelected(), WaterSelectionState->GetRiverWidthSelectedPosHandle())
211           Если (Metadata->bShouldVisualizeDepth)
213             Объявляет — const FVector UpVector = WaterSplineComp->GetUpVectorAtSplinePoint(KeyIdx, ESplineCoordinateSpace::Local);
214             Объявляет — const bool bDepthIsSelected = WaterSelectionState->GetDepthIsSelected();
215             Объявляет — HWaterSplineDepthProxy* DepthProxy = new HWaterSplineDepthProxy(WaterSplineComp, KeyIdx);
216             Вызывает DrawHandleFunc(DepthProxy, UpVector, Metadata->Depth.Points[KeyIdx].OutVal, 0.0f, EHandleType::NegativeAxis, bDepthIsSelected, false)
220         Вызывает PDI->SetHitProxy(NULL)
```

<a id="sym-354250"></a>

## FWaterSplineComponentVisualizer::DrawVisualization::__anon44ddbd650102

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 152 · function

```
FWaterSplineComponentVisualizer::DrawVisualization::__anon44ddbd650102(const FVector& WorldOffset)
```

Лямбда AST · строки 152–161

```
151 Захват лямбды — [&]
154 Вызывает PDI->SetHitProxy(new HWaterSplineWaterVelocityProxy(WaterSplineComp, KeyIdx))
155 Вызывает PDI->DrawLine(WorldMidPos + WorldOffset, WorldEndPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f)
156 Вызывает PDI->DrawLine(WorldEndPos + WorldOffset, WorldArrowLeftPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f)
157 Вызывает PDI->DrawLine(WorldEndPos + WorldOffset, WorldArrowRightPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f)
159 Вызывает PDI->SetHitProxy(NULL)
160 Вызывает PDI->DrawLine(WorldMidPos + WorldOffset, WorldKeyPos + WorldOffset, WaterVelocityColor, SDPG_Foreground, 0.0f)
```

<a id="sym-354251"></a>

## FWaterSplineComponentVisualizer::DrawVisualization::__anon44ddbd650202

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 177 · function

```
FWaterSplineComponentVisualizer::DrawVisualization::__anon44ddbd650202(HWaterSplineVisProxy* VisProxy, const FVector& LocalAxis, float HandleLength, float OffsetLength, EHandleType HandleType, bool bHandleIsSelected, bool bPositiveHandleIsSelected)
```

Лямбда AST · строки 177–202

```
176 Захват лямбды — [&]
178 Объявляет — FColor HandleColorPos = bKeyIsSelected && bHandleIsSelected && bPositiveHandleIsSelected ? SelectedColor : NormalColor;
179 Объявляет — FColor HandleColorNeg = bKeyIsSelected && bHandleIsSelected && !bPositiveHandleIsSelected ? SelectedColor : NormalColor;
180 Объявляет — FVector WorldHandleVector = SplineLocalToWorld.TransformVector(LocalAxis * HandleLength);
181 Объявляет — FVector WorldOffsetVector = OffsetLength > 0.0f ? SplineLocalToWorld.TransformVector(LocalAxis * OffsetLength) : FVector::ZeroVector;
183 Вызывает PDI->SetHitProxy(VisProxy)
184 Если (HandleType == EHandleType::Both || HandleType == EHandleType::PositiveAxis)
186   Вызывает PDI->DrawPoint(WorldKeyPos + WorldOffsetVector + WorldHandleVector, HandleColorPos, GrabHandleSize, SDPG_Foreground)
188 Если (HandleType == EHandleType::Both || HandleType == EHandleType::NegativeAxis)
190   Вызывает PDI->DrawPoint(WorldKeyPos - WorldOffsetVector - WorldHandleVector, HandleColorNeg, GrabHandleSize, SDPG_Foreground)
193 Вызывает PDI->SetHitProxy(NULL)
194 Если (HandleType == EHandleType::Both || HandleType == EHandleType::PositiveAxis)
196   Вызывает PDI->DrawLine(WorldKeyPos + WorldOffsetVector, WorldKeyPos + WorldOffsetVector + WorldHandleVector, HandleColorPos, SDPG_Foreground, 0.0f)
198 Если (HandleType == EHandleType::Both || HandleType == EHandleType::NegativeAxis)
200   Вызывает PDI->DrawLine(WorldKeyPos - WorldOffsetVector, WorldKeyPos - WorldOffsetVector - WorldHandleVector, HandleColorNeg, SDPG_Foreground, 0.0f)
```

<a id="sym-354252"></a>

## FWaterSplineComponentVisualizer::ClearSelectionState

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 227 · function

```
void FWaterSplineComponentVisualizer::ClearSelectionState()
```

AST · строки 227–235

```
229 Если (UWaterSplineComponentVisualizerSelectionState* WaterSelectionState = CastChecked<UWaterSplineComponentVisualizerSelectionState>(SelectionState))
231   Вызывает WaterSelectionState->SetWaterVelocityIsSelected(false)
232   Вызывает WaterSelectionState->SetDepthIsSelected(false)
233   Вызывает WaterSelectionState->SetRiverWidthIsSelected(false)
```

<a id="sym-354253"></a>

## FWaterSplineComponentVisualizer::ChangeSelectionState

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 237 · function

```
void FWaterSplineComponentVisualizer::ChangeSelectionState(int32 Index,bool bIsCtrlHeld)
```

AST · строки 237–241

```
239 Вызывает ClearSelectionState()
240 Вызывает FSplineComponentVisualizer::ChangeSelectionState(Index, bIsCtrlHeld)
```

<a id="sym-354254"></a>

## FWaterSplineComponentVisualizer::UpdateSelectedWaterSplineComponent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 243 · function

```
const UWaterSplineComponent * FWaterSplineComponentVisualizer::UpdateSelectedWaterSplineComponent(HComponentVisProxy * VisProxy)
```

AST · строки 243–250

```
245 Если (const USplineComponent* SplineComp = FSplineComponentVisualizer::UpdateSelectedSplineComponent(VisProxy))
247   Возвращает CastChecked<UWaterSplineComponent>(SplineComp)
249 Возвращает nullptr
```

<a id="sym-354255"></a>

## FWaterSplineComponentVisualizer::UpdateSelectionState

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 252 · function

```
void FWaterSplineComponentVisualizer::UpdateSelectionState(const int32 InKeyIndex)
```

AST · строки 252–262

```
254 Вызывает ClearSelectionState()
257 Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
258 Если (SelectedKeys.Num() > 1 || !SelectedKeys.Contains(InKeyIndex))
260   Вызывает ChangeSelectionState(InKeyIndex, false)
```

<a id="sym-354256"></a>

## FWaterSplineComponentVisualizer::VisProxyHandleClick

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 264 · function

```
bool FWaterSplineComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

AST · строки 264–368

```
266 Вызывает ResetTempModes()
268 Объявляет — UWaterSplineComponentVisualizerSelectionState* WaterSelectionState = CastChecked<UWaterSplineComponentVisualizerSelectionState>(SelectionState);
269 Вызывает check(WaterSelectionState)
271 Если (VisProxy && VisProxy->Component.IsValid())
273   Если (VisProxy->IsA(HWaterSplineKeyProxy::StaticGetType()))
275     Объявляет — HWaterSplineKeyProxy* KeyProxy = (HWaterSplineKeyProxy*)VisProxy;
277     Если (VisProxy->IsA(HWaterSplineWaterVelocityProxy::StaticGetType()))
279       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectWaterSplineVelocity", "Select Water Spline Velocity"));
281       Вызывает WaterSelectionState->Modify()
282       Вызывает UpdateSelectionState(KeyProxy->KeyIndex)
284       Объявляет — int32 LastKeyIndexSelected = WaterSelectionState->GetLastKeyIndexSelected();
285       Если (LastKeyIndexSelected == INDEX_NONE)
287         Вызывает WaterSelectionState->SetSplinePropertyPath(FComponentPropertyPath())
288         Возвращает false
291       Если (const UWaterSplineComponent* WaterSplineComp = UpdateSelectedWaterSplineComponent(VisProxy))
293         Если (const UWaterSplineMetadata* Metadata = Cast<const UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()))
295           Вызывает check(LastKeyIndexSelected < Metadata->WaterVelocityScalar.Points.Num())
296           Объявляет — const float HandleLength = Metadata->WaterVelocityScalar.Points[LastKeyIndexSelected].OutVal * GetDefault<UWaterEditorSettings>()->VisualizeWaterVelocityScale;
297           Объявляет — const FVector ForwardVector = WaterSplineComp->GetSplinePointsPosition().Points[LastKeyIndexSelected].LeaveTangent.GetSafeNormal();
298           Вызывает VisProxyHandleWaterClick(WaterSplineComp, Click, HandleLength, EHandleType::PositiveAxis, ForwardVector, FVector::UpVector)
299           Вызывает WaterSelectionState->SetWaterVelocityIsSelected(true)
300           Возвращает true
302         Возвращает false
305     Иначе
305       Если (VisProxy->IsA(HWaterSplineRiverWidthProxy::StaticGetType()))
307         Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectWaterSplineRiverWidth", "Select Water Spline River Width"));
309         Вызывает WaterSelectionState->Modify()
310         Вызывает UpdateSelectionState(KeyProxy->KeyIndex)
312         Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
313         Если (LastKeyIndexSelected == INDEX_NONE)
315           Вызывает WaterSelectionState->SetSplinePropertyPath(FComponentPropertyPath())
316           Возвращает false
319         Если (const UWaterSplineComponent* WaterSplineComp = UpdateSelectedWaterSplineComponent(VisProxy))
321           Если (const UWaterSplineMetadata* Metadata = Cast<const UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()))
323             Вызывает check(LastKeyIndexSelected < Metadata->RiverWidth.Points.Num())
324             Объявляет — const float HandleLength = Metadata->RiverWidth.Points[LastKeyIndexSelected].OutVal * 0.5f;
325             Объявляет — const FVector RightVector = WaterSplineComp->GetRightVectorAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::Local);
326             Объявляет — bool bRiverWidthSelectedPosHandle = VisProxyHandleWaterClick(WaterSplineComp, Click, HandleLength, EHandleType::Both, RightVector, FVector::UpVector);
327             Вызывает WaterSelectionState->SetRiverWidthSelectedPosHandle(bRiverWidthSelectedPosHandle)
328             Вызывает WaterSelectionState->SetRiverWidthIsSelected(true)
329             Возвращает true
332           Возвращает false
335       Иначе
335         Если (VisProxy->IsA(HWaterSplineDepthProxy::StaticGetType()))
337           Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectWaterSplineDepth", "Select Water Spline Depth"));
339           Вызывает WaterSelectionState->Modify()
340           Вызывает UpdateSelectionState(KeyProxy->KeyIndex)
342           Объявляет — int32 LastKeyIndexSelected = SelectionState->GetLastKeyIndexSelected();
343           Если (LastKeyIndexSelected == INDEX_NONE)
345             Вызывает WaterSelectionState->SetSplinePropertyPath(FComponentPropertyPath())
346             Возвращает false
349           Если (const UWaterSplineComponent* WaterSplineComp = UpdateSelectedWaterSplineComponent(VisProxy))
351             Если (const UWaterSplineMetadata* Metadata = Cast<const UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()))
353               Вызывает check(LastKeyIndexSelected < Metadata->Depth.Points.Num())
354               Объявляет — const float HandleLength = Metadata->Depth.Points[LastKeyIndexSelected].OutVal;
355               Объявляет — const FVector LocalAxis = WaterSplineComp->GetUpVectorAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::Local);
356               Вызывает VisProxyHandleWaterClick(WaterSplineComp, Click, HandleLength, EHandleType::NegativeAxis, LocalAxis, FVector::RightVector)
357               Вызывает WaterSelectionState->SetDepthIsSelected(true)
358               Возвращает true
361             Возвращает false
367 Возвращает (FSplineComponentVisualizer::VisProxyHandleClick(InViewportClient, VisProxy, Click))
```

<a id="sym-354257"></a>

## FWaterSplineComponentVisualizer::VisProxyHandleWaterClick

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 370 · function

```
bool FWaterSplineComponentVisualizer::VisProxyHandleWaterClick(const UWaterSplineComponent * WaterSplineComp,const FViewportClick & Click,float HandleLength,EHandleType HandleType,const FVector & LocalAxis,const FVector & LocalRotAxis)
```

AST · строки 370–416

```
373 Вызывает check(WaterSplineComp)
374 Вызывает check(SelectionState)
376 Объявляет — const FInterpCurveVector& SplinePosition = WaterSplineComp->GetSplinePointsPosition();
377 Объявляет — const int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(WaterSplineComp->GetNumberOfSplinePoints());
379 Объявляет — const FTransform SplineLocalToWorld = WaterSplineComp->GetComponentTransform();
380 Объявляет — const FVector LocalHandleVector = LocalAxis * HandleLength;
381 Объявляет — const FVector WorldHandleVector = SplineLocalToWorld.TransformVector(LocalHandleVector);
382 Объявляет — const FVector WorldKeyPos = SplineLocalToWorld.TransformPosition(SplinePosition.Points[LastKeyIndexSelected].OutVal);
383 Объявляет — const FVector WorldHandlePos1 = WorldKeyPos + WorldHandleVector;
384 Объявляет — const FVector WorldHandlePos2 = WorldKeyPos - WorldHandleVector;
386 Если (HandleType == EHandleType::Both)
388   Объявляет — FVector HandleClosest;
389   Объявляет — FVector RayClosest;
390   Вызывает FMath::SegmentDistToSegmentSafe(WorldHandlePos1, WorldHandlePos2, Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection() * 50000.0f, HandleClosest, RayClosest)
392   Если (FVector::Distance(WorldHandlePos1, HandleClosest) < FVector::Distance(WorldHandlePos2, HandleClosest))
394     Записывает в HandleType значение EHandleType::PositiveAxis
396   Иначе
398     Записывает в HandleType значение EHandleType::NegativeAxis
402 Объявляет — FQuat CachedRotation;
403 Если (HandleType == EHandleType::PositiveAxis)
405   Записывает в CachedRotation значение WaterSplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World)
407 Иначе
409   Объявляет — const FVector WorldRotAxis = WaterSplineComp->GetTransformAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World, false).TransformVector(LocalRotAxis);
410   Записывает в CachedRotation значение FQuat(WorldRotAxis, PI) * WaterSplineComp->GetQuaternionAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::World)
412 Вызывает SelectionState->Modify()
413 Вызывает SelectionState->SetCachedRotation(CachedRotation)
415 Возвращает (HandleType == EHandleType::PositiveAxis)
```

<a id="sym-354258"></a>

## FWaterSplineComponentVisualizer::GetEditedWaterSplineComponent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 418 · function

```
UWaterSplineComponent * FWaterSplineComponentVisualizer::GetEditedWaterSplineComponent() const
```

AST · строки 418–422

```
420 Вызывает check(SelectionState != nullptr)
421 Возвращает Cast<UWaterSplineComponent>(SelectionState->GetSplinePropertyPath().GetComponent())
```

<a id="sym-354259"></a>

## FWaterSplineComponentVisualizer::GetWidgetLocation

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 424 · function

```
bool FWaterSplineComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

AST · строки 424–468

```
426 Объявляет — UWaterSplineComponentVisualizerSelectionState* WaterSelectionState = CastChecked<UWaterSplineComponentVisualizerSelectionState>(SelectionState);
427 Вызывает check(WaterSelectionState)
429 Если (const UWaterSplineComponent* WaterSplineComp = GetEditedWaterSplineComponent())
431   Если (const UWaterSplineMetadata* Metadata = Cast<UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()))
433     Объявляет — bool bWaterVelocityIsSelected = WaterSelectionState->GetWaterVelocityIsSelected();
434     Объявляет — bool bDepthIsSelected = WaterSelectionState->GetDepthIsSelected();
435     Объявляет — bool bRiverWidthIsSelected = WaterSelectionState->GetRiverWidthIsSelected();
437     Если (bWaterVelocityIsSelected || bDepthIsSelected || bRiverWidthIsSelected)
439       Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(WaterSplineComp->GetNumberOfSplinePoints());
441       Объявляет — const FInterpCurveVector& SplinePosition = WaterSplineComp->GetSplinePointsPosition();
442       Объявляет — FVector KeyPos = SplinePosition.Points[LastKeyIndexSelected].OutVal;
444       Если (bWaterVelocityIsSelected)
446         Объявляет — const FVector ForwardVector = SplinePosition.Points[LastKeyIndexSelected].LeaveTangent.GetSafeNormal();
447         Объявляет — float Length = Metadata->WaterVelocityScalar.Points[LastKeyIndexSelected].OutVal * GetDefault<UWaterEditorSettings>()->VisualizeWaterVelocityScale;
448         Записывает в OutLocation значение WaterSplineComp->GetComponentTransform().TransformPosition(KeyPos + ForwardVector * Length)
450       Иначе
450         Если (bRiverWidthIsSelected)
452           Объявляет — const FVector RightVector = WaterSplineComp->GetRightVectorAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::Local);
453           Объявляет — float Length = Metadata->RiverWidth.Points[LastKeyIndexSelected].OutVal * (WaterSelectionState->GetRiverWidthSelectedPosHandle() ? 0.5f : -0.5f);
454           Записывает в OutLocation значение WaterSplineComp->GetComponentTransform().TransformPosition(KeyPos + RightVector * Length)
456         Иначе
456           Если (bDepthIsSelected)
458             Объявляет — const FVector UpVector = WaterSplineComp->GetUpVectorAtSplinePoint(LastKeyIndexSelected, ESplineCoordinateSpace::Local);
459             Объявляет — float Length = Metadata->Depth.Points[LastKeyIndexSelected].OutVal;
460             Записывает в OutLocation значение WaterSplineComp->GetComponentTransform().TransformPosition(KeyPos - UpVector * Length)
462       Возвращает true
467 Возвращает FSplineComponentVisualizer::GetWidgetLocation(ViewportClient, OutLocation)
```

<a id="sym-354260"></a>

## FWaterSplineComponentVisualizer::ComputeDelta

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 470 · function

```
float FWaterSplineComponentVisualizer::ComputeDelta(UWaterSplineComponent * WaterSplineComp,const FVector & InDeltaTranslate,float InCurrentHandleLength,const FVector & InAxis,float InScale,bool bClampToZero)
```

AST · строки 470–496

```
473 Вызывает check(WaterSplineComp)
474 Вызывает check(SelectionState != nullptr)
476 Объявляет — const int32 NumPoints = WaterSplineComp->GetNumberOfSplinePoints();
477 Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(NumPoints);
479 Объявляет — const FTransform SplinePointToComponent = WaterSplineComp->GetTransformAtSplineInputKey(LastKeyIndexSelected, ESplineCoordinateSpace::Local, true);
480 Объявляет — const FTransform SplinePointToWorld = WaterSplineComp->GetTransformAtSplineInputKey(LastKeyIndexSelected, ESplineCoordinateSpace::World, true);
483 Объявляет — FVector DeltaTranslateSP = SplinePointToWorld.InverseTransformVector(InDeltaTranslate);
484 Записывает в DeltaTranslateSP значение DeltaTranslateSP * InAxis
485 Объявляет — FVector DeltaTranslateLocal = SplinePointToComponent.TransformVector(DeltaTranslateSP);
487 Объявляет — float DeltaSizeSP = DeltaTranslateSP.Size();
488 Объявляет — float DeltaDir = (FVector::DotProduct(DeltaTranslateSP, InAxis) / DeltaSizeSP < 0.0f) ? -1.0f : 1.0f;
489 Объявляет — float DeltaResult = DeltaTranslateLocal.Size() * DeltaDir / InScale;
490 Если (bClampToZero && InCurrentHandleLength + DeltaResult < 0)
492   Записывает в DeltaResult значение -1.0f * InCurrentHandleLength
495 Возвращает DeltaResult
```

<a id="sym-354261"></a>

## FWaterSplineComponentVisualizer::HandleInputDelta

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 498 · function

```
bool FWaterSplineComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

AST · строки 498–586

```
500 Объявляет — UWaterSplineComponentVisualizerSelectionState* WaterSelectionState = CastChecked<UWaterSplineComponentVisualizerSelectionState>(SelectionState);
501 Вызывает check(WaterSelectionState)
503 Объявляет — const bool bWaterVelocityIsSelected = WaterSelectionState->GetWaterVelocityIsSelected();
504 Объявляет — const bool bDepthIsSelected = WaterSelectionState->GetDepthIsSelected();
505 Объявляет — const bool bRiverWidthIsSelected = WaterSelectionState->GetRiverWidthIsSelected();
507 Если (bWaterVelocityIsSelected || bDepthIsSelected || bRiverWidthIsSelected)
509   Если (UWaterSplineComponent* WaterSplineComp = GetEditedWaterSplineComponent())
511     Если (UWaterSplineMetadata* Metadata = Cast<UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()))
513       Если (!DeltaTranslate.IsZero())
515         Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(WaterSplineComp->GetNumberOfSplinePoints());
516         Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
518         Объявляет — float DeltaOffset = 0.0f;
520         Если (bWaterVelocityIsSelected)
522           Записывает в DeltaOffset значение ComputeDelta(WaterSplineComp, DeltaTranslate, Metadata->WaterVelocityScalar.Points[LastKeyIndexSelected].OutVal, FVector::ForwardVector, GetDefault<UWaterEditorSettings>()->VisualizeWaterVelocityScale, false)
523           Если (FMath::Abs(DeltaOffset) > SMALL_NUMBER)
525             Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointWaterVelocity", "Set spline point water velocity"));
526             Вызывает Metadata->Modify()
527             Перебор — for (int32 KeyIndex : SelectedKeys)
529               Вызывает check(KeyIndex != INDEX_NONE)
530               Вызывает check(KeyIndex >= 0)
531               Вызывает check(KeyIndex < WaterSplineComp->GetNumberOfSplinePoints())
532               Обновляет Metadata->WaterVelocityScalar.Points[KeyIndex].OutVal операцией += с DeltaOffset
536         Иначе
536           Если (bRiverWidthIsSelected)
538             Объявляет — float ScaleValue = (WaterSelectionState->GetRiverWidthSelectedPosHandle() ? 0.5f : -0.5f);
539             Записывает в DeltaOffset значение ComputeDelta(WaterSplineComp, DeltaTranslate, Metadata->RiverWidth.Points[LastKeyIndexSelected].OutVal, FVector::RightVector, ScaleValue, true)
540             Если (FMath::Abs(DeltaOffset) > SMALL_NUMBER)
542               Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointRiverWidth", "Set spline point river width"));
543               Вызывает Metadata->Modify()
544               Перебор — for (int32 KeyIndex : SelectedKeys)
546                 Вызывает check(KeyIndex != INDEX_NONE)
547                 Вызывает check(KeyIndex >= 0)
548                 Вызывает check(KeyIndex < WaterSplineComp->GetNumberOfSplinePoints())
549                 Обновляет Metadata->RiverWidth.Points[KeyIndex].OutVal операцией += с DeltaOffset
553           Иначе
553             Если (bDepthIsSelected)
555               Записывает в DeltaOffset значение ComputeDelta(WaterSplineComp, DeltaTranslate, Metadata->Depth.Points[LastKeyIndexSelected].OutVal, FVector::UpVector, -1.0f, true)
556               Если (FMath::Abs(DeltaOffset) > SMALL_NUMBER)
558                 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplinePointWaterDepth", "Set spline point water depth"));
559                 Вызывает Metadata->Modify()
560                 Перебор — for (int32 KeyIndex : SelectedKeys)
562                   Вызывает check(KeyIndex != INDEX_NONE)
563                   Вызывает check(KeyIndex >= 0)
564                   Вызывает check(KeyIndex < WaterSplineComp->GetNumberOfSplinePoints())
565                   Обновляет Metadata->Depth.Points[KeyIndex].OutVal операцией += с DeltaOffset
570         Вызывает WaterSplineComp->UpdateSpline()
571         Записывает в WaterSplineComp->bSplineHasBeenEdited значение true
574         Вызывает NotifyPropertiesModified(WaterSplineComp, SplineProperties, EPropertyChangeType::Interactive)
576         Вызывает GEditor->RedrawLevelEditingViewports(true)
578         Возвращает true
582   Возвращает false
585 Возвращает FSplineComponentVisualizer::HandleInputDelta(ViewportClient, Viewport, DeltaTranslate, DeltaRotate, DeltaScale)
```

<a id="sym-354262"></a>

## FWaterSplineComponentVisualizer::OnSetVisualizeWaterVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 588 · function

```
void FWaterSplineComponentVisualizer::OnSetVisualizeWaterVelocity()
```

AST · строки 588–596

```
590 Вызывает check(GetEditedWaterSplineComponent())
591 Если (UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData())
593   Записывает в Metadata->bShouldVisualizeWaterVelocity значение !Metadata->bShouldVisualizeWaterVelocity
594   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-354263"></a>

## FWaterSplineComponentVisualizer::GetEditedWaterSplineMetaData

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 598 · function

```
UWaterSplineMetadata * FWaterSplineComponentVisualizer::GetEditedWaterSplineMetaData() const
```

AST · строки 598–602

```
600 Объявляет — UWaterSplineComponent* WaterSplineComp = GetEditedWaterSplineComponent();
601 Возвращает WaterSplineComp ? Cast<UWaterSplineMetadata>(WaterSplineComp->GetSplinePointsMetadata()) : nullptr
```

<a id="sym-354264"></a>

## FWaterSplineComponentVisualizer::CanSetVisualizeWaterVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 604 · function

```
bool FWaterSplineComponentVisualizer::CanSetVisualizeWaterVelocity() const
```

AST · строки 604–608

```
606 Объявляет — const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData();
607 Возвращает Metadata && Metadata->CanEditVelocity()
```

<a id="sym-354265"></a>

## FWaterSplineComponentVisualizer::IsVisualizingWaterVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 610 · function

```
bool FWaterSplineComponentVisualizer::IsVisualizingWaterVelocity() const
```

AST · строки 610–614

```
612 Объявляет — const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData();
613 Возвращает Metadata && Metadata->bShouldVisualizeWaterVelocity
```

<a id="sym-354266"></a>

## FWaterSplineComponentVisualizer::OnSetVisualizeRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 616 · function

```
void FWaterSplineComponentVisualizer::OnSetVisualizeRiverWidth()
```

AST · строки 616–624

```
618 Вызывает check(GetEditedWaterSplineComponent())
619 Если (UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData())
621   Записывает в Metadata->bShouldVisualizeRiverWidth значение !Metadata->bShouldVisualizeRiverWidth
622   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-354267"></a>

## FWaterSplineComponentVisualizer::CanSetVisualizeRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 626 · function

```
bool FWaterSplineComponentVisualizer::CanSetVisualizeRiverWidth() const
```

AST · строки 626–630

```
628 Объявляет — const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData();
629 Возвращает Metadata && Metadata->CanEditRiverWidth()
```

<a id="sym-354268"></a>

## FWaterSplineComponentVisualizer::IsVisualizingRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 632 · function

```
bool FWaterSplineComponentVisualizer::IsVisualizingRiverWidth() const
```

AST · строки 632–636

```
634 Объявляет — const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData();
635 Возвращает Metadata && Metadata->bShouldVisualizeRiverWidth
```

<a id="sym-354269"></a>

## FWaterSplineComponentVisualizer::OnSetVisualizeDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 638 · function

```
void FWaterSplineComponentVisualizer::OnSetVisualizeDepth()
```

AST · строки 638–646

```
640 Вызывает check(GetEditedWaterSplineComponent())
641 Если (UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData())
643   Записывает в Metadata->bShouldVisualizeDepth значение !Metadata->bShouldVisualizeDepth
644   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-354270"></a>

## FWaterSplineComponentVisualizer::CanSetVisualizeDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 648 · function

```
bool FWaterSplineComponentVisualizer::CanSetVisualizeDepth() const
```

AST · строки 648–652

```
650 Объявляет — const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData();
651 Возвращает Metadata && Metadata->CanEditDepth()
```

<a id="sym-354271"></a>

## FWaterSplineComponentVisualizer::IsVisualizingDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 654 · function

```
bool FWaterSplineComponentVisualizer::IsVisualizingDepth() const
```

AST · строки 654–658

```
656 Объявляет — const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData();
657 Возвращает Metadata && Metadata->bShouldVisualizeDepth
```

<a id="sym-354272"></a>

## FWaterSplineComponentVisualizer::GenerateContextMenuSections

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.cpp, строка 660 · function

```
void FWaterSplineComponentVisualizer::GenerateContextMenuSections(FMenuBuilder & InMenuBuilder) const
```

AST · строки 660–675

```
662 Вызывает FSplineComponentVisualizer::GenerateContextMenuSections(InMenuBuilder)
664 Вызывает ensure(GetEditedWaterSplineComponent())
665 Если (const UWaterSplineMetadata* Metadata = GetEditedWaterSplineMetaData())
667   Вызывает InMenuBuilder.BeginSection("Water Visualization", LOCTEXT("Water Visualization", "Water Visualization"))
669   Вызывает InMenuBuilder.AddMenuEntry(FWaterSplineComponentVisualizerCommands::Get().VisualizeWaterVelocity)
670   Вызывает InMenuBuilder.AddMenuEntry(FWaterSplineComponentVisualizerCommands::Get().VisualizeRiverWidth)
671   Вызывает InMenuBuilder.AddMenuEntry(FWaterSplineComponentVisualizerCommands::Get().VisualizeDepth)
673   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-354273"></a>

## UWaterSplineComponentVisualizerSelectionState::GetWaterVelocityIsSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 32 · function

```
bool UWaterSplineComponentVisualizerSelectionState::GetWaterVelocityIsSelected() const
```

AST · строки 32–32

```
32 Возвращает bWaterVelocityIsSelected
```

<a id="sym-354274"></a>

## UWaterSplineComponentVisualizerSelectionState::SetWaterVelocityIsSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 33 · function

```
void UWaterSplineComponentVisualizerSelectionState::SetWaterVelocityIsSelected(bool InWaterVelocityIsSelected)
```

Выполняет присваивание bWaterVelocityIsSelected из InWaterVelocityIsSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bWaterVelocityIsSelected значение InWaterVelocityIsSelected
```

<a id="sym-354275"></a>

## UWaterSplineComponentVisualizerSelectionState::GetDepthIsSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 35 · function

```
bool UWaterSplineComponentVisualizerSelectionState::GetDepthIsSelected() const
```

AST · строки 35–35

```
35 Возвращает bDepthIsSelected
```

<a id="sym-354276"></a>

## UWaterSplineComponentVisualizerSelectionState::SetDepthIsSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 36 · function

```
void UWaterSplineComponentVisualizerSelectionState::SetDepthIsSelected(bool InDepthIsSelected)
```

Выполняет присваивание bDepthIsSelected из InDepthIsSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bDepthIsSelected значение InDepthIsSelected
```

<a id="sym-354277"></a>

## UWaterSplineComponentVisualizerSelectionState::GetRiverWidthIsSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 38 · function

```
bool UWaterSplineComponentVisualizerSelectionState::GetRiverWidthIsSelected() const
```

AST · строки 38–38

```
38 Возвращает bRiverWidthIsSelected
```

<a id="sym-354278"></a>

## UWaterSplineComponentVisualizerSelectionState::SetRiverWidthIsSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 39 · function

```
void UWaterSplineComponentVisualizerSelectionState::SetRiverWidthIsSelected(bool InRiverWidthIsSelected)
```

Выполняет присваивание bRiverWidthIsSelected из InRiverWidthIsSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bRiverWidthIsSelected значение InRiverWidthIsSelected
```

<a id="sym-354279"></a>

## UWaterSplineComponentVisualizerSelectionState::GetRiverWidthSelectedPosHandle

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 41 · function

```
bool UWaterSplineComponentVisualizerSelectionState::GetRiverWidthSelectedPosHandle() const
```

AST · строки 41–41

```
41 Возвращает bRiverWidthSelectedPosHandle
```

<a id="sym-354280"></a>

## UWaterSplineComponentVisualizerSelectionState::SetRiverWidthSelectedPosHandle

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 42 · function

```
void UWaterSplineComponentVisualizerSelectionState::SetRiverWidthSelectedPosHandle(bool InRiverWidthSelectedPosHandle)
```

Выполняет присваивание bRiverWidthSelectedPosHandle из InRiverWidthSelectedPosHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в bRiverWidthSelectedPosHandle значение InRiverWidthSelectedPosHandle
```

<a id="sym-354281"></a>

## HWaterSplineVisProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 67 · prototype

```
HWaterSplineVisProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-354282"></a>

## HWaterSplineVisProxy::HWaterSplineVisProxy

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 69 · function

```
HWaterSplineVisProxy::HWaterSplineVisProxy(const UActorComponent * InComponent)
```

AST · строки 69–71

```
70 Инициализирует — : HComponentVisProxy(InComponent, HPP_Wireframe)
71 Пустое тело функции.
```

<a id="sym-354283"></a>

## HWaterSplineKeyProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 77 · prototype

```
HWaterSplineKeyProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-354284"></a>

## HWaterSplineKeyProxy::HWaterSplineKeyProxy

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 79 · function

```
HWaterSplineKeyProxy::HWaterSplineKeyProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 79–82

```
80 Инициализирует — : HWaterSplineVisProxy(InComponent) , KeyIndex(InKeyIndex)
82 Пустое тело функции.
```

<a id="sym-354285"></a>

## HWaterSplineWaterVelocityProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 90 · prototype

```
HWaterSplineWaterVelocityProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-354286"></a>

## HWaterSplineWaterVelocityProxy::HWaterSplineWaterVelocityProxy

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 92 · function

```
HWaterSplineWaterVelocityProxy::HWaterSplineWaterVelocityProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 92–94

```
93 Инициализирует — : HWaterSplineKeyProxy(InComponent, InKeyIndex)
94 Пустое тело функции.
```

<a id="sym-354287"></a>

## HWaterSplineRiverWidthProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 100 · prototype

```
HWaterSplineRiverWidthProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-354288"></a>

## HWaterSplineRiverWidthProxy::HWaterSplineRiverWidthProxy

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 102 · function

```
HWaterSplineRiverWidthProxy::HWaterSplineRiverWidthProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 102–104

```
103 Инициализирует — : HWaterSplineKeyProxy(InComponent, InKeyIndex)
104 Пустое тело функции.
```

<a id="sym-354289"></a>

## HWaterSplineDepthProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 110 · prototype

```
HWaterSplineDepthProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-354290"></a>

## HWaterSplineDepthProxy::HWaterSplineDepthProxy

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 112 · function

```
HWaterSplineDepthProxy::HWaterSplineDepthProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 112–114

```
113 Инициализирует — : HWaterSplineKeyProxy(InComponent, InKeyIndex)
114 Пустое тело функции.
```

<a id="sym-354291"></a>

## HWaterSplineAudioIntensityProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 120 · prototype

```
HWaterSplineAudioIntensityProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-354292"></a>

## HWaterSplineAudioIntensityProxy::HWaterSplineAudioIntensityProxy

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 122 · function

```
HWaterSplineAudioIntensityProxy::HWaterSplineAudioIntensityProxy(const UActorComponent * InComponent,int32 InKeyIndex)
```

AST · строки 122–124

```
123 Инициализирует — : HWaterSplineKeyProxy(InComponent, InKeyIndex)
124 Пустое тело функции.
```

<a id="sym-354293"></a>

## FWaterSplineComponentVisualizer::FWaterSplineComponentVisualizer

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 133 · prototype

```
FWaterSplineComponentVisualizer::FWaterSplineComponentVisualizer()
```

[Разбор связанной реализации](symbols-0355.md#sym-354246)

<a id="sym-354294"></a>

## FWaterSplineComponentVisualizer::~FWaterSplineComponentVisualizer

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 134 · prototype

```
FWaterSplineComponentVisualizer::~FWaterSplineComponentVisualizer()
```

[Разбор связанной реализации](symbols-0355.md#sym-354248)

<a id="sym-354295"></a>

## FWaterSplineComponentVisualizer::OnRegister

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 137 · prototype

```
void FWaterSplineComponentVisualizer::OnRegister()
```

[Разбор связанной реализации](symbols-0355.md#sym-354247)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-354296"></a>

## FWaterSplineComponentVisualizer::DrawVisualization

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 138 · prototype

```
void FWaterSplineComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0355.md#sym-354249)

<a id="sym-354297"></a>

## FWaterSplineComponentVisualizer::VisProxyHandleClick

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 139 · prototype

```
bool FWaterSplineComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0355.md#sym-354256)

<a id="sym-354298"></a>

## FWaterSplineComponentVisualizer::GetWidgetLocation

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 141 · prototype

```
bool FWaterSplineComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354259)

<a id="sym-354299"></a>

## FWaterSplineComponentVisualizer::HandleInputDelta

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 142 · prototype

```
bool FWaterSplineComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

[Разбор связанной реализации](symbols-0355.md#sym-354261)

<a id="sym-354300"></a>

## FWaterSplineComponentVisualizer::GenerateContextMenuSections

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 145 · prototype

```
void FWaterSplineComponentVisualizer::GenerateContextMenuSections(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354272)

Комментарий исходника

```
Add menu sections to the context menu
```

<a id="sym-354301"></a>

## FWaterSplineComponentVisualizer::GetEditedWaterSplineComponent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 148 · prototype

```
UWaterSplineComponent * FWaterSplineComponentVisualizer::GetEditedWaterSplineComponent() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354258)

Комментарий исходника

```
Get the water spline component we are currently editing
```

<a id="sym-354302"></a>

## FWaterSplineComponentVisualizer::ClearSelectionState

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 153 · prototype

```
void FWaterSplineComponentVisualizer::ClearSelectionState()
```

[Разбор связанной реализации](symbols-0355.md#sym-354252)

Комментарий исходника

```
Update the key selection state of the visualizer
```

<a id="sym-354303"></a>

## FWaterSplineComponentVisualizer::ChangeSelectionState

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 156 · prototype

```
void FWaterSplineComponentVisualizer::ChangeSelectionState(int32 Index,bool bIsCtrlHeld)
```

[Разбор связанной реализации](symbols-0355.md#sym-354253)

Комментарий исходника

```
Update the key selection state of the visualizer
```

<a id="sym-354304"></a>

## FWaterSplineComponentVisualizer::UpdateSelectedWaterSplineComponent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 159 · prototype

```
const UWaterSplineComponent * FWaterSplineComponentVisualizer::UpdateSelectedWaterSplineComponent(HComponentVisProxy * VisProxy)
```

[Разбор связанной реализации](symbols-0355.md#sym-354254)

Комментарий исходника

```
Updates the component and selected properties if the component has changed
```

<a id="sym-354305"></a>

## FWaterSplineComponentVisualizer::UpdateSelectionState

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 162 · prototype

```
void FWaterSplineComponentVisualizer::UpdateSelectionState(const int32 KeyIndex)
```

[Разбор связанной реализации](symbols-0355.md#sym-354255)

Комментарий исходника

```
Updates selected key prox index.
```

<a id="sym-354306"></a>

## FWaterSplineComponentVisualizer::VisProxyHandleWaterClick

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 173 · prototype

```
bool FWaterSplineComponentVisualizer::VisProxyHandleWaterClick(const UWaterSplineComponent * WaterSplineComp,const FViewportClick & Click,float HandleLength,EHandleType HandleType,const FVector & LocalAxis,const FVector & LocalRotAxis)
```

[Разбор связанной реализации](symbols-0355.md#sym-354257)

Комментарий исходника

```
Handle water spline metadata vis proxy clicked, returns whether it is the positive or negative end
```

<a id="sym-354307"></a>

## FWaterSplineComponentVisualizer::ComputeDelta

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 176 · prototype

```
float FWaterSplineComponentVisualizer::ComputeDelta(UWaterSplineComponent * WaterSplineComp,const FVector & InDeltaTranslate,float InCurrentHandleLength,const FVector & InAxis,float InScale,bool bClampToZero)
```

[Разбор связанной реализации](symbols-0355.md#sym-354260)

Комментарий исходника

```
Compute the actual delta based on input delta
```

<a id="sym-354308"></a>

## FWaterSplineComponentVisualizer::OnSetVisualizeWaterVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 178 · prototype

```
void FWaterSplineComponentVisualizer::OnSetVisualizeWaterVelocity()
```

[Разбор связанной реализации](symbols-0355.md#sym-354262)

<a id="sym-354309"></a>

## FWaterSplineComponentVisualizer::CanSetVisualizeWaterVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 179 · prototype

```
bool FWaterSplineComponentVisualizer::CanSetVisualizeWaterVelocity() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354264)

<a id="sym-354310"></a>

## FWaterSplineComponentVisualizer::IsVisualizingWaterVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 180 · prototype

```
bool FWaterSplineComponentVisualizer::IsVisualizingWaterVelocity() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354265)

<a id="sym-354311"></a>

## FWaterSplineComponentVisualizer::OnSetVisualizeRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 182 · prototype

```
void FWaterSplineComponentVisualizer::OnSetVisualizeRiverWidth()
```

[Разбор связанной реализации](symbols-0355.md#sym-354266)

<a id="sym-354312"></a>

## FWaterSplineComponentVisualizer::CanSetVisualizeRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 183 · prototype

```
bool FWaterSplineComponentVisualizer::CanSetVisualizeRiverWidth() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354267)

<a id="sym-354313"></a>

## FWaterSplineComponentVisualizer::IsVisualizingRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 184 · prototype

```
bool FWaterSplineComponentVisualizer::IsVisualizingRiverWidth() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354268)

<a id="sym-354314"></a>

## FWaterSplineComponentVisualizer::OnSetVisualizeDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 186 · prototype

```
void FWaterSplineComponentVisualizer::OnSetVisualizeDepth()
```

[Разбор связанной реализации](symbols-0355.md#sym-354269)

<a id="sym-354315"></a>

## FWaterSplineComponentVisualizer::CanSetVisualizeDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 187 · prototype

```
bool FWaterSplineComponentVisualizer::CanSetVisualizeDepth() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354270)

<a id="sym-354316"></a>

## FWaterSplineComponentVisualizer::IsVisualizingDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 188 · prototype

```
bool FWaterSplineComponentVisualizer::IsVisualizingDepth() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354271)

<a id="sym-354317"></a>

## FWaterSplineComponentVisualizer::GetEditedWaterSplineMetaData

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineComponentVisualizer.h, строка 190 · prototype

```
class:UWaterSplineMetadata * FWaterSplineComponentVisualizer::GetEditedWaterSplineMetaData() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354263)

<a id="sym-354318"></a>

## UWaterSplineMetadataDetailsFactory::UWaterSplineMetadataDetailsFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 16 · function

```
UWaterSplineMetadataDetailsFactory::UWaterSplineMetadataDetailsFactory(const FObjectInitializer & ObjInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjInitializer)
18 Пустое тело функции.
```

<a id="sym-354319"></a>

## UWaterSplineMetadataDetailsFactory::GetMetadataClass

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 22 · function

```
UClass * UWaterSplineMetadataDetailsFactory::GetMetadataClass() const
```

Возвращает результат UWaterSplineMetadata::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UWaterSplineMetadata::StaticClass()
```

<a id="sym-354320"></a>

## UWaterSplineMetadataDetailsFactory::Create

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 27 · function

```
TSharedPtr<ISplineMetadataDetails> UWaterSplineMetadataDetailsFactory::Create()
```

AST · строки 27–30

```
29 Возвращает MakeShared<FWaterSplineMetadataDetails>()
```

<a id="sym-354321"></a>

## FWaterSplineMetadataDetails::GetDisplayName

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 32 · function

```
FText FWaterSplineMetadataDetails::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "WaterSplineMetadataDetails", "Water". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("WaterSplineMetadataDetails", "Water")
```

<a id="sym-354322"></a>

## UpdateMultipleValue

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 38 · function

```
bool UpdateMultipleValue(TOptional<T> & CurrentValue,T InValue)
```

AST · строки 38–51

```
40 Если (!CurrentValue.IsSet())
42   Записывает в CurrentValue значение InValue
44 Иначе
44   Если (CurrentValue.IsSet() && CurrentValue.GetValue() != InValue)
46     Вызывает CurrentValue.Reset()
47     Возвращает false
50 Возвращает true
```

<a id="sym-354323"></a>

## FWaterSplineMetadataDetails::Update

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 53 · function

```
void FWaterSplineMetadataDetails::Update(USplineComponent * InSplineComponent,const TSet<int32> & InSelectedKeys)
```

AST · строки 53–96

```
55 Записывает в SplineComp значение InSplineComponent
56 Записывает в SelectedKeys значение InSelectedKeys
57 Вызывает DepthValue.Reset()
58 Вызывает RiverWidthValue.Reset()
59 Вызывает VelocityValue.Reset()
60 Вызывает AudioIntensityValue.Reset()
62 Если (InSplineComponent)
64   Объявляет — bool bUpdateDepth = true;
65   Объявляет — bool bUpdateRiverWidth = true;
66   Объявляет — bool bUpdateVelocity = true;
67   Объявляет — bool bUpdateAudioIntensity = true;
69   Объявляет — UWaterSplineMetadata* Metadata = Cast<UWaterSplineMetadata>(InSplineComponent->GetSplinePointsMetadata());
70   Если (Metadata)
72     Перебор — for (int32 Index : InSelectedKeys)
74       Если (bUpdateDepth)
76         Записывает в bUpdateDepth значение UpdateMultipleValue(DepthValue, Metadata->Depth.Points[Index].OutVal)
79       Если (bUpdateRiverWidth)
81         Записывает в bUpdateRiverWidth значение UpdateMultipleValue(RiverWidthValue, Metadata->RiverWidth.Points[Index].OutVal)
84       Если (bUpdateVelocity)
86         Записывает в bUpdateVelocity значение UpdateMultipleValue(VelocityValue, Metadata->WaterVelocityScalar.Points[Index].OutVal)
89       Если (bUpdateAudioIntensity)
91         Записывает в bUpdateAudioIntensity значение UpdateMultipleValue(AudioIntensityValue, Metadata->AudioIntensity.Points[Index].OutVal)
```

<a id="sym-354324"></a>

## WaterSplineMetadataDetailsLocals::IsTextCommitValueSet

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 100 · function

```
bool WaterSplineMetadataDetailsLocals::IsTextCommitValueSet(ETextCommit::Type CommitInfo)
```

AST · строки 100–103

```
102 Возвращает CommitInfo == ETextCommit::OnUserMovedFocus || CommitInfo == ETextCommit::OnEnter
```

<a id="sym-354325"></a>

## SetValues

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 107 · function

```
void SetValues(FWaterSplineMetadataDetails & Details,TArray<FInterpCurvePoint<T>> & Points,const T & NewValue,ETextCommit::Type CommitInfo,const FText & TransactionText)
```

AST · строки 107–136

```
111 Объявляет — const FScopedTransaction Transaction(TransactionText);
112 Вызывает Details.SplineComp->GetSplinePointsMetadata()->Modify()
113 Перебор — for (int32 Index : Details.SelectedKeys)
115   Записывает в Points[Index].OutVal значение NewValue
119 Вызывает Details.SplineComp->UpdateSpline()
120 Записывает в Details.SplineComp->bSplineHasBeenEdited значение true
121 Объявляет — EPropertyChangeType::Type PropertyChangeType = WaterSplineMetadataDetailsLocals::IsTextCommitValueSet(CommitInfo) ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive;
123 Объявляет — static TArray<FProperty*> SplineProperties;
124 Если (SplineProperties.IsEmpty())
126   Перебор — for (const FName& Property : USplineComponent::GetSplinePropertyNames())
128     Вызывает SplineProperties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), Property))
132 Вызывает FComponentVisualizer::NotifyPropertiesModified(Details.SplineComp, SplineProperties, PropertyChangeType)
133 Вызывает Details.Update(Details.SplineComp, Details.SelectedKeys)
135 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-354326"></a>

## CheckIfDifferent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 139 · function

```
bool CheckIfDifferent(const FWaterSplineMetadataDetails & Details,const TArray<FInterpCurvePoint<T>> & Points,const T & NewValue)
```

AST · строки 139–148

```
141 Объявляет — bool bIsModified = false;
142 Перебор — for (int32 Index : Details.SelectedKeys)
144   Обновляет bIsModified операцией |= с Points[Index].OutVal != NewValue
147 Возвращает bIsModified
```

<a id="sym-354327"></a>

## FWaterSplineMetadataDetails::OnBeginSliderMovement

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 150 · function

```
void FWaterSplineMetadataDetails::OnBeginSliderMovement()
```

AST · строки 150–153

```
152 Записывает в EditSliderValueTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("EditWaterProperty", "Edit Water Property"))
```

<a id="sym-354328"></a>

## FWaterSplineMetadataDetails::OnEndSliderMovement

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 155 · function

```
void FWaterSplineMetadataDetails::OnEndSliderMovement(float NewValue)
```

Передаёт управление EditSliderValueTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает EditSliderValueTransaction.Reset()
```

<a id="sym-354329"></a>

## FWaterSplineMetadataDetails::GetMetadata

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 160 · function

```
UWaterSplineMetadata * FWaterSplineMetadataDetails::GetMetadata() const
```

AST · строки 160–164

```
162 Объявляет — UWaterSplineMetadata* Metadata = SplineComp ? Cast<UWaterSplineMetadata>(SplineComp->GetSplinePointsMetadata()) : nullptr;
163 Возвращает Metadata
```

<a id="sym-354330"></a>

## FWaterSplineMetadataDetails::OnSetDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 166 · function

```
void FWaterSplineMetadataDetails::OnSetDepth(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 166–175

```
168 Если (UWaterSplineMetadata* Metadata = GetMetadata())
170   Если (CheckIfDifferent(*this, Metadata->Depth.Points, NewValue) || WaterSplineMetadataDetailsLocals::IsTextCommitValueSet(CommitInfo))
172     Вызывает SetValues(*this, Metadata->Depth.Points, NewValue, CommitInfo, LOCTEXT("SetSplineDepth", "Set spline point water depth"))
```

<a id="sym-354331"></a>

## FWaterSplineMetadataDetails::OnSetRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 177 · function

```
void FWaterSplineMetadataDetails::OnSetRiverWidth(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 177–186

```
179 Если (UWaterSplineMetadata* Metadata = GetMetadata())
181   Если (CheckIfDifferent(*this, Metadata->RiverWidth.Points, NewValue) || WaterSplineMetadataDetailsLocals::IsTextCommitValueSet(CommitInfo))
183     Вызывает SetValues(*this, Metadata->RiverWidth.Points, NewValue, CommitInfo, LOCTEXT("SetSplineWaterWidth", "Set spline point river width"))
```

<a id="sym-354332"></a>

## FWaterSplineMetadataDetails::OnSetVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 188 · function

```
void FWaterSplineMetadataDetails::OnSetVelocity(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 188–197

```
190 Если (UWaterSplineMetadata* Metadata = GetMetadata())
192   Если (CheckIfDifferent(*this, Metadata->WaterVelocityScalar.Points, NewValue) || WaterSplineMetadataDetailsLocals::IsTextCommitValueSet(CommitInfo))
194     Вызывает SetValues(*this, Metadata->WaterVelocityScalar.Points, NewValue, CommitInfo, LOCTEXT("SetSplineWaterVelocity", "Set spline point water velocity"))
```

<a id="sym-354333"></a>

## FWaterSplineMetadataDetails::OnSetAudioIntensity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 199 · function

```
void FWaterSplineMetadataDetails::OnSetAudioIntensity(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 199–208

```
201 Если (UWaterSplineMetadata* Metadata = GetMetadata())
203   Если (CheckIfDifferent(*this, Metadata->AudioIntensity.Points, NewValue) || WaterSplineMetadataDetailsLocals::IsTextCommitValueSet(CommitInfo))
205     Вызывает SetValues(*this, Metadata->AudioIntensity.Points, NewValue, CommitInfo, LOCTEXT("SetSpline point audio intensity", "Set spline point audio intensity"))
```

<a id="sym-354334"></a>

## FWaterSplineMetadataDetails::IsDepthVisible

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 210 · function

```
EVisibility FWaterSplineMetadataDetails::IsDepthVisible() const
```

AST · строки 210–214

```
212 Объявляет — UWaterSplineMetadata* Metadata = GetMetadata();
213 Возвращает (Metadata && Metadata->CanEditDepth()) ? IsEnabled() : EVisibility::Collapsed
```

<a id="sym-354335"></a>

## FWaterSplineMetadataDetails::IsRiverWidthVisible

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 216 · function

```
EVisibility FWaterSplineMetadataDetails::IsRiverWidthVisible() const
```

AST · строки 216–220

```
218 Объявляет — UWaterSplineMetadata* Metadata = GetMetadata();
219 Возвращает (Metadata && Metadata->CanEditRiverWidth()) ? IsEnabled() : EVisibility::Collapsed
```

<a id="sym-354336"></a>

## FWaterSplineMetadataDetails::IsVelocityVisible

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 222 · function

```
EVisibility FWaterSplineMetadataDetails::IsVelocityVisible() const
```

AST · строки 222–226

```
224 Объявляет — UWaterSplineMetadata* Metadata = GetMetadata();
225 Возвращает (Metadata && Metadata->CanEditVelocity()) ? IsEnabled() : EVisibility::Collapsed
```

<a id="sym-354337"></a>

## FWaterSplineMetadataDetails::GenerateChildContent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.cpp, строка 228 · function

```
void FWaterSplineMetadataDetails::GenerateChildContent(IDetailGroup & DetailGroup)
```

AST · строки 228–363

```
230 Операция — DetailGroup.AddWidgetRow() .RowTag("Depth") .FilterString(LOCTEXT("Depth", "Depth")) .Visibility(TAttribute<EVisibility>(this, &FWaterSplineMetadataDetails::IsDepthVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Depth", "Depth")) .ToolTipText(LOCTEXT("RiverDepth_Tooltip", "The depth of the river at this spline point. Affects the terrain carving and collision")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FWaterSplineMetadataDetails::GetDepth) .AllowSpin(true) .MinValue(0.0f) // Because we have no upper limit in MaxSliderValue, we need to "unspecify" the max value here, otherwise the spinner has a limited range, // with TNumericLimits<NumericType>::Max() as the MaxValue and the spinning increment is huge .MaxValue(TOptional<float>()) .MinSliderValue(0.0f) .MaxSliderValue(TOptional<float>()) // No upper limit .OnBeginSliderMovement(this, &FWaterSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FWaterSplineMetadataDetails::OnEndSliderMovement) .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FWaterSplineMetadataDetails::OnSetDepth) .OnValueChanged(this, &FWaterSplineMetadataDetails::OnSetDepth, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
264 Операция — DetailGroup.AddWidgetRow() .RowTag("RiverWidth") .FilterString(LOCTEXT("RiverWidth", "River Width")) .Visibility(TAttribute<EVisibility>(this, &FWaterSplineMetadataDetails::IsRiverWidthVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RiverWidth", "River Width")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("RiverWidth_Tooltip", "The width of the river at this spline point. Affects the visuals, terrain carving, and collision.")) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FWaterSplineMetadataDetails::GetRiverWidth) .AllowSpin(true) .OnBeginSliderMovement(this, &FWaterSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FWaterSplineMetadataDetails::OnEndSliderMovement) .MinValue(0.0f) // Because we have no upper limit in MaxSliderValue, we need to "unspecify" the max value here, otherwise the spinner has a limited range, // with TNumericLimits<NumericType>::Max() as the MaxValue and the spinning increment is huge .MaxValue(TOptional<float>()) .MinSliderValue(0.0f) .MaxSliderValue(TOptional<float>()) // No upper limit .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FWaterSplineMetadataDetails::OnSetRiverWidth) .OnValueChanged(this, &FWaterSplineMetadataDetails::OnSetRiverWidth, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
298 Операция — DetailGroup.AddWidgetRow() .RowTag("Velocity") .FilterString(LOCTEXT("Velocity", "Velocity")) .Visibility(TAttribute<EVisibility>(this, &FWaterSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Velocity", "Velocity")) .ToolTipText(LOCTEXT("RiverVelocity_Tooltip", "The river flow velocity at this spline point. Affects the visuals of the flowing water.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FWaterSplineMetadataDetails::GetVelocity) .AllowSpin(true) .OnBeginSliderMovement(this, &FWaterSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FWaterSplineMetadataDetails::OnEndSliderMovement) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) // No lower limit .MaxSliderValue(TOptional<float>()) // No upper limit .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FWaterSplineMetadataDetails::OnSetVelocity) .OnValueChanged(this, &FWaterSplineMetadataDetails::OnSetVelocity, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
330 Операция — DetailGroup.AddWidgetRow() .RowTag("AudioIntensity") .FilterString(LOCTEXT("AudioIntensity", "Audio Intensity")) .Visibility(TAttribute<EVisibility>(this, &FWaterSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AudioIntensity", "Audio Intensity")) .ToolTipText(LOCTEXT("SplineAudioIntensity_Tooltip", "The audio intensity of the water at this spline point.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FWaterSplineMetadataDetails::GetAudioIntensity) .AllowSpin(true) .OnBeginSliderMovement(this, &FWaterSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FWaterSplineMetadataDetails::OnEndSliderMovement) .MinValue(0.0f) // Because we have no upper limit in MaxSliderValue, we need to "unspecify" the max value here, otherwise the spinner has a limited range, // with TNumericLimits<NumericType>::Max() as the MaxValue and the spinning increment is huge .MaxValue(TOptional<float>()) .MinSliderValue(0.0f) .MaxSliderValue(TOptional<float>()) // No upper limit .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FWaterSplineMetadataDetails::OnSetAudioIntensity) .OnValueChanged(this, &FWaterSplineMetadataDetails::OnSetAudioIntensity, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-354338"></a>

## UWaterSplineMetadataDetailsFactory::~UWaterSplineMetadataDetailsFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 21 · prototype

```
UWaterSplineMetadataDetailsFactory::~UWaterSplineMetadataDetailsFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-354339"></a>

## UWaterSplineMetadataDetailsFactory::Create

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 22 · prototype

```
TSharedPtr<ISplineMetadataDetails> UWaterSplineMetadataDetailsFactory::Create()
```

[Разбор связанной реализации](symbols-0355.md#sym-354320)

<a id="sym-354340"></a>

## UWaterSplineMetadataDetailsFactory::GetMetadataClass

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 23 · prototype

```
UClass * UWaterSplineMetadataDetailsFactory::GetMetadataClass() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354319)

<a id="sym-354341"></a>

## FWaterSplineMetadataDetails::~FWaterSplineMetadataDetails

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 29 · prototype

```
FWaterSplineMetadataDetails::~FWaterSplineMetadataDetails()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-354342"></a>

## FWaterSplineMetadataDetails::GetName

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 30 · function

```
FName FWaterSplineMetadataDetails::GetName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("WaterSplineMetadataDetails"))
```

<a id="sym-354343"></a>

## FWaterSplineMetadataDetails::GetDisplayName

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 31 · prototype

```
FText FWaterSplineMetadataDetails::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354321)

<a id="sym-354344"></a>

## FWaterSplineMetadataDetails::Update

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 32 · prototype

```
void FWaterSplineMetadataDetails::Update(USplineComponent * InSplineComponent,const TSet<int32> & InSelectedKeys)
```

[Разбор связанной реализации](symbols-0355.md#sym-354323)

<a id="sym-354345"></a>

## FWaterSplineMetadataDetails::GenerateChildContent

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 33 · prototype

```
void FWaterSplineMetadataDetails::GenerateChildContent(IDetailGroup & InGroup)
```

[Разбор связанной реализации](symbols-0355.md#sym-354337)

<a id="sym-354346"></a>

## FWaterSplineMetadataDetails::OnBeginSliderMovement

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 44 · prototype

```
void FWaterSplineMetadataDetails::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0355.md#sym-354327)

<a id="sym-354347"></a>

## FWaterSplineMetadataDetails::OnEndSliderMovement

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 45 · prototype

```
void FWaterSplineMetadataDetails::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-0355.md#sym-354328)

<a id="sym-354348"></a>

## FWaterSplineMetadataDetails::IsEnabled

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 47 · function

```
EVisibility FWaterSplineMetadataDetails::IsEnabled() const
```

AST · строки 47–47

```
47 Возвращает (SelectedKeys.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-354349"></a>

## FWaterSplineMetadataDetails::IsOnePointSelected

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 48 · function

```
bool FWaterSplineMetadataDetails::IsOnePointSelected() const
```

AST · строки 48–48

```
48 Возвращает SelectedKeys.Num() == 1
```

<a id="sym-354350"></a>

## FWaterSplineMetadataDetails::IsDepthVisible

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 50 · prototype

```
EVisibility FWaterSplineMetadataDetails::IsDepthVisible() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354334)

<a id="sym-354351"></a>

## FWaterSplineMetadataDetails::GetDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 51 · function

```
TOptional<float> FWaterSplineMetadataDetails::GetDepth() const
```

AST · строки 51–51

```
51 Возвращает DepthValue
```

<a id="sym-354352"></a>

## FWaterSplineMetadataDetails::OnSetDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 52 · prototype

```
void FWaterSplineMetadataDetails::OnSetDepth(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0355.md#sym-354330)

<a id="sym-354353"></a>

## FWaterSplineMetadataDetails::IsRiverWidthVisible

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 54 · prototype

```
EVisibility FWaterSplineMetadataDetails::IsRiverWidthVisible() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354335)

<a id="sym-354354"></a>

## FWaterSplineMetadataDetails::GetRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 55 · function

```
TOptional<float> FWaterSplineMetadataDetails::GetRiverWidth() const
```

AST · строки 55–55

```
55 Возвращает RiverWidthValue
```

<a id="sym-354355"></a>

## FWaterSplineMetadataDetails::OnSetRiverWidth

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 56 · prototype

```
void FWaterSplineMetadataDetails::OnSetRiverWidth(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0355.md#sym-354331)

<a id="sym-354356"></a>

## FWaterSplineMetadataDetails::IsVelocityVisible

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 58 · prototype

```
EVisibility FWaterSplineMetadataDetails::IsVelocityVisible() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354336)

<a id="sym-354357"></a>

## FWaterSplineMetadataDetails::GetVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 59 · function

```
TOptional<float> FWaterSplineMetadataDetails::GetVelocity() const
```

AST · строки 59–59

```
59 Возвращает VelocityValue
```

<a id="sym-354358"></a>

## FWaterSplineMetadataDetails::OnSetVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 60 · prototype

```
void FWaterSplineMetadataDetails::OnSetVelocity(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0355.md#sym-354332)

<a id="sym-354359"></a>

## FWaterSplineMetadataDetails::GetAudioIntensity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 62 · function

```
TOptional<float> FWaterSplineMetadataDetails::GetAudioIntensity() const
```

AST · строки 62–62

```
62 Возвращает AudioIntensityValue
```

<a id="sym-354360"></a>

## FWaterSplineMetadataDetails::OnSetAudioIntensity

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 63 · prototype

```
void FWaterSplineMetadataDetails::OnSetAudioIntensity(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0355.md#sym-354333)

<a id="sym-354361"></a>

## FWaterSplineMetadataDetails::GetMetadata

Plugins/Experimental/Water/Source/Editor/Private/WaterSplineMetadataDetails.h, строка 65 · prototype

```
class:UWaterSplineMetadata * FWaterSplineMetadataDetails::GetMetadata() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354329)

<a id="sym-354362"></a>

## FWaterUIStyle::Get

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.cpp, строка 14 · function

```
TSharedPtr<class ISlateStyle> FWaterUIStyle::Get()
```

AST · строки 14–14

```
14 Возвращает StyleSet
```

<a id="sym-354363"></a>

## FWaterUIStyle::GetStyleSetName

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.cpp, строка 16 · function

```
FName FWaterUIStyle::GetStyleSetName()
```

AST · строки 16–20

```
18 Объявляет — static FName WaterStyleName(TEXT("WaterUIStyle"));
19 Возвращает WaterStyleName
```

<a id="sym-354364"></a>

## FWaterUIStyle::Initialize

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.cpp, строка 22 · function

```
void FWaterUIStyle::Initialize()
```

AST · строки 22–76

```
25 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
26 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
27 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
28 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
29 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
32 Если (StyleSet.IsValid())
34   Завершает вызов без значения
37 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
39 Вызывает StyleSet->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("Water"))->GetContentDir())
40 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
43 Вызывает StyleSet->Set("ClassIcon.WaterBodyRiver", new IMAGE_BRUSH_SVG("Icons/WaterBodyRiver", Icon16x16))
44 Вызывает StyleSet->Set("ClassThumbnail.WaterBodyRiver", new IMAGE_BRUSH_SVG("Icons/WaterBodyRiver_64", Icon64x64))
46 Вызывает StyleSet->Set("ClassIcon.WaterBodyOcean", new IMAGE_BRUSH_SVG("Icons/WaterBodyOcean", Icon16x16))
47 Вызывает StyleSet->Set("ClassThumbnail.WaterBodyOcean", new IMAGE_BRUSH_SVG("Icons/WaterBodyOcean_64", Icon64x64))
49 Вызывает StyleSet->Set("ClassIcon.WaterBodyLake", new IMAGE_BRUSH_SVG("Icons/WaterBodyLake", Icon16x16))
50 Вызывает StyleSet->Set("ClassThumbnail.WaterBodyLake", new IMAGE_BRUSH_SVG("Icons/WaterBodyLake_64", Icon64x64))
52 Вызывает StyleSet->Set("ClassIcon.WaterBodyCustom", new IMAGE_BRUSH_SVG("Icons/WaterBodyCustom", Icon16x16))
53 Вызывает StyleSet->Set("ClassThumbnail.WaterBodyCustom", new IMAGE_BRUSH_SVG("Icons/WaterBodyCustom_64", Icon64x64))
55 Вызывает StyleSet->Set("ClassIcon.WaterBodyIsland", new IMAGE_BRUSH_SVG("Icons/WaterBodyIsland", Icon16x16))
56 Вызывает StyleSet->Set("ClassThumbnail.WaterBodyIsland", new IMAGE_BRUSH_SVG("Icons/WaterBodyIsland_64", Icon64x64))
58 Вызывает StyleSet->Set("ClassIcon.WaterBodyExclusionVolume", new IMAGE_BRUSH_SVG("Icons/WaterBodyExclusionVolume", Icon16x16))
59 Вызывает StyleSet->Set("ClassThumbnail.WaterBodyExclusionVolume", new IMAGE_BRUSH_SVG("Icons/WaterBodyExclusionVolume_64", Icon64x64))
61 Вызывает StyleSet->Set("ClassIcon.WaterZone", new IMAGE_BRUSH_SVG("Icons/WaterZone", Icon16x16))
62 Вызывает StyleSet->Set("ClassThumbnail.WaterZone", new IMAGE_BRUSH_SVG("Icons/WaterZone_64", Icon64x64))
64 Вызывает StyleSet->Set("ClassIcon.WaterLandscapeBrush", new IMAGE_BRUSH_SVG("Icons/WaterLandscapeBrush", Icon16x16))
65 Вызывает StyleSet->Set("ClassThumbnail.WaterLandscapeBrush", new IMAGE_BRUSH_SVG("Icons/WaterLandscapeBrush_64", Icon64x64))
67 Вызывает StyleSet->Set("ClassIcon.WaterWavesBase", new IMAGE_BRUSH_SVG("Icons/WaterWave", Icon16x16))
68 Вызывает StyleSet->Set("ClassThumbnail.WaterWavesBase", new IMAGE_BRUSH_SVG("Icons/WaterWave_64", Icon64x64))
70 Вызывает StyleSet->Set("ClassIcon.WaterWavesAsset", new IMAGE_BRUSH_SVG("Icons/WaterWave", Icon16x16))
71 Вызывает StyleSet->Set("ClassThumbnail.WaterWavesAsset", new IMAGE_BRUSH_SVG("Icons/WaterWave_64", Icon64x64))
73 Вызывает StyleSet->Set("WaterWavesEditor.TogglePauseWaveTime", new IMAGE_BRUSH("Icons/PauseWaveTime_40x", Icon40x40))
75 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-354365"></a>

## FWaterUIStyle::Shutdown

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.cpp, строка 80 · function

```
void FWaterUIStyle::Shutdown()
```

AST · строки 80–88

```
82 Если (StyleSet.IsValid())
84   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
85   Вызывает ensure(StyleSet.IsUnique())
86   Вызывает StyleSet.Reset()
```

<a id="sym-354366"></a>

## FWaterUIStyle::Initialize

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.h, строка 10 · prototype

```
void FWaterUIStyle::Initialize()
```

[Разбор связанной реализации](symbols-0355.md#sym-354364)

<a id="sym-354367"></a>

## FWaterUIStyle::Shutdown

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.h, строка 12 · prototype

```
void FWaterUIStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0355.md#sym-354365)

<a id="sym-354368"></a>

## FWaterUIStyle::Get

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FWaterUIStyle::Get()
```

[Разбор связанной реализации](symbols-0355.md#sym-354362)

<a id="sym-354369"></a>

## FWaterUIStyle::GetStyleSetName

Plugins/Experimental/Water/Source/Editor/Private/WaterUIStyle.h, строка 16 · prototype

```
FName FWaterUIStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0355.md#sym-354363)

<a id="sym-354370"></a>

## UWaterWavesAssetFactory::UWaterWavesAssetFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesAssetFactory.cpp, строка 10 · function

```
UWaterWavesAssetFactory::UWaterWavesAssetFactory()
```

AST · строки 10–15

```
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение UWaterWavesAsset::StaticClass()
```

<a id="sym-354371"></a>

## UWaterWavesAssetFactory::FactoryCreateNew

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesAssetFactory.cpp, строка 17 · function

```
UObject * UWaterWavesAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–21

```
19 Объявляет — UWaterWavesAsset* NewAsset = NewObject<UWaterWavesAsset>(InParent, Class, Name, Flags | RF_Transactional);
20 Возвращает NewAsset
```

<a id="sym-354372"></a>

## UWaterWavesAssetFactory::GetToolTip

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesAssetFactory.cpp, строка 23 · function

```
FText UWaterWavesAssetFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "WavesAssetTooltip", "Creates a default water waves asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("WavesAssetTooltip", "Creates a default water waves asset")
```

<a id="sym-354373"></a>

## UWaterWavesAssetFactory::UWaterWavesAssetFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesAssetFactory.h, строка 15 · prototype

```
UWaterWavesAssetFactory::UWaterWavesAssetFactory()
```

[Разбор связанной реализации](symbols-0355.md#sym-354370)

<a id="sym-354374"></a>

## UWaterWavesAssetFactory::FactoryCreateNew

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesAssetFactory.h, строка 18 · prototype

```
UObject * UWaterWavesAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0355.md#sym-354371)

Комментарий исходника

```
UFactory interface
```

<a id="sym-354375"></a>

## UWaterWavesAssetFactory::GetToolTip

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesAssetFactory.h, строка 19 · prototype

```
FText UWaterWavesAssetFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354372)

<a id="sym-354376"></a>

## FWaterWavesEditorCommands::RegisterCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorCommands.cpp, строка 7 · function

```
void FWaterWavesEditorCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(TogglePauseWaveTime, "Pause Time", "Pause wave time", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-354377"></a>

## FWaterWavesEditorCommands::FWaterWavesEditorCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorCommands.h, строка 11 · function

```
FWaterWavesEditorCommands::FWaterWavesEditorCommands()
```

AST · строки 11–16

```
11 Инициализирует — : TCommands<FWaterWavesEditorCommands>( "WaterWavesEditor", NSLOCTEXT("WaterWavesEditor", "Water Waves Editor", "Water Waves Editor Commands"), "EditorViewport", FWaterUIStyle::GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-354378"></a>

## FWaterWavesEditorCommands::RegisterCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorCommands.h, строка 22 · prototype

```
void FWaterWavesEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0355.md#sym-354376)

Комментарий исходника

```
Register commands
```

<a id="sym-354379"></a>

## FWaterWavesEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 21 · function

```
void FWaterWavesEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 21–37

```
23 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_WaterWavesEditor", "Water Waves Editor"))
24 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
26 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
28 Вызывает InTabManager->RegisterTabSpawner(ViewportTabId, FOnSpawnTab::CreateSP(this, &FWaterWavesEditorToolkit::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
33 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FWaterWavesEditorToolkit::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-354380"></a>

## FWaterWavesEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 39 · function

```
void FWaterWavesEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 39–45

```
41 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
43 Вызывает InTabManager->UnregisterTabSpawner(ViewportTabId)
44 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
```

<a id="sym-354381"></a>

## FWaterWavesEditorToolkit::InitWaterWavesEditor

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 47 · function

```
void FWaterWavesEditorToolkit::InitWaterWavesEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 47–107

```
49 Объявляет — UWaterWavesAsset* WavesAsset = CastChecked<UWaterWavesAsset>(ObjectToEdit);
51 Записывает в WaterWavesAssetRef значение NewObject<UWaterWavesAssetReference>()
52 Вызывает WaterWavesAssetRef->SetWaterWavesAsset(WavesAsset)
54 Вызывает FWaterWavesEditorCommands::Register()
55 Вызывает BindCommands()
57 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
59 Объявляет — FDetailsViewArgs DetailsViewArgs;
60 Записывает в DetailsViewArgs.bAllowSearch значение true
61 Записывает в DetailsViewArgs.bLockable значение false
62 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
63 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
64 Записывает в DetailsViewArgs.NotifyHook значение this
66 Записывает в WaterWavesDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
67 Вызывает WaterWavesDetailsView->SetObject(WavesAsset)
69 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_WaterWavesEditor_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(ViewportTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) ) ) ) );
102 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
103 Объявляет — const bool bCreateDefaultToolbar = true;
104 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FName(TEXT("WaterWavesEditorApp")), StandaloneDefaultLayout, bCreateDefaultToolbar, bCreateDefaultStandaloneMenu, ObjectToEdit)
105 Вызывает ExtendToolbar()
106 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-354382"></a>

## FWaterWavesEditorToolkit::ExtendToolbar

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 109 · function

```
void FWaterWavesEditorToolkit::ExtendToolbar()
```

AST · строки 109–121

```
111 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
113 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FWaterWavesEditorToolkit::FillToolbar, GetToolkitCommands()) )
120 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-354383"></a>

## FWaterWavesEditorToolkit::FillToolbar

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 123 · function

```
void FWaterWavesEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder,const TSharedRef<FUICommandList> InToolkitCommands)
```

AST · строки 123–132

```
125 Объявляет — const ISlateStyle* WaterUIStyle = FSlateStyleRegistry::FindSlateStyle(FWaterUIStyle::GetStyleSetName());
127 Вызывает ToolbarBuilder.BeginSection("Water")
129 Вызывает ToolbarBuilder.AddToolBarButton(FWaterWavesEditorCommands::Get().TogglePauseWaveTime)
131 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-354384"></a>

## FWaterWavesEditorToolkit::BindCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 134 · function

```
void FWaterWavesEditorToolkit::BindCommands()
```

AST · строки 134–144

```
136 Объявляет — const FWaterWavesEditorCommands& Commands = FWaterWavesEditorCommands::Get();
138 Объявляет — const TSharedRef<FUICommandList>& UICommandList = GetToolkitCommands();
140 Вызывает UICommandList->MapAction(Commands.TogglePauseWaveTime, FExecuteAction::CreateSP(this, &FWaterWavesEditorToolkit::TogglePauseWaveTime), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FWaterWavesEditorToolkit::IsWaveTimePaused))
```

<a id="sym-354385"></a>

## FWaterWavesEditorToolkit::SpawnTab_Properties

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 146 · function

```
TSharedRef<SDockTab> FWaterWavesEditorToolkit::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 146–155

```
148 Вызывает check(Args.GetTabId() == PropertiesTabId)
150 Возвращает SNew(SDockTab) .Label(LOCTEXT("WaterWavesEditorProperties_TabTitle", "Details")) [ WaterWavesDetailsView.ToSharedRef() ]
```

<a id="sym-354386"></a>

## FWaterWavesEditorToolkit::SpawnTab_Viewport

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 157 · function

```
TSharedRef<SDockTab> FWaterWavesEditorToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 157–174

```
159 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
162 Записывает в ViewportTabContent значение MakeShareable(new FEditorViewportTabContent())
164 Объявляет — TWeakPtr<FWaterWavesEditorToolkit> WeakSharedThis = SharedThis(this);
166 Объявляет — const FString LayoutId = FString("WaterWavesEditorViewport");
167 Вызывает ViewportTabContent->Initialize([WeakSharedThis](const FAssetEditorViewportConstructionArgs& InConstructionArgs) { return SNew(SWaterWavesEditorViewport) .WaterWavesEditorToolkit(WeakSharedThis); }, DockableTab, LayoutId)
173 Возвращает DockableTab
```

<a id="sym-354387"></a>

## FWaterWavesEditorToolkit::SpawnTab_Viewport::__anonac67e34c0102

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 168 · function

```
FWaterWavesEditorToolkit::SpawnTab_Viewport::__anonac67e34c0102(const FAssetEditorViewportConstructionArgs& InConstructionArgs)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [WeakSharedThis]
169 Возвращает SNew(SWaterWavesEditorViewport) .WaterWavesEditorToolkit(WeakSharedThis)
```

<a id="sym-354388"></a>

## FWaterWavesEditorToolkit::TogglePauseWaveTime

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 176 · function

```
void FWaterWavesEditorToolkit::TogglePauseWaveTime()
```

AST · строки 176–188

```
178 Записывает в bWaveTimePaused значение !bWaveTimePaused
180 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> TogglePauseWaveTimeFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SWaterWavesEditorViewport> WaterWavesEditorViewport = StaticCastSharedRef<SWaterWavesEditorViewport>(Entity->AsWidget()); WaterWavesEditorViewport->SetShouldPauseWaveTime(bWaveTimePaused); };
187 Вызывает ViewportTabContent->PerformActionOnViewports(TogglePauseWaveTimeFunc)
```

<a id="sym-354389"></a>

## FWaterWavesEditorToolkit::TogglePauseWaveTime::__anonac67e34c0202

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 182 · function

```
FWaterWavesEditorToolkit::TogglePauseWaveTime::__anonac67e34c0202(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [this]
183 Объявляет — TSharedRef<SWaterWavesEditorViewport> WaterWavesEditorViewport = StaticCastSharedRef<SWaterWavesEditorViewport>(Entity->AsWidget());
184 Вызывает WaterWavesEditorViewport->SetShouldPauseWaveTime(bWaveTimePaused)
```

<a id="sym-354390"></a>

## FWaterWavesEditorToolkit::IsWaveTimePaused

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 190 · function

```
bool FWaterWavesEditorToolkit::IsWaveTimePaused() const
```

AST · строки 190–193

```
192 Возвращает bWaveTimePaused
```

<a id="sym-354391"></a>

## FWaterWavesEditorToolkit::GetToolkitFName

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 195 · function

```
FName FWaterWavesEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "WaterWavesEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FName("WaterWavesEditor")
```

<a id="sym-354392"></a>

## FWaterWavesEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 200 · function

```
FText FWaterWavesEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "WaterWaves Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает LOCTEXT("AppLabel", "WaterWaves Editor")
```

<a id="sym-354393"></a>

## FWaterWavesEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 205 · function

```
FString FWaterWavesEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 205–208

```
207 Возвращает LOCTEXT("WorldCentricTabPrefix", "WaterWaves ").ToString()
```

<a id="sym-354394"></a>

## FWaterWavesEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 210 · function

```
FLinearColor FWaterWavesEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-354395"></a>

## FWaterWavesEditorToolkit::AddReferencedObjects

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.cpp, строка 215 · function

```
void FWaterWavesEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами WaterWavesAssetRef. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает Collector.AddReferencedObject(WaterWavesAssetRef)
```

<a id="sym-354396"></a>

## FWaterWavesEditorToolkit::InitWaterWavesEditor

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 20 · prototype

```
void FWaterWavesEditorToolkit::InitWaterWavesEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0355.md#sym-354381)

<a id="sym-354397"></a>

## FWaterWavesEditorToolkit::GetWavesAssetRef

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 22 · function

```
UWaterWavesAssetReference * FWaterWavesEditorToolkit::GetWavesAssetRef()
```

AST · строки 22–22

```
22 Возвращает WaterWavesAssetRef
```

<a id="sym-354398"></a>

## FWaterWavesEditorToolkit::GetToolkitFName

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 25 · prototype

```
FName FWaterWavesEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354391)

Комментарий исходника

```
~ IToolkit Interface
```

<a id="sym-354399"></a>

## FWaterWavesEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 26 · prototype

```
FText FWaterWavesEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354392)

<a id="sym-354400"></a>

## FWaterWavesEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 27 · prototype

```
FString FWaterWavesEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354393)

<a id="sym-354401"></a>

## FWaterWavesEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 28 · prototype

```
FLinearColor FWaterWavesEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354394)

<a id="sym-354402"></a>

## FWaterWavesEditorToolkit::AddReferencedObjects

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 31 · prototype

```
void FWaterWavesEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0355.md#sym-354395)

Комментарий исходника

```
~ FGCObject Interface
```

<a id="sym-354403"></a>

## FWaterWavesEditorToolkit::GetReferencerName

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 32 · function

```
FString FWaterWavesEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWaterWavesEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("FWaterWavesEditorToolkit")
```

<a id="sym-354404"></a>

## FWaterWavesEditorToolkit::ExtendToolbar

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 38 · prototype

```
void FWaterWavesEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0355.md#sym-354382)

<a id="sym-354405"></a>

## FWaterWavesEditorToolkit::FillToolbar

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 40 · prototype

```
void FWaterWavesEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder,const TSharedRef<FUICommandList> InToolkitCommands)
```

[Разбор связанной реализации](symbols-0355.md#sym-354383)

<a id="sym-354406"></a>

## FWaterWavesEditorToolkit::BindCommands

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 42 · prototype

```
void FWaterWavesEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0355.md#sym-354384)

<a id="sym-354407"></a>

## FWaterWavesEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 44 · prototype

```
void FWaterWavesEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0355.md#sym-354379)

<a id="sym-354408"></a>

## FWaterWavesEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 45 · prototype

```
void FWaterWavesEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0355.md#sym-354380)

<a id="sym-354409"></a>

## FWaterWavesEditorToolkit::SpawnTab_Viewport

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 48 · prototype

```
TSharedRef<SDockTab> FWaterWavesEditorToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0355.md#sym-354386)

Комментарий исходника

```
Tab spawners
```

<a id="sym-354410"></a>

## FWaterWavesEditorToolkit::SpawnTab_Properties

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 49 · prototype

```
TSharedRef<SDockTab> FWaterWavesEditorToolkit::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0355.md#sym-354385)

<a id="sym-354411"></a>

## FWaterWavesEditorToolkit::TogglePauseWaveTime

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 52 · prototype

```
void FWaterWavesEditorToolkit::TogglePauseWaveTime()
```

[Разбор связанной реализации](symbols-0355.md#sym-354388)

Комментарий исходника

```
Command actions
```

<a id="sym-354412"></a>

## FWaterWavesEditorToolkit::IsWaveTimePaused

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorToolkit.h, строка 53 · prototype

```
bool FWaterWavesEditorToolkit::IsWaveTimePaused() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354390)

<a id="sym-354413"></a>

## SWaterWavesEditorViewport::SWaterWavesEditorViewport

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 16 · function

```
SWaterWavesEditorViewport::SWaterWavesEditorViewport()
```

AST · строки 16–21

```
19 Объявляет — UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld AllowWaterSubsystemOnPreviewWorldScope(true);
20 Записывает в PreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
```

<a id="sym-354414"></a>

## SWaterWavesEditorViewport::Construct

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 23 · function

```
void SWaterWavesEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 23–53

```
25 Записывает в WaterWavesEditorToolkitPtr значение InArgs._WaterWavesEditorToolkit
27 Объявляет — TSharedPtr<FWaterWavesEditorToolkit> WaterWavesEditorToolkit = WaterWavesEditorToolkitPtr.Pin();
28 Вызывает check(WaterWavesEditorToolkitPtr.IsValid())
30 Объявляет — UWaterWavesAssetReference* WaterWavesAssetRef = WaterWavesEditorToolkit->GetWavesAssetRef();
32 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
34 Вызывает PreviewScene->SetFloorVisibility(false)
36 Записывает в CustomWaterBody значение CastChecked<AWaterBodyCustom>(PreviewScene->GetWorld()->SpawnActor(AWaterBodyCustom::StaticClass()))
37 Объявляет — UWaterBodyComponent* WaterBodyComponent = CustomWaterBody->GetWaterBodyComponent();
38 Вызывает check(WaterBodyComponent)
39 Вызывает WaterBodyComponent->SetWaterMeshOverride(GetDefault<UWaterEditorSettings>()->WaterBodyCustomDefaults.GetWaterMesh())
40 Вызывает WaterBodyComponent->SetWaterMaterial(GetDefault<UWaterEditorSettings>()->WaterBodyCustomDefaults.GetWaterMaterial())
42 Записывает в WaterBodyComponent->TargetWaveMaskDepth значение 1.f
45 Объявляет — UWaterSplineComponent* WaterSpline = CustomWaterBody->GetWaterSpline();
46 Вызывает check(WaterSpline)
48 Вызывает WaterSpline->ResetSpline({ FVector(0, 0, 0) })
49 Вызывает CustomWaterBody->SetWaterWaves(WaterWavesAssetRef)
50 Вызывает CustomWaterBody->SetActorScale3D(FVector(60, 60, 1))
52 Вызывает EditorViewportClient->MoveViewportCamera(FVector(-3000, 0, 2000), FRotator(-35.f, 0.f, 0.f))
```

<a id="sym-354415"></a>

## SWaterWavesEditorViewport::GetViewportWidget

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 55 · function

```
TSharedRef<SEditorViewport> SWaterWavesEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает SharedThis(this)
```

<a id="sym-354416"></a>

## SWaterWavesEditorViewport::GetExtenders

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 60 · function

```
TSharedPtr<FExtender> SWaterWavesEditorViewport::GetExtenders() const
```

AST · строки 60–64

```
62 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
63 Возвращает Result
```

<a id="sym-354417"></a>

## SWaterWavesEditorViewport::OnFloatingButtonClicked

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 66 · function

```
void SWaterWavesEditorViewport::OnFloatingButtonClicked()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-354418"></a>

## SWaterWavesEditorViewport::AddReferencedObjects

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 70 · function

```
void SWaterWavesEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CustomWaterBody. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Collector.AddReferencedObject(CustomWaterBody)
```

<a id="sym-354419"></a>

## SWaterWavesEditorViewport::MakeEditorViewportClient

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 75 · function

```
TSharedRef<FEditorViewportClient> SWaterWavesEditorViewport::MakeEditorViewportClient()
```

AST · строки 75–79

```
77 Записывает в EditorViewportClient значение MakeShareable(new FWaterWavesEditorViewportClient(PreviewScene.Get(), SharedThis(this)))
78 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-354420"></a>

## SWaterWavesEditorViewport::BuildViewportToolbar

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 81 · function

```
TSharedPtr<SWidget> SWaterWavesEditorViewport::BuildViewportToolbar()
```

AST · строки 81–148

```
84 Объявляет — const FName ViewportToolbarName = "WaterWavesEditor.ViewportToolbar";
86 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
88   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
92   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
96   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
101   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
102   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
105   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowLensControls()))
111   Объявляет — const FName ParentSubmenuName = "UnrealEd.ViewportToolbar.View";
113   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
115     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
119   Вызывает UToolMenus::Get()->RegisterMenu("WaterWavesEditor.ViewportToolbar.ViewModes", ParentSubmenuName)
122   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
125   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
126   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
127   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
131 Объявляет — FToolMenuContext ViewportToolbarContext;
133 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
137 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
141 Вызывает ContextObject->ExcludedShowMenuFlags.Add(FEngineShowFlags::SF_Grid)
143 Вызывает ViewportToolbarContext.AddObject(ContextObject)
147 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-354421"></a>

## SWaterWavesEditorViewport::CreatePreviewProfileController

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 150 · function

```
TSharedPtr<IPreviewProfileController> SWaterWavesEditorViewport::CreatePreviewProfileController()
```

AST · строки 150–153

```
152 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-354422"></a>

## SWaterWavesEditorViewport::SetShouldPauseWaveTime

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 155 · function

```
void SWaterWavesEditorViewport::SetShouldPauseWaveTime(bool bShouldFreeze)
```

AST · строки 155–160

```
157 Объявляет — UWaterSubsystem* WaterSubsystem = EditorViewportClient->GetWorld()->GetSubsystem<UWaterSubsystem>();
158 Вызывает check(WaterSubsystem != nullptr)
159 Вызывает WaterSubsystem->SetShouldPauseWaveTime(bShouldFreeze)
```

<a id="sym-354423"></a>

## FWaterWavesEditorViewportClient::FWaterWavesEditorViewportClient

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 165 · function

```
FWaterWavesEditorViewportClient::FWaterWavesEditorViewportClient(FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget)
```

AST · строки 165–171

```
166 Инициализирует — : FEditorViewportClient(nullptr, InPreviewScene, InEditorViewportWidget)
168 Записывает в bSetListenerPosition значение false
169 Вызывает SetRealtime(true)
170 Записывает в EngineShowFlags.Grid значение false
```

<a id="sym-354424"></a>

## FWaterWavesEditorViewportClient::Tick

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.cpp, строка 173 · function

```
void FWaterWavesEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 173–179

```
175 Вызывает Super::Tick(DeltaSeconds)
178 Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_All : LEVELTICK_TimeOnly, DeltaSeconds)
```

<a id="sym-354425"></a>

## SWaterWavesEditorViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 22 · function

```
SWaterWavesEditorViewport::SLATE_BEGIN_ARGS(SWaterWavesEditorViewport)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-354426"></a>

## SWaterWavesEditorViewport::SLATE_ARGUMENT

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 23 · prototype

```
SWaterWavesEditorViewport::SLATE_ARGUMENT(TWeakPtr<FWaterWavesEditorToolkit>,WaterWavesEditorToolkit)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-354427"></a>

## SWaterWavesEditorViewport::Construct

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 28 · prototype

```
void SWaterWavesEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0355.md#sym-354414)

<a id="sym-354428"></a>

## SWaterWavesEditorViewport::GetViewportWidget

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 31 · prototype

```
TSharedRef<SEditorViewport> SWaterWavesEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0355.md#sym-354415)

Комментарий исходника

```
~ ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-354429"></a>

## SWaterWavesEditorViewport::GetExtenders

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 32 · prototype

```
TSharedPtr<FExtender> SWaterWavesEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354416)

<a id="sym-354430"></a>

## SWaterWavesEditorViewport::OnFloatingButtonClicked

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 33 · prototype

```
void SWaterWavesEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0355.md#sym-354417)

<a id="sym-354431"></a>

## SWaterWavesEditorViewport::AddReferencedObjects

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 36 · prototype

```
void SWaterWavesEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0355.md#sym-354418)

Комментарий исходника

```
~ FGCObject Interface
```

<a id="sym-354432"></a>

## SWaterWavesEditorViewport::GetReferencerName

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 37 · function

```
FString SWaterWavesEditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SWaterWavesEditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("SWaterWavesEditorViewport")
```

<a id="sym-354433"></a>

## SWaterWavesEditorViewport::SetShouldPauseWaveTime

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 43 · prototype

```
void SWaterWavesEditorViewport::SetShouldPauseWaveTime(bool bShouldFreeze)
```

[Разбор связанной реализации](symbols-0355.md#sym-354422)

<a id="sym-354434"></a>

## SWaterWavesEditorViewport::MakeEditorViewportClient

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 46 · prototype

```
TSharedRef<FEditorViewportClient> SWaterWavesEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0355.md#sym-354419)

<a id="sym-354435"></a>

## SWaterWavesEditorViewport::BuildViewportToolbar

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 47 · prototype

```
TSharedPtr<SWidget> SWaterWavesEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0355.md#sym-354420)

<a id="sym-354436"></a>

## SWaterWavesEditorViewport::CreatePreviewProfileController

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 48 · prototype

```
TSharedPtr<IPreviewProfileController> SWaterWavesEditorViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0355.md#sym-354421)

<a id="sym-354437"></a>

## FWaterWavesEditorViewportClient::FWaterWavesEditorViewportClient

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 69 · prototype

```
FWaterWavesEditorViewportClient::FWaterWavesEditorViewportClient(FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0355.md#sym-354423)

<a id="sym-354438"></a>

## FWaterWavesEditorViewportClient::Tick

Plugins/Experimental/Water/Source/Editor/Private/WaterWavesEditorViewport.h, строка 72 · prototype

```
void FWaterWavesEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0355.md#sym-354424)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-354439"></a>

## UWaterZoneActorFactory::UWaterZoneActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterZoneActorFactory.cpp, строка 12 · function

```
UWaterZoneActorFactory::UWaterZoneActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в DisplayName значение LOCTEXT("WaterZoneActorDisplayName", "Water Zone")
16 Записывает в NewActorClass значение AWaterZone::StaticClass()
17 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-354440"></a>

## UWaterZoneActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterZoneActorFactory.cpp, строка 20 · function

```
void UWaterZoneActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 20–31

```
22 Вызывает Super::PostSpawnActor(Asset, NewActor)
24 Объявляет — AWaterZone* WaterZoneActor = CastChecked<AWaterZone>(NewActor);
26 Объявляет — const FWaterZoneActorDefaults& WaterZoneActorDefaults = GetDefault<UWaterEditorSettings>()->WaterZoneActorDefaults;
27 Записывает в WaterZoneActor->GetWaterMeshComponent()->FarDistanceMaterial значение WaterZoneActorDefaults.GetFarDistanceMaterial()
28 Записывает в WaterZoneActor->GetWaterMeshComponent()->FarDistanceMeshExtent значение WaterZoneActorDefaults.FarDistanceMeshExtent
30 Вызывает WaterZoneActor->SetRenderTargetResolution(WaterZoneActorDefaults.RenderTargetResolution)
```

<a id="sym-354441"></a>

## UWaterZoneActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterZoneActorFactory.h, строка 12 · prototype

```
void UWaterZoneActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354440)

<a id="sym-354442"></a>

## ACausticsGeneratorActor::EditorTick

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 27 · prototype

```
void ACausticsGeneratorActor::EditorTick(float DeltaSeconds)
```

Явное объявление · строки 27–27

```
27 Событие ACausticsGeneratorActor::EditorTick допускает переопределение в Blueprint. Нативная точка реализации — EditorTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353877)

<a id="sym-354443"></a>

## ACausticsGeneratorActor::ShouldTickIfViewportsOnly

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 29 · prototype

```
bool ACausticsGeneratorActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353878)

<a id="sym-354444"></a>

## ACausticsGeneratorActor::Tick

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 30 · prototype

```
void ACausticsGeneratorActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0354.md#sym-353876)

<a id="sym-354445"></a>

## ACausticsGeneratorActor::SetEditorTickEnabled

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 33 · function

```
void ACausticsGeneratorActor::SetEditorTickEnabled(bool bEnabled)
```

Выполняет присваивание EditorTickIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в EditorTickIsEnabled значение bEnabled
```

<a id="sym-354446"></a>

## ACausticsGeneratorActor::SpawnWaterPreviewGrid

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 39 · prototype

```
void ACausticsGeneratorActor::SpawnWaterPreviewGrid(UHierarchicalInstancedStaticMeshComponent * HISMC,float GridSize,int GridTiles)
```

[Разбор связанной реализации](symbols-0354.md#sym-353879)

<a id="sym-354447"></a>

## ACausticsGeneratorActor::SpawnCausticParticleGrid

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 42 · prototype

```
void ACausticsGeneratorActor::SpawnCausticParticleGrid(UHierarchicalInstancedStaticMeshComponent * HISMC,float GridSize,int GridTiles)
```

[Разбор связанной реализации](symbols-0354.md#sym-353880)

<a id="sym-354448"></a>

## ACausticsGeneratorActor::ACausticsGeneratorActor

Plugins/Experimental/Water/Source/Editor/Public/CausticsGeneratorActor.h, строка 44 · prototype

```
ACausticsGeneratorActor::ACausticsGeneratorActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0354.md#sym-353875)

<a id="sym-354449"></a>

## FWaterBodyActorDetailCustomization::MakeInstance

Plugins/Experimental/Water/Source/Editor/Public/WaterBodyActorDetailCustomization.h, строка 12 · function

```
TSharedRef<IDetailCustomization> FWaterBodyActorDetailCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FWaterBodyActorDetailCustomization>()
```

<a id="sym-354450"></a>

## FWaterBodyActorDetailCustomization::CustomizeDetails

Plugins/Experimental/Water/Source/Editor/Public/WaterBodyActorDetailCustomization.h, строка 17 · function

```
void FWaterBodyActorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–35

```
19 Вызывает DetailBuilder.EditCategory(TEXT("Water"), FText::GetEmpty(), ECategoryPriority::TypeSpecific)
20 Вызывает DetailBuilder.EditCategory(TEXT("Terrain"), FText::GetEmpty(), ECategoryPriority::TypeSpecific)
21 Вызывает DetailBuilder.HideCategory(TEXT("Spline"))
22 Вызывает DetailBuilder.HideCategory(TEXT("Editor"))
25 Вызывает DetailBuilder.HideProperty(TEXT("Wave Spectrum Settings"))
27 Если (IsWaveSupported(DetailBuilder.GetSelectedObjects()))
29   Вызывает DetailBuilder.EditCategory(TEXT("Wave"), FText::GetEmpty(), ECategoryPriority::TypeSpecific)
31 Иначе
33   Вызывает DetailBuilder.HideCategory(TEXT("Wave"))
```

<a id="sym-354451"></a>

## FWaterBodyActorDetailCustomization::IsWaveSupported

Plugins/Experimental/Water/Source/Editor/Public/WaterBodyActorDetailCustomization.h, строка 39 · function

```
bool FWaterBodyActorDetailCustomization::IsWaveSupported(const TArray<TWeakObjectPtr<UObject>> & SelectedObjects) const
```

AST · строки 39–57

```
41 Объявляет — bool bWaveSupported = true;
42 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
44   Если (AWaterBody* WaterBody = Cast<AWaterBody>(SelectedObject.Get()))
46     Если (UWaterBodyComponent* WaterBodyComponent = WaterBody->GetWaterBodyComponent())
48       Если (!WaterBodyComponent->IsWaveSupported())
50         Записывает в bWaveSupported значение false
51         Выходит из ближайшего цикла или switch — break;
56 Возвращает bWaveSupported
```

<a id="sym-354452"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWaterEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-354453"></a>

## FWaterEditorModule::StartupModule

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 27 · prototype

```
void FWaterEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0355.md#sym-354083)

<a id="sym-354454"></a>

## FWaterEditorModule::ShutdownModule

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 29 · prototype

```
void FWaterEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0355.md#sym-354085)

<a id="sym-354455"></a>

## FWaterEditorModule::GetAssetCategory

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 31 · function

```
EAssetTypeCategories::Type FWaterEditorModule::GetAssetCategory()
```

AST · строки 31–31

```
31 Возвращает WaterAssetCategory
```

<a id="sym-354456"></a>

## FWaterEditorModule::CreateWaterWaveAssetEditor

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 33 · prototype

```
TSharedRef<FWaterWavesEditorToolkit> FWaterEditorModule::CreateWaterWaveAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * WavesAsset)
```

[Разбор связанной реализации](symbols-0355.md#sym-354086)

<a id="sym-354457"></a>

## FWaterEditorModule::RegisterComponentVisualizer

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 36 · prototype

```
void FWaterEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

[Разбор связанной реализации](symbols-0355.md#sym-354087)

<a id="sym-354458"></a>

## FWaterEditorModule::OnLevelActorAddedToWorld

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 38 · prototype

```
void FWaterEditorModule::OnLevelActorAddedToWorld(AActor * Actor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354088)

<a id="sym-354459"></a>

## FWaterEditorModule::CheckForWaterCollisionProfile

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 40 · prototype

```
void FWaterEditorModule::CheckForWaterCollisionProfile()
```

[Разбор связанной реализации](symbols-0355.md#sym-354090)

<a id="sym-354460"></a>

## FWaterEditorModule::AddWaterCollisionProfile

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorModule.h, строка 42 · prototype

```
void FWaterEditorModule::AddWaterCollisionProfile()
```

[Разбор связанной реализации](symbols-0355.md#sym-354091)

<a id="sym-354461"></a>

## FWaterBrushActorDefaults::FWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 29 · prototype

```
UE_API FWaterBrushActorDefaults::FWaterBrushActorDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354093)

<a id="sym-354462"></a>

## FWaterZoneActorDefaults::FWaterZoneActorDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 46 · prototype

```
UE_API FWaterZoneActorDefaults::FWaterZoneActorDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354094)

<a id="sym-354463"></a>

## FWaterZoneActorDefaults::GetFarDistanceMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 48 · prototype

```
UE_API UMaterialInterface * FWaterZoneActorDefaults::GetFarDistanceMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354095)

<a id="sym-354464"></a>

## FWaterBodyDefaults::FWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 70 · prototype

```
UE_API FWaterBodyDefaults::FWaterBodyDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354096)

<a id="sym-354465"></a>

## FWaterBodyDefaults::GetWaterMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 76 · prototype

```
UE_API UMaterialInterface * FWaterBodyDefaults::GetWaterMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354097)

<a id="sym-354466"></a>

## FWaterBodyDefaults::GetWaterMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 77 · function

```
FSoftObjectPath FWaterBodyDefaults::GetWaterMaterialPath() const
```

Возвращает результат WaterMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает WaterMaterial.ToSoftObjectPath()
```

<a id="sym-354467"></a>

## FWaterBodyDefaults::GetWaterStaticMeshMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 79 · prototype

```
UE_API UMaterialInterface * FWaterBodyDefaults::GetWaterStaticMeshMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354098)

<a id="sym-354468"></a>

## FWaterBodyDefaults::GetWaterStaticMeshMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 80 · function

```
FSoftObjectPath FWaterBodyDefaults::GetWaterStaticMeshMaterialPath() const
```

Возвращает результат WaterStaticMeshMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает WaterStaticMeshMaterial.ToSoftObjectPath()
```

<a id="sym-354469"></a>

## FWaterBodyDefaults::GetWaterHLODMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 82 · prototype

```
UE_API UMaterialInterface * FWaterBodyDefaults::GetWaterHLODMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354099)

<a id="sym-354470"></a>

## FWaterBodyDefaults::GetWaterHLODMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 83 · function

```
FSoftObjectPath FWaterBodyDefaults::GetWaterHLODMaterialPath() const
```

Возвращает результат WaterHLODMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает WaterHLODMaterial.ToSoftObjectPath()
```

<a id="sym-354471"></a>

## FWaterBodyDefaults::GetUnderwaterPostProcessMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 85 · prototype

```
UE_API UMaterialInterface * FWaterBodyDefaults::GetUnderwaterPostProcessMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354100)

<a id="sym-354472"></a>

## FWaterBodyDefaults::GetUnderwaterPostProcessMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 86 · function

```
FSoftObjectPath FWaterBodyDefaults::GetUnderwaterPostProcessMaterialPath() const
```

Возвращает результат UnderwaterPostProcessMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает UnderwaterPostProcessMaterial.ToSoftObjectPath()
```

<a id="sym-354473"></a>

## FWaterBodyRiverDefaults::FWaterBodyRiverDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 107 · prototype

```
UE_API FWaterBodyRiverDefaults::FWaterBodyRiverDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354101)

<a id="sym-354474"></a>

## FWaterBodyRiverDefaults::GetRiverToOceanTransitionMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 112 · prototype

```
UE_API UMaterialInterface * FWaterBodyRiverDefaults::GetRiverToOceanTransitionMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354102)

<a id="sym-354475"></a>

## FWaterBodyRiverDefaults::GetRiverToOceanTransitionTransitionMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 113 · function

```
FSoftObjectPath FWaterBodyRiverDefaults::GetRiverToOceanTransitionTransitionMaterialPath() const
```

Возвращает результат RiverToOceanTransitionMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает RiverToOceanTransitionMaterial.ToSoftObjectPath()
```

<a id="sym-354476"></a>

## FWaterBodyRiverDefaults::GetRiverToLakeTransitionMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 115 · prototype

```
UE_API UMaterialInterface * FWaterBodyRiverDefaults::GetRiverToLakeTransitionMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354103)

<a id="sym-354477"></a>

## FWaterBodyRiverDefaults::GetRiverToLakeTransitionTransitionMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 116 · function

```
FSoftObjectPath FWaterBodyRiverDefaults::GetRiverToLakeTransitionTransitionMaterialPath() const
```

Возвращает результат RiverToLakeTransitionMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает RiverToLakeTransitionMaterial.ToSoftObjectPath()
```

<a id="sym-354478"></a>

## FWaterBodyLakeDefaults::FWaterBodyLakeDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 132 · prototype

```
UE_API FWaterBodyLakeDefaults::FWaterBodyLakeDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354104)

<a id="sym-354479"></a>

## FWaterBodyOceanDefaults::FWaterBodyOceanDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 147 · prototype

```
UE_API FWaterBodyOceanDefaults::FWaterBodyOceanDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354105)

<a id="sym-354480"></a>

## FWaterBodyCustomDefaults::FWaterBodyCustomDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 162 · prototype

```
UE_API FWaterBodyCustomDefaults::FWaterBodyCustomDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354106)

<a id="sym-354481"></a>

## FWaterBodyCustomDefaults::GetWaterMesh

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 164 · prototype

```
UE_API UStaticMesh * FWaterBodyCustomDefaults::GetWaterMesh() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354107)

<a id="sym-354482"></a>

## FWaterBodyCustomDefaults::GetWaterMeshPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 165 · function

```
FSoftObjectPath FWaterBodyCustomDefaults::GetWaterMeshPath() const
```

Возвращает результат WaterMesh.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает WaterMesh.ToSoftObjectPath()
```

<a id="sym-354483"></a>

## FWaterBodyIslandDefaults::FWaterBodyIslandDefaults

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 178 · prototype

```
UE_API FWaterBodyIslandDefaults::FWaterBodyIslandDefaults()
```

[Разбор связанной реализации](symbols-0355.md#sym-354108)

<a id="sym-354484"></a>

## UWaterEditorSettings::UWaterEditorSettings

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 194 · prototype

```
UWaterEditorSettings::UWaterEditorSettings()
```

[Разбор связанной реализации](symbols-0355.md#sym-354109)

<a id="sym-354485"></a>

## UWaterEditorSettings::GetCategoryName

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 196 · function

```
FName UWaterEditorSettings::GetCategoryName() const
```

AST · строки 196–196

```
196 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-354486"></a>

## UWaterEditorSettings::GetWaterZoneClass

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 198 · prototype

```
TSubclassOf<AWaterZone> UWaterEditorSettings::GetWaterZoneClass() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354110)

<a id="sym-354487"></a>

## UWaterEditorSettings::GetWaterZoneClassPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 199 · function

```
FSoftClassPath UWaterEditorSettings::GetWaterZoneClassPath() const
```

AST · строки 199–199

```
199 Возвращает WaterZoneClassPath
```

<a id="sym-354488"></a>

## UWaterEditorSettings::GetWaterManagerClass

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 201 · prototype

```
TSubclassOf<AWaterLandscapeBrush> UWaterEditorSettings::GetWaterManagerClass() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354111)

<a id="sym-354489"></a>

## UWaterEditorSettings::GetWaterManagerClassPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 202 · function

```
FSoftClassPath UWaterEditorSettings::GetWaterManagerClassPath() const
```

AST · строки 202–202

```
202 Возвращает WaterManagerClassPath
```

<a id="sym-354490"></a>

## UWaterEditorSettings::GetDefaultBrushAngleFalloffMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 204 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushAngleFalloffMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354112)

<a id="sym-354491"></a>

## UWaterEditorSettings::GetDefaultBrushAngleFalloffMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 205 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultBrushAngleFalloffMaterialPath() const
```

Возвращает результат DefaultBrushAngleFalloffMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает DefaultBrushAngleFalloffMaterial.ToSoftObjectPath()
```

<a id="sym-354492"></a>

## UWaterEditorSettings::GetDefaultBrushIslandFalloffMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 207 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushIslandFalloffMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354113)

<a id="sym-354493"></a>

## UWaterEditorSettings::GetDefaultBrushIslandFalloffMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 208 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultBrushIslandFalloffMaterialPath() const
```

Возвращает результат DefaultBrushIslandFalloffMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает DefaultBrushIslandFalloffMaterial.ToSoftObjectPath()
```

<a id="sym-354494"></a>

## UWaterEditorSettings::GetDefaultBrushWidthFalloffMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 210 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushWidthFalloffMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354114)

<a id="sym-354495"></a>

## UWaterEditorSettings::GetDefaultBrushWidthFalloffMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 211 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultBrushWidthFalloffMaterialPath() const
```

Возвращает результат DefaultBrushWidthFalloffMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает DefaultBrushWidthFalloffMaterial.ToSoftObjectPath()
```

<a id="sym-354496"></a>

## UWaterEditorSettings::GetDefaultBrushWeightmapMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 213 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBrushWeightmapMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354115)

<a id="sym-354497"></a>

## UWaterEditorSettings::GetDefaultBrushWeightmapMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 214 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultBrushWeightmapMaterialPath() const
```

Возвращает результат DefaultBrushWeightmapMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает DefaultBrushWeightmapMaterial.ToSoftObjectPath()
```

<a id="sym-354498"></a>

## UWaterEditorSettings::GetDefaultCacheDistanceFieldCacheMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 216 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultCacheDistanceFieldCacheMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354116)

<a id="sym-354499"></a>

## UWaterEditorSettings::GetDefaultCacheDistanceFieldCacheMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 217 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultCacheDistanceFieldCacheMaterialPath() const
```

Возвращает результат DefaultCacheDistanceFieldCacheMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает DefaultCacheDistanceFieldCacheMaterial.ToSoftObjectPath()
```

<a id="sym-354500"></a>

## UWaterEditorSettings::GetDefaultCompositeWaterBodyTextureMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 219 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultCompositeWaterBodyTextureMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354117)

<a id="sym-354501"></a>

## UWaterEditorSettings::GetDefaultCompositeWaterBodyTextureMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 220 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultCompositeWaterBodyTextureMaterialPath() const
```

Возвращает результат DefaultCompositeWaterBodyTextureMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает DefaultCompositeWaterBodyTextureMaterial.ToSoftObjectPath()
```

<a id="sym-354502"></a>

## UWaterEditorSettings::GetDefaultJumpFloodStepMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 222 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultJumpFloodStepMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354118)

<a id="sym-354503"></a>

## UWaterEditorSettings::GetDefaultJumpFloodStepMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 223 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultJumpFloodStepMaterialPath() const
```

Возвращает результат DefaultJumpFloodStepMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает DefaultJumpFloodStepMaterial.ToSoftObjectPath()
```

<a id="sym-354504"></a>

## UWaterEditorSettings::GetDefaultBlurEdgesMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 225 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultBlurEdgesMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354119)

<a id="sym-354505"></a>

## UWaterEditorSettings::GetDefaultBlurEdgesMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 226 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultBlurEdgesMaterialPath() const
```

Возвращает результат DefaultBlurEdgesMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает DefaultBlurEdgesMaterial.ToSoftObjectPath()
```

<a id="sym-354506"></a>

## UWaterEditorSettings::GetDefaultFindEdgesMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 228 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultFindEdgesMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354120)

<a id="sym-354507"></a>

## UWaterEditorSettings::GetDefaultFindEdgesMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 229 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultFindEdgesMaterialPath() const
```

Возвращает результат DefaultFindEdgesMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает DefaultFindEdgesMaterial.ToSoftObjectPath()
```

<a id="sym-354508"></a>

## UWaterEditorSettings::GetDefaultDrawCanvasMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 231 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultDrawCanvasMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354121)

<a id="sym-354509"></a>

## UWaterEditorSettings::GetDefaultDrawCanvasMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 232 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultDrawCanvasMaterialPath() const
```

Возвращает результат DefaultDrawCanvasMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает DefaultDrawCanvasMaterial.ToSoftObjectPath()
```

<a id="sym-354510"></a>

## UWaterEditorSettings::GetDefaultRenderRiverSplineDepthsMaterial

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 234 · prototype

```
UMaterialInterface * UWaterEditorSettings::GetDefaultRenderRiverSplineDepthsMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354122)

<a id="sym-354511"></a>

## UWaterEditorSettings::GetDefaultRenderRiverSplineDepthsMaterialPath

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 235 · function

```
FSoftObjectPath UWaterEditorSettings::GetDefaultRenderRiverSplineDepthsMaterialPath() const
```

Возвращает результат DefaultRenderRiverSplineDepthsMaterial.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает DefaultRenderRiverSplineDepthsMaterial.ToSoftObjectPath()
```

<a id="sym-354512"></a>

## UWaterEditorSettings::GetShouldUpdateWaterMeshDuringInteractiveChanges

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSettings.h, строка 237 · function

```
bool UWaterEditorSettings::GetShouldUpdateWaterMeshDuringInteractiveChanges() const
```

AST · строки 237–237

```
237 Возвращает bUpdateWaterMeshDuringInteractiveChanges
```

<a id="sym-354513"></a>

## UWaterEditorSubsystem::UWaterEditorSubsystem

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 22 · prototype

```
UWaterEditorSubsystem::UWaterEditorSubsystem()
```

[Разбор связанной реализации](symbols-0355.md#sym-354124)

<a id="sym-354514"></a>

## UWaterEditorSubsystem::Initialize

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 24 · prototype

```
void UWaterEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0355.md#sym-354126)

<a id="sym-354515"></a>

## UWaterEditorSubsystem::Deinitialize

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 25 · prototype

```
void UWaterEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0355.md#sym-354127)

<a id="sym-354516"></a>

## UWaterEditorSubsystem::GetLandscapeMaterialParameterCollection

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 27 · function

```
UMaterialParameterCollection * UWaterEditorSubsystem::GetLandscapeMaterialParameterCollection() const
```

AST · строки 27–27

```
27 Возвращает LandscapeMaterialParameterCollection
```

<a id="sym-354517"></a>

## UWaterEditorSubsystem::RegisterWaterActorSprite

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 30 · prototype

```
void UWaterEditorSubsystem::RegisterWaterActorSprite(UClass * InClass,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0355.md#sym-354128)

Комментарий исходника

```
~ Begin IWaterEditorServices interface
```

<a id="sym-354518"></a>

## UWaterEditorSubsystem::GetWaterActorSprite

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 31 · prototype

```
UTexture2D * UWaterEditorSubsystem::GetWaterActorSprite(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354129)

<a id="sym-354519"></a>

## UWaterEditorSubsystem::GetErrorSprite

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 32 · function

```
UTexture2D * UWaterEditorSubsystem::GetErrorSprite() const
```

AST · строки 32–32

```
32 Возвращает ErrorSprite
```

<a id="sym-354520"></a>

## UWaterEditorSubsystem::TryMarkPackageAsModified

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 34 · prototype

```
bool UWaterEditorSubsystem::TryMarkPackageAsModified(UPackage * ModifiedPackage)
```

[Разбор связанной реализации](symbols-0355.md#sym-354134)

<a id="sym-354521"></a>

## UWaterEditorSubsystem::HasAnyModifiedPackages

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 35 · prototype

```
bool UWaterEditorSubsystem::HasAnyModifiedPackages() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354135)

<a id="sym-354522"></a>

## UWaterEditorSubsystem::ForEachModifiedPackage

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 36 · prototype

```
void UWaterEditorSubsystem::ForEachModifiedPackage(const TFunctionRef<bool (UPackage *)> & Func) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354137)

<a id="sym-354523"></a>

## UWaterEditorSubsystem::ClearModifiedPackages

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 37 · prototype

```
void UWaterEditorSubsystem::ClearModifiedPackages()
```

[Разбор связанной реализации](symbols-0355.md#sym-354138)

<a id="sym-354524"></a>

## UWaterEditorSubsystem::DirtyAllModifiedPackages

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 38 · prototype

```
void UWaterEditorSubsystem::DirtyAllModifiedPackages()
```

[Разбор связанной реализации](symbols-0355.md#sym-354139)

<a id="sym-354525"></a>

## UWaterEditorSubsystem::GetShouldUpdateWaterMeshDuringInteractiveChanges

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 40 · prototype

```
bool UWaterEditorSubsystem::GetShouldUpdateWaterMeshDuringInteractiveChanges() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354141)

<a id="sym-354526"></a>

## UWaterEditorSubsystem::GetEditorWorld

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 44 · prototype

```
UWorld * UWaterEditorSubsystem::GetEditorWorld() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354130)

<a id="sym-354527"></a>

## UWaterEditorSubsystem::UpdateModifiedPackagesMessage

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 46 · prototype

```
void UWaterEditorSubsystem::UpdateModifiedPackagesMessage()
```

[Разбор связанной реализации](symbols-0355.md#sym-354131)

<a id="sym-354528"></a>

## UWaterEditorSubsystem::OnPackageDirtied

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 48 · prototype

```
void UWaterEditorSubsystem::OnPackageDirtied(UPackage * Package)
```

[Разбор связанной реализации](symbols-0355.md#sym-354132)

<a id="sym-354529"></a>

## UWaterEditorSubsystem::OnMapChanged

Plugins/Experimental/Water/Source/Editor/Public/WaterEditorSubsystem.h, строка 49 · prototype

```
void UWaterEditorSubsystem::OnMapChanged(UWorld * InWorld,EMapChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0355.md#sym-354133)

<a id="sym-354530"></a>

## UBakedShallowWaterSimulationComponent::UBakedShallowWaterSimulationComponent

Plugins/Experimental/Water/Source/Runtime/Private/BakedShallowWaterSimulationComponent.cpp, строка 9 · function

```
UBakedShallowWaterSimulationComponent::UBakedShallowWaterSimulationComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-354531"></a>

## UShallowWaterSimulationDataBase::SampleShallowWaterSimulationAtIndex

Plugins/Experimental/Water/Source/Runtime/Private/BakedShallowWaterSimulationComponent.cpp, строка 13 · function

```
void UShallowWaterSimulationDataBase::SampleShallowWaterSimulationAtIndex(const FVector2D & QueryFloatIndex,FVector & OutWaterVelocity,float & OutWaterHeight,float & OutWaterDepth) const
```

AST · строки 13–40

```
15 Записывает в OutWaterHeight значение 0
16 Записывает в OutWaterDepth значение 0
17 Записывает в OutWaterVelocity значение FVector(0, 0, 0)
19 Если (QueryFloatIndex.X > 0 && QueryFloatIndex.X < NumCells.X - 1 && QueryFloatIndex.Y > 0 && QueryFloatIndex.Y < NumCells.Y - 1)
21   Вызывает check(GetTotalNumCells() == NumCells.X * NumCells.Y)
23   Объявляет — const FIntVector2 BaseIndex = FIntVector2(QueryFloatIndex.X, QueryFloatIndex.Y);
24   Объявляет — const FVector2D LerpValue = QueryFloatIndex - FVector2D(BaseIndex.X, BaseIndex.Y);
26   Объявляет — const FVector4 Sample00 = QueryLowLevelGridAtIndex(BaseIndex);
27   Объявляет — const FVector4 Sample10 = QueryLowLevelGridAtIndex(BaseIndex + FIntVector2(1, 0));
28   Объявляет — const FVector4 Sample01 = QueryLowLevelGridAtIndex(BaseIndex + FIntVector2(0, 1));
29   Объявляет — const FVector4 Sample11 = QueryLowLevelGridAtIndex(BaseIndex + FIntVector2(1, 1));
31   Объявляет — const FVector4 Sample0 = Sample00 * (1. - LerpValue.X) + Sample10 * (LerpValue.X);
32   Объявляет — const FVector4 Sample1 = Sample01 * (1. - LerpValue.X) + Sample11 * (LerpValue.X);
34   Объявляет — const FVector4 Sample = Sample0 * (1. - LerpValue.Y) + Sample1 * (LerpValue.Y);
36   Записывает в OutWaterHeight значение Sample.X + Position.Z
37   Записывает в OutWaterDepth значение Sample.Y
38   Записывает в OutWaterVelocity значение FVector(Sample.Z, Sample.W, 0)
```

<a id="sym-354532"></a>

## UShallowWaterSimulationDataBase::QueryShallowWaterSimulationAtIndex

Plugins/Experimental/Water/Source/Runtime/Private/BakedShallowWaterSimulationComponent.cpp, строка 42 · function

```
void UShallowWaterSimulationDataBase::QueryShallowWaterSimulationAtIndex(const FIntVector2 & QueryIndex,FVector & OutWaterVelocity,float & OutWaterHeight,float & OutWaterDepth) const
```

AST · строки 42–58

```
44 Записывает в OutWaterHeight значение 0
45 Записывает в OutWaterDepth значение 0
46 Записывает в OutWaterVelocity значение FVector(0,0,0)
48 Если (QueryIndex.X >= 0 && QueryIndex.X < NumCells.X && QueryIndex.Y >= 0 && QueryIndex.Y < NumCells.Y)
50   Вызывает check(GetTotalNumCells() == NumCells.X * NumCells.Y)
52   Объявляет — const FVector4 Sample = QueryLowLevelGridAtIndex(QueryIndex);
54   Записывает в OutWaterHeight значение Sample.X + Position.Z
55   Записывает в OutWaterDepth значение Sample.Y
56   Записывает в OutWaterVelocity значение FVector(Sample.Z, Sample.W, 0)
```

<a id="sym-354533"></a>

## UShallowWaterSimulationDataBase::ComputeShallowWaterSimulationNormalAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/BakedShallowWaterSimulationComponent.cpp, строка 60 · function

```
FVector UShallowWaterSimulationDataBase::ComputeShallowWaterSimulationNormalAtPosition(const FVector & QueryPos) const
```

AST · строки 60–98

```
62 Объявляет — const FVector2D FloatIndexPos = WorldToFloatIndex(QueryPos);
64 Объявляет — float HRight;
65 Объявляет — float HUp;
66 Объявляет — float H;
68 Объявляет — float Depth;
69 Объявляет — float DepthRight;
70 Объявляет — float DepthUp;
72 Объявляет — FVector VelocityIGNORE;
74 Объявляет — FVector Normal(0, 0, 1);
76 Вызывает SampleShallowWaterSimulationAtIndex(FloatIndexPos + FVector2D::ZeroVector, VelocityIGNORE, H, Depth)
77 Вызывает SampleShallowWaterSimulationAtIndex(FloatIndexPos + FVector2D(1,0), VelocityIGNORE, HRight, DepthRight)
78 Вызывает SampleShallowWaterSimulationAtIndex(FloatIndexPos + FVector2D(0, 1), VelocityIGNORE, HUp, DepthUp)
80 Объявляет — FVector WorldPos = FloatIndexToWorld(FloatIndexPos + FVector2D::ZeroVector);
81 Объявляет — FVector WorldPosRight = FloatIndexToWorld(FloatIndexPos + FVector2D(1, 0));
82 Объявляет — FVector WorldPosUp = FloatIndexToWorld(FloatIndexPos + FVector2D(0, 1));
84 Обновляет WorldPos.Z операцией += с H
85 Обновляет WorldPosRight.Z операцией += с HRight
86 Обновляет WorldPosUp.Z операцией += с HUp
88 Объявляет — const FVector CrossProd = (WorldPosRight - WorldPos).Cross(WorldPosUp - WorldPos);
89 Объявляет — const float CrossProdLength = CrossProd.Length();
92 Если (CrossProdLength > SMALL_NUMBER)
94   Записывает в Normal значение CrossProd / CrossProdLength
97 Возвращает Normal
```

<a id="sym-354534"></a>

## UBakedShallowWaterSimulationComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/BakedShallowWaterSimulationComponent.cpp, строка 100 · function

```
void UBakedShallowWaterSimulationComponent::PostLoad()
```

AST · строки 100–126

```
102 Вызывает Super::PostLoad()
104 Ветка препроцессора — #if WITH_EDITORONLY_DATA
105   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::MigrateShallowWaterSimulationToUObject)
108     Если (BakedSimulationData == nullptr && SimulationData_DEPRECATED.IsValid())
110       Записывает в BakedSimulationData значение NewObject<UShallowWaterSimulationData>(this)
112       Объявляет — UShallowWaterSimulationData *BakedSimulationDataDerived = Cast<UShallowWaterSimulationData>(BakedSimulationData);
114       Записывает в BakedSimulationDataDerived->ArrayValues значение MoveTemp(SimulationData_DEPRECATED.ArrayValues)
115       Записывает в BakedSimulationDataDerived->NumCells значение SimulationData_DEPRECATED.NumCells
116       Записывает в BakedSimulationDataDerived->Position значение SimulationData_DEPRECATED.Position
117       Записывает в BakedSimulationDataDerived->Size значение SimulationData_DEPRECATED.Size
118       Записывает в BakedSimulationDataDerived->BakedTexture значение SimulationData_DEPRECATED.BakedTexture
120       Записывает в SimulationData_DEPRECATED значение FShallowWaterSimulationGrid_DEPRECATED()
122       Вызывает UE_LOGF(LogWater, Warning, "Water simulation data was stored in deprecated format.  Converted to new format.  Recommended resave.")
```

<a id="sym-354535"></a>

## UBuoyancyComponent::UBuoyancyComponent

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 47 · function

```
UBuoyancyComponent::UBuoyancyComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–63

```
48 Инициализирует — : Super(ObjectInitializer) , SimulatingComponent(nullptr) , PontoonConfiguration(0) , VelocityPontoonIndex(0) , bIsOverlappingWaterBody(false) , bCanBeActive(true) , bIsInWaterBody(false) , bUseAsyncPath(true)
57 Записывает в PrimaryComponentTick.bCanEverTick значение true
58 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
59 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
61 Записывает в CurAsyncInput значение nullptr
62 Записывает в CurAsyncOutput значение nullptr
```

<a id="sym-354536"></a>

## UBuoyancyComponent::BeginPlay

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 65 · function

```
void UBuoyancyComponent::BeginPlay()
```

AST · строки 65–98

```
67 Вызывает Super::BeginPlay()
68 Если (AActor* Owner = GetOwner())
70   Записывает в SimulatingComponent значение Cast<UPrimitiveComponent>(Owner->GetRootComponent())
72 Если (SimulatingComponent)
74   Перебор — for (FSphericalPontoon& Pontoon : BuoyancyData.Pontoons)
76     Если (Pontoon.CenterSocket != NAME_None && SimulatingComponent->DoesSocketExist(Pontoon.CenterSocket))
78       Записывает в Pontoon.bUseCenterSocket значение true
79       Записывает в Pontoon.SocketTransform значение SimulatingComponent->GetSocketTransform(Pontoon.CenterSocket, RTS_Actor)
82   Вызывает SetupWaterBodyOverlaps()
86 Вызывает FinalizeAuxData()
88 Если (UWorld* World = GetWorld())
90   Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(World))
92     Если (ABuoyancyManager* Manager = WaterSubsystem->GetBuoyancyManager())
94       Вызывает Manager->Register(this)
```

<a id="sym-354537"></a>

## UBuoyancyComponent::EndPlay

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 100 · function

```
void UBuoyancyComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 100–113

```
102 Если (UWorld* World = GetWorld())
104   Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(World))
106     Если (ABuoyancyManager* Manager = WaterSubsystem->GetBuoyancyManager())
108       Вызывает Manager->Unregister(this)
112 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-354538"></a>

## UBuoyancyComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 115 · function

```
void UBuoyancyComponent::PostLoad()
```

AST · строки 115–127

```
117 Вызывает Super::PostLoad()
119 Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::UpdateBuoyancyComponentPontoonsData)
121   Если (Pontoons_DEPRECATED.Num())
123     Записывает в BuoyancyData.Pontoons значение Pontoons_DEPRECATED
125   Вызывает Pontoons_DEPRECATED.Empty()
```

<a id="sym-354539"></a>

## UBuoyancyComponent::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 129 · function

```
void UBuoyancyComponent::Serialize(FArchive & Ar)
```

AST · строки 129–134

```
131 Вызывает Super::Serialize(Ar)
133 Вызывает Ar.UsingCustomVersion(FWaterCustomVersion::GUID)
```

<a id="sym-354540"></a>

## ToKmh

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 136 · function

```
const float ToKmh(float SpeedCms)
```

AST · строки 136–139

```
138 Возвращает SpeedCms * 0.036f
```

<a id="sym-354541"></a>

## UBuoyancyComponent::Update

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 141 · function

```
void UBuoyancyComponent::Update(float DeltaTime)
```

AST · строки 141–210

```
143 Если (!SimulatingComponent)
145   Завершает вызов без значения
148 Вызывает UpdatePontoonCoefficients()
150 Если (const FBuoyancyComponentBaseAsyncOutput* Output = static_cast<FBuoyancyComponentBaseAsyncOutput*>(CurAsyncOutput))
152   Если (Output->bValid)
154     Объявляет — const FBuoyancySimOutput& SimOut = Output->SimOutput;
155     Записывает в bIsInWaterBody значение SimOut.bIsInWaterBody
158     Объявляет — int32 PontoonsNum = FMath::Min(BuoyancyData.Pontoons.Num(), Output->AuxData.Pontoons.Num());
159     Цикл — for (int32 i = 0; i < PontoonsNum; ++i)
161       Вызывает BuoyancyData.Pontoons[i].CopyDataFromPT(Output->AuxData.Pontoons[i])
166 Если (CurAsyncInput)
168   Если (const FBodyInstance* BodyInstance = SimulatingComponent->GetBodyInstance())
170     Если (auto Handle = BodyInstance->GetPhysicsActor())
172       Записывает в CurAsyncInput->Proxy значение Handle
176   Объявляет — FBuoyancyComponentBaseAsyncInput* BuoyancyInputState = static_cast<FBuoyancyComponentBaseAsyncInput*>(CurAsyncInput);
178   Записывает в BuoyancyInputState->WaterBodyComponents значение GetCurrentWaterBodyComponents()
179   Записывает в BuoyancyInputState->Pontoons значение BuoyancyData.Pontoons
180   Объявляет — bool bSetSmoothedTime = false;
181   Перебор — for (UWaterBodyComponent* WaterBody : GetCurrentWaterBodyComponents())
183     Если (WaterBody && WaterBody->HasWaves())
185       Записывает в BuoyancyInputState->SmoothedWorldTimeSeconds значение WaterBody->GetWaveReferenceTime()
186       Записывает в bSetSmoothedTime значение true
187       Выходит из ближайшего цикла или switch — break;
190   Если (!bSetSmoothedTime)
192     Записывает в BuoyancyInputState->SmoothedWorldTimeSeconds значение GetWorld()->GetTimeSeconds()
196 Если (!IsUsingAsyncPath())
198   Объявляет — const FVector PhysicsVelocity = SimulatingComponent->GetComponentVelocity();
200   Объявляет — const FVector ForwardDir = SimulatingComponent->GetForwardVector();
201   Объявляет — const FVector RightDir = SimulatingComponent->GetRightVector();
203   Объявляет — const float ForwardSpeed = FVector::DotProduct(ForwardDir, PhysicsVelocity);
204   Объявляет — const float ForwardSpeedKmh = ToKmh(ForwardSpeed);
206   Объявляет — const float RightSpeed = FVector::DotProduct(RightDir, PhysicsVelocity);
207   Объявляет — const float RightSpeedKmh = ToKmh(RightSpeed);
208   Вызывает ApplyForces(DeltaTime, PhysicsVelocity, ForwardSpeed, ForwardSpeedKmh, SimulatingComponent)
```

<a id="sym-354542"></a>

## UBuoyancyComponent::ApplyForces

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 212 · function

```
void UBuoyancyComponent::ApplyForces(float DeltaTime,FVector LinearVelocity,float ForwardSpeed,float ForwardSpeedKmh,UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 212–244

```
214 Если (IsUsingAsyncPath())
216   Завершает вызов без значения
219 Объявляет — const int32 NumPontoonsInWater = UpdatePontoons(DeltaTime, ForwardSpeed, ForwardSpeedKmh, SimulatingComponent);
220 Записывает в bIsInWaterBody значение NumPontoonsInWater > 0
222 Если (SimulatingComponent->IsSimulatingPhysics())
224   Объявляет — const ECollisionEnabled::Type Collision = SimulatingComponent->GetCollisionEnabled();
225   Если (Collision == ECollisionEnabled::QueryAndPhysics || Collision == ECollisionEnabled::PhysicsOnly)
227     Вызывает ApplyBuoyancy(SimulatingComponent)
229     Объявляет — FVector TotalForce = FVector::ZeroVector;
230     Объявляет — FVector TotalTorque = FVector::ZeroVector;
232     Обновляет TotalForce операцией += с ComputeWaterForce(DeltaTime, LinearVelocity)
234     Если (BuoyancyData.bApplyDragForcesInWater)
236       Обновляет TotalForce операцией += с ComputeLinearDragForce(LinearVelocity)
237       Обновляет TotalTorque операцией += с ComputeAngularDragTorque(SimulatingComponent->GetPhysicsAngularVelocityInDegrees())
240     Вызывает SimulatingComponent->AddForce(TotalForce, NAME_None, /*bAccelChange=*/true)
241     Вызывает SimulatingComponent->AddTorqueInDegrees(TotalTorque, NAME_None, /*bAccelChange=*/true)
```

<a id="sym-354543"></a>

## UBuoyancyComponent::TickComponent

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 246 · function

```
void UBuoyancyComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 246–250

```
248 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
249 Вызывает Update(DeltaTime)
```

<a id="sym-354544"></a>

## UBuoyancyComponent::GetResourceSizeEx

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 252 · function

```
void UBuoyancyComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 252–259

```
254 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
257 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(CurAsyncInput) + sizeof(CurAsyncOutput) + sizeof(NextAsyncOutput) + sizeof(CurAsyncType) + sizeof(OutputInterpAlpha) + OutputsWaitingOn.GetAllocatedSize() + sizeof(PontoonConfiguration) + ConfiguredPontoonCoefficients.GetAllocatedSize() + sizeof(VelocityPontoonIndex))
```

<a id="sym-354545"></a>

## UBuoyancyComponent::SetupWaterBodyOverlaps

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 261 · function

```
void UBuoyancyComponent::SetupWaterBodyOverlaps()
```

AST · строки 261–269

```
264 Если (SimulatingComponent->GetCollisionResponseToChannel(ECollisionChannel::ECC_WorldStatic) == ECollisionResponse::ECR_Ignore)
266   Вызывает SimulatingComponent->SetCollisionResponseToChannel(ECollisionChannel::ECC_WorldStatic, ECollisionResponse::ECR_Overlap)
268 Вызывает SimulatingComponent->SetGenerateOverlapEvents(true)
```

<a id="sym-354546"></a>

## UBuoyancyComponent::AddCustomPontoon

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 271 · function

```
void UBuoyancyComponent::AddCustomPontoon(float Radius,FName CenterSocketName)
```

AST · строки 271–277

```
273 Объявляет — FSphericalPontoon Pontoon;
274 Записывает в Pontoon.Radius значение Radius
275 Записывает в Pontoon.CenterSocket значение CenterSocketName
276 Вызывает BuoyancyData.Pontoons.Add(Pontoon)
```

<a id="sym-354547"></a>

## UBuoyancyComponent::AddCustomPontoon

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 279 · function

```
void UBuoyancyComponent::AddCustomPontoon(float Radius,const FVector & RelativeLocation)
```

AST · строки 279–285

```
281 Объявляет — FSphericalPontoon Pontoon;
282 Записывает в Pontoon.Radius значение Radius
283 Записывает в Pontoon.RelativeLocation значение RelativeLocation
284 Вызывает BuoyancyData.Pontoons.Add(Pontoon)
```

<a id="sym-354548"></a>

## UBuoyancyComponent::EnteredWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 287 · function

```
void UBuoyancyComponent::EnteredWaterBody(UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 287–299

```
289 Объявляет — bool bIsFirstBody = !CurrentWaterBodyComponents.Num() && WaterBodyComponent;
290 Вызывает CurrentWaterBodyComponents.AddUnique(WaterBodyComponent)
291 Перебор — for (FSphericalPontoon& Pontoon : BuoyancyData.Pontoons)
293   Вызывает Pontoon.SplineSegments.FindOrAdd(WaterBodyComponent, -1)
295 Если (bIsFirstBody)
297   Записывает в bIsOverlappingWaterBody значение -1
```

<a id="sym-354549"></a>

## UBuoyancyComponent::ExitedWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 301 · function

```
void UBuoyancyComponent::ExitedWaterBody(UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 301–313

```
303 Вызывает GetCurrentWaterBodyComponents().Remove(WaterBodyComponent)
304 Перебор — for (FSphericalPontoon& Pontoon : BuoyancyData.Pontoons)
306   Вызывает Pontoon.SplineSegments.Remove(WaterBodyComponent)
308 Если (!CurrentWaterBodyComponents.Num())
310   Записывает в bIsOverlappingWaterBody значение false
311   Записывает в bIsInWaterBody значение false
```

<a id="sym-354550"></a>

## UBuoyancyComponent::ApplyBuoyancy

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 315 · function

```
void UBuoyancyComponent::ApplyBuoyancy(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 315–331

```
317 Вызывает check(GetOwner())
319 Если (PrimitiveComponent && bIsOverlappingWaterBody)
321   Объявляет — int PontoonIndex = 0;
322   Перебор — for (const FSphericalPontoon& Pontoon : BuoyancyData.Pontoons)
324     Если (PontoonConfiguration & (1 << PontoonIndex))
326       Вызывает PrimitiveComponent->AddForceAtLocation(Pontoon.LocalForce, Pontoon.CenterLocation)
328     Операция — PontoonIndex++
```

<a id="sym-354551"></a>

## UBuoyancyComponent::ComputeBuoyancy

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 333 · function

```
void UBuoyancyComponent::ComputeBuoyancy(FSphericalPontoon & Pontoon,float ForwardSpeedKmh)
```

AST · строки 333–375

```
335 Объявляет — AActor* Owner = GetOwner();
336 Вызывает check(Owner)
338 Объявляет — auto ComputeBuoyantForce = [&](FVector CenterLocation, float Radius, float InBuoyancyCoefficient, float CurrentWaterLevel) -> float { const float Bottom = CenterLocation.Z - Radius; const float SubDiff = FMath::Clamp(CurrentWaterLevel - Bottom, 0.f, 2.f * Radius); // The following was obtained by integrating the volume of a sphere // over a linear section of SubmersionDiff length. static const float Pi = (float)PI; const float SubDiffSq = SubDiff * SubDiff; const float SubVolume = (Pi / 3.f) * SubDiffSq * ((3.f * Radius) - SubDiff); #if ENABLE_DRAW_DEBUG if (CVarWaterDebugBuoyancy.GetValueOnAnyThread()) { const FVector WaterPoint = FVector(CenterLocation.X, CenterLocation.Y, CurrentWaterLevel); DrawDebugLine(GetWorld(), WaterPoint - 50.f * FVector::ForwardVector, WaterPoint + 50.f * FVector::ForwardVector, FColor::Blue, false, -1.f, 0, 3.f); DrawDebugLine(GetWorld(), WaterPoint - 50.f * FVector::RightVector, WaterPoint + 50.f * FVector::RightVector, FColor::Blue, false, -1.f, 0, 3.f); } #endif check(SimulatingComponent && SimulatingComponent->GetBodyInstance()); const float VelocityZ = SimulatingComponent->GetBodyInstance()->GetUnrealWorldVelocity().Z; const float FirstOrderDrag = BuoyancyData.BuoyancyDamp * VelocityZ; const float SecondOrderDrag = FMath::Sign(VelocityZ) * BuoyancyData.BuoyancyDamp2 * VelocityZ * VelocityZ; const float DampingFactor = -FMath::Max(FirstOrderDrag + SecondOrderDrag, 0.f); // The buoyant force scales with submersed volume return SubVolume * (InBuoyancyCoefficient) + DampingFactor; };
367 Объявляет — const float MinVelocity = BuoyancyData.BuoyancyRampMinVelocity;
368 Объявляет — const float MaxVelocity = BuoyancyData.BuoyancyRampMaxVelocity;
369 Объявляет — const float RampFactor = FMath::Clamp((ForwardSpeedKmh - MinVelocity) / (MaxVelocity - MinVelocity), 0.f, 1.f);
370 Объявляет — const float BuoyancyRamp = RampFactor * (BuoyancyData.BuoyancyRampMax - 1);
371 Объявляет — float BuoyancyCoefficientWithRamp = BuoyancyData.BuoyancyCoefficient * (1 + BuoyancyRamp);
373 Объявляет — const float BuoyantForce = FMath::Clamp(ComputeBuoyantForce(Pontoon.CenterLocation, Pontoon.Radius, BuoyancyCoefficientWithRamp, Pontoon.WaterHeight), 0.f, BuoyancyData.MaxBuoyantForce);
374 Записывает в Pontoon.LocalForce значение FVector::UpVector * BuoyantForce * Pontoon.PontoonCoefficient
```

<a id="sym-354552"></a>

## UBuoyancyComponent::ComputeBuoyancy::__anon2c2f20f00102

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 339 · function

```
float UBuoyancyComponent::ComputeBuoyancy::__anon2c2f20f00102(FVector CenterLocation, float Radius, float InBuoyancyCoefficient, float CurrentWaterLevel)
```

Лямбда AST · строки 339–365

```
338 Захват лямбды — [&]
340 Объявляет — const float Bottom = CenterLocation.Z - Radius;
341 Объявляет — const float SubDiff = FMath::Clamp(CurrentWaterLevel - Bottom, 0.f, 2.f * Radius);
345 Объявляет — static const float Pi = (float)PI;
346 Объявляет — const float SubDiffSq = SubDiff * SubDiff;
347 Объявляет — const float SubVolume = (Pi / 3.f) * SubDiffSq * ((3.f * Radius) - SubDiff);
349 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
350   Если (CVarWaterDebugBuoyancy.GetValueOnAnyThread())
352     Объявляет — const FVector WaterPoint = FVector(CenterLocation.X, CenterLocation.Y, CurrentWaterLevel);
353     Вызывает DrawDebugLine(GetWorld(), WaterPoint - 50.f * FVector::ForwardVector, WaterPoint + 50.f * FVector::ForwardVector, FColor::Blue, false, -1.f, 0, 3.f)
354     Вызывает DrawDebugLine(GetWorld(), WaterPoint - 50.f * FVector::RightVector, WaterPoint + 50.f * FVector::RightVector, FColor::Blue, false, -1.f, 0, 3.f)
358 Вызывает check(SimulatingComponent && SimulatingComponent->GetBodyInstance())
359 Объявляет — const float VelocityZ = SimulatingComponent->GetBodyInstance()->GetUnrealWorldVelocity().Z;
360 Объявляет — const float FirstOrderDrag = BuoyancyData.BuoyancyDamp * VelocityZ;
361 Объявляет — const float SecondOrderDrag = FMath::Sign(VelocityZ) * BuoyancyData.BuoyancyDamp2 * VelocityZ * VelocityZ;
362 Объявляет — const float DampingFactor = -FMath::Max(FirstOrderDrag + SecondOrderDrag, 0.f);
364 Возвращает SubVolume * (InBuoyancyCoefficient) + DampingFactor
```

<a id="sym-354553"></a>

## UBuoyancyComponent::ComputePontoonCoefficients

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 377 · function

```
void UBuoyancyComponent::ComputePontoonCoefficients()
```

AST · строки 377–431

```
379 Объявляет — TArray<float>& PontoonCoefficients = ConfiguredPontoonCoefficients.FindOrAdd(PontoonConfiguration);
380 Если (PontoonCoefficients.Num() == 0)
382   Если (FBodyInstance* BodyInstance = SimulatingComponent->GetBodyInstance())
384     Объявляет — TArray<FVector> LocalPontoonLocations;
385     Объявляет — const FVector& LocalCOM = BodyInstance->GetMassSpaceLocal().GetLocation();
387     Если (!SimulatingComponent)
389       Завершает вызов без значения
392     Цикл — for (int32 PontoonIndex = 0; PontoonIndex < BuoyancyData.Pontoons.Num(); ++PontoonIndex)
394       Объявляет — const FSphericalPontoon& Pontoon = BuoyancyData.Pontoons[PontoonIndex];
395       Если (PontoonConfiguration & (1 << PontoonIndex))
397         Если (Pontoon.bUseCenterSocket)
399           Объявляет — const FVector LocalPosition = SimulatingComponent->GetSocketTransform(Pontoon.CenterSocket, ERelativeTransformSpace::RTS_ParentBoneSpace).GetLocation();
400           Вызывает LocalPontoonLocations.Add(LocalPosition)
402         Иначе
406           Объявляет — const FVector PontoonRelativeLocation = BuoyancyData.bCenterPontoonsOnCOM ? Pontoon.RelativeLocation - LocalCOM : Pontoon.RelativeLocation;
410           Вызывает LocalPontoonLocations.Add(PontoonRelativeLocation)
415     Вызывает PontoonCoefficients.AddZeroed(LocalPontoonLocations.Num())
417     Объявляет — FString ErrMsg;
418     Объявляет — bool ComputeSuccess = FSimpleSuspensionHelpers::ComputeSprungMasses(LocalPontoonLocations, LocalCOM, 1.f, PontoonCoefficients, &ErrMsg);
419     Вызывает ensureMsgf(ComputeSuccess, TEXT("Failed to compute %d sprung masses for: %s\nErrMsg: \"%s\""), LocalPontoonLocations.Num(), *GetOwner()->GetActorNameOrLabel(), *ErrMsg)
424 Цикл — for (int32 PontoonIndex = 0, CoefficientIdx = 0; PontoonIndex < BuoyancyData.Pontoons.Num(); ++PontoonIndex)
426   Если (PontoonConfiguration & (1 << PontoonIndex))
428     Записывает в BuoyancyData.Pontoons[PontoonIndex].PontoonCoefficient значение PontoonCoefficients[CoefficientIdx++]
```

<a id="sym-354554"></a>

## UBuoyancyComponent::UpdatePontoons

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 433 · function

```
int32 UBuoyancyComponent::UpdatePontoons(float DeltaTime,float ForwardSpeed,float ForwardSpeedKmh,UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 433–524

```
435 Объявляет — AActor* Owner = GetOwner();
436 Вызывает check(Owner)
438 Объявляет — int32 NumPontoonsInWater = 0;
439 Если (bIsOverlappingWaterBody)
441   Объявляет — int PontoonIndex = 0;
442   Перебор — for (FSphericalPontoon& Pontoon : BuoyancyData.Pontoons)
444     Если (PontoonConfiguration & (1 << PontoonIndex))
446       Если (Pontoon.bUseCenterSocket)
448         Объявляет — const FTransform& SimulatingComponentTransform = PrimitiveComponent->GetSocketTransform(Pontoon.CenterSocket);
449         Записывает в Pontoon.CenterLocation значение SimulatingComponentTransform.GetLocation() + Pontoon.Offset
450         Записывает в Pontoon.SocketRotation значение SimulatingComponentTransform.GetRotation()
452       Иначе
454         Записывает в Pontoon.CenterLocation значение PrimitiveComponent->GetComponentTransform().TransformPosition(Pontoon.RelativeLocation)
456       Вызывает GetWaterSplineKey(Pontoon.CenterLocation, Pontoon.SplineInputKeys, Pontoon.SplineSegments)
457       Объявляет — const FVector PontoonBottom = Pontoon.CenterLocation - FVector(0, 0, Pontoon.Radius);
458       Объявляет — UWaterBodyComponent* TempWaterBodyComponent = Pontoon.CurrentWaterBodyComponent;
460       Записывает в Pontoon.WaterHeight значение GetWaterHeight(PontoonBottom - FVector::UpVector * 100.f, Pontoon.SplineInputKeys, -100000.f, TempWaterBodyComponent, Pontoon.WaterDepth, Pontoon.WaterPlaneLocation, Pontoon.WaterPlaneNormal, Pontoon.WaterSurfacePosition, Pontoon.WaterVelocity, Pontoon.WaterBodyIndex)
461       Записывает в Pontoon.CurrentWaterBodyComponent значение TempWaterBodyComponent
463       Объявляет — const bool bPrevIsInWater = Pontoon.bIsInWater;
464       Объявляет — const float ImmersionDepth = Pontoon.WaterHeight - PontoonBottom.Z;
466       Если (ImmersionDepth >= 0.f)
468         Записывает в Pontoon.bIsInWater значение true
469         Записывает в Pontoon.ImmersionDepth значение ImmersionDepth
470         Операция — NumPontoonsInWater++
472       Иначе
474         Записывает в Pontoon.bIsInWater значение false
475         Записывает в Pontoon.ImmersionDepth значение 0.f
478       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
479         Если (CVarWaterDebugBuoyancy.GetValueOnAnyThread())
481           Вызывает DrawDebugSphere(GetWorld(), Pontoon.CenterLocation, Pontoon.Radius, 16, FColor::Red, false, -1.f, 0, 1.f)
484       Вызывает ComputeBuoyancy(Pontoon, ForwardSpeedKmh)
486       Если (Pontoon.bIsInWater && !bPrevIsInWater)
488         Вызывает Pontoon.SplineSegments.Reset()
490         Вызывает OnPontoonEnteredWater(Pontoon)
492       Если (!Pontoon.bIsInWater && bPrevIsInWater)
494         Вызывает Pontoon.SplineSegments.Reset()
495         Вызывает OnPontoonExitedWater(Pontoon)
498     Операция — PontoonIndex++
501   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
502     Если (CVarWaterDebugBuoyancy.GetValueOnAnyThread())
504       Объявляет — const float NumPoints = CVarWaterBuoyancyDebugPoints.GetValueOnAnyThread();
505       Объявляет — const float Size = CVarWaterBuoyancyDebugSize.GetValueOnAnyThread();
506       Объявляет — const float StartOffset = NumPoints * 0.5f;
507       Объявляет — const float Scale = Size / NumPoints;
508       Объявляет — TMap<const UWaterBodyComponent*, float> DebugSplineKeyMap;
509       Объявляет — TMap<const UWaterBodyComponent*, float> DebugSplineSegmentsMap;
510       Цикл — for (int i = 0; i < NumPoints; ++i)
512         Цикл — for (int j = 0; j < NumPoints; ++j)
514           Объявляет — FVector Location = PrimitiveComponent->GetComponentLocation() + (FVector::RightVector * (i - StartOffset) * Scale) + (FVector::ForwardVector * (j - StartOffset) * Scale);
515           Вызывает GetWaterSplineKey(Location, DebugSplineKeyMap, DebugSplineSegmentsMap)
516           Объявляет — FVector Point(Location.X, Location.Y, GetWaterHeight(Location - FVector::UpVector * 200.f, DebugSplineKeyMap, GetOwner()->GetActorLocation().Z));
517           Вызывает DrawDebugPoint(GetWorld(), Point, 5.f, IsOverlappingWaterBody() ? FColor::Green : FColor::Red, false, -1.f, 0)
523 Возвращает NumPontoonsInWater
```

<a id="sym-354555"></a>

## GetWaterSplineKeyFast

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 526 · function

```
float GetWaterSplineKeyFast(FVector Location,const UWaterBodyComponent * WaterBodyComponent,TMap<const UWaterBodyComponent *,float> & OutSegmentMap)
```

AST · строки 526–586

```
528 Если (!OutSegmentMap.Contains(WaterBodyComponent))
530   Вызывает OutSegmentMap.Add(WaterBodyComponent, -1)
533 Объявляет — const UWaterSplineComponent* WaterSpline = WaterBodyComponent->GetWaterSpline();
534 Объявляет — const FVector LocalLocation = WaterBodyComponent->GetComponentTransform().InverseTransformPosition(Location);
535 Объявляет — const FInterpCurveVector& InterpCurve = WaterSpline->GetSplinePointsPosition();
536 Объявляет — float& Segment = OutSegmentMap[WaterBodyComponent];
538 Если (Segment == -1)
540   Объявляет — float DummyDistance;
541   Возвращает InterpCurve.FindNearest(LocalLocation, DummyDistance, Segment)
548 Объявляет — const int32 NumPoints = InterpCurve.Points.Num();
549 Объявляет — const int32 LastSegmentIdx = FMath::Max(0, NumPoints - 2);
550 Если (NumPoints > 1)
552   Объявляет — float BestDistanceSq = BIG_NUMBER;
553   Объявляет — float BestResult = BIG_NUMBER;
554   Объявляет — float BestSegment = Segment;
555   Цикл — for (int32 i = Segment - 1; i <= Segment + 1; ++i)
557     Объявляет — const int32 SegmentIdx = FMath::Clamp(i, 0, LastSegmentIdx);
558     Объявляет — float LocalDistanceSq;
559     Объявляет — float LocalResult = InterpCurve.FindNearestOnSegment(LocalLocation, SegmentIdx, LocalDistanceSq);
560     Если (LocalDistanceSq < BestDistanceSq)
562       Записывает в BestDistanceSq значение LocalDistanceSq
563       Записывает в BestResult значение LocalResult
564       Записывает в BestSegment значение SegmentIdx
568   Если (FMath::IsNearlyEqual(BestResult, Segment - 1) || FMath::IsNearlyEqual(BestResult, Segment + 1))
571     Объявляет — float DummyDistance;
572     Возвращает InterpCurve.FindNearest(LocalLocation, DummyDistance, Segment)
575   Записывает в Segment значение BestSegment
576   Возвращает BestResult
579 Если (NumPoints == 1)
581   Записывает в Segment значение 0
582   Возвращает InterpCurve.Points[0].InVal
585 Возвращает 0.0f
```

<a id="sym-354556"></a>

## UBuoyancyComponent::GetWaterSplineKey

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 588 · function

```
void UBuoyancyComponent::GetWaterSplineKey(FVector Location,TMap<const UWaterBodyComponent *,float> & OutMap,TMap<const UWaterBodyComponent *,float> & OutSegmentMap) const
```

AST · строки 588–607

```
590 Вызывает OutMap.Reset()
591 Перебор — for (const UWaterBodyComponent* WaterBodyComponent : CurrentWaterBodyComponents)
593   Если (WaterBodyComponent && WaterBodyComponent->GetWaterBodyType() == EWaterBodyType::River)
595     Объявляет — float SplineInputKey;
596     Если (CVarWaterUseSplineKeyOptimization.GetValueOnAnyThread())
598       Записывает в SplineInputKey значение GetWaterSplineKeyFast(Location, WaterBodyComponent, OutSegmentMap)
600     Иначе
602       Записывает в SplineInputKey значение WaterBodyComponent->FindInputKeyClosestToWorldLocation(Location)
604     Вызывает OutMap.Add(WaterBodyComponent, SplineInputKey)
```

<a id="sym-354557"></a>

## UBuoyancyComponent::GetWaterHeight

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 609 · function

```
float UBuoyancyComponent::GetWaterHeight(FVector Position,const TMap<const UWaterBodyComponent *,float> & SplineKeyMap,float DefaultHeight,UWaterBodyComponent * & OutWaterBodyComponent,float & OutWaterDepth,FVector & OutWaterPlaneLocation,FVector & OutWaterPlaneNormal,FVector & OutWaterSurfacePosition,FVector & OutWaterVelocity,int32 & OutWaterBodyIdx,bool bShouldIncludeWaves)
```

AST · строки 609–659

```
611 Объявляет — float WaterHeight = DefaultHeight;
612 Записывает в OutWaterBodyComponent значение nullptr
613 Записывает в OutWaterDepth значение 0.f
614 Записывает в OutWaterPlaneLocation значение FVector::ZeroVector
615 Записывает в OutWaterPlaneNormal значение FVector::UpVector
617 Объявляет — float MaxImmersionDepth = -1.f;
618 Перебор — for (UWaterBodyComponent* CurrentWaterBodyComponent : CurrentWaterBodyComponents)
620   Если (CurrentWaterBodyComponent)
622     Объявляет — const float SplineInputKey = SplineKeyMap.FindRef(CurrentWaterBodyComponent);
624     Объявляет — EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeImmersionDepth | EWaterBodyQueryFlags::ComputeVelocity;
630     Если (bShouldIncludeWaves)
632       Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::IncludeWaves
635     Объявляет — TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = CurrentWaterBodyComponent->TryQueryWaterInfoClosestToWorldLocation(Position, QueryFlags, SplineInputKey);
636     Если (QueryResult.HasValue())
638       Объявляет — const FWaterBodyQueryResult& Query = QueryResult.GetValue();
639       Если (Query.IsInWater() && Query.GetImmersionDepth() > MaxImmersionDepth)
641         Вызывает check(!Query.IsInExclusionVolume())
642         Записывает в WaterHeight значение Position.Z + Query.GetImmersionDepth()
643         Записывает в OutWaterBodyComponent значение CurrentWaterBodyComponent
644         Если (EnumHasAnyFlags(Query.GetQueryFlags(), EWaterBodyQueryFlags::ComputeDepth))
646           Записывает в OutWaterDepth значение Query.GetWaterSurfaceDepth()
648         Записывает в OutWaterPlaneLocation значение Query.GetWaterPlaneLocation()
649         Записывает в OutWaterPlaneNormal значение Query.GetWaterPlaneNormal()
650         Записывает в OutWaterSurfacePosition значение Query.GetWaterSurfaceLocation()
651         Записывает в OutWaterVelocity значение Query.GetVelocity()
652         Записывает в OutWaterBodyIdx значение CurrentWaterBodyComponent ? CurrentWaterBodyComponent->GetWaterBodyIndex() : 0
653         Записывает в MaxImmersionDepth значение Query.GetImmersionDepth()
658 Возвращает WaterHeight
```

<a id="sym-354558"></a>

## UBuoyancyComponent::GetWaterHeight

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 661 · function

```
float UBuoyancyComponent::GetWaterHeight(FVector Position,const TMap<const UWaterBodyComponent *,float> & SplineKeyMap,float DefaultHeight,bool bShouldIncludeWaves)
```

AST · строки 661–671

```
663 Объявляет — UWaterBodyComponent* DummyComponent;
664 Объявляет — float DummyDepth;
665 Объявляет — FVector DummyWaterPlaneLocation;
666 Объявляет — FVector DummyWaterPlaneNormal;
667 Объявляет — FVector DummyWaterSurfacePosition;
668 Объявляет — FVector DummyWaterVelocity;
669 Объявляет — int32 DummyWaterBodyIndex;
670 Возвращает GetWaterHeight(Position, SplineKeyMap, DefaultHeight, DummyComponent, DummyDepth, DummyWaterPlaneLocation, DummyWaterPlaneNormal, DummyWaterSurfacePosition, DummyWaterVelocity, DummyWaterBodyIndex, bShouldIncludeWaves)
```

<a id="sym-354559"></a>

## UBuoyancyComponent::OnPontoonEnteredWater

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 673 · function

```
void UBuoyancyComponent::OnPontoonEnteredWater(const FSphericalPontoon & Pontoon)
```

Передаёт управление OnEnteredWaterDelegate.Broadcast с аргументами Pontoon. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает OnEnteredWaterDelegate.Broadcast(Pontoon)
```

<a id="sym-354560"></a>

## UBuoyancyComponent::OnPontoonExitedWater

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 678 · function

```
void UBuoyancyComponent::OnPontoonExitedWater(const FSphericalPontoon & Pontoon)
```

Передаёт управление OnExitedWaterDelegate.Broadcast с аргументами Pontoon. Сам вызов записан как отдельная инструкция.

AST · строки 678–681

```
680 Вызывает OnExitedWaterDelegate.Broadcast(Pontoon)
```

<a id="sym-354561"></a>

## UBuoyancyComponent::GetLastWaterSurfaceInfo

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 683 · function

```
void UBuoyancyComponent::GetLastWaterSurfaceInfo(FVector & OutWaterPlaneLocation,FVector & OutWaterPlaneNormal,FVector & OutWaterSurfacePosition,float & OutWaterDepth,int32 & OutWaterBodyIdx,FVector & OutWaterVelocity)
```

AST · строки 683–698

```
685 Цикл — for (int i = 0; i < BuoyancyData.Pontoons.Num(); ++i)
687   Если (BuoyancyData.Pontoons[i].ImmersionDepth > 0.0f)
689     Записывает в OutWaterPlaneLocation значение BuoyancyData.Pontoons[i].WaterPlaneLocation
690     Записывает в OutWaterPlaneNormal значение BuoyancyData.Pontoons[i].WaterPlaneNormal
691     Записывает в OutWaterSurfacePosition значение BuoyancyData.Pontoons[i].WaterSurfacePosition
692     Записывает в OutWaterDepth значение BuoyancyData.Pontoons[i].WaterDepth
693     Записывает в OutWaterBodyIdx значение BuoyancyData.Pontoons[i].WaterBodyIndex
694     Записывает в OutWaterVelocity значение BuoyancyData.Pontoons[i].WaterVelocity
695     Завершает вызов без значения
```

<a id="sym-354562"></a>

## UBuoyancyComponent::UpdatePontoonCoefficients

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 700 · function

```
void UBuoyancyComponent::UpdatePontoonCoefficients()
```

AST · строки 700–722

```
703 Объявляет — uint32 NewPontoonConfiguration = 0;
704 Цикл — for (int32 PontoonIndex = 0; PontoonIndex < BuoyancyData.Pontoons.Num(); ++PontoonIndex)
706   Если (BuoyancyData.Pontoons[PontoonIndex].bEnabled)
708     Обновляет NewPontoonConfiguration операцией |= с 1 << PontoonIndex
713 Объявляет — const bool bConfigurationChanged = PontoonConfiguration != NewPontoonConfiguration;
714 Записывает в PontoonConfiguration значение NewPontoonConfiguration
717 Если (bConfigurationChanged)
720   Вызывает ComputePontoonCoefficients()
```

<a id="sym-354563"></a>

## UBuoyancyComponent::ComputeWaterForce

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 724 · function

```
FVector UBuoyancyComponent::ComputeWaterForce(const float DeltaTime,const FVector LinearVelocity) const
```

AST · строки 724–758

```
726 Объявляет — AActor* Owner = GetOwner();
727 Вызывает check(Owner)
729 Если (BuoyancyData.Pontoons.Num())
731   Объявляет — const FSphericalPontoon& Pontoon = BuoyancyData.Pontoons[VelocityPontoonIndex];
732   Объявляет — const UWaterBodyComponent* WaterBodyComponent = Pontoon.CurrentWaterBodyComponent;
732   Операция — ;
733   Если (WaterBodyComponent && WaterBodyComponent->GetWaterBodyType() == EWaterBodyType::River)
735     Объявляет — float InputKey = Pontoon.SplineInputKeys[WaterBodyComponent];
736     Объявляет — const float WaterSpeed = WaterBodyComponent->GetWaterVelocityAtSplineInputKey(InputKey);
738     Объявляет — const FVector SplinePointLocation = WaterBodyComponent->GetWaterSpline()->GetLocationAtSplineInputKey(InputKey, ESplineCoordinateSpace::World);
740     Объявляет — const FVector ShoreDirection = (Pontoon.CenterLocation - SplinePointLocation).GetSafeNormal2D();
742     Объявляет — const float WaterShorePushFactor = BuoyancyData.WaterShorePushFactor;
743     Объявляет — const FVector WaterDirection = WaterBodyComponent->GetWaterSpline()->GetDirectionAtSplineInputKey(InputKey, ESplineCoordinateSpace::World) * (1 - WaterShorePushFactor) + ShoreDirection * (WaterShorePushFactor);
745     Объявляет — const FVector WaterVelocity = WaterDirection * WaterSpeed;
746     Вызывает check(SimulatingComponent && SimulatingComponent->GetBodyInstance())
747     Объявляет — const FVector ActorVelocity = SimulatingComponent->GetBodyInstance()->GetUnrealWorldVelocity();
748     Объявляет — const float ActorSpeedInWaterDir = FMath::Abs(FVector::DotProduct(ActorVelocity, WaterDirection));
749     Если (ActorSpeedInWaterDir < WaterSpeed)
751       Объявляет — const FVector Acceleration = (WaterVelocity / DeltaTime) * BuoyancyData.WaterVelocityStrength;
752       Объявляет — const float MaxWaterAcceleration = BuoyancyData.MaxWaterForce;
753       Возвращает Acceleration.GetClampedToSize(-MaxWaterAcceleration, MaxWaterAcceleration)
757 Возвращает FVector::ZeroVector
```

<a id="sym-354564"></a>

## UBuoyancyComponent::ComputeLinearDragForce

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 759 · function

```
FVector UBuoyancyComponent::ComputeLinearDragForce(const FVector & PhyiscsVelocity) const
```

AST · строки 759–777

```
761 Объявляет — FVector DragForce = FVector::ZeroVector;
762 Если (BuoyancyData.bApplyDragForcesInWater && IsInWaterBody() && SimulatingComponent)
764   Объявляет — FVector PlaneVelocity = PhyiscsVelocity;
765   Записывает в PlaneVelocity.Z значение 0
766   Объявляет — const FVector VelocityDir = PlaneVelocity.GetSafeNormal();
767   Объявляет — const float SpeedKmh = ToKmh(PlaneVelocity.Size());
768   Объявляет — const float ClampedSpeed = FMath::Clamp(SpeedKmh, -BuoyancyData.MaxDragSpeed, BuoyancyData.MaxDragSpeed);
770   Объявляет — const float Resistance = ClampedSpeed * BuoyancyData.DragCoefficient;
771   Обновляет DragForce операцией += с -Resistance * VelocityDir
773   Объявляет — const float Resistance2 = ClampedSpeed * ClampedSpeed * BuoyancyData.DragCoefficient2;
774   Обновляет DragForce операцией += с -Resistance2 * VelocityDir * FMath::Sign(SpeedKmh)
776 Возвращает DragForce
```

<a id="sym-354565"></a>

## UBuoyancyComponent::ComputeAngularDragTorque

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 779 · function

```
FVector UBuoyancyComponent::ComputeAngularDragTorque(const FVector & AngularVelocity) const
```

AST · строки 779–787

```
781 Объявляет — FVector DragTorque = FVector::ZeroVector;
782 Если (BuoyancyData.bApplyDragForcesInWater && IsInWaterBody())
784   Записывает в DragTorque значение -AngularVelocity * BuoyancyData.AngularDragCoefficient
786 Возвращает DragTorque
```

<a id="sym-354566"></a>

## UBuoyancyComponent::SetCurrentAsyncInputOutput

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 789 · function

```
TUniquePtr<FBuoyancyComponentAsyncInput> UBuoyancyComponent::SetCurrentAsyncInputOutput(int32 InputIdx,FBuoyancyManagerAsyncOutput * CurOutput,FBuoyancyManagerAsyncOutput * NextOutput,float Alpha,int32 BuoyancyManagerTimestamp)
```

AST · строки 789–798

```
791 Если (IsUsingAsyncPath())
793   Объявляет — TUniquePtr<FBuoyancyComponentBaseAsyncInput> CurInput = MakeUnique<FBuoyancyComponentBaseAsyncInput>();
794   Вызывает SetCurrentAsyncInputOutputInternal(CurInput.Get(), InputIdx, CurOutput, NextOutput, Alpha, BuoyancyManagerTimestamp)
795   Возвращает CurInput
797 Возвращает nullptr
```

<a id="sym-354567"></a>

## UBuoyancyComponent::SetCurrentAsyncInputOutputInternal

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 800 · function

```
void UBuoyancyComponent::SetCurrentAsyncInputOutputInternal(FBuoyancyComponentAsyncInput * CurInput,int32 InputIdx,FBuoyancyManagerAsyncOutput * CurOutput,FBuoyancyManagerAsyncOutput * NextOutput,float Alpha,int32 BuoyancyManagerTimestamp)
```

AST · строки 800–875

```
802 Вызывает ensure(CurAsyncInput == nullptr)
803 Вызывает ensure(CurAsyncOutput == nullptr)
805 Записывает в CurAsyncInput значение CurInput
806 Записывает в CurAsyncInput->BuoyancyComponent значение this
807 Записывает в CurAsyncType значение CurInput->Type
808 Записывает в NextAsyncOutput значение nullptr
809 Записывает в OutputInterpAlpha значение 0.f
812 Если (CurOutput)
814   Цикл — for (int32 PendingOutputIdx = 0; PendingOutputIdx < OutputsWaitingOn.Num(); ++PendingOutputIdx)
817     Если (OutputsWaitingOn[PendingOutputIdx].Timestamp == CurOutput->Timestamp)
819       Объявляет — const int32 ComponentIdx = OutputsWaitingOn[PendingOutputIdx].Idx;
820       Объявляет — FBuoyancyComponentAsyncOutput* ComponentOutput = CurOutput->Outputs[ComponentIdx].Get();
821       Если (ComponentOutput && ComponentOutput->bValid && ComponentOutput->Type == CurAsyncType)
823         Записывает в CurAsyncOutput значение ComponentOutput
825         Если (NextOutput && NextOutput->Timestamp == CurOutput->Timestamp)
828           Объявляет — FBuoyancyComponentAsyncOutput* ComponentNextOutput = NextOutput->Outputs[ComponentIdx].Get();
829           Если (ComponentNextOutput && ComponentNextOutput->bValid && ComponentNextOutput->Type == CurAsyncType)
831             Записывает в NextAsyncOutput значение ComponentNextOutput
832             Записывает в OutputInterpAlpha значение Alpha
838       Объявляет — TArray<FAsyncOutputWrapper> NewOutputsWaitingOn;
839       Цикл — for (int32 CopyIndex = PendingOutputIdx; CopyIndex < OutputsWaitingOn.Num(); ++CopyIndex)
841         Вызывает NewOutputsWaitingOn.Add(OutputsWaitingOn[CopyIndex])
844       Записывает в OutputsWaitingOn значение MoveTemp(NewOutputsWaitingOn)
845       Выходит из ближайшего цикла или switch — break;
850 Если (NextOutput && CurOutput)
852   Если (NextOutput->Timestamp != CurOutput->Timestamp)
855     Цикл — for (int32 PendingOutputIdx = 0; PendingOutputIdx < OutputsWaitingOn.Num(); ++PendingOutputIdx)
858       Если (OutputsWaitingOn[PendingOutputIdx].Timestamp == NextOutput->Timestamp)
860         Объявляет — FBuoyancyComponentAsyncOutput* ComponentOutput = NextOutput->Outputs[OutputsWaitingOn[PendingOutputIdx].Idx].Get();
861         Если (ComponentOutput && ComponentOutput->bValid && ComponentOutput->Type == CurAsyncType)
863           Записывает в NextAsyncOutput значение ComponentOutput
864           Записывает в OutputInterpAlpha значение Alpha
866         Выходит из ближайшего цикла или switch — break;
872 Объявляет — FAsyncOutputWrapper& NewOutput = OutputsWaitingOn.AddDefaulted_GetRef();
873 Записывает в NewOutput.Timestamp значение BuoyancyManagerTimestamp
874 Записывает в NewOutput.Idx значение InputIdx
```

<a id="sym-354568"></a>

## UBuoyancyComponent::FinalizeSimCallbackData

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 877 · function

```
void UBuoyancyComponent::FinalizeSimCallbackData(FBuoyancyManagerAsyncInput & Input)
```

AST · строки 877–890

```
879 Перебор — for (UWaterBodyComponent* WaterBodyComponent : GetCurrentWaterBodyComponents())
881   Если (WaterBodyComponent && !Input.WaterBodyComponentToSolverData.Contains(WaterBodyComponent))
883     Объявляет — TUniquePtr<FSolverSafeWaterBodyData> WaterBodyData = MakeUnique<FSolverSafeWaterBodyData>(WaterBodyComponent);
884     Вызывает Input.WaterBodyComponentToSolverData.Add(WaterBodyComponent, MoveTemp(WaterBodyData))
888 Записывает в CurAsyncInput значение nullptr
889 Записывает в CurAsyncOutput значение nullptr
```

<a id="sym-354569"></a>

## UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 892 · function

```
void UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput(const FBuoyancyComponentAsyncOutput & Output)
```

AST · строки 892–909

```
894 Если (Output.Type != EAsyncBuoyancyComponentDataType::AsyncBuoyancyInvalid)
896   Объявляет — const FBuoyancyComponentBaseAsyncOutput& BaseOutput = static_cast<const FBuoyancyComponentBaseAsyncOutput&>(Output);
897   Перебор — for (const TPair<FSphericalPontoon, EBuoyancyEvent>& Event : BaseOutput.SimOutput.Events)
899     Если (Event.Value == EBuoyancyEvent::EnteredWaterBody)
901       Вызывает OnPontoonEnteredWater(Event.Key)
903     Иначе
903       Если (Event.Value == EBuoyancyEvent::ExitedWaterBody)
905         Вызывает OnPontoonExitedWater(Event.Key)
```

<a id="sym-354570"></a>

## UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 911 · function

```
void UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput(const FBuoyancyManagerAsyncOutput & AsyncOutput)
```

AST · строки 911–930

```
913 Если (!IsUsingAsyncPath())
915   Завершает вызов без значения
918 Цикл — for (int32 PendingOutputIdx = 0; PendingOutputIdx < OutputsWaitingOn.Num(); ++PendingOutputIdx)
921   Если (OutputsWaitingOn[PendingOutputIdx].Timestamp == AsyncOutput.Timestamp)
923     Объявляет — const FBuoyancyComponentAsyncOutput* Output = AsyncOutput.Outputs[OutputsWaitingOn[PendingOutputIdx].Idx].Get();
924     Если (Output && Output->bValid)
926       Вызывает GameThread_ProcessIntermediateAsyncOutput(*Output)
```

<a id="sym-354571"></a>

## UBuoyancyComponent::IsUsingAsyncPath

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 932 · function

```
bool UBuoyancyComponent::IsUsingAsyncPath() const
```

AST · строки 932–946

```
934 Объявляет — bool bAsyncSolver = false;
935 Если (UWorld* World = GetWorld())
937   Если (const FPhysScene* PhysScene = World->GetPhysicsScene())
939     Если (const Chaos::FPBDRigidsSolver* Solver = PhysScene->GetSolver())
941       Записывает в bAsyncSolver значение Solver->IsUsingAsyncResults()
945 Возвращает bAsyncSolver && bUseAsyncPath && (CVarWaterBuoyancyUseAsyncPath.GetValueOnAnyThread() > 0)
```

<a id="sym-354572"></a>

## UBuoyancyComponent::CreateAsyncAux

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponent.cpp, строка 948 · function

```
TUniquePtr<FBuoyancyComponentAsyncAux> UBuoyancyComponent::CreateAsyncAux() const
```

AST · строки 948–953

```
950 Объявляет — TUniquePtr<FBuoyancyComponentBaseAsyncAux> Aux = MakeUnique<FBuoyancyComponentBaseAsyncAux>();
951 Записывает в Aux->BuoyancyData значение BuoyancyData
952 Возвращает Aux
```

<a id="sym-354573"></a>

## FBuoyancyComponentBaseAsyncInput::PreSimulate

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyComponentSimulation.cpp, строка 6 · function

```
TUniquePtr<struct FBuoyancyComponentAsyncOutput> FBuoyancyComponentBaseAsyncInput::PreSimulate(UWorld * World,const float DeltaSeconds,const float TotalSeconds,FBuoyancyComponentAsyncAux * Aux,const TMap<UWaterBodyComponent *,TUniquePtr<FSolverSafeWaterBodyData>> & WaterBodyComponentData) const
```

AST · строки 6–26

```
8 Объявляет — TUniquePtr<FBuoyancyComponentBaseAsyncOutput> Output = MakeUnique<FBuoyancyComponentBaseAsyncOutput>();
9 Если (Proxy && Aux)
12   Объявляет — FBuoyancyComponentBaseAsyncAux* BaseAux = static_cast<FBuoyancyComponentBaseAsyncAux*>(Aux);
13   Объявляет — FBuoyancyAuxData& AuxData = BaseAux->AuxData;
14   Записывает в AuxData.Pontoons значение Pontoons
15   Записывает в AuxData.WaterBodyComponents значение WaterBodyComponents
16   Записывает в AuxData.SmoothedWorldTimeSeconds значение SmoothedWorldTimeSeconds
20   Вызывает FBuoyancyComponentSim::Update(DeltaSeconds, TotalSeconds, World, Proxy->GetPhysicsThreadAPI(), BaseAux->BuoyancyData, AuxData, WaterBodyComponentData, Output->SimOutput)
21   Записывает в Output->AuxData значение AuxData
22   Записывает в Output->bValid значение true
25 Возвращает MoveTemp(Output)
```

<a id="sym-354574"></a>

## ABuoyancyManager::ABuoyancyManager

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 13 · function

```
ABuoyancyManager::ABuoyancyManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–21

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в Timestamp значение 0
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-354575"></a>

## ABuoyancyManager::Get

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 23 · function

```
ABuoyancyManager * ABuoyancyManager::Get(const UObject * WorldContextObject)
```

AST · строки 23–34

```
25 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull))
27   Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(World))
29     Возвращает WaterSubsystem->GetBuoyancyManager()
33 Возвращает nullptr
```

<a id="sym-354576"></a>

## ABuoyancyManager::OnCreatePhysics

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 36 · function

```
void ABuoyancyManager::OnCreatePhysics(UActorComponent * Component)
```

AST · строки 36–48

```
38 Если (AActor* OwningActor = Component->GetOwner())
40   Если (UBuoyancyComponent* BuoyancyComp = OwningActor->FindComponentByClass<UBuoyancyComponent>())
42     Если (BuoyancyComp->GetSimulatingComponent() == Cast<UPrimitiveComponent>(Component))
44       Вызывает InitializeAsyncAux(BuoyancyComp)
```

<a id="sym-354577"></a>

## ABuoyancyManager::OnDestroyPhysics

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 50 · function

```
void ABuoyancyManager::OnDestroyPhysics(UActorComponent * Component)
```

AST · строки 50–77

```
52 Если (AActor* OwningActor = Component->GetOwner())
54   Если (UBuoyancyComponent* BuoyancyComp = OwningActor->FindComponentByClass<UBuoyancyComponent>())
56     Если (PhysicsInitializedSimulatingComponents.Contains(Cast<UPrimitiveComponent>(Component)))
58       Вызывает ClearAsyncInputs(BuoyancyComp)
59       Если (UPrimitiveComponent* SimulatingComp = BuoyancyComp->GetSimulatingComponent())
61         Если (AsyncCallback)
63           Если (FBodyInstance* BI = SimulatingComp->GetBodyInstance())
65             Если (auto ActorHandle = BI->GetPhysicsActor())
67               Вызывает AsyncCallback->ClearAsyncAux_External(ActorHandle->GetGameThreadAPI().UniqueIdx())
72         Вызывает PhysicsInitializedSimulatingComponents.Remove(SimulatingComp)
```

<a id="sym-354578"></a>

## ABuoyancyManager::ClearAsyncInputs

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 79 · function

```
void ABuoyancyManager::ClearAsyncInputs(UBuoyancyComponent * Component)
```

AST · строки 79–97

```
81 Если (AsyncCallback)
84   Объявляет — FBuoyancyManagerAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External();
85   Перебор — for (TUniquePtr<FBuoyancyComponentAsyncInput>& Input : AsyncInput->Inputs)
87     Если (Input.Get())
89       Если (Input->BuoyancyComponent == Component)
91         Записывает в Input->Proxy значение nullptr
92         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-354579"></a>

## ABuoyancyManager::GetBuoyancyComponentManager

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 99 · function

```
bool ABuoyancyManager::GetBuoyancyComponentManager(const UObject * WorldContextObject,ABuoyancyManager * & Manager)
```

AST · строки 99–104

```
101 Записывает в Manager значение Get(WorldContextObject)
103 Возвращает (Manager != nullptr)
```

<a id="sym-354580"></a>

## ABuoyancyManager::Register

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 106 · function

```
void ABuoyancyManager::Register(UBuoyancyComponent * BuoyancyComponent)
```

AST · строки 106–118

```
108 Вызывает check(BuoyancyComponent)
109 Вызывает BuoyancyComponents.AddUnique(BuoyancyComponent)
110 Если (AsyncCallback)
112   Вызывает InitializeAsyncAux(BuoyancyComponent)
114 Иначе
116   Вызывает BuoyancyComponentsToRegister.Emplace(BuoyancyComponent)
```

<a id="sym-354581"></a>

## ABuoyancyManager::Unregister

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 120 · function

```
void ABuoyancyManager::Unregister(UBuoyancyComponent * BuoyancyComponent)
```

AST · строки 120–124

```
122 Вызывает check(BuoyancyComponent)
123 Вызывает BuoyancyComponents.Remove(BuoyancyComponent)
```

<a id="sym-354582"></a>

## ABuoyancyManager::Update

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 126 · function

```
void ABuoyancyManager::Update(FPhysScene * PhysScene,float DeltaTime)
```

AST · строки 126–230

```
128 Объявляет — UWorld* World = GetWorld();
129 Если (World && AsyncCallback)
133   Вызывает BuoyancyComponentsActive.Empty(BuoyancyComponents.Num())
134   Перебор — for (UBuoyancyComponent* BuoyancyComp : BuoyancyComponents)
136     Если (BuoyancyComp && BuoyancyComp->IsActive())
138       Вызывает BuoyancyComponentsActive.Add(BuoyancyComp)
143   Объявляет — FBuoyancyManagerAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External();
144   Вызывает AsyncInput->Reset()
147   Если (AsyncCallback->GetSolver()->IsUsingAsyncResults())
149     Вызывает AsyncInput->Inputs.Reserve(BuoyancyComponentsActive.Num())
151   Записывает в AsyncInput->Timestamp значение Timestamp
152   Записывает в AsyncInput->World значение GetWorld()
158   Объявляет — Chaos::TSimCallbackOutputHandle<FBuoyancyManagerAsyncOutput> AsyncOutputLatest;
159   Цикл с условием — while ((AsyncOutputLatest = AsyncCallback->PopFutureOutputData_External()))
161     Вызывает PendingOutputs.Emplace(MoveTemp(AsyncOutputLatest))
164   Объявляет — const double ResultsTime = AsyncCallback->GetSolver()->GetPhysicsResultsTime_External() + DeltaTime;
167   Объявляет — int32 LastOutputIdx = 0;
168   Цикл — for (; LastOutputIdx < PendingOutputs.Num(); ++LastOutputIdx)
170     Если (PendingOutputs[LastOutputIdx]->InternalTime > ResultsTime)
172       Выходит из ближайшего цикла или switch — break;
177   Цикл — for (int32 OutputIdx = 0; OutputIdx < LastOutputIdx; ++OutputIdx)
179     Перебор — for (UBuoyancyComponent* BuoyancyComp : BuoyancyComponentsActive)
181       Вызывает BuoyancyComp->GameThread_ProcessIntermediateAsyncOutput(*PendingOutputs[OutputIdx])
186   Если (LastOutputIdx > 0)
188     Записывает в LatestOutput значение MoveTemp(PendingOutputs[LastOutputIdx - 1])
193   Объявляет — TArray<Chaos::TSimCallbackOutputHandle<FBuoyancyManagerAsyncOutput>> NewPendingOutputs;
194   Цикл — for (int32 OutputIdx = LastOutputIdx; OutputIdx < PendingOutputs.Num(); ++OutputIdx)
196     Вызывает NewPendingOutputs.Emplace(MoveTemp(PendingOutputs[OutputIdx]))
198   Записывает в PendingOutputs значение MoveTemp(NewPendingOutputs)
203   Перебор — for (UBuoyancyComponent* BuoyancyComponent : BuoyancyComponentsActive)
205     Если (UPrimitiveComponent* PrimComp = BuoyancyComponent->GetSimulatingComponent())
207       Если (FBodyInstance* BI = PrimComp->GetBodyInstance())
209         Если (AsyncCallback->GetSolver()->IsUsingAsyncResults())
211           Объявляет — auto NextOutput = PendingOutputs.Num() > 0 ? PendingOutputs[0].Get() : nullptr;
212           Объявляет — float Alpha = 0.f;
213           Если (NextOutput && LatestOutput)
215             Объявляет — const float Denom = NextOutput->InternalTime - LatestOutput->InternalTime;
216             Если (Denom > SMALL_NUMBER)
218               Записывает в Alpha значение (ResultsTime - LatestOutput->InternalTime) / Denom
221           Вызывает AsyncInput->Inputs.Add(BuoyancyComponent->SetCurrentAsyncInputOutput(AsyncInput->Inputs.Num(), LatestOutput.Get(), NextOutput, Alpha, Timestamp))
223         Вызывает BuoyancyComponent->Update(DeltaTime)
224         Вызывает BuoyancyComponent->FinalizeSimCallbackData(*AsyncInput)
228   Операция — ++Timestamp
```

<a id="sym-354583"></a>

## ABuoyancyManager::InitializeAsyncAux

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 232 · function

```
void ABuoyancyManager::InitializeAsyncAux(UBuoyancyComponent * Component)
```

AST · строки 232–255

```
234 Объявляет — UPrimitiveComponent* SimulatingComponent = Component->GetSimulatingComponent();
235 Если (!SimulatingComponent)
237   Завершает вызов без значения
239 Если (PhysicsInitializedSimulatingComponents.Contains(SimulatingComponent))
241   Завершает вызов без значения
244 Если (AsyncCallback)
246   Если (FBodyInstance* BI = SimulatingComponent->GetBodyInstance())
248     Если (auto ActorHandle = BI->GetPhysicsActor())
250       Вызывает AsyncCallback->CreateAsyncAux_External(ActorHandle->GetGameThreadAPI().UniqueIdx(), Component->CreateAsyncAux())
251       Вызывает PhysicsInitializedSimulatingComponents.Add(SimulatingComponent)
```

<a id="sym-354584"></a>

## ABuoyancyManager::BeginPlay

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 257 · function

```
void ABuoyancyManager::BeginPlay()
```

AST · строки 257–281

```
259 Записывает в OnCreateDelegateHandle значение UActorComponent::GlobalCreatePhysicsDelegate.AddUObject(this, &ABuoyancyManager::OnCreatePhysics)
260 Записывает в OnDestroyDelegateHandle значение UActorComponent::GlobalDestroyPhysicsDelegate.AddUObject(this, &ABuoyancyManager::OnDestroyPhysics)
262 Если (UWorld* World = GetWorld())
264   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
266     Записывает в OnPhysScenePreTickHandle значение PhysScene->OnPhysScenePreTick.AddUObject(this, &ABuoyancyManager::Update)
267     Записывает в AsyncCallback значение PhysScene->GetSolver()->CreateAndRegisterSimCallbackObject_External<FBuoyancyManagerAsyncCallback>()
270   Перебор — for (const TWeakObjectPtr<UBuoyancyComponent>& BuoyancyComponentPtr : BuoyancyComponentsToRegister)
272     Если (UBuoyancyComponent* BuoyancyComponent = BuoyancyComponentPtr.Get())
274       Вызывает InitializeAsyncAux(BuoyancyComponent)
277   Вызывает BuoyancyComponentsToRegister.Empty()
280 Вызывает Super::BeginPlay()
```

<a id="sym-354585"></a>

## ABuoyancyManager::EndPlay

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 283 · function

```
void ABuoyancyManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 283–307

```
285 Вызывает Super::EndPlay(EndPlayReason)
287 Вызывает UActorComponent::GlobalCreatePhysicsDelegate.Remove(OnCreateDelegateHandle)
288 Вызывает UActorComponent::GlobalDestroyPhysicsDelegate.Remove(OnDestroyDelegateHandle)
290 Вызывает PendingOutputs.Empty()
291 Записывает в LatestOutput значение Chaos::TSimCallbackOutputHandle<FBuoyancyManagerAsyncOutput>()
293 Если (UWorld* World = GetWorld())
295   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
297     Вызывает PhysScene->OnPhysScenePreTick.Remove(OnPhysScenePreTickHandle)
299     Если (AsyncCallback)
301       Вызывает PhysScene->GetSolver()->UnregisterAndFreeSimCallbackObject_External(AsyncCallback)
302       Вызывает PhysScene->OnPhysScenePreTick.Remove(OnPhysScenePreTickHandle)
303       Записывает в AsyncCallback значение nullptr
```

<a id="sym-354586"></a>

## FBuoyancyManagerAsyncCallback::GetFNameForStatId

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 309 · function

```
FName FBuoyancyManagerAsyncCallback::GetFNameForStatId() const
```

AST · строки 309–313

```
311 Объявляет — const static FLazyName StaticName("FBuoyancyManagerAsyncCallback");
312 Возвращает StaticName
```

<a id="sym-354587"></a>

## FBuoyancyManagerAsyncCallback::CreateAsyncAux_External

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 315 · function

```
void FBuoyancyManagerAsyncCallback::CreateAsyncAux_External(Chaos::FUniqueIdx HandleIndex,TUniquePtr<FBuoyancyComponentAsyncAux> && AsyncAux)
```

AST · строки 315–321

```
317 Вызывает GetSolver()->EnqueueCommandImmediate([this, HandleIndex, AsyncAux = MoveTemp(AsyncAux)]() mutable { BuoyancyComponentToAux_Internal.Add(HandleIndex, MoveTemp(AsyncAux)); })
```

<a id="sym-354588"></a>

## FBuoyancyManagerAsyncCallback::CreateAsyncAux_External::__anon33c6fd780102

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 318 · function

```
FBuoyancyManagerAsyncCallback::CreateAsyncAux_External::__anon33c6fd780102()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this, HandleIndex, AsyncAux = MoveTemp(AsyncAux)]
319 Вызывает BuoyancyComponentToAux_Internal.Add(HandleIndex, MoveTemp(AsyncAux))
```

<a id="sym-354589"></a>

## FBuoyancyManagerAsyncCallback::ClearAsyncAux_External

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 323 · function

```
void FBuoyancyManagerAsyncCallback::ClearAsyncAux_External(Chaos::FUniqueIdx HandleIndex)
```

AST · строки 323–329

```
325 Вызывает GetSolver()->EnqueueCommandImmediate([this, HandleIndex]() { BuoyancyComponentToAux_Internal.Remove(HandleIndex); })
```

<a id="sym-354590"></a>

## FBuoyancyManagerAsyncCallback::ClearAsyncAux_External::__anon33c6fd780202

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 326 · function

```
FBuoyancyManagerAsyncCallback::ClearAsyncAux_External::__anon33c6fd780202()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this, HandleIndex]
327 Вызывает BuoyancyComponentToAux_Internal.Remove(HandleIndex)
```

<a id="sym-354591"></a>

## FBuoyancyManagerAsyncCallback::OnPreSimulate_Internal

Plugins/Experimental/Water/Source/Runtime/Private/BuoyancyManager.cpp, строка 331 · function

```
void FBuoyancyManagerAsyncCallback::OnPreSimulate_Internal()
```

AST · строки 331–388

```
333 Объявляет — using namespace Chaos;
334 Объявляет — const FBuoyancyManagerAsyncInput* Input = GetConsumerInput_Internal();
335 Если (Input == nullptr)
337   Завершает вызов без значения
340 Объявляет — const int32 NumBuoyancyComponents = Input->Inputs.Num();
342 Объявляет — UWorld* World = Input->World.Get();
343 Если (World == nullptr)
346   Завершает вызов без значения
349 Объявляет — Chaos::FPhysicsSolver* PhysicsSolver = static_cast<Chaos::FPhysicsSolver*>(GetSolver());
350 Если (PhysicsSolver == nullptr)
352   Завершает вызов без значения
355 Объявляет — FBuoyancyManagerAsyncOutput& Output = GetProducerOutputData_Internal();
356 Вызывает Output.Outputs.AddDefaulted(NumBuoyancyComponents)
357 Записывает в Output.Timestamp значение Input->Timestamp
360 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < Input->Inputs.Num(); ++ObjectIdx)
362   Записывает в Output.Outputs[ObjectIdx] значение nullptr
364   Если (Input->Inputs[ObjectIdx] == nullptr)
366     Переходит к следующей итерации — continue;
368   Объявляет — const FBuoyancyComponentAsyncInput& BuoyancyComponentInput = *Input->Inputs[ObjectIdx];
370   Если (BuoyancyComponentInput.Proxy == nullptr)
372     Переходит к следующей итерации — continue;
375   Объявляет — Chaos::FRigidBodyHandle_Internal* Body_Internal = BuoyancyComponentInput.Proxy->GetPhysicsThreadAPI();
377   Если (Body_Internal == nullptr || Body_Internal->ObjectState() != Chaos::EObjectStateType::Dynamic)
379     Переходит к следующей итерации — continue;
382   Объявляет — bool bWake = false;
384   Объявляет — TUniquePtr<FBuoyancyComponentAsyncAux>* AuxPtr = BuoyancyComponentToAux_Internal.Find(Body_Internal->UniqueIdx());
385   Объявляет — FBuoyancyComponentAsyncAux* Aux = AuxPtr ? AuxPtr->Get() : nullptr;
386   Записывает в Output.Outputs[ObjectIdx] значение BuoyancyComponentInput.PreSimulate(World, GetDeltaTime_Internal(), GetSimTime_Internal(), Aux, Input->WaterBodyComponentToSolverData)
```

<a id="sym-354592"></a>

## UEnvQueryTest_InsideWaterBody::UEnvQueryTest_InsideWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/EnvQueryTest_InsideWaterBody.cpp, строка 10 · function

```
UEnvQueryTest_InsideWaterBody::UEnvQueryTest_InsideWaterBody(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Cost значение EEnvTestCost::High
14 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
15 Вызывает SetWorkOnFloatValues(false)
```

<a id="sym-354593"></a>

## UEnvQueryTest_InsideWaterBody::RunTest

Plugins/Experimental/Water/Source/Runtime/Private/EnvQueryTest_InsideWaterBody.cpp, строка 18 · function

```
void UEnvQueryTest_InsideWaterBody::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 18–58

```
20 Вызывает BoolValue.BindData(QueryInstance.Owner.Get(), QueryInstance.QueryID)
21 Объявляет — const bool bWantsInside = BoolValue.GetValue();
23 Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
25   Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
27   Объявляет — bool bInside = false;
28   Вызывает FWaterBodyManager::ForEachWaterBodyComponent(GetWorld(), [this, ItemLocation, &bInside](UWaterBodyComponent* WaterBodyComponent) { EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeImmersionDepth; if (bIncludeWaves) { QueryFlags |= EWaterBodyQueryFlags::IncludeWaves; if (bSimpleWaves) { QueryFlags |= EWaterBodyQueryFlags::SimpleWaves; } } if (bIgnoreExclusionVolumes) { QueryFlags |= EWaterBodyQueryFlags::IgnoreExclusionVolumes; } const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBodyComponent->TryQueryWaterInfoClosestToWorldLocation(ItemLocation, QueryFlags); if (QueryResult.HasValue() && QueryResult.GetValue().IsInWater()) { bInside = true; return false; } return true; })
56   Вызывает It.SetScore(TestPurpose, FilterType, bInside, bWantsInside)
```

<a id="sym-354594"></a>

## UEnvQueryTest_InsideWaterBody::RunTest::__anon6c8fd99e0102

Plugins/Experimental/Water/Source/Runtime/Private/EnvQueryTest_InsideWaterBody.cpp, строка 29 · function

```
UEnvQueryTest_InsideWaterBody::RunTest::__anon6c8fd99e0102(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 29–54

```
28 Захват лямбды — [this, ItemLocation, &bInside]
30 Объявляет — EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeImmersionDepth;
31 Если (bIncludeWaves)
33   Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::IncludeWaves
35   Если (bSimpleWaves)
37     Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::SimpleWaves
41 Если (bIgnoreExclusionVolumes)
43   Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::IgnoreExclusionVolumes
46 Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBodyComponent->TryQueryWaterInfoClosestToWorldLocation(ItemLocation, QueryFlags);
47 Если (QueryResult.HasValue() && QueryResult.GetValue().IsInWater())
49   Записывает в bInside значение true
50   Возвращает false
53 Возвращает true
```

<a id="sym-354595"></a>

## UEnvQueryTest_InsideWaterBody::GetDescriptionDetails

Plugins/Experimental/Water/Source/Runtime/Private/EnvQueryTest_InsideWaterBody.cpp, строка 60 · function

```
FText UEnvQueryTest_InsideWaterBody::GetDescriptionDetails() const
```

Возвращает результат DescribeBoolTestParams с аргументами "inside water body". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает DescribeBoolTestParams("inside water body")
```

<a id="sym-354596"></a>

## UGerstnerWaterWaveSubsystem::UGerstnerWaterWaveSubsystem

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 8 · function

```
UGerstnerWaterWaveSubsystem::UGerstnerWaterWaveSubsystem()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-354597"></a>

## UGerstnerWaterWaveSubsystem::Initialize

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 12 · function

```
void UGerstnerWaterWaveSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 12–17

```
14 Вызывает Super::Initialize(Collection)
16 Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UGerstnerWaterWaveSubsystem::BeginFrameCallback)
```

<a id="sym-354598"></a>

## UGerstnerWaterWaveSubsystem::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 20 · function

```
void UGerstnerWaterWaveSubsystem::Deinitialize()
```

AST · строки 20–27

```
22 Вызывает WaterViewExtensions.Empty()
24 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
26 Вызывает Super::Deinitialize()
```

<a id="sym-354599"></a>

## UGerstnerWaterWaveSubsystem::Register

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 29 · function

```
void UGerstnerWaterWaveSubsystem::Register(FWaterViewExtension * InViewExtension)
```

AST · строки 29–33

```
31 Вызывает check(!WaterViewExtensions.Contains(InViewExtension))
32 Вызывает WaterViewExtensions.Add(InViewExtension)
```

<a id="sym-354600"></a>

## UGerstnerWaterWaveSubsystem::Unregister

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 35 · function

```
void UGerstnerWaterWaveSubsystem::Unregister(FWaterViewExtension * InViewExtension)
```

AST · строки 35–39

```
37 Вызывает check(WaterViewExtensions.Contains(InViewExtension))
38 Вызывает WaterViewExtensions.Remove(InViewExtension)
```

<a id="sym-354601"></a>

## UGerstnerWaterWaveSubsystem::GetResourceSizeEx

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 41 · function

```
void UGerstnerWaterWaveSubsystem::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 41–46

```
43 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
45 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(WaterViewExtensions.GetAllocatedSize())
```

<a id="sym-354602"></a>

## UGerstnerWaterWaveSubsystem::BeginFrameCallback

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaveSubsystem.cpp, строка 48 · function

```
void UGerstnerWaterWaveSubsystem::BeginFrameCallback()
```

AST · строки 48–59

```
51 Если (bRebuildGPUData)
53   Перебор — for (FWaterViewExtension* WaterViewExtension : WaterViewExtensions)
55     Вызывает WaterViewExtension->MarkGPUDataDirty()
58 Записывает в bRebuildGPUData значение false
```

<a id="sym-354603"></a>

## FGerstnerWave::Recompute

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 14 · function

```
void FGerstnerWave::Recompute()
```

AST · строки 14–22

```
16 Объявляет — const float Gravity = 980.0f;
17 Объявляет — const float Dispersion = 2.0f * PI / WaveLength;
18 Записывает в WaveVector значение FVector2D(Direction.X, Direction.Y) * Dispersion
19 Записывает в WaveSpeed значение FMath::Sqrt(Dispersion * Gravity)
20 Записывает в WKA значение Amplitude * Dispersion
21 Записывает в Q значение Amplitude * (Steepness / WKA)
```

<a id="sym-354604"></a>

## UGerstnerWaterWaves::UGerstnerWaterWaves

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 26 · function

```
UGerstnerWaterWaves::UGerstnerWaterWaves()
```

AST · строки 26–35

```
29 Записывает в GerstnerWaveGenerator значение CreateDefaultSubobject<UGerstnerWaterWaveGeneratorSimple>(TEXT("WaterWaves"), /* bTransient = */false)
31 Если (!IsTemplate())
33   Вызывает RecomputeWaves(/* bAllowBPScript = */false)
```

<a id="sym-354605"></a>

## UGerstnerWaterWaves::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 37 · function

```
void UGerstnerWaterWaves::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 37–45

```
39 Вызывает Super::PostDuplicate(DuplicateMode)
41 Если (UGerstnerWaterWaveSubsystem* GerstnerWaterWaveSubsystem = GEngine ? GEngine->GetEngineSubsystem<UGerstnerWaterWaveSubsystem>() : nullptr)
43   Вызывает GerstnerWaterWaveSubsystem->RebuildGPUData()
```

<a id="sym-354606"></a>

## UGerstnerWaterWaves::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 48 · function

```
void UGerstnerWaterWaves::PostEditUndo()
```

AST · строки 48–53

```
50 Вызывает Super::PostEditUndo()
52 Вызывает RecomputeWaves(/* bAllowBPScript = */true)
```

<a id="sym-354607"></a>

## UGerstnerWaterWaves::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 55 · function

```
void UGerstnerWaterWaves::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 55–60

```
57 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
59 Вызывает RecomputeWaves(/* bAllowBPScript = */true)
```

<a id="sym-354608"></a>

## UGerstnerWaterWaves::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 63 · function

```
float UGerstnerWaterWaves::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

AST · строки 63–68

```
66 Объявляет — FVector WorldPosition(FLargeWorldRenderPosition(InPosition).GetOffset());
67 Возвращает GerstnerWaveEvaluation::GetWaveHeightAtPosition(GetGerstnerWaves(), WorldPosition, InTime, OutNormal, /*bBlendLWCTiles=*/true)
```

<a id="sym-354609"></a>

## UGerstnerWaterWaves::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 70 · function

```
float UGerstnerWaterWaves::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

AST · строки 70–75

```
73 Объявляет — FVector WorldPosition(FLargeWorldRenderPosition(InPosition).GetOffset());
74 Возвращает GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition(GetGerstnerWaves(), WorldPosition, InTime, /*bBlendLWCTiles=*/true)
```

<a id="sym-354610"></a>

## UGerstnerWaterWaves::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 77 · function

```
float UGerstnerWaterWaves::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth,float InTargetWaveMaskDepth) const
```

Возвращает результат GerstnerWaveEvaluation::GetWaveAttenuationFactor с аргументами InWaterDepth, InTargetWaveMaskDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает GerstnerWaveEvaluation::GetWaveAttenuationFactor(InWaterDepth, InTargetWaveMaskDepth)
```

<a id="sym-354611"></a>

## UGerstnerWaterWaves::RecomputeWaves

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 82 · function

```
void UGerstnerWaterWaves::RecomputeWaves(bool bAllowBPScript)
```

AST · строки 82–111

```
84 Вызывает GerstnerWaves.Empty()
85 Записывает в MaxWaveHeight значение 0.0f
88 Если (GerstnerWaveGenerator)
90   Если (bAllowBPScript)
92     Вызывает GerstnerWaveGenerator->GenerateGerstnerWaves(GerstnerWaves)
94   Иначе
96     Вызывает GerstnerWaveGenerator->GenerateGerstnerWaves_Implementation(GerstnerWaves)
100   Перебор — for (FGerstnerWave& Params : GerstnerWaves)
102     Вызывает Params.Recompute()
103     Обновляет MaxWaveHeight операцией += с Params.Amplitude
107 Если (UGerstnerWaterWaveSubsystem* GerstnerWaterWaveSubsystem = GEngine ? GEngine->GetEngineSubsystem<UGerstnerWaterWaveSubsystem>() : nullptr)
109   Вызывает GerstnerWaterWaveSubsystem->RebuildGPUData()
```

<a id="sym-354612"></a>

## UGerstnerWaterWaveGeneratorSimple::GenerateGerstnerWaves_Implementation

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 115 · function

```
void UGerstnerWaterWaveGeneratorSimple::GenerateGerstnerWaves_Implementation(TArray<FGerstnerWave> & OutWaves) const
```

AST · строки 115–139

```
117 Вызывает ensure(OutWaves.Num() == 0)
119 Объявляет — FRandomStream LocalSeed(Seed);
122 Цикл — for (int i = 0; i < NumWaves; ++i)
124   Объявляет — float Alpha = FMath::Clamp(1.f - ((float)i / (float)NumWaves) + LocalSeed.FRandRange(Randomness * (-1.0f / (float)NumWaves), Randomness * (1.0f / (float)NumWaves)), 0.0f, 1.0f);
126   Объявляет — FGerstnerWave& Params = OutWaves.AddDefaulted_GetRef();
128   Записывает в Params.Direction значение FVector(EForceInit::ForceInitToZero)
129   Вызывает FMath::SinCos(&Params.Direction.Y, &Params.Direction.X, FMath::DegreesToRadians((FVector::FReal)WindAngleDeg))
130   Если (i > 0)
132     Записывает в Params.Direction значение Params.Direction.RotateAngleAxis(LocalSeed.FRandRange(-DirectionAngularSpreadDeg, DirectionAngularSpreadDeg), FVector::UpVector)
135   Записывает в Params.WaveLength значение FMath::Lerp(MinWavelength, MaxWavelength, FMath::Pow(Alpha, WavelengthFalloff))
136   Записывает в Params.Amplitude значение FMath::Max(FMath::Lerp(MinAmplitude, MaxAmplitude, FMath::Pow(Alpha, AmplitudeFalloff)), 0.0001f)
137   Записывает в Params.Steepness значение FMath::Lerp(LargeWaveSteepness, SmallWaveSteepness, FMath::Pow((float)i / NumWaves, SteepnessFalloff))
```

<a id="sym-354613"></a>

## UGerstnerWaterWaveGeneratorSpectrum::GenerateGerstnerWaves_Implementation

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaterWaves.cpp, строка 143 · function

```
void UGerstnerWaterWaveGeneratorSpectrum::GenerateGerstnerWaves_Implementation(TArray<FGerstnerWave> & OutWaves) const
```

AST · строки 143–146

```
144 Пустое тело функции.
```

<a id="sym-354614"></a>

## __anone4a90b880111::BlendWaveBetweenLWCTiles

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaveEvaluation.cpp, строка 10 · function

```
void __anone4a90b880111::BlendWaveBetweenLWCTiles(const FGerstnerWave & InWaveParams,const FVector & InPosition,float InTime,float & WaveSin,float & WaveCos)
```

AST · строки 10–27

```
12 Объявляет — const FVector TileBorderDist = FVector(FLargeWorldRenderScalar::GetTileSize() * 0.5) - InPosition.GetAbs();
13 Объявляет — const double BlendZoneWidth = 400.0;
14 Если (TileBorderDist.X < BlendZoneWidth || TileBorderDist.Y < BlendZoneWidth)
16   Объявляет — const FVector2D BlendWorldPos = FVector2D(TileBorderDist.X, TileBorderDist.Y);
17   Объявляет — const double BlendAlpha = FMath::Clamp(BlendWorldPos.X / BlendZoneWidth, 0.0, 1.0) * FMath::Clamp(BlendWorldPos.Y / BlendZoneWidth, 0.0, 1.0);
19   Объявляет — const float WaveTime = InWaveParams.WaveSpeed * InTime;
20   Объявляет — const float BlendWavePos = FVector2D::DotProduct(BlendWorldPos, InWaveParams.WaveVector) - WaveTime;
21   Объявляет — float BlendWaveSin = 0.0f;
22   Объявляет — float BlendWaveCos = 0.0f;
23   Вызывает FMath::SinCos(&BlendWaveSin, &BlendWaveCos, BlendWavePos)
24   Записывает в WaveSin значение FMath::Lerp(BlendWaveSin, WaveSin, BlendAlpha)
25   Записывает в WaveCos значение FMath::Lerp(BlendWaveCos, WaveCos, BlendAlpha)
```

<a id="sym-354615"></a>

## GerstnerWaveEvaluation::GetWaveOffsetAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaveEvaluation.cpp, строка 32 · function

```
FVector GerstnerWaveEvaluation::GetWaveOffsetAtPosition(const FGerstnerWave & InWaveParams,const FVector & InPosition,float InTime,FVector & OutNormal,float & OutOffset1D,bool bBlendLWCTiles)
```

AST · строки 32–55

```
35 Объявляет — const float WaveTime = InWaveParams.WaveSpeed * InTime;
36 Объявляет — const float WavePosition = FVector2D::DotProduct(FVector2D(InPosition.X, InPosition.Y), InWaveParams.WaveVector) - WaveTime;
38 Объявляет — float WaveSin = 0, WaveCos = 0;
39 Вызывает FMath::SinCos(&WaveSin, &WaveCos, WavePosition)
41 Если (bBlendLWCTiles)
43   Вызывает BlendWaveBetweenLWCTiles(InWaveParams, InPosition, InTime, WaveSin, WaveCos)
46 Объявляет — FVector Offset;
47 Записывает в OutOffset1D значение -InWaveParams.Q * WaveSin
48 Записывает в Offset.X значение OutOffset1D * InWaveParams.Direction.X
49 Записывает в Offset.Y значение OutOffset1D * InWaveParams.Direction.Y
50 Записывает в Offset.Z значение WaveCos * InWaveParams.Amplitude
52 Записывает в OutNormal значение FVector(WaveSin * InWaveParams.WKA * InWaveParams.Direction.X, WaveSin * InWaveParams.WKA * InWaveParams.Direction.Y, /*WaveCos*InWaveParams.WKA*(InWaveParams.Steepness / InWaveParams.WKA)*/0.f)
54 Возвращает Offset
```

<a id="sym-354616"></a>

## GerstnerWaveEvaluation::GetSimpleWaveOffsetAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaveEvaluation.cpp, строка 57 · function

```
float GerstnerWaveEvaluation::GetSimpleWaveOffsetAtPosition(const FGerstnerWave & InWaveParams,const FVector & InPosition,float InTime,bool bBlendLWCTiles)
```

AST · строки 57–71

```
59 Объявляет — const float WaveTime = InWaveParams.WaveSpeed * InTime;
60 Объявляет — const float WavePosition = FVector2D::DotProduct(FVector2D(InPosition.X, InPosition.Y), InWaveParams.WaveVector) - WaveTime;
61 Объявляет — float WaveCos = FMath::Cos(WavePosition);
63 Если (bBlendLWCTiles)
65   Объявляет — float WaveSinDummy = 0.0f;
66   Вызывает BlendWaveBetweenLWCTiles(InWaveParams, InPosition, InTime, WaveSinDummy, WaveCos)
69 Объявляет — const float HeightOffset = WaveCos * InWaveParams.Amplitude;
70 Возвращает HeightOffset
```

<a id="sym-354617"></a>

## GerstnerWaveEvaluation::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaveEvaluation.cpp, строка 73 · function

```
float GerstnerWaveEvaluation::GetWaveHeightAtPosition(TArrayView<const FGerstnerWave> WaveParams,const FVector & InPosition,float InTime,FVector & OutNormal,bool bBlendLWCTiles)
```

AST · строки 73–135

```
76 Объявляет — float WaveHeight = 0.f;
77 Объявляет — FVector SummedNormal(ForceInitToZero);
79 Перебор — for (const FGerstnerWave& Params : WaveParams)
81   Объявляет — float FirstOffset1D;
82   Объявляет — FVector FirstNormal;
83   Объявляет — FVector FirstOffset = GetWaveOffsetAtPosition(Params, InPosition, InTime, FirstNormal, FirstOffset1D, bBlendLWCTiles);
86   Если (Params.Q != 0)
92     Объявляет — const float TwoPi = 2 * PI;
93     Объявляет — const float WaveTime = Params.WaveSpeed * InTime;
94     Объявляет — float Position1D = FVector2D::DotProduct(FVector2D(InPosition.X, InPosition.Y), Params.WaveVector) - WaveTime;
95     Объявляет — float MappedPosition1D = Position1D >= 0.f ? FMath::Fmod(Position1D, TwoPi) : TwoPi - FMath::Abs(FMath::Fmod(Position1D, TwoPi));
97     Объявляет — FVector SecondNormal;
98     Объявляет — float SecondOffset1D;
99     Объявляет — FVector GuessOffset;
100     Если (MappedPosition1D < PI)
102       Записывает в GuessOffset значение Params.Direction * Params.Q
104     Иначе
106       Записывает в GuessOffset значение -Params.Direction * Params.Q
108     Объявляет — const FVector GuessPosition = InPosition + GuessOffset;
109     Объявляет — FVector SecondOffset = GetWaveOffsetAtPosition(Params, GuessPosition, InTime, SecondNormal, SecondOffset1D, bBlendLWCTiles);
110     Обновляет SecondOffset1D операцией += с (MappedPosition1D < PI) ? Params.Q : -Params.Q
111     Если (!(MappedPosition1D < PI))
113       Вызывает Swap<FVector>(FirstOffset, SecondOffset)
114       Вызывает Swap<float>(FirstOffset1D, SecondOffset1D)
115       Вызывает Swap<FVector>(FirstNormal, SecondNormal)
117     Объявляет — const float LerpDenominator = (SecondOffset1D - FirstOffset1D);
118     Объявляет — float LerpVal = (0 - FirstOffset1D) / (LerpDenominator > 0.f ? LerpDenominator : 1.f);
119     Объявляет — const float FinalHeight = FMath::Lerp(FirstOffset.Z, SecondOffset.Z, LerpVal);
120     Объявляет — const FVector WaveNormal = FMath::Lerp(FirstNormal, SecondNormal, LerpVal);
122     Обновляет SummedNormal операцией += с WaveNormal
123     Обновляет WaveHeight операцией += с FinalHeight
125   Иначе
127     Обновляет SummedNormal операцией += с FirstNormal
128     Обновляет WaveHeight операцией += с FirstOffset.Z
131 Записывает в SummedNormal.Z значение 1.0f - SummedNormal.Z
132 Записывает в OutNormal значение SummedNormal.GetSafeNormal()
134 Возвращает WaveHeight
```

<a id="sym-354618"></a>

## GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaveEvaluation.cpp, строка 137 · function

```
float GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition(TArrayView<const FGerstnerWave> WaveParams,const FVector & InPosition,float InTime,bool bBlendLWCTiles)
```

AST · строки 137–147

```
139 Объявляет — float WaveHeight = 0.f;
141 Перебор — for (const FGerstnerWave& Wave : WaveParams)
143   Обновляет WaveHeight операцией += с GetSimpleWaveOffsetAtPosition(Wave, InPosition, InTime, bBlendLWCTiles)
146 Возвращает WaveHeight
```

<a id="sym-354619"></a>

## GerstnerWaveEvaluation::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Private/GerstnerWaveEvaluation.cpp, строка 149 · function

```
float GerstnerWaveEvaluation::GetWaveAttenuationFactor(float InWaterDepth,float InTargetWaveMaskDepth)
```

AST · строки 149–153

```
151 Объявляет — const float StrengthCoefficient = FMath::Exp(-FMath::Max(InWaterDepth, 0.0f) / (InTargetWaveMaskDepth / 2.0f));
152 Возвращает FMath::Clamp(1.f - StrengthCoefficient, 0.f, 1.f)
```

<a id="sym-354620"></a>

## ULakeCollisionComponent::ULakeCollisionComponent

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 28 · function

```
ULakeCollisionComponent::ULakeCollisionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–35

```
29 Инициализирует — : UPrimitiveComponent(ObjectInitializer)
31 Записывает в bHiddenInGame значение true
32 Записывает в bCastDynamicShadow значение false
33 Вызывает SetIgnoreStreamingManagerUpdate(true)
34 Записывает в bUseEditorCompositing значение true
```

<a id="sym-354621"></a>

## ULakeCollisionComponent::UpdateCollision

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 37 · function

```
void ULakeCollisionComponent::UpdateCollision(FVector InBoxExtent,bool bSplinePointsChanged)
```

AST · строки 37–57

```
39 Объявляет — bool bNeedsUpdatedBody = bSplinePointsChanged || CachedBodySetup == nullptr;
40 Если (BoxExtent != InBoxExtent)
42   Записывает в bNeedsUpdatedBody значение true
43   Записывает в BoxExtent значение InBoxExtent
44   Вызывает UpdateBounds()
47 Если (bNeedsUpdatedBody)
49   Вызывает UpdateBodySetup()
52 Если (bPhysicsStateCreated)
55   Вызывает BodyInstance.UpdateBodyScale(GetComponentTransform().GetScale3D(), true)
```

<a id="sym-354622"></a>

## ULakeCollisionComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 61 · function

```
FPrimitiveSceneProxy * ULakeCollisionComponent::CreateSceneProxy()
```

AST · строки 61–131

```
64 Операция — class FLakeCollisionSceneProxy final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FLakeCollisionSceneProxy(const ULakeCollisionComponent* InComponent) : FPrimitiveSceneProxy(InComponent) { bWillEverBeLit = false; if (InComponent->CachedBodySetup) { // copy the geometry for being able to access it on the render thread : AggregateGeom = InComponent->CachedBodySetup->AggGeom; } } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { const FMatrix& LocalToWorld = GetLocalToWorld(); const FTransform LocalToWorldTransform(LocalToWorld); const bool bDrawCollision = ViewFamily.EngineShowFlags.Collision && IsCollisionEnabled(); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; if (bDrawCollision && AllowDebugViewmodes()) { FColor CollisionColor(157, 149, 223, 255); const bool bPerHullColor = false; const bool bDrawSolid = false; AggregateGeom.GetAggGeom(LocalToWorldTransform, GetSelectionColor(CollisionColor, IsSelected(), IsHovered()).ToFColor(true), nullptr, bPerHullColor, bDrawSolid, AlwaysHasVelocity(), ViewIndex, Collector); } RenderBounds(Collector.GetPDI(ViewIndex), View->Family->EngineShowFlags, GetBounds(), IsSelected()); } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { // Should we draw this because collision drawing is enabled, and we have collision const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled(); FPrimitiveViewRelevance Result; Result.bDrawRelevance = IsShown(View) || bShowForCollision; Result.bDynamicRelevance = true; Result.bShadowRelevance = false; Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint(void) const override { return(sizeof(*this) + GetAllocatedSize()); } uint32 GetAllocatedSize(void) const { return FPrimitiveSceneProxy::GetAllocatedSize() + AggregateGeom.GetAllocatedSize(); } private: FKAggregateGeom AggregateGeom; }
130 Возвращает new FLakeCollisionSceneProxy(this)
```

<a id="sym-354623"></a>

## ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetTypeHash

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 67 · function

```
SIZE_T ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetTypeHash() const
```

AST · строки 67–71

```
69 Объявляет — static size_t UniquePointer;
70 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-354624"></a>

## ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::FLakeCollisionSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 73 · function

```
ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::FLakeCollisionSceneProxy(const ULakeCollisionComponent * InComponent)
```

AST · строки 73–83

```
74 Инициализирует — : FPrimitiveSceneProxy(InComponent)
76 Записывает в bWillEverBeLit значение false
78 Если (InComponent->CachedBodySetup)
81   Записывает в AggregateGeom значение InComponent->CachedBodySetup->AggGeom
```

<a id="sym-354625"></a>

## ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetDynamicMeshElements

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 85 · function

```
void ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 85–109

```
87 Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
88 Объявляет — const FTransform LocalToWorldTransform(LocalToWorld);
90 Объявляет — const bool bDrawCollision = ViewFamily.EngineShowFlags.Collision && IsCollisionEnabled();
92 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
94   Если (VisibilityMap & (1 << ViewIndex))
96     Объявляет — const FSceneView* View = Views[ViewIndex];
98     Если (bDrawCollision && AllowDebugViewmodes())
100       Объявляет — FColor CollisionColor(157, 149, 223, 255);
101       Объявляет — const bool bPerHullColor = false;
102       Объявляет — const bool bDrawSolid = false;
103       Вызывает AggregateGeom.GetAggGeom(LocalToWorldTransform, GetSelectionColor(CollisionColor, IsSelected(), IsHovered()).ToFColor(true), nullptr, bPerHullColor, bDrawSolid, AlwaysHasVelocity(), ViewIndex, Collector)
106     Вызывает RenderBounds(Collector.GetPDI(ViewIndex), View->Family->EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-354626"></a>

## ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetViewRelevance

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 111 · function

```
FPrimitiveViewRelevance ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 111–122

```
114 Объявляет — const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled();
116 Объявляет — FPrimitiveViewRelevance Result;
117 Записывает в Result.bDrawRelevance значение IsShown(View) || bShowForCollision
118 Записывает в Result.bDynamicRelevance значение true
119 Записывает в Result.bShadowRelevance значение false
120 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
121 Возвращает Result
```

<a id="sym-354627"></a>

## ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetMemoryFootprint

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 123 · function

```
uint32 ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 123–123

```
123 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-354628"></a>

## ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetAllocatedSize

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 124 · function

```
uint32 ULakeCollisionComponent::CreateSceneProxy::FLakeCollisionSceneProxy::GetAllocatedSize(void) const
```

AST · строки 124–124

```
124 Возвращает FPrimitiveSceneProxy::GetAllocatedSize() + AggregateGeom.GetAllocatedSize()
```

<a id="sym-354629"></a>

## ULakeCollisionComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 134 · function

```
FBoxSphereBounds ULakeCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 134–137

```
136 Возвращает FBoxSphereBounds(FBox(-BoxExtent, BoxExtent)).TransformBy(LocalToWorld)
```

<a id="sym-354630"></a>

## ULakeCollisionComponent::CreateLakeBodySetupIfNeeded

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 139 · function

```
void ULakeCollisionComponent::CreateLakeBodySetupIfNeeded()
```

AST · строки 139–150

```
141 Если (!IsValid(CachedBodySetup))
143   Записывает в CachedBodySetup значение NewObject<UBodySetup>(this, TEXT("BodySetup"))
144   Записывает в CachedBodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
148   Записывает в CachedBodySetup->BodySetupGuid значение FWaterUtils::StringToGuid(GetFullName(nullptr, EObjectFullNameFlags::IncludeClassPackage))
```

<a id="sym-354631"></a>

## TriangulateSimpleXYPlanarPolygon

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 152 · prototype

```
bool TriangulateSimpleXYPlanarPolygon(const TArray<FVector> & VertexPositions,TArray<FIntVector> & OutTriangles)
```

[Разбор связанной реализации](symbols-0355.md#sym-354633)

<a id="sym-354632"></a>

## ExtrudeZSimplePolygon

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 154 · function

```
void ExtrudeZSimplePolygon(const TArray<FVector> & InVertices,float BottomZ,float TopZ,TArray<FVector> & OutVertices,TArray<FIntVector> & OutTriangles)
```

AST · строки 154–201

```
157 Объявляет — int32 InVerticesNum = InVertices.Num();
158 Если (InVerticesNum < 3)
160   Вызывает OutVertices.Reset()
161   Вызывает OutTriangles.Reset()
162   Завершает вызов без значения
166 Объявляет — bool bTrianglesAreClockwise = TriangulateSimpleXYPlanarPolygon(InVertices, OutTriangles);
167 Если (bTrianglesAreClockwise)
169   Вызывает Swap(BottomZ, TopZ)
171 Объявляет — int32 TopTriNum = OutTriangles.Num();
174 Вызывает OutVertices.SetNum(2 * InVerticesNum)
175 Цикл — for (int32 InIdx = 0; InIdx < InVerticesNum; ++InIdx)
177   Записывает в OutVertices[InIdx] значение InVertices[InIdx]
178   Записывает в OutVertices[InIdx].Z значение BottomZ
179   Записывает в OutVertices[InVerticesNum + InIdx] значение InVertices[InIdx]
180   Записывает в OutVertices[InVerticesNum + InIdx].Z значение TopZ
184 Вызывает OutTriangles.SetNum(TopTriNum * 2 + InVerticesNum * 2)
185 Цикл — for (int32 TriIdx = 0; TriIdx < TopTriNum; TriIdx++)
187   Объявляет — FIntVector& TopTri = OutTriangles[TopTriNum + TriIdx];
188   Объявляет — const FIntVector& BottomTri = OutTriangles[TriIdx];
189   Записывает в TopTri.X значение BottomTri.X + InVerticesNum
191   Записывает в TopTri.Y значение BottomTri.Z + InVerticesNum
192   Записывает в TopTri.Z значение BottomTri.Y + InVerticesNum
196 Цикл — for (int32 NextIdx = 0, LastIdx = InVerticesNum - 1, SideTriIdx = TopTriNum * 2; NextIdx < InVerticesNum; LastIdx = NextIdx++)
198   Записывает в OutTriangles[SideTriIdx++] значение FIntVector(InVerticesNum + LastIdx, InVerticesNum + NextIdx, NextIdx)
199   Записывает в OutTriangles[SideTriIdx++] значение FIntVector(InVerticesNum + LastIdx, NextIdx, LastIdx)
```

<a id="sym-354633"></a>

## TriangulateSimpleXYPlanarPolygon

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 210 · function

```
bool TriangulateSimpleXYPlanarPolygon(const TArray<FVector> & VertexPositions,TArray<FIntVector> & OutTriangles)
```

AST · строки 210–356

```
213 Операция — struct Local { // returns 2*signed_area of the triangle formed by pts A, B, C static inline float XYArea2(const FVector& A, const FVector& B, const FVector& C) { return (A.X*B.Y - A.Y*B.X) + (B.X*C.Y - B.Y*C.X) + (C.X*A.Y - C.Y*A.X); } static inline bool XYIsTriangleFlipped(float OrientationSign, const FVector& A, const FVector& B, const FVector& C) { float XYSignedDoubleArea = XYArea2(A, B, C); return XYSignedDoubleArea * OrientationSign < 0; } static inline bool XYIsInsideTriangle(const FVector& A, const FVector& B, const FVector& C, const FVector& P) { float Sign1 = XYArea2(A, B, P); float Sign2 = XYArea2(B, C, P); float Sign3 = XYArea2(C, A, P); return (Sign1*Sign2 > 0) && (Sign2*Sign3 > 0) && (Sign3*Sign1 > 0); // true if all same (and non-zero) sign } }
235 Объявляет — int32 PolygonVertexCount = VertexPositions.Num();
236 Вызывает check(PolygonVertexCount >= 3)
240 Объявляет — double PolySignedArea = 0;
241 Цикл — for (int32 Idx = 0, LastIdx = PolygonVertexCount - 1; Idx < PolygonVertexCount; LastIdx = Idx++)
243   Объявляет — const FVector& v1 = VertexPositions[LastIdx];
244   Объявляет — const FVector& v2 = VertexPositions[Idx];
245   Обновляет PolySignedArea операцией += с v1.X*v2.Y - v1.Y*v2.X
247 Обновляет PolySignedArea операцией *= с 0.5
248 Объявляет — bool bIsClockwise = PolySignedArea < 0;
249 Объявляет — double OrientationSign = (bIsClockwise) ? -1.0 : 1.0;
251 Вызывает OutTriangles.Reset()
254 Если (PolygonVertexCount == 3)
256   Вызывает OutTriangles.Add(FIntVector(0, 1, 2))
257   Возвращает bIsClockwise
262 Объявляет — static TArray<int32> PrevVertexNumbers, NextVertexNumbers;
264 Вызывает PrevVertexNumbers.SetNumUninitialized(PolygonVertexCount, EAllowShrinking::No)
265 Вызывает NextVertexNumbers.SetNumUninitialized(PolygonVertexCount, EAllowShrinking::No)
267 Цикл — for (int32 VertexNumber = 0; VertexNumber < PolygonVertexCount; ++VertexNumber)
269   Записывает в PrevVertexNumbers[VertexNumber] значение VertexNumber - 1
270   Записывает в NextVertexNumbers[VertexNumber] значение VertexNumber + 1
272 Записывает в PrevVertexNumbers[0] значение PolygonVertexCount - 1
273 Записывает в NextVertexNumbers[PolygonVertexCount - 1] значение 0
276 Объявляет — int32 EarVertexNumber = 0;
277 Объявляет — int32 EarTestCount = 0;
278 Цикл — for (int32 RemainingVertexCount = PolygonVertexCount; RemainingVertexCount >= 3; )
280   Объявляет — bool bIsEar = true;
285   Если (RemainingVertexCount > 3 && EarTestCount < RemainingVertexCount)
287     Объявляет — const FVector& PrevVertexPosition = VertexPositions[PrevVertexNumbers[EarVertexNumber]];
288     Объявляет — const FVector& EarVertexPosition = VertexPositions[EarVertexNumber];
289     Объявляет — const FVector& NextVertexPosition = VertexPositions[NextVertexNumbers[EarVertexNumber]];
294     Если (!Local::XYIsTriangleFlipped( OrientationSign, PrevVertexPosition, EarVertexPosition, NextVertexPosition))
297       Объявляет — int32 TestVertexNumber = NextVertexNumbers[NextVertexNumbers[EarVertexNumber]];
299       Тело цикла — do
303         Объявляет — const FVector& TestVertexPosition = VertexPositions[TestVertexNumber];
304         Если (Local::XYIsInsideTriangle(PrevVertexPosition, EarVertexPosition, NextVertexPosition, TestVertexPosition))
306           Записывает в bIsEar значение false
307           Выходит из ближайшего цикла или switch — break;
310         Записывает в TestVertexNumber значение NextVertexNumbers[TestVertexNumber]
299       Условие продолжения — (TestVertexNumber != PrevVertexNumbers[EarVertexNumber])
313     Иначе
315       Записывает в bIsEar значение false
319   Если (bIsEar)
323     Объявляет — FIntVector& Triangle = OutTriangles.Emplace_GetRef();
324     Записывает в Triangle.X значение PrevVertexNumbers[EarVertexNumber]
325     Записывает в Triangle.Y значение EarVertexNumber
326     Записывает в Triangle.Z значение NextVertexNumbers[EarVertexNumber]
332     Записывает в NextVertexNumbers[PrevVertexNumbers[EarVertexNumber]] значение NextVertexNumbers[EarVertexNumber]
333     Записывает в PrevVertexNumbers[NextVertexNumbers[EarVertexNumber]] значение PrevVertexNumbers[EarVertexNumber]
334     Операция — --RemainingVertexCount
338     Записывает в EarVertexNumber значение PrevVertexNumbers[EarVertexNumber]
340     Записывает в EarTestCount значение 0
342   Иначе
346     Записывает в EarVertexNumber значение NextVertexNumbers[EarVertexNumber]
350     Операция — ++EarTestCount
354 Вызывает ensure(OutTriangles.Num() > 0)
355 Возвращает bIsClockwise
```

<a id="sym-354634"></a>

## TriangulateSimpleXYPlanarPolygon::Local::XYArea2

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 216 · function

```
float TriangulateSimpleXYPlanarPolygon::Local::XYArea2(const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 216–219

```
218 Возвращает (A.X*B.Y - A.Y*B.X) + (B.X*C.Y - B.Y*C.X) + (C.X*A.Y - C.Y*A.X)
```

<a id="sym-354635"></a>

## TriangulateSimpleXYPlanarPolygon::Local::XYIsTriangleFlipped

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 220 · function

```
bool TriangulateSimpleXYPlanarPolygon::Local::XYIsTriangleFlipped(float OrientationSign,const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 220–224

```
222 Объявляет — float XYSignedDoubleArea = XYArea2(A, B, C);
223 Возвращает XYSignedDoubleArea * OrientationSign < 0
```

<a id="sym-354636"></a>

## TriangulateSimpleXYPlanarPolygon::Local::XYIsInsideTriangle

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 225 · function

```
bool TriangulateSimpleXYPlanarPolygon::Local::XYIsInsideTriangle(const FVector & A,const FVector & B,const FVector & C,const FVector & P)
```

AST · строки 225–231

```
227 Объявляет — float Sign1 = XYArea2(A, B, P);
228 Объявляет — float Sign2 = XYArea2(B, C, P);
229 Объявляет — float Sign3 = XYArea2(C, A, P);
230 Возвращает (Sign1*Sign2 > 0) && (Sign2*Sign3 > 0) && (Sign3*Sign1 > 0)
```

<a id="sym-354637"></a>

## ULakeCollisionComponent::UpdateBodySetup

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 358 · function

```
void ULakeCollisionComponent::UpdateBodySetup()
```

AST · строки 358–443

```
360 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULakeCollisionComponent::UpdateBodySetup)
362 Вызывает CreateLakeBodySetupIfNeeded()
364 Объявляет — FGuid PreviousBodySetupGuid = CachedBodySetup->BodySetupGuid;
365 Вызывает CachedBodySetup->RemoveSimpleCollision()
367 Если (PreviousBodySetupGuid.IsValid())
369   Записывает в CachedBodySetup->BodySetupGuid значение PreviousBodySetupGuid
372 Объявляет — FMemMark Mark(FMemStack::Get());
374 Объявляет — TArray<FVector2D> SplineVerts;
376 Объявляет — AWaterBody* OwningBody = GetTypedOuter<AWaterBody>();
377 Если (OwningBody && OwningBody->GetWaterSpline())
379   Объявляет — const UWaterSplineComponent* SplineComp = OwningBody->GetWaterSpline();
381   Объявляет — const float MaxZ = -BoxExtent.Z;
382   Объявляет — const float MinZ = BoxExtent.Z;
385   Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
387   Объявляет — const int32 NumSteps = NumPoints + 1;
390   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResampleSpline)
392   Объявляет — TArray<FVector> PolyLineVertices;
393   Вызывает SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, FMath::Square(CVarWaterSplineResampleMaxDistance.GetValueOnGameThread()), PolyLineVertices)
395   Вызывает Algo::Transform(PolyLineVertices, SplineVerts, [this](const FVector& Vertex) { return FVector2D(GetComponentToWorld().InverseTransformPosition(Vertex)); })
398   Объявляет — TArray<FVector2D> CorrectedSplineVertices;
399   Вызывает FGeomTools2D::CorrectPolygonWinding(CorrectedSplineVertices, SplineVerts, false)
401   Объявляет — TArray<FVector2D> TriangulatedPolygonVertices;
402   Вызывает FGeomTools2D::TriangulatePoly(/*out*/TriangulatedPolygonVertices, SplineVerts, false)
404   Объявляет — TArray<FVector2D> OutCleanTris;
405   Вызывает FGeomTools2D::RemoveRedundantTriangles(OutCleanTris, TriangulatedPolygonVertices)
407   Объявляет — TArray<TArray<FVector2D>> ConvexHulls;
408   Вызывает FGeomTools2D::GenerateConvexPolygonsFromTriangles(ConvexHulls, OutCleanTris)
411   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateHull)
412   Перебор — for (const auto& Hull : ConvexHulls)
414     Объявляет — TArray<FVector> Hull3DVerts;
415     Вызывает Hull3DVerts.Reserve(Hull.Num())
417     Цикл — for (int32 PointIdx = 0; PointIdx < Hull.Num(); ++PointIdx)
419       Вызывает Hull3DVerts.Emplace(FVector(Hull[PointIdx], 0))
422     Если (Hull3DVerts.Num() > 2)
424       Объявляет — TArray<FVector> ExtrudedVerts;
425       Объявляет — TArray<FIntVector> Indices;
426       Вызывает ExtrudeZSimplePolygon(Hull3DVerts, MinZ, MaxZ, ExtrudedVerts, Indices)
428       Объявляет — FKConvexElem Convex;
429       Записывает в Convex.VertexData значение MoveTemp(ExtrudedVerts)
430       Вызывает Convex.UpdateElemBox()
432       Вызывает CachedBodySetup->AggGeom.ConvexElems.Add(Convex)
437   Вызывает CachedBodySetup->CreatePhysicsMeshes()
439   Вызывает RecreatePhysicsState()
441   Вызывает MarkRenderStateDirty()
```

<a id="sym-354638"></a>

## ULakeCollisionComponent::UpdateBodySetup::__anon90e581ef0102

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 395 · function

```
ULakeCollisionComponent::UpdateBodySetup::__anon90e581ef0102(const FVector& Vertex)
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — [this]
395 Возвращает FVector2D(GetComponentToWorld().InverseTransformPosition(Vertex))
```

<a id="sym-354639"></a>

## ULakeCollisionComponent::GetBodySetup

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 445 · function

```
UBodySetup * ULakeCollisionComponent::GetBodySetup()
```

AST · строки 445–448

```
447 Возвращает CachedBodySetup
```

<a id="sym-354640"></a>

## ULakeCollisionComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/Water/Source/Runtime/Private/LakeCollisionComponent.cpp, строка 451 · function

```
bool ULakeCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 451–463

```
453 Объявляет — const AWaterBody* OwningBody = GetTypedOuter<AWaterBody>();
454 Если (CachedBodySetup && OwningBody && OwningBody->GetWaterBodyComponent())
456   Объявляет — FTransform GeomTransform(GetComponentTransform());
457   Вызывает GeomTransform.AddToTranslation(OwningBody->GetWaterBodyComponent()->GetWaterNavCollisionOffset())
458   Вызывает GeomExport.ExportRigidBodySetup(*CachedBodySetup, GeomTransform)
459   Возвращает false
462 Возвращает true
```

<a id="sym-354641"></a>

## NDIWaterPrivate::FindClosestWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 45 · function

```
UWaterBodyComponent * NDIWaterPrivate::FindClosestWaterBody(UWorld * World,const FVector QueryLocation)
```

AST · строки 45–80

```
47 Если (World == nullptr)
49   Возвращает nullptr
52 Объявляет — const EWaterBodyQueryFlags QueryFlags = (EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::IncludeWaves);
53 Объявляет — UWaterBodyComponent* ClosestComponent = nullptr;
54 Объявляет — double ClosestWaterSq = 0.0f;
56 Цикл — for (TActorIterator<AWaterBody> It(World); It; ++It)
58   Объявляет — AWaterBody* WaterBody = *It;
59   Объявляет — UWaterBodyComponent* WaterComponent = WaterBody ? WaterBody->GetWaterBodyComponent() : nullptr;
60   Если (!WaterComponent)
62     Переходит к следующей итерации — continue;
65   Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> CurrentQueryResult = WaterComponent->TryQueryWaterInfoClosestToWorldLocation(QueryLocation, QueryFlags);
66   Если (!CurrentQueryResult.HasValue() || CurrentQueryResult.GetValue().IsInExclusionVolume())
68     Переходит к следующей итерации — continue;
71   Объявляет — const FVector WaterLocation = CurrentQueryResult.GetValue().GetWaterPlaneLocation();
72   Объявляет — const double DistanceSq = (WaterLocation - QueryLocation).SquaredLength();
73   Если (!ClosestComponent || DistanceSq < ClosestWaterSq)
75     Записывает в ClosestWaterSq значение DistanceSq
76     Записывает в ClosestComponent значение WaterComponent
79 Возвращает ClosestComponent
```

<a id="sym-354642"></a>

## NDIWaterPrivate::VMIsValid

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 82 · function

```
void NDIWaterPrivate::VMIsValid(FVectorVMExternalFunctionContext & Context)
```

AST · строки 82–92

```
84 Объявляет — VectorVM::FUserPtrHandler<FNDIWater_InstanceData> InstData(Context);
85 Объявляет — FNDIOutputParam<bool> OutIsValid(Context);
87 Объявляет — const bool bIsValid = InstData->WaterBodyComponent.IsValid();
88 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
90   Вызывает OutIsValid.SetAndAdvance(bIsValid)
```

<a id="sym-354643"></a>

## NDIWaterPrivate::VMGetWaterSurfaceInfo

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 94 · function

```
void NDIWaterPrivate::VMGetWaterSurfaceInfo(FVectorVMExternalFunctionContext & Context)
```

AST · строки 94–172

```
96 Вызывает QUICK_SCOPE_CYCLE_COUNTER(NiagaraDataInterfaceWater_GetWaterSurfaceInfo)
99 Объявляет — VectorVM::FUserPtrHandler<FNDIWater_InstanceData> InstData(Context);
100 Объявляет — FNDIInputParam<bool> InExecuteQuery(Context);
101 Объявляет — FNDIInputParam<FNiagaraPosition> InQueryPosition(Context);
102 Объявляет — FNDIInputParam<bool> InIncludeDepth(Context);
103 Объявляет — FNDIInputParam<bool> InIncludeWaves(Context);
104 Объявляет — FNDIInputParam<bool> InSimpleWaves(Context);
107 Объявляет — FNDIOutputParam<FNiagaraPosition> OutWaterPlanePosition(Context);
108 Объявляет — FNDIOutputParam<FVector3f> OutWaterPlaneNormal(Context);
109 Объявляет — FNDIOutputParam<FNiagaraPosition> OutWaterSurfacePosition(Context);
110 Объявляет — FNDIOutputParam<float> OutWaterDepth(Context);
111 Объявляет — FNDIOutputParam<FVector3f> OutWaterVelocity(Context);
112 Объявляет — FNDIOutputParam<bool> OutInExclusionVolume(Context);
114 Объявляет — UWaterBodyComponent* Component = InstData->WaterBodyComponent.Get();
115 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
117   Объявляет — const bool bExecuteQuery = InExecuteQuery.GetAndAdvance() && Component != nullptr;
118   Объявляет — const FVector3f QueryPosition = InQueryPosition.GetAndAdvance();
119   Объявляет — const bool bIncludeDepth = InIncludeDepth.GetAndAdvance();
120   Объявляет — const bool bIncludeWaves = InIncludeWaves.GetAndAdvance();
121   Объявляет — const bool bSimpleWaves = InSimpleWaves.GetAndAdvance();
122   Объявляет — const bool bDoDepthQuery = bIncludeDepth && GNiagaraWaterDepthQuerySupported;
124   Если (bExecuteQuery)
126     Объявляет — const EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeVelocity | (bDoDepthQuery ? EWaterBodyQueryFlags::ComputeDepth : EWaterBodyQueryFlags::None) | (bIncludeWaves ? EWaterBodyQueryFlags::IncludeWaves : EWaterBodyQueryFlags::None) | (bIncludeWaves && bSimpleWaves ? EWaterBodyQueryFlags::SimpleWaves : EWaterBodyQueryFlags::None);
134     Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = Component->TryQueryWaterInfoClosestToWorldLocation(InstData->LWCConverter.ConvertSimulationPositionToWorld(QueryPosition), QueryFlags);
135     Если (QueryResult.HasError())
137       Вызывает UE_LOGF(LogWater, Error, "WaterInfoQuery returned error :%ls", *UEnum::GetValueAsString(QueryResult.GetError()))
140     Если (!QueryResult.HasValue())
142       Переходит к следующей итерации — continue;
144     Объявляет — const FWaterBodyQueryResult& Query = QueryResult.GetValue();
146     Объявляет — const FVector3f WaterPlaneLocation = InstData->LWCConverter.ConvertWorldToSimulationPosition(Query .GetWaterPlaneLocation());
147     Объявляет — const FVector3f WaterSurfacePosition = InstData->LWCConverter.ConvertWorldToSimulationPosition(Query .GetWaterSurfaceLocation());
149     Объявляет — float DepthValue = bIncludeDepth ? InstData->SystemInstanceWaterDepth : 0.0f;
150     Если (bDoDepthQuery)
152       Записывает в DepthValue значение Query .GetWaterSurfaceDepth()
155     Вызывает OutWaterPlanePosition.SetAndAdvance(WaterPlaneLocation)
156     Вызывает OutWaterPlaneNormal.SetAndAdvance(FVector3f(Query .GetWaterPlaneNormal()))
157     Вызывает OutWaterSurfacePosition.SetAndAdvance(WaterSurfacePosition)
158     Вызывает OutWaterDepth.SetAndAdvance(DepthValue)
159     Вызывает OutWaterVelocity.SetAndAdvance(FVector3f(Query .GetVelocity()))
160     Вызывает OutInExclusionVolume.SetAndAdvance(Query .IsInExclusionVolume())
162   Иначе
164     Вызывает OutWaterPlanePosition.SetAndAdvance(FVector3f::ZeroVector)
165     Вызывает OutWaterPlaneNormal.SetAndAdvance(FVector3f::UpVector)
166     Вызывает OutWaterSurfacePosition.SetAndAdvance(FVector3f::ZeroVector)
167     Вызывает OutWaterDepth.SetAndAdvance(0.0f)
168     Вызывает OutWaterVelocity.SetAndAdvance(FVector3f::ZeroVector)
169     Вызывает OutInExclusionVolume.SetAndAdvance(false)
```

<a id="sym-354644"></a>

## UNiagaraDataInterfaceWater::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 187 · function

```
void UNiagaraDataInterfaceWater::PostInitProperties()
```

AST · строки 187–196

```
189 Вызывает Super::PostInitProperties()
191 Если (HasAnyFlags(RF_ClassDefaultObject))
193   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
194   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-354645"></a>

## UNiagaraDataInterfaceWater::GetFunctionsInternal

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 199 · function

```
void UNiagaraDataInterfaceWater::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 199–266

```
202 Объявляет — FNiagaraFunctionSignature & Sig = OutFunctions.AddDefaulted_GetRef();
203 Записывает в Sig.Name значение NDIWaterPrivate::IsValidName
204 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("Water"))
205 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
207 Записывает в Sig.bMemberFunction значение true
208 Записывает в Sig.bExperimental значение true
209 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceWater_IsValidDesc", "Returns true if we are reading from a valid water component, false if not."))
213 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
214 Записывает в Sig.Name значение NDIWaterPrivate::GetWaterSurfaceInfoName
215 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("Water"))
216 Вызывает Sig.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("ExecuteQuery")).SetValue(true)
217 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("QueryPosition"))
218 Вызывает Sig.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IncludeDepth")).SetValue(true)
219 Вызывает Sig.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IncludeWaves")).SetValue(true)
220 Вызывает Sig.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("SimpleWaves")).SetValue(true)
222 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("WaterPlanePosition"))
223 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("WaterPlaneNormal"))
224 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("WaterSurfacePosition"))
225 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("WaterDepth"))
226 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("WaterVelocity"))
227 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("InExclusionVolume"))
229 Записывает в Sig.bMemberFunction значение true
230 Записывает в Sig.bExperimental значение true
231 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceWater_GetWaterSurfaceInfo", "Get the water surface information at the provided world position."))
232 Вызывает Sig.SetInputDescription(Sig.Inputs[1], LOCTEXT("DataInterfaceWater_GetWaterSurfaceInfo_ExecuteQuery", "When disabled the water query will not run and the results are invalid / defaulted."))
236 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
237 Записывает в Sig.Name значение NDIWaterPrivate::GetWaterDataAtPointName
239 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("Water"))
240 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("WorldPosition"))
241 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Time"))
243 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("WaveHeight"))
244 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Depth"))
245 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity"))
246 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("SurfacePosition"))
247 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("SurfaceNormal"))
249 Записывает в Sig.bMemberFunction значение true
250 Записывает в Sig.bExperimental значение true
251 Записывает в Sig.bSoftDeprecatedFunction значение true
252 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceWater_GetWaterDataAtPoint", "Get the water data at the provided world position and time"))
256 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
257 Записывает в Sig.Name значение NDIWaterPrivate::GetWaveParamLookupTableName
258 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("Water"))
260 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Offset"))
262 Записывает в Sig.bMemberFunction значение true
263 Записывает в Sig.bExperimental значение true
264 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceWater_GetWaveParamLookupTableOffset", "Get the lookup table offset into the wave data texture for the data interface's water body"))
```

<a id="sym-354646"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 269 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceWater,GetWaterDataAtPoint)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-354647"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 270 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceWater,GetWaveParamLookupTableOffset)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-354648"></a>

## UNiagaraDataInterfaceWater::GetVMExternalFunction

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 272 · function

```
void UNiagaraDataInterfaceWater::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 272–296

```
274 Если (BindingInfo.Name == NDIWaterPrivate::IsValidName)
276   Записывает в OutFunc значение FVMExternalFunction::CreateStatic(&NDIWaterPrivate::VMIsValid)
278 Иначе
278   Если (BindingInfo.Name == NDIWaterPrivate::GetWaterSurfaceInfoName)
280     Записывает в OutFunc значение FVMExternalFunction::CreateStatic(&NDIWaterPrivate::VMGetWaterSurfaceInfo)
282   Иначе
282     Если (BindingInfo.Name == NDIWaterPrivate::GetWaterDataAtPointName)
284       Если (BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 11)
286         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceWater, GetWaterDataAtPoint)::Bind(this, OutFunc)
286         Операция — ;
289     Иначе
289       Если (BindingInfo.Name == NDIWaterPrivate::GetWaveParamLookupTableName)
291         Если (BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
293           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceWater, GetWaveParamLookupTableOffset)::Bind(this, OutFunc)
293           Операция — ;
```

<a id="sym-354649"></a>

## UNiagaraDataInterfaceWater::Equals

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 298 · function

```
bool UNiagaraDataInterfaceWater::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 298–310

```
300 Если (!Super::Equals(Other))
302   Возвращает false
304 Объявляет — const UNiagaraDataInterfaceWater* OtherTyped = CastChecked<const UNiagaraDataInterfaceWater>(Other);
305 Возвращает OtherTyped->bFindWaterBodyOnSpawn == bFindWaterBodyOnSpawn && OtherTyped->bEvaluateSystemDepth == bEvaluateSystemDepth && OtherTyped->bEvaluateSystemDepthPerFrame == bEvaluateSystemDepthPerFrame && OtherTyped->SourceBodyComponent == SourceBodyComponent
```

<a id="sym-354650"></a>

## UNiagaraDataInterfaceWater::CopyToInternal

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 312 · function

```
bool UNiagaraDataInterfaceWater::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 312–326

```
314 Если (!Super::CopyToInternal(Destination))
316   Возвращает false
319 Объявляет — UNiagaraDataInterfaceWater* OtherTyped = CastChecked<UNiagaraDataInterfaceWater>(Destination);
320 Записывает в OtherTyped->bFindWaterBodyOnSpawn значение bFindWaterBodyOnSpawn
321 Записывает в OtherTyped->bEvaluateSystemDepth значение bEvaluateSystemDepth
322 Записывает в OtherTyped->bEvaluateSystemDepthPerFrame значение bEvaluateSystemDepthPerFrame
323 Записывает в OtherTyped->SourceBodyComponent значение SourceBodyComponent
325 Возвращает true
```

<a id="sym-354651"></a>

## UNiagaraDataInterfaceWater::PerInstanceDataSize

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 328 · function

```
int32 UNiagaraDataInterfaceWater::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIWater_InstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает sizeof(FNDIWater_InstanceData)
```

<a id="sym-354652"></a>

## UNiagaraDataInterfaceWater::InitPerInstanceData

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 333 · function

```
bool UNiagaraDataInterfaceWater::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 333–344

```
335 Объявляет — FNDIWater_InstanceData* InstData = new (PerInstanceData) FNDIWater_InstanceData();
336 Записывает в InstData->bFindClosestBody значение bFindWaterBodyOnSpawn
337 Записывает в InstData->bEvaluateSystemDepth значение bEvaluateSystemDepth
338 Записывает в InstData->bEvaluateSystemDepthPerFrame значение bEvaluateSystemDepthPerFrame
339 Записывает в InstData->WaterBodyComponent значение nullptr
340 Записывает в InstData->WaterBodyChangeId значение SourceBodyChangeId - 1
341 Записывает в InstData->LWCConverter значение SystemInstance->GetLWCConverter()
343 Возвращает true
```

<a id="sym-354653"></a>

## UNiagaraDataInterfaceWater::DestroyPerInstanceData

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 346 · function

```
void UNiagaraDataInterfaceWater::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 346–350

```
348 Объявляет — FNDIWater_InstanceData* InstData = static_cast<FNDIWater_InstanceData*>(PerInstanceData);
349 Вызывает InstData->~FNDIWater_InstanceData()
```

<a id="sym-354654"></a>

## UNiagaraDataInterfaceWater::PerInstanceTick

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 352 · function

```
bool UNiagaraDataInterfaceWater::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 352–408

```
354 Вызывает check(SystemInstance)
355 Объявляет — FNDIWater_InstanceData* InstData = static_cast<FNDIWater_InstanceData*>(PerInstanceData);
357 Объявляет — bool bCalcDepth = bEvaluateSystemDepth && bEvaluateSystemDepthPerFrame;
360 Если (InstData->WaterBodyChangeId != SourceBodyChangeId)
364   Если (SourceBodyComponent.IsNull() && InstData->bFindClosestBody)
366     Объявляет — const FVector QueryLocation = SystemInstance->GetWorldTransform().GetTranslation();
367     Записывает в InstData->WaterBodyComponent значение NDIWaterPrivate::FindClosestWaterBody(SystemInstance->GetWorld(), QueryLocation)
369   Иначе
371     Объявляет — UObject* RawSourceBodyComponent = SourceBodyComponent.Get();
372     Если (AActor* SourceActor = Cast<AActor>(RawSourceBodyComponent))
374       Записывает в InstData->WaterBodyComponent значение SourceActor->GetComponentByClass<UWaterBodyComponent>()
376     Иначе
378       Записывает в InstData->WaterBodyComponent значение Cast<UWaterBodyComponent>(RawSourceBodyComponent)
381   Записывает в InstData->bFindClosestBody значение false
382   Записывает в InstData->WaterBodyChangeId значение SourceBodyChangeId
384   Записывает в bCalcDepth значение bEvaluateSystemDepth
387 Если (bCalcDepth)
389   Если (UWaterBodyComponent* WaterBodyComponent = InstData->WaterBodyComponent.Get())
391     Объявляет — const FVector QueryLocation = SystemInstance->GetWorldTransform().GetTranslation();
392     Объявляет — const EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeDepth;
394     Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBodyComponent->TryQueryWaterInfoClosestToWorldLocation(QueryLocation, QueryFlags);
395     Если (QueryResult.HasValue())
397       Записывает в InstData->SystemInstanceWaterDepth значение QueryResult.GetValue().IsInExclusionVolume() ? 0.0f : QueryResult.GetValue().GetWaterSurfaceDepth()
399     Иначе
399       Если (QueryResult.HasError())
401         Вызывает UE_LOGF(LogWater, Error, "NiagaraWaterDataInterface: attempting to compute the water body depth returned error: %ls", *UEnum::GetValueAsString(QueryResult.GetError()))
407 Возвращает false
```

<a id="sym-354655"></a>

## UNiagaraDataInterfaceWater::UpgradeFunctionCall

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 411 · function

```
bool UNiagaraDataInterfaceWater::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 411–428

```
413 Объявляет — bool bChanged = false;
416 Если (FunctionSignature.FunctionVersion < FNiagaraWaterDIFunctionVersion::LargeWorldCoordinates)
418   Если (FunctionSignature.Name == NDIWaterPrivate::GetWaterDataAtPointName && ensure(FunctionSignature.Inputs.Num() == 3) && ensure(FunctionSignature.Outputs.Num() == 5))
420     Вызывает FunctionSignature.Inputs[1].SetType(FNiagaraTypeDefinition::GetPositionDef())
421     Вызывает FunctionSignature.Outputs[3].SetType(FNiagaraTypeDefinition::GetPositionDef())
422     Записывает в bChanged значение true
425 Записывает в FunctionSignature.FunctionVersion значение FNiagaraWaterDIFunctionVersion::LatestVersion
427 Возвращает bChanged
```

<a id="sym-354656"></a>

## UNiagaraDataInterfaceWater::DrawDebugHud

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 432 · function

```
void UNiagaraDataInterfaceWater::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

AST · строки 432–444

```
434 Вызывает Super::DrawDebugHud(DebugHudContext)
436 Объявляет — const FNDIWater_InstanceData* InstanceData_GT = DebugHudContext.GetSystemInstance()->FindTypedDataInterfaceInstanceData<FNDIWater_InstanceData>(this);
437 Если (InstanceData_GT == nullptr)
439   Завершает вызов без значения
442 Объявляет — UWaterBodyComponent* WaterBodyComponent = InstanceData_GT->WaterBodyComponent.Get();
443 Вызывает DebugHudContext.GetOutputString().Appendf(TEXT("WaterBodyComponent(%s)"), *GetNameSafe(WaterBodyComponent))
```

<a id="sym-354657"></a>

## UNiagaraDataInterfaceWater::GetWaterDataAtPoint

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 447 · function

```
void UNiagaraDataInterfaceWater::GetWaterDataAtPoint(FVectorVMExternalFunctionContext & Context)
```

AST · строки 447–517

```
449 Вызывает QUICK_SCOPE_CYCLE_COUNTER(NiagaraDataInterfaceWater_GetWaterDataAtPoint)
451 Объявляет — VectorVM::FUserPtrHandler<FNDIWater_InstanceData> InstData(Context);
454 Объявляет — FNDIInputParam<FNiagaraPosition> WorldPos(Context);
455 Объявляет — FNDIInputParam<float> Time(Context);
458 Объявляет — FNDIOutputParam<float> OutHeight(Context);
459 Объявляет — FNDIOutputParam<float> OutDepth(Context);
460 Объявляет — FNDIOutputParam<FVector3f> OutVelocity(Context);
461 Объявляет — FNDIOutputParam<FNiagaraPosition> OutSurfacePos(Context);
462 Объявляет — FNDIOutputParam<FVector3f> OutSurfaceNormal(Context);
464 Объявляет — UWaterBodyComponent* Component = InstData->WaterBodyComponent.Get();
465 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
467   Объявляет — FWaterBodyQueryResult QueryResult;
469   Объявляет — bool bIsValid = false;
470   Если (Component != nullptr)
472     Объявляет — FVector QueryPos = InstData->LWCConverter.ConvertSimulationPositionToWorld(WorldPos.GetAndAdvance());
473     Объявляет — EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeVelocity | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::IncludeWaves;
478     Если (GNiagaraWaterDepthQuerySupported)
480       Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::ComputeDepth
483     Объявляет — TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> Query = Component->TryQueryWaterInfoClosestToWorldLocation(QueryPos, QueryFlags);
484     Если (Query.HasError())
486       Вызывает UE_LOGF(LogWater, Error, "WaterInfoQuery returned error :%ls", *UEnum::GetValueAsString(Query.GetError()))
489     Если (!Query.HasValue())
491       Переходит к следующей итерации — continue;
494     Записывает в QueryResult значение Query.GetValue()
496     Записывает в bIsValid значение !QueryResult.IsInExclusionVolume()
499   Объявляет — float DepthValue = InstData->SystemInstanceWaterDepth;
500   Если (GNiagaraWaterDepthQuerySupported)
502     Записывает в DepthValue значение QueryResult.GetWaterSurfaceDepth()
505   Вызывает OutHeight.SetAndAdvance(bIsValid ? QueryResult.GetWaveInfo().Height : 0.0f)
506   Вызывает OutDepth.SetAndAdvance(bIsValid ? DepthValue : 0.0f)
507   Вызывает OutVelocity.SetAndAdvance(bIsValid ? FVector3f(QueryResult.GetVelocity()) : FVector3f::ZeroVector)
510   Объявляет — const FVector& AdjustedSurfaceLoc = bIsValid ? QueryResult.GetWaterSurfaceLocation() : FVector::ZeroVector;
511   Вызывает OutSurfacePos.SetAndAdvance(InstData->LWCConverter.ConvertWorldToSimulationPosition(AdjustedSurfaceLoc))
513   Вызывает OutSurfaceNormal.SetAndAdvance(bIsValid ? FVector3f(QueryResult.GetWaterSurfaceNormal()) : FVector3f::UpVector)
515   Вызывает Time.GetAndAdvance()
```

<a id="sym-354658"></a>

## UNiagaraDataInterfaceWater::GetWaveParamLookupTableOffset

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 519 · function

```
void UNiagaraDataInterfaceWater::GetWaveParamLookupTableOffset(FVectorVMExternalFunctionContext & Context)
```

AST · строки 519–540

```
522 Объявляет — VectorVM::FUserPtrHandler<FNDIWater_InstanceData> InstData(Context);
525 Объявляет — VectorVM::FExternalFuncRegisterHandler<int> OutLookupTableOffset(Context);
526 Если (UWaterBodyComponent* Component = InstData->WaterBodyComponent.Get())
528   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
530     Записывает в *OutLookupTableOffset.GetDestAndAdvance() значение Component->GetWaterBodyIndex()
533 Иначе
535   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
537     Записывает в *OutLookupTableOffset.GetDestAndAdvance() значение 0
```

<a id="sym-354659"></a>

## UNiagaraDataInterfaceWater::SetWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraDataInterfaceWater.cpp, строка 542 · function

```
void UNiagaraDataInterfaceWater::SetWaterBodyComponent(UWaterBodyComponent * InWaterBodyComponent)
```

AST · строки 542–546

```
544 Записывает в SourceBodyComponent значение InWaterBodyComponent
545 Операция — ++SourceBodyChangeId
```

<a id="sym-354660"></a>

## UNiagaraWaterFunctionLibrary::SetWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/NiagaraWaterFunctionLibrary.cpp, строка 11 · function

```
void UNiagaraWaterFunctionLibrary::SetWaterBodyComponent(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 11–45

```
13 Если (!NiagaraSystem)
15   Вызывает UE_LOGF(LogWater, Warning, "NiagaraSystem in \"Set Water Body Component\" is NULL, OverrideName \"%ls\" and WaterBodyComponent \"%ls\", skipping.", *OverrideName, WaterBodyComponent ? *WaterBodyComponent->GetOwner()->GetActorNameOrLabel() : TEXT("NULL"))
16   Завершает вызов без значения
19 Если (!WaterBodyComponent)
21   Вызывает UE_LOGF(LogWater, Warning, "WaterBodyComponent in \"Set Water Body Component\" is NULL, OverrideName \"%ls\" and NiagaraSystem \"%ls\", skipping.", *OverrideName, *NiagaraSystem->GetOwner()->GetActorNameOrLabel())
22   Завершает вызов без значения
26 Объявляет — const FNiagaraParameterStore& OverrideParameters = NiagaraSystem->GetOverrideParameters();
28 Объявляет — FNiagaraVariable Variable(FNiagaraTypeDefinition(UNiagaraDataInterfaceWater::StaticClass()), *OverrideName);
30 Объявляет — int32 Index = OverrideParameters.IndexOf(Variable);
31 Если (Index == INDEX_NONE)
33   Вызывает UE_LOGF(LogWater, Warning, "Could not find index of variable \"%ls\" in the OverrideParameters map of NiagaraSystem \"%ls\".", *OverrideName, *NiagaraSystem->GetOwner()->GetActorNameOrLabel())
34   Завершает вызов без значения
37 Объявляет — UNiagaraDataInterfaceWater* WaterInterface = Cast<UNiagaraDataInterfaceWater>(OverrideParameters.GetDataInterface(Index));
38 Если (!WaterInterface)
40   Вызывает UE_LOGF(LogWater, Warning, "Did not find a matching Water Data Interface variable named \"%ls\" in the User variables of NiagaraSystem \"%ls\" .", *OverrideName, *NiagaraSystem->GetOwner()->GetActorNameOrLabel())
41   Завершает вызов без значения
44 Вызывает WaterInterface->SetWaterBodyComponent(WaterBodyComponent)
```

<a id="sym-354661"></a>

## UOceanCollisionComponent::UOceanCollisionComponent

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 22 · function

```
UOceanCollisionComponent::UOceanCollisionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–29

```
23 Инициализирует — : UPrimitiveComponent(ObjectInitializer)
25 Записывает в bHiddenInGame значение true
26 Записывает в bCastDynamicShadow значение false
27 Вызывает SetIgnoreStreamingManagerUpdate(true)
28 Записывает в bUseEditorCompositing значение true
```

<a id="sym-354662"></a>

## UOceanCollisionComponent::InitializeFromConvexElements

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 32 · function

```
void UOceanCollisionComponent::InitializeFromConvexElements(const TArray<FKConvexElem> & ConvexElements)
```

AST · строки 32–43

```
34 Объявляет — bool bNeedsUpdatedBody = true;
36 Вызывает UpdateBodySetup(ConvexElements)
38 Если (bPhysicsStateCreated)
41   Вызывает BodyInstance.UpdateBodyScale(GetComponentTransform().GetScale3D(), true)
```

<a id="sym-354663"></a>

## UOceanCollisionComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 48 · function

```
FBoxSphereBounds UOceanCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 48–51

```
50 Возвращает FBoxSphereBounds(BoundingBox).TransformBy(LocalToWorld)
```

<a id="sym-354664"></a>

## UOceanCollisionComponent::CreateOceanBodySetupIfNeeded

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 54 · function

```
void UOceanCollisionComponent::CreateOceanBodySetupIfNeeded()
```

AST · строки 54–65

```
56 Если (!IsValid(CachedBodySetup))
58   Записывает в CachedBodySetup значение NewObject<UBodySetup>(this, TEXT("BodySetup"))
59   Записывает в CachedBodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
63   Записывает в CachedBodySetup->BodySetupGuid значение FWaterUtils::StringToGuid(GetFullName(nullptr, EObjectFullNameFlags::IncludeClassPackage))
```

<a id="sym-354665"></a>

## UOceanCollisionComponent::UpdateBodySetup

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 68 · function

```
void UOceanCollisionComponent::UpdateBodySetup(const TArray<FKConvexElem> & ConvexElements)
```

AST · строки 68–118

```
70 Вызывает CreateOceanBodySetupIfNeeded()
72 Объявляет — FGuid PreviousBodySetupGuid = CachedBodySetup->BodySetupGuid;
73 Вызывает CachedBodySetup->RemoveSimpleCollision()
75 Объявляет — FMemMark Mark(FMemStack::Get());
77 Записывает в CachedBodySetup->AggGeom.ConvexElems значение ConvexElements
78 Записывает в CachedBodySetup->bHasCookedCollisionData значение true
82 Вызывает CachedBodySetup->InvalidatePhysicsData()
85 Если (PreviousBodySetupGuid.IsValid())
87   Записывает в CachedBodySetup->BodySetupGuid значение PreviousBodySetupGuid
90 Вызывает CachedBodySetup->CreatePhysicsMeshes()
98 Перебор — for (FKConvexElem& Elem : CachedBodySetup->AggGeom.ConvexElems)
100   Объявляет — int32 NumHullVerts = Elem.VertexData.Num();
101   Объявляет — TArray<Chaos::FConvex::FVec3Type> ConvexVertices;
102   Вызывает ConvexVertices.SetNum(NumHullVerts)
103   Цикл — for (int32 VertIndex = 0; VertIndex < NumHullVerts; ++VertIndex)
105     Записывает в ConvexVertices[VertIndex] значение Elem.VertexData[VertIndex]
108   Объявляет — Chaos::FConvexPtr ChaosConvex( new Chaos::FConvex(ConvexVertices, 0.0f));
109   Вызывает Elem.SetConvexMeshObject(MoveTemp(ChaosConvex))
112 Вызывает RecreatePhysicsState()
114 Вызывает MarkRenderStateDirty()
116 Записывает в BoundingBox значение CachedBodySetup->AggGeom.CalcAABB(FTransform::Identity)
117 Вызывает UpdateBounds()
```

<a id="sym-354666"></a>

## UOceanCollisionComponent::GetBodySetup

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 120 · function

```
UBodySetup * UOceanCollisionComponent::GetBodySetup()
```

AST · строки 120–123

```
122 Возвращает CachedBodySetup
```

<a id="sym-354667"></a>

## UOceanCollisionComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 127 · function

```
FPrimitiveSceneProxy * UOceanCollisionComponent::CreateSceneProxy()
```

AST · строки 127–197

```
130 Операция — class FOceanCollisionSceneProxy final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FOceanCollisionSceneProxy(const UOceanCollisionComponent* InComponent) : FPrimitiveSceneProxy(InComponent) { bWillEverBeLit = false; if (InComponent->CachedBodySetup) { // copy the geometry for being able to access it on the render thread : AggregateGeom = InComponent->CachedBodySetup->AggGeom; } } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { const FMatrix& LocalToWorld = GetLocalToWorld(); const FTransform LocalToWorldTransform(LocalToWorld); const bool bDrawCollision = ViewFamily.EngineShowFlags.Collision && IsCollisionEnabled(); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; if (bDrawCollision && AllowDebugViewmodes()) { FColor CollisionColor(157, 149, 223, 255); const bool bPerHullColor = false; const bool bDrawSolid = false; AggregateGeom.GetAggGeom(LocalToWorldTransform, GetSelectionColor(CollisionColor, IsSelected(), IsHovered()).ToFColor(true), nullptr, bPerHullColor, bDrawSolid, AlwaysHasVelocity(), ViewIndex, Collector); } RenderBounds(Collector.GetPDI(ViewIndex), View->Family->EngineShowFlags, GetBounds(), IsSelected()); } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { // Should we draw this because collision drawing is enabled, and we have collision const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled(); FPrimitiveViewRelevance Result; Result.bDrawRelevance = IsShown(View) || bShowForCollision; Result.bDynamicRelevance = true; Result.bShadowRelevance = false; Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint(void) const override { return(sizeof(*this) + GetAllocatedSize()); } uint32 GetAllocatedSize(void) const { return FPrimitiveSceneProxy::GetAllocatedSize() + AggregateGeom.GetAllocatedSize(); } private: FKAggregateGeom AggregateGeom; }
196 Возвращает new FOceanCollisionSceneProxy(this)
```

<a id="sym-354668"></a>

## UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetTypeHash

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 133 · function

```
SIZE_T UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetTypeHash() const
```

AST · строки 133–137

```
135 Объявляет — static size_t UniquePointer;
136 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-354669"></a>

## UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::FOceanCollisionSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 139 · function

```
UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::FOceanCollisionSceneProxy(const UOceanCollisionComponent * InComponent)
```

AST · строки 139–149

```
140 Инициализирует — : FPrimitiveSceneProxy(InComponent)
142 Записывает в bWillEverBeLit значение false
144 Если (InComponent->CachedBodySetup)
147   Записывает в AggregateGeom значение InComponent->CachedBodySetup->AggGeom
```

<a id="sym-354670"></a>

## UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetDynamicMeshElements

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 151 · function

```
void UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 151–175

```
153 Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
154 Объявляет — const FTransform LocalToWorldTransform(LocalToWorld);
156 Объявляет — const bool bDrawCollision = ViewFamily.EngineShowFlags.Collision && IsCollisionEnabled();
158 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
160   Если (VisibilityMap & (1 << ViewIndex))
162     Объявляет — const FSceneView* View = Views[ViewIndex];
164     Если (bDrawCollision && AllowDebugViewmodes())
166       Объявляет — FColor CollisionColor(157, 149, 223, 255);
167       Объявляет — const bool bPerHullColor = false;
168       Объявляет — const bool bDrawSolid = false;
169       Вызывает AggregateGeom.GetAggGeom(LocalToWorldTransform, GetSelectionColor(CollisionColor, IsSelected(), IsHovered()).ToFColor(true), nullptr, bPerHullColor, bDrawSolid, AlwaysHasVelocity(), ViewIndex, Collector)
172     Вызывает RenderBounds(Collector.GetPDI(ViewIndex), View->Family->EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-354671"></a>

## UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetViewRelevance

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 177 · function

```
FPrimitiveViewRelevance UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 177–188

```
180 Объявляет — const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled();
182 Объявляет — FPrimitiveViewRelevance Result;
183 Записывает в Result.bDrawRelevance значение IsShown(View) || bShowForCollision
184 Записывает в Result.bDynamicRelevance значение true
185 Записывает в Result.bShadowRelevance значение false
186 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
187 Возвращает Result
```

<a id="sym-354672"></a>

## UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetMemoryFootprint

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 189 · function

```
uint32 UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 189–189

```
189 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-354673"></a>

## UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetAllocatedSize

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 190 · function

```
uint32 UOceanCollisionComponent::CreateSceneProxy::FOceanCollisionSceneProxy::GetAllocatedSize(void) const
```

AST · строки 190–190

```
190 Возвращает FPrimitiveSceneProxy::GetAllocatedSize() + AggregateGeom.GetAllocatedSize()
```

<a id="sym-354674"></a>

## UOceanCollisionComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 201 · function

```
bool UOceanCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 201–213

```
203 Объявляет — const AWaterBody* OwningBody = GetTypedOuter<AWaterBody>();
204 Если (CachedBodySetup && OwningBody && OwningBody->GetWaterBodyComponent())
206   Объявляет — FTransform GeomTransform(GetComponentTransform());
207   Вызывает GeomTransform.AddToTranslation(OwningBody->GetWaterBodyComponent()->GetWaterNavCollisionOffset())
208   Вызывает GeomExport.ExportRigidBodySetup(*CachedBodySetup, GeomTransform)
209   Возвращает false
212 Возвращает true
```

<a id="sym-354675"></a>

## UOceanBoxCollisionComponent::UOceanBoxCollisionComponent

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 217 · function

```
UOceanBoxCollisionComponent::UOceanBoxCollisionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 217–220

```
218 Инициализирует — : Super(ObjectInitializer)
219 Пустое тело функции.
```

<a id="sym-354676"></a>

## UOceanBoxCollisionComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/Water/Source/Runtime/Private/OceanCollisionComponent.cpp, строка 222 · function

```
bool UOceanBoxCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 222–233

```
224 Объявляет — const AWaterBody* OwningBody = GetTypedOuter<AWaterBody>();
225 Если (ShapeBodySetup && OwningBody && OwningBody->GetWaterBodyComponent())
227   Объявляет — FTransform GeomTransform(GetComponentTransform());
228   Вызывает GeomTransform.AddToTranslation(OwningBody->GetWaterBodyComponent()->GetWaterNavCollisionOffset())
229   Вызывает GeomExport.ExportRigidBodySetup(*ShapeBodySetup, GeomTransform)
230   Возвращает false
232 Возвращает true
```

<a id="sym-354677"></a>

## AWaterBody::AWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 45 · function

```
AWaterBody::AWaterBody(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–87

```
46 Инициализирует — : Super(ObjectInitializer) , WaterBodyRiverComponentClass(UWaterBodyRiverComponent::StaticClass()) , WaterBodyLakeComponentClass(UWaterBodyLakeComponent::StaticClass()) , WaterBodyOceanComponentClass(UWaterBodyOceanComponent::StaticClass()) , WaterBodyCustomComponentClass(UWaterBodyCustomComponent::StaticClass())
52 Вызывает SetCanBeDamaged(false)
53 Записывает в bNetLoadOnClient значение true
55 Записывает в SplineComp значение CreateDefaultSubobject<UWaterSplineComponent>(TEXT("WaterSpline"))
56 Вызывает SplineComp->SetMobility(EComponentMobility::Static)
58 Записывает в WaterSplineMetadata значение ObjectInitializer.CreateDefaultSubobject<UWaterSplineMetadata>(this, TEXT("WaterSplineMetadata"))
59 Вызывает WaterSplineMetadata->Reset(3)
60 Вызывает WaterSplineMetadata->AddPoint(0.0f)
61 Вызывает WaterSplineMetadata->AddPoint(1.0f)
62 Вызывает WaterSplineMetadata->AddPoint(2.0f)
65 Записывает в RootComponent значение SplineComp
67 Записывает в WaterInfoMeshComponent значение CreateDefaultSubobject<UWaterBodyInfoMeshComponent>(TEXT("WaterInfoMeshComponent"))
68 Вызывает WaterInfoMeshComponent->SetMobility(EComponentMobility::Static)
69 Вызывает WaterInfoMeshComponent->SetupAttachment(RootComponent)
70 Записывает в WaterInfoMeshComponent->bIsDilatedMesh значение false
72 Записывает в DilatedWaterInfoMeshComponent значение CreateDefaultSubobject<UWaterBodyInfoMeshComponent>(TEXT("DilatedWaterInfoMeshComponent"))
73 Вызывает DilatedWaterInfoMeshComponent->SetMobility(EComponentMobility::Static)
74 Вызывает DilatedWaterInfoMeshComponent->SetupAttachment(RootComponent)
75 Записывает в DilatedWaterInfoMeshComponent->bIsDilatedMesh значение true
77 Ветка препроцессора — #if WITH_EDITORONLY_DATA
78   Записывает в bAffectsLandscape_DEPRECATED значение true
79   Записывает в CollisionProfileName_DEPRECATED значение GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterCollisionProfileName()
81   Записывает в WaterMID_DEPRECATED значение nullptr
82   Записывает в TargetWaveMaskDepth_DEPRECATED значение 2048.f
83   Записывает в bCanAffectNavigation_DEPRECATED значение false
84   Записывает в bFillCollisionUnderWaterBodiesForNavmesh_DEPRECATED значение false
```

<a id="sym-354678"></a>

## AWaterBody::PreRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 89 · function

```
void AWaterBody::PreRegisterAllComponents()
```

AST · строки 89–110

```
91 Вызывает Super::PreRegisterAllComponents()
93 Вызывает SetRootComponent(WaterBodyComponent)
94 Если (SplineComp)
96   Вызывает SplineComp->AttachToComponent(WaterBodyComponent, FAttachmentTransformRules::KeepRelativeTransform)
99 Если (IsValid(WaterInfoMeshComponent))
101   Вызывает WaterInfoMeshComponent->SetMobility(WaterBodyComponent->Mobility)
102   Вызывает WaterInfoMeshComponent->AttachToComponent(WaterBodyComponent, FAttachmentTransformRules::SnapToTargetIncludingScale)
105 Если (IsValid(DilatedWaterInfoMeshComponent))
107   Вызывает DilatedWaterInfoMeshComponent->SetMobility(WaterBodyComponent->Mobility)
108   Вызывает DilatedWaterInfoMeshComponent->AttachToComponent(WaterBodyComponent, FAttachmentTransformRules::SnapToTargetIncludingScale)
```

<a id="sym-354679"></a>

## AWaterBody::NotifyActorBeginOverlap

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 112 · function

```
void AWaterBody::NotifyActorBeginOverlap(AActor * OtherActor)
```

AST · строки 112–119

```
114 Вызывает Super::NotifyActorBeginOverlap(OtherActor)
115 Если (UBuoyancyComponent* BuoyancyComponent = OtherActor->FindComponentByClass<UBuoyancyComponent>())
117   Вызывает BuoyancyComponent->EnteredWaterBody(GetWaterBodyComponent())
```

<a id="sym-354680"></a>

## AWaterBody::NotifyActorEndOverlap

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 121 · function

```
void AWaterBody::NotifyActorEndOverlap(AActor * OtherActor)
```

AST · строки 121–128

```
123 Вызывает Super::NotifyActorEndOverlap(OtherActor)
124 Если (UBuoyancyComponent* BuoyancyComponent = OtherActor->FindComponentByClass<UBuoyancyComponent>())
126   Вызывает BuoyancyComponent->ExitedWaterBody(GetWaterBodyComponent())
```

<a id="sym-354681"></a>

## AWaterBody::PreInitializeComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 130 · function

```
void AWaterBody::PreInitializeComponents()
```

AST · строки 130–140

```
132 Вызывает Super::PreInitializeComponents()
134 Вызывает check(WaterBodyComponent != nullptr)
136 Объявляет — FOnWaterBodyChangedParams Params;
137 Записывает в Params.bShapeOrPositionChanged значение true
138 Записывает в Params.bWeightmapSettingsChanged значение true
139 Вызывает WaterBodyComponent->UpdateAll(Params)
```

<a id="sym-354682"></a>

## AWaterBody::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 143 · function

```
void AWaterBody::PostEditMove(bool bFinished)
```

AST · строки 143–172

```
145 Вызывает Super::PostEditMove(bFinished)
148 Если (!IsValid(WaterBodyComponent))
150   Завершает вызов без значения
155 Если (GetWorld() && GetWorld()->IsBeingCleanedUp())
157   Завершает вызов без значения
160 Вызывает WaterBodyComponent->FixupEditorTransform()
162 Если (bFinished)
164   Вызывает WaterBodyComponent->UpdateWaterHeight()
167 Объявляет — FOnWaterBodyChangedParams Params;
168 Записывает в Params.PropertyChangedEvent.ChangeType значение bFinished ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive
169 Записывает в Params.bShapeOrPositionChanged значение true
170 Записывает в Params.bUserTriggered значение true
171 Вызывает WaterBodyComponent->OnWaterBodyChanged(Params)
```

<a id="sym-354683"></a>

## AWaterBody::PreEditChange

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 174 · function

```
void AWaterBody::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 174–183

```
176 Вызывает Super::PreEditChange(PropertyThatWillChange)
178 Объявляет — const FName PropertyName = PropertyThatWillChange ? PropertyThatWillChange->GetFName() : NAME_None;
179 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterBody, WaterWaves))
181   Вызывает WaterBodyComponent->RegisterOnUpdateWavesData(WaterWaves, /* bRegister = */false)
```

<a id="sym-354684"></a>

## AWaterBody::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 185 · function

```
void AWaterBody::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 185–211

```
187 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
189 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(AWaterBody, WaterBodyType))
191   Объявляет — UWaterBodyComponent* OldComponent = WaterBodyComponent;
192   Вызывает InitializeBody()
193   Вызывает UEditorEngine::CopyPropertiesForUnrelatedObjects(OldComponent, WaterBodyComponent)
195 Иначе
195   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(AWaterBody, WaterWaves))
199     Если (!IsTemplate())
201       Вызывает WaterBodyComponent->RegisterOnUpdateWavesData(WaterWaves, /* bRegister = */true)
203       Вызывает WaterBodyComponent->RequestGPUWaveDataUpdate()
205       Объявляет — FOnWaterBodyChangedParams Params;
207       Записывает в Params.bShapeOrPositionChanged значение true
208       Вызывает WaterBodyComponent->OnWaterBodyChanged(Params)
```

<a id="sym-354685"></a>

## AWaterBody::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 213 · function

```
void AWaterBody::PostDuplicate(bool bDuplicateForPIE)
```

Передаёт управление Super::PostDuplicate с аргументами bDuplicateForPIE. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-354686"></a>

## AWaterBody::SetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 219 · function

```
void AWaterBody::SetWaterWaves(UWaterWavesBase * InWaterWaves)
```

Передаёт управление SetWaterWavesInternal с аргументами InWaterWaves. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает SetWaterWavesInternal(InWaterWaves)
```

<a id="sym-354687"></a>

## AWaterBody::SetWaterWavesInternal

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 224 · function

```
void AWaterBody::SetWaterWavesInternal(UWaterWavesBase * InWaterWaves)
```

AST · строки 224–245

```
226 Если (InWaterWaves != WaterWaves)
228   Ветка препроцессора — #if WITH_EDITOR
229     Вызывает WaterBodyComponent->RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */false)
232   Записывает в WaterWaves значение InWaterWaves
234   Ветка препроцессора — #if WITH_EDITOR
235     Вызывает WaterBodyComponent->RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */true)
238   Вызывает WaterBodyComponent->RequestGPUWaveDataUpdate()
240   Объявляет — FOnWaterBodyChangedParams Params;
242   Записывает в Params.bShapeOrPositionChanged значение true
243   Вызывает WaterBodyComponent->OnWaterBodyChanged(Params)
```

<a id="sym-354688"></a>

## AWaterBody::CleanupInvalidStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 247 · function

```
void AWaterBody::CleanupInvalidStaticMeshComponents()
```

AST · строки 247–253

```
249 Вызывает WaterBodyStaticMeshComponents.SetNum(Algo::RemoveIf(WaterBodyStaticMeshComponents, [](const TObjectPtr<UWaterBodyStaticMeshComponent>& StaticMeshComponent) { return !IsValid(StaticMeshComponent); }))
```

<a id="sym-354689"></a>

## AWaterBody::CleanupInvalidStaticMeshComponents::__anon0e44c9dd0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 250 · function

```
AWaterBody::CleanupInvalidStaticMeshComponents::__anon0e44c9dd0102(const TObjectPtr<UWaterBodyStaticMeshComponent>& StaticMeshComponent)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — []
251 Возвращает !IsValid(StaticMeshComponent)
```

<a id="sym-354690"></a>

## AWaterBody::SetWaterBodyStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 255 · function

```
void AWaterBody::SetWaterBodyStaticMeshComponents(TArrayView<TObjectPtr<UWaterBodyStaticMeshComponent>> NewComponentList,TConstArrayView<TObjectPtr<UWaterBodyStaticMeshComponent>> ComponentsToUnregister)
```

AST · строки 255–263

```
257 Перебор — for (const TObjectPtr<UWaterBodyStaticMeshComponent>& StaticMeshComponent : ComponentsToUnregister)
259   Вызывает StaticMeshComponent.Get()->UnregisterComponent()
260   Вызывает StaticMeshComponent.Get()->DestroyComponent()
262 Записывает в WaterBodyStaticMeshComponents значение NewComponentList
```

<a id="sym-354691"></a>

## GetWaterBodyComponentName

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 265 · function

```
FName GetWaterBodyComponentName(EWaterBodyType Type)
```

AST · строки 265–281

```
267 Выбор ветви — switch (Type)
269   Ветка EWaterBodyType::River
270     Возвращает FName(TEXT("WaterBodyRiverComponent"))
271   Ветка EWaterBodyType::Lake
272     Возвращает FName(TEXT("WaterBodyLakeComponent"))
273   Ветка EWaterBodyType::Ocean
274     Возвращает FName(TEXT("WaterBodyOceanComponent"))
275   Ветка EWaterBodyType::Transition
276     Возвращает FName(TEXT("WaterBodyCustomComponent"))
277   Ветка default
278     Вызывает checkf(false, TEXT("Invalid Water Body Type"))
279     Возвращает FName(TEXT("WaterBodyUnknownComponent"))
```

<a id="sym-354692"></a>

## AWaterBody::InitializeBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 283 · function

```
void AWaterBody::InitializeBody()
```

AST с фрагментами · строки 283–398

```
285 Объявляет — const UWaterRuntimeSettings* WaterSettings = GetDefault<UWaterRuntimeSettings>();
286 Вызывает check(WaterSettings != nullptr)
288 Объявляет — UClass* WaterBodyComponentClass = nullptr;
289 Объявляет — UWaterBodyComponent* Template = nullptr;
292 Если (IsTemplate() || GetClass()->GetDefaultObject<AWaterBody>()->GetWaterBodyType() != GetWaterBodyType())
294   Выбор ветви — switch (GetWaterBodyType())
296     Ветка EWaterBodyType::River
297       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WaterBodyComponentClass = WaterSettings->GetWaterBodyRiverComponentClass().Get();
299       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (WaterBodyComponentClass) { UE_LOGF(LogWater, Error, "Found non-null deprecated setting for %ls water bodies. Global WaterBodyComponent class overrides are no longer supported. Please create a new WaterBodyActor class within the same plugin as the component class to override the setting.", *UEnum::GetValueAsString(GetWaterBodyType()));
304   Операция — else { WaterBodyComponentClass = WaterBodyRiverComponentClass.Get()
308 Выходит из ближайшего цикла или switch — break;
309 Ветка EWaterBodyType::Lake
310   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WaterBodyComponentClass = WaterSettings->GetWaterBodyLakeComponentClass().Get();
312   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (WaterBodyComponentClass) { UE_LOGF(LogWater, Error, "Found non-null deprecated setting for %ls water bodies. Global WaterBodyComponent class overrides are no longer supported. Please create a new WaterBodyActor class within the same plugin as the component class to override the setting.", *UEnum::GetValueAsString(GetWaterBodyType()));
```

<a id="sym-354693"></a>

## AWaterBody::DeprecateData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 400 · function

```
void AWaterBody::DeprecateData()
```

AST с фрагментами · строки 400–616

```
408 Ветка препроцессора — #if WITH_EDITORONLY_DATA
409   Если (SplineComp)
411     Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MoveWaterMetadataToActor)
413       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (SplineComp->SplineCurves.Metadata_DEPRECATED)
416       Объявляет — UWaterSplineMetadata* OldSplineMetadata = Cast<UWaterSplineMetadata>(SplineComp->SplineCurves.Metadata_DEPRECATED);
417       Записывает в SplineComp->SplineCurves.Metadata_DEPRECATED значение nullptr
418       Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
429   Если (WaterBodyType == EWaterBodyType::Lake && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ReplaceLakeCollision)
431     Объявляет — TArray<UPrimitiveComponent*> LocalCollisionComponents = WaterBodyComponent->GetCollisionComponents();
433     Цикл — for (auto It = LocalCollisionComponents.CreateIterator(); It; ++It)
435       Если (UBoxComponent* OldLakeCollision = Cast<UBoxComponent>(*It))
437         Вызывает OldLakeCollision->ConditionalPostLoad()
439         Вызывает OldLakeCollision->DestroyComponent()
441         Вызывает OldLakeCollision->Rename(TEXT("LakeCollision_Old"), this, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
442         Вызывает It.RemoveCurrent()
447   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FixUpUnderwaterPostProcessMaterial)
451     Если (UnderwaterPostProcessSettings_DEPRECATED.UnderwaterPostProcessMaterial_DEPRECATED)
453       Записывает в UnderwaterPostProcessMaterial_DEPRECATED значение UnderwaterPostProcessSettings_DEPRECATED.UnderwaterPostProcessMaterial_DEPRECATED
455     Иначе
455       Если (UnderwaterPostProcessSettings_DEPRECATED.PostProcessSettings.WeightedBlendables.Array.Num() > 0)
457         Записывает в UnderwaterPostProcessMaterial_DEPRECATED значение Cast<UMaterialInterface>(UnderwaterPostProcessSettings_DEPRECATED.PostProcessSettings.WeightedBlendables.Array[0].Object)
458         Вызывает UnderwaterPostProcessSettings_DEPRECATED.PostProcessSettings.WeightedBlendables.Array.Empty()
461     Если (UnderwaterPostProcessMaterial_DEPRECATED)
463       Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(UnderwaterPostProcessMaterial_DEPRECATED))
465         Записывает в UnderwaterPostProcessMaterial_DEPRECATED значение MID->GetMaterial()
472   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::WaterBodyRefactor)
475     Если (UClass* WaterBodyClass = GetClass())
477       Если (WaterBodyClass->ClassGeneratedBy != nullptr)
479         Объявляет — FStructProperty* OldWaveStructProperty = nullptr;
480         Цикл — for (FProperty* BPProperty = WaterBodyClass->PropertyLink; BPProperty != nullptr; BPProperty = BPProperty->PropertyLinkNext)
482           Объявляет — const FString WaveSpectrumSettingsName(TEXT("Wave Spectrum Settings"));
483           Если (BPProperty->GetName() == WaveSpectrumSettingsName)
485             Записывает в OldWaveStructProperty значение CastField<FStructProperty>(BPProperty)
486             Выходит из ближайшего цикла или switch — break;
490         Если (OldWaveStructProperty != nullptr)
492           Объявляет — void* OldPropertyOnWaveSpectrumSettings = OldWaveStructProperty->ContainerPtrToValuePtr<void>(this);
494           Объявляет — EObjectFlags NewFlags = GetMaskedFlags(RF_PropagateToSubObjects) | RF_Transactional;
495           Объявляет — UGerstnerWaterWaves* GerstnerWaves = NewObject<UGerstnerWaterWaves>(this, MakeUniqueObjectName(this, UGerstnerWaterWaves::StaticClass(), TEXT("GestnerWaterWaves")), NewFlags);
496           Объявляет — UClass* NewGerstnerClass = UGerstnerWaterWaveGeneratorSimple::StaticClass();
497           Объявляет — UGerstnerWaterWaveGeneratorSimple* GerstnerWavesGenerator = NewObject<UGerstnerWaterWaveGeneratorSimple>(this, MakeUniqueObjectName(this, NewGerstnerClass, TEXT("GestnerWaterWavesGenerator")), NewFlags);
498           Записывает в GerstnerWaves->GerstnerWaveGenerator значение GerstnerWavesGenerator
499           Записывает в WaterWaves значение GerstnerWaves
501           Цикл — for (FProperty* NewProperty = NewGerstnerClass->PropertyLink; NewProperty != nullptr; NewProperty = NewProperty->PropertyLinkNext)
503             Объявляет — void* NewPropertyOnGerstnerWavesGenerator = NewProperty->ContainerPtrToValuePtr<void>(GerstnerWavesGenerator);
506             Цикл — for (TFieldIterator<FProperty> OldIt(OldWaveStructProperty->Struct); OldIt; ++OldIt)
508               Объявляет — FProperty* OldProperty = *OldIt;
509               Объявляет — void* OldPropertyToCopy = OldProperty->ContainerPtrToValuePtr<void>(OldPropertyOnWaveSpectrumSettings);
510               Если ((OldProperty->GetName().Contains(NewProperty->GetName())) || (OldProperty->GetName().Contains(FString(TEXT("MaxWaves"))) && (NewProperty->GetName() == FString(TEXT("NumWaves")))))
513                 Вызывает OldProperty->CopySingleValue(NewPropertyOnGerstnerWavesGenerator, OldPropertyToCopy)
514                 Выходит из ближайшего цикла или switch — break;
516               Иначе
516                 Если (OldProperty->GetName().Contains(FString(TEXT("DominantWaveDirection"))) && (NewProperty->GetName() == FString(TEXT("WindAngleDeg"))))
518                   Объявляет — FVector2D Direction2D;
519                   Вызывает OldProperty->CopySingleValue(&Direction2D, OldPropertyToCopy)
520                   Объявляет — FVector Direction(Direction2D, 0.0f);
521                   Объявляет — FRotator Rotator = Direction.Rotation();
522                   Записывает в GerstnerWavesGenerator->WindAngleDeg значение Rotator.Yaw
523                   Выходит из ближайшего цикла или switch — break;
532   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::FixupUnserializedGerstnerWaves)
535     Если (WaterBodyComponent->HasWaves())
537       Вызывает check(WaterWaves != nullptr)
538       Если (UGerstnerWaterWaves* GerstnerWaterWaves = Cast<UGerstnerWaterWaves>(WaterWaves->GetWaterWaves()))
540         Вызывает GerstnerWaterWaves->ConditionalPostLoad()
541         Вызывает GerstnerWaterWaves->RecomputeWaves(/*bAllowBPScript = */false)
546   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::MoveTerrainCarvingSettingsToWater)
553     Операция — #define COPY_SIMILAR_SETTINGS(MemberName) \ static_assert(sizeof(WaterHeightmapSettings_DEPRECATED.MemberName) == sizeof(TerrainCarvingSettings_DEPRECATED.MemberName), "Both old and new settings struct should be exactly similar"); \ FMemory::Memcpy((void*)&WaterHeightmapSettings_DEPRECATED.MemberName, (void*)&TerrainCarvingSettings_DEPRECATED.MemberName, sizeof(WaterHeightmapSettings_DEPRECATED.MemberName));
557     Вызывает COPY_SIMILAR_SETTINGS(BlendMode)
558     Вызывает COPY_SIMILAR_SETTINGS(FalloffSettings)
559     Вызывает COPY_SIMILAR_SETTINGS(Effects.Blurring)
560     Вызывает COPY_SIMILAR_SETTINGS(Effects.CurlNoise)
562     Записывает в WaterHeightmapSettings_DEPRECATED.Effects.Displacement.DisplacementHeight значение TerrainCarvingSettings_DEPRECATED.Effects.Displacement.DisplacementHeight
563     Записывает в WaterHeightmapSettings_DEPRECATED.Effects.Displacement.DisplacementTiling значение TerrainCarvingSettings_DEPRECATED.Effects.Displacement.DisplacementTiling
564     Записывает в WaterHeightmapSettings_DEPRECATED.Effects.Displacement.Texture значение TerrainCarvingSettings_DEPRECATED.Effects.Displacement.Texture
565     Записывает в WaterHeightmapSettings_DEPRECATED.Effects.Displacement.Midpoint значение TerrainCarvingSettings_DEPRECATED.Effects.Displacement.Midpoint
566     Записывает в WaterHeightmapSettings_DEPRECATED.Effects.Displacement.Channel значение TerrainCarvingSettings_DEPRECATED.Effects.Displacement.Channel
567     Записывает в WaterHeightmapSettings_DEPRECATED.Effects.Displacement.WeightmapInfluence значение TerrainCarvingSettings_DEPRECATED.Effects.Displacement.WeightmapInfluence
568     Вызывает COPY_SIMILAR_SETTINGS(Effects.SmoothBlending)
569     Вызывает COPY_SIMILAR_SETTINGS(Effects.Terracing)
570     Записывает в WaterHeightmapSettings_DEPRECATED.Priority_DEPRECATED значение TerrainCarvingSettings_DEPRECATED.Priority
573   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_DefaultSubObject))
575     Если (WaterWaves && (!WaterWaves->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_DefaultSubObject)) && (WaterWaves->GetOuter() != this))
577       Вызывает WaterWaves->ClearFlags(RF_Public)
579       Вызывает WaterWaves->Rename(nullptr, this, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
583   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentRefactor)
585     Вызывает check(WaterBodyComponent && WaterBodyComponent->GetWaterBodyType() == GetWaterBodyType())
586     Вызывает check(SplineComp)
588     Записывает в WaterBodyComponent->Mobility значение SplineComp->Mobility
589     Записывает в WaterBodyComponent->PhysicalMaterial_DEPRECATED значение PhysicalMaterial_DEPRECATED
590     Записывает в WaterBodyComponent->TargetWaveMaskDepth значение TargetWaveMaskDepth_DEPRECATED
591     Записывает в WaterBodyComponent->MaxWaveHeightOffset значение MaxWaveHeightOffset_DEPRECATED
592     Записывает в WaterBodyComponent->bFillCollisionUnderWaterBodiesForNavmesh_DEPRECATED значение bFillCollisionUnderWaterBodiesForNavmesh_DEPRECATED
593     Записывает в WaterBodyComponent->UnderwaterPostProcessSettings значение UnderwaterPostProcessSettings_DEPRECATED
594     Записывает в WaterBodyComponent->CurveSettings значение CurveSettings_DEPRECATED
595     Вызывает WaterBodyComponent->SetWaterMaterial(WaterMaterial_DEPRECATED)
596     Вызывает WaterBodyComponent->SetUnderwaterPostProcessMaterial(UnderwaterPostProcessMaterial_DEPRECATED)
597     Записывает в WaterBodyComponent->WaterHeightmapSettings значение WaterHeightmapSettings_DEPRECATED
598     Записывает в WaterBodyComponent->LayerWeightmapSettings значение LayerWeightmapSettings_DEPRECATED
599     Записывает в WaterBodyComponent->bAffectsLandscape значение bAffectsLandscape_DEPRECATED
600     Записывает в WaterBodyComponent->bGenerateCollisions_DEPRECATED значение bGenerateCollisions_DEPRECATED
601     Записывает в WaterBodyComponent->WaterMeshOverride значение WaterMeshOverride_DEPRECATED
602     Записывает в WaterBodyComponent->OverlapMaterialPriority значение OverlapMaterialPriority_DEPRECATED
603     Записывает в WaterBodyComponent->CollisionProfileName_DEPRECATED значение CollisionProfileName_DEPRECATED
604     Записывает в WaterBodyComponent->WaterMID значение WaterMID_DEPRECATED
605     Записывает в WaterBodyComponent->UnderwaterPostProcessMID значение UnderwaterPostProcessMID_DEPRECATED
606     Записывает в WaterBodyComponent->Islands_DEPRECATED значение Islands_DEPRECATED
607     Записывает в WaterBodyComponent->ExclusionVolumes_DEPRECATED значение ExclusionVolumes_DEPRECATED
608     Записывает в WaterBodyComponent->bCanAffectNavigation_DEPRECATED значение bCanAffectNavigation_DEPRECATED
609     Записывает в WaterBodyComponent->WaterNavAreaClass значение WaterNavAreaClass_DEPRECATED
610     Записывает в WaterBodyComponent->ShapeDilation значение ShapeDilation_DEPRECATED
613     Вызывает WaterBodyComponent->DeprecateData()
```

<a id="sym-354694"></a>

## AWaterBody::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 618 · function

```
void AWaterBody::PostInitProperties()
```

AST · строки 618–623

```
620 Вызывает Super::PostInitProperties()
622 Вызывает InitializeBody()
```

<a id="sym-354695"></a>

## AWaterBody::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 625 · function

```
void AWaterBody::Serialize(FArchive & Ar)
```

AST · строки 625–639

```
627 Вызывает Super::Serialize(Ar)
629 Вызывает Ar.UsingCustomVersion(FWaterCustomVersion::GUID)
631 Если (Ar.IsLoading() && !Ar.IsTransacting())
633   Вызывает InitializeBody()
635   Ветка препроцессора — #if WITH_EDITORONLY_DATA
636     Вызывает DeprecateData()
```

<a id="sym-354696"></a>

## AWaterBody::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 641 · function

```
void AWaterBody::PostLoad()
```

AST · строки 641–666

```
643 Вызывает Super::PostLoad()
645 Вызывает InitializeBody()
647 Ветка препроцессора — #if WITH_EDITORONLY_DATA
648   Если (SplineComp)
651     Если (WaterSplineMetadata)
653       Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
654       Вызывает WaterSplineMetadata->Fixup(NumPoints, SplineComp)
658   Вызывает DeprecateData()
660   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentRefactor)
662     Вызывает WaterBodyComponent->SetRelativeTransform(SplineComp->GetRelativeTransform())
663     Вызывает SplineComp->ResetRelativeTransform()
```

<a id="sym-354697"></a>

## AWaterBody::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 668 · function

```
void AWaterBody::PostRegisterAllComponents()
```

AST · строки 668–722

```
670 Вызывает Super::PostRegisterAllComponents()
672 Если (IsValid(WaterBodyComponent))
674   Объявляет — FOnWaterBodyChangedParams Params;
675   Записывает в Params.bShapeOrPositionChanged значение true
676   Записывает в Params.bWeightmapSettingsChanged значение true
677   Вызывает WaterBodyComponent->UpdateAll(Params)
678   Вызывает WaterBodyComponent->UpdateMaterialInstances()
680   Ветка препроцессора — #if WITH_EDITOR
682     Объявляет — TArray<UPrimitiveComponent*> LocalCollisionComponents = WaterBodyComponent->GetCollisionComponents();
683     Цикл — for (auto It = LocalCollisionComponents.CreateIterator(); It; ++It)
685       Если (UActorComponent* CollisionComponent = Cast<UActorComponent>(*It))
687         Вызывает CollisionComponent->SetNetAddressable()
695   Объявляет — FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(GetWorld());
696   Если (Manager && !IsTemplate() && (WaterBodyComponent->WaterBodyIndex == INDEX_NONE))
698     Записывает в WaterBodyComponent->WaterBodyIndex значение Manager->AddWaterBodyComponent(WaterBodyComponent)
699     Записывает в WaterBodyIndex значение WaterBodyComponent->WaterBodyIndex
704   Вызывает WaterBodyComponent->UpdateMaterialInstances()
706   Ветка препроцессора — #if WITH_EDITOR
708     Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyStaticMeshComponents)
710       Вызывает WaterBodyComponent->UpdateWaterBodyRenderData()
714   Вызывает WaterBodyComponent->OnPostRegisterAllComponents()
717   Если (WaterBodyComponent->IsNavigationRelevant())
719     Вызывает FNavigationSystem::UpdateActorAndComponentData(*this)
```

<a id="sym-354698"></a>

## AWaterBody::IsHLODRelevant

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 724 · function

```
bool AWaterBody::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 724–727

```
726 Возвращает true
```

<a id="sym-354699"></a>

## AWaterBody::IsComponentRelevantForNavigation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 729 · function

```
bool AWaterBody::IsComponentRelevantForNavigation(UActorComponent * Component) const
```

Возвращает результат HasActorRegisteredAllComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–735

```
734 Возвращает HasActorRegisteredAllComponents()
```

<a id="sym-354700"></a>

## AWaterBody::PreDuplicateFromRoot

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 738 · function

```
void AWaterBody::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

AST · строки 738–757

```
740 Вызывает Super::PreDuplicateFromRoot(DupParams)
742 Если (DupParams.DuplicateMode == EDuplicateMode::PIE)
745   Объявляет — TArray<TObjectPtr<UWaterBodyMeshComponent>> MeshComponents = { WaterInfoMeshComponent, DilatedWaterInfoMeshComponent };
746   Вызывает MeshComponents.Append(WaterBodyStaticMeshComponents)
748   Перебор — for (const TObjectPtr<UWaterBodyMeshComponent>& MeshComponent : MeshComponents)
750     Если (IsValid(MeshComponent) && IsValid(MeshComponent->GetStaticMesh()))
752       Объявляет — UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh();
753       Вызывает DupParams.DuplicationSeed.Emplace(StaticMesh, StaticMesh)
```

<a id="sym-354701"></a>

## AWaterBody::SetActorHiddenInGame

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 759 · function

```
void AWaterBody::SetActorHiddenInGame(bool bNewHidden)
```

AST · строки 759–772

```
763 Если (IsHidden() != bNewHidden)
765   Вызывает Super::SetActorHiddenInGame(bNewHidden)
767   Если (WaterBodyComponent)
769     Вызывает WaterBodyComponent->UpdateVisibility()
```

<a id="sym-354702"></a>

## AWaterBody::SetIsTemporarilyHiddenInEditor

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 774 · function

```
void AWaterBody::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 774–787

```
778 Если (IsTemporarilyHiddenInEditor() != bIsHidden)
780   Вызывает Super::SetIsTemporarilyHiddenInEditor(bIsHidden)
782   Если (WaterBodyComponent)
784     Вызывает WaterBodyComponent->UpdateVisibility()
```

<a id="sym-354703"></a>

## AWaterBody::SetIsHiddenEdLayer

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 789 · function

```
bool AWaterBody::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

AST · строки 789–802

```
793 Если (Super::SetIsHiddenEdLayer(bIsHiddenEdLayer))
795   Если (WaterBodyComponent)
797     Вызывает WaterBodyComponent->UpdateVisibility()
799   Возвращает true
801 Возвращает false
```

<a id="sym-354704"></a>

## AWaterBody::GetActorDescProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 804 · function

```
void AWaterBody::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 804–811

```
806 Вызывает Super::GetActorDescProperties(PropertyPairsMap)
807 Если (AffectsLandscape())
809   Вызывает PropertyPairsMap.AddProperty(ALandscape::AffectsLandscapeActorDescProperty)
```

<a id="sym-354705"></a>

## AWaterBody::PostActorCreated

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 813 · function

```
void AWaterBody::PostActorCreated()
```

AST · строки 813–826

```
815 Вызывает Super::PostActorCreated()
817 Объявляет — FOnWaterBodyChangedParams Params;
819 Записывает в Params.PropertyChangedEvent.ChangeType значение EPropertyChangeType::ValueSet
820 Записывает в Params.bShapeOrPositionChanged значение true
821 Записывает в Params.bUserTriggered значение false
823 Вызывает WaterBodyComponent->OnWaterBodyChanged(Params)
825 Вызывает WaterBodyComponent->OnPostActorCreated()
```

<a id="sym-354706"></a>

## AWaterBody::UnregisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 830 · function

```
void AWaterBody::UnregisterAllComponents(bool bForReregister)
```

AST · строки 830–845

```
832 Если (WaterBodyComponent)
835   Объявляет — FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(GetWorld());
836   Если (Manager && !IsTemplate() && (WaterBodyComponent->WaterBodyIndex != INDEX_NONE))
838     Вызывает Manager->RemoveWaterBodyComponent(WaterBodyComponent)
840   Записывает в WaterBodyComponent->WaterBodyIndex значение INDEX_NONE
841   Записывает в WaterBodyIndex значение INDEX_NONE
844 Вызывает Super::UnregisterAllComponents(bForReregister)
```

<a id="sym-354707"></a>

## UDEPRECATED_WaterBodyGenerator::UDEPRECATED_WaterBodyGenerator

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyActor.cpp, строка 849 · function

```
UDEPRECATED_WaterBodyGenerator::UDEPRECATED_WaterBodyGenerator(const FObjectInitializer & Initializer)
```

AST · строки 849–849

```
849 Инициализирует — : Super(Initializer)
849 Пустое тело функции.
```

<a id="sym-354708"></a>

## UE::Water::ShouldUpdateWaterMeshForPropertyChange

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 86 · function

```
bool UE::Water::ShouldUpdateWaterMeshForPropertyChange(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 86–100

```
88 Ветка препроцессора — #if WITH_EDITOR
89   Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
91     Объявляет — const IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
92     Если (const IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
94       Возвращает WaterEditorServices->GetShouldUpdateWaterMeshDuringInteractiveChanges()
99 Возвращает true
```

<a id="sym-354709"></a>

## UWaterBodyComponent::UWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 103 · function

```
UWaterBodyComponent::UWaterBodyComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 103–124

```
104 Инициализирует — : Super(ObjectInitializer)
106 Записывает в bAffectsLandscape значение true
108 Вызывает SetCollisionProfileName(GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterCollisionProfileName())
110 Записывает в WaterMID значение nullptr
111 Записывает в WaterInfoMID значение nullptr
113 Записывает в TargetWaveMaskDepth значение 2048.f
115 Записывает в bFillCollisionUnderneathForNavmesh значение false
116 Записывает в bCanEverAffectNavigation значение false
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
120   Записывает в bCanAffectNavigation_DEPRECATED значение false
121   Записывает в bFillCollisionUnderWaterBodiesForNavmesh_DEPRECATED значение false
122   Записывает в CollisionProfileName_DEPRECATED значение GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterCollisionProfileName()
```

<a id="sym-354710"></a>

## UWaterBodyComponent::IsHLODRelevant

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 126 · function

```
bool UWaterBodyComponent::IsHLODRelevant() const
```

AST · строки 126–134

```
128 Если (!CanBeHLODRelevant(this))
130   Возвращает false
133 Возвращает bEnableAutoLODGeneration
```

<a id="sym-354711"></a>

## UWaterBodyComponent::OnVisibilityChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 136 · function

```
void UWaterBodyComponent::OnVisibilityChanged()
```

AST · строки 136–141

```
138 Вызывает Super::OnVisibilityChanged()
140 Вызывает UpdateVisibility()
```

<a id="sym-354712"></a>

## UWaterBodyComponent::OnHiddenInGameChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 143 · function

```
void UWaterBodyComponent::OnHiddenInGameChanged()
```

AST · строки 143–148

```
145 Вызывает Super::OnHiddenInGameChanged()
147 Вызывает UpdateVisibility()
```

<a id="sym-354713"></a>

## UWaterBodyComponent::IsFlatSurface

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 150 · function

```
bool UWaterBodyComponent::IsFlatSurface() const
```

AST · строки 150–154

```
153 Возвращает (GetWaterBodyType() == EWaterBodyType::Lake || GetWaterBodyType() == EWaterBodyType::Ocean)
```

<a id="sym-354714"></a>

## UWaterBodyComponent::IsWaveSupported

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 156 · function

```
bool UWaterBodyComponent::IsWaveSupported() const
```

AST · строки 156–159

```
158 Возвращает (GetWaterBodyType() == EWaterBodyType::Lake || GetWaterBodyType() == EWaterBodyType::Ocean || GetWaterBodyType() == EWaterBodyType::Transition)
```

<a id="sym-354715"></a>

## UWaterBodyComponent::HasWaves

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 161 · function

```
bool UWaterBodyComponent::HasWaves() const
```

AST · строки 161–168

```
163 Если (!IsWaveSupported())
165   Возвращает false
167 Возвращает GetWaterWaves() ? (GetWaterWaves()->GetWaterWaves() != nullptr) : false
```

<a id="sym-354716"></a>

## UWaterBodyComponent::GetCollisionComponentBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 170 · function

```
FBox UWaterBodyComponent::GetCollisionComponentBounds() const
```

AST · строки 170–181

```
172 Объявляет — FBox Box(ForceInit);
173 Перебор — for (UPrimitiveComponent* CollisionComponent : GetCollisionComponents())
175   Если (CollisionComponent && CollisionComponent->IsRegistered())
177     Обновляет Box операцией += с CollisionComponent->Bounds.GetBox()
180 Возвращает Box
```

<a id="sym-354717"></a>

## UWaterBodyComponent::GetPhysicalMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 183 · function

```
UPhysicalMaterial * UWaterBodyComponent::GetPhysicalMaterial() const
```

Возвращает результат BodyInstance.GetPhysMaterialOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает BodyInstance.GetPhysMaterialOverride()
```

<a id="sym-354718"></a>

## UWaterBodyComponent::SetWaterMeshOverride

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 188 · function

```
void UWaterBodyComponent::SetWaterMeshOverride(UStaticMesh * InMesh)
```

AST · строки 188–197

```
190 Записывает в WaterMeshOverride значение InMesh
192 Объявляет — FOnWaterBodyChangedParams Params;
193 Записывает в Params.bShapeOrPositionChanged значение true
194 Записывает в Params.bUserTriggered значение true
195 Записывает в Params.bWeightmapSettingsChanged значение false
196 Вызывает OnWaterBodyChanged(Params)
```

<a id="sym-354719"></a>

## UWaterBodyComponent::GetWaterBodyActor

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 199 · function

```
AWaterBody * UWaterBodyComponent::GetWaterBodyActor() const
```

AST · строки 199–203

```
202 Возвращает GetOwner() ? Cast<AWaterBody>(GetOwner()) : nullptr
```

<a id="sym-354720"></a>

## UWaterBodyComponent::GetWaterSpline

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 205 · function

```
UWaterSplineComponent * UWaterBodyComponent::GetWaterSpline() const
```

AST · строки 205–212

```
207 Если (const AWaterBody* OwningWaterBody = GetWaterBodyActor())
209   Возвращает OwningWaterBody->GetWaterSpline()
211 Возвращает nullptr
```

<a id="sym-354721"></a>

## UWaterBodyComponent::GetWaterInfoMeshComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 214 · function

```
UWaterBodyInfoMeshComponent * UWaterBodyComponent::GetWaterInfoMeshComponent() const
```

AST · строки 214–221

```
216 Если (const AWaterBody* OwningWaterBody = GetWaterBodyActor())
218   Возвращает OwningWaterBody->WaterInfoMeshComponent.Get()
220 Возвращает nullptr
```

<a id="sym-354722"></a>

## UWaterBodyComponent::GetDilatedWaterInfoMeshComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 223 · function

```
UWaterBodyInfoMeshComponent * UWaterBodyComponent::GetDilatedWaterInfoMeshComponent() const
```

AST · строки 223–230

```
225 Если (const AWaterBody* OwningWaterBody = GetWaterBodyActor())
227   Возвращает OwningWaterBody->DilatedWaterInfoMeshComponent.Get()
229 Возвращает nullptr
```

<a id="sym-354723"></a>

## UWaterBodyComponent::IsWaterSplineClosedLoop

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 232 · function

```
bool UWaterBodyComponent::IsWaterSplineClosedLoop() const
```

AST · строки 232–235

```
234 Возвращает (GetWaterBodyType() == EWaterBodyType::Lake) || (GetWaterBodyType() == EWaterBodyType::Ocean)
```

<a id="sym-354724"></a>

## UWaterBodyComponent::IsHeightOffsetSupported

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 237 · function

```
bool UWaterBodyComponent::IsHeightOffsetSupported() const
```

AST · строки 237–240

```
239 Возвращает GetWaterBodyType() == EWaterBodyType::Ocean
```

<a id="sym-354725"></a>

## UWaterBodyComponent::AffectsLandscape

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 242 · function

```
bool UWaterBodyComponent::AffectsLandscape() const
```

AST · строки 242–245

```
244 Возвращает bAffectsLandscape && (GetWaterBodyType() != EWaterBodyType::Transition)
```

<a id="sym-354726"></a>

## UWaterBodyComponent::AffectsWaterMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 247 · function

```
bool UWaterBodyComponent::AffectsWaterMesh() const
```

Возвращает результат ShouldGenerateWaterMeshTile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает ShouldGenerateWaterMeshTile()
```

<a id="sym-354727"></a>

## UWaterBodyComponent::AffectsWaterInfo

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 252 · function

```
bool UWaterBodyComponent::AffectsWaterInfo() const
```

Возвращает результат ShouldGenerateWaterMeshTile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–256

```
255 Возвращает ShouldGenerateWaterMeshTile()
```

<a id="sym-354728"></a>

## UWaterBodyComponent::GetBrushRenderTargetFormat

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 259 · function

```
ETextureRenderTargetFormat UWaterBodyComponent::GetBrushRenderTargetFormat() const
```

AST · строки 259–262

```
261 Возвращает (GetWaterBodyType() == EWaterBodyType::River) ? ETextureRenderTargetFormat::RTF_RGBA32f : ETextureRenderTargetFormat::RTF_RGBA16f
```

<a id="sym-354729"></a>

## UWaterBodyComponent::GetBrushRenderDependencies

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 264 · function

```
void UWaterBodyComponent::GetBrushRenderDependencies(TSet<UObject * > & OutDependencies) const
```

AST · строки 264–279

```
267 Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& Pair : LayerWeightmapSettings)
269   Если (UTexture2D* Texture = Pair.Value.ModulationTexture.LoadSynchronous())
271     Вызывает OutDependencies.Add(Texture)
275 Если (UTexture2D* Texture = WaterHeightmapSettings.Effects.Displacement.Texture.LoadSynchronous())
277   Вызывает OutDependencies.Add(Texture)
```

<a id="sym-354730"></a>

## UWaterBodyComponent::SetWaterMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 282 · function

```
void UWaterBodyComponent::SetWaterMaterial(UMaterialInterface * InMaterial)
```

AST · строки 282–289

```
284 Если (WaterMaterial != InMaterial)
286   Записывает в WaterMaterial значение InMaterial
287   Вызывает UpdateMaterialInstances()
```

<a id="sym-354731"></a>

## UWaterBodyComponent::SetWaterInfoMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 291 · function

```
void UWaterBodyComponent::SetWaterInfoMaterial(UMaterialInterface * InMaterial)
```

AST · строки 291–298

```
293 Если (WaterInfoMaterial != InMaterial)
295   Записывает в WaterInfoMaterial значение InMaterial
296   Вызывает UpdateMaterialInstances()
```

<a id="sym-354732"></a>

## UWaterBodyComponent::SetWaterStaticMeshMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 300 · function

```
void UWaterBodyComponent::SetWaterStaticMeshMaterial(UMaterialInterface * InMaterial)
```

AST · строки 300–307

```
302 Если (WaterStaticMeshMaterial != InMaterial)
304   Записывает в WaterStaticMeshMaterial значение InMaterial
305   Вызывает UpdateMaterialInstances()
```

<a id="sym-354733"></a>

## UWaterBodyComponent::GetWaterMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 309 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterMaterialInstance()
```

AST · строки 309–313

```
311 Вызывает CreateOrUpdateWaterMID()
312 Возвращает WaterMID
```

<a id="sym-354734"></a>

## UWaterBodyComponent::GetUnderwaterPostProcessMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 315 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetUnderwaterPostProcessMaterialInstance()
```

AST · строки 315–319

```
317 Вызывает CreateOrUpdateUnderwaterPostProcessMID()
318 Возвращает UnderwaterPostProcessMID
```

<a id="sym-354735"></a>

## UWaterBodyComponent::GetWaterInfoMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 321 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterInfoMaterialInstance()
```

AST · строки 321–325

```
323 Вызывает CreateOrUpdateWaterInfoMID()
324 Возвращает WaterInfoMID
```

<a id="sym-354736"></a>

## UWaterBodyComponent::GetWaterStaticMeshMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 327 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterStaticMeshMaterialInstance()
```

AST · строки 327–331

```
329 Вызывает CreateOrUpdateWaterStaticMeshMID()
330 Возвращает WaterStaticMeshMID
```

<a id="sym-354737"></a>

## UWaterBodyComponent::SetUnderwaterPostProcessMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 333 · function

```
void UWaterBodyComponent::SetUnderwaterPostProcessMaterial(UMaterialInterface * InMaterial)
```

AST · строки 333–337

```
335 Записывает в UnderwaterPostProcessMaterial значение InMaterial
336 Вызывает UpdateMaterialInstances()
```

<a id="sym-354738"></a>

## UWaterBodyComponent::SetWaterAndUnderWaterPostProcessMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 339 · function

```
void UWaterBodyComponent::SetWaterAndUnderWaterPostProcessMaterial(UMaterialInterface * InWaterMaterial,UMaterialInterface * InUnderWaterPostProcessMaterial)
```

AST · строки 339–350

```
341 Объявляет — bool bUpdateInstances = WaterMaterial != InWaterMaterial || UnderwaterPostProcessMaterial != InUnderWaterPostProcessMaterial;
343 Записывает в WaterMaterial значение InWaterMaterial
344 Записывает в UnderwaterPostProcessMaterial значение InUnderWaterPostProcessMaterial
346 Если (bUpdateInstances)
348   Вызывает UpdateMaterialInstances()
```

<a id="sym-354739"></a>

## UWaterBodyComponent::ShouldGenerateWaterMeshTile

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 352 · function

```
bool UWaterBodyComponent::ShouldGenerateWaterMeshTile() const
```

AST · строки 352–358

```
354 Возвращает bAlwaysGenerateWaterMeshTiles || ((GetWaterBodyType() != EWaterBodyType::Transition) && (GetWaterMeshOverride() == nullptr) && (GetWaterMaterial() != nullptr))
```

<a id="sym-354740"></a>

## UWaterBodyComponent::AddIsland

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 360 · function

```
void UWaterBodyComponent::AddIsland(AWaterBodyIsland * Island)
```

Передаёт управление WaterBodyIslands.AddUnique с аргументами Island. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает WaterBodyIslands.AddUnique(Island)
```

<a id="sym-354741"></a>

## UWaterBodyComponent::RemoveIsland

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 365 · function

```
void UWaterBodyComponent::RemoveIsland(AWaterBodyIsland * Island)
```

Передаёт управление WaterBodyIslands.RemoveSwap с аргументами Island. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает WaterBodyIslands.RemoveSwap(Island)
```

<a id="sym-354742"></a>

## UWaterBodyComponent::UpdateIslands

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 370 · function

```
void UWaterBodyComponent::UpdateIslands()
```

AST · строки 370–385

```
372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterBodyComponent::UpdateIslands)
375 Ветка препроцессора — #if WITH_EDITOR
376   Если (GetWorld())
378     Вызывает WaterBodyIslands.Empty()
379     Перебор — for (AWaterBodyIsland* Island : TActorRange<AWaterBodyIsland>(GetWorld()))
381       Вызывает Island->UpdateOverlappingWaterBodyComponents()
```

<a id="sym-354743"></a>

## UWaterBodyComponent::AddExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 387 · function

```
void UWaterBodyComponent::AddExclusionVolume(AWaterBodyExclusionVolume * InExclusionVolume)
```

AST · строки 387–393

```
389 Вызывает WaterBodyExclusionVolumes.AddUnique(InExclusionVolume)
392 Вызывает UpdateWaterBody(/*bWithExclusionVolumes=*/true)
```

<a id="sym-354744"></a>

## UWaterBodyComponent::RemoveExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 395 · function

```
void UWaterBodyComponent::RemoveExclusionVolume(AWaterBodyExclusionVolume * InExclusionVolume)
```

AST · строки 395–401

```
397 Вызывает WaterBodyExclusionVolumes.RemoveSwap(InExclusionVolume)
400 Вызывает UpdateWaterBody(/*bWithExclusionVolumes=*/true)
```

<a id="sym-354745"></a>

## UWaterBodyComponent::UpdateExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 403 · function

```
void UWaterBodyComponent::UpdateExclusionVolumes()
```

AST · строки 403–415

```
405 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterBodyComponent::UpdateExclusionVolumes)
406 Если (GetWorld())
408   Перебор — for (AWaterBodyExclusionVolume* ExclusionVolume : TActorRange<AWaterBodyExclusionVolume>(GetWorld()))
410     Объявляет — FWaterExclusionVolumeChangedParams Params;
411     Записывает в Params.bUserTriggered значение false
412     Вызывает ExclusionVolume->UpdateOverlappingWaterBodies(Params)
```

<a id="sym-354746"></a>

## UWaterBodyComponent::UpdateWaterZones

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 417 · function

```
void UWaterBodyComponent::UpdateWaterZones(bool bAllowChangesDuringCook)
```

AST · строки 417–458

```
419 Если (UWorld* World = GetWorld())
421   Объявляет — TSoftObjectPtr<AWaterZone> FoundZone = nullptr;
422   Если (!WaterZoneOverride.IsNull())
424     Записывает в FoundZone значение WaterZoneOverride.Get()
426   Иначе
429     Если (IsRunningCookCommandlet() && !bAllowChangesDuringCook)
431       Завершает вызов без значения
434     Объявляет — const FBox Bounds3D = CalcBounds(GetComponentToWorld()).GetBox();
436     Объявляет — const AActor* ActorOwner = GetTypedOuter<AActor>();
437     Объявляет — const ULevel* PreferredLevel = ActorOwner ? ActorOwner->GetLevel() : nullptr;
438     Записывает в FoundZone значение UWaterSubsystem::FindWaterZone(World, FBox2D(FVector2D(Bounds3D.Min), FVector2D(Bounds3D.Max)), PreferredLevel)
441   Если (OwningWaterZone != FoundZone)
443     Если (AWaterZone* OldOwningZonePtr = OwningWaterZone.Get())
445       Вызывает OldOwningZonePtr->RemoveWaterBodyComponent(this)
448     Если (AWaterZone* FoundZonePtr = FoundZone.Get())
450       Вызывает FoundZonePtr->AddWaterBodyComponent(this)
453     Записывает в OwningWaterZone значение FoundZone
455     Вызывает UpdateMaterialInstances()
```

<a id="sym-354747"></a>

## UWaterBodyComponent::GetWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 460 · function

```
AWaterZone * UWaterBodyComponent::GetWaterZone() const
```

Возвращает результат OwningWaterZone.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает OwningWaterZone.Get()
```

<a id="sym-354748"></a>

## UWaterBodyComponent::MarkOwningWaterZoneForRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 465 · function

```
void UWaterBodyComponent::MarkOwningWaterZoneForRebuild(EWaterZoneRebuildFlags InRebuildFlags,bool bInOnlyWithinWaterBodyBounds) const
```

AST · строки 465–491

```
467 Если (AWaterZone* WaterZone = GetWaterZone())
469   Объявляет — EWaterZoneRebuildFlags RebuildFlags = InRebuildFlags;
472   Если (!AffectsWaterInfo())
474     Вызывает EnumRemoveFlags(RebuildFlags, EWaterZoneRebuildFlags::UpdateWaterInfoTexture)
476   Если (!AffectsWaterMesh())
478     Вызывает EnumRemoveFlags(RebuildFlags, EWaterZoneRebuildFlags::UpdateWaterMesh)
481   Если (bInOnlyWithinWaterBodyBounds)
483     Объявляет — const FBox WaterBodyBounds = Bounds.GetBox();
484     Вызывает WaterZone->MarkForRebuild(RebuildFlags, FBox2D(FVector2D(WaterBodyBounds.Min), FVector2D(WaterBodyBounds.Max)), /* DebugRequestingObject = */ GetOwner())
486   Иначе
488     Вызывает WaterZone->MarkForRebuild(RebuildFlags, /* DebugRequestingObject = */ GetOwner())
```

<a id="sym-354749"></a>

## UWaterBodyComponent::SetWaterZoneOverride

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 493 · function

```
void UWaterBodyComponent::SetWaterZoneOverride(const TSoftObjectPtr<AWaterZone> & InWaterZoneOverride)
```

AST · строки 493–497

```
495 Записывает в WaterZoneOverride значение InWaterZoneOverride
496 Вызывает UpdateWaterZones()
```

<a id="sym-354750"></a>

## UWaterBodyComponent::GetPostProcessProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 499 · function

```
FPostProcessVolumeProperties UWaterBodyComponent::GetPostProcessProperties() const
```

AST · строки 499–513

```
501 Объявляет — FPostProcessVolumeProperties Ret;
502 Записывает в Ret.bIsEnabled значение UnderwaterPostProcessSettings.bEnabled
503 Записывает в Ret.bIsUnbound значение false
504 Записывает в Ret.BlendRadius значение UnderwaterPostProcessSettings.BlendRadius
505 Записывает в Ret.BlendWeight значение UnderwaterPostProcessSettings.BlendWeight
506 Записывает в Ret.Priority значение UnderwaterPostProcessSettings.Priority
507 Записывает в Ret.Settings значение &CurrentPostProcessSettings
508 Записывает в Ret.Size значение Bounds.GetBox().GetVolume()
511 Записывает в Ret.VolumeGuid значение FGuid(0xe0809956, 0xa2eb49f2, 0xb4f0aa6c, 0x143c89b1)
512 Возвращает Ret
```

<a id="sym-354751"></a>

## UWaterBodyComponent::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 515 · function

```
void UWaterBodyComponent::PostDuplicate(bool bDuplicateForPie)
```

AST · строки 515–537

```
517 Вызывает Super::PostDuplicate(bDuplicateForPie)
519 Ветка препроцессора — #if WITH_EDITOR
520   Если (!bDuplicateForPie && GIsEditor)
523     Если (UWaterSplineComponent* WaterSpline = GetWaterSpline())
526       Вызывает GetWaterSpline()->SynchronizeWaterProperties()
529     Объявляет — FOnWaterBodyChangedParams Params;
530     Записывает в Params.bShapeOrPositionChanged значение true
531     Записывает в Params.bWeightmapSettingsChanged значение true
532     Вызывает OnWaterBodyChanged(Params)
535   Вызывает RegisterOnUpdateWavesData(GetWaterWaves(), /* bRegister = */true)
```

<a id="sym-354752"></a>

## UWaterBodyComponent::FindInputKeyClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 539 · function

```
float UWaterBodyComponent::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

AST · строки 539–544

```
541 Объявляет — const UWaterSplineComponent* const WaterSpline = GetWaterSpline();
543 Возвращает WaterSpline ? WaterSpline->FindInputKeyClosestToWorldLocation(WorldLocation) : 0
```

<a id="sym-354753"></a>

## UWaterBodyComponent::GetConstantSurfaceZ

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 546 · function

```
float UWaterBodyComponent::GetConstantSurfaceZ() const
```

AST · строки 546–560

```
548 Объявляет — const UWaterSplineComponent* const WaterSpline = GetWaterSpline();
551 Объявляет — float WaterSurfaceZ = (IsFlatSurface() || WaterSpline == nullptr) ? GetComponentLocation().Z : WaterSpline->GetLocationAtSplineInputKey(0.0f, ESplineCoordinateSpace::World).Z;
554 Если (IsHeightOffsetSupported())
556   Обновляет WaterSurfaceZ операцией += с GetHeightOffset()
559 Возвращает WaterSurfaceZ
```

<a id="sym-354754"></a>

## UWaterBodyComponent::GetConstantDepth

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 562 · function

```
float UWaterBodyComponent::GetConstantDepth() const
```

AST · строки 562–570

```
565 Объявляет — const UWaterSplineComponent* const WaterSpline = GetWaterSpline();
566 Объявляет — float SplinePointDepth = WaterSpline ? WaterSpline->GetFloatPropertyAtSplineInputKey(0.0f, GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, Depth)) : 0.0f;
569 Возвращает SplinePointDepth != 0.f ? SplinePointDepth : FixedWaterDepth
```

<a id="sym-354755"></a>

## UWaterBodyComponent::GetConstantVelocity

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 572 · function

```
FVector UWaterBodyComponent::GetConstantVelocity() const
```

Возвращает результат GetWaterVelocityVectorAtSplineInputKey с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–576

```
575 Возвращает GetWaterVelocityVectorAtSplineInputKey(0.0f)
```

<a id="sym-354756"></a>

## UWaterBodyComponent::GetSurfaceMinMaxZ

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 578 · function

```
void UWaterBodyComponent::GetSurfaceMinMaxZ(float & OutMinZ,float & OutMaxZ) const
```

AST · строки 578–584

```
580 Объявляет — const float SurfaceZ = GetConstantSurfaceZ();
581 Объявляет — const float MaxWaveHeight = GetMaxWaveHeight();
582 Записывает в OutMaxZ значение SurfaceZ + MaxWaveHeight
583 Записывает в OutMinZ значение SurfaceZ - MaxWaveHeight
```

<a id="sym-354757"></a>

## UWaterBodyComponent::CheckAndAjustQueryFlags

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 586 · function

```
EWaterBodyQueryFlags UWaterBodyComponent::CheckAndAjustQueryFlags(EWaterBodyQueryFlags InQueryFlags) const
```

AST · строки 586–611

```
588 Объявляет — EWaterBodyQueryFlags Result = InQueryFlags;
591 Вызывает check(!EnumHasAnyFlags(Result, EWaterBodyQueryFlags::IncludeWaves) || EnumHasAnyFlags(Result, EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeDepth | EWaterBodyQueryFlags::ComputeImmersionDepth))
595 Вызывает check(!EnumHasAnyFlags(Result, EWaterBodyQueryFlags::SimpleWaves) || EnumHasAnyFlags(Result, EWaterBodyQueryFlags::IncludeWaves))
598 Если (EnumHasAnyFlags(InQueryFlags, EWaterBodyQueryFlags::ComputeDepth | EWaterBodyQueryFlags::ComputeImmersionDepth))
601   Обновляет Result операцией |= с EWaterBodyQueryFlags::ComputeLocation
604 Если (EnumHasAnyFlags(InQueryFlags, EWaterBodyQueryFlags::IncludeWaves) && HasWaves())
607   Обновляет Result операцией |= с EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeDepth
610 Возвращает Result
```

<a id="sym-354758"></a>

## UWaterBodyComponent::IsWorldLocationInExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 613 · function

```
bool UWaterBodyComponent::IsWorldLocationInExclusionVolume(const FVector & InWorldLocation) const
```

AST · строки 613–624

```
615 Перебор — for (const TSoftObjectPtr<AWaterBodyExclusionVolume>& ExclusionVolume : WaterBodyExclusionVolumes)
617   Если (ExclusionVolume.IsValid() && ExclusionVolume->EncompassesPoint(InWorldLocation))
619     Возвращает true
623 Возвращает false
```

<a id="sym-354759"></a>

## UWaterBodyComponent::TryQueryWaterInfoClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 626 · function

```
TValueOrError<FWaterBodyQueryResult,EWaterBodyQueryError> UWaterBodyComponent::TryQueryWaterInfoClosestToWorldLocation(const FVector & InWorldLocation,EWaterBodyQueryFlags InQueryFlags,const TOptional<float> & InSplineInputKey) const
```

AST с фрагментами · строки 626–643

```
628 Если (!IsRegistered())
630   Возвращает MakeError(EWaterBodyQueryError::WaterBodyNotRegistered)
633 Если (WaterSplineMetadata == nullptr)
635   Возвращает MakeError(EWaterBodyQueryError::NullWaterSplineMetadata)
640 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MakeValue(QueryWaterInfoClosestToWorldLocation(InWorldLocation, InQueryFlags, InSplineInputKey));
642 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-354760"></a>

## UWaterBodyComponent::QueryWaterInfoClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 645 · function

```
FWaterBodyQueryResult UWaterBodyComponent::QueryWaterInfoClosestToWorldLocation(const FVector & InWorldLocation,EWaterBodyQueryFlags InQueryFlags,const TOptional<float> & InSplineInputKey) const
```

AST · строки 645–867

```
647 Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterBody_ComputeWaterInfo)
650 Объявляет — FWaterBodyQueryResult Result(InSplineInputKey);
651 Вызывает Result.SetQueryFlags(CheckAndAjustQueryFlags(InQueryFlags))
653 Если (!EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::IgnoreExclusionVolumes))
656   Вызывает Result.SetIsInExclusionVolume(IsWorldLocationInExclusionVolume(InWorldLocation))
660 Объявляет — const bool bFlatSurface = IsFlatSurface();
661 Объявляет — const UWaterSplineComponent* const WaterSpline = GetWaterSpline();
663 Объявляет — FVector ShallowWaterVelocity = { 0, 0, 0 };
664 Объявляет — float ShallowWaterHeight = 0;
665 Объявляет — float ShallowWaterDepth = 0;
666 Объявляет — const bool bUseShallowWaterValues = UseBakedSimulationForQueriesAndPhysics();
668 Если (bUseShallowWaterValues)
670   Вызывает BakedShallowWaterSim->BakedSimulationData->SampleShallowWaterSimulationAtPosition(InWorldLocation, ShallowWaterVelocity, ShallowWaterHeight, ShallowWaterDepth)
675 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
677   Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterBody_ComputeLocation)
678   Объявляет — FVector WaterPlaneLocation = InWorldLocation;
681   Если (!Result.IsInExclusionVolume())
683     Объявляет — float WaterPlaneHeight;
685     Если (bFlatSurface || WaterSpline == nullptr)
687       Записывает в WaterPlaneHeight значение GetComponentLocation().Z
689     Иначе
689       Если (bUseShallowWaterValues)
691         Записывает в WaterPlaneHeight значение ShallowWaterHeight
693       Иначе
695         Записывает в WaterPlaneHeight значение WaterSpline->GetLocationAtSplineInputKey(Result.LazilyComputeSplineKey(*this, InWorldLocation), ESplineCoordinateSpace::World).Z
698     Записывает в WaterPlaneLocation.Z значение WaterPlaneHeight
701     Если (IsHeightOffsetSupported())
703       Обновляет WaterPlaneLocation.Z операцией += с GetHeightOffset()
707   Вызывает Result.SetWaterPlaneLocation(WaterPlaneLocation)
709   Вызывает Result.SetWaterSurfaceLocation(WaterPlaneLocation)
713 Объявляет — FVector WaterPlaneNormal = FVector::UpVector;
714 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeNormal))
716   Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterBody_ComputeNormal)
718   Если (!bFlatSurface && WaterSpline != nullptr)
720     Если (bUseShallowWaterValues)
722       Записывает в WaterPlaneNormal значение BakedShallowWaterSim->BakedSimulationData->ComputeShallowWaterSimulationNormalAtPosition(InWorldLocation)
724     Иначе
727       Записывает в WaterPlaneNormal значение WaterSpline->GetUpVectorAtSplineInputKey(Result.LazilyComputeSplineKey(*this, InWorldLocation), ESplineCoordinateSpace::World)
731   Вызывает Result.SetWaterPlaneNormal(WaterPlaneNormal)
733   Вызывает Result.SetWaterSurfaceNormal(WaterPlaneNormal)
737 Объявляет — float WaveAttenuationFactor = 1.0f;
738 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeDepth))
740   Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterBody_ComputeWaterDepth)
742   Вызывает check(EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
743   Объявляет — float WaterPlaneDepth = 0.0f;
746   Объявляет — const bool bTryUseLandscape = (GetWaterBodyType() == EWaterBodyType::Ocean || GetWaterBodyType() == EWaterBodyType::Lake);
748   Если (bUseShallowWaterValues)
750     Записывает в WaterPlaneDepth значение ShallowWaterDepth
752   Иначе
752     Если (bTryUseLandscape)
754       Объявляет — TOptional<float> LandscapeHeightOptional;
755       Если (ALandscapeProxy* LandscapePtr = FindLandscape())
757         Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterBody_ComputeLandscapeDepth)
758         Записывает в LandscapeHeightOptional значение LandscapePtr->GetHeightAtLocation(InWorldLocation)
761       Объявляет — bool bValidLandscapeData = LandscapeHeightOptional.IsSet();
762       Если (bValidLandscapeData)
764         Записывает в WaterPlaneDepth значение Result.GetWaterPlaneLocation().Z - LandscapeHeightOptional.GetValue()
766         Если ((WaterPlaneDepth < 0.0f) && (GetWaterBodyType() == EWaterBodyType::Ocean))
768           Записывает в WaveAttenuationFactor значение 0.0f
773       Если (!bValidLandscapeData || (WaterPlaneDepth < 0.0f))
775         Если (GetWaterBodyType() == EWaterBodyType::Ocean)
778           Записывает в WaterPlaneDepth значение CVarWaterOceanFallbackDepth.GetValueOnAnyThread()
780         Иначе
782           Вызывает check(GetWaterBodyType() == EWaterBodyType::Lake)
784           Записывает в WaterPlaneDepth значение WaterSplineMetadata->Depth.Eval(Result.LazilyComputeSplineKey(*this, InWorldLocation), 0.f)
788     Иначе
791       Записывает в WaterPlaneDepth значение WaterSplineMetadata->Depth.Eval(Result.LazilyComputeSplineKey(*this, InWorldLocation), 0.f)
794   Записывает в WaterPlaneDepth значение FMath::Max(WaterPlaneDepth, 0.0f)
795   Вызывает Result.SetWaterPlaneDepth(WaterPlaneDepth)
798   Вызывает Result.SetWaterSurfaceDepth(WaterPlaneDepth)
802 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::IncludeWaves) && HasWaves())
804   Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterBody_ComputeWaveHeight)
805   Объявляет — FWaveInfo WaveInfo;
807   Если (!Result.IsInExclusionVolume())
809     Записывает в WaveInfo.AttenuationFactor значение WaveAttenuationFactor
810     Записывает в WaveInfo.Normal значение WaterPlaneNormal
811     Объявляет — const bool bSimpleWaves = EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::SimpleWaves);
812     Вызывает GetWaveInfoAtPosition(Result.GetWaterPlaneLocation(), Result.GetWaterSurfaceDepth(), bSimpleWaves, WaveInfo)
815   Вызывает Result.SetWaveInfo(WaveInfo)
817   Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
819     Объявляет — FVector WaterSurfaceLocation = Result.GetWaterSurfaceLocation();
820     Обновляет WaterSurfaceLocation.Z операцией += с WaveInfo.Height
821     Вызывает Result.SetWaterSurfaceLocation(WaterSurfaceLocation)
824   Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeNormal))
826     Вызывает Result.SetWaterSurfaceNormal(WaveInfo.Normal)
829   Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeDepth))
831     Вызывает Result.SetWaterSurfaceDepth(Result.GetWaterSurfaceDepth() + WaveInfo.Height)
835 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeImmersionDepth))
837   Вызывает check(EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
841   Вызывает Result.SetImmersionDepth(Result.GetWaterSurfaceLocation().Z - InWorldLocation.Z)
843   Вызывает check(!Result.IsInExclusionVolume() || (Result.GetImmersionDepth() == 0.0f))
847 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeVelocity))
849   Объявляет — FVector Velocity = FVector::ZeroVector;
850   Если (!Result.IsInExclusionVolume())
852     Если (bUseShallowWaterValues)
854       Записывает в Velocity значение ShallowWaterVelocity
856     Иначе
858       Записывает в Velocity значение GetWaterVelocityVectorAtSplineInputKey(Result.LazilyComputeSplineKey(*this, InWorldLocation))
862   Вызывает Result.SetVelocity(Velocity)
865 Возвращает Result
```

<a id="sym-354761"></a>

## UWaterBodyComponent::GetWaterSurfaceInfoAtLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 869 · function

```
bool UWaterBodyComponent::GetWaterSurfaceInfoAtLocation(const FVector & InLocation,FVector & OutWaterSurfaceLocation,FVector & OutWaterSurfaceNormal,FVector & OutWaterVelocity,float & OutWaterDepth,bool bIncludeDepth) const
```

AST · строки 869–898

```
871 Объявляет — EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeVelocity;
876 Если (bIncludeDepth)
878   Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::ComputeDepth
881 Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = TryQueryWaterInfoClosestToWorldLocation(InLocation, QueryFlags);
882 Если (!QueryResult.HasValue())
884   Возвращает false
887 Объявляет — const FWaterBodyQueryResult& Query = QueryResult.GetValue();
888 Записывает в OutWaterSurfaceLocation значение Query.GetWaterSurfaceLocation()
889 Записывает в OutWaterSurfaceNormal значение Query.GetWaterSurfaceNormal()
890 Записывает в OutWaterVelocity значение Query.GetVelocity()
892 Если (bIncludeDepth)
894   Записывает в OutWaterDepth значение Query.GetWaterSurfaceDepth()
897 Возвращает true
```

<a id="sym-354762"></a>

## UWaterBodyComponent::GetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 900 · function

```
float UWaterBodyComponent::GetWaterVelocityAtSplineInputKey(float InKey) const
```

AST · строки 900–903

```
902 Возвращает WaterSplineMetadata ? WaterSplineMetadata->WaterVelocityScalar.Eval(InKey, 0.f) : 0.0f
```

<a id="sym-354763"></a>

## UWaterBodyComponent::GetWaterVelocityVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 905 · function

```
FVector UWaterBodyComponent::GetWaterVelocityVectorAtSplineInputKey(float InKey) const
```

AST · строки 905–911

```
907 Объявляет — UWaterSplineComponent* WaterSpline = GetWaterSpline();
908 Объявляет — const float WaterVelocityScalar = GetWaterVelocityAtSplineInputKey(InKey);
909 Объявляет — const FVector SplineDirection = WaterSpline ? WaterSpline->GetDirectionAtSplineInputKey(InKey, ESplineCoordinateSpace::World) : FVector::ZeroVector;
910 Возвращает SplineDirection * WaterVelocityScalar
```

<a id="sym-354764"></a>

## UWaterBodyComponent::GetAudioIntensityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 913 · function

```
float UWaterBodyComponent::GetAudioIntensityAtSplineInputKey(float InKey) const
```

AST · строки 913–916

```
915 Возвращает WaterSplineMetadata ? WaterSplineMetadata->AudioIntensity.Eval(InKey, 0.f) : 0.0f
```

<a id="sym-354765"></a>

## UWaterBodyComponent::SetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 918 · function

```
void UWaterBodyComponent::SetWaterVelocityAtSplineInputKey(float InKey,float InVelocity)
```

AST · строки 918–925

```
920 Если (WaterSplineMetadata)
922   Объявляет — const int32 PointIndexForKey = WaterSplineMetadata->WaterVelocityScalar.GetPointIndexForInputValue(InKey);
923   Записывает в WaterSplineMetadata->WaterVelocityScalar.Points[PointIndexForKey].OutVal значение InVelocity
```

<a id="sym-354766"></a>

## UWaterBodyComponent::SetAudioIntensityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 927 · function

```
void UWaterBodyComponent::SetAudioIntensityAtSplineInputKey(float InKey,float InAudioIntensity)
```

AST · строки 927–934

```
929 Если (WaterSplineMetadata)
931   Объявляет — const int32 PointIndexForKey = WaterSplineMetadata->AudioIntensity.GetPointIndexForInputValue(InKey);
932   Записывает в WaterSplineMetadata->AudioIntensity.Points[PointIndexForKey].OutVal значение InAudioIntensity
```

<a id="sym-354767"></a>

## UWaterBodyComponent::OnRegister

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 936 · function

```
void UWaterBodyComponent::OnRegister()
```

AST · строки 936–965

```
938 Ветка препроцессора — #if WITH_EDITORONLY_DATA
940   Записывает в bVisualizeComponent значение false
943 Вызывает Super::OnRegister()
945 Объявляет — AWaterBody* OwningWaterBodyActor = GetWaterBodyActor();
946 Если (OwningWaterBodyActor == nullptr)
948   Завершает вызов без значения
951 Записывает в WaterSplineMetadata значение OwningWaterBodyActor->GetWaterSplineMetadata()
953 Вызывает check(WaterSplineMetadata)
955 Ветка препроцессора — #if WITH_EDITOR
956   Вызывает RegisterOnChangeWaterSplineData(/*bRegister = */true)
958   Вызывает CreateWaterSpriteComponent()
961 Если (AWaterZone* WaterZone = GetWaterZone())
963   Вызывает WaterZone->AddWaterBodyComponent(this)
```

<a id="sym-354768"></a>

## UWaterBodyComponent::OnUnregister

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 967 · function

```
void UWaterBodyComponent::OnUnregister()
```

AST · строки 967–979

```
969 Ветка препроцессора — #if WITH_EDITOR
970   Вызывает RegisterOnChangeWaterSplineData(/*bRegister = */false)
973 Если (AWaterZone* WaterZone = GetWaterZone())
975   Вызывает WaterZone->RemoveWaterBodyComponent(this)
978 Вызывает Super::OnUnregister()
```

<a id="sym-354769"></a>

## UWaterBodyComponent::GetIslands

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 981 · function

```
TArray<AWaterBodyIsland * > UWaterBodyComponent::GetIslands() const
```

AST · строки 981–995

```
983 Объявляет — TArray<AWaterBodyIsland*> IslandActors;
984 Вызывает IslandActors.Reserve(WaterBodyIslands.Num())
986 Перебор — for (const TSoftObjectPtr<AWaterBodyIsland>& IslandPtr : WaterBodyIslands)
988   Если (AWaterBodyIsland* Island = IslandPtr.Get())
990     Вызывает IslandActors.Add(Island)
994 Возвращает IslandActors
```

<a id="sym-354770"></a>

## UWaterBodyComponent::GetExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 997 · function

```
TArray<AWaterBodyExclusionVolume * > UWaterBodyComponent::GetExclusionVolumes() const
```

AST · строки 997–1011

```
999 Объявляет — TArray<AWaterBodyExclusionVolume*> Result;
1000 Вызывает Result.Reserve(WaterBodyExclusionVolumes.Num())
1002 Перебор — for (const TSoftObjectPtr<AWaterBodyExclusionVolume>& VolumePtr : WaterBodyExclusionVolumes)
1004   Если (AWaterBodyExclusionVolume* Volume = VolumePtr.Get())
1006     Вызывает Result.Add(Volume)
1010 Возвращает Result
```

<a id="sym-354771"></a>

## UWaterBodyComponent::GetTransientMIDFlags

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1014 · function

```
EObjectFlags UWaterBodyComponent::GetTransientMIDFlags() const
```

AST · строки 1014–1017

```
1016 Возвращает RF_Transient | RF_NonPIEDuplicateTransient | RF_TextExportTransient
```

<a id="sym-354772"></a>

## UWaterBodyComponent::UpdateMaterialInstances

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1019 · function

```
void UWaterBodyComponent::UpdateMaterialInstances()
```

AST · строки 1019–1028

```
1021 Вызывает CreateOrUpdateWaterMID()
1022 Вызывает CreateOrUpdateWaterInfoMID()
1023 Вызывает CreateOrUpdateWaterStaticMeshMID()
1024 Вызывает CreateOrUpdateUnderwaterPostProcessMID()
1027 Вызывает MarkOwningWaterZoneForRebuild(EWaterZoneRebuildFlags::UpdateWaterMesh)
```

<a id="sym-354773"></a>

## UWaterBodyComponent::UpdateWaterHeight

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1030 · function

```
bool UWaterBodyComponent::UpdateWaterHeight()
```

AST · строки 1030–1055

```
1032 Объявляет — bool bWaterBodyChanged = false;
1033 Объявляет — const AActor* Owner = GetOwner();
1034 Объявляет — USplineComponent* WaterSpline = GetWaterSpline();
1035 Если (IsFlatSurface() && WaterSpline && Owner)
1037   Объявляет — const int32 NumSplinePoints = WaterSpline->GetNumberOfSplinePoints();
1039   Объявляет — const float ActorZ = Owner->GetActorLocation().Z;
1041   Цикл — for (int32 PointIndex = 0; PointIndex < NumSplinePoints; ++PointIndex)
1043     Объявляет — FVector WorldLoc = WaterSpline->GetLocationAtSplinePoint(PointIndex, ESplineCoordinateSpace::World);
1045     Если (WorldLoc.Z != ActorZ)
1047       Записывает в bWaterBodyChanged значение true
1048       Записывает в WorldLoc.Z значение ActorZ
1049       Вызывает WaterSpline->SetLocationAtSplinePoint(PointIndex, WorldLoc, ESplineCoordinateSpace::World)
1054 Возвращает bWaterBodyChanged
```

<a id="sym-354774"></a>

## UWaterBodyComponent::CreateOrUpdateWaterMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1057 · function

```
void UWaterBodyComponent::CreateOrUpdateWaterMID()
```

AST · строки 1057–1066

```
1060 Если (GetWorld())
1062   Записывает в WaterMID значение FWaterUtils::GetOrCreateTransientMID(WaterMID, TEXT("WaterMID"), WaterMaterial, GetTransientMIDFlags())
1064   Вызывает SetDynamicParametersOnMID(WaterMID)
```

<a id="sym-354775"></a>

## UWaterBodyComponent::CreateOrUpdateUnderwaterPostProcessMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1068 · function

```
void UWaterBodyComponent::CreateOrUpdateUnderwaterPostProcessMID()
```

AST · строки 1068–1080

```
1071 Если (GetWorld())
1073   Записывает в UnderwaterPostProcessMID значение FWaterUtils::GetOrCreateTransientMID(UnderwaterPostProcessMID, TEXT("UnderwaterPostProcessMID"), UnderwaterPostProcessMaterial, GetTransientMIDFlags())
1075   Вызывает SetDynamicParametersOnUnderwaterPostProcessMID(UnderwaterPostProcessMID)
1078   Вызывает PrepareCurrentPostProcessSettings()
```

<a id="sym-354776"></a>

## UWaterBodyComponent::CreateOrUpdateWaterInfoMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1082 · function

```
void UWaterBodyComponent::CreateOrUpdateWaterInfoMID()
```

AST · строки 1082–1098

```
1084 Если (GetWorld())
1086   Записывает в WaterInfoMID значение FWaterUtils::GetOrCreateTransientMID(WaterInfoMID, TEXT("WaterInfoMID"), WaterInfoMaterial, GetTransientMIDFlags())
1087   Если (UWaterBodyInfoMeshComponent* WaterInfoMesh = GetWaterInfoMeshComponent())
1089     Вызывает WaterInfoMesh->SetMaterial(0, WaterInfoMID)
1091   Если (UWaterBodyInfoMeshComponent* DilatedWaterMesh = GetDilatedWaterInfoMeshComponent())
1093     Вызывает DilatedWaterMesh->SetMaterial(0, WaterInfoMID)
1096   Вызывает SetDynamicParametersOnWaterInfoMID(WaterInfoMID)
```

<a id="sym-354777"></a>

## UWaterBodyComponent::CreateOrUpdateWaterStaticMeshMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1100 · function

```
void UWaterBodyComponent::CreateOrUpdateWaterStaticMeshMID()
```

AST · строки 1100–1118

```
1102 Если (GetWorld())
1104   Записывает в WaterStaticMeshMID значение FWaterUtils::GetOrCreateTransientMID(WaterStaticMeshMID, TEXT("WaterLODMID"), WaterStaticMeshMaterial, GetTransientMIDFlags())
1105   Если (AWaterBody* WaterBodyActor = GetWaterBodyActor())
1107     Перебор — for (UWaterBodyStaticMeshComponent* WaterBodyStaticMeshComponent : WaterBodyActor->GetWaterBodyStaticMeshComponents())
1109       Если (IsValid(WaterBodyStaticMeshComponent))
1111         Вызывает WaterBodyStaticMeshComponent->SetMaterial(0, WaterStaticMeshMID)
1116   Вызывает SetDynamicParametersOnMID(WaterStaticMeshMID)
```

<a id="sym-354778"></a>

## UWaterBodyComponent::PrepareCurrentPostProcessSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1120 · function

```
void UWaterBodyComponent::PrepareCurrentPostProcessSettings()
```

AST · строки 1120–1141

```
1124 Записывает в CurrentPostProcessSettings значение UnderwaterPostProcessSettings.PostProcessSettings
1127 Если (UnderwaterPostProcessMID != nullptr)
1129   Если (CurrentPostProcessSettings.WeightedBlendables.Array.Num() == 0)
1131     Вызывает CurrentPostProcessSettings.WeightedBlendables.Array.Emplace()
1133   Объявляет — FWeightedBlendable& Blendable = CurrentPostProcessSettings.WeightedBlendables.Array[0];
1134   Записывает в Blendable.Object значение UnderwaterPostProcessMID
1135   Записывает в Blendable.Weight значение 1.0f
1137 Иначе
1139   Вызывает CurrentPostProcessSettings.WeightedBlendables.Array.Empty()
```

<a id="sym-354779"></a>

## UWaterBodyComponent::FindLandscape

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1143 · function

```
ALandscapeProxy * UWaterBodyComponent::FindLandscape() const
```

AST · строки 1143–1162

```
1145 Если (!Landscape.IsValid())
1147   Объявляет — const FBox ComponentBounds = Bounds.GetBox();
1148   Цикл — for (TObjectIterator<ALandscapeProxy> It; It; ++It)
1150     Если (It->GetWorld() == GetWorld())
1152       Объявляет — const FBox Box = It->GetComponentsBoundingBox();
1153       Если (Box.IntersectXY(ComponentBounds))
1155         Записывает в Landscape значение *It
1156         Возвращает Landscape.Get()
1161 Возвращает Landscape.Get()
```

<a id="sym-354780"></a>

## UWaterBodyComponent::UpdateVisibility

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1164 · function

```
void UWaterBodyComponent::UpdateVisibility()
```

AST · строки 1164–1195

```
1166 Если (UWorld* World = GetWorld())
1168   Объявляет — const bool bIsWaterRenderingEnabled = FWaterUtils::IsWaterEnabled(/*bIsRenderThread = */false);
1170   Объявляет — bool bIsRenderedByWaterMesh = ShouldGenerateWaterMeshTile();
1174   Объявляет — bool bLocalVisible = bIsWaterRenderingEnabled && !bIsRenderedByWaterMesh && GetVisibleFlag();
1175   Объявляет — bool bLocalHiddenInGame = !bIsWaterRenderingEnabled || bIsRenderedByWaterMesh || bHiddenInGame;
1177   Перебор — for (UPrimitiveComponent* Component : GetStandardRenderableComponents())
1179     Вызывает Component->SetVisibility(bLocalVisible)
1180     Вызывает Component->SetHiddenInGame(bLocalHiddenInGame)
1185   Объявляет — const bool bPreviousIsRenderedByWaterMeshAndVisible = bIsRenderedByWaterMeshAndVisible;
1186   Записывает в bIsRenderedByWaterMeshAndVisible значение bIsRenderedByWaterMesh && ShouldRender()
1187   Объявляет — const bool bHasVisibilityChanged = (bIsRenderedByWaterMeshAndVisible != bPreviousIsRenderedByWaterMeshAndVisible);
1189   Если (bHasVisibilityChanged)
1192     Вызывает MarkOwningWaterZoneForRebuild(EWaterZoneRebuildFlags::All)
```

<a id="sym-354781"></a>

## UWaterBodyComponent::PreEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1198 · function

```
void UWaterBodyComponent::PreEditUndo()
```

AST · строки 1198–1204

```
1200 Вызывает Super::PreEditUndo()
1203 Вызывает RegisterOnUpdateWavesData(GetWaterWaves(), /*bRegister = */false)
```

<a id="sym-354782"></a>

## UWaterBodyComponent::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1206 · function

```
void UWaterBodyComponent::PostEditUndo()
```

AST · строки 1206–1229

```
1208 Если (AWaterBody* WaterBodyActor = GetWaterBodyActor())
1210   Вызывает WaterBodyActor->CleanupInvalidStaticMeshComponents()
1213 Вызывает Super::PostEditUndo()
1217 Если (IsRegistered())
1219   Объявляет — FOnWaterBodyChangedParams Params;
1220   Записывает в Params.bShapeOrPositionChanged значение true
1221   Записывает в Params.bWeightmapSettingsChanged значение true
1222   Вызывает OnWaterBodyChanged(Params)
1225   Вызывает RegisterOnUpdateWavesData(GetWaterWaves(), /*bRegister = */true)
1227   Вызывает RequestGPUWaveDataUpdate()
```

<a id="sym-354783"></a>

## UWaterBodyComponent::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1231 · function

```
void UWaterBodyComponent::PostEditImport()
```

AST · строки 1231–1242

```
1233 Вызывает Super::PostEditImport()
1235 Объявляет — FOnWaterBodyChangedParams Params;
1236 Записывает в Params.bShapeOrPositionChanged значение true
1237 Записывает в Params.bWeightmapSettingsChanged значение true
1238 Записывает в Params.bUserTriggered значение true
1239 Вызывает OnWaterBodyChanged(Params)
1241 Вызывает RequestGPUWaveDataUpdate()
```

<a id="sym-354784"></a>

## UWaterBodyComponent::OnPostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1244 · function

```
void UWaterBodyComponent::OnPostEditChangeProperty(FOnWaterBodyChangedParams & InOutOnWaterBodyChangedParams)
```

AST · строки 1244–1285

```
1246 Объявляет — const FPropertyChangedEvent& PropertyChangedEvent = InOutOnWaterBodyChangedParams.PropertyChangedEvent;
1247 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1248 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, LayerWeightmapSettings))
1250   Записывает в InOutOnWaterBodyChangedParams.bWeightmapSettingsChanged значение true
1252 Иначе
1252   Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, WaterMaterial)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, UnderwaterPostProcessMaterial)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, WaterInfoMaterial)))
1256     Вызывает UpdateMaterialInstances()
1258   Иначе
1258     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, WaterStaticMeshMaterial))
1260       Вызывает UpdateMaterialInstances()
1262     Иначе
1262       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, TargetWaveMaskDepth))
1264         Вызывает RequestGPUWaveDataUpdate()
1266       Иначе
1266         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, MaxWaveHeightOffset))
1269           Записывает в InOutOnWaterBodyChangedParams.bShapeOrPositionChanged значение true
1271         Иначе
1271           Если (PropertyChangedEvent.MemberProperty && (PropertyChangedEvent.MemberProperty->GetFName() == FName(TEXT("RelativeScale3D")) || PropertyChangedEvent.MemberProperty->GetFName() == FName(TEXT("RelativeRotation"))))
1274             Вызывает FixupEditorTransform()
1275             Записывает в InOutOnWaterBodyChangedParams.bShapeOrPositionChanged значение true
1277           Иначе
1277             Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, StaticMeshSettings))
1279               Вызывает UpdateWaterBodyStaticMeshComponents()
1281             Иначе
1281               Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, WaterZoneOverride))
1283                 Вызывает UpdateWaterZones()
```

<a id="sym-354785"></a>

## UWaterBodyComponent::CheckWaterBodyStatus

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1287 · function

```
TArray<TSharedRef<FTokenizedMessage>> UWaterBodyComponent::CheckWaterBodyStatus()
```

AST · строки 1287–1355

```
1289 Объявляет — TArray<TSharedRef<FTokenizedMessage>> Result;
1291 Объявляет — const UWorld* World = GetWorld();
1292 Если (!IsTemplate() && World && World->WorldType != EWorldType::EditorPreview)
1294   Если (GetWaterBodyActor() == nullptr)
1296     Вызывает Result.Add(FTokenizedMessage::Create(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_MissingWaterBodyActor", "WaterBodyComponent is attached to an actor which is not an AWaterBody ({0})! WaterBodyComponents required parent water body actors to function correctly"), FText::FromString(GetOwner() ? GetOwner()->GetActorLabel() : TEXT(""))))))
1302   Иначе
1304     Если (AffectsWaterMesh())
1306       Объявляет — AWaterZone* WaterZone = GetWaterZone();
1307       Если (WaterZone == nullptr)
1309         Если (!StaticMeshSettings.bEnableWaterBodyStaticMesh)
1311           Вызывает Result.Add(FTokenizedMessage::Create(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_MissingWaterZone", "Water body {0} without a static mesh fallback requires a WaterZone actor to be rendered. Please add one to the map or enable the static mesh fallback. "), FText::FromString(GetWaterBodyActor()->GetActorLabel())))))
1318       Иначе
1320         Если (WaterZone->IsLocalOnlyTessellationEnabled() && !StaticMeshSettings.bEnableWaterBodyStaticMesh)
1322           Вызывает Result.Add(FTokenizedMessage::Create(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_LocalTessellationWithoutStaticMesh", "Water body {0} is rendered by a water zone with local tessellation enabled but does not have its own static mesh enabled to fallback on!"), FText::FromString(GetWaterBodyActor()->GetActorLabel())))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_MessageAction_EnableWaterBodyStaticMesh", "Click here to enable the static mesh"), FText(), FOnActionTokenExecuted::CreateUObject(this, &UWaterBodyComponent::SetWaterBodyStaticMeshEnabled, true), true)) )
1332         Если (GetWaterInfoMeshComponent() == nullptr || GetWaterInfoMeshComponent()->GetStaticMesh() == nullptr)
1334           Вызывает Result.Add(FTokenizedMessage::Create(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_MissingWaterBodyMesh", "Water body {0} has no mesh information. This is caused by the water spline forming invalid geometry or not having enough spline points to be a valid shape. Adjust the water spline to resolve this issue."), FText::FromString(GetWaterBodyActor()->GetActorLabel())))) )
1344     Если (AffectsLandscape() && (FindLandscape() == nullptr))
1346       Вызывает Result.Add(FTokenizedMessage::Create(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_MissingLandscape", "Water body {0} requires a Landscape to be rendered. Please add one to the map. "), FText::FromString(GetWaterBodyActor()->GetActorLabel())))))
1354 Возвращает Result
```

<a id="sym-354786"></a>

## UWaterBodyComponent::CheckForErrors

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1357 · function

```
void UWaterBodyComponent::CheckForErrors()
```

AST · строки 1357–1366

```
1359 Вызывает Super::CheckForErrors()
1361 Объявляет — TArray<TSharedRef<FTokenizedMessage>> StatusMessages = CheckWaterBodyStatus();
1362 Перебор — for (const TSharedRef<FTokenizedMessage>& StatusMessage : StatusMessages)
1364   Вызывает FMessageLog("MapCheck").AddMessage(StatusMessage)
```

<a id="sym-354787"></a>

## UWaterBodyComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1368 · function

```
void UWaterBodyComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1368–1380

```
1370 Объявляет — FOnWaterBodyChangedParams Params(PropertyChangedEvent);
1371 Записывает в Params.bUserTriggered значение true
1372 Вызывает OnPostEditChangeProperty(Params)
1374 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1376 Если (!IsTemplate())
1378   Вызывает OnWaterBodyChanged(Params)
```

<a id="sym-354788"></a>

## UWaterBodyComponent::OnWaterSplineDataChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1382 · function

```
void UWaterBodyComponent::OnWaterSplineDataChanged(const FOnWaterSplineDataChangedParams & InParams)
```

AST · строки 1382–1389

```
1385 Объявляет — FOnWaterBodyChangedParams Params(InParams.PropertyChangedEvent);
1386 Записывает в Params.bShapeOrPositionChanged значение true
1387 Записывает в Params.bUserTriggered значение InParams.bUserTriggered
1388 Вызывает OnWaterBodyChanged(Params)
```

<a id="sym-354789"></a>

## UWaterBodyComponent::RegisterOnUpdateWavesData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1391 · function

```
void UWaterBodyComponent::RegisterOnUpdateWavesData(UWaterWavesBase * InWaterWaves,bool bRegister)
```

AST · строки 1391–1404

```
1393 Если (InWaterWaves != nullptr)
1395   Если (bRegister)
1397     Вызывает InWaterWaves->OnUpdateWavesData.AddUObject(this, &UWaterBodyComponent::OnWavesDataUpdated)
1399   Иначе
1401     Вызывает InWaterWaves->OnUpdateWavesData.RemoveAll(this)
```

<a id="sym-354790"></a>

## UWaterBodyComponent::OnWavesDataUpdated

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1406 · function

```
void UWaterBodyComponent::OnWavesDataUpdated(UWaterWavesBase * InWaterWaves,EPropertyChangeType::Type InChangeType)
```

AST · строки 1406–1416

```
1408 Вызывает RequestGPUWaveDataUpdate()
1410 Объявляет — FOnWaterBodyChangedParams Params;
1412 Записывает в Params.PropertyChangedEvent.ChangeType значение InChangeType
1413 Записывает в Params.bShapeOrPositionChanged значение true
1414 Записывает в Params.bUserTriggered значение true
1415 Вызывает OnWaterBodyChanged(Params)
```

<a id="sym-354791"></a>

## UWaterBodyComponent::OnWaterSplineMetadataChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1418 · function

```
void UWaterBodyComponent::OnWaterSplineMetadataChanged(const FOnWaterSplineMetadataChangedParams & InParams)
```

AST · строки 1418–1445

```
1420 Объявляет — bool bShapeOrPositionChanged = false;
1422 Объявляет — FName ChangedProperty = InParams.PropertyChangedEvent.GetPropertyName();
1423 Если ((ChangedProperty == NAME_None) || (ChangedProperty == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, Depth)) || (ChangedProperty == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, RiverWidth)) || (ChangedProperty == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, WaterVelocityScalar)))
1429   Записывает в bShapeOrPositionChanged значение true
1432 Если ((ChangedProperty == NAME_None) || (ChangedProperty == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, RiverWidth)))
1436   Вызывает GetWaterSpline()->SynchronizeWaterProperties()
1440 Объявляет — FOnWaterBodyChangedParams Params;
1441 Записывает в Params.bShapeOrPositionChanged значение bShapeOrPositionChanged
1442 Записывает в Params.bWeightmapSettingsChanged значение false
1443 Записывает в Params.bUserTriggered значение InParams.bUserTriggered
1444 Вызывает OnWaterBodyChanged(Params)
```

<a id="sym-354792"></a>

## UWaterBodyComponent::RegisterOnChangeWaterSplineData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1447 · function

```
void UWaterBodyComponent::RegisterOnChangeWaterSplineData(bool bRegister)
```

AST · строки 1447–1472

```
1449 Если (UWaterSplineComponent* WaterSpline = GetWaterSpline())
1451   Если (bRegister)
1453     Вызывает WaterSpline->OnWaterSplineDataChanged().AddUObject(this, &UWaterBodyComponent::OnWaterSplineDataChanged)
1455   Иначе
1457     Вызывает WaterSpline->OnWaterSplineDataChanged().RemoveAll(this)
1461 Если (WaterSplineMetadata != nullptr)
1463   Если (bRegister)
1465     Вызывает WaterSplineMetadata->OnChangeMetadata.AddUObject(this, &UWaterBodyComponent::OnWaterSplineMetadataChanged)
1467   Иначе
1469     Вызывает WaterSplineMetadata->OnChangeMetadata.RemoveAll(this)
```

<a id="sym-354793"></a>

## UWaterBodyComponent::GetNavigationData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1476 · function

```
void UWaterBodyComponent::GetNavigationData(struct FNavigationRelevantData & Data) const
```

AST · строки 1476–1506

```
1478 Если (IsNavigationRelevant())
1480   Объявляет — TArray<UPrimitiveComponent*> LocalCollisionComponents = GetCollisionComponents(/*bInOnlyEnabledComponents = */true);
1481   Цикл — for (int32 CompIdx = 0; CompIdx < LocalCollisionComponents.Num(); CompIdx++)
1483     Объявляет — UPrimitiveComponent* PrimComp = LocalCollisionComponents[CompIdx];
1484     Если (PrimComp == nullptr)
1486       Вызывает UE_LOGF(LogNavigation, Warning, "%ls: skipping null collision component at index %d in %ls", ANSI_TO_TCHAR(__FUNCTION__), CompIdx, *GetFullNameSafe(this))
1487       Переходит к следующей итерации — continue;
1491     Объявляет — FCompositeNavModifier CompositeNavModifier;
1492     Вызывает CompositeNavModifier.CreateAreaModifiers(PrimComp, WaterNavAreaClass)
1493     Перебор — for (FAreaNavModifier& AreaNavModifier : CompositeNavModifier.GetMutableAreas())
1495       Вызывает AreaNavModifier.SetExpandTopByCellHeight(true)
1498     Вызывает Data.Modifiers.Add(CompositeNavModifier)
1500     Если (PrimComp != this)
1502       Вызывает PrimComp->GetNavigationData(Data)
```

<a id="sym-354794"></a>

## UWaterBodyComponent::GetNavigationBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1508 · function

```
FBox UWaterBodyComponent::GetNavigationBounds() const
```

Возвращает результат GetCollisionComponentBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1511

```
1510 Возвращает GetCollisionComponentBounds()
```

<a id="sym-354795"></a>

## UWaterBodyComponent::IsNavigationRelevant

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1513 · function

```
bool UWaterBodyComponent::IsNavigationRelevant() const
```

AST · строки 1513–1516

```
1515 Возвращает Super::IsNavigationRelevant() && (GetCollisionComponents().Num() > 0)
```

<a id="sym-354796"></a>

## UWaterBodyComponent::ApplyCollisionSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1518 · function

```
void UWaterBodyComponent::ApplyCollisionSettings()
```

AST · строки 1518–1526

```
1521 Объявляет — TArray<UPrimitiveComponent*> CollisionComponents = GetCollisionComponents(/*bInOnlyEnabledComponents = */false);
1522 Перебор — for (UPrimitiveComponent* CollisionComponent : CollisionComponents)
1524   Вызывает CopySharedCollisionSettingsToComponent(CollisionComponent)
```

<a id="sym-354797"></a>

## UWaterBodyComponent::ApplyNavigationSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1528 · function

```
void UWaterBodyComponent::ApplyNavigationSettings()
```

AST · строки 1528–1536

```
1531 Объявляет — const TArray<UPrimitiveComponent*> CollisionComponents = GetCollisionComponents(/*bInOnlyEnabledComponents = */false);
1532 Перебор — for (UPrimitiveComponent* CollisionComponent : CollisionComponents)
1534   Вызывает CopySharedNavigationSettingsToComponent(CollisionComponent)
```

<a id="sym-354798"></a>

## UWaterBodyComponent::RequestGPUWaveDataUpdate

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1538 · function

```
void UWaterBodyComponent::RequestGPUWaveDataUpdate()
```

AST · строки 1538–1544

```
1540 Если (FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(GetWorld()))
1542   Вызывает Manager->RequestWaveDataRebuild()
```

<a id="sym-354799"></a>

## UWaterBodyComponent::BeginUpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1546 · function

```
void UWaterBodyComponent::BeginUpdateWaterBody()
```

Передаёт управление UpdateSplineComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1546–1549

```
1548 Вызывает UpdateSplineComponent()
```

<a id="sym-354800"></a>

## UWaterBodyComponent::UpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1551 · function

```
void UWaterBodyComponent::UpdateWaterBody(bool bWithExclusionVolumes)
```

AST · строки 1551–1562

```
1555 Если (!bWithExclusionVolumes || GetExclusionVolumes().Num() > 0)
1557   Вызывает OnUpdateBody(bWithExclusionVolumes)
1561 Вызывает UpdateBounds()
```

<a id="sym-354801"></a>

## UWaterBodyComponent::UpdateAll

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1564 · function

```
void UWaterBodyComponent::UpdateAll(const FOnWaterBodyChangedParams & InParams)
```

AST · строки 1564–1638

```
1566 Вызывает BeginUpdateWaterBody()
1568 Объявляет — AWaterBody* WaterBodyOwner = GetWaterBodyActor();
1569 Если (WaterBodyOwner == nullptr)
1571   Завершает вызов без значения
1574 Объявляет — const bool bUserTriggered = InParams.bUserTriggered;
1575 Объявляет — bool bShapeOrPositionChanged = InParams.bShapeOrPositionChanged;
1578 Если (GIsEditor || IsBodyDynamic())
1580   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterBodyComponent::UpdateAll)
1582   Обновляет bShapeOrPositionChanged операцией |= с UpdateWaterHeight()
1584   Если (bShapeOrPositionChanged)
1587     Вызывает Landscape.Reset()
1591   Вызывает UpdateWaterBody(/* bWithExclusionVolumes*/false)
1594   Если (bShapeOrPositionChanged)
1596     Вызывает UpdateIslands()
1598     Вызывает UpdateExclusionVolumes()
1601     Если (bUserTriggered)
1603       Вызывает UpdateWaterZones()
1608   Вызывает UpdateWaterBody(/*bWithExclusionVolumes*/true)
1610   Вызывает ApplyCollisionSettings()
1612   Вызывает ApplyNavigationSettings()
1614   Если (bShapeOrPositionChanged)
1616     Объявляет — EWaterZoneRebuildFlags RebuildFlags = EWaterZoneRebuildFlags::All;
1617     Если (!UE::Water::ShouldUpdateWaterMeshForPropertyChange(InParams.PropertyChangedEvent))
1619       Вызывает EnumRemoveFlags(RebuildFlags, EWaterZoneRebuildFlags::UpdateWaterMesh)
1622     Вызывает MarkOwningWaterZoneForRebuild(RebuildFlags)
1626   Если (IsRegistered() && IsNavigationRelevant())
1628     Вызывает FNavigationSystem::UpdateActorAndComponentData(*WaterBodyOwner)
1631   Ветка препроцессора — #if WITH_EDITOR
1632     Вызывает UpdateWaterSpriteComponent()
1637 Вызывает UpdateVisibility()
```

<a id="sym-354802"></a>

## UWaterBodyComponent::OnPostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1640 · function

```
void UWaterBodyComponent::OnPostRegisterAllComponents()
```

AST · строки 1640–1678

```
1642 Ветка препроцессора — #if WITH_EDITOR
1644   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterOwningZonePointerFixup)
1646     Если (OwningWaterZone.IsNull())
1649       Вызывает UpdateWaterZones(/** bAllowChangesDuringCook = */ true)
1654   Объявляет — bool bIsConservativeRasterMeshInvalid = false;
1655   Если (UWaterBodyInfoMeshComponent* WaterInfoMeshComponent = GetWaterInfoMeshComponent(); IsValid(WaterInfoMeshComponent) && IsValid(WaterInfoMeshComponent->GetStaticMesh()))
1657     Объявляет — const bool bHasConservativeRasterMesh = WaterInfoMeshComponent->bIsConservativeRasterCompatible;
1658     Объявляет — const bool bShouldHaveConservativeRastermesh = CVarWaterBodyBuildConservativeRasterizationMesh.GetValueOnGameThread() != 0;
1659     Записывает в bIsConservativeRasterMeshInvalid значение (bHasConservativeRasterMesh != bShouldHaveConservativeRastermesh)
1662   Если (AffectsWaterInfo() && (bIsConservativeRasterMeshInvalid || GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyStaticMeshFixup))
1664     Объявляет — const IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
1665     Если (IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
1667       Если (GetWorld() && GetWorld()->WorldType == EWorldType::Editor)
1669         Вызывает WaterEditorServices->TryMarkPackageAsModified(GetPackage())
1672     Вызывает UpdateWaterBodyRenderData()
1676   Вызывает UpdateWaterSpriteComponent()
```

<a id="sym-354803"></a>

## UWaterBodyComponent::UpdateSplineComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1680 · function

```
void UWaterBodyComponent::UpdateSplineComponent()
```

AST · строки 1680–1690

```
1682 Если (UWaterSplineComponent* WaterSpline = GetWaterSpline())
1684   Ветка препроцессора — #if WITH_EDITOR
1686     Вызывает WaterSpline->SynchronizeWaterProperties()
1688   Вызывает WaterSpline->SetClosedLoop(IsWaterSplineClosedLoop())
```

<a id="sym-354804"></a>

## UWaterBodyComponent::OnWaterBodyChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1692 · function

```
void UWaterBodyComponent::OnWaterBodyChanged(const FOnWaterBodyChangedParams & InParams)
```

AST с фрагментами · строки 1692–1728

```
1694 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterBodyComponent::OnWaterBodyChanged)
1698 Если (GetWaterSpline())
1700   Вызывает UpdateAll(InParams)
1703   Если (InParams.bShapeOrPositionChanged)
1705     Вызывает SetDynamicParametersOnUnderwaterPostProcessMID(UnderwaterPostProcessMID)
1709 Ветка препроцессора — #if WITH_EDITOR
1710   Если (UE::Water::ShouldUpdateWaterMeshForPropertyChange(InParams.PropertyChangedEvent))
1712     Вызывает UpdateWaterBodyRenderData()
1715   Объявляет — AWaterBody* const WaterBodyActor = GetWaterBodyActor();
1716   Если (WaterBodyActor == nullptr)
1718     Завершает вызов без значения
1722   Объявляет — IWaterBrushActorInterface::FWaterBrushActorChangedEventParams Params(WaterBodyActor, InParams.PropertyChangedEvent);
1723   Записывает в Params.bUserTriggered значение InParams.bUserTriggered
1724   Записывает в Params.bShapeOrPositionChanged значение InParams.bShapeOrPositionChanged
1725   Записывает в Params.bWeightmapSettingsChanged значение InParams.bWeightmapSettingsChanged
1726   Вызывает WaterBodyActor->BroadcastWaterBrushActorChangedEvent(Params)
```

<a id="sym-354805"></a>

## UWaterBodyComponent::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1730 · function

```
void UWaterBodyComponent::Serialize(FArchive & Ar)
```

AST · строки 1730–1762

```
1732 Вызывает Super::Serialize(Ar)
1734 Вызывает Ar.UsingCustomVersion(FWaterCustomVersion::GUID)
1735 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1737 Ветка препроцессора — #if WITH_EDITOR
1738   Если (Ar.IsObjectReferenceCollector() && Ar.IsSaving())
1740     Объявляет — FSoftObjectPathSerializationScope EditorOnlyScope(ESoftObjectPathCollectType::EditorOnlyCollect);
1741     Объявляет — FSoftObjectPath WaterSpriteTexture(GetWaterSpriteTextureName());
1742     Операция — Ar << WaterSpriteTexture
1745   Если (Ar.IsLoading())
1749     Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::DefaultWaterInfoMaterialAssignmentMoved)
1754       Если (WaterInfoMaterial == nullptr)
1756         Объявляет — FCookLoadScope UsedInGameScope(ECookLoadType::UsedInGame);
1757         Записывает в WaterInfoMaterial значение GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterInfoMaterial()
```

<a id="sym-354806"></a>

## UWaterBodyComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1764 · function

```
void UWaterBodyComponent::PostLoad()
```

AST · строки 1764–1883

```
1766 Вызывает Super::PostLoad()
1768 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1770   Если (!bOverrideWaterMesh_DEPRECATED && (WaterMeshOverride != nullptr) && (GetWaterBodyType() != EWaterBodyType::Transition))
1772     Записывает в WaterMeshOverride значение nullptr
1776   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterHLODSupportAdded)
1778     Если (const AWaterZone* WaterZone = GetWaterZone())
1780       Объявляет — const UWaterMeshComponent* WaterMeshComponent = WaterZone->GetWaterMeshComponent();
1781       Вызывает check(WaterMeshComponent)
1783       Записывает в WaterHLODMaterial значение WaterMeshComponent->FarDistanceMaterial
1788 Вызывает DeprecateData()
1790 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1791   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyPhysicalMaterialPropertyRemoval)
1793     Вызывает SetPhysMaterialOverride(PhysicalMaterial_DEPRECATED)
1797 Если ((IsComponentPSOPrecachingEnabled() && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform)))
1799   Объявляет — FPSOPrecacheParams PrecachePSOParams;
1800   Вызывает SetupPrecachePSOParams(PrecachePSOParams)
1802   Объявляет — const FVertexFactoryType* VFType = &FLocalVertexFactory::StaticType;
1803   Объявляет — FPSOPrecacheVertexFactoryDataList VFDataList;
1804   Вызывает VFDataList.Add(FPSOPrecacheVertexFactoryData(VFType))
1806   Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials = { WaterMaterial, UnderwaterPostProcessMaterial, WaterInfoMaterial };
1808   Перебор — for (TObjectPtr<UMaterialInterface>& Mat : Materials)
1810     Если (Mat)
1812       Вызывает Mat->ConditionalPostLoad()
1813       Вызывает Mat->PrecachePSOs(VFType, PrecachePSOParams)
1818 Ветка препроцессора — #if WITH_EDITOR
1819   Вызывает RegisterOnUpdateWavesData(GetWaterWaves(), /* bRegister = */true)
1821   Если (IsTemplate() && ((OwningWaterZone != nullptr) || (!OwningWaterZone.GetAssetName().IsEmpty())))
1823     Объявляет — TWeakObjectPtr<UWaterBodyComponent> WaterBodyComponent = this;
1825     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Warning_WaterZoneReferenceInCDO", "WaterBodyComponent contains a reference to {0} but is a template object. Please use the following action to mark the package dirty then save it."), FText::FromString(OwningWaterZone.GetLongPackageName())))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_MarkWaterBodyComponentPackageDirty", "Mark WaterBodyComponent package Dirty"), LOCTEXT("MapCheck_MarkWaterBodyComponentPackageDirty_Desc", "Marks the WaterBodyComponent's package dirty."), FOnActionTokenExecuted::CreateLambda([WaterBodyComponent]() { if (WaterBodyComponent.IsValid()) { WaterBodyComponent->MarkPackageDirty(); } }), /*bInSingleUse = */true))
1839     Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
1841     Вызывает OwningWaterZone.Reset()
1845   Объявляет — bool bNotifyModifiedPackage = false;
1853   Если (DetailMode != DM_Low || (GetWaterSpline() && GetWaterSpline()->DetailMode != DM_Low))
1855     Записывает в DetailMode значение DM_Low
1856     Если (UWaterSplineComponent* SplineComp = GetWaterSpline())
1858       Записывает в SplineComp->DetailMode значение DM_Low
1860     Записывает в bNotifyModifiedPackage значение true
1863   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::RebuildWaterMeshDataTSetChange)
1865     Вызывает UpdateWaterBodyRenderData()
1867     Записывает в bNotifyModifiedPackage значение true
1871   Если (bNotifyModifiedPackage)
1873     Объявляет — const IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
1874     Если (IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
1876       Если (GetWorld() && GetWorld()->WorldType == EWorldType::Editor)
1878         Вызывает WaterEditorServices->TryMarkPackageAsModified(GetPackage())
```

<a id="sym-354807"></a>

## UWaterBodyComponent::PostLoad::__anon6675dd370102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1832 · function

```
UWaterBodyComponent::PostLoad::__anon6675dd370102()
```

Лямбда AST · строки 1832–1837

```
1831 Захват лямбды — [WaterBodyComponent]
1833 Если (WaterBodyComponent.IsValid())
1835   Вызывает WaterBodyComponent->MarkPackageDirty()
```

<a id="sym-354808"></a>

## UWaterBodyComponent::DeprecateData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1885 · function

```
void UWaterBodyComponent::DeprecateData()
```

AST · строки 1885–1909

```
1887 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1888   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentCollisionSettingsRefactor)
1891     Вызывает SetCollisionProfileName(CollisionProfileName_DEPRECATED)
1892     Вызывает SetGenerateOverlapEvents(bGenerateCollisions_DEPRECATED)
1894     Вызывает ApplyCollisionSettings()
1896     Объявляет — bool bCanAffectNav = bGenerateCollisions_DEPRECATED && bCanAffectNavigation_DEPRECATED;
1897     Вызывает SetCustomNavigableGeometry(bCanAffectNav ? EHasCustomNavigableGeometry::EvenIfNotCollidable : EHasCustomNavigableGeometry::No)
1898     Вызывает SetCanEverAffectNavigation(bCanAffectNav)
1899     Записывает в bFillCollisionUnderneathForNavmesh значение bFillCollisionUnderWaterBodiesForNavmesh_DEPRECATED
1901     Вызывает ApplyNavigationSettings()
1904   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyStaticMeshComponents)
1906     Записывает в WaterStaticMeshMaterial значение WaterLODMaterial_DEPRECATED
```

<a id="sym-354809"></a>

## UWaterBodyComponent::OnComponentDestroyed

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1911 · function

```
void UWaterBodyComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 1911–1919

```
1913 Ветка препроцессора — #if WITH_EDITOR
1914   Вызывает RegisterOnChangeWaterSplineData(/*bRegister = */false)
1915   Вызывает RegisterOnUpdateWavesData(GetWaterWaves(), /*bRegister = */false)
1918 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-354810"></a>

## UWaterBodyComponent::OnComponentCollisionSettingsChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1921 · function

```
void UWaterBodyComponent::OnComponentCollisionSettingsChanged(bool bUpdateOverlaps)
```

AST · строки 1921–1930

```
1923 Если (IsRegistered() && !IsTemplate())
1925   Вызывает Super::OnComponentCollisionSettingsChanged(bUpdateOverlaps)
1928   Вызывает ApplyCollisionSettings()
```

<a id="sym-354811"></a>

## UWaterBodyComponent::OnGenerateOverlapEventsChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1932 · function

```
void UWaterBodyComponent::OnGenerateOverlapEventsChanged()
```

AST · строки 1932–1940

```
1934 Если (IsRegistered() && !IsTemplate())
1936   Вызывает Super::OnGenerateOverlapEventsChanged()
1938   Вызывает ApplyCollisionSettings()
```

<a id="sym-354812"></a>

## UWaterBodyComponent::GetResourceSizeEx

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1942 · function

```
void UWaterBodyComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

Передаёт управление Super::GetResourceSizeEx с аргументами CumulativeResourceSize. Сам вызов записан как отдельная инструкция.

AST · строки 1942–1945

```
1944 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-354813"></a>

## UWaterBodyComponent::SetDynamicParametersOnMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1947 · function

```
bool UWaterBodyComponent::SetDynamicParametersOnMID(UMaterialInstanceDynamic * InMID)
```

AST · строки 1947–1966

```
1949 Объявляет — UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld());
1950 Если ((InMID == nullptr) || (WaterSubsystem == nullptr))
1952   Возвращает false
1955 Объявляет — const float GlobalOceanHeight = WaterSubsystem->GetOceanTotalHeight();
1956 Вызывает InMID->SetScalarParameterValue(WaterBodyIndexParamName, WaterBodyIndex)
1957 Вызывает InMID->SetScalarParameterValue(GlobalOceanHeightName, GlobalOceanHeight)
1959 Если (const AWaterZone* WaterZone = GetWaterZone())
1961   Вызывает InMID->SetScalarParameterValue(WaterZoneIndexParamName, WaterZone->GetWaterZoneIndex())
1962   Вызывает InMID->SetTextureParameterValue(WaterVelocityAndHeightName, WaterZone->WaterInfoTextureArray)
1965 Возвращает true
```

<a id="sym-354814"></a>

## UWaterBodyComponent::SetDynamicParametersOnUnderwaterPostProcessMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1968 · function

```
bool UWaterBodyComponent::SetDynamicParametersOnUnderwaterPostProcessMID(UMaterialInstanceDynamic * InMID)
```

AST · строки 1968–1982

```
1970 Объявляет — UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld());
1971 Если ((InMID == nullptr) || (WaterSubsystem == nullptr))
1973   Возвращает false
1977 Вызывает SetDynamicParametersOnMID(InMID)
1981 Возвращает true
```

<a id="sym-354815"></a>

## UWaterBodyComponent::SetDynamicParametersOnWaterInfoMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1984 · function

```
bool UWaterBodyComponent::SetDynamicParametersOnWaterInfoMID(UMaterialInstanceDynamic * InMID)
```

AST · строки 1984–1996

```
1986 Объявляет — UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld());
1987 Если ((InMID == nullptr) || (WaterSubsystem == nullptr))
1989   Возвращает false
1992 Вызывает InMID->SetScalarParameterValue(WaterBodyZOffsetParamName, WaterHeightmapSettings.FalloffSettings.ZOffset)
1993 Вызывает InMID->SetScalarParameterValue(MaxFlowVelocityParamName, FWaterUtils::GetWaterMaxFlowVelocity(false))
1995 Возвращает true
```

<a id="sym-354816"></a>

## UWaterBodyComponent::GetWaveReferenceTime

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 1998 · function

```
float UWaterBodyComponent::GetWaveReferenceTime() const
```

AST · строки 1998–2008

```
2000 Если (HasWaves())
2002   Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
2004     Возвращает WaterSubsystem->GetWaterTimeSeconds()
2007 Возвращает 0.0f
```

<a id="sym-354817"></a>

## UWaterBodyComponent::GetWaveInfoAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2012 · function

```
bool UWaterBodyComponent::GetWaveInfoAtPosition(const FVector & InPosition,float InWaterDepth,bool bInSimpleWaves,FWaveInfo & InOutWaveInfo) const
```

AST · строки 2012–2052

```
2014 Если (!HasWaves())
2016   Возвращает false
2019 Объявляет — float MaxWaveHeight = GetMaxWaveHeight();
2021 Записывает в InOutWaveInfo.ReferenceTime значение GetWaveReferenceTime()
2022 Обновляет InOutWaveInfo.AttenuationFactor операцией *= с GetWaveAttenuationFactor(InPosition, InWaterDepth)
2025 Если (InOutWaveInfo.AttenuationFactor > 0.0f)
2028   Записывает в InOutWaveInfo.MaxHeight значение MaxWaveHeight * InOutWaveInfo.AttenuationFactor
2030   Объявляет — float WaveHeight;
2031   Если (bInSimpleWaves)
2033     Записывает в WaveHeight значение GetSimpleWaveHeightAtPosition(InPosition, InWaterDepth, InOutWaveInfo.ReferenceTime)
2035   Иначе
2037     Объявляет — FVector ComputedNormal;
2038     Записывает в WaveHeight значение GetWaveHeightAtPosition(InPosition, InWaterDepth, InOutWaveInfo.ReferenceTime, ComputedNormal)
2040     Записывает в ComputedNormal значение FMath::Lerp(InOutWaveInfo.Normal, ComputedNormal, InOutWaveInfo.AttenuationFactor)
2041     Если (!ComputedNormal.IsZero())
2043       Записывает в InOutWaveInfo.Normal значение ComputedNormal
2048   Записывает в InOutWaveInfo.Height значение WaveHeight * InOutWaveInfo.AttenuationFactor
2051 Возвращает true
```

<a id="sym-354818"></a>

## UWaterBodyComponent::GetMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2054 · function

```
float UWaterBodyComponent::GetMaxWaveHeight() const
```

AST · строки 2054–2057

```
2056 Возвращает (HasWaves() ? GetWaterWaves()->GetMaxWaveHeight() : 0.0f) + MaxWaveHeightOffset
```

<a id="sym-354819"></a>

## UWaterBodyComponent::CopySharedCollisionSettingsToComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2059 · function

```
void UWaterBodyComponent::CopySharedCollisionSettingsToComponent(UPrimitiveComponent * InComponent)
```

AST · строки 2059–2067

```
2061 Вызывает InComponent->SetCollisionEnabled(GetCollisionEnabled())
2062 Вызывает InComponent->SetNotifyRigidBodyCollision(BodyInstance.bNotifyRigidBodyCollision)
2063 Вызывает InComponent->SetCollisionResponseToChannels(BodyInstance.GetResponseToChannels())
2064 Вызывает InComponent->SetCollisionProfileName(GetCollisionProfileName(), /*bUpdateOverlaps=*/ true)
2065 Вызывает InComponent->SetGenerateOverlapEvents(GetGenerateOverlapEvents())
2066 Вызывает InComponent->SetPhysMaterialOverride(BodyInstance.GetPhysMaterialOverride())
```

<a id="sym-354820"></a>

## UWaterBodyComponent::CopySharedNavigationSettingsToComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2069 · function

```
void UWaterBodyComponent::CopySharedNavigationSettingsToComponent(UPrimitiveComponent * InComponent)
```

AST · строки 2069–2074

```
2071 Вызывает InComponent->SetCanEverAffectNavigation(CanEverAffectNavigation())
2072 Вызывает InComponent->SetCustomNavigableGeometry(HasCustomNavigableGeometry())
2073 Записывает в InComponent->bFillCollisionUnderneathForNavmesh значение GetCollisionEnabled() != ECollisionEnabled::NoCollision && bFillCollisionUnderneathForNavmesh
```

<a id="sym-354821"></a>

## UWaterBodyComponent::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2076 · function

```
float UWaterBodyComponent::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

AST · строки 2076–2081

```
2078 Вызывает check(HasWaves())
2080 Возвращает GetWaterWaves()->GetWaveHeightAtPosition(InPosition, InWaterDepth, InTime, OutNormal)
```

<a id="sym-354822"></a>

## UWaterBodyComponent::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2083 · function

```
float UWaterBodyComponent::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

AST · строки 2083–2088

```
2085 Вызывает check(HasWaves())
2087 Возвращает GetWaterWaves()->GetSimpleWaveHeightAtPosition(InPosition, InWaterDepth, InTime)
```

<a id="sym-354823"></a>

## UWaterBodyComponent::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2090 · function

```
float UWaterBodyComponent::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth) const
```

AST · строки 2090–2095

```
2092 Вызывает check(HasWaves())
2094 Возвращает GetWaterWaves()->GetWaveAttenuationFactor(InPosition, InWaterDepth, TargetWaveMaskDepth)
```

<a id="sym-354824"></a>

## UWaterBodyComponent::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2097 · function

```
UWaterWavesBase * UWaterBodyComponent::GetWaterWaves() const
```

AST · строки 2097–2104

```
2099 Если (AWaterBody* OwningWaterBody = GetWaterBodyActor())
2101   Возвращает OwningWaterBody->GetWaterWaves()
2103 Возвращает nullptr
```

<a id="sym-354825"></a>

## UWaterBodyComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2106 · function

```
bool UWaterBodyComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh) const
```

AST · строки 2106–2110

```
2108 Вызывает checkf(!AffectsWaterInfo(), TEXT("WaterBodyComponent affects water info but does not implement GenerateWaterBodyMesh!"))
2109 Возвращает false
```

<a id="sym-354826"></a>

## UWaterBodyComponent::SetWaterBodyStaticMeshEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2113 · function

```
void UWaterBodyComponent::SetWaterBodyStaticMeshEnabled(bool bEnabled)
```

AST · строки 2113–2122

```
2115 Объявляет — bool bChanged = StaticMeshSettings.bEnableWaterBodyStaticMesh != bEnabled;
2116 Записывает в StaticMeshSettings.bEnableWaterBodyStaticMesh значение bEnabled
2118 Если (bChanged)
2120   Вызывает UpdateWaterBodyRenderData()
```

<a id="sym-354827"></a>

## UWaterBodyComponent::UpdateWaterBodyRenderData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2124 · function

```
void UWaterBodyComponent::UpdateWaterBodyRenderData()
```

AST · строки 2124–2142

```
2127 Если (FApp::CanEverRender() || IsRunningCookCommandlet())
2129   Если (const UWorld* World = GetWorld())
2132     Если (!World->HasBegunPlay() || AreDynamicDataChangesAllowed())
2134       Вызывает UpdateWaterInfoMeshComponents()
2136       Вызывает UpdateWaterBodyStaticMeshComponents()
2138       Вызывает OnWaterBodyRenderDataUpdated()
```

<a id="sym-354828"></a>

## UWaterBodyComponent::OnWaterBodyRenderDataUpdated

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2144 · function

```
void UWaterBodyComponent::OnWaterBodyRenderDataUpdated()
```

AST · строки 2144–2155

```
2146 Объявляет — const bool bAffectsWaterInfo = AffectsWaterInfo();
2147 Объявляет — const bool bAffectsWaterMesh = AffectsWaterMesh();
2149 Вызывает MarkOwningWaterZoneForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* bOnlyWithinWaterBodyBounds = */ false)
2151 Если (bAffectsWaterInfo || bAffectsWaterMesh)
2153   Вызывает MarkRenderStateDirty()
```

<a id="sym-354829"></a>

## UWaterBodyComponent::UpdateWaterInfoMeshComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2157 · function

```
void UWaterBodyComponent::UpdateWaterInfoMeshComponents()
```

AST · строки 2157–2175

```
2159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterBodyComponent::UpdateWaterInfoMeshComponents)
2162 Если (IsTemplate() || (GetWaterBodyActor() && GetWaterBodyActor()->bIsEditorPreviewActor))
2164   Завершает вызов без значения
2167 Если (!AffectsWaterInfo())
2169   Завершает вызов без значения
2172 Объявляет — const bool bShouldBuildConservativeRasterMesh = CVarWaterBodyBuildConservativeRasterizationMesh.GetValueOnGameThread() != 0;
2173 Объявляет — FWaterBodyMeshBuilder MeshBuilder;
2174 Вызывает MeshBuilder.BuildWaterInfoMeshes( this, GetWaterInfoMeshComponent(), GetDilatedWaterInfoMeshComponent(), bShouldBuildConservativeRasterMesh)
```

<a id="sym-354830"></a>

## UWaterBodyComponent::UpdateWaterBodyStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2177 · function

```
void UWaterBodyComponent::UpdateWaterBodyStaticMeshComponents()
```

AST · строки 2177–2211

```
2179 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterBodyComponent::UpdateWaterBodyStaticMeshComponents)
2182 Если (IsTemplate() || (GetOwner() && GetOwner()->bIsEditorPreviewActor))
2184   Завершает вызов без значения
2187 Объявляет — AWaterBody* WaterBodyActor = GetWaterBodyActor();
2188 Если (WaterBodyActor == nullptr)
2190   Завершает вызов без значения
2193 Вызывает WaterBodyActor->CleanupInvalidStaticMeshComponents()
2194 Объявляет — const TArray<TObjectPtr<UWaterBodyStaticMeshComponent>>& WaterBodyStaticMeshComponents = WaterBodyActor->GetWaterBodyStaticMeshComponents();
2196 Объявляет — const bool bShouldUseStaticMesh = StaticMeshSettings.bEnableWaterBodyStaticMesh && (GetWaterMeshOverride() == nullptr) && (GetWaterBodyType() != EWaterBodyType::Transition);
2198 Если (bShouldUseStaticMesh)
2200   Объявляет — FWaterBodyMeshBuilder LODMeshBuilder;
2201   Объявляет — TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> NewStaticMeshComponents = LODMeshBuilder.BuildWaterBodyStaticMesh(this, StaticMeshSettings, WaterBodyStaticMeshComponents);
2203   Объявляет — const int32 RemoveStartIndex = NewStaticMeshComponents.Num();
2204   Объявляет — const int32 NumToRemove = FMath::Max(WaterBodyStaticMeshComponents.Num() - NewStaticMeshComponents.Num(), 0);
2205   Вызывает WaterBodyActor->SetWaterBodyStaticMeshComponents(NewStaticMeshComponents, TConstArrayView<TObjectPtr<UWaterBodyStaticMeshComponent>>(WaterBodyStaticMeshComponents.GetData() + RemoveStartIndex, NumToRemove))
2207 Иначе
2209   Вызывает WaterBodyActor->SetWaterBodyStaticMeshComponents({}, WaterBodyStaticMeshComponents)
```

<a id="sym-354831"></a>

## UWaterBodyComponent::FixupEditorTransform

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2213 · function

```
void UWaterBodyComponent::FixupEditorTransform()
```

AST · строки 2213–2241

```
2217 Объявляет — FVector CurrentScale = GetRelativeScale3D();
2218 Если (CanEverAffectWaterMesh() || FMath::IsNearlyZero(CurrentScale.Z))
2220   Записывает в CurrentScale.Z значение 1.
2222 Если (FMath::IsNearlyZero(CurrentScale.X))
2224   Записывает в CurrentScale.X значение 1.
2226 Если (FMath::IsNearlyZero(CurrentScale.Y))
2228   Записывает в CurrentScale.Y значение 1.
2230 Вызывает SetRelativeScale3D(CurrentScale)
2233 Если (CanEverAffectWaterMesh())
2235   Объявляет — FRotator CorrectedRotation = GetRelativeRotation();
2236   Записывает в CorrectedRotation.Pitch значение 0.f
2237   Записывает в CorrectedRotation.Roll значение 0.f
2238   Вызывает SetRelativeRotation(CorrectedRotation)
```

<a id="sym-354832"></a>

## UWaterBodyComponent::CreateWaterSpriteComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2243 · function

```
void UWaterBodyComponent::CreateWaterSpriteComponent()
```

AST · строки 2243–2266

```
2245 Объявляет — UTexture2D* Texture = nullptr;
2247 Объявляет — FCookLoadScope EditorOnlyScope(ECookLoadType::EditorOnly);
2248 Записывает в Texture значение LoadObject<UTexture2D>(nullptr, GetWaterSpriteTextureName())
2251 Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>(TEXT("Water"));
2252 Если (IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
2254   Вызывает WaterEditorServices->RegisterWaterActorSprite(GetClass(), Texture)
2257 Записывает в bVisualizeComponent значение true
2258 Вызывает CreateSpriteComponent(Texture)
2261 Если (SpriteComponent != nullptr)
2263   Вызывает SpriteComponent->SetRelativeScale3D(FVector(1.f, 1.f, 1.f))
2264   Вызывает SpriteComponent->SetRelativeLocation(FVector(0.f, 0.f, GetDefault<UWaterRuntimeSettings>()->WaterBodyIconWorldZOffset))
```

<a id="sym-354833"></a>

## UWaterBodyComponent::UpdateWaterSpriteComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2268 · function

```
void UWaterBodyComponent::UpdateWaterSpriteComponent()
```

AST · строки 2268–2307

```
2270 Если (SpriteComponent)
2272   Вызывает SpriteComponent->SetVisibility(IsIconVisible())
2274   Объявляет — UTexture2D* IconTexture = SpriteComponent->Sprite;
2275   Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
2276   Если (const IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
2278     Объявляет — bool bHasError = false;
2279     Объявляет — TArray<TSharedRef<FTokenizedMessage>> StatusMessages = CheckWaterBodyStatus();
2280     Перебор — for (const TSharedRef<FTokenizedMessage>& StatusMessage : StatusMessages)
2283       Если (StatusMessage->GetSeverity() <= EMessageSeverity::Error)
2285         Записывает в bHasError значение true
2286         Выходит из ближайшего цикла или switch — break;
2290     Если (bHasError)
2292       Записывает в IconTexture значение WaterEditorServices->GetErrorSprite()
2294     Иначе
2296       Записывает в IconTexture значение WaterEditorServices->GetWaterActorSprite(GetClass())
2301   Объявляет — const FVector ZOffset(0.0f, 0.0f, GetDefault<UWaterRuntimeSettings>()->WaterBodyIconWorldZOffset);
2302   Вызывает SpriteComponent->SetWorldLocation(GetWaterSpriteLocation() + ZOffset)
2303   Записывает в SpriteComponent->Sprite значение IconTexture
2305   Вызывает SpriteComponent->MarkRenderStateDirty()
```

<a id="sym-354834"></a>

## UWaterBodyComponent::GetCustomHLODBuilderClass

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2309 · function

```
TSubclassOf<UHLODBuilder> UWaterBodyComponent::GetCustomHLODBuilderClass() const
```

Возвращает результат UWaterBodyHLODBuilder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2309–2312

```
2311 Возвращает UWaterBodyHLODBuilder::StaticClass()
```

<a id="sym-354835"></a>

## UWaterBodyComponent::GetHLODMeshDescription

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2314 · function

```
FMeshDescription UWaterBodyComponent::GetHLODMeshDescription() const
```

AST · строки 2314–2334

```
2316 Объявляет — FMeshDescription MeshDescription;
2318 Если (WaterMeshOverride)
2320   Объявляет — const int32 LastLOD = WaterMeshOverride->GetNumLODs() - 1;
2323   Объявляет — bool bIsMeshDescriptionValid = WaterMeshOverride->CloneMeshDescription(LastLOD, MeshDescription);
2324   Если (!bIsMeshDescriptionValid)
2326     Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
2327     Вызывает MeshMergeUtilities.RetrieveMeshDescription(WaterMeshOverride, LastLOD, MeshDescription)
2330   Возвращает MeshDescription
2333 Возвращает FWaterBodyMeshBuilder().BuildMeshDescription(this)
```

<a id="sym-354836"></a>

## UWaterBodyComponent::GetHLODMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2336 · function

```
UMaterialInterface * UWaterBodyComponent::GetHLODMaterial() const
```

AST · строки 2336–2339

```
2338 Возвращает WaterHLODMaterial
```

<a id="sym-354837"></a>

## UWaterBodyComponent::SetHLODMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyComponent.cpp, строка 2341 · function

```
void UWaterBodyComponent::SetHLODMaterial(UMaterialInterface * InMaterial)
```

Выполняет присваивание WaterHLODMaterial из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2341–2344

```
2343 Записывает в WaterHLODMaterial значение InMaterial
```

<a id="sym-354838"></a>

## AWaterBodyCustom::AWaterBodyCustom

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomActor.cpp, строка 15 · function

```
AWaterBodyCustom::AWaterBodyCustom(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–23

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в WaterBodyType значение EWaterBodyType::Transition
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Записывает в bAffectsLandscape_DEPRECATED значение false
```

<a id="sym-354839"></a>

## AWaterBodyCustom::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomActor.cpp, строка 25 · function

```
void AWaterBodyCustom::PostLoad()
```

AST · строки 25–39

```
27 Вызывает Super::PostLoad()
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentRefactor)
32     Объявляет — UWaterBodyCustomComponent* CustomComponent = CastChecked<UWaterBodyCustomComponent>(WaterBodyComponent);
33     Если (CustomGenerator_DEPRECATED)
35       Записывает в CustomComponent->MeshComp значение CustomGenerator_DEPRECATED->MeshComp
```

<a id="sym-354840"></a>

## UDEPRECATED_CustomMeshGenerator::UDEPRECATED_CustomMeshGenerator

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomActor.cpp, строка 43 · function

```
UDEPRECATED_CustomMeshGenerator::UDEPRECATED_CustomMeshGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–46

```
44 Инициализирует — : Super(ObjectInitializer)
45 Пустое тело функции.
```

<a id="sym-354841"></a>

## UWaterBodyCustomComponent::UWaterBodyCustomComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 20 · function

```
UWaterBodyCustomComponent::UWaterBodyCustomComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–29

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в bAffectsLandscape значение false
26 Вызывает check(!IsFlatSurface())
27 Вызывает check(!IsWaterSplineClosedLoop())
28 Вызывает check(!IsHeightOffsetSupported())
```

<a id="sym-354842"></a>

## UWaterBodyCustomComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 31 · function

```
TArray<UPrimitiveComponent * > UWaterBodyCustomComponent::GetCollisionComponents(bool bInOnlyEnabledComponents) const
```

AST · строки 31–39

```
33 Объявляет — TArray<UPrimitiveComponent*> Result;
34 Если ((MeshComp != nullptr) && (!bInOnlyEnabledComponents || (MeshComp->GetCollisionEnabled() != ECollisionEnabled::NoCollision)))
36   Вызывает Result.Add(MeshComp)
38 Возвращает Result
```

<a id="sym-354843"></a>

## UWaterBodyCustomComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 41 · function

```
TArray<UPrimitiveComponent * > UWaterBodyCustomComponent::GetStandardRenderableComponents() const
```

AST · строки 41–49

```
43 Объявляет — TArray<UPrimitiveComponent*> Result;
44 Если (MeshComp != nullptr)
46   Вызывает Result.Add(MeshComp)
48 Возвращает Result
```

<a id="sym-354844"></a>

## UWaterBodyCustomComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 51 · function

```
FBoxSphereBounds UWaterBodyCustomComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 51–58

```
53 Если (MeshComp)
55   Возвращает MeshComp->CalcBounds(MeshComp->GetRelativeTransform()).TransformBy(LocalToWorld)
57 Возвращает Super::CalcBounds(LocalToWorld)
```

<a id="sym-354845"></a>

## UWaterBodyCustomComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 60 · function

```
void UWaterBodyCustomComponent::Reset()
```

AST · строки 60–73

```
62 Объявляет — AActor* Owner = GetOwner();
63 Вызывает check(Owner)
65 Объявляет — TArray<UStaticMeshComponent*> MeshComponents;
66 Вызывает Owner->GetComponents(MeshComponents)
68 Записывает в MeshComp значение nullptr
69 Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
71   Вызывает MeshComponent->DestroyComponent()
```

<a id="sym-354846"></a>

## UWaterBodyCustomComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 75 · function

```
void UWaterBodyCustomComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

AST · строки 75–125

```
77 Объявляет — AActor* OwnerActor = GetOwner();
78 Вызывает check(OwnerActor)
80 Если (!MeshComp)
82   Записывает в MeshComp значение NewObject<UStaticMeshComponent>(OwnerActor, TEXT("CustomMeshComponent"), RF_Transactional)
83   Вызывает MeshComp->SetNetAddressable()
84   Вызывает MeshComp->SetupAttachment(this)
85   Записывает в MeshComp->bEnableAutoLODGeneration значение false
87   Если (IsRegistered())
89     Вызывает MeshComp->RegisterComponent()
93 Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents;
94 Вызывает OwnerActor->GetComponents(PrimitiveComponents)
97 Перебор — for (UPrimitiveComponent* Comp : PrimitiveComponents)
99   Ветка препроцессора — #if WITH_EDITORONLY_DATA
100     Если (Comp->IsVisualizationComponent())
102       Переходит к следующей итерации — continue;
105   Если (Comp->IsA<UWaterBodyMeshComponent>())
107     Переходит к следующей итерации — continue;
111   Если (!Comp->IsA<UWaterSplineComponent>())
113     Вызывает CopySharedNavigationSettingsToComponent(Comp)
116   Вызывает Comp->SetMobility(Mobility)
119 Вызывает CreateOrUpdateWaterMID()
120 Вызывает MeshComp->SetStaticMesh(GetWaterMeshOverride())
121 Вызывает MeshComp->SetCastShadow(false)
122 Вызывает CopySharedCollisionSettingsToComponent(MeshComp)
123 Вызывает CopySharedNavigationSettingsToComponent(MeshComp)
124 Вызывает MeshComp->MarkRenderStateDirty()
```

<a id="sym-354847"></a>

## UWaterBodyCustomComponent::CreateOrUpdateWaterMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 127 · function

```
void UWaterBodyCustomComponent::CreateOrUpdateWaterMID()
```

AST · строки 127–134

```
129 Вызывает Super::CreateOrUpdateWaterMID()
130 Если (MeshComp != nullptr)
132   Вызывает MeshComp->SetMaterial(0, WaterMID)
```

<a id="sym-354848"></a>

## UWaterBodyCustomComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 136 · function

```
FPrimitiveSceneProxy * UWaterBodyCustomComponent::CreateSceneProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 136–140

```
139 Возвращает nullptr
```

<a id="sym-354849"></a>

## UWaterBodyCustomComponent::BeginUpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 142 · function

```
void UWaterBodyCustomComponent::BeginUpdateWaterBody()
```

AST · строки 142–153

```
144 Вызывает Super::BeginUpdateWaterBody()
146 Объявляет — UMaterialInstanceDynamic* WaterMaterialInstance = GetWaterMaterialInstance();
147 Если (WaterMaterialInstance && MeshComp)
151   Вызывает MeshComp->SetMaterial(0, WaterMaterialInstance)
```

<a id="sym-354850"></a>

## UWaterBodyCustomComponent::CheckWaterBodyStatus

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 156 · function

```
TArray<TSharedRef<FTokenizedMessage>> UWaterBodyCustomComponent::CheckWaterBodyStatus()
```

AST · строки 156–173

```
158 Объявляет — TArray<TSharedRef<FTokenizedMessage>> StatusMessages = Super::CheckWaterBodyStatus();
160 Если (!IsTemplate())
162   Если (WaterMeshOverride == nullptr && GetWaterBodyActor() != nullptr)
164     Вызывает StatusMessages.Add(FTokenizedMessage::Create(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_MissingCustomWaterMesh", "Custom water body {0} requires a static mesh to be rendered. Please set WaterMeshOverride to a valid static mesh. "), FText::FromString(GetWaterBodyActor()->GetActorLabel())))))
172 Возвращает StatusMessages
```

<a id="sym-354851"></a>

## UWaterBodyCustomComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 175 · function

```
const TCHAR * UWaterBodyCustomComponent::GetWaterSpriteTextureName() const
```

Возвращает результат TEXT с аргументами "/Water/Icons/WaterBodyCustomSprite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает TEXT("/Water/Icons/WaterBodyCustomSprite")
```

<a id="sym-354852"></a>

## UWaterBodyCustomComponent::IsIconVisible

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 180 · function

```
bool UWaterBodyCustomComponent::IsIconVisible() const
```

AST · строки 180–183

```
182 Возвращает (GetWaterMeshOverride() == nullptr)
```

<a id="sym-354853"></a>

## UWaterBodyCustomComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyCustomComponent.cpp, строка 185 · function

```
void UWaterBodyCustomComponent::PostLoad()
```

AST · строки 185–196

```
187 Вызывает Super::PostLoad()
192 Если (MeshComp && MeshComp->IsHLODRelevant())
194   Записывает в MeshComp->bEnableAutoLODGeneration значение false
```

<a id="sym-354854"></a>

## AWaterBodyExclusionVolume::AWaterBodyExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 22 · function

```
AWaterBodyExclusionVolume::AWaterBodyExclusionVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–31

```
23 Инициализирует — : Super(ObjectInitializer)
25 Ветка препроцессора — #if WITH_EDITOR
26   Записывает в ActorIcon значение FWaterIconHelper::EnsureSpriteComponentCreated(this, TEXT("/Water/Icons/WaterBodyExclusionVolumeSprite"))
29   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-354855"></a>

## AWaterBodyExclusionVolume::UpdateOverlappingWaterBodies

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 33 · function

```
void AWaterBodyExclusionVolume::UpdateOverlappingWaterBodies(const FWaterExclusionVolumeChangedParams & Params)
```

AST · строки 33–99

```
35 Объявляет — TArray<FOverlapResult> Overlaps;
37 Объявляет — UWorld* World = GetWorld();
38 Если (World == nullptr)
40   Завершает вызов без значения
43 Объявляет — FBoxSphereBounds Bounds = GetBounds();
44 Вызывает World->OverlapMultiByObjectType(Overlaps, Bounds.Origin, FQuat::Identity, FCollisionObjectQueryParams::AllObjects, FCollisionShape::MakeBox(Bounds.BoxExtent))
47 Объявляет — TSet<UWaterBodyComponent*> ExistingOverlappingBodies;
48 Объявляет — TSet<TWeakObjectPtr<UWaterBodyComponent>> NewOverlappingBodies;
50 Объявляет — TSoftObjectPtr<AWaterBodyExclusionVolume> SoftThis(this);
53 Вызывает FWaterBodyManager::ForEachWaterBodyComponent(World, [SoftThis, &ExistingOverlappingBodies](UWaterBodyComponent* WaterBodyComponent) { if (WaterBodyComponent->ContainsExclusionVolume(SoftThis)) { ExistingOverlappingBodies.Add(WaterBodyComponent); } return true; })
62 Перебор — for (const FOverlapResult& Result : Overlaps)
64   Объявляет — AWaterBody* WaterBody = Result.OverlapObjectHandle.FetchActor<AWaterBody>();
65   Если (WaterBody)
67     Объявляет — bool bWaterBodyIsInList = WaterBodies.Contains(WaterBody);
68     Объявляет — bool bAddToExclusion = (ExclusionMode == EWaterExclusionMode::RemoveWaterBodiesListFromExclusion && !bWaterBodyIsInList) || (ExclusionMode == EWaterExclusionMode::AddWaterBodiesListToExclusion && bWaterBodyIsInList);
71     Если (bAddToExclusion)
73       Объявляет — UWaterBodyComponent* WaterBodyComponent = WaterBody->GetWaterBodyComponent();
74       Вызывает NewOverlappingBodies.Add(WaterBodyComponent)
76       Если (!ExistingOverlappingBodies.Contains(WaterBodyComponent))
78         Вызывает WaterBodyComponent->AddExclusionVolume(this)
85 Объявляет — FOnWaterBodyChangedParams WaterBodyChangedParams(Params.PropertyChangedEvent);
86 Записывает в WaterBodyChangedParams.bUserTriggered значение Params.bUserTriggered
87 Записывает в WaterBodyChangedParams.bShapeOrPositionChanged значение false
88 Записывает в WaterBodyChangedParams.bWeightmapSettingsChanged значение false
89 Перебор — for (UWaterBodyComponent* ExistingBody : ExistingOverlappingBodies)
91   Если (ExistingBody)
93     Если (!NewOverlappingBodies.Contains(ExistingBody))
95       Вызывает ExistingBody->RemoveExclusionVolume(this)
```

<a id="sym-354856"></a>

## AWaterBodyExclusionVolume::UpdateOverlappingWaterBodies::__anon4498ef760102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 54 · function

```
AWaterBodyExclusionVolume::UpdateOverlappingWaterBodies::__anon4498ef760102(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 54–60

```
53 Захват лямбды — [SoftThis, &ExistingOverlappingBodies]
55 Если (WaterBodyComponent->ContainsExclusionVolume(SoftThis))
57   Вызывает ExistingOverlappingBodies.Add(WaterBodyComponent)
59 Возвращает true
```

<a id="sym-354857"></a>

## AWaterBodyExclusionVolume::UpdateActorIcon

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 102 · function

```
void AWaterBodyExclusionVolume::UpdateActorIcon()
```

AST · строки 102–111

```
104 Объявляет — UTexture2D* IconTexture = ActorIcon->Sprite;
105 Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
106 Если (const IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
108   Записывает в IconTexture значение WaterEditorServices->GetWaterActorSprite(GetClass())
110 Вызывает FWaterIconHelper::UpdateSpriteComponent(this, IconTexture)
```

<a id="sym-354858"></a>

## AWaterBodyExclusionVolume::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 114 · function

```
void AWaterBodyExclusionVolume::PostRegisterAllComponents()
```

AST · строки 114–123

```
116 Вызывает Super::PostRegisterAllComponents()
118 Объявляет — FWaterExclusionVolumeChangedParams Params;
119 Записывает в Params.bUserTriggered значение false
120 Вызывает UpdateOverlappingWaterBodies(Params)
122 Вызывает UpdateAffectedWaterBodyCollisions(Params)
```

<a id="sym-354859"></a>

## AWaterBodyExclusionVolume::UpdateAffectedWaterBodyCollisions

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 125 · function

```
void AWaterBodyExclusionVolume::UpdateAffectedWaterBodyCollisions(const FWaterExclusionVolumeChangedParams & Params)
```

AST · строки 125–141

```
127 Объявляет — TSoftObjectPtr<AWaterBodyExclusionVolume> SoftThis(this);
129 Объявляет — FOnWaterBodyChangedParams WaterBodyChangedParams(Params.PropertyChangedEvent);
130 Записывает в WaterBodyChangedParams.bUserTriggered значение Params.bUserTriggered
131 Записывает в WaterBodyChangedParams.bShapeOrPositionChanged значение false
132 Записывает в WaterBodyChangedParams.bWeightmapSettingsChanged значение false
133 Вызывает FWaterBodyManager::ForEachWaterBodyComponent(GetWorld(), [SoftThis, &WaterBodyChangedParams](UWaterBodyComponent* WaterBodyComponent) { if (WaterBodyComponent->ContainsExclusionVolume(SoftThis)) { WaterBodyComponent->OnWaterBodyChanged(WaterBodyChangedParams); } return true; })
```

<a id="sym-354860"></a>

## AWaterBodyExclusionVolume::UpdateAffectedWaterBodyCollisions::__anon4498ef760202

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 134 · function

```
AWaterBodyExclusionVolume::UpdateAffectedWaterBodyCollisions::__anon4498ef760202(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — [SoftThis, &WaterBodyChangedParams]
135 Если (WaterBodyComponent->ContainsExclusionVolume(SoftThis))
137   Вызывает WaterBodyComponent->OnWaterBodyChanged(WaterBodyChangedParams)
139 Возвращает true
```

<a id="sym-354861"></a>

## AWaterBodyExclusionVolume::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 143 · function

```
void AWaterBodyExclusionVolume::PostLoad()
```

AST · строки 143–177

```
145 Вызывает Super::PostLoad()
147 Ветка препроцессора — #if WITH_EDITORONLY_DATA
149   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SupportMultipleWaterBodiesPerExclusionVolume)
151     Если (WaterBodyToIgnore_DEPRECATED != nullptr)
153       Вызывает WaterBodiesToIgnore_DEPRECATED.Add(WaterBodyToIgnore_DEPRECATED)
154       Записывает в WaterBodyToIgnore_DEPRECATED значение nullptr
158   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterExclusionVolumeExcludeAllDefault)
160     Записывает в WaterBodiesToExclude_DEPRECATED значение MoveTemp(WaterBodiesToIgnore_DEPRECATED)
163     Если (!bIgnoreAllOverlappingWaterBodies_DEPRECATED && WaterBodiesToExclude_DEPRECATED.Num() > 0)
165       Записывает в bExcludeAllOverlappingWaterBodies_DEPRECATED значение false
168   Если (GetLinkerCustomVersion(FFortniteValkyrieBranchObjectVersion::GUID) < FFortniteValkyrieBranchObjectVersion::WaterBodyExclusionVolumeMode)
170     Записывает в ExclusionMode значение bExcludeAllOverlappingWaterBodies_DEPRECATED ? EWaterExclusionMode::RemoveWaterBodiesListFromExclusion : EWaterExclusionMode::AddWaterBodiesListToExclusion
171     Перебор — for (AWaterBody* WaterBody : WaterBodiesToExclude_DEPRECATED)
173       Вызывает WaterBodies.Add(WaterBody)
```

<a id="sym-354862"></a>

## AWaterBodyExclusionVolume::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 179 · function

```
void AWaterBodyExclusionVolume::Serialize(FArchive & Ar)
```

AST · строки 179–184

```
181 Вызывает Super::Serialize(Ar)
183 Вызывает Ar.UsingCustomVersion(FFortniteValkyrieBranchObjectVersion::GUID)
```

<a id="sym-354863"></a>

## AWaterBodyExclusionVolume::Destroyed

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 186 · function

```
void AWaterBodyExclusionVolume::Destroyed()
```

AST · строки 186–200

```
188 Вызывает Super::Destroyed()
192 Объявляет — UWorld* World = GetWorld();
193 Перебор — for (UWaterBodyComponent* WaterBodyComponent : TObjectRange<UWaterBodyComponent>())
195   Если (WaterBodyComponent && WaterBodyComponent->GetWorld() == World)
197     Вызывает WaterBodyComponent->RemoveExclusionVolume(this)
```

<a id="sym-354864"></a>

## AWaterBodyExclusionVolume::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 203 · function

```
void AWaterBodyExclusionVolume::PostEditMove(bool bFinished)
```

AST · строки 203–213

```
205 Вызывает Super::PostEditMove(bFinished)
207 Объявляет — FWaterExclusionVolumeChangedParams Params;
208 Записывает в Params.PropertyChangedEvent.ChangeType значение bFinished ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive
209 Записывает в Params.bUserTriggered значение true
210 Вызывает UpdateOverlappingWaterBodies(Params)
212 Вызывает UpdateAffectedWaterBodyCollisions(Params)
```

<a id="sym-354865"></a>

## AWaterBodyExclusionVolume::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 215 · function

```
void AWaterBodyExclusionVolume::PostEditUndo()
```

AST · строки 215–224

```
217 Вызывает Super::PostEditUndo()
219 Объявляет — FWaterExclusionVolumeChangedParams Params;
220 Записывает в Params.bUserTriggered значение true
221 Вызывает UpdateOverlappingWaterBodies(Params)
223 Вызывает UpdateAffectedWaterBodyCollisions(Params)
```

<a id="sym-354866"></a>

## AWaterBodyExclusionVolume::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 226 · function

```
void AWaterBodyExclusionVolume::PostEditImport()
```

AST · строки 226–235

```
228 Вызывает Super::PostEditImport()
230 Объявляет — FWaterExclusionVolumeChangedParams Params;
231 Записывает в Params.bUserTriggered значение true
232 Вызывает UpdateOverlappingWaterBodies(Params)
234 Вызывает UpdateAffectedWaterBodyCollisions(Params)
```

<a id="sym-354867"></a>

## AWaterBodyExclusionVolume::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 237 · function

```
void AWaterBodyExclusionVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 237–246

```
239 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
241 Объявляет — FWaterExclusionVolumeChangedParams Params(PropertyChangedEvent);
242 Записывает в Params.bUserTriggered значение true
243 Вызывает UpdateOverlappingWaterBodies(Params)
245 Вызывает UpdateAffectedWaterBodyCollisions(Params)
```

<a id="sym-354868"></a>

## AWaterBodyExclusionVolume::GetCustomIconName

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyExclusionVolume.cpp, строка 248 · function

```
FName AWaterBodyExclusionVolume::GetCustomIconName() const
```

AST · строки 248–252

```
251 Возвращает NAME_None
```

<a id="sym-354869"></a>

## UWaterBodyHLODBuilder::UWaterBodyHLODBuilder

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyHLODBuilder.cpp, строка 29 · function

```
UWaterBodyHLODBuilder::UWaterBodyHLODBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–32

```
30 Инициализирует — : Super(ObjectInitializer)
31 Пустое тело функции.
```

<a id="sym-354870"></a>

## GetPixelToWorldUnit

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyHLODBuilder.cpp, строка 36 · function

```
double GetPixelToWorldUnit(const double InDistanceZ)
```

AST · строки 36–48

```
39 Объявляет — static const FIntPoint ScreenSize(1920, 1080);
40 Объявляет — static const float HalfFOVRad = FMath::DegreesToRadians(45.0f);
41 Объявляет — static const FMatrix InvProjectionMatrix = FPerspectiveMatrix(HalfFOVRad, ScreenSize.X, ScreenSize.Y, 0.01f).Inverse();
43 Объявляет — const FVector2D ScreenPixel((ScreenSize / 2) + FIntPoint(1, 0));
44 Объявляет — FVector Origin, Direction;
45 Вызывает FSceneView::DeprojectScreenToWorld(ScreenPixel, FIntRect(FIntPoint(0, 0), ScreenSize), InvProjectionMatrix, Origin, Direction)
46 Объявляет — const FVector4d WorldPos = -Direction * InDistanceZ;
47 Возвращает WorldPos.X
```

<a id="sym-354871"></a>

## UWaterBodyHLODBuilder::ComputeHLODHash

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyHLODBuilder.cpp, строка 50 · function

```
bool UWaterBodyHLODBuilder::ComputeHLODHash(FHLODHashBuilder & HashBuilder,const UActorComponent * InSourceComponent) const
```

AST · строки 50–64

```
52 Объявляет — const UWaterBodyComponent* WaterBodyComponent = Cast<UWaterBodyComponent>(InSourceComponent);
53 Если (!WaterBodyComponent)
55   Возвращает false
58 Вызывает HashBuilder.HashField(WaterBodyComponent->GetComponentTransform(), TEXT("Transform"))
59 Вызывает HashBuilder.HashField(WaterBodyComponent->GetHLODMeshDescription(), TEXT("HLODMesh"))
61 Операция — HashBuilder << WaterBodyComponent->GetHLODMaterial()
63 Возвращает true
```

<a id="sym-354872"></a>

## UWaterBodyHLODBuilder::Build

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyHLODBuilder.cpp, строка 66 · function

```
TArray<UActorComponent * > UWaterBodyHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 66–132

```
68 Объявляет — TArray<UWaterBodyComponent*> SourceWaterBodyComponents = FilterComponents<UWaterBodyComponent>(InSourceComponents);
70 Объявляет — TArray<UActorComponent*> HLODComponents;
71 Объявляет — TArray<UStaticMesh*> StaticMeshes;
74 Объявляет — const double MaxDisplacement = GetPixelToWorldUnit(InHLODBuildContext.MinVisibleDistance);
75 Объявляет — const double MaxDisplacementSqr = FMath::Square(MaxDisplacement);
77 Перебор — for (UWaterBodyComponent* WaterBodyComponent : SourceWaterBodyComponents)
79   Объявляет — FName StaticMeshName = MakeUniqueObjectName(nullptr, UStaticMesh::StaticClass(), TEXT("WaterBodyHLODMesh"));
80   Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(InHLODBuildContext.AssetsOuter, StaticMeshName);
81   Вызывает StaticMesh->SetFlags(InHLODBuildContext.AssetsObjectFlags)
85   Объявляет — FMeshDescription HLODMesh = WaterBodyComponent->GetHLODMeshDescription();
90   Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
91   Объявляет — FMeshDescriptionToDynamicMesh MeshDescriptionToDynamicMesh;
92   Записывает в MeshDescriptionToDynamicMesh.bDisableAttributes значение true
93   Вызывает MeshDescriptionToDynamicMesh.Convert(&HLODMesh, DynamicMesh, false)
96   Объявляет — UE::Geometry::FQEMSimplification Simplifier(&DynamicMesh);
97   Записывает в Simplifier.bPreserveBoundaryShape значение false
98   Вызывает Simplifier.SimplifyToMaxError(MaxDisplacementSqr)
101   Объявляет — FMeshDescription SimplifiedWaterMesh = HLODMesh;
102   Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription;
103   Вызывает DynamicMeshToMeshDescription.Convert(&DynamicMesh, SimplifiedWaterMesh)
105   Записывает в HLODMesh значение SimplifiedWaterMesh
108   Вызывает StaticMesh->AddSourceModel()
109   Вызывает StaticMesh->CreateMeshDescription(0, HLODMesh)
110   Вызывает StaticMesh->CommitMeshDescription(0)
111   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
116   Объявляет — UMaterialInterface* HLODMaterial = WaterBodyComponent->GetHLODMaterial();
117   Вызывает StaticMesh->AddMaterial(HLODMaterial)
120   Вызывает StaticMeshes.Add(StaticMesh)
122   Объявляет — FName ComponentName = MakeUniqueObjectName(nullptr, UStaticMeshComponent::StaticClass(), TEXT("WaterHLODMeshComponent"));
123   Объявляет — UStaticMeshComponent* StaticMeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), ComponentName);
124   Вызывает StaticMeshComponent->SetRelativeTransform(WaterBodyComponent->GetComponentTransform())
125   Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
126   Вызывает HLODComponents.Add(StaticMeshComponent)
129 Вызывает UStaticMesh::BatchBuild(StaticMeshes)
131 Возвращает HLODComponents
```

<a id="sym-354873"></a>

## FWaterBodyHeightmapSettings::FWaterBodyHeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyHeightmapSettings.cpp, строка 7 · function

```
FWaterBodyHeightmapSettings::FWaterBodyHeightmapSettings()
```

AST · строки 7–10

```
8 Инициализирует — : BlendMode(EWaterBrushBlendType::AlphaBlend)
9 Пустое тело функции.
```

<a id="sym-354874"></a>

## OnCVarWaterInfoSceneProxiesValueChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 14 · function

```
void OnCVarWaterInfoSceneProxiesValueChanged(IConsoleVariable *)
```

AST · строки 14–20

```
16 Перебор — for (UWaterBodyInfoMeshComponent* WaterBodyInfoMeshComponent : TObjectRange<UWaterBodyInfoMeshComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
18   Вызывает WaterBodyInfoMeshComponent->MarkRenderStateDirty()
```

<a id="sym-354875"></a>

## GetWaterInfoRenderingMethod

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 36 · function

```
int32 GetWaterInfoRenderingMethod()
```

AST · строки 36–40

```
38 Объявляет — static IConsoleVariable* CVarWaterInfoRenderMethod = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.WaterInfo.RenderMethod"));
39 Возвращает CVarWaterInfoRenderMethod ? CVarWaterInfoRenderMethod->GetInt() : 0
```

<a id="sym-354876"></a>

## UWaterBodyInfoMeshComponent::UWaterBodyInfoMeshComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 42 · function

```
UWaterBodyInfoMeshComponent::UWaterBodyInfoMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–50

```
43 Инициализирует — : Super(ObjectInitializer)
45 Записывает в bAffectDistanceFieldLighting значение false
46 Записывает в bSelectable значение false
49 Записывает в bUseAttachParentBound значение true
```

<a id="sym-354877"></a>

## UWaterBodyInfoMeshComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 52 · function

```
FPrimitiveSceneProxy * UWaterBodyInfoMeshComponent::CreateSceneProxy()
```

AST · строки 52–59

```
54 Если (!CanCreateSceneProxy())
56   Возвращает nullptr
58 Возвращает new FWaterBodyInfoMeshSceneProxy(this, bIsDilatedMesh)
```

<a id="sym-354878"></a>

## FWaterBodyInfoMeshSceneProxy::FWaterBodyInfoMeshSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 61 · function

```
FWaterBodyInfoMeshSceneProxy::FWaterBodyInfoMeshSceneProxy(UWaterBodyInfoMeshComponent * Component,bool InbIsDilatedMesh)
```

AST · строки 61–91

```
62 Инициализирует — : FStaticMeshSceneProxy(Component, true), bIsDilatedMesh(InbIsDilatedMesh)
67 Записывает в bShouldNotifyOnWorldAddRemove значение false
70 Если (GetWaterInfoRenderingMethod() != 2)
72   Вызывает SetEnabled(false)
75 Вызывает check(Component != nullptr)
77 Если (AWaterBody* WaterBodyActor = Component->GetOwner<AWaterBody>())
79   Если (UWaterBodyComponent* WaterBodyComponent = WaterBodyActor->GetWaterBodyComponent())
81     Объявляет — EWaterZoneRebuildFlags Flags = EWaterZoneRebuildFlags::UpdateWaterInfoTexture;
84     Если (CVarWaterMeshGPUQuadTree.GetValueOnGameThread() == 1)
86       Обновляет Flags операцией |= с EWaterZoneRebuildFlags::UpdateWaterMesh
88     Вызывает WaterBodyComponent->MarkOwningWaterZoneForRebuild(Flags)
```

<a id="sym-354879"></a>

## FWaterBodyInfoMeshSceneProxy::GetMeshElement

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 93 · function

```
bool FWaterBodyInfoMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 93–101

```
95 Объявляет — bool bResult = FStaticMeshSceneProxy::GetMeshElement(LODIndex, BatchIndex, ElementIndex, InDepthPriorityGroup, bUseSelectionOutline, bAllowPreCulledIndices, OutMeshBatch);
96 Если (bResult)
98   Записывает в OutMeshBatch.bUseForWaterInfoTextureDepth значение bIsDilatedMesh
100 Возвращает bResult
```

<a id="sym-354880"></a>

## ShouldShowOutsideWaterInfoPass

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 103 · function

```
bool ShouldShowOutsideWaterInfoPass(bool bIsDilatedMesh)
```

AST · строки 103–111

```
105 Ветка препроцессора — #if UE_BUILD_SHIPPING
106   Возвращает false
107   Ветка препроцессора — #else
108     Объявляет — const int32 ShowWaterInfoSceneProxiesValue = CVarShowWaterInfoSceneProxies.GetValueOnAnyThread();
109     Возвращает (ShowWaterInfoSceneProxiesValue == 1 && !bIsDilatedMesh) || (ShowWaterInfoSceneProxiesValue == 2 && bIsDilatedMesh) || (ShowWaterInfoSceneProxiesValue > 2)
```

<a id="sym-354881"></a>

## FWaterBodyInfoMeshSceneProxy::SetEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 113 · function

```
void FWaterBodyInfoMeshSceneProxy::SetEnabled(bool bInEnabled)
```

AST · строки 113–116

```
115 Вызывает SetForceHidden(!(bInEnabled || ShouldShowOutsideWaterInfoPass(bIsDilatedMesh)))
```

<a id="sym-354882"></a>

## FWaterBodyInfoMeshSceneProxy::GetViewRelevance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.cpp, строка 118 · function

```
FPrimitiveViewRelevance FWaterBodyInfoMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 118–142

```
120 Объявляет — using namespace UE::WaterInfo;
122 Объявляет — FPrimitiveViewRelevance Result = FStaticMeshSceneProxy::GetViewRelevance(View);
125 Если (GetWaterInfoRenderingMethod() == 2)
127   Записывает в Result.bDrawRelevance значение false
128   Если (View->CustomRenderPass != nullptr)
130     Объявляет — const FName& PassName = const_cast<FSceneView*>(View)->CustomRenderPass->GetTypeName();
131     Записывает в Result.bDrawRelevance значение (PassName == GetWaterInfoDepthPassName()) || (PassName == GetWaterInfoColorPassName()) || (PassName == GetWaterInfoDilationPassName())
136   Записывает в Result.bShadowRelevance значение false
139 Обновляет Result.bDrawRelevance операцией |= с ShouldShowOutsideWaterInfoPass(bIsDilatedMesh)
141 Возвращает Result
```

<a id="sym-354883"></a>

## UWaterBodyInfoMeshComponent::UWaterBodyInfoMeshComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 21 · prototype

```
UWaterBodyInfoMeshComponent::UWaterBodyInfoMeshComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0355.md#sym-354876)

<a id="sym-354884"></a>

## UWaterBodyInfoMeshComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 23 · prototype

```
FPrimitiveSceneProxy * UWaterBodyInfoMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0355.md#sym-354877)

<a id="sym-354885"></a>

## UWaterBodyInfoMeshComponent::IsHLODRelevant

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 25 · function

```
bool UWaterBodyInfoMeshComponent::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-354886"></a>

## UWaterBodyInfoMeshComponent::UsePSOPrecacheRenderProxyDelay

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 41 · function

```
bool UWaterBodyInfoMeshComponent::UsePSOPrecacheRenderProxyDelay() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-354887"></a>

## FWaterBodyInfoMeshSceneProxy::FWaterBodyInfoMeshSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 47 · prototype

```
FWaterBodyInfoMeshSceneProxy::FWaterBodyInfoMeshSceneProxy(UWaterBodyInfoMeshComponent * Component,bool InbIsDilatedMesh)
```

[Разбор связанной реализации](symbols-0355.md#sym-354878)

<a id="sym-354888"></a>

## FWaterBodyInfoMeshSceneProxy::GetMeshElement

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 49 · prototype

```
bool FWaterBodyInfoMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354879)

<a id="sym-354889"></a>

## FWaterBodyInfoMeshSceneProxy::GetViewRelevance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 58 · prototype

```
FPrimitiveViewRelevance FWaterBodyInfoMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354882)

<a id="sym-354890"></a>

## FWaterBodyInfoMeshSceneProxy::GetTypeHash

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 60 · function

```
SIZE_T FWaterBodyInfoMeshSceneProxy::GetTypeHash() const
```

AST · строки 60–64

```
62 Объявляет — static size_t UniquePointer;
63 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-354891"></a>

## FWaterBodyInfoMeshSceneProxy::SetEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyInfoMeshComponent.h, строка 66 · prototype

```
void FWaterBodyInfoMeshSceneProxy::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0355.md#sym-354881)

<a id="sym-354892"></a>

## AWaterBodyIsland::AWaterBodyIsland

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 32 · function

```
AWaterBodyIsland::AWaterBodyIsland(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–49

```
33 Инициализирует — : Super(ObjectInitializer)
35 Записывает в SplineComp значение CreateDefaultSubobject<UWaterSplineComponent>(TEXT("WaterSpline"))
36 Вызывает SplineComp->SetMobility(EComponentMobility::Static)
37 Вызывает SplineComp->SetClosedLoop(true)
39 Ветка препроцессора — #if WITH_EDITOR
40   Если (!HasAnyFlags(RF_ClassDefaultObject))
42     Вызывает SplineComp->OnWaterSplineDataChanged().AddUObject(this, &AWaterBodyIsland::OnWaterSplineDataChanged)
45   Записывает в ActorIcon значение FWaterIconHelper::EnsureSpriteComponentCreated(this, TEXT("/Water/Icons/WaterBodyIslandSprite"))
48 Записывает в RootComponent значение SplineComp
```

<a id="sym-354893"></a>

## AWaterBodyIsland::GetBrushRenderTargetFormat

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 52 · function

```
ETextureRenderTargetFormat AWaterBodyIsland::GetBrushRenderTargetFormat() const
```

AST · строки 52–55

```
54 Возвращает ETextureRenderTargetFormat::RTF_RG16f
```

<a id="sym-354894"></a>

## AWaterBodyIsland::GetBrushRenderDependencies

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 57 · function

```
void AWaterBodyIsland::GetBrushRenderDependencies(TSet<UObject * > & OutDependencies) const
```

AST · строки 57–72

```
60 Перебор — for (const TPair<FName, FWaterBodyWeightmapSettings>& Pair : WaterWeightmapSettings)
62   Если (UTexture2D* Texture = Pair.Value.ModulationTexture.LoadSynchronous())
64     Вызывает OutDependencies.Add(Texture)
68 Если (UTexture2D* Texture = WaterHeightmapSettings.Effects.Displacement.Texture.LoadSynchronous())
70   Вызывает OutDependencies.Add(Texture)
```

<a id="sym-354895"></a>

## AWaterBodyIsland::UpdateHeight

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 75 · function

```
void AWaterBodyIsland::UpdateHeight()
```

AST · строки 75–91

```
77 Если (SplineComp)
79   Объявляет — const int32 NumSplinePoints = SplineComp->GetNumberOfSplinePoints();
81   Объявляет — const float ActorZ = GetActorLocation().Z;
83   Цикл — for (int32 PointIndex = 0; PointIndex < NumSplinePoints; ++PointIndex)
85     Объявляет — FVector WorldLoc = SplineComp->GetLocationAtSplinePoint(PointIndex, ESplineCoordinateSpace::World);
87     Записывает в WorldLoc.Z значение ActorZ
88     Вызывает SplineComp->SetLocationAtSplinePoint(PointIndex, WorldLoc, ESplineCoordinateSpace::World)
```

<a id="sym-354896"></a>

## AWaterBodyIsland::Destroyed

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 93 · function

```
void AWaterBodyIsland::Destroyed()
```

AST · строки 93–107

```
95 Вызывает Super::Destroyed()
99 Объявляет — UWorld* World = GetWorld();
100 Перебор — for (UWaterBodyComponent* WaterBodyComponent : TObjectRange<UWaterBodyComponent>())
102   Если (WaterBodyComponent && WaterBodyComponent->GetWorld() == World)
104     Вызывает WaterBodyComponent->RemoveIsland(this)
```

<a id="sym-354897"></a>

## AWaterBodyIsland::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 109 · function

```
void AWaterBodyIsland::Serialize(FArchive & Ar)
```

AST · строки 109–114

```
111 Вызывает Super::Serialize(Ar)
113 Вызывает Ar.UsingCustomVersion(FWaterCustomVersion::GUID)
```

<a id="sym-354898"></a>

## AWaterBodyIsland::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 116 · function

```
void AWaterBodyIsland::PostLoad()
```

AST · строки 116–171

```
118 Вызывает Super::PostLoad()
120 Ветка препроцессора — #if WITH_EDITORONLY_DATA
121   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::MoveTerrainCarvingSettingsToWater)
124     Если (UClass* WaterBodyClass = GetClass())
126       Если (WaterBodyClass->ClassGeneratedBy != nullptr)
128         Цикл — for (FProperty* BPProperty = WaterBodyClass->PropertyLink; BPProperty != nullptr; BPProperty = BPProperty->PropertyLinkNext)
130           Объявляет — const FString CurveSettingsName(TEXT("Curve Settings"));
131           Если (BPProperty->GetName() == CurveSettingsName)
133             Если (FStructProperty* OldCurveSettingsStructProperty = CastField<FStructProperty>(BPProperty))
135               Объявляет — FWaterCurveSettings* OldCurveSettings = static_cast<FWaterCurveSettings*>(OldCurveSettingsStructProperty->ContainerPtrToValuePtr<void>(this));
136               Записывает в WaterCurveSettings значение *OldCurveSettings
140           Объявляет — const FString LayerWeightmapSettingsName(TEXT("Layer Weightmap Settings"));
141           Если (BPProperty->GetName() == LayerWeightmapSettingsName)
143             Если (FMapProperty* OldLayerWeightmapSettingsMapProperty = CastField<FMapProperty>(BPProperty))
145               Объявляет — FScriptMapHelper MapHelper(OldLayerWeightmapSettingsMapProperty, OldLayerWeightmapSettingsMapProperty->ContainerPtrToValuePtr<void>(this));
146               Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
148                 Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(It);
149                 Объявляет — const FName* Key = MapHelper.GetKeyProperty()->ContainerPtrToValuePtr<FName>(PairPtr);
150                 Объявляет — const FWaterBodyWeightmapSettings* Value = MapHelper.GetValueProperty()->ContainerPtrToValuePtr<FWaterBodyWeightmapSettings>(PairPtr);
151                 Записывает в WaterWeightmapSettings.FindOrAdd(*Key) значение *Value
156           Объявляет — const FString TerrainEffectsName(TEXT("Terrain Effects"));
157           Если (BPProperty->GetName() == TerrainEffectsName)
159             Если (FStructProperty* OldTerrainEffectsStructProperty = CastField<FStructProperty>(BPProperty))
161               Объявляет — FLandmassBrushEffectsList* OldTerrainEffectsSettings = static_cast<FLandmassBrushEffectsList*>(OldTerrainEffectsStructProperty->ContainerPtrToValuePtr<void>(this));
162               Вызывает check(sizeof(*OldTerrainEffectsSettings) == sizeof(FWaterBrushEffects))
163               Записывает в WaterHeightmapSettings.Effects значение *reinterpret_cast<FWaterBrushEffects*>(OldTerrainEffectsSettings)
```

<a id="sym-354899"></a>

## AWaterBodyIsland::GetActorDescProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 174 · function

```
void AWaterBodyIsland::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 174–181

```
176 Вызывает Super::GetActorDescProperties(PropertyPairsMap)
177 Если (AffectsLandscape())
179   Вызывает PropertyPairsMap.AddProperty(ALandscape::AffectsLandscapeActorDescProperty)
```

<a id="sym-354900"></a>

## AWaterBodyIsland::UpdateOverlappingWaterBodyComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 183 · function

```
void AWaterBodyIsland::UpdateOverlappingWaterBodyComponents()
```

AST · строки 183–239

```
185 Объявляет — TArray<FOverlapResult> Overlaps;
187 Объявляет — UWorld* World = GetWorld();
188 Если (World == nullptr)
190   Завершает вызов без значения
193 Если (SplineComp)
195   Объявляет — FCollisionShape OverlapShape;
197   Вызывает OverlapShape.SetBox((FVector3f)SplineComp->Bounds.BoxExtent+FVector3f(0,0,10000))
198   Вызывает World->OverlapMultiByObjectType(Overlaps, SplineComp->Bounds.Origin, FQuat::Identity, FCollisionObjectQueryParams::AllObjects, OverlapShape)
202 Объявляет — TSet<UWaterBodyComponent*> ExistingOverlappingBodies;
203 Объявляет — TSet<TWeakObjectPtr<UWaterBodyComponent>> NewOverlappingBodies;
205 Объявляет — TSoftObjectPtr<AWaterBodyIsland> SoftThis(this);
208 Вызывает FWaterBodyManager::ForEachWaterBodyComponent(World, [SoftThis, &ExistingOverlappingBodies](UWaterBodyComponent* WaterBodyComponent) { if (WaterBodyComponent->ContainsIsland(SoftThis)) { ExistingOverlappingBodies.Add(WaterBodyComponent); } return true; })
217 Перебор — for (const FOverlapResult& Result : Overlaps)
219   Если (AWaterBody* WaterBody = Result.OverlapObjectHandle.FetchActor<AWaterBody>())
221     Объявляет — UWaterBodyComponent* WaterBodyComponent = WaterBody->GetWaterBodyComponent();
222     Вызывает NewOverlappingBodies.Add(WaterBodyComponent)
224     Если (!ExistingOverlappingBodies.Contains(WaterBodyComponent))
226       Вызывает WaterBodyComponent->AddIsland(this)
232 Перебор — for (UWaterBodyComponent* ExistingBodyComponent : ExistingOverlappingBodies)
234   Если (ExistingBodyComponent && !NewOverlappingBodies.Contains(ExistingBodyComponent))
236     Вызывает ExistingBodyComponent->RemoveIsland(this)
```

<a id="sym-354901"></a>

## AWaterBodyIsland::UpdateOverlappingWaterBodyComponents::__anond0ddfa780102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 209 · function

```
AWaterBodyIsland::UpdateOverlappingWaterBodyComponents::__anond0ddfa780102(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 209–215

```
208 Захват лямбды — [SoftThis, &ExistingOverlappingBodies]
210 Если (WaterBodyComponent->ContainsIsland(SoftThis))
212   Вызывает ExistingOverlappingBodies.Add(WaterBodyComponent)
214 Возвращает true
```

<a id="sym-354902"></a>

## AWaterBodyIsland::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 241 · function

```
void AWaterBodyIsland::PostEditMove(bool bFinished)
```

AST · строки 241–250

```
243 Вызывает Super::PostEditMove(bFinished)
245 Объявляет — FOnWaterBodyIslandChangedParams Params;
246 Записывает в Params.PropertyChangedEvent.ChangeType значение bFinished ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive
247 Записывает в Params.bShapeOrPositionChanged значение true
248 Записывает в Params.bUserTriggered значение true
249 Вызывает UpdateAll(Params)
```

<a id="sym-354903"></a>

## AWaterBodyIsland::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 252 · function

```
void AWaterBodyIsland::PostEditUndo()
```

AST · строки 252–260

```
254 Вызывает Super::PostEditUndo()
256 Объявляет — FOnWaterBodyIslandChangedParams Params;
257 Записывает в Params.bShapeOrPositionChanged значение true
258 Записывает в Params.bWeightmapSettingsChanged значение true
259 Вызывает UpdateAll(Params)
```

<a id="sym-354904"></a>

## AWaterBodyIsland::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 262 · function

```
void AWaterBodyIsland::PostEditImport()
```

AST · строки 262–271

```
264 Вызывает Super::PostEditImport()
266 Объявляет — FOnWaterBodyIslandChangedParams Params;
267 Записывает в Params.bShapeOrPositionChanged значение true
268 Записывает в Params.bWeightmapSettingsChanged значение true
269 Записывает в Params.bUserTriggered значение true
270 Вызывает UpdateAll(Params)
```

<a id="sym-354905"></a>

## AWaterBodyIsland::UpdateAll

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 273 · function

```
void AWaterBodyIsland::UpdateAll(const FOnWaterBodyIslandChangedParams & InParams)
```

AST · строки 273–285

```
275 Вызывает UpdateHeight()
277 Если (InParams.bShapeOrPositionChanged)
279   Вызывает UpdateOverlappingWaterBodyComponents()
282 Вызывает OnWaterBodyIslandChanged(InParams)
284 Вызывает UpdateActorIcon()
```

<a id="sym-354906"></a>

## AWaterBodyIsland::UpdateActorIcon

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 287 · function

```
void AWaterBodyIsland::UpdateActorIcon()
```

AST · строки 287–303

```
289 Если (ActorIcon && SplineComp && !bIsEditorPreviewActor)
291   Объявляет — UTexture2D* IconTexture = ActorIcon->Sprite;
292   Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>("Water");
293   Если (const IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
295     Записывает в IconTexture значение WaterEditorServices->GetWaterActorSprite(GetClass())
297   Вызывает FWaterIconHelper::UpdateSpriteComponent(this, IconTexture)
300   Объявляет — FVector ZOffset(0.0f, 0.0f, GetDefault<UWaterRuntimeSettings>()->WaterBodyIconWorldZOffset);
301   Вызывает ActorIcon->SetWorldLocation(SplineComp->Bounds.Origin + ZOffset)
```

<a id="sym-354907"></a>

## AWaterBodyIsland::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 305 · function

```
void AWaterBodyIsland::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 305–319

```
307 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
309 Объявляет — FOnWaterBodyIslandChangedParams Params(PropertyChangedEvent);
310 Записывает в Params.bUserTriggered значение true
311 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyComponent, LayerWeightmapSettings))
313   Записывает в Params.bWeightmapSettingsChanged значение true
316 Вызывает OnWaterBodyIslandChanged(Params)
318 Вызывает UpdateActorIcon()
```

<a id="sym-354908"></a>

## AWaterBodyIsland::OnWaterSplineDataChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 321 · function

```
void AWaterBodyIsland::OnWaterSplineDataChanged(const FOnWaterSplineDataChangedParams & InParams)
```

AST · строки 321–330

```
323 Вызывает UpdateOverlappingWaterBodyComponents()
326 Объявляет — FOnWaterBodyIslandChangedParams Params(InParams.PropertyChangedEvent);
327 Записывает в Params.bShapeOrPositionChanged значение true
328 Записывает в Params.bUserTriggered значение true
329 Вызывает OnWaterBodyIslandChanged(Params)
```

<a id="sym-354909"></a>

## AWaterBodyIsland::OnWaterBodyIslandChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyIslandActor.cpp, строка 332 · function

```
void AWaterBodyIsland::OnWaterBodyIslandChanged(const FOnWaterBodyIslandChangedParams & InParams)
```

AST · строки 332–342

```
334 Ветка препроцессора — #if WITH_EDITOR
336   Объявляет — FWaterBrushActorChangedEventParams Params(this, InParams.PropertyChangedEvent);
337   Записывает в Params.bShapeOrPositionChanged значение InParams.bShapeOrPositionChanged
338   Записывает в Params.bWeightmapSettingsChanged значение InParams.bWeightmapSettingsChanged
339   Записывает в Params.bUserTriggered значение InParams.bUserTriggered
340   Вызывает BroadcastWaterBrushActorChangedEvent(Params)
```

<a id="sym-354910"></a>

## AWaterBodyLake::AWaterBodyLake

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeActor.cpp, строка 16 · function

```
AWaterBodyLake::AWaterBodyLake(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в WaterBodyType значение EWaterBodyType::Lake
```

<a id="sym-354911"></a>

## AWaterBodyLake::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeActor.cpp, строка 22 · function

```
void AWaterBodyLake::PostLoad()
```

AST · строки 22–45

```
24 Вызывает Super::PostLoad()
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentRefactor)
29     Объявляет — UWaterBodyLakeComponent* LakeComponent = CastChecked<UWaterBodyLakeComponent>(WaterBodyComponent);
30     Если (LakeGenerator_DEPRECATED)
32       Записывает в LakeComponent->LakeMeshComp значение LakeGenerator_DEPRECATED->LakeMeshComp
33       Если (LakeComponent->LakeMeshComp)
35         Вызывает LakeComponent->LakeMeshComp->SetupAttachment(LakeComponent)
37       Записывает в LakeComponent->LakeCollision значение LakeGenerator_DEPRECATED->LakeCollision
38       Если (LakeComponent->LakeCollision)
40         Вызывает LakeComponent->LakeCollision->SetupAttachment(LakeComponent)
```

<a id="sym-354912"></a>

## UDEPRECATED_LakeGenerator::UDEPRECATED_LakeGenerator

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeActor.cpp, строка 49 · function

```
UDEPRECATED_LakeGenerator::UDEPRECATED_LakeGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–52

```
50 Инициализирует — : Super(ObjectInitializer)
51 Пустое тело функции.
```

<a id="sym-354913"></a>

## UWaterBodyLakeComponent::UWaterBodyLakeComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 21 · function

```
UWaterBodyLakeComponent::UWaterBodyLakeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–28

```
22 Инициализирует — : Super(ObjectInitializer)
25 Вызывает check(IsFlatSurface())
26 Вызывает check(IsWaterSplineClosedLoop())
27 Вызывает check(!IsHeightOffsetSupported())
```

<a id="sym-354914"></a>

## UWaterBodyLakeComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 30 · function

```
TArray<UPrimitiveComponent * > UWaterBodyLakeComponent::GetCollisionComponents(bool bInOnlyEnabledComponents) const
```

AST · строки 30–38

```
32 Объявляет — TArray<UPrimitiveComponent*> Result;
33 Если ((LakeCollision != nullptr) && (!bInOnlyEnabledComponents || (LakeCollision->GetCollisionEnabled() != ECollisionEnabled::NoCollision)))
35   Вызывает Result.Add(LakeCollision)
37 Возвращает Result
```

<a id="sym-354915"></a>

## UWaterBodyLakeComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 40 · function

```
TArray<UPrimitiveComponent * > UWaterBodyLakeComponent::GetStandardRenderableComponents() const
```

AST · строки 40–48

```
42 Объявляет — TArray<UPrimitiveComponent*> Result = Super::GetStandardRenderableComponents();
43 Если (LakeMeshComp != nullptr)
45   Вызывает Result.Add(LakeMeshComp)
47 Возвращает Result
```

<a id="sym-354916"></a>

## UWaterBodyLakeComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 50 · function

```
bool UWaterBodyLakeComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh) const
```

AST · строки 50–163

```
52 Объявляет — using namespace UE::Geometry;
54 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateLakeMesh)
56 Объявляет — const UWaterSplineComponent* SplineComp = GetWaterSpline();
57 Если (SplineComp == nullptr || SplineComp->GetNumberOfSplineSegments() < 3)
59   Возвращает false
62 Объявляет — FPolygon2d LakePoly;
64 Объявляет — TArray<FVector> PolyLineVertices;
65 Вызывает SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::Local, FMath::Square(10.f), PolyLineVertices)
67 Цикл — for (int32 i = 0; i < PolyLineVertices.Num() - 1; ++i) // skip the last vertex since it's the same as the first vertex
69   Вызывает LakePoly.AppendVertex(FVector2D(PolyLineVertices[i]))
73 Объявляет — FConstrainedDelaunay2d Triangulation;
74 Записывает в Triangulation.FillRule значение FConstrainedDelaunay2d::EFillRule::Positive
75 Вызывает Triangulation.Add(LakePoly)
76 Если (!Triangulation.Triangulate())
78   Вызывает UE_LOGF(LogWater, Warning, "Failed to triangulate Lake mesh for %ls.  Ensure that the Lake's spline does not form any loops (%ls)", *GetOwner()->GetActorNameOrLabel(), *GetFullNameSafe(GetOwner()))
81 Если (Triangulation.Triangles.Num() == 0)
83   Возвращает false
87 Вызывает check(OutMesh.Attributes())
88 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = OutMesh.Attributes()->PrimaryColors();
89 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = OutMesh.Attributes()->PrimaryNormals();
91 Перебор — for (const FVector2d& Vertex : Triangulation.Vertices)
93   Объявляет — FVertexInfo MeshVertex(FVector3d(Vertex.X, Vertex.Y, 0.f));
95   Вызывает OutMesh.AppendVertex(MeshVertex)
96   Вызывает ColorOverlay->AppendElement(FVector4f(0.f))
97   Вызывает NormalOverlay->AppendElement(FVector3f(0., 0., 1.))
100 Перебор — for (const FIndex3i& Triangle : Triangulation.Triangles)
102   Объявляет — const int TriangleID = OutMesh.AppendTriangle(Triangle);
103   Вызывает ColorOverlay->SetTriangle(TriangleID, Triangle)
104   Вызывает NormalOverlay->SetTriangle(TriangleID, Triangle)
107 Если (ShapeDilation > 0.f && OutDilatedMesh)
109   Объявляет — TArray<FGeneralPolygon2d> OffsetPolys;
110   Вызывает UE::Geometry::PolygonsOffset( ShapeDilation / 2.f, { LakePoly }, OffsetPolys, false, 2.0)
118   Объявляет — FConstrainedDelaunay2d DilationTriangulation;
119   Записывает в DilationTriangulation.FillRule значение FConstrainedDelaunay2d::EFillRule::Positive
121   Перебор — for (const FGeneralPolygon2d& Poly : OffsetPolys)
123     Если (Poly.SignedArea() <= 0.)
125       Вызывает UE_LOGF(LogWater, Warning, "Failed to apply offset for shape dilation (%ls", *GetOwner()->GetActorNameOrLabel())
126       Переходит к следующей итерации — continue;
129     Вызывает DilationTriangulation.Add(Poly)
132   Если (!DilationTriangulation.Triangulate())
134     Вызывает UE_LOGF(LogWater, Warning, "Failed to triangulate dilated lake mesh (%ls", *GetOwner()->GetActorNameOrLabel())
135     Возвращает false
138   Если (DilationTriangulation.Triangles.Num() == 0)
140     Возвращает false
143   Объявляет — FDynamicMeshColorOverlay* DilatedColorOverlay = OutDilatedMesh->Attributes()->PrimaryColors();
144   Объявляет — FDynamicMeshNormalOverlay* DilatedNormalOverlay = OutDilatedMesh->Attributes()->PrimaryNormals();
145   Перебор — for (const FVector2d& Vertex : DilationTriangulation.Vertices)
147     Объявляет — FVertexInfo MeshVertex(FVector3d(Vertex.X, Vertex.Y, 0.));
149     Вызывает OutDilatedMesh->AppendVertex(MeshVertex)
150     Вызывает DilatedColorOverlay->AppendElement(FVector4f(0.f))
151     Вызывает DilatedNormalOverlay->AppendElement(FVector3f(0., 0., 1.))
154   Перебор — for (const FIndex3i& Triangle : DilationTriangulation.Triangles)
156     Объявляет — const int TriangleID = OutDilatedMesh->AppendTriangle(Triangle);
157     Вызывает DilatedColorOverlay->SetTriangle(TriangleID, Triangle)
158     Вызывает DilatedNormalOverlay->SetTriangle(TriangleID, Triangle)
162 Возвращает true
```

<a id="sym-354917"></a>

## UWaterBodyLakeComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 165 · function

```
FBoxSphereBounds UWaterBodyLakeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 165–176

```
167 Если (UWaterSplineComponent* WaterSpline = GetWaterSpline())
169   Объявляет — FBox BoxExtent = WaterSpline->GetLocalBounds().GetBox();
170   Обновляет BoxExtent.Max.Z операцией += с MaxWaveHeightOffset
171   Обновляет BoxExtent.Min.Z операцией -= с GetChannelDepth()
172   Возвращает FBoxSphereBounds(BoxExtent).TransformBy(LocalToWorld)
175 Возвращает FBoxSphereBounds(ForceInit)
```

<a id="sym-354918"></a>

## UWaterBodyLakeComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 178 · function

```
void UWaterBodyLakeComponent::Reset()
```

AST · строки 178–198

```
180 Объявляет — AActor* Owner = GetOwner();
181 Вызывает check(Owner)
183 Объявляет — TArray<UStaticMeshComponent*> MeshComponents;
184 Вызывает Owner->GetComponents(MeshComponents)
186 Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
188   Вызывает MeshComponent->DestroyComponent()
191 Если (LakeCollision)
193   Вызывает LakeCollision->DestroyComponent()
196 Записывает в LakeCollision значение nullptr
197 Записывает в LakeMeshComp значение nullptr
```

<a id="sym-354919"></a>

## UWaterBodyLakeComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 200 · function

```
void UWaterBodyLakeComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

AST · строки 200–276

```
202 Объявляет — AActor* OwnerActor = GetOwner();
203 Вызывает check(OwnerActor)
205 Если (!LakeMeshComp)
207   Записывает в LakeMeshComp значение NewObject<UStaticMeshComponent>(OwnerActor, TEXT("LakeMeshComponent"), RF_Transactional)
208   Вызывает LakeMeshComp->SetupAttachment(this)
209   Вызывает LakeMeshComp->RegisterComponent()
212 Если (GetCollisionEnabled() != ECollisionEnabled::NoCollision)
214   Если (!LakeCollision)
216     Записывает в LakeCollision значение NewObject<ULakeCollisionComponent>(OwnerActor, TEXT("LakeCollisionComponent"), RF_Transactional)
217     Вызывает LakeCollision->SetNetAddressable()
218     Вызывает LakeCollision->SetupAttachment(this)
219     Вызывает LakeCollision->RegisterComponent()
222 Иначе
224   Если (LakeCollision)
226     Вызывает LakeCollision->DestroyComponent()
228   Записывает в LakeCollision значение nullptr
231 Если (UWaterSplineComponent* WaterSpline = GetWaterSpline())
233   Объявляет — UStaticMesh* WaterMesh = GetWaterMeshOverride() ? GetWaterMeshOverride() : ToRawPtr(UWaterSubsystem::StaticClass()->GetDefaultObject<UWaterSubsystem>()->DefaultLakeMesh);
235   Объявляет — const FVector SplineExtent = WaterSpline->Bounds.BoxExtent;
237   Объявляет — FVector WorldLoc(WaterSpline->Bounds.Origin);
238   Записывает в WorldLoc.Z значение GetComponentLocation().Z
240   Если (WaterMesh)
242     Объявляет — FTransform MeshCompToWorld = WaterSpline->GetComponentToWorld();
244     Объявляет — FVector MeshExtent = WaterMesh->GetBounds().BoxExtent;
245     Записывает в MeshExtent.Z значение 1.0f
247     Объявляет — const FVector LocalSplineExtent = WaterSpline->Bounds.TransformBy(MeshCompToWorld.Inverse()).BoxExtent;
249     Объявляет — const FVector ScaleRatio = SplineExtent / MeshExtent;
250     Вызывает LakeMeshComp->SetWorldScale3D(FVector(ScaleRatio.X, ScaleRatio.Y, 1))
251     Вызывает LakeMeshComp->SetWorldLocation(WorldLoc)
252     Вызывает LakeMeshComp->SetWorldRotation(FQuat::Identity)
253     Вызывает LakeMeshComp->SetAbsolute(false, false, true)
254     Вызывает LakeMeshComp->SetStaticMesh(WaterMesh)
255     Вызывает LakeMeshComp->SetMaterial(0, GetWaterMaterialInstance())
256     Вызывает LakeMeshComp->SetCastShadow(false)
257     Вызывает LakeMeshComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
260   Вызывает LakeMeshComp->SetMobility(Mobility)
262   Если (LakeCollision)
264     Вызывает check(GetCollisionEnabled () != ECollisionEnabled::NoCollision)
265     Вызывает LakeCollision->SetMobility(Mobility)
266     Вызывает CopySharedCollisionSettingsToComponent(LakeCollision)
267     Вызывает CopySharedNavigationSettingsToComponent(LakeCollision)
269     Объявляет — const float Depth = GetChannelDepth() / 2;
270     Объявляет — FVector LakeCollisionExtent = FVector(SplineExtent.X, SplineExtent.Y, 0.f) / GetComponentScale();
271     Записывает в LakeCollisionExtent.Z значение Depth + CollisionHeightOffset / 2
272     Вызывает LakeCollision->SetWorldLocation(WorldLoc + FVector(0, 0, -Depth + CollisionHeightOffset / 2))
273     Вызывает LakeCollision->UpdateCollision(LakeCollisionExtent, true)
```

<a id="sym-354920"></a>

## UWaterBodyLakeComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 280 · function

```
const TCHAR * UWaterBodyLakeComponent::GetWaterSpriteTextureName() const
```

Возвращает результат TEXT с аргументами "/Water/Icons/WaterBodyLakeSprite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает TEXT("/Water/Icons/WaterBodyLakeSprite")
```

<a id="sym-354921"></a>

## UWaterBodyLakeComponent::GetWaterSpriteLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyLakeComponent.cpp, строка 285 · function

```
FVector UWaterBodyLakeComponent::GetWaterSpriteLocation() const
```

AST · строки 285–288

```
287 Возвращает GetWaterSpline()->Bounds.Origin
```

<a id="sym-354922"></a>

## FWaterBodyManager::Initialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 8 · function

```
void FWaterBodyManager::Initialize(UWorld * World)
```

AST · строки 8–15

```
10 Если (World != nullptr)
12   Записывает в WaterViewExtension значение FSceneViewExtensions::NewExtension<FWaterViewExtension>(World)
13   Вызывает WaterViewExtension->Initialize()
```

<a id="sym-354923"></a>

## FWaterBodyManager::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 17 · function

```
void FWaterBodyManager::Deinitialize()
```

AST · строки 17–21

```
19 Вызывает WaterViewExtension->Deinitialize()
20 Вызывает WaterViewExtension.Reset()
```

<a id="sym-354924"></a>

## FWaterBodyManager::AddWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 23 · function

```
int32 FWaterBodyManager::AddWaterBodyComponent(UWaterBodyComponent * InWaterBodyComponent)
```

AST · строки 23–30

```
25 Вызывает RequestWaveDataRebuild()
26 Объявляет — int32 LowestFreeIndex = 0;
27 Объявляет — const int32 WaterIndex = WaterBodyComponents.EmplaceAtLowestFreeIndex(LowestFreeIndex, InWaterBodyComponent);
28 Вызывает OnWaterBodyAdded.Broadcast(InWaterBodyComponent)
29 Возвращает WaterIndex
```

<a id="sym-354925"></a>

## FWaterBodyManager::RemoveWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 32 · function

```
void FWaterBodyManager::RemoveWaterBodyComponent(UWaterBodyComponent * InWaterBodyComponent)
```

AST · строки 32–37

```
34 Вызывает RequestWaveDataRebuild()
35 Вызывает WaterBodyComponents.RemoveAt(InWaterBodyComponent->GetWaterBodyIndex())
36 Вызывает OnWaterBodyRemoved.Broadcast(InWaterBodyComponent)
```

<a id="sym-354926"></a>

## FWaterBodyManager::AddWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 39 · function

```
int32 FWaterBodyManager::AddWaterZone(AWaterZone * InWaterZone)
```

AST · строки 39–52

```
41 Объявляет — int32 LowestFreeIndex = 0;
42 Объявляет — int32 WaterZoneIndex = WaterZones.EmplaceAtLowestFreeIndex(LowestFreeIndex, InWaterZone);
44 Если (WaterViewExtension)
46   Вызывает WaterViewExtension->AddWaterZone(InWaterZone)
49 Вызывает RequestGPUDataRebuild()
51 Возвращает WaterZoneIndex
```

<a id="sym-354927"></a>

## FWaterBodyManager::RemoveWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 54 · function

```
void FWaterBodyManager::RemoveWaterZone(AWaterZone * InWaterZone)
```

AST · строки 54–64

```
56 Если (WaterViewExtension)
58   Вызывает WaterViewExtension->RemoveWaterZone(InWaterZone)
61 Вызывает WaterZones.RemoveAt(InWaterZone->GetWaterZoneIndex())
63 Вызывает RequestGPUDataRebuild()
```

<a id="sym-354928"></a>

## FWaterBodyManager::RequestGPUDataRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 66 · function

```
void FWaterBodyManager::RequestGPUDataRebuild()
```

AST · строки 66–72

```
68 Если (WaterViewExtension)
70   Вызывает WaterViewExtension->MarkGPUDataDirty()
```

<a id="sym-354929"></a>

## FWaterBodyManager::RequestWaveDataRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 74 · function

```
void FWaterBodyManager::RequestWaveDataRebuild()
```

AST · строки 74–85

```
76 Вызывает RequestGPUDataRebuild()
79 Записывает в GlobalMaxWaveHeight значение 0.0f
80 Вызывает ForEachWaterBodyComponent([this](UWaterBodyComponent* WaterBodyComponent) { GlobalMaxWaveHeight = FMath::Max(GlobalMaxWaveHeight, WaterBodyComponent->GetMaxWaveHeight()); return true; })
```

<a id="sym-354930"></a>

## FWaterBodyManager::RequestWaveDataRebuild::__anon76d3fbff0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 81 · function

```
FWaterBodyManager::RequestWaveDataRebuild::__anon76d3fbff0102(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [this]
82 Записывает в GlobalMaxWaveHeight значение FMath::Max(GlobalMaxWaveHeight, WaterBodyComponent->GetMaxWaveHeight())
83 Возвращает true
```

<a id="sym-354931"></a>

## FWaterBodyManager::ForEachWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 87 · function

```
void FWaterBodyManager::ForEachWaterBodyComponent(TFunctionRef<bool (UWaterBodyComponent *)> Pred) const
```

AST · строки 87–99

```
89 Перебор — for (const TWeakObjectPtr<UWaterBodyComponent>& WaterBodyComponentPtr : WaterBodyComponents)
91   Если (UWaterBodyComponent* WaterBodyComponent = WaterBodyComponentPtr.Get())
93     Если (!Pred(WaterBodyComponent))
95       Завершает вызов без значения
```

<a id="sym-354932"></a>

## FWaterBodyManager::ForEachWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 101 · function

```
void FWaterBodyManager::ForEachWaterBodyComponent(const UWorld * World,TFunctionRef<bool (UWaterBodyComponent *)> Pred)
```

AST · строки 101–107

```
103 Если (FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(World))
105   Вызывает Manager->ForEachWaterBodyComponent(Pred)
```

<a id="sym-354933"></a>

## FWaterBodyManager::ForEachWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 109 · function

```
void FWaterBodyManager::ForEachWaterZone(TFunctionRef<bool (AWaterZone *)> Pred) const
```

AST · строки 109–121

```
111 Перебор — for (const TWeakObjectPtr<AWaterZone>& WaterZonePtr : WaterZones)
113   Если (AWaterZone* WaterZone = WaterZonePtr.Get())
115     Если (!Pred(WaterZone))
117       Завершает вызов без значения
```

<a id="sym-354934"></a>

## FWaterBodyManager::ForEachWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 123 · function

```
void FWaterBodyManager::ForEachWaterZone(const UWorld * World,TFunctionRef<bool (AWaterZone *)> Pred)
```

AST · строки 123–129

```
125 Если (FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(World))
127   Вызывает Manager->ForEachWaterZone(Pred)
```

<a id="sym-354935"></a>

## FWaterBodyManager::Shrink

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyManager.cpp, строка 131 · function

```
void FWaterBodyManager::Shrink()
```

AST · строки 131–135

```
133 Вызывает WaterBodyComponents.Shrink()
134 Вызывает WaterZones.Shrink()
```

<a id="sym-354936"></a>

## FWaterBodyMeshBuilder::BuildWaterInfoMeshes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 36 · function

```
void FWaterBodyMeshBuilder::BuildWaterInfoMeshes(UWaterBodyComponent * WaterBodyComponent,UWaterBodyInfoMeshComponent * WaterInfoMeshComponent,UWaterBodyInfoMeshComponent * WaterInfoDilatedMeshComponent,bool bMakeWaterInfoMeshConservativeRasterCompatible) const
```

AST · строки 36–96

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterBodyMeshBuilder::BuildWaterInfoMesh)
40 Объявляет — using namespace UE::Geometry;
42 Если (!ensureMsgf(WaterInfoMeshComponent != nullptr && WaterInfoDilatedMeshComponent != nullptr, TEXT("BuildWaterInfoMeshes called on a water body with null water info mesh component %s"), *WaterBodyComponent->GetOwner()->GetActorNameOrLabel()))
44   Завершает вызов без значения
47 Объявляет — FDynamicMesh3 WaterInfoMesh(EMeshComponents::None);
48 Объявляет — FDynamicMesh3 WaterInfoDilatedMesh(EMeshComponents::None);
49 Вызывает GetDynamicMesh(WaterBodyComponent, WaterInfoMesh, &WaterInfoDilatedMesh, bMakeWaterInfoMeshConservativeRasterCompatible)
51 Если (IsRunningCookCommandlet())
53   Если (!WaterInfoMesh.CheckValidity(FDynamicMesh3::FValidityOptions(), EValidityCheckFailMode::ReturnOnly))
55     Вызывает UE_LOGF(LogWater, Warning, "Mesh for %ls failed validation", *GetNameSafe(WaterBodyComponent))
58   Если (!WaterInfoDilatedMesh.CheckValidity(FDynamicMesh3::FValidityOptions(), EValidityCheckFailMode::ReturnOnly))
60     Вызывает UE_LOGF(LogWater, Warning, "Dilated Mesh for %ls failed validation", *GetNameSafe(WaterBodyComponent))
64 Объявляет — UMaterialInterface* WaterInfoMID = WaterBodyComponent->GetWaterInfoMaterialInstance();
65 Объявляет — UObject* Outer = WaterBodyComponent->GetOwner();
67 Объявляет — auto BuildWaterInfoMesh = [this, Outer, WaterInfoMID](const FDynamicMesh3& DynamicMesh, UWaterBodyInfoMeshComponent* MeshComponent, FName BaseName, bool bIsConservativeRasterMesh) -> UStaticMesh* { if (DynamicMesh.TriangleCount() == 0) { // if the generated mesh has no information, clear the previous static mesh. MeshComponent->SetStaticMesh(nullptr); return nullptr; } FName WaterInfoMeshName = MakeUniqueObjectName(Outer, UStaticMesh::StaticClass(), BaseName); UStaticMesh* StaticMesh = CreateUStaticMesh(Outer, WaterInfoMeshName); UpdateStaticMesh(StaticMesh, ConvertDynamicMeshToMeshDescription(DynamicMesh), bIsConservativeRasterMesh); StaticMesh->AddMaterial(WaterInfoMID); MeshComponent->SetStaticMesh(StaticMesh); MeshComponent->bIsConservativeRasterCompatible = bIsConservativeRasterMesh; return StaticMesh; };
89 Объявляет — TArray<UStaticMesh*> StaticMeshes = { BuildWaterInfoMesh(WaterInfoMesh, WaterInfoMeshComponent, TEXT("WaterInfoMesh"), bMakeWaterInfoMeshConservativeRasterCompatible), BuildWaterInfoMesh(WaterInfoDilatedMesh, WaterInfoDilatedMeshComponent, TEXT("WaterInfoDilatedMesh"), false /*bIsConservativeRasterMesh*/), };
95 Вызывает UStaticMesh::BatchBuild(StaticMeshes)
```

<a id="sym-354937"></a>

## FWaterBodyMeshBuilder::BuildWaterInfoMeshes::__anon964898980102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 68 · function

```
UStaticMesh * FWaterBodyMeshBuilder::BuildWaterInfoMeshes::__anon964898980102(const FDynamicMesh3& DynamicMesh, UWaterBodyInfoMeshComponent* MeshComponent, FName BaseName, bool bIsConservativeRasterMesh)
```

Лямбда AST · строки 68–87

```
67 Захват лямбды — [this, Outer, WaterInfoMID]
69 Если (DynamicMesh.TriangleCount() == 0)
72   Вызывает MeshComponent->SetStaticMesh(nullptr)
73   Возвращает nullptr
76 Объявляет — FName WaterInfoMeshName = MakeUniqueObjectName(Outer, UStaticMesh::StaticClass(), BaseName);
77 Объявляет — UStaticMesh* StaticMesh = CreateUStaticMesh(Outer, WaterInfoMeshName);
79 Вызывает UpdateStaticMesh(StaticMesh, ConvertDynamicMeshToMeshDescription(DynamicMesh), bIsConservativeRasterMesh)
81 Вызывает StaticMesh->AddMaterial(WaterInfoMID)
83 Вызывает MeshComponent->SetStaticMesh(StaticMesh)
84 Записывает в MeshComponent->bIsConservativeRasterCompatible значение bIsConservativeRasterMesh
86 Возвращает StaticMesh
```

<a id="sym-354938"></a>

## FWaterBodyMeshBuilder::BuildMeshDescription

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 98 · function

```
FMeshDescription FWaterBodyMeshBuilder::BuildMeshDescription(const UWaterBodyComponent * WaterBodyComponent) const
```

AST · строки 98–106

```
100 Объявляет — using namespace UE::Geometry;
102 Объявляет — FDynamicMesh3 WaterBodyMesh(EMeshComponents::None);
103 Вызывает GetDynamicMesh(WaterBodyComponent, WaterBodyMesh)
105 Возвращает ConvertDynamicMeshToMeshDescription(WaterBodyMesh)
```

<a id="sym-354939"></a>

## FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 108 · function

```
TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh(UWaterBodyComponent * WaterBodyComponent,const FWaterBodyStaticMeshSettings & Settings,const TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> & ReusableComponents) const
```

AST · строки 108–516

```
110 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh)
112 Объявляет — using namespace UE::Geometry;
114 Объявляет — FDynamicMesh3 EditMesh(EMeshComponents::None);
116 Вызывает GetDynamicMesh(WaterBodyComponent, EditMesh)
118 Объявляет — const FBox MeshBounds3d = FBox(EditMesh.GetBounds());
119 Объявляет — const FAxisAlignedBox2d MeshBounds2d(FVector2d(MeshBounds3d.Min), FVector2d(MeshBounds3d.Max));
120 Объявляет — const double WaterMeshSectionSize = Settings.SectionSize;
121 Объявляет — const EWaterBodyType WaterBodyType = WaterBodyComponent->GetWaterBodyType();
122 Объявляет — const double ConstantSurfaceZ = WaterBodyComponent->GetConstantSurfaceZ();
125 Объявляет — TArray<FMeshDescription> SectionMeshDescriptions;
126 Объявляет — std::atomic<uint32> NumSectionMeshDescriptions = {0};
129 Объявляет — TArray<FVector> QuadSectionPositions;
130 Объявляет — std::atomic<uint32> NumQuadSectionPositions = {0};
132 Объявляет — TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> StaticMeshComponents;
135 Если (Settings.bSectionWaterBodyStaticMesh && (MeshBounds2d.Area() > WaterMeshSectionSize * WaterMeshSectionSize))
152   Объявляет — const uint32 NumberOfMeshSectionsX = FMath::DivideAndRoundUp(MeshBounds2d.Extents().X * 2., WaterMeshSectionSize);
153   Объявляет — const uint32 NumberOfMeshSectionsY = FMath::DivideAndRoundUp(MeshBounds2d.Extents().Y * 2., WaterMeshSectionSize);
156   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildWaterBodyStaticMesh::CutMesh)
158   Цикл — for (uint32 SectionIndexX = 0; SectionIndexX < NumberOfMeshSectionsX; ++SectionIndexX)
160     Объявляет — const FVector3d SlicePos = FVector3d(MeshBounds2d.Min + SectionIndexX * FVector2d(WaterMeshSectionSize, 0.0), 0.0);
161     Объявляет — const FVector3d SliceNormal(-1.0, 0.0, 0.0);
163     Объявляет — FMeshPlaneCut Cut(&EditMesh, SlicePos, SliceNormal);
164     Вызывает ensure(Cut.CutWithoutDelete(false))
167   Цикл — for (uint32 SectionIndexY = 0; SectionIndexY < NumberOfMeshSectionsY; ++SectionIndexY)
169     Объявляет — const FVector3d SlicePos = FVector3d(MeshBounds2d.Min + SectionIndexY * FVector2d(0.0, WaterMeshSectionSize), 0.0);
170     Объявляет — const FVector3d SliceNormal(0.0, -1.0, 0.0);
172     Объявляет — FMeshPlaneCut Cut(&EditMesh, SlicePos, SliceNormal);
173     Вызывает ensure(Cut.CutWithoutDelete(false))
177   Объявляет — FDynamicMeshAABBTree3 AABBTree(&EditMesh, true);
179   Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = EditMesh.Attributes()->PrimaryColors();
181   Объявляет — const uint32 TotalNumberOfSections = NumberOfMeshSectionsX * NumberOfMeshSectionsY;
182   Вызывает SectionMeshDescriptions.SetNum(TotalNumberOfSections)
183   Вызывает QuadSectionPositions.SetNum(TotalNumberOfSections)
185   Вызывает ParallelFor(TotalNumberOfSections, [&](int32 SectionIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(BuildWaterBodyStaticMesh::BuildMeshSection); const int32 SectionIndexX = SectionIndex % NumberOfMeshSectionsX; const int32 SectionIndexY = SectionIndex / NumberOfMeshSectionsX; const FVector2d SectionPos = MeshBounds2d.Min + FVector2d(SectionIndexX, SectionIndexY) * WaterMeshSectionSize; const FAxisAlignedBox2d GridRectXY(SectionPos, SectionPos + WaterMeshSectionSize); FDynamicMeshAABBTree3::FTreeTraversal Traversal; int SelectAllDepth = TNumericLimits<int>::Max(); int CurrentDepth = -1; TArray<int> Triangles; bool bHasBoundaryTriangle = false; { TRACE_CPUPROFILER_EVENT_SCOPE(BuildWaterBodyStaticMesh::Traversal); Traversal.NextBoxF = [&GridRectXY, &SelectAllDepth, &CurrentDepth](const FAxisAlignedBox3d& Box, int Depth) { CurrentDepth = Depth; if (Depth > SelectAllDepth) { // We are deeper than the depth whose AABB was first detected to be contained in the RectangleXY, // descend and collect all leaf triangles return true; } SelectAllDepth = TNumericLimits<int>::Max(); const FAxisAlignedBox2d BoxXY(FVector2d(Box.Min.X, Box.Min.Y), FVector2d(Box.Max.X, Box.Max.Y)); if (GridRectXY.Intersects(BoxXY)) { if (GridRectXY.Contains(BoxXY)) { SelectAllDepth = Depth; } return true; } return false; }; Traversal.NextTriangleF = [&GridRectXY, &SelectAllDepth, &CurrentDepth, &Triangles, &EditMesh, &bHasBoundaryTriangle] (int TriangleID) { if (CurrentDepth >= SelectAllDepth) { // This TriangleID is entirely contained in the selection rectangle so we can skip intersection testing Triangles.Add(TriangleID); bHasBoundaryTriangle |= EditMesh.IsBoundaryTriangle(TriangleID); return; } FAxisAlignedBox2d ExpandedGridRect(GridRectXY); // Expand the rect by 1 unit to add a floating point error margin. ExpandedGridRect.Expand(1); // this triangle is either on the edge or intersecting with the edge but since we did the plane cuts we know it can't be crossing over into the next cell
					FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
					FVector3d VertexA;
					FVector3d VertexB;
					FVector3d VertexC;
					EditMesh.GetTriVertices(TriangleID, VertexA, VertexB, VertexC);
					if ((ExpandedGridRect.Contains(FVector2d(VertexA))) &&
						(ExpandedGridRect.Contains(FVector2d(VertexB))) &&
						(ExpandedGridRect.Contains(FVector2d(VertexC))))
					{
						Triangles.Add(TriangleID);
						bHasBoundaryTriangle |= EditMesh.IsBoundaryTriangle(TriangleID);
					}
				};
					
				AABBTree.DoTraversal(Traversal);
			}

			TArray<FVector3d> VertexPositions;
			TArray<FVector4f> VertexColors;
			TArray<FVector> VertexNormals;
			TArray<FVector> VertexTangents;
			TArray<uint32> Indices;

			// Simplification can occur for lakes/rivers since they have flat geometry and no vertex color data.
			if (!bHasBoundaryTriangle && (WaterBodyType != EWaterBodyType::River) && Triangles.Num() > 0)
			{
				const uint32 QuadSectionIndex = NumQuadSectionPositions.fetch_add(1);
				QuadSectionPositions[QuadSectionIndex] = FVector(SectionPos.X, SectionPos.Y, 0);
				return;
			}

			TMap<uint32, uint32> VertexMap;
			for (int32 TriangleID : Triangles)
			{
				FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
				
				TArray<uint32, TInlineAllocator<3>> TriIndices;
				for (int32 TriIndex = 0; TriIndex < 3; ++TriIndex)
				{
					// Vertex data for this index already exists
					if (uint32* VertexIndexPtr = VertexMap.Find(Triangle[TriIndex]))
					{
						TriIndices.Add(*VertexIndexPtr);
					}
					// Vertex data for this index doesn't exist. Add it now: else { const int32 VertexID = Triangle[TriIndex]; const FVector3d VertexPos = EditMesh.GetVertex(VertexID); // Only rivers have vertex colors for the velocity data. const FVector4f Color = WaterBodyType == EWaterBodyType::River ? ColorOverlay->GetElement(VertexID) : FVector4f(0); const uint32 NewIndex = VertexPositions.Add(VertexPos); VertexColors.Add(Color); VertexNormals.Add(FVector(0, 0, 1)); VertexTangents.Add(FVector(1, 0, 0)); VertexMap.Add(VertexID, NewIndex); TriIndices.Add(NewIndex); } } Indices.Append(TriIndices); } if (VertexPositions.Num() != 0) { const int32 NumVertices = VertexPositions.Num(); check(VertexNormals.Num() == NumVertices); check(VertexColors.Num() == NumVertices); const int32 NumTriangles = Indices.Num() / 3; FMeshDescription MeshDescription; FStaticMeshAttributes(MeshDescription).Register(); MeshDescription.Empty(); FMeshDescriptionBuilder Builder; Builder.SetMeshDescription(&MeshDescription); Builder.SuspendMeshDescriptionIndexing(); Builder.EnablePolyGroups(); Builder.SetNumUVLayers(1); Builder.ReserveNewUVs(NumVertices, 0); Builder.ReserveNewVertices(NumVertices); for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex) { const FVertexID VertexID = Builder.AppendVertex(VertexPositions[VertexIndex]); const FVertexInstanceID VertexInstance = Builder.AppendInstance(VertexID); Builder.SetInstanceColor(VertexInstance, VertexColors[VertexIndex]); Builder.SetInstanceNormal(VertexInstance, VertexNormals[VertexIndex]); Builder.SetInstanceTangentSpace(VertexInstance, VertexNormals[VertexIndex], VertexTangents[VertexIndex], 1); } FPolygonGroupID GroupID = Builder.AppendPolygonGroup(); for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex) { FVertexInstanceID Triangle[3]; for (int32 Vertex = 0; Vertex < 3; ++Vertex) { Triangle[Vertex] = Indices[TriangleIndex * 3 + Vertex]; } Builder.AppendTriangle(Triangle[0], Triangle[1], Triangle[2], GroupID); } Builder.ResumeMeshDescriptionIndexing(); const uint32 SectionMeshDescriptionIndex = NumSectionMeshDescriptions.fetch_add(1); SectionMeshDescriptions[SectionMeshDescriptionIndex] = MoveTemp(MeshDescription); } })
370 Иначе
372   Вызывает SectionMeshDescriptions.EmplaceAt(0, ConvertDynamicMeshToMeshDescription(EditMesh))
373   Операция — ++NumSectionMeshDescriptions
377 Вызывает SectionMeshDescriptions.SetNum(NumSectionMeshDescriptions)
378 Вызывает QuadSectionPositions.SetNum(NumQuadSectionPositions)
381 Объявляет — int32 NumComponentsRequired = SectionMeshDescriptions.Num() + QuadSectionPositions.Num();
382 Вызывает StaticMeshComponents.Reserve(NumComponentsRequired)
383 Цикл — for (int32 Index = 0; Index < FMath::Min(NumComponentsRequired, ReusableComponents.Num()); ++Index)
385   Вызывает StaticMeshComponents.Add(ReusableComponents[Index])
388 Объявляет — AActor* ActorOwner = WaterBodyComponent->GetOwner();
389 Цикл — for (int32 Index = StaticMeshComponents.Num(); Index < NumComponentsRequired; ++Index)
391   Объявляет — const FName Name = MakeUniqueObjectName(ActorOwner, UWaterBodyStaticMeshComponent::StaticClass());
392   Объявляет — UWaterBodyStaticMeshComponent* WaterBodyStaticMeshComponent = NewObject<UWaterBodyStaticMeshComponent>(ActorOwner, Name);
394   Вызывает WaterBodyStaticMeshComponent->RegisterComponent()
395   Вызывает WaterBodyStaticMeshComponent->SetMobility(WaterBodyComponent->Mobility)
396   Вызывает WaterBodyStaticMeshComponent->AttachToComponent(WaterBodyComponent, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
398   Вызывает StaticMeshComponents.Add(WaterBodyStaticMeshComponent)
401 Вызывает check(StaticMeshComponents.Num() == NumComponentsRequired)
403 Объявляет — TArray<UStaticMesh*> StaticMeshes;
404 Вызывает StaticMeshes.Reserve(NumComponentsRequired)
406 Объявляет — UMaterialInterface* WaterStaticMeshMID = WaterBodyComponent->GetWaterStaticMeshMaterialInstance();
408 Объявляет — UObject* MeshComponentOuter = WaterBodyComponent->GetOwner();
410 Объявляет — int32 StaticMeshComponentIndex = 0;
412 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterBodyMeshBuilder::SetupMeshComponents)
414 Цикл — for (int32 Index = 0; Index < SectionMeshDescriptions.Num(); ++Index)
416   Объявляет — UWaterBodyStaticMeshComponent* WaterBodyStaticMeshComponent = StaticMeshComponents[StaticMeshComponentIndex];
417   Объявляет — const FMeshDescription& MeshDescription = SectionMeshDescriptions[StaticMeshComponentIndex];
419   Вызывает check(IsValid(WaterBodyStaticMeshComponent))
421   Объявляет — FName WaterBodyMeshName = MakeUniqueObjectName(MeshComponentOuter, UStaticMesh::StaticClass(), TEXT("WaterBodyMesh"));
422   Объявляет — UStaticMesh* StaticMesh = CreateUStaticMesh(MeshComponentOuter, WaterBodyMeshName);
424   Вызывает StaticMesh->AddMaterial(WaterStaticMeshMID)
426   Вызывает UpdateStaticMesh(StaticMesh, MeshDescription, false /*bIsConservativeRasterMesh*/)
428   Вызывает WaterBodyStaticMeshComponent->SetStaticMesh(StaticMesh)
431   Вызывает WaterBodyStaticMeshComponent->SetRelativeTransform(FTransform::Identity)
432   Вызывает StaticMeshes.Add(StaticMesh)
434   Операция — ++StaticMeshComponentIndex
438 Если (QuadSectionPositions.Num() > 0)
440   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterBodyMeshBuilder::SetupQuadComponents)
443   Объявляет — FName WaterBodyMeshName = MakeUniqueObjectName(MeshComponentOuter, UStaticMesh::StaticClass(), TEXT("WaterBodyQuadMesh"));
444   Объявляет — UStaticMesh* QuadStaticMesh = CreateUStaticMesh(MeshComponentOuter, WaterBodyMeshName);
446   Вызывает QuadStaticMesh->AddMaterial(WaterStaticMeshMID)
448   Объявляет — FMeshDescription QuadMeshDescription;
450   Объявляет — TArray<FVector> VertexPositions = { {0., 0., 0.}, {1., 0., 0}, {1., 1., 0.}, {0., 1., 0.} };
451   Объявляет — TArray<int32> Indices = { 0, 2, 1, 0, 3, 2 };
452   Объявляет — const int32 NumVertices = VertexPositions.Num();
453   Объявляет — const int32 NumTriangles = Indices.Num() / 3;
455   Вызывает FStaticMeshAttributes(QuadMeshDescription).Register()
456   Вызывает QuadMeshDescription.Empty()
458   Объявляет — FMeshDescriptionBuilder Builder;
459   Вызывает Builder.SetMeshDescription(&QuadMeshDescription)
460   Вызывает Builder.SuspendMeshDescriptionIndexing()
462   Вызывает Builder.EnablePolyGroups()
464   Вызывает Builder.SetNumUVLayers(1)
465   Вызывает Builder.ReserveNewUVs(NumVertices, 0)
467   Вызывает Builder.ReserveNewVertices(NumVertices)
469   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
471     Объявляет — const FVertexID VertexID = Builder.AppendVertex(VertexPositions[VertexIndex]);
472     Объявляет — const FVertexInstanceID VertexInstance = Builder.AppendInstance(VertexID);
474     Вызывает Builder.SetInstanceColor(VertexInstance, FVector4f(0.))
475     Вызывает Builder.SetInstanceNormal(VertexInstance, FVector(0., 0., 1.))
476     Вызывает Builder.SetInstanceTangentSpace(VertexInstance, FVector(0., 0., 1.0), FVector(1.0, .0, .0), 1)
479   Объявляет — FPolygonGroupID GroupID = Builder.AppendPolygonGroup();
481   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
483     Объявляет — FVertexInstanceID Triangle[3];
484     Цикл — for (int32 Vertex = 0; Vertex < 3; ++Vertex)
486       Записывает в Triangle[Vertex] значение Indices[TriangleIndex * 3 + Vertex]
489     Вызывает Builder.AppendTriangle(Triangle[0], Triangle[1], Triangle[2], GroupID)
492   Вызывает Builder.ResumeMeshDescriptionIndexing()
495   Вызывает StaticMeshes.Add(QuadStaticMesh)
497   Вызывает UpdateStaticMesh(QuadStaticMesh, QuadMeshDescription, false /*bIsConservativeRasterMesh*/)
499   Перебор — for (const FVector& QuadMeshPosition : QuadSectionPositions)
501     Объявляет — UWaterBodyStaticMeshComponent* WaterBodyStaticMeshComponent = StaticMeshComponents[StaticMeshComponentIndex];
503     Вызывает WaterBodyStaticMeshComponent->SetStaticMesh(QuadStaticMesh)
504     Вызывает WaterBodyStaticMeshComponent->SetRelativeLocation(QuadMeshPosition)
505     Вызывает WaterBodyStaticMeshComponent->SetRelativeScale3D(FVector(WaterMeshSectionSize, WaterMeshSectionSize, 1.0))
507     Операция — ++StaticMeshComponentIndex
511 Вызывает check(SectionMeshDescriptions.Num() + QuadSectionPositions.Num() == StaticMeshComponents.Num())
513 Вызывает UStaticMesh::BatchBuild(StaticMeshes)
515 Возвращает StaticMeshComponents
```

<a id="sym-354940"></a>

## FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh::__anon964898980202

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 186 · function

```
FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh::__anon964898980202(int32 SectionIndex)
```

Лямбда AST · строки 186–368

```
185 Захват лямбды — [&]
187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildWaterBodyStaticMesh::BuildMeshSection)
188 Объявляет — const int32 SectionIndexX = SectionIndex % NumberOfMeshSectionsX;
189 Объявляет — const int32 SectionIndexY = SectionIndex / NumberOfMeshSectionsX;
191 Объявляет — const FVector2d SectionPos = MeshBounds2d.Min + FVector2d(SectionIndexX, SectionIndexY) * WaterMeshSectionSize;
193 Объявляет — const FAxisAlignedBox2d GridRectXY(SectionPos, SectionPos + WaterMeshSectionSize);
195 Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
197 Объявляет — int SelectAllDepth = TNumericLimits<int>::Max();
198 Объявляет — int CurrentDepth = -1;
200 Объявляет — TArray<int> Triangles;
202 Объявляет — bool bHasBoundaryTriangle = false;
205 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildWaterBodyStaticMesh::Traversal)
207 Записывает в Traversal.NextBoxF значение [&GridRectXY, &SelectAllDepth, &CurrentDepth](const FAxisAlignedBox3d& Box, int Depth) { CurrentDepth = Depth; if (Depth > SelectAllDepth) { // We are deeper than the depth whose AABB was first detected to be contained in the RectangleXY, // descend and collect all leaf triangles return true; } SelectAllDepth = TNumericLimits<int>::Max(); const FAxisAlignedBox2d BoxXY(FVector2d(Box.Min.X, Box.Min.Y), FVector2d(Box.Max.X, Box.Max.Y)); if (GridRectXY.Intersects(BoxXY)) { if (GridRectXY.Contains(BoxXY)) { SelectAllDepth = Depth; } return true; } return false; }
233 Записывает в Traversal.NextTriangleF значение [&GridRectXY, &SelectAllDepth, &CurrentDepth, &Triangles, &EditMesh, &bHasBoundaryTriangle] (int TriangleID) { if (CurrentDepth >= SelectAllDepth) { // This TriangleID is entirely contained in the selection rectangle so we can skip intersection testing Triangles.Add(TriangleID); bHasBoundaryTriangle |= EditMesh.IsBoundaryTriangle(TriangleID); return; } FAxisAlignedBox2d ExpandedGridRect(GridRectXY); // Expand the rect by 1 unit to add a floating point error margin. ExpandedGridRect.Expand(1); // this triangle is either on the edge or intersecting with the edge but since we did the plane cuts we know it can't be crossing over into the next cell FIndex3i Triangle = EditMesh.GetTriangle(TriangleID); FVector3d VertexA; FVector3d VertexB; FVector3d VertexC; EditMesh.GetTriVertices(TriangleID, VertexA, VertexB, VertexC); if ((ExpandedGridRect.Contains(FVector2d(VertexA))) && (ExpandedGridRect.Contains(FVector2d(VertexB))) && (ExpandedGridRect.Contains(FVector2d(VertexC)))) { Triangles.Add(TriangleID); bHasBoundaryTriangle |= EditMesh.IsBoundaryTriangle(TriangleID); } }
264 Вызывает AABBTree.DoTraversal(Traversal)
267 Объявляет — TArray<FVector3d> VertexPositions;
268 Объявляет — TArray<FVector4f> VertexColors;
269 Объявляет — TArray<FVector> VertexNormals;
270 Объявляет — TArray<FVector> VertexTangents;
271 Объявляет — TArray<uint32> Indices;
274 Если (!bHasBoundaryTriangle && (WaterBodyType != EWaterBodyType::River) && Triangles.Num() > 0)
276   Объявляет — const uint32 QuadSectionIndex = NumQuadSectionPositions.fetch_add(1);
277   Записывает в QuadSectionPositions[QuadSectionIndex] значение FVector(SectionPos.X, SectionPos.Y, 0)
278   Завершает вызов без значения
281 Объявляет — TMap<uint32, uint32> VertexMap;
282 Перебор — for (int32 TriangleID : Triangles)
284   Объявляет — FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
286   Объявляет — TArray<uint32, TInlineAllocator<3>> TriIndices;
287   Цикл — for (int32 TriIndex = 0; TriIndex < 3; ++TriIndex)
290     Если (uint32* VertexIndexPtr = VertexMap.Find(Triangle[TriIndex]))
292       Вызывает TriIndices.Add(*VertexIndexPtr)
295     Иначе
297       Объявляет — const int32 VertexID = Triangle[TriIndex];
298       Объявляет — const FVector3d VertexPos = EditMesh.GetVertex(VertexID);
301       Объявляет — const FVector4f Color = WaterBodyType == EWaterBodyType::River ? ColorOverlay->GetElement(VertexID) : FVector4f(0);
303       Объявляет — const uint32 NewIndex = VertexPositions.Add(VertexPos);
304       Вызывает VertexColors.Add(Color)
305       Вызывает VertexNormals.Add(FVector(0, 0, 1))
306       Вызывает VertexTangents.Add(FVector(1, 0, 0))
308       Вызывает VertexMap.Add(VertexID, NewIndex)
310       Вызывает TriIndices.Add(NewIndex)
314   Вызывает Indices.Append(TriIndices)
317 Если (VertexPositions.Num() != 0)
319   Объявляет — const int32 NumVertices = VertexPositions.Num();
320   Вызывает check(VertexNormals.Num() == NumVertices)
321   Вызывает check(VertexColors.Num() == NumVertices)
323   Объявляет — const int32 NumTriangles = Indices.Num() / 3;
325   Объявляет — FMeshDescription MeshDescription;
326   Вызывает FStaticMeshAttributes(MeshDescription).Register()
327   Вызывает MeshDescription.Empty()
329   Объявляет — FMeshDescriptionBuilder Builder;
330   Вызывает Builder.SetMeshDescription(&MeshDescription)
331   Вызывает Builder.SuspendMeshDescriptionIndexing()
333   Вызывает Builder.EnablePolyGroups()
335   Вызывает Builder.SetNumUVLayers(1)
336   Вызывает Builder.ReserveNewUVs(NumVertices, 0)
338   Вызывает Builder.ReserveNewVertices(NumVertices)
340   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
342     Объявляет — const FVertexID VertexID = Builder.AppendVertex(VertexPositions[VertexIndex]);
343     Объявляет — const FVertexInstanceID VertexInstance = Builder.AppendInstance(VertexID);
345     Вызывает Builder.SetInstanceColor(VertexInstance, VertexColors[VertexIndex])
346     Вызывает Builder.SetInstanceNormal(VertexInstance, VertexNormals[VertexIndex])
347     Вызывает Builder.SetInstanceTangentSpace(VertexInstance, VertexNormals[VertexIndex], VertexTangents[VertexIndex], 1)
350   Объявляет — FPolygonGroupID GroupID = Builder.AppendPolygonGroup();
352   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
354     Объявляет — FVertexInstanceID Triangle[3];
355     Цикл — for (int32 Vertex = 0; Vertex < 3; ++Vertex)
357       Записывает в Triangle[Vertex] значение Indices[TriangleIndex * 3 + Vertex]
360     Вызывает Builder.AppendTriangle(Triangle[0], Triangle[1], Triangle[2], GroupID)
363   Вызывает Builder.ResumeMeshDescriptionIndexing()
365   Объявляет — const uint32 SectionMeshDescriptionIndex = NumSectionMeshDescriptions.fetch_add(1);
366   Записывает в SectionMeshDescriptions[SectionMeshDescriptionIndex] значение MoveTemp(MeshDescription)
```

<a id="sym-354941"></a>

## FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh::__anon964898980202::__anon964898980302

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 209 · function

```
FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh::__anon964898980202::__anon964898980302(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 209–231

```
208 Захват лямбды — [&GridRectXY, &SelectAllDepth, &CurrentDepth]
210 Записывает в CurrentDepth значение Depth
211 Если (Depth > SelectAllDepth)
215   Возвращает true
218 Записывает в SelectAllDepth значение TNumericLimits<int>::Max()
220 Объявляет — const FAxisAlignedBox2d BoxXY(FVector2d(Box.Min.X, Box.Min.Y), FVector2d(Box.Max.X, Box.Max.Y));
221 Если (GridRectXY.Intersects(BoxXY))
223   Если (GridRectXY.Contains(BoxXY))
225     Записывает в SelectAllDepth значение Depth
228   Возвращает true
230 Возвращает false
```

<a id="sym-354942"></a>

## FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh::__anon964898980202::__anon964898980402

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 236 · function

```
FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh::__anon964898980202::__anon964898980402(int TriangleID)
```

Лямбда AST · строки 236–262

```
234 Захват лямбды — [&GridRectXY, &SelectAllDepth, &CurrentDepth, &Triangles, &EditMesh, &bHasBoundaryTriangle]
237 Если (CurrentDepth >= SelectAllDepth)
240   Вызывает Triangles.Add(TriangleID)
241   Обновляет bHasBoundaryTriangle операцией |= с EditMesh.IsBoundaryTriangle(TriangleID)
242   Завершает вызов без значения
245 Объявляет — FAxisAlignedBox2d ExpandedGridRect(GridRectXY);
247 Вызывает ExpandedGridRect.Expand(1)
250 Объявляет — FIndex3i Triangle = EditMesh.GetTriangle(TriangleID);
251 Объявляет — FVector3d VertexA;
252 Объявляет — FVector3d VertexB;
253 Объявляет — FVector3d VertexC;
254 Вызывает EditMesh.GetTriVertices(TriangleID, VertexA, VertexB, VertexC)
255 Если ((ExpandedGridRect.Contains(FVector2d(VertexA))) && (ExpandedGridRect.Contains(FVector2d(VertexB))) && (ExpandedGridRect.Contains(FVector2d(VertexC))))
259   Вызывает Triangles.Add(TriangleID)
260   Обновляет bHasBoundaryTriangle операцией |= с EditMesh.IsBoundaryTriangle(TriangleID)
```

<a id="sym-354943"></a>

## FWaterBodyMeshBuilder::GetDynamicMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 518 · function

```
void FWaterBodyMeshBuilder::GetDynamicMesh(const UWaterBodyComponent * WaterBodyComponent,UE::Geometry::FDynamicMesh3 & InMesh,UE::Geometry::FDynamicMesh3 * InDilatedMesh,bool bMakeWaterInfoMeshConservativeRasterCompatible) const
```

AST · строки 518–576

```
520 Объявляет — using namespace UE::Geometry;
522 Перебор — for (FDynamicMesh3* Mesh : { &InMesh, InDilatedMesh })
524   Если (Mesh)
526     Вызывает Mesh->EnableAttributes()
527     Вызывает Mesh->Attributes()->EnablePrimaryColors()
528     Вызывает Mesh->Attributes()->EnableTangents()
532 Вызывает WaterBodyComponent->GenerateWaterBodyMesh(InMesh, InDilatedMesh)
536 Если (bMakeWaterInfoMeshConservativeRasterCompatible)
538   Вызывает InMesh.Attributes()->SetNumUVLayers(3)
539   Объявляет — FDynamicMeshUVOverlay* UVOverlay0 = InMesh.Attributes()->GetUVLayer(0);
540   Объявляет — FDynamicMeshUVOverlay* UVOverlay1 = InMesh.Attributes()->GetUVLayer(1);
541   Объявляет — FDynamicMeshUVOverlay* UVOverlay2 = InMesh.Attributes()->GetUVLayer(2);
543   Перебор — for (int TriangleID : InMesh.TriangleIndicesItr())
545     Объявляет — FVector3d TriangleVertices[3];
546     Вызывает InMesh.GetTriVertices(TriangleID, TriangleVertices[0], TriangleVertices[1], TriangleVertices[2])
548     Объявляет — FIndex3i UVTriangle0;
549     Объявляет — FIndex3i UVTriangle1;
550     Объявляет — FIndex3i UVTriangle2;
551     Цикл — for (int TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
553       Объявляет — const FVector3f PrevVertex = FVector3f(TriangleVertices[(TriangleVertexIndex + 2) % 3]);
554       Объявляет — const FVector3f NextVertex = FVector3f(TriangleVertices[(TriangleVertexIndex + 1) % 3]);
556       Записывает в UVTriangle0[TriangleVertexIndex] значение UVOverlay0->AppendElement(FVector2f(PrevVertex.X, PrevVertex.Y))
557       Записывает в UVTriangle1[TriangleVertexIndex] значение UVOverlay1->AppendElement(FVector2f(PrevVertex.Z, NextVertex.X))
558       Записывает в UVTriangle2[TriangleVertexIndex] значение UVOverlay2->AppendElement(FVector2f(NextVertex.Y, NextVertex.Z))
561     Вызывает UVOverlay0->SetTriangle(TriangleID, UVTriangle0)
562     Вызывает UVOverlay1->SetTriangle(TriangleID, UVTriangle1)
563     Вызывает UVOverlay2->SetTriangle(TriangleID, UVTriangle2)
567 Перебор — for (FDynamicMesh3* Mesh : { &InMesh, InDilatedMesh })
569   Если (Mesh)
571     Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = Mesh->Attributes()->PrimaryNormals();
572     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(NormalOverlay)
573     Вызывает FMeshTangentsf::ComputeDefaultOverlayTangents(*Mesh)
```

<a id="sym-354944"></a>

## FWaterBodyMeshBuilder::ConvertDynamicMeshToMeshDescription

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 578 · function

```
FMeshDescription FWaterBodyMeshBuilder::ConvertDynamicMeshToMeshDescription(const UE::Geometry::FDynamicMesh3 & Mesh) const
```

AST · строки 578–588

```
580 Объявляет — FMeshDescription Result;
581 Объявляет — FStaticMeshAttributes StaticMeshAttributes(Result);
582 Вызывает StaticMeshAttributes.Register()
584 Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription;
585 Вызывает DynamicMeshToMeshDescription.Convert(&Mesh, Result)
587 Возвращает Result
```

<a id="sym-354945"></a>

## FWaterBodyMeshBuilder::UpdateStaticMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 590 · function

```
void FWaterBodyMeshBuilder::UpdateStaticMesh(UStaticMesh * WaterMesh,const FMeshDescription & MeshDescription,bool bIsConservativeRasterMesh) const
```

AST · строки 590–612

```
592 Если (!WaterMesh->IsSourceModelValid(0))
594   Вызывает WaterMesh->AddSourceModel()
597 Объявляет — FStaticMeshSourceModel& SrcModel = WaterMesh->GetSourceModel(0);
598 Записывает в SrcModel.BuildSettings.bRecomputeNormals значение true
599 Записывает в SrcModel.BuildSettings.bRecomputeTangents значение true
600 Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение true
601 Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
602 Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение bIsConservativeRasterMesh
603 Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение false
604 Вызывает WaterMesh->CreateMeshDescription(0, MeshDescription)
606 Объявляет — UStaticMesh::FCommitMeshDescriptionParams CommitParams;
607 Записывает в CommitParams.bMarkPackageDirty значение true
608 Записывает в CommitParams.bUseHashAsGuid значение true
609 Вызывает WaterMesh->CommitMeshDescription(0,CommitParams)
611 Вызывает WaterMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
```

<a id="sym-354946"></a>

## FWaterBodyMeshBuilder::CreateUStaticMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.cpp, строка 614 · function

```
UStaticMesh * FWaterBodyMeshBuilder::CreateUStaticMesh(UObject * Outer,FName MeshName) const
```

AST · строки 614–636

```
616 Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(Outer, MeshName, RF_TextExportTransient | RF_NonPIEDuplicateTransient);
619 Вызывает StaticMesh->MarkAsNotHavingNavigationData()
622 Записывает в StaticMesh->bSupportRayTracing значение false
625 Вызывает StaticMesh->CreateBodySetup()
627 Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
629   Вызывает BodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
630   Записывает в BodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
632   Записывает в BodySetup->bNeverNeedsCookedCollisionData значение true
633   Записывает в BodySetup->bHasCookedCollisionData значение false
635 Возвращает StaticMesh
```

<a id="sym-354947"></a>

## FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 24 · prototype

```
TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> FWaterBodyMeshBuilder::BuildWaterBodyStaticMesh(UWaterBodyComponent * WaterBodyComponent,const FWaterBodyStaticMeshSettings & Settings,const TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> & ReusableComponents) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354939)

Комментарий исходника

```
Builds and initializes the UWaterBodyStaticMeshComponents for a WaterBodyComponent to be able to render itself without relying on the water info texture or water mesh.
The function will attempt to reuse static mesh components passed in via the ReusableComponents array.
Note: components generated by this process will be attached and registered to the UWaterBodyComponent passed in.
```

<a id="sym-354948"></a>

## FWaterBodyMeshBuilder::BuildWaterInfoMeshes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 30 · prototype

```
void FWaterBodyMeshBuilder::BuildWaterInfoMeshes(UWaterBodyComponent * WaterBodyComponent,UWaterBodyInfoMeshComponent * WaterBodyInfoMesh,UWaterBodyInfoMeshComponent * WaterBodyDilatedMesh,bool bMakeWaterInfoMeshConservativeRasterCompatible) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354936)

Комментарий исходника

```
Builds and assigns static meshes for the WaterBody Info mesh and Dilated Mesh directly to the components passed. Setting bMakeWaterInfoMeshConservativeRasterCompatible to true stores positions of the previous and next vertex within each triangle in three UV channels
of the water info mesh. Such a setup is needed when using conservative rasterization to create the GPU water quadtree. This effectively makes every vertex unique, increasing the number of vertices in the buffer and making the index buffer useless.
```

<a id="sym-354949"></a>

## FWaterBodyMeshBuilder::BuildMeshDescription

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 35 · prototype

```
FMeshDescription FWaterBodyMeshBuilder::BuildMeshDescription(const UWaterBodyComponent * WaterBodyComponent) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354938)

Комментарий исходника

```
Builds a mesh description out of the water body geometry.
```

<a id="sym-354950"></a>

## FWaterBodyMeshBuilder::GetDynamicMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 38 · prototype

```
void FWaterBodyMeshBuilder::GetDynamicMesh(const UWaterBodyComponent * WaterBodyComponent,UE::Geometry::FDynamicMesh3 & Mesh,UE::Geometry::FDynamicMesh3 * DilateMesh=nullptr,bool bMakeWaterInfoMeshConservativeRasterCompatible=false) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354943)

Комментарий исходника

```
Helper function to retrieve the dynamic mesh representations of a water body component with all the vertex attributes initialized. Optionally does the same for the DilatedMesh if the parameter is non-null
```

<a id="sym-354951"></a>

## FWaterBodyMeshBuilder::ConvertDynamicMeshToMeshDescription

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 40 · prototype

```
FMeshDescription FWaterBodyMeshBuilder::ConvertDynamicMeshToMeshDescription(const UE::Geometry::FDynamicMesh3 & Mesh) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354944)

<a id="sym-354952"></a>

## FWaterBodyMeshBuilder::UpdateStaticMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 42 · prototype

```
void FWaterBodyMeshBuilder::UpdateStaticMesh(UStaticMesh * Mesh,const FMeshDescription & MeshDescription,bool bIsConservativeRasterMesh) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354945)

<a id="sym-354953"></a>

## FWaterBodyMeshBuilder::CreateUStaticMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshBuilder.h, строка 44 · prototype

```
UStaticMesh * FWaterBodyMeshBuilder::CreateUStaticMesh(UObject * Outer,FName MeshName) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354946)

<a id="sym-354954"></a>

## UWaterBodyMeshComponent::UWaterBodyMeshComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshComponent.cpp, строка 25 · function

```
UWaterBodyMeshComponent::UWaterBodyMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–44

```
26 Инициализирует — : Super(ObjectInitializer)
28 Вызывает SetMobility(EComponentMobility::Static)
30 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
31 Вызывает SetGenerateOverlapEvents(false)
32 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
34 Записывает в CanCharacterStepUpOn значение ECanBeCharacterBase::ECB_No
35 Записывает в DepthPriorityGroup значение SDPG_World
37 Записывает в bComputeFastLocalBounds значение true
38 Записывает в bComputeBoundsOnceForGame значение true
40 Записывает в AlwaysLoadOnServer значение false
41 Записывает в bSelectable значение true
43 Записывает в bCanEverAffectNavigation значение false
```

<a id="sym-354955"></a>

## UWaterBodyMeshComponent::CanCreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshComponent.cpp, строка 46 · function

```
bool UWaterBodyMeshComponent::CanCreateSceneProxy() const
```

AST · строки 46–84

```
48 Если (GetStaticMesh() == nullptr)
50   Вызывает UE_LOGF(LogWater, Verbose, "Skipping CreateSceneProxy for WaterBodyMeshComponent %ls (StaticMesh is null)", *GetFullName())
51   Возвращает false
55 Если (GetStaticMesh()->IsCompiling())
57   Вызывает UE_LOGF(LogWater, Verbose, "Skipping CreateSceneProxy for WaterBodyMeshComponent %ls (StaticMesh is not ready)", *GetFullName())
58   Возвращает false
61 Если (GetStaticMesh()->GetRenderData() == nullptr)
63   Вызывает UE_LOGF(LogWater, Verbose, "Skipping CreateSceneProxy for WaterBodyMeshComponent %ls (RenderData is null)", *GetFullName())
64   Возвращает false
68 Если (!GetStaticMesh()->GetRenderData()->IsInitialized())
70   Вызывает UE_LOGF(LogWater, Warning, "Skipping CreateSceneProxy for WaterBodyMeshComponent %ls (RenderData is not initialized)", *GetFullName())
71   Возвращает false
74 Объявляет — const FStaticMeshLODResourcesArray& LODResources = GetStaticMesh()->GetRenderData()->LODResources;
75 Объявляет — const int32 SMCurrentMinLOD = GetStaticMesh()->GetMinLODIdx();
76 Объявляет — const int32 EffectiveMinLOD = bOverrideMinLOD ? MinLOD : SMCurrentMinLOD;
77 Если (LODResources.Num() == 0 || LODResources[FMath::Clamp<int32>(EffectiveMinLOD, 0, LODResources.Num()-1)].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices() == 0)
79   Вызывает UE_LOGF(LogWater, Warning, "Skipping CreateSceneProxy for WaterBodyMeshComponent %ls (LOD problems)", *GetFullName())
80   Возвращает false
83 Возвращает true
```

<a id="sym-354956"></a>

## UWaterBodyMeshComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshComponent.cpp, строка 88 · function

```
void UWaterBodyMeshComponent::PostLoad()
```

AST · строки 88–101

```
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaterBodyMeshComponent::PostLoad)
92 Вызывает Super::PostLoad()
96 Объявляет — UStaticMesh* Mesh = GetStaticMesh();
97 Если (Mesh && !Mesh->IsCompiling())
99   Вызывает FixupCollisionOnBodySetup()
```

<a id="sym-354957"></a>

## UWaterBodyMeshComponent::PostStaticMeshCompilation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshComponent.cpp, строка 103 · function

```
void UWaterBodyMeshComponent::PostStaticMeshCompilation()
```

AST · строки 103–110

```
105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaterBodyMeshComponent::PostStaticMeshCompilation)
107 Вызывает Super::PostStaticMeshCompilation()
109 Вызывает FixupCollisionOnBodySetup()
```

<a id="sym-354958"></a>

## UWaterBodyMeshComponent::FixupCollisionOnBodySetup

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyMeshComponent.cpp, строка 112 · function

```
void UWaterBodyMeshComponent::FixupCollisionOnBodySetup()
```

AST · строки 112–151

```
114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaterBodyMeshComponent::FixupCollisionOnBodySetup)
119 Объявляет — UStaticMesh* Mesh = GetStaticMesh();
120 Если (!Mesh)
122   Завершает вызов без значения
125 Объявляет — UBodySetup* BodySetup = GetBodySetup();
127 Если (BodySetup && BodySetup->bNeverNeedsCookedCollisionData)
137   Объявляет — FGuid OriginalBodySetupGuid = BodySetup->BodySetupGuid;
138   Вызывает BodySetup->InvalidatePhysicsData()
139   Записывает в BodySetup->BodySetupGuid значение OriginalBodySetupGuid
141 Иначе
141   Если (!BodySetup || !BodySetup->bNeverNeedsCookedCollisionData)
145     Вызывает Mesh->CreateBodySetup()
146     Записывает в BodySetup значение GetBodySetup()
147     Записывает в BodySetup->bNeverNeedsCookedCollisionData значение true
148     Записывает в BodySetup->bHasCookedCollisionData значение false
149     Вызывает BodySetup->InvalidatePhysicsData()
```

<a id="sym-354959"></a>

## AWaterBodyOcean::AWaterBodyOcean

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanActor.cpp, строка 15 · function

```
AWaterBodyOcean::AWaterBodyOcean(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–24

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в WaterBodyType значение EWaterBodyType::Ocean
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Записывает в CollisionExtents_DEPRECATED значение FVector(50000.f, 50000.f, 10000.f)
22   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-354960"></a>

## AWaterBodyOcean::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanActor.cpp, строка 26 · function

```
void AWaterBodyOcean::PostLoad()
```

AST · строки 26–56

```
28 Вызывает Super::PostLoad()
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentRefactor)
33     Объявляет — UWaterBodyOceanComponent* OceanComponent = CastChecked<UWaterBodyOceanComponent>(WaterBodyComponent);
34     Записывает в OceanComponent->CollisionExtents значение CollisionExtents_DEPRECATED
35     Если (OceanGenerator_DEPRECATED)
37       Записывает в OceanComponent->CollisionBoxes значение MoveTemp(OceanGenerator_DEPRECATED->CollisionBoxes)
38       Перебор — for (UOceanBoxCollisionComponent* CollisionComponent : OceanComponent->CollisionBoxes)
40         Если (CollisionComponent)
42           Вызывает CollisionComponent->SetupAttachment(OceanComponent)
45       Записывает в OceanComponent->CollisionHullSets значение MoveTemp(OceanGenerator_DEPRECATED->CollisionHullSets)
46       Перебор — for (UOceanCollisionComponent* CollisionComponent : OceanComponent->CollisionHullSets)
48         Если (CollisionComponent)
50           Вызывает CollisionComponent->SetupAttachment(OceanComponent)
```

<a id="sym-354961"></a>

## UDEPRECATED_OceanGenerator::UDEPRECATED_OceanGenerator

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanActor.cpp, строка 58 · function

```
UDEPRECATED_OceanGenerator::UDEPRECATED_OceanGenerator(const FObjectInitializer & Initializer)
```

AST · строки 58–58

```
58 Инициализирует — : Super(Initializer)
58 Пустое тело функции.
```

<a id="sym-354962"></a>

## UWaterBodyOceanComponent::UWaterBodyOceanComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 38 · function

```
UWaterBodyOceanComponent::UWaterBodyOceanComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–48

```
39 Инициализирует — : Super(ObjectInitializer)
41 Записывает в CollisionExtents значение FVector(50000.f, 50000.f, 10000.f)
42 Записывает в OceanExtents значение FVector2D(51200., 51200.)
45 Вызывает check(IsFlatSurface())
46 Вызывает check(IsWaterSplineClosedLoop())
47 Вызывает check(IsHeightOffsetSupported())
```

<a id="sym-354963"></a>

## UWaterBodyOceanComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 50 · function

```
TArray<UPrimitiveComponent * > UWaterBodyOceanComponent::GetCollisionComponents(bool bInOnlyEnabledComponents) const
```

AST · строки 50–64

```
52 Объявляет — TArray<UPrimitiveComponent*> Result;
53 Вызывает Result.Reserve(CollisionBoxes.Num() + CollisionHullSets.Num())
55 Вызывает Algo::TransformIf(CollisionBoxes, Result, [bInOnlyEnabledComponents](UOceanBoxCollisionComponent* Comp) { return ((Comp != nullptr) && (!bInOnlyEnabledComponents || (Comp->GetCollisionEnabled() != ECollisionEnabled::NoCollision))); }, [](UOceanBoxCollisionComponent* Comp) { return Comp; })
59 Вызывает Algo::TransformIf(CollisionHullSets, Result, [bInOnlyEnabledComponents](UOceanCollisionComponent* Comp) { return ((Comp != nullptr) && (!bInOnlyEnabledComponents || (Comp->GetCollisionEnabled() != ECollisionEnabled::NoCollision))); }, [](UOceanCollisionComponent* Comp) { return Comp; })
63 Возвращает Result
```

<a id="sym-354964"></a>

## UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0202

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 56 · function

```
UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0202(UOceanBoxCollisionComponent* Comp)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [bInOnlyEnabledComponents]
56 Возвращает ((Comp != nullptr) && (!bInOnlyEnabledComponents || (Comp->GetCollisionEnabled() != ECollisionEnabled::NoCollision)))
```

<a id="sym-354965"></a>

## UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0302

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 57 · function

```
UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0302(UOceanBoxCollisionComponent* Comp)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает Comp
```

<a id="sym-354966"></a>

## UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0402

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 60 · function

```
UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0402(UOceanCollisionComponent* Comp)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [bInOnlyEnabledComponents]
60 Возвращает ((Comp != nullptr) && (!bInOnlyEnabledComponents || (Comp->GetCollisionEnabled() != ECollisionEnabled::NoCollision)))
```

<a id="sym-354967"></a>

## UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0502

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 61 · function

```
UWaterBodyOceanComponent::GetCollisionComponents::__anon4301e6bd0502(UOceanCollisionComponent* Comp)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает Comp
```

<a id="sym-354968"></a>

## UWaterBodyOceanComponent::SetHeightOffset

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 66 · function

```
void UWaterBodyOceanComponent::SetHeightOffset(float InHeightOffset)
```

AST · строки 66–79

```
68 Объявляет — const float ClampedHeightOffset = FMath::Max(0.0f, InHeightOffset);
70 Если (HeightOffset != ClampedHeightOffset)
72   Записывает в HeightOffset значение ClampedHeightOffset
75   Объявляет — FOnWaterBodyChangedParams Params;
76   Записывает в Params.bShapeOrPositionChanged значение true
77   Вызывает OnWaterBodyChanged(Params)
```

<a id="sym-354969"></a>

## UWaterBodyOceanComponent::BeginUpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 81 · function

```
void UWaterBodyOceanComponent::BeginUpdateWaterBody()
```

AST · строки 81–90

```
83 Вызывает Super::BeginUpdateWaterBody()
86 Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
88   Вызывает WaterSubsystem->SetOceanBodyComponent(this)
```

<a id="sym-354970"></a>

## UWaterBodyOceanComponent::SetCollisionExtents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 93 · function

```
void UWaterBodyOceanComponent::SetCollisionExtents(const FVector & NewExtents)
```

AST · строки 93–101

```
95 Записывает в CollisionExtents значение NewExtents
97 Объявляет — FOnWaterBodyChangedParams Params;
98 Записывает в Params.bShapeOrPositionChanged значение true
99 Записывает в Params.bWeightmapSettingsChanged значение false
100 Вызывает UpdateAll(Params)
```

<a id="sym-354971"></a>

## UWaterBodyOceanComponent::SetOceanExtent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 103 · function

```
void UWaterBodyOceanComponent::SetOceanExtent(const FVector2D & NewExtents)
```

AST · строки 103–108

```
105 Записывает в OceanExtents значение NewExtents
107 Вызывает UpdateWaterBodyRenderData()
```

<a id="sym-354972"></a>

## UWaterBodyOceanComponent::FillWaterZoneWithOcean

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 110 · function

```
void UWaterBodyOceanComponent::FillWaterZoneWithOcean()
```

AST · строки 110–117

```
112 Если (const AWaterZone* WaterZone = GetWaterZone())
114   Записывает в OceanExtents значение WaterZone->GetZoneExtent()
115   Вызывает UpdateWaterBodyRenderData()
```

<a id="sym-354973"></a>

## UWaterBodyOceanComponent::OnPostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 119 · function

```
void UWaterBodyOceanComponent::OnPostEditChangeProperty(FOnWaterBodyChangedParams & InOutOnWaterBodyChangedParams)
```

AST · строки 119–134

```
121 Вызывает Super::OnPostEditChangeProperty(InOutOnWaterBodyChangedParams)
123 Объявляет — const FPropertyChangedEvent& PropertyChangedEvent = InOutOnWaterBodyChangedParams.PropertyChangedEvent;
124 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyOceanComponent, CollisionExtents))
127   Записывает в InOutOnWaterBodyChangedParams.bShapeOrPositionChanged значение true
129 Иначе
129   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyOceanComponent, OceanExtents) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyOceanComponent, SavedZoneLocation))
132     Записывает в InOutOnWaterBodyChangedParams.bShapeOrPositionChanged значение true
```

<a id="sym-354974"></a>

## UWaterBodyOceanComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 136 · function

```
const TCHAR * UWaterBodyOceanComponent::GetWaterSpriteTextureName() const
```

Возвращает результат TEXT с аргументами "/Water/Icons/WaterBodyOceanSprite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает TEXT("/Water/Icons/WaterBodyOceanSprite")
```

<a id="sym-354975"></a>

## AddAABBQuadToDynamicMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 144 · function

```
void AddAABBQuadToDynamicMesh(UE::Geometry::FDynamicMesh3 & EditMesh,FVector3d Min,FVector3d Max,TArray<int32,TInlineAllocator<4>> & InOutVertices)
```

AST · строки 144–203

```
146 Объявляет — using namespace UE::Geometry;
148 Объявляет — int32 VertexAIndex = InOutVertices[0];
149 Объявляет — int32 VertexBIndex = InOutVertices[1];
150 Объявляет — int32 VertexCIndex = InOutVertices[2];
151 Объявляет — int32 VertexDIndex = InOutVertices[3];
153 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = EditMesh.Attributes()->PrimaryColors();
154 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = EditMesh.Attributes()->PrimaryNormals();
156 Если (VertexAIndex == INDEX_NONE)
158   Объявляет — FVertexInfo VertexA;
159   Записывает в VertexA.Position значение Min
160   Записывает в VertexAIndex значение EditMesh.AppendVertex(VertexA)
161   Вызывает ColorOverlay->AppendElement(FVector4f(0.0))
162   Вызывает NormalOverlay->AppendElement(FVector3f(0., 0., 1.))
165 Если (VertexBIndex == INDEX_NONE)
167   Объявляет — FVertexInfo VertexB;
168   Записывает в VertexB.Position значение FVector3d(Max.X, Min.Y, 0)
169   Записывает в VertexBIndex значение EditMesh.AppendVertex(VertexB)
170   Вызывает ColorOverlay->AppendElement(FVector4f(0.0))
171   Вызывает NormalOverlay->AppendElement(FVector3f(0., 0., 1.))
174 Если (VertexCIndex == INDEX_NONE)
176   Объявляет — FVertexInfo VertexC;
177   Записывает в VertexC.Position значение Max
178   Записывает в VertexCIndex значение EditMesh.AppendVertex(VertexC)
179   Вызывает ColorOverlay->AppendElement(FVector4f(0.0))
180   Вызывает NormalOverlay->AppendElement(FVector3f(0., 0., 1.))
183 Если (VertexDIndex == INDEX_NONE)
185   Объявляет — FVertexInfo VertexD;
186   Записывает в VertexD.Position значение FVector3d(Min.X, Max.Y, 0)
187   Записывает в VertexDIndex значение EditMesh.AppendVertex(VertexD)
188   Вызывает ColorOverlay->AppendElement(FVector4f(0.0))
189   Вызывает NormalOverlay->AppendElement(FVector3f(0., 0., 1.))
194 Если (Min.X < Max.X && Min.Y < Max.Y)
196   Объявляет — const int TriOne = EditMesh.AppendTriangle(VertexAIndex, VertexDIndex, VertexBIndex);
197   Вызывает ColorOverlay->SetTriangle(TriOne, FIndex3i(VertexAIndex, VertexDIndex, VertexBIndex))
198   Объявляет — const int TriTwo = EditMesh.AppendTriangle(VertexBIndex, VertexDIndex, VertexCIndex);
199   Вызывает ColorOverlay->SetTriangle(TriTwo, FIndex3i(VertexBIndex, VertexDIndex, VertexCIndex))
202 Записывает в InOutVertices значение {VertexAIndex, VertexBIndex, VertexCIndex, VertexDIndex}
```

<a id="sym-354976"></a>

## UWaterBodyOceanComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 205 · function

```
bool UWaterBodyOceanComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh) const
```

AST · строки 205–452

```
207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateOceanMesh)
209 Объявляет — using namespace UE::Geometry;
211 Объявляет — const UWaterSplineComponent* SplineComp = GetWaterSpline();
212 Объявляет — const FVector OceanLocation = GetComponentLocation();
214 Если (SplineComp->GetNumberOfSplineSegments() < 3)
216   Возвращает false
219 Объявляет — FPolygon2d Island;
220 Объявляет — TArray<FVector> PolyLineVertices;
221 Вызывает SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::Local, FMath::Square(10.f), PolyLineVertices)
223 Объявляет — FAxisAlignedBox2d IslandBounds = FAxisAlignedBox2d(FVector2d(0.f), FVector2d(0.f));
225 Цикл — for (int32 i = PolyLineVertices.Num() - 2; i >= 0; --i) // skip the last vertex since it's the same as the first vertex
227   Вызывает Island.AppendVertex(FVector2D(PolyLineVertices[i]))
228   Вызывает IslandBounds.Contain(FVector2d(PolyLineVertices[i]))
231 Вызывает IslandBounds.Expand(1)
233 Объявляет — const FVector2D OceanExtentScaled = OceanExtents / FVector2D(GetComponentScale());
235 Объявляет — const FBox OceanBounds3d = CalcBounds(FTransform::Identity).GetBox();
236 Объявляет — const FAxisAlignedBox2d OceanBounds = FAxisAlignedBox2d(FVector2d(OceanBounds3d.Min), FVector2d(OceanBounds3d.Max));
237 Объявляет — FPolygon2d IslandBoundingPolygon = FPolygon2d::MakeRectangle(IslandBounds.Center(), IslandBounds.Extents().X * 2., IslandBounds.Extents().Y * 2.);
239 Объявляет — FConstrainedDelaunay2d Triangulation;
240 Записывает в Triangulation.FillRule значение FConstrainedDelaunay2d::EFillRule::Positive
241 Вызывает Triangulation.Add(IslandBoundingPolygon)
243 Если (!Island.IsClockwise())
245   Вызывает Island.Reverse()
247 Вызывает Triangulation.Add(Island)
248 Если (!Triangulation.Triangulate())
250   Вызывает UE_LOGF(LogWater, Warning, "Failed to triangulate Ocean mesh for %ls. Ensure that the Ocean's spline does not form any loops.", *GetOwner()->GetActorNameOrLabel())
253 Если (Triangulation.Triangles.Num() == 0)
255   Возвращает false
258 Объявляет — int32 IslandBottomLeft = INDEX_NONE;
259 Объявляет — FVector3d IslandBottomLeftVertex = FVector3d::ZeroVector;
261 Объявляет — int32 IslandBottomRight = INDEX_NONE;
262 Объявляет — FVector3d IslandBottomRightVertex = FVector3d::ZeroVector;
264 Объявляет — int32 IslandTopRight = INDEX_NONE;
265 Объявляет — FVector3d IslandTopRightVertex = FVector3d::ZeroVector;
267 Объявляет — int32 IslandTopLeft = INDEX_NONE;
268 Объявляет — FVector3d IslandTopLeftVertex = FVector3d::ZeroVector;
270 Вызывает check(OutMesh.Attributes())
271 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = OutMesh.Attributes()->PrimaryColors();
272 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = OutMesh.Attributes()->PrimaryNormals();
274 Перебор — for (const FVector2d& Vertex : Triangulation.Vertices)
276   Объявляет — const FVertexInfo VertexInfo(FVector3d(Vertex, 0.f));
278   Объявляет — const int32 Index = OutMesh.AppendVertex(VertexInfo);
279   Вызывает ColorOverlay->AppendElement(FVector4f(0.0))
280   Вызывает NormalOverlay->AppendElement(FVector3f(0., 0., 1.))
283   Если ((IslandBottomLeft == INDEX_NONE) || (VertexInfo.Position.X < IslandBottomLeftVertex.X || VertexInfo.Position.Y < IslandBottomLeftVertex.Y))
285     Записывает в IslandBottomLeft значение Index
286     Записывает в IslandBottomLeftVertex значение VertexInfo.Position
288   Если ((IslandBottomRight == INDEX_NONE) || (VertexInfo.Position.X > IslandBottomRightVertex.X || VertexInfo.Position.Y < IslandBottomRightVertex.Y))
290     Записывает в IslandBottomRight значение Index
291     Записывает в IslandBottomRightVertex значение VertexInfo.Position
293   Если ((IslandTopRight == INDEX_NONE) || (VertexInfo.Position.X > IslandTopRightVertex.X || VertexInfo.Position.Y > IslandTopRightVertex.Y))
295     Записывает в IslandTopRight значение Index
296     Записывает в IslandTopRightVertex значение VertexInfo.Position
298   Если ((IslandTopLeft == INDEX_NONE) || (VertexInfo.Position.X < IslandTopLeftVertex.X || VertexInfo.Position.Y > IslandTopLeftVertex.Y))
300     Записывает в IslandTopLeft значение Index
301     Записывает в IslandTopLeftVertex значение VertexInfo.Position
304 Вызывает check(IslandBottomLeft != INDEX_NONE && IslandBottomRight != INDEX_NONE && IslandTopRight != INDEX_NONE && IslandTopLeft != INDEX_NONE)
309 Перебор — for (const FIndex3i& Triangle : Triangulation.Triangles)
311   Объявляет — const int TriangleID = OutMesh.AppendTriangle(Triangle);
312   Вызывает ColorOverlay->SetTriangle(TriangleID, Triangle)
313   Вызывает NormalOverlay->SetTriangle(TriangleID, Triangle)
323 Объявляет — TArray<int32, TInlineAllocator<4>> Vertices({ INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE });
326 Записывает в Vertices[2] значение IslandBottomLeft
327 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(OceanBounds.Min, 0), FVector3d(IslandBounds.Min, 0), Vertices)
329 Объявляет — int32 FirstQuadB = Vertices[1];
330 Объявляет — int32 FirstQuadC = Vertices[2];
333 Записывает в Vertices[0] значение Vertices[3]
334 Записывает в Vertices[1] значение Vertices[2]
335 Записывает в Vertices[2] значение IslandTopLeft
336 Записывает в Vertices[3] значение INDEX_NONE
337 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(OceanBounds.Min.X, IslandBounds.Min.Y, 0), FVector3d(IslandBounds.Min.X, IslandBounds.Max.Y, 0), Vertices)
340 Записывает в Vertices[0] значение Vertices[3]
341 Записывает в Vertices[1] значение Vertices[2]
342 Записывает в Vertices[2] значение INDEX_NONE
343 Записывает в Vertices[3] значение INDEX_NONE
344 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(OceanBounds.Min.X, IslandBounds.Max.Y, 0), FVector3d(IslandBounds.Min.X, OceanBounds.Max.Y, 0), Vertices)
347 Записывает в Vertices[0] значение Vertices[1]
348 Записывает в Vertices[3] значение Vertices[2]
349 Записывает в Vertices[1] значение IslandTopRight
350 Записывает в Vertices[2] значение INDEX_NONE
351 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(IslandBounds.Min.X, IslandBounds.Max.Y, 0), FVector3d(IslandBounds.Max.X, OceanBounds.Max.Y, 0), Vertices)
354 Записывает в Vertices[0] значение Vertices[1]
355 Записывает в Vertices[3] значение Vertices[2]
356 Записывает в Vertices[1] значение INDEX_NONE
357 Записывает в Vertices[2] значение INDEX_NONE
358 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(IslandBounds.Max, 0), FVector3d(OceanBounds.Max, 0), Vertices)
361 Записывает в Vertices[3] значение Vertices[0]
362 Записывает в Vertices[2] значение Vertices[1]
363 Записывает в Vertices[1] значение INDEX_NONE
364 Записывает в Vertices[0] значение IslandBottomRight
365 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(IslandBounds.Max.X, IslandBounds.Min.Y, 0), FVector3d(OceanBounds.Max.X, IslandBounds.Max.Y, 0), Vertices)
368 Записывает в Vertices[3] значение Vertices[0]
369 Записывает в Vertices[2] значение Vertices[1]
370 Записывает в Vertices[1] значение INDEX_NONE
371 Записывает в Vertices[0] значение INDEX_NONE
372 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(IslandBounds.Max.X, OceanBounds.Min.Y, 0), FVector3d(OceanBounds.Max.X, IslandBounds.Min.Y, 0), Vertices)
375 Записывает в Vertices[1] значение Vertices[0]
376 Записывает в Vertices[2] значение Vertices[3]
377 Записывает в Vertices[0] значение FirstQuadB
378 Записывает в Vertices[3] значение FirstQuadC
379 Вызывает AddAABBQuadToDynamicMesh(OutMesh, FVector3d(IslandBounds.Min.X, OceanBounds.Min.Y, 0), FVector3d(IslandBounds.Max.X, IslandBounds.Min.Y, 0), Vertices)
382 Если (ShapeDilation > 0.f && OutDilatedMesh)
384   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DilateOceanMesh)
386   Объявляет — FPolygon2d OceanBoundingPoly;
387   Вызывает OceanBoundingPoly.AppendVertex(FVector2D(OceanBounds.Min))
388   Вызывает OceanBoundingPoly.AppendVertex(FVector2D(OceanBounds.Min.X, OceanBounds.Max.Y))
389   Вызывает OceanBoundingPoly.AppendVertex(FVector2D(OceanBounds.Max))
390   Вызывает OceanBoundingPoly.AppendVertex(FVector2D(OceanBounds.Max.X, OceanBounds.Min.Y))
392   Объявляет — FGeneralPolygon2d OceanPoly(OceanBoundingPoly);
393   Если (Island.IsClockwise())
395     Вызывает Island.Reverse()
397   Вызывает OceanPoly.AddHole(Island)
399   Объявляет — TArray<FGeneralPolygon2d> OffsetPolys;
400   Вызывает UE::Geometry::PolygonsOffset( ShapeDilation / 2.f, { OceanPoly }, OffsetPolys, false, 2.0)
407   Объявляет — FConstrainedDelaunay2d DilationTriangulation;
408   Записывает в DilationTriangulation.FillRule значение FConstrainedDelaunay2d::EFillRule::Positive
410   Перебор — for (const FGeneralPolygon2d& Poly : OffsetPolys)
412     Если (Poly.SignedArea() <= 0.)
414       Вызывает UE_LOGF(LogWater, Warning, "Failed to apply offset for shape dilation (%ls", *GetOwner()->GetActorNameOrLabel())
415       Переходит к следующей итерации — continue;
418     Вызывает DilationTriangulation.Add(Poly)
421   Если (!DilationTriangulation.Triangulate())
423     Вызывает UE_LOGF(LogWater, Warning, "Failed to triangulate dilated ocean mesh (%ls", *GetOwner()->GetActorNameOrLabel())
424     Возвращает false
427   Если (DilationTriangulation.Triangles.Num() == 0)
429     Возвращает false
432   Объявляет — FDynamicMeshColorOverlay* DilatedColorOverlay = OutDilatedMesh->Attributes()->PrimaryColors();
433   Объявляет — FDynamicMeshNormalOverlay* DilatedNormalOverlay = OutDilatedMesh->Attributes()->PrimaryNormals();
434   Перебор — for (const FVector2d& Vertex : DilationTriangulation.Vertices)
436     Объявляет — FVertexInfo MeshVertex(FVector3d(Vertex.X, Vertex.Y, 0.));
438     Вызывает OutDilatedMesh->AppendVertex(MeshVertex)
439     Вызывает DilatedColorOverlay->AppendElement(FVector4f(0.f))
440     Вызывает DilatedNormalOverlay->AppendElement(FVector3f(0., 0., 1.))
443   Перебор — for (const FIndex3i& Triangle : DilationTriangulation.Triangles)
445     Объявляет — const int TriangleID = OutDilatedMesh->AppendTriangle(Triangle);
446     Вызывает DilatedColorOverlay->SetTriangle(TriangleID, Triangle)
447     Вызывает DilatedNormalOverlay->SetTriangle(TriangleID, Triangle)
451 Возвращает true
```

<a id="sym-354977"></a>

## UWaterBodyOceanComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 455 · function

```
void UWaterBodyOceanComponent::Reset()
```

AST · строки 455–486

```
457 Объявляет — const bool bEnableDeterministicCollisionComponentNames = CVarEnableDeterministicOceanCollisionComponentNames.GetValueOnGameThread();
458 Перебор — for (UBoxComponent* Component : CollisionBoxes)
460   Если (Component)
462     Вызывает Component->DestroyComponent()
463     Если (bEnableDeterministicCollisionComponentNames)
467       Вызывает TrashObject(Component)
471 Вызывает CollisionBoxes.Reset()
472 Перебор — for (UOceanCollisionComponent* Component : CollisionHullSets)
474   Если (Component)
476     Вызывает Component->DestroyComponent()
477     Если (bEnableDeterministicCollisionComponentNames)
481       Вызывает TrashObject(Component)
485 Вызывает CollisionHullSets.Reset()
```

<a id="sym-354978"></a>

## UWaterBodyOceanComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 488 · function

```
void UWaterBodyOceanComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает Super::PostLoad()
```

<a id="sym-354979"></a>

## UWaterBodyOceanComponent::OnPostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 493 · function

```
void UWaterBodyOceanComponent::OnPostRegisterAllComponents()
```

AST · строки 493–510

```
495 Вызывает Super::OnPostRegisterAllComponents()
497 Ветка препроцессора — #if WITH_EDITOR
499   Если (HasAnyFlags(RF_WasLoaded))
502     Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyStaticMeshComponents)
506       Вызывает FillWaterZoneWithOcean()
```

<a id="sym-354980"></a>

## UWaterBodyOceanComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 512 · function

```
FBoxSphereBounds UWaterBodyOceanComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 512–521

```
514 Объявляет — const FTransform& ComponentTransform = GetComponentTransform();
515 Объявляет — FVector RelativeLocationToZone = (bCenterOnWaterZone && !OwningWaterZone.IsNull()) ? ComponentTransform.InverseTransformPosition(FVector(SavedZoneLocation, 0.0)) : FVector::ZeroVector;
516 Записывает в RelativeLocationToZone.Z значение 0
518 Объявляет — const FVector2D OceanExtentScaled = (OceanExtents / FVector2D(GetComponentScale())) / 2.;
520 Возвращает FBoxSphereBounds(RelativeLocationToZone, FVector(OceanExtentScaled.X, OceanExtentScaled.Y, GetChannelDepth()), FMath::Max(OceanExtentScaled.X, OceanExtentScaled.Y)).TransformBy(LocalToWorld)
```

<a id="sym-354981"></a>

## UWaterBodyOceanComponent::OnPostActorCreated

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 523 · function

```
void UWaterBodyOceanComponent::OnPostActorCreated()
```

AST · строки 523–534

```
525 Вызывает Super::OnPostActorCreated()
527 Ветка препроцессора — #if WITH_EDITOR
528   Если (UWorld* World = GetWorld(); World && World->IsGameWorld() == false)
530     Вызывает UpdateWaterZones()
531     Вызывает FillWaterZoneWithOcean()
```

<a id="sym-354982"></a>

## UWaterBodyOceanComponent::OnWaterBodyRenderDataUpdated

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 538 · function

```
void UWaterBodyOceanComponent::OnWaterBodyRenderDataUpdated()
```

AST · строки 538–547

```
540 Вызывает Super::OnWaterBodyRenderDataUpdated()
543 Если (const AWaterZone* WaterZone = GetWaterZone())
545   Записывает в SavedZoneLocation значение FVector2D(WaterZone->GetActorLocation())
```

<a id="sym-354983"></a>

## UWaterBodyOceanComponent::CheckWaterBodyStatus

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 549 · function

```
TArray<TSharedRef<FTokenizedMessage>> UWaterBodyOceanComponent::CheckWaterBodyStatus()
```

AST · строки 549–586

```
551 Объявляет — TArray<TSharedRef<FTokenizedMessage>> Result = Super::CheckWaterBodyStatus();
553 Если (const AWaterZone* WaterZone = GetWaterZone())
555   Объявляет — auto DisableWarnOnMismatchExtent = []() { if (UWaterRuntimeSettings* WaterRuntimeSettings = GetMutableDefault<UWaterRuntimeSettings>()) { WaterRuntimeSettings->SetShouldWarnOnMismatchOceanExtent(false); } };
563   Объявляет — const UWaterRuntimeSettings* WaterRuntimeSettings = GetDefault<UWaterRuntimeSettings>();
564   Вызывает check(WaterRuntimeSettings)
566   Если (WaterRuntimeSettings->ShouldWarnOnMismatchOceanExtent())
568     Если ((WaterZone->GetZoneExtent() != OceanExtents) || (FVector2D(WaterZone->GetActorLocation()) != SavedZoneLocation))
571       Вызывает Result.Add(FTokenizedMessage::Create(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_MismatchedOceanExtent", "WaterBodyOcean ({0}) has a serialized mesh which does not match the WaterZone it belongs to ({1})."), FText::FromString(*GetNameSafe(this)), FText::FromString(*GetNameSafe(WaterZone))))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_MessageAction_SaveOcean", "Click here to fill the zone with ocean."), FText(), FOnActionTokenExecuted::CreateUObject(this, &UWaterBodyOceanComponent::FillWaterZoneWithOcean))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_MessageAction_DisableOceanZoneMismatchWarning", "If this is desired behavior, click here to disable this warning."), FText(), FOnActionTokenExecuted::CreateLambda(DisableWarnOnMismatchExtent))) )
585 Возвращает Result
```

<a id="sym-354984"></a>

## UWaterBodyOceanComponent::CheckWaterBodyStatus::__anon4301e6bd0602

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 556 · function

```
UWaterBodyOceanComponent::CheckWaterBodyStatus::__anon4301e6bd0602()
```

Лямбда AST · строки 556–561

```
555 Захват лямбды — []
557 Если (UWaterRuntimeSettings* WaterRuntimeSettings = GetMutableDefault<UWaterRuntimeSettings>())
559   Вызывает WaterRuntimeSettings->SetShouldWarnOnMismatchOceanExtent(false)
```

<a id="sym-354985"></a>

## UWaterBodyOceanComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyOceanComponent.cpp, строка 590 · function

```
void UWaterBodyOceanComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

AST · строки 590–724

```
592 Объявляет — AActor* OwnerActor = GetOwner();
593 Вызывает check(OwnerActor)
595 Если (GetCollisionEnabled() != ECollisionEnabled::NoCollision)
597   Объявляет — FVector OceanCollisionExtents = GetCollisionExtents();
598   Обновляет OceanCollisionExtents.Z операцией += с CollisionHeightOffset / 2
602   Объявляет — FVector OceanBoxLocation = FVector(0, 0, GetHeightOffset() - OceanCollisionExtents.Z + CollisionHeightOffset);
604   Объявляет — FVector OceanBoxExtent = OceanCollisionExtents;
607   Объявляет — FTransform ComponentTransform = GetComponentTransform();
608   Объявляет — FBoxSphereBounds WorldBounds;
609   Записывает в WorldBounds.Origin значение ComponentTransform.TransformPositionNoScale(OceanBoxLocation)
610   Записывает в WorldBounds.BoxExtent значение OceanBoxExtent
611   Объявляет — TArray<AWaterBodyExclusionVolume*> Exclusions = bWithExclusionVolumes ? GetExclusionVolumes() : TArray<AWaterBodyExclusionVolume*>();
615   Объявляет — TArray<FBoxSphereBounds> Boxes;
616   Объявляет — TArray<TArray<FKConvexElem>> ConvexSets;
617   Объявляет — double WorldMeshBufferWidth = 1000.0;
618   Объявляет — double WorldBoxOverlap = 10.0;
619   Вызывает FWaterBooleanUtils::BuildOceanCollisionComponents(WorldBounds, ComponentTransform, Exclusions, Boxes, ConvexSets, WorldMeshBufferWidth, WorldBoxOverlap)
623   Объявляет — const bool bComponentCountEqual = CollisionBoxes.Num() == Boxes.Num() && CollisionHullSets.Num() == ConvexSets.Num();
626   Если (!bComponentCountEqual || CollisionBoxes.Contains(nullptr) || CollisionHullSets.Contains(nullptr))
628     Вызывает Reset()
631   Объявляет — const bool bEnableDeterministicCollisionComponentNames = CVarEnableDeterministicOceanCollisionComponentNames.GetValueOnGameThread();
634   Цикл — for (int32 i = 0; i < Boxes.Num(); ++i)
636     Объявляет — const FBoxSphereBounds& Box = Boxes[i];
637     Объявляет — FName Name;
638     Если (bEnableDeterministicCollisionComponentNames)
640       Записывает в Name значение *FString::Printf(TEXT("OceanBoxCollisionComponent_%d"), i)
642     Иначе
644       Записывает в Name значение MakeUniqueObjectName(OwnerActor, UOceanBoxCollisionComponent::StaticClass(), *FString::Printf(TEXT("OceanBoxCollisionComponent_%d"), i))
647     Объявляет — UOceanBoxCollisionComponent* BoxComponent = nullptr;
648     Если (CollisionBoxes.IsValidIndex(i) && (CollisionBoxes[i] != nullptr))
650       Записывает в BoxComponent значение CollisionBoxes[i]
652     Иначе
654       Записывает в BoxComponent значение NewObject<UOceanBoxCollisionComponent>(OwnerActor, Name, RF_Transactional)
655       Вызывает BoxComponent->SetupAttachment(this)
656       Вызывает CollisionBoxes.Add(BoxComponent)
659     Вызывает BoxComponent->SetNetAddressable()
660     Записывает в BoxComponent->bDrawOnlyIfSelected значение true
661     Вызывает BoxComponent->SetRelativeLocation(FVector::ZeroVector)
663     Вызывает CopySharedCollisionSettingsToComponent(BoxComponent)
664     Вызывает CopySharedNavigationSettingsToComponent(BoxComponent)
666     Объявляет — FVector RelativePosition = Box.Origin;
667     Вызывает BoxComponent->SetRelativeLocation(RelativePosition)
668     Вызывает BoxComponent->SetBoxExtent(Box.BoxExtent)
671     Если (!BoxComponent->IsRegistered())
673       Вызывает BoxComponent->RegisterComponent()
678   Цикл — for (int32 i = 0; i < ConvexSets.Num(); ++i)
680     Объявляет — const TArray<FKConvexElem>& ConvexSet = ConvexSets[i];
681     Объявляет — FName Name;
683     Если (bEnableDeterministicCollisionComponentNames)
685       Записывает в Name значение *FString::Printf(TEXT("OceanCollisionComponent_%d"), i)
687     Иначе
689       Записывает в Name значение MakeUniqueObjectName(OwnerActor, UOceanCollisionComponent::StaticClass(), *FString::Printf(TEXT("OceanCollisionComponent_%d"), i))
692     Объявляет — UOceanCollisionComponent* CollisionComponent = nullptr;
693     Если (CollisionHullSets.IsValidIndex(i) && (CollisionHullSets[i] != nullptr))
695       Записывает в CollisionComponent значение CollisionHullSets[i]
697     Иначе
699       Записывает в CollisionComponent значение NewObject<UOceanCollisionComponent>(OwnerActor, Name, RF_Transactional)
700       Вызывает CollisionComponent->SetupAttachment(this)
701       Вызывает CollisionHullSets.Add(CollisionComponent)
704     Вызывает CollisionComponent->SetNetAddressable()
705     Вызывает CollisionComponent->SetRelativeLocation(FVector::ZeroVector)
707     Вызывает CopySharedCollisionSettingsToComponent(CollisionComponent)
708     Вызывает CopySharedNavigationSettingsToComponent(CollisionComponent)
710     Вызывает CollisionComponent->InitializeFromConvexElements(ConvexSet)
713     Если (!CollisionComponent->IsRegistered())
715       Вызывает CollisionComponent->RegisterComponent()
719 Иначе
722   Вызывает Reset()
```

<a id="sym-354986"></a>

## AWaterBodyRiver::AWaterBodyRiver

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverActor.cpp, строка 15 · function

```
AWaterBodyRiver::AWaterBodyRiver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в WaterBodyType значение EWaterBodyType::River
```

<a id="sym-354987"></a>

## AWaterBodyRiver::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverActor.cpp, строка 21 · function

```
void AWaterBodyRiver::PostLoad()
```

AST · строки 21–44

```
23 Вызывает Super::PostLoad()
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyComponentRefactor)
28     Объявляет — UWaterBodyRiverComponent* RiverComponent = CastChecked<UWaterBodyRiverComponent>(WaterBodyComponent);
29     Вызывает RiverComponent->SetLakeTransitionMaterial(LakeTransitionMaterial_DEPRECATED)
30     Вызывает RiverComponent->SetOceanTransitionMaterial(OceanTransitionMaterial_DEPRECATED)
31     Если (RiverGenerator_DEPRECATED)
33       Записывает в RiverComponent->SplineMeshComponents значение MoveTemp(RiverGenerator_DEPRECATED->SplineMeshComponents)
34       Перебор — for (USplineMeshComponent* SplineMeshComponent : RiverComponent->SplineMeshComponents)
36         Если (SplineMeshComponent)
38           Вызывает SplineMeshComponent->SetupAttachment(RiverComponent)
```

<a id="sym-354988"></a>

## UDEPRECATED_RiverGenerator::UDEPRECATED_RiverGenerator

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverActor.cpp, строка 48 · function

```
UDEPRECATED_RiverGenerator::UDEPRECATED_RiverGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–51

```
49 Инициализирует — : Super(ObjectInitializer)
50 Пустое тело функции.
```

<a id="sym-354989"></a>

## UWaterBodyRiverComponent::UWaterBodyRiverComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 26 · function

```
UWaterBodyRiverComponent::UWaterBodyRiverComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–33

```
27 Инициализирует — : Super(ObjectInitializer)
30 Вызывает check(!IsFlatSurface())
31 Вызывает check(!IsWaterSplineClosedLoop())
32 Вызывает check(!IsHeightOffsetSupported())
```

<a id="sym-354990"></a>

## UWaterBodyRiverComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 36 · function

```
TArray<UPrimitiveComponent * > UWaterBodyRiverComponent::GetCollisionComponents(bool bInOnlyEnabledComponents) const
```

AST · строки 36–46

```
38 Объявляет — TArray<UPrimitiveComponent*> Result;
39 Вызывает Result.Reserve(SplineMeshComponents.Num())
41 Вызывает Algo::TransformIf(SplineMeshComponents, Result, [bInOnlyEnabledComponents](USplineMeshComponent* SplineComp) { return ((SplineComp != nullptr) && (!bInOnlyEnabledComponents || (SplineComp->GetCollisionEnabled() != ECollisionEnabled::NoCollision))); }, [](USplineMeshComponent* SplineComp) { return SplineComp; })
45 Возвращает Result
```

<a id="sym-354991"></a>

## UWaterBodyRiverComponent::GetCollisionComponents::__anonc805ba9f0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 42 · function

```
UWaterBodyRiverComponent::GetCollisionComponents::__anonc805ba9f0102(USplineMeshComponent* SplineComp)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [bInOnlyEnabledComponents]
42 Возвращает ((SplineComp != nullptr) && (!bInOnlyEnabledComponents || (SplineComp->GetCollisionEnabled() != ECollisionEnabled::NoCollision)))
```

<a id="sym-354992"></a>

## UWaterBodyRiverComponent::GetCollisionComponents::__anonc805ba9f0202

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 43 · function

```
UWaterBodyRiverComponent::GetCollisionComponents::__anonc805ba9f0202(USplineMeshComponent* SplineComp)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает SplineComp
```

<a id="sym-354993"></a>

## UWaterBodyRiverComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 48 · function

```
TArray<UPrimitiveComponent * > UWaterBodyRiverComponent::GetStandardRenderableComponents() const
```

AST · строки 48–57

```
50 Объявляет — TArray<UPrimitiveComponent*> Result = Super::GetStandardRenderableComponents();
51 Вызывает Result.Reserve(Result.Num() + SplineMeshComponents.Num())
53 Вызывает Algo::CopyIf(SplineMeshComponents, Result, [](USplineMeshComponent* SplineComp) { return (SplineComp != nullptr); })
56 Возвращает Result
```

<a id="sym-354994"></a>

## UWaterBodyRiverComponent::GetStandardRenderableComponents::__anonc805ba9f0302

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 54 · function

```
UWaterBodyRiverComponent::GetStandardRenderableComponents::__anonc805ba9f0302(USplineMeshComponent* SplineComp)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает (SplineComp != nullptr)
```

<a id="sym-354995"></a>

## UWaterBodyRiverComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 59 · function

```
void UWaterBodyRiverComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

AST · строки 59–89

```
61 Если (const USplineComponent* WaterSpline = GetWaterSpline())
63   Объявляет — const int32 NumSplinePoints = WaterSpline->GetNumberOfSplinePoints();
64   Объявляет — const int32 NumberOfMeshComponentsNeeded = WaterSpline->IsClosedLoop() ? NumSplinePoints : NumSplinePoints - 1;
65   Если (SplineMeshComponents.Num() != NumberOfMeshComponentsNeeded)
67     Вызывает GenerateMeshes()
69   Иначе
71     Цикл — for (int32 SplinePtIndex = 0; SplinePtIndex < NumberOfMeshComponentsNeeded; ++SplinePtIndex)
73       Объявляет — USplineMeshComponent* MeshComp = SplineMeshComponents[SplinePtIndex];
76       Если (MeshComp)
78         Вызывает UpdateSplineMesh(MeshComp, SplinePtIndex)
79         Вызывает MeshComp->MarkRenderStateDirty()
81       Иначе
83         Вызывает GenerateMeshes()
84         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-354996"></a>

## AddVerticesForRiverSplineStep

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 93 · function

```
void AddVerticesForRiverSplineStep(float DistanceAlongSpline,const UWaterBodyRiverComponent * Component,const UWaterSplineComponent * SplineComp,const UWaterSplineMetadata * WaterSplineMetadata,UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh)
```

AST · строки 93–212

```
101 Объявляет — using namespace UE::Geometry;
102 Вызывает check((Component != nullptr) && (SplineComp != nullptr) && (WaterSplineMetadata != nullptr))
104 Объявляет — const FVector Tangent = SplineComp->GetTangentAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local).GetSafeNormal();
105 Объявляет — const FVector Up = SplineComp->GetUpVectorAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local).GetSafeNormal();
107 Объявляет — const FVector Normal = FVector::CrossProduct(Tangent, Up).GetSafeNormal();
108 Объявляет — const FVector Pos = SplineComp->GetLocationAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local);
110 Объявляет — const float Key = SplineComp->GetInputKeyValueAtDistanceAlongSpline(DistanceAlongSpline);
111 Объявляет — const float HalfWidth = WaterSplineMetadata->RiverWidth.Eval(Key) / 2;
112 Объявляет — float Velocity = WaterSplineMetadata->WaterVelocityScalar.Eval(Key);
115 Объявляет — FVector OutwardDistance = Normal * HalfWidth;
117 Записывает в OutwardDistance.Z значение 0.f
119 Объявляет — float FlowDirection = Tangent.HeadingAngle() + FMath::DegreesToRadians(Component->GetRelativeRotation().Yaw);
122 Записывает в FlowDirection значение FMath::UnwindRadians(FlowDirection)
123 Если (FlowDirection < 0.f)
125   Обновляет FlowDirection операцией += с TWO_PI
129 Если (Velocity < 0.f)
131   Обновляет Velocity операцией *= с -1.f
132   Записывает в FlowDirection значение FMath::Fmod(PI + FlowDirection, TWO_PI)
135 Объявляет — FVertexInfo Left(FVector3d(Pos - OutwardDistance));
136 Объявляет — FVertexInfo Right(FVector3d(Pos + OutwardDistance));
138 Объявляет — const FVector4f FlowData = FWaterUtils::PackFlowData(Velocity, FlowDirection);
139 Записывает в Left.Color значение FlowData
140 Записывает в Right.Color значение FlowData
142 Вызывает check(OutMesh.Attributes())
143 Объявляет — FDynamicMeshColorOverlay* Colors = OutMesh.Attributes()->PrimaryColors();
144 Объявляет — FDynamicMeshNormalOverlay* Normals = OutMesh.Attributes()->PrimaryNormals();
152 Объявляет — const int32 BaseIndex = OutMesh.GetVerticesBuffer().Num();
154 Вызывает OutMesh.AppendVertex(Left)
155 Вызывает Colors->AppendElement(FlowData)
156 Вызывает Normals->AppendElement(FVector3f(0., 0., 1.))
158 Вызывает OutMesh.AppendVertex(Right)
159 Вызывает Colors->AppendElement(FlowData)
160 Вызывает Normals->AppendElement(FVector3f(0., 0., 1.))
162 Если (BaseIndex != 0)
164   Объявляет — int TriangleID1 = OutMesh.AppendTriangle(BaseIndex - 2, BaseIndex + 1, BaseIndex - 1);
165   Объявляет — int TriangleID2 = OutMesh.AppendTriangle(BaseIndex - 2, BaseIndex, BaseIndex + 1);
167   Вызывает Colors->SetTriangle(TriangleID1, FIndex3i(BaseIndex - 2, BaseIndex + 1, BaseIndex - 1))
168   Вызывает Colors->SetTriangle(TriangleID2, FIndex3i(BaseIndex - 2, BaseIndex, BaseIndex + 1))
172 Объявляет — const float DilationAmount = Component->ShapeDilation;
174 Если (DilationAmount > 0.f && OutDilatedMesh)
176   Объявляет — const FVector DilationOffset = Normal * DilationAmount;
178   Объявляет — const FVertexInfo DilatedFarLeft(FVector3d(Pos - OutwardDistance - DilationOffset));
179   Объявляет — const FVertexInfo DilatedLeft(FVector3d(Pos - OutwardDistance));
180   Объявляет — const FVertexInfo DilatedRight(FVector3d(Pos + OutwardDistance));
181   Объявляет — const FVertexInfo DilatedFarRight(FVector3d(Pos + OutwardDistance + DilationOffset));
188   Объявляет — const int32 BaseIndex = OutDilatedMesh->GetVerticesBuffer().Num();
190   Вызывает OutDilatedMesh->AppendVertex(DilatedFarLeft)
191   Вызывает OutDilatedMesh->AppendVertex(DilatedLeft)
192   Вызывает OutDilatedMesh->AppendVertex(DilatedRight)
193   Вызывает OutDilatedMesh->AppendVertex(DilatedFarRight)
196   Если (DistanceAlongSpline == 0.f)
198     Вызывает OutDilatedMesh->AppendTriangle(BaseIndex - 3, BaseIndex + 2, BaseIndex - 2)
199     Вызывает OutDilatedMesh->AppendTriangle(BaseIndex - 3, BaseIndex + 1, BaseIndex + 2)
202   Если (BaseIndex != 0)
205     Вызывает OutDilatedMesh->AppendTriangle(BaseIndex - 4, BaseIndex + 1, BaseIndex - 3)
206     Вызывает OutDilatedMesh->AppendTriangle(BaseIndex - 4, BaseIndex, BaseIndex + 1)
208     Вызывает OutDilatedMesh->AppendTriangle(BaseIndex - 2, BaseIndex + 2, BaseIndex + 3)
209     Вызывает OutDilatedMesh->AppendTriangle(BaseIndex - 2, BaseIndex + 3, BaseIndex - 1)
```

<a id="sym-354997"></a>

## AddTerminalVerticesForRiverSpline

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 219 · function

```
void AddTerminalVerticesForRiverSpline(ERiverBoundaryEdge Edge,const UWaterBodyRiverComponent * Component,const UWaterSplineComponent * SplineComp,const UWaterSplineMetadata * WaterSplineMetadata,UE::Geometry::FDynamicMesh3 & OutDilatedMesh)
```

AST · строки 219–285

```
226 Объявляет — using namespace UE::Geometry;
228 Вызывает check((Component != nullptr) && (SplineComp != nullptr) && (WaterSplineMetadata != nullptr))
230 Объявляет — const float DistanceAlongSpline = (Edge == ERiverBoundaryEdge::Start) ? 0.f : SplineComp->GetSplineLength();
232 Объявляет — const FVector Tangent = SplineComp->GetTangentAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local).GetSafeNormal();
233 Объявляет — const FVector Up = SplineComp->GetUpVectorAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local).GetSafeNormal();
235 Объявляет — const FVector Normal = FVector::CrossProduct(Tangent, Up).GetSafeNormal();
236 Объявляет — const FVector Pos = SplineComp->GetLocationAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local);
238 Объявляет — const float Key = SplineComp->GetInputKeyValueAtDistanceAlongSpline(DistanceAlongSpline);
239 Объявляет — const float HalfWidth = WaterSplineMetadata->RiverWidth.Eval(Key) / 2;
241 Объявляет — const float DilationAmount = Component->ShapeDilation;
242 Объявляет — const FVector DilationOffset = Normal * DilationAmount;
243 Объявляет — FVector OutwardDistance = Normal * HalfWidth;
244 Записывает в OutwardDistance.Z значение 0.f
246 Объявляет — FVector TangentialOffset = Tangent * DilationAmount;
247 Записывает в TangentialOffset.Z значение 0.f
250 Если (Edge == ERiverBoundaryEdge::Start)
252   Обновляет TangentialOffset операцией *= с -1
255 Объявляет — const FVertexInfo BackLeft(FVector3d(Pos - OutwardDistance + TangentialOffset - DilationOffset));
256 Объявляет — const FVertexInfo Left(FVector3d(Pos - OutwardDistance + TangentialOffset));
257 Объявляет — const FVertexInfo Right(FVector3d(Pos + OutwardDistance + TangentialOffset));
258 Объявляет — const FVertexInfo BackRight(FVector3d(Pos + OutwardDistance + TangentialOffset + DilationOffset));
260 Объявляет — const int32 BaseIndex = OutDilatedMesh.GetVerticesBuffer().Num();
262 Вызывает OutDilatedMesh.AppendVertex(BackLeft)
263 Вызывает OutDilatedMesh.AppendVertex(Left)
264 Вызывает OutDilatedMesh.AppendVertex(Right)
265 Вызывает OutDilatedMesh.AppendVertex(BackRight)
268 Если (Edge == ERiverBoundaryEdge::End)
276   Вызывает OutDilatedMesh.AppendTriangle(BaseIndex - 4, BaseIndex + 0, BaseIndex + 1)
277   Вызывает OutDilatedMesh.AppendTriangle(BaseIndex - 4, BaseIndex + 1, BaseIndex - 3)
279   Вызывает OutDilatedMesh.AppendTriangle(BaseIndex - 3, BaseIndex + 1, BaseIndex + 2)
280   Вызывает OutDilatedMesh.AppendTriangle(BaseIndex - 3, BaseIndex + 2, BaseIndex - 2)
282   Вызывает OutDilatedMesh.AppendTriangle(BaseIndex - 2, BaseIndex + 2, BaseIndex + 3)
283   Вызывает OutDilatedMesh.AppendTriangle(BaseIndex - 2, BaseIndex + 3, BaseIndex - 1)
```

<a id="sym-354998"></a>

## UWaterBodyRiverComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 289 · function

```
bool UWaterBodyRiverComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh) const
```

AST · строки 289–326

```
291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateRiverMesh)
293 Объявляет — const UWaterSplineComponent* SplineComp = GetWaterSpline();
295 Вызывает check(GetWaterBodyActor())
297 Объявляет — const UWaterSplineMetadata* SplineMetadata = GetWaterBodyActor()->GetWaterSplineMetadata();
298 Если ((SplineComp == nullptr) || (SplineMetadata == nullptr) || (SplineComp->GetNumberOfSplinePoints() < 2))
300   Возвращает false
303 Объявляет — TArray<double> Distances;
304 Объявляет — TArray<FVector> Points;
305 Вызывает SplineComp->ConvertSplineToPolyLineWithDistances(ESplineCoordinateSpace::Local, FMath::Square(5.f), Points, Distances)
306 Если (Distances.Num() == 0)
308   Возвращает false
311 Если (ShapeDilation > 0.f && OutDilatedMesh)
313   Вызывает AddTerminalVerticesForRiverSpline(ERiverBoundaryEdge::Start, this, SplineComp, SplineMetadata, *OutDilatedMesh)
316 Перебор — for (double DistanceAlongSpline : Distances)
318   Вызывает AddVerticesForRiverSplineStep(DistanceAlongSpline, this, SplineComp, SplineMetadata, OutMesh, OutDilatedMesh)
321 Если (ShapeDilation > 0.f && OutDilatedMesh)
323   Вызывает AddTerminalVerticesForRiverSpline(ERiverBoundaryEdge::End, this, SplineComp, SplineMetadata, *OutDilatedMesh)
325 Возвращает true
```

<a id="sym-354999"></a>

## UWaterBodyRiverComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 328 · function

```
FBoxSphereBounds UWaterBodyRiverComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 328–343

```
330 Объявляет — FBox BoxExtent(ForceInit);
331 Перебор — for (const USplineMeshComponent* SplineMeshComponent : SplineMeshComponents)
333   Если (SplineMeshComponent != nullptr)
335     Объявляет — const FBox SplineMeshComponentBounds = SplineMeshComponent->CalcBounds(SplineMeshComponent->GetRelativeTransform()).GetBox();
336     Обновляет BoxExtent операцией += с SplineMeshComponentBounds
340 Обновляет BoxExtent.Max.Z операцией += с MaxWaveHeightOffset
341 Обновляет BoxExtent.Min.Z операцией -= с GetChannelDepth()
342 Возвращает FBoxSphereBounds(BoxExtent).TransformBy(LocalToWorld)
```

<a id="sym-355000"></a>

## UWaterBodyRiverComponent::UpdateMaterialInstances

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 345 · function

```
void UWaterBodyRiverComponent::UpdateMaterialInstances()
```

AST · строки 345–352

```
347 Вызывает CreateOrUpdateLakeTransitionMID()
348 Вызывает CreateOrUpdateOceanTransitionMID()
351 Вызывает Super::UpdateMaterialInstances()
```

