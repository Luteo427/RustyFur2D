# Записи 242001–243000

[По модулям](README.md) · [Предыдущий том](symbols-0242.md) · [Следующий том](symbols-0244.md)

<a id="sym-242001"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomSRGB

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 71 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomSRGB(const EDatasmithColorSpace & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241981)

<a id="sym-242002"></a>

## UE::DatasmithInterchange::TextureUtils::ApplyTextureElementToNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 82 · prototype

```
void UE::DatasmithInterchange::TextureUtils::ApplyTextureElementToNode(const TSharedRef<IDatasmithTextureElement> & TextureElement,UInterchangeBaseNode * BaseNode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241982)

Комментарий исходника

```
Register the properties of the TextureElement into the BaseNode's attributes.
```

<a id="sym-242003"></a>

## UInterchangeDatasmithTranslator::GetSupportedFormats

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 133 · function

```
TArray<FString> UInterchangeDatasmithTranslator::GetSupportedFormats() const
```

AST · строки 133–158

```
135 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.CAD"), false);
136 Объявляет — bool bInterchangeCADEnabled = CVar ? CVar->GetBool() : false;
138 Объявляет — const TArray<FString> DatasmithFormats = FDatasmithTranslatorManager::Get().GetSupportedFormats();
139 Объявляет — TArray<FString> Formats;
140 Вызывает Formats.Reserve(DatasmithFormats.Num() - 1)
142 Перебор — for (const FString& Format : DatasmithFormats)
144   Если (Format.Contains(TEXT("gltf")) || Format.Contains(TEXT("glb")) || Format.Contains(TEXT("fbx")))
146     Переходит к следующей итерации — continue;
149   Если (bInterchangeCADEnabled && ExcludedFormats.Contains(Format.ToLower()))
151     Переходит к следующей итерации — continue;
154   Вызывает Formats.Add(Format)
157 Возвращает Formats
```

<a id="sym-242004"></a>

## UInterchangeDatasmithTranslator::CanImportSourceData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 160 · function

```
bool UInterchangeDatasmithTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

AST · строки 160–184

```
162 Объявляет — using namespace UE::DatasmithImporter;
164 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.CAD"), false);
165 Объявляет — bool bInterchangeCADEnabled = CVar ? CVar->GetBool() : false;
167 Объявляет — const FString FilePath = InSourceData->GetFilename();
168 Объявляет — const FString FileExtension = FPaths::GetExtension(FilePath);
169 Если (FileExtension.Equals(TEXT("gltf"), ESearchCase::IgnoreCase) || FileExtension.Equals(TEXT("glb"), ESearchCase::IgnoreCase) || FileExtension.Equals(TEXT("fbx"), ESearchCase::IgnoreCase))
172   Возвращает false
175 Если (bInterchangeCADEnabled && ExcludedFormats.Contains(FileExtension.ToLower()))
177   Возвращает false
180 Объявляет — const FSourceUri FileNameUri = FSourceUri::FromFilePath(FilePath);
181 Объявляет — TSharedPtr<FExternalSource> ExternalSource = IExternalSourceModule::GetOrCreateExternalSource(FileNameUri);
183 Возвращает ExternalSource.IsValid() && ExternalSource->IsAvailable()
```

<a id="sym-242005"></a>

## UInterchangeDatasmithTranslator::Translate

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 186 · function

```
bool UInterchangeDatasmithTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

AST · строки 186–466

```
188 Объявляет — using namespace UE::DatasmithImporter;
189 Объявляет — using namespace UE::DatasmithInterchange;
192 Объявляет — FString FilePath = FPaths::ConvertRelativePathToFull(SourceData->GetFilename());
193 Записывает в FileName значение FPaths::GetCleanFilename(FilePath)
194 Объявляет — const FSourceUri FileNameUri = FSourceUri::FromFilePath(FilePath);
195 Записывает в LoadedExternalSource значение IExternalSourceModule::GetOrCreateExternalSource(FileNameUri)
197 Если (!LoadedExternalSource.IsValid() || !LoadedExternalSource->IsAvailable())
199   Возвращает false
202 Записывает в StartTime значение FPlatformTime::Cycles64()
203 Вызывает FPaths::NormalizeFilename(FilePath)
205 Объявляет — TSharedPtr<IDatasmithScene> DatasmithScene;
207 Ветка препроцессора — #ifdef NO_MONOLITHIC_BUILD
208   Объявляет — TGuardValue<bool> EnableCADCache(CADLibrary::FImportParameters::bGEnableCADCache, true);
210 Если (GetSettings())
212   Ветка препроцессора — #ifdef NO_MONOLITHIC_BUILD
213     Записывает в CADLibrary::FImportParameters::bGEnableCADCache значение true
215   Объявляет — const TSharedPtr<IDatasmithTranslator>& DatasmithTranslator = LoadedExternalSource->GetAssetTranslator();
216   Если (DatasmithTranslator)
218     Объявляет — FDatasmithTranslatorCapabilities Capabilities;
219     Вызывает DatasmithTranslator->Initialize(Capabilities)
221     Если (!Capabilities.bParallelLoadStaticMeshSupported)
223       Записывает в AsyncMode значение EAsyncExecution::TaskGraphMainThread
226     Вызывает DatasmithTranslator->SetSceneImportOptions({ CachedSettings->DatasmithOption })
227     Вызывает CachedSettings->DatasmithOption->SaveConfig()
232 Записывает в DatasmithScene значение LoadedExternalSource->TryLoad()
234 Если (!DatasmithScene.IsValid())
236   Возвращает false
243 Если (UInterchangeSourceNode* SourceNode = UInterchangeSourceNode::FindOrCreateUniqueInstance(&BaseNodeContainer))
245   Объявляет — using namespace UE::Interchange;
246   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey(), DatasmithScene->GetVendor())
247   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey(), DatasmithScene->GetProductName())
248   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey(), DatasmithScene->GetProductVersion())
254 Объявляет — const FString SceneName = DatasmithScene->GetName();
255 Объявляет — const FString StaticMeshDataNodeUid = NodeUtils::ScenePrefix + SceneName + TEXT("_AdditionalData");
257 Записывает в StaticMeshDataNode значение NewObject<UDatasmithInterchangeStaticMeshDataNode>(&BaseNodeContainer)
259 Вызывает BaseNodeContainer.SetupNode(StaticMeshDataNode.Get(), StaticMeshDataNodeUid, TEXT("StaticMesh_AdditonalData"), EInterchangeNodeContainerType::TranslatedAsset)
264 Объявляет — FDatasmithUniqueNameProvider TextureNameProvider;
266 Цикл — for (int32 TextureIndex = 0, TextureNum = DatasmithScene->GetTexturesCount(); TextureIndex < TextureNum; ++TextureIndex)
268   Если (TSharedPtr<IDatasmithTextureElement> TextureElement = DatasmithScene->GetTexture(TextureIndex))
270     Объявляет — const bool bIsIesProfile = FPaths::GetExtension(TextureElement->GetFile()).Equals(TEXT("ies"), ESearchCase::IgnoreCase);
271     Объявляет — UClass* TextureClass = bIsIesProfile ? UInterchangeTextureLightProfileNode::StaticClass() : UInterchangeTexture2DNode::StaticClass();
273     Объявляет — UInterchangeTextureNode* TextureNode = NewObject<UInterchangeTextureNode>(&BaseNodeContainer, TextureClass);
275     Объявляет — const FString TextureNodeUid = NodeUtils::TexturePrefix + TextureElement->GetName();
276     Объявляет — const FString DisplayLabel = TextureNameProvider.GenerateUniqueName(TextureElement->GetLabel());
278     Вызывает BaseNodeContainer.SetupNode(TextureNode, TextureNodeUid, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
280     Если (bIsIesProfile)
282       Вызывает TextureNode->SetPayLoadKey(TextureElement->GetFile())
284     Иначе
286       Вызывает TextureUtils::ApplyTextureElementToNode(TextureElement.ToSharedRef(), TextureNode)
287       Вызывает TextureNode->SetPayLoadKey(LexToString(TextureIndex))
295 Объявляет — FDatasmithUniqueNameProvider MaterialsNameProvider;
296 Объявляет — const TCHAR* HostName = DatasmithScene->GetHost();
298 Объявляет — TArray<TSharedPtr<IDatasmithBaseMaterialElement>> MaterialElements;
299 Вызывает MaterialElements.Reserve(DatasmithScene->GetMaterialsCount())
301 Цикл — for (int32 MaterialIndex = 0, MaterialNum = DatasmithScene->GetMaterialsCount(); MaterialIndex < MaterialNum; ++MaterialIndex)
303   Если (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = DatasmithScene->GetMaterial(MaterialIndex))
305     Вызывает MaterialElements.Add(MaterialElement)
309 Вызывает MaterialUtils::ProcessMaterialElements(MaterialElements)
311 Перебор — for (TSharedPtr<IDatasmithBaseMaterialElement>& MaterialElement : MaterialElements)
313   Если (UInterchangeBaseNode* MaterialNode = MaterialUtils::AddMaterialNode(MaterialElement, BaseNodeContainer))
315     Объявляет — const FString DisplayLabel = MaterialsNameProvider.GenerateUniqueName(MaterialNode->GetDisplayLabel());
316     Вызывает MaterialNode->SetDisplayLabel(DisplayLabel)
318     Если (MaterialElement->IsA(EDatasmithElementType::MaterialInstance))
320       Объявляет — UInterchangeMaterialInstanceNode* ReferenceMaterialNode = Cast<UInterchangeMaterialInstanceNode>(MaterialNode);
321       Если (int32 MaterialType; ReferenceMaterialNode->GetInt32Attribute(MaterialUtils::MaterialTypeAttrName, MaterialType) && EDatasmithReferenceMaterialType(MaterialType) == EDatasmithReferenceMaterialType::Custom)
323         Вызывает ReferenceMaterialNode->SetCustomParent(static_cast<IDatasmithMaterialInstanceElement&>(*MaterialElement).GetCustomMaterialPathName())
325       Иначе
327         Вызывает ReferenceMaterialNode->SetCustomParent(HostName)
336 Объявляет — FDatasmithUniqueNameProvider StaticMeshNameProvider;
337 Цикл — for (int32 MeshIndex = 0, MeshNum = DatasmithScene->GetMeshesCount(); MeshIndex < MeshNum; ++MeshIndex)
339   Если (const TSharedPtr<IDatasmithMeshElement> MeshElement = DatasmithScene->GetMesh(MeshIndex))
341     Объявляет — UInterchangeMeshNode* MeshNode = NewObject<UInterchangeMeshNode>(&BaseNodeContainer);
342     Объявляет — const FString MeshNodeUid = NodeUtils::MeshPrefix + MeshElement->GetName();
343     Объявляет — const FString DisplayLabel = StaticMeshNameProvider.GenerateUniqueName(MeshElement->GetLabel());
345     Вызывает BaseNodeContainer.SetupNode(MeshNode, MeshNodeUid, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
346     Вызывает MeshNode->SetPayLoadKey(LexToString(MeshIndex), EInterchangeMeshPayLoadType::STATIC)
347     Вызывает MeshNode->SetSkinnedMesh(false)
348     Вызывает MeshNode->SetCustomHasVertexNormal(true)
352     Объявляет — TSharedPtr<IDatasmithMaterialIDElement> GlobalMaterialID;
353     Цикл — for (int32 SlotIndex = 0, SlotCount = MeshElement->GetMaterialSlotCount(); SlotIndex < SlotCount; ++SlotIndex)
355       Если (TSharedPtr<IDatasmithMaterialIDElement> MaterialID = MeshElement->GetMaterialSlotAt(SlotIndex))
357         Если (MaterialID->GetId() == -1)
359           Записывает в GlobalMaterialID значение MaterialID
360           Выходит из ближайшего цикла или switch — break;
365     Если (GlobalMaterialID)
369       Объявляет — const FString MaterialUid = NodeUtils::MaterialPrefix + GlobalMaterialID->GetName();
370       Вызывает MeshNode->AddStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialUid)
372     Иначе
374       Цикл — for (int32 SlotIndex = 0, SlotCount = MeshElement->GetMaterialSlotCount(); SlotIndex < SlotCount; ++SlotIndex)
376         Если (const TSharedPtr<IDatasmithMaterialIDElement> MaterialID = MeshElement->GetMaterialSlotAt(SlotIndex))
378           Объявляет — const FString MaterialUid = NodeUtils::MaterialPrefix + MaterialID->GetName();
379           Если (BaseNodeContainer.GetNode(MaterialUid) != nullptr)
381             Вызывает MeshNode->SetSlotMaterialDependencyUid(*FString::FromInt(MaterialID->GetId()), MaterialUid)
393 Объявляет — UInterchangeSceneNode* SceneNode = NewObject< UInterchangeSceneNode >(&BaseNodeContainer);
394 Объявляет — const FString SceneName = DatasmithScene->GetName();
395 Объявляет — const FString SceneNodeUid = NodeUtils::ScenePrefix + SceneName;
396 Вызывает BaseNodeContainer.SetupNode(SceneNode, SceneNodeUid, DatasmithScene->GetLabel(), EInterchangeNodeContainerType::TranslatedScene)
399 Цикл — for (int32 ActorIndex = 0, ActorNum = DatasmithScene->GetActorsCount(); ActorIndex < ActorNum; ++ActorIndex)
401   Если (const TSharedPtr<IDatasmithActorElement> ActorElement = DatasmithScene->GetActor(ActorIndex))
403     Вызывает HandleDatasmithActor(BaseNodeContainer, ActorElement.ToSharedRef(), SceneNode)
410 Объявляет — const int32 SequencesCount = DatasmithScene->GetLevelSequencesCount();
412 Объявляет — TArray<TSharedPtr<IDatasmithLevelSequenceElement>> LevelSequences;
413 Вызывает LevelSequences.Reserve(SequencesCount)
416 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < SequencesCount; ++SequenceIndex)
418   Объявляет — TSharedPtr<IDatasmithLevelSequenceElement> SequenceElement = DatasmithScene->GetLevelSequence(SequenceIndex);
419   Если (!SequenceElement)
421     Переходит к следующей итерации — continue;
424   Объявляет — FDatasmithLevelSequencePayload LevelSequencePayload;
425   Вызывает LoadedExternalSource->GetAssetTranslator()->LoadLevelSequence(SequenceElement.ToSharedRef(), LevelSequencePayload)
427   Если (SequenceElement->GetAnimationsCount() > 0)
429     Вызывает LevelSequences.Add(SequenceElement)
433 Вызывает AnimUtils::TranslateLevelSequences(LevelSequences, BaseNodeContainer, AnimationPayLoadMapping)
438 Если (!FApp::IsGame())
440   Объявляет — const int32 LevelVariantSetCount = DatasmithScene->GetLevelVariantSetsCount();
442   Объявляет — TArray<TSharedPtr<IDatasmithLevelVariantSetsElement>> LevelVariantSets;
443   Вызывает LevelVariantSets.Reserve(LevelVariantSetCount)
446   Цикл — for (int32 LevelVariantSetIndex = 0; LevelVariantSetIndex < LevelVariantSetCount; ++LevelVariantSetIndex)
448     Объявляет — TSharedPtr<IDatasmithLevelVariantSetsElement> LevelVariantSetElement = DatasmithScene->GetLevelVariantSets(LevelVariantSetIndex);
449     Если (LevelVariantSetElement)
451       Вызывает LevelVariantSets.Add(LevelVariantSetElement)
455   Вызывает VariantSetUtils::TranslateLevelVariantSets(LevelVariantSets, BaseNodeContainer)
459 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
461 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
462 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
463 Вызывает UE_LOGF(LogInterchangeDatasmith, Log, "Translation of %ls in[%d min %.3f s]", *FileName, ElapsedMin, ElapsedSeconds)
465 Возвращает true
```

<a id="sym-242006"></a>

## UInterchangeDatasmithTranslator::HandleDatasmithActor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 468 · function

```
void UInterchangeDatasmithTranslator::HandleDatasmithActor(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithActorElement> & ActorElement,const UInterchangeSceneNode * ParentNode) const
```

AST · строки 468–556

```
470 Объявляет — using namespace UE::DatasmithInterchange;
471 Объявляет — const FString NodeName = ActorElement->GetName();
472 Объявляет — const FString ParentNodeUid = ParentNode->GetUniqueID();
473 Объявляет — const FString NodeUid = NodeUtils::GetActorUid(*NodeName);
475 Объявляет — UInterchangeSceneNode* InterchangeSceneNode = NewObject<UInterchangeSceneNode>(&BaseNodeContainer);
476 Вызывает BaseNodeContainer.SetupNode(InterchangeSceneNode, NodeUid, ActorElement->GetLabel(), EInterchangeNodeContainerType::TranslatedScene, ParentNodeUid)
477 Вызывает InterchangeSceneNode->SetAssetName(NodeName)
479 Объявляет — const FTransform ActorTransform = ActorElement->GetRelativeTransform();
480 Вызывает InterchangeSceneNode->SetCustomLocalTransform(&BaseNodeContainer, ActorElement->GetRelativeTransform())
483 Если (ActorElement->IsA(EDatasmithElementType::StaticMeshActor))
485   Объявляет — TSharedRef<IDatasmithMeshActorElement> MeshActor = StaticCastSharedRef<IDatasmithMeshActorElement>(ActorElement);
487   Объявляет — const FString MeshUid = NodeUtils::MeshPrefix + MeshActor->GetStaticMeshPathName();
488   Вызывает InterchangeSceneNode->SetCustomAssetInstanceUid(MeshUid)
490   Объявляет — TSharedPtr<IDatasmithMaterialIDElement> GlobalMaterialID;
491   Цикл — for (int32 OverrideIndex = 0, OverrideCount = MeshActor->GetMaterialOverridesCount(); OverrideIndex < OverrideCount; ++OverrideIndex)
493     Если (const TSharedPtr<IDatasmithMaterialIDElement> MaterialID = MeshActor->GetMaterialOverride(OverrideIndex))
495       Если (MaterialID->GetId() == -1)
497         Записывает в GlobalMaterialID значение MaterialID
498         Выходит из ближайшего цикла или switch — break;
503   Если (GlobalMaterialID)
507     Объявляет — const FString MaterialUid = NodeUtils::MaterialPrefix + GlobalMaterialID->GetName();
508     Вызывает InterchangeSceneNode->AddStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialUid)
510   Иначе
512     Цикл — for (int32 OverrideIndex = 0, OverrideCount = MeshActor->GetMaterialOverridesCount(); OverrideIndex < OverrideCount; ++OverrideIndex)
514       Если (const TSharedPtr<IDatasmithMaterialIDElement> MaterialID = MeshActor->GetMaterialOverride(OverrideIndex))
516         Объявляет — const FString MaterialUid = NodeUtils::MaterialPrefix + FDatasmithUtils::SanitizeObjectName(MaterialID->GetName());
517         Если (BaseNodeContainer.GetNode(MaterialUid) != nullptr)
519           Вызывает InterchangeSceneNode->SetSlotMaterialDependencyUid(*FString::FromInt(MaterialID->GetId()), MaterialUid)
525 Иначе
525   Если (ActorElement->IsA(EDatasmithElementType::Camera))
527     Объявляет — TSharedRef<IDatasmithCameraActorElement> CameraActor = StaticCastSharedRef<IDatasmithCameraActorElement>(ActorElement);
530     Объявляет — UInterchangePhysicalCameraNode* CameraNode = AddCameraNode(BaseNodeContainer, CameraActor);
531     Вызывает InterchangeSceneNode->SetCustomAssetInstanceUid(CameraNode->GetUniqueID())
533   Иначе
533     Если (ActorElement->IsA(EDatasmithElementType::Light))
535       Объявляет — TSharedRef<IDatasmithLightActorElement> LightActor = StaticCastSharedRef<IDatasmithLightActorElement>(ActorElement);
538       Объявляет — UInterchangeBaseLightNode* LightNode = AddLightNode(BaseNodeContainer, LightActor);
539       Вызывает InterchangeSceneNode->SetCustomAssetInstanceUid(LightNode->GetUniqueID())
541     Иначе
541       Если (ActorElement->IsA(EDatasmithElementType::Decal))
543         Объявляет — TSharedRef<IDatasmithDecalActorElement> DecalActor = StaticCastSharedRef<IDatasmithDecalActorElement>(ActorElement);
545         Объявляет — UInterchangeDecalNode* DecalNode= AddDecalNode(BaseNodeContainer, DecalActor);
546         Вызывает InterchangeSceneNode->SetCustomAssetInstanceUid(DecalNode->GetUniqueID())
549 Цикл — for (int32 ChildIndex = 0, ChildrenCount = ActorElement->GetChildrenCount(); ChildIndex < ChildrenCount; ++ChildIndex)
551   Если (const TSharedPtr<IDatasmithActorElement> ChildActorElement = ActorElement->GetChild(ChildIndex))
553     Вызывает HandleDatasmithActor(BaseNodeContainer, ChildActorElement.ToSharedRef(), InterchangeSceneNode)
```

<a id="sym-242007"></a>

## UInterchangeDatasmithTranslator::AddCameraNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 558 · function

```
UInterchangePhysicalCameraNode * UInterchangeDatasmithTranslator::AddCameraNode(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithCameraActorElement> & CameraActor) const
```

AST · строки 558–581

```
560 Объявляет — using namespace UE::DatasmithInterchange;
562 Объявляет — UInterchangePhysicalCameraNode* CameraNode = NewObject<UInterchangePhysicalCameraNode>(&BaseNodeContainer);
563 Объявляет — const FString CameraUid = NodeUtils::CameraPrefix + CameraActor->GetName();
564 Вызывает BaseNodeContainer.SetupNode(CameraNode, CameraUid, CameraActor->GetLabel(), EInterchangeNodeContainerType::TranslatedAsset)
566 Вызывает CameraNode->SetCustomFocalLength(CameraActor->GetFocalLength())
567 Вызывает CameraNode->SetCustomSensorWidth(CameraActor->GetSensorWidth())
568 Объявляет — const float SensorHeight = CameraActor->GetSensorWidth() / CameraActor->GetSensorAspectRatio();
569 Вызывает CameraNode->SetCustomSensorHeight(SensorHeight)
580 Возвращает CameraNode
```

<a id="sym-242008"></a>

## UInterchangeDatasmithTranslator::AddLightNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 583 · function

```
UInterchangeBaseLightNode * UInterchangeDatasmithTranslator::AddLightNode(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithLightActorElement> & LightActor) const
```

AST · строки 583–655

```
585 Объявляет — using namespace UE::DatasmithInterchange;
587 Операция — using FDatasmithLightUnits = std::underlying_type_t<EDatasmithLightUnits>;
588 Операция — using FInterchangeLightUnits = std::underlying_type_t<EInterchangeLightUnits>;
589 Операция — using FCommonLightUnits = std::common_type_t<FDatasmithLightUnits, FInterchangeLightUnits>;
591 Операция — static_assert(FCommonLightUnits(EInterchangeLightUnits::Unitless) == FCommonLightUnits(EDatasmithLightUnits::Unitless), "EDatasmithLightUnits::Unitless differs from EInterchangeLightUnits::Unitless");
592 Операция — static_assert(FCommonLightUnits(EInterchangeLightUnits::Lumens) == FCommonLightUnits(EDatasmithLightUnits::Lumens), "EDatasmithLightUnits::Lumens differs from EInterchangeLightUnits::Lumens");
593 Операция — static_assert(FCommonLightUnits(EInterchangeLightUnits::Candelas) == FCommonLightUnits(EDatasmithLightUnits::Candelas), "EDatasmithLightUnits::Candelas differs from EInterchangeLightUnits::Candelas");
594 Операция — static_assert(FCommonLightUnits(EInterchangeLightUnits::EV) == FCommonLightUnits(EDatasmithLightUnits::EV), "EDatasmithLightUnits::EV differs from EInterchangeLightUnits::EV");
597 Объявляет — UInterchangeBaseLightNode* LightNode = nullptr;
598 Если (LightActor->IsA(EDatasmithElementType::AreaLight))
600   Объявляет — const TSharedRef<IDatasmithAreaLightElement> AreaLightElement = StaticCastSharedRef<IDatasmithAreaLightElement>(LightActor);
601   Объявляет — UInterchangeDatasmithAreaLightNode* AreaLightNode = NewObject<UInterchangeDatasmithAreaLightNode>(&BaseNodeContainer);
603   Объявляет — const FString LightUid = NodeUtils::LightPrefix + LightActor->GetName();
604   Вызывает BaseNodeContainer.SetupNode(AreaLightNode, LightUid, LightActor->GetLabel(), EInterchangeNodeContainerType::TranslatedAsset)
606   Вызывает AreaLightNode->SetCustomLightType(static_cast<EDatasmithAreaLightActorType>(AreaLightElement->GetLightType()))
607   Вызывает AreaLightNode->SetCustomLightShape(static_cast<EDatasmithAreaLightActorShape>(AreaLightElement->GetLightShape()))
608   Вызывает AreaLightNode->SetCustomDimensions(FVector2D(AreaLightElement->GetLength(), AreaLightElement->GetWidth()))
609   Вызывает AreaLightNode->SetCustomIntensity(AreaLightElement->GetIntensity())
610   Вызывает AreaLightNode->SetCustomIntensityUnits(static_cast<EInterchangeLightUnits>(AreaLightElement->GetIntensityUnits()))
611   Вызывает AreaLightNode->SetCustomColor(AreaLightElement->GetColor())
612   Если (AreaLightElement->GetUseTemperature())
614     Вызывает AreaLightNode->SetCustomTemperature(AreaLightElement->GetTemperature())
617   Вызывает AreaLightNode->SetCustomSourceRadius(AreaLightElement->GetSourceRadius())
618   Вызывает AreaLightNode->SetCustomSourceLength(AreaLightElement->GetSourceLength())
619   Вызывает AreaLightNode->SetCustomAttenuationRadius(AreaLightElement->GetAttenuationRadius())
620   Вызывает AreaLightNode->SetCustomSpotlightInnerAngle(AreaLightElement->GetInnerConeAngle())
621   Вызывает AreaLightNode->SetCustomSpotlightOuterAngle(AreaLightElement->GetOuterConeAngle())
623   Записывает в LightNode значение AreaLightNode
624   Возвращает LightNode
626 Иначе
626   Если (LightActor->IsA(EDatasmithElementType::SpotLight))
628     Записывает в LightNode значение NewObject<UInterchangeSpotLightNode>(&BaseNodeContainer)
630   Иначе
630     Если (LightActor->IsA(EDatasmithElementType::LightmassPortal))
633       Записывает в LightNode значение NewObject<UInterchangeRectLightNode>(&BaseNodeContainer)
635     Иначе
635       Если (LightActor->IsA(EDatasmithElementType::PointLight))
637         Записывает в LightNode значение NewObject<UInterchangePointLightNode>(&BaseNodeContainer)
639       Иначе
639         Если (LightActor->IsA(EDatasmithElementType::DirectionalLight))
641           Записывает в LightNode значение NewObject<UInterchangeDirectionalLightNode>(&BaseNodeContainer)
643         Иначе
645           Вызывает ensure(false)
646           Записывает в LightNode значение NewObject<UInterchangeLightNode>(&BaseNodeContainer)
649 Вызывает ProcessIesProfile(BaseNodeContainer, *LightActor, Cast<UInterchangeLightNode>(LightNode))
651 Объявляет — const FString LightUid = NodeUtils::LightPrefix + LightActor->GetName();
652 Вызывает BaseNodeContainer.SetupNode(LightNode, LightUid, LightActor->GetLabel(), EInterchangeNodeContainerType::TranslatedAsset)
654 Возвращает LightNode
```

<a id="sym-242009"></a>

## UInterchangeDatasmithTranslator::ProcessIesProfile

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 657 · function

```
void UInterchangeDatasmithTranslator::ProcessIesProfile(UInterchangeBaseNodeContainer & BaseNodeContainer,const IDatasmithLightActorElement & LightElement,UInterchangeLightNode * LightNode) const
```

AST · строки 657–703

```
659 Объявляет — using namespace UE::DatasmithImporter;
660 Объявляет — using namespace UE::DatasmithInterchange;
662 Если (!LightNode || !LightElement.GetUseIes())
664   Завершает вызов без значения
667 Объявляет — bool bUpdateLightNode = false;
669 Объявляет — FString ProfileNodeUid = NodeUtils::TexturePrefix + LightElement.GetName() + TEXT("_IES");
670 Объявляет — const FString DisplayLabel = FString(LightElement.GetName()) + TEXT("_IES");
672 Если (FPaths::FileExists(LightElement.GetIesTexturePathName()))
674   Объявляет — UInterchangeTextureNode* TextureNode = NewObject<UInterchangeTextureLightProfileNode>(&BaseNodeContainer);
675   Вызывает BaseNodeContainer.SetupNode(TextureNode, ProfileNodeUid, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
676   Записывает в bUpdateLightNode значение true
678 Иначе
678   Если (FSoftObjectPath(LightElement.GetIesTexturePathName()).IsValid())
680     Объявляет — FString IESFactoryTextureId = UInterchangeFactoryBaseNode::BuildFactoryNodeUid(ProfileNodeUid);
681     Объявляет — UInterchangeTextureLightProfileFactoryNode* FactoryNode = NewObject<UInterchangeTextureLightProfileFactoryNode>(&BaseNodeContainer);
682     Вызывает BaseNodeContainer.SetupNode(FactoryNode, IESFactoryTextureId, DisplayLabel, EInterchangeNodeContainerType::FactoryData)
683     Вызывает FactoryNode->SetCustomReferenceObject(FSoftObjectPath(LightElement.GetIesTexturePathName()))
684     Записывает в bUpdateLightNode значение true
686   Иначе
688     Объявляет — const FString TextureNodeUid = NodeUtils::TexturePrefix + FDatasmithUtils::SanitizeObjectName(LightElement.GetIesTexturePathName());
689     Если (BaseNodeContainer.GetNode(TextureNodeUid))
691       Записывает в ProfileNodeUid значение TextureNodeUid
692       Записывает в bUpdateLightNode значение true
696 Если (bUpdateLightNode)
698   Вызывает LightNode->SetCustomIESTexture(ProfileNodeUid)
699   Вызывает LightNode->SetCustomUseIESBrightness(LightElement.GetUseIesBrightness())
700   Вызывает LightNode->SetCustomIESBrightnessScale(LightElement.GetIesBrightnessScale())
701   Вызывает LightNode->SetCustomRotation(LightElement.GetIesRotation().Rotator())
```

<a id="sym-242010"></a>

## UInterchangeDatasmithTranslator::AddDecalNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 705 · function

```
UInterchangeDecalNode * UInterchangeDatasmithTranslator::AddDecalNode(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithDecalActorElement> & DecalActor) const
```

AST · строки 705–728

```
707 Объявляет — using namespace UE::DatasmithInterchange;
709 Объявляет — UInterchangeDecalNode* DecalNode = NewObject<UInterchangeDecalNode>(&BaseNodeContainer);
710 Объявляет — const FString DecalUid = NodeUtils::DecalPrefix + DecalActor->GetName();
711 Вызывает BaseNodeContainer.SetupNode(DecalNode, DecalUid, DecalActor->GetLabel(), EInterchangeNodeContainerType::TranslatedAsset)
713 Вызывает DecalNode->SetCustomSortOrder(DecalActor->GetSortOrder())
714 Вызывает DecalNode->SetCustomDecalSize(DecalActor->GetDimensions())
716 Объявляет — FString DecalMaterialPathName = DecalActor->GetDecalMaterialPathName();
717 Если (!FPackageName::IsValidObjectPath(DecalActor->GetDecalMaterialPathName()))
719   Объявляет — const FString DecalMaterialUid = NodeUtils::DecalMaterialPrefix + DecalActor->GetDecalMaterialPathName();
720   Если (BaseNodeContainer.IsNodeUidValid(DecalMaterialUid))
722     Записывает в DecalMaterialPathName значение DecalMaterialUid
725 Вызывает DecalNode->SetCustomDecalMaterialPathName(DecalMaterialPathName)
727 Возвращает DecalNode
```

<a id="sym-242011"></a>

## UInterchangeDatasmithTranslator::GetTexturePayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 730 · function

```
TOptional<UE::Interchange::FImportImage> UInterchangeDatasmithTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

AST · строки 730–762

```
732 Если (!LoadedExternalSource || !LoadedExternalSource->GetDatasmithScene())
734   Возвращает TOptional<UE::Interchange::FImportImage>()
737 Объявляет — int32 TextureIndex = 0;
738 Вызывает LexFromString(TextureIndex, *PayloadKey)
739 Объявляет — TSharedPtr<IDatasmithScene> DatasmithScene = LoadedExternalSource->GetDatasmithScene();
740 Если (TextureIndex < 0 || TextureIndex >= DatasmithScene->GetTexturesCount())
742   Возвращает TOptional<UE::Interchange::FImportImage>()
745 Объявляет — TSharedPtr<IDatasmithTextureElement> TextureElement = DatasmithScene->GetTexture(TextureIndex);
746 Если (!TextureElement.IsValid())
748   Возвращает TOptional<UE::Interchange::FImportImage>()
751 Объявляет — UE::Interchange::Private::FScopedTranslator ScopedTranslator(TextureElement->GetFile(), Results, AnalyticsHandler);
752 Объявляет — const IInterchangeTexturePayloadInterface* TextureTranslator = ScopedTranslator.GetPayLoadInterface< IInterchangeTexturePayloadInterface >();
754 Если (!ensure(TextureTranslator))
756   Возвращает TOptional<UE::Interchange::FImportImage>()
759 Записывает в AlternateTexturePath значение TextureElement->GetFile()
761 Возвращает TextureTranslator->GetTexturePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-242012"></a>

## UInterchangeDatasmithTranslator::GetLightProfilePayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 764 · function

```
TOptional<UE::Interchange::FImportLightProfile> UInterchangeDatasmithTranslator::GetLightProfilePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

AST · строки 764–784

```
766 Если (!LoadedExternalSource || !LoadedExternalSource->GetDatasmithScene())
768   Возвращает TOptional<UE::Interchange::FImportLightProfile>()
771 Объявляет — UInterchangeSourceData* PayloadSourceData = UInterchangeManager::GetInterchangeManager().CreateSourceData(PayloadKey);
772 Объявляет — UE::Interchange::Private::FScopedTranslator ScopedTranslator(PayloadKey, Results, AnalyticsHandler);
773 Объявляет — const IInterchangeTextureLightProfilePayloadInterface* TextureTranslator = ScopedTranslator.GetPayLoadInterface< IInterchangeTextureLightProfilePayloadInterface >();
774 Если (!ensure(TextureTranslator))
776   Возвращает TOptional<UE::Interchange::FImportLightProfile>()
779 Записывает в AlternateTexturePath значение PayloadKey
781 Записывает в AlternateTexturePath значение PayloadKey
783 Возвращает TextureTranslator->GetLightProfilePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-242013"></a>

## UInterchangeDatasmithTranslator::GetMeshPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 786 · function

```
TOptional<UE::Interchange::FMeshPayloadData> UInterchangeDatasmithTranslator::GetMeshPayloadData(const FInterchangeMeshPayLoadKey & PayLoadKey,const UE::Interchange::FAttributeStorage & PayloadAttributes) const
```

AST · строки 786–823

```
788 Объявляет — using namespace UE::DatasmithInterchange;
789 Объявляет — using namespace UE::Interchange;
790 Объявляет — FTransform MeshGlobalTransform;
791 Вызывает PayloadAttributes.GetAttribute(UE::Interchange::FAttributeKey{ MeshPayload::Attributes::MeshGlobalTransform }, MeshGlobalTransform)
793 Объявляет — TOptional<UE::Interchange::FMeshPayloadData> EmptyPayload = TOptional<UE::Interchange::FMeshPayloadData>();
795 Если (!LoadedExternalSource || !LoadedExternalSource->GetDatasmithScene())
797   Возвращает EmptyPayload
800 Объявляет — int32 MeshIndex = 0;
801 Вызывает LexFromString(MeshIndex, *PayLoadKey.UniqueId)
802 Объявляет — TSharedPtr<IDatasmithScene> DatasmithScene = LoadedExternalSource->GetDatasmithScene();
803 Если (MeshIndex < 0 || MeshIndex >= DatasmithScene->GetMeshesCount())
805   Возвращает EmptyPayload
808 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = DatasmithScene->GetMesh(MeshIndex);
809 Если (!MeshElement.IsValid())
811   Возвращает EmptyPayload
814 Объявляет — UE::Interchange::FMeshPayloadData StaticMeshPayloadData;
815 Если (GetMeshDescription(MeshElement, MeshGlobalTransform, StaticMeshPayloadData))
817   Объявляет — TOptional<UE::Interchange::FMeshPayloadData> Payload;
818   Записывает в Payload значение MoveTemp(StaticMeshPayloadData)
819   Возвращает Payload
822 Возвращает EmptyPayload
```

<a id="sym-242014"></a>

## UInterchangeDatasmithTranslator::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 825 · function

```
TOptional<UE::Interchange::FAnimationPayloadData> UInterchangeDatasmithTranslator::GetAnimationPayloadData(const UE::Interchange::FAnimationPayloadQuery & PayloadQuery) const
```

AST · строки 825–858

```
827 Объявляет — TOptional<UE::Interchange::FAnimationPayloadData> Result;
829 Если (!LoadedExternalSource || !LoadedExternalSource->GetDatasmithScene())
831   Возвращает Result
834 Объявляет — TSharedPtr<IDatasmithBaseAnimationElement> AnimationElement;
835 Объявляет — float FrameRate = 0.f;
836 Если (UE::DatasmithInterchange::AnimUtils::FAnimationPayloadDesc* PayloadDescPtr = AnimationPayLoadMapping.Find(PayloadQuery.PayloadKey.UniqueId))
838   Записывает в AnimationElement значение PayloadDescPtr->Value
839   Если (!ensure(AnimationElement))
842     Возвращает Result
845   Записывает в FrameRate значение PayloadDescPtr->Key
848 Если (PayloadQuery.PayloadKey.Type != EInterchangeAnimationPayLoadType::NONE)
850   Объявляет — UE::Interchange::FAnimationPayloadData TransformPayloadData(PayloadQuery.SceneNodeUniqueID, PayloadQuery.PayloadKey);
851   Если (UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(*AnimationElement, FrameRate, PayloadQuery.PayloadKey.Type, TransformPayloadData))
853     Записывает в Result значение MoveTemp(TransformPayloadData)
857 Возвращает Result
```

<a id="sym-242015"></a>

## UInterchangeDatasmithTranslator::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 860 · function

```
TArray<UE::Interchange::FAnimationPayloadData> UInterchangeDatasmithTranslator::GetAnimationPayloadData(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries) const
```

AST · строки 860–905

```
862 Объявляет — TArray<TOptional<UE::Interchange::FAnimationPayloadData>> AnimationPayloadOptionals;
863 Объявляет — int32 PayloadCount = PayloadQueries.Num();
864 Вызывает AnimationPayloadOptionals.AddDefaulted(PayloadCount)
866 Объявляет — const int32 BatchSize = 5;
867 Если (PayloadQueries.Num() > BatchSize)
869   Объявляет — const int32 NumBatches = (PayloadCount / BatchSize) + 1;
870   Вызывает ParallelFor(NumBatches, [&](int32 BatchIndex) { int32 PayloadIndexOffset = BatchIndex * BatchSize; for (int32 PayloadIndex = PayloadIndexOffset; PayloadIndex < PayloadIndexOffset + BatchSize; ++PayloadIndex) { if (PayloadQueries.IsValidIndex(PayloadIndex)) { AnimationPayloadOptionals[PayloadIndex] = GetAnimationPayloadData(PayloadQueries[PayloadIndex]); } } }, EParallelForFlags::BackgroundPriority)
882 Иначе
884   Цикл — for (int32 PayloadIndex = 0; PayloadIndex < PayloadCount; ++PayloadIndex)
886     Если (PayloadQueries.IsValidIndex(PayloadIndex))
888       Записывает в AnimationPayloadOptionals[PayloadIndex] значение GetAnimationPayloadData(PayloadQueries[PayloadIndex])
894 Объявляет — TArray<UE::Interchange::FAnimationPayloadData> AnimationPayloads;
895 Перебор — for (TOptional<UE::Interchange::FAnimationPayloadData>& OptionalPayloadData : AnimationPayloadOptionals)
897   Если (!OptionalPayloadData.IsSet())
899     Переходит к следующей итерации — continue;
901   Вызывает AnimationPayloads.Add(OptionalPayloadData.GetValue())
904 Возвращает AnimationPayloads
```

<a id="sym-242016"></a>

## UInterchangeDatasmithTranslator::GetAnimationPayloadData::__anond9406e5b0102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 871 · function

```
UInterchangeDatasmithTranslator::GetAnimationPayloadData::__anond9406e5b0102(int32 BatchIndex)
```

Лямбда AST · строки 871–880

```
870 Захват лямбды — [&]
872 Объявляет — int32 PayloadIndexOffset = BatchIndex * BatchSize;
873 Цикл — for (int32 PayloadIndex = PayloadIndexOffset; PayloadIndex < PayloadIndexOffset + BatchSize; ++PayloadIndex)
875   Если (PayloadQueries.IsValidIndex(PayloadIndex))
877     Записывает в AnimationPayloadOptionals[PayloadIndex] значение GetAnimationPayloadData(PayloadQueries[PayloadIndex])
```

<a id="sym-242017"></a>

## UInterchangeDatasmithTranslator::GetVariantSetPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 907 · function

```
TOptional<UE::Interchange::FVariantSetPayloadData> UInterchangeDatasmithTranslator::GetVariantSetPayloadData(const FString & PayloadKey) const
```

AST · строки 907–950

```
909 Объявляет — using namespace UE::Interchange;
910 Объявляет — using namespace UE::DatasmithInterchange;
912 Объявляет — TOptional<FVariantSetPayloadData> Result;
914 Если (!LoadedExternalSource || !LoadedExternalSource->GetDatasmithScene())
916   Возвращает Result
919 Объявляет — TSharedPtr<IDatasmithScene> DatasmithScene = LoadedExternalSource->GetDatasmithScene();
921 Объявляет — TArray<FString> PayloadTokens;
924 Если (2 != PayloadKey.ParseIntoArray(PayloadTokens, TEXT(";")))
927   Возвращает Result
930 Объявляет — int32 LevelVariantSetIndex = FCString::Atoi(*PayloadTokens[0]);
931 Объявляет — int32 VariantSetIndex = FCString::Atoi(*PayloadTokens[1]);
933 Объявляет — TSharedPtr<IDatasmithLevelVariantSetsElement> LevelVariantSetElement = DatasmithScene->GetLevelVariantSets(LevelVariantSetIndex);
934 Если (ensure(LevelVariantSetElement))
936   Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSet = LevelVariantSetElement->GetVariantSet(VariantSetIndex);
937   Если (ensure(VariantSet) && VariantSet->GetVariantsCount() > 0)
939     Объявляет — TSharedPtr<TPromise<TOptional<FVariantSetPayloadData>>> Promise = MakeShared<TPromise<TOptional<FVariantSetPayloadData>>>();
940     Объявляет — FVariantSetPayloadData PayloadData;
941     Если (VariantSetUtils::GetVariantSetPayloadData(*VariantSet, PayloadData))
943       Записывает в Result значение MoveTemp(PayloadData)
944       Возвращает Result
949 Возвращает Result
```

<a id="sym-242018"></a>

## UInterchangeDatasmithTranslator::ImportFinish

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 952 · function

```
void UInterchangeDatasmithTranslator::ImportFinish()
```

AST · строки 952–974

```
954 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
956 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
957 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
959 Вызывает UE_LOGF(LogInterchangeDatasmith, Log, "Imported %ls in [%d min %.3f s]", *FileName, ElapsedMin, ElapsedSeconds)
962 Вызывает StaticMeshDataNode->AdditionalDataMap.Reset()
963 Записывает в StaticMeshDataNode значение nullptr
965 Если (LoadedExternalSource.IsValid())
967   Объявляет — const TSharedPtr<IDatasmithTranslator>& DatasmithTranslator = LoadedExternalSource->GetAssetTranslator();
968   Если (DatasmithTranslator)
970     Вызывает DatasmithTranslator->UnloadScene()
```

<a id="sym-242019"></a>

## UInterchangeDatasmithTranslator::GetSettings

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 977 · function

```
UInterchangeTranslatorSettings * UInterchangeDatasmithTranslator::GetSettings() const
```

AST · строки 977–1017

```
979 Объявляет — using namespace UE::DatasmithImporter;
980 Объявляет — using namespace UE::DatasmithInterchange;
982 Если (!CachedSettings)
984   Если (!LoadedExternalSource.IsValid())
986     Объявляет — FString FilePath = FPaths::ConvertRelativePathToFull(SourceData->GetFilename());
987     Записывает в FileName значение FPaths::GetCleanFilename(FilePath)
988     Объявляет — const FSourceUri FileNameUri = FSourceUri::FromFilePath(FilePath);
989     Записывает в LoadedExternalSource значение IExternalSourceModule::GetOrCreateExternalSource(FileNameUri)
992   Если (!LoadedExternalSource.IsValid() || !LoadedExternalSource->IsAvailable())
994     Возвращает nullptr
997   Объявляет — TArray<TObjectPtr<UDatasmithOptionsBase>> DatasmithOptions;
998   Объявляет — const TSharedPtr<IDatasmithTranslator>& DatasmithTranslator = LoadedExternalSource->GetAssetTranslator();
999   Вызывает DatasmithTranslator->GetSceneImportOptions(DatasmithOptions)
1000   Если (DatasmithOptions.Num() == 0)
1002     Возвращает nullptr
1005   Записывает в CachedSettings значение DuplicateObject<UInterchangeDatasmithTranslatorSettings>(UInterchangeDatasmithTranslatorSettings::StaticClass()->GetDefaultObject<UInterchangeDatasmithTranslatorSettings>(), GetTransientPackage())
1006   Вызывает CachedSettings->SetFlags(RF_Standalone)
1007   Вызывает CachedSettings->ClearFlags(RF_ArchetypeObject)
1008   Вызывает CachedSettings->ClearInternalFlags(EInternalObjectFlags::Async)
1011   Записывает в CachedSettings->DatasmithOption значение DatasmithOptions[0]
1013   Вызывает CachedSettings->DatasmithOption->LoadConfig()
1016 Возвращает CachedSettings
```

<a id="sym-242020"></a>

## UInterchangeDatasmithTranslator::SetSettings

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 1019 · function

```
void UInterchangeDatasmithTranslator::SetSettings(const UInterchangeTranslatorSettings * InterchangeTranslatorSettings)
```

AST · строки 1019–1053

```
1021 Объявляет — using namespace UE::DatasmithImporter;
1023 Если (CachedSettings)
1025   Вызывает CachedSettings->ClearFlags(RF_Standalone)
1026   Вызывает CachedSettings->ClearInternalFlags(EInternalObjectFlags::Async)
1027   Записывает в CachedSettings значение nullptr
1029 Если (InterchangeTranslatorSettings)
1031   Записывает в CachedSettings значение DuplicateObject<UInterchangeDatasmithTranslatorSettings>(Cast<UInterchangeDatasmithTranslatorSettings>(InterchangeTranslatorSettings), GetTransientPackage())
1032   Вызывает CachedSettings->ClearInternalFlags(EInternalObjectFlags::Async)
1033   Вызывает CachedSettings->SetFlags(RF_Standalone)
1035   Вызывает CachedSettings->SaveConfig()
1037   Вызывает CachedSettings->DatasmithOption->SaveConfig()
1039   Если (!LoadedExternalSource.IsValid())
1041     Объявляет — FString FilePath = FPaths::ConvertRelativePathToFull(SourceData->GetFilename());
1042     Записывает в FileName значение FPaths::GetCleanFilename(FilePath)
1043     Объявляет — const FSourceUri FileNameUri = FSourceUri::FromFilePath(FilePath);
1044     Записывает в LoadedExternalSource значение IExternalSourceModule::GetOrCreateExternalSource(FileNameUri)
1047   Если (LoadedExternalSource.IsValid() && LoadedExternalSource->IsAvailable())
1049     Объявляет — const TSharedPtr<IDatasmithTranslator>& DatasmithTranslator = LoadedExternalSource->GetAssetTranslator();
1050     Вызывает DatasmithTranslator->SetSceneImportOptions({ CachedSettings->DatasmithOption })
```

<a id="sym-242021"></a>

## UInterchangeDatasmithTranslator::GetMeshDescription

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.cpp, строка 1055 · function

```
bool UInterchangeDatasmithTranslator::GetMeshDescription(const TSharedPtr<IDatasmithMeshElement> & MeshElement,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & PayloadData) const
```

AST · строки 1055–1101

```
1057 Объявляет — using namespace UE::DatasmithInterchange;
1059 Объявляет — FDatasmithMeshElementPayload DatasmithMeshPayload;
1060 Если (!LoadedExternalSource->GetAssetTranslator()->LoadStaticMesh(MeshElement.ToSharedRef(), DatasmithMeshPayload))
1062   Объявляет — UInterchangeResultError_Generic* ErrorResult = AddMessage<UInterchangeResultError_Generic>();
1063   Записывает в ErrorResult->SourceAssetName значение SourceData ? SourceData->GetFilename() : FString()
1064   Записывает в ErrorResult->Text значение FText::Format(LOCTEXT("GetMeshPayloadData_LoadStaticMeshFail", "Failed to load mesh description for mesh element {0}."), FText::FromString(MeshElement->GetName()))
1065   Возвращает false
1068 Если (DatasmithMeshPayload.LodMeshes.Num() > 0)
1070   Ветка препроцессора — #ifdef NO_MONOLITHIC_BUILD
1071     Перебор — for (UDatasmithAdditionalData* AdditionalData : DatasmithMeshPayload.AdditionalData)
1073       Если (UDatasmithParametricSurfaceData* ParametricSurfaceData = Cast<UDatasmithParametricSurfaceData>(AdditionalData))
1075         Объявляет — FWriteScopeLock ReconnectionScopeLock(StaticMeshDataNodeLock);
1077         Объявляет — const FString MeshNodeUid = NodeUtils::MeshPrefix + MeshElement->GetName();
1078         Вызывает StaticMeshDataNode->AdditionalDataMap.Add(MeshNodeUid, ParametricSurfaceData)
1079         Выходит из ближайшего цикла или switch — break;
1084   Если (!FStaticMeshOperations::ValidateAndFixData(DatasmithMeshPayload.LodMeshes[0], MeshElement->GetName()))
1086     Объявляет — UInterchangeResultError_Generic* ErrorResult = AddMessage<UInterchangeResultError_Generic>();
1087     Записывает в ErrorResult->SourceAssetName значение SourceData ? SourceData->GetFilename() : FString()
1088     Записывает в ErrorResult->Text значение FText::Format(LOCTEXT("GetMeshPayloadData_ValidateMeshDescriptionFail", "Invalid mesh data (NAN) was found and fix to zero. Mesh render can be bad for mesh element {0}."), FText::FromString(MeshElement->GetName()))
1089     Возвращает false
1092   Если (!MeshGlobalTransform.Equals(FTransform::Identity))
1094     Вызывает FStaticMeshOperations::ApplyTransform(DatasmithMeshPayload.LodMeshes[0], MeshGlobalTransform)
1097   Записывает в PayloadData.MeshDescription значение MoveTemp(DatasmithMeshPayload.LodMeshes[0])
1100 Возвращает true
```

<a id="sym-242022"></a>

## UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 59 · prototype

```
bool UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(const IDatasmithBaseAnimationElement & AnimationElement,float FrameRate,EInterchangeAnimationPayLoadType PayLoadType,UE::Interchange::FAnimationPayloadData & PayLoadData)
```

[Разбор связанной реализации](symbols-0242.md#sym-241794)

<a id="sym-242023"></a>

## UInterchangeDatasmithTranslator::CanImportSourceData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 93 · prototype

```
bool UInterchangeDatasmithTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242004)

Комментарий исходника

```
Begin UInterchangeTranslatorBase API
```

<a id="sym-242024"></a>

## UInterchangeDatasmithTranslator::Translate

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 95 · prototype

```
bool UInterchangeDatasmithTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242005)

<a id="sym-242025"></a>

## UInterchangeDatasmithTranslator::GetSupportedFormats

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 97 · prototype

```
TArray<FString> UInterchangeDatasmithTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242003)

<a id="sym-242026"></a>

## UInterchangeDatasmithTranslator::GetSupportedAssetTypes

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 98 · function

```
EInterchangeTranslatorAssetType UInterchangeDatasmithTranslator::GetSupportedAssetTypes() const
```

AST · строки 98–101

```
100 Возвращает EInterchangeTranslatorAssetType::Textures | EInterchangeTranslatorAssetType::Materials | EInterchangeTranslatorAssetType::Meshes
```

<a id="sym-242027"></a>

## UInterchangeDatasmithTranslator::GetTranslatorType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 102 · function

```
EInterchangeTranslatorType UInterchangeDatasmithTranslator::GetTranslatorType() const
```

AST · строки 102–105

```
104 Возвращает EInterchangeTranslatorType::Scenes
```

<a id="sym-242028"></a>

## UInterchangeDatasmithTranslator::ReleaseSource

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 107 · function

```
void UInterchangeDatasmithTranslator::ReleaseSource()
```

AST · строки 107–110

```
109 Завершает вызов без значения
```

<a id="sym-242029"></a>

## UInterchangeDatasmithTranslator::ImportFinish

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 112 · prototype

```
void UInterchangeDatasmithTranslator::ImportFinish()
```

[Разбор связанной реализации](symbols-0243.md#sym-242018)

<a id="sym-242030"></a>

## UInterchangeDatasmithTranslator::GetSettings

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 114 · prototype

```
UInterchangeTranslatorSettings * UInterchangeDatasmithTranslator::GetSettings() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242019)

<a id="sym-242031"></a>

## UInterchangeDatasmithTranslator::SetSettings

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 115 · prototype

```
void UInterchangeDatasmithTranslator::SetSettings(const UInterchangeTranslatorSettings * InterchangeTranslatorSettings)
```

[Разбор связанной реализации](symbols-0243.md#sym-242020)

<a id="sym-242032"></a>

## UInterchangeDatasmithTranslator::GetTexturePayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 119 · prototype

```
TOptional<UE::Interchange::FImportImage> UInterchangeDatasmithTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242011)

Комментарий исходника

```
IInterchangeTexturePayloadInterface Begin
```

<a id="sym-242033"></a>

## UInterchangeDatasmithTranslator::GetLightProfilePayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 123 · prototype

```
TOptional<UE::Interchange::FImportLightProfile> UInterchangeDatasmithTranslator::GetLightProfilePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242012)

Комментарий исходника

```
IInterchangeTextureLightProfilePayloadInterface Begin
```

<a id="sym-242034"></a>

## UInterchangeDatasmithTranslator::GetMeshPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 128 · function

```
TOptional<UE::Interchange::FMeshPayloadData> UInterchangeDatasmithTranslator::GetMeshPayloadData(const FInterchangeMeshPayLoadKey & PayLoadKey,const FTransform & MeshGlobalTransform) const
```

AST · строки 128–134

```
130 Объявляет — using namespace UE::Interchange;
131 Объявляет — FAttributeStorage Attributes;
132 Вызывает Attributes.RegisterAttribute(UE::Interchange::FAttributeKey{ MeshPayload::Attributes::MeshGlobalTransform }, MeshGlobalTransform)
133 Возвращает GetMeshPayloadData(PayLoadKey, Attributes)
```

<a id="sym-242035"></a>

## UInterchangeDatasmithTranslator::GetMeshPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 135 · prototype

```
TOptional<UE::Interchange::FMeshPayloadData> UInterchangeDatasmithTranslator::GetMeshPayloadData(const FInterchangeMeshPayLoadKey & PayLoadKey,const UE::Interchange::FAttributeStorage & PayloadAttributes) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242013)

<a id="sym-242036"></a>

## UInterchangeDatasmithTranslator::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 139 · prototype

```
TOptional<UE::Interchange::FAnimationPayloadData> UInterchangeDatasmithTranslator::GetAnimationPayloadData(const UE::Interchange::FAnimationPayloadQuery & PayloadQuery) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242014)

Комментарий исходника

```
IInterchangeAnimationPayloadInterface Begin
```

<a id="sym-242037"></a>

## UInterchangeDatasmithTranslator::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 140 · prototype

```
TArray<UE::Interchange::FAnimationPayloadData> UInterchangeDatasmithTranslator::GetAnimationPayloadData(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242015)

<a id="sym-242038"></a>

## UInterchangeDatasmithTranslator::GetVariantSetPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 144 · prototype

```
TOptional<UE::Interchange::FVariantSetPayloadData> UInterchangeDatasmithTranslator::GetVariantSetPayloadData(const FString & PayloadKey) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242017)

Комментарий исходника

```
IInterchangeVariantSetPayloadInterface Begin
```

<a id="sym-242039"></a>

## UInterchangeDatasmithTranslator::HandleDatasmithActor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 149 · prototype

```
void UInterchangeDatasmithTranslator::HandleDatasmithActor(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithActorElement> & ActorElement,const UInterchangeSceneNode * ParentNode) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242006)

<a id="sym-242040"></a>

## UInterchangeDatasmithTranslator::AddCameraNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 151 · prototype

```
UInterchangePhysicalCameraNode * UInterchangeDatasmithTranslator::AddCameraNode(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithCameraActorElement> & CameraActor) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242007)

<a id="sym-242041"></a>

## UInterchangeDatasmithTranslator::AddLightNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 153 · prototype

```
UInterchangeBaseLightNode * UInterchangeDatasmithTranslator::AddLightNode(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithLightActorElement> & LightActor) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242008)

<a id="sym-242042"></a>

## UInterchangeDatasmithTranslator::AddDecalNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 155 · prototype

```
UInterchangeDecalNode * UInterchangeDatasmithTranslator::AddDecalNode(UInterchangeBaseNodeContainer & BaseNodeContainer,const TSharedRef<IDatasmithDecalActorElement> & DecalActor) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242010)

<a id="sym-242043"></a>

## UInterchangeDatasmithTranslator::ProcessIesProfile

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 157 · prototype

```
void UInterchangeDatasmithTranslator::ProcessIesProfile(UInterchangeBaseNodeContainer & BaseNodeContainer,const IDatasmithLightActorElement & LightElement,UInterchangeLightNode * LightNode) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242009)

<a id="sym-242044"></a>

## UInterchangeDatasmithTranslator::GetMeshDescription

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTranslator.h, строка 159 · prototype

```
bool UInterchangeDatasmithTranslator::GetMeshDescription(const TSharedPtr<IDatasmithMeshElement> & MeshElement,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & PayloadData) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242021)

<a id="sym-242045"></a>

## UE::DatasmithInterchange::NodeUtils::FindFactoryNodeFromAsset

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 31 · function

```
UInterchangeFactoryBaseNode * UE::DatasmithInterchange::NodeUtils::FindFactoryNodeFromAsset(const UInterchangeBaseNodeContainer * NodeContainer,const UObject * Asset)
```

AST · строки 31–47

```
33 Объявляет — UInterchangeFactoryBaseNode* FactoryNode = nullptr;
34 Вызывает NodeContainer->BreakableIterateNodesOfType<UInterchangeFactoryBaseNode>([&Asset, &FactoryNode](const FString& NodeUid, UInterchangeFactoryBaseNode* Node) { FSoftObjectPath NodeReferenceObject; Node->GetCustomReferenceObject(NodeReferenceObject); if (NodeReferenceObject.TryLoad() == Asset) { FactoryNode = Node; return true; } return false; })
46 Возвращает FactoryNode
```

<a id="sym-242046"></a>

## UE::DatasmithInterchange::NodeUtils::FindFactoryNodeFromAsset::__anon50c9c4820102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 35 · function

```
UE::DatasmithInterchange::NodeUtils::FindFactoryNodeFromAsset::__anon50c9c4820102(const FString& NodeUid, UInterchangeFactoryBaseNode* Node)
```

Лямбда AST · строки 35–44

```
34 Захват лямбды — [&Asset, &FactoryNode]
36 Объявляет — FSoftObjectPath NodeReferenceObject;
37 Вызывает Node->GetCustomReferenceObject(NodeReferenceObject)
38 Если (NodeReferenceObject.TryLoad() == Asset)
40   Записывает в FactoryNode значение Node
41   Возвращает true
43 Возвращает false
```

<a id="sym-242047"></a>

## UE::DatasmithInterchange::NodeUtils::GetActorUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 49 · function

```
FString UE::DatasmithInterchange::NodeUtils::GetActorUid(const TCHAR * Name)
```

AST · строки 49–52

```
51 Возвращает ActorPrefix + Name
```

<a id="sym-242048"></a>

## UE::DatasmithInterchange::NodeUtils::GetLevelSequenceUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 54 · function

```
FString UE::DatasmithInterchange::NodeUtils::GetLevelSequenceUid(const TCHAR * Name)
```

AST · строки 54–57

```
56 Возвращает LevelSequencePrefix + Name
```

<a id="sym-242049"></a>

## UE::DatasmithInterchange::NodeUtils::GetLevelVariantSetUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 59 · function

```
FString UE::DatasmithInterchange::NodeUtils::GetLevelVariantSetUid(const TCHAR * Name)
```

AST · строки 59–62

```
61 Возвращает LevelVariantSetPrefix + Name
```

<a id="sym-242050"></a>

## UE::DatasmithInterchange::NodeUtils::GetMaterialUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 64 · function

```
FString UE::DatasmithInterchange::NodeUtils::GetMaterialUid(const TCHAR * Name)
```

AST · строки 64–67

```
66 Возвращает MaterialPrefix + Name
```

<a id="sym-242051"></a>

## UE::DatasmithInterchange::NodeUtils::GetVariantSetUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 69 · function

```
FString UE::DatasmithInterchange::NodeUtils::GetVariantSetUid(const TCHAR * Name)
```

AST · строки 69–72

```
71 Возвращает VariantSetPrefix + Name
```

<a id="sym-242052"></a>

## UE::DatasmithInterchange::VariantSetUtils::TranslateLevelVariantSets

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 82 · function

```
void UE::DatasmithInterchange::VariantSetUtils::TranslateLevelVariantSets(const TArray<TSharedPtr<IDatasmithLevelVariantSetsElement>> & LevelVariantSets,UInterchangeBaseNodeContainer & BaseNodeContainer)
```

AST · строки 82–186

```
84 Объявляет — int32 LevelVariantSetIndex = -1;
85 Перебор — for (const TSharedPtr<IDatasmithLevelVariantSetsElement>& LevelVariantSet : LevelVariantSets)
87   Операция — ++LevelVariantSetIndex
89   Если (!LevelVariantSet || LevelVariantSet->GetVariantSetsCount() == 0)
91     Переходит к следующей итерации — continue;
94   Объявляет — UInterchangeSceneVariantSetsNode* LevelVariantSetNode = NewObject< UInterchangeSceneVariantSetsNode >(&BaseNodeContainer);
95   Если (!ensure(LevelVariantSetNode))
97     Переходит к следующей итерации — continue;
100   Объявляет — const FString LevelVariantSetNodeUid = NodeUtils::GetLevelVariantSetUid(LevelVariantSet->GetName());
102   Вызывает LevelVariantSetNode->InitializeNode(LevelVariantSetNodeUid, LevelVariantSet->GetLabel(), EInterchangeNodeContainerType::TranslatedScene)
104   Цикл — for (int32 VariantSetIndex = 0; VariantSetIndex < LevelVariantSet->GetVariantSetsCount(); ++VariantSetIndex)
106     Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSet = LevelVariantSet->GetVariantSet(VariantSetIndex);
107     Если (!VariantSet || VariantSet->GetVariantsCount() == 0)
109       Переходит к следующей итерации — continue;
112     Объявляет — UInterchangeVariantSetNode* VariantSetNode = NewObject< UInterchangeVariantSetNode >(&BaseNodeContainer);
113     Если (!ensure(VariantSetNode))
115       Переходит к следующей итерации — continue;
118     Объявляет — const FString VariantSetNodeUid = NodeUtils::GetVariantSetUid(VariantSet->GetName());
120     Вызывает VariantSetNode->InitializeNode(VariantSetNodeUid, VariantSet->GetLabel(), EInterchangeNodeContainerType::TranslatedScene)
122     Цикл — for (int32 VariantIndex = 0; VariantIndex < VariantSet->GetVariantsCount(); ++VariantIndex)
124       Если (TSharedPtr<IDatasmithVariantElement> Variant = VariantSet->GetVariant(VariantIndex))
126         Цикл — for (int32 BindingIndex = 0; BindingIndex < Variant->GetActorBindingsCount(); ++BindingIndex)
128           Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = Variant->GetActorBinding(BindingIndex);
129           Если (!Binding || Binding->GetPropertyCapturesCount() == 0)
131             Переходит к следующей итерации — continue;
134           Если (TSharedPtr<IDatasmithActorElement> Actor = Binding->GetActor())
136             Объявляет — bool bMustImport = false;
138             Цикл — for (int32 PropertyCapturIndex = 0; PropertyCapturIndex < Binding->GetPropertyCapturesCount(); ++PropertyCapturIndex)
140               Если (TSharedPtr<IDatasmithBasePropertyCaptureElement> BasePropertyCapture = Binding->GetPropertyCapture(PropertyCapturIndex))
143                 Если (BasePropertyCapture->IsSubType(EDatasmithElementVariantSubType::ObjectPropertyCapture))
145                   Объявляет — TSharedPtr<IDatasmithObjectPropertyCaptureElement> PropertyCapture = StaticCastSharedRef<IDatasmithObjectPropertyCaptureElement>(BasePropertyCapture.ToSharedRef());
147                   Если (TSharedPtr<IDatasmithElement> TargetElement = PropertyCapture->GetRecordedObject().Pin())
149                     Если (TargetElement->IsA(EDatasmithElementType::BaseMaterial))
151                       Вызывает VariantSetNode->AddCustomDependencyUid(NodeUtils::GetMaterialUid(TargetElement->GetName()))
156                 Записывает в bMustImport значение true
160             Если (bMustImport)
162               Вызывает VariantSetNode->AddCustomDependencyUid(NodeUtils::GetActorUid(Actor->GetName()))
169     Если (VariantSetNode->GetCustomDependencyUidCount() > 0)
171       Вызывает VariantSetNode->SetCustomVariantsPayloadKey(FString::Printf(TEXT("%d;%d"), LevelVariantSetIndex, VariantSetIndex))
173       Вызывает VariantSetNode->SetCustomDisplayText(VariantSet->GetName())
175       Вызывает LevelVariantSetNode->AddCustomVariantSetUid(VariantSetNodeUid)
176       Вызывает BaseNodeContainer.AddNode(VariantSetNode)
181   Если (LevelVariantSetNode->GetCustomVariantSetUidCount() > 0)
183     Вызывает BaseNodeContainer.AddNode(LevelVariantSetNode)
```

<a id="sym-242053"></a>

## UE::DatasmithInterchange::VariantSetUtils::GetVariantSetPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.cpp, строка 188 · function

```
bool UE::DatasmithInterchange::VariantSetUtils::GetVariantSetPayloadData(const IDatasmithVariantSetElement & VariantSet,UE::Interchange::FVariantSetPayloadData & PayLoadData)
```

AST · строки 188–266

```
190 Объявляет — using namespace UE::Interchange;
192 Вызывает PayLoadData.Variants.Reserve(VariantSet.GetVariantsCount())
194 Цикл — for (int32 VariantIndex = 0; VariantIndex < VariantSet.GetVariantsCount(); ++VariantIndex)
197   Если (const TSharedPtr<IDatasmithVariantElement> VariantElement = const_cast<IDatasmithVariantSetElement&>(VariantSet).GetVariant(VariantIndex))
199     Объявляет — TArray<FVariantBinding> Bindings;
200     Вызывает Bindings.Reserve(VariantElement->GetActorBindingsCount())
202     Цикл — for (int32 BindingIndex = 0; BindingIndex < VariantElement->GetActorBindingsCount(); ++BindingIndex)
204       Объявляет — TSharedPtr<IDatasmithActorBindingElement> BindingElement = VariantElement->GetActorBinding(BindingIndex);
205       Если (!BindingElement || BindingElement->GetPropertyCapturesCount() == 0)
207         Переходит к следующей итерации — continue;
210       Если (TSharedPtr<IDatasmithActorElement> Actor = BindingElement->GetActor())
212         Объявляет — TArray<FVariantPropertyCaptureData> Captures;
213         Вызывает Captures.Reserve(BindingElement->GetPropertyCapturesCount())
215         Цикл — for (int32 PropertyCapturIndex = 0; PropertyCapturIndex < BindingElement->GetPropertyCapturesCount(); ++PropertyCapturIndex)
217           Если (TSharedPtr<IDatasmithBasePropertyCaptureElement> BasePropertyCapture = BindingElement->GetPropertyCapture(PropertyCapturIndex))
219             Объявляет — FVariantPropertyCaptureData& PropertyCaptureData = Captures.AddDefaulted_GetRef();
221             Записывает в PropertyCaptureData.Category значение (Interchange::EVariantPropertyCaptureCategory)BasePropertyCapture->GetCategory()
222             Записывает в PropertyCaptureData.PropertyPath значение BasePropertyCapture->GetPropertyPath()
225             Если (BasePropertyCapture->IsSubType(EDatasmithElementVariantSubType::ObjectPropertyCapture))
227               Объявляет — TSharedPtr<IDatasmithObjectPropertyCaptureElement> PropertyCapture = StaticCastSharedRef<IDatasmithObjectPropertyCaptureElement>(BasePropertyCapture.ToSharedRef());
229               Если (TSharedPtr<IDatasmithElement> TargetElement = PropertyCapture->GetRecordedObject().Pin())
231                 Если (TargetElement->IsA(EDatasmithElementType::BaseMaterial))
233                   Записывает в PropertyCaptureData.ObjectUid значение NodeUtils::GetMaterialUid(TargetElement->GetName())
237             Иначе
239               Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> PropertyCapture = StaticCastSharedRef<IDatasmithPropertyCaptureElement>(BasePropertyCapture.ToSharedRef());
240               Записывает в PropertyCaptureData.Buffer значение PropertyCapture->GetRecordedData()
245         Если (Captures.Num() > 0)
247           Объявляет — FVariantBinding& Binding = Bindings.AddDefaulted_GetRef();
249           Записывает в Binding.TargetUid значение NodeUtils::GetActorUid(Actor->GetName())
250           Записывает в Binding.Captures значение MoveTemp(Captures)
255     Если (Bindings.Num() > 0)
257       Объявляет — FVariant& Variant = PayLoadData.Variants.AddDefaulted_GetRef();
259       Записывает в Variant.DisplayText значение VariantElement->GetName()
260       Записывает в Variant.Bindings значение MoveTemp(Bindings)
265 Возвращает PayLoadData.Variants.Num() > 0
```

<a id="sym-242054"></a>

## UE::DatasmithInterchange::NodeUtils::GetActorUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 43 · prototype

```
FString UE::DatasmithInterchange::NodeUtils::GetActorUid(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0243.md#sym-242047)

<a id="sym-242055"></a>

## UE::DatasmithInterchange::NodeUtils::GetLevelSequenceUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 44 · prototype

```
FString UE::DatasmithInterchange::NodeUtils::GetLevelSequenceUid(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0243.md#sym-242048)

<a id="sym-242056"></a>

## UE::DatasmithInterchange::NodeUtils::GetLevelVariantSetUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 45 · prototype

```
FString UE::DatasmithInterchange::NodeUtils::GetLevelVariantSetUid(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0243.md#sym-242049)

<a id="sym-242057"></a>

## UE::DatasmithInterchange::NodeUtils::GetMaterialUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 46 · prototype

```
FString UE::DatasmithInterchange::NodeUtils::GetMaterialUid(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0243.md#sym-242050)

<a id="sym-242058"></a>

## UE::DatasmithInterchange::NodeUtils::GetVariantSetUid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 47 · prototype

```
FString UE::DatasmithInterchange::NodeUtils::GetVariantSetUid(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0243.md#sym-242051)

<a id="sym-242059"></a>

## UE::DatasmithInterchange::NodeUtils::GetNodes

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 51 · function

```
TArray<T * > UE::DatasmithInterchange::NodeUtils::GetNodes(const UInterchangeBaseNodeContainer * BaseNodeContainer)
```

AST · строки 51–58

```
53 Объявляет — TArray<T*> TypedNodes;
55 Вызывает BaseNodeContainer->GetNodesOfType<T>(TypedNodes)
57 Возвращает TypedNodes
```

<a id="sym-242060"></a>

## UE::DatasmithInterchange::NodeUtils::FindOrAddFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 61 · function

```
T * UE::DatasmithInterchange::NodeUtils::FindOrAddFactoryNode(const UInterchangeBaseNode * Node,UInterchangeBaseNodeContainer * NodeContainer,const FString & FactoryNodeUid)
```

AST · строки 61–92

```
63 Объявляет — T* FactoryNode = nullptr;
65 Если (NodeContainer->IsNodeUidValid(FactoryNodeUid))
68   Записывает в FactoryNode значение Cast<T>(NodeContainer->GetFactoryNode(FactoryNodeUid))
69   Если (!ensure(FactoryNode))
74 Иначе
76   Записывает в FactoryNode значение NewObject<T>(NodeContainer, T::StaticClass(), NAME_None)
77   Если (!ensure(FactoryNode))
79     Возвращает nullptr
83   Вызывает NodeContainer->SetupNode(FactoryNode, FactoryNodeUid, Node->GetDisplayLabel(), EInterchangeNodeContainerType::FactoryData)
85   Вызывает FactoryNode->AddTargetNodeUid(Node->GetUniqueID())
86   Вызывает FactoryNode->SetAssetName(Node->GetAssetName())
88   Вызывает Node->AddTargetNodeUid(FactoryNode->GetUniqueID())
91 Возвращает FactoryNode
```

<a id="sym-242061"></a>

## UE::DatasmithInterchange::NodeUtils::FindFactoryNodeFromAsset

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 94 · prototype

```
UInterchangeFactoryBaseNode * UE::DatasmithInterchange::NodeUtils::FindFactoryNodeFromAsset(const UInterchangeBaseNodeContainer * NodeContainer,const UObject * Asset)
```

[Разбор связанной реализации](symbols-0243.md#sym-242045)

<a id="sym-242062"></a>

## UE::DatasmithInterchange::NodeUtils::FindFactoryNodeByUniqueID

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 97 · function

```
T * UE::DatasmithInterchange::NodeUtils::FindFactoryNodeByUniqueID(UInterchangeBaseNodeContainer * NodeContainer,const FString & NodeUniqueID)
```

AST · строки 97–113

```
99 Объявляет — T* FactoryNode = nullptr;
100 Вызывает NodeContainer->BreakableIterateNodes([&NodeUniqueID, &FactoryNode](const FString& NodeUid, UInterchangeBaseNode* Node) { if (NodeUniqueID == NodeUid) { FactoryNode = Cast<T>(Node); return true; } return false; })
110 Вызывает ensure(FactoryNode)
112 Возвращает FactoryNode
```

<a id="sym-242063"></a>

## UE::DatasmithInterchange::NodeUtils::FindFactoryNodeByUniqueID::__anond23be5270102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 101 · function

```
UE::DatasmithInterchange::NodeUtils::FindFactoryNodeByUniqueID::__anond23be5270102(const FString& NodeUid, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 101–108

```
100 Захват лямбды — [&NodeUniqueID, &FactoryNode]
102 Если (NodeUniqueID == NodeUid)
104   Записывает в FactoryNode значение Cast<T>(Node)
105   Возвращает true
107 Возвращает false
```

<a id="sym-242064"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 117 · prototype

```
int32 UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount(const TSharedRef<IDatasmithScene> & DatasmithScene)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0243.md#sym-242073) · [вариант 2](symbols-0243.md#sym-242074) · [вариант 3](symbols-0243.md#sym-242075)

<a id="sym-242065"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElement

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 120 · prototype

```
TSharedPtr<DatasmithElementType> UE::DatasmithInterchange::NodeUtils::GetDatasmithElement(const TSharedRef<IDatasmithScene> & DatasmithScene,int32 ElementIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-242066"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElementFromIndex

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 123 · function

```
TSharedPtr<DatasmithElementType> UE::DatasmithInterchange::NodeUtils::GetDatasmithElementFromIndex(const TSharedRef<IDatasmithScene> & DatasmithScene,int32 ElementIndex)
```

AST · строки 123–131

```
125 Если (ElementIndex < 0 || ElementIndex >= GetDatasmithElementsCount<DatasmithElementType>(DatasmithScene))
127   Возвращает TSharedPtr<DatasmithElementType>()
130 Возвращает GetDatasmithElement<DatasmithElementType>(DatasmithScene, ElementIndex)
```

<a id="sym-242067"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElementFromPayloadKey

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 134 · function

```
TSharedPtr<DatasmithElementType> UE::DatasmithInterchange::NodeUtils::GetDatasmithElementFromPayloadKey(const TSharedRef<IDatasmithScene> & DatasmithScene,const FString & PayloadKey)
```

AST · строки 134–140

```
136 Объявляет — int32 ElementIndex = 0;
137 Вызывает LexFromString(ElementIndex, *PayloadKey)
139 Возвращает GetDatasmithElementFromIndex<DatasmithElementType>(DatasmithScene, ElementIndex)
```

<a id="sym-242068"></a>

## UE::DatasmithInterchange::AnimUtils::TranslateLevelSequences

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 153 · prototype

```
void UE::DatasmithInterchange::AnimUtils::TranslateLevelSequences(TArray<TSharedPtr<IDatasmithLevelSequenceElement>> & LevelSequences,UInterchangeBaseNodeContainer & InBaseNodeContainer,TMap<FString,UE::DatasmithInterchange::AnimUtils::FAnimationPayloadDesc> & AnimationPayLoadMapping)
```

[Разбор связанной реализации](symbols-0242.md#sym-241795)

<a id="sym-242069"></a>

## UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 154 · prototype

```
bool UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(const IDatasmithBaseAnimationElement & AnimationElement,float FrameRate,UE::Interchange::FAnimationCurvePayloadData & PayLoadData)
```

Реализация для этой записи пока не установлена.

<a id="sym-242070"></a>

## UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 155 · prototype

```
bool UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(const IDatasmithBaseAnimationElement & AnimationElement,float FrameRate,UE::Interchange::FAnimationStepCurvePayloadData & PayLoadData)
```

Реализация для этой записи пока не установлена.

<a id="sym-242071"></a>

## UE::DatasmithInterchange::VariantSetUtils::TranslateLevelVariantSets

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 161 · prototype

```
void UE::DatasmithInterchange::VariantSetUtils::TranslateLevelVariantSets(const TArray<TSharedPtr<IDatasmithLevelVariantSetsElement>> & LevelVariantSets,UInterchangeBaseNodeContainer & InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0243.md#sym-242052)

<a id="sym-242072"></a>

## UE::DatasmithInterchange::VariantSetUtils::GetVariantSetPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 162 · prototype

```
bool UE::DatasmithInterchange::VariantSetUtils::GetVariantSetPayloadData(const IDatasmithVariantSetElement & VariantSet,UE::Interchange::FVariantSetPayloadData & PayLoadData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242053)

<a id="sym-242073"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 166 · function

```
int32 UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount(const TSharedRef<IDatasmithScene> & DatasmithScene)
```

Возвращает результат DatasmithScene->GetTexturesCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–166

```
166 Возвращает DatasmithScene->GetTexturesCount()
```

<a id="sym-242074"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 168 · function

```
int32 UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount(const TSharedRef<IDatasmithScene> & DatasmithScene)
```

Возвращает результат DatasmithScene->GetMaterialsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168–168

```
168 Возвращает DatasmithScene->GetMaterialsCount()
```

<a id="sym-242075"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 170 · function

```
int32 UE::DatasmithInterchange::NodeUtils::GetDatasmithElementsCount(const TSharedRef<IDatasmithScene> & DatasmithScene)
```

Возвращает результат DatasmithScene->GetMeshesCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–170

```
170 Возвращает DatasmithScene->GetMeshesCount()
```

<a id="sym-242076"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElement

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 173 · function

```
TSharedPtr<IDatasmithTextureElement> UE::DatasmithInterchange::NodeUtils::GetDatasmithElement(const TSharedRef<IDatasmithScene> & DatasmithScene,int32 ElementIndex)
```

Возвращает результат DatasmithScene->GetTexture с аргументами ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–173

```
173 Возвращает DatasmithScene->GetTexture(ElementIndex)
```

<a id="sym-242077"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElement

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 175 · function

```
TSharedPtr<IDatasmithBaseMaterialElement> UE::DatasmithInterchange::NodeUtils::GetDatasmithElement(const TSharedRef<IDatasmithScene> & DatasmithScene,int32 ElementIndex)
```

Возвращает результат DatasmithScene->GetMaterial с аргументами ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–175

```
175 Возвращает DatasmithScene->GetMaterial(ElementIndex)
```

<a id="sym-242078"></a>

## UE::DatasmithInterchange::NodeUtils::GetDatasmithElement

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithUtils.h, строка 177 · function

```
TSharedPtr<IDatasmithMeshElement> UE::DatasmithInterchange::NodeUtils::GetDatasmithElement(const TSharedRef<IDatasmithScene> & DatasmithScene,int32 ElementIndex)
```

Возвращает результат DatasmithScene->GetMesh с аргументами ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–177

```
177 Возвращает DatasmithScene->GetMesh(ElementIndex)
```

<a id="sym-242079"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::FDatasmithC4DMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.cpp, строка 22 · function

```
UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::FDatasmithC4DMaterialSelector()
```

AST · строки 22–25

```
24 Записывает в bIsValid значение FPackageName::DoesPackageExist(C4D::MaterialPath)
```

<a id="sym-242080"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.cpp, строка 27 · function

```
const TCHAR * UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType) const
```

AST · строки 27–30

```
29 Возвращает C4D::MaterialPath
```

<a id="sym-242081"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.cpp, строка 33 · function

```
void UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 33–50

```
35 Если (MaterialInstance)
38   Если (MaterialType == EDatasmithReferenceMaterialType::Transparent)
40     Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
41     Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Translucent
44   Иначе
44     Если (MaterialType == EDatasmithReferenceMaterialType::CutOut)
46       Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
47       Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Masked
```

<a id="sym-242082"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::FDatasmithC4DMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.h, строка 18 · prototype

```
UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::FDatasmithC4DMaterialSelector()
```

[Разбор связанной реализации](symbols-0243.md#sym-242079)

<a id="sym-242083"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::~FDatasmithC4DMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.h, строка 19 · prototype

```
UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::~FDatasmithC4DMaterialSelector()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242084"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.h, строка 21 · prototype

```
const TCHAR * UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242080)

<a id="sym-242085"></a>

## UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithC4DMaterialSelector.h, строка 23 · prototype

```
void UE::DatasmithInterchange::FDatasmithC4DMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality MaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242081)

<a id="sym-242086"></a>

## UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 24 · function

```
UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector()
```

AST · строки 24–27

```
26 Записывает в bIsValid значение FPackageName::DoesPackageExist(CityEngine::MaterialPath) || FPackageName::DoesPackageExist(CityEngine::MaterialTransparentPath) || FPackageName::DoesPackageExist(CityEngine::MaterialTransparentSimplePath)
```

<a id="sym-242087"></a>

## UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 29 · function

```
const TCHAR * UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

AST · строки 29–38

```
31 Выбор ветви — switch (MaterialType)
33   Ветка EDatasmithReferenceMaterialType::Transparent
34     Возвращает CityEngine::MaterialTransparentPath
35   Ветка default
36     Возвращает CityEngine::MaterialPath
```

<a id="sym-242088"></a>

## UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 41 · function

```
void UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality MaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 41–87

```
43 Если (MaterialInstance == nullptr || MaterialInstance->Parent == nullptr)
45   Завершает вызов без значения
48 Если (MaterialInstance->Parent->GetFullName().Contains(CityEngine::MaterialTransparentPath))
50   Если (MaterialQuality == EDatasmithReferenceMaterialQuality::Low)
52     Записывает в MaterialInstance->Parent значение Cast<UMaterialInterface>(FSoftObjectPath(CityEngine::MaterialTransparentSimplePath).TryLoad())
53     Если (!ensure(MaterialInstance->Parent))
55       Записывает в MaterialInstance->Parent значение Cast<UMaterialInterface>(FSoftObjectPath(CityEngine::MaterialTransparentPath).TryLoad())
59 Иначе
61   Объявляет — float OpacityValue = 1.f;
62   Объявляет — bool bIsTransparent = MaterialInstance->GetScalarParameterValue(TEXT("Opacity"), OpacityValue) && OpacityValue < 1.f;
64   Объявляет — class UTexture* TextureValue = nullptr;
65   Вызывает MaterialInstance->GetTextureParameterValue(TEXT("OpacityMap"), TextureValue)
66   Обновляет bIsTransparent операцией |= с TextureValue != nullptr
68   Если (bIsTransparent)
70     Объявляет — UMaterialInterface* PrevParent = MaterialInstance->Parent;
72     Если (MaterialQuality == EDatasmithReferenceMaterialQuality::Low)
74       Записывает в MaterialInstance->Parent значение Cast<UMaterialInterface>(FSoftObjectPath(CityEngine::MaterialTransparentSimplePath).TryLoad())
76     Иначе
78       Записывает в MaterialInstance->Parent значение Cast<UMaterialInterface>(FSoftObjectPath(CityEngine::MaterialTransparentPath).TryLoad())
81     Если (!ensure(MaterialInstance->Parent))
83       Записывает в MaterialInstance->Parent значение PrevParent
```

<a id="sym-242089"></a>

## UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 16 · prototype

```
UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector()
```

[Разбор связанной реализации](symbols-0243.md#sym-242086)

<a id="sym-242090"></a>

## UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 18 · prototype

```
const TCHAR * UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242087)

<a id="sym-242091"></a>

## UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 20 · prototype

```
void UE::DatasmithInterchange::FDatasmithCityEngineMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality MaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242088)

<a id="sym-242092"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Create

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 13 · function

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Create()
```

AST · строки 13–16

```
15 Записывает в Instance значение MakeUnique< FDatasmithReferenceMaterialManager >()
```

<a id="sym-242093"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Destroy

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 18 · function

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Destroy()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Instance.Reset()
```

<a id="sym-242094"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Get

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 23 · function

```
FDatasmithReferenceMaterialManager & UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Get()
```

Границы Ctags · строки 23–27

```
25 Вызывает check(Instance.IsValid())
26 Возвращает *Instance.Get()
```

<a id="sym-242095"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetHostFromString

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 29 · function

```
FString UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetHostFromString(const FString & HostString)
```

AST · строки 29–47

```
31 Если (HostString.Contains(TEXT("CityEngine")))
33   Возвращает TEXT("CityEngine")
35 Иначе
35   Если (HostString.Contains(TEXT("Deltagen")))
37     Возвращает TEXT("Deltagen")
39   Иначе
39     Если (HostString.Contains(TEXT("VRED")))
41       Возвращает TEXT("VRED")
43     Иначе
45       Возвращает HostString
```

<a id="sym-242096"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::RegisterSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 49 · function

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::RegisterSelector(const TCHAR * Host,TSharedPtr<FDatasmithReferenceMaterialSelector> Selector)
```

AST · строки 49–52

```
51 Записывает в Selectors.FindOrAdd(Host) значение Selector
```

<a id="sym-242097"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::UnregisterSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 54 · function

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::UnregisterSelector(const TCHAR * Host)
```

Передаёт управление Selectors.Remove с аргументами Host. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Selectors.Remove(Host)
```

<a id="sym-242098"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 59 · function

```
const TSharedPtr<FDatasmithReferenceMaterialSelector> UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetSelector(const TCHAR * Host) const
```

AST · строки 59–69

```
61 Если (Selectors.Contains(Host))
63   Возвращает Selectors[Host]
65 Иначе
67   Возвращает MakeShared< FDatasmithReferenceMaterialSelector >()
```

<a id="sym-242099"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 22 · function

```
UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector()
```

AST · строки 22–25

```
24 Записывает в bIsValid значение FPackageName::DoesPackageExist(Revit::MaterialPath)
```

<a id="sym-242100"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 27 · function

```
const TCHAR * UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType) const
```

AST · строки 27–30

```
29 Возвращает Revit::MaterialPath
```

<a id="sym-242101"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 33 · function

```
void UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 33–50

```
35 Если (MaterialInstance)
38   Если (MaterialType == EDatasmithReferenceMaterialType::Transparent)
40     Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
41     Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Translucent
44   Иначе
44     Если (MaterialType == EDatasmithReferenceMaterialType::CutOut)
46       Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
47       Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Masked
```

<a id="sym-242102"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 16 · prototype

```
UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector()
```

[Разбор связанной реализации](symbols-0243.md#sym-242099)

<a id="sym-242103"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::~FDatasmithRevitMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 17 · prototype

```
UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::~FDatasmithRevitMaterialSelector()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242104"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 19 · prototype

```
const TCHAR * UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242100)

<a id="sym-242105"></a>

## UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 21 · prototype

```
void UE::DatasmithInterchange::FDatasmithRevitMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality MaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242101)

<a id="sym-242106"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 17 · function

```
UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector()
```

AST · строки 17–20

```
19 Записывает в bIsValid значение FPackageName::DoesPackageExist(SketchUp::MaterialPath)
```

<a id="sym-242107"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 22 · function

```
const TCHAR * UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

AST · строки 22–25

```
24 Возвращает SketchUp::MaterialPath
```

<a id="sym-242108"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 28 · function

```
void UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 28–39

```
30 Если (MaterialInstance)
32   Если (MaterialType == EDatasmithReferenceMaterialType::Transparent)
34     Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
35     Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Translucent
```

<a id="sym-242109"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 14 · prototype

```
UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector()
```

[Разбор связанной реализации](symbols-0243.md#sym-242106)

<a id="sym-242110"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::~FDatasmithSketchUpMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 15 · prototype

```
UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::~FDatasmithSketchUpMaterialSelector()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242111"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 17 · prototype

```
const TCHAR * UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242107)

<a id="sym-242112"></a>

## UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 19 · prototype

```
void UE::DatasmithInterchange::FDatasmithSketchUpMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality MaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242108)

<a id="sym-242113"></a>

## UE::DatasmithInterchange::FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithStdMaterialSelector.cpp, строка 18 · function

```
UE::DatasmithInterchange::FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector()
```

AST · строки 18–21

```
20 Записывает в bIsValid значение FPackageName::DoesPackageExist(Standard::OpaqueMaterialPath) && FPackageName::DoesPackageExist(Standard::TranslucentMaterialPath) && FPackageName::DoesPackageExist(Standard::EmissiveMaterialPath)
```

<a id="sym-242114"></a>

## UE::DatasmithInterchange::FDatasmithStdMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithStdMaterialSelector.cpp, строка 23 · function

```
const TCHAR * UE::DatasmithInterchange::FDatasmithStdMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

AST · строки 23–34

```
25 Выбор ветви — switch (MaterialType)
27   Ветка EDatasmithReferenceMaterialType::Transparent
28     Возвращает Standard::TranslucentMaterialPath
29   Ветка EDatasmithReferenceMaterialType::Emissive
30     Возвращает Standard::EmissiveMaterialPath
31   Ветка default
32     Возвращает Standard::OpaqueMaterialPath
```

<a id="sym-242115"></a>

## UE::DatasmithInterchange::FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithStdMaterialSelector.h, строка 15 · prototype

```
UE::DatasmithInterchange::FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector()
```

[Разбор связанной реализации](symbols-0243.md#sym-242113)

<a id="sym-242116"></a>

## UE::DatasmithInterchange::FDatasmithStdMaterialSelector::~FDatasmithStdMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithStdMaterialSelector.h, строка 16 · prototype

```
UE::DatasmithInterchange::FDatasmithStdMaterialSelector::~FDatasmithStdMaterialSelector()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242117"></a>

## UE::DatasmithInterchange::FDatasmithStdMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeReferenceMaterials/DatasmithStdMaterialSelector.h, строка 18 · prototype

```
const TCHAR * UE::DatasmithInterchange::FDatasmithStdMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242114)

<a id="sym-242118"></a>

## IDatasmithInterchangeModule::Get

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/DatasmithInterchangeModule.h, строка 23 · function

```
IDatasmithInterchangeModule & IDatasmithInterchangeModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IDatasmithInterchangeModule>(DATASMITHINTERCHANGE_MODULE_NAME)
```

<a id="sym-242119"></a>

## IDatasmithInterchangeModule::IsAvailable

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/DatasmithInterchangeModule.h, строка 33 · function

```
bool IDatasmithInterchangeModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHINTERCHANGE_MODULE_NAME)
```

<a id="sym-242120"></a>

## UInterchangeDatasmithAreaLightFactory::GetFactoryClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactory.h, строка 22 · prototype

```
UClass * UInterchangeDatasmithAreaLightFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241796)

<a id="sym-242121"></a>

## UInterchangeDatasmithAreaLightFactory::ProcessActor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactory.h, строка 31 · prototype

```
UObject * UInterchangeDatasmithAreaLightFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0242.md#sym-241797)

<a id="sym-242122"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetTypeName

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 23 · prototype

```
FString UInterchangeDatasmithAreaLightFactoryNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241798)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-242123"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetObjectClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 25 · prototype

```
UClass * UInterchangeDatasmithAreaLightFactoryNode::GetObjectClass() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241799)

<a id="sym-242124"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 29 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightType(EDatasmithAreaLightActorType & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241800)

<a id="sym-242125"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 32 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightType(const EDatasmithAreaLightActorType & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241802)

<a id="sym-242126"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 35 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightShape(EDatasmithAreaLightActorShape & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241803)

<a id="sym-242127"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 38 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightShape(const EDatasmithAreaLightActorShape & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241805)

<a id="sym-242128"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 41 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomDimensions(FVector2D & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241806)

<a id="sym-242129"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 44 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomDimensions(const FVector2D & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241807)

<a id="sym-242130"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensity

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 47 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensity(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241808)

<a id="sym-242131"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensity

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 50 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensity(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241809)

<a id="sym-242132"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensityUnits

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 53 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensityUnits(ELightUnits & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241810)

<a id="sym-242133"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensityUnits

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 56 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensityUnits(const ELightUnits & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241812)

<a id="sym-242134"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 59 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomColor(FLinearColor & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241813)

<a id="sym-242135"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 62 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomColor(const FLinearColor & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241814)

<a id="sym-242136"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomTemperature

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 65 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomTemperature(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241815)

<a id="sym-242137"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomTemperature

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 68 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomTemperature(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241816)

<a id="sym-242138"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESTexture

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 74 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESTexture(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241817)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Interchange | Node | Datasmith")
```

<a id="sym-242139"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESTexture

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 80 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESTexture(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241818)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Interchange | Node | Datasmith")
```

<a id="sym-242140"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomUseIESBrightness

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 83 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomUseIESBrightness(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241819)

<a id="sym-242141"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomUseIESBrightness

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 86 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomUseIESBrightness(const bool & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241820)

<a id="sym-242142"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESBrightnessScale

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 89 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESBrightnessScale(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241821)

<a id="sym-242143"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESBrightnessScale

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 92 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESBrightnessScale(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241822)

<a id="sym-242144"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomRotation

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 95 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomRotation(FRotator & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241823)

<a id="sym-242145"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomRotation

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 98 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomRotation(const FRotator & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241824)

<a id="sym-242146"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 101 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceRadius(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241825)

<a id="sym-242147"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 104 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceRadius(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241826)

<a id="sym-242148"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 107 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceLength(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241827)

<a id="sym-242149"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 110 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceLength(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241828)

<a id="sym-242150"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomAttenuationRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 113 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomAttenuationRadius(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241829)

<a id="sym-242151"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomAttenuationRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 116 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomAttenuationRadius(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241830)

<a id="sym-242152"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 119 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightInnerAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241831)

<a id="sym-242153"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 122 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightInnerAngle(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241832)

<a id="sym-242154"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 125 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightOuterAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241833)

<a id="sym-242155"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 128 · prototype

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightOuterAngle(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241834)

<a id="sym-242156"></a>

## UInterchangeDatasmithAreaLightFactoryNode::CopyWithObject

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightFactoryNode.h, строка 130 · prototype

```
void UInterchangeDatasmithAreaLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

[Разбор связанной реализации](symbols-0242.md#sym-241835)

<a id="sym-242157"></a>

## UInterchangeDatasmithAreaLightNode::GetTypeName

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 28 · function

```
FString UInterchangeDatasmithAreaLightNode::GetTypeName() const
```

AST · строки 28–32

```
30 Объявляет — const FString TypeName = TEXT("DatasmithAreaLightNode");
31 Возвращает TypeName
```

<a id="sym-242158"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 35 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomLightType(EDatasmithAreaLightActorType & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241836)

<a id="sym-242159"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 38 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomLightType(const EDatasmithAreaLightActorType & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241838)

<a id="sym-242160"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 41 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomLightShape(EDatasmithAreaLightActorShape & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241839)

<a id="sym-242161"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 44 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomLightShape(const EDatasmithAreaLightActorShape & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241841)

<a id="sym-242162"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 47 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomDimensions(FVector2D & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241842)

<a id="sym-242163"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 50 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomDimensions(const FVector2D & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241843)

<a id="sym-242164"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 53 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomColor(FLinearColor & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241844)

<a id="sym-242165"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 56 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomColor(const FLinearColor & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241845)

<a id="sym-242166"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 59 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSourceRadius(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241846)

<a id="sym-242167"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 62 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSourceRadius(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241847)

<a id="sym-242168"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 65 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSourceLength(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241848)

<a id="sym-242169"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 68 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSourceLength(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241849)

<a id="sym-242170"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 71 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSpotlightInnerAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241850)

<a id="sym-242171"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 74 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSpotlightInnerAngle(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241851)

<a id="sym-242172"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 77 · prototype

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSpotlightOuterAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241852)

<a id="sym-242173"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithAreaLightNode.h, строка 80 · prototype

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSpotlightOuterAngle(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241853)

<a id="sym-242174"></a>

## UInterchangeDatasmithPipeline::UInterchangeDatasmithPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithPipeline.h, строка 31 · prototype

```
UInterchangeDatasmithPipeline::UInterchangeDatasmithPipeline()
```

[Разбор связанной реализации](symbols-0242.md#sym-241947)

<a id="sym-242175"></a>

## UInterchangeDatasmithPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithPipeline.h, строка 60 · prototype

```
void UInterchangeDatasmithPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0242.md#sym-241949)

<a id="sym-242176"></a>

## UInterchangeDatasmithPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithPipeline.h, строка 61 · prototype

```
void UInterchangeDatasmithPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * InBaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0242.md#sym-241951)

<a id="sym-242177"></a>

## UInterchangeDatasmithPipeline::AdjustSettingsForContext

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithPipeline.h, строка 62 · prototype

```
void UInterchangeDatasmithPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0242.md#sym-241948)

<a id="sym-242178"></a>

## UInterchangeDatasmithPipeline::CanExecuteOnAnyThread

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithPipeline.h, строка 64 · function

```
bool UInterchangeDatasmithPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–68

```
67 Возвращает false
```

<a id="sym-242179"></a>

## UInterchangeDatasmithPipeline::PreImportTextureFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeDatasmithPipeline.h, строка 71 · prototype

```
void UInterchangeDatasmithPipeline::PreImportTextureFactoryNode(UInterchangeTextureFactoryNode * TextureFactoryNode) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241952)

<a id="sym-242180"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Create

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 17 · prototype

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Create()
```

[Разбор связанной реализации](symbols-0243.md#sym-242092)

<a id="sym-242181"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Destroy

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 18 · prototype

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Destroy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242093)

<a id="sym-242182"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Get

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 19 · prototype

```
FDatasmithReferenceMaterialManager & UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Get()
```

[Разбор связанной реализации](symbols-0243.md#sym-242094)

<a id="sym-242183"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetHostFromString

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 21 · prototype

```
FString UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetHostFromString(const FString & HostString)
```

[Разбор связанной реализации](symbols-0243.md#sym-242095)

<a id="sym-242184"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::RegisterSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 23 · prototype

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::RegisterSelector(const TCHAR * Host,TSharedPtr<FDatasmithReferenceMaterialSelector> Selector)
```

[Разбор связанной реализации](symbols-0243.md#sym-242096)

<a id="sym-242185"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::UnregisterSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 24 · prototype

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::UnregisterSelector(const TCHAR * Host)
```

[Разбор связанной реализации](symbols-0243.md#sym-242097)

<a id="sym-242186"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 26 · prototype

```
const TSharedPtr<FDatasmithReferenceMaterialSelector> UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::GetSelector(const TCHAR * Host) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242098)

<a id="sym-242187"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::~FDatasmithReferenceMaterialSelector

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 17 · prototype

```
UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::~FDatasmithReferenceMaterialSelector()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242188"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::IsValid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 19 · function

```
bool UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::IsValid() const
```

AST · строки 19–19

```
19 Возвращает bIsValid
```

<a id="sym-242189"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::GetMaterialPath

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 20 · function

```
const TCHAR * UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::GetMaterialPath(EDatasmithReferenceMaterialType MaterialType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-242190"></a>

## UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::PostImportProcess

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Public/InterchangeReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 22 · function

```
void UE::DatasmithInterchange::FDatasmithReferenceMaterialSelector::PostImportProcess(EDatasmithReferenceMaterialType MaterialType,EDatasmithReferenceMaterialQuality MaterialQuality,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-242191"></a>

## DatasmithRuntime::DeleteSceneComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 21 · prototype

```
void DatasmithRuntime::DeleteSceneComponent(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0243.md#sym-242206)

<a id="sym-242192"></a>

## DatasmithRuntime::DeleteActorRecursive

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 24 · prototype

```
void DatasmithRuntime::DeleteActorRecursive(UWorld * GameWorld,AActor * Actor)
```

[Разбор связанной реализации](symbols-0243.md#sym-242204)

Комментарий исходника

```
Recursively destroy actor from world. Children are deleted first.
```

<a id="sym-242193"></a>

## DatasmithRuntime::HideSceneComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 28 · prototype

```
void DatasmithRuntime::HideSceneComponent(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0243.md#sym-242205)

Комментарий исходника

```
Set scene component's visibility to false and remove geometry from static mesh component
Call before deletion to ensure no asset is used
```

<a id="sym-242194"></a>

## DatasmithRuntime::FSceneImporter::ProcessActorElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 30 · function

```
void DatasmithRuntime::FSceneImporter::ProcessActorElement(const TSharedPtr<IDatasmithActorElement> & ActorElement,FSceneGraphId ParentId)
```

AST · строки 30–72

```
32 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessActorElement)
34 Объявляет — FActorData& ActorData = FindOrAddActorData(ActorElement);
36 Если (ActorData.HasState(EAssetState::Processed))
38   Завершает вызов без значения
41 Записывает в ActorData.ParentId значение ParentId
42 Записывает в ActorData.WorldTransform значение FTransform(ActorElement->GetRotation(), ActorElement->GetTranslation(), ActorElement->GetScale()) * RootComponent->GetComponentTransform()
44 Объявляет — bool bProcessSuccessful = false;
46 Если (ActorElement->IsA(EDatasmithElementType::StaticMeshActor))
48   Объявляет — IDatasmithMeshActorElement* MeshActorElement = static_cast<IDatasmithMeshActorElement*>(ActorElement.Get());
50   Записывает в ActorData.Type значение EDataType::MeshActor
51   Записывает в bProcessSuccessful значение ProcessMeshActorData(ActorData, MeshActorElement)
53 Иначе
53   Если (ActorElement->IsA(EDatasmithElementType::Light))
55     Объявляет — IDatasmithLightActorElement* LightActorElement = static_cast<IDatasmithLightActorElement*>(ActorElement.Get());
57     Записывает в ActorData.Type значение EDataType::LightActor
58     Записывает в bProcessSuccessful значение ProcessLightActorData(ActorData, LightActorElement)
60   Иначе
60     Если (ActorElement->IsA(EDatasmithElementType::Camera))
62       Объявляет — IDatasmithCameraActorElement* CameraElement = static_cast<IDatasmithCameraActorElement*>(ActorElement.Get());
64       Записывает в bProcessSuccessful значение ProcessCameraActorData(ActorData, CameraElement)
67 Если (!bProcessSuccessful)
69   Вызывает CreateActorComponent(ActorData, ActorElement)
70   Вызывает ActorData.AddState(EAssetState::Processed | EAssetState::Completed)
```

<a id="sym-242195"></a>

## DatasmithRuntime::FSceneImporter::DeleteComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 74 · function

```
bool DatasmithRuntime::FSceneImporter::DeleteComponent(FActorData & ActorData)
```

AST · строки 74–131

```
77 Если (ActorData.AssetId != INDEX_NONE && AssetDataList.Contains(ActorData.AssetId))
79   Вызывает RemoveFromReferencer(&AssetDataList[ActorData.AssetId].ElementId, ActorData.ElementId)
82 Если (USceneComponent* SceneComponent = ActorData.GetObject<USceneComponent>())
84   Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None)
86     Объявляет — USceneComponent* ParentComponent = SceneComponent->GetAttachmentRoot();
88     Объявляет — AActor* Actor = SceneComponent->GetOwner();
90     Если (ParentComponent->GetOwner() == Actor)
92       Объявляет — TArray<USceneComponent*> Children = SceneComponent->GetAttachChildren();
94       Перебор — for (USceneComponent* ChildComponent : Children)
96         Вызывает ChildComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
97         Вызывает ChildComponent->AttachToComponent(ParentComponent, FAttachmentTransformRules::KeepRelativeTransform)
100       Вызывает DeleteSceneComponent(SceneComponent)
102     Иначе
104       Объявляет — AActor* ParentActor = ParentComponent->GetOwner();
106       Объявляет — TArray<AActor*> ChildActors;
107       Вызывает Actor->GetAttachedActors(ChildActors)
109       Перебор — for (AActor* ChildActor : ChildActors)
111         Вызывает ChildActor->DetachFromActor(FDetachmentTransformRules::KeepRelativeTransform)
112         Вызывает ChildActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform)
115       Вызывает RootComponent->GetOwner()->GetWorld()->EditorDestroyActor(Actor, true)
118   Иначе
118     Если (SceneComponent->GetAttachmentRoot() == RootComponent.Get())
120       Вызывает DeleteSceneComponent(SceneComponent)
123   Вызывает ActorData.Object.Reset()
125   Обновляет TasksToComplete операцией |= с EWorkerTask::GarbageCollect
127   Возвращает true
130 Возвращает false
```

<a id="sym-242196"></a>

## DatasmithRuntime::FSceneImporter::DeleteData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 133 · function

```
bool DatasmithRuntime::FSceneImporter::DeleteData()
```

AST · строки 133–193

```
136 Вызывает FlushRenderingCommands()
138 Объявляет — bool bGarbageCollect = false;
140 Объявляет — TArray<AActor*> ChildActors;
141 Вызывает RootComponent->GetOwner()->GetAttachedActors(ChildActors)
144 Объявляет — bool bHasHierarchy = Algo::AnyOf(ChildActors, [](const AActor* ChildActor){ return ChildActor->ActorHasTag(RuntimeTag); });
147 Если (bHasHierarchy)
150   Перебор — for (TPair< FSceneGraphId, FActorData >& Pair : ActorDataList)
152     Вызывает Pair.Value.Object.Reset()
155   Объявляет — UWorld* GameWorld = RootComponent->GetOwner()->GetWorld();
157   Перебор — for (AActor* ChildActor : ChildActors)
160     Если (ChildActor->ActorHasTag(RuntimeTag))
162       Вызывает ChildActor->DetachFromActor(FDetachmentTransformRules::KeepRelativeTransform)
163       Вызывает DeleteActorRecursive(GameWorld, ChildActor)
167   Объявляет — TArray<USceneComponent*> SceneComponents = RootComponent->GetAttachChildren();
168   Перебор — for (USceneComponent* SceneComponent : SceneComponents)
171     Если (SceneComponent->ComponentHasTag(RuntimeTag))
173       Вызывает DeleteSceneComponent(SceneComponent)
177   Записывает в bGarbageCollect значение true
179 Иначе
181   Перебор — for (TPair< FSceneGraphId, FActorData >& Pair : ActorDataList)
183     Обновляет bGarbageCollect операцией |= с DeleteComponent(Pair.Value)
187 Перебор — for (TPair< FSceneGraphId, FAssetData >& Entry : AssetDataList)
189   Обновляет bGarbageCollect операцией |= с DeleteAsset(Entry.Value)
192 Возвращает bGarbageCollect
```

<a id="sym-242197"></a>

## DatasmithRuntime::FSceneImporter::DeleteData::__anond2bc0bbb0102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 144 · function

```
DatasmithRuntime::FSceneImporter::DeleteData::__anond2bc0bbb0102(const AActor* ChildActor)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — []
144 Возвращает ChildActor->ActorHasTag(RuntimeTag)
```

<a id="sym-242198"></a>

## DatasmithRuntime::FSceneImporter::ProcessCameraActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 195 · function

```
bool DatasmithRuntime::FSceneImporter::ProcessCameraActorData(FActorData & ActorData,IDatasmithCameraActorElement * CameraElement)
```

AST · строки 195–297

```
197 Если (ActorData.HasState(EAssetState::Processed) || ActorData.Object.IsValid())
199   Вызывает ActorData.AddState(EAssetState::Processed)
200   Возвращает true
203 Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None)
205   Объявляет — UCineCameraComponent* CameraComponent = ActorData.GetObject<UCineCameraComponent>();
207   Если (CameraComponent == nullptr)
209     Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None)
211       Объявляет — UWorld* World = RootComponent->GetOwner()->GetWorld();
213       Объявляет — ACineCameraActor* CameraActor = Cast< ACineCameraActor >( World->SpawnActor( ACineCameraActor::StaticClass(), nullptr, nullptr ) );
214       Вызывает RenameObject(CameraActor, CameraElement->GetName())
215       Ветка препроцессора — #if WITH_EDITOR
216         Вызывает CameraActor->SetActorLabel(CameraElement->GetLabel())
218       Записывает в CameraComponent значение CameraActor->GetCineCameraComponent()
220     Иначе
222       Объявляет — FName ComponentName = NAME_None;
223       Записывает в ComponentName значение MakeUniqueObjectName(RootComponent->GetOwner(), UCineCameraComponent::StaticClass(), CameraElement->GetLabel())
224       Записывает в CameraComponent значение NewObject< UCineCameraComponent >(RootComponent->GetOwner(), ComponentName)
227     Записывает в ActorData.Object значение CameraComponent
235   Записывает в CameraComponent->Filmback.SensorWidth значение CameraElement->GetSensorWidth()
236   Записывает в CameraComponent->Filmback.SensorHeight значение CameraElement->GetSensorWidth() / CameraElement->GetSensorAspectRatio()
237   Записывает в CameraComponent->LensSettings.MaxFStop значение 32.0f
238   Записывает в CameraComponent->CurrentFocalLength значение CameraElement->GetFocalLength()
239   Записывает в CameraComponent->CurrentAperture значение CameraElement->GetFStop()
241   Записывает в CameraComponent->FocusSettings.FocusMethod значение CameraElement->GetEnableDepthOfField() ? ECameraFocusMethod::Manual : ECameraFocusMethod::DoNotOverride
242   Записывает в CameraComponent->FocusSettings.ManualFocusDistance значение CameraElement->GetFocusDistance()
244   Если (const IDatasmithPostProcessElement* PostProcess = CameraElement->GetPostProcess().Get())
246     Объявляет — FPostProcessSettings& PostProcessSettings = CameraComponent->PostProcessSettings;
248     Если ( !FMath::IsNearlyEqual( PostProcess->GetTemperature(), 6500.f ) )
250       Записывает в PostProcessSettings.bOverride_WhiteTemp значение true
251       Записывает в PostProcessSettings.WhiteTemp значение PostProcess->GetTemperature()
254     Если ( PostProcess->GetVignette() > 0.f )
256       Записывает в PostProcessSettings.bOverride_VignetteIntensity значение true
257       Записывает в PostProcessSettings.VignetteIntensity значение PostProcess->GetVignette()
260     Если ( !FMath::IsNearlyEqual( PostProcess->GetSaturation(), 1.f ) )
262       Записывает в PostProcessSettings.bOverride_ColorSaturation значение true
263       Записывает в PostProcessSettings.ColorSaturation.W значение PostProcess->GetSaturation()
266     Если ( PostProcess->GetCameraISO() > 0.f || PostProcess->GetCameraShutterSpeed() > 0.f || PostProcess->GetDepthOfFieldFstop() > 0.f )
268       Записывает в PostProcessSettings.bOverride_AutoExposureMethod значение true
269       Записывает в PostProcessSettings.AutoExposureMethod значение EAutoExposureMethod::AEM_Manual
271       Если ( PostProcess->GetCameraISO() > 0.f )
273         Записывает в PostProcessSettings.bOverride_CameraISO значение true
274         Записывает в PostProcessSettings.CameraISO значение PostProcess->GetCameraISO()
277       Если ( PostProcess->GetCameraShutterSpeed() > 0.f )
279         Записывает в PostProcessSettings.bOverride_CameraShutterSpeed значение true
280         Записывает в PostProcessSettings.CameraShutterSpeed значение PostProcess->GetCameraShutterSpeed()
283       Если ( PostProcess->GetDepthOfFieldFstop() > 0.f )
285         Записывает в PostProcessSettings.bOverride_DepthOfFieldFstop значение true
286         Записывает в PostProcessSettings.DepthOfFieldFstop значение PostProcess->GetDepthOfFieldFstop()
292 Вызывает FinalizeComponent(ActorData)
294 Вызывает ActorData.SetState(EAssetState::Processed | EAssetState::Completed)
296 Возвращает true
```

<a id="sym-242199"></a>

## DatasmithRuntime::FSceneImporter::FindOrAddActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 299 · function

```
FActorData & DatasmithRuntime::FSceneImporter::FindOrAddActorData(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

Границы Ctags · строки 299–313

```
301 Объявляет — FSceneGraphId ElementId = ActorElement->GetNodeId();
303 Если (!Elements.Contains(ElementId))
305   Вызывает Elements.Add(ElementId, ActorElement)
307   Объявляет — FActorData ActorData(ElementId);
308   Возвращает ActorDataList.Emplace(ElementId, MoveTemp(ActorData))
311 Вызывает ensure(ActorDataList.Contains(ElementId))
312 Возвращает ActorDataList[ElementId]
```

<a id="sym-242200"></a>

## DatasmithRuntime::FSceneImporter::CreateActorComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 315 · function

```
void DatasmithRuntime::FSceneImporter::CreateActorComponent(FActorData & ActorData,const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

AST · строки 315–401

```
317 Объявляет — const bool bBuildHierarchy = ImportOptions.BuildHierarchy == EBuildHierarchyMethod::Unfiltered || (ImportOptions.BuildHierarchy == EBuildHierarchyMethod::Simplified && ActorElement->GetChildrenCount() > 0);
318 Если (!bBuildHierarchy)
320   Вызывает ActorData.SetState(EAssetState::Skipped)
321   Завершает вызов без значения
324 Объявляет — bool bMustProcess = true;
326 Если (ImportOptions.BuildHierarchy == EBuildHierarchyMethod::Simplified)
328   Объявляет — TFunction<bool(const TSharedPtr< IDatasmithActorElement >&)> MustKeep;
329   Записывает в MustKeep значение [this, &MustKeep](const TSharedPtr< IDatasmithActorElement >& ActorElementToCheck) -> bool { for (int32 Index = 0; Index < ActorElementToCheck->GetChildrenCount(); ++Index) { if (MustKeep(ActorElementToCheck->GetChild(Index))) { return true; } } const bool bMustKeep = ActorElementToCheck->IsA(EDatasmithElementType::Camera) || ActorElementToCheck->IsA(EDatasmithElementType::Light) || ActorElementToCheck->IsA(EDatasmithElementType::StaticMeshActor); if (!bMustKeep) { FActorData& LocalActorData = this->FindOrAddActorData(ActorElementToCheck); LocalActorData.SetState(EAssetState::Processed | EAssetState::Completed | EAssetState::Skipped); } return bMustKeep; }
352   Записывает в bMustProcess значение MustKeep(ActorElement)
354   Если (bMustProcess && ActorElement->GetChildrenCount() == 1 && ActorElement->GetChild(0)->GetChildrenCount() == 0)
356     Вызывает ActorElement->GetChild(0)->SetIsAComponent(false)
357     Вызывает ActorData.SetState(EAssetState::Skipped)
358     Записывает в bMustProcess значение false
362 Если (bMustProcess)
364   Объявляет — USceneComponent* SceneComponent = ActorData.GetObject<USceneComponent>();
366   Если (SceneComponent == nullptr)
368     Объявляет — AActor* Actor = RootComponent->GetOwner()->GetWorld()->SpawnActor(AActor::StaticClass(), nullptr, nullptr);
369     Вызывает RenameObject(Actor, ActorElement->GetName())
370     Ветка препроцессора — #if WITH_EDITOR
371       Вызывает Actor->SetActorLabel( ActorElement->GetLabel() )
374     Вызывает Actor->Tags.Empty(ActorElement->GetTagsCount())
375     Цикл — for (int32 Index = 0; Index < ActorElement->GetTagsCount(); ++Index)
377       Вызывает Actor->Tags.Add(ActorElement->GetTag(Index))
382     Записывает в SceneComponent значение Actor->GetRootComponent()
384     Если ( !SceneComponent )
386       Записывает в SceneComponent значение NewObject< USceneComponent >( Actor, USceneComponent::StaticClass(), ActorElement->GetLabel(), RF_Transactional )
388       Вызывает Actor->AddInstanceComponent( SceneComponent )
389       Вызывает Actor->SetRootComponent( SceneComponent )
392     Записывает в ActorData.Object значение TWeakObjectPtr<UObject>(SceneComponent)
394   Иначе
394     Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && SceneComponent->GetOwner()->GetRootComponent() == SceneComponent)
396       Вызывает RenameObject(SceneComponent->GetOwner(), ActorElement->GetName())
399   Вызывает FinalizeComponent(ActorData)
```

<a id="sym-242201"></a>

## DatasmithRuntime::FSceneImporter::CreateActorComponent::__anond2bc0bbb0202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 330 · function

```
bool DatasmithRuntime::FSceneImporter::CreateActorComponent::__anond2bc0bbb0202(const TSharedPtr< IDatasmithActorElement >& ActorElementToCheck)
```

Лямбда AST · строки 330–350

```
329 Захват лямбды — [this, &MustKeep]
331 Цикл — for (int32 Index = 0; Index < ActorElementToCheck->GetChildrenCount(); ++Index)
333   Если (MustKeep(ActorElementToCheck->GetChild(Index)))
335     Возвращает true
339 Объявляет — const bool bMustKeep = ActorElementToCheck->IsA(EDatasmithElementType::Camera) || ActorElementToCheck->IsA(EDatasmithElementType::Light) || ActorElementToCheck->IsA(EDatasmithElementType::StaticMeshActor);
343 Если (!bMustKeep)
345   Объявляет — FActorData& LocalActorData = this->FindOrAddActorData(ActorElementToCheck);
346   Вызывает LocalActorData.SetState(EAssetState::Processed | EAssetState::Completed | EAssetState::Skipped)
349 Возвращает bMustKeep
```

<a id="sym-242202"></a>

## DatasmithRuntime::FSceneImporter::FinalizeComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 403 · function

```
void DatasmithRuntime::FSceneImporter::FinalizeComponent(FActorData & ActorData)
```

AST · строки 403–503

```
405 Объявляет — USceneComponent* SceneComponent = ActorData.GetObject<USceneComponent>();
406 Если (!SceneComponent)
408   Завершает вызов без значения
411 Если (SceneComponent->IsRegistered())
413   Вызывает SceneComponent->UnregisterComponent()
417 Объявляет — FSceneGraphId ParentId = ActorData.ParentId;
418 Цикл с условием — while (ParentId != DirectLink::InvalidId && ActorDataList[ParentId].HasState(EAssetState::Skipped))
420   Записывает в ParentId значение ActorDataList[ParentId].ParentId
423 Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && ParentId != DirectLink::InvalidId)
426   Если (ActorDataList[ParentId].GetObject<USceneComponent>() == nullptr)
428     Объявляет — FActionTaskFunction FinalizeComponentFunc = [this,ParentId](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { FActorData& ActorData = ActorDataList[Referencer.GetId()]; if (ActorDataList[ParentId].GetObject<USceneComponent>() == nullptr) { return EActionResult::Retry; } this->FinalizeComponent(ActorData); return EActionResult::Succeeded; };
442     Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { FinalizeComponentFunc, { EDataType::Actor, ActorData.ElementId, 0 } })
443     Обновляет TasksToComplete операцией |= с EWorkerTask::ComponentFinalize
445     Завершает вызов без значения
449 Объявляет — const bool bUseParent = ParentId != DirectLink::InvalidId && ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None;
450 Объявляет — USceneComponent* ParentComponent = bUseParent ? ActorDataList[ParentId].GetObject<USceneComponent>() : RootComponent.Get();
452 Если (ParentComponent)
454   Объявляет — const IDatasmithActorElement* ActorElement = static_cast<IDatasmithActorElement*>(Elements[ActorData.ElementId].Get());
456   Объявляет — const FTransform ParentToWorld = ParentComponent->GetComponentToWorld();
457   Объявляет — const FTransform RelativeTransform = ActorData.WorldTransform.GetRelativeTransform(ParentToWorld);
459   Вызывает SceneComponent->SetRelativeTransform( RelativeTransform )
460   Вызывает SceneComponent->SetVisibility(ActorElement->GetVisibility())
461   Вызывает SceneComponent->SetMobility( EComponentMobility::Movable )
463   Если (SceneComponent->GetAttachParent() != ParentComponent)
465     Вызывает SceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
466     Вызывает SceneComponent->AttachToComponent( ParentComponent, FAttachmentTransformRules::KeepRelativeTransform )
469   Вызывает SceneComponent->ComponentTags.Empty(ActorElement->GetTagsCount())
470   Цикл — for (int32 Index = 0; Index < ActorElement->GetTagsCount(); ++Index)
472     Вызывает SceneComponent->ComponentTags.Add(ActorElement->GetTag(Index))
475   Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None)
477     Если (ActorElement->IsAComponent())
479       Вызывает RenameObject(SceneComponent, ActorElement->GetName(), ParentComponent->GetOwner())
481     Иначе
481       Если (SceneComponent->GetOwner() == RootComponent->GetOwner() && SceneComponent->GetOwner() != ParentComponent->GetOwner())
483         Вызывает RenameObject(SceneComponent, ActorElement->GetName(), ParentComponent->GetOwner())
486     Вызывает SceneComponent->GetOwner()->AddInstanceComponent(SceneComponent)
489     Если (SceneComponent->GetOwner() != RootComponent->GetOwner() && !SceneComponent->GetOwner()->ActorHasTag(RuntimeTag))
491       Вызывает SceneComponent->GetOwner()->Tags.Add(RuntimeTag)
495   Вызывает SceneComponent->RegisterComponentWithWorld(RootComponent->GetOwner()->GetWorld())
497 Иначе
499   Вызывает ensure(false)
502 Вызывает ApplyMetadata(ActorData.MetadataId, SceneComponent)
```

<a id="sym-242203"></a>

## DatasmithRuntime::FSceneImporter::FinalizeComponent::__anond2bc0bbb0302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 429 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::FinalizeComponent::__anond2bc0bbb0302(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 429–440

```
428 Захват лямбды — [this,ParentId]
430 Объявляет — FActorData& ActorData = ActorDataList[Referencer.GetId()];
432 Если (ActorDataList[ParentId].GetObject<USceneComponent>() == nullptr)
434   Возвращает EActionResult::Retry
437 Вызывает this->FinalizeComponent(ActorData)
439 Возвращает EActionResult::Succeeded
```

<a id="sym-242204"></a>

## DatasmithRuntime::DeleteActorRecursive

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 505 · function

```
void DatasmithRuntime::DeleteActorRecursive(UWorld * GameWorld,AActor * Actor)
```

AST · строки 505–537

```
507 Объявляет — TArray<AActor*> ChildActors;
508 Вызывает Actor->GetAttachedActors(ChildActors)
510 Перебор — for (AActor* ChildActor : ChildActors)
512   Если (ChildActor->ActorHasTag(RuntimeTag))
514     Вызывает ChildActor->DetachFromActor(FDetachmentTransformRules::KeepRelativeTransform)
515     Вызывает DeleteActorRecursive(GameWorld, ChildActor)
519 Если (USceneComponent* RootComponent = Actor->GetRootComponent())
521   Объявляет — TArray<USceneComponent*> SceneComponents = RootComponent->GetAttachChildren();
522   Перебор — for (USceneComponent* SceneComponent : SceneComponents)
525     Если (SceneComponent->ComponentHasTag(RuntimeTag))
527       Вызывает DeleteSceneComponent(SceneComponent)
532 Вызывает ensure(GameWorld->DestroyActor(Actor))
536 Вызывает Actor->UObject::Rename( nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
```

<a id="sym-242205"></a>

## DatasmithRuntime::HideSceneComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 539 · function

```
void DatasmithRuntime::HideSceneComponent(USceneComponent * SceneComponent)
```

AST · строки 539–555

```
541 Если (SceneComponent)
543   Вызывает SceneComponent->SetVisibility(false)
545   Если (UStaticMeshComponent* MeshComponent = Cast< UStaticMeshComponent >(SceneComponent))
547     Вызывает MeshComponent->OverrideMaterials.Reset()
548     Вызывает MeshComponent->SetStaticMesh(nullptr)
549     Вызывает MeshComponent->ReleaseResources()
552   Вызывает SceneComponent->MarkRenderStateDirty()
553   Вызывает SceneComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-242206"></a>

## DatasmithRuntime::DeleteSceneComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 557 · function

```
void DatasmithRuntime::DeleteSceneComponent(USceneComponent * SceneComponent)
```

AST · строки 557–567

```
559 Вызывает SceneComponent->UnregisterComponent()
561 Вызывает SceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
563 Вызывает SceneComponent->ClearFlags(RF_AllFlags)
564 Вызывает SceneComponent->SetFlags(RF_Transient)
566 Вызывает SceneComponent->MarkAsGarbage()
```

<a id="sym-242207"></a>

## DatasmithRuntime::RenameObject

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 569 · function

```
void DatasmithRuntime::RenameObject(UObject * Object,const TCHAR * DesiredName,UObject * NewOwner)
```

AST · строки 569–583

```
571 Объявляет — FString ObjectName(DesiredName);
574 Если (!ObjectName.IsEmpty())
576   Если (!Object->Rename(DesiredName, NewOwner, REN_Test))
578     Записывает в ObjectName значение MakeUniqueObjectName(Object->GetOuter(), Object->GetClass(), DesiredName).ToString()
582 Вызывает Object->Rename(ObjectName.IsEmpty() ? nullptr : *ObjectName, NewOwner, REN_NonTransactional | REN_DontCreateRedirectors)
```

<a id="sym-242208"></a>

## DatasmithRuntime::CreateComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ActorImporter.cpp, строка 585 · function

```
USceneComponent * DatasmithRuntime::CreateComponent(FActorData & ActorData,UClass * Class,AActor * Owner)
```

AST · строки 585–606

```
587 Объявляет — USceneComponent* SceneComponent = ActorData.GetObject<USceneComponent>();
589 Если (SceneComponent == nullptr)
591   Записывает в SceneComponent значение NewObject< USceneComponent >(Owner, Class, NAME_None)
592   Если (SceneComponent == nullptr)
594     Возвращает nullptr
597   Вызывает SceneComponent->SetMobility(EComponentMobility::Movable)
600   Вызывает SceneComponent->ComponentTags.Add(RuntimeTag)
602   Записывает в ActorData.Object значение TWeakObjectPtr<UObject>(SceneComponent)
605 Возвращает SceneComponent
```

<a id="sym-242209"></a>

## ADatasmithRuntimeActor::bImportingScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 30 · prototype

```
std::atomic_bool ADatasmithRuntimeActor::bImportingScene(false)
```

Комментарий исходника

```
Use to force sequential update of game content
```

<a id="sym-242210"></a>

## ADatasmithRuntimeActor::OnStartupModule

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 34 · function

```
void ADatasmithRuntimeActor::OnStartupModule()
```

AST · строки 34–37

```
36 Записывает в TranslationThread значение MakeUnique<DatasmithRuntime::FTranslationThread>()
```

<a id="sym-242211"></a>

## ADatasmithRuntimeActor::OnShutdownModule

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 39 · function

```
void ADatasmithRuntimeActor::OnShutdownModule()
```

Передаёт управление TranslationThread.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает TranslationThread.Reset()
```

<a id="sym-242212"></a>

## ADatasmithRuntimeActor::ADatasmithRuntimeActor

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 44 · function

```
ADatasmithRuntimeActor::ADatasmithRuntimeActor()
```

AST · строки 44–58

```
45 Инициализирует — : LoadedScene(EmptyScene) , bNewScene(false) , bReceivingStarted(false) , bReceivingEnded(false)
50 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("DatasmithRuntimeComponent"))
51 Вызывает AddInstanceComponent( RootComponent )
52 Вызывает RootComponent->SetMobility(EComponentMobility::Movable)
53 Записывает в RootComponent->Bounds значение DefaultBounds
55 Записывает в PrimaryActorTick.bCanEverTick значение true
56 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
57 Записывает в PrimaryActorTick.TickInterval значение 0.1f
```

<a id="sym-242213"></a>

## ADatasmithRuntimeActor::Tick

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 60 · function

```
void ADatasmithRuntimeActor::Tick(float DeltaTime)
```

AST · строки 60–96

```
62 Если (SceneElement.IsValid() && bReceivingStarted && bReceivingEnded)
64   Вызывает UE_LOGF(LogDatasmithRuntime, Log, "ADatasmithRuntimeActor::Tick - Process scene's changes")
67   Если (!bImportingScene.exchange(true))
69     Если (Translator.IsValid())
71       Вызывает SceneImporter->SetTranslator(Translator)
72       Вызывает ApplyNewScene()
74     Иначе
74       Если (bNewScene == true)
76         Вызывает ApplyNewScene()
78       Иначе
80         Записывает в bBuilding значение true
82         Вызывает SceneImporter->IncrementalUpdate(SceneElement.ToSharedRef(), UpdateContext)
83         Вызывает UpdateContext.Additions.Empty()
84         Вызывает UpdateContext.Deletions.Empty()
85         Вызывает UpdateContext.Updates.Empty()
87         Вызывает SceneElement.Reset()
90     Записывает в bReceivingStarted значение false
91     Записывает в bReceivingEnded значение false
95 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-242214"></a>

## ADatasmithRuntimeActor::BeginPlay

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 98 · function

```
void ADatasmithRuntimeActor::BeginPlay()
```

AST · строки 98–108

```
100 Вызывает Super::BeginPlay()
103 Записывает в SceneImporter значение MakeShared< DatasmithRuntime::FSceneImporter >( this )
106 Записывает в DirectLinkHelper значение MakeShared< DatasmithRuntime::FDestinationProxy >( this )
107 Вызывает DirectLinkHelper->RegisterDestination(*GetName())
```

<a id="sym-242215"></a>

## ADatasmithRuntimeActor::EndPlay

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 110 · function

```
void ADatasmithRuntimeActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 110–124

```
112 Вызывает Reset()
115 Вызывает DirectLinkHelper->UnregisterDestination()
116 Вызывает DirectLinkHelper.Reset()
119 Вызывает SceneImporter.Reset()
120 Вызывает SceneElement.Reset()
121 Вызывает Translator.Reset()
123 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-242216"></a>

## ADatasmithRuntimeActor::OnOpenDelta

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 126 · function

```
void ADatasmithRuntimeActor::OnOpenDelta()
```

AST · строки 126–146

```
128 Если (!IsInGameThread())
131   Цикл с условием — while (bReceivingStarted)
133     Вызывает FPlatformProcess::SleepNoStats(0.1f)
137 Вызывает UE_LOGF(LogDatasmithRuntime, Log, "ADatasmithRuntimeActor::OnOpenDelta")
138 Записывает в bNewScene значение false
139 Записывает в bReceivingStarted значение Translator.IsValid() || DirectLinkHelper.IsValid()
140 Если (DirectLinkHelper.IsValid())
142   Записывает в SceneElement значение DirectLinkHelper->GetScene()
144 Записывает в bReceivingEnded значение false
145 Обновляет ElementDeltaStep операцией = /*ElementsCount > 0 ? 1.f / (float)ElementsCount : 0.f*/ с 0.f
```

<a id="sym-242217"></a>

## ADatasmithRuntimeActor::OnNewScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 148 · function

```
void ADatasmithRuntimeActor::OnNewScene(const DirectLink::FSceneIdentifier & SceneId)
```

AST · строки 148–152

```
150 Вызывает UE_LOGF(LogDatasmithRuntime, Log, "ADatasmithRuntimeActor::OnNewScene")
151 Записывает в bNewScene значение true
```

<a id="sym-242218"></a>

## ADatasmithRuntimeActor::OnAddElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 154 · function

```
void ADatasmithRuntimeActor::OnAddElement(DirectLink::FSceneGraphId ElementId,TSharedPtr<IDatasmithElement> Element)
```

AST · строки 154–161

```
156 Обновляет Progress операцией += с ElementDeltaStep
157 Если (bNewScene == false)
159   Вызывает UpdateContext.Additions.Add(Element)
```

<a id="sym-242219"></a>

## ADatasmithRuntimeActor::OnRemovedElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 163 · function

```
void ADatasmithRuntimeActor::OnRemovedElement(DirectLink::FSceneGraphId ElementId)
```

AST · строки 163–167

```
165 Обновляет Progress операцией += с ElementDeltaStep
166 Вызывает UpdateContext.Deletions.Add(ElementId)
```

<a id="sym-242220"></a>

## ADatasmithRuntimeActor::OnChangedElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 169 · function

```
void ADatasmithRuntimeActor::OnChangedElement(DirectLink::FSceneGraphId ElementId,TSharedPtr<IDatasmithElement> Element)
```

AST · строки 169–173

```
171 Обновляет Progress операцией += с ElementDeltaStep
172 Вызывает UpdateContext.Updates.Add(Element)
```

<a id="sym-242221"></a>

## ADatasmithRuntimeActor::IsConnected

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 175 · function

```
bool ADatasmithRuntimeActor::IsConnected()
```

AST · строки 175–178

```
177 Возвращает DirectLinkHelper.IsValid() ? DirectLinkHelper->IsConnected() : false
```

<a id="sym-242222"></a>

## ADatasmithRuntimeActor::GetSourceName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 180 · function

```
FString ADatasmithRuntimeActor::GetSourceName()
```

AST · строки 180–183

```
182 Возвращает DirectLinkHelper.IsValid() ? DirectLinkHelper->GetSourceName() : FString()
```

<a id="sym-242223"></a>

## ADatasmithRuntimeActor::OpenConnectionWithIndex

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 185 · function

```
bool ADatasmithRuntimeActor::OpenConnectionWithIndex(int32 SourceIndex)
```

AST · строки 185–206

```
187 Объявляет — using namespace DatasmithRuntime;
189 Если (DirectLinkHelper.IsValid() && DirectLinkHelper->CanConnect())
191   Объявляет — const TArray<FDatasmithRuntimeSourceInfo>& SourcesList = FDestinationProxy::GetListOfSources();
193   Если (SourcesList.IsValidIndex(SourceIndex))
195     Возвращает DirectLinkHelper->OpenConnection(SourcesList[SourceIndex].SourceHandle)
197   Иначе
197     Если (SourceIndex == INDEX_NONE)
199       Вызывает CloseConnection()
200       Вызывает Reset()
201       Возвращает true
205 Возвращает false
```

<a id="sym-242224"></a>

## ADatasmithRuntimeActor::GetSourceIndex

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 208 · function

```
int32 ADatasmithRuntimeActor::GetSourceIndex()
```

AST · строки 208–226

```
210 Объявляет — using namespace DatasmithRuntime;
212 Если (DirectLinkHelper.IsValid() && DirectLinkHelper->IsConnected())
214   Объявляет — const TArray<FDatasmithRuntimeSourceInfo>& SourcesList = FDestinationProxy::GetListOfSources();
216   Объявляет — const int32 SourceIndex = SourcesList.IndexOfByPredicate( [SourceHandle = DirectLinkHelper->GetConnectedSourceHandle()](const FDatasmithRuntimeSourceInfo& SourceInfo) -> bool { return SourceInfo.SourceHandle == SourceHandle; });
222   Возвращает SourceIndex
225 Возвращает INDEX_NONE
```

<a id="sym-242225"></a>

## ADatasmithRuntimeActor::GetSourceIndex::__anonc402f7530102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 218 · function

```
bool ADatasmithRuntimeActor::GetSourceIndex::__anonc402f7530102(const FDatasmithRuntimeSourceInfo& SourceInfo)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [SourceHandle = DirectLinkHelper->GetConnectedSourceHandle()]
219 Возвращает SourceInfo.SourceHandle == SourceHandle
```

<a id="sym-242226"></a>

## ADatasmithRuntimeActor::CloseConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 228 · function

```
void ADatasmithRuntimeActor::CloseConnection()
```

AST · строки 228–235

```
230 Если (DirectLinkHelper.IsValid() && DirectLinkHelper->IsConnected())
232   Вызывает DirectLinkHelper->CloseConnection()
233   Вызывает Reset()
```

<a id="sym-242227"></a>

## ADatasmithRuntimeActor::OnCloseDelta

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 237 · function

```
void ADatasmithRuntimeActor::OnCloseDelta()
```

AST · строки 237–247

```
240 Если (!bReceivingStarted)
242   Вызывает ensure(false)
243   Завершает вызов без значения
246 Записывает в bReceivingEnded значение DirectLinkHelper.IsValid() || Translator.IsValid()
```

<a id="sym-242228"></a>

## ADatasmithRuntimeActor::ApplyNewScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 249 · function

```
void ADatasmithRuntimeActor::ApplyNewScene()
```

AST · строки 249–265

```
251 Вызывает TRACE_BOOKMARK(TEXT("Load started - %s"), SceneElement->GetName())
253 Вызывает UE_LOGF(LogDatasmithRuntime, Log, "ADatasmithRuntimeActor::ApplyNewScene")
255 Вызывает SceneImporter->Reset(true)
257 Записывает в RootComponent->Bounds значение DefaultBounds
259 Записывает в bBuilding значение true
260 Записывает в Progress значение 0.f
261 Записывает в LoadedScene значение SceneElement->GetName()
262 Вызывает SceneImporter->StartImport( SceneElement.ToSharedRef(), ImportOptions )
264 Вызывает SceneElement.Reset()
```

<a id="sym-242229"></a>

## ADatasmithRuntimeActor::Reset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 267 · function

```
void ADatasmithRuntimeActor::Reset()
```

AST · строки 267–285

```
269 Вызывает SceneImporter->Reset(true)
272 Если (bBuilding || bReceivingStarted)
274   Записывает в bImportingScene значение false
277 Записывает в bReceivingStarted значение false
278 Записывает в bReceivingEnded значение false
280 Записывает в bBuilding значение false
281 Записывает в Progress значение 0.f
282 Записывает в LoadedScene значение EmptyScene
284 Записывает в RootComponent->Bounds значение DefaultBounds
```

<a id="sym-242230"></a>

## ADatasmithRuntimeActor::OnImportEnd

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 287 · function

```
void ADatasmithRuntimeActor::OnImportEnd()
```

AST · строки 287–298

```
289 Вызывает Translator.Reset()
291 Записывает в bBuilding значение false
294 Записывает в bImportingScene значение false
296 Записывает в bReceivingStarted значение false
297 Записывает в bReceivingEnded значение false
```

<a id="sym-242231"></a>

## ADatasmithRuntimeActor::LoadFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 300 · function

```
bool ADatasmithRuntimeActor::LoadFile(const FString & FilePath)
```

AST · строки 300–346

```
302 Если ( !FPaths::FileExists( FilePath ) )
304   Возвращает false
309 Цикл с условием — while (bReceivingStarted)
311   Вызывает FPlatformProcess::SleepNoStats(0.1f)
315 Объявляет — FString Extension = FPaths::GetExtension(FilePath);
316 Если (!(Extension.Equals(TEXT("udatasmith"), ESearchCase::IgnoreCase) || Extension.Equals(TEXT("gltf"), ESearchCase::IgnoreCase) || Extension.Equals(TEXT("glb"), ESearchCase::IgnoreCase) ))
321   Вызывает UE_LOGF(LogDatasmithRuntime, Log, "Extension %ls is not supported.", *Extension)
322   Возвращает false
325 Вызывает CloseConnection()
327 Записывает в Progress значение 0.f
329 Если (!TranslationThread->ThreadResult.IsValid())
331   Записывает в TranslationThread->ThreadResult значение Async(EAsyncExecution::Thread, [&]() -> void { FPlatformProcess::SetThreadName(TEXT("RuntimeTranslation")); TranslationThread->bKeepRunning = true; TranslationThread->ThreadEvent = FPlatformProcess::GetSynchEventFromPool(); TranslationThread->Run(); } )
342 Вызывает TranslationThread->AddJob({ this, FilePath })
345 Возвращает true
```

<a id="sym-242232"></a>

## ADatasmithRuntimeActor::LoadFile::__anonc402f7530202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 333 · function

```
void ADatasmithRuntimeActor::LoadFile::__anonc402f7530202()
```

Лямбда AST · строки 333–338

```
332 Захват лямбды — [&]
334 Вызывает FPlatformProcess::SetThreadName(TEXT("RuntimeTranslation"))
335 Записывает в TranslationThread->bKeepRunning значение true
336 Записывает в TranslationThread->ThreadEvent значение FPlatformProcess::GetSynchEventFromPool()
337 Вызывает TranslationThread->Run()
```

<a id="sym-242233"></a>

## DatasmithRuntime::FTranslationJob::Execute

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 350 · function

```
bool DatasmithRuntime::FTranslationJob::Execute()
```

AST · строки 350–407

```
352 Если (!RuntimeActor.IsValid())
354   Возвращает false
357 Объявляет — FDatasmithSceneSource Source;
358 Вызывает Source.SetSourceFile(FilePath)
360 Вызывает RuntimeActor->ExternalFile.Empty()
362 Объявляет — FDatasmithTranslatableSceneSource TranslatableSceneSource(Source);
363 Если (!TranslatableSceneSource.IsTranslatable())
365   Записывает в RuntimeActor->LoadedScene значение Source.GetSourceFileExtension() + TEXT(" file format is not supported")
366   Возвращает false
369 Объявляет — TSharedPtr<IDatasmithTranslator> Translator = TranslatableSceneSource.GetTranslator();
370 Если (!Translator.IsValid())
372   Записывает в RuntimeActor->LoadedScene значение Source.GetSourceFileExtension() + TEXT(" file format is not supported")
373   Возвращает false
376 Цикл с условием — while(RuntimeActor->IsReceiving() || ADatasmithRuntimeActor::bImportingScene)
378   Вызывает FPlatformProcess::Sleep(0.05f)
381 Вызывает RuntimeActor->OnOpenDelta()
383 Записывает в RuntimeActor->LoadedScene значение Source.GetSceneName()
385 Объявляет — TSharedRef<IDatasmithScene> SceneElement = FDatasmithSceneFactory::CreateScene(*RuntimeActor->LoadedScene);
387 Если (!Translator->LoadScene( SceneElement ))
390   Вызывает RuntimeActor->OnImportEnd()
392   Записывает в RuntimeActor->SceneElement значение nullptr
393   Записывает в RuntimeActor->LoadedScene значение TEXT("Loading failed")
395   Возвращает false
398 Вызывает DirectLink::BuildIndexForScene(&SceneElement.Get())
400 Записывает в RuntimeActor->SceneElement значение SceneElement
401 Записывает в RuntimeActor->Translator значение Translator
402 Записывает в RuntimeActor->ExternalFile значение FilePath
404 Вызывает RuntimeActor->OnCloseDelta()
406 Возвращает true
```

<a id="sym-242234"></a>

## DatasmithRuntime::FTranslationThread::Run

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 409 · function

```
void DatasmithRuntime::FTranslationThread::Run()
```

AST · строки 409–425

```
411 Цикл с условием — while (bKeepRunning)
413   Объявляет — FTranslationJob TranslationJob;
414   Если (JobQueue.Dequeue(TranslationJob))
416     Вызывает TranslationJob.Execute()
417     Переходит к следующей итерации — continue;
420   Вызывает FPlatformProcess::Sleep(0.1f)
424 Вызывает ThreadEvent->Trigger()
```

<a id="sym-242235"></a>

## DatasmithRuntime::FTranslationThread::~FTranslationThread

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntime.cpp, строка 427 · function

```
DatasmithRuntime::FTranslationThread::~FTranslationThread()
```

AST · строки 427–437

```
429 Если (bKeepRunning)
431   Записывает в bKeepRunning значение false
432   Вызывает ThreadResult.Reset()
434   Вызывает ThreadEvent->Wait()
435   Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadEvent)
```

<a id="sym-242236"></a>

## UDatasmithRuntimeTHelper::AddAssetUserData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeAuxiliaryData.h, строка 27 · function

```
void UDatasmithRuntimeTHelper::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 27–39

```
29 Если ( InUserData != NULL )
31   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass( InUserData->GetClass() );
32   Если ( ExistingData != NULL )
34     Вызывает AssetUserData.Remove( ExistingData )
37   Вызывает AssetUserData.Add( InUserData )
```

<a id="sym-242237"></a>

## UDatasmithRuntimeTHelper::RemoveUserDataOfClass

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeAuxiliaryData.h, строка 41 · function

```
void UDatasmithRuntimeTHelper::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 41–52

```
43 Цикл — for ( int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++ )
45   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
46   Если ( Datum != NULL && Datum->IsA(InUserDataClass ) )
48     Вызывает AssetUserData.RemoveAt( DataIdx )
49     Завершает вызов без значения
```

<a id="sym-242238"></a>

## UDatasmithRuntimeTHelper::GetAssetUserDataOfClass

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeAuxiliaryData.h, строка 54 · function

```
UAssetUserData * UDatasmithRuntimeTHelper::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 54–66

```
56 Цикл — for ( int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++ )
58   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
59   Если ( Datum != NULL && Datum->IsA( InUserDataClass ) )
61     Возвращает Datum
65 Возвращает nullptr
```

<a id="sym-242239"></a>

## UDatasmithRuntimeTHelper::GetAssetUserDataArray

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeAuxiliaryData.h, строка 68 · function

```
const TArray<UAssetUserData * > * UDatasmithRuntimeTHelper::GetAssetUserDataArray() const
```

AST · строки 68–71

```
70 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-242240"></a>

## UDatasmithRuntimeAuxiliaryData::UDatasmithRuntimeAuxiliaryData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeAuxiliaryData.h, строка 87 · function

```
UDatasmithRuntimeAuxiliaryData::UDatasmithRuntimeAuxiliaryData()
```

AST · строки 87–91

```
88 Инициализирует — : Auxiliary(nullptr) , bIsCompleted(false)
90 Пустое тело функции.
```

<a id="sym-242241"></a>

## UDatasmithRuntimeLibrary::LoadFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeBlueprintLibrary.cpp, строка 28 · function

```
bool UDatasmithRuntimeLibrary::LoadFile(ADatasmithRuntimeActor * DatasmithRuntimeActor,const FString & FilePath)
```

AST · строки 28–31

```
30 Возвращает DatasmithRuntimeActor ? DatasmithRuntimeActor->LoadFile(FilePath) : false
```

<a id="sym-242242"></a>

## UDatasmithRuntimeLibrary::ResetActor

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeBlueprintLibrary.cpp, строка 33 · function

```
void UDatasmithRuntimeLibrary::ResetActor(ADatasmithRuntimeActor * DatasmithRuntimeActor)
```

AST · строки 33–39

```
35 Если (DatasmithRuntimeActor)
37   Вызывает DatasmithRuntimeActor->Reset()
```

<a id="sym-242243"></a>

## UDatasmithRuntimeLibrary::GetDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeBlueprintLibrary.cpp, строка 41 · function

```
UDirectLinkProxy * UDatasmithRuntimeLibrary::GetDirectLinkProxy()
```

Возвращает результат DatasmithRuntime::GetDirectLinkProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает DatasmithRuntime::GetDirectLinkProxy()
```

<a id="sym-242244"></a>

## UDatasmithRuntimeLibrary::LoadFileFromExplorer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeBlueprintLibrary.cpp, строка 46 · function

```
bool UDatasmithRuntimeLibrary::LoadFileFromExplorer(ADatasmithRuntimeActor * DatasmithRuntimeActor,const FString & DefaultPath)
```

AST · строки 46–157

```
48 Если (DatasmithRuntimeActor == nullptr)
50   Возвращает false
53 Объявляет — TArray<FString> OutFilenames;
55 Объявляет — FString FileTypes = TEXT("All Files (*.udatasmith;*.gltf;*.glb)|*.udatasmith;*.gltf;*.glb|Datasmith files (*.udatasmith)|*.udatasmith|GL Transmission Format (*.gltf;*.glb)|*.gltf;*.glb");
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (GEngine && GEngine->GameViewport)
60     Объявляет — void* ParentWindowHandle = GEngine->GameViewport->GetWindow()->GetNativeWindow()->GetOSWindowHandle();
61     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
62     Если (DesktopPlatform)
65       Объявляет — uint32 SelectionFlag = 0;
66       Вызывает DesktopPlatform->OpenFileDialog(ParentWindowHandle, TEXT("Choose A File"), DefaultPath, FString(""), FileTypes, SelectionFlag, OutFilenames)
69   Ветка препроцессора — #elif PLATFORM_WINDOWS
70     Объявляет — TComPtr<IFileDialog> FileDialog;
71     Если (SUCCEEDED(::CoCreateInstance(CLSID_FileOpenDialog, nullptr, CLSCTX_INPROC_SERVER, IID_IFileOpenDialog, IID_PPV_ARGS_Helper(&FileDialog))))
74       Вызывает FileDialog->SetTitle(TEXT("Choose A File"))
75       Если (!DefaultPath.IsEmpty())
78         Объявляет — FString DefaultWindowsPath = FPaths::ConvertRelativePathToFull(DefaultPath);
79         Вызывает DefaultWindowsPath.ReplaceInline(TEXT("/"), TEXT("\\"), ESearchCase::CaseSensitive)
81         Объявляет — TComPtr<IShellItem> DefaultPathItem;
82         Если (SUCCEEDED(::SHCreateItemFromParsingName(*DefaultWindowsPath, nullptr, IID_PPV_ARGS(&DefaultPathItem))))
84           Вызывает FileDialog->SetFolder(DefaultPathItem)
89       Объявляет — TArray<FString> UnformattedExtensions;
90       Объявляет — TArray<COMDLG_FILTERSPEC> FileDialogFilters;
92       Объявляет — const FString DefaultFileTypes = TEXT("All Files (*.*)|*.*");
93       Вызывает DefaultFileTypes.ParseIntoArray(UnformattedExtensions, TEXT("|"), true)
95       Если (UnformattedExtensions.Num() % 2 == 0)
97         Вызывает FileDialogFilters.Reserve(UnformattedExtensions.Num() / 2)
98         Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < UnformattedExtensions.Num();)
100           Объявляет — COMDLG_FILTERSPEC& NewFilterSpec = FileDialogFilters[FileDialogFilters.AddDefaulted()];
101           Записывает в NewFilterSpec.pszName значение *UnformattedExtensions[ExtensionIndex++]
102           Записывает в NewFilterSpec.pszSpec значение *UnformattedExtensions[ExtensionIndex++]
106       Вызывает FileDialog->SetFileTypes(FileDialogFilters.Num(), FileDialogFilters.GetData())
109       Если (SUCCEEDED(FileDialog->Show(NULL)))
111         Объявляет — int32 OutFilterIndex = 0;
112         Если (SUCCEEDED(FileDialog->GetFileTypeIndex((UINT*)&OutFilterIndex)))
114           Обновляет OutFilterIndex операцией -= с 1
117         Объявляет — TFunction<void(const FString&)> AddOutFilename = [&OutFilenames](const FString& InFilename) { FString& OutFilename = OutFilenames.Add_GetRef(InFilename); OutFilename = IFileManager::Get().ConvertToRelativePath(*OutFilename); FPaths::NormalizeFilename(OutFilename); };
125         Объявляет — IFileOpenDialog* FileOpenDialog = static_cast<IFileOpenDialog*>(FileDialog.Get());
127         Объявляет — TComPtr<IShellItemArray> Results;
128         Если (SUCCEEDED(FileOpenDialog->GetResults(&Results)))
130           Объявляет — DWORD NumResults = 0;
131           Вызывает Results->GetCount(&NumResults)
132           Цикл — for (DWORD ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
134             Объявляет — TComPtr<IShellItem> Result;
135             Если (SUCCEEDED(Results->GetItemAt(ResultIndex, &Result)))
137               Объявляет — PWSTR pFilePath = nullptr;
138               Если (SUCCEEDED(Result->GetDisplayName(SIGDN_FILESYSPATH, &pFilePath)))
140                 Вызывает AddOutFilename(pFilePath)
141                 Вызывает ::CoTaskMemFree(pFilePath)
151 Если (OutFilenames.Num() > 0)
153   Возвращает LoadFile( DatasmithRuntimeActor, OutFilenames[0])
156 Возвращает false
```

<a id="sym-242245"></a>

## UDatasmithRuntimeLibrary::LoadFileFromExplorer::__anoncd3ce83d0102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeBlueprintLibrary.cpp, строка 118 · function

```
UDatasmithRuntimeLibrary::LoadFileFromExplorer::__anoncd3ce83d0102(const FString& InFilename)
```

Лямбда AST · строки 118–122

```
117 Захват лямбды — [&OutFilenames]
119 Объявляет — FString& OutFilename = OutFilenames.Add_GetRef(InFilename);
120 Записывает в OutFilename значение IFileManager::Get().ConvertToRelativePath(*OutFilename)
121 Вызывает FPaths::NormalizeFilename(OutFilename)
```

<a id="sym-242246"></a>

## FDatasmithRuntimeModule::StartupModule

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeModule.cpp, строка 24 · function

```
void FDatasmithRuntimeModule::StartupModule()
```

AST · строки 24–66

```
27 Вызывает check(IDatasmithTranslatorModule::IsAvailable())
29 Ветка препроцессора — #if WITH_EDITOR
32   Объявляет — UProjectPackagingSettings* PackagingSettings = Cast<UProjectPackagingSettings>( UProjectPackagingSettings::StaticClass()->GetDefaultObject() );
33   Если ( PackagingSettings )
35     Объявляет — bool bAlreadyInPath = false;
37     Объявляет — TArray<FDirectoryPath>& DirectoriesToCook = PackagingSettings->DirectoriesToAlwaysCook;
38     Цикл — for ( int32 Index = DirectoriesToCook.Num() - 1; Index >= 0; --Index )
40       Если ( FPaths::IsSamePath( DirectoriesToCook[ Index ].Path, MaterialsPath ) )
42         Записывает в bAlreadyInPath значение true
43         Выходит из ближайшего цикла или switch — break;
47     Если ( !bAlreadyInPath )
49       Объявляет — FDirectoryPath MaterialsDirectory;
50       Записывает в MaterialsDirectory.Path значение MaterialsPath
52       Вызывает PackagingSettings->DirectoriesToAlwaysCook.Add( MaterialsDirectory )
54       Вызывает UE_LOGF(LogDatasmithRuntime, Log, "Adding %ls to the list of directories to always package otherwise we cannot create dynamic material instances at runtime", MaterialsPath)
59 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("UdpMessaging"))
61 Вызывает DatasmithRuntime::FDestinationProxy::InitializeEndpointProxy()
63 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(DatasmithRuntime::MATERIAL_HOST, MakeShared< FDatasmithRuntimeMaterialSelector >())
65 Вызывает ADatasmithRuntimeActor::OnStartupModule()
```

<a id="sym-242247"></a>

## FDatasmithRuntimeModule::ShutdownModule

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeModule.cpp, строка 68 · function

```
void FDatasmithRuntimeModule::ShutdownModule()
```

AST · строки 68–75

```
70 Вызывает ADatasmithRuntimeActor::OnShutdownModule()
72 Вызывает FDatasmithReferenceMaterialManager::Get().UnregisterSelector(DatasmithRuntime::MATERIAL_HOST)
74 Вызывает DatasmithRuntime::FDestinationProxy::ShutdownEndpointProxy()
```

<a id="sym-242248"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeModule.cpp, строка 80 · prototype

```
IMPLEMENT_MODULE(FDatasmithRuntimeModule,DatasmithRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-242249"></a>

## DatasmithRuntime::ShouldRecomputeNormals

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 28 · function

```
bool DatasmithRuntime::ShouldRecomputeNormals(const FMeshDescription & MeshDescription,int32 BuildRequirements)
```

AST · строки 28–33

```
30 Объявляет — const TVertexInstanceAttributesConstRef<FVector3f> Normals = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
31 Вызывает check(Normals.IsValid())
32 Возвращает Algo::AnyOf(MeshDescription.VertexInstances().GetElementIDs(), [&](const FVertexInstanceID& InstanceID) { return !Normals[InstanceID].IsNormalized(); })
```

<a id="sym-242250"></a>

## DatasmithRuntime::ShouldRecomputeNormals::__anond47580e40102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 32 · function

```
DatasmithRuntime::ShouldRecomputeNormals::__anond47580e40102(const FVertexInstanceID& InstanceID)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [&]
32 Возвращает !Normals[InstanceID].IsNormalized()
```

<a id="sym-242251"></a>

## DatasmithRuntime::ShouldRecomputeTangents

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 35 · function

```
bool DatasmithRuntime::ShouldRecomputeTangents(const FMeshDescription & MeshDescription,int32 BuildRequirements)
```

AST · строки 35–40

```
37 Объявляет — const TVertexInstanceAttributesConstRef<FVector3f> Tangents = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
38 Вызывает check(Tangents.IsValid())
39 Возвращает Algo::AnyOf(MeshDescription.VertexInstances().GetElementIDs(), [&](const FVertexInstanceID& InstanceID) { return !Tangents[InstanceID].IsNormalized(); })
```

<a id="sym-242252"></a>

## DatasmithRuntime::ShouldRecomputeTangents::__anond47580e40202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 39 · function

```
DatasmithRuntime::ShouldRecomputeTangents::__anond47580e40202(const FVertexInstanceID& InstanceID)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [&]
39 Возвращает !Tangents[InstanceID].IsNormalized()
```

<a id="sym-242253"></a>

## DatasmithRuntime::GetNextOpenUVChannel

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 42 · function

```
int32 DatasmithRuntime::GetNextOpenUVChannel(FMeshDescription & MeshDescription)
```

AST · строки 42–71

```
44 Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
45 Объявляет — int32 NumberOfUVs = Attributes.GetVertexInstanceUVs().GetNumChannels();
46 Объявляет — int32 FirstEmptyUVs = 0;
48 Цикл — for (; FirstEmptyUVs < NumberOfUVs; ++FirstEmptyUVs)
50   Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> UVChannels = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
51   Объявляет — const FVector2f DefValue = UVChannels.GetDefaultValue();
52   Объявляет — bool bHasNonDefaultValue = false;
54   Перебор — for (FVertexInstanceID InstanceID : MeshDescription.VertexInstances().GetElementIDs())
56     Если (UVChannels.Get(InstanceID, FirstEmptyUVs) != DefValue)
58       Записывает в bHasNonDefaultValue значение true
59       Выходит из ближайшего цикла или switch — break;
63   Если (!bHasNonDefaultValue)
66     Выходит из ближайшего цикла или switch — break;
70 Возвращает FirstEmptyUVs < MAX_MESH_TEXTURE_COORDS_MD ? FirstEmptyUVs : -1
```

<a id="sym-242254"></a>

## DatasmithRuntime::Get2DSurface

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 73 · function

```
float DatasmithRuntime::Get2DSurface(const FVector4 & Dimensions)
```

AST · строки 73–85

```
75 Если (Dimensions[0] >= Dimensions[1] && Dimensions[2] >= Dimensions[1])
77   Возвращает Dimensions[0] * Dimensions[2]
79 Если (Dimensions[0] >= Dimensions[2] && Dimensions[1] >= Dimensions[2])
81   Возвращает Dimensions[0] * Dimensions[1]
84 Возвращает Dimensions[2] * Dimensions[1]
```

<a id="sym-242255"></a>

## DatasmithRuntime::CalcBlendWeight

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 87 · function

```
float DatasmithRuntime::CalcBlendWeight(const FVector4 & Dimensions,float MaxArea,float Max2DSurface)
```

AST · строки 87–93

```
89 Объявляет — const float Current2DSurface = Get2DSurface(Dimensions);
90 Объявляет — const float Weight = FMath::Sqrt((Dimensions[3] / MaxArea)) + FMath::Sqrt(Current2DSurface / Max2DSurface);
92 Возвращает Weight
```

<a id="sym-242256"></a>

## DatasmithRuntime::CalculateMeshesLightmapWeights

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 95 · function

```
void DatasmithRuntime::CalculateMeshesLightmapWeights(const TArray<FSceneGraphId> & MeshElementArray,const TMap<FSceneGraphId,TSharedPtr<IDatasmithElement>> & Elements,TMap<FSceneGraphId,float> & LightmapWeights)
```

AST · строки 95–136

```
97 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::CalculateMeshesLightmapWeights)
99 Вызывает LightmapWeights.Reserve(MeshElementArray.Num())
101 Объявляет — float MaxArea = 0.0f;
102 Объявляет — float Max2DSurface = 0.0f;
106 Перебор — for (FSceneGraphId MeshElementId : MeshElementArray)
108   Объявляет — TSharedPtr< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[MeshElementId]);
110   Записывает в MaxArea значение FMath::Max(MaxArea, MeshElement->GetArea())
112   Объявляет — const FVector4 Dimensions(MeshElement->GetWidth(), MeshElement->GetDepth(), MeshElement->GetHeight(), MeshElement->GetArea());
114   Записывает в Max2DSurface значение FMath::Max(Max2DSurface, Get2DSurface(Dimensions))
117 Объявляет — float MaxWeight = 0.0f;
119 Перебор — for (FSceneGraphId MeshElementId : MeshElementArray)
121   Объявляет — TSharedPtr< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[MeshElementId]);
123   Объявляет — const FVector4 Dimensions(MeshElement->GetWidth(), MeshElement->GetDepth(), MeshElement->GetHeight(), MeshElement->GetArea());
125   Объявляет — const float MeshWeight = CalcBlendWeight(Dimensions, MaxArea, Max2DSurface);
127   Записывает в MaxWeight значение FMath::Max(MaxWeight, MeshWeight)
129   Вызывает LightmapWeights.Add(MeshElementId, MeshWeight)
132 Перебор — for (FSceneGraphId MeshElementId : MeshElementArray)
134   Обновляет LightmapWeights[MeshElementId] операцией /= с MaxWeight
```

<a id="sym-242257"></a>

## DatasmithRuntime::GenerateLightmapUVResolution

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 138 · function

```
int32 DatasmithRuntime::GenerateLightmapUVResolution(FMeshDescription & Mesh,int32 SrcLightmapIndex,int32 MinLightmapResolution)
```

AST · строки 138–151

```
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::GenerateLightmapUVResolution)
143 Объявляет — FOverlappingCorners OverlappingCorners;
144 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, Mesh, THRESH_POINTS_ARE_SAME)
147 Объявляет — float ChartCount = FStaticMeshOperations::GetUVChartCount(Mesh, SrcLightmapIndex, ELightmapUVVersion::Latest, OverlappingCorners);
148 Объявляет — const int32 AbsoluteMinResolution = 1 << FMath::CeilLogTwo(FMath::Sqrt(ChartCount));
150 Возвращает FMath::Clamp(MinLightmapResolution, AbsoluteMinResolution, 512)
```

<a id="sym-242258"></a>

## DatasmithRuntime::ProcessCollision

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 153 · function

```
void DatasmithRuntime::ProcessCollision(UStaticMesh * StaticMesh,FDatasmithMeshElementPayload & Payload)
```

AST · строки 153–191

```
156 Если (!StaticMesh)
158   Завершает вызов без значения
161 Объявляет — TArray< FVector3f > VertexPositions;
162 Вызывает DatasmithMeshHelper::ExtractVertexPositions(Payload.CollisionMesh, VertexPositions)
163 Если (VertexPositions.Num() == 0)
165   Записывает в VertexPositions значение MoveTemp( Payload.CollisionPointCloud )
168 Если (VertexPositions.Num() > 0)
170   Ветка препроцессора — #if WITH_EDITORONLY_DATA
171     Вызывает StaticMesh->SetCustomizedCollision(true)
173   Если (!ensure(StaticMesh->GetBodySetup()))
175     Завершает вызов без значения
179   Объявляет — FKAggregateGeom& AggGeom = StaticMesh->GetBodySetup()->AggGeom;
180   Вызывает AggGeom.ConvexElems.Reset()
181   Объявляет — FKConvexElem& ConvexElem = AggGeom.ConvexElems.AddDefaulted_GetRef();
183   Вызывает ConvexElem.VertexData.Reserve(VertexPositions.Num())
184   Перебор — for (const FVector3f& Position : VertexPositions)
186     Вызывает ConvexElem.VertexData.Add(FVector(Position))
189   Вызывает ConvexElem.UpdateElemBox()
```

<a id="sym-242259"></a>

## DatasmithRuntime::FRegistryKey::FRegistryKey

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 201 · function

```
DatasmithRuntime::FRegistryKey::FRegistryKey(uint64 InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в Value значение InValue
```

<a id="sym-242260"></a>

## DatasmithRuntime::FRegistryKey::FRegistryKey

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 202 · function

```
DatasmithRuntime::FRegistryKey::FRegistryKey(uint32 SceneKey,FSceneGraphId AssetId)
```

AST · строки 202–202

```
202 Записывает в Pair[0] значение SceneKey
202 Записывает в Pair[1] значение AssetId
```

<a id="sym-242261"></a>

## DatasmithRuntime::FAssetRegistry::RegisterMapping

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 205 · function

```
void DatasmithRuntime::FAssetRegistry::RegisterMapping(uint32 SceneKey,TMap<FSceneGraphId,FAssetData> * AssetsMapping)
```

Передаёт управление SceneMappings.Add с аргументами SceneKey, AssetsMapping. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает SceneMappings.Add(SceneKey, AssetsMapping)
```

<a id="sym-242262"></a>

## DatasmithRuntime::FAssetRegistry::UnregisterMapping

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 210 · function

```
void DatasmithRuntime::FAssetRegistry::UnregisterMapping(uint32 SceneKey)
```

AST · строки 210–215

```
212 Вызывает ensure(SceneMappings.Contains(SceneKey))
214 Вызывает SceneMappings.Remove(SceneKey)
```

<a id="sym-242263"></a>

## DatasmithRuntime::FAssetRegistry::RegisterAssetData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 217 · function

```
void DatasmithRuntime::FAssetRegistry::RegisterAssetData(UObject * Asset,uint32 SceneKey,FAssetData & AssetData)
```

AST · строки 217–251

```
219 Вызывает check(IsInGameThread())
221 Вызывает ensure(SceneMappings.Contains(SceneKey))
223 Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Asset))
225   Объявляет — UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>();
227   Если (AuxillaryData == nullptr)
229     Записывает в AuxillaryData значение NewObject<UDatasmithRuntimeAuxiliaryData>(Asset, NAME_None, RF_NoFlags)
230     Вызывает AssetUserData->AddAssetUserData(AuxillaryData)
233   Если (AuxillaryData->Referencers.Num() == 0 && !RegistrationMap.Contains(AssetData.Hash))
235     Вызывает RegistrationMap.Emplace(AssetData.Hash, Asset)
238   Объявляет — FRegistryKey RegistryKey(SceneKey, AssetData.ElementId);
240   Вызывает AuxillaryData->Referencers.Add(RegistryKey.Value)
242   Если (AuxillaryData->bIsCompleted)
244     Вызывает AssetData.AddState(EAssetState::Completed)
246   Иначе
248     Вызывает AssetData.ClearState(EAssetState::Completed)
```

<a id="sym-242264"></a>

## DatasmithRuntime::FAssetRegistry::UnregisterAssetData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 253 · function

```
int32 DatasmithRuntime::FAssetRegistry::UnregisterAssetData(UObject * Asset,uint32 SceneKey,FSceneGraphId AssetId)
```

AST · строки 253–276

```
255 Вызывает check(IsInGameThread())
257 Вызывает ensure(SceneMappings.Contains(SceneKey))
259 Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Asset))
261   Если (UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>())
263     Объявляет — FRegistryKey RegistryKey(SceneKey, AssetId);
265     Если (AuxillaryData->Referencers.Contains(RegistryKey.Value))
267       Вызывает AuxillaryData->Referencers.Remove(RegistryKey.Value)
269       Возвращает AuxillaryData->Referencers.Num()
274 Вызывает ensure(false)
275 Возвращает -1
```

<a id="sym-242265"></a>

## DatasmithRuntime::FAssetRegistry::SetObjectCompletion

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 278 · function

```
void DatasmithRuntime::FAssetRegistry::SetObjectCompletion(UObject * Asset,bool bIsCompleted)
```

AST · строки 278–318

```
280 Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Asset))
282   Если (UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>())
284     Вызывает AuxillaryData->bIsCompleted.store(bIsCompleted)
286     Если (bIsCompleted)
288       Перебор — for (uint64 ReferencerKey : AuxillaryData->Referencers)
290         Объявляет — const FRegistryKey RegistryKey(ReferencerKey);
292         Вызывает ensure(SceneMappings.Contains(RegistryKey.Pair[0]))
293         Объявляет — TMap<FSceneGraphId, FAssetData>& AssetsMapping = *(SceneMappings[RegistryKey.Pair[0]]);
295         Вызывает ensure(AssetsMapping.Contains(RegistryKey.Pair[1]))
296         Вызывает AssetsMapping[RegistryKey.Pair[1]].AddState(EAssetState::Completed)
299     Иначе
301       Перебор — for (uint64 ReferencerKey : AuxillaryData->Referencers)
303         Объявляет — const FRegistryKey RegistryKey(ReferencerKey);
305         Вызывает ensure(SceneMappings.Contains(RegistryKey.Pair[0]))
306         Объявляет — TMap<FSceneGraphId, FAssetData>& AssetsMapping = *(SceneMappings[RegistryKey.Pair[0]]);
308         Вызывает ensure(AssetsMapping.Contains(RegistryKey.Pair[1]))
309         Вызывает AssetsMapping[RegistryKey.Pair[1]].ClearState(EAssetState::Completed)
313     Завершает вызов без значения
317 Вызывает ensure(false)
```

<a id="sym-242266"></a>

## DatasmithRuntime::FAssetRegistry::IsObjectCompleted

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 320 · function

```
bool DatasmithRuntime::FAssetRegistry::IsObjectCompleted(UObject * Asset)
```

AST · строки 320–344

```
322 Объявляет — bool bIsCompleted = false;
324 Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Asset))
326   Если (UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>())
328     Перебор — for (uint64 ReferencerKey : AuxillaryData->Referencers)
330       Объявляет — const FRegistryKey RegistryKey(ReferencerKey);
332       Вызывает ensure(SceneMappings.Contains(RegistryKey.Pair[0]))
333       Объявляет — TMap<FSceneGraphId, FAssetData>& AssetsMapping = *(SceneMappings[RegistryKey.Pair[0]]);
335       Вызывает ensure(AssetsMapping.Contains(RegistryKey.Pair[1]))
336       Обновляет bIsCompleted операцией |= с AssetsMapping[RegistryKey.Pair[1]].HasState(EAssetState::Completed)
339     Возвращает bIsCompleted
343 Возвращает bIsCompleted
```

<a id="sym-242267"></a>

## DatasmithRuntime::FAssetRegistry::GetAssetReferenceCount

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 346 · function

```
int32 DatasmithRuntime::FAssetRegistry::GetAssetReferenceCount(UObject * Asset)
```

AST · строки 346–357

```
348 Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Asset))
350   Если (UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>())
352     Возвращает AuxillaryData->Referencers.Num()
356 Возвращает -1
```

<a id="sym-242268"></a>

## DatasmithRuntime::FAssetRegistry::UnregisteredAssetsData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 359 · function

```
void DatasmithRuntime::FAssetRegistry::UnregisteredAssetsData(UObject * Asset,uint32 SceneKey,TFunction<void (FAssetData & AssetData)> UpdateFunc)
```

AST · строки 359–402

```
361 Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Asset))
363   Если (UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>())
365     Объявляет — TArray<uint64> ReferencersToDelete;
367     Перебор — for (uint64 ReferencerKey : AuxillaryData->Referencers)
369       Объявляет — const FRegistryKey RegistryKey(ReferencerKey);
372       Если (SceneKey && SceneKey != RegistryKey.Pair[0])
374         Переходит к следующей итерации — continue;
377       Вызывает ReferencersToDelete.Add(ReferencerKey)
381     Перебор — for (uint64 ReferencerKey : ReferencersToDelete)
383       Вызывает AuxillaryData->Referencers.Remove(ReferencerKey)
386     Перебор — for (uint64 ReferencerKey : ReferencersToDelete)
388       Объявляет — const FRegistryKey RegistryKey(ReferencerKey);
390       Вызывает ensure(SceneMappings.Contains(RegistryKey.Pair[0]))
391       Объявляет — TMap<FSceneGraphId, FAssetData>& AssetsMapping = *(SceneMappings[RegistryKey.Pair[0]]);
393       Вызывает ensure(AssetsMapping.Contains(RegistryKey.Pair[1]))
394       Вызывает UpdateFunc(AssetsMapping[RegistryKey.Pair[1]])
397     Завершает вызов без значения
401 Вызывает ensure(false)
```

<a id="sym-242269"></a>

## DatasmithRuntime::FAssetRegistry::FindObjectFromHash

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 404 · function

```
UObject * DatasmithRuntime::FAssetRegistry::FindObjectFromHash(uint32 ElementHash)
```

AST · строки 404–408

```
406 Объявляет — TStrongObjectPtr<UObject>* AssetPtr = RegistrationMap.Find(ElementHash);
407 Возвращает AssetPtr ? (*AssetPtr).Get() : nullptr
```

<a id="sym-242270"></a>

## DatasmithRuntime::FAssetRegistry::CleanUp

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 410 · function

```
bool DatasmithRuntime::FAssetRegistry::CleanUp()
```

AST · строки 410–441

```
412 Объявляет — TArray<uint32> EntriesToDelete;
413 Вызывает EntriesToDelete.Reserve(RegistrationMap.Num())
415 Перебор — for (TPair<uint32, TStrongObjectPtr<UObject>>& Entry : RegistrationMap)
417   Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Entry.Value.Get()))
419     Если (UDatasmithRuntimeAuxiliaryData* AuxillaryData = AssetUserData->GetAssetUserData<UDatasmithRuntimeAuxiliaryData>())
421       Если (AuxillaryData->Referencers.Num() == 0)
423         Вызывает Entry.Value->ClearFlags(RF_Public)
424         Вызывает Entry.Value->SetFlags(RF_Transient)
425         Вызывает Entry.Value->Rename(nullptr, nullptr, REN_NonTransactional | REN_DontCreateRedirectors)
426         Вызывает Entry.Value->MarkAsGarbage()
427         Вызывает Entry.Value.Reset()
429         Вызывает EntriesToDelete.Add(Entry.Key)
435 Перебор — for (uint32 ElementHash : EntriesToDelete)
437   Вызывает RegistrationMap.Remove(ElementHash)
440 Возвращает EntriesToDelete.Num() > 0
```

<a id="sym-242271"></a>

## DatasmithRuntime::GenerateKDopAsSimpleCollision

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 480 · function

```
void DatasmithRuntime::GenerateKDopAsSimpleCollision(UBodySetup * BodySetup,const FStaticMeshLODResources & Resources,const FVector * Directions,int32 DirectionCount)
```

AST · строки 480–576

```
482 Объявляет — TArray<float> MaxDistances;
483 Вызывает MaxDistances.Reserve(DirectionCount)
485 Цикл — for (int32 Index = 0; Index < DirectionCount; ++Index)
487   Вызывает MaxDistances.Add(-MAX_FLT)
491 Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = Resources.VertexBuffers.PositionVertexBuffer;
492 Цикл — for(int32 Index = 0; Index < Resources.GetNumVertices(); ++Index)
494   Цикл — for(int32 DirIndex = 0; DirIndex < DirectionCount; ++DirIndex)
496     Объявляет — const float Dist = (FVector)PositionVertexBuffer.VertexPosition(Index) | Directions[DirIndex];
497     Записывает в MaxDistances[DirIndex] значение FMath::Max(Dist, MaxDistances[DirIndex])
502 Объявляет — const float MinSize = 0.1f;
503 Цикл — for (int32 Index = 0; Index < DirectionCount; ++Index)
505   Обновляет MaxDistances[Index] операцией += с MinSize
509 Объявляет — TArray<FPlane> Planes;
510 Вызывает Planes.Reserve(DirectionCount)
511 Цикл — for (int32 Index = 0; Index < DirectionCount; ++Index)
513   Вызывает Planes.Add( FPlane(Directions[Index], MaxDistances[Index]) )
516 Объявляет — TArray<FPoly> Element;
517 Вызывает Element.Reserve(DirectionCount)
518 Цикл — for (int32 Index = 0; Index < DirectionCount; ++Index)
520   Объявляет — FPoly& Polygon = Element.AddZeroed_GetRef();
521   Объявляет — FVector3f Base, AxisX, AxisY;
523   Вызывает Polygon.Init()
524   Записывает в Polygon.Normal значение (FVector3f)Planes[Index]
525   Вызывает Polygon.Normal.FindBestAxisVectors(AxisX, AxisY)
527   Записывает в Base значение FVector3f(Planes[Index] * Planes[Index].W)
529   Вызывает Polygon.Vertices.Reserve(4)
530   Операция — new(Polygon.Vertices) FVector3f(Base + AxisX * HalfWorldMax + AxisY * HalfWorldMax)
531   Операция — new(Polygon.Vertices) FVector3f(Base + AxisX * HalfWorldMax - AxisY * HalfWorldMax)
532   Операция — new(Polygon.Vertices) FVector3f(Base - AxisX * HalfWorldMax - AxisY * HalfWorldMax)
533   Операция — new(Polygon.Vertices) FVector3f(Base - AxisX * HalfWorldMax + AxisY * HalfWorldMax)
535   Цикл — for (int32 Jndex = 0; Jndex < DirectionCount; ++Jndex)
537     Если (Index != Jndex)
539       Если (!Polygon.Split(-FVector3f(Planes[Jndex]), FVector3f(Planes[Jndex] * Planes[Jndex].W)))
541         Вызывает Polygon.Vertices.Empty()
542         Выходит из ближайшего цикла или switch — break;
547   Если (Polygon.Vertices.Num() < 3)
550     Вызывает Element.Pop(EAllowShrinking::No)
552   Иначе
555     Записывает в Polygon.iLink значение Index
556     Вызывает Polygon.CalcNormal(1)
560 Если (Element.Num() < 4)
562   Завершает вызов без значения
565 Объявляет — FKConvexElem& ConvexElem = BodySetup->AggGeom.ConvexElems.AddDefaulted_GetRef();
567 Перебор — for (FPoly& Poly : Element)
569   Перебор — for (FVector3f& Position : Poly.Vertices)
571     Вызывает ConvexElem.VertexData.Add((FVector)Position)
575 Вызывает ConvexElem.UpdateElemBox()
```

<a id="sym-242272"></a>

## DatasmithRuntime::BuildCollision

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 579 · function

```
void DatasmithRuntime::BuildCollision(UBodySetup * BodySetup,ECollisionTraceFlag CollisionFlag,const FStaticMeshLODResources & Resources)
```

AST · строки 579–603

```
581 Записывает в BodySetup->CollisionTraceFlag значение CollisionFlag
583 Если (BodySetup->CollisionTraceFlag == ECollisionTraceFlag::CTF_UseDefault)
585   Записывает в BodySetup->CollisionTraceFlag значение UPhysicsSettings::Get()->DefaultShapeComplexity
590 Если (BodySetup->CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple && BodySetup->AggGeom.ConvexElems.Num() == 0)
592   Вызывает GenerateKDopAsSimpleCollision(BodySetup, Resources, KDopDir26, 26)
596 Вызывает AsyncTask(ENamedThreads::GameThread, [BodySetup] { #ifdef LIVEUPDATE_TIME_LOGGING double LocalStartTime = FPlatformTime::Seconds(); Timer __Timer(LocalStartTime, "BuildCollision"); #endif BodySetup->CreatePhysicsMeshes(); })
```

<a id="sym-242273"></a>

## DatasmithRuntime::BuildCollision::__anond47580e40302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.cpp, строка 596 · function

```
DatasmithRuntime::BuildCollision::__anond47580e40302
```

Лямбда AST · строки 596–602

```
596 Захват лямбды — [BodySetup]
597 Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
598   Объявляет — double LocalStartTime = FPlatformTime::Seconds();
599   Объявляет — Timer __Timer(LocalStartTime, "BuildCollision");
601 Вызывает BodySetup->CreatePhysicsMeshes()
```

<a id="sym-242274"></a>

## URuntimeMesh::URuntimeMesh

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 47 · function

```
URuntimeMesh::URuntimeMesh()
```

AST · строки 47–52

```
48 Инициализирует — : World(nullptr)
51 Записывает в bAllowCPUAccess значение true
```

<a id="sym-242275"></a>

## URuntimeMesh::GetWorld

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 56 · function

```
UWorld * URuntimeMesh::GetWorld() const
```

AST · строки 56–56

```
56 Возвращает World ? World : UStaticMesh::GetWorld()
```

<a id="sym-242276"></a>

## URuntimeMesh::SetWorld

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 60 · function

```
void URuntimeMesh::SetWorld(UWorld * InWorld)
```

Выполняет присваивание World из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в World значение InWorld
```

<a id="sym-242277"></a>

## DatasmithRuntime::GetTypeHash

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 76 · function

```
uint32 DatasmithRuntime::GetTypeHash(const FMD5Hash & Hash,EDataType Type=EDataType::None)
```

AST · строки 76–79

```
78 Возвращает HashCombine(FCrc::MemCrc32(Hash.GetBytes(),Hash.GetSize()), 1u << (uint8)Type)
```

<a id="sym-242278"></a>

## DatasmithRuntime::CalculateMeshesLightmapWeights

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 81 · prototype

```
void DatasmithRuntime::CalculateMeshesLightmapWeights(const TArray<FSceneGraphId> & MeshElementArray,const TMap<FSceneGraphId,TSharedPtr<IDatasmithElement>> & Elements,TMap<FSceneGraphId,float> & LightmapWeights)
```

[Разбор связанной реализации](symbols-0243.md#sym-242256)

<a id="sym-242279"></a>

## DatasmithRuntime::GetNextOpenUVChannel

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 84 · prototype

```
int32 DatasmithRuntime::GetNextOpenUVChannel(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-0243.md#sym-242253)

Комментарий исходника

```
Borrowed from UVGenerationUtils::GetNextOpenUVChannel(UStaticMesh* StaticMesh, int32 LODIndex)
```

<a id="sym-242280"></a>

## DatasmithRuntime::GenerateLightmapUVResolution

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 87 · prototype

```
int32 DatasmithRuntime::GenerateLightmapUVResolution(FMeshDescription & Mesh,int32 SrcLightmapIndex,int32 MinLightmapResolution)
```

[Разбор связанной реализации](symbols-0243.md#sym-242257)

Комментарий исходника

```
Borrowed from  UVGenerationUtils::SetupGeneratedLightmapUVResolution(UStaticMesh* StaticMesh, int32 LODIndex)
```

<a id="sym-242281"></a>

## DatasmithRuntime::ProcessCollision

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 90 · prototype

```
void DatasmithRuntime::ProcessCollision(UStaticMesh * StaticMesh,FDatasmithMeshElementPayload & Payload)
```

[Разбор связанной реализации](symbols-0243.md#sym-242258)

Комментарий исходника

```
Borrowed from FDatasmithStaticMeshImporter::ProcessCollision(UStaticMesh* StaticMesh, const TArray< FVector >& VertexPositions)
```

<a id="sym-242282"></a>

## DatasmithRuntime::BuildCollision

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 92 · prototype

```
void DatasmithRuntime::BuildCollision(UBodySetup * Body,ECollisionTraceFlag CollisionFlag,const FStaticMeshLODResources & Resources)
```

[Разбор связанной реализации](symbols-0243.md#sym-242272)

<a id="sym-242283"></a>

## DatasmithRuntime::ShouldRecomputeNormals

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 95 · prototype

```
bool DatasmithRuntime::ShouldRecomputeNormals(const FMeshDescription & MeshDescription,int32 BuildRequirements)
```

[Разбор связанной реализации](symbols-0243.md#sym-242249)

<a id="sym-242284"></a>

## DatasmithRuntime::ShouldRecomputeTangents

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 97 · prototype

```
bool DatasmithRuntime::ShouldRecomputeTangents(const FMeshDescription & MeshDescription,int32 BuildRequirements)
```

[Разбор связанной реализации](symbols-0243.md#sym-242251)

<a id="sym-242285"></a>

## DatasmithRuntime::ImageReaderInitialize

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 99 · prototype

```
void DatasmithRuntime::ImageReaderInitialize()
```

[Разбор связанной реализации](symbols-0243.md#sym-242373)

<a id="sym-242286"></a>

## DatasmithRuntime::GetTextureDataFromFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 101 · prototype

```
bool DatasmithRuntime::GetTextureDataFromFile(const TCHAR * Filename,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0243.md#sym-242394) · [вариант 2](symbols-0243.md#sym-242398)

<a id="sym-242287"></a>

## DatasmithRuntime::GetTextureDataFromBuffer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 102 · prototype

```
bool DatasmithRuntime::GetTextureDataFromBuffer(TArray<uint8> & Bytes,EDatasmithTextureFormat Format,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0243.md#sym-242395) · [вариант 2](symbols-0243.md#sym-242399)

<a id="sym-242288"></a>

## DatasmithRuntime::FAssetRegistry::RegisterMapping

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 107 · prototype

```
void DatasmithRuntime::FAssetRegistry::RegisterMapping(uint32 SceneKey,TMap<FSceneGraphId,FAssetData> * AssetsMapping)
```

[Разбор связанной реализации](symbols-0243.md#sym-242261)

<a id="sym-242289"></a>

## DatasmithRuntime::FAssetRegistry::UnregisterMapping

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 109 · prototype

```
void DatasmithRuntime::FAssetRegistry::UnregisterMapping(uint32 SceneKey)
```

[Разбор связанной реализации](symbols-0243.md#sym-242262)

<a id="sym-242290"></a>

## DatasmithRuntime::FAssetRegistry::RegisterAssetData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 111 · prototype

```
void DatasmithRuntime::FAssetRegistry::RegisterAssetData(UObject * Asset,uint32 SceneKey,FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242263)

<a id="sym-242291"></a>

## DatasmithRuntime::FAssetRegistry::UnregisterAssetData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 113 · prototype

```
int32 DatasmithRuntime::FAssetRegistry::UnregisterAssetData(UObject * Asset,uint32 SceneKey,FSceneGraphId AssetId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242264)

<a id="sym-242292"></a>

## DatasmithRuntime::FAssetRegistry::UnregisteredAssetsData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 115 · prototype

```
void DatasmithRuntime::FAssetRegistry::UnregisteredAssetsData(UObject * Asset,uint32 SceneKey,TFunction<void (FAssetData & AssetData)> UpdateFunc)
```

[Разбор связанной реализации](symbols-0243.md#sym-242268)

<a id="sym-242293"></a>

## DatasmithRuntime::FAssetRegistry::SetObjectCompletion

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 117 · prototype

```
void DatasmithRuntime::FAssetRegistry::SetObjectCompletion(UObject * Asset,bool bIsCompleted)
```

[Разбор связанной реализации](symbols-0243.md#sym-242265)

<a id="sym-242294"></a>

## DatasmithRuntime::FAssetRegistry::IsObjectCompleted

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 119 · prototype

```
bool DatasmithRuntime::FAssetRegistry::IsObjectCompleted(UObject * Asset)
```

[Разбор связанной реализации](symbols-0243.md#sym-242266)

<a id="sym-242295"></a>

## DatasmithRuntime::FAssetRegistry::FindObjectFromHash

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 121 · prototype

```
UObject * DatasmithRuntime::FAssetRegistry::FindObjectFromHash(uint32 ElementHash)
```

[Разбор связанной реализации](symbols-0243.md#sym-242269)

<a id="sym-242296"></a>

## DatasmithRuntime::FAssetRegistry::GetAssetReferenceCount

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 123 · prototype

```
int32 DatasmithRuntime::FAssetRegistry::GetAssetReferenceCount(UObject * Asset)
```

[Разбор связанной реализации](symbols-0243.md#sym-242267)

<a id="sym-242297"></a>

## DatasmithRuntime::FAssetRegistry::CleanUp

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 126 · prototype

```
bool DatasmithRuntime::FAssetRegistry::CleanUp()
```

[Разбор связанной реализации](symbols-0243.md#sym-242270)

Комментарий исходника

```
@return true if some assets have been marked for deletion
```

<a id="sym-242298"></a>

## DatasmithRuntime::RenameObject

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 135 · prototype

```
void DatasmithRuntime::RenameObject(UObject * Object,const TCHAR * DesiredName,UObject * NewOwner=nullptr)
```

[Разбор связанной реализации](symbols-0243.md#sym-242207)

<a id="sym-242299"></a>

## DatasmithRuntime::CreateComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 137 · prototype

```
USceneComponent * DatasmithRuntime::CreateComponent(FActorData & ActorData,UClass * Class,AActor * Owner)
```

[Разбор связанной реализации](symbols-0243.md#sym-242208)

<a id="sym-242300"></a>

## DatasmithRuntime::CreateComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 140 · function

```
T * DatasmithRuntime::CreateComponent(FActorData & ActorData,AActor * Owner)
```

AST · строки 140–143

```
142 Возвращает Cast<T>(CreateComponent(ActorData, T::StaticClass(), Owner))
```

<a id="sym-242301"></a>

## DatasmithRuntime::CreateActor

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DatasmithRuntimeUtils.h, строка 146 · function

```
T * DatasmithRuntime::CreateActor(UWorld * World)
```

AST · строки 146–152

```
148 Объявляет — T* NewActor = Cast<T>(World->SpawnActor(T::StaticClass(), nullptr, nullptr));
149 Вызывает check(NewActor)
151 Возвращает NewActor
```

<a id="sym-242302"></a>

## DatasmithRuntime::GetDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 27 · function

```
UDirectLinkProxy * DatasmithRuntime::GetDirectLinkProxy()
```

Возвращает результат DirectLinkProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает DirectLinkProxy.Get()
```

<a id="sym-242303"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::~FDirectLinkEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 37 · prototype

```
DatasmithRuntime::FDirectLinkEndpointProxy::~FDirectLinkEndpointProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242327)

<a id="sym-242304"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::OnStateChanged

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 40 · prototype

```
void DatasmithRuntime::FDirectLinkEndpointProxy::OnStateChanged(const DirectLink::FRawInfo & RawInfo)
```

[Разбор связанной реализации](symbols-0243.md#sym-242339)

Комментарий исходника

```
Begin DirectLink::IEndpointObserver interface
```

<a id="sym-242305"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::RegisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 44 · prototype

```
bool DatasmithRuntime::FDirectLinkEndpointProxy::RegisterDestination(const TCHAR * StreamName,TSharedPtr<FDestinationProxy> DestinationProxy)
```

[Разбор связанной реализации](symbols-0243.md#sym-242328)

Комментарий исходника

```
Register a destination to the end point
```

<a id="sym-242306"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::UnregisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 47 · prototype

```
void DatasmithRuntime::FDirectLinkEndpointProxy::UnregisterDestination(TSharedPtr<FDestinationProxy> DestinationProxy)
```

[Разбор связанной реализации](symbols-0243.md#sym-242329)

Комментарий исходника

```
Unregister a destination to the end point
```

<a id="sym-242307"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::OpenConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 50 · prototype

```
bool DatasmithRuntime::FDirectLinkEndpointProxy::OpenConnection(const DirectLink::FSourceHandle & SourceHandle,const DirectLink::FDestinationHandle & DestinationHandle)
```

[Разбор связанной реализации](symbols-0243.md#sym-242330)

Комментарий исходника

```
Open a connection between a given source and a given destination
```

<a id="sym-242308"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::CloseConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 53 · prototype

```
void DatasmithRuntime::FDirectLinkEndpointProxy::CloseConnection(const DirectLink::FSourceHandle & SourceHandle,const DirectLink::FDestinationHandle & DestinationHandle)
```

[Разбор связанной реализации](symbols-0243.md#sym-242331)

Комментарий исходника

```
Close a connection between a given source and a given destination
```

<a id="sym-242309"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceHandleFromIdentifier

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 56 · prototype

```
DirectLink::FSourceHandle DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceHandleFromIdentifier(uint32 SourceIdentifier)
```

[Разбор связанной реализации](symbols-0243.md#sym-242334)

Комментарий исходника

```
Returns a source handle based on a given UI identifier
```

<a id="sym-242310"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::ComputeSourceIdentifier

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 59 · prototype

```
uint32 DatasmithRuntime::FDirectLinkEndpointProxy::ComputeSourceIdentifier(const DirectLink::FSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0243.md#sym-242333)

Комментарий исходника

```
Compute a UI identifier for a given source handle
```

<a id="sym-242311"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 62 · prototype

```
FString DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceName(const DirectLink::FSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0243.md#sym-242332)

Комментарий исходника

```
Returns the name of the source associated to a given handle
```

<a id="sym-242312"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 65 · prototype

```
DirectLink::FSourceHandle DatasmithRuntime::FDirectLinkEndpointProxy::GetConnection(const DirectLink::FDestinationHandle & DestinationHandle)
```

[Разбор связанной реализации](symbols-0243.md#sym-242337)

Комментарий исходника

```
Returns the source handle a give destination is connected to
```

<a id="sym-242313"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::SetChangeNotifier

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 68 · function

```
void DatasmithRuntime::FDirectLinkEndpointProxy::SetChangeNotifier(FDatasmithRuntimeChangeEvent * InNotifyChange)
```

Выполняет присваивание NotifyChange из InNotifyChange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в NotifyChange значение InNotifyChange
```

<a id="sym-242314"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetEndPointName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 74 · prototype

```
FString DatasmithRuntime::FDirectLinkEndpointProxy::GetEndPointName()
```

[Разбор связанной реализации](symbols-0243.md#sym-242335)

Комментарий исходника

```
Returns the name of the end point
```

<a id="sym-242315"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetListOfSources

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 77 · prototype

```
const TArray<FDatasmithRuntimeSourceInfo> & DatasmithRuntime::FDirectLinkEndpointProxy::GetListOfSources() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242336)

Комментарий исходника

```
Returns the list of public sources available on the DirectLink network
```

<a id="sym-242316"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::Tick

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 81 · prototype

```
void DatasmithRuntime::FDirectLinkEndpointProxy::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0243.md#sym-242340)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-242317"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::IsTickable

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 83 · function

```
bool DatasmithRuntime::FDirectLinkEndpointProxy::IsTickable() const
```

AST · строки 83–86

```
85 Возвращает ReceiverEndpoint.IsValid() && bIsDirty
```

<a id="sym-242318"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetStatId

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 88 · function

```
TStatId DatasmithRuntime::FDirectLinkEndpointProxy::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDirectLinkEndpointProxy, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDirectLinkEndpointProxy, STATGROUP_Tickables)
```

<a id="sym-242319"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::FDirectLinkEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 95 · function

```
DatasmithRuntime::FDirectLinkEndpointProxy::FDirectLinkEndpointProxy()
```

AST · строки 95–95

```
95 Инициализирует — : bIsDirty(false), NotifyChange(nullptr)
95 Пустое тело функции.
```

<a id="sym-242320"></a>

## UDirectLinkProxy::UDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 125 · function

```
UDirectLinkProxy::UDirectLinkProxy()
```

AST · строки 125–133

```
127 Объявляет — using namespace DatasmithRuntime;
129 Если (!HasAnyFlags(RF_ClassDefaultObject))
131   Вызывает FDestinationProxy::GetEndpointProxy().SetChangeNotifier(&OnDirectLinkChange)
```

<a id="sym-242321"></a>

## UDirectLinkProxy::~UDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 135 · function

```
UDirectLinkProxy::~UDirectLinkProxy()
```

AST · строки 135–140

```
137 Объявляет — using namespace DatasmithRuntime;
139 Вызывает FDestinationProxy::GetEndpointProxy().SetChangeNotifier(nullptr)
```

<a id="sym-242322"></a>

## UDirectLinkProxy::GetEndPointName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 142 · function

```
FString UDirectLinkProxy::GetEndPointName()
```

AST · строки 142–145

```
144 Возвращает EndPointName
```

<a id="sym-242323"></a>

## UDirectLinkProxy::GetListOfSources

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 147 · function

```
TArray<FDatasmithRuntimeSourceInfo> UDirectLinkProxy::GetListOfSources()
```

AST · строки 147–152

```
149 Объявляет — using namespace DatasmithRuntime;
151 Возвращает FDestinationProxy::GetEndpointProxy().GetListOfSources()
```

<a id="sym-242324"></a>

## DatasmithRuntime::FDestinationProxy::InitializeEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 158 · function

```
void DatasmithRuntime::FDestinationProxy::InitializeEndpointProxy()
```

AST · строки 158–179

```
160 Вызывает ensure(!EndpointProxy.IsValid())
161 Записывает в EndpointProxy значение TSharedPtr<FDirectLinkEndpointProxy>(new FDirectLinkEndpointProxy())
162 Вызывает ensure(EndpointProxy.IsValid())
165 Записывает в DirectLinkProxy значение TStrongObjectPtr<UDirectLinkProxy>(NewObject<UDirectLinkProxy>())
168 Ветка препроцессора — #if !NO_LOGGING
169   Вызывает LogDatasmith.SetVerbosity( ELogVerbosity::Warning )
170   Ветка препроцессора — #ifndef DIRECTLINK_LOG
171     Вызывает LogDirectLink.SetVerbosity( ELogVerbosity::Warning )
172     Вызывает LogDirectLinkNet.SetVerbosity( ELogVerbosity::Warning )
174   Ветка препроцессора — #if !WITH_EDITOR || defined(NO_DL_DEBUG)
175     Вызывает LogDirectLink.SetVerbosity( ELogVerbosity::Warning )
176     Вызывает LogDirectLinkNet.SetVerbosity( ELogVerbosity::Warning )
```

<a id="sym-242325"></a>

## DatasmithRuntime::FDestinationProxy::ShutdownEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 181 · function

```
void DatasmithRuntime::FDestinationProxy::ShutdownEndpointProxy()
```

AST · строки 181–185

```
183 Вызывает DirectLinkProxy.Reset()
184 Вызывает FDestinationProxy::EndpointProxy.Reset()
```

<a id="sym-242326"></a>

## DatasmithRuntime::FDestinationProxy::GetListOfSources

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 187 · function

```
const TArray<FDatasmithRuntimeSourceInfo> & DatasmithRuntime::FDestinationProxy::GetListOfSources()
```

Границы Ctags · строки 187–192

```
189 Объявляет — static TArray<FDatasmithRuntimeSourceInfo> EmptyList;
191 Возвращает FDestinationProxy::EndpointProxy ? FDestinationProxy::EndpointProxy->GetListOfSources() : EmptyList
```

<a id="sym-242327"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::~FDirectLinkEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 194 · function

```
DatasmithRuntime::FDirectLinkEndpointProxy::~FDirectLinkEndpointProxy()
```

AST · строки 194–201

```
196 Если (ReceiverEndpoint.IsValid())
198   Вызывает ReceiverEndpoint->RemoveEndpointObserver(this)
199   Вызывает ReceiverEndpoint.Reset()
```

<a id="sym-242328"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::RegisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 203 · function

```
bool DatasmithRuntime::FDirectLinkEndpointProxy::RegisterDestination(const TCHAR * StreamName,TSharedPtr<FDestinationProxy> DestinationProxy)
```

AST · строки 203–241

```
205 Объявляет — using namespace DirectLink;
207 Если (DestinationProxy.IsValid())
209   Если (!ReceiverEndpoint.IsValid())
211     Вызывает ReceiverEndpoint.Reset()
212     Объявляет — bool bInit = true;
213     Ветка препроцессора — #if !WITH_EDITOR
214       Записывает в bInit значение (FModuleManager::Get().LoadModule(TEXT("Messaging"))) && (FModuleManager::Get().LoadModule(TEXT("Networking"))) && (FModuleManager::Get().LoadModule(TEXT("UdpMessaging")))
219     Если (!bInit)
221       Возвращает false
224     Записывает в ReceiverEndpoint значение MakeUnique<FEndpoint>(EndPointName)
225     Вызывает ReceiverEndpoint->AddEndpointObserver(this)
226     Вызывает ReceiverEndpoint->SetVerbose()
229   Вызывает check(ReceiverEndpoint.IsValid())
231   Записывает в DestinationProxy->GetDestinationHandle() значение ReceiverEndpoint->AddDestination(StreamName, DirectLink::EVisibility::Public, StaticCastSharedPtr<IConnectionRequestHandler>(DestinationProxy))
233   Если (DestinationProxy->GetDestinationHandle().IsValid())
235     Вызывает DestinationList.Add(DestinationProxy->GetDestinationHandle(), DestinationProxy)
236     Возвращает true
240 Возвращает false
```

<a id="sym-242329"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::UnregisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 243 · function

```
void DatasmithRuntime::FDirectLinkEndpointProxy::UnregisterDestination(TSharedPtr<FDestinationProxy> DestinationProxy)
```

AST · строки 243–252

```
245 Объявляет — DirectLink::FDestinationHandle& DestinationHandle = DestinationProxy->GetDestinationHandle();
247 Если (ReceiverEndpoint.IsValid() && DestinationList.Contains(DestinationHandle))
249   Вызывает DestinationList.Remove(DestinationHandle)
250   Вызывает ReceiverEndpoint->RemoveDestination(DestinationHandle)
```

<a id="sym-242330"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::OpenConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 254 · function

```
bool DatasmithRuntime::FDirectLinkEndpointProxy::OpenConnection(const DirectLink::FSourceHandle & SourceHandle,const DirectLink::FDestinationHandle & DestinationHandle)
```

AST · строки 254–266

```
256 Объявляет — using namespace DirectLink;
258 Если (ReceiverEndpoint.IsValid())
260   Объявляет — FEndpoint::EOpenStreamResult Result = ReceiverEndpoint->OpenStream(SourceHandle, DestinationHandle);
262   Возвращает Result == FEndpoint::EOpenStreamResult::Opened || Result == FEndpoint::EOpenStreamResult::AlreadyOpened
265 Возвращает false
```

<a id="sym-242331"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::CloseConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 268 · function

```
void DatasmithRuntime::FDirectLinkEndpointProxy::CloseConnection(const DirectLink::FSourceHandle & SourceHandle,const DirectLink::FDestinationHandle & DestinationHandle)
```

AST · строки 268–275

```
270 Если (ReceiverEndpoint.IsValid())
272   Вызывает ReceiverEndpoint->CloseStream(SourceHandle, DestinationHandle)
```

<a id="sym-242332"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 277 · function

```
FString DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceName(const DirectLink::FSourceHandle & SourceHandle)
```

AST · строки 277–297

```
279 Объявляет — using namespace DirectLink;
281 Если (ReceiverEndpoint.IsValid() && SourceHandle.IsValid())
283   Объявляет — FRawInfo RawInfo = ReceiverEndpoint->GetRawInfoCopy();
285   Если (FRawInfo::FDataPointInfo* DataPointInfoPtr = RawInfo.DataPointsInfo.Find(SourceHandle))
287     Если (RawInfo.EndpointsInfo.Contains(DataPointInfoPtr->EndpointAddress))
289       Объявляет — const FRawInfo::FEndpointInfo& EndPointInfo = RawInfo.EndpointsInfo[DataPointInfoPtr->EndpointAddress];
291       Возвращает DataPointInfoPtr->Name + TEXT("-") + EndPointInfo.ExecutableName + TEXT("-") + FString::FromInt((int32)EndPointInfo.ProcessId)
296 Возвращает FString()
```

<a id="sym-242333"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::ComputeSourceIdentifier

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 299 · function

```
uint32 DatasmithRuntime::FDirectLinkEndpointProxy::ComputeSourceIdentifier(const DirectLink::FSourceHandle & SourceHandle)
```

AST · строки 299–318

```
301 Объявляет — using namespace DirectLink;
303 Если (ReceiverEndpoint.IsValid() && SourceHandle.IsValid())
305   Объявляет — FRawInfo RawInfo = ReceiverEndpoint->GetRawInfoCopy();
307   Если (FRawInfo::FDataPointInfo* DataPointInfoPtr = RawInfo.DataPointsInfo.Find(SourceHandle))
309     Если (FRawInfo::FEndpointInfo* EndPointInfoPtr = RawInfo.EndpointsInfo.Find(DataPointInfoPtr->EndpointAddress))
312       Возвращает HashCombine(GetTypeHash(SourceHandle), GetTypeHash(DataPointInfoPtr->EndpointAddress))
317 Возвращает 0xffffffff
```

<a id="sym-242334"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceHandleFromIdentifier

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 320 · function

```
DirectLink::FSourceHandle DatasmithRuntime::FDirectLinkEndpointProxy::GetSourceHandleFromIdentifier(uint32 SourceIdentifier)
```

AST · строки 320–338

```
322 Объявляет — using namespace DirectLink;
324 Если (ReceiverEndpoint.IsValid())
326   Объявляет — FRawInfo RawInfo = ReceiverEndpoint->GetRawInfoCopy();
328   Перебор — for (TPair<FGuid, FRawInfo::FDataPointInfo>& DataPointInfo : RawInfo.DataPointsInfo)
330     Если (ComputeSourceIdentifier(DataPointInfo.Key) == SourceIdentifier)
332       Возвращает DataPointInfo.Key
337 Возвращает FSourceHandle()
```

<a id="sym-242335"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetEndPointName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 340 · function

```
FString DatasmithRuntime::FDirectLinkEndpointProxy::GetEndPointName()
```

AST · строки 340–343

```
342 Возвращает ReceiverEndpoint.IsValid() ? EndPointName : TEXT("Invalid")
```

<a id="sym-242336"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetListOfSources

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 345 · function

```
const TArray<FDatasmithRuntimeSourceInfo> & DatasmithRuntime::FDirectLinkEndpointProxy::GetListOfSources() const
```

Границы Ctags · строки 345–348

```
347 Возвращает LastSources
```

<a id="sym-242337"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::GetConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 350 · function

```
DirectLink::FSourceHandle DatasmithRuntime::FDirectLinkEndpointProxy::GetConnection(const DirectLink::FDestinationHandle & DestinationHandle)
```

AST · строки 350–368

```
352 Объявляет — using namespace DirectLink;
354 Если (ReceiverEndpoint.IsValid())
356   Объявляет — FRawInfo RawInfo = ReceiverEndpoint->GetRawInfoCopy();
358   Перебор — for (FRawInfo::FStreamInfo& StreamInfo : RawInfo.StreamsInfo)
360     Если (/*StreamInfo.bIsActive && */StreamInfo.Destination == DestinationHandle)
362       Возвращает StreamInfo.Source
367 Возвращает FSourceHandle()
```

<a id="sym-242338"></a>

## DatasmithRuntime::ComputeRawInfoHash

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 370 · function

```
FMD5Hash DatasmithRuntime::ComputeRawInfoHash(const DirectLink::FRawInfo & RawInfo)
```

AST · строки 370–407

```
372 Объявляет — using namespace DirectLink;
374 Объявляет — TArray<FGuid> Keys;
375 Вызывает RawInfo.DataPointsInfo.GenerateKeyArray(Keys)
376 Вызывает Keys.Sort()
378 Объявляет — TArray<uint8> Buffer;
379 Объявляет — FMemoryWriter Ar( Buffer );
381 Перебор — for (FGuid& Guid : Keys)
383   Объявляет — FRawInfo::FDataPointInfo& DataPointInfo = const_cast<FRawInfo::FDataPointInfo&>(RawInfo.DataPointsInfo[Guid]);
384   Если (!DataPointInfo.bIsSource)
386     Переходит к следующей итерации — continue;
389   Операция — Ar << Guid
390   Операция — Ar << DataPointInfo.Name
391   Операция — Ar << DataPointInfo.bIsOnThisEndpoint
393   Вызывает ensure(RawInfo.EndpointsInfo.Contains(DataPointInfo.EndpointAddress))
394   Объявляет — FRawInfo::FEndpointInfo& EndpointInfo = const_cast<FRawInfo::FEndpointInfo&>(RawInfo.EndpointsInfo[DataPointInfo.EndpointAddress]);
396   Операция — Ar << EndpointInfo.ProcessId
397   Операция — Ar << EndpointInfo.ExecutableName
400 Объявляет — FMD5 MD5;
401 Вызывает MD5.Update(Buffer.GetData(), Buffer.Num())
403 Объявляет — FMD5Hash Hash;
404 Вызывает Hash.Set(MD5)
406 Возвращает Hash
```

<a id="sym-242339"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::OnStateChanged

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 409 · function

```
void DatasmithRuntime::FDirectLinkEndpointProxy::OnStateChanged(const DirectLink::FRawInfo & RawInfo)
```

AST · строки 409–487

```
411 Объявляет — using namespace DirectLink;
414 Объявляет — TSet<FGuid> FoundActiveConnections;
416 Объявляет — FRWScopeLock _(RawInfoCopyLock, SLT_Write);
418 Перебор — for ( const FRawInfo::FStreamInfo& StreamInfo : RawInfo.StreamsInfo)
420   Если (!(StreamInfo.ConnectionState == DirectLink::EStreamConnectionState::Active || StreamInfo.ConnectionState == DirectLink::EStreamConnectionState::RequestSent))
423     Переходит к следующей итерации — continue;
426   Если (TSharedPtr<FDestinationProxy>* DestinationProxyPtr = DestinationList.Find(StreamInfo.Destination))
428     Вызывает FoundActiveConnections.Add(StreamInfo.Destination)
430     Если (StreamInfo.CommunicationStatus.IsTransmitting())
432       Объявляет — int32 IsTransmitting = StreamInfo.CommunicationStatus.IsTransmitting() ? 1 : 0;
433       Объявляет — float Progress = StreamInfo.CommunicationStatus.GetProgress() * 100.f;
439 Перебор — for (TPair<DirectLink::FDestinationHandle, TSharedPtr<FDestinationProxy>>& Entry : DestinationList)
441   Если (Entry.Value->IsConnected() && !FoundActiveConnections.Contains(Entry.Key))
444     Если (!OpenConnection(Entry.Value->GetConnectedSourceHandle(), Entry.Key))
446       Вызывает Entry.Value->ResetConnection()
451 Объявляет — FMD5Hash NewHash = ComputeRawInfoHash(RawInfo);
453 Если (NewHash == LastHash)
455   Завершает вызов без значения
459 Записывает в LastHash значение NewHash
462 Вызывает LastSources.Reset()
463 Перебор — for (const TPair<FGuid, FRawInfo::FDataPointInfo>& MapEntry : RawInfo.DataPointsInfo)
465   Объявляет — const FGuid& DataPointId = MapEntry.Key;
466   Объявляет — const FRawInfo::FDataPointInfo& DataPointInfo = MapEntry.Value;
468   Если (DataPointInfo.bIsSource && DataPointInfo.EndpointAddress != RawInfo.ThisEndpointAddress)
470     Вызывает ensure(RawInfo.EndpointsInfo.Contains(DataPointInfo.EndpointAddress))
471     Объявляет — const FRawInfo::FEndpointInfo& EndPointInfo = RawInfo.EndpointsInfo[DataPointInfo.EndpointAddress];
474     Если (!EndPointInfo.bIsLocal)
476       Переходит к следующей итерации — continue;
479     Объявляет — const FString& SourceName = DataPointInfo.Name;
481     Объявляет — FString SourceLabel = SourceName + TEXT("-") + EndPointInfo.ExecutableName + TEXT("-") + FString::FromInt((int32)EndPointInfo.ProcessId);
482     Вызывает LastSources.Emplace(SourceLabel, DataPointId)
486 Записывает в bIsDirty значение NotifyChange != nullptr
```

<a id="sym-242340"></a>

## DatasmithRuntime::FDirectLinkEndpointProxy::Tick

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 489 · function

```
void DatasmithRuntime::FDirectLinkEndpointProxy::Tick(float DeltaSeconds)
```

AST · строки 489–494

```
491 Объявляет — FRWScopeLock _(RawInfoCopyLock, SLT_Write);
492 Вызывает NotifyChange->Broadcast()
493 Записывает в bIsDirty значение false
```

<a id="sym-242341"></a>

## DatasmithRuntime::FDestinationProxy::FDestinationProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 496 · function

```
DatasmithRuntime::FDestinationProxy::FDestinationProxy(FDatasmithSceneReceiver_ISceneChangeListener * InChangeListener)
```

AST · строки 496–499

```
497 Инициализирует — : ChangeListener(InChangeListener)
498 Пустое тело функции.
```

<a id="sym-242342"></a>

## DatasmithRuntime::FDestinationProxy::~FDestinationProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 501 · function

```
DatasmithRuntime::FDestinationProxy::~FDestinationProxy()
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-242343"></a>

## DatasmithRuntime::FDestinationProxy::OpenConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 505 · function

```
bool DatasmithRuntime::FDestinationProxy::OpenConnection(uint32 SourceIdentifier)
```

AST · строки 505–508

```
507 Возвращает OpenConnection(EndpointProxy->GetSourceHandleFromIdentifier(SourceIdentifier))
```

<a id="sym-242344"></a>

## DatasmithRuntime::FDestinationProxy::CloseConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 510 · function

```
void DatasmithRuntime::FDestinationProxy::CloseConnection()
```

AST · строки 510–517

```
512 Если (ConnectedSource.IsValid() && Destination.IsValid())
514   Вызывает EndpointProxy->CloseConnection(ConnectedSource, Destination)
515   Вызывает ResetConnection()
```

<a id="sym-242345"></a>

## DatasmithRuntime::FDestinationProxy::GetSourceName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 519 · function

```
FString DatasmithRuntime::FDestinationProxy::GetSourceName()
```

AST · строки 519–522

```
521 Возвращает ConnectedSource.IsValid() ? EndpointProxy->GetSourceName(ConnectedSource) : TEXT("None")
```

<a id="sym-242346"></a>

## DatasmithRuntime::FDestinationProxy::RegisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 524 · function

```
bool DatasmithRuntime::FDestinationProxy::RegisterDestination(const TCHAR * StreamName)
```

AST · строки 524–533

```
526 Объявляет — using namespace DirectLink;
528 Вызывает UnregisterDestination()
530 Вызывает EndpointProxy->RegisterDestination(StreamName, this->AsShared() )
532 Возвращает Destination.IsValid()
```

<a id="sym-242347"></a>

## DatasmithRuntime::FDestinationProxy::UnregisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 535 · function

```
void DatasmithRuntime::FDestinationProxy::UnregisterDestination()
```

AST · строки 535–549

```
537 Объявляет — using namespace DirectLink;
539 Если (Destination.IsValid())
541   Вызывает CloseConnection()
543   Вызывает EndpointProxy->UnregisterDestination(this->AsShared())
545   Записывает в Destination значение FDestinationHandle()
548 Записывает в ConnectedSource значение FSourceHandle()
```

<a id="sym-242348"></a>

## DatasmithRuntime::FDestinationProxy::OpenConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.cpp, строка 551 · function

```
bool DatasmithRuntime::FDestinationProxy::OpenConnection(const DirectLink::FSourceHandle & SourceHandle)
```

AST · строки 551–580

```
553 Объявляет — using namespace DirectLink;
555 Если (SourceHandle.IsValid())
557   Если (Destination.IsValid())
559     Если (ConnectedSource.IsValid() && SourceHandle != ConnectedSource)
561       Вызывает EndpointProxy->CloseConnection(ConnectedSource, Destination)
562       Записывает в ConnectedSource значение FSourceHandle()
563       Вызывает SceneReceiver.Reset()
566     Если (ChangeListener)
568       Записывает в SceneReceiver значение MakeShared<FDatasmithSceneReceiver>()
569       Вызывает SceneReceiver->SetChangeListener(ChangeListener)
572     Если (EndpointProxy->OpenConnection(SourceHandle, Destination))
574       Записывает в ConnectedSource значение SourceHandle
579 Возвращает SourceHandle.IsValid() && SourceHandle == ConnectedSource
```

<a id="sym-242349"></a>

## DatasmithRuntime::GetDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 19 · prototype

```
class:UDirectLinkProxy * DatasmithRuntime::GetDirectLinkProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242302)

<a id="sym-242350"></a>

## DatasmithRuntime::FDestinationProxy::FDestinationProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 28 · prototype

```
DatasmithRuntime::FDestinationProxy::FDestinationProxy(FDatasmithSceneReceiver::ISceneChangeListener * InChangeListener)
```

Реализация для этой записи пока не установлена.

<a id="sym-242351"></a>

## DatasmithRuntime::FDestinationProxy::~FDestinationProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 29 · prototype

```
DatasmithRuntime::FDestinationProxy::~FDestinationProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242342)

<a id="sym-242352"></a>

## DatasmithRuntime::FDestinationProxy::CanOpenNewConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 32 · function

```
bool DatasmithRuntime::FDestinationProxy::CanOpenNewConnection(const FSourceInformation &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-242353"></a>

## DatasmithRuntime::FDestinationProxy::GetSceneReceiver

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 37 · function

```
TSharedPtr<DirectLink::ISceneReceiver> DatasmithRuntime::FDestinationProxy::GetSceneReceiver(const FSourceInformation &)
```

Выбирает возвращаемое выражение по условию ChangeListener. При истинном условии вычисляется SceneReceiver, при ложном — nullptr.

AST · строки 37–40

```
39 Возвращает ChangeListener? SceneReceiver : nullptr
```

<a id="sym-242354"></a>

## DatasmithRuntime::FDestinationProxy::RegisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 44 · prototype

```
bool DatasmithRuntime::FDestinationProxy::RegisterDestination(const TCHAR * StreamName)
```

[Разбор связанной реализации](symbols-0243.md#sym-242346)

Комментарий исходника

```
Register as a scene provider to the associated end point
```

<a id="sym-242355"></a>

## DatasmithRuntime::FDestinationProxy::UnregisterDestination

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 47 · prototype

```
void DatasmithRuntime::FDestinationProxy::UnregisterDestination()
```

[Разбор связанной реализации](symbols-0243.md#sym-242347)

Комментарий исходника

```
Unregister as a scene provider to the associated end point
```

<a id="sym-242356"></a>

## DatasmithRuntime::FDestinationProxy::CanConnect

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 49 · function

```
bool DatasmithRuntime::FDestinationProxy::CanConnect()
```

Возвращает результат Destination.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Destination.IsValid()
```

<a id="sym-242357"></a>

## DatasmithRuntime::FDestinationProxy::IsConnected

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 51 · function

```
bool DatasmithRuntime::FDestinationProxy::IsConnected()
```

AST · строки 51–51

```
51 Возвращает Destination.IsValid() && ConnectedSource.IsValid()
```

<a id="sym-242358"></a>

## DatasmithRuntime::FDestinationProxy::OpenConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 57 · prototype

```
bool DatasmithRuntime::FDestinationProxy::OpenConnection(uint32 SourceIdentifier)
```

[Разбор связанной реализации](symbols-0243.md#sym-242343)

Комментарий исходника

```
Open a connection with the source handle associated to the incoming identifier
@note the identifier is used by the Game UI
```

<a id="sym-242359"></a>

## DatasmithRuntime::FDestinationProxy::OpenConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 60 · prototype

```
bool DatasmithRuntime::FDestinationProxy::OpenConnection(const DirectLink::FSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0243.md#sym-242348)

Комментарий исходника

```
Open a connection with the given source handle
```

<a id="sym-242360"></a>

## DatasmithRuntime::FDestinationProxy::CloseConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 63 · prototype

```
void DatasmithRuntime::FDestinationProxy::CloseConnection()
```

[Разбор связанной реализации](symbols-0243.md#sym-242344)

Комментарий исходника

```
Close the existing connection
```

<a id="sym-242361"></a>

## DatasmithRuntime::FDestinationProxy::GetSourceName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 66 · prototype

```
FString DatasmithRuntime::FDestinationProxy::GetSourceName()
```

[Разбор связанной реализации](symbols-0243.md#sym-242345)

Комментарий исходника

```
Returns the name of the connected source. "None" if there is no connection
```

<a id="sym-242362"></a>

## DatasmithRuntime::FDestinationProxy::InitializeEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 72 · prototype

```
void DatasmithRuntime::FDestinationProxy::InitializeEndpointProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242324)

Комментарий исходника

```
Create the unique end point proxy used by all ADatasmithRuntimeActors
@note: This is called when the DatasmithRuntime module is loaded
```

<a id="sym-242363"></a>

## DatasmithRuntime::FDestinationProxy::ShutdownEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 78 · prototype

```
void DatasmithRuntime::FDestinationProxy::ShutdownEndpointProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242325)

Комментарий исходника

```
Delete the end point proxy
@note: This is called when the DatasmithRuntime module is unloaded
```

<a id="sym-242364"></a>

## DatasmithRuntime::FDestinationProxy::GetEndpointProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 81 · function

```
FDirectLinkEndpointProxy & DatasmithRuntime::FDestinationProxy::GetEndpointProxy()
```

Границы Ctags · строки 81–84

```
83 Возвращает *EndpointProxy
```

<a id="sym-242365"></a>

## DatasmithRuntime::FDestinationProxy::GetListOfSources

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 86 · prototype

```
const TArray<FDatasmithRuntimeSourceInfo> & DatasmithRuntime::FDestinationProxy::GetListOfSources()
```

[Разбор связанной реализации](symbols-0243.md#sym-242326)

<a id="sym-242366"></a>

## DatasmithRuntime::FDestinationProxy::ResetConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 89 · function

```
void DatasmithRuntime::FDestinationProxy::ResetConnection()
```

AST · строки 89–93

```
91 Записывает в ConnectedSource значение DirectLink::FSourceHandle()
92 Вызывает SceneReceiver.Reset()
```

<a id="sym-242367"></a>

## DatasmithRuntime::FDestinationProxy::GetScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 96 · function

```
TSharedPtr<IDatasmithScene> DatasmithRuntime::FDestinationProxy::GetScene()
```

AST · строки 96–99

```
98 Возвращает SceneReceiver.IsValid() ? SceneReceiver->GetScene() : TSharedPtr<IDatasmithScene>()
```

<a id="sym-242368"></a>

## DatasmithRuntime::FDestinationProxy::GetDestinationHandle

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 101 · function

```
const DirectLink::FDestinationHandle & DatasmithRuntime::FDestinationProxy::GetDestinationHandle() const
```

Границы Ctags · строки 101–101

```
101 Возвращает Destination
```

<a id="sym-242369"></a>

## DatasmithRuntime::FDestinationProxy::GetDestinationHandle

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 103 · function

```
DirectLink::FDestinationHandle & DatasmithRuntime::FDestinationProxy::GetDestinationHandle()
```

Границы Ctags · строки 103–103

```
103 Возвращает Destination
```

<a id="sym-242370"></a>

## DatasmithRuntime::FDestinationProxy::GetConnectedSourceHandle

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/DirectLinkUtils.h, строка 105 · function

```
const DirectLink::FSourceHandle & DatasmithRuntime::FDestinationProxy::GetConnectedSourceHandle() const
```

Границы Ctags · строки 105–105

```
105 Возвращает ConnectedSource
```

<a id="sym-242371"></a>

## DatasmithRuntime::FFreeImageWrapper::IsValid

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 41 · function

```
bool DatasmithRuntime::FFreeImageWrapper::IsValid()
```

Результат определяет оператор != для левого операнда FreeImageDllHandle и правого операнда nullptr.

AST · строки 41–41

```
41 Возвращает FreeImageDllHandle != nullptr
```

<a id="sym-242372"></a>

## DatasmithRuntime::FFreeImageWrapper::FreeImage_Initialise

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 43 · prototype

```
void DatasmithRuntime::FFreeImageWrapper::FreeImage_Initialise()
```

[Разбор связанной реализации](symbols-0243.md#sym-242397)

<a id="sym-242373"></a>

## DatasmithRuntime::ImageReaderInitialize

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 50 · function

```
void DatasmithRuntime::ImageReaderInitialize()
```

AST · строки 50–55

```
52 Ветка препроцессора — #if WITH_FREEIMAGE_LIB
53   Вызывает FFreeImageWrapper::FreeImage_Initialise()
```

<a id="sym-242374"></a>

## DatasmithRuntime::GetTextureDataInternal

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 58 · prototype

```
bool DatasmithRuntime::GetTextureDataInternal(FIBITMAP * Bitmap,FREE_IMAGE_FORMAT FileType,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242396)

<a id="sym-242375"></a>

## DatasmithRuntime::GetBitmapPixelInfo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 60 · function

```
void DatasmithRuntime::GetBitmapPixelInfo(FIBITMAP * Bitmap,int32 & BitsPerPixel,int32 & ChannelCount)
```

AST · строки 60–128

```
62 Записывает в BitsPerPixel значение FreeImage_GetBPP(Bitmap)
63 Записывает в ChannelCount значение -1
64 Выбор ветви — switch (FreeImage_GetImageType(Bitmap))
66   Ветка FIT_RGB16
67   Ветка FIT_RGBF
69     Записывает в ChannelCount значение 3
70     Выходит из ближайшего цикла или switch — break;
72   Ветка FIT_RGBAF
73   Ветка FIT_RGBA16
75     Записывает в ChannelCount значение 4
76     Выходит из ближайшего цикла или switch — break;
78   Ветка FIT_UINT16
79   Ветка FIT_INT16
81     Записывает в ChannelCount значение BitsPerPixel / 16
82     Выходит из ближайшего цикла или switch — break;
84   Ветка FIT_UINT32
85   Ветка FIT_INT32
86   Ветка FIT_FLOAT
88     Записывает в ChannelCount значение BitsPerPixel / 32
89     Выходит из ближайшего цикла или switch — break;
91   Ветка FIT_DOUBLE
93     Записывает в ChannelCount значение BitsPerPixel / 64
94     Выходит из ближайшего цикла или switch — break;
96   Ветка FIT_COMPLEX
98     Записывает в ChannelCount значение BitsPerPixel / 128
99     Выходит из ближайшего цикла или switch — break;
101   Ветка FIT_BITMAP
103     Если (BitsPerPixel == 16)
107       Объявляет — unsigned RedMask = FreeImage_GetRedMask(Bitmap);
108       Объявляет — unsigned GreenMask = FreeImage_GetGreenMask(Bitmap);
109       Объявляет — unsigned BlueMask = FreeImage_GetBlueMask(Bitmap);
110       Если ( (RedMask == FI16_565_RED_MASK && GreenMask == FI16_565_GREEN_MASK && BlueMask == FI16_565_BLUE_MASK) || (RedMask == FI16_555_RED_MASK && GreenMask == FI16_555_GREEN_MASK && BlueMask == FI16_555_BLUE_MASK))
113         Записывает в ChannelCount значение 3
116     Иначе
118       Записывает в ChannelCount значение BitsPerPixel == 32 ? 4 : (BitsPerPixel == 24 ? 3 : 1)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка FIT_UNKNOWN
123   Ветка default
125     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-242376"></a>

## DatasmithRuntime::PreviousPowerOfTwo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 130 · function

```
int32 DatasmithRuntime::PreviousPowerOfTwo(int32 Reference)
```

AST · строки 130–141

```
132 Объявляет — int32 PreviousValue = 2;
133 Объявляет — int32 NextValue = PreviousValue << 1;
134 Цикл с условием — while (Reference > NextValue)
136   Записывает в PreviousValue значение NextValue
137   Записывает в NextValue значение PreviousValue << 1
140 Возвращает PreviousValue
```

<a id="sym-242377"></a>

## DatasmithRuntime::NextPowerOfTwo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 143 · function

```
int32 DatasmithRuntime::NextPowerOfTwo(int32 Reference)
```

AST · строки 143–146

```
145 Возвращает PreviousPowerOfTwo(Reference) << 1
```

<a id="sym-242378"></a>

## DatasmithRuntime::NearestPowerOfTwo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 148 · function

```
int32 DatasmithRuntime::NearestPowerOfTwo(int32 Reference)
```

AST · строки 148–162

```
150 Объявляет — int32 PreviousValue = PreviousPowerOfTwo(Reference);
152 Объявляет — int32 NextValue = PreviousValue << 1;
154 Если ((NextValue - Reference)<(Reference - PreviousValue))
156   Возвращает NextValue
158 Иначе
160   Возвращает PreviousValue
```

<a id="sym-242379"></a>

## DatasmithRuntime::ToPowerOfTwo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 164 · function

```
int32 DatasmithRuntime::ToPowerOfTwo(int32 Reference,EDSResizeTextureMode ResizeTexturesMode)
```

AST · строки 164–177

```
166 Выбор ветви — switch (ResizeTexturesMode)
168   Ветка EDSResizeTextureMode::NearestPowerOfTwo
169     Возвращает NearestPowerOfTwo(Reference)
170   Ветка EDSResizeTextureMode::PreviousPowerOfTwo
171     Возвращает PreviousPowerOfTwo(Reference)
172   Ветка EDSResizeTextureMode::NextPowerOfTwo
173     Возвращает NextPowerOfTwo(Reference)
174   Ветка default
175     Возвращает Reference
```

<a id="sym-242380"></a>

## DatasmithRuntime::NinePoints::NinePoints

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 182 · function

```
DatasmithRuntime::NinePoints::NinePoints()
```

AST · строки 182–182

```
182 Записывает в aa значение ab = ac = ba = bb = bc = ca = cb = cc = 0
```

<a id="sym-242381"></a>

## DatasmithRuntime::Tile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 186 · function

```
int32 DatasmithRuntime::Tile(int32 x,int32 MaxTile)
```

AST · строки 186–199

```
188 Если (x < 0)
190   Записывает в x значение MaxTile - 1
193 Если (x >= MaxTile)
195   Записывает в x значение 0
198 Возвращает x
```

<a id="sym-242382"></a>

## DatasmithRuntime::PyramidProcess

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 201 · function

```
bool DatasmithRuntime::PyramidProcess(FIBITMAP * Grey,int32 Level)
```

AST · строки 201–236

```
203 Объявляет — int32 Height = FreeImage_GetHeight(Grey);
204 Объявляет — int32 Width = FreeImage_GetWidth(Grey);
206 Если (Height <= 8 || Width <= 8 || Level >3)
208   Возвращает false
211 Объявляет — FIBITMAP* GreyDown = FreeImage_Rescale(Grey, Width / 4, Height / 4, FREE_IMAGE_FILTER::FILTER_LANCZOS3);
213 Если (!PyramidProcess(GreyDown, Level + 1))
215   Вызывает FreeImage_Unload(GreyDown)
216   Возвращает true
219 Объявляет — FIBITMAP* GreyUp = FreeImage_Rescale(GreyDown, Width, Height, FREE_IMAGE_FILTER::FILTER_BICUBIC);
221 Цикл — for (int32 Index = 0; Index < Height; ++Index)
223   Объявляет — float* Bits = (float*)FreeImage_GetScanLine(Grey, Index);
224   Объявляет — float* bitsUp = (float*)FreeImage_GetScanLine(GreyUp, Index);
226   Цикл — for (int32 x = 0; x < Width; x++)
228     Записывает в Bits[x] значение (Bits[x] * 0.5f + bitsUp[x] * 0.5f) + bitsUp[x] * 1.5f
232 Вызывает FreeImage_Unload(GreyDown)
233 Вызывает FreeImage_Unload(GreyUp)
235 Возвращает true
```

<a id="sym-242383"></a>

## DatasmithRuntime::ConvertToNormalMap

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 238 · function

```
FIBITMAP * DatasmithRuntime::ConvertToNormalMap(FIBITMAP * Bump,bool bIsHighRange)
```

AST · строки 238–386

```
240 Объявляет — int32 Height = FreeImage_GetHeight(Bump);
241 Объявляет — int32 Width = FreeImage_GetWidth(Bump);
242 Объявляет — FIBITMAP* GreyPyramid = FreeImage_ConvertToFloat(Bump);
243 Объявляет — FIBITMAP* Normal = FreeImage_ConvertToRGBAF(Bump);
244 Вызывает FreeImage_Unload(Bump)
246 Если (!PyramidProcess(GreyPyramid, 1))
248   Возвращает nullptr
251 Объявляет — TArray<NinePoints> Values;
253 Вызывает Values.AddDefaulted(Height * Width)
256 Объявляет — float MinVal = 99999;
257 Объявляет — float MaxVal = -99999;
258 Цикл — for (int32 Index = 0; Index < Height; ++Index)
260   Объявляет — float* Bits = reinterpret_cast< float*>(FreeImage_GetScanLine(GreyPyramid, Index));
261   Цикл — for (int32 x = 0; x < Width; x++)
263     Записывает в Values[Index*Width + x].bb значение Bits[x]
264     Если (Values[Index*Width + x].bb > MaxVal)
266       Записывает в MaxVal значение Values[Index*Width + x].bb
269     Если (Values[Index*Width + x].bb < MinVal)
271       Записывает в MinVal значение Values[Index*Width + x].bb
276 Вызывает FreeImage_Unload(GreyPyramid)
278 Цикл — for (int32 Index = 0; Index < Height; ++Index)
280   Цикл — for (int32 x = 0; x < Width; x++) //equalize
282     Записывает в Values[Index*Width + x].bb значение (Values[Index*Width + x].bb - MinVal) / (MaxVal - MinVal)
286 Цикл — for (int32 Index = 0; Index < Height; ++Index)
288   Цикл — for (int32 x = 0; x < Width; x++)
290     Записывает в Values[Index*Width + x].aa значение Values[Tile(Index - 1, Height)*Width + Tile(x - 1, Width)].bb
291     Записывает в Values[Index*Width + x].ba значение Values[Tile(Index - 1, Height)*Width + x].bb
292     Записывает в Values[Index*Width + x].ca значение Values[Tile(Index - 1, Height)*Width + Tile(x + 1, Width)].bb
293     Записывает в Values[Index*Width + x].ab значение Values[ Index*Width + Tile(x - 1, Width)].bb
294     Записывает в Values[Index*Width + x].cb значение Values[ Index*Width + Tile(x + 1, Width)].bb
295     Записывает в Values[Index*Width + x].ac значение Values[Tile(Index + 1, Height)*Width + Tile(x - 1, Width)].bb
296     Записывает в Values[Index*Width + x].bc значение Values[Tile(Index + 1, Height)*Width + x].bb
297     Записывает в Values[Index*Width + x].cc значение Values[Tile(Index + 1, Height)*Width + Tile(x + 1, Width)].bb
301 Объявляет — float Scale = 1.0f;
302 Объявляет — float MaxValueN = 0.f;
304 Цикл — for (int32 Index = 0; Index < Height; ++Index)
306   Объявляет — FIRGBAF*Bits = (FIRGBAF*)FreeImage_GetScanLine(Normal, Index);
307   Цикл — for (int32 x = 0; x < Width; x++)
309     Объявляет — int32 pos = Index*Width + x;
311     Записывает в Bits[x].red значение (Scale* -(Values[pos].cc - Values[pos].ac + 2.0f*(Values[pos].cb - Values[pos].ab) + Values[pos].ca - Values[pos].aa))
312     Если (FMath::Abs(Bits[x].red) > MaxValueN)
314       Записывает в MaxValueN значение FMath::Abs(Bits[x].red)
317     Записывает в Bits[x].green значение -(Scale* -(Values[pos].aa - Values[pos].ac + 2.0f*(Values[pos].ba - Values[pos].bc) + Values[pos].ca - Values[pos].cc))
318     Если (FMath::Abs(Bits[x].green) > MaxValueN)
320       Записывает в MaxValueN значение FMath::Abs(Bits[x].green)
323     Записывает в Bits[x].blue значение 1.0f
324     Записывает в Bits[x].alpha значение Values[Index*Width + x].bb
328 Записывает в MaxValueN значение 1.0f / MaxValueN
329 Цикл — for (int32 Index = 0; Index < Height; ++Index)
331   Объявляет — FIRGBAF* Bits = (FIRGBAF*)FreeImage_GetScanLine(Normal, Index);
333   Цикл — for (int32 x = 0; x < Width; x++)
335     Записывает в Bits[x].red значение Bits[x].red * MaxValueN
336     Если (Bits[x].red > 0)
338       Записывает в Bits[x].red значение FMath::Sqrt(Bits[x].red)
341     Если (Bits[x].red < 0)
343       Записывает в Bits[x].red значение -FMath::Sqrt(FMath::Abs(Bits[x].red))
346     Записывает в Bits[x].green значение Bits[x].green * MaxValueN
347     Если (Bits[x].green > 0)
349       Записывает в Bits[x].green значение FMath::Sqrt(Bits[x].green)
352     Если (Bits[x].green < 0)
354       Записывает в Bits[x].green значение -FMath::Sqrt(FMath::Abs(Bits[x].green))
357     Записывает в Bits[x].blue значение 0.5f + 0.5f * FMath::Sqrt(1 - (Bits[x].red)*(Bits[x].red) + (Bits[x].green)*(Bits[x].green))
359     Записывает в Bits[x].green значение 0.5f + 0.5f * Bits[x].green
360     Записывает в Bits[x].red значение 0.5f + 0.5f * Bits[x].red
364 Если (bIsHighRange)
366   Возвращает Normal
369 Объявляет — FIBITMAP* Normal8 = FreeImage_Allocate(Width, Height, 4 * sizeof(DWORD), 0, 0, 0);
371 Цикл — for (int32 Index = 0; Index < Height; ++Index)
373   Объявляет — FIRGBAF* Bits = (FIRGBAF*)FreeImage_GetScanLine(Normal, Index);
374   Цикл — for (int32 x = 0; x < Width; x++)
376     Объявляет — RGBQUAD Color;
377     Записывает в Color.rgbRed значение (BYTE)(255.f * (FMath::Max(0.0f, FMath::Min(1.0f, Bits[x].red))))
378     Записывает в Color.rgbGreen значение (BYTE)(255.f *(1.0 - (FMath::Max(0.0f, FMath::Min(1.0f, Bits[x].green)))))
379     Записывает в Color.rgbBlue значение (BYTE)(255.f * (FMath::Max(0.0f, FMath::Min(1.0f, Bits[x].blue))))
380     Вызывает FreeImage_SetPixelColor(Normal8, x, Index, &Color)
383 Вызывает FreeImage_Unload(Normal)
385 Возвращает Normal8
```

<a id="sym-242384"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 389 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает ensure(false)
```

<a id="sym-242385"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 395 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

AST · строки 395–488

```
397 Вызывает check(TextureData.ImageData == nullptr)
399 Объявляет — const int32 Pitch = FreeImage_GetPitch(Image);
400 Записывает в TextureData.Pitch значение Pitch
402 Объявляет — TFunction<void(const BYTE *FIBytes, uint8*)> ProcessPixels;
404 Объявляет — const int32 BitsPerPixel = FreeImage_GetBPP(Image);
405 Если (BitsPerPixel == 32)
407   Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
408   Записывает в TextureData.PixelFormat значение EPixelFormat::PF_B8G8R8A8
410   Ветка препроцессора — #if FREEIMAGE_COLORORDER != FREEIMAGE_COLORORDER_BGR
411     Записывает в ProcessPixels значение [Width = TextureData.Width](const BYTE *FIBytes, uint8* Buffer) -> void { for (int32 Index = 0; Index < Width; ++Index, FIBytes += 4, Buffer += 4) { Buffer[0] = FIBytes[FI_RGBA_BLUE]; Buffer[1] = FIBytes[FI_RGBA_GREEN]; Buffer[2] = FIBytes[FI_RGBA_RED]; Buffer[3] = FIBytes[FI_RGBA_ALPHA]; } }
423 Иначе
423   Если (BitsPerPixel == 24)
425     Записывает в TextureData.Pitch значение TextureData.Width * 4
426     Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
427     Записывает в TextureData.PixelFormat значение EPixelFormat::PF_B8G8R8A8
429     Вызывает FMemory::Memzero(TextureData.ImageData, TextureData.Height * TextureData.Pitch)
431     Ветка препроцессора — #if FREEIMAGE_COLORORDER == FREEIMAGE_COLORORDER_BGR
432       Записывает в ProcessPixels значение [Width = TextureData.Width](const BYTE *FIBytes, uint8* Buffer) -> void { FI_RGBA_RED; for (int32 Index = 0; Index < Width; ++Index, FIBytes += 3, Buffer += 4) { Buffer[0] = FIBytes[0]; Buffer[1] = FIBytes[1]; Buffer[2] = FIBytes[2]; Buffer[3] = UINT8_MAX; } }
444       Ветка препроцессора — #else
445         Записывает в ProcessPixels значение [Width = TextureData.Width](const BYTE *FIBytes, uint8* Buffer) -> void { FI_RGBA_RED; for (int32 Index = 0; Index < Width; ++Index, FIBytes += 3, Buffer += 4) { Buffer[0] = FIBytes[FI_RGBA_BLUE]; Buffer[1] = FIBytes[FI_RGBA_GREEN]; Buffer[2] = FIBytes[FI_RGBA_RED]; Buffer[3] = UINT8_MAX; } }
459   Иначе
459     Если (BitsPerPixel == 16)
461       Записывает в TextureData.Pitch значение Pitch
462       Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
463       Записывает в TextureData.PixelFormat значение EPixelFormat::PF_G16
465     Иначе
467       Вызывает ensure(BitsPerPixel == 8)
468       Записывает в TextureData.Pitch значение ((TextureData.Width + 3) / 4 ) * 4
469       Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
470       Записывает в TextureData.PixelFormat значение EPixelFormat::PF_G8
473 Объявляет — uint8* Buffer = TextureData.ImageData;
475 Цикл — for(int32 Index = TextureData.Height - 1; Index >= 0 ; --Index, Buffer += TextureData.Pitch)
477   Объявляет — const BYTE *FIBytes = (BYTE *)FreeImage_GetScanLine(Image, Index);
478   Если (ProcessPixels)
480     Вызывает ProcessPixels(FIBytes, Buffer)
482   Иначе
484     Вызывает FMemory::Memzero(Buffer, TextureData.Pitch)
485     Вызывает FMemory::Memcpy(Buffer, FIBytes, Pitch)
```

<a id="sym-242386"></a>

## DatasmithRuntime::CopyData::__anon6efabfe60102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 412 · function

```
void DatasmithRuntime::CopyData::__anon6efabfe60102(const BYTE *FIBytes, uint8* Buffer)
```

Лямбда AST · строки 412–420

```
411 Захват лямбды — [Width = TextureData.Width]
413 Цикл — for (int32 Index = 0; Index < Width; ++Index, FIBytes += 4, Buffer += 4)
415   Записывает в Buffer[0] значение FIBytes[FI_RGBA_BLUE]
416   Записывает в Buffer[1] значение FIBytes[FI_RGBA_GREEN]
417   Записывает в Buffer[2] значение FIBytes[FI_RGBA_RED]
418   Записывает в Buffer[3] значение FIBytes[FI_RGBA_ALPHA]
```

<a id="sym-242387"></a>

## DatasmithRuntime::CopyData::__anon6efabfe60202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 433 · function

```
void DatasmithRuntime::CopyData::__anon6efabfe60202(const BYTE *FIBytes, uint8* Buffer)
```

Лямбда AST · строки 433–443

```
432 Захват лямбды — [Width = TextureData.Width]
435 Операция — FI_RGBA_RED
436 Цикл — for (int32 Index = 0; Index < Width; ++Index, FIBytes += 3, Buffer += 4)
438   Записывает в Buffer[0] значение FIBytes[0]
439   Записывает в Buffer[1] значение FIBytes[1]
440   Записывает в Buffer[2] значение FIBytes[2]
441   Записывает в Buffer[3] значение UINT8_MAX
```

<a id="sym-242388"></a>

## DatasmithRuntime::CopyData::__anon6efabfe60302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 446 · function

```
void DatasmithRuntime::CopyData::__anon6efabfe60302(const BYTE *FIBytes, uint8* Buffer)
```

Лямбда AST · строки 446–456

```
445 Захват лямбды — [Width = TextureData.Width]
448 Операция — FI_RGBA_RED
449 Цикл — for (int32 Index = 0; Index < Width; ++Index, FIBytes += 3, Buffer += 4)
451   Записывает в Buffer[0] значение FIBytes[FI_RGBA_BLUE]
452   Записывает в Buffer[1] значение FIBytes[FI_RGBA_GREEN]
453   Записывает в Buffer[2] значение FIBytes[FI_RGBA_RED]
454   Записывает в Buffer[3] значение UINT8_MAX
```

<a id="sym-242389"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 491 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

AST · строки 491–525

```
493 Вызывает check(TextureData.ImageData == nullptr)
495 Объявляет — const int32 Pitch = FreeImage_GetPitch(Image);
496 Объявляет — const bool bIsSigned = FreeImage_GetImageType(Image) == FIT_INT16;
498 Записывает в TextureData.PixelFormat значение EPixelFormat::PF_G16
499 Записывает в TextureData.Pitch значение Pitch
501 Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * Pitch, 0x20)
503 Объявляет — uint8* Buffer = TextureData.ImageData;
505 Цикл — for(int32 Index = TextureData.Height - 1; Index >= 0 ; --Index, Buffer += TextureData.Pitch)
507   Объявляет — const BYTE *FIBytes = (BYTE *)FreeImage_GetScanLine(Image, Index);
508   Если (bIsSigned)
510     Объявляет — const int16* FIPixels = (const int16*)FIBytes;
511     Объявляет — uint16* Pixels = (uint16*)Buffer;
513     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, ++Pixels, ++FIPixels)
516       Объявляет — const int32 PixelValue = (FMath::Max((int32)*FIPixels, 0) * 2) - 1;
517       Записывает в *Pixels значение (uint16)FMath::Max(PixelValue, 0)
520   Иначе
522     Вызывает FMemory::Memcpy(Buffer, FIBytes, Pitch)
```

<a id="sym-242390"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 528 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

AST · строки 528–565

```
530 Вызывает check(TextureData.ImageData == nullptr)
532 Объявляет — const int32 Pitch = FreeImage_GetPitch(Image);
533 Объявляет — const bool bIsUnsigned = FreeImage_GetImageType(Image) == FIT_UINT32;
535 Записывает в TextureData.PixelFormat значение EPixelFormat::PF_G16
536 Записывает в TextureData.Pitch значение ((TextureData.Width * sizeof(uint16) + 3) / 4) * 4
538 Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
540 Объявляет — uint8* Buffer = TextureData.ImageData;
542 Цикл — for(int32 Index = TextureData.Height - 1; Index >= 0 ; --Index, Buffer += TextureData.Pitch)
544   Объявляет — const BYTE *FIBytes = (BYTE *)FreeImage_GetScanLine(Image, Index);
545   Объявляет — uint16* Pixels = (uint16*)Buffer;
547   Если (bIsUnsigned)
549     Объявляет — const uint32* FIPixels = (const uint32*)FIBytes;
550     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, ++Pixels, ++FIPixels)
552       Записывает в *Pixels значение (uint16)(*FIPixels >> 16)
555   Иначе
557     Объявляет — const int32* FIPixels = (const int32*)FIBytes;
558     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, ++Pixels, ++FIPixels)
561       Записывает в *Pixels значение (uint16)(FMath::Max(*FIPixels, 0) >> 15)
```

<a id="sym-242391"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 568 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

AST · строки 568–603

```
570 Вызывает check(TextureData.ImageData == nullptr)
572 Объявляет — const bool bIsDouble = FreeImage_GetImageType(Image) == FIT_DOUBLE;
574 Записывает в TextureData.PixelFormat значение EPixelFormat::PF_R16F
575 Записывает в TextureData.Pitch значение (((TextureData.Width * sizeof(FFloat16)) + 3) / 4) * 4
577 Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
579 Объявляет — uint8* Buffer = TextureData.ImageData;
581 Цикл — for(int32 Index = TextureData.Height - 1; Index >= 0 ; --Index, Buffer += TextureData.Pitch)
583   Объявляет — const BYTE *FIBytes = (BYTE *)FreeImage_GetScanLine(Image, Index);
584   Объявляет — FFloat16* Pixels = (FFloat16*)Buffer;
586   Если (bIsDouble)
588     Объявляет — const double* FIPixels = (const double*)FIBytes;
589     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, ++Pixels, ++FIPixels)
591       Записывает в *Pixels значение (float)(*FIPixels)
594   Иначе
596     Объявляет — const float* FIPixels = (const float*)FIBytes;
597     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, ++Pixels, ++FIPixels)
599       Записывает в *Pixels значение *FIPixels
```

<a id="sym-242392"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 606 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

AST · строки 606–640

```
608 Вызывает check(TextureData.ImageData == nullptr)
610 Объявляет — const int32 Pitch = FreeImage_GetPitch(Image);
611 Объявляет — const bool bHasAlpha = FreeImage_GetImageType(Image) == FIT_RGBA16;
613 Записывает в TextureData.PixelFormat значение EPixelFormat::PF_R16G16B16A16_UINT
614 Записывает в TextureData.Pitch значение bHasAlpha ? Pitch : TextureData.Width * 4 * sizeof(uint16)
616 Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
618 Объявляет — uint8* Buffer = TextureData.ImageData;
620 Цикл — for(int32 Index = TextureData.Height - 1; Index >= 0 ; --Index, Buffer += TextureData.Pitch)
622   Объявляет — const BYTE *FIBytes = (BYTE *)FreeImage_GetScanLine(Image, Index);
623   Если (bHasAlpha)
625     Вызывает FMemory::Memcpy(Buffer, FIBytes, Pitch)
627   Иначе
629     Объявляет — const FIRGB16* FIPixels = (const FIRGB16*)FIBytes;
630     Объявляет — uint16* Pixels = (uint16*)Buffer;
631     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, Pixels += 4, ++FIPixels)
633       Записывает в Pixels[0] значение (*FIPixels).red
634       Записывает в Pixels[1] значение (*FIPixels).green
635       Записывает в Pixels[2] значение (*FIPixels).blue
636       Записывает в Pixels[3] значение UINT16_MAX
```

<a id="sym-242393"></a>

## DatasmithRuntime::CopyData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 643 · function

```
void DatasmithRuntime::CopyData(FIBITMAP * Image,FTextureData & TextureData)
```

AST · строки 643–685

```
645 Вызывает check(TextureData.ImageData == nullptr)
647 Объявляет — const int32 Pitch = FreeImage_GetPitch(Image);
648 Объявляет — const bool bHasAlpha = FreeImage_GetImageType(Image) == FIT_RGBAF;
650 Записывает в TextureData.PixelFormat значение EPixelFormat::PF_A32B32G32R32F
651 Записывает в TextureData.Pitch значение TextureData.Width * 4 * sizeof(float)
653 Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(TextureData.Height * TextureData.Pitch, 0x20)
655 Объявляет — uint8* Buffer = TextureData.ImageData;
657 Цикл — for(int32 Index = TextureData.Height - 1; Index >= 0 ; --Index, Buffer += TextureData.Pitch)
659   Объявляет — const BYTE *FIBytes = (BYTE *)FreeImage_GetScanLine(Image, Index);
660   Объявляет — float* Pixels = (float*)Buffer;
662   Если (bHasAlpha)
664     Объявляет — const FIRGBAF* FIPixels = (const FIRGBAF*)FIBytes;
665     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, Pixels += 4, ++FIPixels)
667       Записывает в Pixels[0] значение (*FIPixels).red
668       Записывает в Pixels[1] значение (*FIPixels).green
669       Записывает в Pixels[2] значение (*FIPixels).blue
670       Записывает в Pixels[3] значение (*FIPixels).alpha
673   Иначе
675     Объявляет — const FIRGBF* FIPixels = (const FIRGBF*)FIBytes;
676     Цикл — for (int32 PixelIndex = 0; PixelIndex < TextureData.Width; ++PixelIndex, Pixels += 4, ++FIPixels)
678       Записывает в Pixels[0] значение (*FIPixels).red
679       Записывает в Pixels[1] значение (*FIPixels).green
680       Записывает в Pixels[2] значение (*FIPixels).blue
681       Записывает в Pixels[3] значение 1.f
```

<a id="sym-242394"></a>

## DatasmithRuntime::GetTextureDataFromFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 687 · function

```
bool DatasmithRuntime::GetTextureDataFromFile(const TCHAR * Filename,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FREEIMAGE_LIB
```

AST · строки 687–745

```
689 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::GetTextureData)
691 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
693 Если (!PlatformFile.FileExists(Filename) || FString(Filename).Len() < 3)
695   Возвращает false
698 Вызывает FFreeImageWrapper::FreeImage_Initialise()
700 Если ( !FFreeImageWrapper::IsValid() )
708   Возвращает false
712 Объявляет — FREE_IMAGE_FORMAT FileType = FIF_UNKNOWN;
715 Записывает в FileType значение FreeImage_GetFileType(TCHAR_TO_FICHAR(Filename), 0)
718 Если (FileType == FIF_UNKNOWN)
720   Записывает в FileType значение FreeImage_GetFIFFromFilename(TCHAR_TO_FICHAR(Filename))
724 Если (FileType == FIF_UNKNOWN)
726   Возвращает false
730 Если (!FreeImage_FIFSupportsReading(FileType))
732   Возвращает false
736 Объявляет — FIBITMAP* Bitmap = FreeImage_Load(FileType, TCHAR_TO_FICHAR(Filename), 0);
739 Если (!Bitmap)
741   Возвращает false
744 Возвращает GetTextureDataInternal(Bitmap, FileType, Mode, MaxSize, bGenerateNormalMap, TextureData)
```

<a id="sym-242395"></a>

## DatasmithRuntime::GetTextureDataFromBuffer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 747 · function

```
bool DatasmithRuntime::GetTextureDataFromBuffer(TArray<uint8> & Bytes,EDatasmithTextureFormat Format,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FREEIMAGE_LIB
```

AST · строки 747–788

```
749 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::GetTextureData)
751 Вызывает FFreeImageWrapper::FreeImage_Initialise()
753 Если ( !FFreeImageWrapper::IsValid() )
761   Возвращает false
765 Объявляет — FREE_IMAGE_FORMAT FileType = Format == EDatasmithTextureFormat::JPEG ? FIF_JPEG : FIF_PNG;
768 Если (!FreeImage_FIFSupportsReading(FileType))
770   Возвращает false
773 Объявляет — FIMEMORY *MemoryBuffer = FreeImage_OpenMemory(Bytes.GetData(), Bytes.Num());
776 Вызывает ensure(FreeImage_GetFileTypeFromMemory(MemoryBuffer, 0) == FileType)
779 Объявляет — FIBITMAP *Bitmap = FreeImage_LoadFromMemory(FileType, MemoryBuffer, 0);
782 Вызывает FreeImage_CloseMemory(MemoryBuffer)
785 Вызывает Bytes.Empty()
787 Возвращает GetTextureDataInternal(Bitmap, FileType, Mode, MaxSize, bGenerateNormalMap, TextureData)
```

<a id="sym-242396"></a>

## DatasmithRuntime::GetTextureDataInternal

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 790 · function

```
bool DatasmithRuntime::GetTextureDataInternal(FIBITMAP * Bitmap,FREE_IMAGE_FORMAT FileType,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

AST · строки 790–936

```
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::GetTextureData)
795 Если (!Bitmap)
797   Возвращает false
801 Объявляет — const uint32 OriginalWidth = FreeImage_GetWidth(Bitmap);
802 Объявляет — const uint32 OriginalHeight = FreeImage_GetHeight(Bitmap);
806 Объявляет — BYTE* Bits = FreeImage_GetBits(Bitmap);
809 Если ((Bits == 0) || (OriginalWidth == 0) || (OriginalHeight == 0))
811   Возвращает false
815 Если (bGenerateNormalMap)
817   Записывает в Bitmap значение ConvertToNormalMap(Bitmap, FileType == FIF_EXR || FileType == FIF_HDR)
818   Если (!Bitmap)
820     Возвращает false
824 Объявляет — uint32 NewWidth = OriginalWidth;
825 Объявляет — uint32 NewHeight = OriginalHeight;
827 Если (OriginalHeight > MaxSize && OriginalHeight > OriginalWidth)
829   Записывает в NewWidth значение FMath::RoundToInt((float)MaxSize * (float)OriginalWidth / (float)OriginalHeight)
830   Записывает в NewHeight значение MaxSize
832 Иначе
832   Если (OriginalWidth > MaxSize && OriginalWidth >= OriginalHeight)
834     Записывает в NewHeight значение FMath::RoundToInt((float)MaxSize * (float)OriginalHeight / (float)OriginalWidth)
835     Записывает в NewWidth значение MaxSize
838 Объявляет — FIBITMAP* RescaledImage = nullptr;
839 Если (Mode != EDSResizeTextureMode::NoResize)
841   Записывает в NewWidth значение ToPowerOfTwo(NewWidth, Mode)
842   Записывает в NewHeight значение ToPowerOfTwo(NewHeight, Mode)
845   Записывает в RescaledImage значение (NewHeight != OriginalHeight || NewWidth != OriginalWidth) ? FreeImage_Rescale(Bitmap, NewWidth, NewHeight, FREE_IMAGE_FILTER::FILTER_LANCZOS3) : Bitmap
847 Иначе
849   Записывает в RescaledImage значение Bitmap
852 Объявляет — FIBITMAP* FinalImage = RescaledImage;
854 Если (bGenerateNormalMap == true)
856   Записывает в FinalImage значение FreeImage_ConvertTo32Bits(RescaledImage)
857   Вызывает check(FreeImage_GetImageType(FinalImage) == FIT_BITMAP)
860 Объявляет — bool bResult = true;
861 Записывает в TextureData.Width значение NewWidth
862 Записывает в TextureData.Height значение NewHeight
863 Записывает в TextureData.Pitch значение FreeImage_GetPitch(FinalImage)
864 Объявляет — const int32 BitsPerPixel = FreeImage_GetBPP(FinalImage);
865 Записывает в TextureData.BytesPerPixel значение FMath::Max(1, BitsPerPixel / 8)
867 Вызывает check(TextureData.Width && TextureData.Height)
869 Выбор ветви — switch(FreeImage_GetImageType(FinalImage))
871   Ветка FIT_BITMAP
873     Вызывает CopyData<BYTE>(FinalImage, TextureData)
874     Выходит из ближайшего цикла или switch — break;
877   Ветка FIT_UINT16
878   Ветка FIT_INT16
880     Вызывает CopyData<uint16>(FinalImage, TextureData)
881     Выходит из ближайшего цикла или switch — break;
884   Ветка FIT_UINT32
885   Ветка FIT_INT32
887     Вызывает CopyData<uint32>(FinalImage, TextureData)
888     Выходит из ближайшего цикла или switch — break;
891   Ветка FIT_FLOAT
892   Ветка FIT_DOUBLE
894     Вызывает CopyData<float>(FinalImage, TextureData)
895     Выходит из ближайшего цикла или switch — break;
898   Ветка FIT_RGB16
899   Ветка FIT_RGBA16
901     Вызывает CopyData<FIRGB16>(FinalImage, TextureData)
902     Выходит из ближайшего цикла или switch — break;
905   Ветка FIT_RGBAF
906   Ветка FIT_RGBF
908     Вызывает CopyData<FIRGBF>(FinalImage, TextureData)
909     Выходит из ближайшего цикла или switch — break;
912   Ветка FIT_COMPLEX
913   Ветка default
915     Вызывает ensure(false)
916     Записывает в bResult значение false
917     Выходит из ближайшего цикла или switch — break;
921 Если (FinalImage != RescaledImage)
923   Вызывает FreeImage_Unload(FinalImage)
927 Если (RescaledImage != Bitmap)
929   Вызывает FreeImage_Unload(RescaledImage)
933 Вызывает FreeImage_Unload(Bitmap)
935 Возвращает bResult
```

<a id="sym-242397"></a>

## DatasmithRuntime::FFreeImageWrapper::FreeImage_Initialise

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 940 · function

```
void DatasmithRuntime::FFreeImageWrapper::FreeImage_Initialise()
```

AST · строки 940–964

```
942 Если ( FreeImageDllHandle != nullptr )
944   Завершает вызов без значения
949 Вызывает check(IsInGameThread())
951 Если ( FreeImageDllHandle == nullptr )
953   Объявляет — FString FreeImageDir = FPaths::Combine( FPaths::EngineDir(), TEXT("Binaries/ThirdParty/FreeImage"), FPlatformProcess::GetBinariesSubdirectory() );
954   Объявляет — FString FreeImageLibDir = FPaths::Combine( FreeImageDir, TEXT( FREEIMAGE_LIB_FILENAME ));
955   Вызывает FPlatformProcess::PushDllDirectory( *FreeImageDir )
956   Записывает в FreeImageDllHandle значение FPlatformProcess::GetDllHandle( *FreeImageLibDir )
957   Вызывает FPlatformProcess::PopDllDirectory( *FreeImageDir )
960 Если ( FreeImageDllHandle )
962   Вызывает ::FreeImage_Initialise()
```

<a id="sym-242398"></a>

## DatasmithRuntime::GetTextureDataFromFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 966 · function

```
bool DatasmithRuntime::GetTextureDataFromFile(const TCHAR * Filename,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FREEIMAGE_LIB → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 966–969

```
968 Возвращает false
```

<a id="sym-242399"></a>

## DatasmithRuntime::GetTextureDataFromBuffer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/ImageReader.cpp, строка 970 · function

```
bool DatasmithRuntime::GetTextureDataFromBuffer(TArray<uint8> & Bytes,EDatasmithTextureFormat Format,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap,FTextureData & TextureData)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_FREEIMAGE_LIB → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 970–973

```
972 Возвращает false
```

<a id="sym-242400"></a>

## DatasmithRuntime::SetupLightComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 28 · prototype

```
void DatasmithRuntime::SetupLightComponent(FActorData & ActorData,IDatasmithLightActorElement * LightElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242410)

Комментарий исходника

```
Helper method to set up the properties common to all types of light components
```

<a id="sym-242401"></a>

## DatasmithRuntime::ImportAreaLightComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 30 · prototype

```
USceneComponent * DatasmithRuntime::ImportAreaLightComponent(FActorData & ActorData,IDatasmithAreaLightElement * AreaLightElement,AActor * ParentActor)
```

[Разбор связанной реализации](symbols-0243.md#sym-242408)

<a id="sym-242402"></a>

## DatasmithRuntime::FSceneImporter::ProcessLightActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 32 · function

```
bool DatasmithRuntime::FSceneImporter::ProcessLightActorData(FActorData & ActorData,IDatasmithLightActorElement * LightActorElement)
```

AST · строки 32–68

```
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessLightActorData)
36 Если (ActorData.HasState(EAssetState::Processed))
38   Возвращает true
41 Если (LightActorElement->GetUseIes() && FCString::Strlen(LightActorElement->GetIesTexturePathName()) > 0)
43   Если (FSceneGraphId* ElementIdPtr = AssetElementMapping.Find(TexturePrefix + LightActorElement->GetIesTexturePathName()))
45     Объявляет — FActionTaskFunction AssignTextureFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->AssignProfileTexture(Referencer, Cast<UTextureLightProfile>(Object)); };
50     Вызывает ProcessTextureData(*ElementIdPtr)
51     Записывает в ActorData.AssetId значение *ElementIdPtr
53     Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignTextureFunc, *ElementIdPtr, { EDataType::Actor, ActorData.ElementId, 0 } })
57 Объявляет — FActionTaskFunction CreateLightFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->CreateLightComponent(Referencer.GetId()); };
62 Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { CreateLightFunc, { EDataType::Actor, ActorData.ElementId, 0 } })
63 Обновляет TasksToComplete операцией |= с EWorkerTask::LightComponentCreate
65 Вызывает ActorData.SetState(EAssetState::Processed)
67 Возвращает true
```

<a id="sym-242403"></a>

## DatasmithRuntime::FSceneImporter::ProcessLightActorData::__anon20b391da0102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 46 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessLightActorData::__anon20b391da0102(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this]
47 Возвращает this->AssignProfileTexture(Referencer, Cast<UTextureLightProfile>(Object))
```

<a id="sym-242404"></a>

## DatasmithRuntime::FSceneImporter::ProcessLightActorData::__anon20b391da0202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 58 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessLightActorData::__anon20b391da0202(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Возвращает this->CreateLightComponent(Referencer.GetId())
```

<a id="sym-242405"></a>

## DatasmithRuntime::FSceneImporter::AssignProfileTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 70 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::AssignProfileTexture(const FReferencer & Referencer,UTextureLightProfile * TextureProfile)
```

AST · строки 70–110

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::AssignProfileTexture)
74 Если (TextureProfile == nullptr)
76   Вызывает ensure(Referencer.Type == (uint8)EDataType::Actor)
77   Возвращает EActionResult::Failed
80 Объявляет — const FSceneGraphId ActorId = Referencer.GetId();
81 Вызывает ensure(ActorDataList.Contains(ActorId))
83 Объявляет — FActorData& ActorData = ActorDataList[ActorId];
85 Если (!ActorData.HasState(EAssetState::Completed))
87   Возвращает EActionResult::Retry
90 Вызывает ActionCounter.Increment()
92 Если (ULightComponent* LightComponent = ActorData.GetObject<ULightComponent>())
94   Записывает в LightComponent->IESTexture значение TextureProfile
96 Иначе
96   Если (UChildActorComponent* ChildActorComponent = ActorData.GetObject<UChildActorComponent>())
98     Если (ADatasmithAreaLightActor* LightShapeActor = Cast< ADatasmithAreaLightActor >(ChildActorComponent->GetChildActor()))
100       Записывает в LightShapeActor->IESTexture значение TextureProfile
103   Иначе
105     Вызывает ensure(false)
106     Возвращает EActionResult::Failed
109 Возвращает EActionResult::Succeeded
```

<a id="sym-242406"></a>

## DatasmithRuntime::FSceneImporter::CreateLightComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 112 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateLightComponent(FSceneGraphId ActorId)
```

AST · строки 112–260

```
114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CreateLightComponent)
116 Объявляет — FActorData& ActorData = ActorDataList[ActorId];
118 Объявляет — IDatasmithLightActorElement* LightElement = static_cast<IDatasmithLightActorElement*>(Elements[ActorId].Get());
120 Объявляет — AActor* RootActor = RootComponent->GetOwner();
121 Вызывает check(RootActor)
123 Объявляет — USceneComponent* LightComponent = ActorData.GetObject<USceneComponent>();
125 Если ( LightElement->IsA(EDatasmithElementType::AreaLight) )
127   Объявляет — IDatasmithAreaLightElement* AreaLightElement = static_cast<IDatasmithAreaLightElement*>(LightElement);
128   Записывает в LightComponent значение ImportAreaLightComponent( ActorData, AreaLightElement, RootActor )
130 Иначе
130   Если ( LightElement->IsA( EDatasmithElementType::LightmassPortal ) )
132     Если (LightComponent == nullptr)
134       Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && !LightElement->IsAComponent())
136         Объявляет — ALightmassPortal* Actor = CreateActor<ALightmassPortal>(RootActor->GetWorld());
137         Записывает в LightComponent значение Actor->GetPortalComponent()
139         Вызывает LightComponent->ComponentTags.Add(RuntimeTag)
141       Иначе
143         Записывает в LightComponent значение CreateComponent< ULightmassPortalComponent >(ActorData, RootActor)
147   Иначе
147     Если ( LightElement->IsA( EDatasmithElementType::DirectionalLight ) )
149       Если (LightComponent == nullptr)
151         Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && !LightElement->IsAComponent())
153           Объявляет — ADirectionalLight* Actor = CreateActor<ADirectionalLight>(RootActor->GetWorld());
154           Записывает в LightComponent значение Actor->GetLightComponent()
156           Вызывает LightComponent->ComponentTags.Add(RuntimeTag)
158         Иначе
160           Записывает в LightComponent значение CreateComponent< UDirectionalLightComponent >(ActorData, RootActor)
164     Иначе
164       Если ( LightElement->IsA( EDatasmithElementType::SpotLight ) )
166         Объявляет — USpotLightComponent* SpotLightComponent = Cast<USpotLightComponent>(LightComponent);
168         Если (SpotLightComponent == nullptr)
170           Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && !LightElement->IsAComponent())
172             Объявляет — ASpotLight* Actor = CreateActor<ASpotLight>(RootActor->GetWorld());
173             Записывает в SpotLightComponent значение Cast<USpotLightComponent>(Actor->GetLightComponent())
175             Вызывает SpotLightComponent->ComponentTags.Add(RuntimeTag)
177           Иначе
179             Записывает в SpotLightComponent значение CreateComponent< USpotLightComponent >(ActorData, RootActor)
183         Если (SpotLightComponent)
185           Объявляет — IDatasmithSpotLightElement* SpotLightElement = static_cast<IDatasmithSpotLightElement*>(LightElement);
187           Записывает в SpotLightComponent->InnerConeAngle значение SpotLightElement->GetInnerConeAngle()
188           Записывает в SpotLightComponent->OuterConeAngle значение SpotLightElement->GetOuterConeAngle()
191         Записывает в LightComponent значение SpotLightComponent
193       Иначе
193         Если ( LightElement->IsA( EDatasmithElementType::PointLight ) )
195           Объявляет — UPointLightComponent* PointLightComponent = Cast<UPointLightComponent>(LightComponent);
197           Если (PointLightComponent == nullptr)
199             Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && !LightElement->IsAComponent())
201               Объявляет — APointLight* Actor = CreateActor<APointLight>(RootActor->GetWorld());
202               Записывает в PointLightComponent значение Cast<UPointLightComponent>(Actor->GetLightComponent())
204               Вызывает PointLightComponent->ComponentTags.Add(RuntimeTag)
206             Иначе
208               Записывает в PointLightComponent значение CreateComponent< UPointLightComponent >(ActorData, RootActor)
212           Если (PointLightComponent)
214             Объявляет — IDatasmithPointLightElement* PointLightElement = static_cast<IDatasmithPointLightElement*>(LightElement);
216             Выбор ветви — switch ( PointLightElement->GetIntensityUnits() )
218               Ветка EDatasmithLightUnits::Candelas
219                 Записывает в PointLightComponent->IntensityUnits значение ELightUnits::Candelas
220                 Выходит из ближайшего цикла или switch — break;
221               Ветка EDatasmithLightUnits::Lumens
222                 Записывает в PointLightComponent->IntensityUnits значение ELightUnits::Lumens
223                 Выходит из ближайшего цикла или switch — break;
224               Ветка EDatasmithLightUnits::EV
225                 Записывает в PointLightComponent->IntensityUnits значение ELightUnits::EV
226                 Выходит из ближайшего цикла или switch — break;
227               Ветка default
228                 Записывает в PointLightComponent->IntensityUnits значение ELightUnits::Unitless
229                 Выходит из ближайшего цикла или switch — break;
232             Если ( PointLightElement->GetSourceRadius() > 0.f )
234               Записывает в PointLightComponent->SourceRadius значение PointLightElement->GetSourceRadius()
237             Если ( PointLightElement->GetSourceLength() > 0.f )
239               Записывает в PointLightComponent->SourceLength значение PointLightElement->GetSourceLength()
242             Если ( PointLightElement->GetAttenuationRadius() > 0.f )
244               Записывает в PointLightComponent->AttenuationRadius значение PointLightElement->GetAttenuationRadius()
248           Записывает в LightComponent значение PointLightComponent
251 Записывает в ActorData.Object значение LightComponent
253 Вызывает SetupLightComponent( ActorData, LightElement )
255 Вызывает FinalizeComponent(ActorData)
257 Вызывает ActorData.AddState(EAssetState::Completed)
259 Возвращает LightComponent ? EActionResult::Succeeded : EActionResult::Failed
```

<a id="sym-242407"></a>

## DatasmithRuntime::GetLightActorTypeForLightType

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 262 · function

```
EDatasmithAreaLightActorType DatasmithRuntime::GetLightActorTypeForLightType(const EDatasmithAreaLightType LightType)
```

AST · строки 262–286

```
264 Объявляет — EDatasmithAreaLightActorType LightActorType = EDatasmithAreaLightActorType::Point;
266 Выбор ветви — switch ( LightType )
268   Ветка EDatasmithAreaLightType::Spot
269     Записывает в LightActorType значение EDatasmithAreaLightActorType::Spot
270     Выходит из ближайшего цикла или switch — break;
272   Ветка EDatasmithAreaLightType::Point
273     Записывает в LightActorType значение EDatasmithAreaLightActorType::Point
274     Выходит из ближайшего цикла или switch — break;
276   Ветка EDatasmithAreaLightType::IES_DEPRECATED
277     Записывает в LightActorType значение EDatasmithAreaLightActorType::Point
278     Выходит из ближайшего цикла или switch — break;
280   Ветка EDatasmithAreaLightType::Rect
281     Записывает в LightActorType значение EDatasmithAreaLightActorType::Rect
282     Выходит из ближайшего цикла или switch — break;
285 Возвращает LightActorType
```

<a id="sym-242408"></a>

## DatasmithRuntime::ImportAreaLightComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 288 · function

```
USceneComponent * DatasmithRuntime::ImportAreaLightComponent(FActorData & ActorData,IDatasmithAreaLightElement * AreaLightElement,AActor * ParentActor)
```

AST · строки 288–359

```
290 Объявляет — FSoftObjectPath LightShapeBlueprintRef = FSoftObjectPath( TEXT("/DatasmithContent/Datasmith/DatasmithArealight.DatasmithArealight") );
291 Объявляет — UBlueprint* LightShapeBlueprint = Cast< UBlueprint >( LightShapeBlueprintRef.TryLoad() );
293 Если ( LightShapeBlueprint )
295   Объявляет — UChildActorComponent* ChildActorComponent = ActorData.GetObject<UChildActorComponent>();
297   Если (ChildActorComponent == nullptr)
299     Записывает в ChildActorComponent значение CreateComponent< UChildActorComponent >(ActorData, ParentActor)
301     Вызывает ChildActorComponent->SetChildActorClass( TSubclassOf< AActor > ( LightShapeBlueprint->GeneratedClass ) )
304   Вызывает ChildActorComponent->DestroyChildActor()
306   Объявляет — auto LightShapeCustomizer = [AreaLightElement](AActor* Actor) { if (ADatasmithAreaLightActor* LightShapeActor = Cast<ADatasmithAreaLightActor>(Actor)) { LightShapeActor->LightType = GetLightActorTypeForLightType( AreaLightElement->GetLightType() ); LightShapeActor->LightShape = (EDatasmithAreaLightActorShape)AreaLightElement->GetLightShape(); LightShapeActor->Dimensions = FVector2D( AreaLightElement->GetLength(), AreaLightElement->GetWidth() ); LightShapeActor->Color = AreaLightElement->GetColor(); LightShapeActor->Intensity = AreaLightElement->GetIntensity(); LightShapeActor->IntensityUnits = (ELightUnits)AreaLightElement->GetIntensityUnits(); if ( AreaLightElement->GetUseTemperature() ) { LightShapeActor->Temperature = AreaLightElement->GetTemperature(); } if ( AreaLightElement->GetUseIes() ) { LightShapeActor->bUseIESBrightness = AreaLightElement->GetUseIesBrightness(); LightShapeActor->IESBrightnessScale = AreaLightElement->GetIesBrightnessScale(); LightShapeActor->Rotation = AreaLightElement->GetIesRotation().Rotator(); } if ( AreaLightElement->GetSourceRadius() > 0.f ) { LightShapeActor->SourceRadius = AreaLightElement->GetSourceRadius(); } if ( AreaLightElement->GetSourceLength() > 0.f ) { LightShapeActor->SourceLength = AreaLightElement->GetSourceLength(); } if ( AreaLightElement->GetAttenuationRadius() > 0.f ) { LightShapeActor->AttenuationRadius = AreaLightElement->GetAttenuationRadius(); } } };
346   Вызывает ChildActorComponent->CreateChildActor(MoveTemp(LightShapeCustomizer))
348   Если (ADatasmithAreaLightActor* LightShapeActor = Cast<ADatasmithAreaLightActor>(ChildActorComponent->GetChildActor()))
350     Вызывает RenameObject(LightShapeActor, AreaLightElement->GetName())
351     Ветка препроцессора — #if WITH_EDITOR
352       Вызывает LightShapeActor->SetActorLabel(AreaLightElement->GetLabel())
354     Возвращает ChildActorComponent
358 Возвращает nullptr
```

<a id="sym-242409"></a>

## DatasmithRuntime::ImportAreaLightComponent::__anon20b391da0302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 307 · function

```
DatasmithRuntime::ImportAreaLightComponent::__anon20b391da0302(AActor* Actor)
```

Лямбда AST · строки 307–344

```
306 Захват лямбды — [AreaLightElement]
308 Если (ADatasmithAreaLightActor* LightShapeActor = Cast<ADatasmithAreaLightActor>(Actor))
310   Записывает в LightShapeActor->LightType значение GetLightActorTypeForLightType( AreaLightElement->GetLightType() )
311   Записывает в LightShapeActor->LightShape значение (EDatasmithAreaLightActorShape)AreaLightElement->GetLightShape()
312   Записывает в LightShapeActor->Dimensions значение FVector2D( AreaLightElement->GetLength(), AreaLightElement->GetWidth() )
313   Записывает в LightShapeActor->Color значение AreaLightElement->GetColor()
314   Записывает в LightShapeActor->Intensity значение AreaLightElement->GetIntensity()
315   Записывает в LightShapeActor->IntensityUnits значение (ELightUnits)AreaLightElement->GetIntensityUnits()
317   Если ( AreaLightElement->GetUseTemperature() )
319     Записывает в LightShapeActor->Temperature значение AreaLightElement->GetTemperature()
322   Если ( AreaLightElement->GetUseIes() )
324     Записывает в LightShapeActor->bUseIESBrightness значение AreaLightElement->GetUseIesBrightness()
325     Записывает в LightShapeActor->IESBrightnessScale значение AreaLightElement->GetIesBrightnessScale()
326     Записывает в LightShapeActor->Rotation значение AreaLightElement->GetIesRotation().Rotator()
329   Если ( AreaLightElement->GetSourceRadius() > 0.f )
331     Записывает в LightShapeActor->SourceRadius значение AreaLightElement->GetSourceRadius()
334   Если ( AreaLightElement->GetSourceLength() > 0.f )
336     Записывает в LightShapeActor->SourceLength значение AreaLightElement->GetSourceLength()
339   Если ( AreaLightElement->GetAttenuationRadius() > 0.f )
341     Записывает в LightShapeActor->AttenuationRadius значение AreaLightElement->GetAttenuationRadius()
```

<a id="sym-242410"></a>

## DatasmithRuntime::SetupLightComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/LightImporter.cpp, строка 361 · function

```
void DatasmithRuntime::SetupLightComponent(FActorData & ActorData,IDatasmithLightActorElement * LightElement)
```

AST · строки 361–402

```
363 Если ( ULightComponent* LightComponent = ActorData.GetObject<ULightComponent>() )
366   Вызывает LightElement->SetVisibility(LightElement->IsEnabled())
368   Записывает в LightComponent->Intensity значение LightElement->GetIntensity()
369   Записывает в LightComponent->CastShadows значение true
370   Записывает в LightComponent->LightColor значение LightElement->GetColor().ToFColor( true )
371   Записывает в LightComponent->bUseTemperature значение LightElement->GetUseTemperature()
372   Записывает в LightComponent->Temperature значение LightElement->GetTemperature()
387   Если (UPointLightComponent* PointLightComponent = Cast<UPointLightComponent>(LightComponent))
389     Если ( LightElement->GetUseIes() )
391       Записывает в PointLightComponent->bUseIESBrightness значение LightElement->GetUseIesBrightness()
392       Записывает в PointLightComponent->IESBrightnessScale значение LightElement->GetIesBrightnessScale()
394       Объявляет — const FQuat Rotation = LightElement->GetRotation() * LightElement->GetIesRotation();
396       Записывает в ActorData.WorldTransform значение FTransform( Rotation, LightElement->GetTranslation(), LightElement->GetScale() )
400   Вызывает LightComponent->UpdateColorAndBrightness()
```

<a id="sym-242411"></a>

## DatasmithRuntime::GetMaterialParameters

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 70 · function

```
const FMaterialParameters & DatasmithRuntime::GetMaterialParameters(UMaterialInterface * Material)
```

Границы Ctags · строки 70–123

```
72 Вызывает check(Material)
74 Если (const FMaterialParameters* Parameters = MaterialParametersCache.Find(Material))
76   Возвращает *Parameters
79 Объявляет — FMaterialParameters Parameters;
81 Объявляет — TArray<FMaterialParameterInfo> ParameterInfos;
82 Объявляет — TArray<FGuid> ParameterIds;
83 Вызывает Material->GetAllScalarParameterInfo(ParameterInfos, ParameterIds)
85 Перебор — for (FMaterialParameterInfo& ParameterInfo : ParameterInfos)
87   Вызывает Parameters.ScalarParams.Add(ParameterInfo.Name, ParameterInfo.Index)
90 Вызывает ParameterInfos.Reset()
91 Вызывает ParameterIds.Reset()
92 Вызывает Material->GetAllVectorParameterInfo(ParameterInfos, ParameterIds)
94 Перебор — for (FMaterialParameterInfo& ParameterInfo : ParameterInfos)
96   Вызывает Parameters.VectorParams.Add(ParameterInfo.Name, ParameterInfo.Index)
99 Вызывает ParameterInfos.Reset()
100 Вызывает ParameterIds.Reset()
101 Вызывает Material->GetAllTextureParameterInfo(ParameterInfos, ParameterIds)
103 Перебор — for (FMaterialParameterInfo& ParameterInfo : ParameterInfos)
105   Вызывает Parameters.TextureParams.Add(ParameterInfo.Name, ParameterInfo.Index)
108 Ветка препроцессора — #if WITH_EDITORONLY_DATA
109   Вызывает ParameterInfos.Reset()
110   Вызывает ParameterIds.Reset()
111   Вызывает Material->GetAllStaticSwitchParameterInfo(ParameterInfos, ParameterIds)
113   Перебор — for (FMaterialParameterInfo& ParameterInfo : ParameterInfos)
115     Вызывает Parameters.BoolParams.Add(ParameterInfo.Name, ParameterInfo.Index)
119 Объявляет — FMaterialParameters& ParametersRef = MaterialParametersCache.Add(Material);
120 Записывает в ParametersRef значение MoveTemp(Parameters)
122 Возвращает ParametersRef
```

<a id="sym-242412"></a>

## DatasmithRuntime::ProcessMaterialElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 125 · function

```
int32 DatasmithRuntime::ProcessMaterialElement(TSharedPtr<IDatasmithMaterialInstanceElement> ReferenceMaterialElement,FTextureCallback TextureCallback)
```

AST · строки 125–183

```
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::ProcessMaterialElement)
130 Объявляет — int32 MaterialRequirement = EMaterialRequirements::RequiresNormals | EMaterialRequirements::RequiresTangents;
132 Если (!ReferenceMaterialElement.IsValid())
134   Возвращает MaterialRequirement
137 Объявляет — TSharedPtr< FDatasmithReferenceMaterialSelector > MaterialSelector = FDatasmithReferenceMaterialManager::Get().GetSelector(MATERIAL_HOST);
139 Объявляет — UMaterialInterface* Material = nullptr;
141 Если (ReferenceMaterialElement->GetMaterialType() == EDatasmithReferenceMaterialType::Custom)
143   Объявляет — FDatasmithReferenceMaterial CustomReferenceMaterial;
145   Вызывает CustomReferenceMaterial.FromSoftObjectPath(FSoftObjectPath(ReferenceMaterialElement->GetCustomMaterialPathName()))
147   Если (CustomReferenceMaterial.IsValid())
149     Записывает в Material значение CustomReferenceMaterial.GetMaterial()
152 Иначе
152   Если (MaterialSelector.IsValid() && MaterialSelector->IsValid())
154     Объявляет — const FDatasmithReferenceMaterial& ReferenceMaterial = MaterialSelector->GetReferenceMaterial(ReferenceMaterialElement);
156     Если (ReferenceMaterial.IsValid())
158       Записывает в Material значение ReferenceMaterial.GetMaterial()
162 Если (Material)
164   Объявляет — const TMap< FName, int32 >& TextureParams = GetMaterialParameters(Material).TextureParams;
166   Цикл — for (int Index = 0; Index < ReferenceMaterialElement->GetPropertiesCount(); ++Index)
168     Объявляет — const TSharedPtr< IDatasmithKeyValueProperty > Property = ReferenceMaterialElement->GetProperty(Index);
169     Объявляет — const FName PropertyName(Property->GetName());
171     Если (TextureParams.Contains(PropertyName))
173       Объявляет — FString TextureName;
174       Если ( MaterialSelector->GetTexture( Property, TextureName ) )
176         Вызывает TextureCallback(TexturePrefix + TextureName, Index)
182 Возвращает MaterialRequirement
```

<a id="sym-242413"></a>

## DatasmithRuntime::LoadReferenceMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 185 · function

```
bool DatasmithRuntime::LoadReferenceMaterial(UMaterialInstanceDynamic * MaterialInstance,TSharedPtr<IDatasmithMaterialInstanceElement> & MaterialElement)
```

AST · строки 185–245

```
187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::LoadReferenceMaterial)
189 Объявляет — FDatasmithReferenceMaterialManager& MaterialManager = FDatasmithReferenceMaterialManager::Get();
190 Объявляет — const FString Host = MaterialManager.GetHostFromString( MATERIAL_HOST );
191 Объявляет — TSharedPtr< FDatasmithReferenceMaterialSelector > MaterialSelector = MaterialManager.GetSelector( MATERIAL_HOST );
193 Объявляет — UMaterialInterface* ParentMaterial = nullptr;
196 Если ( MaterialElement->GetMaterialType() == EDatasmithReferenceMaterialType::Custom )
198   Объявляет — FDatasmithReferenceMaterial CustomReferenceMaterial;
200   Вызывает CustomReferenceMaterial.FromSoftObjectPath( FSoftObjectPath( MaterialElement->GetCustomMaterialPathName() ) )
201   Записывает в ParentMaterial значение CustomReferenceMaterial.GetMaterial()
203 Иначе
203   Если ( MaterialSelector.IsValid() )
205     Объявляет — const FDatasmithReferenceMaterial& DatasmithReferenceMaterial = MaterialSelector->GetReferenceMaterial(MaterialElement);
206     Записывает в ParentMaterial значение DatasmithReferenceMaterial.GetMaterial()
210 Если (ParentMaterial == nullptr)
212   Возвращает false
215 Записывает в MaterialInstance->Parent значение ParentMaterial
217 Объявляет — const FMaterialParameters& MaterialParameters = GetMaterialParameters(ParentMaterial);
219 Цикл — for (int Index = 0; Index < MaterialElement->GetPropertiesCount(); ++Index)
221   Объявляет — const TSharedPtr< IDatasmithKeyValueProperty >& Property = MaterialElement->GetProperty(Index);
222   Объявляет — FName PropertyName(Property->GetName());
225   Если ( MaterialParameters.VectorParams.Contains(PropertyName) )
227     Объявляет — FLinearColor Color;
228     Если ( MaterialSelector->GetColor( Property, Color ) )
230       Вызывает MaterialInstance->SetVectorParameterValue(PropertyName, Color)
234   Иначе
234     Если ( MaterialParameters.ScalarParams.Contains(PropertyName) )
236       Объявляет — float Value;
237       Если ( MaterialSelector->GetFloat( Property, Value ) )
239         Вызывает MaterialInstance->SetScalarParameterValue(PropertyName, Value)
244 Возвращает true
```

<a id="sym-242414"></a>

## DatasmithRuntime::ValidatePbrMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 247 · function

```
TSharedPtr<IDatasmithUEPbrMaterialElement> DatasmithRuntime::ValidatePbrMaterial(TSharedPtr<IDatasmithUEPbrMaterialElement> PbrMaterialElement,FSceneImporter & SceneImporter)
```

AST · строки 247–267

```
250 Если (PbrMaterialElement->GetUseMaterialAttributes())
252   Цикл — for (int32 Index = 0; Index < PbrMaterialElement->GetExpressionsCount(); ++Index)
254     Объявляет — IDatasmithMaterialExpression* Expression = PbrMaterialElement->GetExpression(Index);
255     Если (Expression && Expression->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
257       Объявляет — IDatasmithMaterialExpressionFunctionCall* FunctionCall = static_cast<IDatasmithMaterialExpressionFunctionCall*>(Expression);
258       Объявляет — TSharedPtr< IDatasmithElement > ElementPtr = SceneImporter.GetElementFromName(MaterialPrefix + FunctionCall->GetFunctionPathName());
259       Вызывает ensure(ElementPtr.IsValid() && ElementPtr->IsA( EDatasmithElementType::UEPbrMaterial ))
261       Возвращает StaticCastSharedPtr<IDatasmithUEPbrMaterialElement>(ElementPtr)
266 Возвращает PbrMaterialElement
```

<a id="sym-242415"></a>

## DatasmithRuntime::FDatasmithInputValue::FTexture::FTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 297 · function

```
DatasmithRuntime::FDatasmithInputValue::FTexture::FTexture(const TCHAR * InName)
```

AST · строки 297–297

```
297 Инициализирует — : TextureName(InName)
297 Пустое тело функции.
```

<a id="sym-242416"></a>

## DatasmithRuntime::FDatasmithInputValue::FDatasmithInputValue

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 305 · function

```
DatasmithRuntime::FDatasmithInputValue::FDatasmithInputValue()
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-242417"></a>

## DatasmithRuntime::FDatasmithInputValue::FDatasmithInputValue

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 308 · function

```
DatasmithRuntime::FDatasmithInputValue::FDatasmithInputValue(const IDatasmithExpressionInput & InInput)
```

Передаёт управление EvaluateInput с аргументами InInput. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает EvaluateInput(InInput)
```

<a id="sym-242418"></a>

## DatasmithRuntime::FDatasmithInputValue::EvaluateInput

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 314 · prototype

```
void DatasmithRuntime::FDatasmithInputValue::EvaluateInput(const IDatasmithExpressionInput & InInput)
```

[Разбор связанной реализации](symbols-0243.md#sym-242440)

Комментарий исходника

```
Evaluate this expression
```

<a id="sym-242419"></a>

## DatasmithRuntime::FDatasmithInputValue::Set

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 317 · function

```
void DatasmithRuntime::FDatasmithInputValue::Set(float InScalar)
```

AST · строки 317–317

```
317 Записывает в Numeric.R значение Numeric.G = Numeric.B = Numeric.A = InScalar
317 Записывает в bNumericValid значение true
```

<a id="sym-242420"></a>

## DatasmithRuntime::FDatasmithInputValue::Set

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 320 · function

```
void DatasmithRuntime::FDatasmithInputValue::Set(const FLinearColor & InNumeric)
```

AST · строки 320–320

```
320 Записывает в Numeric значение InNumeric
320 Записывает в bNumericValid значение true
```

<a id="sym-242421"></a>

## DatasmithRuntime::FDatasmithInputValue::Set

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 323 · function

```
void DatasmithRuntime::FDatasmithInputValue::Set(const TCHAR * InTextureName)
```

AST · строки 323–323

```
323 Записывает в Texture значение MakeUnique<FTexture>(InTextureName)
```

<a id="sym-242422"></a>

## DatasmithRuntime::FDatasmithInputValue::GetScalar

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 326 · function

```
float DatasmithRuntime::FDatasmithInputValue::GetScalar() const
```

Возвращает результат Numeric.Component с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает Numeric.Component(0)
```

<a id="sym-242423"></a>

## DatasmithRuntime::ProcessMaterialElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 329 · function

```
int32 DatasmithRuntime::ProcessMaterialElement(IDatasmithUEPbrMaterialElement * PbrMaterialElement,FTextureCallback TextureCallback)
```

AST · строки 329–386

```
331 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::ProcessPbrMaterialElement)
334 Объявляет — int32 MaterialRequirement = EMaterialRequirements::RequiresNormals | EMaterialRequirements::RequiresTangents;
336 Если (!PbrMaterialElement)
338   Возвращает MaterialRequirement
341 Объявляет — TFunction<void(const IDatasmithExpressionInput&)> ParseExpression;
342 Записывает в ParseExpression значение [&TextureCallback, &ParseExpression](const IDatasmithExpressionInput& Input) -> void { if (const IDatasmithMaterialExpression* MaterialExpression = Input.GetExpression()) { if (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::Texture)) { const IDatasmithMaterialExpressionTexture* TextureExpression = static_cast<const IDatasmithMaterialExpressionTexture*>(MaterialExpression); TextureCallback(TexturePrefix + TextureExpression->GetTexturePathName(), -1); } for (int32 InputIndex = 0; InputIndex < MaterialExpression->GetInputCount(); ++InputIndex) { if (MaterialExpression->GetInput(InputIndex)) { ParseExpression(*MaterialExpression->GetInput(InputIndex)); } } } }
362 Объявляет — TFunction<void(IDatasmithExpressionInput&, int32)> FindTexture;
363 Записывает в FindTexture значение [TextureCallback](IDatasmithExpressionInput& Input, int32 SlotIndex) -> void { FDatasmithInputValue InputValue(Input); if (InputValue.Texture && !InputValue.Texture->TextureName.IsEmpty()) { if (!InputValue.Texture->TextureName.StartsWith(TEXT("/"))) { TextureCallback(TexturePrefix + InputValue.Texture->TextureName, InputValue.Texture->bIsBumpMap ? EPbrTexturePropertySlot::BumpMapSlot : SlotIndex); } } }
376 Вызывает FindTexture(PbrMaterialElement->GetBaseColor(), EPbrTexturePropertySlot::DiffuseMapSlot)
377 Вызывает FindTexture(PbrMaterialElement->GetOpacity(), EPbrTexturePropertySlot::OpacityMapSlot)
378 Вызывает FindTexture(PbrMaterialElement->GetNormal(), EPbrTexturePropertySlot::NormalMapSlot)
379 Вызывает FindTexture(PbrMaterialElement->GetRoughness(), EPbrTexturePropertySlot::RoughnessMapSlot)
380 Вызывает FindTexture(PbrMaterialElement->GetRefraction(), EPbrTexturePropertySlot::RefractionMapSlot)
381 Вызывает FindTexture(PbrMaterialElement->GetEmissiveColor(), EPbrTexturePropertySlot::EmissiveMapSlot)
382 Вызывает FindTexture(PbrMaterialElement->GetMetallic(), EPbrTexturePropertySlot::MetallicMapSlot)
383 Вызывает FindTexture(PbrMaterialElement->GetSpecular(), EPbrTexturePropertySlot::SpecularMapSlot)
385 Возвращает MaterialRequirement
```

<a id="sym-242424"></a>

## DatasmithRuntime::ProcessMaterialElement::__anonbc17200b0102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 343 · function

```
void DatasmithRuntime::ProcessMaterialElement::__anonbc17200b0102(const IDatasmithExpressionInput& Input)
```

Лямбда AST · строки 343–360

```
342 Захват лямбды — [&TextureCallback, &ParseExpression]
344 Если (const IDatasmithMaterialExpression* MaterialExpression = Input.GetExpression())
346   Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::Texture))
348     Объявляет — const IDatasmithMaterialExpressionTexture* TextureExpression = static_cast<const IDatasmithMaterialExpressionTexture*>(MaterialExpression);
349     Вызывает TextureCallback(TexturePrefix + TextureExpression->GetTexturePathName(), -1)
352   Цикл — for (int32 InputIndex = 0; InputIndex < MaterialExpression->GetInputCount(); ++InputIndex)
354     Если (MaterialExpression->GetInput(InputIndex))
356       Вызывает ParseExpression(*MaterialExpression->GetInput(InputIndex))
```

<a id="sym-242425"></a>

## DatasmithRuntime::ProcessMaterialElement::__anonbc17200b0202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 364 · function

```
void DatasmithRuntime::ProcessMaterialElement::__anonbc17200b0202(IDatasmithExpressionInput& Input, int32 SlotIndex)
```

Лямбда AST · строки 364–374

```
363 Захват лямбды — [TextureCallback]
365 Объявляет — FDatasmithInputValue InputValue(Input);
367 Если (InputValue.Texture && !InputValue.Texture->TextureName.IsEmpty())
369   Если (!InputValue.Texture->TextureName.StartsWith(TEXT("/")))
371     Вызывает TextureCallback(TexturePrefix + InputValue.Texture->TextureName, InputValue.Texture->bIsBumpMap ? EPbrTexturePropertySlot::BumpMapSlot : SlotIndex)
```

<a id="sym-242426"></a>

## DatasmithRuntime::LoadPbrMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 389 · function

```
bool DatasmithRuntime::LoadPbrMaterial(IDatasmithUEPbrMaterialElement & UEPbrMaterial,UMaterialInstanceDynamic * MaterialInstance)
```

AST · строки 389–523

```
391 Если (!UEPbrMaterial.GetMaterialFunctionOnly())
393   Объявляет — TFunction<void(const FDatasmithInputValue::FTexture*, int32)> SetTextureParams;
394   Записывает в SetTextureParams значение [MaterialInstance](const FDatasmithInputValue::FTexture* Texture, int32 SlotIndex) -> void { if (Texture && !Texture->TextureName.IsEmpty()) { if (Texture->TextureName.StartsWith(TEXT("/"))) { FSoftObjectPath SoftObject(*Texture->TextureName); if (UTexture* TextureAsset = Cast<UTexture>(SoftObject.TryLoad())) { MaterialInstance->SetTextureParameterValue(PbrTexturePropertyNames[SlotIndex], TextureAsset); } } FString RootName(PbrTexturePropertyNames[SlotIndex].ToString()); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("Fading")), Texture->Fading); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_UOffset")), Texture->UOffset); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VOffset")), Texture->VOffset); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_UTiling")), Texture->UTiling); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VTiling")), Texture->VTiling); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_UTilingPivot")), Texture->UTilingPivot); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VTilingPivot")), Texture->VTilingPivot); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_RotAngle")), Texture->Rotation); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_URotPivot")), Texture->URotationPivot); MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VRotPivot")), Texture->VRotationPivot); } }
421   Объявляет — FDatasmithInputValue OpacityValue(UEPbrMaterial.GetOpacity());
422   Объявляет — FDatasmithInputValue RefractionValue(UEPbrMaterial.GetRefraction());
424   Объявляет — bool bNeedsTranslucent = (OpacityValue.bNumericValid && OpacityValue.GetScalar() != 1.0f) || OpacityValue.Texture || RefractionValue.bNumericValid || RefractionValue.Texture;
426   Если (UEPbrMaterial.GetTwoSided())
428     Объявляет — FSoftObjectPath SoftObject(bNeedsTranslucent ? TranslucentMaterialPath_2Sided : OpaqueMaterialPath_2Sided);
429     Записывает в MaterialInstance->Parent значение Cast<UMaterial>(SoftObject.TryLoad())
431   Иначе
433     Объявляет — FSoftObjectPath SoftObject(bNeedsTranslucent ? TranslucentMaterialPath : OpaqueMaterialPath);
434     Записывает в MaterialInstance->Parent значение Cast<UMaterial>(SoftObject.TryLoad())
436   Вызывает check(MaterialInstance->Parent)
440   Если (OpacityValue.bNumericValid && OpacityValue.GetScalar() != 1.0f)
442     Вызывает MaterialInstance->SetScalarParameterValue(TEXT("Opacity"), OpacityValue.GetScalar())
445   Вызывает SetTextureParams(OpacityValue.Texture.Get(), EPbrTexturePropertySlot::OpacityMapSlot)
449   Если (RefractionValue.bNumericValid && RefractionValue.GetScalar() != 0.0f)
451     Вызывает MaterialInstance->SetScalarParameterValue(TEXT("Refraction"), RefractionValue.GetScalar())
454   Вызывает SetTextureParams(RefractionValue.Texture.Get(), EPbrTexturePropertySlot::RefractionMapSlot)
458   Объявляет — FDatasmithInputValue InputValue(UEPbrMaterial.GetBaseColor());
460   Если (InputValue.bNumericValid)
462     Вызывает MaterialInstance->SetVectorParameterValue(TEXT("DiffuseColor"), InputValue.Numeric)
465   Вызывает SetTextureParams(InputValue.Texture.Get(), EPbrTexturePropertySlot::DiffuseMapSlot)
469   Объявляет — FDatasmithInputValue InputValue(UEPbrMaterial.GetRoughness());
471   Если (InputValue.bNumericValid)
473     Вызывает MaterialInstance->SetScalarParameterValue(TEXT("Roughness"), InputValue.GetScalar())
476   Вызывает SetTextureParams(InputValue.Texture.Get(), EPbrTexturePropertySlot::RoughnessMapSlot)
480   Объявляет — FDatasmithInputValue InputValue(UEPbrMaterial.GetNormal());
482   Если (InputValue.Texture)
484     Если (InputValue.Texture->bIsBumpMap)
486       Вызывает SetTextureParams(InputValue.Texture.Get(), EPbrTexturePropertySlot::BumpMapSlot)
488     Иначе
490       Вызывает SetTextureParams(InputValue.Texture.Get(), EPbrTexturePropertySlot::NormalMapSlot)
496   Объявляет — FDatasmithInputValue InputValue(UEPbrMaterial.GetMetallic());
498   Если (InputValue.bNumericValid && InputValue.GetScalar() != 0.0f)
500     Вызывает MaterialInstance->SetScalarParameterValue(TEXT("Metallic"), InputValue.GetScalar())
503   Вызывает SetTextureParams(InputValue.Texture.Get(), EPbrTexturePropertySlot::MetallicMapSlot)
507   Объявляет — FDatasmithInputValue InputValue(UEPbrMaterial.GetSpecular());
509   Если (InputValue.bNumericValid && InputValue.GetScalar() != 0.0f)
511     Вызывает MaterialInstance->SetScalarParameterValue(TEXT("Specular"), InputValue.GetScalar())
514   Вызывает SetTextureParams(InputValue.Texture.Get(), EPbrTexturePropertySlot::SpecularMapSlot)
519   Возвращает true
522 Возвращает false
```

<a id="sym-242427"></a>

## DatasmithRuntime::LoadPbrMaterial::__anonbc17200b0302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 395 · function

```
void DatasmithRuntime::LoadPbrMaterial::__anonbc17200b0302(const FDatasmithInputValue::FTexture* Texture, int32 SlotIndex)
```

Лямбда AST · строки 395–419

```
394 Захват лямбды — [MaterialInstance]
396 Если (Texture && !Texture->TextureName.IsEmpty())
398   Если (Texture->TextureName.StartsWith(TEXT("/")))
400     Объявляет — FSoftObjectPath SoftObject(*Texture->TextureName);
401     Если (UTexture* TextureAsset = Cast<UTexture>(SoftObject.TryLoad()))
403       Вызывает MaterialInstance->SetTextureParameterValue(PbrTexturePropertyNames[SlotIndex], TextureAsset)
407   Объявляет — FString RootName(PbrTexturePropertyNames[SlotIndex].ToString());
408   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("Fading")), Texture->Fading)
409   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_UOffset")), Texture->UOffset)
410   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VOffset")), Texture->VOffset)
411   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_UTiling")), Texture->UTiling)
412   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VTiling")), Texture->VTiling)
413   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_UTilingPivot")), Texture->UTilingPivot)
414   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VTilingPivot")), Texture->VTilingPivot)
415   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_RotAngle")), Texture->Rotation)
416   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_URotPivot")), Texture->URotationPivot)
417   Вызывает MaterialInstance->SetScalarParameterValue(*(RootName + TEXT("_VRotPivot")), Texture->VRotationPivot)
```

<a id="sym-242428"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 531 · prototype

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput(const IDatasmithExpressionInput & InExpressionInput,FDatasmithInputValue & OutValue)
```

[Разбор связанной реализации](symbols-0243.md#sym-242435)

Комментарий исходника

```
Evaluate this expression input
```

<a id="sym-242429"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 535 · prototype

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput(const IDatasmithExpressionInput * InExpressionInput,FDatasmithInputValue & OutValue)
```

[Разбор связанной реализации](symbols-0243.md#sym-242434)

Комментарий исходника

```
Evaluate this expression input (input can be nullptr)
```

<a id="sym-242430"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateExpression

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 538 · prototype

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateExpression(const IDatasmithMaterialExpression & InExpression,FDatasmithInputValue & OutValue)
```

[Разбор связанной реализации](symbols-0243.md#sym-242436)

Комментарий исходника

```
Evaluate this expression
```

<a id="sym-242431"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionGeneric

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 541 · prototype

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionGeneric(const IDatasmithMaterialExpressionGeneric & InGenericExpression,FDatasmithInputValue & OutValue)
```

[Разбор связанной реализации](symbols-0243.md#sym-242437)

Комментарий исходника

```
Evaluate is a basic Function (multiply, add, ...)
```

<a id="sym-242432"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionFctCall

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 544 · prototype

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionFctCall(const IDatasmithMaterialExpressionFunctionCall & InFctCallExpression,FDatasmithInputValue & OutValue)
```

[Разбор связанной реализации](symbols-0243.md#sym-242438)

Комментарий исходника

```
Evaluate is a Unreal Engine Function
```

<a id="sym-242433"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionChildren

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 547 · prototype

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionChildren(const IDatasmithMaterialExpression & InExpression,FDatasmithInputValue * InOutInputs)
```

[Разбор связанной реализации](symbols-0243.md#sym-242439)

Комментарий исходника

```
Evaluate all children of this expression
```

<a id="sym-242434"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 552 · function

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput(const IDatasmithExpressionInput * InExpressionInput,FDatasmithInputValue & OutValue)
```

AST · строки 552–560

```
555 Если (InExpressionInput == nullptr)
557   Завершает вызов без значения
559 Вызывает EvaluateInput(*InExpressionInput, OutValue)
```

<a id="sym-242435"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 564 · function

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateInput(const IDatasmithExpressionInput & InExpressionInput,FDatasmithInputValue & OutValue)
```

AST · строки 564–586

```
567 Объявляет — const IDatasmithMaterialExpression* ExpressionPtr = InExpressionInput.GetExpression();
568 Если (ExpressionPtr == nullptr)
570   Завершает вызов без значения
574 Вызывает EvaluateExpression(*ExpressionPtr, OutValue)
577 Объявляет — int32 outputIndex = InExpressionInput.GetOutputIndex();
578 Если (outputIndex != 0)
580   Записывает в OutValue.Numeric.R значение OutValue.Numeric.G = OutValue.Numeric.B = OutValue.Numeric.A = OutValue.Numeric.Component(outputIndex - 1)
581   Если (outputIndex == 4 && OutValue.Texture)
583     Записывает в OutValue.Texture->bUseAlpha значение true
```

<a id="sym-242436"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateExpression

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 590 · function

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvaluateExpression(const IDatasmithMaterialExpression & InExpression,FDatasmithInputValue & OutValue)
```

AST · строки 590–651

```
593 Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::ConstantBool))
595   Объявляет — const IDatasmithMaterialExpressionBool& boolExpression = static_cast<const IDatasmithMaterialExpressionBool&>(InExpression);
596   Вызывает OutValue.Set(boolExpression.GetBool() ? 1.0f : 0.0f)
598 Иначе
598   Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::ConstantColor))
600     Объявляет — const IDatasmithMaterialExpressionColor& ColorExpression = static_cast<const IDatasmithMaterialExpressionColor&>(InExpression);
601     Вызывает OutValue.Set(ColorExpression.GetColor())
603   Иначе
603     Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::ConstantScalar))
605       Объявляет — const IDatasmithMaterialExpressionScalar& ScalarExpression = static_cast<const IDatasmithMaterialExpressionScalar&>(InExpression);
606       Вызывает OutValue.Set(ScalarExpression.GetScalar())
608     Иначе
608       Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::FlattenNormal))
610         Объявляет — const IDatasmithMaterialExpressionFlattenNormal& NormalExpression = static_cast<const IDatasmithMaterialExpressionFlattenNormal&>(InExpression);
611         Объявляет — FDatasmithInputValue Normal(NormalExpression.GetNormal());
612         Объявляет — FDatasmithInputValue Flatness(NormalExpression.GetFlatness());
614         Записывает в OutValue значение MoveTemp(Normal)
615         Если (!OutValue.bNumericValid && Flatness.bNumericValid)
617           Вызывает OutValue.Set(Flatness.Numeric)
620       Иначе
620         Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
622           Объявляет — const IDatasmithMaterialExpressionFunctionCall& FctCallExpression = static_cast<const IDatasmithMaterialExpressionFunctionCall&>(InExpression);
623           Вызывает EvalExpressionFctCall(FctCallExpression, OutValue)
625         Иначе
625           Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::Generic))
627             Объявляет — const IDatasmithMaterialExpressionGeneric& GenericExpression = static_cast<const IDatasmithMaterialExpressionGeneric&>(InExpression);
628             Вызывает EvalExpressionGeneric(GenericExpression, OutValue)
630           Иначе
630             Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::Texture))
632               Объявляет — const IDatasmithMaterialExpressionTexture& TextureExpression = static_cast<const IDatasmithMaterialExpressionTexture&>(InExpression);
633               Вызывает OutValue.Set(TextureExpression.GetTexturePathName())
634               Вызывает EvaluateInput(TextureExpression.GetInputCoordinate(), OutValue)
636             Иначе
636               Если (InExpression.IsSubType(EDatasmithMaterialExpressionType::TextureCoordinate))
638                 Объявляет — const IDatasmithMaterialExpressionTextureCoordinate& CoordinateExpression = static_cast<const IDatasmithMaterialExpressionTextureCoordinate&>(InExpression);
639                 Если (!OutValue.Texture)
641                   Вызывает OutValue.Set(TEXT(""))
643                 Записывает в OutValue.Texture->CoordinateIndex значение CoordinateExpression.GetCoordinateIndex()
644                 Записывает в OutValue.Texture->UTiling значение CoordinateExpression.GetUTiling()
645                 Записывает в OutValue.Texture->VTiling значение CoordinateExpression.GetVTiling()
647               Иначе
649                 Записывает в OutValue.bNumericValid значение false
```

<a id="sym-242437"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionGeneric

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 655 · function

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionGeneric(const IDatasmithMaterialExpressionGeneric & InGenericExpression,FDatasmithInputValue & OutValue)
```

AST · строки 655–831

```
657 Объявляет — bool bInvalid = false;
658 Объявляет — const TCHAR* Expression = InGenericExpression.GetExpressionName();
660 Если (InGenericExpression.GetInputCount() >= 3)
662   Если (FCString::Stricmp(Expression, TEXT("LinearInterpolate")) == 0)
664     Вызывает EvaluateInput(InGenericExpression.GetInput(0), OutValue)
665     Объявляет — FDatasmithInputValue InputB;
666     Вызывает EvaluateInput(InGenericExpression.GetInput(1), InputB)
667     Объявляет — FDatasmithInputValue InputAlpha;
668     Вызывает EvaluateInput(InGenericExpression.GetInput(2), InputAlpha)
671     Если (!OutValue.Texture && InputB.Texture)
673       Вызывает Swap(InputB, OutValue)
674       Если (InputAlpha.bNumericValid)
676         Вызывает InputAlpha.Set(1.0f - InputAlpha.GetScalar())
680     Если (!InputAlpha.bNumericValid)
682       Завершает вызов без значения
685     Если (OutValue.bNumericValid && InputB.bNumericValid)
687       Вызывает OutValue.Set(FMath::Lerp(OutValue.Numeric, InputB.Numeric, InputAlpha.GetScalar()))
689     Иначе
689       Если (OutValue.Texture)
691         Записывает в OutValue.Texture->Fading значение InputAlpha.GetScalar()
693     Завершает вызов без значения
695   Если (FCString::Stricmp(Expression, TEXT("StaticSwitch")) == 0)
697     Объявляет — FDatasmithInputValue InputToggle;
698     Вызывает EvaluateInput(InGenericExpression.GetInput(2), InputToggle)
699     Если (!InputToggle.bNumericValid || InputToggle.GetScalar() > 0.5)
701       Вызывает EvaluateInput(InGenericExpression.GetInput(0), OutValue)
703     Иначе
705       Вызывает EvaluateInput(InGenericExpression.GetInput(1), OutValue)
707     Завершает вызов без значения
710 Если (FCString::Stricmp(Expression, TEXT("TextureObjectParameter")) == 0)
712   Объявляет — const TSharedPtr< IDatasmithKeyValueProperty >& TextureProperty = InGenericExpression.GetPropertyByName(TEXT("Texture"));
713   Если (TextureProperty.IsValid())
715     Вызывает OutValue.Set(TextureProperty->GetValue())
718 Иначе
718   Если (FCString::Stricmp(Expression, TEXT("Fresnel")) == 0)
720     Вызывает OutValue.Set(0.1f)
722   Иначе
722     Если (FCString::Stricmp(Expression, TEXT("VertexNormalWS")) == 0)
724       Вызывает OutValue.Set(1.0f)
726     Иначе
726       Если (InGenericExpression.GetInputCount() >= 1)
728         Вызывает EvaluateInput(InGenericExpression.GetInput(0), OutValue)
729         Если (!OutValue.bNumericValid)
731           Завершает вызов без значения
734         Если (FCString::Stricmp(Expression, TEXT("OneMinus")) == 0)
736           Вызывает OutValue.Set(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f) - OutValue.Numeric)
738         Иначе
738           Если (FCString::Stricmp(Expression, TEXT("Desaturation")) == 0)
740             Записывает в OutValue.Numeric значение OutValue.Numeric.Desaturate(1.0)
742           Иначе
742             Если (FCString::Stricmp(Expression, TEXT("Noise")) == 0)
744               Вызывает OutValue.Set(0.5)
746             Иначе
746               Если (InGenericExpression.GetInputCount() == 1 && FCString::Stricmp(Expression, TEXT("Power")) == 0)
749                 Объявляет — const TSharedPtr< IDatasmithKeyValueProperty >& ExponentProperty = InGenericExpression.GetPropertyByName(TEXT("ConstExponent"));
750                 Если (!ExponentProperty.IsValid())
752                   Записывает в OutValue.bNumericValid значение false
753                   Завершает вызов без значения
755                 Объявляет — float Exponent = FCString::Atof(ExponentProperty->GetValue());
756                 Объявляет — FLinearColor PowValue1(FPlatformMath::Pow(OutValue.Numeric.R, Exponent), FPlatformMath::Pow(OutValue.Numeric.G, Exponent), FPlatformMath::Pow(OutValue.Numeric.B, Exponent), FPlatformMath::Pow(OutValue.Numeric.A, Exponent));
760                 Вызывает OutValue.Set(PowValue1)
762               Иначе
762                 Если (InGenericExpression.GetInputCount() >= 2)
764                   Объявляет — FDatasmithInputValue Input1;
765                   Вызывает EvaluateInput(InGenericExpression.GetInput(1), Input1)
766                   Если (!Input1.bNumericValid)
768                     Завершает вызов без значения
771                   Если (FCString::Stricmp(Expression, TEXT("Add")) == 0)
773                     Обновляет OutValue.Numeric операцией += с Input1.Numeric
775                   Иначе
775                     Если (FCString::Stricmp(Expression, TEXT("Multiply")) == 0)
777                       Обновляет OutValue.Numeric операцией *= с Input1.Numeric
779                     Иначе
779                       Если (FCString::Stricmp(Expression, TEXT("Power")) == 0)
781                         Объявляет — FLinearColor PowValue(FPlatformMath::Pow(OutValue.Numeric.R, Input1.Numeric.R), FPlatformMath::Pow(OutValue.Numeric.G, Input1.Numeric.G), FPlatformMath::Pow(OutValue.Numeric.B, Input1.Numeric.B), FPlatformMath::Pow(OutValue.Numeric.A, Input1.Numeric.A));
785                         Вызывает OutValue.Set(PowValue)
787                       Иначе
787                         Если (FCString::Stricmp(Expression, TEXT("Max")) == 0)
789                           Объявляет — FLinearColor MaxValue(FMath::Max(OutValue.Numeric.R, Input1.Numeric.R), FMath::Max(OutValue.Numeric.G, Input1.Numeric.G), FMath::Max(OutValue.Numeric.B, Input1.Numeric.B), FMath::Max(OutValue.Numeric.A, Input1.Numeric.A));
793                           Вызывает OutValue.Set(MaxValue)
795                         Иначе
795                           Если (FCString::Stricmp(Expression, TEXT("AppendVector")) == 0)
797                             Объявляет — FLinearColor Constant2VectorValue(OutValue.Numeric.R, Input1.Numeric.R, 0, 0);
798                             Вызывает OutValue.Set(Constant2VectorValue)
800                           Иначе
800                             Если (InGenericExpression.GetInputCount() >= 3)
802                               Объявляет — FDatasmithInputValue Input2;
803                               Вызывает EvaluateInput(*InGenericExpression.GetInput(2), Input2)
804                               Если (!Input2.bNumericValid)
806                                 Записывает в OutValue.bNumericValid значение false
807                                 Завершает вызов без значения
810                               Записывает в bInvalid значение true
812                             Иначе
814                               Записывает в bInvalid значение true
817                 Иначе
819                   Записывает в bInvalid значение true
822       Иначе
824         Записывает в bInvalid значение true
827 Если (bInvalid)
829   Записывает в OutValue.bNumericValid значение false
```

<a id="sym-242438"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionFctCall

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 835 · function

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionFctCall(const IDatasmithMaterialExpressionFunctionCall & InFctCallExpression,FDatasmithInputValue & OutValue)
```

AST · строки 835–958

```
837 Объявляет — const TCHAR* FctPathName = InFctCallExpression.GetFunctionPathName();
838 Объявляет — int32 InputCount = InFctCallExpression.GetInputCount();
839 Если (InputCount == 0)
841   Если (FCString::Strstr(FctPathName, TEXT("LocalPosition")))
843     Вызывает OutValue.Set(FLinearColor(1.0, 2.0, 3.0, 1.0))
844     Завершает вызов без значения
847   Завершает вызов без значения
850 Объявляет — TArray<FDatasmithInputValue> Inputs;
851 Вызывает Inputs.SetNum(InputCount)
853 Записывает в Inputs[0] значение MoveTemp(OutValue)
854 Вызывает EvalExpressionChildren(InFctCallExpression, &Inputs[0])
855 Записывает в OutValue значение MoveTemp(Inputs[0])
857 Если (FCString::Strstr(FctPathName, TEXT("UVEdit.UVEdit")))
859   Объявляет — FDatasmithInputValue::FTexture* Texture = OutValue.Texture.Get();
860   Если (Texture == nullptr)
862     Записывает в OutValue.bNumericValid значение false
863     Завершает вызов без значения
868   Если (InputCount > 1 && Inputs[1].bNumericValid)
870     Записывает в Texture->UTilingPivot значение Inputs[1].Numeric.Component(0)
871     Записывает в Texture->VTilingPivot значение Inputs[1].Numeric.Component(1)
873   Если (InputCount > 2 && Inputs[2].bNumericValid)
875     Записывает в Texture->UTiling значение Inputs[2].Numeric.Component(0)
876     Записывает в Texture->VTiling значение Inputs[2].Numeric.Component(1)
878   Если (InputCount > 3 && Inputs[3].bNumericValid)
880     Записывает в Texture->bMirrorU значение Inputs[3].GetScalar() != 0.0f
882   Если (InputCount > 4 && Inputs[4].bNumericValid)
884     Записывает в Texture->bMirrorV значение Inputs[4].GetScalar() != 0.0f
886   Если (InputCount > 5 && Inputs[5].bNumericValid)
888     Записывает в Texture->URotationPivot значение Inputs[5].Numeric.Component(0)
889     Записывает в Texture->VRotationPivot значение Inputs[5].Numeric.Component(1)
891   Если (InputCount > 6 && Inputs[6].bNumericValid)
893     Записывает в Texture->Rotation значение Inputs[6].GetScalar()
895   Если (InputCount > 7 && Inputs[7].bNumericValid)
897     Записывает в Texture->UOffset значение Inputs[7].Numeric.Component(0)
898     Записывает в Texture->VOffset значение Inputs[7].Numeric.Component(1)
901 Иначе
901   Если (FCString::Strstr(FctPathName, TEXT("FlattenNormal")))
903     Если (InputCount > 1 && Inputs[1].bNumericValid)
905       Если (!OutValue.bNumericValid)
907         Вызывает OutValue.Set(Inputs[1].Numeric)
911   Иначе
911     Если (FCString::Strstr(FctPathName, TEXT("NormalFromHeightmap.NormalFromHeightmap")))
913       Если (InputCount > 1 && Inputs[1].bNumericValid)
916       Если (InputCount > 2 && Inputs[2].bNumericValid)
918         Если (!OutValue.Texture)
920           Вызывает OutValue.Set(TEXT(""))
922         Записывает в OutValue.Texture->UVOffset значение Inputs[2].GetScalar()
924       Если (InputCount > 3 && Inputs[3].bNumericValid)
926         Если (Inputs[3].Texture)
928           Если (OutValue.Texture)
930             Записывает в OutValue.Texture->CoordinateIndex значение Inputs[3].Texture->CoordinateIndex
931             Записывает в OutValue.Texture->UTiling значение Inputs[3].Texture->UTiling
932             Записывает в OutValue.Texture->VTiling значение Inputs[3].Texture->VTiling
934           Иначе
936             Записывает в OutValue.Texture значение MoveTemp(Inputs[3].Texture)
941     Иначе
941       Если (FCString::Strstr(FctPathName, TEXT("ConvertFromDiffSpec.ConvertFromDiffSpec")))
943         Если (OutValue.bNumericValid)
945           Если (InputCount > 1 && Inputs[1].bNumericValid)
948             Вызывает OutValue.Set(FMath::Lerp(OutValue.Numeric, OutValue.Numeric + Inputs[1].Numeric, 0.5))
950           Иначе
951             Записывает в OutValue.bNumericValid значение false
954       Иначе
956         Записывает в OutValue.bNumericValid значение false
```

<a id="sym-242439"></a>

## DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionChildren

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 961 · function

```
void DatasmithRuntime::FDatasmithExpressionEvaluator::EvalExpressionChildren(const IDatasmithMaterialExpression & InExpression,FDatasmithInputValue * InOutInputs)
```

AST · строки 961–968

```
963 Объявляет — int32 InputCount = InExpression.GetInputCount();
964 Цикл — for (int32 Index = 0; Index < InputCount; ++Index)
966   Вызывает EvaluateInput(InExpression.GetInput(Index), InOutInputs[Index])
```

<a id="sym-242440"></a>

## DatasmithRuntime::FDatasmithInputValue::EvaluateInput

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.cpp, строка 972 · function

```
void DatasmithRuntime::FDatasmithInputValue::EvaluateInput(const IDatasmithExpressionInput & InInput)
```

Передаёт управление FDatasmithExpressionEvaluator::EvaluateInput с аргументами InInput, *this. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает FDatasmithExpressionEvaluator::EvaluateInput(InInput, *this)
```

<a id="sym-242441"></a>

## DatasmithRuntime::ValidatePbrMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.h, строка 33 · prototype

```
TSharedPtr<IDatasmithUEPbrMaterialElement> DatasmithRuntime::ValidatePbrMaterial(TSharedPtr<IDatasmithUEPbrMaterialElement> PbrMaterialElement,FSceneImporter & SceneImporter)
```

[Разбор связанной реализации](symbols-0243.md#sym-242414)

<a id="sym-242442"></a>

## DatasmithRuntime::ProcessMaterialElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.h, строка 35 · prototype

```
int32 DatasmithRuntime::ProcessMaterialElement(TSharedPtr<IDatasmithMaterialInstanceElement> BaseMaterialElement,FTextureCallback TextureCallback)
```

[Разбор связанной реализации](symbols-0243.md#sym-242412)

<a id="sym-242443"></a>

## DatasmithRuntime::ProcessMaterialElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.h, строка 37 · prototype

```
int32 DatasmithRuntime::ProcessMaterialElement(IDatasmithUEPbrMaterialElement * PbrMaterialElement,FTextureCallback TextureCallback)
```

[Разбор связанной реализации](symbols-0243.md#sym-242423)

<a id="sym-242444"></a>

## DatasmithRuntime::LoadReferenceMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.h, строка 39 · prototype

```
bool DatasmithRuntime::LoadReferenceMaterial(UMaterialInstanceDynamic * MaterialInstance,TSharedPtr<IDatasmithMaterialInstanceElement> & MaterialElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242413)

<a id="sym-242445"></a>

## DatasmithRuntime::LoadPbrMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImportUtils.h, строка 41 · prototype

```
bool DatasmithRuntime::LoadPbrMaterial(IDatasmithUEPbrMaterialElement & UEPbrMaterial,UMaterialInstanceDynamic * MaterialInstance)
```

[Разбор связанной реализации](symbols-0243.md#sym-242426)

<a id="sym-242446"></a>

## DatasmithRuntime::UpdateMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 18 · prototype

```
void DatasmithRuntime::UpdateMaterials(TSet<FSceneGraphId> & MaterialElementSet,TMap<FSceneGraphId,FAssetData> & AssetDataList)
```

[Разбор связанной реализации](symbols-0243.md#sym-242454)

<a id="sym-242447"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterialData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 20 · function

```
void DatasmithRuntime::FSceneImporter::ProcessMaterialData(FAssetData & MaterialData)
```

AST · строки 20–130

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessMaterialData)
25 Если (MaterialData.HasState(EAssetState::PendingDelete))
27   Вызывает UE_LOGF(LogDatasmithRuntime, Error, "A material marked for deletion is actually used by the scene")
28   Завершает вызов без значения
31 Если (MaterialData.HasState(EAssetState::Processed))
33   Завершает вызов без значения
36 Объявляет — TSharedPtr< IDatasmithElement >& Element = Elements[ MaterialData.ElementId ];
38 Объявляет — bool bUsingMaterialFromCache = false;
40 Если ( !MaterialData.Object.IsValid() )
42   Записывает в MaterialData.Hash значение GetTypeHash(Element->CalculateElementHash(true), EDataType::Material)
44   Если (UObject* Asset = FAssetRegistry::FindObjectFromHash(MaterialData.Hash))
46     Объявляет — UMaterialInstanceDynamic* Material = Cast<UMaterialInstanceDynamic>(Asset);
47     Вызывает check(Material)
49     Записывает в MaterialData.Object значение TWeakObjectPtr<UObject>(Material)
51     Записывает в bUsingMaterialFromCache значение true
53   Иначе
55     Ветка препроцессора — #ifdef ASSET_DEBUG
56       Объявляет — UPackage* Package = CreatePackage(*FPaths::Combine( TEXT("/Game/Runtime/Materials"), MaterialName));
57       Записывает в MaterialData.Object значение TWeakObjectPtr<UObject>( UMaterialInstanceDynamic::Create( nullptr, Package) )
58       Вызывает MaterialData.Object->SetFlags(RF_Public)
59       Ветка препроцессора — #else
60         Записывает в MaterialData.Object значение TWeakObjectPtr<UObject>( UMaterialInstanceDynamic::Create( nullptr, nullptr) )
62     Вызывает check(MaterialData.Object.IsValid())
64     Объявляет — FString MaterialName = FString::Printf(TEXT("M_%s_%d"), Element->GetName(), MaterialData.ElementId);
65     Записывает в MaterialName значение FDatasmithUtils::SanitizeObjectName(MaterialName)
66     Вызывает RenameObject(MaterialData.GetObject(), *MaterialName)
69     Вызывает ApplyMetadata(MaterialData.MetadataId, MaterialData.GetObject())
73 Если ( Element->IsA( EDatasmithElementType::UEPbrMaterial ) )
75   Записывает в Element значение ValidatePbrMaterial(StaticCastSharedPtr< IDatasmithUEPbrMaterialElement >(Element), *this)
78 Объявляет — FActionTaskFunction AssignTextureFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { if (UTextureLightProfile* TextureProfile = Cast<UTextureLightProfile>(Object)) { return this->AssignProfileTexture(Referencer, TextureProfile); } return this->AssignTexture(Referencer, Cast<UTexture2D>(Object)); };
88 Объявляет — FTextureCallback TextureCallback;
89 Записывает в TextureCallback значение [this, ElementId = MaterialData.ElementId, AssignTextureFunc](const FString& TextureNamePrefixed, int32 PropertyIndex)->void { if (FSceneGraphId* ElementIdPtr = this->AssetElementMapping.Find(TextureNamePrefixed)) { this->ProcessTextureData(*ElementIdPtr); this->AddToQueue(EQueueTask::NonAsyncQueue, { AssignTextureFunc, *ElementIdPtr, { EDataType::Material, ElementId, (uint16)PropertyIndex } }); } }
99 Объявляет — const FString Host = FDatasmithReferenceMaterialManager::Get().GetHostFromString( SceneElement->GetHost() );
101 Если ( Element->IsA( EDatasmithElementType::UEPbrMaterial ) )
103   Записывает в MaterialData.Requirements значение ProcessMaterialElement(static_cast<IDatasmithUEPbrMaterialElement*>(Element.Get()), TextureCallback)
105 Иначе
105   Если ( Element->IsA( EDatasmithElementType::MaterialInstance ) )
107     Записывает в MaterialData.Requirements значение ProcessMaterialElement(StaticCastSharedPtr<IDatasmithMaterialInstanceElement>(Element), TextureCallback)
110 Вызывает MaterialData.SetState(EAssetState::Processed)
112 Вызывает FAssetRegistry::RegisterAssetData(MaterialData.GetObject<>(), SceneKey, MaterialData)
114 Если (!bUsingMaterialFromCache)
116   Объявляет — FActionTaskFunction TaskFunc = [this](UObject*, const FReferencer& Referencer) -> EActionResult::Type { return this->ProcessMaterial(Referencer.GetId()); };
121   Вызывает AddToQueue(EQueueTask::MaterialQueue, { TaskFunc, {EDataType::Material, MaterialData.ElementId, 0 } })
122   Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialCreate
124   Вызывает MaterialElementSet.Add(MaterialData.ElementId)
126 Иначе
126   Если (FAssetRegistry::IsObjectCompleted(MaterialData.GetObject<>()))
128     Вызывает MaterialData.AddState(EAssetState::Completed)
```

<a id="sym-242448"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterialData::__anon369381510102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 79 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMaterialData::__anon369381510102(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 79–86

```
78 Захват лямбды — [this]
80 Если (UTextureLightProfile* TextureProfile = Cast<UTextureLightProfile>(Object))
82   Возвращает this->AssignProfileTexture(Referencer, TextureProfile)
85 Возвращает this->AssignTexture(Referencer, Cast<UTexture2D>(Object))
```

<a id="sym-242449"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterialData::__anon369381510202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 90 · function

```
void DatasmithRuntime::FSceneImporter::ProcessMaterialData::__anon369381510202(const FString& TextureNamePrefixed, int32 PropertyIndex)
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [this, ElementId = MaterialData.ElementId, AssignTextureFunc]
91 Если (FSceneGraphId* ElementIdPtr = this->AssetElementMapping.Find(TextureNamePrefixed))
93   Вызывает this->ProcessTextureData(*ElementIdPtr)
95   Вызывает this->AddToQueue(EQueueTask::NonAsyncQueue, { AssignTextureFunc, *ElementIdPtr, { EDataType::Material, ElementId, (uint16)PropertyIndex } })
```

<a id="sym-242450"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterialData::__anon369381510302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 117 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMaterialData::__anon369381510302(UObject*, const FReferencer& Referencer)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Возвращает this->ProcessMaterial(Referencer.GetId())
```

<a id="sym-242451"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 132 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMaterial(FSceneGraphId ElementId)
```

AST · строки 132–190

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessMaterial)
136 Объявляет — FAssetData& MaterialData = AssetDataList[ ElementId ];
138 Объявляет — TSharedPtr< IDatasmithElement >& Element = Elements[ ElementId ];
140 Объявляет — UMaterialInstanceDynamic* MaterialInstance = MaterialData.GetObject<UMaterialInstanceDynamic>();
142 Объявляет — bool bCreationSuccessful = false;
144 Если ( Element->IsA( EDatasmithElementType::Material ) )
148 Иначе
148   Если ( Element->IsA( EDatasmithElementType::MaterialInstance ) )
151     Объявляет — TSharedPtr< IDatasmithMaterialInstanceElement > MaterialElement = StaticCastSharedPtr< IDatasmithMaterialInstanceElement >( Element );
153     Записывает в bCreationSuccessful значение LoadReferenceMaterial(MaterialInstance, MaterialElement)
156     Если (bCreationSuccessful)
158       Цикл — for (int Index = 0; Index < MaterialElement->GetPropertiesCount(); ++Index)
160         Объявляет — const TSharedPtr< IDatasmithKeyValueProperty >& Property = MaterialElement->GetProperty(Index);
161         Вызывает DependencyList.Add(Property->GetNodeId(), { EDataType::Material, ElementId, 0xffff })
165   Иначе
165     Если ( Element->IsA( EDatasmithElementType::UEPbrMaterial ) )
167       Записывает в bCreationSuccessful значение LoadPbrMaterial(static_cast<IDatasmithUEPbrMaterialElement&>( *Element ), MaterialInstance)
170 Вызывает ActionCounter.Increment()
172 Если (bCreationSuccessful)
174   Вызывает FAssetRegistry::SetObjectCompletion(MaterialInstance, true)
176 Иначе
178   Вызывает FAssetRegistry::UnregisteredAssetsData(MaterialInstance, 0, [](FAssetData& AssetData) -> void { AssetData.AddState(EAssetState::Completed); AssetData.Object.Reset(); })
184   Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "Failed to create material %ls", Element->GetName())
186   Возвращает EActionResult::Failed
189 Возвращает EActionResult::Succeeded
```

<a id="sym-242452"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterial::__anon369381510402

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 179 · function

```
void DatasmithRuntime::FSceneImporter::ProcessMaterial::__anon369381510402(FAssetData& AssetData)
```

Лямбда AST · строки 179–182

```
178 Захват лямбды — []
180 Вызывает AssetData.AddState(EAssetState::Completed)
181 Вызывает AssetData.Object.Reset()
```

<a id="sym-242453"></a>

## DatasmithRuntime::FSceneImporter::AssignTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 192 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::AssignTexture(const FReferencer & Referencer,UTexture2D * Texture)
```

AST · строки 192–246

```
194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::AssignTexture)
196 Если (Texture)
198   Объявляет — const FSceneGraphId ElementId = Referencer.GetId();
200   Объявляет — FAssetData& MaterialData = AssetDataList[ ElementId ];
202   Если (!MaterialData.HasState(EAssetState::Completed))
204     Возвращает EActionResult::Retry
207   Объявляет — UMaterialInstanceDynamic* MaterialInstance = MaterialData.GetObject<UMaterialInstanceDynamic>();
208   Если (!MaterialInstance)
210     Возвращает EActionResult::Failed
213   Объявляет — TSharedPtr< IDatasmithElement >& Element = Elements[ ElementId ];
215   Если ( Element->IsA( EDatasmithElementType::Material ) )
219   Иначе
219     Если ( Element->IsA( EDatasmithElementType::MaterialInstance ) )
221       Объявляет — IDatasmithMaterialInstanceElement* MaterialElement = static_cast< IDatasmithMaterialInstanceElement* >( Element.Get() );
223       Объявляет — const int32 PropertyIndex = Referencer.Slot;
224       Объявляет — const TSharedPtr< IDatasmithKeyValueProperty > Property = MaterialElement->GetProperty(PropertyIndex);
225       Вызывает ensure(Property.IsValid())
227       Объявляет — FName PropertyName(Property->GetName());
228       Вызывает MaterialInstance->SetTextureParameterValue(PropertyName, Texture)
229       Ветка препроцессора — #ifdef ASSET_DEBUG
230         Вызывает Texture->ClearFlags(RF_Public)
233     Иначе
233       Если ( Element->IsA( EDatasmithElementType::UEPbrMaterial ) )
235         Объявляет — FName PropertyName(PbrTexturePropertyNames[Referencer.Slot]);
236         Вызывает MaterialInstance->SetTextureParameterValue(PropertyName, Texture)
237         Ветка препроцессора — #ifdef ASSET_DEBUG
238           Вызывает Texture->ClearFlags(RF_Public)
243 Вызывает ActionCounter.Increment()
245 Возвращает EActionResult::Succeeded
```

<a id="sym-242454"></a>

## DatasmithRuntime::UpdateMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialImporter.cpp, строка 248 · function

```
void DatasmithRuntime::UpdateMaterials(TSet<FSceneGraphId> & MaterialElementSet,TMap<FSceneGraphId,FAssetData> & AssetDataList)
```

AST · строки 248–287

```
250 Объявляет — FMaterialUpdateContext MaterialUpdateContext;
252 Перебор — for( FSceneGraphId ElementId : MaterialElementSet )
254   Объявляет — FAssetData& MaterialData = AssetDataList[ ElementId ];
256   Если (UMaterialInstanceDynamic* MaterialInstance = MaterialData.GetObject<UMaterialInstanceDynamic>())
258     Вызывает MaterialUpdateContext.AddMaterialInstance( MaterialInstance )
```

<a id="sym-242455"></a>

## FDatasmithRuntimeMaterialSelector::FDatasmithRuntimeMaterialSelector

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.cpp, строка 9 · function

```
FDatasmithRuntimeMaterialSelector::FDatasmithRuntimeMaterialSelector()
```

AST · строки 9–14

```
11 Вызывает OpaqueMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithRuntime/Materials/M_Opaque.M_Opaque") )
12 Вызывает TransparentMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithRuntime/Materials/M_Transparent.M_Transparent") )
13 Вызывает CutoutMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithRuntime/Materials/M_Cutout.M_Cutout") )
```

<a id="sym-242456"></a>

## FDatasmithRuntimeMaterialSelector::IsValid

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.cpp, строка 16 · function

```
bool FDatasmithRuntimeMaterialSelector::IsValid() const
```

AST · строки 16–19

```
18 Возвращает OpaqueMaterial.IsValid() && TransparentMaterial.IsValid() && CutoutMaterial.IsValid()
```

<a id="sym-242457"></a>

## FDatasmithRuntimeMaterialSelector::GetReferenceMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.cpp, строка 21 · function

```
const FDatasmithReferenceMaterial & FDatasmithRuntimeMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

Границы Ctags · строки 21–84

```
23 Объявляет — TSharedPtr< IDatasmithMaterialInstanceElement > MaterialElement = ConstCastSharedPtr< IDatasmithMaterialInstanceElement >(InDatasmithMaterial);
25 Объявляет — TFunction<void(const TCHAR*, const TCHAR*)> ConvertProperty;
26 Записывает в ConvertProperty значение [this, &MaterialElement](const TCHAR* BoolPropertyName, const TCHAR* FloatPropertyName) { TSharedPtr< IDatasmithKeyValueProperty > BoolProperty = MaterialElement->GetPropertyByName(BoolPropertyName); if (BoolProperty.IsValid()) { bool Value; this->GetBool(BoolProperty, Value); if (Value) { TSharedPtr<IDatasmithKeyValueProperty> NewProperty = MaterialElement->GetPropertyByName(FloatPropertyName); if (!NewProperty.IsValid()) { NewProperty = FDatasmithSceneFactory::CreateKeyValueProperty(FloatPropertyName); MaterialElement->AddProperty(NewProperty); } NewProperty->SetPropertyType(EDatasmithKeyValuePropertyType::Float); NewProperty->SetValue(TEXT("1.0")); } } }
48 Объявляет — TSharedPtr< IDatasmithKeyValueProperty > Glossiness = MaterialElement->GetPropertyByName(TEXT("Glossiness"));
49 Если (Glossiness.IsValid())
51   Объявляет — TSharedPtr<IDatasmithKeyValueProperty> Roughness = MaterialElement->GetPropertyByName(TEXT("Roughness"));
52   Если (!Roughness.IsValid())
54     Записывает в Roughness значение FDatasmithSceneFactory::CreateKeyValueProperty(TEXT("Roughness"))
55     Вызывает Roughness->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
57     Вызывает MaterialElement->AddProperty(Roughness)
60   Объявляет — float Value;
61   Вызывает GetFloat(Glossiness, Value)
62   Объявляет — FString NewValue = FString::Printf(TEXT("%f"), 1.f - Value);
63   Вызывает Roughness->SetValue(*NewValue)
67 Вызывает ConvertProperty(TEXT("RoughnessMapEnable"), TEXT("RoughnessMapFading"))
68 Вызывает ConvertProperty(TEXT("IsMetal"), TEXT("Metallic"))
69 Вызывает ConvertProperty(TEXT("TintEnabled"), TEXT("TintColorFading"))
70 Вызывает ConvertProperty(TEXT("SelfIlluminationMapEnable"), TEXT("SelfIlluminationMapFading"))
71 Вызывает ConvertProperty(TEXT("IsPbr"), TEXT("UseNormalMap"))
74 Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::Transparent)
76   Возвращает TransparentMaterial
78 Иначе
78   Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::CutOut)
80     Возвращает CutoutMaterial
83 Возвращает OpaqueMaterial
```

<a id="sym-242458"></a>

## FDatasmithRuntimeMaterialSelector::GetReferenceMaterial::__anone6b1b9350102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.cpp, строка 27 · function

```
FDatasmithRuntimeMaterialSelector::GetReferenceMaterial::__anone6b1b9350102(const TCHAR* BoolPropertyName, const TCHAR* FloatPropertyName)
```

Лямбда AST · строки 27–45

```
26 Захват лямбды — [this, &MaterialElement]
28 Объявляет — TSharedPtr< IDatasmithKeyValueProperty > BoolProperty = MaterialElement->GetPropertyByName(BoolPropertyName);
29 Если (BoolProperty.IsValid())
31   Объявляет — bool Value;
32   Вызывает this->GetBool(BoolProperty, Value)
33   Если (Value)
35     Объявляет — TSharedPtr<IDatasmithKeyValueProperty> NewProperty = MaterialElement->GetPropertyByName(FloatPropertyName);
36     Если (!NewProperty.IsValid())
38       Записывает в NewProperty значение FDatasmithSceneFactory::CreateKeyValueProperty(FloatPropertyName)
39       Вызывает MaterialElement->AddProperty(NewProperty)
41     Вызывает NewProperty->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
42     Вызывает NewProperty->SetValue(TEXT("1.0"))
```

<a id="sym-242459"></a>

## FDatasmithRuntimeMaterialSelector::FinalizeMaterialInstance

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.cpp, строка 86 · function

```
void FDatasmithRuntimeMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 86–89

```
87 Пустое тело функции.
```

<a id="sym-242460"></a>

## FDatasmithRuntimeMaterialSelector::FDatasmithRuntimeMaterialSelector

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.h, строка 13 · prototype

```
FDatasmithRuntimeMaterialSelector::FDatasmithRuntimeMaterialSelector()
```

[Разбор связанной реализации](symbols-0243.md#sym-242455)

<a id="sym-242461"></a>

## FDatasmithRuntimeMaterialSelector::~FDatasmithRuntimeMaterialSelector

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.h, строка 14 · prototype

```
FDatasmithRuntimeMaterialSelector::~FDatasmithRuntimeMaterialSelector()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242462"></a>

## FDatasmithRuntimeMaterialSelector::IsValid

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.h, строка 16 · prototype

```
bool FDatasmithRuntimeMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242456)

<a id="sym-242463"></a>

## FDatasmithRuntimeMaterialSelector::GetReferenceMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.h, строка 17 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithRuntimeMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> &) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242457)

<a id="sym-242464"></a>

## FDatasmithRuntimeMaterialSelector::FinalizeMaterialInstance

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MaterialSelectors/DatasmithRuntimeMaterialSelector.h, строка 18 · prototype

```
void FDatasmithRuntimeMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242459)

<a id="sym-242465"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 31 · function

```
bool DatasmithRuntime::FSceneImporter::ProcessMeshData(FAssetData & MeshData)
```

AST с фрагментами · строки 31–168

```
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessMeshData)
36 Если (MeshData.HasState(EAssetState::PendingDelete))
38   Вызывает UE_LOGF(LogDatasmithRuntime, Error, "A mesh marked for deletion is actually used by the scene")
39   Возвращает false
42 Если (MeshData.HasState(EAssetState::Processed))
44   Возвращает true
47 Объявляет — TSharedPtr< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[MeshData.ElementId]);
49 Объявляет — URuntimeMesh* StaticMesh = MeshData.GetObject<URuntimeMesh>();
52 Если (StaticMesh)
54   Объявляет — uint32 NewResourceHash = GetTypeHash(MeshElement->GetFileHash());
56   Если (MeshData.ResourceHash != NewResourceHash)
58     Вызывает MeshData.ClearState(EAssetState::Completed)
59     Вызывает FAssetRegistry::UnregisterAssetData(StaticMesh, SceneKey, MeshData.ElementId)
60     Записывает в StaticMesh значение nullptr
61     Вызывает MeshData.Object.Reset()
65 Если (StaticMesh == nullptr)
67   Записывает в MeshData.Hash значение GetTypeHash(MeshElement->CalculateElementHash(true), EDataType::Mesh)
68   Записывает в MeshData.ResourceHash значение GetTypeHash(MeshElement->GetFileHash())
70   Если (UObject* AssetPtr = FAssetRegistry::FindObjectFromHash(MeshData.Hash))
72     Записывает в StaticMesh значение Cast<URuntimeMesh>(AssetPtr)
73     Вызывает check(StaticMesh)
75   Иначе
77     Объявляет — FString MeshName = FString::Printf(TEXT("SM_%s_%d"), MeshElement->GetName(), MeshData.ElementId);
78     Записывает в MeshName значение FDatasmithUtils::SanitizeObjectName(MeshName)
79     Ветка препроцессора — #ifdef ASSET_DEBUG
80       Объявляет — UPackage* Package = CreatePackage(*FPaths::Combine( TEXT("/Game/Runtime/Meshes"), MeshName));
81       Записывает в StaticMesh значение NewObject< URuntimeMesh >(Package, NAME_None, RF_Public)
82       Ветка препроцессора — #else
83         Записывает в StaticMesh значение NewObject< URuntimeMesh >(GetTransientPackage())
85     Вызывает check(StaticMesh)
87     Вызывает RenameObject(StaticMesh, *MeshName)
89     Вызывает StaticMesh->SetWorld(RootComponent->GetWorld())
92     Объявляет — FActionTaskFunction TaskFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { this->OnGoingTasks.Emplace( Async( #if WITH_EDITOR EAsyncExecution::LargeThreadPool, #else EAsyncExecution::ThreadPool, #endif [this, ElementId = Referencer.GetId()]() -> bool { return this->CreateStaticMesh(ElementId); }, [this]()->void { this->ActionCounter.Increment(); } )); return EActionResult::Succeeded; };
113     Вызывает AddToQueue(EQueueTask::MeshQueue, { TaskFunc, {EDataType::Mesh, MeshData.ElementId, 0 } })
114     Обновляет TasksToComplete операцией |= с EWorkerTask::MeshCreate
117     Вызывает ApplyMetadata(MeshData.MetadataId, StaticMesh)
119     Вызывает MeshElementSet.Add(MeshData.ElementId)
122   Записывает в MeshData.Object значение TWeakObjectPtr< UObject >(StaticMesh)
126 Цикл — for (int32 Index = 0; Index < MeshElement->GetMaterialSlotCount(); Index++)
128   Если (const IDatasmithMaterialIDElement* MaterialIDElement = MeshElement->GetMaterialSlotAt(Index).Get())
130     Объявляет — const FString MaterialPathName(MaterialIDElement->GetName());
132     Если (!MaterialPathName.StartsWith(TEXT("/")))
134       Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialPathName))
136         Вызывает ProcessMaterialData(AssetDataList[*MaterialElementIdPtr])
139     Иначе
142       Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(FSoftObjectPath(MaterialPathName).TryLoad());
143       Если (MaterialInterface == nullptr)
145         Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "ProcessMeshData: Cannot find material %ls", *MaterialPathName)
152 Если (MeshData.HasState(EAssetState::Completed))
154   Вызывает UpdateStaticMeshMaterials(MeshData)
158 Если (StaticMesh->GetBodySetup() == nullptr)
160   Вызывает StaticMesh->CreateBodySetup()
163 Вызывает MeshData.SetState(EAssetState::Processed)
165 Вызывает FAssetRegistry::RegisterAssetData(StaticMesh, SceneKey, MeshData)
167 Возвращает true
```

<a id="sym-242466"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshData::__anon74dbad6f0102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 93 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMeshData::__anon74dbad6f0102(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST с фрагментами · строки 93–111

```
92 Захват лямбды — [this]
94 Фрагмент с неоднозначным синтаксисом — this->OnGoingTasks.Emplace( Async(
95 Ветка препроцессора — #if WITH_EDITOR
96   Операция — EAsyncExecution::LargeThreadPool, #else EAsyncExecution::ThreadPool, #endif [this, ElementId = Referencer.GetId()]() -> bool { return this->CreateStaticMesh(ElementId); }, [this]()->void { this->ActionCounter.Increment(); }
110   Возвращает EActionResult::Succeeded
```

<a id="sym-242467"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshData::__anon74dbad6f0102::__anon74dbad6f0202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 101 · function

```
bool DatasmithRuntime::FSceneImporter::ProcessMeshData::__anon74dbad6f0102::__anon74dbad6f0202()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this, ElementId = Referencer.GetId()]
102 Возвращает this->CreateStaticMesh(ElementId)
```

<a id="sym-242468"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshData::__anon74dbad6f0102::__anon74dbad6f0302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 105 · function

```
void DatasmithRuntime::FSceneImporter::ProcessMeshData::__anon74dbad6f0102::__anon74dbad6f0302()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Вызывает this->ActionCounter.Increment()
```

<a id="sym-242469"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 170 · function

```
bool DatasmithRuntime::FSceneImporter::ProcessMeshActorData(FActorData & ActorData,IDatasmithMeshActorElement * MeshActorElement)
```

AST · строки 170–294

```
172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessMeshActorData)
174 Если (ActorData.HasState(EAssetState::Processed))
176   Возвращает true
180 Если (FCString::Strlen(MeshActorElement->GetStaticMeshPathName()) == 0)
182   Вызывает ActorData.SetState(EAssetState::Processed)
183   Возвращает false
186 Объявляет — FActionTaskFunction CreateComponentFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->CreateMeshComponent(Referencer.GetId(), Cast<UStaticMesh>(Object)); };
191 Объявляет — FString StaticMeshPathName(MeshActorElement->GetStaticMeshPathName());
192 Объявляет — UStaticMesh* StaticMesh = nullptr;
194 Если (!StaticMeshPathName.StartsWith(TEXT("/")))
196   Если (FSceneGraphId* MeshElementIdPtr = AssetElementMapping.Find(MeshPrefix + StaticMeshPathName))
198     Объявляет — FAssetData& MeshData = AssetDataList[*MeshElementIdPtr];
200     Если (!ProcessMeshData(MeshData))
202       Возвращает false
205     Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { CreateComponentFunc, *MeshElementIdPtr, { EDataType::Actor, ActorData.ElementId, 0 } })
206     Обновляет TasksToComplete операцией |= с EWorkerTask::MeshComponentCreate
208     Записывает в ActorData.AssetId значение *MeshElementIdPtr
210     Записывает в StaticMesh значение MeshData.GetObject<UStaticMesh>()
213 Иначе
215   Записывает в StaticMesh значение Cast<UStaticMesh>(FSoftObjectPath(StaticMeshPathName).TryLoad())
219 Если (StaticMesh == nullptr)
221   Возвращает false
224 Если (MeshActorElement->GetMaterialOverridesCount() > 0)
226   Объявляет — FActionTaskFunction AssignMaterialFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object)); };
231   Объявляет — TArray< FStaticMaterial >& StaticMaterials = StaticMesh->GetStaticMaterials();
233   Объявляет — TMap<FString, int32> SlotMapping;
234   Вызывает SlotMapping.Reserve(StaticMaterials.Num())
236   Цикл — for (int32 Index = 0; Index < StaticMaterials.Num(); ++Index)
238     Объявляет — const FStaticMaterial& StaticMaterial = StaticMaterials[Index];
240     Если (StaticMaterial.MaterialSlotName != NAME_None)
242       Вызывает SlotMapping.Add(StaticMaterial.MaterialSlotName.ToString(), Index)
250   Если (MeshActorElement->GetMaterialOverride(0)->GetId() == -1)
252     Объявляет — TSharedPtr<const IDatasmithMaterialIDElement> MaterialIDElement = MeshActorElement->GetMaterialOverride(0);
254     Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialIDElement->GetName()))
256       Вызывает ProcessMaterialData(AssetDataList[*MaterialElementIdPtr])
258       Вызывает DependencyList.Add(MaterialIDElement->GetNodeId(), { EDataType::Actor, ActorData.ElementId, 0xffff })
259       Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, { EDataType::Actor, ActorData.ElementId, 0xffff } })
261       Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
264   Иначе
266     Цикл — for (int32 Index = 0; Index < MeshActorElement->GetMaterialOverridesCount(); ++Index)
268       Объявляет — TSharedPtr<const IDatasmithMaterialIDElement> MaterialIDElement = MeshActorElement->GetMaterialOverride(Index);
270       Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialIDElement->GetName()))
272         Вызывает ProcessMaterialData(AssetDataList[*MaterialElementIdPtr])
274         Объявляет — const FString MaterialSlotName = FString::Printf(TEXT("%d"), MaterialIDElement->GetId());
277         Если (StaticMaterials.Num() > 0 && SlotMapping.Contains(MaterialSlotName))
279           Объявляет — const int32 MaterialIndex = SlotMapping[MaterialSlotName];
281           Вызывает DependencyList.Add(MaterialIDElement->GetNodeId(), { EDataType::Actor, ActorData.ElementId, (uint16)MaterialIndex })
283           Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, { EDataType::Actor, ActorData.ElementId, (uint16)MaterialIndex } })
284           Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
291 Вызывает ActorData.SetState(EAssetState::Processed)
293 Возвращает true
```

<a id="sym-242470"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshActorData::__anon74dbad6f0402

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 187 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMeshActorData::__anon74dbad6f0402(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [this]
188 Возвращает this->CreateMeshComponent(Referencer.GetId(), Cast<UStaticMesh>(Object))
```

<a id="sym-242471"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshActorData::__anon74dbad6f0502

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 227 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMeshActorData::__anon74dbad6f0502(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this]
228 Возвращает this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object))
```

<a id="sym-242472"></a>

## DatasmithRuntime::FSceneImporter::CreateStaticMesh

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 296 · function

```
bool DatasmithRuntime::FSceneImporter::CreateStaticMesh(FSceneGraphId ElementId)
```

AST · строки 296–451

```
298 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CreateStaticMesh)
300 Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
301   Объявляет — Timer __Timer(GlobalStartTime, "CreateStaticMesh");
304 Объявляет — TSharedRef< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[ElementId]).ToSharedRef();
306 Объявляет — FAssetData& MeshData = AssetDataList[ElementId];
308 Объявляет — UStaticMesh* StaticMesh = MeshData.GetObject<UStaticMesh>();
309 Если (StaticMesh == nullptr)
311   Вызывает ensure(false)
312   Возвращает false
315 Объявляет — FDatasmithMeshElementPayload MeshPayload;
317 Если (!Translator->LoadStaticMesh(MeshElement, MeshPayload))
320   Объявляет — bool bSecondTrySucceeded = false;
322   Если (FPaths::DirectoryExists(SceneElement->GetResourcePath()) && FPaths::IsRelative(MeshElement->GetFile()))
324     Вызывает MeshElement->SetFile( *FPaths::Combine(SceneElement->GetResourcePath(), MeshElement->GetFile()) )
325     Записывает в bSecondTrySucceeded значение Translator->LoadStaticMesh(MeshElement, MeshPayload)
328   Если (!bSecondTrySucceeded)
331     Вызывает ActionCounter.Add(MeshData.Referencers.Num())
332     Вызывает FAssetRegistry::UnregisteredAssetsData(StaticMesh, SceneKey, [](FAssetData& AssetData) -> void { AssetData.AddState(EAssetState::Completed); AssetData.Object.Reset(); })
338     Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "CreateStaticMesh: Loading file %ls failed. Mesh element %ls has not been imported", MeshElement->GetFile(), MeshElement->GetLabel())
340     Возвращает true
345 Объявляет — TArray< FMeshDescription >& MeshDescriptions = MeshPayload.LodMeshes;
348 Если (MeshDescriptions.Num() == 0)
350   Вызывает ActionCounter.Add(MeshData.Referencers.Num())
351   Вызывает FAssetRegistry::UnregisteredAssetsData(StaticMesh, SceneKey, [](FAssetData& AssetData) -> void { AssetData.AddState(EAssetState::Completed); AssetData.Object.Reset(); })
357   Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "CreateStaticMesh: %ls does not have a mesh description", MeshElement->GetLabel())
359   Возвращает true
363 Вызывает StaticMesh->GetBodySetup()->AggGeom.EmptyElements()
364 Если (ImportOptions.BuildCollisions != ECollisionEnabled::NoCollision && ImportOptions.CollisionType != ECollisionTraceFlag::CTF_UseComplexAsSimple)
366   Вызывает ProcessCollision(StaticMesh, MeshPayload)
370 Ветка препроцессора — #if WITH_EDITOR
371   Вызывает StaticMesh->SetNumSourceModels(MeshDescriptions.Num())
374 Вызывает FillStaticMeshMaterials(MeshData, MeshDescriptions)
376 Цикл — for (int32 LodIndex = 0; LodIndex < MeshDescriptions.Num(); ++LodIndex)
378   Объявляет — FMeshDescription& MeshDescription = MeshDescriptions[LodIndex];
381   Если (!DatasmithMeshHelper::HasUVData(MeshDescription, 0))
383     Вызывает DatasmithMeshHelper::CreateDefaultUVs(MeshDescription)
387   Объявляет — bool bHasInvalidNormals;
388   Объявляет — bool bHasInvalidTangents;
389   Вызывает FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents(MeshDescription, bHasInvalidNormals, bHasInvalidTangents)
392   Если (bHasInvalidNormals)
394     Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(MeshDescription, THRESH_POINTS_ARE_SAME)
396     Объявляет — const EComputeNTBsFlags ComputeFlags = EComputeNTBsFlags::Normals | EComputeNTBsFlags::Tangents | EComputeNTBsFlags::UseMikkTSpace;
397     Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(MeshDescription, ComputeFlags)
399   Иначе
399     Если (bHasInvalidTangents)
401       Вызывает FStaticMeshOperations::ComputeMikktTangents(MeshDescription, true)
405 Ветка препроцессора — #if WITH_EDITOR
407   Записывает в StaticMesh->GetSourceModel(0).BuildSettings.bUseFullPrecisionUVs значение true
410 Объявляет — TArray<const FMeshDescription*> MeshDescriptionPointers;
411 Перебор — for (FMeshDescription& MeshDescription : MeshDescriptions)
413   Вызывает MeshDescriptionPointers.Add(&MeshDescription)
417 Объявляет — UStaticMesh::FBuildMeshDescriptionsParams Params;
418 Записывает в Params.bUseHashAsGuid значение true
420 Записывает в Params.bMarkPackageDirty значение false
421 Записывает в Params.bBuildSimpleCollision значение false
423 Записывает в Params.bCommitMeshDescription значение false
424 Записывает в Params.bFastBuild значение true
425 Ветка препроцессора — #if !WITH_EDITOR
427   Записывает в Params.bAllowCpuAccess значение ImportOptions.BuildCollisions != ECollisionEnabled::NoCollision && (ImportOptions.CollisionType == ECollisionTraceFlag::CTF_UseComplexAsSimple || ImportOptions.CollisionType == ECollisionTraceFlag::CTF_UseSimpleAndComplex)
430 Вызывает StaticMesh->BuildFromMeshDescriptions(MeshDescriptionPointers, Params)
433 Если (ImportOptions.BuildCollisions != ECollisionEnabled::NoCollision)
435   Вызывает DatasmithRuntime::BuildCollision(StaticMesh->GetBodySetup(), ImportOptions.CollisionType, StaticMesh->GetRenderData()->LODResources[0])
439 Вызывает MeshDescriptions.Empty()
441 Ветка препроцессора — #if WITH_EDITORONLY_DATA
442   Вызывает StaticMesh->ClearMeshDescriptions()
445 Вызывает check(StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->IsInitialized())
447 Вызывает MeshData.ClearState(EAssetState::Building)
448 Вызывает FAssetRegistry::SetObjectCompletion(StaticMesh, true)
450 Возвращает true
```

<a id="sym-242473"></a>

## DatasmithRuntime::FSceneImporter::CreateStaticMesh::__anon74dbad6f0602

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 333 · function

```
void DatasmithRuntime::FSceneImporter::CreateStaticMesh::__anon74dbad6f0602(FAssetData& AssetData)
```

Лямбда AST · строки 333–336

```
332 Захват лямбды — []
334 Вызывает AssetData.AddState(EAssetState::Completed)
335 Вызывает AssetData.Object.Reset()
```

<a id="sym-242474"></a>

## DatasmithRuntime::FSceneImporter::CreateStaticMesh::__anon74dbad6f0702

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 352 · function

```
void DatasmithRuntime::FSceneImporter::CreateStaticMesh::__anon74dbad6f0702(FAssetData& AssetData)
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — []
353 Вызывает AssetData.AddState(EAssetState::Completed)
354 Вызывает AssetData.Object.Reset()
```

<a id="sym-242475"></a>

## DatasmithRuntime::FSceneImporter::CreateMeshComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 453 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateMeshComponent(FSceneGraphId ActorId,UStaticMesh * StaticMesh)
```

AST · строки 453–628

```
455 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CreateMeshComponent)
457 Если (StaticMesh == nullptr)
459   Вызывает ActionCounter.Increment()
460   Возвращает EActionResult::Succeeded
463 Объявляет — FActorData& ActorData = ActorDataList[ActorId];
466 Если (ActorData.ElementId == INDEX_NONE)
468   Возвращает EActionResult::Succeeded
471 Объявляет — IDatasmithMeshActorElement* MeshActorElement = static_cast<IDatasmithMeshActorElement*>(Elements[ActorId].Get());
472 Объявляет — UStaticMeshComponent* MeshComponent = ActorData.GetObject<UStaticMeshComponent>();
474 Если (MeshComponent == nullptr)
476   Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None && !MeshActorElement->IsAComponent())
478     Объявляет — AStaticMeshActor* Actor = Cast<AStaticMeshActor>(RootComponent->GetOwner()->GetWorld()->SpawnActor(AStaticMeshActor::StaticClass(), nullptr, nullptr));
479     Вызывает check(Actor != nullptr)
481     Вызывает RenameObject(Actor, MeshActorElement->GetName())
482     Ветка препроцессора — #if WITH_EDITOR
483       Вызывает Actor->SetActorLabel( MeshActorElement->GetLabel() )
486     Вызывает Actor->Tags.Empty(MeshActorElement->GetTagsCount())
487     Цикл — for (int32 Index = 0; Index < MeshActorElement->GetTagsCount(); ++Index)
489       Вызывает Actor->Tags.Add(MeshActorElement->GetTag(Index))
492     Записывает в MeshComponent значение Actor->GetStaticMeshComponent()
494   Иначе
496     Объявляет — FName ComponentName = NAME_None;
497     Если (ImportOptions.BuildHierarchy != EBuildHierarchyMethod::None)
499       Записывает в ComponentName значение MakeUniqueObjectName(RootComponent->GetOwner(), UStaticMeshComponent::StaticClass(), MeshActorElement->GetLabel())
501     Записывает в MeshComponent значение NewObject< UStaticMeshComponent >(RootComponent->GetOwner(), ComponentName)
504   Вызывает MeshComponent->ComponentTags.Add(RuntimeTag)
506   Записывает в MeshComponent->bAlwaysCreatePhysicsState значение ImportOptions.BuildCollisions != ECollisionEnabled::NoCollision
507   Вызывает MeshComponent->BodyInstance.SetCollisionEnabled(ImportOptions.BuildCollisions)
509   Если (MeshComponent->bAlwaysCreatePhysicsState)
511     Вызывает MeshComponent->BodyInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
513   Иначе
515     Вызывает MeshComponent->BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
518   Записывает в ActorData.Object значение TWeakObjectPtr<UObject>(MeshComponent)
521 Вызывает FinalizeComponent(ActorData)
523 Вызывает MeshComponent->SetStaticMesh(StaticMesh)
525 Если (StaticMesh != nullptr)
527   Ветка препроцессора — #ifdef ASSET_DEBUG
528     Вызывает StaticMesh->ClearFlags(RF_Public)
532   Объявляет — TArray< TObjectPtr<UMaterialInterface> >& OverrideMaterials = MeshComponent->OverrideMaterials;
535   Если (MeshActorElement->GetMaterialOverridesCount() > 0)
538     Если (StaticMesh->GetStaticMaterials().Num() > OverrideMaterials.Num())
540       Объявляет — FActionTaskFunction AssignMaterialFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object)); };
545       Объявляет — TArray< FStaticMaterial >& StaticMaterials = StaticMesh->GetStaticMaterials();
547       Если (MeshActorElement->GetMaterialOverride(0)->GetId() < 0)
549         Объявляет — TSharedPtr<const IDatasmithMaterialIDElement> MaterialIDElement = MeshActorElement->GetMaterialOverride(0);
551         Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialIDElement->GetName()))
553           Вызывает DependencyList.Add(MaterialIDElement->GetNodeId(), { EDataType::Actor, ActorData.ElementId, 0xffff })
554           Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, { EDataType::Actor, ActorData.ElementId, 0xffff } })
556           Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
559       Иначе
561         Объявляет — const int32 StaticMaterialCount = StaticMaterials.Num();
563         Объявляет — TMap<FString, int32> SlotMapping;
564         Вызывает SlotMapping.Reserve(StaticMaterialCount)
566         Цикл — for (int32 Index = 0; Index < StaticMaterialCount; ++Index)
568           Объявляет — const FStaticMaterial& StaticMaterial = StaticMaterials[Index];
570           Если (StaticMaterial.MaterialSlotName != NAME_None)
572             Вызывает SlotMapping.Add(StaticMaterial.MaterialSlotName.ToString(), Index)
576         Цикл — for (int32 Index = 0; Index < MeshActorElement->GetMaterialOverridesCount(); ++Index)
578           Объявляет — TSharedPtr<const IDatasmithMaterialIDElement> MaterialIDElement = MeshActorElement->GetMaterialOverride(Index);
580           Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialIDElement->GetName()))
582             Объявляет — const FString MaterialSlotName = FString::Printf(TEXT("%d"), MaterialIDElement->GetId());
583             Объявляет — int32 MaterialIndex = INDEX_NONE;
585             Если (SlotMapping.Contains(MaterialSlotName))
587               Записывает в MaterialIndex значение SlotMapping[MaterialSlotName]
589             Иначе
589               Если (MaterialIDElement->GetId() < StaticMaterialCount)
591                 Записывает в MaterialIndex значение MaterialIDElement->GetId()
594             Если (MaterialIndex != INDEX_NONE)
596               Вызывает DependencyList.Add(MaterialIDElement->GetNodeId(), { EDataType::Actor, ActorData.ElementId, (uint16)Index })
598               Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, { EDataType::Actor, ActorData.ElementId, (uint16)MaterialIndex } })
599               Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
606     Вызывает OverrideMaterials.SetNum(StaticMesh->GetStaticMaterials().Num())
607     Цикл — for (int32 Index = 0; Index < OverrideMaterials.Num(); ++Index)
609       Записывает в OverrideMaterials[Index] значение nullptr
614   Иначе
614     Если (OverrideMaterials.Num() > 0)
616       Вызывает OverrideMaterials.Empty()
620 Вызывает MeshComponent->MarkRenderStateDirty()
622 Вызывает ActorData.AddState(EAssetState::Completed)
625 Вызывает ActionCounter.Increment()
627 Возвращает EActionResult::Succeeded
```

<a id="sym-242476"></a>

## DatasmithRuntime::FSceneImporter::CreateMeshComponent::__anon74dbad6f0802

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 541 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateMeshComponent::__anon74dbad6f0802(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [this]
542 Возвращает this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object))
```

<a id="sym-242477"></a>

## DatasmithRuntime::FSceneImporter::AssignMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 630 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::AssignMaterial(const FReferencer & Referencer,UMaterialInstanceDynamic * Material)
```

AST · строки 630–741

```
632 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::AssignMaterial)
634 Если (Material == nullptr)
637   Вызывает ActionCounter.Increment()
638   Возвращает EActionResult::Failed
641 Если (Referencer.Type == (uint8)EDataType::Mesh)
643   Объявляет — FAssetData& MeshData = AssetDataList[Referencer.GetId()];
645   Если (!MeshData.HasState(EAssetState::Completed))
647     Возвращает EActionResult::Retry
651   Если (UStaticMesh* StaticMesh = MeshData.GetObject<UStaticMesh>())
653     Объявляет — TArray< FStaticMaterial >& StaticMaterials = StaticMesh->GetStaticMaterials();
655     Если (Referencer.Slot == 0xffff)
657       Перебор — for (FStaticMaterial& StaticMaterial : StaticMaterials)
659         Записывает в StaticMaterial.MaterialInterface значение Material
662     Иначе
662       Если (!StaticMaterials.IsValidIndex(Referencer.Slot))
664         Вызывает ensure(false)
665         Вызывает ActionCounter.Increment()
666         Возвращает EActionResult::Failed
668       Иначе
670         Записывает в StaticMaterials[Referencer.Slot].MaterialInterface значение Material
673     Ветка препроцессора — #ifdef ASSET_DEBUG
674       Вызывает Material->ClearFlags(RF_Public)
677     Перебор — for (FReferencer& ActorReferencer : MeshData.Referencers)
679       Объявляет — FActorData& ActorData = ActorDataList[ActorReferencer.GetId()];
681       Если (UActorComponent* ActorComponent = ActorData.GetObject<UActorComponent>())
683         Вызывает ActorComponent->MarkRenderStateDirty()
688 Иначе
688   Если (Referencer.Type == (uint8)EDataType::Actor)
690     Объявляет — FActorData& ActorData = ActorDataList[Referencer.GetId()];
692     Если (!ActorData.HasState(EAssetState::Completed))
694       Возвращает EActionResult::Retry
698     Если (UStaticMeshComponent* MeshComponent = ActorData.GetObject<UStaticMeshComponent>())
700       Если (Referencer.Slot == 0xffff)
702         Цикл — for (int32 Index = 0; Index < MeshComponent->GetNumMaterials(); ++Index)
704           Вызывает MeshComponent->SetMaterial(Index, Material)
707       Иначе
707         Если ((int32)Referencer.Slot >= MeshComponent->GetNumMaterials())
709           Вызывает ensure(false)
710           Вызывает ActionCounter.Increment()
711           Возвращает EActionResult::Failed
713         Иначе
715           Вызывает MeshComponent->SetMaterial(Referencer.Slot, Material)
719       Вызывает MeshComponent->MarkRenderStateDirty()
720       Ветка препроцессора — #ifdef ASSET_DEBUG
721         Вызывает Material->ClearFlags(RF_Public)
724     Иначе
726       Вызывает ensure(false)
727       Вызывает ActionCounter.Increment()
728       Возвращает EActionResult::Failed
731   Иначе
733     Вызывает ensure(false)
734     Вызывает ActionCounter.Increment()
735     Возвращает EActionResult::Failed
738 Вызывает ActionCounter.Increment()
740 Возвращает EActionResult::Succeeded
```

<a id="sym-242478"></a>

## DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 743 · function

```
void DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials(FAssetData & MeshData)
```

AST · строки 743–869

```
745 Объявляет — TSharedPtr< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[MeshData.ElementId]);
746 Объявляет — UStaticMesh* StaticMesh = MeshData.GetObject<UStaticMesh>();
748 Если (!MeshElement.IsValid() || StaticMesh == nullptr)
750   Завершает вызов без значения
753 Объявляет — TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
754 Объявляет — const int32 MaterialSlotCount = StaticMaterials.Num();
756 Объявляет — TMap<FString, int32> SlotMapping;
757 Вызывает SlotMapping.Reserve(MaterialSlotCount)
759 Цикл — for(int32 Index = 0; Index < MaterialSlotCount; ++Index)
761   Объявляет — const FStaticMaterial& StaticMaterial = StaticMaterials[Index];
762   Вызывает SlotMapping.Add(StaticMaterial.MaterialSlotName.ToString(), Index)
765 Объявляет — FActionTaskFunction AssignMaterialFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object)); };
770 Объявляет — TFunction<bool(const IDatasmithMaterialIDElement*,int32)> UpdateMaterialSlot;
771 Записывает в UpdateMaterialSlot значение [&](const IDatasmithMaterialIDElement* MaterialIDElement, int32 SlotIndex) -> bool { const FString MaterialPathName(MaterialIDElement->GetName()); UMaterialInterface* PreviousMaterialInterface = StaticMaterials[SlotIndex].MaterialInterface; if (!MaterialPathName.StartsWith(TEXT("/"))) { StaticMaterials[SlotIndex].MaterialInterface = nullptr; if (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialPathName)) { DependencyList.Add(MaterialIDElement->GetNodeId(), { EDataType::Mesh, MeshData.ElementId, (uint16)SlotIndex }); AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, { EDataType::Mesh, MeshData.ElementId, (uint16)SlotIndex } }); TasksToComplete |= EWorkerTask::MaterialAssign; } else { DependencyList.Remove(MaterialIDElement->GetNodeId()); } } else { StaticMaterials[SlotIndex].MaterialInterface = Cast<UMaterialInterface>(FSoftObjectPath(MaterialPathName).TryLoad()); } return PreviousMaterialInterface != StaticMaterials[SlotIndex].MaterialInterface; }
801 Объявляет — bool bUpdateReferencers = false;
804 Объявляет — int32 OverrideIndex = INDEX_NONE;
805 Цикл — for (int32 Index = 0; Index < MeshElement->GetMaterialSlotCount(); Index++)
807   Если (MeshElement->GetMaterialSlotAt(Index).IsValid() && MeshElement->GetMaterialSlotAt(Index)->GetId() < 0)
809     Записывает в OverrideIndex значение Index
810     Выходит из ближайшего цикла или switch — break;
814 Если (OverrideIndex != INDEX_NONE)
816   Объявляет — const IDatasmithMaterialIDElement* MaterialIDElement = MeshElement->GetMaterialSlotAt(OverrideIndex).Get();
818   Цикл — for (int32 Index = 0; Index < MaterialSlotCount; Index++)
820     Обновляет bUpdateReferencers операцией |= с UpdateMaterialSlot(MaterialIDElement, Index)
825 Цикл — for (int32 Index = 0; Index < MeshElement->GetMaterialSlotCount(); Index++)
827   Если (const IDatasmithMaterialIDElement* MaterialIDElement = MeshElement->GetMaterialSlotAt(Index).Get())
829     Если (MaterialIDElement->GetId() >= 0)
831       Объявляет — const FString MaterialSlotName = FString::Printf(TEXT("%d"), MaterialIDElement->GetId());
832       Объявляет — int32 SlotIndex = INDEX_NONE;
833       Если (SlotMapping.Contains(MaterialSlotName))
835         Записывает в SlotIndex значение SlotMapping[MaterialSlotName]
837       Иначе
837         Если (MaterialIDElement->GetId() < MaterialSlotCount)
839           Записывает в SlotIndex значение MaterialIDElement->GetId()
841         Иначе
843           Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "CreateStaticMesh: Cannot assign material %ls to any slot", MaterialIDElement->GetName())
844           Переходит к следующей итерации — continue;
847       Обновляет bUpdateReferencers операцией |= с UpdateMaterialSlot(MaterialIDElement, SlotIndex)
852 Если (bUpdateReferencers)
855   Перебор — for (FReferencer& ActorReferencer : MeshData.Referencers)
857     Объявляет — const FActorData& ActorData = ActorDataList[ActorReferencer.GetId()];
859     Если (ActorData.HasState(EAssetState::Completed))
861       Если (UActorComponent* ActorComponent = ActorData.GetObject<UActorComponent>())
863         Вызывает ActorComponent->MarkRenderStateDirty()
```

<a id="sym-242479"></a>

## DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials::__anon74dbad6f0902

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 766 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials::__anon74dbad6f0902(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — [this]
767 Возвращает this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object))
```

<a id="sym-242480"></a>

## DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials::__anon74dbad6f0a02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 772 · function

```
bool DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials::__anon74dbad6f0a02(const IDatasmithMaterialIDElement* MaterialIDElement, int32 SlotIndex)
```

Лямбда AST · строки 772–799

```
771 Захват лямбды — [&]
773 Объявляет — const FString MaterialPathName(MaterialIDElement->GetName());
775 Объявляет — UMaterialInterface* PreviousMaterialInterface = StaticMaterials[SlotIndex].MaterialInterface;
777 Если (!MaterialPathName.StartsWith(TEXT("/")))
779   Записывает в StaticMaterials[SlotIndex].MaterialInterface значение nullptr
781   Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialPathName))
783     Вызывает DependencyList.Add(MaterialIDElement->GetNodeId(), { EDataType::Mesh, MeshData.ElementId, (uint16)SlotIndex })
785     Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, { EDataType::Mesh, MeshData.ElementId, (uint16)SlotIndex } })
786     Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
788   Иначе
790     Вызывает DependencyList.Remove(MaterialIDElement->GetNodeId())
793 Иначе
795   Записывает в StaticMaterials[SlotIndex].MaterialInterface значение Cast<UMaterialInterface>(FSoftObjectPath(MaterialPathName).TryLoad())
798 Возвращает PreviousMaterialInterface != StaticMaterials[SlotIndex].MaterialInterface
```

<a id="sym-242481"></a>

## DatasmithRuntime::FSceneImporter::FillStaticMeshMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 871 · function

```
void DatasmithRuntime::FSceneImporter::FillStaticMeshMaterials(FAssetData & MeshData,TArray<FMeshDescription> & MeshDescriptions)
```

AST · строки 871–956

```
873 Объявляет — TSharedRef< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[MeshData.ElementId]).ToSharedRef();
874 Объявляет — UStaticMesh* StaticMesh = MeshData.GetObject<UStaticMesh>();
876 Если (StaticMesh == nullptr)
878   Завершает вызов без значения
881 Объявляет — TMap<FString, int32> SlotMapping;
884 Объявляет — TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
885 Объявляет — FMeshDescription& MeshDescription = MeshDescriptions[0];
887 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
888 Объявляет — TPolygonGroupAttributesConstRef<FName> MaterialSlotNameAttribute = Attributes.GetPolygonGroupMaterialSlotNames();
890 Объявляет — const int32 MaterialSlotCount = MeshDescription.PolygonGroups().Num();
892 Вызывает StaticMaterials.SetNum(MaterialSlotCount)
895 Объявляет — int32 Index = 0;
896 Перебор — for (FPolygonGroupID PolygonGroupID : MeshDescription.PolygonGroups().GetElementIDs())
898   Объявляет — FStaticMaterial& StaticMaterial = StaticMaterials[Index];
900   Записывает в StaticMaterial.MaterialSlotName значение MaterialSlotNameAttribute[PolygonGroupID]
901   Записывает в StaticMaterial.MaterialInterface значение nullptr
903   Записывает в StaticMaterial.UVChannelData значение FMeshUVChannelInfo(1.f)
905   Операция — ++Index
910 Если (MeshElement->GetMaterialSlotCount() > 0)
912   Объявляет — FActionTaskFunction UpdateMaterialsFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { this->UpdateStaticMeshMaterials(AssetDataList[Referencer.GetId()]); return EActionResult::Succeeded; };
918   Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { UpdateMaterialsFunc, DirectLink::InvalidId, { EDataType::Mesh, MeshData.ElementId, 0 } })
919   Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
923 Объявляет — TSet<FName> LODSlotNames;
924 Цикл — for (int32 LODIndex = 1; LODIndex < MeshDescriptions.Num(); ++LODIndex)
926   Объявляет — FMeshDescription& LODMeshDescription = MeshDescriptions[LODIndex];
928   Объявляет — FStaticMeshAttributes LODAttributes(LODMeshDescription);
929   Объявляет — TPolygonGroupAttributesConstRef<FName> LODMaterialSlotNameAttribute = LODAttributes.GetPolygonGroupMaterialSlotNames();
931   Перебор — for (FPolygonGroupID PolygonGroupID : LODMeshDescription.PolygonGroups().GetElementIDs())
933     Объявляет — const FName LODSlotName = LODMaterialSlotNameAttribute[PolygonGroupID];
934     Если (!SlotMapping.Contains(LODSlotName.ToString()))
936       Вызывает LODSlotNames.Add(LODSlotName)
941 Если (LODSlotNames.Num() > 0)
943   Вызывает StaticMaterials.SetNum(MaterialSlotCount + LODSlotNames.Num())
944   Объявляет — int32 Index = MaterialSlotCount;
945   Перебор — for (FName& SlotName : LODSlotNames)
947     Объявляет — FStaticMaterial& StaticMaterial = StaticMaterials[Index];
948     Записывает в StaticMaterial.MaterialSlotName значение SlotName
949     Записывает в StaticMaterial.MaterialInterface значение nullptr
951     Записывает в StaticMaterial.UVChannelData значение FMeshUVChannelInfo(1.f)
953     Операция — ++Index
```

<a id="sym-242482"></a>

## DatasmithRuntime::FSceneImporter::FillStaticMeshMaterials::__anon74dbad6f0b02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/MeshImporter.cpp, строка 913 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::FillStaticMeshMaterials::__anon74dbad6f0b02(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 913–916

```
912 Захват лямбды — [this]
914 Вызывает this->UpdateStaticMeshMaterials(AssetDataList[Referencer.GetId()])
915 Возвращает EActionResult::Succeeded
```

<a id="sym-242483"></a>

## DatasmithRuntime::UpdateMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 21 · prototype

```
void DatasmithRuntime::UpdateMaterials(TSet<FSceneGraphId> & MaterialElementSet,TMap<FSceneGraphId,FAssetData> & AssetDataList)
```

[Разбор связанной реализации](symbols-0243.md#sym-242454)

<a id="sym-242484"></a>

## DatasmithRuntime::HideSceneComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 22 · prototype

```
void DatasmithRuntime::HideSceneComponent(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0243.md#sym-242205)

<a id="sym-242485"></a>

## DatasmithRuntime::Timer::Timer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 25 · function

```
DatasmithRuntime::Timer::Timer(double InTimeOrigin,const char * InText)
```

AST · строки 25–30

```
26 Инициализирует — : TimeOrigin(InTimeOrigin) , StartTime(FPlatformTime::Seconds()) , Text(InText)
29 Пустое тело функции.
```

<a id="sym-242486"></a>

## DatasmithRuntime::Timer::~Timer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 32 · function

```
DatasmithRuntime::Timer::~Timer()
```

AST · строки 32–43

```
34 Объявляет — const double EndTime = FPlatformTime::Seconds();
35 Объявляет — const double ElapsedMilliSeconds = (EndTime - StartTime) * 1000.;
37 Объявляет — double SecondsSinceOrigin = EndTime - TimeOrigin;
39 Объявляет — const int MinSinceOrigin = int(SecondsSinceOrigin / 60.);
40 Обновляет SecondsSinceOrigin операцией -= с 60.0 * (double)MinSinceOrigin
42 Вызывает UE_LOGF(LogDatasmithRuntime, Log, "%ls in [%.3f ms] ( since beginning [%d min %.3f s] )", *Text, ElapsedMilliSeconds, MinSinceOrigin, SecondsSinceOrigin)
```

<a id="sym-242487"></a>

## DatasmithRuntime::FAssetData::EmptyAsset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 50 · prototype

```
FAssetData DatasmithRuntime::FAssetData::EmptyAsset(DirectLink::InvalidId)
```

Реализация для этой записи пока не установлена.

<a id="sym-242488"></a>

## DatasmithRuntime::FSceneImporter::FSceneImporter

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 52 · function

```
DatasmithRuntime::FSceneImporter::FSceneImporter(ADatasmithRuntimeActor * InDatasmithRuntimeActor)
```

AST · строки 52–61

```
53 Инициализирует — : RootComponent( InDatasmithRuntimeActor->GetRootComponent() ) , TasksToComplete( EWorkerTask::NoTask ) , OverallProgress(InDatasmithRuntimeActor->Progress)
57 Записывает в SceneKey значение GetTypeHash(FGuid::NewGuid())
58 Вызывает FAssetRegistry::RegisterMapping(SceneKey, &AssetDataList)
60 Вызывает FAssetData::EmptyAsset.SetState(EAssetState::Processed | EAssetState::Completed)
```

<a id="sym-242489"></a>

## DatasmithRuntime::FSceneImporter::~FSceneImporter

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 63 · function

```
DatasmithRuntime::FSceneImporter::~FSceneImporter()
```

AST · строки 63–67

```
65 Вызывает DeleteData()
66 Вызывает FAssetRegistry::UnregisterMapping(SceneKey)
```

<a id="sym-242490"></a>

## DatasmithRuntime::FSceneImporter::GetStatId

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 69 · function

```
TStatId DatasmithRuntime::FSceneImporter::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSceneImporter, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSceneImporter, STATGROUP_Tickables)
```

<a id="sym-242491"></a>

## DatasmithRuntime::FSceneImporter::ParseScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 74 · function

```
void DatasmithRuntime::FSceneImporter::ParseScene(const TSharedPtr<IDatasmithActorElement> & ActorElement,FSceneGraphId ParentId,FParsingCallback Callback)
```

AST · строки 74–84

```
76 Вызывает Callback( ActorElement, ParentId )
78 Объявляет — FSceneGraphId ActorId = ActorElement->GetNodeId();
80 Цикл — for (int32 Index = 0; Index < ActorElement->GetChildrenCount(); ++Index)
82   Вызывает ParseScene( ActorElement->GetChild(Index), ActorId, Callback )
```

<a id="sym-242492"></a>

## DatasmithRuntime::FSceneImporter::StartImport

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 86 · function

```
void DatasmithRuntime::FSceneImporter::StartImport(TSharedRef<IDatasmithScene> InSceneElement,const FDatasmithRuntimeImportOptions & Options)
```

AST · строки 86–104

```
88 Вызывает Reset(true)
90 Записывает в ImportOptions значение Options
92 Записывает в SceneElement значение InSceneElement
94 Если (SceneElement.IsValid() && !Translator.IsValid())
96   Записывает в Translator значение MakeShared<FDatasmithNativeTranslator>()
99 Обновляет TasksToComplete операцией |= с SceneElement.IsValid() ? EWorkerTask::CollectSceneData : EWorkerTask::NoTask
101 Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
102   Записывает в GlobalStartTime значение FPlatformTime::Seconds()
```

<a id="sym-242493"></a>

## DatasmithRuntime::FSceneImporter::AddAsset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 106 · function

```
void DatasmithRuntime::FSceneImporter::AddAsset(TSharedPtr<IDatasmithElement> && InElementPtr,const FString & AssetPrefix,EDataType DataType)
```

AST · строки 106–120

```
108 Если (IDatasmithElement* Element = InElementPtr.Get())
110   Объявляет — const FString AssetKey = AssetPrefix + Element->GetName();
111   Объявляет — const FSceneGraphId ElementId = Element->GetNodeId();
113   Вызывает AssetElementMapping.Add( AssetKey, ElementId )
115   Вызывает Elements.Add( ElementId, MoveTemp( InElementPtr ) )
117   Объявляет — FAssetData AssetData(ElementId, DataType);
118   Вызывает AssetDataList.Emplace(ElementId, MoveTemp(AssetData))
```

<a id="sym-242494"></a>

## DatasmithRuntime::FSceneImporter::CollectSceneData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 122 · function

```
void DatasmithRuntime::FSceneImporter::CollectSceneData()
```

AST с фрагментами · строки 122–264

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CollectSceneData)
126 Операция — LIVEUPDATE_LOG_TIME
128 Объявляет — int32 ActorElementCount = 0;
130 Цикл — for (int32 Index = 0; Index < SceneElement->GetActorsCount(); ++Index)
132   Вызывает ParseScene( SceneElement->GetActor(Index), DirectLink::InvalidId, [&](const TSharedPtr< IDatasmithActorElement>& ActorElement, FSceneGraphId ActorId) -> void { ++ActorElementCount; })
139 Объявляет — int32 AssetElementCount = SceneElement->GetTexturesCount() + SceneElement->GetMaterialsCount() + SceneElement->GetMeshesCount() + SceneElement->GetLevelSequencesCount();
142 Если (bIncrementalUpdate)
145   Вызывает TextureDataList.Reserve( FMath::Max(TextureDataList.Num(), SceneElement->GetTexturesCount()) )
146   Вызывает AssetDataList.Reserve( FMath::Max(AssetDataList.Num(), AssetElementCount) )
147   Вызывает ActorDataList.Reserve( FMath::Max(ActorDataList.Num(), ActorElementCount) )
148   Вызывает Elements.Reserve( FMath::Max(Elements.Num(), AssetElementCount + ActorElementCount) )
149   Вызывает DependencyList.Reserve(FMath::Max(DependencyList.Num(), SceneElement->GetMeshesCount() + SceneElement->GetMetaDataCount()))
151   Вызывает AssetElementMapping.Reserve( FMath::Max(AssetElementMapping.Num(), AssetElementCount) )
154   Записывает в QueuedTaskCount значение 0
157   Цикл — for (int32 Index = 0; Index < SceneElement->GetActorsCount(); ++Index)
159     Вызывает ParseScene(SceneElement->GetActor(Index), DirectLink::InvalidId, [this](const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId) -> void { this->ProcessActorElement(ActorElement, ParentId); } )
168   Вызывает LightmapWeights.Empty()
170   Записывает в bIncrementalUpdate значение false
172 Иначе
175   Вызывает TextureDataList.Empty( SceneElement->GetTexturesCount() )
176   Вызывает AssetDataList.Empty( AssetElementCount )
177   Вызывает ActorDataList.Empty( ActorElementCount )
178   Вызывает Elements.Empty( AssetElementCount + ActorElementCount )
179   Вызывает DependencyList.Empty(SceneElement->GetMeshesCount())
181   Вызывает AssetElementMapping.Empty( AssetElementCount )
183   Цикл — for (int32 Index = 0; Index < SceneElement->GetTexturesCount(); ++Index)
186     Если (IDatasmithTextureElement* TextureElement = static_cast<IDatasmithTextureElement*>(SceneElement->GetTexture(Index).Get()))
189       Если (!FPaths::FileExists(TextureElement->GetFile()) && FPaths::DirectoryExists(SceneElement->GetResourcePath()))
191         Вызывает TextureElement->SetFile( *FPaths::Combine(SceneElement->GetResourcePath(), TextureElement->GetFile()) )
194       Если (FPaths::FileExists(TextureElement->GetFile()))
196         Вызывает AddAsset(SceneElement->GetTexture(Index), TexturePrefix, EDataType::Texture)
198       Иначе
200         Объявляет — EDatasmithTextureFormat TextureFormat;
201         Объявляет — uint32 ByteCount;
203         Если (TextureElement->GetData(ByteCount, TextureFormat) != nullptr && ByteCount > 0)
205           Вызывает AddAsset(SceneElement->GetTexture(Index), TexturePrefix, EDataType::Texture)
212   Цикл — for (int32 Index = 0; Index < SceneElement->GetMaterialsCount(); ++Index)
214     Вызывает AddAsset(SceneElement->GetMaterial(Index), MaterialPrefix, EDataType::Material)
217   Цикл — for (int32 Index = 0; Index < SceneElement->GetMeshesCount(); ++Index)
220     Если (IDatasmithMeshElement* MeshElement = static_cast<IDatasmithMeshElement*>(SceneElement->GetMesh(Index).Get()))
222       Вызывает AddAsset(SceneElement->GetMesh(Index), MeshPrefix, EDataType::Mesh)
229   Вызывает TextureElementSet.Empty(SceneElement->GetTexturesCount())
230   Вызывает MeshElementSet.Empty(SceneElement->GetMeshesCount())
231   Вызывает MaterialElementSet.Empty(SceneElement->GetMaterialsCount())
233   Цикл — for (int32 Index = 0; Index < SceneElement->GetActorsCount(); ++Index)
235     Вызывает ParseScene(SceneElement->GetActor(Index), DirectLink::InvalidId, [this](const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId) -> void { this->ProcessActorElement(ActorElement, ParentId); } )
243   Если (ImportOptions.bImportMetaData)
246     Фрагмент с неоднозначным синтаксисом — MetadataCollect = Async(
247     Ветка препроцессора — #if WITH_EDITOR
248       Операция — EAsyncExecution::LargeThreadPool, #else EAsyncExecution::ThreadPool, #endif [this]() -> void { for (int32 Index = 0; Index < this->SceneElement->GetMetaDataCount(); ++Index) { this->ProcessMetdata(this->SceneElement->GetMetaData(Index)); } }
263 Обновляет TasksToComplete операцией |= с EWorkerTask::SetupTasks
```

<a id="sym-242495"></a>

## DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 134 · function

```
void DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500102(const TSharedPtr< IDatasmithActorElement>& ActorElement, FSceneGraphId ActorId)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [&]
135 Операция — ++ActorElementCount
```

<a id="sym-242496"></a>

## DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 161 · function

```
void DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500202(const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Вызывает this->ProcessActorElement(ActorElement, ParentId)
```

<a id="sym-242497"></a>

## DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 237 · function

```
void DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500302(const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [this]
238 Вызывает this->ProcessActorElement(ActorElement, ParentId)
```

<a id="sym-242498"></a>

## DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500402

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 253 · function

```
void DatasmithRuntime::FSceneImporter::CollectSceneData::__anon51cacc500402()
```

Лямбда AST · строки 253–258

```
252 Захват лямбды — [this]
254 Цикл — for (int32 Index = 0; Index < this->SceneElement->GetMetaDataCount(); ++Index)
256   Вызывает this->ProcessMetdata(this->SceneElement->GetMetaData(Index))
```

<a id="sym-242499"></a>

## DatasmithRuntime::FSceneImporter::SetupTasks

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 266 · function

```
void DatasmithRuntime::FSceneImporter::SetupTasks()
```

AST · строки 266–295

```
268 Операция — LIVEUPDATE_LOG_TIME
271 Объявляет — int32 ActionsCount = QueuedTaskCount;
273 Обновляет ActionsCount операцией += с MaterialElementSet.Num()
275 Если (TextureElementSet.Num() > 0)
277   Вызывает ImageReaderInitialize()
279   Обновляет TasksToComplete операцией |= с EWorkerTask::TextureLoad
283 Перебор — for (FSceneGraphId ElementId : TextureElementSet)
285   Объявляет — const FAssetData& AssetData = AssetDataList[ElementId];
286   Обновляет ActionsCount операцией += с AssetData.Referencers.Num() + 2
289 Записывает в OverallProgress значение 0.05f
290 Объявляет — double MaxActions = FMath::FloorToDouble( (double)ActionsCount / 0.95 );
291 Вызывает ActionCounter.Set((int32)FMath::CeilToDouble( MaxActions * 0.05 ))
292 Записывает в ProgressStep значение 1. / MaxActions
294 Вызывает OnGoingTasks.Reserve(TextureElementSet.Num() + MeshElementSet.Num())
```

<a id="sym-242500"></a>

## DatasmithRuntime::FSceneImporter::Tick

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 297 · function

```
void DatasmithRuntime::FSceneImporter::Tick(float DeltaSeconds)
```

AST · строки 297–602

```
299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::Tick)
301 Если (TasksToComplete == EWorkerTask::NoTask)
303   Завершает вызов без значения
307 Если (EnumHasAnyFlags( TasksToComplete, EWorkerTask::ResetScene))
310   Перебор — for (TFuture<bool>& OnGoingTask : OnGoingTasks)
312     Вызывает OnGoingTask.Wait()
315   Вызывает OnGoingTasks.Empty()
317   Объявляет — bool bGarbageCollect = DeleteData();
319   Вызывает Elements.Empty()
320   Вызывает AssetElementMapping.Empty()
322   Вызывает AssetDataList.Empty()
323   Вызывает TextureDataList.Empty()
324   Вызывает ActorDataList.Empty()
325   Вызывает DependencyList.Empty()
327   Обновляет bGarbageCollect операцией |= с FAssetRegistry::CleanUp()
329   Обновляет TasksToComplete операцией &= с ~EWorkerTask::ResetScene
332   Если (bGarbageCollect)
334     Если (!IsGarbageCollecting())
336       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
338     Иначе
341       Записывает в TasksToComplete значение EWorkerTask::GarbageCollect
345   Завершает вызов без значения
348 Операция — struct FLocalUpdate { FLocalUpdate(float& InProgress, FThreadSafeCounter& InCounter, double InStep) : Progress(InProgress) , Counter(InCounter) , Step(InStep) { } ~FLocalUpdate() { Progress = (float)((double)Counter.GetValue() * Step); } float& Progress; FThreadSafeCounter& Counter; double Step; }
367 Объявляет — FLocalUpdate LocalUpdate(OverallProgress, ActionCounter, ProgressStep);
370 Объявляет — double EndTime = FPlatformTime::Seconds() + 0.02;
372 Если (EnumHasAnyFlags( TasksToComplete, EWorkerTask::GarbageCollect))
375   Если (IsGarbageCollecting())
377     Завершает вызов без значения
380   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
381     Вызывает Timer(GlobalStartTime, "GarbageCollect")
384   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
385   Обновляет TasksToComplete операцией &= с ~EWorkerTask::GarbageCollect
388 Объявляет — bool bContinue = FPlatformTime::Seconds() < EndTime;
390 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::DeleteComponent))
392   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
393     Объявляет — Timer __Timer(GlobalStartTime, "DeleteComponent");
396   Объявляет — FActionTask ActionTask;
397   Цикл с условием — while (FPlatformTime::Seconds() < EndTime)
399     Если (!ActionQueues[EQueueTask::DeleteCompQueue].Dequeue(ActionTask))
401       Обновляет TasksToComplete операцией &= с ~EWorkerTask::DeleteComponent
402       Выходит из ближайшего цикла или switch — break;
405     Вызывает ActionTask.Execute(FAssetData::EmptyAsset)
409 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
413 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::GarbageCollect))
416   Вызывает FlushRenderingCommands()
418   Если (IsGarbageCollecting())
420     Завершает вызов без значения
423   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
424     Объявляет — Timer __Timer(GlobalStartTime, "GarbageCollect");
427   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
428   Обновляет TasksToComplete операцией &= с ~EWorkerTask::GarbageCollect
431 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
433 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::DeleteAsset))
435   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
436     Объявляет — Timer __Timer(GlobalStartTime, "DeleteAsset");
439   Объявляет — FActionTask ActionTask;
440   Цикл с условием — while (FPlatformTime::Seconds() < EndTime)
442     Если (!ActionQueues[EQueueTask::DeleteAssetQueue].Dequeue(ActionTask))
444       Обновляет TasksToComplete операцией &= с ~EWorkerTask::DeleteAsset
445       Выходит из ближайшего цикла или switch — break;
448     Вызывает ActionTask.Execute(FAssetData::EmptyAsset)
452 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
454 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::CollectSceneData))
456   Вызывает CollectSceneData()
457   Обновляет TasksToComplete операцией &= с ~EWorkerTask::CollectSceneData
460 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
462 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::UpdateElement))
464   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
465     Объявляет — Timer __Timer(GlobalStartTime, "UpdateElement");
468   Вызывает ProcessQueue(EQueueTask::UpdateQueue, EndTime, EWorkerTask::UpdateElement, EWorkerTask::SetupTasks)
471 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
473 Если (bContinue && EnumHasAnyFlags( TasksToComplete, EWorkerTask::SetupTasks))
475   Вызывает SetupTasks()
476   Обновляет TasksToComplete операцией &= с ~EWorkerTask::SetupTasks
480 Если (MetadataCollect.IsValid() && !MetadataCollect.IsReady())
482   Завершает вызов без значения
485 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
487 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::MeshCreate))
489   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
490     Объявляет — Timer __Timer(GlobalStartTime, "MeshCreate");
493   Вызывает ProcessQueue(EQueueTask::MeshQueue, EndTime, EWorkerTask::MeshCreate)
496 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
498 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::MaterialCreate))
500   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
501     Объявляет — Timer __Timer(GlobalStartTime, "MaterialCreate");
504   Объявляет — FActionTask ActionTask;
505   Цикл с условием — while (FPlatformTime::Seconds() < EndTime)
507     Если (!ActionQueues[EQueueTask::MaterialQueue].Dequeue(ActionTask))
509       Обновляет TasksToComplete операцией &= с ~EWorkerTask::MaterialCreate
510       Если (!EnumHasAnyFlags(TasksToComplete, EWorkerTask::TextureAssign))
512         Вызывает UpdateMaterials(MaterialElementSet, AssetDataList)
514       Выходит из ближайшего цикла или switch — break;
517     Вызывает ensure(DirectLink::InvalidId == ActionTask.GetElementId())
518     Вызывает ActionTask.Execute(FAssetData::EmptyAsset)
522 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
524 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::TextureLoad))
526   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
527     Объявляет — Timer __Timer(GlobalStartTime, "TextureLoad");
530   Вызывает ProcessQueue(EQueueTask::TextureQueue, EndTime, EWorkerTask::TextureLoad)
533 Записывает в bContinue значение FPlatformTime::Seconds() < EndTime
535 Если (bContinue && EnumHasAnyFlags(TasksToComplete, EWorkerTask::NonAsyncTasks))
537   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
538     Объявляет — Timer __Timer(GlobalStartTime, "GameThreadTasks");
541   Объявляет — FActionTask ActionTask;
542   Цикл с условием — while (FPlatformTime::Seconds() < EndTime)
544     Если (!ActionQueues[EQueueTask::NonAsyncQueue].Dequeue(ActionTask))
546       Если (EnumHasAnyFlags(TasksToComplete, EWorkerTask::TextureAssign))
548         Вызывает UpdateMaterials(MaterialElementSet, AssetDataList)
550       Обновляет TasksToComplete операцией &= с ~EWorkerTask::NonAsyncTasks
551       Выходит из ближайшего цикла или switch — break;
554     Объявляет — const FSceneGraphId ElementId = ActionTask.GetElementId();
555     Объявляет — FBaseData& ElementData = DirectLink::InvalidId == ElementId ? FAssetData::EmptyAsset : (AssetDataList.Contains(ElementId) ? (FBaseData&)AssetDataList[ElementId] : (FBaseData&)ActorDataList[ElementId]);
556     Если (ActionTask.Execute(ElementData) == EActionResult::Retry)
558       Вызывает ActionQueues[EQueueTask::NonAsyncQueue].Enqueue(MoveTemp(ActionTask))
559       Переходит к следующей итерации — continue;
564 Если (TasksToComplete == EWorkerTask::NoTask && SceneElement.IsValid())
567   Вызывает FlushRenderingCommands()
570   Если (FAssetRegistry::CleanUp())
572     Если (!IsGarbageCollecting())
574       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
576     Иначе
579       Записывает в TasksToComplete значение EWorkerTask::GarbageCollect
580       Завершает вызов без значения
584   Вызывает TRACE_BOOKMARK(TEXT("Load complete - %s"), SceneElement->GetName())
586   Вызывает OnGoingTasks.Empty()
588   Записывает в LastSceneGuid значение SceneElement->GetSharedState()->GetGuid()
591   Вызывает Translator.Reset()
592   Вызывает Cast<ADatasmithRuntimeActor>(RootComponent->GetOwner())->OnImportEnd()
593   Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
594     Объявляет — double ElapsedSeconds = FPlatformTime::Seconds() - GlobalStartTime;
596     Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
597     Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
599     Вызывает UE_LOGF(LogDatasmithRuntime, Log, "Total load time is [%d min %.3f s]", ElapsedMin, ElapsedSeconds)
```

<a id="sym-242501"></a>

## DatasmithRuntime::FSceneImporter::Tick::FLocalUpdate::FLocalUpdate

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 350 · function

```
DatasmithRuntime::FSceneImporter::Tick::FLocalUpdate::FLocalUpdate(float & InProgress,FThreadSafeCounter & InCounter,double InStep)
```

AST · строки 350–355

```
351 Инициализирует — : Progress(InProgress) , Counter(InCounter) , Step(InStep)
354 Пустое тело функции.
```

<a id="sym-242502"></a>

## DatasmithRuntime::FSceneImporter::Tick::FLocalUpdate::~FLocalUpdate

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 357 · function

```
DatasmithRuntime::FSceneImporter::Tick::FLocalUpdate::~FLocalUpdate()
```

AST · строки 357–360

```
359 Записывает в Progress значение (float)((double)Counter.GetValue() * Step)
```

<a id="sym-242503"></a>

## DatasmithRuntime::FSceneImporter::Reset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 604 · function

```
void DatasmithRuntime::FSceneImporter::Reset(bool bIsNewScene)
```

AST · строки 604–642

```
606 Записывает в bIncrementalUpdate значение false
609 Если (bIsNewScene)
611   Перебор — for (TPair< FSceneGraphId, FActorData >& Pair : ActorDataList)
613     Если (USceneComponent* SceneComponent = Pair.Value.GetObject<USceneComponent>())
615       Вызывает HideSceneComponent(SceneComponent)
621 Вызывает SceneElement.Reset()
622 Записывает в LastSceneGuid значение FGuid()
623 Записывает в MetadataCollect значение TFuture<void>()
625 Записывает в TasksToComplete значение EWorkerTask::ResetScene
628 Перебор — for (TQueue< FActionTask, EQueueMode::Mpsc >& Queue : ActionQueues)
630   Вызывает Queue.Empty()
634 Записывает в QueuedTaskCount значение 0
637 Вызывает MeshElementSet.Empty()
638 Вызывает TextureElementSet.Empty()
639 Вызывает MaterialElementSet.Empty()
641 Вызывает LightmapWeights.Empty()
```

<a id="sym-242504"></a>

## DatasmithRuntime::FSceneImporter::IncrementalUpdate

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 644 · function

```
bool DatasmithRuntime::FSceneImporter::IncrementalUpdate(TSharedRef<IDatasmithScene> InSceneElement,FUpdateContext & UpdateContext)
```

AST · строки 644–669

```
646 Ветка препроцессора — #ifdef LIVEUPDATE_TIME_LOGGING
647   Записывает в GlobalStartTime значение FPlatformTime::Seconds()
649 Вызывает UE_LOGF(LogDatasmithRuntime, Log, "Incremental update...")
651 Записывает в SceneElement значение InSceneElement
652 Вызывает ensure(SceneElement.IsValid())
654 Записывает в Translator значение MakeShared<FDatasmithNativeTranslator>()
656 Вызывает PrepareIncrementalUpdate(UpdateContext)
658 Вызывает IncrementalAdditions(UpdateContext.Additions, UpdateContext.Updates)
660 Вызывает IncrementalModifications(UpdateContext.Updates)
662 Вызывает IncrementalDeletions(UpdateContext.Deletions)
664 Записывает в bIncrementalUpdate значение true
666 Обновляет TasksToComplete операцией |= с EWorkerTask::CollectSceneData
668 Возвращает true
```

<a id="sym-242505"></a>

## DatasmithRuntime::FSceneImporter::IncrementalModifications

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 671 · function

```
void DatasmithRuntime::FSceneImporter::IncrementalModifications(TArray<TSharedPtr<IDatasmithElement>> & Modifications)
```

AST · строки 671–776

```
673 Если (Modifications.Num() == 0)
675   Завершает вызов без значения
678 Перебор — for (TSharedPtr<IDatasmithElement>& ElementPtr : Modifications)
680   Если (Elements.Contains(ElementPtr->GetNodeId()))
682     Объявляет — FSceneGraphId ElementId = ElementPtr->GetNodeId();
684     Если (AssetDataList.Contains(ElementId))
686       Объявляет — const EDataType DataType = AssetDataList[ElementId].Type;
687       Объявляет — const FString& Prefix = DataType == EDataType::Texture ? TexturePrefix : (DataType == EDataType::Material ? MaterialPrefix : MeshPrefix);
689       Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalModifications: %ls %ls (%d)", *Prefix, ElementPtr->GetName(), ElementPtr->GetNodeId())
691       Объявляет — const FString PrefixedName = Prefix + ElementPtr->GetName();
693       Если (!AssetElementMapping.Contains(PrefixedName))
695         Перебор — for (TPair<FString, FSceneGraphId>& Entry : AssetElementMapping)
697           Если (Entry.Value == ElementId)
699             Объявляет — const FString OldKey = Entry.Key;
700             Вызывает AssetElementMapping.Remove(OldKey)
701             Выходит из ближайшего цикла или switch — break;
705         Вызывает AssetElementMapping.Add(PrefixedName, ElementId)
708       Объявляет — FActionTaskFunction TaskFunc;
710       Если (ElementPtr->IsA(EDatasmithElementType::BaseMaterial))
712         Записывает в TaskFunc значение [this, ElementId](UObject*, const FReferencer&) -> EActionResult::Type { FAssetData& MaterialData = this->AssetDataList[ElementId]; MaterialData.SetState(EAssetState::Unknown); this->ProcessMaterialData(MaterialData); ActionCounter.Increment(); return EActionResult::Succeeded; }
725       Иначе
725         Если (ElementPtr->IsA(EDatasmithElementType::StaticMesh))
727           Записывает в TaskFunc значение [this, ElementId](UObject*, const FReferencer&) -> EActionResult::Type { FAssetData& MeshData = this->AssetDataList[ElementId]; MeshData.SetState(EAssetState::Unknown); ActionCounter.Increment(); this->ProcessMeshData(MeshData); return EActionResult::Succeeded; }
740         Иначе
740           Если (ElementPtr->IsA(EDatasmithElementType::Texture))
742             Вызывает ensure(TextureDataList.Contains(ElementId))
744             Записывает в TaskFunc значение [this, ElementId](UObject*, const FReferencer&) -> EActionResult::Type { FAssetData& TextureData = this->AssetDataList[ElementId]; TextureData.SetState(EAssetState::Unknown); this->ProcessTextureData(ElementId); ActionCounter.Increment(); return EActionResult::Succeeded; }
758       Вызывает AddToQueue(EQueueTask::UpdateQueue, { MoveTemp(TaskFunc), FReferencer() } )
760       Обновляет TasksToComplete операцией |= с EWorkerTask::SetupTasks
762     Иначе
762       Если (ActorDataList.Contains(ElementId))
764         Объявляет — FActorData& ActorData = ActorDataList[ElementId];
766         Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalModifications: Actor %ls (%d)", ElementPtr->GetName(), ElementPtr->GetNodeId())
768         Вызывает ActorData.SetState(EAssetState::Unknown)
771   Иначе
771     Если (DependencyList.Contains(ElementPtr->GetNodeId()))
773       Вызывает ProcessDependency(ElementPtr)
```

<a id="sym-242506"></a>

## DatasmithRuntime::FSceneImporter::IncrementalModifications::__anon51cacc500502

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 713 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::IncrementalModifications::__anon51cacc500502(UObject*, const FReferencer&)
```

Лямбда AST · строки 713–723

```
712 Захват лямбды — [this, ElementId]
714 Объявляет — FAssetData& MaterialData = this->AssetDataList[ElementId];
716 Вызывает MaterialData.SetState(EAssetState::Unknown)
718 Вызывает this->ProcessMaterialData(MaterialData)
720 Вызывает ActionCounter.Increment()
722 Возвращает EActionResult::Succeeded
```

<a id="sym-242507"></a>

## DatasmithRuntime::FSceneImporter::IncrementalModifications::__anon51cacc500602

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 728 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::IncrementalModifications::__anon51cacc500602(UObject*, const FReferencer&)
```

Лямбда AST · строки 728–738

```
727 Захват лямбды — [this, ElementId]
729 Объявляет — FAssetData& MeshData = this->AssetDataList[ElementId];
731 Вызывает MeshData.SetState(EAssetState::Unknown)
733 Вызывает ActionCounter.Increment()
735 Вызывает this->ProcessMeshData(MeshData)
737 Возвращает EActionResult::Succeeded
```

<a id="sym-242508"></a>

## DatasmithRuntime::FSceneImporter::IncrementalModifications::__anon51cacc500702

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 745 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::IncrementalModifications::__anon51cacc500702(UObject*, const FReferencer&)
```

Лямбда AST · строки 745–755

```
744 Захват лямбды — [this, ElementId]
746 Объявляет — FAssetData& TextureData = this->AssetDataList[ElementId];
748 Вызывает TextureData.SetState(EAssetState::Unknown)
750 Вызывает this->ProcessTextureData(ElementId)
752 Вызывает ActionCounter.Increment()
754 Возвращает EActionResult::Succeeded
```

<a id="sym-242509"></a>

## DatasmithRuntime::FSceneImporter::IncrementalDeletions

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 778 · function

```
void DatasmithRuntime::FSceneImporter::IncrementalDeletions(TArray<DirectLink::FSceneGraphId> & Deletions)
```

AST · строки 778–847

```
780 Если (Deletions.Num() == 0)
782   Завершает вызов без значения
785 Объявляет — FActionTaskFunction TaskFunc = [this](UObject*, const FReferencer& Referencer) -> EActionResult::Type { EActionResult::Type Result = this->DeleteElement(Referencer.GetId()); if(Result == EActionResult::Succeeded) { this->TasksToComplete |= EWorkerTask::GarbageCollect; } return Result; };
797 Объявляет — bool bFlushRenderingCommands = false;
799 Перебор — for (DirectLink::FSceneGraphId& ElementId : Deletions)
801   Если (Elements.Contains(ElementId))
803     Если (AssetDataList.Contains(ElementId))
805       Если (!AssetDataList[ElementId].HasState(EAssetState::PendingDelete))
807         Переходит к следующей итерации — continue;
810       Объявляет — const EDataType DataType = AssetDataList[ElementId].Type;
811       Объявляет — const FString& Prefix = DataType == EDataType::Texture ? TexturePrefix : (DataType == EDataType::Material ? MaterialPrefix : MeshPrefix);
813       Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalDeletions: %ls %d", *Prefix, ElementId)
815       Вызывает AddToQueue(EQueueTask::DeleteAssetQueue, { TaskFunc, FReferencer(ElementId) } )
816       Обновляет TasksToComplete операцией |= с EWorkerTask::DeleteAsset
818     Иначе
818       Если (ActorDataList.Contains(ElementId))
820         Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalDeletions: actor %ls (%d)", Elements[ElementId]->GetLabel(), ElementId)
822         Вызывает HideSceneComponent(ActorDataList[ElementId].GetObject<USceneComponent>())
824         Вызывает AddToQueue(EQueueTask::DeleteCompQueue, { TaskFunc, FReferencer(ElementId) } )
825         Обновляет TasksToComplete операцией |= с EWorkerTask::DeleteComponent
827         Записывает в bFlushRenderingCommands значение true
830       Иначе
830         Если (Elements[ElementId]->IsA(EDatasmithElementType::MetaData))
832           Вызывает AddToQueue(EQueueTask::DeleteCompQueue, { TaskFunc, FReferencer(ElementId) } )
833           Обновляет TasksToComplete операцией |= с EWorkerTask::DeleteComponent
835         Иначе
837           Вызывает UE_LOGF(LogDatasmithRuntime, Error, "Element %d (%ls) was not found", ElementId, Elements[ElementId]->GetName())
838           Вызывает ensure(false)
843 Если (bFlushRenderingCommands)
845   Вызывает FlushRenderingCommands()
```

<a id="sym-242510"></a>

## DatasmithRuntime::FSceneImporter::IncrementalDeletions::__anon51cacc500802

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 786 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::IncrementalDeletions::__anon51cacc500802(UObject*, const FReferencer& Referencer)
```

Лямбда AST · строки 786–795

```
785 Захват лямбды — [this]
787 Объявляет — EActionResult::Type Result = this->DeleteElement(Referencer.GetId());
789 Если (Result == EActionResult::Succeeded)
791   Обновляет this->TasksToComplete операцией |= с EWorkerTask::GarbageCollect
794 Возвращает Result
```

<a id="sym-242511"></a>

## DatasmithRuntime::FSceneImporter::ProcessDependency

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 849 · function

```
void DatasmithRuntime::FSceneImporter::ProcessDependency(const TSharedPtr<IDatasmithElement> & Element)
```

AST · строки 849–927

```
851 Объявляет — FSceneGraphId ElementId = Element->GetNodeId();
852 Объявляет — FReferencer Referencer = DependencyList[ElementId];
854 Если (Element->IsA(EDatasmithElementType::MaterialId))
856   Объявляет — const IDatasmithMaterialIDElement* MaterialIDElement = static_cast<const IDatasmithMaterialIDElement*>(Element.Get());
858   Если (FSceneGraphId* MaterialElementIdPtr = AssetElementMapping.Find(MaterialPrefix + MaterialIDElement->GetName()))
860     Объявляет — FActionTaskFunction AssignMaterialFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object)); };
865     Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { AssignMaterialFunc, *MaterialElementIdPtr, MoveTemp(Referencer) })
866     Обновляет TasksToComplete операцией |= с EWorkerTask::MaterialAssign
869   Иначе
869     Если (Element->IsA(EDatasmithElementType::KeyValueProperty))
872       Если (Referencer.GetType() == EDataType::Material)
874         Если (AssetDataList.Contains(Referencer.ElementId))
876           Объявляет — FActionTaskFunction TaskFunc = [this, ElementId = Referencer.ElementId](UObject*, const FReferencer&) -> EActionResult::Type { FAssetData& MaterialData = this->AssetDataList[ElementId]; MaterialData.SetState(EAssetState::Unknown); this->ProcessMaterialData(MaterialData); ActionCounter.Increment(); return EActionResult::Succeeded; };
889           Вызывает AddToQueue(EQueueTask::UpdateQueue, { MoveTemp(TaskFunc), FReferencer() } )
893       Иначе
893         Если (Referencer.GetType() == EDataType::Metadata)
896           Если (Elements.Contains(Referencer.ElementId))
898             Объявляет — FActionTaskFunction TaskFunc = [this, ElementId = Referencer.ElementId](UObject*, const FReferencer&) -> EActionResult::Type { TSharedPtr<IDatasmithMetaDataElement> MetadataElement = StaticCastSharedPtr<IDatasmithMetaDataElement>(Elements[ElementId]); const TSharedPtr< IDatasmithElement >& AssociatedElement = MetadataElement->GetAssociatedElement(); if (AssociatedElement && Elements.Contains(AssociatedElement->GetNodeId())) { const FSceneGraphId AssociatedId = AssociatedElement->GetNodeId(); if (AssetDataList.Contains(AssociatedId)) { ApplyMetadata(ElementId, AssetDataList[AssociatedId].GetObject()); } else if (ActorDataList.Contains(AssociatedId)) { ApplyMetadata(ElementId, ActorDataList[AssociatedId].GetObject()); } } ActionCounter.Increment(); return EActionResult::Succeeded; };
922             Вызывает AddToQueue(EQueueTask::UpdateQueue, { MoveTemp(TaskFunc), FReferencer() } )
```

<a id="sym-242512"></a>

## DatasmithRuntime::FSceneImporter::ProcessDependency::__anon51cacc500902

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 861 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessDependency::__anon51cacc500902(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 861–863

```
860 Захват лямбды — [this]
862 Возвращает this->AssignMaterial(Referencer, Cast<UMaterialInstanceDynamic>(Object))
```

<a id="sym-242513"></a>

## DatasmithRuntime::FSceneImporter::ProcessDependency::__anon51cacc500a02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 877 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessDependency::__anon51cacc500a02(UObject*, const FReferencer&)
```

Лямбда AST · строки 877–887

```
876 Захват лямбды — [this, ElementId = Referencer.ElementId]
878 Объявляет — FAssetData& MaterialData = this->AssetDataList[ElementId];
880 Вызывает MaterialData.SetState(EAssetState::Unknown)
882 Вызывает this->ProcessMaterialData(MaterialData)
884 Вызывает ActionCounter.Increment()
886 Возвращает EActionResult::Succeeded
```

<a id="sym-242514"></a>

## DatasmithRuntime::FSceneImporter::ProcessDependency::__anon51cacc500b02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 899 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessDependency::__anon51cacc500b02(UObject*, const FReferencer&)
```

Лямбда AST · строки 899–920

```
898 Захват лямбды — [this, ElementId = Referencer.ElementId]
900 Объявляет — TSharedPtr<IDatasmithMetaDataElement> MetadataElement = StaticCastSharedPtr<IDatasmithMetaDataElement>(Elements[ElementId]);
902 Объявляет — const TSharedPtr< IDatasmithElement >& AssociatedElement = MetadataElement->GetAssociatedElement();
903 Если (AssociatedElement && Elements.Contains(AssociatedElement->GetNodeId()))
905   Объявляет — const FSceneGraphId AssociatedId = AssociatedElement->GetNodeId();
907   Если (AssetDataList.Contains(AssociatedId))
909     Вызывает ApplyMetadata(ElementId, AssetDataList[AssociatedId].GetObject())
911   Иначе
911     Если (ActorDataList.Contains(AssociatedId))
913       Вызывает ApplyMetadata(ElementId, ActorDataList[AssociatedId].GetObject())
917 Вызывает ActionCounter.Increment()
919 Возвращает EActionResult::Succeeded
```

<a id="sym-242515"></a>

## DatasmithRuntime::FSceneImporter::IncrementalAdditions

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 929 · function

```
void DatasmithRuntime::FSceneImporter::IncrementalAdditions(TArray<TSharedPtr<IDatasmithElement>> & Additions,TArray<TSharedPtr<IDatasmithElement>> & Updates)
```

AST · строки 929–1053

```
931 Объявляет — const int32 AdditionCount = Additions.Num();
933 Вызывает TextureElementSet.Empty(AdditionCount)
934 Вызывает MeshElementSet.Empty(AdditionCount)
935 Вызывает MaterialElementSet.Empty(AdditionCount)
937 Если (AdditionCount == 0)
939   Завершает вызов без значения
943 Вызывает Elements.Reserve( Elements.Num() + AdditionCount )
944 Вызывает AssetDataList.Reserve( AssetDataList.Num() + AdditionCount )
946 Объявляет — TFunction<void(TSharedPtr<IDatasmithElement>&&, EDataType)> LocalAddAsset;
948 Записывает в LocalAddAsset значение [&](TSharedPtr<IDatasmithElement>&& Element, EDataType DataType) -> void { const FString& Prefix = DataType == EDataType::Texture ? TexturePrefix : (DataType == EDataType::Material ? MaterialPrefix : MeshPrefix); const FString PrefixedName = Prefix + Element->GetName(); const FSceneGraphId ElementId = Element->GetNodeId(); // If the new asset has the same name as an existing one, mark it as not processed if (this->AssetElementMapping.Contains(PrefixedName)) { const FSceneGraphId ExistingElementId = AssetElementMapping[PrefixedName]; FAssetData& ExistingAssetData = AssetDataList[ExistingElementId]; if (!ExistingAssetData.HasState(EAssetState::PendingDelete)) { UE_LOGF(LogDatasmithRuntime, Error, "Found a new %ls (%d) with the same name, %ls, as an existing one (%d).", *Prefix, ElementId, this->Elements[ExistingElementId]->GetName(), ExistingElementId); } // Add all referencers to the list of elements to update for (const FReferencer& Referencer : ExistingAssetData.Referencers) { if (this->AssetDataList.Contains(Referencer.ElementId)) { FAssetData& ReferencerAssetData = this->AssetDataList[Referencer.ElementId]; const bool bMustBeProcessed = ReferencerAssetData.HasState(EAssetState::Processed | EAssetState::Completed) && !ReferencerAssetData.HasState(EAssetState::PendingDelete); if (bMustBeProcessed) { ReferencerAssetData.ClearState(EAssetState::Processed); Updates.Add(Elements[Referencer.ElementId]); } } else if (this->ActorDataList.Contains(Referencer.ElementId)) { this->ActorDataList[Referencer.ElementId].ClearState(EAssetState::Processed); } } this->AssetElementMapping[PrefixedName] = ElementId; } else { this->AssetElementMapping.Add(PrefixedName, ElementId); } this->Elements.Add(ElementId, MoveTemp(Element)); FAssetData AssetData(ElementId, DataType); this->AssetDataList.Emplace(ElementId, MoveTemp(AssetData)); }
1000 Перебор — for (TSharedPtr<IDatasmithElement>& ElementPtr : Additions)
1002   Если (ElementPtr->IsA(EDatasmithElementType::BaseMaterial))
1004     Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalAdditions: Material %ls (%d)", ElementPtr->GetName(), ElementPtr->GetNodeId())
1005     Вызывает LocalAddAsset(MoveTemp(ElementPtr), EDataType::Material)
1007   Иначе
1007     Если (ElementPtr->IsA(EDatasmithElementType::StaticMesh))
1009       Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalAdditions: StaticMesh %ls (%d)", ElementPtr->GetName(), ElementPtr->GetNodeId())
1010       Если (IDatasmithMeshElement* MeshElement = static_cast<IDatasmithMeshElement*>(ElementPtr.Get()))
1013         Если (!FPaths::FileExists(MeshElement->GetFile()) && FPaths::DirectoryExists(SceneElement->GetResourcePath()))
1015           Вызывает MeshElement->SetFile( *FPaths::Combine(SceneElement->GetResourcePath(), MeshElement->GetFile()) )
1019         Если (FPaths::FileExists(MeshElement->GetFile()))
1021           Вызывает LocalAddAsset(MoveTemp(ElementPtr), EDataType::Mesh)
1025     Иначе
1025       Если (ElementPtr->IsA(EDatasmithElementType::Texture))
1027         Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalAdditions: Texture %ls (%d)", ElementPtr->GetName(), ElementPtr->GetNodeId())
1028         Если (IDatasmithTextureElement* TextureElement = static_cast<IDatasmithTextureElement*>(ElementPtr.Get()))
1031           Если (!FPaths::FileExists(TextureElement->GetFile()) && FPaths::DirectoryExists(SceneElement->GetResourcePath()))
1033             Вызывает TextureElement->SetFile( *FPaths::Combine(SceneElement->GetResourcePath(), TextureElement->GetFile()) )
1036           Если (FPaths::FileExists(TextureElement->GetFile()))
1038             Вызывает LocalAddAsset(MoveTemp(ElementPtr), EDataType::Texture)
1042       Иначе
1042         Если (ImportOptions.bImportMetaData && ElementPtr->IsA(EDatasmithElementType::MetaData))
1044           Вызывает ProcessMetdata(StaticCastSharedPtr<IDatasmithMetaDataElement>(ElementPtr))
1046         Иначе
1046           Если (ElementPtr->IsA(EDatasmithElementType::Actor))
1048             Вызывает UE_LOGF(LogDatasmithRuntime, Log, "IncrementalAdditions: Actor %ls (%d)", ElementPtr->GetName(), ElementPtr->GetNodeId())
1052 Обновляет TasksToComplete операцией |= с EWorkerTask::SetupTasks
```

<a id="sym-242516"></a>

## DatasmithRuntime::FSceneImporter::IncrementalAdditions::__anon51cacc500c02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 949 · function

```
void DatasmithRuntime::FSceneImporter::IncrementalAdditions::__anon51cacc500c02(TSharedPtr<IDatasmithElement>&& Element, EDataType DataType)
```

Лямбда AST · строки 949–997

```
948 Захват лямбды — [&]
950 Объявляет — const FString& Prefix = DataType == EDataType::Texture ? TexturePrefix : (DataType == EDataType::Material ? MaterialPrefix : MeshPrefix);
952 Объявляет — const FString PrefixedName = Prefix + Element->GetName();
953 Объявляет — const FSceneGraphId ElementId = Element->GetNodeId();
956 Если (this->AssetElementMapping.Contains(PrefixedName))
958   Объявляет — const FSceneGraphId ExistingElementId = AssetElementMapping[PrefixedName];
959   Объявляет — FAssetData& ExistingAssetData = AssetDataList[ExistingElementId];
961   Если (!ExistingAssetData.HasState(EAssetState::PendingDelete))
963     Вызывает UE_LOGF(LogDatasmithRuntime, Error, "Found a new %ls (%d) with the same name, %ls, as an existing one (%d).", *Prefix, ElementId, this->Elements[ExistingElementId]->GetName(), ExistingElementId)
967   Перебор — for (const FReferencer& Referencer : ExistingAssetData.Referencers)
969     Если (this->AssetDataList.Contains(Referencer.ElementId))
971       Объявляет — FAssetData& ReferencerAssetData = this->AssetDataList[Referencer.ElementId];
972       Объявляет — const bool bMustBeProcessed = ReferencerAssetData.HasState(EAssetState::Processed | EAssetState::Completed) && !ReferencerAssetData.HasState(EAssetState::PendingDelete);
974       Если (bMustBeProcessed)
976         Вызывает ReferencerAssetData.ClearState(EAssetState::Processed)
977         Вызывает Updates.Add(Elements[Referencer.ElementId])
980     Иначе
980       Если (this->ActorDataList.Contains(Referencer.ElementId))
982         Вызывает this->ActorDataList[Referencer.ElementId].ClearState(EAssetState::Processed)
986   Записывает в this->AssetElementMapping[PrefixedName] значение ElementId
988 Иначе
990   Вызывает this->AssetElementMapping.Add(PrefixedName, ElementId)
993 Вызывает this->Elements.Add(ElementId, MoveTemp(Element))
995 Объявляет — FAssetData AssetData(ElementId, DataType);
996 Вызывает this->AssetDataList.Emplace(ElementId, MoveTemp(AssetData))
```

<a id="sym-242517"></a>

## DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1055 · function

```
void DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate(FUpdateContext & UpdateContext)
```

AST · строки 1055–1182

```
1057 Записывает в TasksToComplete значение EWorkerTask::NoTask
1060 Цикл — for (int32 Index = 0; Index < SceneElement->GetTexturesCount(); ++Index)
1062   Объявляет — FSceneGraphId ElementId = SceneElement->GetTexture(Index)->GetNodeId();
1063   Если (this->Elements.Contains(ElementId))
1065     Записывает в Elements[ElementId] значение SceneElement->GetTexture(Index)
1069 Цикл — for (int32 Index = 0; Index < SceneElement->GetMaterialsCount(); ++Index)
1071   Объявляет — FSceneGraphId ElementId = SceneElement->GetMaterial(Index)->GetNodeId();
1072   Если (this->Elements.Contains(ElementId))
1074     Записывает в this->Elements[ElementId] значение SceneElement->GetMaterial(Index)
1078 Цикл — for (int32 Index = 0; Index < SceneElement->GetMeshesCount(); ++Index)
1080   Объявляет — const FSceneGraphId ElementId = SceneElement->GetMesh(Index)->GetNodeId();
1082   Если (this->Elements.Contains(ElementId))
1084     Записывает в this->Elements[ElementId] значение SceneElement->GetMesh(Index)
1088 Цикл — for (int32 Index = 0; Index < SceneElement->GetActorsCount(); ++Index)
1090   Вызывает ParseScene(SceneElement->GetActor(Index), DirectLink::InvalidId, [this](const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId) -> void { FSceneGraphId ElementId = ActorElement->GetNodeId(); if (this->Elements.Contains(ElementId)) { this->Elements[ElementId] = ActorElement; } } )
1102 Цикл — for (int32 Index = 0; Index < SceneElement->GetMetaDataCount(); ++Index)
1104   Объявляет — const FSceneGraphId ElementId = SceneElement->GetMetaData(Index)->GetNodeId();
1106   Если (this->Elements.Contains(ElementId))
1108     Записывает в this->Elements[ElementId] значение SceneElement->GetMetaData(Index)
1113 Перебор — for (TSharedPtr<IDatasmithElement>& ElementPtr : UpdateContext.Updates)
1115   Объявляет — const FSceneGraphId ElementId = ElementPtr->GetNodeId();
1117   Если (AssetDataList.Contains(ElementId))
1119     Вызывает AssetDataList[ElementId].ClearState(EAssetState::Processed)
1121   Иначе
1121     Если (ActorDataList.Contains(ElementId))
1123       Вызывает ActorDataList[ElementId].ClearState(EAssetState::Processed)
1128 Перебор — for (DirectLink::FSceneGraphId& ElementId : UpdateContext.Deletions)
1130   Если (FAssetData* AssetData = AssetDataList.Find(ElementId))
1132     Вызывает AssetData->AddState(EAssetState::PendingDelete)
1134   Иначе
1134     Если (FActorData* ActorData = ActorDataList.Find(ElementId))
1136       Вызывает ActorData->AddState(EAssetState::PendingDelete)
1141 Перебор — for (DirectLink::FSceneGraphId& ElementId : UpdateContext.Deletions)
1143   Если (AssetDataList.Contains(ElementId))
1145     Перебор — for (FReferencer& Referencer : AssetDataList[ElementId].Referencers)
1147       Если (AssetDataList.Contains(Referencer.ElementId))
1149         Объявляет — FAssetData& AssetData = AssetDataList[Referencer.ElementId];
1150         Если (AssetData.HasState(EAssetState::Processed) && !AssetData.HasState(EAssetState::PendingDelete))
1152           Объявляет — const TCHAR* ElementName = Elements[ElementId]->GetName();
1153           Объявляет — const TCHAR* ReferencerName = Elements[Referencer.ElementId]->GetName();
1154           Вызывает UE_LOGF(LogDatasmithRuntime, Error, "Element %ls (%d) marked for deletion but referencer %ls (%d) is neither marked for deletion or for update", ElementName, ElementId, ReferencerName, Referencer.ElementId)
1155           Вызывает AssetData.ClearState(EAssetState::Processed)
1156           Вызывает UpdateContext.Updates.Add(Elements[Referencer.ElementId])
1164 Цикл — for (int32 Index = 0; Index < SceneElement->GetActorsCount(); ++Index)
1166   Вызывает ParseScene(SceneElement->GetActor(Index), DirectLink::InvalidId, [this](const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId) -> void { FSceneGraphId ElementId = ActorElement->GetNodeId(); if (ActorDataList.Contains(ElementId)) { ActorDataList[ElementId].ClearState(EAssetState::Processed); } } )
1178 Цикл — for (int32 Index = 0; Index < EQueueTask::MaxQueues; ++Index)
1180   Вызывает ActionQueues[Index].Empty()
```

<a id="sym-242518"></a>

## DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate::__anon51cacc500d02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1092 · function

```
void DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate::__anon51cacc500d02(const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId)
```

Лямбда AST · строки 1092–1098

```
1091 Захват лямбды — [this]
1093 Объявляет — FSceneGraphId ElementId = ActorElement->GetNodeId();
1094 Если (this->Elements.Contains(ElementId))
1096   Записывает в this->Elements[ElementId] значение ActorElement
```

<a id="sym-242519"></a>

## DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate::__anon51cacc500e02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1168 · function

```
void DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate::__anon51cacc500e02(const TSharedPtr<IDatasmithActorElement>& ActorElement, FSceneGraphId ParentId)
```

Лямбда AST · строки 1168–1174

```
1167 Захват лямбды — [this]
1169 Объявляет — FSceneGraphId ElementId = ActorElement->GetNodeId();
1170 Если (ActorDataList.Contains(ElementId))
1172   Вызывает ActorDataList[ElementId].ClearState(EAssetState::Processed)
```

<a id="sym-242520"></a>

## DatasmithRuntime::FSceneImporter::DeleteElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1184 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::DeleteElement(FSceneGraphId ElementId)
```

AST · строки 1184–1208

```
1186 Объявляет — bool bDeletionSuccessful = false;
1187 Объявляет — bool bHasSomethingToDelete = false;
1189 Объявляет — FAssetData AssetData(DirectLink::InvalidId);
1190 Если (AssetDataList.RemoveAndCopyValue(ElementId, AssetData))
1192   Записывает в bHasSomethingToDelete значение AssetData.HasState(EAssetState::Completed) && !AssetData.HasState(EAssetState::Skipped)
1193   Записывает в bDeletionSuccessful значение DeleteAsset(AssetData)
1196 Объявляет — FActorData ActorData(DirectLink::InvalidId);
1197 Если (ActorDataList.RemoveAndCopyValue(ElementId, ActorData))
1199   Записывает в bHasSomethingToDelete значение ActorData.HasState(EAssetState::Completed) && !ActorData.HasState(EAssetState::Skipped)
1200   Записывает в bDeletionSuccessful значение DeleteComponent(ActorData)
1203 Вызывает ensure(bDeletionSuccessful || !bHasSomethingToDelete)
1205 Объявляет — TSharedPtr<IDatasmithElement> ElementPtr;
1207 Возвращает bDeletionSuccessful && Elements.RemoveAndCopyValue(ElementId, ElementPtr) ? EActionResult::Succeeded : EActionResult::Failed
```

<a id="sym-242521"></a>

## DatasmithRuntime::FSceneImporter::DeleteAsset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1210 · function

```
bool DatasmithRuntime::FSceneImporter::DeleteAsset(FAssetData & AssetData)
```

AST · строки 1210–1279

```
1212 Объявляет — FString AssetPrefixedName;
1214 Объявляет — const FSceneGraphId ElementId = AssetData.ElementId;
1215 Объявляет — const EDataType DataType(AssetData.Type);
1217 Если (DataType == EDataType::Texture)
1219   Записывает в AssetPrefixedName значение TexturePrefix + Elements[ElementId]->GetName()
1221 Иначе
1221   Если (DataType == EDataType::Material || DataType == EDataType::PbrMaterial)
1224     Объявляет — FTextureCallback TextureCallback;
1225     Записывает в TextureCallback значение [this, ElementId](const FString& TextureNamePrefixed, int32 PropertyIndex)->void { this->RemoveFromReferencer(this->AssetElementMapping.Find(TextureNamePrefixed),ElementId); }
1230     Объявляет — TSharedPtr< IDatasmithElement >& Element = Elements[ AssetData.ElementId ];
1232     Если ( Element->IsA( EDatasmithElementType::UEPbrMaterial ) )
1234       Вызывает ProcessMaterialElement(static_cast<IDatasmithUEPbrMaterialElement*>(Element.Get()), TextureCallback)
1236     Иначе
1236       Если ( Element->IsA( EDatasmithElementType::MaterialInstance ) )
1238         Вызывает ProcessMaterialElement(StaticCastSharedPtr<IDatasmithMaterialInstanceElement>(Element), TextureCallback)
1241     Записывает в AssetPrefixedName значение MaterialPrefix + Element->GetName()
1243   Иначе
1243     Если (DataType == EDataType::Mesh)
1246       Объявляет — TSharedPtr< IDatasmithMeshElement > MeshElement = StaticCastSharedPtr< IDatasmithMeshElement >(Elements[ElementId]);
1248       Цикл — for (int32 Index = 0; Index < MeshElement->GetMaterialSlotCount(); Index++)
1250         Если (const IDatasmithMaterialIDElement* MaterialIDElement = MeshElement->GetMaterialSlotAt(Index).Get())
1252           Объявляет — const FString MaterialPathName(MaterialIDElement->GetName());
1254           Если (!MaterialPathName.StartsWith(TEXT("/")))
1256             Вызывает RemoveFromReferencer(AssetElementMapping.Find(MaterialPrefix + MaterialPathName), ElementId)
1261       Записывает в AssetPrefixedName значение MeshPrefix + MeshElement->GetName()
1264 Вызывает ensure(AssetElementMapping.Contains(AssetPrefixedName))
1267 Если (AssetElementMapping[AssetPrefixedName] == AssetData.ElementId)
1269   Вызывает AssetElementMapping.Remove(AssetPrefixedName)
1272 Если (UObject* Asset = AssetData.Object.Get())
1274   Вызывает AssetData.Object.Reset()
1275   Вызывает FAssetRegistry::UnregisterAssetData(Asset, SceneKey, AssetData.ElementId)
1278 Возвращает true
```

<a id="sym-242522"></a>

## DatasmithRuntime::FSceneImporter::DeleteAsset::__anon51cacc500f02

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1226 · function

```
void DatasmithRuntime::FSceneImporter::DeleteAsset::__anon51cacc500f02(const FString& TextureNamePrefixed, int32 PropertyIndex)
```

Лямбда AST · строки 1226–1228

```
1225 Захват лямбды — [this, ElementId]
1227 Вызывает this->RemoveFromReferencer(this->AssetElementMapping.Find(TextureNamePrefixed),ElementId)
```

<a id="sym-242523"></a>

## DatasmithRuntime::FSceneImporter::ProcessMetdata

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1281 · function

```
void DatasmithRuntime::FSceneImporter::ProcessMetdata(const TSharedPtr<IDatasmithMetaDataElement> & MetadataElement)
```

AST · строки 1281–1329

```
1284 Если (MetadataElement && MetadataElement->GetPropertiesCount() > 0)
1286   Объявляет — const TSharedPtr< IDatasmithElement >& AssociatedElement = MetadataElement->GetAssociatedElement();
1287   Объявляет — const FSceneGraphId AssociatedId = AssociatedElement ? AssociatedElement->GetNodeId() : DirectLink::InvalidId;
1289   Если (Elements.Contains(AssociatedId))
1291     Если (AssetDataList.Contains(AssociatedId))
1293       Записывает в AssetDataList[AssociatedId].MetadataId значение MetadataElement->GetNodeId()
1295     Иначе
1295       Если (ActorDataList.Contains(AssociatedId))
1297         Объявляет — FActorData& ActorData = ActorDataList[AssociatedId];
1299         Записывает в ActorData.MetadataId значение MetadataElement->GetNodeId()
1303         Если (ActorData.HasState(EAssetState::Completed))
1305           Объявляет — FActionTaskFunction ApplyMetadataFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { if (USceneComponent* SceneComponent = Cast<USceneComponent>(Object)) { this->ApplyMetadata(Referencer.GetId(), SceneComponent); return EActionResult::Succeeded; } return EActionResult::Failed; };
1316           Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { ApplyMetadataFunc, ActorData.ElementId, { EDataType::Metadata, ActorData.MetadataId, 0 } })
1317           Обновляет TasksToComplete операцией |= с EWorkerTask::ComponentFinalize
1321     Вызывает Elements.Add(MetadataElement->GetNodeId(), MetadataElement)
1323   Иначе
1323     Если (AssociatedElement == SceneElement)
1325       Вызывает Elements.Add(MetadataElement->GetNodeId(), MetadataElement)
1326       Вызывает ApplyMetadata(MetadataElement->GetNodeId(), RootComponent.Get())
```

<a id="sym-242524"></a>

## DatasmithRuntime::FSceneImporter::ProcessMetdata::__anon51cacc501002

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1306 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMetdata::__anon51cacc501002(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 1306–1314

```
1305 Захват лямбды — [this]
1307 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
1309   Вызывает this->ApplyMetadata(Referencer.GetId(), SceneComponent)
1310   Возвращает EActionResult::Succeeded
1313 Возвращает EActionResult::Failed
```

<a id="sym-242525"></a>

## DatasmithRuntime::FSceneImporter::ApplyMetadata

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1332 · function

```
void DatasmithRuntime::FSceneImporter::ApplyMetadata(FSceneGraphId MetadataId,UObject * Object)
```

AST · строки 1332–1373

```
1334 Если ( !Object || !Object->GetClass()->ImplementsInterface( UInterface_AssetUserData::StaticClass() ) || MetadataId == DirectLink::InvalidId)
1336   Завершает вызов без значения
1339 Если (IDatasmithMetaDataElement* MetadataElement = static_cast<IDatasmithMetaDataElement*>(Elements[MetadataId].Get()))
1341   Если (IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Object))
1343     Объявляет — UDatasmithAssetUserData* DatasmithUserData = AssetUserData->GetAssetUserData< UDatasmithAssetUserData >();
1345     Если ( !DatasmithUserData )
1347       Записывает в DatasmithUserData значение NewObject<UDatasmithAssetUserData>( Object, NAME_None, RF_Public | RF_Transactional )
1348       Вызывает AssetUserData->AddAssetUserData( DatasmithUserData )
1351     Объявляет — UDatasmithAssetUserData::FMetaDataContainer MetaData;
1353     Объявляет — const int32 PropertiesCount = MetadataElement->GetPropertiesCount();
1354     Вызывает MetaData.Reserve( PropertiesCount + 1 )
1357     Вызывает MetaData.Add( UDatasmithAssetUserData::UniqueIdMetaDataKey, MetadataElement->GetAssociatedElement()->GetName() )
1360     Цикл — for ( int32 PropertyIndex = 0; PropertyIndex < PropertiesCount; ++PropertyIndex )
1362       Объявляет — const TSharedPtr<IDatasmithKeyValueProperty>& Property = MetadataElement->GetProperty( PropertyIndex );
1363       Вызывает MetaData.Add( Property->GetName(), Property->GetValue() )
1365       Вызывает DependencyList.Add(Property->GetNodeId(), { EDataType::Metadata, MetadataId, 0xffff })
1368     Вызывает MetaData.KeySort(FNameLexicalLess())
1370     Записывает в DatasmithUserData->MetaData значение MoveTemp( MetaData )
```

<a id="sym-242526"></a>

## DatasmithRuntime::FSceneImporter::RemoveFromReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.cpp, строка 1375 · function

```
void DatasmithRuntime::FSceneImporter::RemoveFromReferencer(FSceneGraphId * AssetIdPtr,FSceneGraphId ReferencerId)
```

AST · строки 1375–1390

```
1377 Если (AssetIdPtr)
1379   Объявляет — TArray<FReferencer>& Referencers = AssetDataList[*AssetIdPtr].Referencers;
1381   Цикл — for (int32 Index = 0; Index < Referencers.Num(); ++Index)
1383     Если (Referencers[Index].ElementId == ReferencerId)
1385       Вызывает Referencers.RemoveAt(Index, EAllowShrinking::No)
1386       Завершает вызов без значения
```

<a id="sym-242527"></a>

## DatasmithRuntime::Timer::Timer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 47 · prototype

```
DatasmithRuntime::Timer::Timer(double InTimeOrigin,const char * InText)
```

[Разбор связанной реализации](symbols-0243.md#sym-242485)

<a id="sym-242528"></a>

## DatasmithRuntime::Timer::~Timer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 48 · prototype

```
DatasmithRuntime::Timer::~Timer()
```

[Разбор связанной реализации](symbols-0243.md#sym-242486)

<a id="sym-242529"></a>

## DatasmithRuntime::CaseSensitive_KeyFuncs::GetSetKey

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 63 · function

```
const FString & DatasmithRuntime::CaseSensitive_KeyFuncs::GetSetKey(const TPair<FString,FSceneGraphId> & Element)
```

Границы Ctags · строки 63–63

```
63 Возвращает Element.Key
```

<a id="sym-242530"></a>

## DatasmithRuntime::CaseSensitive_KeyFuncs::GetKeyHash

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 64 · function

```
uint32 DatasmithRuntime::CaseSensitive_KeyFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает GetTypeHash(Key)
```

<a id="sym-242531"></a>

## DatasmithRuntime::CaseSensitive_KeyFuncs::Matches

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 65 · function

```
bool DatasmithRuntime::CaseSensitive_KeyFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-242532"></a>

## DatasmithRuntime::ENUM_CLASS_FLAGS

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 101 · prototype

```
DatasmithRuntime::ENUM_CLASS_FLAGS(EWorkerTask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-242533"></a>

## DatasmithRuntime::ENUM_CLASS_FLAGS

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 114 · prototype

```
DatasmithRuntime::ENUM_CLASS_FLAGS(EAssetState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-242534"></a>

## DatasmithRuntime::FReferencer::FReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 139 · function

```
DatasmithRuntime::FReferencer::FReferencer(EDataType InType,FSceneGraphId InIndex,uint16 InSlot)
```

AST · строки 139–144

```
140 Инициализирует — : Type( uint8(InType) ) , ElementId( uint32(InIndex) ) , Slot( InSlot )
143 Пустое тело функции.
```

<a id="sym-242535"></a>

## DatasmithRuntime::FReferencer::FReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 146 · function

```
DatasmithRuntime::FReferencer::FReferencer(EDataType InType,FSceneGraphId InIndex)
```

AST · строки 146–151

```
147 Инициализирует — : Type( uint8(InType) ) , ElementId( uint32(InIndex) ) , Slot( 0 )
150 Пустое тело функции.
```

<a id="sym-242536"></a>

## DatasmithRuntime::FReferencer::FReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 153 · function

```
DatasmithRuntime::FReferencer::FReferencer(FSceneGraphId InIndex)
```

AST · строки 153–158

```
154 Инициализирует — : Type( 0 ) , ElementId( uint32(InIndex) ) , Slot( 0 )
157 Пустое тело функции.
```

<a id="sym-242537"></a>

## DatasmithRuntime::FReferencer::FReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 160 · function

```
DatasmithRuntime::FReferencer::FReferencer()
```

AST · строки 160–165

```
161 Инициализирует — : Type( 0 ) , ElementId( 0 ) , Slot( 0 )
164 Пустое тело функции.
```

<a id="sym-242538"></a>

## DatasmithRuntime::FReferencer::GetType

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 167 · function

```
EDataType DatasmithRuntime::FReferencer::GetType() const
```

Возвращает результат EDataType с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает EDataType(Type)
```

<a id="sym-242539"></a>

## DatasmithRuntime::FReferencer::GetId

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 168 · function

```
FSceneGraphId DatasmithRuntime::FReferencer::GetId() const
```

AST · строки 168–168

```
168 Возвращает (FSceneGraphId)ElementId
```

<a id="sym-242540"></a>

## DatasmithRuntime::operator ==

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 171 · function

```
bool DatasmithRuntime::operator ==(const FReferencer & Lhs,const FReferencer & Rhs)
```

AST · строки 171–174

```
173 Возвращает Lhs.ElementId == Rhs.ElementId && Lhs.Slot == Rhs.Slot
```

<a id="sym-242541"></a>

## DatasmithRuntime::FBaseData::FBaseData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 201 · function

```
DatasmithRuntime::FBaseData::FBaseData(FSceneGraphId InElementId,EDataType InType=EDataType::None)
```

AST · строки 201–207

```
202 Инициализирует — : ElementId(InElementId) , MetadataId(DirectLink::InvalidId) , Type(InType)
206 Вызывает DataState.store(EAssetState::Unknown)
```

<a id="sym-242542"></a>

## DatasmithRuntime::FBaseData::FBaseData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 209 · function

```
DatasmithRuntime::FBaseData::FBaseData(const FBaseData & Other)
```

AST · строки 209–217

```
211 Записывает в ElementId значение Other.ElementId
212 Записывает в MetadataId значение Other.MetadataId
213 Записывает в Type значение Other.Type
214 Записывает в Object значение Other.Object
215 Вызывает DataState.store(Other.DataState.load())
216 Записывает в Referencers значение Other.Referencers
```

<a id="sym-242543"></a>

## DatasmithRuntime::FBaseData::operator =

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 220 · prototype

```
FBaseData & DatasmithRuntime::FBaseData::operator =(const FBaseData & Other)
```

Явное объявление · строки 220–220

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-242544"></a>

## DatasmithRuntime::FBaseData::HasState

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 222 · function

```
bool DatasmithRuntime::FBaseData::HasState(EAssetState Value) const
```

AST · строки 222–225

```
224 Возвращает !!(DataState & Value)
```

<a id="sym-242545"></a>

## DatasmithRuntime::FBaseData::AddState

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 227 · function

```
void DatasmithRuntime::FBaseData::AddState(EAssetState Value)
```

Передаёт управление DataState.store с аргументами DataState | Value. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает DataState.store(DataState | Value)
```

<a id="sym-242546"></a>

## DatasmithRuntime::FBaseData::ClearState

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 232 · function

```
void DatasmithRuntime::FBaseData::ClearState(EAssetState Value)
```

Передаёт управление DataState.store с аргументами DataState & ~Value. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает DataState.store(DataState & ~Value)
```

<a id="sym-242547"></a>

## DatasmithRuntime::FBaseData::SetState

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 237 · function

```
void DatasmithRuntime::FBaseData::SetState(EAssetState Value)
```

Передаёт управление DataState.store с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает DataState.store(Value)
```

<a id="sym-242548"></a>

## DatasmithRuntime::FBaseData::GetObject

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 243 · function

```
T * DatasmithRuntime::FBaseData::GetObject() const
```

AST · строки 243–246

```
245 Возвращает Cast< T >(Object.Get())
```

<a id="sym-242549"></a>

## DatasmithRuntime::FAssetData::FAssetData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 263 · function

```
DatasmithRuntime::FAssetData::FAssetData(FSceneGraphId InElementId,EDataType InType=EDataType::None)
```

AST · строки 263–267

```
264 Инициализирует — : FBaseData(InElementId, InType) , Requirements(-1)
266 Пустое тело функции.
```

<a id="sym-242550"></a>

## DatasmithRuntime::FAssetData::FAssetData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 270 · prototype

```
DatasmithRuntime::FAssetData::FAssetData(const FAssetData &)
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242551"></a>

## DatasmithRuntime::FAssetData::operator =

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 272 · function

```
FAssetData & DatasmithRuntime::FAssetData::operator =(const FAssetData & Source)
```

Границы Ctags · строки 272–284

```
274 Записывает в ElementId значение Source.ElementId
275 Записывает в Type значение Source.Type
276 Записывает в Object значение Source.Object
277 Вызывает DataState.store(Source.DataState.load())
278 Записывает в Referencers значение Source.Referencers
280 Записывает в Requirements значение Source.Requirements
281 Записывает в Hash значение Source.Hash
283 Возвращает *this
```

<a id="sym-242552"></a>

## DatasmithRuntime::FActorData::FActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 306 · function

```
DatasmithRuntime::FActorData::FActorData(FSceneGraphId InElementId)
```

AST · строки 306–311

```
307 Инициализирует — : FBaseData(InElementId, EDataType::Actor) , ParentId(DirectLink::InvalidId) , AssetId(INDEX_NONE)
310 Пустое тело функции.
```

<a id="sym-242553"></a>

## DatasmithRuntime::FActorData::FActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 313 · function

```
DatasmithRuntime::FActorData::FActorData(FSceneGraphId InElementId,FSceneGraphId InParentID)
```

AST · строки 313–318

```
314 Инициализирует — : FBaseData(InElementId, EDataType::Actor) , ParentId(InParentID) , AssetId(INDEX_NONE)
317 Пустое тело функции.
```

<a id="sym-242554"></a>

## DatasmithRuntime::FActorData::FActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 321 · prototype

```
DatasmithRuntime::FActorData::FActorData(const FActorData &)
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242555"></a>

## DatasmithRuntime::FActorData::operator =

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 323 · function

```
FActorData & DatasmithRuntime::FActorData::operator =(const FActorData & Source)
```

Границы Ctags · строки 323–337

```
325 Записывает в ElementId значение Source.ElementId
326 Записывает в Type значение Source.Type
327 Записывает в Object значение Source.Object
328 Вызывает DataState.store(Source.DataState.load())
329 Записывает в Referencers значение Source.Referencers
331 Записывает в ParentId значение Source.ParentId
332 Записывает в RelativeTransform значение Source.RelativeTransform
333 Записывает в WorldTransform значение Source.WorldTransform
334 Записывает в AssetId значение Source.AssetId
336 Возвращает *this
```

<a id="sym-242556"></a>

## DatasmithRuntime::FTextureData::FTextureData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 359 · function

```
DatasmithRuntime::FTextureData::FTextureData()
```

AST · строки 359–370

```
360 Инициализирует — : PixelFormat(EPixelFormat::PF_Unknown) , Width(0) , Height(0) , Pitch(0) , BytesPerPixel(0) , Region(0,0,0,0,0,0) , ImageData(nullptr) , Brightness(-FLT_MAX) , TextureMultiplier(-FLT_MAX)
369 Пустое тело функции.
```

<a id="sym-242557"></a>

## DatasmithRuntime::FActionTask::~FActionTask

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 389 · function

```
DatasmithRuntime::FActionTask::~FActionTask()
```

AST · строки 389–391

```
390 Пустое тело функции.
```

<a id="sym-242558"></a>

## DatasmithRuntime::FActionTask::FActionTask

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 393 · function

```
DatasmithRuntime::FActionTask::FActionTask()
```

AST · строки 393–396

```
394 Инициализирует — : ElementId(DirectLink::InvalidId)
395 Пустое тело функции.
```

<a id="sym-242559"></a>

## DatasmithRuntime::FActionTask::FActionTask

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 398 · function

```
DatasmithRuntime::FActionTask::FActionTask(FActionTaskFunction && Function,const FReferencer & InReferencer)
```

AST · строки 398–403

```
399 Инициализирует — : ElementId(DirectLink::InvalidId) , Referencer(InReferencer) , ActionFunc(MoveTemp(Function))
402 Пустое тело функции.
```

<a id="sym-242560"></a>

## DatasmithRuntime::FActionTask::FActionTask

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 405 · function

```
DatasmithRuntime::FActionTask::FActionTask(const FActionTaskFunction & Function,const FReferencer & InReferencer)
```

AST · строки 405–410

```
406 Инициализирует — : ElementId(DirectLink::InvalidId) , Referencer(InReferencer) , ActionFunc(Function)
409 Пустое тело функции.
```

<a id="sym-242561"></a>

## DatasmithRuntime::FActionTask::FActionTask

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 412 · function

```
DatasmithRuntime::FActionTask::FActionTask(FActionTaskFunction && Function,FSceneGraphId InElementId,const FReferencer & InReferencer)
```

AST · строки 412–417

```
413 Инициализирует — : ElementId(InElementId) , Referencer(InReferencer) , ActionFunc(MoveTemp(Function))
416 Пустое тело функции.
```

<a id="sym-242562"></a>

## DatasmithRuntime::FActionTask::FActionTask

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 419 · function

```
DatasmithRuntime::FActionTask::FActionTask(const FActionTaskFunction & Function,FSceneGraphId InElementId,const FReferencer & InReferencer)
```

AST · строки 419–424

```
420 Инициализирует — : ElementId(InElementId) , Referencer(InReferencer) , ActionFunc(Function)
423 Пустое тело функции.
```

<a id="sym-242563"></a>

## DatasmithRuntime::FActionTask::GetElementId

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 426 · function

```
FSceneGraphId DatasmithRuntime::FActionTask::GetElementId() const
```

AST · строки 426–426

```
426 Возвращает ElementId
```

<a id="sym-242564"></a>

## DatasmithRuntime::FActionTask::GetReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 428 · function

```
const FReferencer & DatasmithRuntime::FActionTask::GetReferencer() const
```

Границы Ctags · строки 428–428

```
428 Возвращает Referencer
```

<a id="sym-242565"></a>

## DatasmithRuntime::FActionTask::Execute

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 430 · function

```
EActionResult::Type DatasmithRuntime::FActionTask::Execute(FBaseData & ElementData)
```

AST · строки 430–433

```
432 Возвращает ElementData.HasState(EAssetState::Completed) ? ActionFunc(ElementData.GetObject<>(), Referencer) : EActionResult::Retry
```

<a id="sym-242566"></a>

## DatasmithRuntime::FSceneImporter::FSceneImporter

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 475 · prototype

```
DatasmithRuntime::FSceneImporter::FSceneImporter(ADatasmithRuntimeActor * InDatasmithRuntimeActor)
```

[Разбор связанной реализации](symbols-0243.md#sym-242488)

<a id="sym-242567"></a>

## DatasmithRuntime::FSceneImporter::~FSceneImporter

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 477 · prototype

```
DatasmithRuntime::FSceneImporter::~FSceneImporter()
```

[Разбор связанной реализации](symbols-0243.md#sym-242489)

<a id="sym-242568"></a>

## DatasmithRuntime::FSceneImporter::StartImport

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 484 · prototype

```
void DatasmithRuntime::FSceneImporter::StartImport(TSharedRef<IDatasmithScene> InSceneElement,const FDatasmithRuntimeImportOptions & Options)
```

[Разбор связанной реализации](symbols-0243.md#sym-242492)

Комментарий исходника

```
Start the import process of a scene
@param InSceneElement: Datasmith scene to import
@param Options: Options to use for the import process
```

<a id="sym-242569"></a>

## DatasmithRuntime::FSceneImporter::Reset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 487 · prototype

```
void DatasmithRuntime::FSceneImporter::Reset(bool bIsNewScene)
```

[Разбор связанной реализации](symbols-0243.md#sym-242503)

Комментарий исходника

```
Abort the on going import process then delete all created assets and actors
```

<a id="sym-242570"></a>

## DatasmithRuntime::FSceneImporter::GetElementFromName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 490 · function

```
TSharedPtr<IDatasmithElement> DatasmithRuntime::FSceneImporter::GetElementFromName(const FString & PrefixedName)
```

AST · строки 490–500

```
492 Объявляет — FSceneGraphId* ElementIdPtr = AssetElementMapping.Find(PrefixedName);
494 Если (ElementIdPtr && Elements.Contains(*ElementIdPtr) )
496   Возвращает Elements[*ElementIdPtr]
499 Возвращает {}
```

<a id="sym-242571"></a>

## DatasmithRuntime::FSceneImporter::IncrementalUpdate

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 503 · prototype

```
bool DatasmithRuntime::FSceneImporter::IncrementalUpdate(TSharedRef<IDatasmithScene> InSceneElement,FUpdateContext & UpdateContext)
```

[Разбор связанной реализации](symbols-0243.md#sym-242504)

Комментарий исходника

```
Start the incremental update of the elements contained in the given context
```

<a id="sym-242572"></a>

## DatasmithRuntime::FSceneImporter::SetTranslator

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 505 · function

```
void DatasmithRuntime::FSceneImporter::SetTranslator(const TSharedPtr<IDatasmithTranslator> & InTranslator)
```

Выполняет присваивание Translator из InTranslator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 505–505

```
505 Записывает в Translator значение InTranslator
```

<a id="sym-242573"></a>

## DatasmithRuntime::FSceneImporter::Tick

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 509 · prototype

```
void DatasmithRuntime::FSceneImporter::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0243.md#sym-242500)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-242574"></a>

## DatasmithRuntime::FSceneImporter::IsTickable

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 510 · function

```
bool DatasmithRuntime::FSceneImporter::IsTickable() const
```

AST · строки 510–510

```
510 Возвращает RootComponent.IsValid() && TasksToComplete != EWorkerTask::NoTask
```

<a id="sym-242575"></a>

## DatasmithRuntime::FSceneImporter::GetStatId

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 511 · prototype

```
TStatId DatasmithRuntime::FSceneImporter::GetStatId() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242490)

<a id="sym-242576"></a>

## DatasmithRuntime::FSceneImporter::DeleteData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 517 · prototype

```
bool DatasmithRuntime::FSceneImporter::DeleteData()
```

[Разбор связанной реализации](symbols-0243.md#sym-242196)

Комментарий исходника

```
Delete all the assets and components created during the previous import process
```

<a id="sym-242577"></a>

## DatasmithRuntime::FSceneImporter::DeleteElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 520 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::DeleteElement(FSceneGraphId ElementId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242520)

Комментарий исходника

```
Delete the asset or component associated with the Datasmith element associated with the ElementId
```

<a id="sym-242578"></a>

## DatasmithRuntime::FSceneImporter::DeleteComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 523 · prototype

```
bool DatasmithRuntime::FSceneImporter::DeleteComponent(FActorData & ActorData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242195)

Комментарий исходника

```
Delete the component created from the given FActorData
```

<a id="sym-242579"></a>

## DatasmithRuntime::FSceneImporter::DeleteAsset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 526 · prototype

```
bool DatasmithRuntime::FSceneImporter::DeleteAsset(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242521)

Комментарий исходника

```
Delete the asset created from the given FAssetData
```

<a id="sym-242580"></a>

## DatasmithRuntime::FSceneImporter::RemoveFromReferencer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 529 · prototype

```
void DatasmithRuntime::FSceneImporter::RemoveFromReferencer(FSceneGraphId * AssetIdPtr,FSceneGraphId ReferencerId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242526)

Комментарий исходника

```
Remove given referencer from the list of referencers of the asset
```

<a id="sym-242581"></a>

## DatasmithRuntime::FSceneImporter::CollectSceneData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 535 · prototype

```
void DatasmithRuntime::FSceneImporter::CollectSceneData()
```

[Разбор связанной реализации](symbols-0243.md#sym-242494)

Комментарий исходника

```
Creates the FAssetData and FActorData required to import the associated Datasmith scene
This is the first task  after StartImport has been called
```

<a id="sym-242582"></a>

## DatasmithRuntime::FSceneImporter::SetupTasks

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 538 · prototype

```
void DatasmithRuntime::FSceneImporter::SetupTasks()
```

[Разбор связанной реализации](symbols-0243.md#sym-242499)

Комментарий исходника

```
Sets up all counters and data required to proceed with a full import or an incremental update
```

<a id="sym-242583"></a>

## DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 540 · prototype

```
void DatasmithRuntime::FSceneImporter::PrepareIncrementalUpdate(FUpdateContext & UpdateContext)
```

[Разбор связанной реализации](symbols-0243.md#sym-242517)

<a id="sym-242584"></a>

## DatasmithRuntime::FSceneImporter::IncrementalAdditions

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 542 · prototype

```
void DatasmithRuntime::FSceneImporter::IncrementalAdditions(TArray<TSharedPtr<IDatasmithElement>> & Additions,TArray<TSharedPtr<IDatasmithElement>> & Updates)
```

[Разбор связанной реализации](symbols-0243.md#sym-242515)

<a id="sym-242585"></a>

## DatasmithRuntime::FSceneImporter::IncrementalModifications

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 544 · prototype

```
void DatasmithRuntime::FSceneImporter::IncrementalModifications(TArray<TSharedPtr<IDatasmithElement>> & Modifications)
```

[Разбор связанной реализации](symbols-0243.md#sym-242505)

<a id="sym-242586"></a>

## DatasmithRuntime::FSceneImporter::IncrementalDeletions

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 546 · prototype

```
void DatasmithRuntime::FSceneImporter::IncrementalDeletions(TArray<DirectLink::FSceneGraphId> & Deletions)
```

[Разбор связанной реализации](symbols-0243.md#sym-242509)

<a id="sym-242587"></a>

## DatasmithRuntime::FSceneImporter::AddAsset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 549 · prototype

```
void DatasmithRuntime::FSceneImporter::AddAsset(TSharedPtr<IDatasmithElement> && ElementPtr,const FString & Prefix,EDataType InType=EDataType::None)
```

[Разбор связанной реализации](symbols-0243.md#sym-242493)

Комментарий исходника

```
Add an FAssetData object associated with the element's id to the map
```

<a id="sym-242588"></a>

## DatasmithRuntime::FSceneImporter::ParseScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 557 · prototype

```
void DatasmithRuntime::FSceneImporter::ParseScene(const TSharedPtr<IDatasmithActorElement> & ActorElement,FSceneGraphId ParentId,FParsingCallback Callback)
```

[Разбор связанной реализации](symbols-0243.md#sym-242491)

Комментарий исходника

```
Recursive helper method to visit the children of an Datasmith actor element
@param ActorElement: Datasmith actor element to visit
@param ParentId: Identifier of the incoming actor's parent
@param Callback: function called on incoming actor
```

<a id="sym-242589"></a>

## DatasmithRuntime::FSceneImporter::ProcessActorElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 560 · prototype

```
void DatasmithRuntime::FSceneImporter::ProcessActorElement(const TSharedPtr<IDatasmithActorElement> & ActorElement,FSceneGraphId ParentId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242194)

Комментарий исходника

```
Add and populate the FActorData created for the incoming Datasmith actor element
```

<a id="sym-242590"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 563 · prototype

```
bool DatasmithRuntime::FSceneImporter::ProcessMeshActorData(FActorData & ActorData,IDatasmithMeshActorElement * MeshActorElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242469)

Комментарий исходника

```
Populate the FActorData created for the incoming Datasmith mesh actor element
```

<a id="sym-242591"></a>

## DatasmithRuntime::FSceneImporter::ProcessLightActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 566 · prototype

```
bool DatasmithRuntime::FSceneImporter::ProcessLightActorData(FActorData & ActorData,IDatasmithLightActorElement * LightActorElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242402)

Комментарий исходника

```
Populate the FActorData created for the incoming Datasmith light actor element
```

<a id="sym-242592"></a>

## DatasmithRuntime::FSceneImporter::ProcessCameraActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 569 · prototype

```
bool DatasmithRuntime::FSceneImporter::ProcessCameraActorData(FActorData & ActorData,IDatasmithCameraActorElement * CameraActorElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242198)

Комментарий исходника

```
Populate the FActorData created for the incoming Datasmith camera actor element
```

<a id="sym-242593"></a>

## DatasmithRuntime::FSceneImporter::ProcessMeshData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 575 · prototype

```
bool DatasmithRuntime::FSceneImporter::ProcessMeshData(FAssetData & MeshData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242465)

Комментарий исходника

```
Populate the FAssetData based on the associated Datasmith mesh element
@note: A static mesh is created at this stage to be used in the asynchronous build process
```

<a id="sym-242594"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterialData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 578 · prototype

```
void DatasmithRuntime::FSceneImporter::ProcessMaterialData(FAssetData & MaterialData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242447)

Комментарий исходника

```
Populate the FAssetData based on the associated Datasmith material element
```

<a id="sym-242595"></a>

## DatasmithRuntime::FSceneImporter::ProcessMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 581 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessMaterial(FSceneGraphId MaterialId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242451)

Комментарий исходника

```
Create the FAssetData based on the associated Datasmith material element
```

<a id="sym-242596"></a>

## DatasmithRuntime::FSceneImporter::CreateActorComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 584 · prototype

```
void DatasmithRuntime::FSceneImporter::CreateActorComponent(FActorData & ActorData,const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242200)

Комментарий исходника

```
Add and populate the FActorData created for the incoming Datasmith actor element
```

<a id="sym-242597"></a>

## DatasmithRuntime::FSceneImporter::ProcessTextureData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 587 · prototype

```
void DatasmithRuntime::FSceneImporter::ProcessTextureData(FSceneGraphId TextureId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242625)

Комментарий исходника

```
Add and populate a FTextureData associated with the incoming Datasmith texture element
```

<a id="sym-242598"></a>

## DatasmithRuntime::FSceneImporter::CreateStaticMesh

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 590 · prototype

```
bool DatasmithRuntime::FSceneImporter::CreateStaticMesh(FSceneGraphId ElementId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242472)

Комментарий исходника

```
Asynchronous build of a static mesh
```

<a id="sym-242599"></a>

## DatasmithRuntime::FSceneImporter::FillStaticMeshMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 593 · prototype

```
void DatasmithRuntime::FSceneImporter::FillStaticMeshMaterials(FAssetData & MeshData,TArray<FMeshDescription> & MeshDescriptions)
```

[Разбор связанной реализации](symbols-0243.md#sym-242481)

Комментарий исходника

```
Update StaticMaterials array based on mesh description and mesh element
```

<a id="sym-242600"></a>

## DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 596 · prototype

```
void DatasmithRuntime::FSceneImporter::UpdateStaticMeshMaterials(FAssetData & MeshData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242478)

Комментарий исходника

```
Update StaticMaterials array based on mesh description and mesh element
```

<a id="sym-242601"></a>

## DatasmithRuntime::FSceneImporter::CreateMeshComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 599 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateMeshComponent(FSceneGraphId ActorId,UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0243.md#sym-242475)

Комментарий исходника

```
Create and add a static mesh component to the root component
```

<a id="sym-242602"></a>

## DatasmithRuntime::FSceneImporter::AssignMaterial

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 602 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::AssignMaterial(const FReferencer & Referencer,UMaterialInstanceDynamic * Material)
```

[Разбор связанной реализации](symbols-0243.md#sym-242477)

Комментарий исходника

```
Assign the given material to the object associated to the referencer, static mesh or static mesh component
```

<a id="sym-242603"></a>

## DatasmithRuntime::FSceneImporter::LoadTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 605 · prototype

```
bool DatasmithRuntime::FSceneImporter::LoadTexture(FSceneGraphId ElementId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242623)

Комментарий исходника

```
Asynchronous load of the image or IES file required to build a texture
```

<a id="sym-242604"></a>

## DatasmithRuntime::FSceneImporter::CreateTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 608 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateTexture(FSceneGraphId ElementId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242618)

Комментарий исходника

```
Create the UTexture object associated with the given element identifier
```

<a id="sym-242605"></a>

## DatasmithRuntime::FSceneImporter::AssignTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 611 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::AssignTexture(const FReferencer & Referencer,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0243.md#sym-242453)

Комментарий исходника

```
Assign the given 2D texture to the object associated to the referencer, a material
```

<a id="sym-242606"></a>

## DatasmithRuntime::FSceneImporter::AssignProfileTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 614 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::AssignProfileTexture(const FReferencer & Referencer,UTextureLightProfile * TextureProfile)
```

[Разбор связанной реализации](symbols-0243.md#sym-242405)

Комментарий исходника

```
Assign the given IES texture to the object associated to the referencer, a light component
```

<a id="sym-242607"></a>

## DatasmithRuntime::FSceneImporter::CreateLightComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 617 · prototype

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateLightComponent(FSceneGraphId ActorId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242406)

Комментарий исходника

```
Create and add a light component to the root component based on the type of the identified Datasmith element
```

<a id="sym-242608"></a>

## DatasmithRuntime::FSceneImporter::FinalizeComponent

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 619 · prototype

```
void DatasmithRuntime::FSceneImporter::FinalizeComponent(FActorData & ActorData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242202)

<a id="sym-242609"></a>

## DatasmithRuntime::FSceneImporter::ProcessDependency

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 622 · prototype

```
void DatasmithRuntime::FSceneImporter::ProcessDependency(const TSharedPtr<IDatasmithElement> & Element)
```

[Разбор связанной реализации](symbols-0243.md#sym-242511)

Комментарий исходника

```
Calls when an element on which an asset or actor depends on has changed
```

<a id="sym-242610"></a>

## DatasmithRuntime::FSceneImporter::AddToQueue

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 625 · function

```
void DatasmithRuntime::FSceneImporter::AddToQueue(int32 WhichQueue,FActionTask && ActionTask)
```

AST · строки 625–635

```
627 Операция — ++QueuedTaskCount
628 Объявляет — const FSceneGraphId ElementId = ActionTask.GetElementId();
629 Если (ElementId != DirectLink::InvalidId)
631   Объявляет — TArray<FReferencer>& Referencers = AssetDataList.Contains(ElementId) ? AssetDataList[ElementId].Referencers : ActorDataList[ElementId].Referencers;
632   Вызывает Referencers.AddUnique(ActionTask.GetReferencer())
634 Вызывает ActionQueues[WhichQueue].Enqueue(MoveTemp(ActionTask))
```

<a id="sym-242611"></a>

## DatasmithRuntime::FSceneImporter::ProcessQueue

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 638 · function

```
void DatasmithRuntime::FSceneImporter::ProcessQueue(int32 Which,double EndTime,EWorkerTask TaskCompleted=EWorkerTask::NoTask,EWorkerTask TaskFollowing=EWorkerTask::NoTask)
```

AST · строки 638–654

```
640 Объявляет — FActionTask ActionTask;
641 Цикл с условием — while (FPlatformTime::Seconds() < EndTime)
643   Если (!ActionQueues[Which].Dequeue(ActionTask))
645     Обновляет TasksToComplete операцией &= с ~TaskCompleted
646     Обновляет TasksToComplete операцией |= с TaskFollowing
648     Выходит из ближайшего цикла или switch — break;
651   Вызывает ensure(DirectLink::InvalidId == ActionTask.GetElementId())
652   Вызывает ActionTask.Execute(FAssetData::EmptyAsset)
```

<a id="sym-242612"></a>

## DatasmithRuntime::FSceneImporter::FindOrAddActorData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 656 · prototype

```
FActorData & DatasmithRuntime::FSceneImporter::FindOrAddActorData(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242199)

<a id="sym-242613"></a>

## DatasmithRuntime::FSceneImporter::ProcessMetdata

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 659 · prototype

```
void DatasmithRuntime::FSceneImporter::ProcessMetdata(const TSharedPtr<IDatasmithMetaDataElement> & MetadataElement)
```

[Разбор связанной реализации](symbols-0243.md#sym-242523)

Комментарий исходника

```
Add metadata to the tracking system if it applies to any tracked asset or actor or the scene
```

<a id="sym-242614"></a>

## DatasmithRuntime::FSceneImporter::ApplyMetadata

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/SceneImporter.h, строка 662 · prototype

```
void DatasmithRuntime::FSceneImporter::ApplyMetadata(FSceneGraphId MetadataId,UObject * Object)
```

[Разбор связанной реализации](symbols-0243.md#sym-242525)

Комментарий исходника

```
Apply metadata to input object if applicable
```

<a id="sym-242615"></a>

## DatasmithRuntime::GetTextureDataForIes

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 27 · function

```
bool DatasmithRuntime::GetTextureDataForIes(const TCHAR * Filename,FTextureData & TextureData)
```

AST · строки 27–58

```
29 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DatasmithRuntime::GetTextureDataForIes)
31 Объявляет — TArray<uint8> Buffer;
32 Если (!(FFileHelper::LoadFileToArray(Buffer, Filename) && Buffer.Num() > 0))
34   Возвращает false
38 Объявляет — FIESConverter IESConverter(Buffer.GetData(), Buffer.Num());
40 Если (IESConverter.IsValid())
42   Записывает в TextureData.Width значение IESConverter.GetWidth()
43   Записывает в TextureData.Height значение IESConverter.GetHeight()
44   Записывает в TextureData.Brightness значение IESConverter.GetBrightness()
45   Записывает в TextureData.BytesPerPixel значение 8
46   Записывает в TextureData.Pitch значение TextureData.Width * TextureData.BytesPerPixel
47   Записывает в TextureData.TextureMultiplier значение IESConverter.GetMultiplier()
49   Объявляет — const TArray<uint8>& RAWData = IESConverter.GetRawData();
51   Записывает в TextureData.ImageData значение (uint8*)FMemory::Malloc(RAWData.Num() * sizeof(uint8), 0x20)
52   Вызывает FMemory::Memcpy(TextureData.ImageData, RAWData.GetData(), RAWData.Num() * sizeof(uint8))
54   Возвращает true
57 Возвращает false
```

<a id="sym-242616"></a>

## DatasmithRuntime::CreateImageTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 60 · function

```
UTexture2D * DatasmithRuntime::CreateImageTexture(UTexture2D * Texture2D,FTextureData & TextureData,IDatasmithTextureElement * TextureElement,FDataCleanupFunc & DataCleanupFunc)
```

AST · строки 60–111

```
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CreateImageTexture)
64 Если (Texture2D == nullptr)
66   Записывает в Texture2D значение UTexture2D::CreateTransient(TextureData.Width, TextureData.Height, TextureData.PixelFormat)
67   Если (!Texture2D)
69     Возвращает nullptr
72   Объявляет — FString TextureName = FString::Printf(TEXT("T_%s_%d"), TextureElement->GetName(), TextureElement->GetNodeId());
73   Ветка препроцессора — #ifdef ASSET_DEBUG
74     Объявляет — UPackage* Package = CreatePackage(*FPaths::Combine( TEXT("/Game/Runtime/Textures"), TextureName));
75     Вызывает RenameObject(Texture2D, *TextureName, Package)
76     Вызывает Texture2D->SetFlags(RF_Public)
77     Ветка препроцессора — #else
78       Вызывает RenameObject(Texture2D, *TextureName)
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
83   Объявляет — FAssetImportInfo Info;
84   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(TextureElement->GetFile()))
85   Записывает в Texture2D->AssetImportData->SourceData значение MoveTemp(Info)
87   Объявляет — const float RGBCurve = TextureElement->GetRGBCurve();
88   Если (FMath::IsNearlyEqual(RGBCurve, 1.0f) == false && RGBCurve > 0.f)
90     Записывает в Texture2D->AdjustRGBCurve значение RGBCurve
94 Записывает в Texture2D->SRGB значение TextureElement->GetSRGB() == EDatasmithColorSpace::sRGB
97 Записывает в Texture2D->CompressionSettings значение TextureCompressionSettings::TC_VectorDisplacementmap
100 Вызывает Texture2D->UpdateResource()
103 Если (TextureData.ImageData != nullptr)
105   Записывает в TextureData.Region значение FUpdateTextureRegion2D(0, 0, 0, 0, TextureData.Width, TextureData.Height)
107   Вызывает Texture2D->UpdateTextureRegions(0, 1, &TextureData.Region, TextureData.Pitch, TextureData.BytesPerPixel, TextureData.ImageData, DataCleanupFunc )
110 Возвращает Texture2D
```

<a id="sym-242617"></a>

## DatasmithRuntime::CreateIESTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 113 · function

```
UTextureLightProfile * DatasmithRuntime::CreateIESTexture(UTextureLightProfile * Texture,FTextureData & TextureData,IDatasmithTextureElement * TextureElement,FDataCleanupFunc & DataCleanupFunc)
```

AST · строки 113–178

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CreateIESTexture)
117 Если (Texture == nullptr)
119   Записывает в Texture значение NewObject<UTextureLightProfile>()
120   Если (!Texture)
122     Возвращает nullptr
125   Объявляет — FString TextureName = FString::Printf(TEXT("T_%s_%d"), TextureElement->GetName(), TextureElement->GetNodeId());
126   Записывает в TextureName значение FDatasmithUtils::SanitizeObjectName(TextureName)
127   Ветка препроцессора — #ifdef ASSET_DEBUG
128     Объявляет — UPackage* Package = CreatePackage(*FPaths::Combine( TEXT("/Game/Runtime/Textures"), TextureName));
129     Вызывает RenameObject(Texture, *TextureName, Package)
130     Вызывает Texture->SetFlags(RF_Public)
131     Ветка препроцессора — #else
132       Вызывает RenameObject(Texture, *TextureName)
137 Вызывает ensure(TextureData.ImageData)
139 Ветка препроцессора — #if WITH_EDITORONLY_DATA
140   Объявляет — FAssetImportInfo Info;
141   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(TextureElement->GetFile()))
142   Записывает в Texture->AssetImportData->SourceData значение MoveTemp(Info)
145 Ветка препроцессора — #if WITH_EDITOR
146   Вызывает Texture->Source.Init( TextureData.Width, TextureData.Height, /*NumSlices=*/ 1, 1, TSF_RGBA16F, TextureData.ImageData )
155   Вызывает DataCleanupFunc(nullptr, nullptr)
158 Записывает в Texture->LODGroup значение TEXTUREGROUP_IESLightProfile
159 Записывает в Texture->AddressX значение TA_Clamp
160 Записывает в Texture->AddressY значение TA_Clamp
161 Записывает в Texture->CompressionSettings значение TC_HDR
162 Ветка препроцессора — #if WITH_EDITORONLY_DATA
163   Записывает в Texture->MipGenSettings значение TMGS_NoMipmaps
165 Записывает в Texture->Brightness значение TextureData.Brightness
166 Записывает в Texture->TextureMultiplier значение TextureData.TextureMultiplier
169 Вызывает Texture->UpdateResource()
171 Ветка препроцессора — #if !WITH_EDITOR
172   Записывает в TextureData.Region значение FUpdateTextureRegion2D(0, 0, 0, 0, TextureData.Width, TextureData.Height)
174   Вызывает Texture->UpdateTextureRegions(0, 1, &TextureData.Region, TextureData.Pitch, TextureData.BytesPerPixel, TextureData.ImageData, DataCleanupFunc )
177 Возвращает Texture
```

<a id="sym-242618"></a>

## DatasmithRuntime::FSceneImporter::CreateTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 180 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::CreateTexture(FSceneGraphId ElementId)
```

AST · строки 180–259

```
182 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::CreateTexture)
184 Объявляет — FAssetData& AssetData = AssetDataList[ElementId];
185 Объявляет — FTextureData& TextureData = TextureDataList[ElementId];
187 Объявляет — IDatasmithTextureElement* TextureElement = static_cast<IDatasmithTextureElement*>(Elements[ AssetData.ElementId ].Get());
190 Если (TextureData.Width == 0 || TextureData.Height == 0 || TextureData.ImageData == nullptr)
192   Если (UObject* THelper = AssetData.GetObject<>())
194     Вызывает FAssetRegistry::UnregisteredAssetsData(THelper, SceneKey, [](FAssetData& AssetData) -> void { AssetData.AddState(EAssetState::Completed); AssetData.Object.Reset(); })
201   Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "Failed to create texture %ls", TextureElement->GetName())
203   Возвращает EActionResult::Failed
206 Объявляет — FDataCleanupFunc DataCleanupFunc;
207 Записывает в DataCleanupFunc значение [this, ElementId](uint8* SrcData, const FUpdateTextureRegion2D* Regions) -> void { FTextureData& TextureData = this->TextureDataList[ElementId]; FMemory::Free(TextureData.ImageData); TextureData.ImageData = nullptr; }
215 Объявляет — UObject* THelper = FAssetRegistry::FindObjectFromHash(AssetData.Hash);
216 Вызывает ensure(THelper)
218 Объявляет — UTexture* Texture = nullptr;
220 Если (TextureElement->GetTextureMode() == EDatasmithTextureMode::Ies)
222   Записывает в Texture значение CreateIESTexture(AssetData.GetObject<UTextureLightProfile>(), TextureData, TextureElement, DataCleanupFunc)
224 Иначе
226   Записывает в Texture значение CreateImageTexture(AssetData.GetObject<UTexture2D>(), TextureData, TextureElement, DataCleanupFunc)
229 Если (Texture)
232   Вызывает ApplyMetadata(AssetData.MetadataId, Texture)
234   Объявляет — uint32 TextureHash = GetTypeHash(TextureElement->CalculateElementHash(true), EDataType::Texture);
236   Вызывает FAssetRegistry::UnregisteredAssetsData(THelper, SceneKey, [this, &Texture, TextureHash](FAssetData& AssetData) -> void { AssetData.Object = Texture; AssetData.Hash = TextureHash; FAssetRegistry::RegisterAssetData(Texture, this->SceneKey, AssetData); })
243   Вызывает FAssetRegistry::SetObjectCompletion(Texture, true)
245 Иначе
247   Вызывает FAssetRegistry::UnregisteredAssetsData(THelper, SceneKey, [this](FAssetData& AssetData) -> void { AssetData.AddState(EAssetState::Completed); AssetData.Object.Reset(); })
253   Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "Failed to create texture %ls", TextureElement->GetName())
256 Вызывает ActionCounter.Increment()
258 Возвращает Texture ? EActionResult::Succeeded : EActionResult::Failed
```

<a id="sym-242619"></a>

## DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130102

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 195 · function

```
void DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130102(FAssetData& AssetData)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — []
196 Вызывает AssetData.AddState(EAssetState::Completed)
197 Вызывает AssetData.Object.Reset()
```

<a id="sym-242620"></a>

## DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130202

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 208 · function

```
void DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130202(uint8* SrcData, const FUpdateTextureRegion2D* Regions)
```

Лямбда AST · строки 208–213

```
207 Захват лямбды — [this, ElementId]
209 Объявляет — FTextureData& TextureData = this->TextureDataList[ElementId];
211 Вызывает FMemory::Free(TextureData.ImageData)
212 Записывает в TextureData.ImageData значение nullptr
```

<a id="sym-242621"></a>

## DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130302

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 237 · function

```
void DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130302(FAssetData& AssetData)
```

Лямбда AST · строки 237–241

```
236 Захват лямбды — [this, &Texture, TextureHash]
238 Записывает в AssetData.Object значение Texture
239 Записывает в AssetData.Hash значение TextureHash
240 Вызывает FAssetRegistry::RegisterAssetData(Texture, this->SceneKey, AssetData)
```

<a id="sym-242622"></a>

## DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130402

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 248 · function

```
void DatasmithRuntime::FSceneImporter::CreateTexture::__anon2f1b5d130402(FAssetData& AssetData)
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — [this]
249 Вызывает AssetData.AddState(EAssetState::Completed)
250 Вызывает AssetData.Object.Reset()
```

<a id="sym-242623"></a>

## DatasmithRuntime::FSceneImporter::LoadTexture

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 261 · function

```
bool DatasmithRuntime::FSceneImporter::LoadTexture(FSceneGraphId ElementId)
```

AST · строки 261–334

```
263 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::LoadTexture)
265 Объявляет — FTextureData& TextureData = TextureDataList[ElementId];
267 Объявляет — IDatasmithTextureElement* TextureElement = static_cast<IDatasmithTextureElement*>(Elements[ ElementId ].Get());
270 Если (!FPaths::FileExists(TextureElement->GetFile()) && FPaths::DirectoryExists(SceneElement->GetResourcePath()))
272   Вызывает TextureElement->SetFile( *FPaths::Combine(SceneElement->GetResourcePath(), TextureElement->GetFile()) )
275 Объявляет — bool bSuccessfulLoad = false;
276 Объявляет — FString TextureName(TextureElement->GetName());
278 Если (TextureElement->GetTextureMode() == EDatasmithTextureMode::Ies)
280   Записывает в bSuccessfulLoad значение GetTextureDataForIes(TextureElement->GetFile(), TextureData)
282 Иначе
284   Объявляет — const bool bCreateNormal = ( TextureElement->GetTextureMode() == EDatasmithTextureMode::Bump );
285   Записывает в bSuccessfulLoad значение GetTextureDataFromFile(TextureElement->GetFile(), EDSResizeTextureMode::NearestPowerOfTwo, GMaxTextureDimensions, bCreateNormal, TextureData)
287   Если (!bSuccessfulLoad)
289     Объявляет — EDatasmithTextureFormat TextureFormat;
290     Объявляет — uint32 ByteCount;
292     Объявляет — const uint8* Bytes = TextureElement->GetData(ByteCount, TextureFormat);
294     Если (Bytes != nullptr && ByteCount > 0)
296       Объявляет — TArray<uint8> ByteArray;
297       Вызывает ByteArray.SetNumUninitialized(ByteCount)
298       Вызывает FPlatformMemory::Memcpy(ByteArray.GetData(), Bytes, ByteCount)
300       Записывает в bSuccessfulLoad значение GetTextureDataFromBuffer(ByteArray, TextureFormat, EDSResizeTextureMode::NearestPowerOfTwo, GMaxTextureDimensions, bCreateNormal, TextureData)
306 Если (!bSuccessfulLoad)
308   Если (TextureData.ImageData)
310     Вызывает FMemory::Free(TextureData.ImageData)
313   Записывает в TextureData.Width значение 0
314   Записывает в TextureData.Height значение 0
315   Записывает в TextureData.ImageData значение nullptr
317   Вызывает UE_LOGF(LogDatasmithRuntime, Warning, "Cannot load image file %ls for texture %ls", TextureElement->GetFile(), TextureElement->GetLabel())
319 Иначе
321   Обновляет TasksToComplete операцией |= с EWorkerTask::TextureAssign
324 Объявляет — FActionTaskFunction CreateTaskFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { return this->CreateTexture(Referencer.GetId()); };
329 Вызывает AddToQueue(EQueueTask::NonAsyncQueue, { CreateTaskFunc, {EDataType::Texture, ElementId, 0 } })
331 Вызывает ActionCounter.Increment()
333 Возвращает true
```

<a id="sym-242624"></a>

## DatasmithRuntime::FSceneImporter::LoadTexture::__anon2f1b5d130502

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 325 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::LoadTexture::__anon2f1b5d130502(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [this]
326 Возвращает this->CreateTexture(Referencer.GetId())
```

<a id="sym-242625"></a>

## DatasmithRuntime::FSceneImporter::ProcessTextureData

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 336 · function

```
void DatasmithRuntime::FSceneImporter::ProcessTextureData(FSceneGraphId TextureId)
```

AST с фрагментами · строки 336–423

```
338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneImporter::ProcessTextureData)
340 Объявляет — FAssetData& AssetData = AssetDataList[TextureId];
343 Если (AssetData.HasState(EAssetState::PendingDelete))
345   Вызывает UE_LOGF(LogDatasmithRuntime, Error, "A texture marked for deletion is actually used by the scene")
346   Завершает вызов без значения
349 Если (AssetData.HasState(EAssetState::Processed))
351   Завершает вызов без значения
354 Объявляет — IDatasmithTextureElement* TextureElement = static_cast<IDatasmithTextureElement*>(Elements[ TextureId ].Get());
356 Объявляет — uint32 TextureHash = GetTypeHash(TextureElement->CalculateElementHash(true), EDataType::Texture);
358 Если (UObject* Asset = FAssetRegistry::FindObjectFromHash(TextureHash))
360   Вызывает AssetData.SetState(EAssetState::Processed)
362   Записывает в AssetData.Hash значение TextureHash
363   Записывает в AssetData.Object значение TWeakObjectPtr<UObject>(Asset)
364   Вызывает FAssetRegistry::RegisterAssetData(Asset, SceneKey, AssetData)
366   Завершает вызов без значения
370 Записывает в AssetData.Hash значение HashCombine(SceneKey, TextureHash)
372 Если (UObject* Asset = FAssetRegistry::FindObjectFromHash(AssetData.Hash))
374   Вызывает AssetData.SetState(EAssetState::Processed)
376   Записывает в AssetData.Object значение TWeakObjectPtr<UObject>(Asset)
378   Вызывает FAssetRegistry::RegisterAssetData(Asset, SceneKey, AssetData)
380   Завершает вызов без значения
383 Объявляет — FActionTaskFunction LoadTaskFunc = [this](UObject* Object, const FReferencer& Referencer) -> EActionResult::Type { OnGoingTasks.Emplace( Async( #if WITH_EDITOR EAsyncExecution::LargeThreadPool, #else EAsyncExecution::ThreadPool, #endif [this, ElementId = Referencer.GetId()]()->bool { return this->LoadTexture(ElementId); }, [this]()->void { this->ActionCounter.Increment(); } )); return EActionResult::Succeeded; };
405 Если (!TextureDataList.Contains(TextureId))
407   Вызывает TextureDataList.Add(TextureId)
410 Вызывает AddToQueue(EQueueTask::TextureQueue, { LoadTaskFunc, {EDataType::Texture, TextureId, 0 } })
411 Обновляет TasksToComplete операцией |= с EWorkerTask::TextureLoad
414 Объявляет — UDatasmithRuntimeTHelper* TextureHelper = NewObject< UDatasmithRuntimeTHelper >();
416 Записывает в AssetData.Object значение TWeakObjectPtr<UObject>(TextureHelper)
418 Вызывает AssetData.SetState(EAssetState::Processed)
420 Вызывает FAssetRegistry::RegisterAssetData(TextureHelper, SceneKey, AssetData)
422 Вызывает TextureElementSet.Add(TextureId)
```

<a id="sym-242626"></a>

## DatasmithRuntime::FSceneImporter::ProcessTextureData::__anon2f1b5d130602

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 384 · function

```
EActionResult::Type DatasmithRuntime::FSceneImporter::ProcessTextureData::__anon2f1b5d130602(UObject* Object, const FReferencer& Referencer)
```

Лямбда AST с фрагментами · строки 384–402

```
383 Захват лямбды — [this]
385 Фрагмент с неоднозначным синтаксисом — OnGoingTasks.Emplace( Async(
386 Ветка препроцессора — #if WITH_EDITOR
387   Операция — EAsyncExecution::LargeThreadPool, #else EAsyncExecution::ThreadPool, #endif [this, ElementId = Referencer.GetId()]()->bool { return this->LoadTexture(ElementId); }, [this]()->void { this->ActionCounter.Increment(); }
401   Возвращает EActionResult::Succeeded
```

<a id="sym-242627"></a>

## DatasmithRuntime::FSceneImporter::ProcessTextureData::__anon2f1b5d130602::__anon2f1b5d130702

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 392 · function

```
bool DatasmithRuntime::FSceneImporter::ProcessTextureData::__anon2f1b5d130602::__anon2f1b5d130702()
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [this, ElementId = Referencer.GetId()]
393 Возвращает this->LoadTexture(ElementId)
```

<a id="sym-242628"></a>

## DatasmithRuntime::FSceneImporter::ProcessTextureData::__anon2f1b5d130602::__anon2f1b5d130802

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Private/TextureImporter.cpp, строка 396 · function

```
void DatasmithRuntime::FSceneImporter::ProcessTextureData::__anon2f1b5d130602::__anon2f1b5d130802()
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this]
397 Вызывает this->ActionCounter.Increment()
```

<a id="sym-242629"></a>

## DatasmithRuntime::FTranslationJob::FTranslationJob

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 47 · function

```
DatasmithRuntime::FTranslationJob::FTranslationJob(ADatasmithRuntimeActor * InActor,const FString & InFilePath)
```

AST · строки 47–51

```
48 Инициализирует — : RuntimeActor(InActor) , FilePath(InFilePath)
50 Пустое тело функции.
```

<a id="sym-242630"></a>

## DatasmithRuntime::FTranslationJob::FTranslationJob

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 53 · function

```
DatasmithRuntime::FTranslationJob::FTranslationJob()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-242631"></a>

## DatasmithRuntime::FTranslationJob::Execute

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 57 · prototype

```
bool DatasmithRuntime::FTranslationJob::Execute()
```

[Разбор связанной реализации](symbols-0243.md#sym-242233)

<a id="sym-242632"></a>

## DatasmithRuntime::FTranslationThread::FTranslationThread

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 67 · function

```
DatasmithRuntime::FTranslationThread::FTranslationThread()
```

AST · строки 67–69

```
68 Инициализирует — : bKeepRunning(false)
69 Пустое тело функции.
```

<a id="sym-242633"></a>

## DatasmithRuntime::FTranslationThread::~FTranslationThread

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 71 · prototype

```
DatasmithRuntime::FTranslationThread::~FTranslationThread()
```

[Разбор связанной реализации](symbols-0243.md#sym-242235)

<a id="sym-242634"></a>

## DatasmithRuntime::FTranslationThread::Run

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 73 · prototype

```
void DatasmithRuntime::FTranslationThread::Run()
```

[Разбор связанной реализации](symbols-0243.md#sym-242234)

<a id="sym-242635"></a>

## DatasmithRuntime::FTranslationThread::AddJob

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 75 · function

```
void DatasmithRuntime::FTranslationThread::AddJob(FTranslationJob && Job)
```

AST · строки 75–78

```
77 Вызывает JobQueue.Enqueue(MoveTemp(Job))
```

<a id="sym-242636"></a>

## ADatasmithRuntimeActor::ADatasmithRuntimeActor

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 144 · prototype

```
ADatasmithRuntimeActor::ADatasmithRuntimeActor()
```

[Разбор связанной реализации](symbols-0243.md#sym-242212)

<a id="sym-242637"></a>

## ADatasmithRuntimeActor::BeginPlay

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 147 · prototype

```
void ADatasmithRuntimeActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0243.md#sym-242214)

Комментарий исходника

```
AActor overrides
```

<a id="sym-242638"></a>

## ADatasmithRuntimeActor::EndPlay

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 148 · prototype

```
void ADatasmithRuntimeActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0243.md#sym-242215)

<a id="sym-242639"></a>

## ADatasmithRuntimeActor::Tick

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 149 · prototype

```
void ADatasmithRuntimeActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0243.md#sym-242213)

<a id="sym-242640"></a>

## ADatasmithRuntimeActor::OnOpenDelta

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 153 · prototype

```
void ADatasmithRuntimeActor::OnOpenDelta()
```

[Разбор связанной реализации](symbols-0243.md#sym-242216)

Комментарий исходника

```
ISceneChangeListener interface
```

<a id="sym-242641"></a>

## ADatasmithRuntimeActor::OnNewScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 154 · prototype

```
void ADatasmithRuntimeActor::OnNewScene(const DirectLink::FSceneIdentifier & SceneId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242217)

<a id="sym-242642"></a>

## ADatasmithRuntimeActor::OnAddElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 155 · prototype

```
void ADatasmithRuntimeActor::OnAddElement(DirectLink::FSceneGraphId ElementId,TSharedPtr<IDatasmithElement> Element)
```

[Разбор связанной реализации](symbols-0243.md#sym-242218)

<a id="sym-242643"></a>

## ADatasmithRuntimeActor::OnChangedElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 156 · prototype

```
void ADatasmithRuntimeActor::OnChangedElement(DirectLink::FSceneGraphId ElementId,TSharedPtr<IDatasmithElement> Element)
```

[Разбор связанной реализации](symbols-0243.md#sym-242220)

<a id="sym-242644"></a>

## ADatasmithRuntimeActor::OnRemovedElement

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 157 · prototype

```
void ADatasmithRuntimeActor::OnRemovedElement(DirectLink::FSceneGraphId ElementId)
```

[Разбор связанной реализации](symbols-0243.md#sym-242219)

<a id="sym-242645"></a>

## ADatasmithRuntimeActor::OnCloseDelta

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 158 · prototype

```
void ADatasmithRuntimeActor::OnCloseDelta()
```

[Разбор связанной реализации](symbols-0243.md#sym-242227)

<a id="sym-242646"></a>

## ADatasmithRuntimeActor::IsConnected

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 162 · prototype

```
bool ADatasmithRuntimeActor::IsConnected()
```

[Разбор связанной реализации](symbols-0243.md#sym-242221)

<a id="sym-242647"></a>

## ADatasmithRuntimeActor::GetDestinationName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 165 · function

```
FString ADatasmithRuntimeActor::GetDestinationName()
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает GetName()
```

<a id="sym-242648"></a>

## ADatasmithRuntimeActor::GetSourceName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 168 · prototype

```
FString ADatasmithRuntimeActor::GetSourceName()
```

[Разбор связанной реализации](symbols-0243.md#sym-242222)

<a id="sym-242649"></a>

## ADatasmithRuntimeActor::OpenConnectionWithIndex

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 171 · prototype

```
bool ADatasmithRuntimeActor::OpenConnectionWithIndex(int32 SourceIndex)
```

[Разбор связанной реализации](symbols-0243.md#sym-242223)

<a id="sym-242650"></a>

## ADatasmithRuntimeActor::CloseConnection

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 174 · prototype

```
void ADatasmithRuntimeActor::CloseConnection()
```

[Разбор связанной реализации](symbols-0243.md#sym-242226)

<a id="sym-242651"></a>

## ADatasmithRuntimeActor::GetSourceIndex

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 177 · prototype

```
int32 ADatasmithRuntimeActor::GetSourceIndex()
```

[Разбор связанной реализации](symbols-0243.md#sym-242224)

<a id="sym-242652"></a>

## ADatasmithRuntimeActor::IsReceiving

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 195 · function

```
bool ADatasmithRuntimeActor::IsReceiving()
```

AST · строки 195–195

```
195 Возвращает bReceivingStarted
```

<a id="sym-242653"></a>

## ADatasmithRuntimeActor::Reset

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 198 · prototype

```
void ADatasmithRuntimeActor::Reset()
```

[Разбор связанной реализации](symbols-0243.md#sym-242229)

<a id="sym-242654"></a>

## ADatasmithRuntimeActor::LoadFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 201 · prototype

```
bool ADatasmithRuntimeActor::LoadFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0243.md#sym-242231)

<a id="sym-242655"></a>

## ADatasmithRuntimeActor::SetScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 203 · function

```
void ADatasmithRuntimeActor::SetScene(TSharedPtr<IDatasmithScene> InSceneElement)
```

Выполняет присваивание SceneElement из InSceneElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в SceneElement значение InSceneElement
```

<a id="sym-242656"></a>

## ADatasmithRuntimeActor::ApplyNewScene

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 205 · prototype

```
void ADatasmithRuntimeActor::ApplyNewScene()
```

[Разбор связанной реализации](symbols-0243.md#sym-242228)

<a id="sym-242657"></a>

## ADatasmithRuntimeActor::OnImportEnd

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 207 · prototype

```
void ADatasmithRuntimeActor::OnImportEnd()
```

[Разбор связанной реализации](symbols-0243.md#sym-242230)

<a id="sym-242658"></a>

## ADatasmithRuntimeActor::OnShutdownModule

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 209 · prototype

```
void ADatasmithRuntimeActor::OnShutdownModule()
```

[Разбор связанной реализации](symbols-0243.md#sym-242211)

<a id="sym-242659"></a>

## ADatasmithRuntimeActor::OnStartupModule

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntime.h, строка 210 · prototype

```
void ADatasmithRuntimeActor::OnStartupModule()
```

[Разбор связанной реализации](symbols-0243.md#sym-242210)

<a id="sym-242660"></a>

## FDatasmithRuntimeSourceInfo::FDatasmithRuntimeSourceInfo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 25 · function

```
GENERATED_USTRUCT_BODY () FDatasmithRuntimeSourceInfo::FDatasmithRuntimeSourceInfo()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-242661"></a>

## FDatasmithRuntimeSourceInfo::FDatasmithRuntimeSourceInfo

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 29 · function

```
FDatasmithRuntimeSourceInfo::FDatasmithRuntimeSourceInfo(const FString & InName,const FGuid & InHandle)
```

AST · строки 29–33

```
30 Инициализирует — : Name(InName) , SourceHandle(InHandle)
32 Пустое тело функции.
```

<a id="sym-242662"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 41 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FDatasmithRuntimeChangeEvent)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FDatasmithRuntimeChangeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-242663"></a>

## UDirectLinkProxy::UDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 50 · prototype

```
UDirectLinkProxy::UDirectLinkProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242320)

<a id="sym-242664"></a>

## UDirectLinkProxy::~UDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 51 · prototype

```
UDirectLinkProxy::~UDirectLinkProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242321)

<a id="sym-242665"></a>

## UDirectLinkProxy::GetEndPointName

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 54 · prototype

```
FString UDirectLinkProxy::GetEndPointName()
```

[Разбор связанной реализации](symbols-0243.md#sym-242322)

<a id="sym-242666"></a>

## UDirectLinkProxy::GetListOfSources

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 57 · prototype

```
TArray<FDatasmithRuntimeSourceInfo> UDirectLinkProxy::GetListOfSources()
```

[Разбор связанной реализации](symbols-0243.md#sym-242323)

<a id="sym-242667"></a>

## UDatasmithRuntimeLibrary::LoadFile

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 80 · prototype

```
bool UDatasmithRuntimeLibrary::LoadFile(ADatasmithRuntimeActor * DatasmithRuntimeActor,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0243.md#sym-242241)

Комментарий исходника

```
Load a file using the Datasmith translator associated with it
@param DatasmithRuntimeActor	The actor to load the file into
@param FilePath The path to the file to load.
@return	true if an associated translator has been
```

<a id="sym-242668"></a>

## UDatasmithRuntimeLibrary::ResetActor

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 83 · prototype

```
void UDatasmithRuntimeLibrary::ResetActor(ADatasmithRuntimeActor * DatasmithRuntimeActor)
```

[Разбор связанной реализации](symbols-0243.md#sym-242242)

<a id="sym-242669"></a>

## UDatasmithRuntimeLibrary::GetDirectLinkProxy

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 87 · prototype

```
UDirectLinkProxy * UDatasmithRuntimeLibrary::GetDirectLinkProxy()
```

[Разбор связанной реализации](symbols-0243.md#sym-242243)

Комментарий исходника

```
Returns an interface to the DirectLink end point
```

<a id="sym-242670"></a>

## UDatasmithRuntimeLibrary::LoadFileFromExplorer

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeBlueprintLibrary.h, строка 96 · prototype

```
bool UDatasmithRuntimeLibrary::LoadFileFromExplorer(ADatasmithRuntimeActor * DatasmithRuntimeActor,const FString & DefaultPath)
```

[Разбор связанной реализации](symbols-0243.md#sym-242244)

Комментарий исходника

```
Open a file browser to select a file and call LoadFile with the selected file
@param DatasmithRuntimeActor	The actor to load the file into
@param DefaultPath Path to open the file browser in.
@return	true if an associated translator has been
```

<a id="sym-242671"></a>

## IDatasmithRuntimeModuleInterface::Get

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeModule.h, строка 16 · function

```
IDatasmithRuntimeModuleInterface & IDatasmithRuntimeModuleInterface::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::LoadModuleChecked< IDatasmithRuntimeModuleInterface >(DATASMITHLIVEUPDATE_MODULE_NAME)
```

<a id="sym-242672"></a>

## IDatasmithRuntimeModuleInterface::IsAvailable

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/Public/DatasmithRuntimeModule.h, строка 21 · function

```
bool IDatasmithRuntimeModuleInterface::IsAvailable()
```

AST · строки 21–24

```
23 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHLIVEUPDATE_MODULE_NAME)
```

<a id="sym-242673"></a>

## UAnimGraphNode_EvaluationNotifies::UAnimGraphNode_EvaluationNotifies

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 14 · function

```
UAnimGraphNode_EvaluationNotifies::UAnimGraphNode_EvaluationNotifies(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-242674"></a>

## UAnimGraphNode_EvaluationNotifies::GetControllerDescription

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 18 · function

```
FText UAnimGraphNode_EvaluationNotifies::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "EvaluationNotifies", "EvaluationNotifies". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("EvaluationNotifies", "EvaluationNotifies")
```

<a id="sym-242675"></a>

## UAnimGraphNode_EvaluationNotifies::GetTooltipText

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 23 · function

```
FText UAnimGraphNode_EvaluationNotifies::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "EvaluationNotifiesTooltip", "Rotates the root and lower body by the specified angle, while counter rotating the upper body to maintain the forward facing direction.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("EvaluationNotifiesTooltip", "Rotates the root and lower body by the specified angle, while counter rotating the upper body to maintain the forward facing direction.")
```

<a id="sym-242676"></a>

## UAnimGraphNode_EvaluationNotifies::GetNodeTitle

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 28 · function

```
FText UAnimGraphNode_EvaluationNotifies::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetControllerDescription()
```

<a id="sym-242677"></a>

## UAnimGraphNode_EvaluationNotifies::GetNodeTitleColor

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 33 · function

```
FLinearColor UAnimGraphNode_EvaluationNotifies::GetNodeTitleColor() const
```

AST · строки 33–36

```
35 Возвращает FLinearColor(FColor(153.f, 0.f, 0.f))
```

<a id="sym-242678"></a>

## UAnimGraphNode_EvaluationNotifies::CustomizePinData

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 38 · function

```
void UAnimGraphNode_EvaluationNotifies::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

Передаёт управление Super::CustomizePinData с аргументами Pin, SourcePropertyName, ArrayIndex. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
```

<a id="sym-242679"></a>

## UAnimGraphNode_EvaluationNotifies::CustomizeDetails

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 43 · function

```
void UAnimGraphNode_EvaluationNotifies::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 43–47

```
45 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
46 Вызывает Super::CustomizeDetails(DetailBuilder)
```

<a id="sym-242680"></a>

## UAnimGraphNode_EvaluationNotifies::PostEditChangeProperty

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 49 · function

```
void UAnimGraphNode_EvaluationNotifies::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 49–53

```
51 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
52 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-242681"></a>

## UAnimGraphNode_EvaluationNotifies::GetInputLinkAttributes

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 55 · function

```
void UAnimGraphNode_EvaluationNotifies::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::IAnimRootMotionProvider::AttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-242682"></a>

## UAnimGraphNode_EvaluationNotifies::GetOutputLinkAttributes

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 60 · function

```
void UAnimGraphNode_EvaluationNotifies::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::IAnimRootMotionProvider::AttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-242683"></a>

## UAnimGraphNode_EvaluationNotifies::ValidateAnimNodeDuringCompilation

Plugins/Experimental/EvaluationNotifies/Source/Editor/Private/AnimGraph/AnimGraphNode_EvaluationNotifies.cpp, строка 65 · function

```
void UAnimGraphNode_EvaluationNotifies::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-242684"></a>

## UAnimGraphNode_EvaluationNotifies::GetNodeTitle

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 20 · prototype

```
FText UAnimGraphNode_EvaluationNotifies::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242676)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-242685"></a>

## UAnimGraphNode_EvaluationNotifies::GetNodeTitleColor

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 21 · prototype

```
FLinearColor UAnimGraphNode_EvaluationNotifies::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242677)

<a id="sym-242686"></a>

## UAnimGraphNode_EvaluationNotifies::GetTooltipText

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 22 · prototype

```
FText UAnimGraphNode_EvaluationNotifies::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242675)

<a id="sym-242687"></a>

## UAnimGraphNode_EvaluationNotifies::CustomizeDetails

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 23 · prototype

```
void UAnimGraphNode_EvaluationNotifies::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0243.md#sym-242679)

<a id="sym-242688"></a>

## UAnimGraphNode_EvaluationNotifies::PostEditChangeProperty

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 24 · prototype

```
void UAnimGraphNode_EvaluationNotifies::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0243.md#sym-242680)

<a id="sym-242689"></a>

## UAnimGraphNode_EvaluationNotifies::GetInputLinkAttributes

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 25 · prototype

```
void UAnimGraphNode_EvaluationNotifies::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242681)

<a id="sym-242690"></a>

## UAnimGraphNode_EvaluationNotifies::GetOutputLinkAttributes

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 26 · prototype

```
void UAnimGraphNode_EvaluationNotifies::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242682)

<a id="sym-242691"></a>

## UAnimGraphNode_EvaluationNotifies::ValidateAnimNodeDuringCompilation

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 27 · prototype

```
void UAnimGraphNode_EvaluationNotifies::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0243.md#sym-242683)

<a id="sym-242692"></a>

## UAnimGraphNode_EvaluationNotifies::CustomizePinData

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 32 · prototype

```
void UAnimGraphNode_EvaluationNotifies::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242678)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-242693"></a>

## UAnimGraphNode_EvaluationNotifies::GetControllerDescription

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 36 · prototype

```
FText UAnimGraphNode_EvaluationNotifies::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0243.md#sym-242674)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-242694"></a>

## UAnimGraphNode_EvaluationNotifies::GetNode

Plugins/Experimental/EvaluationNotifies/Source/Editor/Public/AnimGraph/AnimGraphNode_EvaluationNotifies.h, строка 37 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_EvaluationNotifies::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 37–37

```
37 Возвращает &Node
```

<a id="sym-242695"></a>

## FEvaluationNotify_AlignmentInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 16 · function

```
void FEvaluationNotify_AlignmentInstance::Start()
```

AST · строки 16–21

```
18 Объявляет — const UNotifyState_AlignmentBase* AlignmentNotify = CastChecked<UNotifyState_AlignmentBase>(AnimNotify);
19 Записывает в AlignBone значение AlignmentNotify->AlignBone
20 Записывает в bFirstFrame значение true
```

<a id="sym-242696"></a>

## UE::UAF::Alignment::SampleCurve

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 27 · function

```
float UE::UAF::Alignment::SampleCurve(float SampleTime,float StartTime,float EndTime,const TArray<float> & CurveData)
```

AST · строки 27–44

```
29 Если (SampleTime <= StartTime)
31   Возвращает 0.0f
33 Если (SampleTime >= EndTime)
35   Возвращает 1.0
39 Объявляет — const int StartFrame = FMath::Clamp(round(StartTime / FrameTime), 0, CurveData.Num()-1);
40 Объявляет — const int EndFrame = FMath::Clamp(round(EndTime / FrameTime), 0, CurveData.Num()-1);
41 Объявляет — const int SampleFrame = FMath::Clamp(round(SampleTime / FrameTime), 0, CurveData.Num()-1);
43 Возвращает (CurveData[SampleFrame] - CurveData[StartFrame])/(CurveData[EndFrame] - CurveData[StartFrame])
```

<a id="sym-242697"></a>

## UE::UAF::Alignment::GetTransformForFrame

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 46 · function

```
void UE::UAF::Alignment::GetTransformForFrame(float Frame,const TArray<FTransform> & Trajectory,FTransform & OutTransform)
```

AST · строки 46–54

```
48 Объявляет — int32 LowerFrame = FMath::Clamp(floor(Frame), 0, Trajectory.Num() -1);
49 Объявляет — int32 UpperFrame = FMath::Min(Trajectory.Num() -1 , LowerFrame + 1);
50 Объявляет — float Alpha = Frame - LowerFrame;
52 Записывает в OutTransform значение Trajectory[LowerFrame]
53 Вызывает OutTransform.BlendWith(Trajectory[UpperFrame], Alpha)
```

<a id="sym-242698"></a>

## FEvaluationNotify_AlignmentInstance::GetWeight

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 58 · function

```
float FEvaluationNotify_AlignmentInstance::GetWeight(float Time,const FAlignmentWarpCurve & WarpCurve) const
```

AST · строки 58–111

```
60 Объявляет — float Weight;
62 Если (WarpCurve.CurveType == EAlignmentWeightCurveType::FromRootMotionTranslation && !AnimTrajectoryData.TranslationCurve.IsEmpty())
64   Объявляет — const float Duration = (RoundedEndTime - StartTime);
65   Объявляет — const float StartCurveSampleTime = FMath::Max(WarpCurve.StartRatio * Duration, ActualStartTime) - ActualStartTime;
66   Возвращает UE::UAF::Alignment::SampleCurve(Time - ActualStartTime, StartCurveSampleTime, WarpCurve.EndRatio * Duration - ActualStartTime, AnimTrajectoryData.TranslationCurve)
68 Иначе
68   Если (WarpCurve.CurveType == EAlignmentWeightCurveType::FromRootMotionRotation && !AnimTrajectoryData.RotationCurve.IsEmpty())
70     Объявляет — const float Duration = (RoundedEndTime - StartTime);
71     Объявляет — const float StartCurveSampleTime = FMath::Max(WarpCurve.StartRatio * Duration, ActualStartTime) - ActualStartTime;
72     Возвращает UE::UAF::Alignment::SampleCurve(Time - ActualStartTime, StartCurveSampleTime, WarpCurve.EndRatio * Duration - ActualStartTime, AnimTrajectoryData.RotationCurve)
74   Иначе
76     Объявляет — const float StartTimeWithRatio = FMath::Max(FMath::Lerp(StartTime, RoundedEndTime, WarpCurve.StartRatio), ActualStartTime);
77     Объявляет — const float EndTimeWithRatio = FMath::Lerp(StartTime, RoundedEndTime, WarpCurve.EndRatio);
79     Если (EndTimeWithRatio<=StartTimeWithRatio)
82       Возвращает 1.0f
85     Объявляет — const float CurrentRelativeTime = FMath::Clamp((Time-StartTimeWithRatio)/(EndTimeWithRatio-StartTimeWithRatio), 0,1);
87     Выбор ветви — switch(WarpCurve.CurveType)
89       Ветка EAlignmentWeightCurveType::EaseIn
90         Записывает в Weight значение CubicEaseIn(CurrentRelativeTime)
91         Выходит из ближайшего цикла или switch — break;
92       Ветка EAlignmentWeightCurveType::EaseOut
93         Записывает в Weight значение CubicEaseOut(CurrentRelativeTime)
94         Выходит из ближайшего цикла или switch — break;
95       Ветка EAlignmentWeightCurveType::EaseInOut
96         Записывает в Weight значение CubicEaseInOut(CurrentRelativeTime)
97         Выходит из ближайшего цикла или switch — break;
98       Ветка EAlignmentWeightCurveType::Instant
99         Записывает в Weight значение 1.f
100         Выходит из ближайшего цикла или switch — break;
101       Ветка EAlignmentWeightCurveType::DoNotWarp
102         Записывает в Weight значение 0.f
103         Выходит из ближайшего цикла или switch — break;
104       Ветка default
105         Записывает в Weight значение CurrentRelativeTime
110 Возвращает Weight
```

<a id="sym-242699"></a>

## FEvaluationNotify_AlignToGroundInstance::End

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 113 · function

```
void FEvaluationNotify_AlignToGroundInstance::End(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData)
```

AST · строки 113–119

```
115 Вызывает FEvaluationNotify_AlignmentInstance::End(TraitInstanceData)
117 Объявляет — const UNotifyState_AlignToGround* AlignToGroundNotify = CastChecked<UNotifyState_AlignToGround>(AnimNotify);
118 Вызывает TraitInstanceData.Instance->SetVariable(AlignToGroundNotify->PlaybackRateOutputVariableReference, 1.0)
```

<a id="sym-242700"></a>

## FEvaluationNotify_AlignToGroundInstance::GetTargetTransform

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 121 · function

```
bool FEvaluationNotify_AlignToGroundInstance::GetTargetTransform(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData,FTransform & Transform)
```

AST · строки 121–200

```
123 Объявляет — const UNotifyState_AlignToGround* AlignToGroundNotify = CastChecked<UNotifyState_AlignToGround>(AnimNotify);
124 Объявляет — const FCollisionShape CollisionShape = FCollisionShape::MakeSphere(AlignToGroundNotify->TraceRadius);
126 Объявляет — FTransform StartTransform = TraitInstanceData.RootBoneTransform;
127 Если (AlignToGroundNotify->bForceStartTransformUpright)
129   Объявляет — FRotator Rotation = StartTransform.GetRotation().Rotator();
130   Записывает в Rotation.Roll значение 0
131   Записывает в Rotation.Pitch значение 0
132   Вызывает StartTransform.SetRotation(Rotation.Quaternion())
135 Объявляет — const float PredictionDelta = FMath::Max(RoundedEndTime - CurrentTime, 0);
136 Объявляет — FTransform PredictedRootMotion = TraitInstanceData.OnExtractRootMotionAttribute.Execute(CurrentTime, PredictionDelta, false);
137 Объявляет — FTransform EndTransform = PredictedRootMotion * StartTransform;
139 Объявляет — const FVector TraceDirectionWS = FVector::UpVector;
140 Объявляет — const FVector TraceStart = EndTransform.GetLocation() + (TraceDirectionWS * AlignToGroundNotify->TraceStartOffset);
141 Объявляет — const FVector TraceEnd = EndTransform.GetLocation() + (AlignToGroundNotify->TraceEndOffset * TraceDirectionWS);
143 Объявляет — FCollisionQueryParams QueryParams;
147 Объявляет — const ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(AlignToGroundNotify->TraceChannel);
149 Если (const UObject* HostObject = TraitInstanceData.HostObject)
151   Объявляет — UWorld* World = HostObject->GetWorld();
152   Вызывает check(World)
154   Объявляет — FHitResult HitResult;
155   Объявляет — const bool bHit = World->SweepSingleByChannel( HitResult, TraceStart, TraceEnd, FQuat::Identity, CollisionChannel, CollisionShape, QueryParams);
158   Вызывает UE_VLOG_CAPSULE(TraitInstanceData.HostObject, "AlignToGround", Display, TraceEnd, (AlignToGroundNotify->TraceStartOffset - AlignToGroundNotify->TraceEndOffset) * 0.5f, AlignToGroundNotify->TraceRadius, FQuat::Identity, FColor::Green, TEXT(""))
166   Если (bHit)
168     Записывает в Transform значение EndTransform
169     Вызывает Transform.SetLocation(HitResult.ImpactPoint + FVector(0,0,AlignToGroundNotify->GroundHeightOffset))
171     Объявляет — static const FBox UnitBox(FVector(-10, -10, -10), FVector(10, 10, 10));
172     Вызывает UE_VLOG_OBOX(TraitInstanceData.HostObject, "AlignToGround", Display, UnitBox, Transform.ToMatrixWithScale(), FColor::Red, TEXT(""))
174     Если (!AlignToGroundNotify->PlaybackRateOutputVariableReference.IsNone())
176       Объявляет — float AnimatedFallDistance = StartTransform.GetTranslation().Z - EndTransform.GetTranslation().Z;
178       Если (AnimatedFallDistance > UE_KINDA_SMALL_NUMBER && PredictionDelta > UE_KINDA_SMALL_NUMBER)
184         Объявляет — float AnimatedFallingAcceleration = 2.0f * AnimatedFallDistance / (PredictionDelta * PredictionDelta);
186         Объявляет — float ActualFallDistance = StartTransform.GetTranslation().Z - HitResult.ImpactPoint.Z;
187         Объявляет — float ModifiedTime = sqrtf(2.0f * ActualFallDistance/AnimatedFallingAcceleration);
189         Объявляет — float PlaybackRate = FMath::Clamp(PredictionDelta / ModifiedTime, AlignToGroundNotify->MinPlaybackRateModifier, AlignToGroundNotify->MaxPlaybackRateModifier);
191         Вызывает TraitInstanceData.Instance->SetVariable(AlignToGroundNotify->PlaybackRateOutputVariableReference, (double)PlaybackRate)
195     Возвращает true
199 Возвращает false
```

<a id="sym-242701"></a>

## GetModelSpaceTransform

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 202 · function

```
FTransform GetModelSpaceTransform(const UE::UAF::FLODPoseStack & Pose,FBoneIndexType SkeletonBoneIndex)
```

AST · строки 202–217

```
204 Объявляет — const TArrayView<const FBoneIndexType> SkeletonToPoseIndexMap = Pose.GetSkeletonBoneIndexToLODBoneIndexMap();
205 Объявляет — const FBoneIndexType PoseIndex = SkeletonToPoseIndexMap[SkeletonBoneIndex];
206 Объявляет — FTransform BoneTransform = Pose.LocalTransforms[PoseIndex];
208 Объявляет — FBoneIndexType ParentSkeletonIndex = Pose.GetSkeletonAsset()->GetReferenceSkeleton().GetParentIndex(SkeletonBoneIndex);
209 Цикл с условием — while(ParentSkeletonIndex != (FBoneIndexType)-1)
211   Объявляет — const FBoneIndexType ParentPoseIndex = SkeletonToPoseIndexMap[ParentSkeletonIndex];
212   Записывает в BoneTransform значение BoneTransform * Pose.LocalTransforms[ParentPoseIndex]
213   Записывает в ParentSkeletonIndex значение Pose.GetSkeletonAsset()->GetReferenceSkeleton().GetParentIndex(ParentSkeletonIndex)
216 Возвращает BoneTransform
```

<a id="sym-242702"></a>

## FEvaluationNotify_AlignmentInstance::GetTargetTransform

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 219 · function

```
bool FEvaluationNotify_AlignmentInstance::GetTargetTransform(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData,FTransform & Transform)
```

AST с фрагментами · строки 219–226

```
221 Объявляет — const UNotifyState_Alignment* AlignmentNotify = CastChecked<UNotifyState_Alignment>(AnimNotify);
223 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return TraitInstanceData.Instance->GetVariable(FAnimNextVariableReference(AlignmentNotify->TransformName), Transform) == EPropertyBagResult::Success;
225 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-242703"></a>

## FEvaluationNotify_AlignmentInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.cpp, строка 228 · function

```
void FEvaluationNotify_AlignmentInstance::Update(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData,UE::UAF::FEvaluationVM & VM)
```

AST с фрагментами · строки 228–520

```
230 Если (bDisabled)
232   Завершает вызов без значения
235 Объявляет — UNotifyState_AlignmentBase* AlignmentNotify = CastChecked<UNotifyState_AlignmentBase>(AnimNotify);
237 Если (const TUniquePtr<UE::UAF::FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<UE::UAF::FKeyframeState>>(UE::UAF::KEYFRAME_STACK_NAME, 0))
239   Если (bFirstFrame)
241     Записывает в bFirstFrame значение false
243     Если (AlignmentNotify->Disable != NAME_None)
245       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TraitInstanceData.Instance->GetVariable(FAnimNextVariableReference(AlignmentNotify->Disable), bDisabled);
247       Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
255     Записывает в ActualStartTime значение CurrentTime
256     Записывает в RoundedEndTime значение ActualStartTime + FMath::CeilToDouble((EndTime - ActualStartTime) / UE::UAF::Alignment::FrameTime) * UE::UAF::Alignment::FrameTime
258     Объявляет — const UE::UAF::FLODPoseStack& Pose = Keyframe->Get()->Pose;
259     Вызывает AlignBone.Initialize(Pose.GetSkeletonAsset())
261     Если (GetTargetTransform(TraitInstanceData, TargetTransform))
263       Объявляет — static const FBox UnitBox(FVector(-10, -10, -10), FVector(10, 10, 10));
264       Вызывает UE_VLOG_OBOX(TraitInstanceData.HostObject, "Alignment", Display, UnitBox, TargetTransform.ToMatrixWithScale(), FColor::Blue, TEXT(""))
267       Объявляет — const float PredictionDelta = RoundedEndTime - CurrentTime;
269       Записывает в TargetTransform значение AlignmentNotify->AlignOffset * TargetTransform
271       Если (AlignBone.HasValidSetup())
276         Объявляет — FTransform PredictedRootMotion = TraitInstanceData.OnExtractRootMotionAttribute.Execute(CurrentTime, PredictionDelta, false);
278         Объявляет — FTransform AlignBoneTransform = GetModelSpaceTransform(Pose, AlignBone.BoneIndex);
279         Записывает в TargetTransform значение PredictedRootMotion * AlignBoneTransform.Inverse() * TargetTransform
282       Если (AlignmentNotify->bForceTargetTransformUpright)
284         Объявляет — FRotator Rotation = TargetTransform.GetRotation().Rotator();
285         Записывает в Rotation.Roll значение 0
286         Записывает в Rotation.Pitch значение 0
287         Вызывает TargetTransform.SetRotation(Rotation.Quaternion())
290       Записывает в StartingRootTransform значение TraitInstanceData.RootBoneTransform
294       Объявляет — int NumFrames = 1 + (RoundedEndTime - ActualStartTime) / UE::UAF::Alignment::FrameTime;
296       Если (NumFrames <= 0)
298         Завершает вызов без значения
301       Вызывает AnimTrajectoryData.Trajectory.SetNum(NumFrames)
302       Вызывает AnimTrajectoryData.TranslationCurve.SetNum(NumFrames)
303       Вызывает AnimTrajectoryData.RotationCurve.SetNum(NumFrames)
305       Объявляет — float SteeringAngleThreshold = FMath::DegreesToRadians(AlignmentNotify->SteeringSettings.AngleThreshold);
307       Объявляет — FTransform PredictedTransform;
308       Объявляет — float PredictionTime = CurrentTime;
310       Записывает в AnimTrajectoryData.Trajectory[0] значение PredictedTransform
311       Обновляет PredictionTime операцией += с UE::UAF::Alignment::FrameTime
312       Записывает в AnimTrajectoryData.TranslationCurve[0] значение 0
314       Цикл — for(int i=1;i<NumFrames; i++)
316         Объявляет — FTransform RootMotionThisFrame = TraitInstanceData.OnExtractRootMotionAttribute.Execute(PredictionTime, UE::UAF::Alignment::FrameTime, false);
318         Записывает в PredictedTransform значение RootMotionThisFrame * PredictedTransform
319         Записывает в AnimTrajectoryData.Trajectory[i] значение PredictedTransform
320         Обновляет PredictionTime операцией += с UE::UAF::Alignment::FrameTime
322         Записывает в AnimTrajectoryData.TranslationCurve[i] значение RootMotionThisFrame.GetTranslation().Length() + AnimTrajectoryData.TranslationCurve[i-1]
323         Записывает в AnimTrajectoryData.RotationCurve[i] значение fabs(RootMotionThisFrame.GetRotation().GetAngle()) + AnimTrajectoryData.RotationCurve[i-1]
327       Если (AnimTrajectoryData.TranslationCurve.Last() > UE_SMALL_NUMBER)
329         Если (AnimTrajectoryData.TranslationCurve.Last() < UE_SMALL_NUMBER)
331           Вызывает AnimTrajectoryData.TranslationCurve.Reset()
333         Иначе
335           Перебор — for(float& Value : AnimTrajectoryData.TranslationCurve)
337             Обновляет Value операцией /= с AnimTrajectoryData.TranslationCurve.Last()
342       Если (AnimTrajectoryData.RotationCurve.Last() > UE_SMALL_NUMBER)
344         Если (AnimTrajectoryData.RotationCurve.Last() < UE_SMALL_NUMBER)
346           Вызывает AnimTrajectoryData.RotationCurve.Reset()
348         Иначе
350           Перебор — for(float& Value : AnimTrajectoryData.RotationCurve)
352             Обновляет Value операцией /= с AnimTrajectoryData.RotationCurve.Last()
357       Объявляет — FVector UnWarpedPreviousPosition;
358       Объявляет — FVector WarpedPreviousPosition;
360       Если (AlignmentNotify->bEnableSteering && AlignmentNotify->SteeringSettings.bEnableSmoothing)
362         Записывает в FilteredSteeringTarget значение FQuat::Identity
363         Вызывает TargetSmoothingState.Reset()
365         Записывает в FilteredSteeringTarget значение UKismetMathLibrary::QuaternionSpringInterp(FilteredSteeringTarget, FQuat::Identity, TargetSmoothingState, AlignmentNotify->SteeringSettings.SmoothStiffness, AlignmentNotify->SteeringSettings.SmoothDamping, TraitInstanceData.DeltaTime, 1, 0, true)
369       Вызывает WarpedTrajectory.SetNum(AnimTrajectoryData.Trajectory.Num())
371       Объявляет — FVector MovementDirection = TraitInstanceData.RootBoneTransform.GetRotation().GetRightVector();
373       Объявляет — FTransform InverseLastFrame = AnimTrajectoryData.Trajectory.Last().Inverse();
375       Цикл — for(int i=0;i<NumFrames; i++)
377         Объявляет — FTransform TransformFromRoot = AnimTrajectoryData.Trajectory[i] * TraitInstanceData.RootBoneTransform;
378         Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
380         Объявляет — FVector OldPosition = TransformFromRoot.GetTranslation();
381         Объявляет — FVector UnWarpedDelta = OldPosition - UnWarpedPreviousPosition;
382         Записывает в UnWarpedPreviousPosition значение OldPosition
384         Объявляет — FVector NewPosition = OldPosition;
386         Если (AlignmentNotify->bSeparateTranslationCurves)
388           Объявляет — float InMovementDirectionWeight = GetWeight(ActualStartTime + UE::UAF::Alignment::FrameTime*i, AlignmentNotify->TranslationWarpingCurve_InMovementDirection);
389           Объявляет — float OutOfMovementDirectionWeight = GetWeight(ActualStartTime + UE::UAF::Alignment::FrameTime*i, AlignmentNotify->TranslationWarpingCurve_OutOfMovementDirection);
391           Объявляет — FVector Delta = TransformFromTarget.GetTranslation() - OldPosition;
392           Объявляет — FVector InMovementDirectionDelta = MovementDirection * Delta.Dot(MovementDirection);
393           Объявляет — FVector OutOfMovementDirectionDelta = Delta - InMovementDirectionDelta;
395           Записывает в NewPosition значение OldPosition + InMovementDirectionDelta * InMovementDirectionWeight + OutOfMovementDirectionDelta * OutOfMovementDirectionWeight
397         Иначе
399           Объявляет — float Weight = GetWeight(ActualStartTime + UE::UAF::Alignment::FrameTime*i, AlignmentNotify->TranslationWarpingCurve);
400           Записывает в NewPosition значение FMath::Lerp(OldPosition, TransformFromTarget.GetTranslation(), Weight)
403         Объявляет — FVector WarpedDelta = NewPosition - WarpedPreviousPosition;
404         Записывает в WarpedPreviousPosition значение NewPosition
406         Вызывает WarpedTrajectory[i].SetTranslation(NewPosition)
407         Вызывает WarpedTrajectory[i].SetRotation(TransformFromRoot.GetRotation())
409         Если (i > 0 && AlignmentNotify->bEnableSteering)
411           Объявляет — FQuat OldRotation = TransformFromRoot.GetRotation();
412           Объявляет — FQuat DirectionChange = FQuat::FindBetweenVectors(FVector(UnWarpedDelta.X, UnWarpedDelta.Y, 0) , FVector(WarpedDelta.X, WarpedDelta.Y, 0));
414           Если (AlignmentNotify->SteeringSettings.bEnableSmoothing)
417             Если (DirectionChange.GetAngle() < SteeringAngleThreshold)
419               Записывает в FilteredSteeringTarget значение UKismetMathLibrary::QuaternionSpringInterp(FilteredSteeringTarget, DirectionChange, TargetSmoothingState, AlignmentNotify->SteeringSettings.SmoothStiffness, AlignmentNotify->SteeringSettings.SmoothDamping, TraitInstanceData.DeltaTime, 1, 0, true)
423             Записывает в DirectionChange значение FilteredSteeringTarget
424             Вызывает WarpedTrajectory[i].SetRotation(OldRotation*DirectionChange)
426           Иначе
428             Если (DirectionChange.GetAngle() < SteeringAngleThreshold)
430               Вызывает WarpedTrajectory[i].SetRotation(OldRotation*DirectionChange)
438       Цикл — for(int i=0;i<NumFrames; i++)
440         Объявляет — float Weight = GetWeight(ActualStartTime + UE::UAF::Alignment::FrameTime*i, AlignmentNotify->RotationWarpingCurve);
442         Объявляет — FQuat OldRotation = WarpedTrajectory[i].GetRotation();
443         Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
445         Вызывает WarpedTrajectory[i].SetRotation(FQuat::Slerp(OldRotation, TransformFromTarget.GetRotation(), Weight))
451   Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
452   Вызывает ensureMsgf(RootMotionProvider, TEXT("Alignment expected a valid root motion delta provider interface."))
454   Если (RootMotionProvider && !WarpedTrajectory.IsEmpty())
456     Объявляет — float Frame = (CurrentTime + TraitInstanceData.DeltaTime - ActualStartTime) / UE::UAF::Alignment::FrameTime;
458     Если (PreviousFrame < WarpedTrajectory.Num() - 1)
460       Объявляет — FTransform WorldTransform;
462       Если (Frame > WarpedTrajectory.Num()-1)
464         Объявляет — float PostAlignmentTime = (Frame - (WarpedTrajectory.Num() - 1)) * UE::UAF::Alignment::FrameTime;
465         Объявляет — FTransform PostAlignmentRootMotion = TraitInstanceData.OnExtractRootMotionAttribute.Execute(RoundedEndTime, PostAlignmentTime, false);
466         Вызывает UE::UAF::Alignment::GetTransformForFrame(Frame, WarpedTrajectory, WorldTransform)
467         Записывает в WorldTransform значение PostAlignmentRootMotion * WarpedTrajectory.Last()
469       Иначе
471         Вызывает UE::UAF::Alignment::GetTransformForFrame(Frame, WarpedTrajectory, WorldTransform)
474       Если (AlignmentNotify->UpdateMode == EAlignmentUpdateMode::World)
476         Вызывает RootMotionProvider->OverrideRootMotion(WorldTransform.GetRelativeTransform(TraitInstanceData.RootBoneTransform), Keyframe->Get()->Attributes)
478       Иначе
480         Объявляет — FTransform PrevTransform;
481         Вызывает UE::UAF::Alignment::GetTransformForFrame(PreviousFrame, WarpedTrajectory, PrevTransform)
482         Вызывает RootMotionProvider->OverrideRootMotion(WorldTransform.GetRelativeTransform(PrevTransform), Keyframe->Get()->Attributes)
486       Объявляет — FTransform PreviousTransform = AnimTrajectoryData.Trajectory[0] * StartingRootTransform;
487       Цикл — for(int i=1;i<AnimTrajectoryData.Trajectory.Num(); i++)
489         Объявляет — FTransform TransformFromRoot = AnimTrajectoryData.Trajectory[i] * StartingRootTransform;
490         Вызывает UE_VLOG_SEGMENT(TraitInstanceData.HostObject, "Alignment", Display, PreviousTransform.GetLocation(), TransformFromRoot.GetLocation(), i%2 == 0 ? FColor::Yellow : FColor::Red, TEXT(""))
491         Записывает в PreviousTransform значение TransformFromRoot
495       Объявляет — FTransform InverseLastFrame = AnimTrajectoryData.Trajectory.Last().Inverse();
496       Записывает в PreviousTransform значение AnimTrajectoryData.Trajectory[0] * InverseLastFrame * TargetTransform
497       Цикл — for(int i=1;i<AnimTrajectoryData.Trajectory.Num(); i++)
499         Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
500         Вызывает UE_VLOG_SEGMENT(TraitInstanceData.HostObject, "Alignment", Display, PreviousTransform.GetLocation(), TransformFromTarget.GetLocation(), i%2 == 0 ? FColor::Yellow : FColor::Red, TEXT(""))
501         Записывает в PreviousTransform значение TransformFromTarget
505       Цикл — for(int i=1; i<WarpedTrajectory.Num(); i++)
507         Вызывает UE_VLOG_SEGMENT(TraitInstanceData.HostObject, "Alignment", Display, WarpedTrajectory[i-1].GetLocation(), WarpedTrajectory[i].GetLocation(), i%2 == 0 ? FColor::Green : FColor::Blue, TEXT(""))
511       Вызывает UE_VLOG_SPHERE(TraitInstanceData.HostObject, "Alignment", Display, TraitInstanceData.RootBoneTransform.GetLocation(), 1, FColor::Green, TEXT(""))
514       Вызывает UE_VLOG_SPHERE(TraitInstanceData.HostObject, "Alignment", Display, WorldTransform.GetLocation(), 1, FColor::Red, TEXT(""))
516       Записывает в PreviousFrame значение Frame
```

<a id="sym-242704"></a>

## FEvaluationNotify_AlignmentInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.h, строка 23 · prototype

```
void FEvaluationNotify_AlignmentInstance::Start()
```

[Разбор связанной реализации](symbols-0243.md#sym-242695)

<a id="sym-242705"></a>

## FEvaluationNotify_AlignmentInstance::GetTargetTransform

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.h, строка 24 · prototype

```
bool FEvaluationNotify_AlignmentInstance::GetTargetTransform(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData,FTransform & TargetTranform)
```

[Разбор связанной реализации](symbols-0243.md#sym-242702)

<a id="sym-242706"></a>

## FEvaluationNotify_AlignmentInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.h, строка 25 · prototype

```
void FEvaluationNotify_AlignmentInstance::Update(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & InstanceData,UE::UAF::FEvaluationVM & VM)
```

[Разбор связанной реализации](symbols-0243.md#sym-242703)

<a id="sym-242707"></a>

## FEvaluationNotify_AlignmentInstance::GetWeight

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.h, строка 27 · prototype

```
float FEvaluationNotify_AlignmentInstance::GetWeight(float Time,const FAlignmentWarpCurve & WarpCurve) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242698)

<a id="sym-242708"></a>

## FEvaluationNotify_AlignToGroundInstance::End

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.h, строка 50 · prototype

```
void FEvaluationNotify_AlignToGroundInstance::End(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242699)

<a id="sym-242709"></a>

## FEvaluationNotify_AlignToGroundInstance::GetTargetTransform

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/AnimNextAlignment.h, строка 51 · prototype

```
bool FEvaluationNotify_AlignToGroundInstance::GetTargetTransform(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & TraitInstanceData,FTransform & TargetTranform)
```

[Разбор связанной реализации](symbols-0243.md#sym-242700)

<a id="sym-242710"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 33 · function

```
FEvaluationNotifiesTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FEvaluationNotifiesTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 33–99

```
38 Объявляет — TTraitBinding<ITimeline> TimelineTrait;
39 Вызывает ensure(Binding.GetStackInterfaceSuper(TimelineTrait))
41 Объявляет — TTraitBinding<ITimelinePlayer> TimelinePlayerTrait;
42 Вызывает ensure(Binding.GetStackInterfaceSuper(TimelinePlayerTrait))
45 Объявляет — FTimelineState PreAdvanceState;
46 Объявляет — const bool bHasState = TimelineTrait.GetState(Context, PreAdvanceState);
48 Вызывает TimelinePlayerTrait.AdvanceBy(Context, DeltaTime, bDispatchEvents)
50 Если (!bDispatchEvents || !bHasState)
52   Завершает вызов без значения
55 Объявляет — TTraitBinding<INotifySource> NotifySourceTrait;
56 Вызывает ensure(Binding.GetStackInterfaceSuper(NotifySourceTrait))
58 Объявляет — FTimelineDelta Delta;
59 Вызывает ensure(TimelineTrait.GetDelta(Context, Delta))
62 Объявляет — TArray<FAnimNotifyEventReference> Notifies;
63 Вызывает NotifySourceTrait.GetNotifies(Context, PreAdvanceState.GetPosition(), Delta.GetDeltaTime(), PreAdvanceState.IsLooping(), Notifies)
65 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
66 Записывает в InstanceData->DeltaTime значение Delta.GetDeltaTime()
68 Перебор — for(const FAnimNotifyEventReference& NotifyData : Notifies)
70   Если (const FAnimNotifyEvent* NotifyEvent = NotifyData.GetNotify())
72     Если (UAnimNotifyState* Notify = Cast<UAnimNotifyState>(NotifyEvent->NotifyStateClass))
74       Если (UScriptStruct** HandlerType = NotifyEvaluationHandlerMap.Find(Notify->GetClass()))
76         Если (FInstancedStruct* FoundInstance = InstanceData->EvaluationNotifies.FindByPredicate([NotifyEvent](const FStructView ExistingInstance) { // check if we already have an instance for this event return ExistingInstance.Get<FEvaluationNotify_BaseInstance>().NotifyEvent == NotifyEvent; }))
82           Записывает в FoundInstance->GetMutable<FEvaluationNotify_BaseInstance>().CurrentTime значение NotifyData.GetCurrentAnimationTime()
84         Иначе
86           Объявляет — FInstancedStruct& Struct = InstanceData->EvaluationNotifies.AddDefaulted_GetRef();
87           Вызывает Struct.InitializeAs(*HandlerType)
88           Объявляет — FEvaluationNotify_BaseInstance& Instance = Struct.GetMutable<FEvaluationNotify_BaseInstance>();
89           Записывает в Instance.NotifyEvent значение NotifyEvent
90           Записывает в Instance.AnimNotify значение Notify
91           Записывает в Instance.StartTime значение NotifyEvent->GetTriggerTime()
92           Записывает в Instance.EndTime значение NotifyEvent->GetEndTriggerTime()
93           Записывает в Instance.CurrentTime значение NotifyData.GetCurrentAnimationTime()
```

<a id="sym-242711"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION::__anon5cf323b90102

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 77 · function

```
UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION::__anon5cf323b90102(const FStructView ExistingInstance)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — [NotifyEvent]
79 Возвращает ExistingInstance.Get<FEvaluationNotify_BaseInstance>().NotifyEvent == NotifyEvent
```

<a id="sym-242712"></a>

## UE::UAF::FEvaluationNotifiesTrait::PostEvaluate

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 101 · function

```
void UE::UAF::FEvaluationNotifiesTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST с фрагментами · строки 101–131

```
103 Вызывает IEvaluate::PostEvaluate(Context, Binding)
105 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
106 Вызывает check(SharedData)
108 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
109 Вызывает check(InstanceData)
111 Записывает в InstanceData->HostObject значение Context.GetHostObject()
115 Объявляет — TTraitBinding<IAttributeProvider> AttributeTrait;
116 Если (!Binding.GetStackInterface(AttributeTrait))
119   Завершает вызов без значения
122 Записывает в InstanceData->OnExtractRootMotionAttribute значение AttributeTrait.GetOnExtractRootMotionAttribute(Context)
125 Записывает в InstanceData->Instance значение &Binding.GetTraitPtr().GetNodeInstance()->GetOwner()
126 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InstanceData->Instance->GetVariable(FAnimNextVariableReference(RootBoneTransformName), InstanceData->RootBoneTransform);
128 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Context.AppendTask(FAnimNextEvaluationNotifiesTask::Make(InstanceData, SharedData));
```

<a id="sym-242713"></a>

## UE::UAF::FEvaluationNotifiesTrait::RegisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 133 · function

```
void UE::UAF::FEvaluationNotifiesTrait::RegisterEvaluationHandler(UClass * NotifyType,UScriptStruct * HandlerType)
```

Передаёт управление NotifyEvaluationHandlerMap.Add с аргументами NotifyType, HandlerType. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает NotifyEvaluationHandlerMap.Add(NotifyType, HandlerType)
```

<a id="sym-242714"></a>

## UE::UAF::FEvaluationNotifiesTrait::UnregisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 138 · function

```
void UE::UAF::FEvaluationNotifiesTrait::UnregisterEvaluationHandler(UClass * NotifyType)
```

Передаёт управление NotifyEvaluationHandlerMap.Remove с аргументами NotifyType. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает NotifyEvaluationHandlerMap.Remove(NotifyType)
```

<a id="sym-242715"></a>

## UE::UAF::FEvaluationNotifiesTrait::FInstanceData::Destruct

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 143 · function

```
void UE::UAF::FEvaluationNotifiesTrait::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Границы Ctags · строки 143–156

```
145 Перебор — for (FStructView NotifyInstanceData : Binding.GetInstanceData<FInstanceData>()->EvaluationNotifies)
147   Объявляет — FEvaluationNotify_BaseInstance& NotifyInstance = NotifyInstanceData.Get<FEvaluationNotify_BaseInstance>();
148   Если (NotifyInstance.bActive)
150     Записывает в NotifyInstance.bActive значение false
151     Вызывает NotifyInstance.End(*this)
155 Вызывает FTrait::FInstanceData::Destruct(Context, Binding)
```

<a id="sym-242716"></a>

## FAnimNextEvaluationNotifiesTask::Make

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 164 · function

```
FAnimNextEvaluationNotifiesTask FAnimNextEvaluationNotifiesTask::Make(UE::UAF::FEvaluationNotifiesTrait::FInstanceData * InstanceData,const UE::UAF::FEvaluationNotifiesTrait::FSharedData * SharedData)
```

AST · строки 164–170

```
166 Объявляет — FAnimNextEvaluationNotifiesTask Task;
167 Записывает в Task.InstanceData значение InstanceData
168 Записывает в Task.SharedData значение SharedData
169 Возвращает Task
```

<a id="sym-242717"></a>

## FAnimNextEvaluationNotifiesTask::Execute

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 172 · function

```
void FAnimNextEvaluationNotifiesTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 172–213

```
174 Объявляет — using namespace UE::UAF;
177 Если (InstanceData->DeltaTime > 0)
179   Перебор — for(auto& NotifyInstanceData : InstanceData->EvaluationNotifies)
181     Объявляет — FEvaluationNotify_BaseInstance& NotifyInstance = NotifyInstanceData.GetMutable<FEvaluationNotify_BaseInstance>();
183     Если (NotifyInstance.StartTime <= NotifyInstance.CurrentTime && NotifyInstance.EndTime >= NotifyInstance.CurrentTime)
185       Если (!NotifyInstance.bActive)
187         Записывает в NotifyInstance.bActive значение true
188         Вызывает NotifyInstance.Start()
191       Вызывает NotifyInstance.Update(*InstanceData, VM)
193     Иначе
195       Если (NotifyInstance.bActive)
197         Вызывает NotifyInstance.Update(*InstanceData, VM)
198         Записывает в NotifyInstance.bActive значение false
199         Вызывает NotifyInstance.End(*InstanceData)
203     Обновляет NotifyInstance.CurrentTime операцией += с InstanceData->DeltaTime
206   Вызывает InstanceData->EvaluationNotifies.RemoveAll([](const FInstancedStruct& Data) { return Data.Get<FEvaluationNotify_BaseInstance>().bActive == false; })
```

<a id="sym-242718"></a>

## FAnimNextEvaluationNotifiesTask::Execute::__anon5cf323b90202

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/AnimNext/EvaluationNotifiesTrait.cpp, строка 207 · function

```
FAnimNextEvaluationNotifiesTask::Execute::__anon5cf323b90202(const FInstancedStruct& Data)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — []
208 Возвращает Data.Get<FEvaluationNotify_BaseInstance>().bActive == false
```

<a id="sym-242719"></a>

## FAnimNode_EvaluationNotifies::GetEvaluationNotifiesFromAnimation

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 15 · function

```
void FAnimNode_EvaluationNotifies::GetEvaluationNotifiesFromAnimation(const UAnimSequenceBase * Animation,TArray<FInstancedStruct> & OutNotifyInstances)
```

AST · строки 15–52

```
17 Если (Animation)
20   Объявляет — int32 Count = 0;
21   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
23     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
24     Если (UAnimNotifyState* Notify = Cast<UAnimNotifyState>(NotifyEvent.NotifyStateClass))
26       Если (UScriptStruct** EvaluationHandlerStruct = NotifyEvaluationHandlerMap.Find(Notify->GetClass()))
28         Операция — Count++
33   Вызывает OutNotifyInstances.Empty(Count)
35   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
37     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
38     Если (UAnimNotifyState* Notify = Cast<UAnimNotifyState>(NotifyEvent.NotifyStateClass))
40       Если (UScriptStruct** EvaluationHandlerStruct = NotifyEvaluationHandlerMap.Find(Notify->GetClass()))
42         Объявляет — FInstancedStruct& Struct = OutNotifyInstances.AddDefaulted_GetRef();
43         Вызывает Struct.InitializeAs(*EvaluationHandlerStruct)
44         Объявляет — FEvaluationNotifyInstance& Instance = Struct.GetMutable<FEvaluationNotifyInstance>();
45         Записывает в Instance.AnimNotify значение Notify
46         Записывает в Instance.StartTime значение NotifyEvent.GetTriggerTime()
47         Записывает в Instance.EndTime значение NotifyEvent.GetEndTriggerTime()
```

<a id="sym-242720"></a>

## FAnimNode_EvaluationNotifies::UpdateInternal

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 54 · function

```
void FAnimNode_EvaluationNotifies::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 54–80

```
56 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
58 Объявляет — const bool bJustBecameRelevant = !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter());
59 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
61 Если (bJustBecameRelevant)
64   Записывает в CurrentSequence значение nullptr
65   Вызывает Tags.Empty()
68 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Asset"), CurrentAnimAsset)
69 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Playback Time"), CurrentAnimAssetTime)
70 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Mirrored"), CurrentAnimAssetMirrored)
72 Если (UE::AnimationWarping::FRootOffsetProvider* RootOffsetProvider = Context.GetMessage<UE::AnimationWarping::FRootOffsetProvider>())
74   Записывает в RootBoneTransform значение RootOffsetProvider->GetRootTransform()
76 Иначе
78   Записывает в RootBoneTransform значение Context.AnimInstanceProxy->GetComponentTransform()
```

<a id="sym-242721"></a>

## FAnimNode_EvaluationNotifies::Initialize_AnyThread

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 82 · function

```
void FAnimNode_EvaluationNotifies::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

Передаёт управление FAnimNode_SkeletalControlBase::Initialize_AnyThread с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
```

<a id="sym-242722"></a>

## FAnimNode_EvaluationNotifies::GatherDebugData

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 87 · function

```
void FAnimNode_EvaluationNotifies::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 87–99

```
89 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
91 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
93 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Animation: %s, Animation Time: %.3f"), *CurrentAnimAsset.GetName(), CurrentAnimAssetTime )
98 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-242723"></a>

## FAnimNode_EvaluationNotifies::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 102 · function

```
void FAnimNode_EvaluationNotifies::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 102–140

```
104 Объявляет — const float DeltaSeconds = Output.AnimInstanceProxy->GetDeltaSeconds();
106 Если (DeltaSeconds > 0.f)
108   Объявляет — const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(CurrentAnimAsset);
109   Если (AnimSequenceBase != CurrentSequence)
111     Записывает в PreviousAnimAssetTime значение CurrentAnimAssetTime
112     Записывает в CurrentSequence значение AnimSequenceBase
113     Вызывает GetEvaluationNotifiesFromAnimation(CurrentSequence, Tags)
116   Перебор — for(auto& TagData : Tags)
118     Объявляет — FEvaluationNotifyInstance& Tag = TagData.GetMutable<FEvaluationNotifyInstance>();
119     Если (Tag.StartTime <= CurrentAnimAssetTime && Tag.EndTime >= CurrentAnimAssetTime)
121       Если (!Tag.bActive)
123         Записывает в Tag.bActive значение true
124         Вызывает Tag.Start(CurrentSequence)
127       Вызывает Tag.Update(CurrentSequence, CurrentAnimAssetTime, DeltaSeconds, CurrentAnimAssetMirrored, MirrorDataTable, RootBoneTransform, NamedTransforms, Output, OutBoneTransforms)
129     Иначе
131       Если (Tag.bActive)
133         Записывает в Tag.bActive значение false
134         Вызывает Tag.End()
```

<a id="sym-242724"></a>

## FAnimNode_EvaluationNotifies::RegisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 142 · function

```
void FAnimNode_EvaluationNotifies::RegisterEvaluationHandler(UClass * NotifyType,UScriptStruct * HandlerType)
```

Передаёт управление NotifyEvaluationHandlerMap.Add с аргументами NotifyType, HandlerType. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает NotifyEvaluationHandlerMap.Add(NotifyType, HandlerType)
```

<a id="sym-242725"></a>

## FAnimNode_EvaluationNotifies::UnregisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNode_EvaluationNotifies.cpp, строка 147 · function

```
void FAnimNode_EvaluationNotifies::UnregisterEvaluationHandler(UClass * NotifyType)
```

Передаёт управление NotifyEvaluationHandlerMap.Remove с аргументами NotifyType. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает NotifyEvaluationHandlerMap.Remove(NotifyType)
```

<a id="sym-242726"></a>

## __anonf47fbe6e0111::ExtractRootMotionHelper

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 17 · function

```
FTransform __anonf47fbe6e0111::ExtractRootMotionHelper(const UAnimSequenceBase * AnimationAsset,const UMirrorDataTable * MirrorDataTable,bool bIsMirrored,float CurrentTime,float DeltaTime,bool bLoop)
```

AST · строки 17–28

```
19 Если (bIsMirrored)
21   Возвращает UE::Anim::ExtractRootMotionFromAnimationAsset(AnimationAsset, MirrorDataTable, CurrentTime, DeltaTime, bLoop)
23 Иначе
25   Объявляет — const FAnimExtractContext Context(static_cast<double>(CurrentTime), true, FDeltaTimeRecord(DeltaTime), bLoop);
26   Возвращает AnimationAsset->ExtractRootMotion(Context)
```

<a id="sym-242727"></a>

## __anonf47fbe6e0111::GetTransformForFrame

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 30 · function

```
void __anonf47fbe6e0111::GetTransformForFrame(float Frame,const TArray<FTransform> & Trajectory,FTransform & OutTransform)
```

AST · строки 30–38

```
32 Объявляет — int32 LowerFrame = FMath::Clamp(floor(Frame), 0, Trajectory.Num() -1);
33 Объявляет — int32 UpperFrame = FMath::Min(Trajectory.Num() -1 , LowerFrame + 1);
34 Объявляет — float Alpha = Frame - LowerFrame;
36 Записывает в OutTransform значение Trajectory[LowerFrame]
37 Вызывает OutTransform.BlendWith(Trajectory[UpperFrame], Alpha)
```

<a id="sym-242728"></a>

## FAlignmentNotifyInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 41 · function

```
void FAlignmentNotifyInstance::Start(const UAnimSequenceBase * AnimationAsset)
```

AST · строки 41–46

```
43 Объявляет — UNotifyState_Alignment* AlignmentNotify = Cast<UNotifyState_Alignment>(AnimNotify);
44 Записывает в AlignBone значение AlignmentNotify->AlignBone
45 Записывает в bFirstFrame значение true
```

<a id="sym-242729"></a>

## SampleCurve

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 48 · function

```
float SampleCurve(float SampleTime,float StartTime,float EndTime,const TArray<float> & CurveData)
```

AST · строки 48–65

```
50 Если (SampleTime <= StartTime)
52   Возвращает 0.0f
54 Если (SampleTime >= EndTime)
56   Возвращает 1.0
60 Объявляет — const int StartFrame = FMath::Clamp(round(StartTime / FrameTime), 0, CurveData.Num()-1);
61 Объявляет — const int EndFrame = FMath::Clamp(round(EndTime / FrameTime), 0, CurveData.Num()-1);
62 Объявляет — const int SampleFrame = FMath::Clamp(round(SampleTime / FrameTime), 0, CurveData.Num()-1);
64 Возвращает (CurveData[SampleFrame] - CurveData[StartFrame])/(CurveData[EndFrame] - CurveData[StartFrame])
```

<a id="sym-242730"></a>

## FAlignmentNotifyInstance::GetWeight

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 70 · function

```
float FAlignmentNotifyInstance::GetWeight(float CurrentTime,const FAlignmentWarpCurve & WarpCurve) const
```

AST · строки 70–127

```
72 Объявляет — UNotifyState_Alignment* AlignmentNotify = Cast<UNotifyState_Alignment>(AnimNotify);
73 Объявляет — float Weight;
76 Если (WarpCurve.CurveType == EAlignmentWeightCurveType::FromRootMotionTranslation && !AnimTrajectoryData.TranslationCurve.IsEmpty())
78   Объявляет — const float Duration = (EndTime - StartTime);
79   Объявляет — const float StartCurveSampleTime = FMath::Max(WarpCurve.StartRatio * Duration, ActualStartTime) - ActualStartTime;
80   Возвращает SampleCurve(CurrentTime - ActualStartTime, StartCurveSampleTime, WarpCurve.EndRatio * Duration - ActualStartTime, AnimTrajectoryData.TranslationCurve)
82 Иначе
82   Если (WarpCurve.CurveType == EAlignmentWeightCurveType::FromRootMotionRotation && !AnimTrajectoryData.RotationCurve.IsEmpty())
84     Объявляет — const float Duration = (EndTime - StartTime);
85     Объявляет — const float StartCurveSampleTime = FMath::Max(WarpCurve.StartRatio * Duration, ActualStartTime) - ActualStartTime;
86     Возвращает SampleCurve(CurrentTime - ActualStartTime, StartCurveSampleTime, WarpCurve.EndRatio * Duration - ActualStartTime, AnimTrajectoryData.RotationCurve)
88   Иначе
90     Объявляет — const float StartTimeWithRatio = FMath::Max(FMath::Lerp(StartTime, EndTime, WarpCurve.StartRatio), ActualStartTime);
91     Объявляет — const float EndTimeWithRatio = FMath::Lerp(StartTime, EndTime, WarpCurve.EndRatio);
93     Объявляет — float CurrentRelativeTime;
94     Если (StartTimeWithRatio < EndTimeWithRatio - UE_SMALL_NUMBER)
96       Записывает в CurrentRelativeTime значение FMath::Clamp((CurrentTime - StartTimeWithRatio) / (EndTimeWithRatio - StartTimeWithRatio), 0, 1)
98     Иначе
100       Записывает в CurrentRelativeTime значение 1.f
103     Выбор ветви — switch(WarpCurve.CurveType)
105       Ветка EAlignmentWeightCurveType::EaseIn
106         Записывает в Weight значение CubicEaseIn(CurrentRelativeTime)
107         Выходит из ближайшего цикла или switch — break;
108       Ветка EAlignmentWeightCurveType::EaseOut
109         Записывает в Weight значение CubicEaseOut(CurrentRelativeTime)
110         Выходит из ближайшего цикла или switch — break;
111       Ветка EAlignmentWeightCurveType::EaseInOut
112         Записывает в Weight значение CubicEaseInOut(CurrentRelativeTime)
113         Выходит из ближайшего цикла или switch — break;
114       Ветка EAlignmentWeightCurveType::Instant
115         Записывает в Weight значение 1.f
116         Выходит из ближайшего цикла или switch — break;
117       Ветка EAlignmentWeightCurveType::DoNotWarp
118         Записывает в Weight значение 0.f
119         Выходит из ближайшего цикла или switch — break;
120       Ветка default
121         Записывает в Weight значение CurrentRelativeTime
126 Возвращает Weight
```

<a id="sym-242731"></a>

## FAlignmentNotifyInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 130 · function

```
void FAlignmentNotifyInstance::Update(const UAnimSequenceBase * AnimationAsset,float CurrentTime,float DeltaTime,bool bIsMirrored,const UMirrorDataTable * MirrorDataTable,FTransform & RootBoneTransform,const TMap<FName,FTransform> & NamedTransforms,FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 130–364

```
133 Объявляет — UNotifyState_Alignment* AlignmentNotify = Cast<UNotifyState_Alignment>(AnimNotify);
135 Если (bFirstFrame)
137   Записывает в bFirstFrame значение false
138   Записывает в ActualStartTime значение CurrentTime
140   Объявляет — const FBoneContainer& RequiredBones = Output.AnimInstanceProxy->GetRequiredBones();
141   Вызывает AlignBone.Initialize(RequiredBones)
143   Если (const FTransform* FoundTransform = NamedTransforms.Find(AlignmentNotify->TransformName))
145     Записывает в TargetTransform значение *FoundTransform
148     Объявляет — const float PredictionDelta = EndTime - CurrentTime ;
150     Если (AlignBone.HasValidSetup())
155       Объявляет — FTransform PredictedRootMotion = ExtractRootMotionHelper(AnimationAsset, MirrorDataTable, bIsMirrored, CurrentTime, PredictionDelta, false);
156       Объявляет — FCompactPoseBoneIndex AlignBoneIndex = AlignBone.GetCompactPoseIndex(RequiredBones);
157       Если (AlignBoneIndex.IsValid())
159         Записывает в TargetTransform значение Output.Pose.GetComponentSpaceTransform(AlignBoneIndex).Inverse() * PredictedRootMotion * TargetTransform
163     Записывает в TargetTransform значение AlignmentNotify->AlignOffset * TargetTransform
165     Объявляет — static const FBox UnitBox(FVector(-10, -10, -10), FVector(10, 10, 10));
166     Вызывает UE_VLOG_OBOX(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Alignment", Display, UnitBox, TargetTransform.ToMatrixWithScale(), FColor::Blue, TEXT(""))
168     Записывает в StartingRootTransform значение RootBoneTransform
172     Объявляет — int NumFrames = (EndTime - CurrentTime) / FrameTime;
174     Вызывает AnimTrajectoryData.Trajectory.SetNum(NumFrames)
175     Вызывает AnimTrajectoryData.TranslationCurve.SetNum(NumFrames)
176     Вызывает AnimTrajectoryData.RotationCurve.SetNum(NumFrames)
178     Объявляет — float SteeringAngleThreshold = FMath::DegreesToRadians(AlignmentNotify->SteeringSettings.AngleThreshold);
180     Объявляет — FTransform PredictedTransform;
181     Объявляет — float PredictionTime = CurrentTime;
182     Объявляет — float TargetTime = EndTime;
184     Цикл — for(int i=0;i<NumFrames; i++)
186       Объявляет — FVector PrevPosition = PredictedTransform.GetLocation();
187       Объявляет — FTransform RootMotionThisFrame = ExtractRootMotionHelper(AnimationAsset, MirrorDataTable, bIsMirrored, PredictionTime, FrameTime, false);
189       Записывает в PredictedTransform значение RootMotionThisFrame * PredictedTransform
190       Записывает в AnimTrajectoryData.Trajectory[i] значение PredictedTransform
191       Обновляет PredictionTime операцией += с FrameTime
193       Записывает в AnimTrajectoryData.TranslationCurve[i] значение RootMotionThisFrame.GetTranslation().Length()
194       Если (i>0)
196         Обновляет AnimTrajectoryData.TranslationCurve[i] операцией += с AnimTrajectoryData.TranslationCurve[i-1]
199       Записывает в AnimTrajectoryData.RotationCurve[i] значение fabs(RootMotionThisFrame.GetRotation().GetAngle())
200       Если (i>0)
202         Обновляет AnimTrajectoryData.RotationCurve[i] операцией += с AnimTrajectoryData.RotationCurve[i-1]
207     Если (AnimTrajectoryData.TranslationCurve.Last() > UE_SMALL_NUMBER)
209       Если (AnimTrajectoryData.TranslationCurve.Last() < UE_SMALL_NUMBER)
211         Вызывает AnimTrajectoryData.TranslationCurve.Reset()
213       Иначе
215         Перебор — for(float& Value : AnimTrajectoryData.TranslationCurve)
217           Обновляет Value операцией /= с AnimTrajectoryData.TranslationCurve.Last()
222     Если (AnimTrajectoryData.RotationCurve.Last() > UE_SMALL_NUMBER)
224       Если (AnimTrajectoryData.RotationCurve.Last() < UE_SMALL_NUMBER)
226         Вызывает AnimTrajectoryData.RotationCurve.Reset()
228       Иначе
230         Перебор — for(float& Value : AnimTrajectoryData.RotationCurve)
232           Обновляет Value операцией /= с AnimTrajectoryData.RotationCurve.Last()
237     Объявляет — FVector UnWarpedPreviousPosition;
238     Объявляет — FVector WarpedPreviousPosition;
240     Если (AlignmentNotify->bEnableSteering && AlignmentNotify->SteeringSettings.bEnableSmoothing)
242       Записывает в FilteredSteeringTarget значение FQuat::Identity
243       Вызывает TargetSmoothingState.Reset()
246     Вызывает WarpedTrajectory.SetNum(AnimTrajectoryData.Trajectory.Num())
248     Объявляет — FTransform InverseLastFrame = AnimTrajectoryData.Trajectory.Last().Inverse();
250     Цикл — for(int i=0;i<NumFrames; i++)
252       Объявляет — float Weight = GetWeight(ActualStartTime + FrameTime*i, AlignmentNotify->TranslationWarpingCurve);
254       Объявляет — FTransform TransformFromRoot = AnimTrajectoryData.Trajectory[i] * RootBoneTransform;
255       Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
257       Объявляет — FVector OldPosition = TransformFromRoot.GetTranslation();
258       Объявляет — FVector UnWarpedDelta = OldPosition - UnWarpedPreviousPosition;
259       Записывает в UnWarpedPreviousPosition значение OldPosition
261       Объявляет — FVector NewPosition = FMath::Lerp(OldPosition, TransformFromTarget.GetTranslation(), Weight);
262       Объявляет — FVector WarpedDelta = NewPosition - WarpedPreviousPosition;
263       Записывает в WarpedPreviousPosition значение NewPosition
265       Вызывает WarpedTrajectory[i].SetTranslation(NewPosition)
266       Вызывает WarpedTrajectory[i].SetRotation(TransformFromRoot.GetRotation())
268       Если (i > 0 && AlignmentNotify->bEnableSteering)
270         Объявляет — FQuat OldRotation = TransformFromRoot.GetRotation();
271         Объявляет — FQuat DirectionChange = FQuat::FindBetweenVectors(UnWarpedDelta, WarpedDelta);
273         Если (AlignmentNotify->SteeringSettings.bEnableSmoothing)
276           Если (DirectionChange.GetAngle() < SteeringAngleThreshold)
278             Записывает в FilteredSteeringTarget значение UKismetMathLibrary::QuaternionSpringInterp(FilteredSteeringTarget, DirectionChange, TargetSmoothingState, AlignmentNotify->SteeringSettings.SmoothStiffness, AlignmentNotify->SteeringSettings.SmoothDamping, DeltaTime, 1, 0, true)
282           Записывает в DirectionChange значение FilteredSteeringTarget
283           Вызывает WarpedTrajectory[i].SetRotation(OldRotation*DirectionChange)
285         Иначе
287           Если (DirectionChange.GetAngle() < SteeringAngleThreshold)
289             Вызывает WarpedTrajectory[i].SetRotation(OldRotation*DirectionChange)
296     Цикл — for(int i=0;i<NumFrames; i++)
298       Объявляет — float Weight = GetWeight(ActualStartTime + FrameTime*i, AlignmentNotify->RotationWarpingCurve);
300       Объявляет — FQuat OldRotation = WarpedTrajectory[i].GetRotation();
301       Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
303       Вызывает WarpedTrajectory[i].SetRotation(FQuat::Slerp(OldRotation, TransformFromTarget.GetRotation(), Weight))
308 Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
309 Вызывает ensureMsgf(RootMotionProvider, TEXT("Alignment expected a valid root motion delta provider interface."))
312 Если (RootMotionProvider && !WarpedTrajectory.IsEmpty())
314   Объявляет — float Frame = (CurrentTime - ActualStartTime) / FrameTime;
316   Объявляет — int32 LowerFrame = FMath::Clamp(floor(Frame), 0, WarpedTrajectory.Num() -1);
317   Объявляет — int32 UpperFrame = FMath::Min(WarpedTrajectory.Num() -1 , LowerFrame + 1);
318   Объявляет — float Alpha = Frame - LowerFrame;
321   Объявляет — FTransform WorldTransform = WarpedTrajectory[LowerFrame];
322   Вызывает WorldTransform.BlendWith(WarpedTrajectory[UpperFrame], Alpha)
324   Если (AlignmentNotify->UpdateMode == EAlignmentUpdateMode::World)
326     Вызывает RootMotionProvider->OverrideRootMotion(WorldTransform.GetRelativeTransform(RootBoneTransform), Output.CustomAttributes)
328   Иначе
330     Объявляет — FTransform PrevTransform;
331     Вызывает GetTransformForFrame(PreviousFrame, WarpedTrajectory, PrevTransform)
332     Вызывает RootMotionProvider->OverrideRootMotion(WorldTransform.GetRelativeTransform(PrevTransform), Output.CustomAttributes)
333     Записывает в PreviousFrame значение Frame
337   Объявляет — FTransform PreviousTransform = AnimTrajectoryData.Trajectory[0] * StartingRootTransform;
338   Цикл — for(int i=1;i<AnimTrajectoryData.Trajectory.Num(); i++)
340     Объявляет — FTransform TransformFromRoot = AnimTrajectoryData.Trajectory[i] * StartingRootTransform;
341     Вызывает UE_VLOG_SEGMENT(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Alignment", Display, PreviousTransform.GetLocation(), TransformFromRoot.GetLocation(), i%2 == 0 ? FColor::Yellow : FColor::Red, TEXT(""))
342     Записывает в PreviousTransform значение TransformFromRoot
346   Объявляет — FTransform InverseLastFrame = AnimTrajectoryData.Trajectory.Last().Inverse();
347   Записывает в PreviousTransform значение AnimTrajectoryData.Trajectory[0] * InverseLastFrame * TargetTransform
348   Цикл — for(int i=1;i<AnimTrajectoryData.Trajectory.Num(); i++)
350     Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
351     Вызывает UE_VLOG_SEGMENT(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Alignment", Display, PreviousTransform.GetLocation(), TransformFromTarget.GetLocation(), i%2 == 0 ? FColor::Yellow : FColor::Red, TEXT(""))
352     Записывает в PreviousTransform значение TransformFromTarget
356   Цикл — for(int i=1; i<WarpedTrajectory.Num(); i++)
358     Вызывает UE_VLOG_SEGMENT(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Alignment", Display, WarpedTrajectory[i-1].GetLocation(), WarpedTrajectory[i].GetLocation(), i%2 == 0 ? FColor::Green : FColor::Blue, TEXT(""))
362   Вызывает UE_VLOG_SPHERE(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Alignment", Display, WorldTransform.GetLocation(), 1, FColor::Red, TEXT(""))
```

<a id="sym-242732"></a>

## UNotifyState_AlignToGround::Serialize

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_Alignment.cpp, строка 366 · function

```
void UNotifyState_AlignToGround::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 366–380

```
368 Вызывает Super::Serialize(Ar)
370 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
372 Ветка препроцессора — #if WITH_EDITORONLY_DATA
373   Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
375     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PlaybackRateOutputVariableReference = FAnimNextVariableReference(PlaybackRateOutputVariable_DEPRECATED);
377     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-242733"></a>

## FTwoBoneIKNotifyInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_TwoBoneIK.cpp, строка 12 · function

```
void FTwoBoneIKNotifyInstance::Start(const UAnimSequenceBase * AnimationAsset)
```

AST · строки 12–19

```
14 Объявляет — UNotifyState_TwoBoneIK* TwoBoneIKNotify = Cast<UNotifyState_TwoBoneIK>(AnimNotify);
15 Записывает в IKBone значение TwoBoneIKNotify->IKBone
16 Записывает в RelativeToBone значение TwoBoneIKNotify->RelativeToBone
17 Записывает в EffectorTarget значение TwoBoneIKNotify->EffectorTarget
18 Записывает в JointTarget значение TwoBoneIKNotify->JointTarget
```

<a id="sym-242734"></a>

## GetTargetTransform

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_TwoBoneIK.cpp, строка 21 · function

```
FTransform GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FVector & InOffset)
```

AST · строки 21–37

```
23 Объявляет — FTransform OutTransform;
24 Если (Space == BCS_BoneSpace)
26   Записывает в OutTransform значение InTarget.GetTargetTransform(InOffset, MeshBases, InComponentTransform)
28 Иначе
32   Вызывает OutTransform.SetLocation(InOffset)
33   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(InComponentTransform, MeshBases, OutTransform, InTarget.GetCompactPoseBoneIndex(), Space)
36 Возвращает OutTransform
```

<a id="sym-242735"></a>

## FTwoBoneIKNotifyInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_TwoBoneIK.cpp, строка 45 · function

```
void FTwoBoneIKNotifyInstance::Update(const UAnimSequenceBase * AnimationAsset,float CurrentTime,float DeltaTime,bool bIsMirrored,const UMirrorDataTable * MirrorDataTable,FTransform & InRootBoneTransform,const TMap<FName,FTransform> & NamedTransforms,FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 45–239

```
48 Если (!g_bEnableTwoBoneIKNotify)
50   Завершает вызов без значения
53 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
55 Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
56 Вызывает ensureMsgf(RootMotionProvider, TEXT("Alignment expected a valid root motion delta provider interface."))
58 Объявляет — FTransform RootBoneTransform = InRootBoneTransform;
59 Объявляет — FTransform ThisFrameRootMotionTransform;
60 Если (RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, ThisFrameRootMotionTransform))
62   Записывает в RootBoneTransform значение ThisFrameRootMotionTransform * RootBoneTransform
65 Объявляет — UNotifyState_TwoBoneIK* Data = Cast<UNotifyState_TwoBoneIK>(AnimNotify);
66 Вызывает check(Data)
68 Если (!IKBone.IsValidToEvaluate())
70   Вызывает IKBone.Initialize(BoneContainer)
71   Вызывает RelativeToBone.Initialize(BoneContainer)
73   Вызывает EffectorTarget.InitializeBoneReferences(BoneContainer)
74   Вызывает JointTarget.InitializeBoneReferences(BoneContainer)
76   Объявляет — FCompactPoseBoneIndex IKBoneCompactPoseIndex = IKBone.GetCompactPoseIndex(BoneContainer);
77   Записывает в CachedLowerLimbIndex значение FCompactPoseBoneIndex(INDEX_NONE)
78   Записывает в CachedUpperLimbIndex значение FCompactPoseBoneIndex(INDEX_NONE)
79   Если (IKBoneCompactPoseIndex != INDEX_NONE)
81     Записывает в CachedLowerLimbIndex значение BoneContainer.GetParentBoneIndex(IKBoneCompactPoseIndex)
82     Если (CachedLowerLimbIndex != INDEX_NONE)
84       Записывает в CachedUpperLimbIndex значение BoneContainer.GetParentBoneIndex(CachedLowerLimbIndex)
90 Объявляет — bool bInvalidLimb = false;
92 Объявляет — FCompactPoseBoneIndex IKBoneCompactPoseIndex = IKBone.GetCompactPoseIndex(BoneContainer);
93 Объявляет — FCompactPoseBoneIndex RelativeToBoneCompactPoseIndex = RelativeToBone.GetCompactPoseIndex(BoneContainer);
95 Объявляет — const bool bInBoneSpace = (Data->EffectorLocationSpace == BCS_ParentBoneSpace) || (Data->EffectorLocationSpace == BCS_BoneSpace);
100 Объявляет — const FTransform EndBoneLocalTransform = Output.Pose.GetLocalSpaceTransform(IKBoneCompactPoseIndex);
101 Объявляет — const FTransform LowerLimbLocalTransform = Output.Pose.GetLocalSpaceTransform(CachedLowerLimbIndex);
102 Объявляет — const FTransform UpperLimbLocalTransform = Output.Pose.GetLocalSpaceTransform(CachedUpperLimbIndex);
105 Объявляет — FTransform LowerLimbCSTransform = Output.Pose.GetComponentSpaceTransform(CachedLowerLimbIndex);
106 Объявляет — FTransform UpperLimbCSTransform = Output.Pose.GetComponentSpaceTransform(CachedUpperLimbIndex);
107 Объявляет — FTransform EndBoneCSTransform = Output.Pose.GetComponentSpaceTransform(IKBoneCompactPoseIndex);
111 Объявляет — const FVector RootPos = UpperLimbCSTransform.GetTranslation();
112 Объявляет — const FVector InitialJointPos = LowerLimbCSTransform.GetTranslation();
113 Объявляет — const FVector InitialEndPos = EndBoneCSTransform.GetTranslation();
115 Объявляет — FVector EffectorLocation = Data->EffectorLocation;
116 Если (const FTransform* EffectorLocationTransform = NamedTransforms.Find(Data->EffectorLocationTransformName))
118   Записывает в EffectorLocation значение EffectorLocationTransform->GetLocation()
123 Объявляет — FTransform EffectorTransform;
124 Вызывает EffectorTransform.SetLocation(EffectorLocation)
125 Записывает в EffectorTransform значение EffectorTransform.GetRelativeTransform(RootBoneTransform)
127 Если (RelativeToBoneCompactPoseIndex.IsValid())
132   Объявляет — const FTransform RelativeToTransform = Output.Pose.GetComponentSpaceTransform(RelativeToBoneCompactPoseIndex);
133   Объявляет — const FVector Offset = EndBoneCSTransform.GetLocation() - RelativeToTransform.GetLocation();
134   Вызывает EffectorTransform.SetLocation(EffectorTransform.GetLocation() + Offset)
138 Объявляет — float Weight = 1.0f;
139 Если (Data->BlendInTime > 0.0f && CurrentTime - StartTime < Data->BlendInTime)
141   Записывает в Weight значение FMath::Max(CurrentTime - StartTime, 0)/Data->BlendInTime
143 Иначе
143   Если (Data->BlendOutTime > 0.0f && EndTime - StartTime < Data->BlendOutTime)
145     Записывает в Weight значение 1.0f - FMath::Max(EndTime - CurrentTime, 0)/Data->BlendInTime
148 Вызывает EffectorTransform.BlendWith(EndBoneCSTransform, 1.0f-Weight)
151 Объявляет — FTransform JointTargetTransform = GetTargetTransform(RootBoneTransform, Output.Pose, Data->JointTarget, Data->JointTargetLocationSpace, Data->JointTargetLocation);
153 Объявляет — FVector JointTargetPos = JointTargetTransform.GetTranslation();
155 Вызывает UE_VLOG_SPHERE(Output.AnimInstanceProxy->GetAnimInstanceObject(),"TwoBoneIK", Display, RootBoneTransform.TransformPosition(JointTargetPos), 0.1f, FColor::Red, TEXT(""))
158 Объявляет — FVector DesiredPos = EffectorTransform.GetTranslation();
161 Вызывает UpperLimbCSTransform.SetLocation(RootPos)
162 Вызывает LowerLimbCSTransform.SetLocation(InitialJointPos)
163 Вызывает EndBoneCSTransform.SetLocation(InitialEndPos)
166 Вызывает AnimationCore::SolveTwoBoneIK(UpperLimbCSTransform, LowerLimbCSTransform, EndBoneCSTransform, JointTargetPos, DesiredPos, Data->bAllowStretching, Data->StartStretchRatio, Data->MaxStretchScale)
176 Если (!Data->bAllowTwist)
178   Объявляет — auto RemoveTwist = [this](const FTransform& InParentTransform, FTransform& InOutTransform, const FTransform& OriginalLocalTransform, const FVector& InAlignVector) { FTransform LocalTransform = InOutTransform.GetRelativeTransform(InParentTransform); FQuat LocalRotation = LocalTransform.GetRotation(); FQuat NewTwist, NewSwing; LocalRotation.ToSwingTwist(InAlignVector, NewSwing, NewTwist); NewSwing.Normalize(); // get new twist from old local LocalRotation = OriginalLocalTransform.GetRotation(); FQuat OldTwist, OldSwing; LocalRotation.ToSwingTwist(InAlignVector, OldSwing, OldTwist); OldTwist.Normalize(); InOutTransform.SetRotation(InParentTransform.GetRotation() * NewSwing * OldTwist); InOutTransform.NormalizeRotation(); };
196   Объявляет — const FCompactPoseBoneIndex UpperLimbParentIndex = BoneContainer.GetParentBoneIndex(CachedUpperLimbIndex);
197   Объявляет — FVector AlignDir = Data->TwistAxis.GetTransformedAxis(FTransform::Identity);
198   Если (UpperLimbParentIndex != INDEX_NONE)
200     Объявляет — FTransform UpperLimbParentTransform = Output.Pose.GetComponentSpaceTransform(UpperLimbParentIndex);
201     Вызывает RemoveTwist(UpperLimbParentTransform, UpperLimbCSTransform, UpperLimbLocalTransform, AlignDir)
204   Вызывает RemoveTwist(UpperLimbCSTransform, LowerLimbCSTransform, LowerLimbLocalTransform, AlignDir)
212 Вызывает OutBoneTransforms.Add( FBoneTransform(CachedUpperLimbIndex, UpperLimbCSTransform) )
218 Вызывает OutBoneTransforms.Add( FBoneTransform(CachedLowerLimbIndex, LowerLimbCSTransform) )
224 Если (bInBoneSpace && Data->bTakeRotationFromEffectorSpace)
226   Вызывает EndBoneCSTransform.SetRotation(EffectorTransform.GetRotation())
228 Иначе
228   Если (Data->bMaintainEffectorRelRot)
230     Записывает в EndBoneCSTransform значение EndBoneLocalTransform * LowerLimbCSTransform
233 Вызывает OutBoneTransforms.Add(FBoneTransform(IKBoneCompactPoseIndex, EndBoneCSTransform))
```

<a id="sym-242736"></a>

## FTwoBoneIKNotifyInstance::Update::__anon853135e10102

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifies/AnimNotifyState_TwoBoneIK.cpp, строка 179 · function

```
FTwoBoneIKNotifyInstance::Update::__anon853135e10102(const FTransform& InParentTransform, FTransform& InOutTransform, const FTransform& OriginalLocalTransform, const FVector& InAlignVector)
```

Лямбда AST · строки 179–194

```
178 Захват лямбды — [this]
180 Объявляет — FTransform LocalTransform = InOutTransform.GetRelativeTransform(InParentTransform);
181 Объявляет — FQuat LocalRotation = LocalTransform.GetRotation();
182 Объявляет — FQuat NewTwist, NewSwing;
183 Вызывает LocalRotation.ToSwingTwist(InAlignVector, NewSwing, NewTwist)
184 Вызывает NewSwing.Normalize()
187 Записывает в LocalRotation значение OriginalLocalTransform.GetRotation()
188 Объявляет — FQuat OldTwist, OldSwing;
189 Вызывает LocalRotation.ToSwingTwist(InAlignVector, OldSwing, OldTwist)
190 Вызывает OldTwist.Normalize()
192 Вызывает InOutTransform.SetRotation(InParentTransform.GetRotation() * NewSwing * OldTwist)
193 Вызывает InOutTransform.NormalizeRotation()
```

<a id="sym-242737"></a>

## UE::EvaluationNotifies::FModule::FModule

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifiesRuntimeModule.cpp, строка 25 · prototype

```
UE::EvaluationNotifies::FModule::FModule()
```

[Разбор связанной реализации](symbols-0243.md#sym-242740)

<a id="sym-242738"></a>

## UE::EvaluationNotifies::FModule::StartupModule

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifiesRuntimeModule.cpp, строка 27 · prototype

```
void UE::EvaluationNotifies::FModule::StartupModule()
```

[Разбор связанной реализации](symbols-0243.md#sym-242741)

<a id="sym-242739"></a>

## UE::EvaluationNotifies::FModule::ShutdownModule

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifiesRuntimeModule.cpp, строка 28 · prototype

```
void UE::EvaluationNotifies::FModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0243.md#sym-242742)

<a id="sym-242740"></a>

## UE::EvaluationNotifies::FModule::FModule

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifiesRuntimeModule.cpp, строка 31 · function

```
UE::EvaluationNotifies::FModule::FModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-242741"></a>

## UE::EvaluationNotifies::FModule::StartupModule

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifiesRuntimeModule.cpp, строка 35 · function

```
void UE::EvaluationNotifies::FModule::StartupModule()
```

AST · строки 35–42

```
37 Вызывает FAnimNode_EvaluationNotifies::RegisterEvaluationHandler(UNotifyState_Alignment::StaticClass(), FAlignmentNotifyInstance::StaticStruct())
38 Вызывает FAnimNode_EvaluationNotifies::RegisterEvaluationHandler(UNotifyState_TwoBoneIK::StaticClass(), FTwoBoneIKNotifyInstance::StaticStruct())
40 Вызывает UE::UAF::FEvaluationNotifiesTrait::RegisterEvaluationHandler(UNotifyState_Alignment::StaticClass(), FEvaluationNotify_AlignmentInstance::StaticStruct())
41 Вызывает UE::UAF::FEvaluationNotifiesTrait::RegisterEvaluationHandler(UNotifyState_AlignToGround::StaticClass(), FEvaluationNotify_AlignToGroundInstance::StaticStruct())
```

<a id="sym-242742"></a>

## UE::EvaluationNotifies::FModule::ShutdownModule

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Private/EvaluationNotifiesRuntimeModule.cpp, строка 44 · function

```
void UE::EvaluationNotifies::FModule::ShutdownModule()
```

AST · строки 44–51

```
46 Вызывает FAnimNode_EvaluationNotifies::UnregisterEvaluationHandler(UNotifyState_Alignment::StaticClass())
47 Вызывает FAnimNode_EvaluationNotifies::UnregisterEvaluationHandler(UNotifyState_TwoBoneIK::StaticClass())
49 Вызывает UE::UAF::FEvaluationNotifiesTrait::UnregisterEvaluationHandler(UNotifyState_Alignment::StaticClass())
50 Вызывает UE::UAF::FEvaluationNotifiesTrait::UnregisterEvaluationHandler(UNotifyState_AlignToGround::StaticClass())
```

<a id="sym-242743"></a>

## UE::UAF::FEvaluationNotifiesTrait::FInstanceData::Destruct

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 48 · prototype

```
void UE::UAF::FEvaluationNotifiesTrait::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0243.md#sym-242715)

<a id="sym-242744"></a>

## UE::UAF::FEvaluationNotifiesTrait::AdvanceBy

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 69 · prototype

```
void UE::UAF::FEvaluationNotifiesTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

Комментарий исходника

```
ITimelinePlayer impl
```

<a id="sym-242745"></a>

## UE::UAF::FEvaluationNotifiesTrait::PostEvaluate

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 72 · prototype

```
void UE::UAF::FEvaluationNotifiesTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242712)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-242746"></a>

## UE::UAF::FEvaluationNotifiesTrait::RegisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 74 · prototype

```
void UE::UAF::FEvaluationNotifiesTrait::RegisterEvaluationHandler(UClass * NotifyType,UScriptStruct * Handler)
```

[Разбор связанной реализации](symbols-0243.md#sym-242713)

<a id="sym-242747"></a>

## UE::UAF::FEvaluationNotifiesTrait::UnregisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 75 · prototype

```
void UE::UAF::FEvaluationNotifiesTrait::UnregisterEvaluationHandler(UClass * NotifyType)
```

[Разбор связанной реализации](symbols-0243.md#sym-242714)

<a id="sym-242748"></a>

## FAnimNextEvaluationNotifiesTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 89 · prototype

```
FAnimNextEvaluationNotifiesTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextEvaluationNotifiesTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-242749"></a>

## FAnimNextEvaluationNotifiesTask::Execute

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 94 · prototype

```
void FAnimNextEvaluationNotifiesTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242717)

Комментарий исходника

```
Task entry point
```

<a id="sym-242750"></a>

## FEvaluationNotify_BaseInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 104 · function

```
void FEvaluationNotify_BaseInstance::Start()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-242751"></a>

## FEvaluationNotify_BaseInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 105 · function

```
void FEvaluationNotify_BaseInstance::Update(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & InstanceData,UE::UAF::FEvaluationVM & VM)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-242752"></a>

## FEvaluationNotify_BaseInstance::End

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 106 · function

```
void FEvaluationNotify_BaseInstance::End(UE::UAF::FEvaluationNotifiesTrait::FInstanceData & InstanceData)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-242753"></a>

## FEvaluationNotify_BaseInstance::~FEvaluationNotify_BaseInstance

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/AnimNext/EvaluationNotifiesTrait.h, строка 108 · function

```
FEvaluationNotify_BaseInstance::~FEvaluationNotify_BaseInstance()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-242754"></a>

## FEvaluationNotifyInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 22 · function

```
void FEvaluationNotifyInstance::Start(const UAnimSequenceBase * AnimationAsset)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-242755"></a>

## FEvaluationNotifyInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 23 · function

```
void FEvaluationNotifyInstance::Update(const UAnimSequenceBase * AnimationAsset,float CurrentTime,float DeltaTime,bool bIsMirrored,const UMirrorDataTable * MirrorDataTable,FTransform & RootBoneTransform,const TMap<FName,FTransform> & NamedTransforms,FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-242756"></a>

## FEvaluationNotifyInstance::End

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 25 · function

```
void FEvaluationNotifyInstance::End()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-242757"></a>

## FEvaluationNotifyInstance::~FEvaluationNotifyInstance

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 27 · function

```
FEvaluationNotifyInstance::~FEvaluationNotifyInstance()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-242758"></a>

## FAnimNode_EvaluationNotifies::Initialize_AnyThread

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 62 · prototype

```
void FAnimNode_EvaluationNotifies::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0243.md#sym-242721)

Комментарий исходника

```
FAnimNodeBase interface
```

<a id="sym-242759"></a>

## FAnimNode_EvaluationNotifies::GatherDebugData

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 63 · prototype

```
void FAnimNode_EvaluationNotifies::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0243.md#sym-242722)

<a id="sym-242760"></a>

## FAnimNode_EvaluationNotifies::UpdateInternal

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 67 · prototype

```
void FAnimNode_EvaluationNotifies::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0243.md#sym-242720)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-242761"></a>

## FAnimNode_EvaluationNotifies::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 68 · prototype

```
void FAnimNode_EvaluationNotifies::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0243.md#sym-242723)

<a id="sym-242762"></a>

## FAnimNode_EvaluationNotifies::IsValidToEvaluate

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 69 · function

```
bool FAnimNode_EvaluationNotifies::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-242763"></a>

## FAnimNode_EvaluationNotifies::RegisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 72 · prototype

```
void FAnimNode_EvaluationNotifies::RegisterEvaluationHandler(UClass * NotifyType,UScriptStruct * Handler)
```

[Разбор связанной реализации](symbols-0243.md#sym-242724)

<a id="sym-242764"></a>

## FAnimNode_EvaluationNotifies::UnregisterEvaluationHandler

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 73 · prototype

```
void FAnimNode_EvaluationNotifies::UnregisterEvaluationHandler(UClass * NotifyType)
```

[Разбор связанной реализации](symbols-0243.md#sym-242725)

<a id="sym-242765"></a>

## FAnimNode_EvaluationNotifies::GetEvaluationNotifiesFromAnimation

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNode_EvaluationNotifies.h, строка 76 · prototype

```
void FAnimNode_EvaluationNotifies::GetEvaluationNotifiesFromAnimation(const UAnimSequenceBase * Animation,TArray<FInstancedStruct> & OutNotifyInstances)
```

[Разбор связанной реализации](symbols-0243.md#sym-242719)

<a id="sym-242766"></a>

## UNotifyState_AlignmentBase::SetAlignOffset

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_Alignment.h, строка 114 · function

```
void UNotifyState_AlignmentBase::SetAlignOffset(FTransform NewTransform)
```

Выполняет присваивание AlignOffset из NewTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в AlignOffset значение NewTransform
```

<a id="sym-242767"></a>

## UNotifyState_Alignment::SetTransformName

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_Alignment.h, строка 151 · function

```
void UNotifyState_Alignment::SetTransformName(FName NewName)
```

Выполняет присваивание TransformName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в TransformName значение NewName
```

<a id="sym-242768"></a>

## FAlignmentNotifyInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_Alignment.h, строка 163 · prototype

```
void FAlignmentNotifyInstance::Start(const UAnimSequenceBase * AnimationAsset)
```

[Разбор связанной реализации](symbols-0243.md#sym-242728)

<a id="sym-242769"></a>

## FAlignmentNotifyInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_Alignment.h, строка 164 · prototype

```
void FAlignmentNotifyInstance::Update(const UAnimSequenceBase * AnimationAsset,float CurrentTime,float DeltaTime,bool bIsMirrored,const UMirrorDataTable * MirrorDataTable,FTransform & RootBoneTransform,const TMap<FName,FTransform> & NamedTransforms,FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0243.md#sym-242731)

<a id="sym-242770"></a>

## FAlignmentNotifyInstance::GetWeight

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_Alignment.h, строка 167 · prototype

```
float FAlignmentNotifyInstance::GetWeight(float CurrentTime,const FAlignmentWarpCurve & WarpCurve) const
```

[Разбор связанной реализации](symbols-0243.md#sym-242730)

<a id="sym-242771"></a>

## UNotifyState_AlignToGround::Serialize

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_Alignment.h, строка 190 · prototype

```
void UNotifyState_AlignToGround::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0243.md#sym-242732)

Комментарий исходника

```
UObject interface
```

<a id="sym-242772"></a>

## FTwoBoneIKNotifyInstance::FTwoBoneIKNotifyInstance

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_TwoBoneIK.h, строка 87 · function

```
FTwoBoneIKNotifyInstance::FTwoBoneIKNotifyInstance()
```

AST · строки 87–91

```
88 Инициализирует — : CachedUpperLimbIndex(INDEX_NONE) , CachedLowerLimbIndex(INDEX_NONE)
90 Пустое тело функции.
```

<a id="sym-242773"></a>

## FTwoBoneIKNotifyInstance::Start

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_TwoBoneIK.h, строка 96 · prototype

```
void FTwoBoneIKNotifyInstance::Start(const UAnimSequenceBase * AnimationAsset)
```

[Разбор связанной реализации](symbols-0243.md#sym-242733)

<a id="sym-242774"></a>

## FTwoBoneIKNotifyInstance::Update

Plugins/Experimental/EvaluationNotifies/Source/Runtime/Public/EvaluationNotifies/AnimNotifyState_TwoBoneIK.h, строка 97 · prototype

```
void FTwoBoneIKNotifyInstance::Update(const UAnimSequenceBase * AnimationAsset,float CurrentTime,float DeltaTime,bool bIsMirrored,const UMirrorDataTable * MirrorDataTable,FTransform & RootBoneTransform,const TMap<FName,FTransform> & NamedTransforms,FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0243.md#sym-242735)

<a id="sym-242775"></a>

## FFastGeoAsyncRenderStateJobQueue::FFastGeoAsyncRenderStateJobQueue

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 13 · prototype

```
FFastGeoAsyncRenderStateJobQueue::FFastGeoAsyncRenderStateJobQueue(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0244.md#sym-243576)

<a id="sym-242776"></a>

## FFastGeoAsyncRenderStateJobQueue::~FFastGeoAsyncRenderStateJobQueue

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 14 · prototype

```
FFastGeoAsyncRenderStateJobQueue::~FFastGeoAsyncRenderStateJobQueue()
```

[Разбор связанной реализации](symbols-0244.md#sym-243578)

<a id="sym-242777"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::FJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 29 · function

```
FFastGeoAsyncRenderStateJobQueue::FJob::FJob(UFastGeoContainer * InFastGeo,EJobType InType)
```

AST · строки 29–32

```
30 Инициализирует — : FastGeo(InFastGeo) , Type(InType)
32 Пустое тело функции.
```

<a id="sym-242778"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::IsValid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 34 · function

```
bool FFastGeoAsyncRenderStateJobQueue::FJob::IsValid() const
```

AST · строки 34–34

```
34 Возвращает ::IsValid(FastGeo)
```

<a id="sym-242779"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::Execute

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 35 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::FJob::Execute() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243591)

<a id="sym-242780"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::OnPostExecute_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 36 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::FJob::OnPostExecute_GameThread() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243592)

<a id="sym-242781"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::operator ==

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 38 · function

```
bool FFastGeoAsyncRenderStateJobQueue::FJob::operator ==(const FJob & Other) const
```

AST · строки 38–41

```
40 Возвращает (FastGeo == Other.FastGeo) && (Type == Other.Type)
```

<a id="sym-242782"></a>

## FFastGeoAsyncRenderStateJobQueue::GetTypeHash

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 43 · function

```
uint32 FFastGeoAsyncRenderStateJobQueue::GetTypeHash(const FJob & InJob)
```

Возвращает результат GetTypeHash с аргументами TPair<UFastGeoContainer*, EJobType>{InJob.FastGeo, InJob.Type}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetTypeHash(TPair<UFastGeoContainer*, EJobType>{InJob.FastGeo, InJob.Type})
```

<a id="sym-242783"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::Add

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 54 · function

```
void FFastGeoAsyncRenderStateJobQueue::FJobSet::Add(const FJob & Job)
```

Передаёт управление Jobs.Add с аргументами Job. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Jobs.Add(Job)
```

<a id="sym-242784"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::Remove

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 59 · function

```
int32 FFastGeoAsyncRenderStateJobQueue::FJobSet::Remove(const FJob & Job)
```

Возвращает результат Jobs.Remove с аргументами Job. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Jobs.Remove(Job)
```

<a id="sym-242785"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::IsEmpty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 64 · function

```
bool FFastGeoAsyncRenderStateJobQueue::FJobSet::IsEmpty() const
```

Возвращает результат Jobs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Jobs.IsEmpty()
```

<a id="sym-242786"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::Execute

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 69 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::FJobSet::Execute() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243589)

<a id="sym-242787"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::OnPostExecute_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 70 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::FJobSet::OnPostExecute_GameThread() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243590)

<a id="sym-242788"></a>

## FFastGeoAsyncRenderStateJobQueue::Tick

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 76 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::Tick(bool bForceWaitCompletion)
```

[Разбор связанной реализации](symbols-0244.md#sym-243588)

<a id="sym-242789"></a>

## FFastGeoAsyncRenderStateJobQueue::AddJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 77 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::AddJob(const FJob & Job)
```

[Разбор связанной реализации](symbols-0244.md#sym-243579)

<a id="sym-242790"></a>

## FFastGeoAsyncRenderStateJobQueue::IsCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 78 · prototype

```
bool FFastGeoAsyncRenderStateJobQueue::IsCompleted() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243582)

<a id="sym-242791"></a>

## FFastGeoAsyncRenderStateJobQueue::Launch

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 82 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::Launch()
```

[Разбор связанной реализации](symbols-0244.md#sym-243583)

<a id="sym-242792"></a>

## FFastGeoAsyncRenderStateJobQueue::WaitForAsyncTasksExecution

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 83 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::WaitForAsyncTasksExecution()
```

[Разбор связанной реализации](symbols-0244.md#sym-243587)

<a id="sym-242793"></a>

## FFastGeoAsyncRenderStateJobQueue::AreAsyncTasksExecuted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 84 · prototype

```
bool FFastGeoAsyncRenderStateJobQueue::AreAsyncTasksExecuted() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243581)

<a id="sym-242794"></a>

## FFastGeoAsyncRenderStateJobQueue::OnAsyncTasksExecuted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 85 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::OnAsyncTasksExecuted()
```

[Разбор связанной реализации](symbols-0244.md#sym-243580)

<a id="sym-242795"></a>

## FFastGeoAsyncRenderStateJobQueue::OnUpdateLevelStreamingDone

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 86 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::OnUpdateLevelStreamingDone()
```

[Разбор связанной реализации](symbols-0244.md#sym-243585)

<a id="sym-242796"></a>

## FFastGeoAsyncRenderStateJobQueue::TriggerIsReadyToRunAsyncTasksEvent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoAsyncRenderStateJobQueue.h, строка 87 · prototype

```
void FFastGeoAsyncRenderStateJobQueue::TriggerIsReadyToRunAsyncTasksEvent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243586)

<a id="sym-242797"></a>

## FFastGeoComponent::FFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 46 · prototype

```
FFastGeoComponent::FFastGeoComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243593)

<a id="sym-242798"></a>

## FFastGeoComponent::FFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 47 · prototype

```
FFastGeoComponent::FFastGeoComponent(const FFastGeoComponent & Other)
```

[Разбор связанной реализации](symbols-0244.md#sym-243594)

<a id="sym-242799"></a>

## FFastGeoComponent::~FFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 48 · prototype

```
FFastGeoComponent::~FFastGeoComponent()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242800"></a>

## FFastGeoComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 51 · prototype

```
void FFastGeoComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243595)

<a id="sym-242801"></a>

## FFastGeoComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 53 · prototype

```
void FFastGeoComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243605)

<a id="sym-242802"></a>

## FFastGeoComponent::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 54 · function

```
void FFastGeoComponent::InitializeDynamicProperties()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-242803"></a>

## FFastGeoComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 55 · prototype

```
void FFastGeoComponent::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0244.md#sym-243606)

<a id="sym-242804"></a>

## FFastGeoComponent::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 56 · prototype

```
UWorld * FFastGeoComponent::GetWorld() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243600)

<a id="sym-242805"></a>

## FFastGeoComponent::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 57 · prototype

```
FSceneInterface * FFastGeoComponent::GetScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243601)

<a id="sym-242806"></a>

## FFastGeoComponent::GetPhysicsScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 58 · prototype

```
FPhysScene * FFastGeoComponent::GetPhysicsScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243602)

<a id="sym-242807"></a>

## FFastGeoComponent::GetWorldTimeSeconds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 59 · prototype

```
float FFastGeoComponent::GetWorldTimeSeconds() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243603)

<a id="sym-242808"></a>

## FFastGeoComponent::GetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 60 · prototype

```
UFastGeoContainer * FFastGeoComponent::GetOwnerContainer() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243599)

<a id="sym-242809"></a>

## FFastGeoComponent::GetOwnerComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 61 · prototype

```
FFastGeoComponentCluster * FFastGeoComponent::GetOwnerComponentCluster() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243598)

<a id="sym-242810"></a>

## FFastGeoComponent::GetComponentIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 62 · function

```
int32 FFastGeoComponent::GetComponentIndex() const
```

AST · строки 62–62

```
62 Возвращает ComponentIndex
```

<a id="sym-242811"></a>

## FFastGeoComponent::GetDebugColor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 63 · prototype

```
FLinearColor FFastGeoComponent::GetDebugColor() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243604)

<a id="sym-242812"></a>

## FFastGeoComponent::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 67 · function

```
void FFastGeoComponent::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-242813"></a>

## FFastGeoComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 70 · function

```
void FFastGeoComponent::UpdateVisibility()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-242814"></a>

## FFastGeoComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 71 · prototype

```
bool FFastGeoComponent::ShouldComponentAddToRenderScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243616)

<a id="sym-242815"></a>

## FFastGeoComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 72 · function

```
void FFastGeoComponent::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-242816"></a>

## FFastGeoComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 73 · function

```
void FFastGeoComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-242817"></a>

## FFastGeoComponent::MarkRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 74 · prototype

```
void FFastGeoComponent::MarkRenderStateDirty(bool bEvenIfNotCreated)
```

[Разбор связанной реализации](symbols-0244.md#sym-243615)

<a id="sym-242818"></a>

## FFastGeoComponent::IsRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 75 · prototype

```
bool FFastGeoComponent::IsRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243614)

<a id="sym-242819"></a>

## FFastGeoComponent::IsRenderStateDelayed

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 76 · prototype

```
bool FFastGeoComponent::IsRenderStateDelayed() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243613)

<a id="sym-242820"></a>

## FFastGeoComponent::IsRenderStateCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 77 · prototype

```
bool FFastGeoComponent::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243612)

<a id="sym-242821"></a>

## FFastGeoComponent::IsCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 80 · function

```
bool FFastGeoComponent::IsCollisionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-242822"></a>

## FFastGeoComponent::GetBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 81 · function

```
UBodySetup * FFastGeoComponent::GetBodySetup() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–81

```
81 Возвращает nullptr
```

<a id="sym-242823"></a>

## FFastGeoComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 84 · function

```
void FFastGeoComponent::OnAsyncCreatePhysicsStateBegin_GameThread()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-242824"></a>

## FFastGeoComponent::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 85 · prototype

```
void FFastGeoComponent::OnAsyncCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243607)

<a id="sym-242825"></a>

## FFastGeoComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 86 · prototype

```
void FFastGeoComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243608)

<a id="sym-242826"></a>

## FFastGeoComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 87 · prototype

```
void FFastGeoComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243609)

<a id="sym-242827"></a>

## FFastGeoComponent::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 88 · prototype

```
void FFastGeoComponent::OnAsyncDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243610)

<a id="sym-242828"></a>

## FFastGeoComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 89 · prototype

```
void FFastGeoComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243611)

<a id="sym-242829"></a>

## FFastGeoComponent::GetBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 90 · function

```
void FFastGeoComponent::GetBodyInstances(TArray<FBodyInstance * > & OutBodyInstances)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-242830"></a>

## FFastGeoComponent::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 94 · prototype

```
bool FFastGeoComponent::ShouldPrecachePSOs() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243617)

Комментарий исходника

```
PSO Precaching interface
```

<a id="sym-242831"></a>

## FFastGeoComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 95 · function

```
void FFastGeoComponent::PrecachePSOs_Concurrent()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-242832"></a>

## FFastGeoComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 96 · prototype

```
FPSOPrecacheComponentData & FFastGeoComponent::GetPSOPrecacheComponentData()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-242833"></a>

## FFastGeoComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 97 · prototype

```
const FPSOPrecacheComponentData & FFastGeoComponent::GetPSOPrecacheComponentData() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-242834"></a>

## FFastGeoComponent::NeedsPSORecreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 99 · function

```
bool FFastGeoComponent::NeedsPSORecreate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-242835"></a>

## FFastGeoComponent::SetOwnerComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponent.h, строка 145 · prototype

```
void FFastGeoComponent::SetOwnerComponentCluster(FFastGeoComponentCluster * InOwner)
```

[Разбор связанной реализации](symbols-0244.md#sym-243597)

<a id="sym-242836"></a>

## FFastGeoComponentCluster::FFastGeoComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 34 · prototype

```
FFastGeoComponentCluster::FFastGeoComponentCluster(UFastGeoContainer * InOwner=nullptr,FName InName=NAME_None,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243618)

<a id="sym-242837"></a>

## FFastGeoComponentCluster::FFastGeoComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 36 · prototype

```
FFastGeoComponentCluster::FFastGeoComponentCluster(const FFastGeoComponentCluster & InOther)
```

[Разбор связанной реализации](symbols-0244.md#sym-243619)

<a id="sym-242838"></a>

## FFastGeoComponentCluster::~FFastGeoComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 38 · prototype

```
FFastGeoComponentCluster::~FFastGeoComponentCluster()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-242839"></a>

## FFastGeoComponentCluster::OnRegister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 39 · function

```
void FFastGeoComponentCluster::OnRegister()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-242840"></a>

## FFastGeoComponentCluster::OnUnregister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 40 · function

```
void FFastGeoComponentCluster::OnUnregister()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-242841"></a>

## FFastGeoComponentCluster::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 41 · prototype

```
void FFastGeoComponentCluster::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243621)

<a id="sym-242842"></a>

## FFastGeoComponentCluster::IsVisible

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 42 · function

```
bool FFastGeoComponentCluster::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-242843"></a>

## FFastGeoComponentCluster::GetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 44 · prototype

```
UFastGeoContainer * FFastGeoComponentCluster::GetOwnerContainer() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243627)

<a id="sym-242844"></a>

## FFastGeoComponentCluster::GetLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 45 · prototype

```
ULevel * FFastGeoComponentCluster::GetLevel() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243629)

<a id="sym-242845"></a>

## FFastGeoComponentCluster::GetComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 46 · prototype

```
FFastGeoComponent * FFastGeoComponentCluster::GetComponent(uint32 InComponentTypeID,int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-0244.md#sym-243628)

<a id="sym-242846"></a>

## FFastGeoComponentCluster::GetName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 47 · function

```
const FString & FFastGeoComponentCluster::GetName() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Name
```

<a id="sym-242847"></a>

## FFastGeoComponentCluster::GetComponentClusterIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 48 · function

```
int32 FFastGeoComponentCluster::GetComponentClusterIndex() const
```

AST · строки 48–48

```
48 Возвращает ComponentClusterIndex
```

<a id="sym-242848"></a>

## FFastGeoComponentCluster::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 49 · prototype

```
void FFastGeoComponentCluster::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0244.md#sym-243630)

<a id="sym-242849"></a>

## FFastGeoComponentCluster::HasComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 51 · prototype

```
bool FFastGeoComponentCluster::HasComponents() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243640)

<a id="sym-242850"></a>

## FFastGeoComponentCluster::AddComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 52 · prototype

```
FFastGeoComponent & FFastGeoComponentCluster::AddComponent(FFastGeoElementType InComponentType)
```

[Разбор связанной реализации](symbols-0244.md#sym-243639)

<a id="sym-242851"></a>

## FFastGeoComponentCluster::PreSave

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 55 · function

```
void FFastGeoComponentCluster::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-242852"></a>

## FFastGeoComponentCluster::SerializeWithComponentFilter

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 56 · prototype

```
void FFastGeoComponentCluster::SerializeWithComponentFilter(FArchive & Ar,TFunctionRef<bool (const FFastGeoComponent &)> ShouldSerializeComponent)
```

[Разбор связанной реализации](symbols-0244.md#sym-243642)

<a id="sym-242853"></a>

## FFastGeoComponentCluster::ForEachComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 60 · function

```
void FFastGeoComponentCluster::ForEachComponent(TFunc && InFunc) const
```

AST · строки 60–63

```
62 Вызывает ForEachComponent<const FFastGeoComponentCluster, const TComponent, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242854"></a>

## FFastGeoComponentCluster::ForEachComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 66 · function

```
void FFastGeoComponentCluster::ForEachComponent(TFunc && InFunc)
```

AST · строки 66–69

```
68 Вызывает ForEachComponent<FFastGeoComponentCluster, TComponent, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242855"></a>

## FFastGeoComponentCluster::ForEachComponentBreakable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 72 · function

```
bool FFastGeoComponentCluster::ForEachComponentBreakable(TFunc && InFunc) const
```

AST · строки 72–75

```
74 Возвращает ForEachComponentBreakable<const FFastGeoComponentCluster, const TComponent, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242856"></a>

## FFastGeoComponentCluster::ForEachComponentBreakable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 78 · function

```
bool FFastGeoComponentCluster::ForEachComponentBreakable(TFunc && InFunc)
```

AST · строки 78–81

```
80 Возвращает ForEachComponentBreakable<FFastGeoComponentCluster, TComponent, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242857"></a>

## FFastGeoComponentCluster::ForEachComponentArray

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 103 · function

```
void FFastGeoComponentCluster::ForEachComponentArray(Func && InFunc)
```

AST · строки 103–127

```
105 Объявляет — auto Call = [&InFunc](auto& Array) -> bool { if constexpr (std::is_same_v<decltype(InFunc(Array)), bool>) { return InFunc(Array); } else { InFunc(Array); return true; } };
118 Операция — Call(StaticMeshComponents) && Call(InstancedStaticMeshComponents) && Call(SkinnedMeshComponents) && Call(InstancedSkinnedMeshComponents) && Call(ProceduralISMComponents) && Call(DecalComponents) && Call(RectLightComponents) && Call(SpotLightComponents) && Call(PointLightComponents)
```

<a id="sym-242858"></a>

## FFastGeoComponentCluster::ForEachComponentArray::__anon3c6c71170102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 106 · function

```
bool FFastGeoComponentCluster::ForEachComponentArray::__anon3c6c71170102(auto& Array)
```

Лямбда AST · строки 106–116

```
105 Захват лямбды — [&InFunc]
107 Если (std::is_same_v<decltype(InFunc(Array)), bool>)
109   Возвращает InFunc(Array)
111 Иначе
113   Вызывает InFunc(Array)
114   Возвращает true
```

<a id="sym-242859"></a>

## FFastGeoComponentCluster::ForEachComponentArray

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 130 · function

```
void FFastGeoComponentCluster::ForEachComponentArray(Func && InFunc) const
```

AST · строки 130–136

```
132 Вызывает const_cast<FFastGeoComponentCluster*>(this)->ForEachComponentArray([&InFunc](auto& Array) -> decltype(InFunc(std::as_const(Array))) { return InFunc(std::as_const(Array)); })
```

<a id="sym-242860"></a>

## FFastGeoComponentCluster::ForEachComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 139 · function

```
void FFastGeoComponentCluster::ForEachComponent(ThisType * Self,TFunc && InFunc)
```

AST · строки 139–162

```
141 Вызывает Self->ForEachComponentArray([&InFunc](auto& InArray) { typedef typename TDecay<decltype(InArray)>::Type ArrayType; using TArrayComponent = typename ArrayType::ElementType; if constexpr (std::is_same<TComponent, FFastGeoComponent>::value) { for (auto& Component : InArray) { InFunc(Component); } } else if (TArrayComponent::Type.IsA(TComponent::Type)) { for (auto& Component : InArray) { checkSlow(Component.template IsA<TComponent>()); Forward<TFunc>(InFunc)(*(TComponent*)(&Component)); } } })
```

<a id="sym-242861"></a>

## FFastGeoComponentCluster::ForEachComponent::__anon3c6c71170202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 142 · function

```
FFastGeoComponentCluster::ForEachComponent::__anon3c6c71170202(auto& InArray)
```

Лямбда AST · строки 142–161

```
141 Захват лямбды — [&InFunc]
143 Операция — typedef typename TDecay<decltype(InArray)>::Type ArrayType;
144 Операция — using TArrayComponent = typename ArrayType::ElementType;
146 Если (std::is_same<TComponent, FFastGeoComponent>::value)
148   Перебор — for (auto& Component : InArray)
150     Вызывает InFunc(Component)
153 Иначе
153   Если (TArrayComponent::Type.IsA(TComponent::Type))
155     Перебор — for (auto& Component : InArray)
157       Вызывает checkSlow(Component.template IsA<TComponent>())
158       Вызывает Forward<TFunc>(InFunc)(*(TComponent*)(&Component))
```

<a id="sym-242862"></a>

## FFastGeoComponentCluster::ForEachComponentBreakable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 165 · function

```
bool FFastGeoComponentCluster::ForEachComponentBreakable(ThisType * Self,TFunc && InFunc)
```

AST · строки 165–199

```
167 Объявляет — bool bContinue = true;
168 Вызывает Self->ForEachComponentArray([&InFunc, &bContinue](auto& InArray) -> bool { typedef typename TDecay<decltype(InArray)>::Type ArrayType; using TArrayComponent = typename ArrayType::ElementType; if constexpr (std::is_same<TComponent, FFastGeoComponent>::value) { for (auto& Component : InArray) { if (!InFunc(Component)) { bContinue = false; return false; } } } else if (TArrayComponent::Type.IsA(TComponent::Type)) { for (auto& Component : InArray) { checkSlow(Component.template IsA<TComponent>()); if (!Forward<TFunc>(InFunc)(*(TComponent*)(&Component))) { bContinue = false; return false; } } } return true; })
198 Возвращает bContinue
```

<a id="sym-242863"></a>

## FFastGeoComponentCluster::ForEachComponentBreakable::__anon3c6c71170302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 169 · function

```
bool FFastGeoComponentCluster::ForEachComponentBreakable::__anon3c6c71170302(auto& InArray)
```

Лямбда AST · строки 169–197

```
168 Захват лямбды — [&InFunc, &bContinue]
170 Операция — typedef typename TDecay<decltype(InArray)>::Type ArrayType;
171 Операция — using TArrayComponent = typename ArrayType::ElementType;
173 Если (std::is_same<TComponent, FFastGeoComponent>::value)
175   Перебор — for (auto& Component : InArray)
177     Если (!InFunc(Component))
179       Записывает в bContinue значение false
180       Возвращает false
184 Иначе
184   Если (TArrayComponent::Type.IsA(TComponent::Type))
186     Перебор — for (auto& Component : InArray)
188       Вызывает checkSlow(Component.template IsA<TComponent>())
189       Если (!Forward<TFunc>(InFunc)(*(TComponent*)(&Component)))
191         Записывает в bContinue значение false
192         Возвращает false
196 Возвращает true
```

<a id="sym-242864"></a>

## FFastGeoComponentCluster::StripRenderOnlyComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 204 · prototype

```
int32 FFastGeoComponentCluster::StripRenderOnlyComponents()
```

[Разбор связанной реализации](symbols-0244.md#sym-243644)

<a id="sym-242865"></a>

## FFastGeoComponentCluster::ForceUpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 206 · prototype

```
void FFastGeoComponentCluster::ForceUpdateVisibility(const TArray<FFastGeoPrimitiveComponent * > & Components,int32 UpdateCounter)
```

[Разбор связанной реализации](symbols-0244.md#sym-243632)

<a id="sym-242866"></a>

## FFastGeoComponentCluster::ForceUpdateVisibilityOrDeferTask

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 207 · prototype

```
void FFastGeoComponentCluster::ForceUpdateVisibilityOrDeferTask(const TArray<FFastGeoPrimitiveComponent * > & Components,int32 UpdateCounter)
```

[Разбор связанной реализации](symbols-0244.md#sym-243633)

<a id="sym-242867"></a>

## FFastGeoComponentCluster::UpdateVisibility_Internal

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 208 · prototype

```
void FFastGeoComponentCluster::UpdateVisibility_Internal(TArray<FFastGeoPrimitiveComponent * > && ShowComponents,TArray<FFastGeoPrimitiveComponent * > && HideComponents,int32 UpdateCounter=0)
```

[Разбор связанной реализации](symbols-0244.md#sym-243635)

<a id="sym-242868"></a>

## FFastGeoComponentCluster::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 209 · prototype

```
void FFastGeoComponentCluster::InitializeDynamicProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243623)

<a id="sym-242869"></a>

## FFastGeoComponentCluster::SetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 210 · prototype

```
void FFastGeoComponentCluster::SetOwnerContainer(UFastGeoContainer * InOwner)
```

[Разбор связанной реализации](symbols-0244.md#sym-243625)

<a id="sym-242870"></a>

## FFastGeoComponentCluster::SetComponentClusterIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoComponentCluster.h, строка 211 · prototype

```
void FFastGeoComponentCluster::SetComponentClusterIndex(int32 InComponentClusterIndex)
```

[Разбор связанной реализации](symbols-0244.md#sym-243626)

<a id="sym-242871"></a>

## FFastGeoAsyncContext::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 56 · prototype

```
void FFastGeoAsyncContext::Initialize(UFastGeoContainer & Container)
```

[Разбор связанной реализации](symbols-0244.md#sym-243792)

<a id="sym-242872"></a>

## FFastGeoAsyncContext::Reset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 57 · function

```
void FFastGeoAsyncContext::Reset()
```

AST · строки 57–65

```
59 Записывает в bInitialized значение false
60 Записывает в World значение nullptr
61 Записывает в Scene значение nullptr
62 Записывает в PhysicsScene значение nullptr
63 Записывает в WorldSubsystem значение nullptr
64 Вызывает TimeSeconds.store(0.0f, std::memory_order_relaxed)
```

<a id="sym-242873"></a>

## FFastGeoAsyncContext::IsInitialized

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 66 · function

```
bool FFastGeoAsyncContext::IsInitialized() const
```

AST · строки 66–66

```
66 Возвращает bInitialized
```

<a id="sym-242874"></a>

## FFastGeoAsyncContext::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 68 · function

```
UWorld * FFastGeoAsyncContext::GetWorld() const
```

AST · строки 68–68

```
68 Вызывает check(bInitialized)
68 Возвращает World
```

<a id="sym-242875"></a>

## FFastGeoAsyncContext::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 69 · function

```
FSceneInterface * FFastGeoAsyncContext::GetScene() const
```

AST · строки 69–69

```
69 Вызывает check(bInitialized)
69 Возвращает Scene
```

<a id="sym-242876"></a>

## FFastGeoAsyncContext::GetPhysicsScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 70 · function

```
FPhysScene * FFastGeoAsyncContext::GetPhysicsScene() const
```

AST · строки 70–70

```
70 Вызывает check(bInitialized)
70 Возвращает PhysicsScene
```

<a id="sym-242877"></a>

## FFastGeoAsyncContext::GetWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 71 · function

```
UFastGeoWorldSubsystem * FFastGeoAsyncContext::GetWorldSubsystem() const
```

AST · строки 71–71

```
71 Вызывает check(bInitialized)
71 Возвращает WorldSubsystem
```

<a id="sym-242878"></a>

## FFastGeoAsyncContext::GetTimeSeconds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 72 · function

```
float FFastGeoAsyncContext::GetTimeSeconds() const
```

AST · строки 72–72

```
72 Вызывает check(bInitialized)
72 Возвращает TimeSeconds.load(std::memory_order_relaxed)
```

<a id="sym-242879"></a>

## FFastGeoAsyncContext::UpdateTimeSeconds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 73 · function

```
void FFastGeoAsyncContext::UpdateTimeSeconds(float InTime)
```

AST · строки 73–73

```
73 Вызывает check(bInitialized)
73 Вызывает TimeSeconds.store(InTime, std::memory_order_relaxed)
```

<a id="sym-242880"></a>

## FFastGeoMaterialPostLoadInit::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 91 · prototype

```
void FFastGeoMaterialPostLoadInit::Initialize(UFastGeoContainer & Container)
```

[Разбор связанной реализации](symbols-0244.md#sym-243793)

<a id="sym-242881"></a>

## FFastGeoMaterialPostLoadInit::IsInitialized

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 92 · function

```
bool FFastGeoMaterialPostLoadInit::IsInitialized() const
```

AST · строки 92–92

```
92 Возвращает bInitialized
```

<a id="sym-242882"></a>

## FFastGeoMaterialRelevanceInit::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 106 · prototype

```
void FFastGeoMaterialRelevanceInit::Initialize(UFastGeoContainer & Container)
```

[Разбор связанной реализации](symbols-0244.md#sym-243795)

<a id="sym-242883"></a>

## FFastGeoMaterialRelevanceInit::IsInitialized

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 107 · function

```
bool FFastGeoMaterialRelevanceInit::IsInitialized() const
```

AST · строки 107–107

```
107 Возвращает bInitialized
```

<a id="sym-242884"></a>

## FFastGeoComponentClusterPendingState::FPhysicsState::FPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 123 · function

```
FFastGeoComponentClusterPendingState::FPhysicsState::FPhysicsState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Reset()
```

<a id="sym-242885"></a>

## FFastGeoComponentClusterPendingState::FPhysicsState::Reset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 128 · function

```
void FFastGeoComponentClusterPendingState::FPhysicsState::Reset()
```

AST · строки 128–132

```
130 Записывает в ComponentsToProcess значение nullptr
131 Записывает в TotalNumProcessed значение 0
```

<a id="sym-242886"></a>

## FFastGeoComponentClusterPendingState::FPhysicsState::IsCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 134 · function

```
bool FFastGeoComponentClusterPendingState::FPhysicsState::IsCompleted() const
```

AST · строки 134–137

```
136 Возвращает !ComponentsToProcess || (TotalNumProcessed >= ComponentsToProcess->Num())
```

<a id="sym-242887"></a>

## FFastGeoComponentClusterPendingState::FFastGeoComponentClusterPendingState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 143 · function

```
FFastGeoComponentClusterPendingState::FFastGeoComponentClusterPendingState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Reset()
```

<a id="sym-242888"></a>

## FFastGeoComponentClusterPendingState::Reset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 148 · function

```
void FFastGeoComponentClusterPendingState::Reset()
```

AST · строки 148–155

```
150 Вызывает RenderState.Reset()
151 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
152   Вызывает PrecachePSOState.Reset()
154 Вызывает PhysicsState.Reset()
```

<a id="sym-242889"></a>

## FFastGeoComponentClusterPendingState::HasAnyPendingState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 157 · function

```
bool FFastGeoComponentClusterPendingState::HasAnyPendingState(bool bIncludePSOPrecaching=true) const
```

AST · строки 157–167

```
159 Объявляет — bool bHasAnyPendingState = !RenderState.IsCompleted() || !PhysicsState.IsCompleted();
160 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
161   Если (bIncludePSOPrecaching)
163     Обновляет bHasAnyPendingState операцией |= с !PrecachePSOState.IsCompleted()
166 Возвращает bHasAnyPendingState
```

<a id="sym-242890"></a>

## UFastGeoContainer::CreateRuntime

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 189 · prototype

```
FFastGeoCreateRuntimeResult UFastGeoContainer::CreateRuntime(UWorld * InWorld,FName InDebugName,TFunctionRef<void (FFastGeoComponentCluster &)> InInitCluster,bool bInCollectReferences=true)
```

[Разбор связанной реализации](symbols-0244.md#sym-243682)

Комментарий исходника

```
Creates a runtime FastGeoContainer and starts async registration.
The subsystem drives registration ticks automatically.
Subscribe to GetOnRegistered() for completion notification, or check IsFullyRegistered().

@param InWorld				World in which to create the container.
@param InDebugName			Debug name for the container and its component cluster.
@param InInitCluster			Callback to populate the component cluster with components.
@param bInCollectReferences	Whether to collect asset references via serialization archive. Pass false if the caller manages asset lifetimes externally.
							
@return Result containing the container and an ordered array of component pointers matching the components added in InInitCluster. Container is null on failure.
```

<a id="sym-242891"></a>

## UFastGeoContainer::DestroyRuntime

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 197 · prototype

```
void UFastGeoContainer::DestroyRuntime(UFastGeoContainer * InFastGeo)
```

[Разбор связанной реализации](symbols-0244.md#sym-243685)

Комментарий исходника

```
Destroys a runtime FastGeoContainer created by CreateRuntime.
Initiates async unregistration; the subsystem drives completion.

@param InFastGeo		The runtime container to destroy. Must satisfy IsRuntime().
```

<a id="sym-242892"></a>

## UFastGeoContainer::IsRuntime

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 200 · function

```
bool UFastGeoContainer::IsRuntime() const
```

Возвращает результат HasAnyFlags с аргументами RF_Transient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает HasAnyFlags(RF_Transient)
```

<a id="sym-242893"></a>

## UFastGeoContainer::Register

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 202 · prototype

```
void UFastGeoContainer::Register()
```

[Разбор связанной реализации](symbols-0244.md#sym-243668)

<a id="sym-242894"></a>

## UFastGeoContainer::Unregister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 203 · prototype

```
void UFastGeoContainer::Unregister()
```

[Разбор связанной реализации](symbols-0244.md#sym-243686)

<a id="sym-242895"></a>

## UFastGeoContainer::IsRegistering

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 204 · prototype

```
bool UFastGeoContainer::IsRegistering() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243672)

<a id="sym-242896"></a>

## UFastGeoContainer::IsRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 205 · prototype

```
bool UFastGeoContainer::IsRegistered() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243673)

<a id="sym-242897"></a>

## UFastGeoContainer::IsUnregistering

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 206 · prototype

```
bool UFastGeoContainer::IsUnregistering() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243675)

<a id="sym-242898"></a>

## UFastGeoContainer::IsUnregistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 207 · prototype

```
bool UFastGeoContainer::IsUnregistered() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243676)

<a id="sym-242899"></a>

## UFastGeoContainer::IsFullyRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 208 · prototype

```
bool UFastGeoContainer::IsFullyRegistered() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243674)

<a id="sym-242900"></a>

## UFastGeoContainer::IsFullyUnregistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 209 · prototype

```
bool UFastGeoContainer::IsFullyUnregistered() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243677)

<a id="sym-242901"></a>

## UFastGeoContainer::Tick

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 210 · prototype

```
void UFastGeoContainer::Tick(bool bWaitForCompletion=false)
```

[Разбор связанной реализации](symbols-0244.md#sym-243707)

<a id="sym-242902"></a>

## UFastGeoContainer::HasAnyPendingTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 211 · prototype

```
bool UFastGeoContainer::HasAnyPendingTasks(bool bIncludePSOPrecaching=true) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243708)

<a id="sym-242903"></a>

## UFastGeoContainer::HasAnyPendingRegistrationTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 214 · prototype

```
bool UFastGeoContainer::HasAnyPendingRegistrationTasks(bool bIncludePSOPrecaching=true) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243709)

Комментарий исходника

```
Returns true if registration-related tasks (create/destroy) are pending.
Excludes post-registration PSO recreate work (UseFallbackMaterialUntilPSOPrecached).
```

<a id="sym-242904"></a>

## UFastGeoContainer::HasAnyPendingCreateTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 215 · prototype

```
bool UFastGeoContainer::HasAnyPendingCreateTasks(bool bIncludePSOPrecaching=true) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243710)

<a id="sym-242905"></a>

## UFastGeoContainer::HasAnyPendingDestroyTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 216 · prototype

```
bool UFastGeoContainer::HasAnyPendingDestroyTasks() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243712)

<a id="sym-242906"></a>

## UFastGeoContainer::PrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 217 · prototype

```
void UFastGeoContainer::PrecachePSOs()
```

[Разбор связанной реализации](symbols-0244.md#sym-243785)

<a id="sym-242907"></a>

## UFastGeoContainer::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 218 · prototype

```
UWorld * UFastGeoContainer::GetWorld() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243717)

<a id="sym-242908"></a>

## UFastGeoContainer::GetLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 219 · prototype

```
ULevel * UFastGeoContainer::GetLevel() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243716)

<a id="sym-242909"></a>

## UFastGeoContainer::GetComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 220 · prototype

```
FFastGeoComponentCluster * UFastGeoContainer::GetComponentCluster(uint32 InComponentClusterTypeID,int32 InComponentClusterIndex)
```

[Разбор связанной реализации](symbols-0244.md#sym-243713)

<a id="sym-242910"></a>

## UFastGeoContainer::GetPrimitiveComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 222 · prototype

```
TArray<IPrimitiveComponent * > UFastGeoContainer::GetPrimitiveComponents() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243714)

<a id="sym-242911"></a>

## UFastGeoContainer::GetStaticMeshComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 223 · prototype

```
TArray<IStaticMeshComponent * > UFastGeoContainer::GetStaticMeshComponents() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243715)

<a id="sym-242912"></a>

## UFastGeoContainer::BeginDestroy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 226 · prototype

```
void UFastGeoContainer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0244.md#sym-243755)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-242913"></a>

## UFastGeoContainer::IsReadyForFinishDestroy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 227 · prototype

```
bool UFastGeoContainer::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0244.md#sym-243758)

<a id="sym-242914"></a>

## UFastGeoContainer::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 228 · prototype

```
void UFastGeoContainer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243775)

<a id="sym-242915"></a>

## UFastGeoContainer::PreSave

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 230 · prototype

```
void UFastGeoContainer::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0244.md#sym-243767)

<a id="sym-242916"></a>

## UFastGeoContainer::ResolvePhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 235 · prototype

```
IPhysicsBodyInstanceOwner * UFastGeoContainer::ResolvePhysicsBodyInstanceOwner(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-0244.md#sym-243816)

Комментарий исходника

```
~Begin IPhysicsBodyInstanceOwnerResolver
```

<a id="sym-242917"></a>

## UFastGeoContainer::IsUsingSurrogateComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 238 · prototype

```
bool UFastGeoContainer::IsUsingSurrogateComponents() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243817)

<a id="sym-242918"></a>

## UFastGeoContainer::GetSurrogateActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 239 · prototype

```
AFastGeoSurrogateActor * UFastGeoContainer::GetSurrogateActor() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243818)

<a id="sym-242919"></a>

## UFastGeoContainer::AddComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 241 · prototype

```
void UFastGeoContainer::AddComponentCluster(FFastGeoComponentCluster * ComponentCluster)
```

[Разбор связанной реализации](symbols-0244.md#sym-243759)

<a id="sym-242920"></a>

## UFastGeoContainer::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 243 · prototype

```
void UFastGeoContainer::InitializeDynamicProperties(bool bInitForPlay=false)
```

[Разбор связанной реализации](symbols-0244.md#sym-243798)

<a id="sym-242921"></a>

## UFastGeoContainer::OnPrecachePSOsBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 245 · prototype

```
void UFastGeoContainer::OnPrecachePSOsBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243780)

<a id="sym-242922"></a>

## UFastGeoContainer::OnPrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 246 · prototype

```
void UFastGeoContainer::OnPrecachePSOs_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243781)

<a id="sym-242923"></a>

## UFastGeoContainer::OnPrecachePSOsEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 247 · prototype

```
void UFastGeoContainer::OnPrecachePSOsEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243784)

<a id="sym-242924"></a>

## UFastGeoContainer::OnCreateRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 249 · prototype

```
void UFastGeoContainer::OnCreateRenderStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243729)

<a id="sym-242925"></a>

## UFastGeoContainer::OnCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 250 · prototype

```
void UFastGeoContainer::OnCreateRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243735)

<a id="sym-242926"></a>

## UFastGeoContainer::OnCreateRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 251 · prototype

```
void UFastGeoContainer::OnCreateRenderStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243737)

<a id="sym-242927"></a>

## UFastGeoContainer::OnComponentPSOPrecacheCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 258 · prototype

```
void UFastGeoContainer::OnComponentPSOPrecacheCompleted(FFastGeoComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243738)

Комментарий исходника

```
Called from PSO precache completion callback. Routes to the appropriate path:
- DelayUntilPSOPrecached: moves component to ready set for deferred create.
- UseFallbackMaterialUntilPSOPrecached: pushes to recreate queue for material swap.
- Otherwise: no-op (early completion detected by CheckPSODeferredReadiness polling).
```

<a id="sym-242928"></a>

## UFastGeoContainer::OnPSODeferredReady

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 261 · prototype

```
void UFastGeoContainer::OnPSODeferredReady(FFastGeoComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243739)

Комментарий исходника

```
DelayUntilPSOPrecached: deferred proxy creation for components whose PSOs were not ready.
```

<a id="sym-242929"></a>

## UFastGeoContainer::OnDeferredCreateRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 262 · prototype

```
void UFastGeoContainer::OnDeferredCreateRenderStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243743)

<a id="sym-242930"></a>

## UFastGeoContainer::OnDeferredCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 263 · prototype

```
void UFastGeoContainer::OnDeferredCreateRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243744)

<a id="sym-242931"></a>

## UFastGeoContainer::OnDeferredCreateRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 264 · prototype

```
void UFastGeoContainer::OnDeferredCreateRenderStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243745)

<a id="sym-242932"></a>

## UFastGeoContainer::CheckPSODeferredReadiness

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 274 · prototype

```
void UFastGeoContainer::CheckPSODeferredReadiness(bool bPollPending=false)
```

[Разбор связанной реализации](symbols-0244.md#sym-243740)

Комментарий исходника

```
Checks if deferred components are ready for proxy creation and triggers a deferred create pass.
bPollPending: when true, polls IsPSOPrecaching() on pending components to detect lost PSO callbacks (safety net).
Called with bPollPending=true from:
- WorldSubsystem::Tick (periodic safety net poll)
- OnCreateRenderStateEnd_GameThread (detect callbacks that fired before parking)
- OnDeferredCreateRenderStateEnd_GameThread (re-check after batch completes)
Called with bPollPending=false from:
- OnPSODeferredReady (per-callback, skips O(n) poll).
```

<a id="sym-242933"></a>

## UFastGeoContainer::RoutePSORecreateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 277 · prototype

```
void UFastGeoContainer::RoutePSORecreateComponent(FFastGeoComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243748)

Комментарий исходника

```
UseFallbackMaterialUntilPSOPrecached: recreate proxy with real material once PSOs are ready.
```

<a id="sym-242934"></a>

## UFastGeoContainer::PushPSORecreateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 278 · prototype

```
void UFastGeoContainer::PushPSORecreateComponent(FFastGeoComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243749)

<a id="sym-242935"></a>

## UFastGeoContainer::OnRecreateRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 279 · prototype

```
void UFastGeoContainer::OnRecreateRenderStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243751)

<a id="sym-242936"></a>

## UFastGeoContainer::OnRecreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 280 · prototype

```
void UFastGeoContainer::OnRecreateRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243752)

<a id="sym-242937"></a>

## UFastGeoContainer::OnRecreateRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 281 · prototype

```
void UFastGeoContainer::OnRecreateRenderStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243753)

<a id="sym-242938"></a>

## UFastGeoContainer::HasPSODeferredComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 283 · function

```
bool UFastGeoContainer::HasPSODeferredComponents() const
```

AST · строки 283–283

```
283 Возвращает !PSODeferredPendingComponents.IsEmpty() || !PSODeferredReadyComponents.IsEmpty()
```

<a id="sym-242939"></a>

## UFastGeoContainer::HasAnyPendingRecreateTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 284 · prototype

```
bool UFastGeoContainer::HasAnyPendingRecreateTasks() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243711)

<a id="sym-242940"></a>

## UFastGeoContainer::OnDestroyRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 287 · prototype

```
void UFastGeoContainer::OnDestroyRenderStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243730)

<a id="sym-242941"></a>

## UFastGeoContainer::OnDestroyRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 288 · prototype

```
void UFastGeoContainer::OnDestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243736)

<a id="sym-242942"></a>

## UFastGeoContainer::OnDestroyRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 289 · prototype

```
void UFastGeoContainer::OnDestroyRenderStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243754)

<a id="sym-242943"></a>

## UFastGeoContainer::OnCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 291 · prototype

```
void UFastGeoContainer::OnCreatePhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243802)

<a id="sym-242944"></a>

## UFastGeoContainer::OnDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 292 · prototype

```
void UFastGeoContainer::OnDestroyPhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243803)

<a id="sym-242945"></a>

## UFastGeoContainer::AllowsAsyncPhysicsStateCreation

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 295 · prototype

```
bool UFastGeoContainer::AllowsAsyncPhysicsStateCreation() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243804)

Комментарий исходника

```
~ Begin IAsyncPhysicsStateProcessor
```

<a id="sym-242946"></a>

## UFastGeoContainer::AllowsAsyncPhysicsStateDestruction

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 296 · prototype

```
bool UFastGeoContainer::AllowsAsyncPhysicsStateDestruction() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243805)

<a id="sym-242947"></a>

## UFastGeoContainer::IsAsyncPhysicsStateCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 297 · prototype

```
bool UFastGeoContainer::IsAsyncPhysicsStateCreated() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243806)

<a id="sym-242948"></a>

## UFastGeoContainer::GetAsyncPhysicsStateObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 298 · prototype

```
UObject * UFastGeoContainer::GetAsyncPhysicsStateObject() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243807)

<a id="sym-242949"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 299 · prototype

```
void UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-0244.md#sym-243808)

<a id="sym-242950"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 300 · prototype

```
bool UFastGeoContainer::OnAsyncCreatePhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-0244.md#sym-243810)

<a id="sym-242951"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 301 · prototype

```
void UFastGeoContainer::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243811)

<a id="sym-242952"></a>

## UFastGeoContainer::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 302 · prototype

```
void UFastGeoContainer::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-0244.md#sym-243812)

<a id="sym-242953"></a>

## UFastGeoContainer::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 303 · prototype

```
bool UFastGeoContainer::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-0244.md#sym-243813)

<a id="sym-242954"></a>

## UFastGeoContainer::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 304 · prototype

```
void UFastGeoContainer::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243814)

<a id="sym-242955"></a>

## UFastGeoContainer::CollectBodySetupsWithPhysicsMeshesToCreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 305 · prototype

```
void UFastGeoContainer::CollectBodySetupsWithPhysicsMeshesToCreate(TSet<UBodySetup * > & OutBodySetups) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243815)

<a id="sym-242956"></a>

## UFastGeoContainer::ForEachComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 309 · function

```
void UFastGeoContainer::ForEachComponentCluster(TFunc && InFunc) const
```

AST · строки 309–312

```
311 Вызывает ForEachComponentCluster<const UFastGeoContainer, const TComponentCluster, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242957"></a>

## UFastGeoContainer::ForEachComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 315 · function

```
void UFastGeoContainer::ForEachComponentCluster(TFunc && InFunc)
```

AST · строки 315–318

```
317 Вызывает ForEachComponentCluster<UFastGeoContainer, TComponentCluster, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242958"></a>

## UFastGeoContainer::ForEachComponentClusterBreakable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 321 · function

```
bool UFastGeoContainer::ForEachComponentClusterBreakable(TFunc && InFunc) const
```

AST · строки 321–324

```
323 Возвращает ForEachComponentClusterBreakable<const UFastGeoContainer, const TComponentCluster, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242959"></a>

## UFastGeoContainer::ForEachComponentClusterBreakable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 327 · function

```
bool UFastGeoContainer::ForEachComponentClusterBreakable(TFunc && InFunc)
```

AST · строки 327–330

```
329 Возвращает ForEachComponentClusterBreakable<UFastGeoContainer, TComponentCluster, TFunc>(this, Forward<TFunc>(InFunc))
```

<a id="sym-242960"></a>

## UFastGeoContainer::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 332 · prototype

```
UFastGeoContainer::DECLARE_MULTICAST_DELEGATE(FOnRegistered)
```

Явное объявление · строки 332–332

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegistered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-242961"></a>

## UFastGeoContainer::GetOnRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 333 · function

```
FOnRegistered & UFastGeoContainer::GetOnRegistered()
```

Границы Ctags · строки 333–333

```
333 Возвращает OnRegistered
```

<a id="sym-242962"></a>

## UFastGeoContainer::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 335 · prototype

```
UFastGeoContainer::DECLARE_MULTICAST_DELEGATE(FOnUnregistered)
```

Явное объявление · строки 335–335

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnregistered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-242963"></a>

## UFastGeoContainer::GetOnUnregistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 336 · function

```
FOnUnregistered & UFastGeoContainer::GetOnUnregistered()
```

Границы Ctags · строки 336–336

```
336 Возвращает OnUnregistered
```

<a id="sym-242964"></a>

## UFastGeoContainer::GetWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 373 · prototype

```
UFastGeoWorldSubsystem * UFastGeoContainer::GetWorldSubsystem() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243718)

Комментарий исходника

```
Worker-safe accessors that route through the GT-populated FFastGeoAsyncContext when initialized.
Component code on async render-state workers must use these instead of GetWorld()->GetSubsystem...,
World->Scene, GetWorld()->GetPhysicsScene(), or GetWorld()->GetTimeSeconds() to avoid touching
GT-mutable engine state from a generic worker thread.
```

<a id="sym-242965"></a>

## UFastGeoContainer::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 374 · prototype

```
FSceneInterface * UFastGeoContainer::GetScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243719)

<a id="sym-242966"></a>

## UFastGeoContainer::GetPhysicsScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 375 · prototype

```
FPhysScene * UFastGeoContainer::GetPhysicsScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243720)

<a id="sym-242967"></a>

## UFastGeoContainer::GetWorldTimeSeconds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 376 · prototype

```
float UFastGeoContainer::GetWorldTimeSeconds() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243721)

<a id="sym-242968"></a>

## UFastGeoContainer::OnCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 380 · prototype

```
void UFastGeoContainer::OnCreated(bool bCollectReferences=true)
```

[Разбор связанной реализации](symbols-0244.md#sym-243774)

<a id="sym-242969"></a>

## UFastGeoContainer::InitializePrerequisites

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 381 · prototype

```
void UFastGeoContainer::InitializePrerequisites()
```

[Разбор связанной реализации](symbols-0244.md#sym-243797)

<a id="sym-242970"></a>

## UFastGeoContainer::ForEachMaterialAsset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 382 · prototype

```
void UFastGeoContainer::ForEachMaterialAsset(TFunctionRef<void (UMaterialInterface *)> Func)
```

[Разбор связанной реализации](symbols-0244.md#sym-243786)

<a id="sym-242971"></a>

## UFastGeoContainer::BuildMaterialAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 383 · prototype

```
void UFastGeoContainer::BuildMaterialAssets()
```

[Разбор связанной реализации](symbols-0244.md#sym-243787)

<a id="sym-242972"></a>

## UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 385 · prototype

```
void UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets()
```

[Разбор связанной реализации](symbols-0244.md#sym-243778)

<a id="sym-242973"></a>

## UFastGeoContainer::CacheMaterialAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 386 · prototype

```
void UFastGeoContainer::CacheMaterialAssets()
```

[Разбор связанной реализации](symbols-0244.md#sym-243791)

<a id="sym-242974"></a>

## UFastGeoContainer::StartCreatePhysicsStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 389 · prototype

```
void UFastGeoContainer::StartCreatePhysicsStateWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243695)

<a id="sym-242975"></a>

## UFastGeoContainer::StartDestroyPhysicsStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 390 · prototype

```
void UFastGeoContainer::StartDestroyPhysicsStateWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243696)

<a id="sym-242976"></a>

## UFastGeoContainer::TickPhysicsWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 391 · prototype

```
void UFastGeoContainer::TickPhysicsWork(bool bWaitForCompletion)
```

[Разбор связанной реализации](symbols-0244.md#sym-243697)

<a id="sym-242977"></a>

## UFastGeoContainer::StartPrecachePSOWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 393 · prototype

```
void UFastGeoContainer::StartPrecachePSOWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243698)

<a id="sym-242978"></a>

## UFastGeoContainer::StartCreateRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 394 · prototype

```
void UFastGeoContainer::StartCreateRenderStateWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243699)

<a id="sym-242979"></a>

## UFastGeoContainer::StartDestroyRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 395 · prototype

```
void UFastGeoContainer::StartDestroyRenderStateWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243700)

<a id="sym-242980"></a>

## UFastGeoContainer::ExecuteCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 397 · prototype

```
void UFastGeoContainer::ExecuteCreateRenderState_Concurrent(FFastGeoRenderStateBatch & State)
```

[Разбор связанной реализации](symbols-0244.md#sym-243731)

<a id="sym-242981"></a>

## UFastGeoContainer::ForceCreateDeferredComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 399 · prototype

```
void UFastGeoContainer::ForceCreateDeferredComponents()
```

[Разбор связанной реализации](symbols-0244.md#sym-243741)

<a id="sym-242982"></a>

## UFastGeoContainer::StartDeferredCreateRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 400 · prototype

```
void UFastGeoContainer::StartDeferredCreateRenderStateWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243742)

<a id="sym-242983"></a>

## UFastGeoContainer::StartRecreateRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 401 · prototype

```
void UFastGeoContainer::StartRecreateRenderStateWork()
```

[Разбор связанной реализации](symbols-0244.md#sym-243750)

<a id="sym-242984"></a>

## UFastGeoContainer::TickDeferredCreate_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 402 · prototype

```
bool UFastGeoContainer::TickDeferredCreate_Sync(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-0244.md#sym-243746)

<a id="sym-242985"></a>

## UFastGeoContainer::TickRenderWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 404 · prototype

```
void UFastGeoContainer::TickRenderWork(bool bWaitForCompletion)
```

[Разбор связанной реализации](symbols-0244.md#sym-243705)

<a id="sym-242986"></a>

## UFastGeoContainer::TickRenderWork_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 405 · prototype

```
void UFastGeoContainer::TickRenderWork_Sync(bool bWaitForCompletion)
```

[Разбор связанной реализации](symbols-0244.md#sym-243706)

<a id="sym-242987"></a>

## UFastGeoContainer::TickPrecachePSO_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 406 · prototype

```
bool UFastGeoContainer::TickPrecachePSO_Sync(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-0244.md#sym-243690)

<a id="sym-242988"></a>

## UFastGeoContainer::TickCreateRenderState_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 407 · prototype

```
bool UFastGeoContainer::TickCreateRenderState_Sync(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-0244.md#sym-243692)

<a id="sym-242989"></a>

## UFastGeoContainer::TickDestroyRenderState_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 408 · prototype

```
bool UFastGeoContainer::TickDestroyRenderState_Sync(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-0244.md#sym-243694)

<a id="sym-242990"></a>

## UFastGeoContainer::IsPrecachePSOCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 409 · prototype

```
bool UFastGeoContainer::IsPrecachePSOCompleted() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243701)

<a id="sym-242991"></a>

## UFastGeoContainer::IsInitialCreateRenderStatePassCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 414 · prototype

```
bool UFastGeoContainer::IsInitialCreateRenderStatePassCompleted() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243702)

Комментарий исходника

```
Returns true when all components in the current create pass have been attempted.
Components whose proxy was deferred (e.g., DelayUntilPSOPrecached) are counted as attempted.
Use IsCreateRenderStateFullyCompleted() to check if all proxies actually exist.
```

<a id="sym-242992"></a>

## UFastGeoContainer::IsCreateRenderStateFullyCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 417 · prototype

```
bool UFastGeoContainer::IsCreateRenderStateFullyCompleted() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243703)

Комментарий исходника

```
Returns true when all render state creation is truly done, including PSO-deferred proxies.
```

<a id="sym-242993"></a>

## UFastGeoContainer::IsDestroyRenderStateCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 419 · prototype

```
bool UFastGeoContainer::IsDestroyRenderStateCompleted() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243704)

<a id="sym-242994"></a>

## UFastGeoContainer::CollectAssetReferences

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 421 · prototype

```
void UFastGeoContainer::CollectAssetReferences()
```

[Разбор связанной реализации](symbols-0244.md#sym-243773)

<a id="sym-242995"></a>

## UFastGeoContainer::SerializeComponentClusters

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 422 · prototype

```
void UFastGeoContainer::SerializeComponentClusters(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243776)

<a id="sym-242996"></a>

## UFastGeoContainer::SerializeComponentClustersWithFilter

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 424 · prototype

```
void UFastGeoContainer::SerializeComponentClustersWithFilter(FArchive & Ar,TFunctionRef<bool (const FFastGeoComponent &)> ShouldSerializeComponent)
```

[Разбор связанной реализации](symbols-0244.md#sym-243777)

<a id="sym-242997"></a>

## UFastGeoContainer::RegisterToNavigationSystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 426 · prototype

```
void UFastGeoContainer::RegisterToNavigationSystem()
```

[Разбор связанной реализации](symbols-0244.md#sym-243723)

<a id="sym-242998"></a>

## UFastGeoContainer::UnregisterFromNavigationSystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 427 · prototype

```
void UFastGeoContainer::UnregisterFromNavigationSystem()
```

[Разбор связанной реализации](symbols-0244.md#sym-243728)

<a id="sym-242999"></a>

## UFastGeoContainer::OnNavigationInitDone

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 428 · prototype

```
void UFastGeoContainer::OnNavigationInitDone(const UNavigationSystemBase & NavSys)
```

[Разбор связанной реализации](symbols-0244.md#sym-243722)

<a id="sym-243000"></a>

## UFastGeoContainer::RegisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 429 · prototype

```
void UFastGeoContainer::RegisterBodyInstances()
```

[Разбор связанной реализации](symbols-0244.md#sym-243819)

