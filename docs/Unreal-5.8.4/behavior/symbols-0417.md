# Записи 416001–417000

[По модулям](README.md) · [Предыдущий том](symbols-0416.md) · [Следующий том](symbols-0418.md)

<a id="sym-416001"></a>

## GLTF::FExtensionsHandler::SetupAssetExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 235 · function

```
void GLTF::FExtensionsHandler::SetupAssetExtensions(const FJsonObject & Object,const FString & InResourcesPath) const
```

AST · строки 235–274

```
237 Объявляет — const TSharedPtr<FJsonObject>& ExtensionsObj = GetExtensions(Object);
239 Если (!ExtensionsObj.IsValid())
241   Завершает вызов без значения
245 Вызывает SetupLightExtensions(Object, InResourcesPath)
249 Если (ExtensionsObj->HasTypedField<EJson::Object>(GLTF::ToString(GLTF::EExtension::KHR_MaterialsVariants)))
251   Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsVariants)
253   Объявляет — TSharedPtr<FJsonObject> VariantsObj = ExtensionsObj->GetObjectField(GLTF::ToString(GLTF::EExtension::KHR_MaterialsVariants));
254   Объявляет — uint32 VariantsCount = ArraySize(*VariantsObj, TEXT("variants"));
255   Если (VariantsCount > 0)
257     Вызывает Asset->Variants.Reserve(VariantsCount)
258     Перебор — for (const TSharedPtr<FJsonValue>& Value : VariantsObj->GetArrayField(TEXT("variants")))
260       Объявляет — const TSharedPtr<FJsonObject>& NameObj = Value->AsObject();
261       Объявляет — const FString Name = NameObj->GetStringField(TEXT("name"));
262       Вызывает Asset->Variants.Add(Name)
267 Объявляет — TArray<FString> SupportedExtensions;
268 Вызывает SupportedExtensions.Append(MaterialsExtensions)
269 Вызывает SupportedExtensions.Add(GLTF::ToString(GLTF::EExtension::KHR_Lights))
270 Вызывает SupportedExtensions.Add(GLTF::ToString(GLTF::EExtension::KHR_LightsPunctual))
271 Вызывает SupportedExtensions.Add(GLTF::ToString(GLTF::EExtension::EXT_LightsIES))
273 Вызывает CheckExtensions(Object, SupportedExtensions)
```

<a id="sym-416002"></a>

## GLTF::FExtensionsHandler::SetupMaterialExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 276 · function

```
void GLTF::FExtensionsHandler::SetupMaterialExtensions(const FJsonObject & Object,FMaterial & Material) const
```

AST · строки 276–496

```
278 Если (!Object.HasTypedField<EJson::Object>(TEXT("extensions")))
280   Завершает вызов без значения
283 Объявляет — static const TArray<EExtension> Extensions = { EExtension::KHR_MaterialsPbrSpecularGlossiness, EExtension::KHR_MaterialsUnlit, EExtension::KHR_MaterialsClearCoat, EExtension::KHR_MaterialsTransmission, EExtension::KHR_MaterialsSheen, EExtension::KHR_MaterialsIOR, EExtension::KHR_MaterialsSpecular, EExtension::KHR_MaterialsEmissiveStrength, EExtension::KHR_MaterialsIridescence, EExtension::KHR_MaterialsAnisotropy, EExtension::KHR_MaterialsVolume, EExtension::MSFT_PackingOcclusionRoughnessMetallic, EExtension::MSFT_PackingNormalRoughnessMetallic };
298 Объявляет — TArray<FString> ExtensionsStringified;
299 Цикл — for (size_t ExtensionIndex = 0; ExtensionIndex < Extensions.Num(); ExtensionIndex++)
301   Вызывает ExtensionsStringified.Add(GLTF::ToString(Extensions[ExtensionIndex]))
304 Объявляет — const FJsonObject& ExtensionsObj = *Object.GetObjectField(TEXT("extensions"));
305 Цикл — for (int32 Index = 0; Index < Extensions.Num(); ++Index)
307   Объявляет — const FString ExtensionName = ExtensionsStringified[Index];
308   Если (!ExtensionsObj.HasTypedField<EJson::Object>(ExtensionName))
309     Переходит к следующей итерации — continue;
311   Объявляет — const FJsonObject& ExtObj = *ExtensionsObj.GetObjectField(ExtensionName);
313   Объявляет — const EExtension Extension = Extensions[Index];
314   Выбор ветви — switch (Extension)
316     Ветка EExtension::KHR_MaterialsPbrSpecularGlossiness
318       Объявляет — const FJsonObject& PBR = ExtObj;
319       Вызывает GLTF::SetTextureMap(PBR, TEXT("diffuseTexture"), nullptr, Asset->Textures, Material.BaseColor, Messages)
320       Записывает в Material.BaseColorFactor значение FVector4f(GetVec4(PBR, TEXT("diffuseFactor"), FVector4(1.0f, 1.0f, 1.0f, 1.0f)))
322       Вызывает GLTF::SetTextureMap(PBR, TEXT("specularGlossinessTexture"), nullptr, Asset->Textures, Material.SpecularGlossiness.Map, Messages)
323       Записывает в Material.SpecularGlossiness.SpecularFactor значение GetVec3(PBR, TEXT("specularFactor"), FVector(1.0f))
324       Записывает в Material.SpecularGlossiness.GlossinessFactor значение GetScalar(PBR, TEXT("glossinessFactor"), 1.0f)
326       Записывает в Material.ShadingModel значение FMaterial::EShadingModel::SpecularGlossiness
328       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsPbrSpecularGlossiness)
330       Выходит из ближайшего цикла или switch — break;
331     Ветка EExtension::KHR_MaterialsUnlit
333       Записывает в Material.bIsUnlitShadingModel значение true
334       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsUnlit)
336       Выходит из ближайшего цикла или switch — break;
337     Ветка EExtension::KHR_MaterialsClearCoat
339       Объявляет — const FJsonObject& ClearCoat = ExtObj;
341       Записывает в Material.bHasClearCoat значение true
343       Записывает в Material.ClearCoat.ClearCoatFactor значение GetScalar(ClearCoat, TEXT("clearcoatFactor"), 0.0f)
344       Вызывает GLTF::SetTextureMap(ClearCoat, TEXT("clearcoatTexture"), nullptr, Asset->Textures, Material.ClearCoat.ClearCoatMap, Messages)
346       Записывает в Material.ClearCoat.Roughness значение GetScalar(ClearCoat, TEXT("clearcoatRoughnessFactor"), 0.0f)
347       Вызывает GLTF::SetTextureMap(ClearCoat, TEXT("clearcoatRoughnessTexture"), nullptr, Asset->Textures, Material.ClearCoat.RoughnessMap, Messages)
349       Записывает в Material.ClearCoat.NormalMapUVScale значение GLTF::SetTextureMap(ClearCoat, TEXT("clearcoatNormalTexture"), TEXT("scale"), Asset->Textures, Material.ClearCoat.NormalMap, Messages)
351       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsClearCoat)
353       Выходит из ближайшего цикла или switch — break;
354     Ветка EExtension::KHR_MaterialsTransmission
356       Объявляет — const FJsonObject& Transm = ExtObj;
358       Записывает в Material.bHasTransmission значение true
360       Записывает в Material.Transmission.TransmissionFactor значение GetScalar(Transm, TEXT("transmissionFactor"), 0.0f)
361       Вызывает GLTF::SetTextureMap(Transm, TEXT("transmissionTexture"), nullptr, Asset->Textures, Material.Transmission.TransmissionMap, Messages)
363       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsTransmission)
365       Выходит из ближайшего цикла или switch — break;
366     Ветка EExtension::KHR_MaterialsSheen
368       Объявляет — const FJsonObject& Sheen = ExtObj;
370       Записывает в Material.bHasSheen значение true
372       Записывает в Material.Sheen.SheenColorFactor значение GetVec3(Sheen, TEXT("sheenColorFactor"))
373       Вызывает GLTF::SetTextureMap(Sheen, TEXT("sheenColorTexture"), nullptr, Asset->Textures, Material.Sheen.SheenColorMap, Messages)
375       Записывает в Material.Sheen.SheenRoughnessFactor значение GetScalar(Sheen, TEXT("sheenRoughnessFactor"))
376       Вызывает GLTF::SetTextureMap(Sheen, TEXT("sheenRoughnessTexture"), nullptr, Asset->Textures, Material.Sheen.SheenRoughnessMap, Messages)
378       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsSheen)
380       Выходит из ближайшего цикла или switch — break;
381     Ветка EExtension::KHR_MaterialsIOR
383       Объявляет — const FJsonObject& IOR = ExtObj;
385       Записывает в Material.bHasIOR значение true
386       Записывает в Material.IOR значение GetScalar(IOR, TEXT("ior"), 1.0f)
388       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsIOR)
390       Выходит из ближайшего цикла или switch — break;
391     Ветка EExtension::KHR_MaterialsSpecular
393       Объявляет — const FJsonObject& Specular = ExtObj;
395       Записывает в Material.bHasSpecular значение true
396       Записывает в Material.Specular.SpecularFactor значение GetScalar(Specular, TEXT("specularFactor"), 1.0f)
397       Записывает в Material.Specular.SpecularColorFactor значение GetVec3(Specular, TEXT("specularColorFactor"), FVector::OneVector)
398       Вызывает GLTF::SetTextureMap(Specular, TEXT("specularTexture"), nullptr, Asset->Textures, Material.Specular.SpecularMap, Messages)
399       Вызывает GLTF::SetTextureMap(Specular, TEXT("specularColorTexture"), nullptr, Asset->Textures, Material.Specular.SpecularColorMap, Messages)
401       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsSpecular)
403       Выходит из ближайшего цикла или switch — break;
404     Ветка EExtension::KHR_MaterialsEmissiveStrength
406       Объявляет — const FJsonObject& Emissive = ExtObj;
408       Записывает в Material.bHasEmissiveStrength значение true
409       Записывает в Material.EmissiveStrength значение GetScalar(Emissive, TEXT("emissiveStrength"), 1.0f)
411       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsEmissiveStrength)
413       Выходит из ближайшего цикла или switch — break;
414     Ветка EExtension::MSFT_PackingOcclusionRoughnessMetallic
416       Объявляет — const FJsonObject& Packing = ExtObj;
417       Если (GLTF::SetTextureMap(Packing, TEXT("occlusionRoughnessMetallicTexture"), nullptr, Asset->Textures, Material.Packing.Map, Messages))
419         Записывает в Material.Packing.Flags значение (int)GLTF::FMaterial::EPackingFlags::OcclusionRoughnessMetallic
421       Иначе
421         Если (GLTF::SetTextureMap(Packing, TEXT("roughnessMetallicOcclusionTexture"), nullptr, Asset->Textures, Material.Packing.Map, Messages))
423           Записывает в Material.Packing.Flags значение (int)GLTF::FMaterial::EPackingFlags::RoughnessMetallicOcclusion
425       Если (GLTF::SetTextureMap(Packing, TEXT("normalTexture"), nullptr, Asset->Textures, Material.Packing.NormalMap, Messages))
428         Обновляет Material.Packing.Flags операцией |= с (int)GLTF::FMaterial::EPackingFlags::NormalRG
431       Если (Material.Packing.Flags != (int)GLTF::FMaterial::EPackingFlags::None)
432         Вызывает Asset->ProcessedExtensions.Add(EExtension::MSFT_PackingOcclusionRoughnessMetallic)
434       Выходит из ближайшего цикла или switch — break;
435     Ветка EExtension::MSFT_PackingNormalRoughnessMetallic
437       Объявляет — const FJsonObject& Packing = ExtObj;
438       Если (GLTF::SetTextureMap(Packing, TEXT("normalRoughnessMetallicTexture"), nullptr, Asset->Textures, Material.Packing.Map, Messages))
440         Записывает в Material.Packing.NormalMap значение Material.Packing.Map
441         Записывает в Material.Packing.Flags значение (int)GLTF::FMaterial::EPackingFlags::NormalRoughnessMetallic
442         Вызывает Asset->ProcessedExtensions.Add(EExtension::MSFT_PackingNormalRoughnessMetallic)
445       Выходит из ближайшего цикла или switch — break;
446     Ветка EExtension::KHR_MaterialsIridescence
448       Объявляет — const FJsonObject& Iridescence = ExtObj;
450       Записывает в Material.Iridescence.bHasIridescence значение true
452       Записывает в Material.Iridescence.Factor значение GetScalar(Iridescence, TEXT("iridescenceFactor"), 0.0f)
453       Вызывает GLTF::SetTextureMap(Iridescence, TEXT("iridescenceTexture"), nullptr, Asset->Textures, Material.Iridescence.Texture, Messages)
454       Записывает в Material.Iridescence.IOR значение GetScalar(Iridescence, TEXT("iridescenceIor"), 1.3f)
456       Записывает в Material.Iridescence.Thickness.Minimum значение GetScalar(Iridescence, TEXT("iridescenceThicknessMinimum"), 100.0f)
457       Записывает в Material.Iridescence.Thickness.Maximum значение GetScalar(Iridescence, TEXT("iridescenceThicknessMaximum"), 400.0f)
458       Вызывает GLTF::SetTextureMap(Iridescence, TEXT("iridescenceThicknessTexture"), nullptr, Asset->Textures, Material.Iridescence.Thickness.Texture, Messages)
459       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsIridescence)
461       Выходит из ближайшего цикла или switch — break;
462     Ветка EExtension::KHR_MaterialsAnisotropy
464       Объявляет — const FJsonObject& Anisotropy = ExtObj;
466       Записывает в Material.Anisotropy.bHasAnisotropy значение true
468       Записывает в Material.Anisotropy.Strength значение GetScalar(Anisotropy, TEXT("anisotropyStrength"), 0.0f)
469       Записывает в Material.Anisotropy.Rotation значение GetScalar(Anisotropy, TEXT("anisotropyRotation"), 0.0f)
470       Вызывает GLTF::SetTextureMap(Anisotropy, TEXT("anisotropyTexture"), nullptr, Asset->Textures, Material.Anisotropy.Texture, Messages)
471       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsAnisotropy)
473       Выходит из ближайшего цикла или switch — break;
474     Ветка EExtension::KHR_MaterialsVolume
476       Объявляет — const FJsonObject& Volume = ExtObj;
477       Записывает в Material.Volume.bHasVolume значение true
479       Записывает в Material.Volume.Thickness значение GetScalar(Volume, TEXT("thicknessFactor"))
480       Записывает в Material.Volume.AttenuationDistance значение GetScalar(Volume, TEXT("attenuationDistance"), 1.f)
481       Записывает в Material.Volume.AttenuationColor значение GetVec3(Volume, TEXT("attenuationColor"), FVector::OneVector)
482       Вызывает GLTF::SetTextureMap(Volume, TEXT("thicknessTexture"), nullptr, Asset->Textures, Material.Volume.ThicknessTexture, Messages)
483       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsVolume)
485       Выходит из ближайшего цикла или switch — break;
486     Ветка default
487       Если (!ensure(false))
489         Вызывает Messages.Emplace(RuntimeWarningSeverity(), FText::Format(LOCTEXT("UnsupportedMaterialExtension", "Material.Extension not supported: {0}"), FText::FromString(ToString(Extension))))
491       Выходит из ближайшего цикла или switch — break;
495 Вызывает CheckExtensions(Object, ExtensionsStringified)
```

<a id="sym-416003"></a>

## GLTF::FExtensionsHandler::SetupBufferExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 498 · function

```
void GLTF::FExtensionsHandler::SetupBufferExtensions(const FJsonObject & Object,FBuffer & Buffer) const
```

AST · строки 498–502

```
500 Объявляет — static const TArray<FString> Extensions;
501 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416004"></a>

## GLTF::FExtensionsHandler::SetupBufferViewExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 504 · function

```
void GLTF::FExtensionsHandler::SetupBufferViewExtensions(const FJsonObject & Object,FBufferView & BufferView) const
```

AST · строки 504–508

```
506 Объявляет — static const TArray<FString> Extensions;
507 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416005"></a>

## GLTF::FExtensionsHandler::SetupAccessorExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 510 · function

```
void GLTF::FExtensionsHandler::SetupAccessorExtensions(const FJsonObject & Object,FAccessor & Accessor) const
```

AST · строки 510–514

```
512 Объявляет — static const TArray<FString> Extensions;
513 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416006"></a>

## GLTF::FExtensionsHandler::SetupPrimitiveExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 516 · function

```
void GLTF::FExtensionsHandler::SetupPrimitiveExtensions(const FJsonObject & Object,FPrimitive & Primitive,uint32 PrimitiveIndex,const FString & MeshUniqueId) const
```

AST · строки 516–657

```
518 Если (!Object.HasTypedField<EJson::Object>(TEXT("extensions")))
520   Завершает вызов без значения
523 Объявляет — static const TArray<EExtension> Extensions = { EExtension::KHR_MaterialsVariants, EExtension::KHR_DracoMeshCompression };
527 Объявляет — TArray<FString> ExtensionsStringified;
528 Цикл — for (size_t ExtensionIndex = 0; ExtensionIndex < Extensions.Num(); ExtensionIndex++)
530   Вызывает ExtensionsStringified.Add(GLTF::ToString(Extensions[ExtensionIndex]))
533 Объявляет — const FJsonObject& ExtensionsObj = *Object.GetObjectField(TEXT("extensions"));
534 Цикл — for (int32 Index = 0; Index < Extensions.Num(); ++Index)
536   Объявляет — const FString ExtensionName = ExtensionsStringified[Index];
537   Если (!ExtensionsObj.HasTypedField<EJson::Object>(ExtensionName))
538     Переходит к следующей итерации — continue;
540   Объявляет — const FJsonObject& ExtObj = *ExtensionsObj.GetObjectField(ExtensionName);
542   Объявляет — const EExtension Extension = Extensions[Index];
543   Выбор ветви — switch (Extension)
545     Ветка EExtension::KHR_MaterialsVariants
547       Объявляет — const TArray<TSharedPtr<FJsonValue>>& Mappings = ExtObj.GetArrayField(TEXT("mappings"));
549       Перебор — for (const TSharedPtr<FJsonValue>& Mapping : Mappings)
551         Объявляет — FVariantMapping& VariantMapping = Primitive.VariantMappings.Emplace_GetRef();
553         Объявляет — const TSharedPtr<FJsonObject> MappingObj = Mapping->AsObject();
554         Записывает в VariantMapping.MaterialIndex значение MappingObj->GetIntegerField(TEXT("material"))
555         Объявляет — const TArray<TSharedPtr<FJsonValue>>& Variants = MappingObj->GetArrayField(TEXT("variants"));
557         Вызывает VariantMapping.VariantIndices.Reserve(Variants.Num())
558         Перебор — for (const TSharedPtr<FJsonValue>& Variant : Variants)
560           Объявляет — const int32 VariantIndex = static_cast<int32>(Variant->AsNumber());
561           Вызывает VariantMapping.VariantIndices.Add(VariantIndex)
565       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_MaterialsVariants)
567       Выходит из ближайшего цикла или switch — break;
569     Ветка препроцессора — #if USE_DRACO_LIBRARY
570       Ветка EExtension::KHR_DracoMeshCompression
572         Объявляет — const int32 BufferViewIndex = GetIndex(ExtObj, TEXT("bufferView"));
573         Если (Asset->BufferViews.IsValidIndex(BufferViewIndex))
575           Объявляет — const FBufferView& BufferView = Asset->BufferViews[BufferViewIndex];
577           Объявляет — const FJsonObject& AttributesObj = *ExtObj.GetObjectField(TEXT("attributes"));
579           Объявляет — draco::Decoder* Decoder = new draco::Decoder();
581           Объявляет — draco::DecoderBuffer DecoderBuffer;
582           Вызывает DecoderBuffer.Init((char*)BufferView.Buffer.Data + BufferView.ByteOffset, BufferView.ByteLength)
584           Объявляет — const draco::EncodedGeometryType geom_type = draco::Decoder::GetEncodedGeometryType(&DecoderBuffer).value();
587           Если (geom_type == draco::TRIANGULAR_MESH)
589             Объявляет — std::unique_ptr<draco::Mesh> Mesh = Decoder->DecodeMeshFromBuffer(&DecoderBuffer).value();
593             Объявляет — uint32 AccessorIndex = Primitive.GetIndicesAccessorIndex();
594             Если (Asset->Accessors.IsValidIndex(AccessorIndex))
596               Объявляет — FAccessor& Accessor = Asset->CreateBuffersForAccessorIndex(AccessorIndex);
599               Если (!DracoHelpers::AcquireIndicesFromDracoMesh(Mesh.get(), Accessor.ComponentType, Accessor.BufferView.Buffer.Data))
601                 Записывает в Accessor.BufferView значение FBufferView()
602                 Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("DracoMeshIndexAcquisitionFailed", "Failed to acquire Indices from Draco Mesh, for PrimitiveIdx: {0}, in Mesh: {1}"), PrimitiveIndex, FText::FromString(MeshUniqueId)))
609             Объявляет — auto ProcessDracoAttribute = [this, &Primitive, &Mesh, &AttributesObj, &PrimitiveIndex, &MeshUniqueId](EMeshAttributeType MeshAttributeType) { if (uint32 DracoAttributeId; GetIndex(AttributesObj, *ToString(MeshAttributeType), DracoAttributeId)) { //In a draco compression description the Attributes hold the unique attribute Identifier for within the compressed data. //(Compared to the 'basic' Attributes which hold the indices of the actual Accessor from within the Accessors list.) const draco::PointAttribute* Attribute = Mesh->GetAttributeByUniqueId(DracoAttributeId); if (Attribute != nullptr) { uint32 AccessorIndex = Primitive.GetAttributeAccessorIndex(MeshAttributeType); if (Asset->Accessors.IsValidIndex(AccessorIndex)) { FAccessor& Accessor = Asset->CreateBuffersForAccessorIndex(AccessorIndex); //Acquire uncompressed Binary Data: if (!DracoHelpers::AcquireDataFromDracoAttribute(Accessor.ComponentType, Attribute, Accessor.Count, Accessor.ByteStride, Accessor.NumberOfComponents, Accessor.BufferView.Buffer.Data)) { //Clear out the BufferView so it is not used: Accessor.BufferView = FBufferView(); Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("DracoMeshAttributeAcquisitionFailed", "Failed to acquire {0} Attributes from Draco Mesh, for PrimitiveIdx: {1}, in Mesh: {2}"), FText::FromString(ToString(MeshAttributeType)), PrimitiveIndex, FText::FromString(MeshUniqueId))); } } } } };
636             Цикл — for (size_t AttirbuteType = 0; AttirbuteType < EMeshAttributeType::COUNT; AttirbuteType++)
638               Вызывает ProcessDracoAttribute(EMeshAttributeType(AttirbuteType))
644         Выходит из ближайшего цикла или switch — break;
647     Ветка default
648       Если (!ensure(false))
650         Вызывает Messages.Emplace(RuntimeWarningSeverity(), FText::Format(LOCTEXT("UnsupportedPrimitiveExtension", "Primitive.Extension not supported: {0}"), FText::FromString(ToString(Extension))))
652       Выходит из ближайшего цикла или switch — break;
656 Вызывает CheckExtensions(Object, ExtensionsStringified)
```

<a id="sym-416007"></a>

## GLTF::FExtensionsHandler::SetupPrimitiveExtensions::__anon1cfbd7790202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 610 · function

```
GLTF::FExtensionsHandler::SetupPrimitiveExtensions::__anon1cfbd7790202(EMeshAttributeType MeshAttributeType)
```

Лямбда AST · строки 610–634

```
609 Захват лямбды — [this, &Primitive, &Mesh, &AttributesObj, &PrimitiveIndex, &MeshUniqueId]
611 Если (uint32 DracoAttributeId; GetIndex(AttributesObj, *ToString(MeshAttributeType), DracoAttributeId))
616   Объявляет — const draco::PointAttribute* Attribute = Mesh->GetAttributeByUniqueId(DracoAttributeId);
617   Если (Attribute != nullptr)
619     Объявляет — uint32 AccessorIndex = Primitive.GetAttributeAccessorIndex(MeshAttributeType);
620     Если (Asset->Accessors.IsValidIndex(AccessorIndex))
622       Объявляет — FAccessor& Accessor = Asset->CreateBuffersForAccessorIndex(AccessorIndex);
625       Если (!DracoHelpers::AcquireDataFromDracoAttribute(Accessor.ComponentType, Attribute, Accessor.Count, Accessor.ByteStride, Accessor.NumberOfComponents, Accessor.BufferView.Buffer.Data))
628         Записывает в Accessor.BufferView значение FBufferView()
629         Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("DracoMeshAttributeAcquisitionFailed", "Failed to acquire {0} Attributes from Draco Mesh, for PrimitiveIdx: {1}, in Mesh: {2}"), FText::FromString(ToString(MeshAttributeType)), PrimitiveIndex, FText::FromString(MeshUniqueId)))
```

<a id="sym-416008"></a>

## GLTF::FExtensionsHandler::SetupMeshExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 659 · function

```
void GLTF::FExtensionsHandler::SetupMeshExtensions(const FJsonObject & Object,FMesh & Mesh) const
```

AST · строки 659–663

```
661 Объявляет — static const TArray<FString> Extensions;
662 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416009"></a>

## GLTF::FExtensionsHandler::SetupSceneExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 665 · function

```
void GLTF::FExtensionsHandler::SetupSceneExtensions(const FJsonObject & Object,FScene & Scene) const
```

AST · строки 665–669

```
667 Объявляет — static const TArray<FString> Extensions;
668 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416010"></a>

## GLTF::FExtensionsHandler::SetupNodeExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 671 · function

```
void GLTF::FExtensionsHandler::SetupNodeExtensions(const FJsonObject & Object,FNode & Node) const
```

AST · строки 671–732

```
673 Объявляет — static const TArray<EExtension> Extensions = { EExtension::KHR_LightsPunctual, EExtension::KHR_Lights, EExtension::EXT_LightsIES };
678 Объявляет — TArray<FString> ExtensionsStringified;
679 Цикл — for (size_t ExtensionIndex = 0; ExtensionIndex < Extensions.Num(); ExtensionIndex++)
681   Вызывает ExtensionsStringified.Add(GLTF::ToString(Extensions[ExtensionIndex]))
684 Если (Object.HasField(TEXT("extensions")))
686   Объявляет — const FJsonObject& ExtensionsObj = *Object.GetObjectField(TEXT("extensions"));
687   Цикл — for (int32 Index = 0; Index < Extensions.Num(); ++Index)
689     Объявляет — const FString ExtensionName = ExtensionsStringified[Index];
690     Если (!ExtensionsObj.HasTypedField<EJson::Object>(ExtensionName))
691       Переходит к следующей итерации — continue;
693     Объявляет — const FJsonObject& ExtObj = *ExtensionsObj.GetObjectField(ExtensionName);
695     Объявляет — const EExtension Extension = Extensions[Index];
697     Выбор ветви — switch (Extension)
699       Ветка EExtension::KHR_Lights
700       Ветка EExtension::KHR_LightsPunctual
702         Записывает в Node.LightIndex значение GetIndex(ExtObj, TEXT("light"))
704         Выходит из ближайшего цикла или switch — break;
705       Ветка EExtension::EXT_LightsIES
707         Объявляет — const FJsonObject& IESNodeLight = ExtObj;
709         Записывает в Node.LightIES.Index значение GetIndex(IESNodeLight, TEXT("light"))
711         Если (IESNodeLight.HasField(TEXT("multiplier")))
713           Записывает в Node.LightIES.bHasIntensityMultiplier значение true
714           Записывает в Node.LightIES.IntensityMultipler значение GetScalar(IESNodeLight, TEXT("multiplier"), 1.0f)
717         Если (IESNodeLight.HasField(TEXT("color")))
719           Записывает в Node.LightIES.bHasColor значение true
720           Записывает в Node.LightIES.Color значение GetVec3(IESNodeLight, TEXT("color"), FVector(1.f))
724         Выходит из ближайшего цикла или switch — break;
725       Ветка default
726         Выходит из ближайшего цикла или switch — break;
731 Вызывает CheckExtensions(Object, ExtensionsStringified)
```

<a id="sym-416011"></a>

## GLTF::FExtensionsHandler::SetupCameraExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 734 · function

```
void GLTF::FExtensionsHandler::SetupCameraExtensions(const FJsonObject & Object,FCamera & Camera) const
```

AST · строки 734–738

```
736 Объявляет — static const TArray<FString> Extensions;
737 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416012"></a>

## GLTF::FExtensionsHandler::SetupSkinExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 740 · function

```
void GLTF::FExtensionsHandler::SetupSkinExtensions(const FJsonObject & Object,FSkinInfo & Skin) const
```

AST · строки 740–744

```
742 Объявляет — static const TArray<FString> Extensions;
743 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416013"></a>

## GLTF::FExtensionsHandler::SetupAnimationExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 746 · function

```
void GLTF::FExtensionsHandler::SetupAnimationExtensions(const FJsonObject & Object,FAnimation & Animation) const
```

AST · строки 746–750

```
748 Объявляет — static const TArray<FString> Extensions;
749 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416014"></a>

## GLTF::FExtensionsHandler::SetupImageExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 752 · function

```
void GLTF::FExtensionsHandler::SetupImageExtensions(const FJsonObject & Object,FImage & Image) const
```

AST · строки 752–756

```
754 Объявляет — static const TArray<FString> Extensions;
755 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416015"></a>

## GLTF::FExtensionsHandler::SetupSamplerExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 758 · function

```
void GLTF::FExtensionsHandler::SetupSamplerExtensions(const FJsonObject & Object,FSampler & Sampler) const
```

AST · строки 758–762

```
760 Объявляет — static const TArray<FString> Extensions;
761 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416016"></a>

## GLTF::FExtensionsHandler::SetupTextureExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 764 · function

```
void GLTF::FExtensionsHandler::SetupTextureExtensions(const FJsonObject & Object,FTexture & Texture) const
```

AST · строки 764–768

```
766 Объявляет — static const TArray<FString> Extensions;
767 Вызывает CheckExtensions(Object, Extensions)
```

<a id="sym-416017"></a>

## GLTF::FExtensionsHandler::CheckExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 770 · function

```
void GLTF::FExtensionsHandler::CheckExtensions(const FJsonObject & Object,const TArray<FString> & ExtensionsSupported) const
```

AST · строки 770–785

```
772 Если (!Object.HasTypedField<EJson::Object>(TEXT("extensions")))
774   Завершает вызов без значения
777 Объявляет — const FJsonObject& ExtensionsObj = *Object.GetObjectField(TEXT("extensions"));
778 Перебор — for (const auto& StrValuePair : ExtensionsObj.Values)
780   Если (ExtensionsSupported.Find(*StrValuePair.Key) == INDEX_NONE)
782     Вызывает Messages.Emplace(RuntimeWarningSeverity(), FText::Format(LOCTEXT("UnsupportedExtension", "Extension is not supported: {0}"), FText::FromString(*StrValuePair.Key)))
```

<a id="sym-416018"></a>

## GLTF::FExtensionsHandler::SetupLightPunctual

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 787 · function

```
void GLTF::FExtensionsHandler::SetupLightPunctual(const FJsonObject & Object) const
```

AST · строки 787–816

```
789 Объявляет — const uint32 LightIndex = Asset->Lights.Num();
790 Объявляет — const FNode* Found = Asset->Nodes.FindByPredicate([LightIndex](const FNode& Node) { return LightIndex == Node.LightIndex; });
792 Объявляет — FLight& Light = Asset->Lights.Emplace_GetRef(Found);
794 Записывает в Light.Name значение GetString(Object, TEXT("name"))
795 Записывает в Light.Color значение GetVec3(Object, TEXT("color"), FVector(1.f))
796 Записывает в Light.Intensity значение GetScalar(Object, TEXT("intensity"), 1.f)
797 Записывает в Light.Range значение GetScalar(Object, TEXT("range"), Light.Range)
799 Объявляет — const FString Type = GetString(Object, TEXT("type"));
800 Если (Type == TEXT("spot"))
802   Записывает в Light.Type значение FLight::EType::Spot
803   Если (Object.HasTypedField<EJson::Object>(TEXT("spot")))
805     Объявляет — const TSharedPtr<FJsonObject>& SpotObj = Object.GetObjectField(TEXT("spot"));
806     Записывает в Light.Spot.InnerConeAngle значение GetScalar(*SpotObj, TEXT("innerConeAngle"), 0.f)
807     Записывает в Light.Spot.OuterConeAngle значение GetScalar(*SpotObj, TEXT("outerConeAngle"), Light.Spot.OuterConeAngle)
810 Иначе
810   Если (Type == TEXT("point"))
811     Записывает в Light.Type значение FLight::EType::Point
812   Иначе
812     Если (Type == TEXT("directional"))
813       Записывает в Light.Type значение FLight::EType::Directional
814     Иначе
815       Вызывает Messages.Emplace(RuntimeWarningSeverity(), FText::Format(LOCTEXT("UnspecifiedLightType", "Light has no type specified: {0}"), FText::FromString(Light.Name)))
```

<a id="sym-416019"></a>

## GLTF::FExtensionsHandler::SetupLightPunctual::__anon1cfbd7790302

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 790 · function

```
GLTF::FExtensionsHandler::SetupLightPunctual::__anon1cfbd7790302(const FNode& Node)
```

Лямбда AST · строки 790–790

```
790 Захват лямбды — [LightIndex]
790 Возвращает LightIndex == Node.LightIndex
```

<a id="sym-416020"></a>

## GLTF::FExtensionsHandler::FExtensionsHandler

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 30 · prototype

```
GLTF::FExtensionsHandler::FExtensionsHandler(TArray<FLogMessage> & InMessages)
```

[Разбор связанной реализации](symbols-0416.md#sym-415999)

<a id="sym-416021"></a>

## GLTF::FExtensionsHandler::SetAsset

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 32 · prototype

```
void GLTF::FExtensionsHandler::SetAsset(GLTF::FAsset & InAsset)
```

[Разбор связанной реализации](symbols-0417.md#sym-416041)

<a id="sym-416022"></a>

## GLTF::FExtensionsHandler::SetupAssetExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 34 · prototype

```
void GLTF::FExtensionsHandler::SetupAssetExtensions(const FJsonObject & Object,const FString & InResourcesPath) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416001)

<a id="sym-416023"></a>

## GLTF::FExtensionsHandler::SetupBufferExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 35 · prototype

```
void GLTF::FExtensionsHandler::SetupBufferExtensions(const FJsonObject & Object,FBuffer & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416003)

<a id="sym-416024"></a>

## GLTF::FExtensionsHandler::SetupBufferViewExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 36 · prototype

```
void GLTF::FExtensionsHandler::SetupBufferViewExtensions(const FJsonObject & Object,FBufferView & BufferView) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416004)

<a id="sym-416025"></a>

## GLTF::FExtensionsHandler::SetupAccessorExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 37 · prototype

```
void GLTF::FExtensionsHandler::SetupAccessorExtensions(const FJsonObject & Object,FAccessor & Accessor) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416005)

<a id="sym-416026"></a>

## GLTF::FExtensionsHandler::SetupPrimitiveExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 38 · prototype

```
void GLTF::FExtensionsHandler::SetupPrimitiveExtensions(const FJsonObject & Object,FPrimitive & Primitive,uint32 PrimitiveIndex,const FString & MeshUniqueId) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416006)

<a id="sym-416027"></a>

## GLTF::FExtensionsHandler::SetupMeshExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 39 · prototype

```
void GLTF::FExtensionsHandler::SetupMeshExtensions(const FJsonObject & Object,FMesh & Mesh) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416008)

<a id="sym-416028"></a>

## GLTF::FExtensionsHandler::SetupSceneExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 40 · prototype

```
void GLTF::FExtensionsHandler::SetupSceneExtensions(const FJsonObject & Object,FScene & Scene) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416009)

<a id="sym-416029"></a>

## GLTF::FExtensionsHandler::SetupNodeExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 41 · prototype

```
void GLTF::FExtensionsHandler::SetupNodeExtensions(const FJsonObject & Object,FNode & Node) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416010)

<a id="sym-416030"></a>

## GLTF::FExtensionsHandler::SetupCameraExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 42 · prototype

```
void GLTF::FExtensionsHandler::SetupCameraExtensions(const FJsonObject & Object,FCamera & Camera) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416011)

<a id="sym-416031"></a>

## GLTF::FExtensionsHandler::SetupSkinExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 43 · prototype

```
void GLTF::FExtensionsHandler::SetupSkinExtensions(const FJsonObject & Object,FSkinInfo & Skin) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416012)

<a id="sym-416032"></a>

## GLTF::FExtensionsHandler::SetupAnimationExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 44 · prototype

```
void GLTF::FExtensionsHandler::SetupAnimationExtensions(const FJsonObject & Object,FAnimation & Animation) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416013)

<a id="sym-416033"></a>

## GLTF::FExtensionsHandler::SetupImageExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 45 · prototype

```
void GLTF::FExtensionsHandler::SetupImageExtensions(const FJsonObject & Object,FImage & Image) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416014)

<a id="sym-416034"></a>

## GLTF::FExtensionsHandler::SetupSamplerExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 46 · prototype

```
void GLTF::FExtensionsHandler::SetupSamplerExtensions(const FJsonObject & Object,FSampler & Sampler) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416015)

<a id="sym-416035"></a>

## GLTF::FExtensionsHandler::SetupTextureExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 47 · prototype

```
void GLTF::FExtensionsHandler::SetupTextureExtensions(const FJsonObject & Object,FTexture & Texture) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416016)

<a id="sym-416036"></a>

## GLTF::FExtensionsHandler::SetupMaterialExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 48 · prototype

```
void GLTF::FExtensionsHandler::SetupMaterialExtensions(const FJsonObject & Object,FMaterial & Material) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416002)

<a id="sym-416037"></a>

## GLTF::FExtensionsHandler::SetupLightExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 49 · prototype

```
void GLTF::FExtensionsHandler::SetupLightExtensions(const FJsonObject & Object,const FString & InResourcesPath) const
```

[Разбор связанной реализации](symbols-0416.md#sym-416000)

<a id="sym-416038"></a>

## GLTF::FExtensionsHandler::GetMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 51 · function

```
TArray<FLogMessage> & GLTF::FExtensionsHandler::GetMessages()
```

Границы Ctags · строки 51–54

```
53 Возвращает Messages
```

<a id="sym-416039"></a>

## GLTF::FExtensionsHandler::CheckExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 57 · prototype

```
void GLTF::FExtensionsHandler::CheckExtensions(const FJsonObject & Object,const TArray<FString> & ExtensionsSupported) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416017)

<a id="sym-416040"></a>

## GLTF::FExtensionsHandler::SetupLightPunctual

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 59 · prototype

```
void GLTF::FExtensionsHandler::SetupLightPunctual(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416018)

<a id="sym-416041"></a>

## GLTF::FExtensionsHandler::SetAsset

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.h, строка 66 · function

```
void GLTF::FExtensionsHandler::SetAsset(GLTF::FAsset & InAsset)
```

AST · строки 66–69

```
68 Записывает в Asset значение &InAsset
```

<a id="sym-416042"></a>

## GLTF::ToString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 9 · function

```
FString GLTF::ToString(const EMeshAttributeType & Type)
```

AST · строки 9–45

```
11 Выбор ветви — switch (Type)
13   Ветка GLTF::POSITION
14     Возвращает TEXT("POSITION")
15   Ветка GLTF::NORMAL
16     Возвращает TEXT("NORMAL")
17   Ветка GLTF::TANGENT
18     Возвращает TEXT("TANGENT")
19   Ветка GLTF::TEXCOORD_0
20     Возвращает TEXT("TEXCOORD_0")
21   Ветка GLTF::TEXCOORD_1
22     Возвращает TEXT("TEXCOORD_1")
23   Ветка GLTF::TEXCOORD_2
24     Возвращает TEXT("TEXCOORD_2")
25   Ветка GLTF::TEXCOORD_3
26     Возвращает TEXT("TEXCOORD_3")
27   Ветка GLTF::TEXCOORD_4
28     Возвращает TEXT("TEXCOORD_4")
29   Ветка GLTF::TEXCOORD_5
30     Возвращает TEXT("TEXCOORD_5")
31   Ветка GLTF::TEXCOORD_6
32     Возвращает TEXT("TEXCOORD_6")
33   Ветка GLTF::TEXCOORD_7
34     Возвращает TEXT("TEXCOORD_7")
35   Ветка GLTF::COLOR_0
36     Возвращает TEXT("COLOR_0")
37   Ветка GLTF::JOINTS_0
38     Возвращает TEXT("JOINTS_0")
39   Ветка GLTF::WEIGHTS_0
40     Возвращает TEXT("WEIGHTS_0")
41   Ветка default
42     Выходит из ближайшего цикла или switch — break;
44 Возвращает TEXT("")
```

<a id="sym-416043"></a>

## GLTF::__anon8ef22d4b0111::GetNumberOfComponents

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 52 · function

```
uint32 GLTF::__anon8ef22d4b0111::GetNumberOfComponents(FAccessor::EType Type)
```

AST · строки 52–55

```
54 Возвращает ComponentsPerValue[(int)Type]
```

<a id="sym-416044"></a>

## GLTF::__anon8ef22d4b0111::GetElementSize

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 56 · function

```
uint32 GLTF::__anon8ef22d4b0111::GetElementSize(FAccessor::EType Type,FAccessor::EComponentType ComponentType)
```

AST · строки 56–66

```
58 Операция — static_assert( (int)FAccessor::EType::Unknown == 0 && ((int)FAccessor::EType::Count) == (sizeof(ComponentsPerValue) / sizeof(ComponentsPerValue[0])), "EType doesn't match!");
61 Операция — static_assert((int)FAccessor::EComponentType::None == 0 && ((int)FAccessor::EComponentType::Count) == (sizeof(ComponentSize) / sizeof(ComponentSize[0])), "EComponentType doesn't match!");
65 Возвращает ComponentsPerValue[(int)Type] * ComponentSize[(int)ComponentType]
```

<a id="sym-416045"></a>

## GLTF::__anon8ef22d4b0111::GetNormalized

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 69 · function

```
ReturnType GLTF::__anon8ef22d4b0111::GetNormalized(FAccessor::EComponentType ComponentType,const void * Pointer)
```

AST · строки 69–119

```
71 Объявляет — ReturnType Res;
74 Выбор ветви — switch (ComponentType)
76   Ветка GLTF::FAccessor::EComponentType::S8
78     Объявляет — const int8* P = static_cast<const int8*>(Pointer);
79     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
81       Записывает в Res[Index] значение FMath::Max((P[Index] / 127.0f), -1.0f)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка GLTF::FAccessor::EComponentType::U8
87     Объявляет — const uint8* P = static_cast<const uint8*>(Pointer);
88     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
90       Записывает в Res[Index] значение P[Index] / 255.0f
92     Выходит из ближайшего цикла или switch — break;
94   Ветка GLTF::FAccessor::EComponentType::S16
96     Объявляет — const int16* P = static_cast<const int16*>(Pointer);
97     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
99       Записывает в Res[Index] значение FMath::Max(P[Index] / 32767.0f, -1.0f)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка GLTF::FAccessor::EComponentType::U16
105     Объявляет — const uint16* P = static_cast<const uint16*>(Pointer);
106     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
108       Записывает в Res[Index] значение P[Index] / 65535.0f
110     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Записывает в Res значение ReturnType()
114     Вызывает ensure(false)
115     Выходит из ближайшего цикла или switch — break;
118 Возвращает Res
```

<a id="sym-416046"></a>

## GLTF::__anon8ef22d4b0111::GetNormalizedFloat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 121 · function

```
float GLTF::__anon8ef22d4b0111::GetNormalizedFloat(FAccessor::EComponentType ComponentType,const void * Pointer)
```

AST · строки 121–151

```
123 Выбор ветви — switch (ComponentType)
125   Ветка GLTF::FAccessor::EComponentType::S8
127     Объявляет — const int8* P = static_cast<const int8*>(Pointer);
128     Возвращает FMath::Max(P[0] / 127.0f, -1.0f)
130   Ветка GLTF::FAccessor::EComponentType::U8
132     Объявляет — const uint8* P = static_cast<const uint8*>(Pointer);
133     Возвращает P[0] / 255.0f
135   Ветка GLTF::FAccessor::EComponentType::S16
137     Объявляет — const int16* P = static_cast<const int16*>(Pointer);
138     Возвращает FMath::Max(P[0] / 32767.0f, -1.0f)
140   Ветка GLTF::FAccessor::EComponentType::U16
142     Объявляет — const uint16* P = static_cast<const uint16*>(Pointer);
143     Возвращает P[0] / 65535.0f
145   Ветка default
146     Вызывает ensure(false)
147     Выходит из ближайшего цикла или switch — break;
150 Возвращает 0.0f
```

<a id="sym-416047"></a>

## GLTF::__anon8ef22d4b0111::GetNonNormalized

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 154 · function

```
ReturnType GLTF::__anon8ef22d4b0111::GetNonNormalized(FAccessor::EComponentType ComponentType,const void * Pointer)
```

AST · строки 154–223

```
156 Объявляет — ReturnType Res;
158 Выбор ветви — switch (ComponentType)
160   Ветка GLTF::FAccessor::EComponentType::S8
162     Объявляет — const int8* P = static_cast<const int8*>(Pointer);
163     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
165       Записывает в Res[Index] значение P[Index]
167     Выходит из ближайшего цикла или switch — break;
169   Ветка GLTF::FAccessor::EComponentType::U8
171     Объявляет — const uint8* P = static_cast<const uint8*>(Pointer);
172     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
174       Записывает в Res[Index] значение P[Index]
176     Выходит из ближайшего цикла или switch — break;
178   Ветка GLTF::FAccessor::EComponentType::S16
180     Объявляет — const int16* P = static_cast<const int16*>(Pointer);
181     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
183       Записывает в Res[Index] значение P[Index]
185     Выходит из ближайшего цикла или switch — break;
187   Ветка GLTF::FAccessor::EComponentType::U16
189     Объявляет — const uint16* P = static_cast<const uint16*>(Pointer);
190     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
192       Записывает в Res[Index] значение P[Index]
194     Выходит из ближайшего цикла или switch — break;
196   Ветка GLTF::FAccessor::EComponentType::U32
200     Объявляет — const uint32* P = static_cast<const uint32*>(Pointer);
201     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
203       Записывает в Res[Index] значение P[Index]
205     Выходит из ближайшего цикла или switch — break;
207   Ветка FAccessor::EComponentType::F32
209     Объявляет — const float* P = static_cast<const float*>(Pointer);
210     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
212       Записывает в Res[Index] значение P[Index]
214     Выходит из ближайшего цикла или switch — break;
216   Ветка default
217     Записывает в Res значение ReturnType()
218     Вызывает ensure(false)
219     Выходит из ближайшего цикла или switch — break;
222 Возвращает Res
```

<a id="sym-416048"></a>

## GLTF::__anon8ef22d4b0111::GetMatrix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 225 · function

```
FMatrix GLTF::__anon8ef22d4b0111::GetMatrix(const void * Pointer)
```

AST · строки 225–241

```
228 Объявляет — const float* P = static_cast<const float*>(Pointer);
230 Объявляет — FMatrix Matrix;
231 Цикл — for (int32 Row = 0; Row < 4; ++Row)
233   Цикл — for (int32 Col = 0; Col < 4; ++Col)
237     Записывает в Matrix.M[Row][Col] значение P[Col * 4 + Row]
240 Возвращает Matrix
```

<a id="sym-416049"></a>

## GLTF::__anon8ef22d4b0111::Copy

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 244 · function

```
void GLTF::__anon8ef22d4b0111::Copy(DstT * Dst,const SrcT * Src,uint32 Count)
```

AST · строки 244–250

```
246 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
248   Записывает в *(Dst++) значение *(Src++)
```

<a id="sym-416050"></a>

## GLTF::__anon8ef22d4b0111::CopyNormalizedFloat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 252 · function

```
void GLTF::__anon8ef22d4b0111::CopyNormalizedFloat(float * Dst,const void * Src,FAccessor::EComponentType ComponentType,uint32 Count)
```

AST · строки 252–300

```
254 Выбор ветви — switch (ComponentType)
256   Ветка GLTF::FAccessor::EComponentType::S8
258     Объявляет — const int8* P = static_cast<const int8*>(Src);
259     Цикл — for (uint32 Index = 0; Index < Count; ++Index, P++)
261       Объявляет — float* VecDst = Dst++;
262       Записывает в *VecDst значение FMath::Max((*P) / 127.0f, -1.0f)
264     Выходит из ближайшего цикла или switch — break;
266   Ветка GLTF::FAccessor::EComponentType::U8
268     Объявляет — const uint8* P = static_cast<const uint8*>(Src);
269     Цикл — for (uint32 Index = 0; Index < Count; ++Index, P++)
271       Объявляет — float* VecDst = Dst++;
272       Записывает в *VecDst значение (*P) / 255.0f
274     Выходит из ближайшего цикла или switch — break;
276   Ветка GLTF::FAccessor::EComponentType::S16
278     Объявляет — const int16* P = static_cast<const int16*>(Src);
279     Цикл — for (uint32 Index = 0; Index < Count; ++Index, P++)
281       Объявляет — float* VecDst = Dst++;
282       Записывает в *VecDst значение FMath::Max((*P) / 32767.0f, -1.0f)
284     Выходит из ближайшего цикла или switch — break;
286   Ветка GLTF::FAccessor::EComponentType::U16
288     Объявляет — const uint16* P = static_cast<const uint16*>(Src);
289     Цикл — for (uint32 Index = 0; Index < Count; ++Index, P++)
291       Объявляет — float* VecDst = Dst++;
292       Записывает в *VecDst значение (*P) / 65535.0f
294     Выходит из ближайшего цикла или switch — break;
296   Ветка default
297     Вызывает ensure(false)
298     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-416051"></a>

## GLTF::__anon8ef22d4b0111::CopyWithoutConversion

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 303 · function

```
void GLTF::__anon8ef22d4b0111::CopyWithoutConversion(const uint32 ByteStride,const FAccessor::EComponentType ComponentType,bool bNormalized,const uint32 Count,const FBufferView & BufferView,const uint64 ByteOffset,ItemType * Buffer)
```

AST · строки 303–338

```
305 Если (!BufferView.IsValid())
308   Завершает вызов без значения
312 Если ((ByteStride == 0) || ByteStride == sizeof(ItemType))
314   Объявляет — const void* Src = BufferView.DataAt((0 * ByteStride) + ByteOffset);
315   Если (ComponentType == FAccessor::EComponentType::F32)
317     Вызывает memcpy(Buffer, Src, Count * sizeof(ItemType))
318     Завершает вызов без значения
322 Если (bNormalized)
324   Цикл — for (uint32 Index = 0; Index < Count; ++Index)
326     Объявляет — const void* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
327     Записывает в Buffer[Index] значение GetNormalized<ItemType, ItemElementCount>(ComponentType, Pointer)
330 Иначе
332   Цикл — for (uint32 Index = 0; Index < Count; ++Index)
334     Объявляет — const void* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
335     Записывает в Buffer[Index] значение GetNonNormalized<ItemType, ItemElementCount>(ComponentType, Pointer)
```

<a id="sym-416052"></a>

## GLTF::__anon8ef22d4b0111::CopyWithoutConversion

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 343 · function

```
void GLTF::__anon8ef22d4b0111::CopyWithoutConversion(const FAccessor & Accessor,ItemType * Buffer)
```

AST · строки 343–351

```
345 Если (!Accessor.IsValid() || !Accessor.BufferView.IsValid())
348   Завершает вызов без значения
350 Вызывает CopyWithoutConversion<ItemType, ItemElementCount>(Accessor.ByteStride, Accessor.ComponentType, Accessor.bNormalized, Accessor.Count, Accessor.BufferView, Accessor.ByteOffset, Buffer)
```

<a id="sym-416053"></a>

## GLTF::__anon8ef22d4b0111::FillFloatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 353 · function

```
bool GLTF::__anon8ef22d4b0111::FillFloatArray(bool bNormalized,const FBufferView & BufferView,const uint64 ByteOffset,FAccessor::EComponentType ComponentType,const uint32 ByteStride,const uint32 Count,float * Buffer)
```

AST · строки 353–387

```
355 Если (!bNormalized)
357   Объявляет — const uint8* Src = BufferView.DataAt((0 * ByteStride) + ByteOffset);
358   Выбор ветви — switch (ComponentType)
360     Ветка FAccessor::EComponentType::F32
361       Вызывает memcpy(Buffer, Src, Count * sizeof(float))
362       Возвращает true
363     Ветка default
364       Выходит из ближайшего цикла или switch — break;
367 Иначе
370   Если ((ByteStride == 0) || ByteStride == sizeof(float))
372     Объявляет — const uint8* Src = BufferView.DataAt((0 * ByteStride) + ByteOffset);
373     Вызывает CopyNormalizedFloat(Buffer, Src, ComponentType, Count)
375   Иначе
377     Цикл — for (uint32 Index = 0; Index < Count; ++Index)
379       Объявляет — const uint8* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
380       Записывает в Buffer[Index] значение GetNormalizedFloat(ComponentType, Pointer)
383   Возвращает true
386 Возвращает false
```

<a id="sym-416054"></a>

## GLTF::__anon8ef22d4b0111::FillUnsignedIntArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 389 · function

```
bool GLTF::__anon8ef22d4b0111::FillUnsignedIntArray(const FBufferView & BufferView,const uint64 ByteOffset,FAccessor::EComponentType ComponentType,const uint32 Count,uint32 * Buffer)
```

AST · строки 389–406

```
391 Объявляет — const uint8* Src = BufferView.DataAt(ByteOffset);
392 Выбор ветви — switch (ComponentType)
394   Ветка FAccessor::EComponentType::U8
395     Вызывает Copy(Buffer, reinterpret_cast<const uint8*>(Src), Count)
396     Возвращает true
397   Ветка FAccessor::EComponentType::U16
398     Вызывает Copy(Buffer, reinterpret_cast<const uint16*>(Src), Count)
399     Возвращает true
400   Ветка FAccessor::EComponentType::U32
401     Вызывает memcpy(Buffer, Src, Count * sizeof(uint32))
402     Возвращает true
403   Ветка default
404     Возвращает false
```

<a id="sym-416055"></a>

## GLTF::__anon8ef22d4b0111::AcquireUnsignedIntArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 408 · function

```
TArray<uint32> GLTF::__anon8ef22d4b0111::AcquireUnsignedIntArray(const uint32 Count,const FBufferView & BufferView,const uint64 ByteOffset,FAccessor::EComponentType ComponentType)
```

AST · строки 408–417

```
410 Объявляет — TArray<uint32> ValueBuffer;
412 Вызывает ValueBuffer.SetNumUninitialized(Count, EAllowShrinking::No)
414 Вызывает FillUnsignedIntArray(BufferView, ByteOffset, ComponentType, Count, ValueBuffer.GetData())
416 Возвращает ValueBuffer
```

<a id="sym-416056"></a>

## GLTF::__anon8ef22d4b0111::AcquireUnsignedInt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 419 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireUnsignedInt(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,uint32 & Buffer)
```

AST · строки 419–438

```
421 Записывает в Buffer значение 0
423 Объявляет — const uint8* ValuePtr = BufferView.DataAt((Index * ByteStride) + ByteOffset);
424 Выбор ветви — switch (ComponentType)
426   Ветка FAccessor::EComponentType::U8
427     Записывает в Buffer значение *ValuePtr
428     Возвращает true
429   Ветка FAccessor::EComponentType::U16
430     Записывает в Buffer значение *reinterpret_cast<const uint16*>(ValuePtr)
431     Возвращает true
432   Ветка FAccessor::EComponentType::U32
433     Записывает в Buffer значение *reinterpret_cast<const uint32*>(ValuePtr)
434     Возвращает true
435   Ветка default
436     Возвращает false
```

<a id="sym-416057"></a>

## GLTF::__anon8ef22d4b0111::AcquireUnsignedInt16x4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 440 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireUnsignedInt16x4(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,uint16 Buffer[4])
```

AST · строки 440–462

```
442 Записывает в Buffer[0] значение Buffer[1] = Buffer[2] = Buffer[3] = 0
444 Объявляет — const uint8* ValuePtr = BufferView.DataAt((Index * ByteStride) + ByteOffset);
445 Выбор ветви — switch (ComponentType)
447   Ветка FAccessor::EComponentType::U8
448     Цикл — for (int i = 0; i < 4; ++i)
450       Записывает в Buffer[i] значение ((uint8*)ValuePtr)[i]
452     Возвращает true
453   Ветка FAccessor::EComponentType::U16
454     Цикл — for (int i = 0; i < 4; ++i)
456       Записывает в Buffer[i] значение ((uint16*)ValuePtr)[i]
458     Возвращает true
459   Ветка default
460     Возвращает false
```

<a id="sym-416058"></a>

## GLTF::__anon8ef22d4b0111::AcquireFloat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 464 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireFloat(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,float & Buffer)
```

AST · строки 464–477

```
466 Записывает в Buffer значение 0
468 Объявляет — const uint8* ValuePtr = BufferView.DataAt((Index * ByteStride) + ByteOffset);
469 Выбор ветви — switch (ComponentType)
471   Ветка FAccessor::EComponentType::F32
472     Записывает в Buffer значение *ValuePtr
473     Возвращает true
474   Ветка default
475     Возвращает false
```

<a id="sym-416059"></a>

## GLTF::__anon8ef22d4b0111::AcquireVec2

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 479 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireVec2(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,bool bNormalized,FVector2D & Buffer)
```

AST · строки 479–497

```
481 Записывает в Buffer значение FVector2D()
483 Объявляет — const uint8* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
484 Если (ComponentType == FAccessor::EComponentType::F32)
487   Записывает в Buffer значение FVector2D(*reinterpret_cast<const FVector2f*>(Pointer))
488   Возвращает true
490 Если (bNormalized)
492   Записывает в Buffer значение FVector2D(GetNormalized<FVector2f, 2>(ComponentType, Pointer))
493   Возвращает true
496 Возвращает false
```

<a id="sym-416060"></a>

## GLTF::__anon8ef22d4b0111::AcquireVec3

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 499 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireVec3(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,bool bNormalized,FVector & Buffer)
```

AST · строки 499–517

```
501 Записывает в Buffer значение FVector()
503 Объявляет — const uint8* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
504 Если (ComponentType == FAccessor::EComponentType::F32)
507   Записывает в Buffer значение FVector(*reinterpret_cast<const FVector3f*>(Pointer))
508   Возвращает true
510 Если (bNormalized)
512   Записывает в Buffer значение FVector(GetNormalized<FVector3f, 3>(ComponentType, Pointer))
513   Возвращает true
516 Возвращает false
```

<a id="sym-416061"></a>

## GLTF::__anon8ef22d4b0111::AcquireVec4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 519 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireVec4(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,bool bNormalized,FVector4 & Buffer)
```

AST · строки 519–537

```
521 Записывает в Buffer значение FVector4()
523 Объявляет — const uint8* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
524 Если (ComponentType == FAccessor::EComponentType::F32)
527   Записывает в Buffer значение FVector4(*reinterpret_cast<const FVector4f*>(Pointer))
528   Возвращает true
530 Если (bNormalized)
532   Записывает в Buffer значение FVector4(GetNormalized<FVector4f, 4>(ComponentType, Pointer))
533   Возвращает true
536 Возвращает false
```

<a id="sym-416062"></a>

## GLTF::__anon8ef22d4b0111::AcquireMat4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 539 · function

```
bool GLTF::__anon8ef22d4b0111::AcquireMat4(uint32 Index,const FBufferView & BufferView,const uint64 ByteOffset,const uint32 ByteStride,FAccessor::EComponentType ComponentType,FMatrix & Buffer)
```

AST · строки 539–551

```
541 Записывает в Buffer значение FMatrix()
543 Если (ComponentType == FAccessor::EComponentType::F32)
545   Объявляет — const uint8* Pointer = BufferView.DataAt((Index * ByteStride) + ByteOffset);
546   Записывает в Buffer значение GetMatrix(Pointer)
547   Возвращает true
550 Возвращает false
```

<a id="sym-416063"></a>

## GLTF::FAccessor::FSparse::FIndices::FIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 554 · function

```
GLTF::FAccessor::FSparse::FIndices::FIndices(uint32 InCount,FBufferView & InBufferView,uint64 InByteOffset,EComponentType InComponentType)
```

Границы Ctags · строки 554–560

```
559 Пустое тело функции.
```

<a id="sym-416064"></a>

## GLTF::FAccessor::GetCoordArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 562 · function

```
void GLTF::FAccessor::GetCoordArray(FVector3f * Buffer) const
```

AST · строки 562–569

```
564 Вызывает GetVec3Array(Buffer)
565 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
567   Записывает в Buffer[Index] значение (FVector3f)ConvertVec3((FVector)Buffer[Index])
```

<a id="sym-416065"></a>

## GLTF::FAccessor::GetQuatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 571 · function

```
void GLTF::FAccessor::GetQuatArray(FVector4f * Buffer) const
```

AST · строки 571–584

```
573 Вызывает GetVec4Array(Buffer)
574 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
576   Объявляет — FVector4f& Value = Buffer[Index];
577   Объявляет — FQuat4f Quat(Value[0], Value[1], Value[2], Value[3]);
578   Записывает в Quat значение GLTF::ConvertQuat(Quat)
579   Записывает в Value.X значение Quat.X
580   Записывает в Value.Y значение Quat.Y
581   Записывает в Value.Z значение Quat.Z
582   Записывает в Value.W значение Quat.W
```

<a id="sym-416066"></a>

## GLTF::FAccessor::CheckAccessorTypeForDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 586 · function

```
bool GLTF::FAccessor::CheckAccessorTypeForDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

AST · строки 586–615

```
588 Выбор ветви — switch (MeshAttributeType)
590   Ветка GLTF::EMeshAttributeType::POSITION
591   Ветка GLTF::EMeshAttributeType::NORMAL
592     Возвращает Type == FAccessor::EType::Vec3
593   Ветка GLTF::EMeshAttributeType::TANGENT
594     Возвращает (!bMorphTargetProperty && Type == FAccessor::EType::Vec4) || (bMorphTargetProperty && Type == FAccessor::EType::Vec3)
595   Ветка GLTF::EMeshAttributeType::TEXCOORD_0
596   Ветка GLTF::EMeshAttributeType::TEXCOORD_1
597   Ветка GLTF::EMeshAttributeType::TEXCOORD_2
598   Ветка GLTF::EMeshAttributeType::TEXCOORD_3
599   Ветка GLTF::EMeshAttributeType::TEXCOORD_4
600   Ветка GLTF::EMeshAttributeType::TEXCOORD_5
601   Ветка GLTF::EMeshAttributeType::TEXCOORD_6
602   Ветка GLTF::EMeshAttributeType::TEXCOORD_7
603     Возвращает Type == FAccessor::EType::Vec2
604   Ветка GLTF::EMeshAttributeType::COLOR_0
605     Возвращает Type == FAccessor::EType::Vec3 || Type == FAccessor::EType::Vec4
606   Ветка GLTF::EMeshAttributeType::JOINTS_0
607   Ветка GLTF::EMeshAttributeType::WEIGHTS_0
608     Возвращает Type == FAccessor::EType::Vec4
609   Ветка default
610     Вызывает ensure(false)
611     Выходит из ближайшего цикла или switch — break;
614 Возвращает false
```

<a id="sym-416067"></a>

## GLTF::FAccessor::CheckNonQuantizedComponentTypeForDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 617 · function

```
bool GLTF::FAccessor::CheckNonQuantizedComponentTypeForDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

AST · строки 617–676

```
619 Если (!bMorphTargetProperty)
622   Выбор ветви — switch (MeshAttributeType)
624     Ветка GLTF::EMeshAttributeType::POSITION
625     Ветка GLTF::EMeshAttributeType::NORMAL
626     Ветка GLTF::EMeshAttributeType::TANGENT
627       Возвращает !bNormalized && ComponentType == FAccessor::EComponentType::F32
628     Ветка GLTF::EMeshAttributeType::TEXCOORD_0
629     Ветка GLTF::EMeshAttributeType::TEXCOORD_1
630     Ветка GLTF::EMeshAttributeType::TEXCOORD_2
631     Ветка GLTF::EMeshAttributeType::TEXCOORD_3
632     Ветка GLTF::EMeshAttributeType::TEXCOORD_4
633     Ветка GLTF::EMeshAttributeType::TEXCOORD_5
634     Ветка GLTF::EMeshAttributeType::TEXCOORD_6
635     Ветка GLTF::EMeshAttributeType::TEXCOORD_7
636     Ветка GLTF::EMeshAttributeType::COLOR_0
637       Возвращает (!bNormalized && ComponentType == FAccessor::EComponentType::F32) || (bNormalized && (ComponentType == FAccessor::EComponentType::U8 || ComponentType == FAccessor::EComponentType::U16))
639     Ветка GLTF::EMeshAttributeType::JOINTS_0
640       Возвращает (!bNormalized && (ComponentType == FAccessor::EComponentType::U8 || ComponentType == FAccessor::EComponentType::U16))
641     Ветка GLTF::EMeshAttributeType::WEIGHTS_0
642       Возвращает (!bNormalized && ComponentType == FAccessor::EComponentType::F32) || (bNormalized && (ComponentType == FAccessor::EComponentType::U8 || ComponentType == FAccessor::EComponentType::U16))
644     Ветка default
645       Вызывает ensure(false)
646       Выходит из ближайшего цикла или switch — break;
649 Иначе
652   Выбор ветви — switch (MeshAttributeType)
654     Ветка GLTF::EMeshAttributeType::POSITION
655     Ветка GLTF::EMeshAttributeType::NORMAL
656     Ветка GLTF::EMeshAttributeType::TANGENT
657       Возвращает !bNormalized && ComponentType == FAccessor::EComponentType::F32
658     Ветка GLTF::EMeshAttributeType::TEXCOORD_0
659     Ветка GLTF::EMeshAttributeType::TEXCOORD_1
660     Ветка GLTF::EMeshAttributeType::TEXCOORD_2
661     Ветка GLTF::EMeshAttributeType::TEXCOORD_3
662     Ветка GLTF::EMeshAttributeType::TEXCOORD_4
663     Ветка GLTF::EMeshAttributeType::TEXCOORD_5
664     Ветка GLTF::EMeshAttributeType::TEXCOORD_6
665     Ветка GLTF::EMeshAttributeType::TEXCOORD_7
666     Ветка GLTF::EMeshAttributeType::COLOR_0
667       Возвращает (!bNormalized && ComponentType == FAccessor::EComponentType::F32) || (bNormalized && (ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::S16 || ComponentType == FAccessor::EComponentType::U8 || ComponentType == FAccessor::EComponentType::U16))
669     Ветка default
670       Вызывает ensure(false)
671       Выходит из ближайшего цикла или switch — break;
675 Возвращает false
```

<a id="sym-416068"></a>

## GLTF::FAccessor::CheckQuantizedComponentTypeForDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 678 · function

```
bool GLTF::FAccessor::CheckQuantizedComponentTypeForDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

AST · строки 678–731

```
680 Если (!bMorphTargetProperty)
683   Выбор ветви — switch (MeshAttributeType)
685     Ветка GLTF::EMeshAttributeType::POSITION
686       Возвращает ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::U8 || ComponentType == FAccessor::EComponentType::S16 || ComponentType == FAccessor::EComponentType::U16
687     Ветка GLTF::EMeshAttributeType::NORMAL
688     Ветка GLTF::EMeshAttributeType::TANGENT
689       Возвращает bNormalized && (ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::S16)
690     Ветка GLTF::EMeshAttributeType::TEXCOORD_0
691     Ветка GLTF::EMeshAttributeType::TEXCOORD_1
692     Ветка GLTF::EMeshAttributeType::TEXCOORD_2
693     Ветка GLTF::EMeshAttributeType::TEXCOORD_3
694     Ветка GLTF::EMeshAttributeType::TEXCOORD_4
695     Ветка GLTF::EMeshAttributeType::TEXCOORD_5
696     Ветка GLTF::EMeshAttributeType::TEXCOORD_6
697     Ветка GLTF::EMeshAttributeType::TEXCOORD_7
698       Возвращает (ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::S16) || (!bNormalized && (ComponentType == FAccessor::EComponentType::U8 || ComponentType == FAccessor::EComponentType::U16))
700     Ветка default
701       Вызывает ensure(false)
702       Выходит из ближайшего цикла или switch — break;
705 Иначе
708   Выбор ветви — switch (MeshAttributeType)
710     Ветка GLTF::EMeshAttributeType::POSITION
711       Возвращает ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::S16
712     Ветка GLTF::EMeshAttributeType::NORMAL
713     Ветка GLTF::EMeshAttributeType::TANGENT
714       Возвращает bNormalized && (ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::S16)
715     Ветка GLTF::EMeshAttributeType::TEXCOORD_0
716     Ветка GLTF::EMeshAttributeType::TEXCOORD_1
717     Ветка GLTF::EMeshAttributeType::TEXCOORD_2
718     Ветка GLTF::EMeshAttributeType::TEXCOORD_3
719     Ветка GLTF::EMeshAttributeType::TEXCOORD_4
720     Ветка GLTF::EMeshAttributeType::TEXCOORD_5
721     Ветка GLTF::EMeshAttributeType::TEXCOORD_6
722     Ветка GLTF::EMeshAttributeType::TEXCOORD_7
723       Возвращает !bNormalized && (ComponentType == FAccessor::EComponentType::S8 || ComponentType == FAccessor::EComponentType::S16)
724     Ветка default
725       Вызывает ensure(false)
726       Выходит из ближайшего цикла или switch — break;
730 Возвращает false
```

<a id="sym-416069"></a>

## GLTF::FAccessor::IsValidDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 733 · function

```
bool GLTF::FAccessor::IsValidDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

AST · строки 733–757

```
736 Если (!CheckAccessorTypeForDataType(MeshAttributeType, bMorphTargetProperty))
738   Возвращает false
742 Если (CheckNonQuantizedComponentTypeForDataType(MeshAttributeType, bMorphTargetProperty))
744   Возвращает true
748 Если (bQuantized)
750   Если (CheckQuantizedComponentTypeForDataType(MeshAttributeType, bMorphTargetProperty))
752     Возвращает true
756 Возвращает false
```

<a id="sym-416070"></a>

## GLTF::FAccessor::UpdateUnsignedIntWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 760 · function

```
void GLTF::FAccessor::UpdateUnsignedIntWithSparse(uint32 Index,uint32 & Data) const
```

AST · строки 760–775

```
762 Если (Sparse.bHasSparse)
764   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
765   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
766   Если (SparseArrayIndex != INDEX_NONE)
768     Объявляет — uint32 Buffer;
769     Если (AcquireUnsignedInt(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, Buffer))
771       Записывает в Data значение Buffer
```

<a id="sym-416071"></a>

## GLTF::FAccessor::UpdateUnsignedInt16x4WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 776 · function

```
void GLTF::FAccessor::UpdateUnsignedInt16x4WithSparse(uint32 Index,uint16 Data[4]) const
```

AST · строки 776–794

```
778 Если (Sparse.bHasSparse)
780   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
781   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
782   Если (SparseArrayIndex != INDEX_NONE)
784     Объявляет — uint16 Buffer[4];
785     Если (AcquireUnsignedInt16x4(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, Buffer))
787       Записывает в Data[0] значение Buffer[0]
788       Записывает в Data[1] значение Buffer[1]
789       Записывает в Data[2] значение Buffer[2]
790       Записывает в Data[3] значение Buffer[3]
```

<a id="sym-416072"></a>

## GLTF::FAccessor::UpdateFloatWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 796 · function

```
void GLTF::FAccessor::UpdateFloatWithSparse(uint32 Index,float & Data) const
```

AST · строки 796–811

```
798 Если (Sparse.bHasSparse)
800   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
801   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
802   Если (SparseArrayIndex != INDEX_NONE)
804     Объявляет — float Buffer;
805     Если (AcquireFloat(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, Buffer))
807       Записывает в Data значение Buffer
```

<a id="sym-416073"></a>

## GLTF::FAccessor::UpdateVec2WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 812 · function

```
void GLTF::FAccessor::UpdateVec2WithSparse(uint32 Index,FVector2D & Data) const
```

AST · строки 812–827

```
814 Если (Sparse.bHasSparse)
816   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
817   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
818   Если (SparseArrayIndex != INDEX_NONE)
820     Объявляет — FVector2D Buffer;
821     Если (AcquireVec2(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, bNormalized, Buffer))
823       Записывает в Data значение Buffer
```

<a id="sym-416074"></a>

## GLTF::FAccessor::UpdateVec3WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 828 · function

```
void GLTF::FAccessor::UpdateVec3WithSparse(uint32 Index,FVector & Data) const
```

AST · строки 828–843

```
830 Если (Sparse.bHasSparse)
832   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
833   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
834   Если (SparseArrayIndex != INDEX_NONE)
836     Объявляет — FVector Buffer;
837     Если (AcquireVec3(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, bNormalized, Buffer))
839       Записывает в Data значение Buffer
```

<a id="sym-416075"></a>

## GLTF::FAccessor::UpdateVec4WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 844 · function

```
void GLTF::FAccessor::UpdateVec4WithSparse(uint32 Index,FVector4 & Data) const
```

AST · строки 844–859

```
846 Если (Sparse.bHasSparse)
848   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
849   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
850   Если (SparseArrayIndex != INDEX_NONE)
852     Объявляет — FVector4 Buffer;
853     Если (AcquireVec4(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, bNormalized, Buffer))
855       Записывает в Data значение Buffer
```

<a id="sym-416076"></a>

## GLTF::FAccessor::UpdateMat4WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 861 · function

```
void GLTF::FAccessor::UpdateMat4WithSparse(uint32 Index,FMatrix & Data) const
```

AST · строки 861–876

```
863 Если (Sparse.bHasSparse)
865   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
866   Объявляет — int32 SparseArrayIndex = IndicesData.IndexOfByKey(Index);
867   Если (SparseArrayIndex != INDEX_NONE)
869     Объявляет — FMatrix Buffer;
870     Если (AcquireMat4(Index, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ByteStride, ComponentType, Buffer))
872       Записывает в Data значение Buffer
```

<a id="sym-416077"></a>

## GLTF::FAccessor::UpdateFloatArrayWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 878 · function

```
void GLTF::FAccessor::UpdateFloatArrayWithSparse(float * Data) const
```

AST · строки 878–901

```
880 Если (Sparse.bHasSparse && Sparse.Count)
882   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
884   Объявляет — TArray<float> ValueBuffer;
885   Вызывает ValueBuffer.SetNumUninitialized(Sparse.Count, EAllowShrinking::No)
887   Если (FillFloatArray(bNormalized, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ComponentType, ByteStride, Sparse.Count, ValueBuffer.GetData()))
889     Цикл — for (size_t Index = 0; Index < Sparse.Count; Index++)
891       Объявляет — const uint32 SparseIndex = IndicesData[Index];
892       Объявляет — const float SparseValue = ValueBuffer[Index];
894       Если (SparseIndex < Count)
896         Записывает в Data[SparseIndex] значение SparseValue
```

<a id="sym-416078"></a>

## GLTF::FAccessor::UpdateUnsignedIntArrayWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 902 · function

```
void GLTF::FAccessor::UpdateUnsignedIntArrayWithSparse(uint32 * Data) const
```

AST · строки 902–925

```
904 Если (Sparse.bHasSparse && Sparse.Count)
906   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
908   Объявляет — TArray<uint32> ValueBuffer;
909   Вызывает ValueBuffer.SetNumUninitialized(Sparse.Count, EAllowShrinking::No)
911   Если (FillUnsignedIntArray(Sparse.Values.BufferView, Sparse.Values.ByteOffset, ComponentType, Count, ValueBuffer.GetData()))
913     Цикл — for (size_t Index = 0; Index < Sparse.Count; Index++)
915       Объявляет — const uint32 SparseIndex = IndicesData[Index];
916       Объявляет — const float SparseValue = ValueBuffer[Index];
918       Если (SparseIndex < Count)
920         Записывает в Data[SparseIndex] значение SparseValue
```

<a id="sym-416079"></a>

## GLTF::FAccessor::UpdateArrayWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 928 · function

```
void GLTF::FAccessor::UpdateArrayWithSparse(ItemType * Data) const
```

AST · строки 928–950

```
930 Если (Sparse.bHasSparse && Sparse.Count)
932   Объявляет — TArray<uint32> IndicesData = AcquireUnsignedIntArray(Sparse.Count, Sparse.Indices.BufferView, Sparse.Indices.ByteOffset, Sparse.Indices.ComponentType);
934   Объявляет — TArray<ItemType> ValueBuffer;
935   Вызывает ValueBuffer.SetNumUninitialized(Sparse.Count, EAllowShrinking::No)
937   Вызывает CopyWithoutConversion<ItemType, ItemElementCount>(ByteStride, ComponentType, bNormalized, Sparse.Count, Sparse.Values.BufferView, Sparse.Values.ByteOffset, ValueBuffer.GetData())
939   Цикл — for (size_t Index = 0; Index < Sparse.Count; Index++)
941     Объявляет — const uint32 SparseIndex = IndicesData[Index];
942     Объявляет — const ItemType SparseValue = ValueBuffer[Index];
944     Если (SparseIndex < Count)
946       Записывает в Data[SparseIndex] значение SparseValue
```

<a id="sym-416080"></a>

## GLTF::FAccessor::FAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 953 · function

```
GLTF::FAccessor::FAccessor()
```

AST · строки 953–967

```
954 Инициализирует — : AccessorIndex(INDEX_NONE) , Count(0) , Type(EType::Unknown) , ComponentType(EComponentType::None) , bNormalized(false) , bQuantized(false) , Sparse() , BufferView() , ByteOffset(0) , NumberOfComponents(0) , ElementSize(0) , ByteStride(0)
966 Пустое тело функции.
```

<a id="sym-416081"></a>

## GLTF::FAccessor::FAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 969 · function

```
GLTF::FAccessor::FAccessor(uint32 InAccessorIndex,FBufferView & InBufferView,uint64 InOffset,uint32 InCount,EType InType,EComponentType InCompType,bool bInNormalized,const FSparse & InSparse)
```

AST · строки 969–987

```
973 Инициализирует — : AccessorIndex(InAccessorIndex) , Count(InCount) , Type(InType) , ComponentType(InCompType) , bNormalized(bInNormalized) , bQuantized(false) , Sparse(InSparse) , BufferView(InBufferView) , ByteOffset(InOffset) , NumberOfComponents(GetNumberOfComponents(Type)) , ElementSize(GetElementSize(Type, ComponentType)) // BufferView.ByteStride zero means elements are tightly packed , ByteStride(InBufferView.ByteStride ? InBufferView.ByteStride : ElementSize)
986 Пустое тело функции.
```

<a id="sym-416082"></a>

## GLTF::FAccessor::FAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 989 · function

```
GLTF::FAccessor::FAccessor(uint32 InAccessorIndex,uint32 InCount,EType InType,EComponentType InCompType,bool bInNormalized,const FSparse & InSparse)
```

AST · строки 989–1008

```
993 Инициализирует — : AccessorIndex(InAccessorIndex) , Count(InCount) , Type(InType) , ComponentType(InCompType) , bNormalized(bInNormalized) , bQuantized(false) , Sparse(InSparse) , BufferView() , ByteOffset(0) , NumberOfComponents(GetNumberOfComponents(Type)) , ElementSize(GetElementSize(Type, ComponentType)) // BufferView.ByteStride zero means elements are tightly packed , ByteStride(ElementSize)
1006 Пустое тело функции.
```

<a id="sym-416083"></a>

## GLTF::FAccessor::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1010 · function

```
bool GLTF::FAccessor::IsValid() const
```

AST · строки 1010–1047

```
1012 Если (Sparse.bHasSparse)
1014   Если (Sparse.Count > Count)
1017     Возвращает false
1020   Если (Sparse.Count > 0)
1022     Объявляет — const uint32 IndicesElementSize = ComponentSize[(int)Sparse.Indices.ComponentType];
1023     Если (!Sparse.Indices.BufferView.HasCapacityFor(Sparse.Count, Sparse.Indices.ByteOffset, IndicesElementSize, IndicesElementSize))
1025       Возвращает false
1028     Если (!Sparse.Values.BufferView.HasCapacityFor(Sparse.Count, Sparse.Values.ByteOffset, ElementSize, ElementSize))
1030       Возвращает false
1035   Если (BufferView.IsValid())
1037     Если (!BufferView.HasCapacityFor(Count, ByteOffset, ElementSize, ByteStride))
1039       Возвращает false
1043   Возвращает true
1046 Возвращает BufferView.HasCapacityFor(Count, ByteOffset, ElementSize, ByteStride)
```

<a id="sym-416084"></a>

## GLTF::FAccessor::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1049 · function

```
FMD5Hash GLTF::FAccessor::GetHash() const
```

AST · строки 1049–1083

```
1051 Если (!IsValid())
1053   Возвращает FMD5Hash()
1056 Объявляет — FMD5 MD5;
1059 Если (ByteStride == ElementSize)
1061   Вызывает MD5.Update(DataAt(0), Count * ElementSize)
1064 Иначе
1066   Цикл — for (uint32 Index = 0; Index < Count; ++Index)
1068     Вызывает MD5.Update(DataAt(Index), ElementSize)
1072 Объявляет — uint8 TypeInt = static_cast<uint8>(Type);
1073 Объявляет — uint8 ComponentInt = static_cast<uint8>(ComponentType);
1074 Объявляет — uint8 NormalizedInt = static_cast<uint8>(bNormalized);
1076 Вызывает MD5.Update(&TypeInt, sizeof(TypeInt))
1077 Вызывает MD5.Update(&ComponentInt, sizeof(ComponentInt))
1078 Вызывает MD5.Update(&NormalizedInt, sizeof(NormalizedInt))
1080 Объявляет — FMD5Hash Hash;
1081 Вызывает Hash.Set(MD5)
1082 Возвращает Hash
```

<a id="sym-416085"></a>

## GLTF::FAccessor::GetUnsignedInt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1085 · function

```
uint32 GLTF::FAccessor::GetUnsignedInt(uint32 Index) const
```

AST · строки 1085–1104

```
1089 Если (Index < Count)
1091   Если (Type == EType::Scalar && !bNormalized)
1093     Объявляет — uint32 Buffer;
1094     Если (!BufferView.IsValid() || AcquireUnsignedInt(Index, BufferView, ByteOffset, ByteStride, ComponentType, Buffer))
1096       Вызывает UpdateUnsignedIntWithSparse(Index, Buffer)
1097       Возвращает Buffer
1102 Вызывает ensure(false)
1103 Возвращает 0
```

<a id="sym-416086"></a>

## GLTF::FAccessor::GetUnsignedInt16x4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1106 · function

```
void GLTF::FAccessor::GetUnsignedInt16x4(uint32 Index,uint16 Values[4]) const
```

AST · строки 1106–1122

```
1110 Если (Index < Count)
1112   Если (Type == EType::Vec4 && !bNormalized)
1114     Если (!BufferView.IsValid() || AcquireUnsignedInt16x4(Index, BufferView, ByteOffset, ByteStride, ComponentType, Values))
1116       Вызывает UpdateUnsignedInt16x4WithSparse(Index, Values)
1117       Завершает вызов без значения
1121 Вызывает ensure(false)
```

<a id="sym-416087"></a>

## GLTF::FAccessor::GetFloat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1124 · function

```
float GLTF::FAccessor::GetFloat(uint32 Index) const
```

AST · строки 1124–1143

```
1128 Если (Index < Count)
1130   Если (Type == EType::Scalar && !bNormalized)
1132     Объявляет — float Buffer;
1133     Если (!BufferView.IsValid() || AcquireFloat(Index, BufferView, ByteOffset, ByteStride, ComponentType, Buffer))
1135       Вызывает UpdateFloatWithSparse(Index, Buffer)
1136       Возвращает Buffer
1141 Вызывает ensure(false)
1142 Возвращает 0.f
```

<a id="sym-416088"></a>

## GLTF::FAccessor::GetVec2

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1145 · function

```
FVector2D GLTF::FAccessor::GetVec2(uint32 Index) const
```

AST · строки 1145–1168

```
1153 Если (Index < Count)
1155   Если (Type == EType::Vec2)
1157     Объявляет — FVector2D Buffer;
1158     Если (!BufferView.IsValid() || AcquireVec2(Index, BufferView, ByteOffset, ByteStride, ComponentType, bNormalized, Buffer))
1160       Вызывает UpdateVec2WithSparse(Index, Buffer)
1161       Возвращает Buffer
1166 Вызывает ensure(false)
1167 Возвращает FVector2D::ZeroVector
```

<a id="sym-416089"></a>

## GLTF::FAccessor::GetVec3

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1170 · function

```
FVector GLTF::FAccessor::GetVec3(uint32 Index) const
```

AST · строки 1170–1193

```
1178 Если (Index < Count)
1180   Если (Type == EType::Vec3)
1182     Объявляет — FVector Buffer;
1183     Если (!BufferView.IsValid() || AcquireVec3(Index, BufferView, ByteOffset, ByteStride, ComponentType, bNormalized, Buffer))
1185       Вызывает UpdateVec3WithSparse(Index, Buffer)
1186       Возвращает Buffer
1191 Вызывает ensure(false)
1192 Возвращает FVector::ZeroVector
```

<a id="sym-416090"></a>

## GLTF::FAccessor::GetVec4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1195 · function

```
FVector4 GLTF::FAccessor::GetVec4(uint32 Index) const
```

AST · строки 1195–1218

```
1203 Если (Index < Count)
1205   Если (Type == EType::Vec4)
1207     Объявляет — FVector4 Buffer;
1208     Если (!BufferView.IsValid() || AcquireVec4(Index, BufferView, ByteOffset, ByteStride, ComponentType, bNormalized, Buffer))
1210       Вызывает UpdateVec4WithSparse(Index, Buffer)
1211       Возвращает Buffer
1216 Вызывает ensure(false)
1217 Возвращает FVector4()
```

<a id="sym-416091"></a>

## GLTF::FAccessor::GetMat4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1220 · function

```
FMatrix GLTF::FAccessor::GetMat4(uint32 Index) const
```

AST · строки 1220–1239

```
1224 Если (Index < Count)
1226   Если (Type == EType::Mat4)
1228     Объявляет — FMatrix Buffer;
1229     Если (!BufferView.IsValid() || AcquireMat4(Index, BufferView, ByteOffset, ByteStride, ComponentType, Buffer))
1231       Вызывает UpdateMat4WithSparse(Index, Buffer)
1232       Возвращает Buffer
1237 Вызывает ensure(false)
1238 Возвращает FMatrix()
```

<a id="sym-416092"></a>

## GLTF::FAccessor::GetUnsignedIntArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1241 · function

```
void GLTF::FAccessor::GetUnsignedIntArray(uint32 * Buffer) const
```

AST · строки 1241–1253

```
1243 Если (Type == EType::Scalar && !bNormalized)
1245   Если (!BufferView.IsValid() || FillUnsignedIntArray(BufferView, ByteOffset, ComponentType, Count, Buffer))
1247     Вызывает UpdateUnsignedIntArrayWithSparse(Buffer)
1248     Завершает вызов без значения
1252 Вызывает ensure(false)
```

<a id="sym-416093"></a>

## GLTF::FAccessor::GetFloatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1255 · function

```
void GLTF::FAccessor::GetFloatArray(float * Buffer) const
```

AST · строки 1255–1267

```
1257 Если (Type == EType::Scalar)
1259   Если (!BufferView.IsValid() || FillFloatArray(bNormalized, BufferView, ByteOffset, ComponentType, ByteStride, Count, Buffer))
1261     Вызывает UpdateFloatArrayWithSparse(Buffer)
1262     Завершает вызов без значения
1266 Вызывает ensure(false)
```

<a id="sym-416094"></a>

## GLTF::FAccessor::GetVec2Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1269 · function

```
void GLTF::FAccessor::GetVec2Array(FVector2f * Buffer) const
```

AST · строки 1269–1277

```
1271 Если (!ensure(Type == EType::Vec2))
1273   Завершает вызов без значения
1275 Вызывает CopyWithoutConversion<FVector2f, 2>(*this, Buffer)
1276 Вызывает UpdateArrayWithSparse<FVector2f, 2>(Buffer)
```

<a id="sym-416095"></a>

## GLTF::FAccessor::GetVec3Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1279 · function

```
void GLTF::FAccessor::GetVec3Array(FVector3f * Buffer) const
```

AST · строки 1279–1287

```
1281 Если (!ensure(Type == EType::Vec3))
1283   Завершает вызов без значения
1285 Вызывает CopyWithoutConversion<FVector3f, 3>(*this, Buffer)
1286 Вызывает UpdateArrayWithSparse<FVector3f, 3>(Buffer)
```

<a id="sym-416096"></a>

## GLTF::FAccessor::GetVec4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1289 · function

```
void GLTF::FAccessor::GetVec4Array(FVector4f * Buffer) const
```

AST · строки 1289–1297

```
1291 Если (!ensure(Type == EType::Vec4))
1293   Завершает вызов без значения
1295 Вызывает CopyWithoutConversion<FVector4f, 4>(*this, Buffer)
1296 Вызывает UpdateArrayWithSparse<FVector4f, 4>(Buffer)
```

<a id="sym-416097"></a>

## GLTF::FAccessor::GetMat4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1299 · function

```
void GLTF::FAccessor::GetMat4Array(FMatrix44f * Buffer) const
```

AST · строки 1299–1312

```
1301 Если (Type == EType::Mat4 && ComponentType == EComponentType::F32)
1303   Цикл — for (uint32 Index = 0; Index < Count; ++Index)
1305     Объявляет — const void* Pointer = DataAt(Index);
1306     Записывает в Buffer[Index] значение FMatrix44f(GetMatrix(Pointer))
1308   Завершает вызов без значения
1311 Вызывает ensure(false)
```

<a id="sym-416098"></a>

## GLTF::FAccessor::DataAt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1314 · function

```
const uint8 * GLTF::FAccessor::DataAt(uint32 Index) const
```

AST · строки 1314–1318

```
1316 Объявляет — const uint32 Offset = Index * ByteStride;
1317 Возвращает BufferView.DataAt(Offset + ByteOffset)
```

<a id="sym-416099"></a>

## GLTF::FAccessor::GetUnsignedIntArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1320 · function

```
void GLTF::FAccessor::GetUnsignedIntArray(TArray<uint32> & Buffer) const
```

AST · строки 1320–1327

```
1322 Если (IsValid())
1324   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1325   Вызывает GetUnsignedIntArray(Buffer.GetData())
```

<a id="sym-416100"></a>

## GLTF::FAccessor::GetFloatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1329 · function

```
void GLTF::FAccessor::GetFloatArray(TArray<float> & Buffer) const
```

AST · строки 1329–1336

```
1331 Если (IsValid())
1333   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1334   Вызывает GetFloatArray(Buffer.GetData())
```

<a id="sym-416101"></a>

## GLTF::FAccessor::GetVec2Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1338 · function

```
void GLTF::FAccessor::GetVec2Array(TArray<FVector2f> & Buffer) const
```

AST · строки 1338–1345

```
1340 Если (IsValid())
1342   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1343   Вызывает GetVec2Array(Buffer.GetData())
```

<a id="sym-416102"></a>

## GLTF::FAccessor::GetVec3Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1347 · function

```
void GLTF::FAccessor::GetVec3Array(TArray<FVector3f> & Buffer) const
```

AST · строки 1347–1354

```
1349 Если (IsValid())
1351   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1352   Вызывает GetVec3Array(Buffer.GetData())
```

<a id="sym-416103"></a>

## GLTF::FAccessor::GetCoordArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1356 · function

```
void GLTF::FAccessor::GetCoordArray(TArray<FVector3f> & Buffer) const
```

AST · строки 1356–1363

```
1358 Если (IsValid())
1360   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1361   Вызывает GetCoordArray(Buffer.GetData())
```

<a id="sym-416104"></a>

## GLTF::FAccessor::GetVec4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1365 · function

```
void GLTF::FAccessor::GetVec4Array(TArray<FVector4f> & Buffer) const
```

AST · строки 1365–1372

```
1367 Если (IsValid())
1369   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1370   Вызывает GetVec4Array(Buffer.GetData())
```

<a id="sym-416105"></a>

## GLTF::FAccessor::GetQuatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1374 · function

```
void GLTF::FAccessor::GetQuatArray(TArray<FVector4f> & Buffer) const
```

AST · строки 1374–1381

```
1376 Если (IsValid())
1378   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1379   Вызывает GetQuatArray(Buffer.GetData())
```

<a id="sym-416106"></a>

## GLTF::FAccessor::GetMat4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAccessor.cpp, строка 1383 · function

```
void GLTF::FAccessor::GetMat4Array(TArray<FMatrix44f> & Buffer) const
```

AST · строки 1383–1390

```
1385 Если (IsValid())
1387   Вызывает Buffer.SetNumZeroed(Count, EAllowShrinking::No)
1388   Вызывает GetMat4Array(Buffer.GetData())
```

<a id="sym-416107"></a>

## GLTF::__anon98e6e7b80111::GenerateNames

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 19 · function

```
void GLTF::__anon98e6e7b80111::GenerateNames(const FString & Prefix,TArray<T> & Objects)
```

AST · строки 19–34

```
21 Цикл — for (int32 Index = 0; Index < Objects.Num(); ++Index)
23   Объявляет — T& Obj = Objects[Index];
25   Записывает в Obj.UniqueId значение Prefix + FString::FromInt(Index)
27   Если (Obj.Name.IsEmpty())
29     Записывает в Obj.Name значение Obj.UniqueId
32   Вызывает UE::Interchange::SanitizeName(Obj.Name)
```

<a id="sym-416108"></a>

## GLTF::__anon98e6e7b80111::ValidateFNameCriteria

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 40 · function

```
void GLTF::__anon98e6e7b80111::ValidateFNameCriteria(const FString & Prefix,TArray<T> & Objects)
```

AST · строки 40–55

```
42 Цикл — for (int32 Index = 0; Index < Objects.Num(); ++Index)
44   Объявляет — T& Obj = Objects[Index];
46   Если (!Obj.Name.IsEmpty())
48     Объявляет — FName SanitizationTest(*Obj.Name);
49     Если (SanitizationTest.IsNone())
51       Записывает в Obj.Name значение Prefix + Obj.Name
```

<a id="sym-416109"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetScenePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 59 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetScenePrefix(const FString & AssetName)
```

AST · строки 59–62

```
61 Возвращает AssetName + TEXT("_scene_")
```

<a id="sym-416110"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetNodePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 64 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetNodePrefix(const FString & AssetName)
```

AST · строки 64–67

```
66 Возвращает AssetName + TEXT("_node_")
```

<a id="sym-416111"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetJointPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 69 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetJointPrefix(const FString & AssetName)
```

AST · строки 69–72

```
71 Возвращает AssetName + TEXT("_joint_")
```

<a id="sym-416112"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetTexturePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 74 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetTexturePrefix(const FString & AssetName)
```

AST · строки 74–77

```
76 Возвращает AssetName + TEXT("_texture_")
```

<a id="sym-416113"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetCameraPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 79 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetCameraPrefix(const FString & AssetName)
```

AST · строки 79–82

```
81 Возвращает AssetName + TEXT("_camera_")
```

<a id="sym-416114"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetLightPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 84 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetLightPrefix(const FString & AssetName)
```

AST · строки 84–87

```
86 Возвращает AssetName + TEXT("_light_")
```

<a id="sym-416115"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetMaterialPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 89 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetMaterialPrefix(const FString & AssetName)
```

AST · строки 89–92

```
91 Возвращает AssetName + TEXT("_material_")
```

<a id="sym-416116"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetSkinPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 94 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetSkinPrefix(const FString & AssetName)
```

AST · строки 94–97

```
96 Возвращает AssetName + TEXT("_skin_")
```

<a id="sym-416117"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetAnimationPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 99 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetAnimationPrefix(const FString & AssetName)
```

AST · строки 99–102

```
101 Возвращает AssetName + TEXT("_animation_")
```

<a id="sym-416118"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetImagePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 104 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetImagePrefix(const FString & AssetName)
```

AST · строки 104–107

```
106 Возвращает AssetName + TEXT("_image_")
```

<a id="sym-416119"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetMeshPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 109 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetMeshPrefix(const FString & AssetName)
```

AST · строки 109–112

```
111 Возвращает AssetName + TEXT("_mesh_")
```

<a id="sym-416120"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetIESPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 114 · function

```
FString GLTF::GLTFNodePrefixStaticHelper::GetIESPrefix(const FString & AssetName)
```

AST · строки 114–117

```
116 Возвращает AssetName + TEXT("_IES_")
```

<a id="sym-416121"></a>

## GLTF::FMetadata::GetExtraData

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 119 · function

```
const FMetadata::FExtraData * GLTF::FMetadata::GetExtraData(const FString & Name) const
```

AST · строки 119–122

```
121 Возвращает Extras.FindByPredicate([&Name](const FMetadata::FExtraData& Data) { return Data.Name == Name; })
```

<a id="sym-416122"></a>

## GLTF::FMetadata::GetExtraData::__anon98e6e7b80202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 121 · function

```
GLTF::FMetadata::GetExtraData::__anon98e6e7b80202(const FMetadata::FExtraData& Data)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [&Name]
121 Возвращает Data.Name == Name
```

<a id="sym-416123"></a>

## GLTF::FAsset::Clear

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 134 · function

```
void GLTF::FAsset::Clear(uint32 BinBufferKBytes,uint32 ExtraBinBufferKBytes)
```

AST · строки 134–161

```
136 Вызывает Buffers.Empty()
137 Вызывает BufferViews.Empty()
138 Вызывает Accessors.Empty()
139 Вызывает Meshes.Empty()
141 Вызывает Scenes.Empty()
142 Вызывает Nodes.Empty()
143 Вызывает Cameras.Empty()
144 Вызывает Lights.Empty()
145 Вызывает Skins.Empty()
147 Вызывает Images.Empty()
148 Вызывает Samplers.Empty()
149 Вызывает Textures.Empty()
150 Вызывает Materials.Empty()
152 Вызывает ProcessedExtensions.Empty((int)EExtension::Count)
153 Вызывает ExtensionsRequired.Empty()
154 Вызывает Metadata.GeneratorName.Empty()
155 Вызывает Metadata.Extras.Empty()
157 Если (BinData.Num() > 0)
158   Вызывает BinData.Empty(BinBufferKBytes * 1024)
159 Если (ExtraBinData.Num() > 0)
160   Вызывает ExtraBinData.Empty(ExtraBinBufferKBytes * 1024)
```

<a id="sym-416124"></a>

## GLTF::FAsset::GenerateNames

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 163 · function

```
void GLTF::FAsset::GenerateNames()
```

AST · строки 163–381

```
166 Объявляет — const FString ScenePrefix = GLTFNodePrefixStaticHelper::GetScenePrefix(Name);
167 Цикл — for (size_t SceneIndex = 0; SceneIndex < Scenes.Num(); SceneIndex++)
169   Объявляет — FScene& Scene = Scenes[SceneIndex];
171   Записывает в Scene.UniqueId значение ScenePrefix + FString::FromInt(SceneIndex)
173   Если (Scene.Name.IsEmpty())
175     Записывает в Scene.Name значение Scene.UniqueId
178   Вызывает UE::Interchange::SanitizeName(Scene.Name)
187 Объявляет — TSet<FString> Names;
189 Объявляет — const FString NodePrefix = GLTFNodePrefixStaticHelper::GetNodePrefix(Name);
190 Объявляет — const FString JointPrefix = GLTFNodePrefixStaticHelper::GetJointPrefix(Name);
191 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
193   Объявляет — FNode& Node = Nodes[NodeIndex];
195   Объявляет — bool bIsJoint = Node.Type == FNode::EType::Joint;
196   Записывает в Node.UniqueId значение (bIsJoint ? JointPrefix : NodePrefix)
198   Записывает в Node.UniqueId значение Node.UniqueId + FString::FromInt(NodeIndex)
200   Если (Node.Name.IsEmpty())
202     Записывает в Node.Name значение Node.UniqueId
205   Вызывает UE::Interchange::SanitizeName(Node.Name, bIsJoint)
207   Если (Names.Contains(Node.Name))
210     Обновляет Node.Name операцией += с TEXT("_") + FMD5::HashAnsiString(*Node.UniqueId)
213   Вызывает Names.Add(Node.Name)
218 Объявляет — const FString TexPrefix = GLTFNodePrefixStaticHelper::GetTexturePrefix(Name);
219 Цикл — for (int32 TextureIndex = 0; TextureIndex < Textures.Num(); ++TextureIndex)
221   Объявляет — FTexture& Tex = Textures[TextureIndex];
223   Записывает в Tex.UniqueId значение TexPrefix + FString::FromInt(TextureIndex)
225   Если (!Tex.Name.IsEmpty())
229   Иначе
229     Если (!Tex.Source.Name.IsEmpty())
231       Записывает в Tex.Name значение Tex.Source.Name
233     Иначе
233       Если (!Tex.Source.URI.IsEmpty())
236         Если (Tex.Source.URI.StartsWith(TEXT("data:")))
238           Записывает в Tex.Name значение Tex.UniqueId
240         Иначе
242           Записывает в Tex.Name значение FPaths::GetBaseFilename(Tex.Source.URI)
245       Иначе
247         Записывает в Tex.Name значение Tex.UniqueId
250   Вызывает UE::Interchange::SanitizeName(Tex.Name)
255 Объявляет — const FString CameraPrefix = GLTFNodePrefixStaticHelper::GetCameraPrefix(Name);
256 Цикл — for (int32 CameraIndex = 0; CameraIndex < Cameras.Num(); ++CameraIndex)
258   Объявляет — FCamera& Camera = Cameras[CameraIndex];
260   Записывает в Camera.UniqueId значение CameraPrefix + FString::FromInt(CameraIndex)
262   Если (Camera.Name.IsEmpty())
264     Если (!Camera.Node.Name.IsEmpty())
266       Записывает в Camera.Name значение Camera.Node.Name
268     Иначе
270       Записывает в Camera.Name значение Camera.UniqueId
274   Вызывает UE::Interchange::SanitizeName(Camera.Name)
279 Объявляет — const FString LightPrefix = GLTFNodePrefixStaticHelper::GetLightPrefix(Name);
280 Цикл — for (int32 LightIndex = 0; LightIndex < Lights.Num(); ++LightIndex)
282   Объявляет — FLight& Light = Lights[LightIndex];
284   Записывает в Light.UniqueId значение LightPrefix + FString::FromInt(LightIndex)
286   Если (Light.Name.IsEmpty())
288     Если (Light.Node && !Light.Node->Name.IsEmpty())
290       Записывает в Light.Name значение Light.Node->Name
292     Иначе
294       Записывает в Light.Name значение Light.UniqueId
298   Вызывает UE::Interchange::SanitizeName(Light.Name)
307 Вызывает GLTF::GenerateNames(GLTFNodePrefixStaticHelper::GetMaterialPrefix(Name), Materials)
308 Вызывает GLTF::GenerateNames(GLTFNodePrefixStaticHelper::GetSkinPrefix(Name), Skins)
309 Вызывает GLTF::GenerateNames(GLTFNodePrefixStaticHelper::GetAnimationPrefix(Name), Animations)
310 Вызывает GLTF::GenerateNames(GLTFNodePrefixStaticHelper::GetImagePrefix(Name), Images)
311 Вызывает GLTF::GenerateNames(GLTFNodePrefixStaticHelper::GetMeshPrefix(Name), Meshes)
312 Вызывает GLTF::GenerateNames(GLTFNodePrefixStaticHelper::GetIESPrefix(Name), LightsIES)
315 Вызывает GLTF::ValidateFNameCriteria(TEXT("Material_"), Materials)
316 Вызывает GLTF::ValidateFNameCriteria(TEXT("Texture_"), Textures)
317 Вызывает GLTF::ValidateFNameCriteria(TEXT("Mesh_"), Meshes)
318 Вызывает GLTF::ValidateFNameCriteria(TEXT("Animation_"), Animations)
319 Вызывает GLTF::ValidateFNameCriteria(TEXT("TextureIES_"), LightsIES)
323 Объявляет — TSet<FString> MorphTargetNamesUniquenessCheckAcrossMeshes;
324 Объявляет — int32 MorphTargetCounterAcrossMeshes = 0;
325 Цикл — for (int32 MeshIndex = 0; MeshIndex < Meshes.Num(); MeshIndex++)
327   Если (Meshes[MeshIndex].Primitives.Num() > 0)
329     Объявляет — TSet<FString> MorphTargetNamesUniquenessCheck;
331     Перебор — for (const FString& MorphTargetName : Meshes[MeshIndex].MorphTargetNames)
333       Вызывает MorphTargetNamesUniquenessCheckAcrossMeshes.Add(MorphTargetName)
334       Операция — MorphTargetCounterAcrossMeshes++
337       Вызывает MorphTargetNamesUniquenessCheck.Add(MorphTargetName)
340     Если (MorphTargetNamesUniquenessCheck.Num() != Meshes[MeshIndex].MorphTargetNames.Num())
342       Вызывает Meshes[MeshIndex].MorphTargetNames.Empty()
346 Объявляет — bool bReBuildMorphTargetNames = MorphTargetNamesUniquenessCheckAcrossMeshes.Num() != MorphTargetCounterAcrossMeshes;
348 Цикл — for (int32 MeshIndex = 0; MeshIndex < Meshes.Num(); MeshIndex++)
350   Если (Meshes[MeshIndex].Primitives.Num() > 0)
355     Если (bReBuildMorphTargetNames)
357       Вызывает Meshes[MeshIndex].MorphTargetNames.Empty()
363     Объявляет — int32 NumberOfMorphTargets = Meshes[MeshIndex].NumberOfMorphTargetsPerPrimitive();
364     Если (NumberOfMorphTargets != Meshes[MeshIndex].MorphTargetNames.Num())
366       Вызывает Meshes[MeshIndex].MorphTargetNames.Empty()
370     Если (Meshes[MeshIndex].MorphTargetNames.IsEmpty())
372       Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < NumberOfMorphTargets; MorphTargetIndex++)
374         Вызывает Meshes[MeshIndex].MorphTargetNames.Add(Meshes[MeshIndex].UniqueId + TEXT("_") + LexToString(MorphTargetIndex) + TEXT("_MorphTarget"))
377       Вызывает Meshes[MeshIndex].GenerateIsValidCache(false)
```

<a id="sym-416125"></a>

## GLTF::FAsset::GetRootNodes

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 383 · function

```
void GLTF::FAsset::GetRootNodes(TArray<int32> & NodeIndices)
```

AST · строки 383–411

```
385 Объявляет — TMap<int32, uint32> VisitCount;
386 Вызывает VisitCount.Reserve(Nodes.Num())
387 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
389   Перебор — for (int32 ChildIndex : Nodes[NodeIndex].Children)
391     Объявляет — uint32* Found = VisitCount.Find(ChildIndex);
392     Если (Found)
394       Операция — (*Found)++
396     Иначе
398       Записывает в VisitCount.Add(ChildIndex) значение 1
403 Вызывает NodeIndices.Empty()
404 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
406   Если (!VisitCount.Contains(NodeIndex))
407     Вызывает NodeIndices.Add(NodeIndex)
408   Иначе
409     Вызывает ensure(VisitCount[NodeIndex] == 1)
```

<a id="sym-416126"></a>

## GLTF::FAsset::ValidationCheck

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 413 · function

```
FAsset::EValidationCheck GLTF::FAsset::ValidationCheck() const
```

AST · строки 413–450

```
415 Объявляет — int32 Res = EValidationCheck::Valid;
416 Если (Meshes.FindByPredicate([](const FMesh& Mesh) { return !Mesh.IsValid(); }))
418   Обновляет Res операцией |= с InvalidMeshPresent
421 Если (Nodes.FindByPredicate([this](const FNode& Node) { if (Node.MeshIndex != INDEX_NONE) { //check Mesh index validity: if (!Meshes.IsValidIndex(Node.MeshIndex)) { return false; } //Check Morph Target Weights: // Number of MorphTargets across primitives are validated in Mesh.IsValid. if (Node.MorphTargetWeights.Num() > 0 && (Node.MorphTargetWeights.Num() != Meshes[Node.MeshIndex].NumberOfMorphTargetsPerPrimitive())) { return false; } } return !Node.Transform.IsValid(); }))
442   Обновляет Res операцией |= с InvalidNodePresent
449 Возвращает static_cast<EValidationCheck>(Res)
```

<a id="sym-416127"></a>

## GLTF::FAsset::ValidationCheck::__anon98e6e7b80302

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 416 · function

```
GLTF::FAsset::ValidationCheck::__anon98e6e7b80302(const FMesh& Mesh)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — []
416 Возвращает !Mesh.IsValid()
```

<a id="sym-416128"></a>

## GLTF::FAsset::ValidationCheck::__anon98e6e7b80402

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 422 · function

```
GLTF::FAsset::ValidationCheck::__anon98e6e7b80402(const FNode& Node)
```

Лямбда AST · строки 422–440

```
421 Захват лямбды — [this]
423 Если (Node.MeshIndex != INDEX_NONE)
426   Если (!Meshes.IsValidIndex(Node.MeshIndex))
428     Возвращает false
433   Если (Node.MorphTargetWeights.Num() > 0 && (Node.MorphTargetWeights.Num() != Meshes[Node.MeshIndex].NumberOfMorphTargetsPerPrimitive()))
435     Возвращает false
439 Возвращает !Node.Transform.IsValid()
```

<a id="sym-416129"></a>

## GLTF::ToString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 452 · function

```
const TCHAR * GLTF::ToString(EExtension Extension)
```

AST · строки 452–505

```
454 Выбор ветви — switch (Extension)
456   Ветка GLTF::EExtension::KHR_MaterialsPbrSpecularGlossiness
457     Возвращает TEXT("KHR_materials_pbrSpecularGlossiness")
458   Ветка GLTF::EExtension::KHR_MaterialsUnlit
459     Возвращает TEXT("KHR_materials_unlit")
460   Ветка GLTF::EExtension::KHR_MaterialsClearCoat
461     Возвращает TEXT("KHR_materials_clearcoat")
462   Ветка GLTF::EExtension::KHR_MaterialsTransmission
463     Возвращает TEXT("KHR_materials_transmission")
464   Ветка GLTF::EExtension::KHR_MaterialsSheen
465     Возвращает TEXT("KHR_materials_sheen")
466   Ветка GLTF::EExtension::KHR_MaterialsVariants
467     Возвращает TEXT("KHR_materials_variants")
468   Ветка GLTF::EExtension::KHR_MaterialsIOR
469     Возвращает TEXT("KHR_materials_ior")
470   Ветка GLTF::EExtension::KHR_MaterialsSpecular
471     Возвращает TEXT("KHR_materials_specular")
472   Ветка GLTF::EExtension::KHR_MaterialsEmissiveStrength
473     Возвращает TEXT("KHR_materials_emissive_strength")
474   Ветка GLTF::EExtension::KHR_MaterialsIridescence
475     Возвращает TEXT("KHR_materials_iridescence")
476   Ветка GLTF::EExtension::KHR_MaterialsAnisotropy
477     Возвращает TEXT("KHR_materials_anisotropy")
478   Ветка GLTF::EExtension::KHR_MaterialsVolume
479     Возвращает TEXT("KHR_materials_volume")
480   Ветка GLTF::EExtension::KHR_TextureTransform
481     Возвращает TEXT("KHR_texture_transform")
482   Ветка GLTF::EExtension::KHR_DracoMeshCompression
483     Возвращает TEXT("KHR_draco_mesh_compression")
484   Ветка GLTF::EExtension::KHR_LightsPunctual
485     Возвращает TEXT("KHR_lights_punctual")
486   Ветка GLTF::EExtension::KHR_Lights
487     Возвращает TEXT("KHR_lights")
488   Ветка GLTF::EExtension::EXT_LightsIES
489     Возвращает TEXT("EXT_lights_ies")
490   Ветка GLTF::EExtension::KHR_Blend
491     Возвращает TEXT("KHR_blend")
492   Ветка GLTF::EExtension::MSFT_TextureDDS
493     Возвращает TEXT("MSFT_texture_dds")
494   Ветка GLTF::EExtension::MSFT_PackingNormalRoughnessMetallic
495     Возвращает TEXT("MSFT_packing_normalRoughnessMetallic")
496   Ветка GLTF::EExtension::MSFT_PackingOcclusionRoughnessMetallic
497     Возвращает TEXT("MSFT_packing_occlusionRoughnessMetallic")
498   Ветка GLTF::EExtension::KHR_MeshQuantization
499     Возвращает TEXT("KHR_mesh_quantization")
500   Ветка GLTF::EExtension::Count
501     Вызывает ensure(false)
502   Ветка default
503     Возвращает TEXT("UnknwonExtension")
```

<a id="sym-416130"></a>

## GLTF::FAsset::CreateBuffersForAccessorIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFAsset.cpp, строка 507 · function

```
FAccessor & GLTF::FAsset::CreateBuffersForAccessorIndex(uint32 AccessorIndex)
```

Границы Ctags · строки 507–538

```
509 Если (!Accessors.IsValidIndex(AccessorIndex))
511   Объявляет — static FAccessor EmptyAccessor;
512   Возвращает EmptyAccessor
515 Объявляет — FAccessor& Accessor = Accessors[AccessorIndex];
517 Объявляет — uint32 NumberOfComponents = Accessor.NumberOfComponents;
518 Объявляет — uint32 Stride = Accessor.ByteStride;
519 Объявляет — uint32 Count = Accessor.Count;
520 Объявляет — uint64 BufferSize = Stride * Count;
523 Объявляет — TArray64<uint8>& BinaryData = UncompressedDracoBinData.AddDefaulted_GetRef();
524 Вызывает BinaryData.Reserve(BufferSize)
525 Вызывает BinaryData.SetNumUninitialized(BufferSize)
528 Объявляет — FBuffer Buffer(BufferSize);
529 Записывает в Buffer.Data значение BinaryData.GetData()
532 Объявляет — FBufferView UncompressedBufferView(Buffer, 0, BufferSize, Stride);
535 Записывает в Accessor.BufferView значение UncompressedBufferView
537 Возвращает Accessor
```

<a id="sym-416131"></a>

## GLTF::__anonee18a0900111::Pad4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 13 · function

```
uint32 GLTF::__anonee18a0900111::Pad4(uint32 X)
```

AST · строки 13–16

```
15 Возвращает (X + 3) & ~3
```

<a id="sym-416132"></a>

## GLTF::__anonee18a0900111::Pad4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 17 · function

```
uint64 GLTF::__anonee18a0900111::Pad4(uint64 X)
```

AST · строки 17–20

```
19 Возвращает (X + 3) & ~3
```

<a id="sym-416133"></a>

## GLTF::__anonee18a0900111::SignatureMatches

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 22 · function

```
bool GLTF::__anonee18a0900111::SignatureMatches(uint32 Signature,const char * ExpectedSignature)
```

AST · строки 22–25

```
24 Возвращает Signature == *(const uint32*)ExpectedSignature
```

<a id="sym-416134"></a>

## GLTF::__anonee18a0900111::IsHeaderValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 27 · function

```
bool GLTF::__anonee18a0900111::IsHeaderValid(FArchive & Archive)
```

AST · строки 27–53

```
34 Объявляет — const int64 FileSize = Archive.TotalSize();
35 Если (FileSize < 12)
37   Возвращает false
40 Объявляет — uint32 Magic;
41 Вызывает Archive.SerializeInt(Magic, MAX_uint32)
42 Объявляет — bool MagicOk = SignatureMatches(Magic, "glTF");
44 Объявляет — uint32 Version;
45 Вызывает Archive.SerializeInt(Version, MAX_uint32)
46 Объявляет — bool VersionOk = Version == 2;
48 Объявляет — uint32 Size;
49 Вызывает Archive.SerializeInt(Size, MAX_uint32)
50 Объявляет — bool SizeOk = Size == FileSize;
52 Возвращает MagicOk && VersionOk && SizeOk
```

<a id="sym-416135"></a>

## GLTF::__anonee18a0900111::ReadJSONChunk

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 55 · function

```
bool GLTF::__anonee18a0900111::ReadJSONChunk(FArchive & FileReader,const char * ExpectedChunkType,bool & OutHasMoreData,TArray<uint8> & OutData)
```

AST · строки 55–95

```
58 Объявляет — uint32 Offset = FileReader.Tell();
59 Объявляет — uint32 AlignedOffset = Pad4(Offset);
60 Если (Offset != AlignedOffset)
62   Вызывает FileReader.Seek(AlignedOffset)
66 Объявляет — uint32 ChunkType, ChunkDataSize;
67 Вызывает FileReader.SerializeInt(ChunkDataSize, MAX_uint32)
68 Вызывает FileReader.SerializeInt(ChunkType, MAX_uint32)
70 Объявляет — constexpr uint32 ChunkHeaderSize = 8;
71 Объявляет — const uint32 AvailableData = FileReader.TotalSize() - (AlignedOffset + ChunkHeaderSize);
74 Записывает в OutHasMoreData значение AvailableData - Pad4(ChunkDataSize) >= ChunkHeaderSize
77 Если (ChunkDataSize > AvailableData)
79   Возвращает false
82 Если (SignatureMatches(ChunkType, ExpectedChunkType))
85   Вызывает OutData.SetNumUninitialized(ChunkDataSize, EAllowShrinking::Yes)
86   Вызывает FileReader.Serialize(OutData.GetData(), ChunkDataSize)
87   Возвращает true
89 Иначе
92   Вызывает FileReader.Seek(AlignedOffset + ChunkHeaderSize + ChunkDataSize)
93   Возвращает false
```

<a id="sym-416136"></a>

## GLTF::__anonee18a0900111::ReadBinChunk

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 97 · function

```
bool GLTF::__anonee18a0900111::ReadBinChunk(FArchive & FileReader,const char * ExpectedChunkType,bool & OutHasMoreData,TArray64<uint8> & OutData)
```

AST · строки 97–137

```
100 Объявляет — uint64 Offset = FileReader.Tell();
101 Объявляет — uint64 AlignedOffset = Pad4(Offset);
102 Если (Offset != AlignedOffset)
104   Вызывает FileReader.Seek(AlignedOffset)
108 Объявляет — uint32 ChunkType, ChunkDataSize;
109 Операция — FileReader << ChunkDataSize
110 Операция — FileReader << ChunkType
112 Объявляет — constexpr uint64 ChunkHeaderSize = 8;
113 Объявляет — const uint64 AvailableData = FileReader.TotalSize() - (AlignedOffset + ChunkHeaderSize);
116 Записывает в OutHasMoreData значение AvailableData - Pad4(ChunkDataSize) >= ChunkHeaderSize
119 Если (ChunkDataSize > AvailableData)
121   Возвращает false
124 Если (SignatureMatches(ChunkType, ExpectedChunkType))
127   Вызывает OutData.SetNumUninitialized(ChunkDataSize, EAllowShrinking::Yes)
128   Вызывает FileReader.Serialize(OutData.GetData(), ChunkDataSize)
129   Возвращает true
131 Иначе
134   Вызывает FileReader.Seek(AlignedOffset + ChunkHeaderSize + ChunkDataSize)
135   Возвращает false
```

<a id="sym-416137"></a>

## GLTF::FBinaryFileReader::FBinaryFileReader

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 140 · function

```
GLTF::FBinaryFileReader::FBinaryFileReader()
```

AST · строки 140–143

```
141 Инициализирует — : BinChunk(nullptr)
142 Пустое тело функции.
```

<a id="sym-416138"></a>

## GLTF::FBinaryFileReader::ReadFile

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.cpp, строка 145 · function

```
bool GLTF::FBinaryFileReader::ReadFile(FArchive & FileReader)
```

AST · строки 145–179

```
147 Если (!ensure(BinChunk))
149   Возвращает false
152 Вызывает Messages.Empty()
157 Если (!IsHeaderValid(FileReader))
159   Вызывает Messages.Emplace(EMessageSeverity::Error, NSLOCTEXT("InterchangeGLTFBinaryReader", "InvalidHeader", "Invalid GLTF header!"))
160   Возвращает false
163 Вызывает JsonChunk.Empty()
164 Вызывает BinChunk->Empty()
166 Объявляет — bool HasMoreData;
167 Если (ReadJSONChunk(FileReader, "JSON", HasMoreData, JsonChunk))
170   Цикл с условием — while (HasMoreData)
172     Если (ReadBinChunk(FileReader, "BIN", HasMoreData, *BinChunk))
174       Выходит из ближайшего цикла или switch — break;
178 Возвращает JsonChunk.Num() > 0
```

<a id="sym-416139"></a>

## GLTF::FBinaryFileReader::FBinaryFileReader

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.h, строка 15 · prototype

```
GLTF::FBinaryFileReader::FBinaryFileReader()
```

[Разбор связанной реализации](symbols-0417.md#sym-416137)

<a id="sym-416140"></a>

## GLTF::FBinaryFileReader::ReadFile

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.h, строка 17 · prototype

```
bool GLTF::FBinaryFileReader::ReadFile(FArchive & FileReader)
```

[Разбор связанной реализации](symbols-0417.md#sym-416138)

<a id="sym-416141"></a>

## GLTF::FBinaryFileReader::SetBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.h, строка 19 · prototype

```
void GLTF::FBinaryFileReader::SetBuffer(TArray64<uint8> & InBuffer)
```

[Разбор связанной реализации](symbols-0417.md#sym-416143)

<a id="sym-416142"></a>

## GLTF::FBinaryFileReader::GetJsonBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.h, строка 21 · prototype

```
const TArray<uint8> & GLTF::FBinaryFileReader::GetJsonBuffer() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416144)

<a id="sym-416143"></a>

## GLTF::FBinaryFileReader::SetBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.h, строка 29 · function

```
void GLTF::FBinaryFileReader::SetBuffer(TArray64<uint8> & InBuffer)
```

AST · строки 29–32

```
31 Записывает в BinChunk значение &InBuffer
```

<a id="sym-416144"></a>

## GLTF::FBinaryFileReader::GetJsonBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFBinaryReader.h, строка 34 · function

```
const TArray<uint8> & GLTF::FBinaryFileReader::GetJsonBuffer() const
```

Границы Ctags · строки 34–37

```
36 Возвращает JsonChunk
```

<a id="sym-416145"></a>

## GLTF::FMaterial::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMaterial.cpp, строка 7 · function

```
FMD5Hash GLTF::FMaterial::GetHash() const
```

AST · строки 7–59

```
9 Объявляет — auto HashTextureMap = [](FMD5& MD5, const FTextureMap& Map) { FMD5Hash MapHash = Map.GetHash(); if (MapHash.IsValid()) { MD5.Update(MapHash.GetBytes(), MapHash.GetSize()); } };
18 Объявляет — FMD5 MD5;
20 Объявляет — uint8 ShadingModelInt = static_cast<uint8>(ShadingModel);
21 Объявляет — uint8 AlphaModeInt = static_cast<uint8>(AlphaMode);
22 Объявляет — uint8 IsDoubleSized = static_cast<uint8>(bIsDoubleSided);
23 Объявляет — uint8 IsUnlitShadingModel = static_cast<uint8>(bIsUnlitShadingModel);
25 Вызывает HashTextureMap(MD5, BaseColor)
26 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&BaseColorFactor), sizeof(BaseColorFactor))
27 Вызывает MD5.Update(&ShadingModelInt, sizeof(ShadingModelInt))
29 Вызывает HashTextureMap(MD5, MetallicRoughness.Map)
30 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&MetallicRoughness.MetallicFactor), sizeof(MetallicRoughness.MetallicFactor))
31 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&MetallicRoughness.RoughnessFactor), sizeof(MetallicRoughness.RoughnessFactor))
33 Вызывает HashTextureMap(MD5, SpecularGlossiness.Map)
34 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&SpecularGlossiness.GlossinessFactor), sizeof(SpecularGlossiness.GlossinessFactor))
35 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&SpecularGlossiness.SpecularFactor), sizeof(SpecularGlossiness.SpecularFactor))
37 Вызывает HashTextureMap(MD5, Normal)
38 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&NormalScale), sizeof(NormalScale))
40 Вызывает HashTextureMap(MD5, Occlusion)
41 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&OcclusionStrength), sizeof(OcclusionStrength))
43 Вызывает HashTextureMap(MD5, Emissive)
44 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&EmissiveFactor), sizeof(EmissiveFactor))
46 Вызывает MD5.Update(&IsDoubleSized, sizeof(IsDoubleSized))
47 Вызывает MD5.Update(&AlphaModeInt, sizeof(AlphaModeInt))
48 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&AlphaCutoff), sizeof(AlphaCutoff))
50 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&Packing.Flags), sizeof(Packing.Flags))
51 Вызывает HashTextureMap(MD5, Packing.Map)
52 Вызывает HashTextureMap(MD5, Packing.NormalMap)
54 Вызывает MD5.Update(&IsUnlitShadingModel, sizeof(IsUnlitShadingModel))
56 Объявляет — FMD5Hash Hash;
57 Вызывает Hash.Set(MD5)
58 Возвращает Hash
```

<a id="sym-416146"></a>

## GLTF::FMaterial::GetHash::__anon0537c6470102

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMaterial.cpp, строка 10 · function

```
GLTF::FMaterial::GetHash::__anon0537c6470102(FMD5& MD5, const FTextureMap& Map)
```

Лямбда AST · строки 10–16

```
9 Захват лямбды — []
11 Объявляет — FMD5Hash MapHash = Map.GetHash();
12 Если (MapHash.IsValid())
14   Вызывает MD5.Update(MapHash.GetBytes(), MapHash.GetSize())
```

<a id="sym-416147"></a>

## GLTF::FAttributeAccessors::FAttributeAccessors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 9 · function

```
GLTF::FAttributeAccessors::FAttributeAccessors(const TArray<TPair<EMeshAttributeType,FAccessor &>> & InAttributeAccessors,bool bInMorphTarget)
```

AST · строки 9–37

```
12 Цикл — for (uint8 AttributeTypeCounter = 0; AttributeTypeCounter < EMeshAttributeType::COUNT; AttributeTypeCounter++)
14   Объявляет — EMeshAttributeType AttributeType = EMeshAttributeType(AttributeTypeCounter);
16   Если (InAttributeAccessors.Num() <= AttributeTypeCounter)
18     Выходит из ближайшего цикла или switch — break;
21   Если (InAttributeAccessors[AttributeType].Key == AttributeType)
23     Вызывает AttributeAccessors.Emplace(AttributeType, InAttributeAccessors[AttributeType].Value)
25   Иначе
28     Вызывает ensure(false)
30     Объявляет — static FAccessor EmptyAccessor;
32     Вызывает AttributeAccessors.Emplace(AttributeType, EmptyAccessor)
36 Записывает в bMorphTarget значение bInMorphTarget
```

<a id="sym-416148"></a>

## GLTF::FAttributeAccessors::HasAttributeAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 39 · function

```
bool GLTF::FAttributeAccessors::HasAttributeAccessor(const EMeshAttributeType & Type) const
```

AST · строки 39–47

```
41 Если (AttributeAccessors.Num() > Type && AttributeAccessors[Type].Key == Type)
43   Возвращает AttributeAccessors[Type].Value.IsValid()
46 Возвращает false
```

<a id="sym-416149"></a>

## GLTF::FAttributeAccessors::GetAttributeAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 49 · function

```
const FAccessor & GLTF::FAttributeAccessors::GetAttributeAccessor(const EMeshAttributeType & Type) const
```

Границы Ctags · строки 49–58

```
51 Если (AttributeAccessors.Num() > Type && AttributeAccessors[Type].Key == Type)
53   Возвращает AttributeAccessors[Type].Value
56 Объявляет — static FAccessor EmptyAccessor;
57 Возвращает EmptyAccessor
```

<a id="sym-416150"></a>

## GLTF::FAttributeAccessors::AreAttributeAccessorsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 60 · function

```
bool GLTF::FAttributeAccessors::AreAttributeAccessorsValid(bool & bHasData,uint32 ExpectedElementCount) const
```

AST · строки 60–82

```
62 Записывает в bHasData значение false
64 Перебор — for (const TPair<EMeshAttributeType, const FAccessor&> AccessorPair : AttributeAccessors)
66   Если (AccessorPair.Value.IsValid())
68     Записывает в bHasData значение true
70     Если (AccessorPair.Value.Count != ExpectedElementCount)
72       Возвращает false
74     Если (!AccessorPair.Value.IsValidDataType(AccessorPair.Key, bMorphTarget))
76       Возвращает false
81 Возвращает true
```

<a id="sym-416151"></a>

## GLTF::FAttributeAccessors::HashAttributes

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 84 · function

```
void GLTF::FAttributeAccessors::HashAttributes(FMD5 & MD5) const
```

AST · строки 84–104

```
86 Объявляет — auto HashAccessor = [](FMD5& MD5, const FAccessor& Accessor) { if (!Accessor.IsValid()) { return; } FMD5Hash MD5Hash = Accessor.GetHash(); if (MD5Hash.IsValid()) { MD5.Update(MD5Hash.GetBytes(), MD5Hash.GetSize()); } };
100 Перебор — for (const TPair<EMeshAttributeType, const FAccessor&> AccessorPair : AttributeAccessors)
102   Вызывает HashAccessor(MD5, AccessorPair.Value)
```

<a id="sym-416152"></a>

## GLTF::FAttributeAccessors::HashAttributes::__anon65fa90650102

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 87 · function

```
GLTF::FAttributeAccessors::HashAttributes::__anon65fa90650102(FMD5& MD5, const FAccessor& Accessor)
```

Лямбда AST · строки 87–98

```
86 Захват лямбды — []
88 Если (!Accessor.IsValid())
90   Завершает вызов без значения
93 Объявляет — FMD5Hash MD5Hash = Accessor.GetHash();
94 Если (MD5Hash.IsValid())
96   Вызывает MD5.Update(MD5Hash.GetBytes(), MD5Hash.GetSize())
```

<a id="sym-416153"></a>

## GLTF::FMorphTarget::FMorphTarget

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 106 · function

```
GLTF::FMorphTarget::FMorphTarget(const TArray<TPair<EMeshAttributeType,FAccessor &>> & InAttributeAccessors)
```

AST · строки 106–109

```
107 Инициализирует — : FAttributeAccessors(InAttributeAccessors, true)
108 Пустое тело функции.
```

<a id="sym-416154"></a>

## GLTF::FMorphTarget::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 111 · function

```
bool GLTF::FMorphTarget::IsValid(uint32 ExpectedElementCount) const
```

AST · строки 111–120

```
113 Объявляет — bool bHasData = false;
114 Если (!AreAttributeAccessorsValid(bHasData, ExpectedElementCount))
116   Возвращает false
119 Возвращает bHasData
```

<a id="sym-416155"></a>

## GLTF::FMorphTarget::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 122 · function

```
FMD5Hash GLTF::FMorphTarget::GetHash() const
```

AST · строки 122–132

```
124 Объявляет — FMD5 MD5;
126 Вызывает HashAttributes(MD5)
128 Объявляет — FMD5Hash Hash;
129 Вызывает Hash.Set(MD5)
131 Возвращает Hash
```

<a id="sym-416156"></a>

## GLTF::FMorphTarget::GetPositionDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 134 · function

```
void GLTF::FMorphTarget::GetPositionDisplacements(TArray<FVector3f> & Buffer) const
```

AST · строки 134–137

```
136 Вызывает GetAttributeAccessor(EMeshAttributeType::POSITION).GetCoordArray(Buffer)
```

<a id="sym-416157"></a>

## GLTF::FMorphTarget::GetNumberOfPositionDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 138 · function

```
int32 GLTF::FMorphTarget::GetNumberOfPositionDisplacements() const
```

AST · строки 138–141

```
140 Возвращает GetAttributeAccessor(EMeshAttributeType::POSITION).Count
```

<a id="sym-416158"></a>

## GLTF::FMorphTarget::GetNormalDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 143 · function

```
void GLTF::FMorphTarget::GetNormalDisplacements(TArray<FVector3f> & Buffer) const
```

AST · строки 143–146

```
145 Вызывает GetAttributeAccessor(EMeshAttributeType::NORMAL).GetCoordArray(Buffer)
```

<a id="sym-416159"></a>

## GLTF::FMorphTarget::GetNumberOfNormalDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 147 · function

```
int32 GLTF::FMorphTarget::GetNumberOfNormalDisplacements() const
```

AST · строки 147–150

```
149 Возвращает GetAttributeAccessor(EMeshAttributeType::NORMAL).Count
```

<a id="sym-416160"></a>

## GLTF::FMorphTarget::GetTangentDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 152 · function

```
void GLTF::FMorphTarget::GetTangentDisplacements(TArray<FVector4f> & Buffer) const
```

AST · строки 152–168

```
154 Объявляет — const FAccessor& Tangent = GetAttributeAccessor(EMeshAttributeType::TANGENT);
156 Если (!Tangent.IsValid())
158   Завершает вызов без значения
161 Объявляет — const int32 N = Tangent.Count;
162 Вызывает Buffer.Reserve(N)
163 Цикл — for (int32 Index = 0; Index < N; ++Index)
165   Объявляет — const FVector TangentVector = Tangent.GetVec3(Index);
166   Вызывает Buffer.Emplace((FVector3f)GLTF::ConvertVec3(TangentVector), 0.f)
```

<a id="sym-416161"></a>

## GLTF::FMorphTarget::GetNumberOfTangentDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 169 · function

```
int32 GLTF::FMorphTarget::GetNumberOfTangentDisplacements() const
```

AST · строки 169–172

```
171 Возвращает GetAttributeAccessor(EMeshAttributeType::TANGENT).Count
```

<a id="sym-416162"></a>

## GLTF::FMorphTarget::HasTexCoordDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 174 · function

```
bool GLTF::FMorphTarget::HasTexCoordDisplacements(uint32 Index) const
```

AST · строки 174–183

```
176 Если (Index < SupportedTexCoordNum)
178   Объявляет — const uint32 TexcoordAttributeIndex = EMeshAttributeType::TEXCOORD_0 + Index;
179   Возвращает HasAttributeAccessor(EMeshAttributeType(TexcoordAttributeIndex))
182 Возвращает false
```

<a id="sym-416163"></a>

## GLTF::FMorphTarget::GetTexCoordDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 184 · function

```
void GLTF::FMorphTarget::GetTexCoordDisplacements(uint32 Index,TArray<FVector2f> & Buffer) const
```

AST · строки 184–191

```
186 Если (Index < SupportedTexCoordNum)
188   Объявляет — const uint32 TexcoordAttributeIndex = EMeshAttributeType::TEXCOORD_0 + Index;
189   Возвращает GetAttributeAccessor(EMeshAttributeType(TexcoordAttributeIndex)).GetVec2Array(Buffer)
```

<a id="sym-416164"></a>

## GLTF::FMorphTarget::GetNumberOfTexCoordDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 192 · function

```
int32 GLTF::FMorphTarget::GetNumberOfTexCoordDisplacements(uint32 Index) const
```

AST · строки 192–201

```
194 Если (Index < SupportedTexCoordNum)
196   Объявляет — const uint32 TexcoordAttributeIndex = EMeshAttributeType::TEXCOORD_0 + Index;
197   Возвращает GetAttributeAccessor(EMeshAttributeType(TexcoordAttributeIndex)).Count
200 Возвращает 0
```

<a id="sym-416165"></a>

## GLTF::FMorphTarget::GetColorDeltas

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 203 · function

```
void GLTF::FMorphTarget::GetColorDeltas(TArray<FVector4f> & Buffer) const
```

AST · строки 203–226

```
205 Объявляет — const FAccessor& Color0Deltas = GetAttributeAccessor(EMeshAttributeType::COLOR_0);
207 Если (!Color0Deltas.IsValid())
209   Завершает вызов без значения
212 Если (Color0Deltas.Type == FAccessor::EType::Vec4)
214   Вызывает Color0Deltas.GetVec4Array(Buffer)
216 Иначе
216   Если (Color0Deltas.Type == FAccessor::EType::Vec3)
218     Объявляет — const int32 N = Color0Deltas.Count;
219     Вызывает Buffer.Reserve(N)
220     Цикл — for (int32 Index = 0; Index < N; ++Index)
222       Объявляет — const FVector Vec = Color0Deltas.GetVec3(Index);
223       Вызывает Buffer.Emplace((FVector3f)Vec, 0.f)
```

<a id="sym-416166"></a>

## GLTF::FMorphTarget::GetNumberOfColorDeltas

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 227 · function

```
int32 GLTF::FMorphTarget::GetNumberOfColorDeltas() const
```

AST · строки 227–230

```
229 Возвращает GetAttributeAccessor(EMeshAttributeType::COLOR_0).Count
```

<a id="sym-416167"></a>

## GLTF::FPrimitive::ToString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 234 · function

```
FString GLTF::FPrimitive::ToString(const FPrimitive::EMode & Mode)
```

AST · строки 234–249

```
236 Выбор ветви — switch (Mode)
238   Ветка EMode::Points
238     Возвращает TEXT("POINTS")
239   Ветка EMode::Lines
239     Возвращает TEXT("LINES")
240   Ветка EMode::LineLoop
240     Возвращает TEXT("LINE_LOOP")
241   Ветка EMode::LineStrip
241     Возвращает TEXT("LINE_STRIP")
242   Ветка EMode::Triangles
242     Возвращает TEXT("TRIANGLES")
243   Ветка EMode::TriangleStrip
243     Возвращает TEXT("TRIANGLE_STRIP")
244   Ветка EMode::TriangleFan
244     Возвращает TEXT("TRIANGLE_FAN")
246   Ветка EMode::Unknown
247   Ветка default
247     Возвращает TEXT("UNKNOWN")
```

<a id="sym-416168"></a>

## GLTF::FPrimitive::FPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 251 · function

```
GLTF::FPrimitive::FPrimitive(EMode InMode,int32 InMaterial,const FAccessor & InIndices,const TArray<TPair<EMeshAttributeType,FAccessor &>> & InAttributeAccessors)
```

AST · строки 251–258

```
252 Инициализирует — : FAttributeAccessors(InAttributeAccessors, false) , Mode(InMode) , MaterialIndex(InMaterial) , Indices(InIndices)
256 Пустое тело функции.
```

<a id="sym-416169"></a>

## GLTF::FPrimitive::GenerateIsValidCache

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 260 · function

```
void GLTF::FPrimitive::GenerateIsValidCache()
```

AST · строки 260–263

```
262 Записывает в bIsValidCache значение IsValidPrivate()
```

<a id="sym-416170"></a>

## GLTF::FPrimitive::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 265 · function

```
bool GLTF::FPrimitive::IsValid() const
```

AST · строки 265–275

```
267 Если (bIsValidCache.IsSet())
269   Возвращает bIsValidCache.GetValue()
271 Иначе
273   Возвращает IsValidPrivate()
```

<a id="sym-416171"></a>

## GLTF::FPrimitive::IsValidPrivate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 277 · function

```
bool GLTF::FPrimitive::IsValidPrivate() const
```

AST · строки 277–317

```
280 Если (!HasPositions())
282   Возвращает false
285 Объявляет — const uint32 VertexCount = GetAttributeAccessor(EMeshAttributeType::POSITION).Count;
289 Объявляет — TArray<uint32> IndicesValues;
290 Вызывает GetTriangleIndices(IndicesValues)
291 Перебор — for (uint32 Index : IndicesValues)
293   Если (VertexCount <= Index)
295     Возвращает false
301 Объявляет — bool bHasData = false;
302 Если (!AreAttributeAccessorsValid(bHasData, VertexCount))
304   Возвращает false
308 Перебор — for (const FMorphTarget& MorphTarget : MorphTargets)
310   Если (!MorphTarget.IsValid(VertexCount))
312     Возвращает false
316 Возвращает true
```

<a id="sym-416172"></a>

## GLTF::FPrimitive::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 319 · function

```
FMD5Hash GLTF::FPrimitive::GetHash() const
```

AST · строки 319–363

```
321 Если (!IsValid())
323   Возвращает FMD5Hash()
326 Объявляет — auto HashAccessor = [](FMD5& MD5, const FAccessor& Accessor) { if (!Accessor.IsValid()) { return; } FMD5Hash MD5Hash = Accessor.GetHash(); if (MD5Hash.IsValid()) { MD5.Update(MD5Hash.GetBytes(), MD5Hash.GetSize()); } };
340 Объявляет — FMD5 MD5;
342 Объявляет — uint8 ModeInt = static_cast<uint8>(Mode);
343 Вызывает MD5.Update(&ModeInt, sizeof(ModeInt))
344 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&MaterialIndex), sizeof(MaterialIndex))
346 Вызывает HashAccessor(MD5, Indices)
348 Вызывает HashAttributes(MD5)
351 Перебор — for (const FMorphTarget& MorphTarget : MorphTargets)
353   Объявляет — FMD5Hash MorphTargetHash = MorphTarget.GetHash();
354   Если (MorphTargetHash.IsValid())
356     Вызывает MD5.Update(MorphTargetHash.GetBytes(), MorphTargetHash.GetSize())
360 Объявляет — FMD5Hash Hash;
361 Вызывает Hash.Set(MD5)
362 Возвращает Hash
```

<a id="sym-416173"></a>

## GLTF::FPrimitive::GetHash::__anon65fa90650202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 327 · function

```
GLTF::FPrimitive::GetHash::__anon65fa90650202(FMD5& MD5, const FAccessor& Accessor)
```

Лямбда AST · строки 327–338

```
326 Захват лямбды — []
328 Если (!Accessor.IsValid())
330   Завершает вызов без значения
333 Объявляет — FMD5Hash MD5Hash = Accessor.GetHash();
334 Если (MD5Hash.IsValid())
336   Вызывает MD5.Update(MD5Hash.GetBytes(), MD5Hash.GetSize())
```

<a id="sym-416174"></a>

## GLTF::FPrimitive::HasTexCoords

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 365 · function

```
bool GLTF::FPrimitive::HasTexCoords(uint32 Index) const
```

AST · строки 365–375

```
367 Если (Index < SupportedTexCoordNum)
369   Объявляет — const uint32 TexcoordAttributeIndex = EMeshAttributeType::TEXCOORD_0 + Index;
370   Возвращает HasAttributeAccessor(EMeshAttributeType(TexcoordAttributeIndex))
373 Возвращает false
```

<a id="sym-416175"></a>

## GLTF::FPrimitive::GetPositions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 377 · function

```
void GLTF::FPrimitive::GetPositions(TArray<FVector3f> & Buffer) const
```

AST · строки 377–380

```
379 Вызывает GetAttributeAccessor(EMeshAttributeType::POSITION).GetCoordArray(Buffer)
```

<a id="sym-416176"></a>

## GLTF::FPrimitive::GetNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 382 · function

```
void GLTF::FPrimitive::GetNormals(TArray<FVector3f> & Buffer) const
```

AST · строки 382–385

```
384 Вызывает GetAttributeAccessor(EMeshAttributeType::NORMAL).GetCoordArray(Buffer)
```

<a id="sym-416177"></a>

## GLTF::FPrimitive::GetTangents

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 387 · function

```
void GLTF::FPrimitive::GetTangents(TArray<FVector4f> & Buffer) const
```

AST · строки 387–401

```
389 Объявляет — const FAccessor& Accessor = GetAttributeAccessor(EMeshAttributeType::TANGENT);
391 Если (!Accessor.IsValid())
393   Завершает вызов без значения
396 Вызывает Buffer.Reserve(Accessor.Count)
397 Цикл — for (uint32 Index = 0; Index < Accessor.Count; ++Index)
399   Вызывает Buffer.Push((FVector4f)GLTF::ConvertTangent(Accessor.GetVec4(Index)))
```

<a id="sym-416178"></a>

## GLTF::FPrimitive::GetTexCoords

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 403 · function

```
void GLTF::FPrimitive::GetTexCoords(uint32 Index,TArray<FVector2f> & Buffer) const
```

AST · строки 403–410

```
405 Если (Index < SupportedTexCoordNum)
407   Объявляет — const uint32 TexcoordAttributeIndex = EMeshAttributeType::TEXCOORD_0 + Index;
408   Возвращает GetAttributeAccessor(EMeshAttributeType(TexcoordAttributeIndex)).GetVec2Array(Buffer)
```

<a id="sym-416179"></a>

## GLTF::FPrimitive::GetColors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 412 · function

```
void GLTF::FPrimitive::GetColors(TArray<FVector4f> & Buffer) const
```

AST · строки 412–435

```
414 Объявляет — const FAccessor& Accessor = GetAttributeAccessor(EMeshAttributeType::COLOR_0);
416 Если (!Accessor.IsValid())
418   Завершает вызов без значения
421 Если (Accessor.Type == FAccessor::EType::Vec4)
423   Вызывает Accessor.GetVec4Array(Buffer)
425 Иначе
425   Если (Accessor.Type == FAccessor::EType::Vec3)
427     Объявляет — const int32 N = Accessor.Count;
428     Вызывает Buffer.Reserve(N)
429     Цикл — for (int32 Index = 0; Index < N; ++Index)
431       Объявляет — const FVector Vec = Accessor.GetVec3(Index);
432       Вызывает Buffer.Emplace((FVector3f)Vec, 1.f)
```

<a id="sym-416180"></a>

## GLTF::FPrimitive::GetJointInfluences

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 437 · function

```
void GLTF::FPrimitive::GetJointInfluences(TArray<FJointInfluence> & Buffer) const
```

AST · строки 437–450

```
439 Объявляет — const FAccessor& Joints0 = GetAttributeAccessor(EMeshAttributeType::JOINTS_0);
440 Объявляет — const FAccessor& Weights0 = GetAttributeAccessor(EMeshAttributeType::WEIGHTS_0);
443 Объявляет — const int32 N = Joints0.Count;
444 Вызывает Buffer.Reserve(N)
445 Цикл — for (int32 Index = 0; Index < N; ++Index)
447   Объявляет — FJointInfluence& Joint = Buffer.Emplace_GetRef(Weights0.GetVec4(Index));
448   Вызывает Joints0.GetUnsignedInt16x4(Index, Joint.ID)
```

<a id="sym-416181"></a>

## GLTF::FPrimitive::TriangleVerts

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 452 · function

```
FTriangle GLTF::FPrimitive::TriangleVerts(uint32 T) const
```

AST · строки 452–526

```
454 Объявляет — FTriangle Result;
455 Если (T >= TriangleCount())
456   Возвращает Result
458 Объявляет — const bool Indexed = Indices.IsValid();
459 Выбор ветви — switch (Mode)
461   Ветка EMode::Triangles
462     Если (Indexed)
464       Записывает в Result.A значение Indices.GetUnsignedInt(3 * T)
465       Записывает в Result.B значение Indices.GetUnsignedInt(3 * T + 1)
466       Записывает в Result.C значение Indices.GetUnsignedInt(3 * T + 2)
468     Иначе
470       Записывает в Result.A значение 3 * T
471       Записывает в Result.B значение 3 * T + 1
472       Записывает в Result.C значение 3 * T + 2
474     Выходит из ближайшего цикла или switch — break;
475   Ветка EMode::TriangleStrip
478     Если (Indexed)
480       Если (T % 2 == 0)
482         Записывает в Result.A значение Indices.GetUnsignedInt(T)
483         Записывает в Result.B значение Indices.GetUnsignedInt(T + 1)
485       Иначе
487         Записывает в Result.A значение Indices.GetUnsignedInt(T + 1)
488         Записывает в Result.B значение Indices.GetUnsignedInt(T)
490       Записывает в Result.C значение Indices.GetUnsignedInt(T + 2)
492     Иначе
494       Если (T % 2 == 0)
496         Записывает в Result.A значение T
497         Записывает в Result.B значение T + 1
499       Иначе
501         Записывает в Result.A значение T + 1
502         Записывает в Result.B значение T
504       Записывает в Result.C значение T + 2
506     Выходит из ближайшего цикла или switch — break;
507   Ветка EMode::TriangleFan
508     Если (Indexed)
510       Записывает в Result.A значение Indices.GetUnsignedInt(0)
511       Записывает в Result.B значение Indices.GetUnsignedInt(T + 1)
512       Записывает в Result.C значение Indices.GetUnsignedInt(T + 2)
514     Иначе
516       Записывает в Result.A значение 0
517       Записывает в Result.B значение T + 1
518       Записывает в Result.C значение T + 2
520     Выходит из ближайшего цикла или switch — break;
521   Ветка default
522     Выходит из ближайшего цикла или switch — break;
525 Возвращает Result
```

<a id="sym-416182"></a>

## GLTF::FPrimitive::GetTriangleIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 528 · function

```
void GLTF::FPrimitive::GetTriangleIndices(TArray<uint32> & Buffer) const
```

AST · строки 528–559

```
530 Если (Mode == EMode::Triangles)
532   Если (Indices.IsValid())
534     Возвращает Indices.GetUnsignedIntArray(Buffer)
536   Иначе
539     Объявляет — const uint32 N = TriangleCount() * 3;
540     Вызывает Buffer.Reserve(N)
541     Цикл — for (uint32 Index = 0; Index < N; ++Index)
543       Вызывает Buffer.Push(Index)
547 Иначе
549   Объявляет — const uint32 N = TriangleCount() * 3;
550   Вызывает Buffer.Reserve(N)
551   Цикл — for (uint32 Index = 0; Index < TriangleCount(); ++Index)
553     Объявляет — FTriangle Tri = TriangleVerts(Index);
554     Вызывает Buffer.Push(Tri.A)
555     Вызывает Buffer.Push(Tri.B)
556     Вызывает Buffer.Push(Tri.C)
```

<a id="sym-416183"></a>

## GLTF::FPrimitive::VertexCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 561 · function

```
uint32 GLTF::FPrimitive::VertexCount() const
```

AST · строки 561–567

```
563 Если (Indices.IsValid())
564   Возвращает Indices.Count
565 Иначе
566   Возвращает GetAttributeAccessor(EMeshAttributeType::POSITION).Count
```

<a id="sym-416184"></a>

## GLTF::FPrimitive::TriangleCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 569 · function

```
uint32 GLTF::FPrimitive::TriangleCount() const
```

AST · строки 569–581

```
571 Выбор ветви — switch (Mode)
573   Ветка EMode::Triangles
574     Возвращает VertexCount() / 3
575   Ветка EMode::TriangleStrip
576   Ветка EMode::TriangleFan
577     Возвращает VertexCount() - 2
578   Ветка default
579     Возвращает 0
```

<a id="sym-416185"></a>

## GLTF::FMesh::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 583 · function

```
FMD5Hash GLTF::FMesh::GetHash() const
```

AST · строки 583–604

```
585 Если (!IsValid())
587   Возвращает FMD5Hash()
590 Объявляет — FMD5 MD5;
592 Перебор — for (const GLTF::FPrimitive& Primitive : Primitives)
594   Объявляет — FMD5Hash PrimitiveHash = Primitive.GetHash();
595   Если (PrimitiveHash.IsValid())
597     Вызывает MD5.Update(PrimitiveHash.GetBytes(), PrimitiveHash.GetSize())
601 Объявляет — FMD5Hash Hash;
602 Вызывает Hash.Set(MD5)
603 Возвращает Hash
```

<a id="sym-416186"></a>

## GLTF::FMesh::NumberOfMorphTargetsPerPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFMesh.cpp, строка 609 · function

```
int32 GLTF::FMesh::NumberOfMorphTargetsPerPrimitive() const
```

AST · строки 609–614

```
611 Объявляет — int32 MorphTargetCounter = Primitives.Num() > 0 ? Primitives[0].MorphTargets.Num() : 0;
613 Возвращает MorphTargetCounter
```

<a id="sym-416187"></a>

## GLTF::__anon93c1f92b0111::DecodeDataURI

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 29 · function

```
bool GLTF::__anon93c1f92b0111::DecodeDataURI(const FString & URI,FString & OutMimeType,uint8 * OutData,uint32 & OutDataSize)
```

AST · строки 29–58

```
34 Если (!ensure(URI.StartsWith(TEXT("data:"))))
36   Возвращает false
39 Объявляет — int32 Semicolon, Comma;
40 Объявляет — const bool HasSemicolon = URI.FindChar(TEXT(';'), Semicolon);
41 Объявляет — const bool HasComma = URI.FindChar(TEXT(','), Comma);
42 Если (!(HasSemicolon && HasComma))
44   Возвращает false
47 Объявляет — const FString Encoding = URI.Mid(Semicolon + 1, Comma - Semicolon - 1);
48 Если (Encoding != TEXT("base64"))
50   Возвращает false
53 Записывает в OutMimeType значение URI.Mid(5, Semicolon - 5)
55 Объявляет — const FString EncodedData = URI.RightChop(Comma + 1);
56 Записывает в OutDataSize значение FBase64::GetDecodedDataSize(EncodedData)
57 Возвращает FBase64::Decode(*EncodedData, EncodedData.Len(), OutData)
```

<a id="sym-416188"></a>

## GLTF::__anon93c1f92b0111::GetDecodedDataSize

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 60 · function

```
uint32 GLTF::__anon93c1f92b0111::GetDecodedDataSize(const FString & URI,FString & OutMimeType)
```

AST · строки 60–88

```
65 Если (!ensure(URI.StartsWith(TEXT("data:"))))
67   Возвращает false
70 Объявляет — int32 Semicolon, Comma;
71 Объявляет — const bool HasSemicolon = URI.FindChar(TEXT(';'), Semicolon);
72 Объявляет — const bool HasComma = URI.FindChar(TEXT(','), Comma);
73 Если (!(HasSemicolon && HasComma))
75   Возвращает 0
78 Объявляет — const FString Encoding = URI.Mid(Semicolon + 1, Comma - Semicolon - 1);
79 Если (Encoding != TEXT("base64"))
81   Возвращает 0
84 Записывает в OutMimeType значение URI.Mid(5, Semicolon - 5)
86 Объявляет — const FString EncodedData = URI.RightChop(Comma + 1);
87 Возвращает FBase64::GetDecodedDataSize(EncodedData)
```

<a id="sym-416189"></a>

## GLTF::__anon93c1f92b0111::AccessorAtIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 90 · function

```
FAccessor & GLTF::__anon93c1f92b0111::AccessorAtIndex(TArray<FAccessor> & Accessors,int32 Index)
```

Границы Ctags · строки 90–101

```
92 Если (Accessors.IsValidIndex(Index))
94   Возвращает Accessors[Index]
96 Иначе
98   Объявляет — static FAccessor EmptyAccessor;
99   Возвращает EmptyAccessor
```

<a id="sym-416190"></a>

## GLTF::__anon93c1f92b0111::SetTransformFromMatrix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 104 · function

```
void GLTF::__anon93c1f92b0111::SetTransformFromMatrix(FTransform & Transform,const UE::Math::TMatrix<T> & InMatrix)
```

AST · строки 104–133

```
106 Объявляет — using namespace UE::Math;
108 Объявляет — TMatrix<T> M = InMatrix;
111 Объявляет — TVector<T> OutScale3D = M.ExtractScaling(0);
114 Если (InMatrix.Determinant() < 0.f)
118   Обновляет OutScale3D.X операцией *= с -1.f
119   Вызывает M.SetAxis(0, -M.GetScaledAxis(EAxis::X))
122 Объявляет — TQuat<T> OutRotation = TQuat<T>(M);
123 Объявляет — TVector<T> OutTranslation = InMatrix.GetOrigin();
126 Вызывает OutRotation.Normalize()
128 Записывает в OutRotation значение GLTF::ConvertQuat(OutRotation)
130 Вызывает Transform.SetScale3D(OutScale3D)
131 Вызывает Transform.SetRotation(OutRotation)
132 Вызывает Transform.SetTranslation(OutTranslation)
```

<a id="sym-416191"></a>

## GLTF::__anon93c1f92b0111::ProcessExtras

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 135 · function

```
void GLTF::__anon93c1f92b0111::ProcessExtras(const FJsonObject & Object,TMap<FString,FString> & StorageForExtras,TSet<FString> KeyExceptions={})
```

AST · строки 135–169

```
137 Если (Object.HasField(TEXT("extras")))
139   Объявляет — const TSharedPtr<FJsonObject>& Extras = Object.GetObjectField(TEXT("extras"));
140   Если (KeyExceptions.Num() > 0)
142     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : Extras->Values)
144       Объявляет — FString KeyStr(Pair.Key);
145       Если (KeyExceptions.Contains(KeyStr))
147         Переходит к следующей итерации — continue;
150       Объявляет — FString ExtraString;
151       Если (Pair.Value->TryGetString(ExtraString))
153         Вызывает StorageForExtras.Add(MoveTemp(KeyStr), ExtraString)
157   Иначе
159     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : Extras->Values)
161       Объявляет — FString ExtraString;
162       Если (Pair.Value->TryGetString(ExtraString))
164         Вызывает StorageForExtras.Add(FString(Pair.Key), ExtraString)
```

<a id="sym-416192"></a>

## GLTF::FFileReader::FFileReader

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 172 · function

```
GLTF::FFileReader::FFileReader()
```

AST · строки 172–180

```
173 Инициализирует — : BufferCount(0) , BufferViewCount(0) , ImageCount(0) , BinaryReader(new FBinaryFileReader()) , ExtensionsHandler(new FExtensionsHandler(Messages)) , Asset(nullptr)
179 Пустое тело функции.
```

<a id="sym-416193"></a>

## GLTF::FFileReader::~FFileReader

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 182 · function

```
GLTF::FFileReader::~FFileReader()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-416194"></a>

## GLTF::FFileReader::SetupBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 184 · function

```
void GLTF::FFileReader::SetupBuffer(const FJsonObject & Object,const FString & Path)
```

AST · строки 184–264

```
186 Объявляет — const uint64 ByteLength = GetUnsignedInt64(Object, TEXT("byteLength"), 0);
187 Вызывает Asset->Buffers.Emplace(ByteLength)
188 Объявляет — FBuffer& Buffer = Asset->Buffers.Last();
190 Объявляет — bool bUpdateOffset = false;
191 Если (Object.HasTypedField<EJson::String>(TEXT("uri")))
195   Объявляет — FString URI = Object.GetStringField(TEXT("uri"));
196   Если (URI.StartsWith(TEXT("data:")))
198     Объявляет — FString MimeType;
199     Объявляет — uint32 DataSize = 0;
200     Объявляет — bool bSuccess = DecodeDataURI(URI, MimeType, CurrentBufferOffset, DataSize);
201     Если (!bSuccess || (MimeType != TEXT("application/octet-stream") && MimeType != TEXT("application/gltf-buffer")) || !ensure(DataSize == ByteLength))
203       Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("BufferDecodingProblem", "Problem decoding buffer from data URI."))
205     Иначе
207       Записывает в bUpdateOffset значение true
210   Иначе
212     Записывает в URI значение FGenericPlatformHttp::UrlDecode(URI)
215     Объявляет — const FString FullPath = Path / URI;
216     Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*FullPath);
217     Если (Reader)
219       Объявляет — const int64 FileSize = Reader->TotalSize();
220       Если (ByteLength == FileSize)
222         Вызывает Reader->Serialize(CurrentBufferOffset, ByteLength)
223         Записывает в bUpdateOffset значение true
225       Иначе
227         Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("NonMatchingBufferFileSize", "Buffer file size does not match."))
230       Вызывает Reader->Close()
231       Операция — delete Reader
233     Иначе
235       Вызывает Messages.Emplace(EMessageSeverity::Error, FText::Format(LOCTEXT("LoadingFileFailed", "Could not load file: '{0}'"), FText::FromString(FullPath)))
239 Иначе
242   Объявляет — const uint32 BinSize = Asset->BinData.Num();
243   Если (BinSize == 0)
245     Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("BINChunkMissing","Buffer from BIN chunk is missing or empty."))
247   Иначе
247     Если (BinSize < ByteLength)
249       Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("BINChunkTooSmall","Buffer from BIN chunk is too small."))
251     Иначе
253       Записывает в Buffer.Data значение Asset->BinData.GetData()
257 Если (bUpdateOffset)
259   Записывает в Buffer.Data значение CurrentBufferOffset
260   Обновляет CurrentBufferOffset операцией += с ByteLength
263 Вызывает ExtensionsHandler->SetupBufferExtensions(Object, Buffer)
```

<a id="sym-416195"></a>

## GLTF::FFileReader::SetupBufferView

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 266 · function

```
void GLTF::FFileReader::SetupBufferView(const FJsonObject & Object) const
```

AST · строки 266–277

```
268 Объявляет — const uint32 BufferIdx = GetUnsignedInt(Object, TEXT("buffer"), BufferCount);
269 Если (BufferIdx < BufferCount)
271   Объявляет — const uint64 ByteOffset = GetUnsignedInt64(Object, TEXT("byteOffset"), 0);
272   Объявляет — const uint64 ByteLength = GetUnsignedInt64(Object, TEXT("byteLength"), 0);
273   Объявляет — const uint32 ByteStride = GetUnsignedInt(Object, TEXT("byteStride"), 0);
274   Вызывает Asset->BufferViews.Emplace(Asset->Buffers[BufferIdx], ByteOffset, ByteLength, ByteStride)
275   Вызывает ExtensionsHandler->SetupBufferViewExtensions(Object, Asset->BufferViews.Last())
```

<a id="sym-416196"></a>

## GLTF::FFileReader::SetupAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 279 · function

```
void GLTF::FFileReader::SetupAccessor(const FJsonObject & Object) const
```

AST · строки 279–371

```
281 Объявляет — uint32 AccessorIndex = Asset->Accessors.Num();
283 Объявляет — const uint32 BufferViewIdx = GetUnsignedInt(Object, TEXT("bufferView"), BufferViewCount);
284 Если (BufferViewIdx < BufferViewCount)
286   Объявляет — const uint64 ByteOffset = GetUnsignedInt64(Object, TEXT("byteOffset"), 0);
287   Объявляет — const FAccessor::EComponentType CompType = ComponentTypeFromNumber(GetUnsignedInt(Object, TEXT("componentType"), 0));
288   Объявляет — const uint32 Count = GetUnsignedInt(Object, TEXT("count"), 0);
289   Объявляет — const FAccessor::EType Type = AccessorTypeFromString(Object.GetStringField(TEXT("type")));
290   Объявляет — const bool Normalized = GetBool(Object, TEXT("normalized"));
293   Если (Object.HasField(TEXT("sparse")))
295     Объявляет — const FJsonObject& SparseObject = *Object.GetObjectField(TEXT("sparse"));
297     Объявляет — const uint32 SparseCount = GetUnsignedInt(SparseObject, TEXT("count"), 0);
299     Объявляет — const FJsonObject& IndicesObject = *SparseObject.GetObjectField(TEXT("indices"));
300     Объявляет — const uint32 IndicesBufferViewIdx = GetUnsignedInt(IndicesObject, TEXT("bufferView"), BufferViewCount);
301     Объявляет — const uint64 IndicesByteOffset = GetUnsignedInt64(IndicesObject, TEXT("byteOffset"), 0);
302     Объявляет — const FAccessor::EComponentType IndicesCompType = ComponentTypeFromNumber(GetUnsignedInt(IndicesObject, TEXT("componentType"), 0));
304     Объявляет — const FJsonObject& ValuesObject = *SparseObject.GetObjectField(TEXT("values"));
305     Объявляет — const uint32 ValuesBufferViewIdx = GetUnsignedInt(ValuesObject, TEXT("bufferView"), BufferViewCount);
306     Объявляет — const uint64 ValuesByteOffset = GetUnsignedInt64(ValuesObject, TEXT("byteOffset"), 0);
308     Вызывает Asset->Accessors.Emplace(AccessorIndex, Asset->BufferViews[BufferViewIdx], ByteOffset, Count, Type, CompType, Normalized, FAccessor::FSparse(SparseCount, Asset->BufferViews[IndicesBufferViewIdx], IndicesByteOffset, IndicesCompType, Asset->BufferViews[ValuesBufferViewIdx], ValuesByteOffset))
315   Иначе
317     Вызывает Asset->Accessors.Emplace(AccessorIndex, Asset->BufferViews[BufferViewIdx], ByteOffset, Count, Type, CompType, Normalized, FAccessor::FSparse())
323 Иначе
325   Если (!Object.HasTypedField<EJson::Number>(TEXT("bufferView")))
330     Объявляет — const uint32 Count = GetUnsignedInt(Object, TEXT("count"), 0);
331     Объявляет — const FAccessor::EType Type = AccessorTypeFromString(Object.GetStringField(TEXT("type")));
332     Объявляет — const FAccessor::EComponentType CompType = ComponentTypeFromNumber(GetUnsignedInt(Object, TEXT("componentType"), 0));
333     Объявляет — const bool Normalized = GetBool(Object, TEXT("normalized"));
336     Если (Object.HasField(TEXT("sparse")))
338       Объявляет — const FJsonObject& SparseObject = *Object.GetObjectField(TEXT("sparse"));
340       Объявляет — const uint32 SparseCount = GetUnsignedInt(SparseObject, TEXT("count"), 0);
342       Объявляет — const FJsonObject& IndicesObject = *SparseObject.GetObjectField(TEXT("indices"));
343       Объявляет — const uint32 IndicesBufferViewIdx = GetUnsignedInt(IndicesObject, TEXT("bufferView"), BufferViewCount);
344       Объявляет — const uint64 IndicesByteOffset = GetUnsignedInt64(IndicesObject, TEXT("byteOffset"), 0);
345       Объявляет — const FAccessor::EComponentType IndicesCompType = ComponentTypeFromNumber(GetUnsignedInt(IndicesObject, TEXT("componentType"), 0));
347       Объявляет — const FJsonObject& ValuesObject = *SparseObject.GetObjectField(TEXT("values"));
348       Объявляет — const uint32 ValuesBufferViewIdx = GetUnsignedInt(ValuesObject, TEXT("bufferView"), BufferViewCount);
349       Объявляет — const uint64 ValuesByteOffset = GetUnsignedInt64(ValuesObject, TEXT("byteOffset"), 0);
351       Вызывает Asset->Accessors.Emplace(AccessorIndex, Count, Type, CompType, Normalized, FAccessor::FSparse(SparseCount, Asset->BufferViews[IndicesBufferViewIdx], IndicesByteOffset, IndicesCompType, Asset->BufferViews[ValuesBufferViewIdx], ValuesByteOffset))
357     Иначе
359       Вызывает Asset->Accessors.Emplace(AccessorIndex, Count, Type, CompType, Normalized, FAccessor::FSparse())
364   Иначе
366     Вызывает Asset->Accessors.AddDefaulted()
370 Вызывает ExtensionsHandler->SetupAccessorExtensions(Object, Asset->Accessors.Last())
```

<a id="sym-416197"></a>

## GLTF::FFileReader::SetupMorphTarget

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 373 · function

```
void GLTF::FFileReader::SetupMorphTarget(const FJsonObject & Object,GLTF::FPrimitive & Primitive,const bool bMeshQuantized) const
```

AST · строки 373–394

```
375 Объявляет — const TArray<FAccessor>& A = Asset->Accessors;
380 Объявляет — TArray<TPair<EMeshAttributeType, FAccessor&>> AttributeAccessors;
381 Вызывает AttributeAccessors.Reserve(EMeshAttributeType::COLOR_0)
382 Цикл — for (uint8 AttributeTypeCounter = 0; AttributeTypeCounter < EMeshAttributeType::COLOR_0; AttributeTypeCounter++)
384   Объявляет — EMeshAttributeType AttributeType = EMeshAttributeType(AttributeTypeCounter);
385   Объявляет — FAccessor& Accessor = AccessorAtIndex(Asset->Accessors, GetIndex(Object, *ToString(AttributeType)));
386   Записывает в Accessor.bQuantized значение bMeshQuantized
387   Вызывает AttributeAccessors.Emplace(AttributeType, Accessor)
390 Объявляет — FAccessor& AccessorColor0 = AccessorAtIndex(Asset->Accessors, GetIndex(Object, *ToString(EMeshAttributeType::COLOR_0)));
391 Вызывает AttributeAccessors.Emplace(EMeshAttributeType::COLOR_0, AccessorColor0)
393 Вызывает Primitive.MorphTargets.Emplace(AttributeAccessors)
```

<a id="sym-416198"></a>

## GLTF::FFileReader::SetupPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 396 · function

```
void GLTF::FFileReader::SetupPrimitive(const FJsonObject & Object,FMesh & Mesh,const bool bMeshQuantized,const uint32 & PrimitiveIndex) const
```

AST · строки 396–452

```
398 Объявляет — const FPrimitive::EMode Mode = PrimitiveModeFromNumber(GetUnsignedInt(Object, TEXT("mode"), (uint32)FPrimitive::EMode::Triangles));
399 Если (Mode == FPrimitive::EMode::Unknown)
401   Завершает вызов без значения
404 Если (!FPrimitive::SupportedModes.Contains(Mode))
406   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("UnsupportedPrimitiveMode", "Primitive Mode[{0}] in Primitive[{1}] (in Mesh[{2}]) is currently not supported. Geometry won't be imported."), FText::FromString(FPrimitive::ToString(Mode)), PrimitiveIndex, FText::FromString(Mesh.Name)))
413 Объявляет — const int32 MaterialIndex = GetIndex(Object, TEXT("material"));
414 Объявляет — const FAccessor& Indices = AccessorAtIndex(Asset->Accessors, GetIndex(Object, TEXT("indices")));
416 Объявляет — const FJsonObject& Attributes = *Object.GetObjectField(TEXT("attributes"));
418 Объявляет — TArray<TPair<EMeshAttributeType, FAccessor&>> AttributeAccessors;
419 Вызывает AttributeAccessors.Reserve(EMeshAttributeType::COUNT)
420 Цикл — for (uint8 AttributeTypeCounter = 0; AttributeTypeCounter < EMeshAttributeType::COLOR_0; AttributeTypeCounter++)
422   Объявляет — EMeshAttributeType AttributeType = EMeshAttributeType(AttributeTypeCounter);
423   Объявляет — FAccessor& Accessor = AccessorAtIndex(Asset->Accessors, GetIndex(Attributes, *ToString(AttributeType)));
424   Записывает в Accessor.bQuantized значение bMeshQuantized
425   Вызывает AttributeAccessors.Emplace(AttributeType, Accessor)
429 Цикл — for (uint8 AttributeTypeCounter = EMeshAttributeType::COLOR_0; AttributeTypeCounter < EMeshAttributeType::COUNT; AttributeTypeCounter++)
431   Объявляет — EMeshAttributeType AttributeType = EMeshAttributeType(AttributeTypeCounter);
432   Объявляет — FAccessor& Accessor = AccessorAtIndex(Asset->Accessors, GetIndex(Attributes, *ToString(AttributeType)));
433   Вызывает AttributeAccessors.Emplace(AttributeType, Accessor)
436 Вызывает Mesh.Primitives.Emplace(Mode, MaterialIndex, Indices, AttributeAccessors)
439 Если (Object.HasField(TEXT("targets")))
441   Объявляет — const TArray<TSharedPtr<FJsonValue> >& MorphTargets = Object.GetArrayField(TEXT("targets"));
442   Перебор — for (TSharedPtr<FJsonValue> Value : MorphTargets)
444     Объявляет — const FJsonObject& MorphTargetObject = *Value->AsObject();
445     Вызывает SetupMorphTarget(MorphTargetObject, Mesh.Primitives.Last(), bMeshQuantized)
449 Вызывает ProcessExtras(Object, Mesh.Primitives.Last().Extras)
451 Вызывает ExtensionsHandler->SetupPrimitiveExtensions(Object, Mesh.Primitives.Last(), Mesh.Primitives.Num()-1, Mesh.UniqueId)
```

<a id="sym-416199"></a>

## GLTF::FFileReader::SetupMesh

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 454 · function

```
void GLTF::FFileReader::SetupMesh(const FJsonObject & Object,const bool bMeshQuantized) const
```

AST · строки 454–517

```
456 Вызывает Asset->Meshes.Emplace()
457 Объявляет — FMesh& Mesh = Asset->Meshes.Last();
459 Объявляет — const TArray<TSharedPtr<FJsonValue> >& PrimArray = Object.GetArrayField(TEXT("primitives"));
461 Записывает в Mesh.Name значение GetString(Object, TEXT("name"))
462 Вызывает Mesh.Primitives.Reserve(PrimArray.Num())
464 Объявляет — int32 NumberOfMorphTargets = -1;
465 Объявляет — uint32 PrimitiveIndex = 0;
466 Перебор — for (TSharedPtr<FJsonValue> Value : PrimArray)
468   Объявляет — const FJsonObject& PrimObject = *Value->AsObject();
469   Вызывает SetupPrimitive(PrimObject, Mesh, bMeshQuantized, PrimitiveIndex)
471   Если (NumberOfMorphTargets == -1)
473     Записывает в NumberOfMorphTargets значение Mesh.Primitives.Last().MorphTargets.Num()
475   Иначе
477     Если (NumberOfMorphTargets != Mesh.Primitives.Last().MorphTargets.Num())
480       Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("InconsistentNumMorphTargets", "Number of Primitive.Targets is not consistent across the Mesh."))
484   Операция — PrimitiveIndex++
488 Если (Object.HasField(TEXT("weights")))
491   Объявляет — const TArray<TSharedPtr<FJsonValue> >& MorphTargetWeightsArray = Object.GetArrayField(TEXT("weights"));
492   Перебор — for (TSharedPtr<FJsonValue> Value : MorphTargetWeightsArray)
494     Вызывает Mesh.MorphTargetWeights.Add(Value->AsNumber())
499 Если (Object.HasField(TEXT("extras")))
501   Объявляет — const TSharedPtr<FJsonObject>& Extras = Object.GetObjectField(TEXT("extras"));
502   Если (Extras->HasField(TEXT("targetNames")))
504     Объявляет — const TArray<TSharedPtr<FJsonValue>>& TargetNamesArray = Extras->GetArrayField(TEXT("targetNames"));
505     Перебор — for (TSharedPtr<FJsonValue> Value : TargetNamesArray)
507       Вызывает Mesh.MorphTargetNames.Add(Value->AsString())
511   Вызывает ProcessExtras(Object, Mesh.Extras, { TEXT("targetNames") })
514 Вызывает Mesh.GenerateIsValidCache()
516 Вызывает ExtensionsHandler->SetupMeshExtensions(Object, Mesh)
```

<a id="sym-416200"></a>

## GLTF::FFileReader::SetupScene

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 519 · function

```
void GLTF::FFileReader::SetupScene(const FJsonObject & Object) const
```

AST · строки 519–538

```
521 Объявляет — FScene& Scene = Asset->Scenes.Emplace_GetRef();
523 Записывает в Scene.Name значение GetString(Object, TEXT("name"))
524 Если (Object.HasField(TEXT("nodes")))
526   Объявляет — const TArray<TSharedPtr<FJsonValue> >& NodesArray = Object.GetArrayField(TEXT("nodes"));
527   Вызывает Scene.Nodes.Reserve(NodesArray.Num())
528   Перебор — for (TSharedPtr<FJsonValue> Value : NodesArray)
530     Объявляет — const int32 NodeIndex = Value->AsNumber();
531     Вызывает Scene.Nodes.Add(NodeIndex)
535 Вызывает ProcessExtras(Object, Scene.Extras)
537 Вызывает ExtensionsHandler->SetupSceneExtensions(Object, Scene)
```

<a id="sym-416201"></a>

## GLTF::FFileReader::SetupNode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 540 · function

```
void GLTF::FFileReader::SetupNode(const FJsonObject & Object) const
```

AST · строки 540–593

```
542 Объявляет — FNode& Node = Asset->Nodes.Emplace_GetRef();
544 Записывает в Node.Index значение Asset->Nodes.Num() - 1
546 Записывает в Node.Name значение GetString(Object, TEXT("name"))
548 Если (Object.HasField(TEXT("matrix")))
550   Объявляет — FMatrix Matrix = GetMat4(Object, TEXT("matrix"));
554   Вызывает GLTF::SetTransformFromMatrix<double>(Node.Transform, Matrix)
556 Иначе
558   Вызывает Node.Transform.SetTranslation(GetVec3(Object, TEXT("translation")))
559   Вызывает Node.Transform.SetRotation(GetQuat(Object, TEXT("rotation")))
560   Вызывает Node.Transform.SetScale3D(GetVec3(Object, TEXT("scale"), FVector::OneVector))
562 Вызывает Node.Transform.SetTranslation(GLTF::ConvertVec3(Node.Transform.GetTranslation()))
563 Вызывает Node.Transform.SetScale3D(GLTF::ConvertVec3(Node.Transform.GetScale3D()))
565 Если (Object.HasField(TEXT("children")))
567   Объявляет — const TArray<TSharedPtr<FJsonValue> >& ChildArray = Object.GetArrayField(TEXT("children"));
568   Вызывает Node.Children.Reserve(ChildArray.Num())
569   Перебор — for (TSharedPtr<FJsonValue> Value : ChildArray)
571     Объявляет — const int32 ChildIndex = Value->AsNumber();
572     Вызывает Node.Children.Add(ChildIndex)
576 Записывает в Node.MeshIndex значение GetIndex(Object, TEXT("mesh"))
577 Записывает в Node.Skindex значение GetIndex(Object, TEXT("skin"))
578 Записывает в Node.CameraIndex значение GetIndex(Object, TEXT("camera"))
580 Если (Object.HasField(TEXT("weights")))
582   Объявляет — const TArray<TSharedPtr<FJsonValue> >& ChildArray = Object.GetArrayField(TEXT("weights"));
583   Вызывает Node.MorphTargetWeights.Reserve(ChildArray.Num())
584   Перебор — for (TSharedPtr<FJsonValue> Value : ChildArray)
586     Вызывает Node.MorphTargetWeights.Add(Value->AsNumber())
590 Вызывает ProcessExtras(Object, Node.Extras)
592 Вызывает ExtensionsHandler->SetupNodeExtensions(Object, Node)
```

<a id="sym-416202"></a>

## GLTF::FFileReader::SetupCamera

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 595 · function

```
void GLTF::FFileReader::SetupCamera(const FJsonObject & Object) const
```

AST · строки 595–638

```
597 Объявляет — const uint32 CameraIndex = Asset->Cameras.Num();
598 Объявляет — const FNode* Found = Asset->Nodes.FindByPredicate([CameraIndex](const FNode& Node) { return CameraIndex == Node.CameraIndex; });
599 Объявляет — FString Name = GetString(Object, TEXT("name"));
600 Если (!Found)
602   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("NoCameraNodeFound", "No camera node found for camera {0}('{1}')"), CameraIndex, FText::FromString(Name)))
603   Завершает вызов без значения
606 Объявляет — FCamera& Camera = Asset->Cameras.Emplace_GetRef(*Found);
607 Записывает в Camera.Name значение GetString(Object, TEXT("name"))
609 Объявляет — const FString Type = GetString(Object, TEXT("type"));
610 Если (Type == TEXT("perspective"))
612   Объявляет — const FJsonObject& Perspective = *Object.GetObjectField(Type);
614   Записывает в Camera.ZNear значение GetScalar(Perspective, TEXT("znear"), 0.f)
615   Записывает в Camera.ZFar значение GetScalar(Perspective, TEXT("zfar"), Camera.ZNear + 10.f)
616   Записывает в Camera.Perspective.AspectRatio значение GetScalar(Perspective, TEXT("aspectRatio"), 1.f)
617   Записывает в Camera.Perspective.Fov значение GetScalar(Perspective, TEXT("yfov"), 0.f)
618   Записывает в Camera.bIsPerspective значение true
620 Иначе
620   Если (Type == TEXT("orthographic"))
622     Объявляет — const FJsonObject& Orthographic = *Object.GetObjectField(Type);
624     Записывает в Camera.ZNear значение GetScalar(Orthographic, TEXT("znear"), 0.f)
625     Записывает в Camera.ZFar значение GetScalar(Orthographic, TEXT("zfar"), Camera.ZNear + 10.f)
626     Записывает в Camera.Orthographic.XMagnification значение GetScalar(Orthographic, TEXT("xmag"), 0.f)
627     Записывает в Camera.Orthographic.YMagnification значение GetScalar(Orthographic, TEXT("ymag"), 0.f)
628     Записывает в Camera.bIsPerspective значение false
630   Иначе
632     Вызывает Messages.Emplace(EMessageSeverity::Error, FText::Format(LOCTEXT("InvalidCameraType", "Invalid camera type: {0}"), FText::FromString(Type)))
635 Вызывает ProcessExtras(Object, Camera.Extras)
637 Вызывает ExtensionsHandler->SetupCameraExtensions(Object, Camera)
```

<a id="sym-416203"></a>

## GLTF::FFileReader::SetupCamera::__anon93c1f92b0202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 598 · function

```
GLTF::FFileReader::SetupCamera::__anon93c1f92b0202(const FNode& Node)
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — [CameraIndex]
598 Возвращает CameraIndex == Node.CameraIndex
```

<a id="sym-416204"></a>

## GLTF::FFileReader::SetupAnimation

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 640 · function

```
void GLTF::FFileReader::SetupAnimation(const FJsonObject & Object) const
```

AST · строки 640–706

```
642 Объявляет — FAnimation& Animation = Asset->Animations.Emplace_GetRef();
643 Записывает в Animation.Name значение GetString(Object, TEXT("name"))
647 Объявляет — const TArray<TSharedPtr<FJsonValue> >& SampplerArray = Object.GetArrayField(TEXT("samplers"));
648 Вызывает Animation.Samplers.Reserve(SampplerArray.Num())
649 Перебор — for (const TSharedPtr<FJsonValue>& Value : SampplerArray)
651   Объявляет — const FJsonObject& SamplerObject = *Value->AsObject();
652   Объявляет — const int32 Input = GetIndex(SamplerObject, TEXT("input"));
653   Объявляет — const int32 Output = GetIndex(SamplerObject, TEXT("output"));
654   Если (ensure((Input != INDEX_NONE) && (Output != INDEX_NONE)))
656     Объявляет — FAnimation::FSampler Sampler(Asset->Accessors[Input], Asset->Accessors[Output]);
657     Объявляет — FString InterpolationStr = GetString(SamplerObject, TEXT("interpolation"), TEXT("LINEAR"));
658     Если (InterpolationStr == TEXT("LINEAR"))
660       Записывает в Sampler.Interpolation значение FAnimation::EInterpolation::Linear
662     Иначе
662       Если (InterpolationStr == TEXT("STEP"))
664         Записывает в Sampler.Interpolation значение FAnimation::EInterpolation::Step
666       Иначе
666         Если (InterpolationStr == TEXT("CUBICSPLINE"))
668           Записывает в Sampler.Interpolation значение FAnimation::EInterpolation::CubicSpline
671     Вызывает Animation.Samplers.Add(Sampler)
678 Объявляет — const TArray<TSharedPtr<FJsonValue> >& ChannelsArray = Object.GetArrayField(TEXT("channels"));
679 Вызывает Animation.Channels.Reserve(ChannelsArray.Num())
680 Перебор — for (const TSharedPtr<FJsonValue>& Value : ChannelsArray)
682   Объявляет — const FJsonObject& ChannelObject = *Value->AsObject();
683   Объявляет — const int32 Index = GetIndex(ChannelObject, TEXT("sampler"));
684   Если (!ensure(Index != INDEX_NONE))
686     Переходит к следующей итерации — continue;
689   Объявляет — const FJsonObject& TargetObject = *ChannelObject.GetObjectField(TEXT("target"));
690   Объявляет — const int32 NodeIndex = GetIndex(TargetObject, TEXT("node"));
691   Если (!ensure(NodeIndex != INDEX_NONE))
693     Переходит к следующей итерации — continue;
696   Объявляет — FAnimation::FChannel Channel(Asset->Nodes[NodeIndex]);
697   Записывает в Channel.Sampler значение Index
698   Записывает в Channel.Target.Path значение AnimationPathFromString(GetString(TargetObject, TEXT("path")))
699   Вызывает Animation.Channels.Add(Channel)
703 Вызывает ProcessExtras(Object, Animation.Extras)
705 Вызывает ExtensionsHandler->SetupAnimationExtensions(Object, Animation)
```

<a id="sym-416205"></a>

## GLTF::FFileReader::SetupSkin

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 708 · function

```
void GLTF::FFileReader::SetupSkin(const FJsonObject & Object) const
```

AST · строки 708–728

```
710 Объявляет — const FAccessor& InverseBindMatrices = AccessorAtIndex(Asset->Accessors, GetIndex(Object, TEXT("inverseBindMatrices")));
712 Объявляет — FSkinInfo& Skin = Asset->Skins.Emplace_GetRef(InverseBindMatrices);
713 Записывает в Skin.Name значение GetString(Object, TEXT("name"))
715 Объявляет — const TArray<TSharedPtr<FJsonValue> >& JointArray = Object.GetArrayField(TEXT("joints"));
716 Вызывает Skin.Joints.Reserve(JointArray.Num())
717 Перебор — for (TSharedPtr<FJsonValue> Value : JointArray)
719   Объявляет — const int32 JointIndex = Value->AsNumber();
720   Вызывает Skin.Joints.Add(JointIndex)
723 Записывает в Skin.Skeleton значение GetIndex(Object, TEXT("skeleton"))
725 Вызывает ProcessExtras(Object, Skin.Extras)
727 Вызывает ExtensionsHandler->SetupSkinExtensions(Object, Skin)
```

<a id="sym-416206"></a>

## GLTF::FFileReader::SetupImage

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 730 · function

```
void GLTF::FFileReader::SetupImage(const FJsonObject & Object,const FString & Path,bool bInLoadImageData)
```

AST · строки 730–808

```
732 Объявляет — FImage& Image = Asset->Images.Emplace_GetRef();
733 Записывает в Image.Name значение GetString(Object, TEXT("name"))
735 Объявляет — bool bUpdateOffset = false;
736 Если (Object.HasTypedField<EJson::String>(TEXT("uri")))
741   Записывает в Image.URI значение Object.GetStringField(TEXT("uri"))
742   Если (Image.URI.StartsWith(TEXT("data:")))
744     Объявляет — uint32 ImageSize = 0;
745     Объявляет — FString MimeType;
746     Объявляет — bool bSuccess = DecodeDataURI(Image.URI, MimeType, CurrentBufferOffset, ImageSize);
747     Записывает в Image.Format значение ImageFormatFromMimeType(MimeType)
748     Если (!bSuccess || Image.Format == FImage::EFormat::Unknown)
750       Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("DecodingImageProblem", "Problem decoding image from data URI."))
752     Иначе
754       Записывает в Image.DataByteLength значение ImageSize
755       Записывает в bUpdateOffset значение true
758   Иначе
760     Записывает в Image.URI значение FGenericPlatformHttp::UrlDecode(Image.URI)
761     Записывает в Image.Format значение ImageFormatFromFilename(Image.URI)
763     Записывает в Image.FilePath значение Path / Image.URI
764     Если (bInLoadImageData)
766       Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*Image.FilePath);
767       Если (Reader)
769         Объявляет — const int64 FileSize = Reader->TotalSize();
770         Вызывает Reader->Serialize(CurrentBufferOffset, FileSize)
771         Вызывает Reader->Close()
772         Операция — delete Reader
774         Записывает в Image.DataByteLength значение FileSize
775         Записывает в bUpdateOffset значение true
777       Иначе
779         Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("ErrorLoadingImageFile", "Could not load image file."))
784 Иначе
787   Объявляет — const int32 Index = GetIndex(Object, TEXT("bufferView"));
788   Если (Asset->BufferViews.IsValidIndex(Index))
790     Записывает в Image.Format значение ImageFormatFromMimeType(GetString(Object, TEXT("mimeType")))
792     Объявляет — const FBufferView& BufferView = Asset->BufferViews[Index];
794     Записывает в Image.DataByteLength значение BufferView.ByteLength
795     Записывает в Image.Data значение static_cast<const uint8*>(BufferView.DataAt(0))
799 Если (bUpdateOffset)
801   Записывает в Image.Data значение CurrentBufferOffset
802   Обновляет CurrentBufferOffset операцией += с Image.DataByteLength
805 Вызывает ProcessExtras(Object, Image.Extras)
807 Вызывает ExtensionsHandler->SetupImageExtensions(Object, Image)
```

<a id="sym-416207"></a>

## GLTF::FFileReader::SetupSampler

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 810 · function

```
void GLTF::FFileReader::SetupSampler(const FJsonObject & Object) const
```

AST · строки 810–822

```
812 Объявляет — FSampler& Sampler = Asset->Samplers.Emplace_GetRef();
815 Записывает в Sampler.MinFilter значение FilterFromNumber(GetUnsignedInt(Object, TEXT("minFilter"), (uint32)FSampler::EFilter::Linear))
816 Записывает в Sampler.MagFilter значение FilterFromNumber(GetUnsignedInt(Object, TEXT("magFilter"), (uint32)FSampler::EFilter::Linear))
818 Записывает в Sampler.WrapS значение WrapModeFromNumber(GetUnsignedInt(Object, TEXT("wrapS"), (uint32)FSampler::EWrap::Repeat))
819 Записывает в Sampler.WrapT значение WrapModeFromNumber(GetUnsignedInt(Object, TEXT("wrapT"), (uint32)FSampler::EWrap::Repeat))
821 Вызывает ExtensionsHandler->SetupSamplerExtensions(Object, Sampler)
```

<a id="sym-416208"></a>

## GLTF::FFileReader::SetupTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 824 · function

```
void GLTF::FFileReader::SetupTexture(const FJsonObject & Object) const
```

AST · строки 824–851

```
826 Объявляет — int32 SourceIndex = GetIndex(Object, TEXT("source"));
827 Объявляет — int32 SamplerIndex = GetIndex(Object, TEXT("sampler"));
832 Если (Asset->Images.IsValidIndex(SourceIndex))
834   Объявляет — const bool HasSampler = Asset->Samplers.IsValidIndex(SamplerIndex);
836   Объявляет — const FString TexName = GetString(Object, TEXT("name"));
838   Объявляет — const FImage& Source = Asset->Images[SourceIndex];
839   Объявляет — const FSampler& Sampler = HasSampler ? Asset->Samplers[SamplerIndex] : FSampler::DefaultSampler;
841   Вызывает Asset->Textures.Emplace(TexName, Source, Sampler)
843   Вызывает ProcessExtras(Object, Asset->Textures.Last().Extras)
845   Вызывает ExtensionsHandler->SetupTextureExtensions(Object, Asset->Textures.Last())
847 Иначе
849   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("InvalidTextureSourceIndex", "Invalid texture source index: {0}"), SourceIndex))
```

<a id="sym-416209"></a>

## GLTF::FFileReader::SetupMaterial

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 853 · function

```
void GLTF::FFileReader::SetupMaterial(const FJsonObject & Object) const
```

AST · строки 853–890

```
855 Вызывает Asset->Materials.Emplace(GetString(Object, TEXT("name")))
856 Объявляет — FMaterial& Material = Asset->Materials.Last();
858 Вызывает GLTF::SetTextureMap(Object, TEXT("emissiveTexture"), nullptr, Asset->Textures, Material.Emissive, ExtensionsHandler->GetMessages())
859 Записывает в Material.EmissiveFactor значение (FVector3f)GetVec3(Object, TEXT("emissiveFactor"))
861 Записывает в Material.NormalScale значение GLTF::SetTextureMap(Object, TEXT("normalTexture"), TEXT("scale"), Asset->Textures, Material.Normal, ExtensionsHandler->GetMessages())
862 Записывает в Material.OcclusionStrength значение GLTF::SetTextureMap(Object, TEXT("occlusionTexture"), TEXT("strength"), Asset->Textures, Material.Occlusion, ExtensionsHandler->GetMessages())
864 Если (Object.HasTypedField<EJson::Object>(TEXT("pbrMetallicRoughness")))
866   Объявляет — const FJsonObject& PBR = *Object.GetObjectField(TEXT("pbrMetallicRoughness"));
868   Вызывает GLTF::SetTextureMap(PBR, TEXT("baseColorTexture"), nullptr, Asset->Textures, Material.BaseColor, ExtensionsHandler->GetMessages())
869   Записывает в Material.BaseColorFactor значение (FVector4f)GetVec4(PBR, TEXT("baseColorFactor"), FVector4(1.0f, 1.0f, 1.0f, 1.0f))
871   Вызывает GLTF::SetTextureMap(PBR, TEXT("metallicRoughnessTexture"), nullptr, Asset->Textures, Material.MetallicRoughness.Map, ExtensionsHandler->GetMessages())
872   Записывает в Material.MetallicRoughness.MetallicFactor значение GetScalar(PBR, TEXT("metallicFactor"), 1.0f)
873   Записывает в Material.MetallicRoughness.RoughnessFactor значение GetScalar(PBR, TEXT("roughnessFactor"), 1.0f)
876 Если (Object.HasTypedField<EJson::String>(TEXT("alphaMode")))
878   Записывает в Material.AlphaMode значение AlphaModeFromString(Object.GetStringField(TEXT("alphaMode")))
879   Если (Material.AlphaMode == FMaterial::EAlphaMode::Mask)
881     Записывает в Material.AlphaCutoff значение GetScalar(Object, TEXT("alphaCutoff"), 0.5f)
885 Записывает в Material.bIsDoubleSided значение GetBool(Object, TEXT("doubleSided"))
887 Вызывает ProcessExtras(Object, Material.Extras)
889 Вызывает ExtensionsHandler->SetupMaterialExtensions(Object, Material)
```

<a id="sym-416210"></a>

## GLTF::FFileReader::ReadFile

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 892 · function

```
void GLTF::FFileReader::ReadFile(const FString & InFilePath,bool bInLoadImageData,bool bInLoadMetadata,GLTF::FAsset & OutAsset)
```

AST · строки 892–993

```
894 Вызывает Messages.Empty()
896 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InFilePath));
897 Объявляет — TUniquePtr<FArchive> JsonFileReader;
898 Если (!FileReader)
900   Вызывает Messages.Emplace(EMessageSeverity::Error, FText::Format(LOCTEXT("ErrorLoadingFile", "Can't load file: {0}"), FText::FromString(InFilePath)))
901   Завершает вызов без значения
904 Объявляет — const FString Extension = FPaths::GetExtension(InFilePath);
905 Если (Extension == TEXT("gltf"))
908   Вызывает FFileHelper::LoadFileToString(JsonBuffer, *InFilePath)
910 Иначе
910   Если (Extension == TEXT("glb"))
912     Вызывает BinaryReader->SetBuffer(OutAsset.BinData)
913     Если (!BinaryReader->ReadFile(*FileReader))
915       Вызывает Messages.Append(BinaryReader->GetLogMessages())
916       Завершает вызов без значения
920     Объявляет — const TArray<uint8>& Buffer = BinaryReader->GetJsonBuffer();
921     Вызывает FFileHelper::BufferToString(JsonBuffer, Buffer.GetData(), Buffer.Num())
923   Иначе
925     Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("InvalidFileExtention", "Invalid extension."))
926     Завершает вызов без значения
928 Вызывает JsonFileReader.Reset(new FBufferReader(JsonBuffer.GetCharArray().GetData(), sizeof(FString::ElementType) * JsonBuffer.Len(), false))
930 Записывает в JsonRoot значение MakeShareable(new FJsonObject)
931 Объявляет — TSharedRef<TJsonReader<FString::ElementType> > JsonReader = TJsonReader<FString::ElementType>::Create(JsonFileReader.Get());
932 Если (!FJsonSerializer::Deserialize(JsonReader, JsonRoot))
934   Вызывает JsonRoot.Reset()
935   Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("JSONDeserializationError","Problem loading JSON."))
936   Завершает вызов без значения
940 Объявляет — const TSharedPtr<FJsonObject>& AssetInfo = JsonRoot->GetObjectField(TEXT("asset"));
941 Если (AssetInfo->HasTypedField<EJson::Number>(TEXT("minVersion")))
943   Объявляет — const double MinVersion = AssetInfo->GetNumberField(TEXT("minVersion"));
944   Если (MinVersion > 2.0)
946     Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("UnsupportedGLTFAssetMinVersion", "This importer supports glTF version 2.0 (or compatible) assets."))
947     Завершает вызов без значения
949   Записывает в OutAsset.Metadata.Version значение MinVersion
951 Иначе
953   Объявляет — const double Version = AssetInfo->GetNumberField(TEXT("version"));
954   Если (Version < 2.0)
956     Вызывает Messages.Emplace(EMessageSeverity::Error, LOCTEXT("UnsupportedGLTFAssetVersion", "This importer supports glTF asset version 2.0 or later."))
957     Завершает вызов без значения
959   Записывает в OutAsset.Metadata.Version значение Version
961 Если (bInLoadMetadata)
962   Вызывает LoadMetadata(OutAsset)
964 Объявляет — const FString ResourcesPath = FPaths::GetPath(InFilePath);
965 Вызывает ImportAsset(ResourcesPath, bInLoadImageData, OutAsset)
969 Записывает в OutAsset.Name значение FPaths::GetBaseFilename(InFilePath)
970 Если (OutAsset.Name.ToLower() == TEXT("scene"))
973   Если (const FMetadata::FExtraData* Extra = OutAsset.Metadata.GetExtraData(TEXT("title")))
975     Записывает в OutAsset.Name значение Extra->Value
977   Иначе
979     Записывает в OutAsset.Name значение FPaths::GetBaseFilename(FPaths::GetPath(InFilePath))
983 Вызывает OutAsset.GenerateNames()
985 Вызывает ResolveConflictingTextures()
987 Если (OutAsset.ValidationCheck() != FAsset::Valid)
989   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("SomeImportedObjectsInvalid","For GLTF Asset [{0}] not all imported objects are valid."), FText::FromString(OutAsset.Name)))
992 Вызывает JsonRoot.Reset()
```

<a id="sym-416211"></a>

## GLTF::FFileReader::LoadMetadata

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 995 · function

```
void GLTF::FFileReader::LoadMetadata(GLTF::FAsset & OutAsset)
```

AST · строки 995–1010

```
997 Объявляет — const TSharedPtr<FJsonObject>& AssetInfo = JsonRoot->GetObjectField(TEXT("asset"));
998 Если (AssetInfo->HasField(TEXT("generator")))
999   Записывает в OutAsset.Metadata.GeneratorName значение AssetInfo->GetStringField(TEXT("generator"))
1001 Если (!AssetInfo->HasField(TEXT("extras")))
1002   Завершает вызов без значения
1004 Объявляет — const TSharedPtr<FJsonObject>& Extras = AssetInfo->GetObjectField(TEXT("extras"));
1005 Перебор — for (const auto& ValuePair : Extras->Values)
1007   Объявляет — const TSharedPtr<FJsonValue>& JsonValue = ValuePair.Value;
1008   Вызывает OutAsset.Metadata.Extras.Emplace(FMetadata::FExtraData {FString(ValuePair.Key), JsonValue->AsString()})
```

<a id="sym-416212"></a>

## GLTF::FFileReader::AllocateExtraData

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1012 · function

```
void GLTF::FFileReader::AllocateExtraData(const FString & InResourcesPath,bool bInLoadImageData,TArray64<uint8> & OutExtraData)
```

AST · строки 1012–1086

```
1014 Объявляет — uint64 ExtraBufferSize = 0;
1015 Если (BufferCount > 0)
1017   Перебор — for (const TSharedPtr<FJsonValue>& Value : JsonRoot->GetArrayField(TEXT("buffers")))
1019     Объявляет — const FJsonObject& Object = *Value->AsObject();
1020     Объявляет — const uint64 ByteLength = GetUnsignedInt64(Object, TEXT("byteLength"), 0);
1021     Если (!Object.HasTypedField<EJson::String>(TEXT("uri")))
1022       Переходит к следующей итерации — continue;
1024     Объявляет — FString URI = Object.GetStringField(TEXT("uri"));
1025     Если (URI.StartsWith(TEXT("data:")))
1027       Объявляет — FString MimeType;
1028       Объявляет — const uint32 DataSize = GetDecodedDataSize(URI, MimeType);
1029       Если (DataSize > 0 && (MimeType == TEXT("application/octet-stream") || MimeType == (TEXT("application/gltf-buffer"))))
1031         Вызывает ensure(DataSize == ByteLength)
1032         Обновляет ExtraBufferSize операцией += с ByteLength
1035     Иначе
1037       Записывает в URI значение FGenericPlatformHttp::UrlDecode(URI)
1038       Объявляет — const FString FullPath = InResourcesPath / URI;
1039       Объявляет — const int64 FileSize = FPlatformFileManager::Get().GetPlatformFile().FileSize(*FullPath);
1040       Если (ByteLength == FileSize)
1042         Обновляет ExtraBufferSize операцией += с ByteLength
1048 Если (ImageCount)
1050   Перебор — for (const TSharedPtr<FJsonValue>& Value : JsonRoot->GetArrayField(TEXT("images")))
1052     Объявляет — const FJsonObject& Object = *Value->AsObject();
1054     Если (!Object.HasTypedField<EJson::String>(TEXT("uri")))
1055       Переходит к следующей итерации — continue;
1057     Объявляет — FString URI = Object.GetStringField(TEXT("uri"));
1058     Если (URI.StartsWith(TEXT("data:")))
1060       Объявляет — FString MimeType;
1061       Объявляет — const uint32 DataSize = GetDecodedDataSize(URI, MimeType);
1062       Объявляет — FImage::EFormat Format = ImageFormatFromMimeType(MimeType);
1063       Если (DataSize > 0 && Format != FImage::EFormat::Unknown)
1065         Обновляет ExtraBufferSize операцией += с DataSize
1068     Иначе
1068       Если (bInLoadImageData)
1070         Записывает в URI значение FGenericPlatformHttp::UrlDecode(URI)
1072         Объявляет — FImage::EFormat Format = ImageFormatFromFilename(URI);
1073         Если (Format != FImage::EFormat::Unknown)
1075           Объявляет — const FString FullPath = InResourcesPath / URI;
1076           Объявляет — const int64 FileSize = FPlatformFileManager::Get().GetPlatformFile().FileSize(*FullPath);
1077           Обновляет ExtraBufferSize операцией += с FileSize
1083 Вызывает OutExtraData.Reserve(ExtraBufferSize + 16)
1084 Вызывает OutExtraData.SetNumUninitialized(ExtraBufferSize)
1085 Записывает в CurrentBufferOffset значение ExtraBufferSize ? OutExtraData.GetData() : nullptr
```

<a id="sym-416213"></a>

## GLTF::FFileReader::ImportAsset

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1088 · function

```
void GLTF::FFileReader::ImportAsset(const FString & InResourcesPath,bool bInLoadImageData,GLTF::FAsset & OutAsset)
```

AST · строки 1088–1212

```
1090 Записывает в BufferCount значение ArraySize(*JsonRoot, TEXT("buffers"))
1091 Записывает в BufferViewCount значение ArraySize(*JsonRoot, TEXT("bufferViews"))
1092 Объявляет — const uint32 AccessorCount = ArraySize(*JsonRoot, TEXT("accessors"));
1093 Объявляет — const uint32 MeshCount = ArraySize(*JsonRoot, TEXT("meshes"));
1095 Объявляет — const uint32 SceneCount = ArraySize(*JsonRoot, TEXT("scenes"));
1096 Объявляет — const uint32 NodeCount = ArraySize(*JsonRoot, TEXT("nodes"));
1097 Объявляет — const uint32 CameraCount = ArraySize(*JsonRoot, TEXT("cameras"));
1098 Объявляет — const uint32 SkinCount = ArraySize(*JsonRoot, TEXT("skins"));
1099 Объявляет — const uint32 AnimationsCount = ArraySize(*JsonRoot, TEXT("animations"));
1101 Записывает в ImageCount значение ArraySize(*JsonRoot, TEXT("images"))
1102 Объявляет — const uint32 SamplerCount = ArraySize(*JsonRoot, TEXT("samplers"));
1103 Объявляет — const uint32 TextureCount = ArraySize(*JsonRoot, TEXT("textures"));
1104 Объявляет — const uint32 MaterialCount = ArraySize(*JsonRoot, TEXT("materials"));
1106 Объявляет — const uint32 ExtensionsRequiredCount = ArraySize(*JsonRoot, TEXT("extensionsRequired"));
1110 Вызывает OutAsset.Buffers.Empty(BufferCount)
1111 Вызывает OutAsset.BufferViews.Empty(BufferViewCount)
1112 Вызывает OutAsset.Accessors.Empty(AccessorCount)
1113 Вызывает OutAsset.Meshes.Empty(MeshCount)
1114 Вызывает OutAsset.Scenes.Empty(SceneCount)
1115 Вызывает OutAsset.Nodes.Empty(NodeCount)
1116 Вызывает OutAsset.Cameras.Empty(CameraCount)
1117 Вызывает OutAsset.Lights.Empty(10)
1118 Вызывает OutAsset.Skins.Empty(SkinCount)
1119 Вызывает OutAsset.Animations.Empty(AnimationsCount)
1120 Вызывает OutAsset.Images.Empty(ImageCount)
1121 Вызывает OutAsset.Samplers.Empty(SamplerCount)
1122 Вызывает OutAsset.Textures.Empty(TextureCount)
1123 Вызывает OutAsset.Materials.Empty(MaterialCount)
1124 Вызывает OutAsset.ProcessedExtensions.Empty((int)EExtension::Count)
1125 Вызывает OutAsset.ExtensionsUsed.Empty()
1126 Вызывает OutAsset.ExtensionsRequired.Empty()
1130 Вызывает AllocateExtraData(InResourcesPath, bInLoadImageData, OutAsset.ExtraBinData)
1132 Записывает в Asset значение &OutAsset
1133 Вызывает ExtensionsHandler->SetAsset(OutAsset)
1140 Объявляет — bool bMeshQuantized = false;
1141 Объявляет — const FString KHR_MeshQuantizationString = ToString(GLTF::EExtension::KHR_MeshQuantization);
1142 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ExtensionsRequired;
1143 Если (JsonRoot->TryGetArrayField(TEXT("extensionsRequired"), ExtensionsRequired))
1145   Если (ensure(ExtensionsRequired))
1147     Вызывает OutAsset.ExtensionsRequired.Reserve(OutAsset.ExtensionsRequired.Num() + ExtensionsRequired->Num())
1148     Перебор — for (const TSharedPtr<FJsonValue>& Extension : *ExtensionsRequired)
1150       Объявляет — FString ExtensionString = Extension->AsString();
1151       Вызывает OutAsset.ExtensionsRequired.Add(ExtensionString)
1153       Если (ExtensionString == KHR_MeshQuantizationString)
1155         Записывает в bMeshQuantized значение true
1161 Если (!SetupObjects(BufferCount, TEXT("buffers"), [this, InResourcesPath](const FJsonObject& Object) { SetupBuffer(Object, InResourcesPath); }))
1161   Завершает вызов без значения
1162 Если (!SetupObjects(BufferViewCount, TEXT("bufferViews"), [this](const FJsonObject& Object) { SetupBufferView(Object); }))
1162   Завершает вызов без значения
1163 Если (!SetupObjects(AccessorCount, TEXT("accessors"), [this](const FJsonObject& Object) { SetupAccessor(Object); }))
1163   Завершает вызов без значения
1165 Если (!SetupObjects(MeshCount, TEXT("meshes"), [this, &bMeshQuantized](const FJsonObject& Object) { SetupMesh(Object, bMeshQuantized); }))
1165   Завершает вызов без значения
1166 Если (!SetupObjects(NodeCount, TEXT("nodes"), [this](const FJsonObject& Object) { SetupNode(Object); }))
1166   Завершает вызов без значения
1167 Если (!SetupObjects(SceneCount, TEXT("scenes"), [this](const FJsonObject& Object) { SetupScene(Object); }))
1167   Завершает вызов без значения
1168 Если (!SetupObjects(CameraCount, TEXT("cameras"), [this](const FJsonObject& Object) { SetupCamera(Object); }))
1168   Завершает вызов без значения
1169 Если (!SetupObjects(SkinCount, TEXT("skins"), [this](const FJsonObject& Object) { SetupSkin(Object); }))
1169   Завершает вызов без значения
1172 Вызывает SetupUsedSkins()
1174 Вызывает SetupNodesType()
1176 Перебор — for (FScene& Scene : Asset->Scenes)
1178   Перебор — for (int32 NodeIndex : Scene.Nodes)
1180     Вызывает BuildParentIndices(INDEX_NONE, INDEX_NONE, NodeIndex)
1184 Вызывает FixNodeTypesForIndirectJoints()
1186 Вызывает BuildRootJoints()
1188 Вызывает GenerateInverseBindPosesPerSkinIndices()
1189 Вызывает GenerateLocalBindPosesPerSkinIndices()
1190 Вызывает SetLocalBindPosesForJoints()
1193 Если (!SetupObjects(AnimationsCount, TEXT("animations"), [this](const FJsonObject& Object) { SetupAnimation(Object); }))
1193   Завершает вызов без значения
1195 Если (!SetupObjects(ImageCount, TEXT("images"), [this, InResourcesPath, bInLoadImageData](const FJsonObject& Object) { SetupImage(Object, InResourcesPath, bInLoadImageData); }))
1195   Завершает вызов без значения
1196 Если (!SetupObjects(SamplerCount, TEXT("samplers"), [this](const FJsonObject& Object) { SetupSampler(Object); }))
1196   Завершает вызов без значения
1197 Если (!SetupObjects(TextureCount, TEXT("textures"), [this](const FJsonObject& Object) { SetupTexture(Object); }))
1197   Завершает вызов без значения
1198 Если (!SetupObjects(MaterialCount, TEXT("materials"), [this](const FJsonObject& Object) { SetupMaterial(Object); }))
1198   Завершает вызов без значения
1201 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ExtensionsUsed;
1202 Если (JsonRoot->TryGetArrayField(TEXT("extensionsUsed"), ExtensionsUsed))
1204   Вызывает OutAsset.ExtensionsUsed.Reserve(ExtensionsUsed->Num())
1205   Перебор — for (const TSharedPtr<FJsonValue>& Extension : *ExtensionsUsed)
1207     Вызывает OutAsset.ExtensionsUsed.Add(Extension->AsString())
1211 Вызывает ExtensionsHandler->SetupAssetExtensions(*JsonRoot, InResourcesPath)
```

<a id="sym-416214"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0302

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1161 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0302(const FJsonObject& Object)
```

Лямбда AST · строки 1161–1161

```
1161 Захват лямбды — [this, InResourcesPath]
1161 Вызывает SetupBuffer(Object, InResourcesPath)
```

<a id="sym-416215"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0402

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1162 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0402(const FJsonObject& Object)
```

Лямбда AST · строки 1162–1162

```
1162 Захват лямбды — [this]
1162 Вызывает SetupBufferView(Object)
```

<a id="sym-416216"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0502

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1163 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0502(const FJsonObject& Object)
```

Лямбда AST · строки 1163–1163

```
1163 Захват лямбды — [this]
1163 Вызывает SetupAccessor(Object)
```

<a id="sym-416217"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0602

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1165 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0602(const FJsonObject& Object)
```

Лямбда AST · строки 1165–1165

```
1165 Захват лямбды — [this, &bMeshQuantized]
1165 Вызывает SetupMesh(Object, bMeshQuantized)
```

<a id="sym-416218"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0702

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1166 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0702(const FJsonObject& Object)
```

Лямбда AST · строки 1166–1166

```
1166 Захват лямбды — [this]
1166 Вызывает SetupNode(Object)
```

<a id="sym-416219"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0802

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1167 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0802(const FJsonObject& Object)
```

Лямбда AST · строки 1167–1167

```
1167 Захват лямбды — [this]
1167 Вызывает SetupScene(Object)
```

<a id="sym-416220"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0902

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1168 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0902(const FJsonObject& Object)
```

Лямбда AST · строки 1168–1168

```
1168 Захват лямбды — [this]
1168 Вызывает SetupCamera(Object)
```

<a id="sym-416221"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0a02

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1169 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0a02(const FJsonObject& Object)
```

Лямбда AST · строки 1169–1169

```
1169 Захват лямбды — [this]
1169 Вызывает SetupSkin(Object)
```

<a id="sym-416222"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0b02

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1193 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0b02(const FJsonObject& Object)
```

Лямбда AST · строки 1193–1193

```
1193 Захват лямбды — [this]
1193 Вызывает SetupAnimation(Object)
```

<a id="sym-416223"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0c02

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1195 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0c02(const FJsonObject& Object)
```

Лямбда AST · строки 1195–1195

```
1195 Захват лямбды — [this, InResourcesPath, bInLoadImageData]
1195 Вызывает SetupImage(Object, InResourcesPath, bInLoadImageData)
```

<a id="sym-416224"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0d02

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1196 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0d02(const FJsonObject& Object)
```

Лямбда AST · строки 1196–1196

```
1196 Захват лямбды — [this]
1196 Вызывает SetupSampler(Object)
```

<a id="sym-416225"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0e02

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1197 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0e02(const FJsonObject& Object)
```

Лямбда AST · строки 1197–1197

```
1197 Захват лямбды — [this]
1197 Вызывает SetupTexture(Object)
```

<a id="sym-416226"></a>

## GLTF::FFileReader::ImportAsset::__anon93c1f92b0f02

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1198 · function

```
GLTF::FFileReader::ImportAsset::__anon93c1f92b0f02(const FJsonObject& Object)
```

Лямбда AST · строки 1198–1198

```
1198 Захват лямбды — [this]
1198 Вызывает SetupMaterial(Object)
```

<a id="sym-416227"></a>

## GLTF::FFileReader::CheckForErrors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1214 · function

```
bool GLTF::FFileReader::CheckForErrors(int32 StartIndex) const
```

AST · строки 1214–1225

```
1216 Цикл — for (size_t Index = StartIndex; Index < Messages.Num(); Index++)
1218   Если (Messages[Index].Key == EMessageSeverity::Error)
1220     Возвращает true
1224 Возвращает false
```

<a id="sym-416228"></a>

## GLTF::FFileReader::SetupObjects

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1228 · function

```
bool GLTF::FFileReader::SetupObjects(uint32 ObjectCount,const TCHAR * FieldName,SetupFunc Func) const
```

AST · строки 1228–1248

```
1230 Объявляет — int32 StartIndex = Messages.Num();
1232 Если (ObjectCount > 0)
1234   Перебор — for (const TSharedPtr<FJsonValue>& Value : JsonRoot->GetArrayField(FieldName))
1236     Объявляет — const FJsonObject& Object = *Value->AsObject();
1237     Вызывает Func(Object)
1241 Если (CheckForErrors(StartIndex))
1244   Возвращает false
1247 Возвращает true
```

<a id="sym-416229"></a>

## GLTF::FFileReader::SetupUsedSkins

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1250 · function

```
void GLTF::FFileReader::SetupUsedSkins() const
```

AST · строки 1250–1283

```
1253 Объявляет — TBitArray SkinIndicesUsage(false, Asset->Skins.Num());
1254 Цикл — for (size_t Index = 0; Index < Asset->Nodes.Num(); Index++)
1256   Объявляет — int32 SkinIndex = Asset->Nodes[Index].Skindex;
1257   Если (SkinIndex != INDEX_NONE)
1259     Записывает в SkinIndicesUsage[SkinIndex] значение true
1263 Объявляет — FString UnUsedIndicesString;
1264 Цикл — for (size_t SkinIndex = 0; SkinIndex < SkinIndicesUsage.Num(); SkinIndex++)
1266   Объявляет — FSkinInfo& Skin = Asset->Skins[SkinIndex];
1267   Записывает в Skin.bUsed значение SkinIndicesUsage[SkinIndex]
1269   Если (!Skin.bUsed)
1271     Если (UnUsedIndicesString.Len() > 0)
1273       Обновляет UnUsedIndicesString операцией += с TEXT(",")
1275     Обновляет UnUsedIndicesString операцией += с FString::FromInt(SkinIndex)
1279 Если (UnUsedIndicesString.Len() > 0)
1281   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("UnusedSkinObjects","Skin objects unused. At indices: {0}."), FText::FromString(UnUsedIndicesString)))
```

<a id="sym-416230"></a>

## GLTF::FFileReader::SetupNodesType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1285 · function

```
void GLTF::FFileReader::SetupNodesType() const
```

AST · строки 1285–1328

```
1288 Перебор — for (FNode& Node : Asset->Nodes)
1290   Если (Node.MeshIndex != INDEX_NONE)
1292     Записывает в Node.Type значение Node.Skindex != INDEX_NONE ? FNode::EType::MeshSkinned : FNode::EType::Mesh
1294   Иначе
1294     Если (Node.CameraIndex != INDEX_NONE)
1296       Записывает в Node.Type значение FNode::EType::Camera
1298     Иначе
1298       Если (Node.LightIndex != INDEX_NONE || Node.LightIES.Index != INDEX_NONE)
1300         Записывает в Node.Type значение FNode::EType::Light
1302       Иначе
1304         Вызывает ensure(Node.Transform.IsValid())
1305         Если (!Node.Transform.GetRotation().IsIdentity() || !Node.Transform.GetTranslation().IsZero() || !Node.Transform.GetScale3D().Equals(FVector(1.f)))
1308           Записывает в Node.Type значение FNode::EType::Transform
1313 Перебор — for (const FSkinInfo& Skin : Asset->Skins)
1315   Если (!Skin.bUsed)
1317     Переходит к следующей итерации — continue;
1320   Перебор — for (int32 JointIndex : Skin.Joints)
1322     Вызывает ensure(Asset->Nodes[JointIndex].Type == FNode::EType::None || Asset->Nodes[JointIndex].Type == FNode::EType::Transform || Asset->Nodes[JointIndex].Type == FNode::EType::Joint)
1325     Записывает в Asset->Nodes[JointIndex].Type значение FNode::EType::Joint
```

<a id="sym-416231"></a>

## GLTF::FFileReader::GenerateInverseBindPosesPerSkinIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1330 · function

```
void GLTF::FFileReader::GenerateInverseBindPosesPerSkinIndices() const
```

AST · строки 1330–1347

```
1332 Цикл — for (size_t SkinIndex = 0; SkinIndex < Asset->Skins.Num(); SkinIndex++)
1334   Объявляет — const FSkinInfo& Skin = Asset->Skins[SkinIndex];
1335   Если (Skin.InverseBindMatrices.Count == Skin.Joints.Num() && Skin.InverseBindMatrices.IsValid())
1338     Цикл — for (size_t JointCounter = 0; JointCounter < Skin.Joints.Num(); JointCounter++)
1340       Объявляет — FMatrix InverseBindMatrix = Skin.InverseBindMatrices.GetMat4(JointCounter);
1341       Записывает в InverseBindMatrix значение GLTF::ConvertMat(InverseBindMatrix)
1343       Вызывает Asset->Nodes[Skin.Joints[JointCounter]].SkinIndexToGlobalInverseBindMatrix.Add(SkinIndex, InverseBindMatrix)
```

<a id="sym-416232"></a>

## GLTF::GenerateGlobalTransform

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1349 · function

```
void GLTF::GenerateGlobalTransform(const TArray<FNode> & Nodes,int32 CurrentIndex,FTransform & GlobalTransform,const int32 & SkeletonCommonRootIndex)
```

AST · строки 1349–1362

```
1351 Если (Nodes.IsValidIndex(CurrentIndex))
1353   Объявляет — const FNode& CurrentNode = Nodes[CurrentIndex];
1355   Если (CurrentIndex != SkeletonCommonRootIndex)
1357     Вызывает GenerateGlobalTransform(Nodes, CurrentNode.ParentIndex, GlobalTransform, SkeletonCommonRootIndex)
1360   Записывает в GlobalTransform значение CurrentNode.Transform * GlobalTransform
```

<a id="sym-416233"></a>

## GLTF::FFileReader::GenerateLocalBindPosesPerSkinIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1364 · function

```
void GLTF::FFileReader::GenerateLocalBindPosesPerSkinIndices() const
```

AST · строки 1364–1446

```
1366 Объявляет — auto GetTransform = [](const FMatrix& Matrix) -> FTransform { FTransform Transform; Transform.SetFromMatrix(Matrix); Transform.SetRotation(GLTF::ConvertQuat(Transform.GetRotation())); Transform.SetTranslation(GLTF::ConvertVec3(Transform.GetTranslation())); Transform.SetScale3D(GLTF::ConvertVec3(Transform.GetScale3D())); return Transform; };
1377 Цикл — for (size_t SkinIndex = 0; SkinIndex < Asset->Skins.Num(); SkinIndex++)
1379   Объявляет — const FSkinInfo& Skin = Asset->Skins[SkinIndex];
1380   Если (Skin.InverseBindMatrices.Count == Skin.Joints.Num() && Skin.InverseBindMatrices.IsValid())
1383     Цикл — for (size_t JointCounter = 0; JointCounter < Skin.Joints.Num(); JointCounter++)
1385       Объявляет — FNode& CurrentNode = Asset->Nodes[Skin.Joints[JointCounter]];
1388       Если (CurrentNode.DirectParentJointIndex != INDEX_NONE && Asset->Nodes.IsValidIndex(CurrentNode.DirectParentJointIndex) && (Asset->Nodes[CurrentNode.DirectParentJointIndex].SkinIndexToGlobalInverseBindMatrix.Contains(SkinIndex) || Asset->Nodes[CurrentNode.DirectParentJointIndex].SkinIndexToGlobalInverseBindMatrix.Num() > 0) )
1393         Объявляет — FNode& ParentNode = Asset->Nodes[CurrentNode.DirectParentJointIndex];
1396         Объявляет — FMatrix ParentGlobalInverseBindMatrix;
1397         Если (ParentNode.SkinIndexToGlobalInverseBindMatrix.Contains(SkinIndex))
1399           Записывает в ParentGlobalInverseBindMatrix значение ParentNode.SkinIndexToGlobalInverseBindMatrix[SkinIndex]
1401         Иначе
1405           Записывает в ParentGlobalInverseBindMatrix значение ParentNode.SkinIndexToGlobalInverseBindMatrix.FindArbitraryElement()->Value
1408         Объявляет — FTransform LocalBindTransform = FTransform::Identity;
1410         Объявляет — FTransform ParentGlobalInverseBindTransform = GetTransform(ParentGlobalInverseBindMatrix);
1411         Объявляет — FTransform GlobalBindTransform = GetTransform(CurrentNode.SkinIndexToGlobalInverseBindMatrix[SkinIndex].Inverse());
1413         Если (CurrentNode.DirectParentJointIndex != CurrentNode.ParentJointIndex && Asset->Nodes.IsValidIndex(CurrentNode.ParentJointIndex))
1416           Объявляет — int32 ParentJointIndex = CurrentNode.ParentJointIndex;
1418           Объявляет — TArray<FTransform> ParentTransformsToApply;
1420           Цикл с условием — while (Asset->Nodes.IsValidIndex(ParentJointIndex) && Asset->Nodes[ParentJointIndex].bHasLocalBindPose) //this cycle meant to go through the "JointGaps". "JointGaps" have their LocalBindPose already set here (set @FixNodeTypesForIndirectJoints)
1423             Вызывает ParentTransformsToApply.Add(Asset->Nodes[ParentJointIndex].Transform)
1425             Записывает в ParentJointIndex значение Asset->Nodes[ParentJointIndex].ParentJointIndex
1428           Цикл — for (int32 MatrixToApplyIndex = ParentTransformsToApply.Num()-1; MatrixToApplyIndex >= 0; MatrixToApplyIndex--)
1430             Записывает в ParentGlobalInverseBindTransform значение ParentGlobalInverseBindTransform * ParentTransformsToApply[MatrixToApplyIndex].Inverse()
1434         Записывает в LocalBindTransform значение GlobalBindTransform * ParentGlobalInverseBindTransform
1436         Вызывает CurrentNode.SkinIndexToLocalBindTransform.Add(SkinIndex, LocalBindTransform)
1438       Иначе
1440         Объявляет — FTransform LocalBindPose = GetTransform(CurrentNode.SkinIndexToGlobalInverseBindMatrix[SkinIndex].Inverse());
1441         Вызывает CurrentNode.SkinIndexToLocalBindTransform.Add(SkinIndex, LocalBindPose)
```

<a id="sym-416234"></a>

## GLTF::FFileReader::GenerateLocalBindPosesPerSkinIndices::__anon93c1f92b1002

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1367 · function

```
FTransform GLTF::FFileReader::GenerateLocalBindPosesPerSkinIndices::__anon93c1f92b1002(const FMatrix& Matrix)
```

Лямбда AST · строки 1367–1375

```
1366 Захват лямбды — []
1368 Объявляет — FTransform Transform;
1369 Вызывает Transform.SetFromMatrix(Matrix)
1370 Вызывает Transform.SetRotation(GLTF::ConvertQuat(Transform.GetRotation()))
1371 Вызывает Transform.SetTranslation(GLTF::ConvertVec3(Transform.GetTranslation()))
1372 Вызывает Transform.SetScale3D(GLTF::ConvertVec3(Transform.GetScale3D()))
1374 Возвращает Transform
```

<a id="sym-416235"></a>

## GLTF::FFileReader::SetLocalBindPosesForJoints

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1448 · function

```
void GLTF::FFileReader::SetLocalBindPosesForJoints() const
```

AST · строки 1448–1507

```
1451 Объявляет — TArray<FString> OffendingJointsNames;
1453 Перебор — for (const FNode& CurrentNode : Asset->Nodes)
1455   Объявляет — TMap<int, FTransform>::TConstIterator Iter(CurrentNode.SkinIndexToLocalBindTransform.CreateConstIterator());
1456   Объявляет — FTransform ToCompareAgainst = Iter ? Iter.Value() : FTransform();
1457   Операция — ++Iter
1458   Цикл — for (; Iter; ++Iter)
1460     Если (!ToCompareAgainst.Equals(Iter.Value()))
1462       Вызывает OffendingJointsNames.Add(CurrentNode.Name)
1463       Выходит из ближайшего цикла или switch — break;
1468 Если (OffendingJointsNames.Num() > 0)
1470   Объявляет — FString OffendingJointsNamesString;
1471   Перебор — for (const FString& OffendingJointName : OffendingJointsNames)
1473     Если (OffendingJointsNamesString.Len() > 0)
1475       Обновляет OffendingJointsNamesString операцией += с TEXT(", ")
1477     Обновляет OffendingJointsNamesString операцией += с OffendingJointName
1480   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("MultipleSkinsUseSameJointProblem","The same Joint(s) are used in multiple Skins with multiple different InverseBindMatrix values, which is not supported. Ignoring InverseBindMatrices for the entire Import. Offending Joints' Names: {0}."), FText::FromString(OffendingJointsNamesString)))
1482   Записывает в Asset->HasAbnormalInverseBindMatrices значение true
1484   Завершает вызов без значения
1487 Цикл — for (size_t SkinIndex = 0; SkinIndex < Asset->Skins.Num(); SkinIndex++)
1489   Объявляет — const FSkinInfo& Skin = Asset->Skins[SkinIndex];
1490   Если (Skin.InverseBindMatrices.Count == Skin.Joints.Num() && Skin.InverseBindMatrices.IsValid())
1493     Цикл — for (size_t JointCounter = 0; JointCounter < Skin.Joints.Num(); JointCounter++)
1495       Объявляет — FNode& CurrentNode = Asset->Nodes[Skin.Joints[JointCounter]];
1497       Если (!CurrentNode.bHasLocalBindPose && CurrentNode.SkinIndexToLocalBindTransform.Contains(SkinIndex))
1500         Записывает в CurrentNode.bHasLocalBindPose значение true
1502         Записывает в CurrentNode.LocalBindPose значение CurrentNode.SkinIndexToLocalBindTransform[SkinIndex]
```

<a id="sym-416236"></a>

## GLTF::FFileReader::BuildParentJointIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1509 · function

```
void GLTF::FFileReader::BuildParentJointIndices() const
```

AST · строки 1509–1528

```
1511 Цикл — for (size_t SkinIndex = 0; SkinIndex < Asset->Skins.Num(); SkinIndex++)
1513   Объявляет — GLTF::FSkinInfo& Skin = Asset->Skins[SkinIndex];
1515   Перебор — for (int32 BoneIndex : Skin.Joints)
1517     Объявляет — int32 CurrentIndex = BoneIndex;
1518     Цикл с условием — while (Asset->Nodes.IsValidIndex(CurrentIndex) && Asset->Nodes.IsValidIndex(Asset->Nodes[CurrentIndex].ParentIndex) && Asset->Nodes[Asset->Nodes[CurrentIndex].ParentIndex].Type == GLTF::FNode::EType::Joint)
1522       Записывает в Asset->Nodes[CurrentIndex].ParentJointIndex значение Asset->Nodes[CurrentIndex].ParentIndex
1524       Записывает в CurrentIndex значение Asset->Nodes[CurrentIndex].ParentJointIndex
```

<a id="sym-416237"></a>

## GLTF::FFileReader::BuildParentIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1530 · function

```
void GLTF::FFileReader::BuildParentIndices(int32 ParentNodeIndex,int32 DirectParentJointIndex,int32 CurrentNodeIndex) const
```

AST · строки 1530–1558

```
1532 Если (!Asset->Nodes.IsValidIndex(CurrentNodeIndex))
1534   Завершает вызов без значения
1537 Объявляет — GLTF::FNode& Node = Asset->Nodes[CurrentNodeIndex];
1539 Если (Node.ParentIndex != INDEX_NONE)
1542   Завершает вызов без значения
1545 Записывает в Node.ParentIndex значение ParentNodeIndex
1552 Записывает в Node.DirectParentJointIndex значение DirectParentJointIndex
1554 Перебор — for (const int32 ChildNodeIndex : Node.Children)
1556   Вызывает BuildParentIndices(CurrentNodeIndex, Node.Type == GLTF::FNode::EType::Joint ? CurrentNodeIndex : DirectParentJointIndex, ChildNodeIndex)
```

<a id="sym-416238"></a>

## GLTF::FFileReader::FindRootJointIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1560 · function

```
int32 GLTF::FFileReader::FindRootJointIndex(int32 CurrentIndex) const
```

AST · строки 1560–1572

```
1562 Если (!ensure(Asset->Nodes.IsValidIndex(CurrentIndex)))
1564   Возвращает INDEX_NONE
1567 Цикл с условием — while (Asset->Nodes.IsValidIndex(Asset->Nodes[CurrentIndex].ParentJointIndex))
1569   Записывает в CurrentIndex значение Asset->Nodes[CurrentIndex].ParentJointIndex
1571 Возвращает CurrentIndex
```

<a id="sym-416239"></a>

## GLTF::FFileReader::FixNodeTypesForIndirectJoints

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1574 · function

```
void GLTF::FFileReader::FixNodeTypesForIndirectJoints() const
```

AST · строки 1574–1628

```
1576 Цикл — for (size_t SkinIndex = 0; SkinIndex < Asset->Skins.Num(); SkinIndex++)
1578   Объявляет — GLTF::FSkinInfo& Skin = Asset->Skins[SkinIndex];
1580   Объявляет — TSet<int32> BoneIndices;
1581   Вызывает BoneIndices.Append(Skin.Joints)
1583   Перебор — for (int32 BoneIndex : Skin.Joints)
1585     Если (!Asset->Nodes.IsValidIndex(BoneIndex))
1587       Переходит к следующей итерации — continue;
1590     Объявляет — int32 ParentIndex = Asset->Nodes[BoneIndex].ParentIndex;
1592     Объявляет — TArray<int32> NodeToUpdateToJointIndices;
1593     Объявляет — bool bSkeletonGapFound = false;
1595     Цикл с условием — while (Asset->Nodes.IsValidIndex(ParentIndex))
1597       Если (BoneIndices.Contains(ParentIndex))
1599         Если (NodeToUpdateToJointIndices.Num() > 0)
1601           Записывает в bSkeletonGapFound значение true
1603         Выходит из ближайшего цикла или switch — break;
1605       Вызывает NodeToUpdateToJointIndices.Add(ParentIndex)
1606       Записывает в ParentIndex значение Asset->Nodes[ParentIndex].ParentIndex
1609     Если (bSkeletonGapFound)
1611       Перебор — for (int32 NodeToUpdate : NodeToUpdateToJointIndices)
1613         Объявляет — GLTF::FNode& Node = Asset->Nodes[NodeToUpdate];
1615         Вызывает ensure(Node.Type == FNode::EType::None || Node.Type == FNode::EType::Transform || Node.Type == FNode::EType::Joint)
1618         Записывает в Node.Type значение FNode::EType::Joint
1620         Записывает в Node.bHasLocalBindPose значение true
1621         Записывает в Node.LocalBindPose значение Node.Transform
1627 Вызывает BuildParentJointIndices()
```

<a id="sym-416240"></a>

## GLTF::FFileReader::BuildRootJoints

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1630 · function

```
void GLTF::FFileReader::BuildRootJoints() const
```

AST · строки 1630–1825

```
1634 Объявляет — auto GetRootDistance = [&](const GLTF::FNode& Node) { int32 Distance = 0; int32 CurrentNodeIndex = Node.Index; while (Asset->Nodes[CurrentNodeIndex].ParentIndex != INDEX_NONE && Asset->Nodes.IsValidIndex(Asset->Nodes[CurrentNodeIndex].ParentIndex)) { Distance++; CurrentNodeIndex = Asset->Nodes[CurrentNodeIndex].ParentIndex; } return Distance; };
1646 Операция — struct FRootJoints { TArray<int32> Indices; int32 ParentDistanceFromRoot; }
1650 Объявляет — auto SortPredicate = [](const FRootJoints& GroupA, const FRootJoints& GroupB) { return GroupA.ParentDistanceFromRoot > GroupB.ParentDistanceFromRoot; };
1655 Цикл — for (size_t SkinIndex = 0; SkinIndex < Asset->Skins.Num(); SkinIndex++)
1657   Объявляет — GLTF::FSkinInfo& Skin = Asset->Skins[SkinIndex];
1659   Если (!Skin.bUsed)
1661     Переходит к следующей итерации — continue;
1665   Объявляет — TMap<int32, FRootJoints> ParentToRootJointIndices;
1666   Цикл — for (size_t JointIndex = 0; JointIndex < Skin.Joints.Num(); JointIndex++)
1668     Если (!Asset->Nodes.IsValidIndex(Skin.Joints[JointIndex]))
1670       Переходит к следующей итерации — continue;
1672     Объявляет — GLTF::FNode& JointNode = Asset->Nodes[Skin.Joints[JointIndex]];
1673     Если (!Asset->Nodes.IsValidIndex(JointNode.ParentIndex) || Asset->Nodes[JointNode.ParentIndex].Type != GLTF::FNode::EType::Joint)
1675       Объявляет — FRootJoints* RootJoints = ParentToRootJointIndices.Find(JointNode.ParentIndex);
1676       Если (RootJoints)
1678         Вызывает RootJoints->Indices.Add(JointNode.Index)
1680       Иначе
1682         Записывает в RootJoints значение &ParentToRootJointIndices.Add(JointNode.ParentIndex != INDEX_NONE ? JointNode.ParentIndex : JointNode.Index)
1683         Вызывает RootJoints->Indices.Add(JointNode.Index)
1684         Записывает в RootJoints->ParentDistanceFromRoot значение GetRootDistance(JointNode)
1690   Вызывает ParentToRootJointIndices.ValueSort(SortPredicate)
1693   Если (Skin.Skeleton != INDEX_NONE && Asset->Nodes.IsValidIndex(Skin.Skeleton))
1695     Объявляет — const GLTF::FNode SkinSkeletonNode = Asset->Nodes[Skin.Skeleton];
1696     Объявляет — int32 SkinSkeletonDistance = GetRootDistance(SkinSkeletonNode);
1699     Объявляет — const FText MessageText = LOCTEXT("NonCommonRootNode", "Skeleton node is not a common root.");
1700     Перебор — for (TPair<int32, FRootJoints> Group : ParentToRootJointIndices)
1702       Если (Group.Value.Indices.Num() == 1 )
1704         Если (!Asset->Nodes.IsValidIndex(Group.Value.Indices[0]))
1706           Переходит к следующей итерации — continue;
1708         Объявляет — const GLTF::FNode RootNodeCandidate = Asset->Nodes[Group.Value.Indices[0]];
1709         Объявляет — int32 RootNodeCandidateDistance = GetRootDistance(RootNodeCandidate);
1710         Если (SkinSkeletonDistance > RootNodeCandidateDistance)
1712           Вызывает Messages.Emplace(EMessageSeverity::Warning, MessageText)
1713           Выходит из ближайшего цикла или switch — break;
1716       Иначе
1716         Если (Group.Value.Indices.Num() == 0)
1718           Переходит к следующей итерации — continue;
1720         Иначе
1722           Объявляет — const GLTF::FNode RootNodeCandidate = Asset->Nodes[Group.Key];
1723           Объявляет — int32 RootNodeCandidateDistance = GetRootDistance(RootNodeCandidate);
1724           Если (SkinSkeletonDistance > RootNodeCandidateDistance)
1726             Вызывает Messages.Emplace(EMessageSeverity::Warning, MessageText)
1727             Выходит из ближайшего цикла или switch — break;
1735   Перебор — for (TPair<int32, FRootJoints> Group : ParentToRootJointIndices)
1737     Если (Group.Value.Indices.Num() < 2)
1739       Переходит к следующей итерации — continue;
1742     Объявляет — GLTF::FNode& Node = Asset->Nodes.Emplace_GetRef();
1743     Записывает в Node.Index значение Asset->Nodes.Num() - 1
1744     Записывает в Node.Type значение GLTF::FNode::EType::Joint
1746     Если (Asset->Nodes.IsValidIndex(Group.Key))
1748       Объявляет — GLTF::FNode& OriginalNode = Asset->Nodes[Group.Key];
1750       Записывает в Node.Name значение OriginalNode.Name + "_ProxyTrueRootJoint"
1751       Записывает в Node.Children значение OriginalNode.Children
1752       Вызывает OriginalNode.Children.Reset()
1753       Вызывает OriginalNode.Children.Add(Node.Index)
1754       Записывает в Node.ParentIndex значение OriginalNode.Index
1755       Записывает в Node.DirectParentJointIndex значение OriginalNode.DirectParentJointIndex
1757       Записывает в Node.Transform значение OriginalNode.Transform
1758       Записывает в Node.bHasLocalBindPose значение true
1759       Записывает в Node.LocalBindPose значение FTransform::Identity
1762       Перебор — for (GLTF::FScene& Scene : Asset->Scenes)
1764         Объявляет — int32 OriginalNodeIndexInSceneNodes;
1765         Если (Scene.Nodes.Find(OriginalNode.Index, OriginalNodeIndexInSceneNodes))
1767           Записывает в Scene.Nodes[OriginalNodeIndexInSceneNodes] значение Node.Index
1771       Цикл — for (size_t RootJointIndex = 0; RootJointIndex < Group.Value.Indices.Num(); RootJointIndex++)
1773         Объявляет — GLTF::FNode& JointNode = Asset->Nodes[Group.Value.Indices[RootJointIndex]];
1774         Записывает в JointNode.ParentIndex значение Node.Index
1775         Записывает в JointNode.ParentJointIndex значение Node.Index
1778     Иначе
1780       Записывает в Node.Name значение "_ProxyTrueRootJoint"
1781       Записывает в Node.Transform значение FTransform::Identity
1782       Записывает в Node.bHasLocalBindPose значение true
1783       Записывает в Node.LocalBindPose значение FTransform::Identity
1785       Цикл — for (size_t RootJointIndex = 0; RootJointIndex < Group.Value.Indices.Num(); RootJointIndex++)
1787         Объявляет — GLTF::FNode& JointNode = Asset->Nodes[Group.Value.Indices[RootJointIndex]];
1788         Записывает в JointNode.ParentIndex значение Node.Index
1789         Записывает в JointNode.ParentJointIndex значение Node.Index
1790         Вызывает Node.Children.Add(JointNode.Index)
1793       Перебор — for (GLTF::FScene& Scene : Asset->Scenes)
1795         Объявляет — bool bHadChildAsSceneNode = false;
1796         Вызывает Scene.Nodes.RemoveAll([&bHadChildAsSceneNode, &Node](const int32& NodeIdx) { int ElementIndex; if (Node.Children.Find(NodeIdx, ElementIndex)) { bHadChildAsSceneNode = true; return true; } return false; })
1807         Если (bHadChildAsSceneNode)
1809           Вызывает Scene.Nodes.Add(Node.Index)
1818 Цикл — for (size_t Index = 0; Index < Asset->Nodes.Num(); Index++)
1820   Если (Asset->Nodes[Index].Type == GLTF::FNode::EType::Joint)
1822     Записывает в Asset->Nodes[Index].RootJointIndex значение FindRootJointIndex(Index)
```

<a id="sym-416241"></a>

## GLTF::FFileReader::BuildRootJoints::__anon93c1f92b1102

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1635 · function

```
GLTF::FFileReader::BuildRootJoints::__anon93c1f92b1102(const GLTF::FNode& Node)
```

Лямбда AST · строки 1635–1644

```
1634 Захват лямбды — [&]
1636 Объявляет — int32 Distance = 0;
1637 Объявляет — int32 CurrentNodeIndex = Node.Index;
1638 Цикл с условием — while (Asset->Nodes[CurrentNodeIndex].ParentIndex != INDEX_NONE && Asset->Nodes.IsValidIndex(Asset->Nodes[CurrentNodeIndex].ParentIndex))
1640   Операция — Distance++
1641   Записывает в CurrentNodeIndex значение Asset->Nodes[CurrentNodeIndex].ParentIndex
1643 Возвращает Distance
```

<a id="sym-416242"></a>

## GLTF::FFileReader::BuildRootJoints::__anon93c1f92b1202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1651 · function

```
GLTF::FFileReader::BuildRootJoints::__anon93c1f92b1202(const FRootJoints& GroupA, const FRootJoints& GroupB)
```

Лямбда AST · строки 1651–1653

```
1650 Захват лямбды — []
1652 Возвращает GroupA.ParentDistanceFromRoot > GroupB.ParentDistanceFromRoot
```

<a id="sym-416243"></a>

## GLTF::FFileReader::BuildRootJoints::__anon93c1f92b1302

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1797 · function

```
GLTF::FFileReader::BuildRootJoints::__anon93c1f92b1302(const int32& NodeIdx)
```

Лямбда AST · строки 1797–1805

```
1796 Захват лямбды — [&bHadChildAsSceneNode, &Node]
1798 Объявляет — int ElementIndex;
1799 Если (Node.Children.Find(NodeIdx, ElementIndex))
1801   Записывает в bHadChildAsSceneNode значение true
1802   Возвращает true
1804 Возвращает false
```

<a id="sym-416244"></a>

## GLTF::FFileReader::ResolveConflictingTextures

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1827 · function

```
void GLTF::FFileReader::ResolveConflictingTextures()
```

AST · строки 1827–1919

```
1829 Объявляет — TSet<int32> DuplicateTexturesForNormalMap;
1831 Операция — struct FAffectedTextureMaps { TArray<FTextureMap*> TextureMaps; }
1836 Объявляет — TMap<int32, FAffectedTextureMaps> TextureMapsRequiringUpdate;
1838 Объявляет — auto AddTextureIndex = [&](TSet<int32>& IndicesSet, int32 TextureIndex) { if (Asset->Textures.IsValidIndex(TextureIndex)) { IndicesSet.Add(TextureIndex); } };
1846 Объявляет — auto AddTextureIndexToMap = [&](TMap<int32, GLTF::FTextureMap*>& IndexToTextureMap, GLTF::FTextureMap* TextureMap) { if (TextureMap && Asset->Textures.IsValidIndex(TextureMap->TextureIndex)) { IndexToTextureMap.Emplace(TextureMap->TextureIndex, TextureMap); } };
1854 Перебор — for (GLTF::FMaterial& Material : Asset->Materials)
1856   Объявляет — TSet<int32> NormalMapTextureIndices;
1857   Объявляет — TSet<int32> ColoredTextureIndices;
1858   Объявляет — TMap<int32, GLTF::FTextureMap*> IdToTextureMap;
1861   Вызывает AddTextureIndex(NormalMapTextureIndices, Material.Normal.TextureIndex)
1862   Вызывает AddTextureIndex(NormalMapTextureIndices, Material.ClearCoat.NormalMap.TextureIndex)
1863   Вызывает AddTextureIndex(NormalMapTextureIndices, Material.Packing.NormalMap.TextureIndex)
1866   Вызывает AddTextureIndexToMap(IdToTextureMap, &Material.Normal)
1867   Вызывает AddTextureIndexToMap(IdToTextureMap, &Material.ClearCoat.NormalMap)
1868   Вызывает AddTextureIndexToMap(IdToTextureMap, &Material.Packing.NormalMap)
1871   Вызывает AddTextureIndex(ColoredTextureIndices, Material.BaseColor.TextureIndex)
1872   Вызывает AddTextureIndex(ColoredTextureIndices, Material.MetallicRoughness.Map.TextureIndex)
1873   Вызывает AddTextureIndex(ColoredTextureIndices, Material.SpecularGlossiness.Map.TextureIndex)
1874   Вызывает AddTextureIndex(ColoredTextureIndices, Material.ClearCoat.ClearCoatMap.TextureIndex)
1875   Вызывает AddTextureIndex(ColoredTextureIndices, Material.ClearCoat.RoughnessMap.TextureIndex)
1876   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Transmission.TransmissionMap.TextureIndex)
1877   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Sheen.SheenColorMap.TextureIndex)
1878   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Sheen.SheenRoughnessMap.TextureIndex)
1879   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Specular.SpecularMap.TextureIndex)
1880   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Specular.SpecularColorMap.TextureIndex)
1881   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Packing.Map.TextureIndex)
1882   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Iridescence.Texture.TextureIndex)
1883   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Iridescence.Thickness.Texture.TextureIndex)
1884   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Anisotropy.Texture.TextureIndex)
1885   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Occlusion.TextureIndex)
1886   Вызывает AddTextureIndex(ColoredTextureIndices, Material.Emissive.TextureIndex)
1888   Объявляет — TSet<int32> ConflictingTextureIndices = NormalMapTextureIndices.Intersect(ColoredTextureIndices);
1889   Если (!ConflictingTextureIndices.IsEmpty())
1891     Перебор — for (const int32& ConflictingTextureIndex : ConflictingTextureIndices)
1893       Если (!TextureMapsRequiringUpdate.Contains(ConflictingTextureIndex))
1895         Вызывает TextureMapsRequiringUpdate.Emplace(ConflictingTextureIndex, FAffectedTextureMaps())
1898       Вызывает DuplicateTexturesForNormalMap.Add(ConflictingTextureIndex)
1899       Вызывает TextureMapsRequiringUpdate[ConflictingTextureIndex].TextureMaps.Add(IdToTextureMap[ConflictingTextureIndex])
1905 Объявляет — int32 TextureIndex = Asset->Textures.Num();
1906 Перебор — for (const int32& NormalMapIndex : DuplicateTexturesForNormalMap)
1908   Объявляет — FTexture DuplicateTexture = Asset->Textures[NormalMapIndex];
1909   Обновляет DuplicateTexture.Name операцией += с TEXT("_greenFlipped")
1910   Записывает в DuplicateTexture.UniqueId значение GLTFNodePrefixStaticHelper::GetTexturePrefix(Asset->Name) + FString::FromInt(TextureIndex)
1911   Вызывает Asset->Textures.Add(DuplicateTexture)
1912   Объявляет — FAffectedTextureMaps& AffectedTextureMaps = TextureMapsRequiringUpdate.FindChecked(NormalMapIndex);
1913   Перебор — for (FTextureMap* AffectedTextureMap : AffectedTextureMaps.TextureMaps)
1915     Записывает в AffectedTextureMap->TextureIndex значение TextureIndex
1917   Операция — TextureIndex++
```

<a id="sym-416245"></a>

## GLTF::FFileReader::ResolveConflictingTextures::__anon93c1f92b1402

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1839 · function

```
GLTF::FFileReader::ResolveConflictingTextures::__anon93c1f92b1402(TSet<int32>& IndicesSet, int32 TextureIndex)
```

Лямбда AST · строки 1839–1844

```
1838 Захват лямбды — [&]
1840 Если (Asset->Textures.IsValidIndex(TextureIndex))
1842   Вызывает IndicesSet.Add(TextureIndex)
```

<a id="sym-416246"></a>

## GLTF::FFileReader::ResolveConflictingTextures::__anon93c1f92b1502

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/GLTFReader.cpp, строка 1847 · function

```
GLTF::FFileReader::ResolveConflictingTextures::__anon93c1f92b1502(TMap<int32, GLTF::FTextureMap*>& IndexToTextureMap, GLTF::FTextureMap* TextureMap)
```

Лямбда AST · строки 1847–1852

```
1846 Захват лямбды — [&]
1848 Если (TextureMap && Asset->Textures.IsValidIndex(TextureMap->TextureIndex))
1850   Вызывает IndexToTextureMap.Emplace(TextureMap->TextureIndex, TextureMap)
```

<a id="sym-416247"></a>

## GLTF::ArraySize

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 11 · function

```
uint32 GLTF::ArraySize(const FJsonObject & Object,const FString & Name)
```

AST · строки 11–19

```
13 Если (Object.HasTypedField<EJson::Array>(Name))
15   Возвращает Object.GetArrayField(Name).Num()
18 Возвращает 0
```

<a id="sym-416248"></a>

## GLTF::GetString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 21 · function

```
FString GLTF::GetString(const FJsonObject & Object,const TCHAR * Name,const FString & DefaultValue=FString ())
```

AST · строки 21–29

```
23 Если (Object.HasTypedField<EJson::String>(Name))
25   Возвращает Object.GetStringField(Name)
28 Возвращает DefaultValue
```

<a id="sym-416249"></a>

## GLTF::GetBool

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 31 · function

```
bool GLTF::GetBool(const FJsonObject & Object,const TCHAR * Name,bool DefaultValue=false)
```

AST · строки 31–39

```
33 Если (Object.HasTypedField<EJson::Boolean>(Name))
35   Возвращает Object.GetBoolField(Name)
38 Возвращает DefaultValue
```

<a id="sym-416250"></a>

## GLTF::GetUnsignedInt64

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 41 · function

```
uint64 GLTF::GetUnsignedInt64(const FJsonObject & Object,const TCHAR * Name,uint64 DefaultValue)
```

AST · строки 41–54

```
43 Если (Object.HasTypedField<EJson::Number>(Name))
45   Объявляет — uint64 UnsignedInt64Value;
47   Если (Object.TryGetNumberField(Name, UnsignedInt64Value))
49     Возвращает UnsignedInt64Value
53 Возвращает DefaultValue
```

<a id="sym-416251"></a>

## GLTF::GetUnsignedInt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 56 · function

```
uint32 GLTF::GetUnsignedInt(const FJsonObject & Object,const TCHAR * Name,uint32 DefaultValue)
```

AST · строки 56–69

```
58 Если (Object.HasTypedField<EJson::Number>(Name))
60   Объявляет — int32 SignedValue = Object.GetIntegerField(Name);
61   Если (SignedValue >= 0)
63     Возвращает (uint32)SignedValue
68 Возвращает DefaultValue
```

<a id="sym-416252"></a>

## GLTF::GetIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 71 · function

```
uint32 GLTF::GetIndex(const FJsonObject & Object,const TCHAR * Name)
```

Возвращает результат GetUnsignedInt с аргументами Object, Name, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает GetUnsignedInt(Object, Name, INDEX_NONE)
```

<a id="sym-416253"></a>

## GLTF::GetIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 76 · function

```
bool GLTF::GetIndex(const FJsonObject & Object,const TCHAR * Name,uint32 & Value)
```

AST · строки 76–85

```
78 Если (Object.HasTypedField<EJson::Number>(Name))
80   Записывает в Value значение Object.GetIntegerField(Name)
81   Возвращает true
84 Возвращает false
```

<a id="sym-416254"></a>

## GLTF::GetScalar

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 87 · function

```
float GLTF::GetScalar(const FJsonObject & Object,const TCHAR * Name,float DefaultValue=0.0f)
```

AST · строки 87–95

```
89 Если (Object.HasTypedField<EJson::Number>(Name))
91   Возвращает Object.GetNumberField(Name)
94 Возвращает DefaultValue
```

<a id="sym-416255"></a>

## GLTF::GetVec3

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 97 · function

```
FVector GLTF::GetVec3(const FJsonObject & Object,const TCHAR * Name,const FVector & DefaultValue=FVector::ZeroVector)
```

AST · строки 97–112

```
99 Если (Object.HasTypedField<EJson::Array>(Name))
101   Объявляет — const TArray<TSharedPtr<FJsonValue> >& Array = Object.GetArrayField(Name);
102   Если (Array.Num() == 3)
104     Объявляет — float X = Array[0]->AsNumber();
105     Объявляет — float Y = Array[1]->AsNumber();
106     Объявляет — float Z = Array[2]->AsNumber();
107     Возвращает FVector(X, Y, Z)
111 Возвращает DefaultValue
```

<a id="sym-416256"></a>

## GLTF::GetVec4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 114 · function

```
FVector4 GLTF::GetVec4(const FJsonObject & Object,const TCHAR * Name,const FVector4 & DefaultValue=FVector4 ())
```

AST · строки 114–130

```
116 Если (Object.HasTypedField<EJson::Array>(Name))
118   Объявляет — const TArray<TSharedPtr<FJsonValue> >& Array = Object.GetArrayField(Name);
119   Если (Array.Num() == 4)
121     Объявляет — float X = Array[0]->AsNumber();
122     Объявляет — float Y = Array[1]->AsNumber();
123     Объявляет — float Z = Array[2]->AsNumber();
124     Объявляет — float W = Array[3]->AsNumber();
125     Возвращает FVector4(X, Y, Z, W)
129 Возвращает DefaultValue
```

<a id="sym-416257"></a>

## GLTF::GetQuat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 132 · function

```
FQuat GLTF::GetQuat(const FJsonObject & Object,const TCHAR * Name,const FQuat & DefaultValue=FQuat (0,0,0,1))
```

AST · строки 132–148

```
134 Если (Object.HasTypedField<EJson::Array>(Name))
136   Объявляет — const TArray<TSharedPtr<FJsonValue> >& Array = Object.GetArrayField(Name);
137   Если (Array.Num() == 4)
139     Объявляет — float X = Array[0]->AsNumber();
140     Объявляет — float Y = Array[1]->AsNumber();
141     Объявляет — float Z = Array[2]->AsNumber();
142     Объявляет — float W = Array[3]->AsNumber();
143     Возвращает GLTF::ConvertQuat(FQuat(X, Y, Z, W))
147 Возвращает DefaultValue
```

<a id="sym-416258"></a>

## GLTF::GetMat4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/JsonUtilities.h, строка 150 · function

```
FMatrix GLTF::GetMat4(const FJsonObject & Object,const TCHAR * Name,const FMatrix & DefaultValue=FMatrix::Identity)
```

AST · строки 150–171

```
152 Если (Object.HasTypedField<EJson::Array>(Name))
154   Объявляет — const TArray<TSharedPtr<FJsonValue> >& Array = Object.GetArrayField(Name);
155   Если (Array.Num() == 16)
157     Объявляет — FMatrix Matrix;
158     Цикл — for (int32 Row = 0; Row < 4; ++Row)
160       Цикл — for (int32 Col = 0; Col < 4; ++Col)
162         Записывает в Matrix.M[Row][Col] значение Array[Col * 4 + Row]->AsNumber()
166     Возвращает GLTF::ConvertMat(Matrix)
170 Возвращает DefaultValue
```

<a id="sym-416259"></a>

## GLTF::SetTextureMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/MaterialUtilities.cpp, строка 11 · function

```
float GLTF::SetTextureMap(const FJsonObject & InObject,const TCHAR * InTexName,const TCHAR * InScaleName,const TArray<FTexture> & Textures,GLTF::FTextureMap & OutMap,TArray<FLogMessage> & OutMessages)
```

AST · строки 11–96

```
14 Объявляет — float Scale = 1.0f;
16 Если (InObject.HasTypedField<EJson::Object>(InTexName))
18   Объявляет — const FJsonObject& TexObj = *InObject.GetObjectField(InTexName);
19   Объявляет — int32 TexIndex = GetIndex(TexObj, TEXT("index"));
20   Если (Textures.IsValidIndex(TexIndex))
22     Записывает в OutMap.TextureIndex значение TexIndex
23     Объявляет — uint32 TexCoord = GetUnsignedInt(TexObj, TEXT("texCoord"), 0);
25     Записывает в OutMap.TexCoord значение TexCoord
26     Если (InScaleName && TexObj.HasTypedField<EJson::Number>(InScaleName))
28       Записывает в Scale значение TexObj.GetNumberField(InScaleName)
32     Если (TexObj.HasTypedField<EJson::Object>(TEXT("extensions")))
34       Объявляет — static const TArray<EExtension> SupportedTextureInfoExtensions = { EExtension::KHR_TextureTransform };
37       Объявляет — TArray<FString> SupportedTextureInfoExtensionsStringified;
38       Цикл — for (size_t ExtensionIndex = 0; ExtensionIndex < SupportedTextureInfoExtensions.Num(); ExtensionIndex++)
40         Вызывает SupportedTextureInfoExtensionsStringified.Add(GLTF::ToString(SupportedTextureInfoExtensions[ExtensionIndex]))
43       Объявляет — const FJsonObject& ExtensionsObj = *TexObj.GetObjectField(TEXT("extensions"));
45       Цикл — for (int32 Index = 0; Index < SupportedTextureInfoExtensions.Num(); ++Index)
47         Объявляет — const FString ExtensionName = SupportedTextureInfoExtensionsStringified[Index];
48         Если (!ExtensionsObj.HasTypedField<EJson::Object>(ExtensionName))
50           Вызывает OutMessages.Emplace(RuntimeWarningSeverity(), FText::Format(LOCTEXT("UnsupportedExtension", "Extension is not supported: {0}"), FText::FromString(ExtensionName)))
51           Переходит к следующей итерации — continue;
54         Объявляет — const FJsonObject& ExtObj = *ExtensionsObj.GetObjectField(ExtensionName);
56         Объявляет — const EExtension Extension = SupportedTextureInfoExtensions[Index];
57         Выбор ветви — switch (Extension)
59           Ветка EExtension::KHR_TextureTransform
61             Записывает в OutMap.bHasTextureTransform значение true
62             Записывает в OutMap.TextureTransform.Offset[0] значение 0.0f
63             Записывает в OutMap.TextureTransform.Offset[1] значение 0.0f
64             Записывает в OutMap.TextureTransform.Scale[0] значение 1.0f
65             Записывает в OutMap.TextureTransform.Scale[1] значение 1.0f
66             Записывает в OutMap.TextureTransform.Rotation значение GetScalar(ExtObj, TEXT("rotation"), 0.f)
68             Если (ExtObj.HasTypedField<EJson::Array>(TEXT("offset")))
70               Объявляет — const TArray<TSharedPtr<FJsonValue>>& Offset = ExtObj.GetArrayField(TEXT("offset"));
71               Если (Offset.Num() >= 2)
73                 Записывает в OutMap.TextureTransform.Offset[0] значение static_cast<float>(Offset[0]->AsNumber())
74                 Записывает в OutMap.TextureTransform.Offset[1] значение static_cast<float>(Offset[1]->AsNumber())
78             Если (ExtObj.HasTypedField<EJson::Array>(TEXT("scale")))
80               Объявляет — const TArray<TSharedPtr<FJsonValue>>& TransformScale = ExtObj.GetArrayField(TEXT("scale"));
81               Если (TransformScale.Num() >= 2)
83                 Записывает в OutMap.TextureTransform.Scale[0] значение static_cast<float>(TransformScale[0]->AsNumber())
84                 Записывает в OutMap.TextureTransform.Scale[1] значение static_cast<float>(TransformScale[1]->AsNumber())
88             Выходит из ближайшего цикла или switch — break;
95 Возвращает Scale
```

<a id="sym-416260"></a>

## GLTF::SetTextureMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/MaterialUtilities.h, строка 14 · prototype

```
float GLTF::SetTextureMap(const FJsonObject & InObject,const TCHAR * InTexName,const TCHAR * InScaleName,const TArray<FTexture> & Textures,GLTF::FTextureMap & OutMap,TArray<FLogMessage> & OutMessages)
```

[Разбор связанной реализации](symbols-0417.md#sym-416259)

Комментарий исходника

```
Returns scale factor if JSON has it, 1.0 by default.
```

<a id="sym-416261"></a>

## FGLTFCoreModule::StartupModule

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFCoreModule.cpp, строка 13 · function

```
void FGLTFCoreModule::StartupModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-416262"></a>

## FGLTFCoreModule::ShutdownModule

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFCoreModule.cpp, строка 15 · function

```
void FGLTFCoreModule::ShutdownModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-416263"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFCoreModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FGLTFCoreModule,GLTFCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-416264"></a>

## GLTF::RuntimeWarningSeverity

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFLogger.cpp, строка 9 · function

```
EMessageSeverity GLTF::RuntimeWarningSeverity()
```

AST · строки 9–19

```
11 Если (GIsAutomationTesting)
13   Возвращает EMessageSeverity::Display
15 Иначе
17   Возвращает EMessageSeverity::Warning
```

<a id="sym-416265"></a>

## GLTF::__anonede694f20111::CreateTextureCoordinate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 14 · function

```
void GLTF::__anonede694f20111::CreateTextureCoordinate(int32 TexCoord,FMaterialExpressionTexture & TexExpression,FMaterialElement & MaterialElement)
```

AST · строки 14–22

```
16 Если (TexCoord)
18   Объявляет — FMaterialExpressionTextureCoordinate* CoordExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionTextureCoordinate>();
19   Вызывает CoordExpression->SetCoordinateIndex(TexCoord)
20   Вызывает CoordExpression->ConnectExpression(TexExpression.GetInputCoordinate(), 0)
```

<a id="sym-416266"></a>

## GLTF::__anonede694f20111::CreateTextureTransform

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 24 · function

```
void GLTF::__anonede694f20111::CreateTextureTransform(const FTextureTransform & InTextureTransform,FMaterialExpressionTexture & TexExpression,FMaterialElement & MaterialElement)
```

AST · строки 24–93

```
26 Объявляет — FMaterialExpression* CoordExpression = TexExpression.GetInputCoordinate().GetExpression();
28 Если (CoordExpression == nullptr)
30   Записывает в CoordExpression значение MaterialElement.AddMaterialExpression<FMaterialExpressionTextureCoordinate>()
33 Объявляет — FMaterialExpression* LastExprInChain = nullptr;
35 Объявляет — FMaterialExpressionGeneric* UVMultiplyExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
36 Вызывает UVMultiplyExpr->SetExpressionName(TEXT("Multiply"))
38 Объявляет — FMaterialExpressionGeneric* UVScale = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
39 Вызывает UVScale->SetExpressionName(TEXT("Constant2Vector"))
40 Вызывает UVScale->SetFloatProperty(TEXT("R"), InTextureTransform.Scale[0])
41 Вызывает UVScale->SetFloatProperty(TEXT("G"), InTextureTransform.Scale[1])
43 Вызывает CoordExpression->ConnectExpression(*UVMultiplyExpr->GetInput(0), 0)
44 Вызывает UVScale->ConnectExpression(*UVMultiplyExpr->GetInput(1), 0)
46 Записывает в LastExprInChain значение UVMultiplyExpr
48 Если (!FMath::IsNearlyZero(InTextureTransform.Rotation))
50   Объявляет — FMaterialExpressionFunctionCall* UVRotate = MaterialElement.AddMaterialExpression<FMaterialExpressionFunctionCall>();
51   Вызывает UVRotate->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Texturing/CustomRotator.CustomRotator"))
53   Объявляет — float AngleRadians = InTextureTransform.Rotation;
55   Если (AngleRadians < 0.0f)
57     Записывает в AngleRadians значение TWO_PI - AngleRadians
60   Объявляет — FMaterialExpressionScalar* RotationAngle = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
61   Записывает в RotationAngle->GetScalar() значение 1.0f - (AngleRadians / TWO_PI)
63   Объявляет — FMaterialExpressionGeneric* RotationPivot = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
64   Вызывает RotationPivot->SetExpressionName(TEXT("Constant2Vector"))
65   Вызывает RotationPivot->SetFloatProperty(TEXT("R"), 0.0f)
66   Вызывает RotationPivot->SetFloatProperty(TEXT("G"), 0.0f)
68   Вызывает LastExprInChain->ConnectExpression(*UVRotate->GetInput(0), 0)
69   Вызывает RotationPivot->ConnectExpression(*UVRotate->GetInput(1), 0)
70   Вызывает RotationAngle->ConnectExpression(*UVRotate->GetInput(2), 0)
72   Записывает в LastExprInChain значение UVRotate
75 Если (!FMath::IsNearlyZero(InTextureTransform.Offset[0]) || !FMath::IsNearlyZero(InTextureTransform.Offset[1]))
78   Объявляет — FMaterialExpressionGeneric* UVOffset = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
79   Вызывает UVOffset->SetExpressionName(TEXT("Constant2Vector"))
80   Вызывает UVOffset->SetFloatProperty(TEXT("R"), InTextureTransform.Offset[0])
81   Вызывает UVOffset->SetFloatProperty(TEXT("G"), InTextureTransform.Offset[1])
83   Объявляет — FMaterialExpressionGeneric* AddExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
84   Вызывает AddExpr->SetExpressionName(TEXT("Add"))
86   Вызывает LastExprInChain->ConnectExpression(*AddExpr->GetInput(0), 0)
87   Вызывает UVOffset->ConnectExpression(*AddExpr->GetInput(1), 0)
89   Записывает в LastExprInChain значение AddExpr
92 Вызывает LastExprInChain->ConnectExpression(TexExpression.GetInputCoordinate(), 0)
```

<a id="sym-416267"></a>

## GLTF::__anonede694f20111::GetFirstInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 95 · function

```
FMaterialExpressionInput & GLTF::__anonede694f20111::GetFirstInput(FMaterialExpression * Expression)
```

Границы Ctags · строки 95–102

```
97 Объявляет — FMaterialExpressionInput* Input = Expression->GetInput(0);
98 Если (Input->GetExpression() == nullptr)
99   Возвращает *Input
100 Иначе
101   Возвращает GetFirstInput(Input->GetExpression())
```

<a id="sym-416268"></a>

## GLTF::__anonede694f20111::SetExpresisonValue

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 104 · function

```
void GLTF::__anonede694f20111::SetExpresisonValue(float Value,FMaterialExpressionScalar * Expression)
```

AST · строки 104–107

```
106 Записывает в Expression->GetScalar() значение Value
```

<a id="sym-416269"></a>

## GLTF::__anonede694f20111::SetExpresisonValue

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 109 · function

```
void GLTF::__anonede694f20111::SetExpresisonValue(const FVector3f & Color,FMaterialExpressionColor * Expression)
```

AST · строки 109–112

```
111 Записывает в Expression->GetColor() значение FLinearColor(Color)
```

<a id="sym-416270"></a>

## GLTF::__anonede694f20111::SetExpresisonValue

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 114 · function

```
void GLTF::__anonede694f20111::SetExpresisonValue(const FVector4f & Color,FMaterialExpressionColor * Expression)
```

AST · строки 114–117

```
116 Записывает в Expression->GetColor() значение FLinearColor(Color)
```

<a id="sym-416271"></a>

## GLTF::FPBRMapFactory::FPBRMapFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 120 · function

```
GLTF::FPBRMapFactory::FPBRMapFactory(ITextureFactory & TextureFactory)
```

AST · строки 120–126

```
121 Инициализирует — : CurrentMaterialElement(nullptr) , TextureFactory(TextureFactory) , ParentPackage(nullptr) , Flags(RF_NoFlags)
125 Пустое тело функции.
```

<a id="sym-416272"></a>

## GLTF::FPBRMapFactory::CreateNormalMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 128 · function

```
void GLTF::FPBRMapFactory::CreateNormalMap(const GLTF::FTexture & Map,int CoordinateIndex,float NormalScale,const GLTF::FTextureTransform * TextureTransform)
```

AST · строки 128–178

```
130 Если (!ensure(CurrentMaterialElement))
132   Завершает вызов без значения
135 Объявляет — FMaterialExpressionTexture* TexExpression = CreateTextureMap(Map, CoordinateIndex, TEXT("Normal Map"), ETextureMode::Normal, TextureTransform);
136 Если (!TexExpression)
138   Завершает вызов без значения
141 Объявляет — FMaterialExpressionScalar* ScalarExpression = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionScalar>();
142 Вызывает ScalarExpression->SetName(TEXT("Normal Scale"))
143 Вызывает ScalarExpression->SetGroupName(*GroupName)
144 Записывает в ScalarExpression->GetScalar() значение NormalScale
148 Объявляет — FMaterialExpressionGeneric* NormalXY = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
149 Вызывает NormalXY->SetExpressionName(TEXT("ComponentMask"))
150 Вызывает NormalXY->SetBoolProperty(TEXT("R"), true)
151 Вызывает NormalXY->SetBoolProperty(TEXT("G"), true)
152 Вызывает NormalXY->SetBoolProperty(TEXT("B"), false)
153 Вызывает TexExpression->ConnectExpression(*NormalXY->GetInput(0), 0)
155 Объявляет — FMaterialExpressionGeneric* NormalZ = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
156 Вызывает NormalZ->SetExpressionName(TEXT("ComponentMask"))
157 Вызывает NormalZ->SetBoolProperty(TEXT("R"), false)
158 Вызывает NormalZ->SetBoolProperty(TEXT("G"), false)
159 Вызывает NormalZ->SetBoolProperty(TEXT("B"), true)
160 Вызывает TexExpression->ConnectExpression(*NormalZ->GetInput(0), 0)
162 Объявляет — FMaterialExpressionGeneric* MultiplyXYExpression = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
163 Вызывает MultiplyXYExpression->SetExpressionName(TEXT("Multiply"))
164 Вызывает NormalXY->ConnectExpression(*MultiplyXYExpression->GetInput(0), 0)
165 Вызывает ScalarExpression->ConnectExpression(*MultiplyXYExpression->GetInput(1), 0)
167 Объявляет — FMaterialExpressionGeneric* ReconstructNormalVector = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
168 Вызывает ReconstructNormalVector->SetExpressionName(TEXT("AppendVector"))
169 Вызывает MultiplyXYExpression->ConnectExpression(*ReconstructNormalVector->GetInput(0), 0)
170 Вызывает NormalZ->ConnectExpression(*ReconstructNormalVector->GetInput(1), 0)
172 Объявляет — FMaterialExpressionGeneric* Normalize = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
173 Вызывает Normalize->SetExpressionName(TEXT("Normalize"))
175 Вызывает ReconstructNormalVector->ConnectExpression(*Normalize->GetInput(0), 0)
177 Вызывает Normalize->ConnectExpression(CurrentMaterialElement->GetNormal(), 0)
```

<a id="sym-416273"></a>

## GLTF::FPBRMapFactory::CreateColorMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 180 · function

```
FMaterialExpression * GLTF::FPBRMapFactory::CreateColorMap(const GLTF::FTexture & Map,int CoordinateIndex,const FVector3f & Color,const TCHAR * MapName,const TCHAR * ValueName,ETextureMode TextureMode,FMaterialExpressionInput & MaterialInput,const GLTF::FTextureTransform * TextureTransform)
```

AST · строки 180–185

```
184 Возвращает CreateMap<FMaterialExpressionColor>(Map, CoordinateIndex, Color, MapName, ValueName, TextureMode, MaterialInput, TextureTransform)
```

<a id="sym-416274"></a>

## GLTF::FPBRMapFactory::CreateColorMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 187 · function

```
FMaterialExpression * GLTF::FPBRMapFactory::CreateColorMap(const GLTF::FTexture & Map,int CoordinateIndex,const FVector4f & Color,const TCHAR * MapName,const TCHAR * ValueName,ETextureMode TextureMode,FMaterialExpressionInput & MaterialInput,const GLTF::FTextureTransform * TextureTransform)
```

AST · строки 187–192

```
191 Возвращает CreateMap<FMaterialExpressionColor>(Map, CoordinateIndex, Color, MapName, ValueName, TextureMode, MaterialInput, TextureTransform)
```

<a id="sym-416275"></a>

## GLTF::FPBRMapFactory::CreateMultiMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 194 · function

```
void GLTF::FPBRMapFactory::CreateMultiMap(const GLTF::FTexture & Map,int CoordinateIndex,const TCHAR * MapName,const FMapChannel * MapChannels,uint32 MapChannelsCount,ETextureMode TextureMode,const GLTF::FTextureTransform * TextureTransform)
```

AST · строки 194–293

```
197 Объявляет — FExpressionList ValueExpressions;
198 Цикл — for (uint32 Index = 0; Index < MapChannelsCount; ++Index)
200   Объявляет — const FMapChannel& MapChannel = MapChannels[Index];
202   Объявляет — FMaterialExpressionParameter* ValueExpression = nullptr;
203   Выбор ветви — switch (MapChannel.Channel)
205     Ветка EChannel::RG
206     Ветка EChannel::RGB
207     Ветка EChannel::All
209       Записывает в ValueExpression значение CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionColor>()
210       Объявляет — FMaterialExpressionColor* ColorExpression = static_cast<FMaterialExpressionColor*>(ValueExpression);
211       Вызывает SetExpresisonValue(*reinterpret_cast<const FVector3f*>(MapChannel.VecValue), ColorExpression)
212       Вызывает ColorExpression->SetGroupName(*GroupName)
213       Выходит из ближайшего цикла или switch — break;
215     Ветка default
216       Записывает в ValueExpression значение CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionScalar>()
217       Объявляет — FMaterialExpressionScalar* ScalarExpression = static_cast<FMaterialExpressionScalar*>(ValueExpression);
218       Вызывает SetExpresisonValue(MapChannel.Value, ScalarExpression)
219       Вызывает ScalarExpression->SetGroupName(*GroupName)
220       Выходит из ближайшего цикла или switch — break;
223   Вызывает ValueExpression->SetName(MapChannel.ValueName)
225   Вызывает ValueExpressions.Add(ValueExpression)
228 Объявляет — FMaterialExpressionTexture* TexExpression = CreateTextureMap(Map, CoordinateIndex, MapName, TextureMode, TextureTransform);
229 Если (TexExpression)
231   Цикл — for (uint32 Index = 0; Index < MapChannelsCount; ++Index)
233     Объявляет — const FMapChannel& MapChannel = MapChannels[Index];
235     Объявляет — FMaterialExpressionGeneric* MultiplyExpression = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
236     Вызывает MultiplyExpression->SetExpressionName(TEXT("Multiply"))
238     Выбор ветви — switch (MapChannel.Channel)
240       Ветка EChannel::RG
242         Объявляет — FMaterialExpressionFunctionCall* MakeFloat2 = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionFunctionCall>();
243         Вызывает MakeFloat2->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/MakeFloat2.MakeFloat2"))
245         Вызывает TexExpression->ConnectExpression(*MakeFloat2->GetInput(0), (int32)EChannel::Red)
246         Вызывает TexExpression->ConnectExpression(*MakeFloat2->GetInput(1), (int32)EChannel::Green)
247         Вызывает MakeFloat2->ConnectExpression(*MultiplyExpression->GetInput(0), 0)
248         Выходит из ближайшего цикла или switch — break;
251       Ветка EChannel::RGB
252         Вызывает TexExpression->ConnectExpression(*MultiplyExpression->GetInput(0), 0)
253         Выходит из ближайшего цикла или switch — break;
254       Ветка EChannel::All
255         Вызывает TexExpression->ConnectExpression(*MultiplyExpression->GetInput(0), 5)
256         Выходит из ближайшего цикла или switch — break;
257       Ветка default
259         Вызывает TexExpression->ConnectExpression(*MultiplyExpression->GetInput(0), (int32)MapChannel.Channel)
260         Выходит из ближайшего цикла или switch — break;
263     Вызывает ValueExpressions[Index]->ConnectExpression(*MultiplyExpression->GetInput(1), 0)
264     Если (MapChannel.OutputExpression)
266       Вызывает MultiplyExpression->ConnectExpression(GetFirstInput(MapChannel.OutputExpression), 0)
267       Вызывает MapChannel.OutputExpression->ConnectExpression(*MapChannel.MaterialInput, 0)
269     Иначе
271       Вызывает MultiplyExpression->ConnectExpression(*MapChannel.MaterialInput, 0)
275 Иначе
278   Цикл — for (uint32 Index = 0; Index < MapChannelsCount; ++Index)
280     Объявляет — const FMapChannel& MapChannel = MapChannels[Index];
282     Если (MapChannel.OutputExpression)
284       Вызывает ValueExpressions[Index]->ConnectExpression(GetFirstInput(MapChannel.OutputExpression), 0)
285       Вызывает MapChannel.OutputExpression->ConnectExpression(*MapChannel.MaterialInput, 0)
287     Иначе
289       Вызывает ValueExpressions[Index]->ConnectExpression(*MapChannel.MaterialInput, 0)
```

<a id="sym-416276"></a>

## GLTF::FPBRMapFactory::CreateTextureMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 295 · function

```
FMaterialExpressionTexture * GLTF::FPBRMapFactory::CreateTextureMap(const GLTF::FTexture & Map,int CoordinateIndex,const TCHAR * MapName,ETextureMode TextureMode,const GLTF::FTextureTransform * TextureTransform)
```

AST · строки 295–316

```
298 Объявляет — ITextureElement* Texture = TextureFactory.CreateTexture(Map, ParentPackage, Flags, TextureMode);
300 Объявляет — FMaterialExpressionTexture* TexExpression = nullptr;
301 Если (Texture)
303   Записывает в TexExpression значение CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionTexture>()
304   Вызывает TexExpression->SetTexture(Texture)
305   Вызывает TexExpression->SetName(*(FString(MapName) + TEXT(" Map")))
306   Вызывает TexExpression->SetGroupName(*GroupName)
308   Вызывает CreateTextureCoordinate(CoordinateIndex, *TexExpression, *CurrentMaterialElement)
310   Если (nullptr != TextureTransform)
312     Вызывает CreateTextureTransform(*TextureTransform, *TexExpression, *CurrentMaterialElement)
315 Возвращает TexExpression
```

<a id="sym-416277"></a>

## GLTF::FPBRMapFactory::CreateMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.cpp, строка 319 · function

```
FMaterialExpression * GLTF::FPBRMapFactory::CreateMap(const GLTF::FTexture & Map,int CoordinateIndex,const ValueClass & Value,const TCHAR * MapName,const TCHAR * ValueName,ETextureMode TextureMode,FMaterialExpressionInput & MaterialInput,const GLTF::FTextureTransform * TextureTransform)
```

AST · строки 319–352

```
323 Если (!ensure(MapName) || !ensure(CurrentMaterialElement))
325   Возвращает nullptr
328 Объявляет — ValueExpressionClass* ValueExpression = CurrentMaterialElement->AddMaterialExpression<ValueExpressionClass>();
329 Если (ValueName)
330   Вызывает ValueExpression->SetName(*(FString(MapName) + TEXT(" ") + ValueName))
331 Иначе
332   Вызывает ValueExpression->SetName(MapName)
333 Вызывает ValueExpression->SetGroupName(*GroupName)
334 Вызывает SetExpresisonValue(Value, ValueExpression)
336 Объявляет — FMaterialExpressionTexture* TexExpression = CreateTextureMap(Map, CoordinateIndex, MapName, TextureMode, TextureTransform);
337 Если (TexExpression)
339   Объявляет — FMaterialExpressionGeneric* MultiplyExpression = CurrentMaterialElement->AddMaterialExpression<FMaterialExpressionGeneric>();
340   Вызывает MultiplyExpression->SetExpressionName(TEXT("Multiply"))
342   Вызывает TexExpression->ConnectExpression(*MultiplyExpression->GetInput(0), 0)
343   Вызывает ValueExpression->ConnectExpression(*MultiplyExpression->GetInput(1), 0)
344   Вызывает MultiplyExpression->ConnectExpression(MaterialInput, 0)
345   Возвращает MultiplyExpression
347 Иначе
349   Вызывает ValueExpression->ConnectExpression(MaterialInput, 0)
350   Возвращает ValueExpression
```

<a id="sym-416278"></a>

## GLTF::FPBRMapFactory::FMapChannel::FMapChannel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 48 · function

```
GLTF::FPBRMapFactory::FMapChannel::FMapChannel(float InValue,const TCHAR * InValueName,EChannel InChannel,FMaterialExpressionInput * InMaterialInput,FMaterialExpression * InOutputExpression)
```

AST · строки 48–52

```
49 Инициализирует — : FMapChannel(InValueName, InChannel, InMaterialInput, InOutputExpression)
51 Записывает в Value значение InValue
```

<a id="sym-416279"></a>

## GLTF::FPBRMapFactory::FMapChannel::FMapChannel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 54 · function

```
GLTF::FPBRMapFactory::FMapChannel::FMapChannel(const FVector & InVecValue,const TCHAR * InValueName,EChannel InChannel,FMaterialExpressionInput * InMaterialInput,FMaterialExpression * InOutputExpression)
```

AST · строки 54–58

```
55 Инициализирует — : FMapChannel(InValueName, InChannel, InMaterialInput, InOutputExpression)
57 Вызывает SetValue(InVecValue)
```

<a id="sym-416280"></a>

## GLTF::FPBRMapFactory::FMapChannel::SetValue

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 60 · function

```
void GLTF::FPBRMapFactory::FMapChannel::SetValue(const FVector & Vec)
```

AST · строки 60–65

```
62 Записывает в VecValue[0] значение (float)Vec.X
63 Записывает в VecValue[1] значение (float)Vec.Y
64 Записывает в VecValue[2] значение (float)Vec.Z
```

<a id="sym-416281"></a>

## GLTF::FPBRMapFactory::FMapChannel::FMapChannel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 68 · function

```
GLTF::FPBRMapFactory::FMapChannel::FMapChannel(const TCHAR * InValueName,EChannel InChannel,FMaterialExpressionInput * InMaterialInput,FMaterialExpression * InOutputExpression)
```

AST · строки 68–74

```
69 Инициализирует — : ValueName(InValueName) , Channel(InChannel) , MaterialInput(InMaterialInput) , OutputExpression(InOutputExpression)
73 Пустое тело функции.
```

<a id="sym-416282"></a>

## GLTF::FPBRMapFactory::FPBRMapFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 81 · prototype

```
GLTF::FPBRMapFactory::FPBRMapFactory(ITextureFactory & TextureFactory)
```

[Разбор связанной реализации](symbols-0417.md#sym-416271)

<a id="sym-416283"></a>

## GLTF::FPBRMapFactory::SetParentPackage

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 83 · prototype

```
void GLTF::FPBRMapFactory::SetParentPackage(UObject * ParentPackage,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0417.md#sym-416290)

<a id="sym-416284"></a>

## GLTF::FPBRMapFactory::CreateNormalMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 85 · prototype

```
void GLTF::FPBRMapFactory::CreateNormalMap(const GLTF::FTexture & Map,int CoordinateIndex,float NormalScale,const GLTF::FTextureTransform * TextureTransform)
```

[Разбор связанной реализации](symbols-0417.md#sym-416272)

<a id="sym-416285"></a>

## GLTF::FPBRMapFactory::CreateColorMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 87 · prototype

```
FMaterialExpression * GLTF::FPBRMapFactory::CreateColorMap(const GLTF::FTexture & Map,int CoordinateIndex,const FVector3f & Color,const TCHAR * MapName,const TCHAR * ValueName,ETextureMode TextureMode,FMaterialExpressionInput & MaterialInput,const GLTF::FTextureTransform * TextureTransform)
```

[Разбор связанной реализации](symbols-0417.md#sym-416273)

<a id="sym-416286"></a>

## GLTF::FPBRMapFactory::CreateColorMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 91 · prototype

```
FMaterialExpression * GLTF::FPBRMapFactory::CreateColorMap(const GLTF::FTexture & Map,int CoordinateIndex,const FVector4f & Color,const TCHAR * MapName,const TCHAR * ValueName,ETextureMode TextureMode,FMaterialExpressionInput & MaterialInput,const GLTF::FTextureTransform * TextureTransform)
```

[Разбор связанной реализации](symbols-0417.md#sym-416274)

<a id="sym-416287"></a>

## GLTF::FPBRMapFactory::CreateTextureMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 95 · prototype

```
FMaterialExpressionTexture * GLTF::FPBRMapFactory::CreateTextureMap(const GLTF::FTexture & Map,int CoordinateIndex,const TCHAR * MapName,ETextureMode TextureMode,const GLTF::FTextureTransform * TextureTransform)
```

[Разбор связанной реализации](symbols-0417.md#sym-416276)

<a id="sym-416288"></a>

## GLTF::FPBRMapFactory::CreateMultiMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 98 · prototype

```
void GLTF::FPBRMapFactory::CreateMultiMap(const GLTF::FTexture & Map,int CoordinateIndex,const TCHAR * MapName,const FMapChannel * MapChannels,uint32 MapChannelsCount,ETextureMode TextureMode,const GLTF::FTextureTransform * TextureTransform)
```

[Разбор связанной реализации](symbols-0417.md#sym-416275)

<a id="sym-416289"></a>

## GLTF::FPBRMapFactory::CreateMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 105 · prototype

```
FMaterialExpression * GLTF::FPBRMapFactory::CreateMap(const GLTF::FTexture & Map,int CoordinateIndex,const ValueClass & Value,const TCHAR * MapName,const TCHAR * ValueName,ETextureMode TextureMode,FMaterialExpressionInput & MaterialInput,const GLTF::FTextureTransform * TextureTransform)
```

[Разбор связанной реализации](symbols-0417.md#sym-416277)

<a id="sym-416290"></a>

## GLTF::FPBRMapFactory::SetParentPackage

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMapFactory.h, строка 115 · function

```
void GLTF::FPBRMapFactory::SetParentPackage(UObject * InParentPackage,EObjectFlags InFlags)
```

AST · строки 115–119

```
117 Записывает в ParentPackage значение InParentPackage
118 Записывает в Flags значение InFlags
```

<a id="sym-416291"></a>

## GLTF::FMaterialExpressionInput::FMaterialExpressionInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 8 · function

```
GLTF::FMaterialExpressionInput::FMaterialExpressionInput(const FString & Name)
```

AST · строки 8–13

```
9 Инициализирует — : Name(Name) , Expression(nullptr) , OutputIndex(INDEX_NONE)
12 Пустое тело функции.
```

<a id="sym-416292"></a>

## GLTF::FMaterialExpression::FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 15 · function

```
GLTF::FMaterialExpression::FMaterialExpression()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-416293"></a>

## GLTF::FMaterialExpression::FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 17 · function

```
GLTF::FMaterialExpression::FMaterialExpression(const FMaterialExpression & Expr)
```

AST · строки 17–20

```
18 Инициализирует — : Type(Expr.Type)
19 Пустое тело функции.
```

<a id="sym-416294"></a>

## GLTF::FMaterialExpression::FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 21 · function

```
GLTF::FMaterialExpression::FMaterialExpression(int Type)
```

AST · строки 21–24

```
22 Инициализирует — : Type((EMaterialExpressionType)Type)
23 Пустое тело функции.
```

<a id="sym-416295"></a>

## GLTF::FMaterialExpression::ConnectExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 26 · function

```
void GLTF::FMaterialExpression::ConnectExpression(FMaterialExpressionInput & ExpressionInput,int32 OutputIndex)
```

AST · строки 26–33

```
28 Если (OutputIndex != INDEX_NONE)
30   Записывает в ExpressionInput.Expression значение this
31   Записывает в ExpressionInput.OutputIndex значение OutputIndex
```

<a id="sym-416296"></a>

## GLTF::FMaterialExpressionColor::FMaterialExpressionColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 35 · function

```
GLTF::FMaterialExpressionColor::FMaterialExpressionColor()
```

AST · строки 35–38

```
36 Инициализирует — : FMaterialExpressionParameter(Type)
37 Пустое тело функции.
```

<a id="sym-416297"></a>

## GLTF::FMaterialExpressionTexture::FMaterialExpressionTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 40 · function

```
GLTF::FMaterialExpressionTexture::FMaterialExpressionTexture()
```

AST · строки 40–45

```
41 Инициализирует — : FMaterialExpressionParameter(Type) , InputCoordinate(TEXT("InputCoordinate")) , Texture(nullptr)
44 Пустое тело функции.
```

<a id="sym-416298"></a>

## GLTF::FMaterialExpressionTextureCoordinate::FMaterialExpressionTextureCoordinate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 47 · function

```
GLTF::FMaterialExpressionTextureCoordinate::FMaterialExpressionTextureCoordinate()
```

AST · строки 47–51

```
48 Инициализирует — : FMaterialExpression(Type) , CoordinateIndex(0)
50 Пустое тело функции.
```

<a id="sym-416299"></a>

## GLTF::FMaterialExpressionGeneric::FMaterialExpressionGeneric

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 53 · function

```
GLTF::FMaterialExpressionGeneric::FMaterialExpressionGeneric()
```

AST · строки 53–56

```
54 Инициализирует — : FMaterialExpression(Type)
55 Пустое тело функции.
```

<a id="sym-416300"></a>

## GLTF::FMaterialExpressionFunctionCall::FMaterialExpressionFunctionCall

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 58 · function

```
GLTF::FMaterialExpressionFunctionCall::FMaterialExpressionFunctionCall()
```

AST · строки 58–61

```
59 Инициализирует — : FMaterialExpression(Type)
60 Пустое тело функции.
```

<a id="sym-416301"></a>

## GLTF::FMaterialExpressionParameter::FMaterialExpressionParameter

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 65 · function

```
GLTF::FMaterialExpressionParameter::FMaterialExpressionParameter(int Type)
```

AST · строки 65–68

```
66 Инициализирует — : FMaterialExpression(Type)
67 Пустое тело функции.
```

<a id="sym-416302"></a>

## GLTF::FMaterialExpressionParameter::SetName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 70 · function

```
void GLTF::FMaterialExpressionParameter::SetName(const TCHAR * InName)
```

AST · строки 70–75

```
72 Вызывает ensure(Type == EMaterialExpressionType::ConstantColor || Type == EMaterialExpressionType::ConstantScalar || Type == EMaterialExpressionType::Texture)
74 Записывает в Name значение InName
```

<a id="sym-416303"></a>

## GLTF::FMaterialExpressionParameter::GetName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 77 · function

```
const TCHAR * GLTF::FMaterialExpressionParameter::GetName() const
```

AST · строки 77–82

```
79 Вызывает ensure(Type == EMaterialExpressionType::ConstantColor || Type == EMaterialExpressionType::ConstantScalar || Type == EMaterialExpressionType::Texture)
81 Возвращает *Name
```

<a id="sym-416304"></a>

## GLTF::FMaterialExpressionParameter::SetGroupName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 84 · function

```
void GLTF::FMaterialExpressionParameter::SetGroupName(const TCHAR * InGroupName)
```

AST · строки 84–89

```
86 Вызывает ensure(Type == EMaterialExpressionType::ConstantColor || Type == EMaterialExpressionType::ConstantScalar || Type == EMaterialExpressionType::Texture)
88 Записывает в GroupName значение InGroupName
```

<a id="sym-416305"></a>

## GLTF::FMaterialExpressionParameter::GetGroupName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 91 · function

```
const TCHAR * GLTF::FMaterialExpressionParameter::GetGroupName() const
```

AST · строки 91–96

```
93 Вызывает ensure(Type == EMaterialExpressionType::ConstantColor || Type == EMaterialExpressionType::ConstantScalar || Type == EMaterialExpressionType::Texture)
95 Возвращает *GroupName
```

<a id="sym-416306"></a>

## GLTF::FMaterialExpressionTexture::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 100 · function

```
FMaterialExpressionInput * GLTF::FMaterialExpressionTexture::GetInput(int32 Index)
```

AST · строки 100–104

```
102 Вызывает ensure(Index == 0)
103 Возвращает &InputCoordinate
```

<a id="sym-416307"></a>

## GLTF::FMaterialExpressionTexture::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 106 · function

```
int32 GLTF::FMaterialExpressionTexture::GetInputCount() const
```

AST · строки 106–109

```
108 Возвращает 1
```

<a id="sym-416308"></a>

## GLTF::FMaterialExpressionGeneric::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 111 · function

```
FMaterialExpressionInput * GLTF::FMaterialExpressionGeneric::GetInput(int32 Index)
```

AST · строки 111–119

```
113 Цикл с условием — while (!Inputs.IsValidIndex(Index))
115   Вызывает Inputs.Emplace(*FString::FromInt(Inputs.Num()))
118 Возвращает &Inputs[Index]
```

<a id="sym-416309"></a>

## GLTF::FMaterialExpressionGeneric::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 121 · function

```
int32 GLTF::FMaterialExpressionGeneric::GetInputCount() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Inputs.Num()
```

<a id="sym-416310"></a>

## GLTF::FMaterialExpressionFunctionCall::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 126 · function

```
FMaterialExpressionInput * GLTF::FMaterialExpressionFunctionCall::GetInput(int32 Index)
```

AST · строки 126–134

```
128 Цикл с условием — while (!Inputs.IsValidIndex(Index))
130   Вызывает Inputs.Emplace(*FString::FromInt(Inputs.Num()))
133 Возвращает &Inputs[Index]
```

<a id="sym-416311"></a>

## GLTF::FMaterialExpressionFunctionCall::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 136 · function

```
int32 GLTF::FMaterialExpressionFunctionCall::GetInputCount() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Inputs.Num()
```

<a id="sym-416312"></a>

## GLTF::FMaterialElement::FMaterialElement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 143 · function

```
GLTF::FMaterialElement::FMaterialElement(const FString & Name)
```

AST · строки 143–161

```
144 Инициализирует — : Name(Name) , BaseColor(TEXT("BaseColor")) , Metallic(TEXT("Metallic")) , Specular(TEXT("Specular")) , Roughness(TEXT("Roughness")) , EmissiveColor(TEXT("EmissiveColor")) , Opacity(TEXT("Opacity")) , Normal(TEXT("Normal")) , WorldDisplacement(TEXT("WorldDisplacement")) , Refraction(TEXT("Refraction")) , AmbientOcclusion(TEXT("AmbientOcclusion")) , ClearCoat(TEXT("ClearCoat")) , ClearCoatRoughness(TEXT("ClearCoatRoughness")) , ThinTranslucentMaterialOutput(nullptr) , ClearCoatBottomNormalOutput(nullptr) , bIsFinal(false)
160 Пустое тело функции.
```

<a id="sym-416313"></a>

## GLTF::FMaterialElement::~FMaterialElement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 163 · function

```
GLTF::FMaterialElement::~FMaterialElement()
```

AST · строки 163–169

```
165 Перебор — for (GLTF::FMaterialExpression* Expr : Expressions)
167   Операция — delete Expr
```

<a id="sym-416314"></a>

## GLTF::FMaterialElement::GetGLTFMaterialHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 171 · function

```
FMD5Hash GLTF::FMaterialElement::GetGLTFMaterialHash() const
```

AST · строки 171–174

```
173 Возвращает GLTFMaterialHash
```

<a id="sym-416315"></a>

## GLTF::FMaterialElement::SetGLTFMaterialHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 176 · function

```
void GLTF::FMaterialElement::SetGLTFMaterialHash(FMD5Hash Hash)
```

Выполняет присваивание GLTFMaterialHash из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в GLTFMaterialHash значение Hash
```

<a id="sym-416316"></a>

## GLTF::FMaterialElement::GetExpressionsCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 181 · function

```
int32 GLTF::FMaterialElement::GetExpressionsCount() const
```

Возвращает результат Expressions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает Expressions.Num()
```

<a id="sym-416317"></a>

## GLTF::FMaterialElement::GetExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 186 · function

```
FMaterialExpression * GLTF::FMaterialElement::GetExpression(int32 Index)
```

AST · строки 186–193

```
188 Если (!ensure(Index < Expressions.Num()))
190   Возвращает nullptr
192 Возвращает Expressions[Index]
```

<a id="sym-416318"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialExpressions.cpp, строка 195 · function

```
FMaterialExpression * GLTF::FMaterialElement::AddMaterialExpression(EMaterialExpressionType ExpressionType)
```

AST · строки 195–224

```
197 Объявляет — FMaterialExpression* Expression = nullptr;
198 Выбор ветви — switch (ExpressionType)
200   Ветка GLTF::EMaterialExpressionType::ConstantColor
201     Записывает в Expression значение new FMaterialExpressionColor()
202     Выходит из ближайшего цикла или switch — break;
203   Ветка GLTF::EMaterialExpressionType::ConstantScalar
204     Записывает в Expression значение new FMaterialExpressionScalar()
205     Выходит из ближайшего цикла или switch — break;
206   Ветка GLTF::EMaterialExpressionType::FunctionCall
207     Записывает в Expression значение new FMaterialExpressionFunctionCall()
208     Выходит из ближайшего цикла или switch — break;
209   Ветка GLTF::EMaterialExpressionType::Generic
210     Записывает в Expression значение new FMaterialExpressionGeneric()
211     Выходит из ближайшего цикла или switch — break;
212   Ветка GLTF::EMaterialExpressionType::Texture
213     Записывает в Expression значение new FMaterialExpressionTexture()
214     Выходит из ближайшего цикла или switch — break;
215   Ветка GLTF::EMaterialExpressionType::TextureCoordinate
216     Записывает в Expression значение new FMaterialExpressionTextureCoordinate()
217     Выходит из ближайшего цикла или switch — break;
218   Ветка default
219     Вызывает ensure(false)
221 Если (Expression)
222   Вызывает Expressions.Add(Expression)
223 Возвращает Expression
```

<a id="sym-416319"></a>

## GLTF::__anonc960ce230111::GetTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 23 · function

```
const GLTF::FTexture & GLTF::__anonc960ce230111::GetTexture(const GLTF::FTextureMap & Map,const TArray<GLTF::FTexture> & Textures)
```

Границы Ctags · строки 23–28

```
25 Объявляет — static const GLTF::FImage Image;
26 Объявляет — static const GLTF::FTexture None(FString(), Image, GLTF::FSampler::DefaultSampler);
27 Возвращает Map.TextureIndex != INDEX_NONE ? Textures[Map.TextureIndex] : None
```

<a id="sym-416320"></a>

## GLTF::FMaterialFactoryImpl::FMaterialFactoryImpl

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 34 · function

```
GLTF::FMaterialFactoryImpl::FMaterialFactoryImpl(IMaterialElementFactory * MaterialElementFactory,ITextureFactory * TextureFactory)
```

AST · строки 34–42

```
35 Инициализирует — : MaterialElementFactory(MaterialElementFactory) , TextureFactory(TextureFactory)
38 Если (!ensure(MaterialElementFactory))
40   Вызывает Messages.Emplace(EMessageSeverity::Warning, LOCTEXT("MaterialElementFactoryNull", "MaterialElementFactory is unexpected nullptr."))
```

<a id="sym-416321"></a>

## GLTF::FMaterialFactoryImpl::CreateMaterials

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 44 · prototype

```
const TArray<FMaterialElement * > & GLTF::FMaterialFactoryImpl::CreateMaterials(const GLTF::FAsset & Asset,UObject * ParentPackage,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0417.md#sym-416334)

<a id="sym-416322"></a>

## GLTF::FMaterialFactoryImpl::HandleOpacity

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 47 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleOpacity(const TArray<GLTF::FTexture> & Texture,const GLTF::FMaterial & GLTFMaterial,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416335)

<a id="sym-416323"></a>

## GLTF::FMaterialFactoryImpl::HandleShadingModel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 48 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleShadingModel(const TArray<GLTF::FTexture> & Texture,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416336)

<a id="sym-416324"></a>

## GLTF::FMaterialFactoryImpl::HandleOcclusion

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 49 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleOcclusion(const TArray<GLTF::FTexture> & Texture,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416337)

<a id="sym-416325"></a>

## GLTF::FMaterialFactoryImpl::HandleEmissive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 50 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleEmissive(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416338)

<a id="sym-416326"></a>

## GLTF::FMaterialFactoryImpl::HandleNormal

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 51 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleNormal(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416339)

<a id="sym-416327"></a>

## GLTF::FMaterialFactoryImpl::HandleClearCoat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 52 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleClearCoat(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416340)

<a id="sym-416328"></a>

## GLTF::FMaterialFactoryImpl::HandleTransmission

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 53 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleTransmission(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416341)

<a id="sym-416329"></a>

## GLTF::FMaterialFactoryImpl::HandleSheen

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 54 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleSheen(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416342)

<a id="sym-416330"></a>

## GLTF::FMaterialFactoryImpl::HandleIOR

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 55 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleIOR(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416343)

<a id="sym-416331"></a>

## GLTF::FMaterialFactoryImpl::HandleSpecular

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 56 · prototype

```
void GLTF::FMaterialFactoryImpl::HandleSpecular(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

[Разбор связанной реализации](symbols-0417.md#sym-416344)

<a id="sym-416332"></a>

## GLTF::__anonc960ce230211::ConvertAlphaMode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 69 · function

```
EBlendMode GLTF::__anonc960ce230211::ConvertAlphaMode(FMaterial::EAlphaMode Mode)
```

AST · строки 69–82

```
71 Выбор ветви — switch (Mode)
73   Ветка FMaterial::EAlphaMode::Opaque
74     Возвращает EBlendMode::BLEND_Opaque
75   Ветка FMaterial::EAlphaMode::Blend
76     Возвращает EBlendMode::BLEND_Translucent
77   Ветка FMaterial::EAlphaMode::Mask
78     Возвращает EBlendMode::BLEND_Masked
79   Ветка default
80     Возвращает EBlendMode::BLEND_Opaque
```

<a id="sym-416333"></a>

## GLTF::__anonc960ce230211::FindExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 85 · function

```
ReturnClass * GLTF::__anonc960ce230211::FindExpression(const FString & Name,FMaterialElement & MaterialElement)
```

AST · строки 85–112

```
87 Объявляет — ReturnClass* Result = nullptr;
88 Цикл — for (int32 Index = 0; Index < MaterialElement.GetExpressionsCount(); ++Index)
90   Объявляет — FMaterialExpression* Expression = MaterialElement.GetExpression(Index);
92   Если (!Expression)
94     Переходит к следующей итерации — continue;
97   Если (Expression->GetType() != EMaterialExpressionType::ConstantColor && Expression->GetType() != EMaterialExpressionType::ConstantScalar && Expression->GetType() != EMaterialExpressionType::Texture)
99     Переходит к следующей итерации — continue;
101   Объявляет — FMaterialExpressionParameter* ExpressionParameter = static_cast<FMaterialExpressionParameter*>(Expression);
102   Если (ExpressionParameter->GetName() == Name)
104     Если (ensure(Expression->GetType() == (EMaterialExpressionType)ReturnClass::Type))
106       Записывает в Result значение static_cast<ReturnClass*>(ExpressionParameter)
108     Выходит из ближайшего цикла или switch — break;
111 Возвращает Result
```

<a id="sym-416334"></a>

## GLTF::FMaterialFactoryImpl::CreateMaterials

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 116 · function

```
const TArray<FMaterialElement * > & GLTF::FMaterialFactoryImpl::CreateMaterials(const GLTF::FAsset & Asset,UObject * ParentPackage,EObjectFlags Flags)
```

Границы Ctags · строки 116–165

```
118 Вызывает TextureFactory->CleanUp()
119 Вызывает Materials.Empty()
121 Если (!MaterialElementFactory)
123   Возвращает Materials
126 Вызывает Materials.Reserve(Asset.Materials.Num() + 1)
128 Вызывает Messages.Empty()
130 Объявляет — FPBRMapFactory MapFactory(*TextureFactory);
131 Вызывает MapFactory.SetParentPackage(ParentPackage, Flags)
133 Перебор — for (const GLTF::FMaterial& GLTFMaterial : Asset.Materials)
135   Если (!ensure(!GLTFMaterial.Name.IsEmpty()))
137     Переходит к следующей итерации — continue;
140   Объявляет — FMaterialElement* MaterialElement = MaterialElementFactory->CreateMaterial(*GLTFMaterial.Name, ParentPackage, Flags);
141   Вызывает MaterialElement->SetTwoSided(GLTFMaterial.bIsDoubleSided)
142   Вызывает MaterialElement->SetBlendMode(ConvertAlphaMode(GLTFMaterial.AlphaMode))
144   Записывает в MapFactory.CurrentMaterialElement значение MaterialElement
146   Вызывает HandleShadingModel(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
147   Вызывает HandleOpacity(Asset.Textures, GLTFMaterial, *MaterialElement)
148   Вызывает HandleClearCoat(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
149   Вызывает HandleTransmission(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
150   Вызывает HandleSheen(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
151   Вызывает HandleIOR(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
152   Вызывает HandleSpecular(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
155   Вызывает HandleOcclusion(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
156   Вызывает HandleEmissive(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
157   Вызывает HandleNormal(Asset.Textures, GLTFMaterial, MapFactory, *MaterialElement)
159   Вызывает MaterialElement->SetGLTFMaterialHash(GLTFMaterial.GetHash())
160   Вызывает MaterialElement->Finalize()
161   Вызывает Materials.Add(MaterialElement)
164 Возвращает Materials
```

<a id="sym-416335"></a>

## GLTF::FMaterialFactoryImpl::HandleOpacity

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 167 · function

```
void GLTF::FMaterialFactoryImpl::HandleOpacity(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FMaterialElement & MaterialElement)
```

AST · строки 167–235

```
169 Если (GLTFMaterial.IsOpaque() || GLTFMaterial.bHasTransmission)
171   Завершает вызов без значения
174 Объявляет — const TCHAR* GroupName = TEXT("Opacity");
176 Объявляет — FMaterialExpressionTexture* BaseColorMap = FindExpression<FMaterialExpressionTexture>(TEXT("BaseColor Map"), MaterialElement);
177 Выбор ветви — switch (GLTFMaterial.AlphaMode)
179   Ветка FMaterial::EAlphaMode::Mask
181     Объявляет — FMaterialExpressionColor* BaseColorFactor = FindExpression<FMaterialExpressionColor>(TEXT("BaseColor"), MaterialElement);
183     Объявляет — FMaterialExpressionGeneric* MultiplyExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
184     Вызывает MultiplyExpression->SetExpressionName(TEXT("Multiply"))
186     Вызывает BaseColorFactor->ConnectExpression(*MultiplyExpression->GetInput(1), (int)FPBRMapFactory::EChannel::Alpha)
187     Вызывает BaseColorMap->ConnectExpression(*MultiplyExpression->GetInput(0), (int)FPBRMapFactory::EChannel::Alpha)
189     Объявляет — FMaterialExpressionFunctionCall* CuttofExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionFunctionCall>();
190     Вызывает CuttofExpression->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/SmoothStep.SmoothStep"))
192     Объявляет — FMaterialExpressionScalar* ValueExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
193     Вызывает ValueExpression->SetName(TEXT("Alpha Cuttof"))
194     Вызывает ValueExpression->SetGroupName(GroupName)
195     Записывает в ValueExpression->GetScalar() значение GLTFMaterial.AlphaCutoff
197     Вызывает MultiplyExpression->ConnectExpression(*CuttofExpression->GetInput(0), 0)
198     Вызывает ValueExpression->ConnectExpression(*CuttofExpression->GetInput(1), 0)
199     Вызывает ValueExpression->ConnectExpression(*CuttofExpression->GetInput(2), 0)
201     Вызывает CuttofExpression->ConnectExpression(MaterialElement.GetOpacity(), 0)
202     Выходит из ближайшего цикла или switch — break;
204   Ветка FMaterial::EAlphaMode::Blend
206     Объявляет — FMaterialExpressionScalar* ValueExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
207     Вызывает ValueExpression->SetName(TEXT("IOR"))
208     Вызывает ValueExpression->SetGroupName(GroupName)
209     Записывает в ValueExpression->GetScalar() значение 1.f
210     Вызывает ValueExpression->ConnectExpression(MaterialElement.GetRefraction(), 0)
212     Объявляет — FMaterialExpressionColor* BaseColorFactor = FindExpression<FMaterialExpressionColor>(TEXT("BaseColor"), MaterialElement);
213     Если (BaseColorMap)
215       Объявляет — FMaterialExpressionGeneric* MultiplyExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
216       Вызывает MultiplyExpression->SetExpressionName(TEXT("Multiply"))
218       Вызывает BaseColorFactor->ConnectExpression(*MultiplyExpression->GetInput(1), (int)FPBRMapFactory::EChannel::Alpha)
219       Вызывает BaseColorMap->ConnectExpression(*MultiplyExpression->GetInput(0), (int)FPBRMapFactory::EChannel::Alpha)
220       Вызывает MultiplyExpression->ConnectExpression(MaterialElement.GetOpacity(), 0)
222     Иначе
224       Вызывает BaseColorFactor->ConnectExpression(MaterialElement.GetOpacity(), (int)FPBRMapFactory::EChannel::Alpha)
226     Выходит из ближайшего цикла или switch — break;
228   Ветка default
229     Если (!ensure(false))
231       Вызывает Messages.Emplace(EMessageSeverity::Warning, LOCTEXT("InvalidAlphaMode", "AlphaMode Opaque not supported for Opacity"))
233     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-416336"></a>

## GLTF::FMaterialFactoryImpl::HandleShadingModel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 237 · function

```
void GLTF::FMaterialFactoryImpl::HandleShadingModel(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 237–338

```
239 Записывает в MapFactory.GroupName значение TEXT("GGX")
241 Объявляет — FMaterialExpressionInput* BaseColorInput = &MaterialElement.GetBaseColor();
243 Если (GLTFMaterial.bIsUnlitShadingModel)
245   Записывает в BaseColorInput значение &MaterialElement.GetEmissiveColor()
246   Вызывает MaterialElement.SetShadingModel(EGLTFMaterialShadingModel::Unlit)
249 Объявляет — TArray<FPBRMapFactory::FMapChannel, TFixedAllocator<4>> Maps;
250 Если (GLTFMaterial.ShadingModel == FMaterial::EShadingModel::MetallicRoughness)
253   Записывает в MapFactory.GroupName значение TEXT("Base Color")
254   Вызывает MapFactory.CreateColorMap(GetTexture(GLTFMaterial.BaseColor, Textures), GLTFMaterial.BaseColor.TexCoord, GLTFMaterial.BaseColorFactor, TEXT("BaseColor"), nullptr, ETextureMode::Color, *BaseColorInput, GLTFMaterial.BaseColor.bHasTextureTransform ? &GLTFMaterial.BaseColor.TextureTransform : nullptr)
263   Если (!GLTFMaterial.bIsUnlitShadingModel)
266     Вызывает Maps.Emplace(GLTFMaterial.MetallicRoughness.MetallicFactor, TEXT("Metallic Factor"), FPBRMapFactory::EChannel::Blue, &MaterialElement.GetMetallic(), nullptr)
273     Вызывает Maps.Emplace(GLTFMaterial.MetallicRoughness.RoughnessFactor, TEXT("Roughness Factor"), FPBRMapFactory::EChannel::Green, &MaterialElement.GetRoughness(), nullptr)
279     Вызывает MapFactory.CreateMultiMap(GetTexture(GLTFMaterial.MetallicRoughness.Map, Textures), GLTFMaterial.MetallicRoughness.Map.TexCoord, TEXT("MetallicRoughness"), Maps.GetData(), Maps.Num(), ETextureMode::Grayscale, GLTFMaterial.MetallicRoughness.Map.bHasTextureTransform ? &GLTFMaterial.MetallicRoughness.Map.TextureTransform : nullptr)
288 Иначе
288   Если (GLTFMaterial.ShadingModel == FMaterial::EShadingModel::SpecularGlossiness)
291     Объявляет — FMaterialExpressionFunctionCall* SpecGlossToMetalRough = MaterialElement.AddMaterialExpression<FMaterialExpressionFunctionCall>();
292     Вызывает SpecGlossToMetalRough->SetFunctionPathName(TEXT("/InterchangeAssets/gltf/SpecGlossToMetalRoughness.SpecGlossToMetalRoughness"))
293     Вызывает SpecGlossToMetalRough->ConnectExpression(*BaseColorInput, 0)
295     Если (!GLTFMaterial.bIsUnlitShadingModel)
297       Вызывает SpecGlossToMetalRough->ConnectExpression(MaterialElement.GetMetallic(), 1)
299       Объявляет — FMaterialExpressionGeneric* GlossToRoughness = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
300       Вызывает GlossToRoughness->SetExpressionName(TEXT("OneMinus"))
301       Вызывает GlossToRoughness->ConnectExpression(MaterialElement.GetRoughness(), 0)
304       Записывает в MapFactory.GroupName значение TEXT("Diffuse Color")
305       Объявляет — FMaterialExpression* Diffuse = MapFactory.CreateColorMap(GetTexture(GLTFMaterial.BaseColor, Textures), GLTFMaterial.BaseColor.TexCoord, GLTFMaterial.BaseColorFactor, TEXT("Diffuse"), TEXT("Color"), ETextureMode::Color, *SpecGlossToMetalRough->GetInput(1), GLTFMaterial.BaseColor.bHasTextureTransform ? &GLTFMaterial.BaseColor.TextureTransform : nullptr);
315       Вызывает Maps.Emplace(GLTFMaterial.SpecularGlossiness.SpecularFactor, TEXT("Specular Factor"), FPBRMapFactory::EChannel::RGB, SpecGlossToMetalRough->GetInput(0), nullptr)
322       Вызывает Maps.Emplace(GLTFMaterial.SpecularGlossiness.GlossinessFactor, TEXT("Glossiness Factor"), FPBRMapFactory::EChannel::Alpha, GlossToRoughness->GetInput(0), nullptr)
329       Вызывает MapFactory.CreateMultiMap(GetTexture(GLTFMaterial.SpecularGlossiness.Map, Textures), GLTFMaterial.SpecularGlossiness.Map.TexCoord, TEXT("SpecularGlossiness"), Maps.GetData(), Maps.Num(), ETextureMode::Color, GLTFMaterial.SpecularGlossiness.Map.bHasTextureTransform ? &GLTFMaterial.SpecularGlossiness.Map.TextureTransform : nullptr)
```

<a id="sym-416337"></a>

## GLTF::FMaterialFactoryImpl::HandleOcclusion

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 340 · function

```
void GLTF::FMaterialFactoryImpl::HandleOcclusion(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 340–367

```
342 Записывает в MapFactory.GroupName значение TEXT("Occlusion")
344 Объявляет — FMaterialExpressionTexture* TexExpression = MapFactory.CreateTextureMap( GetTexture(GLTFMaterial.Occlusion, Textures), GLTFMaterial.Occlusion.TexCoord, TEXT("Occlusion"), ETextureMode::Grayscale, GLTFMaterial.Occlusion.bHasTextureTransform ? &GLTFMaterial.Occlusion.TextureTransform : nullptr);
348 Если (!TexExpression)
349   Завершает вызов без значения
351 Объявляет — FMaterialExpressionScalar* ConstantExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
352 Записывает в ConstantExpression->GetScalar() значение 1.f
354 Объявляет — FMaterialExpressionGeneric* LerpExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
355 Вызывает LerpExpression->SetExpressionName(TEXT("LinearInterpolate"))
357 Объявляет — FMaterialExpressionScalar* ValueExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
358 Вызывает ValueExpression->SetName(TEXT("Occlusion Strength"))
359 Вызывает ValueExpression->SetGroupName(*MapFactory.GroupName)
360 Записывает в ValueExpression->GetScalar() значение GLTFMaterial.OcclusionStrength
362 Вызывает ConstantExpression->ConnectExpression(*LerpExpression->GetInput(0), 0)
363 Вызывает TexExpression->ConnectExpression(*LerpExpression->GetInput(1), (int)FPBRMapFactory::EChannel::Red)
364 Вызывает ValueExpression->ConnectExpression(*LerpExpression->GetInput(2), 0)
366 Вызывает LerpExpression->ConnectExpression(MaterialElement.GetAmbientOcclusion(), 0)
```

<a id="sym-416338"></a>

## GLTF::FMaterialFactoryImpl::HandleEmissive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 369 · function

```
void GLTF::FMaterialFactoryImpl::HandleEmissive(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 369–385

```
371 Если (GLTFMaterial.Emissive.TextureIndex == INDEX_NONE || GLTFMaterial.EmissiveFactor.IsNearlyZero() || GLTFMaterial.bIsUnlitShadingModel)
373   Завершает вызов без значения
376 Записывает в MapFactory.GroupName значение TEXT("Emission")
377 Вызывает MapFactory.CreateColorMap(GetTexture(GLTFMaterial.Emissive, Textures), GLTFMaterial.Emissive.TexCoord, GLTFMaterial.EmissiveFactor, TEXT("Emissive"), TEXT("Color"), ETextureMode::Color, // emissive map is in sRGB space MaterialElement.GetEmissiveColor(), GLTFMaterial.Emissive.bHasTextureTransform ? &GLTFMaterial.Emissive.TextureTransform : nullptr)
```

<a id="sym-416339"></a>

## GLTF::FMaterialFactoryImpl::HandleNormal

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 387 · function

```
void GLTF::FMaterialFactoryImpl::HandleNormal(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 387–394

```
389 Записывает в MapFactory.GroupName значение TEXT("Normal")
390 Вызывает MapFactory.CreateNormalMap(GetTexture(GLTFMaterial.Normal, Textures), GLTFMaterial.Normal.TexCoord, GLTFMaterial.NormalScale, GLTFMaterial.Normal.bHasTextureTransform ? &GLTFMaterial.Normal.TextureTransform : nullptr)
```

<a id="sym-416340"></a>

## GLTF::FMaterialFactoryImpl::HandleClearCoat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 396 · function

```
void GLTF::FMaterialFactoryImpl::HandleClearCoat(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 396–479

```
398 Если (!GLTFMaterial.bHasClearCoat || GLTFMaterial.bIsUnlitShadingModel || FMath::IsNearlyEqual(GLTFMaterial.ClearCoat.ClearCoatFactor, 0.0f))
400   Завершает вызов без значения
403 Вызывает MaterialElement.SetShadingModel(EGLTFMaterialShadingModel::ClearCoat)
405 Объявляет — FMaterialExpressionScalar* ClearCoatFactor = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
406 Записывает в ClearCoatFactor->GetScalar() значение GLTFMaterial.ClearCoat.ClearCoatFactor
407 Вызывает ClearCoatFactor->SetName(TEXT("ClearCoatFactor"))
409 Объявляет — FMaterialExpressionScalar* ClearCoatRoughnessFactor = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
410 Записывает в ClearCoatRoughnessFactor->GetScalar() значение GLTFMaterial.ClearCoat.Roughness
411 Вызывает ClearCoatRoughnessFactor->SetName(TEXT("ClearCoatRoughnessFactor"))
413 Объявляет — FMaterialExpressionTexture* ClearCoatTexture = MapFactory.CreateTextureMap( GetTexture(GLTFMaterial.ClearCoat.ClearCoatMap, Textures), GLTFMaterial.ClearCoat.ClearCoatMap.TexCoord, TEXT("ClearCoat"), ETextureMode::Color, GLTFMaterial.ClearCoat.ClearCoatMap.bHasTextureTransform ? &GLTFMaterial.ClearCoat.ClearCoatMap.TextureTransform : nullptr);
420 Объявляет — FMaterialExpressionTexture* ClearCoatRoughnessTexture = MapFactory.CreateTextureMap( GetTexture(GLTFMaterial.ClearCoat.RoughnessMap, Textures), GLTFMaterial.ClearCoat.RoughnessMap.TexCoord, TEXT("ClearCoatRoughness"), ETextureMode::Color, GLTFMaterial.ClearCoat.RoughnessMap.bHasTextureTransform ? &GLTFMaterial.ClearCoat.RoughnessMap.TextureTransform : nullptr);
427 Объявляет — FMaterialExpression* ClearCoatExpr = ClearCoatFactor;
428 Если (ClearCoatTexture)
430   Объявляет — FMaterialExpressionGeneric* MultiplyExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
431   Вызывает MultiplyExpr->SetExpressionName(TEXT("Multiply"))
433   Вызывает ClearCoatFactor->ConnectExpression(*MultiplyExpr->GetInput(0), 0)
434   Вызывает ClearCoatTexture->ConnectExpression(*MultiplyExpr->GetInput(1), (int)FPBRMapFactory::EChannel::Red)
435   Записывает в ClearCoatExpr значение MultiplyExpr
438 Объявляет — FMaterialExpression* ClearCoatRougnessExpr = ClearCoatRoughnessFactor;
439 Если (ClearCoatRoughnessTexture)
441   Объявляет — FMaterialExpressionGeneric* MultiplyExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
442   Вызывает MultiplyExpr->SetExpressionName(TEXT("Multiply"))
444   Вызывает ClearCoatRoughnessFactor->ConnectExpression(*MultiplyExpr->GetInput(0), 0)
445   Вызывает ClearCoatRoughnessTexture->ConnectExpression(*MultiplyExpr->GetInput(1), (int)FPBRMapFactory::EChannel::Green)
446   Записывает в ClearCoatRougnessExpr значение MultiplyExpr
449 Вызывает ClearCoatExpr->ConnectExpression(MaterialElement.GetClearCoat(), 0)
450 Вызывает ClearCoatRougnessExpr->ConnectExpression(MaterialElement.GetClearCoatRoughness(), 0)
452 Объявляет — FMaterialExpressionTexture* ClearCoatNormalTexture = MapFactory.CreateTextureMap( GetTexture(GLTFMaterial.ClearCoat.NormalMap, Textures), GLTFMaterial.ClearCoat.NormalMap.TexCoord, TEXT("ClearCoatNormal"), ETextureMode::Normal, GLTFMaterial.ClearCoat.NormalMap.bHasTextureTransform ? &GLTFMaterial.ClearCoat.NormalMap.TextureTransform : nullptr);
459 Если (ClearCoatNormalTexture)
461   Объявляет — FMaterialExpressionScalar* UVScale = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
462   Записывает в UVScale->GetScalar() значение GLTFMaterial.ClearCoat.NormalMapUVScale
463   Вызывает UVScale->SetName(TEXT("NormalMapUVScale"))
465   Объявляет — FMaterialExpressionGeneric* Mult = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
466   Вызывает Mult->SetExpressionName(TEXT("Multiply"))
468   Объявляет — FMaterialExpressionTextureCoordinate* TexCoord = MaterialElement.AddMaterialExpression<FMaterialExpressionTextureCoordinate>();
469   Вызывает TexCoord->SetCoordinateIndex(GLTFMaterial.ClearCoat.NormalMap.TexCoord)
471   Объявляет — FMaterialExpressionGeneric* ClearCoatNormalCustomOutput = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
472   Вызывает ClearCoatNormalCustomOutput->SetExpressionName(TEXT("ClearCoatNormalCustomOutput"))
474   Вызывает UVScale->ConnectExpression(*Mult->GetInput(0), 0)
475   Вызывает TexCoord->ConnectExpression(*Mult->GetInput(1), 0)
476   Вызывает Mult->ConnectExpression(*ClearCoatNormalTexture->GetInput(0), 0)
477   Вызывает ClearCoatNormalTexture->ConnectExpression(*ClearCoatNormalCustomOutput->GetInput(0), 0)
```

<a id="sym-416341"></a>

## GLTF::FMaterialFactoryImpl::HandleTransmission

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 481 · function

```
void GLTF::FMaterialFactoryImpl::HandleTransmission(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 481–691

```
483 Если (!GLTFMaterial.bHasTransmission)
485   Завершает вызов без значения
488 Вызывает MaterialElement.SetBlendMode(ConvertAlphaMode(GLTF::FMaterial::EAlphaMode::Blend))
489 Вызывает MaterialElement.SetShadingModel(GLTF::EGLTFMaterialShadingModel::ThinTranslucent)
490 Вызывает MaterialElement.SetTranslucencyLightingMode(ETranslucencyLightingMode::TLM_SurfacePerPixelLighting)
491 Вызывает MaterialElement.SetTwoSided(GLTFMaterial.bIsDoubleSided)
493 Объявляет — FMaterialExpressionGeneric* ThinTranslucentOutput = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
494 Вызывает ThinTranslucentOutput->SetExpressionName(TEXT("ThinTranslucentMaterialOutput"))
496 Объявляет — FMaterialExpressionScalar* TransmissionFactorExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
497 Записывает в TransmissionFactorExpr->GetScalar() значение GLTFMaterial.Transmission.TransmissionFactor
498 Вызывает TransmissionFactorExpr->SetName(TEXT("TransmissionFactor"))
500 Объявляет — FMaterialExpressionTexture* TransmissionTexture = MapFactory.CreateTextureMap( GetTexture(GLTFMaterial.Transmission.TransmissionMap, Textures), GLTFMaterial.Transmission.TransmissionMap.TexCoord, TEXT("Transmission"), ETextureMode::Color, GLTFMaterial.Transmission.TransmissionMap.bHasTextureTransform ? &GLTFMaterial.Transmission.TransmissionMap.TextureTransform : nullptr);
507 Объявляет — FMaterialExpression* MetallicFactor = MaterialElement.GetMetallic().GetExpression();
508 Объявляет — FMaterialExpression* RoughnessFactor = MaterialElement.GetRoughness().GetExpression();
510 Объявляет — FMaterialExpression* MetallicExpr = nullptr;
511 Объявляет — FMaterialExpression* RoughnessExpr = nullptr;
513 Объявляет — FMaterialExpressionTexture* MetallicRoughnessTexture = FindExpression<FMaterialExpressionTexture>(TEXT("MetallicRoughness"), MaterialElement);
515 Если (MetallicRoughnessTexture)
517   Объявляет — FMaterialExpressionGeneric* MultMetallic = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
518   Вызывает MultMetallic->SetExpressionName(TEXT("Multiply"))
519   Объявляет — FMaterialExpressionGeneric* MultRoughness = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
520   Вызывает MultRoughness->SetExpressionName(TEXT("Multiply"))
522   Вызывает MetallicRoughnessTexture->ConnectExpression(*MultMetallic->GetInput(0), (int)FPBRMapFactory::EChannel::Blue)
523   Вызывает MetallicFactor->ConnectExpression(*MultMetallic->GetInput(1), 0)
525   Вызывает MetallicRoughnessTexture->ConnectExpression(*MultRoughness->GetInput(0), (int)FPBRMapFactory::EChannel::Green)
526   Вызывает RoughnessFactor->ConnectExpression(*MultMetallic->GetInput(1), 0)
528   Записывает в MetallicExpr значение MultMetallic
529   Записывает в RoughnessExpr значение MultRoughness
531 Иначе
533   Записывает в MetallicExpr значение MetallicFactor
534   Записывает в RoughnessExpr значение RoughnessFactor
537 Объявляет — FMaterialExpressionTexture* BaseColorMap = FindExpression<FMaterialExpressionTexture>(TEXT("BaseColor Map"), MaterialElement);
539 Если (GLTFMaterial.AlphaMode == FMaterial::EAlphaMode::Mask)
543   Объявляет — FMaterialExpressionColor* BaseColorFactor = FindExpression<FMaterialExpressionColor>(TEXT("BaseColor"), MaterialElement);
545   Объявляет — FMaterialExpression* BaseColor1 = nullptr;
546   Объявляет — FMaterialExpression* BaseColor2 = nullptr;
548   Если (BaseColorMap)
550     Записывает в BaseColor1 значение BaseColorMap
552   Иначе
554     Объявляет — FMaterialExpressionColor* DefaultColor = MaterialElement.AddMaterialExpression<FMaterialExpressionColor>();
555     Записывает в DefaultColor->GetColor() значение FLinearColor::White
556     Записывает в BaseColor1 значение DefaultColor
559   Если (BaseColorFactor)
561     Записывает в BaseColor2 значение BaseColorFactor
563   Иначе
565     Объявляет — FMaterialExpressionColor* DefaultColor = MaterialElement.AddMaterialExpression<FMaterialExpressionColor>();
566     Записывает в DefaultColor->GetColor() значение FLinearColor::White
567     Записывает в BaseColor2 значение DefaultColor
570   Объявляет — FMaterialExpressionGeneric* Mult1 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
571   Вызывает Mult1->SetExpressionName(TEXT("Multiply"))
573   Вызывает BaseColor1->ConnectExpression(*Mult1->GetInput(0), 0)
574   Вызывает BaseColor2->ConnectExpression(*Mult1->GetInput(1), 0)
576   Объявляет — FMaterialExpressionGeneric* Step1 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
577   Вызывает Step1->SetExpressionName(TEXT("Step"))
578   Вызывает Step1->SetFloatProperty(TEXT("ConstX"), 0.333f)
580   Объявляет — FMaterialExpressionGeneric* OneMinus1 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
581   Вызывает OneMinus1->SetExpressionName(TEXT("OneMinus"))
583   Вызывает BaseColor1->ConnectExpression(*Step1->GetInput(0), (int)FPBRMapFactory::EChannel::Alpha)
584   Вызывает Step1->ConnectExpression(*OneMinus1->GetInput(0), 0)
585   Вызывает Step1->ConnectExpression(MaterialElement.GetSpecular(), 0)
587   Объявляет — FMaterialExpressionGeneric* OpacityMult = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
588   Вызывает OpacityMult->SetExpressionName(TEXT("Multiply"))
590   Вызывает OneMinus1->ConnectExpression(*OpacityMult->GetInput(0), 0)
591   Вызывает OneMinus1->ConnectExpression(MaterialElement.GetSpecular(), 0)
593   Вызывает OpacityMult->ConnectExpression(MaterialElement.GetOpacity(), 0)
595   Объявляет — FMaterialExpressionGeneric* Max1 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
596   Вызывает Max1->SetExpressionName(TEXT("Max"))
598   Объявляет — FMaterialExpressionGeneric* Max2 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
599   Вызывает Max2->SetExpressionName(TEXT("Max"))
601   Вызывает MetallicExpr->ConnectExpression(*Max1->GetInput(0), 0)
602   Вызывает RoughnessExpr->ConnectExpression(*Max1->GetInput(1), 0)
604   Вызывает Max1->ConnectExpression(*Max2->GetInput(1), 0)
605   Вызывает Max2->ConnectExpression(*OpacityMult->GetInput(1), 0)
607   Объявляет — FMaterialExpression* TransmissionExpr = nullptr;
609   Если (TransmissionTexture)
611     Объявляет — FMaterialExpressionGeneric* MultTransm = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
612     Вызывает MultTransm->SetExpressionName(TEXT("Multiply"))
614     Вызывает TransmissionTexture->ConnectExpression(*MultTransm->GetInput(0), (int)FPBRMapFactory::EChannel::Red)
615     Вызывает TransmissionFactorExpr->ConnectExpression(*MultTransm->GetInput(1), 0)
617     Записывает в TransmissionExpr значение MultTransm
619   Иначе
621     Записывает в TransmissionExpr значение TransmissionFactorExpr
625   Объявляет — FMaterialExpressionGeneric* Mult2 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
626   Вызывает Mult2->SetExpressionName(TEXT("Multiply"))
628   Объявляет — FMaterialExpressionGeneric* OneMinus2 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
629   Вызывает OneMinus2->SetExpressionName(TEXT("OneMinus"))
631   Объявляет — FMaterialExpressionGeneric* LerpThinTransl = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
632   Вызывает LerpThinTransl->SetExpressionName(TEXT("LinearInterpolate"))
634   Вызывает TransmissionExpr->ConnectExpression(*Mult2->GetInput(0), 0)
635   Вызывает TransmissionExpr->ConnectExpression(*OneMinus2->GetInput(0), 0)
636   Вызывает Mult1->ConnectExpression(*Mult2->GetInput(1), 0)
638   Вызывает Mult2->ConnectExpression(*LerpThinTransl->GetInput(0), 0)
639   Вызывает Step1->ConnectExpression(*LerpThinTransl->GetInput(2), 0)
641   Вызывает OneMinus2->ConnectExpression(*Max2->GetInput(0), 0)
643   Вызывает LerpThinTransl->ConnectExpression(*ThinTranslucentOutput->GetInput(0), 0)
645   Вызывает Mult1->ConnectExpression(MaterialElement.GetBaseColor(), 0)
647 Иначе
649   Объявляет — FMaterialExpressionGeneric* BaseColorMult = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
650   Вызывает BaseColorMult->SetExpressionName(TEXT("Multiply"))
652   Вызывает BaseColorMult->ConnectExpression(*ThinTranslucentOutput->GetInput(0), 0)
654   Объявляет — FMaterialExpressionGeneric* OneMinus = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
655   Вызывает OneMinus->SetExpressionName(TEXT("OneMinus"))
657   Объявляет — FMaterialExpressionGeneric* Max1 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
658   Вызывает Max1->SetExpressionName(TEXT("Max"))
660   Объявляет — FMaterialExpressionGeneric* Max2 = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
661   Вызывает Max2->SetExpressionName(TEXT("Max"))
663   Вызывает MetallicExpr->ConnectExpression(*Max1->GetInput(0), 0)
664   Вызывает RoughnessExpr->ConnectExpression(*Max1->GetInput(1), 0)
665   Вызывает OneMinus->ConnectExpression(*Max2->GetInput(0), 0)
666   Вызывает Max1->ConnectExpression(*Max2->GetInput(1), 0)
668   Объявляет — FMaterialExpression* BaseColorExpr = MaterialElement.GetBaseColor().GetExpression();
669   Если (BaseColorExpr)
671     Вызывает BaseColorExpr->ConnectExpression(*BaseColorMult->GetInput(0), MaterialElement.GetBaseColor().GetOutputIndex())
674   Если (TransmissionTexture)
676     Объявляет — FMaterialExpressionGeneric* TransmissionMult = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
677     Вызывает TransmissionMult->SetExpressionName(TEXT("Multiply"))
678     Вызывает TransmissionFactorExpr->ConnectExpression(*TransmissionMult->GetInput(0), 0)
679     Вызывает TransmissionTexture->ConnectExpression(*TransmissionMult->GetInput(1), (int)FPBRMapFactory::EChannel::Red)
680     Вызывает TransmissionMult->ConnectExpression(*BaseColorMult->GetInput(1), 0)
681     Вызывает TransmissionMult->ConnectExpression(*OneMinus->GetInput(0), 0)
683   Иначе
685     Вызывает TransmissionFactorExpr->ConnectExpression(*BaseColorMult->GetInput(1), 0)
686     Вызывает TransmissionFactorExpr->ConnectExpression(*OneMinus->GetInput(0), 0)
689   Вызывает Max2->ConnectExpression(MaterialElement.GetOpacity(), 0)
```

<a id="sym-416342"></a>

## GLTF::FMaterialFactoryImpl::HandleSheen

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 693 · function

```
void GLTF::FMaterialFactoryImpl::HandleSheen(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 693–728

```
695 Если (!GLTFMaterial.bHasSheen || GLTFMaterial.bIsUnlitShadingModel)
697   Завершает вызов без значения
700 Объявляет — FMaterialExpressionFunctionCall* FuzzyShadingCall = MaterialElement.AddMaterialExpression<FMaterialExpressionFunctionCall>();
701 Вызывает FuzzyShadingCall->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions01/Shading/FuzzyShading.FuzzyShading"))
703 Объявляет — FMaterialExpressionColor* Fuzzyness = MaterialElement.AddMaterialExpression<FMaterialExpressionColor>();
704 Вызывает Fuzzyness->SetName(TEXT("Fuzzyness"))
705 Записывает в Fuzzyness->GetColor() значение FLinearColor(0.9f, 0.8f, 2.0f, 1.0f)
706 Вызывает Fuzzyness->ConnectExpression(*FuzzyShadingCall->GetInput(2), (int)FPBRMapFactory::EChannel::Red)
707 Вызывает Fuzzyness->ConnectExpression(*FuzzyShadingCall->GetInput(4), (int)FPBRMapFactory::EChannel::Green)
708 Вызывает Fuzzyness->ConnectExpression(*FuzzyShadingCall->GetInput(3), (int)FPBRMapFactory::EChannel::Blue)
710 Если (FMaterialExpression* BaseColorExpr = MaterialElement.GetBaseColor().GetExpression())
712   Вызывает BaseColorExpr->ConnectExpression(*FuzzyShadingCall->GetInput(0), MaterialElement.GetBaseColor().GetOutputIndex())
714   Объявляет — FMaterialExpressionGeneric* LerpExpression = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
715   Вызывает LerpExpression->SetExpressionName(TEXT("LinearInterpolate"))
717   Вызывает FuzzyShadingCall->ConnectExpression(*LerpExpression->GetInput(0), 0)
718   Вызывает BaseColorExpr->ConnectExpression(*LerpExpression->GetInput(1), MaterialElement.GetBaseColor().GetOutputIndex())
719   Вызывает Fuzzyness->ConnectExpression(*LerpExpression->GetInput(2), (int)FPBRMapFactory::EChannel::Alpha)
721   Вызывает LerpExpression->ConnectExpression(MaterialElement.GetBaseColor(), 0)
724 Если (FMaterialExpression* NormalExpr = MaterialElement.GetNormal().GetExpression())
726   Вызывает NormalExpr->ConnectExpression(*FuzzyShadingCall->GetInput(1), MaterialElement.GetNormal().GetOutputIndex())
```

<a id="sym-416343"></a>

## GLTF::FMaterialFactoryImpl::HandleIOR

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 730 · function

```
void GLTF::FMaterialFactoryImpl::HandleIOR(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 730–763

```
732 Если (!GLTFMaterial.bHasIOR || GLTFMaterial.ShadingModel == FMaterial::EShadingModel::SpecularGlossiness || GLTFMaterial.bIsUnlitShadingModel)
735   Завершает вызов без значения
738 Если (!GLTFMaterial.bHasTransmission)
740   Вызывает MaterialElement.SetBlendMode(ConvertAlphaMode(GLTF::FMaterial::EAlphaMode::Blend))
741   Вызывает MaterialElement.SetTranslucencyLightingMode(ETranslucencyLightingMode::TLM_Surface)
742   Вызывает MaterialElement.SetTwoSided(GLTFMaterial.bIsDoubleSided)
745 Объявляет — FMaterialExpressionGeneric* LerpExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
746 Вызывает LerpExpr->SetExpressionName(TEXT("LinearInterpolate"))
748 Объявляет — FMaterialExpressionScalar* ConstExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
749 Записывает в ConstExpr->GetScalar() значение 1.f
751 Объявляет — FMaterialExpressionScalar* IORExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
752 Вызывает IORExpr->SetName(TEXT("IOR"))
753 Записывает в IORExpr->GetScalar() значение GLTFMaterial.IOR
755 Объявляет — FMaterialExpressionGeneric* FresnelExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
756 Вызывает FresnelExpr->SetExpressionName(TEXT("Fresnel"))
758 Вызывает ConstExpr->ConnectExpression(*LerpExpr->GetInput(0), 0)
759 Вызывает IORExpr->ConnectExpression(*LerpExpr->GetInput(1), 0)
760 Вызывает FresnelExpr->ConnectExpression(*LerpExpr->GetInput(2), 0)
762 Вызывает LerpExpr->ConnectExpression(MaterialElement.GetRefraction(), 0)
```

<a id="sym-416344"></a>

## GLTF::FMaterialFactoryImpl::HandleSpecular

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 765 · function

```
void GLTF::FMaterialFactoryImpl::HandleSpecular(const TArray<GLTF::FTexture> & Textures,const GLTF::FMaterial & GLTFMaterial,FPBRMapFactory & MapFactory,FMaterialElement & MaterialElement)
```

AST · строки 765–795

```
767 Если (!GLTFMaterial.bHasSpecular || GLTFMaterial.ShadingModel == FMaterial::EShadingModel::SpecularGlossiness || GLTFMaterial.bIsUnlitShadingModel)
770   Завершает вызов без значения
773 Объявляет — FMaterialExpressionScalar* SpecularFactorExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionScalar>();
774 Вызывает SpecularFactorExpr->SetName(TEXT("SpecularFactor"))
775 Записывает в SpecularFactorExpr->GetScalar() значение GLTFMaterial.Specular.SpecularFactor
777 Объявляет — FMaterialExpressionTexture* SpecularTextureExpr = MapFactory.CreateTextureMap( GetTexture(GLTFMaterial.Specular.SpecularMap, Textures), GLTFMaterial.Specular.SpecularMap.TexCoord, TEXT("SpecularMap"), ETextureMode::Color, GLTFMaterial.Specular.SpecularMap.bHasTextureTransform ? &GLTFMaterial.Specular.SpecularMap.TextureTransform : nullptr);
781 Объявляет — FMaterialExpression* SpecularExpr = SpecularFactorExpr;
783 Если (SpecularTextureExpr)
785   Объявляет — FMaterialExpressionGeneric* MultiplyExpr = MaterialElement.AddMaterialExpression<FMaterialExpressionGeneric>();
786   Вызывает MultiplyExpr->SetExpressionName(TEXT("Multiply"))
788   Вызывает SpecularFactorExpr->ConnectExpression(*MultiplyExpr->GetInput(0), 0)
789   Вызывает SpecularTextureExpr->ConnectExpression(*MultiplyExpr->GetInput(1), (int)FPBRMapFactory::EChannel::Alpha)
791   Записывает в SpecularExpr значение MultiplyExpr
794 Вызывает SpecularExpr->ConnectExpression(MaterialElement.GetSpecular(), 0)
```

<a id="sym-416345"></a>

## GLTF::FMaterialFactory::FMaterialFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 797 · function

```
GLTF::FMaterialFactory::FMaterialFactory(IMaterialElementFactory * MaterialElementFactory,ITextureFactory * TextureFactory)
```

AST · строки 797–800

```
798 Инициализирует — : Impl(new FMaterialFactoryImpl(MaterialElementFactory, TextureFactory))
799 Пустое тело функции.
```

<a id="sym-416346"></a>

## GLTF::FMaterialFactory::~FMaterialFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 802 · function

```
GLTF::FMaterialFactory::~FMaterialFactory()
```

AST · строки 802–802

```
802 Пустое тело функции.
```

<a id="sym-416347"></a>

## GLTF::FMaterialFactory::CreateMaterials

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 804 · function

```
const TArray<FMaterialElement * > & GLTF::FMaterialFactory::CreateMaterials(const GLTF::FAsset & Asset,UObject * ParentPackage,EObjectFlags Flags)
```

Возвращает результат Impl->CreateMaterials с аргументами Asset, ParentPackage, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 804–807

```
806 Возвращает Impl->CreateMaterials(Asset, ParentPackage, Flags)
```

<a id="sym-416348"></a>

## GLTF::FMaterialFactory::GetLogMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 809 · function

```
const TArray<FLogMessage> & GLTF::FMaterialFactory::GetLogMessages() const
```

Возвращает результат Impl->GetLogMessages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 809–812

```
811 Возвращает Impl->GetLogMessages()
```

<a id="sym-416349"></a>

## GLTF::FMaterialFactory::GetMaterials

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 814 · function

```
const TArray<FMaterialElement * > & GLTF::FMaterialFactory::GetMaterials() const
```

Границы Ctags · строки 814–817

```
816 Возвращает Impl->Materials
```

<a id="sym-416350"></a>

## GLTF::FMaterialFactory::GetMaterialElementFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 819 · function

```
IMaterialElementFactory & GLTF::FMaterialFactory::GetMaterialElementFactory()
```

Границы Ctags · строки 819–822

```
821 Возвращает *Impl->MaterialElementFactory
```

<a id="sym-416351"></a>

## GLTF::FMaterialFactory::GetTextureFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 824 · function

```
ITextureFactory & GLTF::FMaterialFactory::GetTextureFactory()
```

Границы Ctags · строки 824–827

```
826 Возвращает *Impl->TextureFactory
```

<a id="sym-416352"></a>

## GLTF::FMaterialFactory::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMaterialFactory.cpp, строка 829 · function

```
void GLTF::FMaterialFactory::CleanUp()
```

AST · строки 829–836

```
831 Перебор — for (FMaterialElement* MaterialElement : Impl->Materials)
833   Операция — delete MaterialElement
835 Вызывает Impl->Materials.Empty()
```

<a id="sym-416353"></a>

## GLTF::FMeshFactoryImpl::FMeshFactoryImpl

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 17 · prototype

```
GLTF::FMeshFactoryImpl::FMeshFactoryImpl()
```

[Разбор связанной реализации](symbols-0417.md#sym-416370)

<a id="sym-416354"></a>

## GLTF::FMeshFactoryImpl::FillMeshDescription

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 19 · prototype

```
void GLTF::FMeshFactoryImpl::FillMeshDescription(const GLTF::FMesh & Mesh,const FTransform & MeshGlobalTransform,FMeshDescription * MeshDescription,const TArray<float> & MorphTargetWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-416355"></a>

## GLTF::FMeshFactoryImpl::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 21 · prototype

```
void GLTF::FMeshFactoryImpl::CleanUp()
```

[Разбор связанной реализации](symbols-0417.md#sym-416378)

<a id="sym-416356"></a>

## GLTF::FMeshFactoryImpl::ImportPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 25 · prototype

```
bool GLTF::FMeshFactoryImpl::ImportPrimitive(const GLTF::FPrimitive & Primitive,const FString & MeshName,int32 PrimitiveIndex,int32 NumUVs,bool bMeshHasTagents,bool bMeshHasColors,const TVertexInstanceAttributesRef<FVector3f> & VertexInstanceNormals,const TVertexInstanceAttributesRef<FVector3f> & VertexInstanceTangents,const TVertexInstanceAttributesRef<float> & VertexInstanceBinormalSigns,const TVertexInstanceAttributesRef<FVector2f> & VertexInstanceUVs,const TVertexInstanceAttributesRef<FVector4f> & VertexInstanceColors,const TEdgeAttributesRef<bool> & EdgeHardnesses,TPolygonAttributesRef<FName> & PolygonObjectNames,const FTransform & MeshGlobalTransform,FMeshDescription * MeshDescription,const TArray<float> & MorphTargetWeights)
```

[Разбор связанной реализации](symbols-0417.md#sym-416375)

<a id="sym-416357"></a>

## GLTF::FMeshFactoryImpl::GetVector4dBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 42 · function

```
TArray<FVector4f> & GLTF::FMeshFactoryImpl::GetVector4dBuffer(int32 Index)
```

Границы Ctags · строки 42–48

```
44 Вызывает check(Index < (sizeof(Vector4dBuffers) / sizeof(Vector4dBuffers[0])))
45 Объявляет — uint32 ReserveSize = Vector4dBuffers[Index].Num() + Vector4dBuffers[Index].GetSlack();
46 Вызывает Vector4dBuffers[Index].Empty(ReserveSize)
47 Возвращает Vector4dBuffers[Index]
```

<a id="sym-416358"></a>

## GLTF::FMeshFactoryImpl::GetVectorBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 50 · function

```
TArray<FVector3f> & GLTF::FMeshFactoryImpl::GetVectorBuffer(int32 Index)
```

Границы Ctags · строки 50–56

```
52 Вызывает check(Index < (sizeof(VectorBuffers) / sizeof(VectorBuffers[0])))
53 Объявляет — uint32 ReserveSize = VectorBuffers[Index].Num() + VectorBuffers[Index].GetSlack();
54 Вызывает VectorBuffers[Index].Empty(ReserveSize)
55 Возвращает VectorBuffers[Index]
```

<a id="sym-416359"></a>

## GLTF::FMeshFactoryImpl::GetVector2dBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 58 · function

```
TArray<FVector2f> & GLTF::FMeshFactoryImpl::GetVector2dBuffer(int32 Index)
```

Границы Ctags · строки 58–64

```
60 Вызывает check(Index < (sizeof(Vector2dBuffers) / sizeof(Vector2dBuffers[0])))
61 Объявляет — uint32 ReserveSize = Vector2dBuffers[Index].Num() + Vector2dBuffers[Index].GetSlack();
62 Вызывает Vector2dBuffers[Index].Empty(ReserveSize)
63 Возвращает Vector2dBuffers[Index]
```

<a id="sym-416360"></a>

## GLTF::FMeshFactoryImpl::GetIntBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 66 · function

```
TArray<uint32> & GLTF::FMeshFactoryImpl::GetIntBuffer()
```

Границы Ctags · строки 66–71

```
68 Объявляет — uint32 ReserveSize = IntBuffer.Num() + IntBuffer.GetSlack();
69 Вызывает IntBuffer.Empty(ReserveSize)
70 Возвращает IntBuffer
```

<a id="sym-416361"></a>

## GLTF::FMeshFactoryImpl::UpdateVector3fFromMorphTargets

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 80 · prototype

```
void GLTF::FMeshFactoryImpl::UpdateVector3fFromMorphTargets(TArray<FVector3f> & AttrbiuteValues,const FPrimitive & Primitive,const TArray<float> & MorphTargetWeights,const Vector3fMorphTargetAttributes & AttributeToProcess)
```

[Разбор связанной реализации](symbols-0417.md#sym-416371)

<a id="sym-416362"></a>

## GLTF::FMeshFactoryImpl::UpdateVector4dFromMorphTargets

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 87 · prototype

```
void GLTF::FMeshFactoryImpl::UpdateVector4dFromMorphTargets(TArray<FVector4f> & AttrbiuteValues,const FPrimitive & Primitive,const TArray<float> & MorphTargetWeights,const Vector4dMorphTargetAttributes & AttributeToProcess)
```

[Разбор связанной реализации](symbols-0417.md#sym-416372)

<a id="sym-416363"></a>

## GLTF::FMeshFactoryImpl::UpdateTexCoordsFromMorphTargets

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 89 · prototype

```
void GLTF::FMeshFactoryImpl::UpdateTexCoordsFromMorphTargets(TArray<FVector2f> & AttrbiuteValues,const FPrimitive & Primitive,const TArray<float> & MorphTargetWeights,int32 Index)
```

[Разбор связанной реализации](symbols-0417.md#sym-416373)

<a id="sym-416364"></a>

## GLTF::FMeshFactoryImpl::ReIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 92 · prototype

```
void GLTF::FMeshFactoryImpl::ReIndex(const TArray<T> & Source,const TArray<uint32> & Indices,TArray<T> & Dst,const FString & AttributeName,const FString & MeshName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416366)

<a id="sym-416365"></a>

## GLTF::FMeshFactoryImpl::GenerateFlatNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 94 · prototype

```
void GLTF::FMeshFactoryImpl::GenerateFlatNormals(const TArray<FVector3f> & Positions,const TArray<uint32> & Indices,TArray<FVector3f> & Normals,const FString & MeshName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416367)

<a id="sym-416366"></a>

## GLTF::FMeshFactoryImpl::ReIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 130 · function

```
void GLTF::FMeshFactoryImpl::ReIndex(const TArray<T> & Source,const TArray<uint32> & Indices,TArray<T> & Dst,const FString & AttributeName,const FString & MeshName)
```

AST · строки 130–162

```
132 Если (!ensure(&Source != &Dst))
134   Завершает вызов без значения
137 Объявляет — uint32 NumOfSource = Source.Num();
138 Если (NumOfSource == 0)
140   Завершает вызов без значения
143 Вызывает Dst.Reserve(Indices.Num())
145 Объявляет — bool bHasOOBIndex = false;
146 Перебор — for (uint32 Index : Indices)
148   Если (Index >= NumOfSource)
150     Записывает в bHasOOBIndex значение true
151     Записывает в Index значение NumOfSource - 1
154   Вызывает Dst.Add(Source[Index])
157 Если (bHasOOBIndex)
159   Объявляет — FString WarningMsg = TEXT("Out of Bounds indices found in ") + AttributeName + TEXT(" for: '") + MeshName + TEXT("'. Clamping given indices.");
160   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::FromString(WarningMsg))
```

<a id="sym-416367"></a>

## GLTF::FMeshFactoryImpl::GenerateFlatNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 164 · function

```
void GLTF::FMeshFactoryImpl::GenerateFlatNormals(const TArray<FVector3f> & Positions,const TArray<uint32> & Indices,TArray<FVector3f> & Normals,const FString & MeshName)
```

AST · строки 164–220

```
166 Вызывает Normals.Empty()
168 Объявляет — uint32 N = Indices.Num();
169 Если (!ensure(N % 3 == 0))
171   Обновляет N операцией -= с N % 3
173 Вызывает Normals.AddDefaulted(N)
175 Объявляет — uint32 NumOfPositions = Positions.Num();
177 Если (NumOfPositions == 0)
179   Завершает вызов без значения
182 Объявляет — bool bHasOOBIndex = false;
183 Объявляет — auto ValidateIndex = [&NumOfPositions, &bHasOOBIndex](uint32& Index) { if (Index >= NumOfPositions) { bHasOOBIndex = true; Index = NumOfPositions - 1; } };
192 Цикл — for (uint32 i = 0; i < N; i += 3)
194   Объявляет — uint32 AIndex = Indices[i];
195   Объявляет — uint32 BIndex = Indices[i + 1];
196   Объявляет — uint32 CIndex = Indices[i + 2];
198   Вызывает ValidateIndex(AIndex)
199   Вызывает ValidateIndex(BIndex)
200   Вызывает ValidateIndex(CIndex)
202   Объявляет — const FVector3f& A = Positions[AIndex];
203   Объявляет — const FVector3f& B = Positions[BIndex];
204   Объявляет — const FVector3f& C = Positions[CIndex];
208   Объявляет — const FVector3f Normal = FVector3f::CrossProduct(C - A, B - A).GetSafeNormal();
210   Записывает в Normals[i] значение Normal
211   Записывает в Normals[i + 1] значение Normal
212   Записывает в Normals[i + 2] значение Normal
215 Если (bHasOOBIndex)
217   Объявляет — FString WarningMsg = TEXT("Out of Bounds indices found while generating Flat Normals for: '") + MeshName + TEXT("'. Clamping given indices.");
218   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::FromString(WarningMsg))
```

<a id="sym-416368"></a>

## GLTF::FMeshFactoryImpl::GenerateFlatNormals::__anondc4018810202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 184 · function

```
GLTF::FMeshFactoryImpl::GenerateFlatNormals::__anondc4018810202(uint32& Index)
```

Лямбда AST · строки 184–190

```
183 Захват лямбды — [&NumOfPositions, &bHasOOBIndex]
185 Если (Index >= NumOfPositions)
187   Записывает в bHasOOBIndex значение true
188   Записывает в Index значение NumOfPositions - 1
```

<a id="sym-416369"></a>

## GLTF::__anondc4018810311::GetNumUVs

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 224 · function

```
int32 GLTF::__anondc4018810311::GetNumUVs(const GLTF::FMesh & Mesh)
```

AST · строки 224–239

```
226 Объявляет — int32 NumUVs = 0;
227 Цикл — for (int32 UVIndex = 0; UVIndex < MAX_MESH_TEXTURE_COORDS_MD; ++UVIndex)
229   Если (Mesh.HasTexCoords(UVIndex))
231     Операция — NumUVs++
233   Иначе
235     Выходит из ближайшего цикла или switch — break;
238 Возвращает NumUVs
```

<a id="sym-416370"></a>

## GLTF::FMeshFactoryImpl::FMeshFactoryImpl

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 242 · function

```
GLTF::FMeshFactoryImpl::FMeshFactoryImpl()
```

AST · строки 242–246

```
243 Инициализирует — : ImportUniformScale(1.f)
245 Вызывает CornerVertexInstanceIDs.SetNum(3)
```

<a id="sym-416371"></a>

## GLTF::FMeshFactoryImpl::UpdateVector3fFromMorphTargets

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 248 · function

```
void GLTF::FMeshFactoryImpl::UpdateVector3fFromMorphTargets(TArray<FVector3f> & AttributeValues,const FPrimitive & Primitive,const TArray<float> & MorphTargetWeights,const Vector3fMorphTargetAttributes & AttributeToProcess)
```

AST · строки 248–288

```
250 Если (MorphTargetWeights.Num() != Primitive.MorphTargets.Num())
252   Завершает вызов без значения
255 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < Primitive.MorphTargets.Num(); MorphTargetIndex++)
257   Объявляет — float MorphTargetWeight = MorphTargetWeights.Num() > MorphTargetIndex ? MorphTargetWeights[MorphTargetIndex] : 0;
259   Если (MorphTargetWeight > 0 && MorphTargetWeight <= 1.0)
261     Объявляет — TArray<FVector3f>& Displacements = GetVectorBuffer(MorphTargetBufferIndex);
263     Выбор ветви — switch (AttributeToProcess)
265       Ветка POSITIONS
266         Если (!Primitive.MorphTargets[MorphTargetIndex].HasPositionDisplacements())
266           Переходит к следующей итерации — continue;
267         Вызывает Primitive.MorphTargets[MorphTargetIndex].GetPositionDisplacements(Displacements)
268         Выходит из ближайшего цикла или switch — break;
269       Ветка NORMALS
270         Если (!Primitive.MorphTargets[MorphTargetIndex].HasNormalDisplacements())
270           Переходит к следующей итерации — continue;
271         Вызывает Primitive.MorphTargets[MorphTargetIndex].GetNormalDisplacements(Displacements)
272         Выходит из ближайшего цикла или switch — break;
273       Ветка default
274         Завершает вызов без значения
277     Если (AttributeValues.Num() != Displacements.Num())
279       Переходит к следующей итерации — continue;
282     Цикл — for (int32 Index = 0; Index < Displacements.Num(); Index++)
284       Обновляет AttributeValues[Index] операцией += с MorphTargetWeight * Displacements[Index]
```

<a id="sym-416372"></a>

## GLTF::FMeshFactoryImpl::UpdateVector4dFromMorphTargets

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 289 · function

```
void GLTF::FMeshFactoryImpl::UpdateVector4dFromMorphTargets(TArray<FVector4f> & AttributeValues,const FPrimitive & Primitive,const TArray<float> & MorphTargetWeights,const Vector4dMorphTargetAttributes & AttributeToProcess)
```

AST · строки 289–338

```
291 Если (MorphTargetWeights.Num() != Primitive.MorphTargets.Num())
293   Завершает вызов без значения
296 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < Primitive.MorphTargets.Num(); MorphTargetIndex++)
298   Объявляет — float MorphTargetWeight = MorphTargetWeights.Num() > MorphTargetIndex ? MorphTargetWeights[MorphTargetIndex] : 0;
300   Если (MorphTargetWeight > 0 && MorphTargetWeight <= 1.0)
302     Объявляет — TArray<FVector4f>& Displacements = GetVector4dBuffer(MorphTargetBufferIndex);
304     Выбор ветви — switch (AttributeToProcess)
306       Ветка TANGENTS
307         Если (!Primitive.MorphTargets[MorphTargetIndex].HasTangentDisplacements())
307           Переходит к следующей итерации — continue;
308         Вызывает Primitive.MorphTargets[MorphTargetIndex].GetTangentDisplacements(Displacements)
309         Выходит из ближайшего цикла или switch — break;
310       Ветка COLORS
311         Если (!Primitive.MorphTargets[MorphTargetIndex].HasColorDeltas())
311           Переходит к следующей итерации — continue;
312         Вызывает Primitive.MorphTargets[MorphTargetIndex].GetColorDeltas(Displacements)
313         Выходит из ближайшего цикла или switch — break;
314       Ветка default
315         Завершает вызов без значения
318     Если (AttributeValues.Num() != Displacements.Num())
320       Переходит к следующей итерации — continue;
323     Цикл — for (int32 Index = 0; Index < Displacements.Num(); Index++)
325       Обновляет AttributeValues[Index] операцией += с MorphTargetWeight * Displacements[Index]
327       Если (AttributeToProcess == Vector4dMorphTargetAttributes::COLORS)
330         Записывает в AttributeValues[Index].X значение FMath::Clamp(AttributeValues[Index].X, .0f, 1.f)
331         Записывает в AttributeValues[Index].Y значение FMath::Clamp(AttributeValues[Index].Y, .0f, 1.f)
332         Записывает в AttributeValues[Index].Z значение FMath::Clamp(AttributeValues[Index].W, .0f, 1.f)
333         Записывает в AttributeValues[Index].W значение FMath::Clamp(AttributeValues[Index].Z, .0f, 1.f)
```

<a id="sym-416373"></a>

## GLTF::FMeshFactoryImpl::UpdateTexCoordsFromMorphTargets

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 339 · function

```
void GLTF::FMeshFactoryImpl::UpdateTexCoordsFromMorphTargets(TArray<FVector2f> & AttributeValues,const FPrimitive & Primitive,const TArray<float> & MorphTargetWeights,int32 UvIndex)
```

AST · строки 339–369

```
341 Если (MorphTargetWeights.Num() != Primitive.MorphTargets.Num())
343   Завершает вызов без значения
346 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < Primitive.MorphTargets.Num(); MorphTargetIndex++)
348   Объявляет — float MorphTargetWeight = MorphTargetWeights.Num() > MorphTargetIndex ? MorphTargetWeights[MorphTargetIndex] : 0;
350   Если (MorphTargetWeight > 0 && MorphTargetWeight <= 1.0)
352     Объявляет — TArray<FVector2f>& Displacements = GetVector2dBuffer(MorphTargetUvBufferIndex);
354     Если (!Primitive.MorphTargets[MorphTargetIndex].HasTexCoordDisplacements(UvIndex))
354       Переходит к следующей итерации — continue;
356     Вызывает Primitive.MorphTargets[MorphTargetIndex].GetTexCoordDisplacements(UvIndex, Displacements)
358     Если (AttributeValues.Num() != Displacements.Num())
360       Переходит к следующей итерации — continue;
363     Цикл — for (int32 Index = 0; Index < Displacements.Num(); Index++)
365       Обновляет AttributeValues[Index] операцией += с MorphTargetWeight * Displacements[Index]
```

<a id="sym-416374"></a>

## GLTF::FMeshFactoryImpl::FillMeshDescription

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 371 · function

```
void GLTF::FMeshFactoryImpl::FillMeshDescription(const FMesh & Mesh,const FTransform & MeshGlobalTransform,FMeshDescription * MeshDescription,const TArray<float> & MorphTargetWeights)
```

AST · строки 371–489

```
373 Объявляет — const int32 NumUVs = FMath::Max(1, GetNumUVs(Mesh));
375 Объявляет — FStaticMeshAttributes StaticMeshAttributes(*MeshDescription);
376 Вызывает StaticMeshAttributes.Register()
377 Вызывает StaticMeshAttributes.RegisterPolygonObjectNameAttribute()
379 Объявляет — FMatrix TotalMatrix = MeshGlobalTransform.ToMatrixWithScale();
381 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = StaticMeshAttributes.GetVertexPositions();
382 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = StaticMeshAttributes.GetEdgeHardnesses();
383 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = StaticMeshAttributes.GetPolygonGroupMaterialSlotNames();
384 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = StaticMeshAttributes.GetVertexInstanceNormals();
385 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = StaticMeshAttributes.GetVertexInstanceTangents();
386 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = StaticMeshAttributes.GetVertexInstanceBinormalSigns();
387 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = StaticMeshAttributes.GetVertexInstanceUVs();
388 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = StaticMeshAttributes.GetVertexInstanceColors();
389 Объявляет — TPolygonAttributesRef<FName> PolygonObjectNames = StaticMeshAttributes.GetPolygonObjectNames();
391 Вызывает VertexInstanceUVs.SetNumChannels(NumUVs)
393 Вызывает MaterialIndicesUsed.Empty(10)
395 Вызывает PositionIndexToVertexIdPerPrim.SetNum(FMath::Max(Mesh.Primitives.Num(), PositionIndexToVertexIdPerPrim.Num()))
396 Цикл — for (int32 Index = 0; Index < Mesh.Primitives.Num(); ++Index)
398   Объявляет — const FPrimitive& Primitive = Mesh.Primitives[Index];
400   Если (!Primitive.IsValid())
402     Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("InvalidMeshPrimitive", "Mesh has an invalid primitive : {0}"), FText::FromString(Mesh.Name)))
403     Переходит к следующей итерации — continue;
407   Вызывает MaterialIndicesUsed.Add(Primitive.MaterialIndex)
409   Объявляет — TArray<FVector3f>& Positions = GetVectorBuffer(PositionBufferIndex);
410   Вызывает Primitive.GetPositions(Positions)
412   Вызывает UpdateVector3fFromMorphTargets(Positions, Primitive, MorphTargetWeights, Vector3fMorphTargetAttributes::POSITIONS)
414   Объявляет — FMeshFactory::FIndexVertexIdMap& PositionIndexToVertexId = PositionIndexToVertexIdPerPrim[Index];
415   Вызывает PositionIndexToVertexId.Empty(Positions.Num())
417   Если (TotalMatrix != FMatrix::Identity)
419     Цикл — for (int32 PositionIndex = 0; PositionIndex < Positions.Num(); ++PositionIndex)
421       Объявляет — const FVertexID& VertexID = MeshDescription->CreateVertex();
422       Объявляет — FVector3f FinalPosition = Positions[PositionIndex] * ImportUniformScale;
423       Объявляет — const FVector TransformedPosition = TotalMatrix.TransformPosition(FVector(FinalPosition));
424       Записывает в FinalPosition значение static_cast<FVector3f>(TransformedPosition)
425       Записывает в VertexPositions[VertexID] значение FinalPosition
426       Вызывает PositionIndexToVertexId.Add(PositionIndex, VertexID)
429   Иначе
431     Цикл — for (int32 PositionIndex = 0; PositionIndex < Positions.Num(); ++PositionIndex)
433       Объявляет — const FVertexID& VertexID = MeshDescription->CreateVertex();
434       Записывает в VertexPositions[VertexID] значение Positions[PositionIndex] * ImportUniformScale
435       Вызывает PositionIndexToVertexId.Add(PositionIndex, VertexID)
441 Вызывает MaterialIndexToPolygonGroupID.Empty(10)
442 Перебор — for (int32 MaterialIndex : MaterialIndicesUsed)
444   Объявляет — const FPolygonGroupID& PolygonGroupID = MeshDescription->CreatePolygonGroup();
445   Вызывает MaterialIndexToPolygonGroupID.Add(MaterialIndex, PolygonGroupID)
447   Объявляет — const FName ImportedSlotName(*FString::FromInt(MaterialIndex));
448   Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение ImportedSlotName
452 Объявляет — bool bMeshUsesEmptyMaterial = false;
453 Объявляет — bool bDidGenerateTexCoords = false;
454 Цикл — for (int32 Index = 0; Index < Mesh.Primitives.Num(); ++Index)
456   Объявляет — const FPrimitive& Primitive = Mesh.Primitives[Index];
458   Если (!Primitive.IsValid())
460     Переходит к следующей итерации — continue;
463   Объявляет — const bool bHasDegenerateTriangles = ImportPrimitive(Primitive, Mesh.Name, Index, NumUVs, Mesh.HasTangents(), Mesh.HasColors(), // VertexInstanceNormals, VertexInstanceTangents, VertexInstanceBinormalSigns, VertexInstanceUVs, VertexInstanceColors, // EdgeHardnesses, PolygonObjectNames, MeshGlobalTransform, MeshDescription, MorphTargetWeights);
470   Обновляет bMeshUsesEmptyMaterial операцией |= с Primitive.MaterialIndex == INDEX_NONE
471   Цикл — for (int32 UVIndex = 0; UVIndex < NumUVs; ++UVIndex)
473     Если (!Primitive.HasTexCoords(UVIndex))
475       Записывает в bDidGenerateTexCoords значение true
476       Выходит из ближайшего цикла или switch — break;
480   Если (bHasDegenerateTriangles)
482     Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("PrimitiveFoundDegenerateTriangles", "Mesh {0} has primitive with degenerate triangles: {1}"), FText::FromString(Mesh.Name), Index))
485 Если (bMeshUsesEmptyMaterial)
487   Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("PrimitiveNoMaterialsAssigned", "Mesh has primitives with no materials assigned: {0}") , FText::FromString(Mesh.Name)))
```

<a id="sym-416375"></a>

## GLTF::FMeshFactoryImpl::ImportPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 491 · function

```
bool GLTF::FMeshFactoryImpl::ImportPrimitive(const GLTF::FPrimitive & Primitive,const FString & MeshName,int32 PrimitiveIndex,int32 NumUVs,bool bMeshHasTangents,bool bMeshHasColors,const TVertexInstanceAttributesRef<FVector3f> & VertexInstanceNormals,const TVertexInstanceAttributesRef<FVector3f> & VertexInstanceTangents,const TVertexInstanceAttributesRef<float> & VertexInstanceBinormalSigns,const TVertexInstanceAttributesRef<FVector2f> & VertexInstanceUVs,const TVertexInstanceAttributesRef<FVector4f> & VertexInstanceColors,const TEdgeAttributesRef<bool> & EdgeHardnesses,TPolygonAttributesRef<FName> & PolygonObjectNames,const FTransform & MeshGlobalTransform,FMeshDescription * MeshDescription,const TArray<float> & MorphTargetWeights)
```

AST · строки 491–808

```
508 Объявляет — FName MeshFName(MeshName);
509 Объявляет — const FPolygonGroupID CurrentPolygonGroupID = MaterialIndexToPolygonGroupID[Primitive.MaterialIndex];
510 Объявляет — const uint32 TriCount = Primitive.TriangleCount();
512 Объявляет — TArray<uint32>& Indices = GetIntBuffer();
513 Вызывает Primitive.GetTriangleIndices(Indices)
517 Объявляет — bool bIgnoreTangents = false;
519 Объявляет — FMatrix TotalMatrix = MeshGlobalTransform.ToMatrixWithScale();
520 Объявляет — FMatrix TotalMatrixForNormal;
521 Записывает в TotalMatrixForNormal значение TotalMatrix.Inverse()
522 Записывает в TotalMatrixForNormal значение TotalMatrixForNormal.GetTransposed()
524 Объявляет — const bool bIsMirrored = TotalMatrix.Determinant() < 0.f;
525 Объявляет — const float BinormalMultipler = bIsMirrored ? -1.f : 1.f;
527 Объявляет — auto TransformPosition = [](const FMatrix& Matrix, FVector3f& Position) { const FVector TransformedPosition = Matrix.TransformPosition(FVector(Position)); Position = static_cast<FVector3f>(TransformedPosition); };
533 Объявляет — auto TransformPosition4f = [](const FMatrix& Matrix, FVector4f& Position) { const FVector4d TransformedPosition = Matrix.TransformPosition(FVector4d(Position)); Position = static_cast<FVector4f>(TransformedPosition); };
539 Объявляет — TArray<FVector3f>& Normals = GetVectorBuffer(NormalBufferIndex);
545 Если (Primitive.HasNormals())
547   Объявляет — TArray<FVector3f>& ReindexBuffer = GetVectorBuffer(ReindexBufferIndex);
548   Вызывает Primitive.GetNormals(Normals)
550   Вызывает UpdateVector3fFromMorphTargets(Normals, Primitive, MorphTargetWeights, Vector3fMorphTargetAttributes::NORMALS)
552   Если (TotalMatrixForNormal != FMatrix::Identity)
554     Перебор — for (FVector3f& Normal : Normals)
556       Объявляет — FVector TransformedPosition = TotalMatrixForNormal.TransformVector(FVector(Normal)).GetSafeNormal();
557       Записывает в Normal значение static_cast<FVector3f>(TransformedPosition)
561   Вызывает ReIndex(Normals, Indices, ReindexBuffer, TEXT("Normals"), MeshName)
562   Вызывает Swap(Normals, ReindexBuffer)
565 Если (Normals.IsEmpty())
567   Если (Primitive.HasNormals())
569     Вызывает Messages.Emplace(EMessageSeverity::Warning, FText::Format(LOCTEXT("InvalidNormalsAccessor", "[{0}] Normal accessor declared but produced no data (invalid or empty); falling back to flat normals. Tangents discarded."), FText::FromString(MeshName)))
575   Объявляет — TArray<FVector3f>& Positions = GetVectorBuffer(PositionBufferIndex);
576   Вызывает Primitive.GetPositions(Positions)
579   Вызывает UpdateVector3fFromMorphTargets(Positions, Primitive, MorphTargetWeights, Vector3fMorphTargetAttributes::POSITIONS)
581   Если (TotalMatrix != FMatrix::Identity)
583     Перебор — for (FVector3f& Position : Positions)
585       Вызывает TransformPosition(TotalMatrix, Position)
589   Вызывает GenerateFlatNormals(Positions, Indices, Normals, MeshName)
590   Записывает в bIgnoreTangents значение true
593 Объявляет — TArray<FVector4f>& Tangents = GetVector4dBuffer(TangentBufferIndex);
594 Если (!bIgnoreTangents && Primitive.HasTangents())
596   Объявляет — TArray<FVector4f>& ReindexBuffer = GetVector4dBuffer(Reindex4dBufferIndex);
597   Вызывает Primitive.GetTangents(Tangents)
599   Вызывает UpdateVector4dFromMorphTargets(Tangents, Primitive, MorphTargetWeights, Vector4dMorphTargetAttributes::TANGENTS)
601   Если (TotalMatrixForNormal != FMatrix::Identity)
603     Перебор — for (FVector4f& TangentBinormal : Tangents)
605       Объявляет — const float Binormal = TangentBinormal.W * BinormalMultipler;
606       Объявляет — FVector4 TransformedTangentBinormal = TotalMatrixForNormal.TransformVector(FVector(TangentBinormal)).GetSafeNormal();
607       Записывает в TransformedTangentBinormal.W значение Binormal
608       Записывает в TangentBinormal значение FVector4f(TransformedTangentBinormal)
612   Вызывает ReIndex(Tangents, Indices, ReindexBuffer, TEXT("Tangents"), MeshName)
613   Вызывает Swap(Tangents, ReindexBuffer)
616 Если (bMeshHasTangents && Tangents.IsEmpty())
619   Вызывает Tangents.Init(FVector4f(1.0f, 0.0f, 0.0f, 1.0f), Primitive.VertexCount())
622 Объявляет — TArray<FVector4f>& Colors = GetVector4dBuffer(ColorBufferIndex);
623 Если (Primitive.HasColors())
625   Объявляет — TArray<FVector4f>& ReindexBuffer = GetVector4dBuffer(Reindex4dBufferIndex);
626   Вызывает Primitive.GetColors(Colors)
628   Вызывает UpdateVector4dFromMorphTargets(Colors, Primitive, MorphTargetWeights, Vector4dMorphTargetAttributes::COLORS)
630   Вызывает ReIndex(Colors, Indices, ReindexBuffer, TEXT("Colors"), MeshName)
631   Вызывает Swap(Colors, ReindexBuffer)
634 Если (bMeshHasColors && Colors.IsEmpty())
637   Вызывает Colors.Init(FVector4f(1.0f), Primitive.VertexCount())
640 Объявляет — int32_t AvailableBufferIndex = 0;
641 Объявляет — TArray<FVector2f>* UVs[MAX_MESH_TEXTURE_COORDS_MD];
642 Цикл — for (int32 UVIndex = 0; UVIndex < NumUVs; ++UVIndex)
644   Объявляет — FString UVNameSpace = TEXT("UVs[") + FString::FromInt(UVIndex) + TEXT("]");
646   Записывает в UVs[UVIndex] значение &GetVector2dBuffer(AvailableBufferIndex++)
647   Если (Primitive.HasTexCoords(UVIndex))
649     Объявляет — TArray<FVector2f>& ReindexBuffer = GetVector2dBuffer(UvReindexBufferIndex);
650     Вызывает Primitive.GetTexCoords(UVIndex, *UVs[UVIndex])
652     Вызывает UpdateTexCoordsFromMorphTargets(*UVs[UVIndex], Primitive, MorphTargetWeights, UVIndex)
654     Вызывает ReIndex(*UVs[UVIndex], Indices, ReindexBuffer, UVNameSpace, MeshName)
655     Вызывает Swap(*UVs[UVIndex], ReindexBuffer)
658   Если ((*UVs[UVIndex]).IsEmpty())
663     Вызывает (*UVs[UVIndex]).AddZeroed(TriCount * 3)
667 Объявляет — bool bHasDegenerateTriangles = false;
670 Объявляет — FVertexID CornerVertexIDs[3];
671 Объявляет — uint32 TriangleCornerMaxIndex = (TriCount * 3) - 1;
676 Если (bIsMirrored)
678   Цикл — for (uint32 TriangleIndex = 0; TriangleIndex < TriCount; ++TriangleIndex)
680     Цикл — for (uint32 Corner = 0; Corner < 3; ++Corner)
682       Объявляет — const int32 IndiceIndex = Indices[TriangleCornerMaxIndex - (TriangleIndex * 3 + Corner)];
683       Объявляет — const FVertexID VertexID = PositionIndexToVertexIdPerPrim[PrimitiveIndex][IndiceIndex];
684       Записывает в CornerVertexIDs[Corner] значение VertexID
688     Объявляет — const FVertexID& Vertex1 = CornerVertexIDs[0];
689     Объявляет — const FVertexID& Vertex2 = CornerVertexIDs[1];
690     Объявляет — const FVertexID& Vertex3 = CornerVertexIDs[2];
692     Если (Vertex1 == Vertex2 || Vertex2 == Vertex3 || Vertex1 == Vertex3)
694       Записывает в bHasDegenerateTriangles значение true
695       Переходит к следующей итерации — continue;
698     Цикл — for (uint32 Corner = 0; Corner < 3; ++Corner)
700       Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription->CreateVertexInstance(CornerVertexIDs[Corner]);
701       Записывает в CornerVertexInstanceIDs[Corner] значение VertexInstanceID
703       Объявляет — const uint32 IndiceIndex = TriangleCornerMaxIndex - (TriangleIndex * 3 + Corner);
705       Записывает в VertexInstanceNormals[VertexInstanceID] значение Normals[IndiceIndex]
707       Если (!bIgnoreTangents && Tangents.Num() > 0)
709         Записывает в VertexInstanceTangents[VertexInstanceID] значение Tangents[IndiceIndex]
710         Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение Tangents[IndiceIndex].W
713       Цикл — for (int32 UVIndex = 0; UVIndex < NumUVs; ++UVIndex)
715         Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVIndex, (*UVs[UVIndex])[IndiceIndex])
718       Если (Colors.Num() > 0)
720         Объявляет — FVector4f Color = Colors[IndiceIndex];
722         Вызывает UE::Geometry::LinearColors::SRGBToLinear(Color)
723         Записывает в VertexInstanceColors[VertexInstanceID] значение Color
728     Объявляет — TArray<FEdgeID> NewEdgeIDs;
729     Объявляет — const FPolygonID NewPolygonID = MeshDescription->CreatePolygon(CurrentPolygonGroupID, CornerVertexInstanceIDs, &NewEdgeIDs);
731     Перебор — for (const FEdgeID& NewEdgeID : NewEdgeIDs)
736       Записывает в EdgeHardnesses[NewEdgeID] значение false
740 Иначе
742   Цикл — for (uint32 TriangleIndex = 0; TriangleIndex < TriCount; ++TriangleIndex)
744     Цикл — for (uint32 Corner = 0; Corner < 3; ++Corner)
746       Объявляет — const int32 VertexIndex = Indices[(TriangleIndex * 3 + Corner)];
747       Объявляет — const FVertexID VertexID = PositionIndexToVertexIdPerPrim[PrimitiveIndex][VertexIndex];
748       Записывает в CornerVertexIDs[Corner] значение VertexID
752     Объявляет — const FVertexID& Vertex1 = CornerVertexIDs[0];
753     Объявляет — const FVertexID& Vertex2 = CornerVertexIDs[1];
754     Объявляет — const FVertexID& Vertex3 = CornerVertexIDs[2];
756     Если (Vertex1 == Vertex2 || Vertex2 == Vertex3 || Vertex1 == Vertex3)
758       Записывает в bHasDegenerateTriangles значение true
759       Переходит к следующей итерации — continue;
762     Цикл — for (uint32 Corner = 0; Corner < 3; ++Corner)
764       Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription->CreateVertexInstance(CornerVertexIDs[Corner]);
765       Записывает в CornerVertexInstanceIDs[Corner] значение VertexInstanceID
767       Объявляет — const uint32 IndiceIndex = (TriangleIndex * 3 + Corner);
769       Записывает в VertexInstanceNormals[VertexInstanceID] значение Normals[IndiceIndex]
771       Если (!bIgnoreTangents && Tangents.Num() > 0)
773         Записывает в VertexInstanceTangents[VertexInstanceID] значение Tangents[IndiceIndex]
774         Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение Tangents[IndiceIndex].W
777       Цикл — for (int32 UVIndex = 0; UVIndex < NumUVs; ++UVIndex)
779         Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVIndex, (*UVs[UVIndex])[IndiceIndex])
782       Если (Colors.Num() > 0)
784         Объявляет — FVector4f Color = Colors[IndiceIndex];
786         Вызывает UE::Geometry::LinearColors::SRGBToLinear(Color)
787         Записывает в VertexInstanceColors[VertexInstanceID] значение Color
792     Объявляет — TArray<FEdgeID> NewEdgeIDs;
793     Объявляет — const FPolygonID NewPolygonID = MeshDescription->CreatePolygon(CurrentPolygonGroupID, CornerVertexInstanceIDs, &NewEdgeIDs);
795     Перебор — for (const FEdgeID& NewEdgeID : NewEdgeIDs)
800       Записывает в EdgeHardnesses[NewEdgeID] значение false
803     Вызывает PolygonObjectNames.Set(NewPolygonID, MeshFName)
807 Возвращает bHasDegenerateTriangles
```

<a id="sym-416376"></a>

## GLTF::FMeshFactoryImpl::ImportPrimitive::__anondc4018810402

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 528 · function

```
GLTF::FMeshFactoryImpl::ImportPrimitive::__anondc4018810402(const FMatrix& Matrix, FVector3f& Position)
```

Лямбда AST · строки 528–531

```
527 Захват лямбды — []
529 Объявляет — const FVector TransformedPosition = Matrix.TransformPosition(FVector(Position));
530 Записывает в Position значение static_cast<FVector3f>(TransformedPosition)
```

<a id="sym-416377"></a>

## GLTF::FMeshFactoryImpl::ImportPrimitive::__anondc4018810502

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 534 · function

```
GLTF::FMeshFactoryImpl::ImportPrimitive::__anondc4018810502(const FMatrix& Matrix, FVector4f& Position)
```

Лямбда AST · строки 534–537

```
533 Захват лямбды — []
535 Объявляет — const FVector4d TransformedPosition = Matrix.TransformPosition(FVector4d(Position));
536 Записывает в Position значение static_cast<FVector4f>(TransformedPosition)
```

<a id="sym-416378"></a>

## GLTF::FMeshFactoryImpl::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 810 · function

```
void GLTF::FMeshFactoryImpl::CleanUp()
```

AST · строки 810–830

```
812 Объявляет — const uint32 ReserveSize = FMath::Min(uint32(IntBuffer.Num() + IntBuffer.GetSlack()), MaxReserveSize);
813 Вызывает IntBuffer.Empty(ReserveSize)
814 Вызывает Vector2dBuffers[0].Empty(ReserveSize)
815 Перебор — for (TArray<FVector3f>& Array : VectorBuffers)
817   Вызывает Array.Empty(ReserveSize)
819 Цикл — for (int32 Index = 1; Index < MAX_MESH_TEXTURE_COORDS_MD + 1; ++Index)
821   Объявляет — TArray<FVector2f>& Array = Vector2dBuffers[Index];
822   Вызывает Array.Empty()
824 Перебор — for (TArray<FVector4f>& Array : Vector4dBuffers)
826   Вызывает Array.Empty()
829 Вызывает Messages.Empty()
```

<a id="sym-416379"></a>

## GLTF::FMeshFactory::FMeshFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 834 · function

```
GLTF::FMeshFactory::FMeshFactory()
```

AST · строки 834–837

```
835 Инициализирует — : Impl(new FMeshFactoryImpl())
836 Пустое тело функции.
```

<a id="sym-416380"></a>

## GLTF::FMeshFactory::~FMeshFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 839 · function

```
GLTF::FMeshFactory::~FMeshFactory()
```

AST · строки 839–839

```
839 Пустое тело функции.
```

<a id="sym-416381"></a>

## GLTF::FMeshFactory::FillMeshDescription

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 841 · function

```
void GLTF::FMeshFactory::FillMeshDescription(const GLTF::FMesh & Mesh,const FTransform & MeshGlobalTransform,FMeshDescription * MeshDescription,const TArray<float> & MorphTargetWeights)
```

Передаёт управление Impl->FillMeshDescription с аргументами Mesh, MeshGlobalTransform, MeshDescription, MorphTargetWeights. Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает Impl->FillMeshDescription(Mesh, MeshGlobalTransform, MeshDescription, MorphTargetWeights)
```

<a id="sym-416382"></a>

## GLTF::FMeshFactory::GetLogMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 846 · function

```
const TArray<FLogMessage> & GLTF::FMeshFactory::GetLogMessages() const
```

Возвращает результат Impl->GetLogMessages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 846–849

```
848 Возвращает Impl->GetLogMessages()
```

<a id="sym-416383"></a>

## GLTF::FMeshFactory::GetUniformScale

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 851 · function

```
float GLTF::FMeshFactory::GetUniformScale() const
```

AST · строки 851–854

```
853 Возвращает Impl->ImportUniformScale
```

<a id="sym-416384"></a>

## GLTF::FMeshFactory::SetUniformScale

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 856 · function

```
void GLTF::FMeshFactory::SetUniformScale(float Scale)
```

Выполняет присваивание Impl->ImportUniformScale из Scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 856–859

```
858 Записывает в Impl->ImportUniformScale значение Scale
```

<a id="sym-416385"></a>

## GLTF::FMeshFactory::SetReserveSize

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 861 · function

```
void GLTF::FMeshFactory::SetReserveSize(uint32 Size)
```

Выполняет присваивание Impl->MaxReserveSize из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 861–864

```
863 Записывает в Impl->MaxReserveSize значение Size
```

<a id="sym-416386"></a>

## GLTF::FMeshFactory::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 866 · function

```
void GLTF::FMeshFactory::CleanUp()
```

Передаёт управление Impl->CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 866–869

```
868 Вызывает Impl->CleanUp()
```

<a id="sym-416387"></a>

## GLTF::FMeshFactory::GetPositionIndexToVertexIdPerPrim

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTFMeshFactory.cpp, строка 871 · function

```
TArray<FMeshFactory::FIndexVertexIdMap> & GLTF::FMeshFactory::GetPositionIndexToVertexIdPerPrim() const
```

Границы Ctags · строки 871–874

```
873 Возвращает Impl->PositionIndexToVertexIdPerPrim
```

<a id="sym-416388"></a>

## GLTF::FBuffer::FBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 19 · function

```
GLTF::FBuffer::FBuffer()
```

AST · строки 19–24

```
20 Инициализирует — : ByteLength(0) , Data(nullptr)
22 Пустое тело функции.
```

<a id="sym-416389"></a>

## GLTF::FBuffer::FBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 26 · function

```
GLTF::FBuffer::FBuffer(uint64 InByteLength)
```

AST · строки 26–30

```
27 Инициализирует — : ByteLength(InByteLength) , Data(nullptr)
29 Пустое тело функции.
```

<a id="sym-416390"></a>

## GLTF::FBuffer::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 32 · function

```
bool GLTF::FBuffer::IsValid() const
```

Результат определяет оператор != для левого операнда Data и правого операнда nullptr.

AST · строки 32–35

```
34 Возвращает Data != nullptr
```

<a id="sym-416391"></a>

## GLTF::FBuffer::DataAt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 37 · function

```
const uint8 * GLTF::FBuffer::DataAt(uint64 Offset) const
```

AST · строки 37–41

```
39 Вызывает checkSlow(Data)
40 Возвращает Data + Offset
```

<a id="sym-416392"></a>

## GLTF::FBuffer::operator =

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 43 · function

```
void GLTF::FBuffer::operator =(const FBuffer & InBuffer)
```

AST · строки 43–47

```
45 Записывает в ByteLength значение InBuffer.ByteLength
46 Записывает в Data значение InBuffer.Data
```

<a id="sym-416393"></a>

## GLTF::FBufferView::FBufferView

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 58 · function

```
GLTF::FBufferView::FBufferView()
```

AST · строки 58–65

```
59 Инициализирует — : Buffer() , ByteOffset(0) , ByteLength(0) , ByteStride(0)
63 Пустое тело функции.
```

<a id="sym-416394"></a>

## GLTF::FBufferView::FBufferView

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 66 · function

```
GLTF::FBufferView::FBufferView(const FBuffer & InBuffer,uint64 InOffset,uint64 InLength,uint32 InStride)
```

AST · строки 66–73

```
67 Инициализирует — : Buffer(InBuffer) , ByteOffset(InOffset) , ByteLength(InLength) , ByteStride(InStride)
71 Пустое тело функции.
```

<a id="sym-416395"></a>

## GLTF::FBufferView::operator =

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 75 · function

```
void GLTF::FBufferView::operator =(const FBufferView & InBufferView)
```

AST · строки 75–81

```
77 Записывает в Buffer значение InBufferView.Buffer
78 Записывает в ByteOffset значение InBufferView.ByteOffset
79 Записывает в ByteLength значение InBufferView.ByteLength
80 Записывает в ByteStride значение InBufferView.ByteStride
```

<a id="sym-416396"></a>

## GLTF::FBufferView::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 83 · function

```
bool GLTF::FBufferView::IsValid() const
```

Возвращает результат Buffer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Buffer.IsValid()
```

<a id="sym-416397"></a>

## GLTF::FBufferView::HasCapacityFor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 88 · function

```
bool GLTF::FBufferView::HasCapacityFor(const uint32 InCount,const uint64 InByteOffset,const uint32 InElementSize,const uint32 InByteStride) const
```

AST · строки 88–120

```
90 Если (!IsValid())
92   Возвращает false
95 Если (InElementSize == 0 || InByteStride == 0)
97   Возвращает false
100 Если (InByteOffset >= ByteLength)
102   Возвращает false
105 Если (InCount > 0)
107   Объявляет — const uint64 AvailableBytes = ByteLength - InByteOffset;
109   Если (InElementSize > AvailableBytes)
111     Возвращает false
113   Если (InCount - 1 > (AvailableBytes - InElementSize) / InByteStride)
115     Возвращает false
119 Возвращает true
```

<a id="sym-416398"></a>

## GLTF::FBufferView::DataAt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 122 · function

```
const uint8 * GLTF::FBufferView::DataAt(uint64 Offset) const
```

Возвращает результат Buffer.DataAt с аргументами Offset + ByteOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Buffer.DataAt(Offset + ByteOffset)
```

<a id="sym-416399"></a>

## GLTF::ToString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 154 · prototype

```
FString GLTF::ToString(const EMeshAttributeType & Type)
```

[Разбор связанной реализации](symbols-0417.md#sym-416042)

<a id="sym-416400"></a>

## GLTF::FAccessor::FSparse::FIndices::FIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 200 · function

```
GLTF::FAccessor::FSparse::FIndices::FIndices()
```

AST · строки 200–206

```
201 Инициализирует — : Count(0) , BufferView() , ByteOffset(0) , ComponentType(EComponentType::None)
205 Пустое тело функции.
```

<a id="sym-416401"></a>

## GLTF::FAccessor::FSparse::FIndices::FIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 208 · prototype

```
GLTF::FAccessor::FSparse::FIndices::FIndices(uint32 InCount,FBufferView & InBufferView,uint64 InByteOffset,EComponentType InComponentType)
```

[Разбор связанной реализации](symbols-0417.md#sym-416063)

<a id="sym-416402"></a>

## GLTF::FAccessor::FSparse::FValues::FValues

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 217 · function

```
GLTF::FAccessor::FSparse::FValues::FValues()
```

AST · строки 217–221

```
218 Инициализирует — : BufferView() , ByteOffset(0)
220 Пустое тело функции.
```

<a id="sym-416403"></a>

## GLTF::FAccessor::FSparse::FValues::FValues

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 223 · function

```
GLTF::FAccessor::FSparse::FValues::FValues(FBufferView & InBufferView,uint64 InByteOffset)
```

AST · строки 223–227

```
224 Инициализирует — : BufferView(InBufferView) , ByteOffset(InByteOffset)
226 Пустое тело функции.
```

<a id="sym-416404"></a>

## GLTF::FAccessor::FSparse::FSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 230 · function

```
GLTF::FAccessor::FSparse::FSparse()
```

AST · строки 230–236

```
231 Инициализирует — : bHasSparse(false) , Count(0) , Indices(FIndices()) , Values(FValues())
235 Пустое тело функции.
```

<a id="sym-416405"></a>

## GLTF::FAccessor::FSparse::FSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 238 · function

```
GLTF::FAccessor::FSparse::FSparse(uint32 InCount,FBufferView & InIndicesBufferView,uint64 InIndicesByteOffset,EComponentType InIndicesComponentType,FBufferView & InValuesBufferView,uint64 InValuesByteOffset)
```

AST · строки 238–246

```
241 Инициализирует — : bHasSparse(true) , Count(InCount) , Indices(InCount, InIndicesBufferView, InIndicesByteOffset, InIndicesComponentType) , Values(InValuesBufferView, InValuesByteOffset)
245 Пустое тело функции.
```

<a id="sym-416406"></a>

## GLTF::FAccessor::FAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 264 · prototype

```
UE_API GLTF::FAccessor::FAccessor()
```

[Разбор связанной реализации](symbols-0417.md#sym-416080)

<a id="sym-416407"></a>

## GLTF::FAccessor::FAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 265 · prototype

```
UE_API GLTF::FAccessor::FAccessor(uint32 InAccessorIndex,FBufferView & InBufferView,uint64 InOffset,uint32 InCount,EType InType,EComponentType InCompType,bool bInNormalized,const FSparse & InSparse)
```

[Разбор связанной реализации](symbols-0417.md#sym-416081)

<a id="sym-416408"></a>

## GLTF::FAccessor::FAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 270 · prototype

```
UE_API GLTF::FAccessor::FAccessor(uint32 InAccessorIndex,uint32 InCount,EType InType,EComponentType InCompType,bool bInNormalized,const FSparse & InSparse)
```

[Разбор связанной реализации](symbols-0417.md#sym-416082)

Комментарий исходника

```
Compressed Data sets (FAccessor does not have FBufferView at processing of Accessors, as FBufferview will be created with the processing of the KHR_draco_mesh_compression extension)
```

<a id="sym-416409"></a>

## GLTF::FAccessor::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 272 · prototype

```
UE_API bool GLTF::FAccessor::IsValid() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416083)

<a id="sym-416410"></a>

## GLTF::FAccessor::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 273 · prototype

```
UE_API FMD5Hash GLTF::FAccessor::GetHash() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416084)

<a id="sym-416411"></a>

## GLTF::FAccessor::GetUnsignedInt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 275 · prototype

```
UE_API uint32 GLTF::FAccessor::GetUnsignedInt(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416085)

<a id="sym-416412"></a>

## GLTF::FAccessor::GetUnsignedInt16x4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 276 · prototype

```
UE_API void GLTF::FAccessor::GetUnsignedInt16x4(uint32 Index,uint16 Values[4]) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416086)

<a id="sym-416413"></a>

## GLTF::FAccessor::GetFloat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 278 · prototype

```
UE_API float GLTF::FAccessor::GetFloat(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416087)

<a id="sym-416414"></a>

## GLTF::FAccessor::GetVec2

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 279 · prototype

```
UE_API FVector2D GLTF::FAccessor::GetVec2(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416088)

<a id="sym-416415"></a>

## GLTF::FAccessor::GetVec3

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 280 · prototype

```
UE_API FVector GLTF::FAccessor::GetVec3(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416089)

<a id="sym-416416"></a>

## GLTF::FAccessor::GetVec4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 281 · prototype

```
UE_API FVector4 GLTF::FAccessor::GetVec4(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416090)

<a id="sym-416417"></a>

## GLTF::FAccessor::GetMat4

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 282 · prototype

```
UE_API FMatrix GLTF::FAccessor::GetMat4(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416091)

<a id="sym-416418"></a>

## GLTF::FAccessor::GetUnsignedIntArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 284 · prototype

```
UE_API void GLTF::FAccessor::GetUnsignedIntArray(TArray<uint32> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416099)

<a id="sym-416419"></a>

## GLTF::FAccessor::GetUnsignedIntArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 285 · prototype

```
UE_API void GLTF::FAccessor::GetUnsignedIntArray(uint32 * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416092)

<a id="sym-416420"></a>

## GLTF::FAccessor::GetFloatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 287 · prototype

```
UE_API void GLTF::FAccessor::GetFloatArray(TArray<float> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416100)

<a id="sym-416421"></a>

## GLTF::FAccessor::GetFloatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 288 · prototype

```
UE_API void GLTF::FAccessor::GetFloatArray(float * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416093)

<a id="sym-416422"></a>

## GLTF::FAccessor::GetVec2Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 290 · prototype

```
UE_API void GLTF::FAccessor::GetVec2Array(TArray<FVector2f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416101)

<a id="sym-416423"></a>

## GLTF::FAccessor::GetVec2Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 291 · prototype

```
UE_API void GLTF::FAccessor::GetVec2Array(FVector2f * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416094)

<a id="sym-416424"></a>

## GLTF::FAccessor::GetVec3Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 293 · prototype

```
UE_API void GLTF::FAccessor::GetVec3Array(TArray<FVector3f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416102)

<a id="sym-416425"></a>

## GLTF::FAccessor::GetVec3Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 294 · prototype

```
UE_API void GLTF::FAccessor::GetVec3Array(FVector3f * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416095)

<a id="sym-416426"></a>

## GLTF::FAccessor::GetCoordArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 297 · prototype

```
UE_API void GLTF::FAccessor::GetCoordArray(TArray<FVector3f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416103)

Комментарий исходника

```
@note Performs axis conversion for vec3s(i.e. from glTF right-handed and Y-up to left-handed and Z-up).
```

<a id="sym-416427"></a>

## GLTF::FAccessor::GetCoordArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 298 · prototype

```
UE_API void GLTF::FAccessor::GetCoordArray(FVector3f * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416064)

<a id="sym-416428"></a>

## GLTF::FAccessor::GetVec4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 300 · prototype

```
UE_API void GLTF::FAccessor::GetVec4Array(TArray<FVector4f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416104)

<a id="sym-416429"></a>

## GLTF::FAccessor::GetVec4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 301 · prototype

```
UE_API void GLTF::FAccessor::GetVec4Array(FVector4f * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416096)

<a id="sym-416430"></a>

## GLTF::FAccessor::GetQuatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 304 · prototype

```
UE_API void GLTF::FAccessor::GetQuatArray(TArray<FVector4f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416105)

Комментарий исходника

```
@note Performs axis conversion for quaternion(i.e. from glTF right-handed and Y-up to left-handed and Z-up).
```

<a id="sym-416431"></a>

## GLTF::FAccessor::GetQuatArray

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 305 · prototype

```
UE_API void GLTF::FAccessor::GetQuatArray(FVector4f * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416065)

<a id="sym-416432"></a>

## GLTF::FAccessor::GetMat4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 307 · prototype

```
UE_API void GLTF::FAccessor::GetMat4Array(TArray<FMatrix44f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416106)

<a id="sym-416433"></a>

## GLTF::FAccessor::GetMat4Array

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 308 · prototype

```
UE_API void GLTF::FAccessor::GetMat4Array(FMatrix44f * Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416097)

<a id="sym-416434"></a>

## GLTF::FAccessor::IsValidDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 310 · prototype

```
UE_API bool GLTF::FAccessor::IsValidDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416069)

<a id="sym-416435"></a>

## GLTF::FAccessor::CheckAccessorTypeForDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 311 · prototype

```
UE_API bool GLTF::FAccessor::CheckAccessorTypeForDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416066)

<a id="sym-416436"></a>

## GLTF::FAccessor::CheckNonQuantizedComponentTypeForDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 312 · prototype

```
UE_API bool GLTF::FAccessor::CheckNonQuantizedComponentTypeForDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416067)

<a id="sym-416437"></a>

## GLTF::FAccessor::CheckQuantizedComponentTypeForDataType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 313 · prototype

```
UE_API bool GLTF::FAccessor::CheckQuantizedComponentTypeForDataType(EMeshAttributeType MeshAttributeType,bool bMorphTargetProperty) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416068)

<a id="sym-416438"></a>

## GLTF::FAccessor::DataAt

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 315 · prototype

```
UE_API const uint8 * GLTF::FAccessor::DataAt(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416098)

<a id="sym-416439"></a>

## GLTF::FAccessor::UpdateUnsignedIntWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 318 · prototype

```
UE_API void GLTF::FAccessor::UpdateUnsignedIntWithSparse(uint32 Index,uint32 & Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416070)

Комментарий исходника

```
Sparse related helpers:
```

<a id="sym-416440"></a>

## GLTF::FAccessor::UpdateUnsignedInt16x4WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 319 · prototype

```
UE_API void GLTF::FAccessor::UpdateUnsignedInt16x4WithSparse(uint32 Index,uint16 Data[4]) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416071)

<a id="sym-416441"></a>

## GLTF::FAccessor::UpdateFloatWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 321 · prototype

```
UE_API void GLTF::FAccessor::UpdateFloatWithSparse(uint32 Index,float & Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416072)

<a id="sym-416442"></a>

## GLTF::FAccessor::UpdateVec2WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 322 · prototype

```
UE_API void GLTF::FAccessor::UpdateVec2WithSparse(uint32 Index,FVector2D & Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416073)

<a id="sym-416443"></a>

## GLTF::FAccessor::UpdateVec3WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 323 · prototype

```
UE_API void GLTF::FAccessor::UpdateVec3WithSparse(uint32 Index,FVector & Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416074)

<a id="sym-416444"></a>

## GLTF::FAccessor::UpdateVec4WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 324 · prototype

```
UE_API void GLTF::FAccessor::UpdateVec4WithSparse(uint32 Index,FVector4 & Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416075)

<a id="sym-416445"></a>

## GLTF::FAccessor::UpdateMat4WithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 326 · prototype

```
UE_API void GLTF::FAccessor::UpdateMat4WithSparse(uint32 Index,FMatrix & Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416076)

<a id="sym-416446"></a>

## GLTF::FAccessor::UpdateFloatArrayWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 328 · prototype

```
UE_API void GLTF::FAccessor::UpdateFloatArrayWithSparse(float * Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416077)

<a id="sym-416447"></a>

## GLTF::FAccessor::UpdateUnsignedIntArrayWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 329 · prototype

```
UE_API void GLTF::FAccessor::UpdateUnsignedIntArrayWithSparse(uint32 * Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416078)

<a id="sym-416448"></a>

## GLTF::FAccessor::UpdateArrayWithSparse

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAccessor.h, строка 332 · prototype

```
void GLTF::FAccessor::UpdateArrayWithSparse(ItemType * Data) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416079)

<a id="sym-416449"></a>

## GLTF::FAnimation::FTarget::FTarget

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAnimation.h, строка 36 · function

```
GLTF::FAnimation::FTarget::FTarget(const FNode & Node)
```

AST · строки 36–39

```
37 Инициализирует — : Node(Node)
38 Пустое тело функции.
```

<a id="sym-416450"></a>

## GLTF::FAnimation::FChannel::FChannel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAnimation.h, строка 49 · function

```
GLTF::FAnimation::FChannel::FChannel(const FNode & Node)
```

AST · строки 49–52

```
50 Инициализирует — : Target(Node)
51 Пустое тело функции.
```

<a id="sym-416451"></a>

## GLTF::FAnimation::FSampler::FSampler

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAnimation.h, строка 63 · function

```
GLTF::FAnimation::FSampler::FSampler(const FAccessor & Input,const FAccessor & Output)
```

AST · строки 63–68

```
64 Инициализирует — : Interpolation(EInterpolation::Linear) , Input(Input) , Output(Output)
67 Пустое тело функции.
```

<a id="sym-416452"></a>

## GLTF::FMetadata::GetExtraData

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 75 · prototype

```
const FExtraData * GLTF::FMetadata::GetExtraData(const FString & Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-416453"></a>

## GLTF::FAsset::Clear

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 126 · prototype

```
void GLTF::FAsset::Clear(uint32 BinBufferKBytes,uint32 ExtraBinBufferKBytes)
```

[Разбор связанной реализации](symbols-0417.md#sym-416123)

Комментарий исходника

```
Will clear the asset's buffers.

@param BinBufferKBytes - bytes to reserve for the bin chunk buffer.
@param ExtraBinBufferKBytes -  bytes to reserve for the extra binary buffer(eg. image, mime data, etc.)
@note Only reserves buffers if they had any existing data.
```

<a id="sym-416454"></a>

## GLTF::FAsset::GenerateNames

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 134 · prototype

```
void GLTF::FAsset::GenerateNames()
```

[Разбор связанной реализации](symbols-0417.md#sym-416124)

Комментарий исходника

```
Will generate names for any entities(nodes, meshes, etc.) that have the name field missing.
Is called from GLTF::FFileReader::ReadFile

@param Prefix - prefix to add to the entities name.
```

<a id="sym-416455"></a>

## GLTF::FAsset::GetRootNodes

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 141 · prototype

```
void GLTF::FAsset::GetRootNodes(TArray<int32> & NodeIndices)
```

[Разбор связанной реализации](symbols-0417.md#sym-416125)

Комментарий исходника

```
Finds the indices for the nodes which are root nodes.

@param NodeIndices - array with the results
```

<a id="sym-416456"></a>

## GLTF::FAsset::ValidationCheck

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 146 · prototype

```
EValidationCheck GLTF::FAsset::ValidationCheck() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416126)

Комментарий исходника

```
Returns EValidationCheck::Valid if the asset passes the post-import validation checks.
```

<a id="sym-416457"></a>

## GLTF::FAsset::CreateBuffersForAccessorIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 151 · prototype

```
FAccessor & GLTF::FAsset::CreateBuffersForAccessorIndex(uint32 AccessorIndex)
```

[Разбор связанной реализации](symbols-0417.md#sym-416130)

Комментарий исходника

```
Creates and sets up FBuffer and FBufferView for a given FAccessor (at the given index 'id')
```

<a id="sym-416458"></a>

## GLTF::ToString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 167 · prototype

```
const TCHAR * GLTF::ToString(EExtension Extension)
```

[Разбор связанной реализации](symbols-0417.md#sym-416129)

<a id="sym-416459"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetScenePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 171 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetScenePrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416109)

<a id="sym-416460"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetNodePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 172 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetNodePrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416110)

<a id="sym-416461"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetJointPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 173 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetJointPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416111)

<a id="sym-416462"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetTexturePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 174 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetTexturePrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416112)

<a id="sym-416463"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetCameraPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 175 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetCameraPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416113)

<a id="sym-416464"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetLightPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 176 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetLightPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416114)

<a id="sym-416465"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetMaterialPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 177 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetMaterialPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416115)

<a id="sym-416466"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetSkinPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 178 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetSkinPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416116)

<a id="sym-416467"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetAnimationPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 179 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetAnimationPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416117)

<a id="sym-416468"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetImagePrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 180 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetImagePrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416118)

<a id="sym-416469"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetMeshPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 181 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetMeshPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416119)

<a id="sym-416470"></a>

## GLTF::GLTFNodePrefixStaticHelper::GetIESPrefix

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFAsset.h, строка 182 · prototype

```
FString GLTF::GLTFNodePrefixStaticHelper::GetIESPrefix(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416120)

<a id="sym-416471"></a>

## IGLTFCoreModule::Get

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFCoreModule.h, строка 19 · function

```
IGLTFCoreModule & IGLTFCoreModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<IGLTFCoreModule>("GLTFCore")
```

<a id="sym-416472"></a>

## IGLTFCoreModule::IsAvailable

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFCoreModule.h, строка 29 · function

```
bool IGLTFCoreModule::IsAvailable()
```

AST · строки 29–32

```
31 Возвращает FModuleManager::Get().IsModuleLoaded("GLTFCore")
```

<a id="sym-416473"></a>

## GLTF::RuntimeWarningSeverity

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFLogger.h, строка 23 · prototype

```
EMessageSeverity GLTF::RuntimeWarningSeverity()
```

[Разбор связанной реализации](symbols-0417.md#sym-416264)

Комментарий исходника

```
There are certain warnings that we acknowledge and accept when running AutomationTests.
For that reason we want Display severity for these specific warnings when Automation is running.
For example not supported extension warnings are acknowledged and accepted when Automation is running,
but we want those shown still as warnings when running otherwise.
```

<a id="sym-416474"></a>

## GLTF::FBaseLogger::GetLogMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFLogger.h, строка 30 · prototype

```
const TArray<FLogMessage> & GLTF::FBaseLogger::GetLogMessages() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416475)

<a id="sym-416475"></a>

## GLTF::FBaseLogger::GetLogMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFLogger.h, строка 36 · function

```
const TArray<FLogMessage> & GLTF::FBaseLogger::GetLogMessages() const
```

Границы Ctags · строки 36–39

```
38 Возвращает Messages
```

<a id="sym-416476"></a>

## GLTF::FTextureTransform::FTextureTransform

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterial.h, строка 16 · function

```
GLTF::FTextureTransform::FTextureTransform()
```

AST · строки 16–21

```
18 Записывает в Offset[0] значение Offset[1] = 0.0f
19 Записывает в Scale[0] значение Scale[1] = 1.0f
20 Записывает в Rotation значение 0.0f
```

<a id="sym-416477"></a>

## GLTF::FTextureMap::FTextureMap

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterial.h, строка 32 · function

```
GLTF::FTextureMap::FTextureMap()
```

AST · строки 32–37

```
33 Инициализирует — : TextureIndex(INDEX_NONE) , TexCoord(0) , bHasTextureTransform(false)
36 Пустое тело функции.
```

<a id="sym-416478"></a>

## GLTF::FTextureMap::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterial.h, строка 39 · function

```
FMD5Hash GLTF::FTextureMap::GetHash() const
```

AST · строки 39–47

```
41 Объявляет — FMD5 MD5;
42 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&TextureIndex), sizeof(TextureIndex))
43 Вызывает MD5.Update(&TexCoord, sizeof(TexCoord))
44 Объявляет — FMD5Hash Hash;
45 Вызывает Hash.Set(MD5)
46 Возвращает Hash
```

<a id="sym-416479"></a>

## GLTF::FMaterial::FMaterial

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterial.h, строка 213 · function

```
GLTF::FMaterial::FMaterial(const FString & Name)
```

AST · строки 213–233

```
214 Инициализирует — : Name(Name) , BaseColorFactor {1.0f, 1.0f, 1.0f, 1.0f} , ShadingModel(EShadingModel::MetallicRoughness) , IOR(1.0f) , EmissiveStrength(1.0f) , NormalScale(1.f) , OcclusionStrength(1.f) , EmissiveFactor(FVector::ZeroVector) , bIsDoubleSided(false) , AlphaMode(EAlphaMode::Opaque) , AlphaCutoff(0.5f) , bIsUnlitShadingModel(false) , bHasClearCoat(false) , bHasSheen(false) , bHasTransmission(false) , bHasIOR(false) , bHasSpecular(false) , bHasEmissiveStrength(false)
232 Пустое тело функции.
```

<a id="sym-416480"></a>

## GLTF::FMaterial::IsOpaque

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterial.h, строка 235 · function

```
bool GLTF::FMaterial::IsOpaque() const
```

Результат определяет оператор == для левого операнда AlphaMode и правого операнда EAlphaMode::Opaque.

AST · строки 235–238

```
237 Возвращает AlphaMode == EAlphaMode::Opaque
```

<a id="sym-416481"></a>

## GLTF::FMaterial::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterial.h, строка 240 · prototype

```
FMD5Hash GLTF::FMaterial::GetHash() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416145)

<a id="sym-416482"></a>

## GLTF::ITextureElement::~ITextureElement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 39 · prototype

```
GLTF::ITextureElement::~ITextureElement()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-416483"></a>

## GLTF::FMaterialExpression::~FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 45 · prototype

```
GLTF::FMaterialExpression::~FMaterialExpression()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-416484"></a>

## GLTF::FMaterialExpression::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 47 · function

```
FMaterialExpressionInput * GLTF::FMaterialExpression::GetInput(int32 Index)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–50

```
49 Возвращает nullptr
```

<a id="sym-416485"></a>

## GLTF::FMaterialExpression::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 52 · function

```
int32 GLTF::FMaterialExpression::GetInputCount() const
```

AST · строки 52–55

```
54 Возвращает 0
```

<a id="sym-416486"></a>

## GLTF::FMaterialExpression::GetType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 57 · function

```
EMaterialExpressionType GLTF::FMaterialExpression::GetType() const
```

AST · строки 57–60

```
59 Возвращает Type
```

<a id="sym-416487"></a>

## GLTF::FMaterialExpression::IsA

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 63 · function

```
bool GLTF::FMaterialExpression::IsA() const
```

Результат определяет оператор == для левого операнда T и правого операнда Type.

AST · строки 63–66

```
65 Возвращает T == Type
```

<a id="sym-416488"></a>

## GLTF::FMaterialExpression::ConnectExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 68 · prototype

```
UE_API void GLTF::FMaterialExpression::ConnectExpression(FMaterialExpressionInput & ExpressionInput,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0417.md#sym-416295)

<a id="sym-416489"></a>

## GLTF::FMaterialExpression::FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 71 · prototype

```
UE_API GLTF::FMaterialExpression::FMaterialExpression()
```

[Разбор связанной реализации](symbols-0417.md#sym-416292)

<a id="sym-416490"></a>

## GLTF::FMaterialExpression::FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 72 · prototype

```
UE_API GLTF::FMaterialExpression::FMaterialExpression(const FMaterialExpression & Expr)
```

[Разбор связанной реализации](symbols-0417.md#sym-416293)

<a id="sym-416491"></a>

## GLTF::FMaterialExpression::FMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 73 · prototype

```
UE_API GLTF::FMaterialExpression::FMaterialExpression(int Type)
```

[Разбор связанной реализации](symbols-0417.md#sym-416294)

<a id="sym-416492"></a>

## GLTF::FMaterialExpressionInput::GetExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 84 · function

```
FMaterialExpression * GLTF::FMaterialExpressionInput::GetExpression()
```

AST · строки 84–87

```
86 Возвращает Expression
```

<a id="sym-416493"></a>

## GLTF::FMaterialExpressionInput::GetExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 89 · function

```
const FMaterialExpression * GLTF::FMaterialExpressionInput::GetExpression() const
```

AST · строки 89–92

```
91 Возвращает Expression
```

<a id="sym-416494"></a>

## GLTF::FMaterialExpressionInput::GetOutputIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 94 · function

```
int32 GLTF::FMaterialExpressionInput::GetOutputIndex() const
```

AST · строки 94–97

```
96 Возвращает OutputIndex
```

<a id="sym-416495"></a>

## GLTF::FMaterialExpressionInput::FMaterialExpressionInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 100 · prototype

```
UE_API GLTF::FMaterialExpressionInput::FMaterialExpressionInput(const FString & Name)
```

[Разбор связанной реализации](symbols-0417.md#sym-416291)

<a id="sym-416496"></a>

## GLTF::FMaterialExpressionParameter::~FMaterialExpressionParameter

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 116 · prototype

```
GLTF::FMaterialExpressionParameter::~FMaterialExpressionParameter()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-416497"></a>

## GLTF::FMaterialExpressionParameter::SetName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 118 · prototype

```
UE_API void GLTF::FMaterialExpressionParameter::SetName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0417.md#sym-416302)

<a id="sym-416498"></a>

## GLTF::FMaterialExpressionParameter::GetName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 119 · prototype

```
UE_API const TCHAR * GLTF::FMaterialExpressionParameter::GetName() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416303)

<a id="sym-416499"></a>

## GLTF::FMaterialExpressionParameter::SetGroupName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 120 · prototype

```
UE_API void GLTF::FMaterialExpressionParameter::SetGroupName(const TCHAR * GroupName)
```

[Разбор связанной реализации](symbols-0417.md#sym-416304)

<a id="sym-416500"></a>

## GLTF::FMaterialExpressionParameter::GetGroupName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 121 · prototype

```
UE_API const TCHAR * GLTF::FMaterialExpressionParameter::GetGroupName() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416305)

<a id="sym-416501"></a>

## GLTF::FMaterialExpressionParameter::FMaterialExpressionParameter

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 124 · prototype

```
UE_API GLTF::FMaterialExpressionParameter::FMaterialExpressionParameter(int Type)
```

[Разбор связанной реализации](symbols-0417.md#sym-416301)

<a id="sym-416502"></a>

## GLTF::FMaterialExpressionScalar::FMaterialExpressionScalar

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 139 · function

```
GLTF::FMaterialExpressionScalar::FMaterialExpressionScalar()
```

AST · строки 139–142

```
140 Инициализирует — : FMaterialExpressionParameter(Type)
141 Пустое тело функции.
```

<a id="sym-416503"></a>

## GLTF::FMaterialExpressionScalar::GetScalar

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 144 · function

```
float & GLTF::FMaterialExpressionScalar::GetScalar()
```

Границы Ctags · строки 144–147

```
146 Возвращает Scalar
```

<a id="sym-416504"></a>

## GLTF::FMaterialExpressionScalar::GetScalar

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 149 · function

```
float GLTF::FMaterialExpressionScalar::GetScalar() const
```

AST · строки 149–152

```
151 Возвращает Scalar
```

<a id="sym-416505"></a>

## GLTF::FMaterialExpressionColor::FMaterialExpressionColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 166 · prototype

```
UE_API GLTF::FMaterialExpressionColor::FMaterialExpressionColor()
```

[Разбор связанной реализации](symbols-0417.md#sym-416296)

<a id="sym-416506"></a>

## GLTF::FMaterialExpressionColor::GetColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 168 · function

```
FLinearColor & GLTF::FMaterialExpressionColor::GetColor()
```

Границы Ctags · строки 168–171

```
170 Возвращает Color
```

<a id="sym-416507"></a>

## GLTF::FMaterialExpressionColor::GetColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 173 · function

```
const FLinearColor & GLTF::FMaterialExpressionColor::GetColor() const
```

Границы Ctags · строки 173–176

```
175 Возвращает Color
```

<a id="sym-416508"></a>

## GLTF::FMaterialExpressionTexture::FMaterialExpressionTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 190 · prototype

```
UE_API GLTF::FMaterialExpressionTexture::FMaterialExpressionTexture()
```

[Разбор связанной реализации](symbols-0417.md#sym-416297)

<a id="sym-416509"></a>

## GLTF::FMaterialExpressionTexture::SetTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 192 · function

```
void GLTF::FMaterialExpressionTexture::SetTexture(ITextureElement * InTexture)
```

Выполняет присваивание Texture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в Texture значение InTexture
```

<a id="sym-416510"></a>

## GLTF::FMaterialExpressionTexture::GetTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 197 · function

```
ITextureElement * GLTF::FMaterialExpressionTexture::GetTexture() const
```

AST · строки 197–200

```
199 Возвращает Texture
```

<a id="sym-416511"></a>

## GLTF::FMaterialExpressionTexture::GetInputCoordinate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 202 · function

```
FMaterialExpressionInput & GLTF::FMaterialExpressionTexture::GetInputCoordinate()
```

Границы Ctags · строки 202–205

```
204 Возвращает InputCoordinate
```

<a id="sym-416512"></a>

## GLTF::FMaterialExpressionTexture::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 207 · prototype

```
UE_API FMaterialExpressionInput * GLTF::FMaterialExpressionTexture::GetInput(int32 Index)
```

[Разбор связанной реализации](symbols-0417.md#sym-416306)

<a id="sym-416513"></a>

## GLTF::FMaterialExpressionTexture::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 208 · prototype

```
UE_API int32 GLTF::FMaterialExpressionTexture::GetInputCount() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416307)

<a id="sym-416514"></a>

## GLTF::FMaterialExpressionTextureCoordinate::FMaterialExpressionTextureCoordinate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 223 · prototype

```
UE_API GLTF::FMaterialExpressionTextureCoordinate::FMaterialExpressionTextureCoordinate()
```

[Разбор связанной реализации](symbols-0417.md#sym-416298)

<a id="sym-416515"></a>

## GLTF::FMaterialExpressionTextureCoordinate::SetCoordinateIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 225 · function

```
void GLTF::FMaterialExpressionTextureCoordinate::SetCoordinateIndex(int32 InCoordinateIndex)
```

Выполняет присваивание CoordinateIndex из InCoordinateIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в CoordinateIndex значение InCoordinateIndex
```

<a id="sym-416516"></a>

## GLTF::FMaterialExpressionTextureCoordinate::GetCoordinateIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 230 · function

```
int32 GLTF::FMaterialExpressionTextureCoordinate::GetCoordinateIndex() const
```

AST · строки 230–233

```
232 Возвращает CoordinateIndex
```

<a id="sym-416517"></a>

## GLTF::FMaterialExpressionGeneric::FMaterialExpressionGeneric

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 247 · prototype

```
UE_API GLTF::FMaterialExpressionGeneric::FMaterialExpressionGeneric()
```

[Разбор связанной реализации](symbols-0417.md#sym-416299)

<a id="sym-416518"></a>

## GLTF::FMaterialExpressionGeneric::SetExpressionName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 249 · function

```
void GLTF::FMaterialExpressionGeneric::SetExpressionName(const TCHAR * InExpressionName)
```

Выполняет присваивание ExpressionName из InExpressionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в ExpressionName значение InExpressionName
```

<a id="sym-416519"></a>

## GLTF::FMaterialExpressionGeneric::GetExpressionName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 254 · function

```
const TCHAR * GLTF::FMaterialExpressionGeneric::GetExpressionName() const
```

AST · строки 254–257

```
256 Возвращает *ExpressionName
```

<a id="sym-416520"></a>

## GLTF::FMaterialExpressionGeneric::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 259 · prototype

```
UE_API FMaterialExpressionInput * GLTF::FMaterialExpressionGeneric::GetInput(int32 Index)
```

[Разбор связанной реализации](symbols-0417.md#sym-416308)

<a id="sym-416521"></a>

## GLTF::FMaterialExpressionGeneric::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 260 · prototype

```
UE_API int32 GLTF::FMaterialExpressionGeneric::GetInputCount() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416309)

<a id="sym-416522"></a>

## GLTF::FMaterialExpressionGeneric::SetBoolProperty

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 262 · function

```
void GLTF::FMaterialExpressionGeneric::SetBoolProperty(const TCHAR * Name,bool Value)
```

Передаёт управление BoolProperties.Add с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает BoolProperties.Add(Name, Value)
```

<a id="sym-416523"></a>

## GLTF::FMaterialExpressionGeneric::SetFloatProperty

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 267 · function

```
void GLTF::FMaterialExpressionGeneric::SetFloatProperty(const TCHAR * Name,float Value)
```

Передаёт управление FloatProperties.Add с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает FloatProperties.Add(Name, Value)
```

<a id="sym-416524"></a>

## GLTF::FMaterialExpressionGeneric::GetBoolProperties

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 272 · function

```
const TMap<FString,bool> & GLTF::FMaterialExpressionGeneric::GetBoolProperties() const
```

Границы Ctags · строки 272–275

```
274 Возвращает BoolProperties
```

<a id="sym-416525"></a>

## GLTF::FMaterialExpressionGeneric::GetFloatProperties

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 277 · function

```
const TMap<FString,float> & GLTF::FMaterialExpressionGeneric::GetFloatProperties() const
```

Границы Ctags · строки 277–280

```
279 Возвращает FloatProperties
```

<a id="sym-416526"></a>

## GLTF::FMaterialExpressionFunctionCall::FMaterialExpressionFunctionCall

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 298 · prototype

```
UE_API GLTF::FMaterialExpressionFunctionCall::FMaterialExpressionFunctionCall()
```

[Разбор связанной реализации](symbols-0417.md#sym-416300)

<a id="sym-416527"></a>

## GLTF::FMaterialExpressionFunctionCall::SetFunctionPathName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 300 · function

```
void GLTF::FMaterialExpressionFunctionCall::SetFunctionPathName(const TCHAR * InFunctionPathName)
```

Выполняет присваивание FunctionPathName из InFunctionPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в FunctionPathName значение InFunctionPathName
```

<a id="sym-416528"></a>

## GLTF::FMaterialExpressionFunctionCall::GetFunctionPathName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 305 · function

```
const TCHAR * GLTF::FMaterialExpressionFunctionCall::GetFunctionPathName() const
```

AST · строки 305–308

```
307 Возвращает *FunctionPathName
```

<a id="sym-416529"></a>

## GLTF::FMaterialExpressionFunctionCall::GetInput

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 310 · prototype

```
UE_API FMaterialExpressionInput * GLTF::FMaterialExpressionFunctionCall::GetInput(int32 Index)
```

[Разбор связанной реализации](symbols-0417.md#sym-416310)

<a id="sym-416530"></a>

## GLTF::FMaterialExpressionFunctionCall::GetInputCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 311 · prototype

```
UE_API int32 GLTF::FMaterialExpressionFunctionCall::GetInputCount() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416311)

<a id="sym-416531"></a>

## GLTF::FMaterialElement::FMaterialElement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 321 · prototype

```
UE_API GLTF::FMaterialElement::FMaterialElement(const FString & Name)
```

[Разбор связанной реализации](symbols-0417.md#sym-416312)

<a id="sym-416532"></a>

## GLTF::FMaterialElement::~FMaterialElement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 322 · prototype

```
UE_API GLTF::FMaterialElement::~FMaterialElement()
```

[Разбор связанной реализации](symbols-0417.md#sym-416313)

<a id="sym-416533"></a>

## GLTF::FMaterialElement::GetBlendMode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 324 · prototype

```
int GLTF::FMaterialElement::GetBlendMode() const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416534"></a>

## GLTF::FMaterialElement::SetBlendMode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 325 · prototype

```
void GLTF::FMaterialElement::SetBlendMode(int InBlendMode)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416535"></a>

## GLTF::FMaterialElement::GetTwoSided

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 326 · prototype

```
bool GLTF::FMaterialElement::GetTwoSided() const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416536"></a>

## GLTF::FMaterialElement::SetTwoSided

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 327 · prototype

```
void GLTF::FMaterialElement::SetTwoSided(bool bTwoSided)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416537"></a>

## GLTF::FMaterialElement::GetIsThinSurface

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 328 · prototype

```
bool GLTF::FMaterialElement::GetIsThinSurface() const
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416538"></a>

## GLTF::FMaterialElement::SetIsThinSurface

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 329 · prototype

```
void GLTF::FMaterialElement::SetIsThinSurface(bool bIsThinSurface)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416539"></a>

## GLTF::FMaterialElement::SetShadingModel

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 330 · prototype

```
void GLTF::FMaterialElement::SetShadingModel(EGLTFMaterialShadingModel InShadingModel)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416540"></a>

## GLTF::FMaterialElement::SetTranslucencyLightingMode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 331 · prototype

```
void GLTF::FMaterialElement::SetTranslucencyLightingMode(int InLightingMode)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416541"></a>

## GLTF::FMaterialElement::Finalize

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 333 · prototype

```
void GLTF::FMaterialElement::Finalize()
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416542"></a>

## GLTF::FMaterialElement::GetGLTFMaterialHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 335 · prototype

```
UE_API FMD5Hash GLTF::FMaterialElement::GetGLTFMaterialHash() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416314)

<a id="sym-416543"></a>

## GLTF::FMaterialElement::SetGLTFMaterialHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 336 · prototype

```
UE_API void GLTF::FMaterialElement::SetGLTFMaterialHash(FMD5Hash Hash)
```

[Разбор связанной реализации](symbols-0417.md#sym-416315)

<a id="sym-416544"></a>

## GLTF::FMaterialElement::GetName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 338 · prototype

```
const FString & GLTF::FMaterialElement::GetName() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416561)

<a id="sym-416545"></a>

## GLTF::FMaterialElement::GetBaseColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 340 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetBaseColor()
```

[Разбор связанной реализации](symbols-0417.md#sym-416562)

<a id="sym-416546"></a>

## GLTF::FMaterialElement::GetMetallic

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 341 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetMetallic()
```

[Разбор связанной реализации](symbols-0417.md#sym-416563)

<a id="sym-416547"></a>

## GLTF::FMaterialElement::GetSpecular

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 342 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetSpecular()
```

[Разбор связанной реализации](symbols-0417.md#sym-416564)

<a id="sym-416548"></a>

## GLTF::FMaterialElement::GetRoughness

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 343 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetRoughness()
```

[Разбор связанной реализации](symbols-0417.md#sym-416565)

<a id="sym-416549"></a>

## GLTF::FMaterialElement::GetEmissiveColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 344 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetEmissiveColor()
```

[Разбор связанной реализации](symbols-0417.md#sym-416566)

<a id="sym-416550"></a>

## GLTF::FMaterialElement::GetOpacity

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 345 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetOpacity()
```

[Разбор связанной реализации](symbols-0417.md#sym-416567)

<a id="sym-416551"></a>

## GLTF::FMaterialElement::GetNormal

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 346 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetNormal()
```

[Разбор связанной реализации](symbols-0417.md#sym-416568)

<a id="sym-416552"></a>

## GLTF::FMaterialElement::GetWorldDisplacement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 347 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetWorldDisplacement()
```

[Разбор связанной реализации](symbols-0417.md#sym-416569)

<a id="sym-416553"></a>

## GLTF::FMaterialElement::GetRefraction

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 348 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetRefraction()
```

[Разбор связанной реализации](symbols-0417.md#sym-416570)

<a id="sym-416554"></a>

## GLTF::FMaterialElement::GetAmbientOcclusion

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 349 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetAmbientOcclusion()
```

[Разбор связанной реализации](symbols-0417.md#sym-416571)

<a id="sym-416555"></a>

## GLTF::FMaterialElement::GetClearCoat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 350 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetClearCoat()
```

[Разбор связанной реализации](symbols-0417.md#sym-416572)

<a id="sym-416556"></a>

## GLTF::FMaterialElement::GetClearCoatRoughness

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 351 · prototype

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetClearCoatRoughness()
```

[Разбор связанной реализации](symbols-0417.md#sym-416573)

<a id="sym-416557"></a>

## GLTF::FMaterialElement::GetExpressionsCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 353 · prototype

```
UE_API int32 GLTF::FMaterialElement::GetExpressionsCount() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416316)

<a id="sym-416558"></a>

## GLTF::FMaterialElement::GetExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 354 · prototype

```
UE_API FMaterialExpression * GLTF::FMaterialElement::GetExpression(int32 Index)
```

[Разбор связанной реализации](symbols-0417.md#sym-416317)

<a id="sym-416559"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 356 · prototype

```
UE_API FMaterialExpression * GLTF::FMaterialElement::AddMaterialExpression(EMaterialExpressionType ExpressionType)
```

[Разбор связанной реализации](symbols-0417.md#sym-416318)

<a id="sym-416560"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 358 · prototype

```
T * GLTF::FMaterialElement::AddMaterialExpression()
```

Реализация для этой записи пока не установлена.

<a id="sym-416561"></a>

## GLTF::FMaterialElement::GetName

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 385 · function

```
const FString & GLTF::FMaterialElement::GetName() const
```

Границы Ctags · строки 385–388

```
387 Возвращает Name
```

<a id="sym-416562"></a>

## GLTF::FMaterialElement::GetBaseColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 390 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetBaseColor()
```

Границы Ctags · строки 390–393

```
392 Возвращает BaseColor
```

<a id="sym-416563"></a>

## GLTF::FMaterialElement::GetMetallic

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 394 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetMetallic()
```

Границы Ctags · строки 394–397

```
396 Возвращает Metallic
```

<a id="sym-416564"></a>

## GLTF::FMaterialElement::GetSpecular

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 398 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetSpecular()
```

Границы Ctags · строки 398–401

```
400 Возвращает Specular
```

<a id="sym-416565"></a>

## GLTF::FMaterialElement::GetRoughness

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 402 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetRoughness()
```

Границы Ctags · строки 402–405

```
404 Возвращает Roughness
```

<a id="sym-416566"></a>

## GLTF::FMaterialElement::GetEmissiveColor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 406 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetEmissiveColor()
```

Границы Ctags · строки 406–409

```
408 Возвращает EmissiveColor
```

<a id="sym-416567"></a>

## GLTF::FMaterialElement::GetOpacity

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 410 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetOpacity()
```

Границы Ctags · строки 410–413

```
412 Возвращает Opacity
```

<a id="sym-416568"></a>

## GLTF::FMaterialElement::GetNormal

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 414 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetNormal()
```

Границы Ctags · строки 414–417

```
416 Возвращает Normal
```

<a id="sym-416569"></a>

## GLTF::FMaterialElement::GetWorldDisplacement

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 418 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetWorldDisplacement()
```

Границы Ctags · строки 418–421

```
420 Возвращает WorldDisplacement
```

<a id="sym-416570"></a>

## GLTF::FMaterialElement::GetRefraction

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 422 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetRefraction()
```

Границы Ctags · строки 422–425

```
424 Возвращает Refraction
```

<a id="sym-416571"></a>

## GLTF::FMaterialElement::GetAmbientOcclusion

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 426 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetAmbientOcclusion()
```

Границы Ctags · строки 426–429

```
428 Возвращает AmbientOcclusion
```

<a id="sym-416572"></a>

## GLTF::FMaterialElement::GetClearCoat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 430 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetClearCoat()
```

Границы Ctags · строки 430–433

```
432 Возвращает ClearCoat
```

<a id="sym-416573"></a>

## GLTF::FMaterialElement::GetClearCoatRoughness

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 434 · function

```
FMaterialExpressionInput & GLTF::FMaterialElement::GetClearCoatRoughness()
```

Границы Ctags · строки 434–437

```
436 Возвращает ClearCoatRoughness
```

<a id="sym-416574"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 440 · function

```
FMaterialExpressionScalar * GLTF::FMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 440–443

```
442 Возвращает static_cast<FMaterialExpressionScalar*>(AddMaterialExpression(EMaterialExpressionType(FMaterialExpressionScalar::Type)))
```

<a id="sym-416575"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 446 · function

```
FMaterialExpressionColor * GLTF::FMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 446–449

```
448 Возвращает static_cast<FMaterialExpressionColor*>(AddMaterialExpression(EMaterialExpressionType(FMaterialExpressionColor::Type)))
```

<a id="sym-416576"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 452 · function

```
FMaterialExpressionTexture * GLTF::FMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 452–455

```
454 Возвращает static_cast<FMaterialExpressionTexture*>(AddMaterialExpression(EMaterialExpressionType(FMaterialExpressionTexture::Type)))
```

<a id="sym-416577"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 458 · function

```
FMaterialExpressionTextureCoordinate * GLTF::FMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 458–462

```
460 Возвращает static_cast<FMaterialExpressionTextureCoordinate*>( AddMaterialExpression(EMaterialExpressionType(FMaterialExpressionTextureCoordinate::Type)))
```

<a id="sym-416578"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 465 · function

```
FMaterialExpressionFunctionCall * GLTF::FMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 465–468

```
467 Возвращает static_cast<FMaterialExpressionFunctionCall*>(AddMaterialExpression(EMaterialExpressionType(FMaterialExpressionFunctionCall::Type)))
```

<a id="sym-416579"></a>

## GLTF::FMaterialElement::AddMaterialExpression

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialExpressions.h, строка 471 · function

```
FMaterialExpressionGeneric * GLTF::FMaterialElement::AddMaterialExpression()
```

Границы Ctags · строки 471–474

```
473 Возвращает static_cast<FMaterialExpressionGeneric*>(AddMaterialExpression(EMaterialExpressionType(FMaterialExpressionGeneric::Type)))
```

<a id="sym-416580"></a>

## GLTF::ITextureFactory::~ITextureFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 30 · prototype

```
GLTF::ITextureFactory::~ITextureFactory()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-416581"></a>

## GLTF::ITextureFactory::CreateTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 32 · prototype

```
ITextureElement * GLTF::ITextureFactory::CreateTexture(const GLTF::FTexture & Texture,UObject * ParentPackage,EObjectFlags Flags,GLTF::ETextureMode TextureMode)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416582"></a>

## GLTF::ITextureFactory::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 34 · prototype

```
void GLTF::ITextureFactory::CleanUp()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416583"></a>

## GLTF::IMaterialElementFactory::~IMaterialElementFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 40 · prototype

```
GLTF::IMaterialElementFactory::~IMaterialElementFactory()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-416584"></a>

## GLTF::IMaterialElementFactory::CreateMaterial

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 42 · prototype

```
FMaterialElement * GLTF::IMaterialElementFactory::CreateMaterial(const TCHAR * Name,UObject * ParentPackage,EObjectFlags Flags)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-416585"></a>

## GLTF::FMaterialFactory::FMaterialFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 48 · prototype

```
UE_API GLTF::FMaterialFactory::FMaterialFactory(IMaterialElementFactory * MaterialElementFactory,ITextureFactory * TextureFactory)
```

[Разбор связанной реализации](symbols-0417.md#sym-416345)

<a id="sym-416586"></a>

## GLTF::FMaterialFactory::~FMaterialFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 49 · prototype

```
UE_API GLTF::FMaterialFactory::~FMaterialFactory()
```

[Разбор связанной реализации](symbols-0417.md#sym-416346)

<a id="sym-416587"></a>

## GLTF::FMaterialFactory::CreateMaterials

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 51 · prototype

```
UE_API const TArray<FMaterialElement * > & GLTF::FMaterialFactory::CreateMaterials(const GLTF::FAsset & Asset,UObject * ParentPackage,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0417.md#sym-416347)

<a id="sym-416588"></a>

## GLTF::FMaterialFactory::GetLogMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 53 · prototype

```
UE_API const TArray<FLogMessage> & GLTF::FMaterialFactory::GetLogMessages() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416348)

<a id="sym-416589"></a>

## GLTF::FMaterialFactory::GetMaterials

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 54 · prototype

```
UE_API const TArray<FMaterialElement * > & GLTF::FMaterialFactory::GetMaterials() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416349)

<a id="sym-416590"></a>

## GLTF::FMaterialFactory::GetMaterialElementFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 56 · prototype

```
UE_API IMaterialElementFactory & GLTF::FMaterialFactory::GetMaterialElementFactory()
```

[Разбор связанной реализации](symbols-0417.md#sym-416350)

<a id="sym-416591"></a>

## GLTF::FMaterialFactory::GetTextureFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 57 · prototype

```
UE_API ITextureFactory & GLTF::FMaterialFactory::GetTextureFactory()
```

[Разбор связанной реализации](symbols-0417.md#sym-416351)

<a id="sym-416592"></a>

## GLTF::FMaterialFactory::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMaterialFactory.h, строка 59 · prototype

```
UE_API void GLTF::FMaterialFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0417.md#sym-416352)

<a id="sym-416593"></a>

## GLTF::FTriangle::FTriangle

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 18 · function

```
GLTF::FTriangle::FTriangle()
```

AST · строки 18–23

```
19 Инициализирует — : A(0) , B(0) , C(0)
22 Пустое тело функции.
```

<a id="sym-416594"></a>

## GLTF::FJointInfluence::FJointInfluence

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 31 · function

```
GLTF::FJointInfluence::FJointInfluence(const FVector4 & InWeight)
```

AST · строки 31–35

```
32 Инициализирует — : Weight(InWeight) , ID {0, 0, 0, 0}
34 Пустое тело функции.
```

<a id="sym-416595"></a>

## GLTF::FAttributeAccessors::FAttributeAccessors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 47 · prototype

```
GLTF::FAttributeAccessors::FAttributeAccessors(const TArray<TPair<EMeshAttributeType,FAccessor &>> & InAttributeAccessors,bool bInMorphTarget)
```

[Разбор связанной реализации](symbols-0417.md#sym-416147)

Комментарий исходника

```
Expects elements in the exact same order as the EMeshAttributeType.
```

<a id="sym-416596"></a>

## GLTF::FAttributeAccessors::HasAttributeAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 50 · prototype

```
bool GLTF::FAttributeAccessors::HasAttributeAccessor(const EMeshAttributeType & Type) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416148)

<a id="sym-416597"></a>

## GLTF::FAttributeAccessors::GetAttributeAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 51 · prototype

```
const FAccessor & GLTF::FAttributeAccessors::GetAttributeAccessor(const EMeshAttributeType & Type) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416149)

<a id="sym-416598"></a>

## GLTF::FAttributeAccessors::AreAttributeAccessorsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 53 · prototype

```
bool GLTF::FAttributeAccessors::AreAttributeAccessorsValid(bool & bHasData,uint32 ExpectedElementCount) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416150)

<a id="sym-416599"></a>

## GLTF::FAttributeAccessors::HashAttributes

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 55 · prototype

```
void GLTF::FAttributeAccessors::HashAttributes(FMD5 & MD5) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416151)

<a id="sym-416600"></a>

## GLTF::FMorphTarget::FMorphTarget

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 64 · prototype

```
GLTF::FMorphTarget::FMorphTarget(const TArray<TPair<EMeshAttributeType,FAccessor &>> & InAttributeAccessors)
```

[Разбор связанной реализации](symbols-0417.md#sym-416153)

<a id="sym-416601"></a>

## GLTF::FMorphTarget::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 66 · prototype

```
bool GLTF::FMorphTarget::IsValid(uint32 ExpectedElementCount) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416154)

<a id="sym-416602"></a>

## GLTF::FMorphTarget::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 67 · prototype

```
FMD5Hash GLTF::FMorphTarget::GetHash() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416155)

<a id="sym-416603"></a>

## GLTF::FMorphTarget::HasPositionDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 69 · function

```
bool GLTF::FMorphTarget::HasPositionDisplacements() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::POSITION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает HasAttributeAccessor(EMeshAttributeType::POSITION)
```

<a id="sym-416604"></a>

## GLTF::FMorphTarget::GetPositionDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 70 · prototype

```
void GLTF::FMorphTarget::GetPositionDisplacements(TArray<FVector3f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416156)

<a id="sym-416605"></a>

## GLTF::FMorphTarget::GetNumberOfPositionDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 71 · prototype

```
int32 GLTF::FMorphTarget::GetNumberOfPositionDisplacements() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416157)

<a id="sym-416606"></a>

## GLTF::FMorphTarget::HasNormalDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 73 · function

```
bool GLTF::FMorphTarget::HasNormalDisplacements() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::NORMAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает HasAttributeAccessor(EMeshAttributeType::NORMAL)
```

<a id="sym-416607"></a>

## GLTF::FMorphTarget::GetNormalDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 74 · prototype

```
void GLTF::FMorphTarget::GetNormalDisplacements(TArray<FVector3f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416158)

<a id="sym-416608"></a>

## GLTF::FMorphTarget::GetNumberOfNormalDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 75 · prototype

```
int32 GLTF::FMorphTarget::GetNumberOfNormalDisplacements() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416159)

<a id="sym-416609"></a>

## GLTF::FMorphTarget::HasTangentDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 77 · function

```
bool GLTF::FMorphTarget::HasTangentDisplacements() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::TANGENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает HasAttributeAccessor(EMeshAttributeType::TANGENT)
```

<a id="sym-416610"></a>

## GLTF::FMorphTarget::GetTangentDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 78 · prototype

```
void GLTF::FMorphTarget::GetTangentDisplacements(TArray<FVector4f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416160)

<a id="sym-416611"></a>

## GLTF::FMorphTarget::GetNumberOfTangentDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 79 · prototype

```
int32 GLTF::FMorphTarget::GetNumberOfTangentDisplacements() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416161)

<a id="sym-416612"></a>

## GLTF::FMorphTarget::HasTexCoordDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 81 · prototype

```
bool GLTF::FMorphTarget::HasTexCoordDisplacements(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416162)

<a id="sym-416613"></a>

## GLTF::FMorphTarget::GetTexCoordDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 82 · prototype

```
void GLTF::FMorphTarget::GetTexCoordDisplacements(uint32 Index,TArray<FVector2f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416163)

<a id="sym-416614"></a>

## GLTF::FMorphTarget::GetNumberOfTexCoordDisplacements

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 83 · prototype

```
int32 GLTF::FMorphTarget::GetNumberOfTexCoordDisplacements(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416164)

<a id="sym-416615"></a>

## GLTF::FMorphTarget::HasColorDeltas

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 85 · function

```
bool GLTF::FMorphTarget::HasColorDeltas() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::COLOR_0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает HasAttributeAccessor(EMeshAttributeType::COLOR_0)
```

<a id="sym-416616"></a>

## GLTF::FMorphTarget::GetColorDeltas

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 86 · prototype

```
void GLTF::FMorphTarget::GetColorDeltas(TArray<FVector4f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416165)

<a id="sym-416617"></a>

## GLTF::FMorphTarget::GetNumberOfColorDeltas

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 87 · prototype

```
int32 GLTF::FMorphTarget::GetNumberOfColorDeltas() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416166)

<a id="sym-416618"></a>

## GLTF::FPrimitive::ToString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 109 · prototype

```
FString GLTF::FPrimitive::ToString(const EMode & Mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-416619"></a>

## GLTF::FPrimitive::FPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 117 · prototype

```
GLTF::FPrimitive::FPrimitive(EMode InMode,int32 InMaterial,const FAccessor & InIndices,const TArray<TPair<EMeshAttributeType,FAccessor &>> & InAttributeAccessors)
```

[Разбор связанной реализации](symbols-0417.md#sym-416168)

<a id="sym-416620"></a>

## GLTF::FPrimitive::GenerateIsValidCache

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 119 · prototype

```
void GLTF::FPrimitive::GenerateIsValidCache()
```

[Разбор связанной реализации](symbols-0417.md#sym-416169)

<a id="sym-416621"></a>

## GLTF::FPrimitive::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 120 · prototype

```
bool GLTF::FPrimitive::IsValid() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416170)

<a id="sym-416622"></a>

## GLTF::FPrimitive::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 121 · prototype

```
FMD5Hash GLTF::FPrimitive::GetHash() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416172)

<a id="sym-416623"></a>

## GLTF::FPrimitive::HasPositions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 123 · function

```
bool GLTF::FPrimitive::HasPositions() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::POSITION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает HasAttributeAccessor(EMeshAttributeType::POSITION)
```

<a id="sym-416624"></a>

## GLTF::FPrimitive::HasNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 124 · function

```
bool GLTF::FPrimitive::HasNormals() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::NORMAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает HasAttributeAccessor(EMeshAttributeType::NORMAL)
```

<a id="sym-416625"></a>

## GLTF::FPrimitive::HasTangents

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 125 · function

```
bool GLTF::FPrimitive::HasTangents() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::TANGENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает HasAttributeAccessor(EMeshAttributeType::TANGENT)
```

<a id="sym-416626"></a>

## GLTF::FPrimitive::HasTexCoords

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 126 · prototype

```
bool GLTF::FPrimitive::HasTexCoords(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416174)

<a id="sym-416627"></a>

## GLTF::FPrimitive::HasColors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 127 · function

```
bool GLTF::FPrimitive::HasColors() const
```

Возвращает результат HasAttributeAccessor с аргументами EMeshAttributeType::COLOR_0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает HasAttributeAccessor(EMeshAttributeType::COLOR_0)
```

<a id="sym-416628"></a>

## GLTF::FPrimitive::HasJointWeights

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 128 · function

```
bool GLTF::FPrimitive::HasJointWeights() const
```

AST · строки 128–128

```
128 Возвращает HasAttributeAccessor(EMeshAttributeType::JOINTS_0) && HasAttributeAccessor(EMeshAttributeType::WEIGHTS_0)
```

<a id="sym-416629"></a>

## GLTF::FPrimitive::GetPositions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 130 · prototype

```
void GLTF::FPrimitive::GetPositions(TArray<FVector3f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416175)

<a id="sym-416630"></a>

## GLTF::FPrimitive::GetNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 131 · prototype

```
void GLTF::FPrimitive::GetNormals(TArray<FVector3f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416176)

<a id="sym-416631"></a>

## GLTF::FPrimitive::GetTangents

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 132 · prototype

```
void GLTF::FPrimitive::GetTangents(TArray<FVector4f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416177)

<a id="sym-416632"></a>

## GLTF::FPrimitive::GetTexCoords

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 133 · prototype

```
void GLTF::FPrimitive::GetTexCoords(uint32 Index,TArray<FVector2f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416178)

<a id="sym-416633"></a>

## GLTF::FPrimitive::GetColors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 134 · prototype

```
void GLTF::FPrimitive::GetColors(TArray<FVector4f> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416179)

<a id="sym-416634"></a>

## GLTF::FPrimitive::GetJointInfluences

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 135 · prototype

```
void GLTF::FPrimitive::GetJointInfluences(TArray<FJointInfluence> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416180)

<a id="sym-416635"></a>

## GLTF::FPrimitive::TriangleVerts

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 137 · prototype

```
FTriangle GLTF::FPrimitive::TriangleVerts(uint32 T) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416181)

<a id="sym-416636"></a>

## GLTF::FPrimitive::GetTriangleIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 138 · prototype

```
void GLTF::FPrimitive::GetTriangleIndices(TArray<uint32> & Buffer) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416182)

<a id="sym-416637"></a>

## GLTF::FPrimitive::VertexCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 140 · prototype

```
uint32 GLTF::FPrimitive::VertexCount() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416183)

<a id="sym-416638"></a>

## GLTF::FPrimitive::TriangleCount

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 141 · prototype

```
uint32 GLTF::FPrimitive::TriangleCount() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416184)

<a id="sym-416639"></a>

## GLTF::FPrimitive::GetIndicesAccessorIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 147 · function

```
uint32 GLTF::FPrimitive::GetIndicesAccessorIndex()
```

AST · строки 147–147

```
147 Возвращает Indices.AccessorIndex
```

<a id="sym-416640"></a>

## GLTF::FPrimitive::GetAttributeAccessorIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 148 · function

```
uint32 GLTF::FPrimitive::GetAttributeAccessorIndex(const EMeshAttributeType & Type)
```

AST · строки 148–148

```
148 Возвращает GetAttributeAccessor(Type).AccessorIndex
```

<a id="sym-416641"></a>

## GLTF::FPrimitive::IsValidPrivate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 151 · prototype

```
bool GLTF::FPrimitive::IsValidPrivate() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416171)

<a id="sym-416642"></a>

## GLTF::FMesh::HasNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 173 · prototype

```
bool GLTF::FMesh::HasNormals() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416652)

<a id="sym-416643"></a>

## GLTF::FMesh::HasTangents

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 174 · prototype

```
bool GLTF::FMesh::HasTangents() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416654)

<a id="sym-416644"></a>

## GLTF::FMesh::HasTexCoords

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 175 · prototype

```
bool GLTF::FMesh::HasTexCoords(uint32 Index) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416656)

<a id="sym-416645"></a>

## GLTF::FMesh::HasColors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 176 · prototype

```
bool GLTF::FMesh::HasColors() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416658)

<a id="sym-416646"></a>

## GLTF::FMesh::HasJointWeights

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 177 · prototype

```
bool GLTF::FMesh::HasJointWeights() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416660)

<a id="sym-416647"></a>

## GLTF::FMesh::GenerateIsValidCache

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 179 · prototype

```
void GLTF::FMesh::GenerateIsValidCache(bool GenerateIsValidCacheForPrimitives=true)
```

[Разбор связанной реализации](symbols-0417.md#sym-416662)

<a id="sym-416648"></a>

## GLTF::FMesh::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 180 · prototype

```
bool GLTF::FMesh::IsValid() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416663)

<a id="sym-416649"></a>

## GLTF::FMesh::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 181 · prototype

```
FMD5Hash GLTF::FMesh::GetHash() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416185)

<a id="sym-416650"></a>

## GLTF::FMesh::NumberOfMorphTargetsPerPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 183 · prototype

```
int32 GLTF::FMesh::NumberOfMorphTargetsPerPrimitive() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416186)

<a id="sym-416651"></a>

## GLTF::FMesh::IsValidPrivate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 186 · prototype

```
bool GLTF::FMesh::IsValidPrivate() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416664)

<a id="sym-416652"></a>

## GLTF::FMesh::HasNormals

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 193 · function

```
bool GLTF::FMesh::HasNormals() const
```

AST · строки 193–196

```
195 Возвращает Primitives.FindByPredicate([](const FPrimitive& Prim) { return Prim.HasNormals(); }) != nullptr
```

<a id="sym-416653"></a>

## GLTF::FMesh::HasNormals::__anonef1804920102

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 195 · function

```
GLTF::FMesh::HasNormals::__anonef1804920102(const FPrimitive& Prim)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — []
195 Возвращает Prim.HasNormals()
```

<a id="sym-416654"></a>

## GLTF::FMesh::HasTangents

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 198 · function

```
bool GLTF::FMesh::HasTangents() const
```

AST · строки 198–201

```
200 Возвращает Primitives.FindByPredicate([](const FPrimitive& Prim) { return Prim.HasTangents(); }) != nullptr
```

<a id="sym-416655"></a>

## GLTF::FMesh::HasTangents::__anonef1804920202

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 200 · function

```
GLTF::FMesh::HasTangents::__anonef1804920202(const FPrimitive& Prim)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает Prim.HasTangents()
```

<a id="sym-416656"></a>

## GLTF::FMesh::HasTexCoords

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 203 · function

```
bool GLTF::FMesh::HasTexCoords(uint32 Index) const
```

AST · строки 203–206

```
205 Возвращает Primitives.FindByPredicate([Index](const FPrimitive& Prim) { return Prim.HasTexCoords(Index); }) != nullptr
```

<a id="sym-416657"></a>

## GLTF::FMesh::HasTexCoords::__anonef1804920302

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 205 · function

```
GLTF::FMesh::HasTexCoords::__anonef1804920302(const FPrimitive& Prim)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [Index]
205 Возвращает Prim.HasTexCoords(Index)
```

<a id="sym-416658"></a>

## GLTF::FMesh::HasColors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 208 · function

```
bool GLTF::FMesh::HasColors() const
```

AST · строки 208–211

```
210 Возвращает Primitives.FindByPredicate([](const FPrimitive& Prim) { return Prim.HasColors(); }) != nullptr
```

<a id="sym-416659"></a>

## GLTF::FMesh::HasColors::__anonef1804920402

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 210 · function

```
GLTF::FMesh::HasColors::__anonef1804920402(const FPrimitive& Prim)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает Prim.HasColors()
```

<a id="sym-416660"></a>

## GLTF::FMesh::HasJointWeights

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 213 · function

```
bool GLTF::FMesh::HasJointWeights() const
```

AST · строки 213–229

```
215 Объявляет — const bool Result = Primitives.FindByPredicate([](const auto& Prim) { return Prim.HasJointWeights(); }) != nullptr;
217 Если (Result)
220   Объявляет — int32 Count = 0;
221   Перебор — for (const FPrimitive& Prim : Primitives)
223     Обновляет Count операцией += с Prim.HasJointWeights()
225   Вызывает ensure(Primitives.Num() == Count)
228 Возвращает Result
```

<a id="sym-416661"></a>

## GLTF::FMesh::HasJointWeights::__anonef1804920502

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 215 · function

```
GLTF::FMesh::HasJointWeights::__anonef1804920502(const auto& Prim)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — []
215 Возвращает Prim.HasJointWeights()
```

<a id="sym-416662"></a>

## GLTF::FMesh::GenerateIsValidCache

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 231 · function

```
void GLTF::FMesh::GenerateIsValidCache(bool GenerateIsValidCacheForPrimitives)
```

AST · строки 231–242

```
233 Если (GenerateIsValidCacheForPrimitives)
235   Перебор — for (FPrimitive& Primitive : Primitives)
237     Вызывает Primitive.GenerateIsValidCache()
241 Записывает в bIsValidCache значение IsValidPrivate()
```

<a id="sym-416663"></a>

## GLTF::FMesh::IsValid

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 243 · function

```
bool GLTF::FMesh::IsValid() const
```

AST · строки 243–253

```
245 Если (bIsValidCache.IsSet())
247   Возвращает bIsValidCache.GetValue()
249 Иначе
251   Возвращает IsValidPrivate()
```

<a id="sym-416664"></a>

## GLTF::FMesh::IsValidPrivate

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 255 · function

```
bool GLTF::FMesh::IsValidPrivate() const
```

AST · строки 255–285

```
258 Объявляет — bool bIsValid = Primitives.FindByPredicate([](const FPrimitive& Prim) { return !Prim.IsValid(); }) == nullptr;
264 Если ((MorphTargetNames.Num() > 0) && (MorphTargetWeights.Num() > 0))
266   Если (MorphTargetNames.Num() != MorphTargetWeights.Num())
268     Записывает в bIsValid значение false
273 Объявляет — int32 MorphTargetCounter = MorphTargetNames.Num();
275 Перебор — for (const FPrimitive& Primitive : Primitives)
277   Если (MorphTargetCounter != Primitive.MorphTargets.Num())
279     Записывает в bIsValid значение false
280     Выходит из ближайшего цикла или switch — break;
284 Возвращает bIsValid
```

<a id="sym-416665"></a>

## GLTF::FMesh::IsValidPrivate::__anonef1804920602

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMesh.h, строка 258 · function

```
GLTF::FMesh::IsValidPrivate::__anonef1804920602(const FPrimitive& Prim)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Возвращает !Prim.IsValid()
```

<a id="sym-416666"></a>

## GLTF::FMeshFactory::FMeshFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 23 · prototype

```
UE_API GLTF::FMeshFactory::FMeshFactory()
```

[Разбор связанной реализации](symbols-0417.md#sym-416379)

<a id="sym-416667"></a>

## GLTF::FMeshFactory::~FMeshFactory

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 24 · prototype

```
UE_API GLTF::FMeshFactory::~FMeshFactory()
```

[Разбор связанной реализации](symbols-0417.md#sym-416380)

<a id="sym-416668"></a>

## GLTF::FMeshFactory::FillMeshDescription

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 28 · prototype

```
UE_API void GLTF::FMeshFactory::FillMeshDescription(const GLTF::FMesh & Mesh,const FTransform & MeshGlobalTransform,FMeshDescription * MeshDescription,const TArray<float> & MorphTargetWeights=TArray<float> ())
```

[Разбор связанной реализации](symbols-0417.md#sym-416381)

<a id="sym-416669"></a>

## GLTF::FMeshFactory::GetUniformScale

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 30 · prototype

```
UE_API float GLTF::FMeshFactory::GetUniformScale() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416383)

<a id="sym-416670"></a>

## GLTF::FMeshFactory::SetUniformScale

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 31 · prototype

```
UE_API void GLTF::FMeshFactory::SetUniformScale(float Scale)
```

[Разбор связанной реализации](symbols-0417.md#sym-416384)

<a id="sym-416671"></a>

## GLTF::FMeshFactory::GetLogMessages

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 33 · prototype

```
UE_API const TArray<FLogMessage> & GLTF::FMeshFactory::GetLogMessages() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416382)

<a id="sym-416672"></a>

## GLTF::FMeshFactory::SetReserveSize

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 35 · prototype

```
UE_API void GLTF::FMeshFactory::SetReserveSize(uint32 Size)
```

[Разбор связанной реализации](symbols-0417.md#sym-416385)

<a id="sym-416673"></a>

## GLTF::FMeshFactory::GetPositionIndexToVertexIdPerPrim

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 37 · prototype

```
UE_API TArray<FMeshFactory::FIndexVertexIdMap> & GLTF::FMeshFactory::GetPositionIndexToVertexIdPerPrim() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416387)

<a id="sym-416674"></a>

## GLTF::FMeshFactory::CleanUp

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFMeshFactory.h, строка 39 · prototype

```
UE_API void GLTF::FMeshFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0417.md#sym-416386)

<a id="sym-416675"></a>

## GLTF::FNode::FLightInstanceIES::GetHash

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h, строка 26 · function

```
FString GLTF::FNode::FLightInstanceIES::GetHash() const
```

AST · строки 26–46

```
29 Если (!bHasIntensityMultiplier && !bHasColor)
31   Возвращает TEXT("")
34 Объявляет — FMD5 MD5;
36 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&Index), sizeof(Index))
37 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&IntensityMultipler), sizeof(IntensityMultipler))
38 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&Color), sizeof(Color))
40 Объявляет — FMD5Hash Hash;
41 Вызывает Hash.Set(MD5)
43 Объявляет — FString HashString = LexToString(Hash);
45 Возвращает HashString
```

<a id="sym-416676"></a>

## GLTF::FNode::FNode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h, строка 94 · function

```
GLTF::FNode::FNode()
```

AST · строки 94–107

```
95 Инициализирует — : Type(EType::None) , MeshIndex(INDEX_NONE) , Skindex(INDEX_NONE) , CameraIndex(INDEX_NONE) , LightIndex(INDEX_NONE) , Index(INDEX_NONE) , ParentIndex(INDEX_NONE) , ParentJointIndex(INDEX_NONE) , DirectParentJointIndex(INDEX_NONE) , RootJointIndex(INDEX_NONE) , bHasLocalBindPose(false)
106 Пустое тело функции.
```

<a id="sym-416677"></a>

## GLTF::FCamera::FCamera

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h, строка 141 · function

```
GLTF::FCamera::FCamera(const FNode & Node)
```

AST · строки 141–149

```
142 Инициализирует — : Node(Node) , ZNear(0.f) , ZFar(100.f) , bIsPerspective(true)
147 Записывает в Perspective.Fov значение 0.f
148 Записывает в Perspective.AspectRatio значение 1.f
```

<a id="sym-416678"></a>

## GLTF::FLight::FSpot::FSpot

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h, строка 183 · function

```
GLTF::FLight::FSpot::FSpot()
```

AST · строки 183–187

```
184 Инициализирует — : InnerConeAngle(0.f) , OuterConeAngle(PI / 4.f)
186 Пустое тело функции.
```

<a id="sym-416679"></a>

## GLTF::FLight::FLight

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h, строка 201 · function

```
GLTF::FLight::FLight(const FNode * Node)
```

AST · строки 201–208

```
202 Инициализирует — : Node(Node) , Type(EType::Point) , Color(1.f) , Intensity(1.f) , Range(1e+20f)
207 Пустое тело функции.
```

<a id="sym-416680"></a>

## GLTF::FSkinInfo::FSkinInfo

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFNode.h, строка 224 · function

```
GLTF::FSkinInfo::FSkinInfo(const FAccessor & InverseBindMatrices)
```

AST · строки 224–227

```
225 Инициализирует — : InverseBindMatrices(InverseBindMatrices)
226 Пустое тело функции.
```

<a id="sym-416681"></a>

## GLTF::FFileReader::FFileReader

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 26 · prototype

```
UE_API GLTF::FFileReader::FFileReader()
```

[Разбор связанной реализации](symbols-0417.md#sym-416192)

<a id="sym-416682"></a>

## GLTF::FFileReader::~FFileReader

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 27 · prototype

```
UE_API GLTF::FFileReader::~FFileReader()
```

[Разбор связанной реализации](symbols-0417.md#sym-416193)

<a id="sym-416683"></a>

## GLTF::FFileReader::ReadFile

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 38 · prototype

```
UE_API void GLTF::FFileReader::ReadFile(const FString & InFilePath,bool bInLoadImageData,bool bInLoadMetadata,GLTF::FAsset & OutAsset)
```

[Разбор связанной реализации](symbols-0417.md#sym-416210)

Комментарий исходника

```
Loads the contents of a glTF file into the given asset.

@param InFilePath - disk file path
@param bInLoadImageData - if false then doesn't loads the data field of FImage
@param bInLoadMetadata - load extra asset metadata
images from a disk path, images from data sources will always be loaded.
@param OutAsset - asset data destination
```

<a id="sym-416684"></a>

## GLTF::FFileReader::LoadMetadata

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 41 · prototype

```
void GLTF::FFileReader::LoadMetadata(GLTF::FAsset & Asset)
```

[Разбор связанной реализации](symbols-0417.md#sym-416211)

<a id="sym-416685"></a>

## GLTF::FFileReader::ImportAsset

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 42 · prototype

```
void GLTF::FFileReader::ImportAsset(const FString & FilePath,bool bInLoadImageData,GLTF::FAsset & Asset)
```

[Разбор связанной реализации](symbols-0417.md#sym-416213)

<a id="sym-416686"></a>

## GLTF::FFileReader::AllocateExtraData

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 43 · prototype

```
void GLTF::FFileReader::AllocateExtraData(const FString & InResourcesPath,bool bInLoadImageData,TArray64<uint8> & OutExtraData)
```

[Разбор связанной реализации](symbols-0417.md#sym-416212)

<a id="sym-416687"></a>

## GLTF::FFileReader::SetupBuffer

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 45 · prototype

```
void GLTF::FFileReader::SetupBuffer(const FJsonObject & Object,const FString & Path)
```

[Разбор связанной реализации](symbols-0417.md#sym-416194)

<a id="sym-416688"></a>

## GLTF::FFileReader::SetupBufferView

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 46 · prototype

```
void GLTF::FFileReader::SetupBufferView(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416195)

<a id="sym-416689"></a>

## GLTF::FFileReader::SetupAccessor

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 47 · prototype

```
void GLTF::FFileReader::SetupAccessor(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416196)

<a id="sym-416690"></a>

## GLTF::FFileReader::SetupMorphTarget

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 48 · prototype

```
void GLTF::FFileReader::SetupMorphTarget(const FJsonObject & Object,GLTF::FPrimitive & Primitive,const bool bMeshQuantized) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416197)

<a id="sym-416691"></a>

## GLTF::FFileReader::SetupPrimitive

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 49 · prototype

```
void GLTF::FFileReader::SetupPrimitive(const FJsonObject & Object,GLTF::FMesh & Mesh,const bool bMeshQuantized,const uint32 & PrimitiveIndex) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 469](symbols-0417.md#sym-416199)

<a id="sym-416692"></a>

## GLTF::FFileReader::SetupMesh

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 50 · prototype

```
void GLTF::FFileReader::SetupMesh(const FJsonObject & Object,const bool bMeshQuantized) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416199)

<a id="sym-416693"></a>

## GLTF::FFileReader::SetupScene

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 52 · prototype

```
void GLTF::FFileReader::SetupScene(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416200)

<a id="sym-416694"></a>

## GLTF::FFileReader::SetupNode

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 53 · prototype

```
void GLTF::FFileReader::SetupNode(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416201)

<a id="sym-416695"></a>

## GLTF::FFileReader::SetupCamera

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 54 · prototype

```
void GLTF::FFileReader::SetupCamera(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416202)

<a id="sym-416696"></a>

## GLTF::FFileReader::SetupAnimation

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 55 · prototype

```
void GLTF::FFileReader::SetupAnimation(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416204)

<a id="sym-416697"></a>

## GLTF::FFileReader::SetupSkin

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 56 · prototype

```
void GLTF::FFileReader::SetupSkin(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416205)

<a id="sym-416698"></a>

## GLTF::FFileReader::SetupImage

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 58 · prototype

```
void GLTF::FFileReader::SetupImage(const FJsonObject & Object,const FString & Path,bool bInLoadImageData)
```

[Разбор связанной реализации](symbols-0417.md#sym-416206)

<a id="sym-416699"></a>

## GLTF::FFileReader::SetupSampler

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 59 · prototype

```
void GLTF::FFileReader::SetupSampler(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416207)

<a id="sym-416700"></a>

## GLTF::FFileReader::SetupTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 60 · prototype

```
void GLTF::FFileReader::SetupTexture(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416208)

<a id="sym-416701"></a>

## GLTF::FFileReader::SetupMaterial

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 61 · prototype

```
void GLTF::FFileReader::SetupMaterial(const FJsonObject & Object) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416209)

<a id="sym-416702"></a>

## GLTF::FFileReader::SetupObjects

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 64 · prototype

```
bool GLTF::FFileReader::SetupObjects(uint32 ObjectCount,const TCHAR * FieldName,SetupFunc Func) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416228)

<a id="sym-416703"></a>

## GLTF::FFileReader::SetupUsedSkins

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 65 · prototype

```
void GLTF::FFileReader::SetupUsedSkins() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416229)

<a id="sym-416704"></a>

## GLTF::FFileReader::SetupNodesType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 66 · prototype

```
void GLTF::FFileReader::SetupNodesType() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416230)

<a id="sym-416705"></a>

## GLTF::FFileReader::GenerateInverseBindPosesPerSkinIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 68 · prototype

```
void GLTF::FFileReader::GenerateInverseBindPosesPerSkinIndices() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416231)

<a id="sym-416706"></a>

## GLTF::FFileReader::GenerateLocalBindPosesPerSkinIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 69 · prototype

```
void GLTF::FFileReader::GenerateLocalBindPosesPerSkinIndices() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416233)

<a id="sym-416707"></a>

## GLTF::FFileReader::SetLocalBindPosesForJoints

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 70 · prototype

```
void GLTF::FFileReader::SetLocalBindPosesForJoints() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416235)

<a id="sym-416708"></a>

## GLTF::FFileReader::BuildParentJointIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 72 · prototype

```
void GLTF::FFileReader::BuildParentJointIndices() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416236)

<a id="sym-416709"></a>

## GLTF::FFileReader::BuildParentIndices

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 73 · prototype

```
void GLTF::FFileReader::BuildParentIndices(int32 ParentNodeIndex,int32 DirectParentJointIndex,int32 CurrentNodeIndex) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416237)

<a id="sym-416710"></a>

## GLTF::FFileReader::FindRootJointIndex

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 74 · prototype

```
int32 GLTF::FFileReader::FindRootJointIndex(int32 CurrentNodeIndex) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416238)

<a id="sym-416711"></a>

## GLTF::FFileReader::FixNodeTypesForIndirectJoints

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 77 · prototype

```
void GLTF::FFileReader::FixNodeTypesForIndirectJoints() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416239)

Комментарий исходника

```
Sets the Node Types to Joint for Nodes that were not marked Joint in Skins, however they have descendant and ancestor both in Skins.
```

<a id="sym-416712"></a>

## GLTF::FFileReader::BuildRootJoints

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 78 · prototype

```
void GLTF::FFileReader::BuildRootJoints() const
```

[Разбор связанной реализации](symbols-0417.md#sym-416240)

<a id="sym-416713"></a>

## GLTF::FFileReader::ResolveConflictingTextures

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 80 · prototype

```
void GLTF::FFileReader::ResolveConflictingTextures()
```

[Разбор связанной реализации](symbols-0417.md#sym-416244)

<a id="sym-416714"></a>

## GLTF::FFileReader::CheckForErrors

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFReader.h, строка 82 · prototype

```
bool GLTF::FFileReader::CheckForErrors(int32 StartIndex=0) const
```

[Разбор связанной реализации](symbols-0417.md#sym-416227)

<a id="sym-416715"></a>

## GLTF::FImage::FImage

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFTexture.h, строка 33 · function

```
GLTF::FImage::FImage()
```

AST · строки 33–37

```
34 Инициализирует — : DataByteLength(0) , Data(nullptr)
36 Пустое тело функции.
```

<a id="sym-416716"></a>

## GLTF::FSampler::FSampler

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFTexture.h, строка 69 · function

```
GLTF::FSampler::FSampler()
```

AST · строки 69–76

```
71 Инициализирует — : MinFilter(EFilter::Linear) , MagFilter(EFilter::Linear) , WrapS(EWrap::Repeat) , WrapT(EWrap::Repeat)
75 Пустое тело функции.
```

<a id="sym-416717"></a>

## GLTF::FTexture::FTexture

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Public/GLTFTexture.h, строка 89 · function

```
GLTF::FTexture::FTexture(const FString & InName,const FImage & InSource,const FSampler & InSampler)
```

AST · строки 89–94

```
90 Инициализирует — : Source(InSource) , Sampler(InSampler) , Name(InName)
93 Пустое тело функции.
```

<a id="sym-416718"></a>

## ufbx_sqrt

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 287 · prototype

```
ufbx_extern_abi double ufbx_sqrt(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416719"></a>

## ufbx_sin

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 288 · prototype

```
ufbx_extern_abi double ufbx_sin(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416720"></a>

## ufbx_cos

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 289 · prototype

```
ufbx_extern_abi double ufbx_cos(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416721"></a>

## ufbx_tan

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 290 · prototype

```
ufbx_extern_abi double ufbx_tan(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416722"></a>

## ufbx_asin

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 291 · prototype

```
ufbx_extern_abi double ufbx_asin(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416723"></a>

## ufbx_acos

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 292 · prototype

```
ufbx_extern_abi double ufbx_acos(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416724"></a>

## ufbx_atan

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 293 · prototype

```
ufbx_extern_abi double ufbx_atan(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416725"></a>

## ufbx_atan2

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 294 · prototype

```
ufbx_extern_abi double ufbx_atan2(double y,double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416726"></a>

## ufbx_pow

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 295 · prototype

```
ufbx_extern_abi double ufbx_pow(double x,double y)
```

Реализация для этой записи пока не установлена.

<a id="sym-416727"></a>

## ufbx_fmin

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 296 · prototype

```
ufbx_extern_abi double ufbx_fmin(double a,double b)
```

Реализация для этой записи пока не установлена.

<a id="sym-416728"></a>

## ufbx_fmax

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 297 · prototype

```
ufbx_extern_abi double ufbx_fmax(double a,double b)
```

Реализация для этой записи пока не установлена.

<a id="sym-416729"></a>

## ufbx_fabs

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 298 · prototype

```
ufbx_extern_abi double ufbx_fabs(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416730"></a>

## ufbx_copysign

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 299 · prototype

```
ufbx_extern_abi double ufbx_copysign(double x,double y)
```

Реализация для этой записи пока не установлена.

<a id="sym-416731"></a>

## ufbx_nextafter

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 300 · prototype

```
ufbx_extern_abi double ufbx_nextafter(double x,double y)
```

Реализация для этой записи пока не установлена.

<a id="sym-416732"></a>

## ufbx_rint

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 301 · prototype

```
ufbx_extern_abi double ufbx_rint(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416733"></a>

## ufbx_floor

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 302 · prototype

```
ufbx_extern_abi double ufbx_floor(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416734"></a>

## ufbx_ceil

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 303 · prototype

```
ufbx_extern_abi double ufbx_ceil(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416735"></a>

## ufbx_isnan

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 304 · prototype

```
ufbx_extern_abi int ufbx_isnan(double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-416736"></a>

## ufbx_strlen

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 308 · prototype

```
ufbx_extern_abi size_t ufbx_strlen(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-416737"></a>

## ufbx_memcpy

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 309 · prototype

```
ufbx_extern_abi void * ufbx_memcpy(void * dst,const void * src,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-416738"></a>

## ufbx_memmove

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 310 · prototype

```
ufbx_extern_abi void * ufbx_memmove(void * dst,const void * src,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-416739"></a>

## ufbx_memset

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 311 · prototype

```
ufbx_extern_abi void * ufbx_memset(void * dst,int ch,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-416740"></a>

## ufbx_memchr

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 312 · prototype

```
ufbx_extern_abi const void * ufbx_memchr(const void * ptr,int value,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-416741"></a>

## ufbx_memcmp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 313 · prototype

```
ufbx_extern_abi int ufbx_memcmp(const void * a,const void * b,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-416742"></a>

## ufbx_strcmp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 314 · prototype

```
ufbx_extern_abi int ufbx_strcmp(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-416743"></a>

## ufbx_strncmp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 315 · prototype

```
ufbx_extern_abi int ufbx_strncmp(const char * a,const char * b,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-416744"></a>

## ufbx_malloc

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 319 · prototype

```
ufbx_extern_abi void * ufbx_malloc(size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2382)

<a id="sym-416745"></a>

## ufbx_realloc

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 320 · prototype

```
ufbx_extern_abi void * ufbx_realloc(void * ptr,size_t old_size,size_t new_size)
```

[Одноимённые определения макроса](macros.md#macro-2383)

<a id="sym-416746"></a>

## ufbx_free

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 321 · prototype

```
ufbx_extern_abi void ufbx_free(void * ptr,size_t old_size)
```

[Одноимённые определения макроса](macros.md#macro-2381)

<a id="sym-416747"></a>

## ufbx_stdio_open

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 325 · prototype

```
ufbx_extern_abi void * ufbx_stdio_open(const char * path,size_t path_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-416748"></a>

## ufbx_stdio_read

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 326 · prototype

```
ufbx_extern_abi size_t ufbx_stdio_read(void * file,void * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-416749"></a>

## ufbx_stdio_skip

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 327 · prototype

```
ufbx_extern_abi bool ufbx_stdio_skip(void * file,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-416750"></a>

## ufbx_stdio_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 328 · prototype

```
ufbx_extern_abi uint64_t ufbx_stdio_size(void * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-416751"></a>

## ufbx_stdio_close

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 329 · prototype

```
ufbx_extern_abi void ufbx_stdio_close(void * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-416752"></a>

## ufbxi_panic_handler

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 389 · function

```
void ufbxi_panic_handler(const char * message)
```

AST · строки 389–396

```
391 Операция — (void)message
392 Ветка препроцессора — #if !defined(UFBX_NO_STDIO) && !defined(UFBX_EXTERNAL_STDIO)
393   Вызывает fprintf(stderr, "ufbx panic: %s\n", message)
395 Вызывает ufbx_assert(false && "ufbx panic: See stderr for more information")
```

<a id="sym-416753"></a>

## _InterlockedIncrement64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 644 · prototype

```
ufbxi_extern_c __int64 _InterlockedIncrement64(__int64 volatile * lpAddend)
```

Реализация для этой записи пока не установлена.

<a id="sym-416754"></a>

## _InterlockedDecrement64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 645 · prototype

```
ufbxi_extern_c __int64 _InterlockedDecrement64(__int64 volatile * lpAddend)
```

Реализация для этой записи пока не установлена.

<a id="sym-416755"></a>

## _InterlockedExchangeAdd64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 646 · prototype

```
ufbxi_extern_c __int64 _InterlockedExchangeAdd64(__int64 volatile * lpAddend,__int64 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-416756"></a>

## _InterlockedIncrement

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 654 · prototype

```
ufbxi_extern_c long __cdecl _InterlockedIncrement(long volatile * lpAddend)
```

Реализация для этой записи пока не установлена.

<a id="sym-416757"></a>

## _InterlockedDecrement

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 655 · prototype

```
ufbxi_extern_c long __cdecl _InterlockedDecrement(long volatile * lpAddend)
```

Реализация для этой записи пока не установлена.

<a id="sym-416758"></a>

## _InterlockedExchangeAdd

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 656 · prototype

```
ufbxi_extern_c long __cdecl _InterlockedExchangeAdd(long volatile * lpAddend,long Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-416759"></a>

## ufbxi_tcc_atomic_add

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 666 · function

```
size_t ufbxi_tcc_atomic_add(volatile size_t * dst,size_t value)
```

AST · строки 666–669

```
667 Операция — __asm__ __volatile__("lock; xaddq %0, %1;" : "+r" (value), "=m" (*dst) : "m" (dst))
668 Возвращает value
```

<a id="sym-416760"></a>

## ufbxi_tcc_atomic_add

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 671 · function

```
size_t ufbxi_tcc_atomic_add(volatile size_t * dst,size_t value)
```

AST · строки 671–674

```
672 Операция — __asm__ __volatile__("lock; xaddl %0, %1;" : "+r" (value), "=m" (*dst) : "m" (dst))
673 Возвращает value
```

<a id="sym-416761"></a>

## ufbxi_read_u16

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 792 · function

```
ufbxi_forceinline uint16_t ufbxi_read_u16(const void * ptr)
```

AST · строки 792–797

```
793 Объявляет — const char *p = (const char*)ptr;
794 Возвращает (uint16_t)( (unsigned)(uint8_t)p[0] << 0u | (unsigned)(uint8_t)p[1] << 8u )
```

<a id="sym-416762"></a>

## ufbxi_read_u32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 798 · function

```
ufbxi_forceinline uint32_t ufbxi_read_u32(const void * ptr)
```

AST · строки 798–805

```
799 Объявляет — const char *p = (const char*)ptr;
800 Возвращает (uint32_t)( (unsigned)(uint8_t)p[0] << 0u | (unsigned)(uint8_t)p[1] << 8u | (unsigned)(uint8_t)p[2] << 16u | (unsigned)(uint8_t)p[3] << 24u )
```

<a id="sym-416763"></a>

## ufbxi_read_u64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 806 · function

```
ufbxi_forceinline uint64_t ufbxi_read_u64(const void * ptr)
```

AST · строки 806–817

```
807 Объявляет — const char *p = (const char*)ptr;
808 Возвращает (uint64_t)( (uint64_t)(uint8_t)p[0] << 0u | (uint64_t)(uint8_t)p[1] << 8u | (uint64_t)(uint8_t)p[2] << 16u | (uint64_t)(uint8_t)p[3] << 24u | (uint64_t)(uint8_t)p[4] << 32u | (uint64_t)(uint8_t)p[5] << 40u | (uint64_t)(uint8_t)p[6] << 48u | (uint64_t)(uint8_t)p[7] << 56u )
```

<a id="sym-416764"></a>

## ufbxi_read_f32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 818 · function

```
ufbxi_forceinline float ufbxi_read_f32(const void * ptr)
```

AST · строки 818–823

```
819 Объявляет — uint32_t u = ufbxi_read_u32(ptr);
820 Объявляет — float f;
821 Вызывает memcpy(&f, &u, 4)
822 Возвращает f
```

<a id="sym-416765"></a>

## ufbxi_read_f64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 824 · function

```
ufbxi_forceinline double ufbxi_read_f64(const void * ptr)
```

AST · строки 824–829

```
825 Объявляет — uint64_t u = ufbxi_read_u64(ptr);
826 Объявляет — double f;
827 Вызывает memcpy(&f, &u, 8)
828 Возвращает f
```

<a id="sym-416766"></a>

## _BitScanReverse

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 911 · prototype

```
ufbxi_extern_c unsigned char _BitScanReverse(unsigned long * _Index,unsigned long _Mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-416767"></a>

## _BitScanReverse64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 912 · prototype

```
ufbxi_extern_c unsigned char _BitScanReverse64(unsigned long * _Index,unsigned __int64 _Mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-416768"></a>

## ufbxi_lzcnt32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 913 · function

```
ufbxi_forceinline ufbxi_unused uint32_t ufbxi_lzcnt32(uint32_t v)
```

AST · строки 913–917

```
914 Объявляет — unsigned long index;
915 Вызывает _BitScanReverse(&index, (unsigned long)v)
916 Возвращает 31 - (uint32_t)index
```

<a id="sym-416769"></a>

## ufbxi_lzcnt64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 918 · function

```
ufbxi_forceinline ufbxi_unused uint32_t ufbxi_lzcnt64(uint64_t v)
```

AST · строки 918–930

```
919 Объявляет — unsigned long index;
920 Ветка препроцессора — #if defined(_M_X64)
921   Вызывает _BitScanReverse64(&index, (unsigned __int64)v)
922   Ветка препроцессора — #else
923     Объявляет — uint32_t hi = (uint32_t)(v >> 32u);
924     Объявляет — uint32_t hi_nonzero = hi != 0 ? 1 : 0;
925     Объявляет — uint32_t part = hi_nonzero ? hi : (uint32_t)v;
926     Вызывает _BitScanReverse(&index, (unsigned long)part)
927     Обновляет index операцией += с hi_nonzero * 32u
929 Возвращает 63 - (uint32_t)index
```

<a id="sym-416770"></a>

## ufbxi_lzcnt32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 944 · function

```
ufbxi_noinline ufbxi_unused uint32_t ufbxi_lzcnt32(uint32_t v)
```

AST · строки 944–951

```
945 Обновляет v операцией |= с v >> 1
946 Обновляет v операцией |= с v >> 2
947 Обновляет v операцией |= с v >> 4
948 Обновляет v операцией |= с v >> 8
949 Обновляет v операцией |= с v >> 16
950 Возвращает ufbxi_lzcnt32_table[(v * 0x07c4acddu) >> 27]
```

<a id="sym-416771"></a>

## ufbxi_lzcnt64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 952 · function

```
ufbxi_noinline ufbxi_unused uint32_t ufbxi_lzcnt64(uint64_t v)
```

AST · строки 952–960

```
953 Обновляет v операцией |= с v >> 1
954 Обновляет v операцией |= с v >> 2
955 Обновляет v операцией |= с v >> 4
956 Обновляет v операцией |= с v >> 8
957 Обновляет v операцией |= с v >> 16
958 Обновляет v операцией |= с v >> 32
959 Возвращает ufbxi_lzcnt64_table[(v * UINT64_C(0x03f79d71b4cb0a89)) >> 58]
```

<a id="sym-416772"></a>

## ufbxi_assert_zero

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1079 · function

```
void ufbxi_assert_zero(size_t offset)
```

Передаёт управление ufbx_assert с аргументами offset == 0. Сам вызов записан как отдельная инструкция.

AST · строки 1079–1079

```
1079 Вызывает ufbx_assert(offset == 0)
```

<a id="sym-416773"></a>

## ufbxi_min32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1097 · function

```
ufbxi_forceinline uint32_t ufbxi_min32(uint32_t a,uint32_t b)
```

AST · строки 1097–1097

```
1097 Возвращает a < b ? a : b
```

<a id="sym-416774"></a>

## ufbxi_max32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1098 · function

```
ufbxi_forceinline uint32_t ufbxi_max32(uint32_t a,uint32_t b)
```

AST · строки 1098–1098

```
1098 Возвращает a < b ? b : a
```

<a id="sym-416775"></a>

## ufbxi_min64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1099 · function

```
ufbxi_forceinline uint64_t ufbxi_min64(uint64_t a,uint64_t b)
```

AST · строки 1099–1099

```
1099 Возвращает a < b ? a : b
```

<a id="sym-416776"></a>

## ufbxi_max64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1100 · function

```
ufbxi_forceinline uint64_t ufbxi_max64(uint64_t a,uint64_t b)
```

AST · строки 1100–1100

```
1100 Возвращает a < b ? b : a
```

<a id="sym-416777"></a>

## ufbxi_min_sz

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1101 · function

```
ufbxi_forceinline size_t ufbxi_min_sz(size_t a,size_t b)
```

AST · строки 1101–1101

```
1101 Возвращает a < b ? a : b
```

<a id="sym-416778"></a>

## ufbxi_max_sz

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1102 · function

```
ufbxi_forceinline size_t ufbxi_max_sz(size_t a,size_t b)
```

AST · строки 1102–1102

```
1102 Возвращает a < b ? b : a
```

<a id="sym-416779"></a>

## ufbxi_min_real

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1103 · function

```
ufbxi_forceinline ufbx_real ufbxi_min_real(ufbx_real a,ufbx_real b)
```

AST · строки 1103–1103

```
1103 Возвращает a < b ? a : b
```

<a id="sym-416780"></a>

## ufbxi_max_real

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1104 · function

```
ufbxi_forceinline ufbx_real ufbxi_max_real(ufbx_real a,ufbx_real b)
```

AST · строки 1104–1104

```
1104 Возвращает a < b ? b : a
```

<a id="sym-416781"></a>

## ufbxi_f64_to_i32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1106 · function

```
ufbxi_forceinline int32_t ufbxi_f64_to_i32(double value)
```

AST · строки 1106–1113

```
1108 Если (ufbx_fabs(value) <= (double)INT32_MAX)
1109   Возвращает (int32_t)value
1110 Иначе
1111   Возвращает value >= 0.0 ? INT32_MAX : INT32_MIN
```

<a id="sym-416782"></a>

## ufbxi_f64_to_i64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1115 · function

```
ufbxi_forceinline int64_t ufbxi_f64_to_i64(double value)
```

AST · строки 1115–1122

```
1117 Если (ufbx_fabs(value) <= (double)INT64_MAX)
1118   Возвращает (int64_t)value
1119 Иначе
1120   Возвращает value >= 0.0 ? INT64_MAX : INT64_MIN
```

<a id="sym-416783"></a>

## ufbxi_to_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1125 · function

```
size_t ufbxi_to_size(ptrdiff_t delta)
```

AST · строки 1125–1128

```
1126 Вызывает ufbx_assert(delta >= 0)
1127 Возвращает (size_t)delta
```

<a id="sym-416784"></a>

## ufbxi_stable_sort

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1227 · function

```
ufbxi_noinline void ufbxi_stable_sort(size_t stride,size_t linear_size,void * in_data,void * in_tmp,size_t size,ufbxi_less_fn * less_fn,void * less_user)
```

AST · строки 1227–1285

```
1229 Операция — (void)linear_size
1231 Объявляет — char *src = (char*)in_tmp;
1232 Объявляет — char *data = (char*)in_data, *dst = (char*)data;
1233 Объявляет — size_t block_size = ufbxi_clamp_linear_threshold(linear_size);
1235 Цикл — for (size_t base = 0; base < size; base += block_size)
1236   Объявляет — size_t i_end = base + block_size;
1237   Если (i_end > size)
1237     Записывает в i_end значение size
1238   Цикл — for (size_t i = base + 1; i < i_end; i++)
1241     Объявляет — char *a = dst + i * stride, *b = dst + (i - 1) * stride;
1242     Если (!less_fn(less_user, a, b))
1242       Переходит к следующей итерации — continue;
1245     Объявляет — size_t j = i - 1;
1246     Вызывает memcpy(src, dst + i * stride, stride)
1247     Вызывает memcpy(dst + i * stride, dst + j * stride, stride)
1248     Цикл — for (; j != base; --j)
1249       Объявляет — char *a = src, *b = dst + (j - 1) * stride;
1250       Если (!less_fn(less_user, a, b))
1250         Выходит из ближайшего цикла или switch — break;
1251       Вызывает memcpy(dst + j * stride, dst + (j - 1) * stride, stride)
1253     Вызывает memcpy(dst + j * stride, src, stride)
1257 Цикл — for (; block_size < size; block_size *= 2)
1258   Объявляет — char *swap = dst;
1258   Записывает в dst значение src
1258   Записывает в src значение swap
1259   Цикл — for (size_t base = 0; base < size; base += block_size * 2)
1260     Объявляет — size_t i = base, i_end = base + block_size;
1261     Объявляет — size_t j = i_end, j_end = j + block_size;
1262     Объявляет — size_t k = base;
1263     Если (i_end > size)
1263       Записывает в i_end значение size
1264     Если (j_end > size)
1264       Записывает в j_end значение size
1265     Цикл с условием — while ((i < i_end) & (j < j_end))
1266       Объявляет — char *a = src + j * stride, *b = src + i * stride;
1267       Если (less_fn(less_user, a, b))
1268         Вызывает memcpy(dst + k * stride, a, stride)
1269         Операция — j++
1270       Иначе
1271         Вызывает memcpy(dst + k * stride, b, stride)
1272         Операция — i++
1274       Операция — k++
1277     Вызывает memcpy(dst + k * stride, src + i * stride, (i_end - i) * stride)
1278     Если (j < j_end)
1279       Вызывает memcpy(dst + (k + (i_end - i)) * stride, src + j * stride, (j_end - j) * stride)
1284 Если (dst != data)
1284   Вызывает memcpy((void*)data, dst, size * stride)
```

<a id="sym-416785"></a>

## ufbxi_swap

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1287 · function

```
ufbxi_forceinline void ufbxi_swap(void * a,void * b,size_t size)
```

AST · строки 1287–1310

```
1289 Ветка препроцессора — #if UFBXI_HAS_ALIASING && !defined(__CHERI__) // CHERI needs to copy pointer metadata tag bits..
1290   Вызывает ufbxi_dev_assert(size % 4 == 0 && (uintptr_t)a % 4 == 0 && (uintptr_t)b % 4 == 0)
1291   Объявляет — char *ca = (char*)a, *cb = (char*)b;
1292   Цикл — for (size_t i = 0; i < size; i += 4, ca += 4, cb += 4)
1293     Объявляет — ufbxi_aliasing_u32 *ua = (ufbxi_aliasing_u32*)ca, *ub = (ufbxi_aliasing_u32*)cb;
1294     Объявляет — uint32_t va = *ua, vb = *ub;
1295     Записывает в *ua значение vb
1296     Записывает в *ub значение va
1298   Ветка препроцессора — #else
1299     Объявляет — union { void *align_ptr; uintptr_t align_uptr; uint64_t align_u64; char data[256]; } tmp;
1305     Вызывает ufbxi_dev_assert(size <= sizeof(tmp))
1306     Вызывает memcpy(tmp.data, a, size)
1307     Вызывает memcpy(a, b, size)
1308     Вызывает memcpy(b, tmp.data, size)
```

<a id="sym-416786"></a>

## ufbxi_unstable_sort

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1312 · function

```
ufbxi_noinline void ufbxi_unstable_sort(void * in_data,size_t size,size_t stride,ufbxi_less_fn * less_fn,void * less_user)
```

AST · строки 1312–1341

```
1314 Если (size <= 1)
1314   Завершает вызов без значения
1316 Объявляет — char *data = (char*)in_data;
1317 Объявляет — size_t start = (size - 1) >> 1;
1318 Объявляет — size_t end = size - 1;
1319 Цикл — for (;;)
1320   Объявляет — size_t root = start;
1321   Объявляет — size_t child;
1322   Цикл с условием — while ((child = root*2 + 1) <= end)
1323     Объявляет — size_t next = less_fn(less_user, data + child * stride, data + root * stride) ? root : child;
1324     Если (child + 1 <= end && less_fn(less_user, data + next * stride, data + (child + 1) * stride))
1325       Записывает в next значение child + 1
1327     Если (next == root)
1327       Выходит из ближайшего цикла или switch — break;
1328     Вызывает ufbxi_swap(data + root * stride, data + next * stride, stride)
1329     Записывает в root значение next
1332   Если (start > 0)
1333     Операция — start--
1334   Иначе
1334     Если (end > 0)
1335       Вызывает ufbxi_swap(data + end * stride, data, stride)
1336       Операция — end--
1337     Иначе
1338       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-416787"></a>

## ufbxi_bigint_make

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1357 · function

```
ufbxi_bigint ufbxi_bigint_make(ufbxi_bigint_limb * limbs,size_t capacity)
```

AST · строки 1357–1361

```
1359 Объявляет — ufbxi_bigint bi = { limbs, (uint32_t)capacity };
1360 Возвращает bi
```

<a id="sym-416788"></a>

## ufbxi_bigint_mad

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1376 · function

```
ufbxi_noinline void ufbxi_bigint_mad(ufbxi_bigint * bigint,ufbxi_bigint_accum multiplicand,ufbxi_bigint_accum addend)
```

AST · строки 1376–1396

```
1378 Вызывает ufbxi_dev_assert((multiplicand | addend) >> (UFBXI_BIGINT_ACCUM_BITS - 1) == 0)
1379 Объявляет — ufbxi_bigint b = *bigint;
1380 Объявляет — ufbxi_bigint_limb m_lo = (ufbxi_bigint_limb)multiplicand;
1381 Объявляет — ufbxi_bigint_limb m_hi = (ufbxi_bigint_limb)(multiplicand >> UFBXI_BIGINT_LIMB_BITS);
1382 Объявляет — ufbxi_bigint_accum carry = addend;
1383 Цикл — for (uint32_t i = 0; i < b.length; i++)
1384   Объявляет — ufbxi_bigint_accum limb = (ufbxi_bigint_accum)b.limbs[i];
1385   Объявляет — ufbxi_bigint_accum lo = limb * m_lo + (carry & UFBXI_BIGINT_LIMB_MAX);
1386   Объявляет — ufbxi_bigint_accum hi = limb * m_hi;
1387   Записывает в b.limbs[i] значение (ufbxi_bigint_limb)lo
1388   Записывает в carry значение (carry >> 32u) + (lo >> 32u) + hi
1390 Цикл с условием — while (carry)
1391   Записывает в b.limbs[b.length++] значение (ufbxi_bigint_limb)carry
1392   Вызывает ufbxi_dev_assert(b.length < b.capacity)
1393   Обновляет carry операцией >>= с 32u
1395 Записывает в bigint->length значение b.length
```

<a id="sym-416789"></a>

## ufbxi_bigint_div

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1398 · function

```
ufbxi_noinline bool ufbxi_bigint_div(ufbxi_bigint * q,ufbxi_bigint * u,ufbxi_bigint * v)
```

AST · строки 1398–1444

```
1400 Объявляет — int32_t n = (int32_t)v->length;
1401 Объявляет — int32_t m = (int32_t)u->length - n;
1402 Объявляет — ufbxi_bigint_limb v_hi = v->limbs[v->length - 1];
1403 Объявляет — ufbxi_bigint_limb *un = u->limbs, *vn = v->limbs;
1404 Вызывает ufbxi_dev_assert(n >= 2 && m >= 1 && v_hi >> (UFBXI_BIGINT_LIMB_BITS - 1) != 0 && un[n+m - 1] >> (UFBXI_BIGINT_LIMB_BITS - 1) == 0)
1405 Записывает в un[n + m] значение 0
1406 Записывает в q->length значение 0
1407 Цикл — for (int32_t j = m - 1; j >= 0; j--)
1408   Объявляет — ufbxi_bigint_accum u_hi = ((ufbxi_bigint_accum)un[n+j] << UFBXI_BIGINT_LIMB_BITS) | un[n+j-1];
1409   Объявляет — ufbxi_bigint_accum t, qhat = u_hi / v_hi, rhat = u_hi % v_hi;
1410   Цикл с условием — while (qhat >> UFBXI_BIGINT_LIMB_BITS != 0 || qhat*vn[n-2] > ((rhat<<UFBXI_BIGINT_LIMB_BITS)|un[j+n-2]))
1411     Обновляет qhat операцией -= с 1
1412     Обновляет rhat операцией += с v_hi
1413     Если (rhat >> UFBXI_BIGINT_LIMB_BITS != 0)
1413       Выходит из ближайшего цикла или switch — break;
1415   Объявляет — ufbxi_bigint_limb carry = 0;
1416   Цикл — for (int32_t i = 0; i < n; i++)
1417     Объявляет — ufbxi_bigint_accum p = qhat * vn[i];
1418     Записывает в t значение (ufbxi_bigint_accum)un[i+j] - carry - (ufbxi_bigint_limb)p
1419     Записывает в un[i+j] значение (ufbxi_bigint_limb)t
1420     Записывает в carry значение (ufbxi_bigint_limb)((p >> UFBXI_BIGINT_LIMB_BITS) - (t >> UFBXI_BIGINT_LIMB_BITS))
1422   Записывает в t значение (ufbxi_bigint_accum)un[j+n] - carry
1423   Записывает в un[j+n] значение (ufbxi_bigint_limb)t
1424   Если (t >> UFBXI_BIGINT_LIMB_BITS != 0)
1425     Обновляет qhat операцией -= с 1
1426     Записывает в carry значение 0
1427     Цикл — for (int32_t i = 0; i < n; i++)
1428       Записывает в t значение (ufbxi_bigint_accum)un[i+j] + vn[i] + carry
1429       Записывает в un[i+j] значение (ufbxi_bigint_limb)t
1430       Записывает в carry значение (ufbxi_bigint_limb)(t >> UFBXI_BIGINT_LIMB_BITS)
1432     Обновляет un[j+n] операцией += с carry
1434   Записывает в q->limbs[j] значение (ufbxi_bigint_limb)qhat
1435   Если (qhat && !q->length)
1436     Вызывает ufbxi_dev_assert(j + 1 < (int32_t)q->capacity)
1437     Записывает в q->length значение (uint32_t)(j + 1)
1440 Цикл — for (int32_t i = 0; i < n; i++)
1441   Если (un[i])
1441     Возвращает true
1443 Возвращает false
```

<a id="sym-416790"></a>

## ufbxi_bigint_mul_pow5

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1446 · function

```
void ufbxi_bigint_mul_pow5(ufbxi_bigint * b,uint32_t power)
```

AST · строки 1446–1452

```
1448 Цикл — for (; power > 27; power -= 27)
1449   Вызывает ufbxi_bigint_mad(b, ufbxi_pow5_tab[27], 0)
1451 Вызывает ufbxi_bigint_mad(b, ufbxi_pow5_tab[power], 0)
```

<a id="sym-416791"></a>

## ufbxi_bigint_shift_left

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1454 · function

```
ufbxi_noinline void ufbxi_bigint_shift_left(ufbxi_bigint * bigint,uint32_t amount)
```

AST · строки 1454–1482

```
1456 Объявляет — uint32_t words = amount / UFBXI_BIGINT_LIMB_BITS, bits = amount % UFBXI_BIGINT_LIMB_BITS;
1457 Объявляет — ufbxi_bigint b = *bigint;
1458 Вызывает ufbxi_dev_assert(b.length + words + 1 < b.capacity && b.capacity >= 4)
1459 Объявляет — uint32_t bits_down = UFBXI_BIGINT_LIMB_BITS - bits - 1;
1460 Обновляет bigint->length операцией += с words + (b.limbs[b.length - 1] >> 1 >> bits_down != 0 ? 1 : 0)
1461 Записывает в b.limbs[b.length] значение 0
1462 Если (b.length <= 3 && words <= 3)
1463   Объявляет — ufbxi_bigint_limb l0 = b.limbs[0];
1464   Объявляет — ufbxi_bigint_limb l1 = ufbxi_maybe_uninit(b.length >= 1, b.limbs[1], ~0u);
1465   Объявляет — ufbxi_bigint_limb l2 = ufbxi_maybe_uninit(b.length >= 2, b.limbs[2], ~0u);
1466   Записывает в b.limbs[0] значение 0
1467   Записывает в b.limbs[1] значение 0
1468   Записывает в b.limbs[2] значение 0
1469   Записывает в b.limbs[words + 0] значение l0 << bits
1470   Записывает в b.limbs[words + 1] значение (l1 << bits) | (l0 >> 1 >> bits_down)
1471   Записывает в b.limbs[words + 2] значение (l2 << bits) | (l1 >> 1 >> bits_down)
1472   Записывает в b.limbs[words + 3] значение (l2 >> 1 >> bits_down)
1473 Иначе
1474   Цикл — for (uint32_t i = b.length + 1; i-- > 1; )
1475     Записывает в b.limbs[i + words] значение (b.limbs[i] << bits) | (b.limbs[i - 1] >> 1 >> bits_down)
1477   Записывает в b.limbs[words] значение b.limbs[0] << bits
1478   Цикл — for (uint32_t i = 0; i < words; i++)
1479     Записывает в b.limbs[i] значение 0
```

<a id="sym-416792"></a>

## ufbxi_bigint_top_limb

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1484 · function

```
ufbxi_bigint_limb ufbxi_bigint_top_limb(const ufbxi_bigint b,uint32_t index)
```

AST · строки 1484–1486

```
1485 Возвращает index < b.length ? b.limbs[b.length - 1 - index] : 0
```

<a id="sym-416793"></a>

## ufbxi_bigint_extract_high

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1488 · function

```
ufbxi_noinline uint64_t ufbxi_bigint_extract_high(const ufbxi_bigint b,int32_t * p_exponent,bool * p_tail)
```

AST · строки 1488–1508

```
1490 Вызывает ufbxi_dev_assert(b.length != 0)
1491 Объявляет — uint64_t result = 0;
1492 Объявляет — const uint32_t limb_count = 64 / UFBXI_BIGINT_LIMB_BITS;
1493 Цикл — for (uint32_t i = 0; i < limb_count; i++)
1494   Записывает в result значение (result << UFBXI_BIGINT_LIMB_BITS) | ufbxi_bigint_top_limb(b, i)
1496 Объявляет — uint32_t shift = ufbxi_lzcnt64(result);
1497 Обновляет result операцией <<= с shift
1498 Объявляет — ufbxi_bigint_limb lo = ufbxi_bigint_top_limb(b, limb_count);
1499 Если (shift > 0)
1500   Обновляет result операцией |= с lo >> (UFBXI_BIGINT_LIMB_BITS - shift)
1502 Обновляет *p_tail операцией |= с (ufbxi_bigint_limb)(lo << shift) != 0
1503 Цикл — for (uint32_t i = limb_count + 1; i < b.length; i++)
1504   Обновляет *p_tail операцией |= с ufbxi_bigint_top_limb(b, i) != 0
1506 Обновляет *p_exponent операцией += с (int32_t)(b.length * UFBXI_BIGINT_LIMB_BITS - shift - 1)
1507 Возвращает result
```

<a id="sym-416794"></a>

## ufbxi_shift_right_round

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1510 · function

```
uint64_t ufbxi_shift_right_round(uint64_t value,uint32_t shift,bool tail)
```

AST · строки 1510–1523

```
1512 Если (shift == 0)
1512   Возвращает value
1513 Если (shift > 64)
1513   Возвращает 0
1514 Объявляет — uint64_t result = value >> (shift - 1);
1515 Объявляет — uint64_t tail_mask = (UINT64_C(1) << (shift - 1)) - 1;
1517 Объявляет — bool r_odd = (result & 0x2) != 0;
1518 Объявляет — bool r_round = (result & 0x1) != 0;
1519 Объявляет — bool r_tail = tail || (value & tail_mask) != 0;
1520 Объявляет — uint64_t round_bit = (r_round && (r_odd || r_tail)) ? 1u : 0u;
1522 Возвращает (result >> 1u) + round_bit
```

<a id="sym-416795"></a>

## ufbxi_scan_ignorecase

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1530 · function

```
bool ufbxi_scan_ignorecase(const char * p,const char * end,const char * fmt)
```

AST · строки 1530–1537

```
1532 Цикл — for (const char *f = fmt; *f; f++, p++)
1533   Если (p >= end)
1533     Возвращает false
1534   Если ((*p | 0x20) != *f)
1534     Возвращает false
1536 Возвращает true
```

<a id="sym-416796"></a>

## ufbxi_parse_inf_nan

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1539 · function

```
ufbxi_noinline bool ufbxi_parse_inf_nan(double * p_result,const char * str,size_t max_length,char ** p_end)
```

AST с фрагментами · строки 1539–1593

```
1541 Объявляет — bool negative = false;
1542 Объявляет — const char *p = str, *end = p + max_length;
1543 Если (p != end && (*p == '+' || *p == '-'))
1544   Записывает в negative значение *p++ == '-'
1547 Объявляет — uint32_t top_bits = 0;
1548 Если (end - p >= 3 && (p[0] >= '0' && p[0] <= '9') && p[1] == '.' && p[2] == '#')
1550   Обновляет p операцией += с 3
1551   Если (ufbxi_scan_ignorecase(p, end, "inf"))
1552     Обновляет p операцией += с 3
1553     Записывает в top_bits значение 0x7ff0
1554   Иначе
1554     Если (ufbxi_scan_ignorecase(p, end, "nan") || ufbxi_scan_ignorecase(p, end, "ind"))
1555       Обновляет p операцией += с 3
1556       Записывает в top_bits значение 0x7ff8
1557     Иначе
1558       Возвращает false
1560   Цикл с условием — while (p != end && *p >= '0' && *p <= '9')
1561     Операция — p++
1563 Иначе
1565   Если (ufbxi_scan_ignorecase(p, end, "nan"))
1566     Обновляет p операцией += с 3
1567     Записывает в top_bits значение 0x7ff8
1568     Если (p != end && *p == '(')
1569       Операция — p++
1570       Цикл с условием — while (p != end && *p != ')')
1571         Объявляет — char c = *p;
1572         Если (!((c>='0'&&c<='9') || (c>='a'&&c<='z') || (c>='A'&&c<='Z')))
1573           Возвращает false
1575         Операция — p++
1577       Если (p == end)
1577         Возвращает false
1578       Операция — p++
1580   Иначе
1580     Если (ufbxi_scan_ignorecase(p, end, "inf"))
1581       Обновляет p операцией += с ufbxi_scan_ignorecase(p + 3, end, "inity") ? 8 : 3
1582       Записывает в top_bits значение 0x7ff0
1586 Записывает в *p_end значение (char*)p
1587 Обновляет top_bits операцией |= с negative ? 0x8000 : 0
1588 Объявляет — uint64_t bits = (uint64_t)top_bits << 48;
1589 Объявляет — double result;
1590 Фрагмент с неоднозначным синтаксисом — ufbxi_bit_cast(double, result, uint64_t, bits)
1590 Операция — ;
1591 Записывает в *p_result значение result
1592 Возвращает true
```

<a id="sym-416797"></a>

## ufbxi_parse_double

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1595 · function

```
ufbxi_noinline double ufbxi_parse_double(const char * str,size_t max_length,char ** p_end,uint32_t flags)
```

AST с фрагментами · строки 1595–1787

```
1597 Объявляет — const uint32_t max_limbs = 14;
1599 Объявляет — ufbxi_bigint_limb mantissa_limbs[42], divisor_limbs[42], quotient_limbs[42];
1600 Объявляет — ufbxi_bigint big_mantissa = ufbxi_bigint_array(mantissa_limbs);
1601 Объявляет — ufbxi_bigint big_quotient = ufbxi_bigint_array(quotient_limbs);
1602 Объявляет — int32_t dec_exponent = 0, has_dot = 0;
1603 Объявляет — bool negative = false, tail = false, digits_valid = true;
1604 Объявляет — uint64_t digits = 0;
1605 Объявляет — uint32_t num_digits = 0;
1607 Объявляет — const char *p = str, *end = p + max_length;
1608 Если (p != end && (*p == '+' || *p == '-'))
1609   Записывает в negative значение *p++ == '-'
1611 Цикл с условием — while (p != end)
1612   Объявляет — char c = *p;
1613   Если (c >= '0' && c <= '9')
1614     Если (big_mantissa.length < max_limbs)
1615       Записывает в digits значение digits * 10 + (uint64_t)(c - '0')
1616       Операция — num_digits++
1617       Если (num_digits >= 18)
1618         Вызывает ufbxi_dev_assert(num_digits < ufbxi_arraycount(ufbxi_pow5_tab))
1619         Вызывает ufbxi_bigint_mad(&big_mantissa, ufbxi_pow5_tab[num_digits] << num_digits, digits)
1620         Записывает в digits значение 0
1621         Записывает в num_digits значение 0
1622         Записывает в digits_valid значение false
1624       Обновляет dec_exponent операцией -= с has_dot
1625     Иначе
1626       Обновляет dec_exponent операцией += с 1 - has_dot
1628     Операция — p++
1629   Иначе
1629     Если (c == '.' && !has_dot)
1630       Записывает в has_dot значение true
1631       Операция — p++
1632     Иначе
1633       Выходит из ближайшего цикла или switch — break;
1636 Если (p != end && (*p == 'e' || *p == 'E'))
1637   Операция — p++
1638   Объявляет — bool exp_negative = false;
1639   Если (p != end && (*p == '+' || *p == '-'))
1640     Записывает в exp_negative значение *p == '-'
1641     Операция — p++
1643   Объявляет — int32_t exp = 0;
1644   Цикл с условием — while (p != end)
1645     Объявляет — char c = *p;
1646     Если (c >= '0' && c <= '9')
1647       Операция — p++
1648       Записывает в exp значение exp * 10 + (c - '0')
1649       Если (exp >= 10000)
1649         Выходит из ближайшего цикла или switch — break;
1650     Иначе
1651       Выходит из ближайшего цикла или switch — break;
1654   Обновляет dec_exponent операцией += с exp_negative ? -exp : exp
1657 Если (p != end)
1658   Объявляет — char c = *p;
1659   Если (c == '#' || c == 'i' || c == 'I' || c == 'n' || c == 'N')
1660     Объявляет — double result;
1661     Если (ufbxi_parse_inf_nan(&result, str, max_length, p_end))
1662       Возвращает result
1667 Записывает в *p_end значение (char*)p
1671 Если ((flags & UFBXI_PARSE_DOUBLE_ALLOW_FAST_PATH) != 0 && big_mantissa.length == 0 && dec_exponent >= -22 && dec_exponent <= 22 && (digits >> 53) == 0)
1672   Объявляет — double value;
1673   Если (dec_exponent < 0)
1674     Записывает в value значение (double)digits / ufbxi_pow10_tab_f64[-dec_exponent]
1675   Иначе
1676     Записывает в value значение (double)digits * ufbxi_pow10_tab_f64[dec_exponent]
1678   Возвращает negative ? -value : value
1681 Если (big_mantissa.length == 0)
1682   Записывает в big_mantissa.limbs[0] значение (ufbxi_bigint_limb)digits
1683   Записывает в big_mantissa.limbs[1] значение (ufbxi_bigint_limb)(digits >> 32u)
1684   Записывает в big_mantissa.length значение (digits >> 32u) ? 2 : digits ? 1 : 0
1685   Если (big_mantissa.length == 0)
1685     Возвращает negative ? -0.0 : 0.0
1686 Иначе
1687   Вызывает ufbxi_dev_assert(num_digits < ufbxi_arraycount(ufbxi_pow5_tab))
1688   Вызывает ufbxi_bigint_mad(&big_mantissa, ufbxi_pow5_tab[num_digits] << num_digits, digits)
1691 Объявляет — uint32_t enc_sign_shift = 63;
1692 Объявляет — uint32_t enc_mantissa_bits = 53;
1693 Объявляет — int32_t enc_max_exponent = 1023;
1694 Если (flags & UFBXI_PARSE_DOUBLE_AS_BINARY32)
1695   Записывает в enc_sign_shift значение 31
1696   Записывает в enc_mantissa_bits значение 24
1697   Записывает в enc_max_exponent значение 127
1700 Объявляет — int32_t exponent = 0;
1701 Если (dec_exponent < 0)
1702   Если (dec_exponent + (int32_t)big_mantissa.length * 10 <= -325)
1702     Возвращает negative ? -0.0 : 0.0
1704   Объявляет — ufbxi_bigint big_divisor = ufbxi_bigint_array(divisor_limbs);
1705   Объявляет — uint32_t pow5 = (uint32_t)-dec_exponent;
1706   Объявляет — uint32_t initial_pow5 = pow5 <= 27 ? pow5 : 27;
1707   Объявляет — uint64_t pow5_value = ufbxi_pow5_tab[initial_pow5];
1708   Обновляет pow5 операцией -= с initial_pow5
1709   Обновляет exponent операцией += с dec_exponent
1711   Если (pow5 == 0 && digits_valid && digits >> 63 == 0)
1712     Объявляет — uint32_t divisor_zeros = ufbxi_lzcnt64(pow5_value);
1713     Объявляет — uint64_t mantissa_zeros = ufbxi_lzcnt64(digits) - 1;
1714     Объявляет — uint64_t divisor_bits = pow5_value << divisor_zeros;
1715     Объявляет — uint64_t mantissa_bits = digits << mantissa_zeros;
1716     Записывает в big_divisor.limbs[0] значение (ufbxi_bigint_limb)divisor_bits
1717     Записывает в big_divisor.limbs[1] значение (ufbxi_bigint_limb)(divisor_bits >> 32u)
1718     Записывает в big_divisor.length значение 2
1719     Записывает в big_mantissa.limbs[0] значение 0
1720     Записывает в big_mantissa.limbs[1] значение 0
1721     Записывает в big_mantissa.limbs[2] значение (ufbxi_bigint_limb)mantissa_bits
1722     Записывает в big_mantissa.limbs[3] значение (ufbxi_bigint_limb)(mantissa_bits >> 32u)
1723     Записывает в big_mantissa.length значение 4
1724     Обновляет exponent операцией += с (int32_t)divisor_zeros - (int32_t)mantissa_zeros - 64
1725   Иначе
1726     Записывает в big_divisor.limbs[0] значение (ufbxi_bigint_limb)pow5_value
1727     Записывает в big_divisor.limbs[1] значение (ufbxi_bigint_limb)(pow5_value >> 32u)
1728     Записывает в big_divisor.length значение (pow5_value >> 32u) != 0 ? 2 : 1
1729     Если (pow5 > 0)
1730       Вызывает ufbxi_bigint_mul_pow5(&big_divisor, pow5)
1733     Объявляет — uint32_t divisor_zeros = ufbxi_lzcnt32(big_divisor.limbs[big_divisor.length - 1]);
1734     Если (big_divisor.length == 1)
1734       Обновляет divisor_zeros операцией += с UFBXI_BIGINT_LIMB_BITS
1735     Вызывает ufbxi_bigint_shift_left(&big_divisor, divisor_zeros)
1736     Объявляет — uint32_t divisor_bits = big_divisor.length * UFBXI_BIGINT_LIMB_BITS;
1738     Объявляет — uint32_t mantissa_zeros = ufbxi_lzcnt32(big_mantissa.limbs[big_mantissa.length - 1]);
1739     Объявляет — uint32_t mantissa_bits = big_mantissa.length * UFBXI_BIGINT_LIMB_BITS - mantissa_zeros;
1740     Объявляет — uint32_t mantissa_min_bits = divisor_bits + enc_mantissa_bits + 2;
1741     Объявляет — uint32_t mantissa_shift = mantissa_bits < mantissa_min_bits ? mantissa_min_bits - mantissa_bits : 0;
1743     Обновляет mantissa_shift операцией += с ((mantissa_shift - mantissa_zeros) & (UFBXI_BIGINT_LIMB_BITS - 1)) == 0 ? 1 : 0
1744     Если (mantissa_shift > 0)
1745       Вызывает ufbxi_bigint_shift_left(&big_mantissa, mantissa_shift)
1747     Обновляет exponent операцией += с (int32_t)divisor_zeros - (int32_t)mantissa_shift
1750   Записывает в tail значение ufbxi_bigint_div(&big_quotient, &big_mantissa, &big_divisor)
1751   Записывает в big_mantissa значение big_quotient
1752 Иначе
1752   Если (dec_exponent > 0)
1753     Если (dec_exponent + (int32_t)(big_mantissa.length - 1) * 9 >= 310)
1753       Возвращает negative ? -UFBX_INFINITY : UFBX_INFINITY
1755     Обновляет exponent операцией += с dec_exponent
1756     Вызывает ufbxi_bigint_mul_pow5(&big_mantissa, (uint32_t)dec_exponent)
1759 Объявляет — uint64_t mantissa = ufbxi_bigint_extract_high(big_mantissa, &exponent, &tail);
1760 Объявляет — uint64_t sign_bit = (uint64_t)(negative ? 1u : 0u) << enc_sign_shift;
1762 Объявляет — uint32_t mantissa_shift = 64 - enc_mantissa_bits;
1763 Если (exponent > enc_max_exponent)
1764   Возвращает negative ? -UFBX_INFINITY : UFBX_INFINITY
1765 Иначе
1765   Если (exponent <= -enc_max_exponent)
1766     Обновляет mantissa_shift операцией += с (uint32_t)(-enc_max_exponent + 1 - exponent)
1767     Записывает в exponent значение -enc_max_exponent + 1
1770 Записывает в mantissa значение ufbxi_shift_right_round(mantissa, mantissa_shift, tail)
1771 Если (mantissa == 0)
1771   Возвращает negative ? -0.0 : 0.0
1773 Объявляет — uint64_t bits = mantissa;
1774 Обновляет bits операцией += с (uint64_t)(exponent + enc_max_exponent - 1) << (enc_mantissa_bits - 1)
1775 Обновляет bits операцией |= с sign_bit
1777 Если (flags & UFBXI_PARSE_DOUBLE_AS_BINARY32)
1778   Объявляет — uint32_t bits_lo = (uint32_t)bits;
1779   Объявляет — float result;
1780   Фрагмент с неоднозначным синтаксисом — ufbxi_bit_cast(float, result, uint32_t, bits_lo)
1780   Операция — ;
1781   Возвращает result
1782 Иначе
1783   Объявляет — double result;
1784   Фрагмент с неоднозначным синтаксисом — ufbxi_bit_cast(double, result, uint64_t, bits)
1784   Операция — ;
1785   Возвращает result
```

<a id="sym-416798"></a>

## ufbxi_parse_double_init_flags

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1789 · function

```
ufbxi_noinline uint32_t ufbxi_parse_double_init_flags(void)
```

AST · строки 1789–1799

```
1793 Ветка препроцессора — #if UFBX_FLT_EVAL_METHOD == 0 || UFBX_FLT_EVAL_METHOD == 1
1794   Объявляет — static volatile double ufbxi_volatile_eps = 2.2250738585072014e-308;
1795   Если (1.0 + ufbxi_volatile_eps == 1.0 - ufbxi_volatile_eps)
1795     Возвращает UFBXI_PARSE_DOUBLE_ALLOW_FAST_PATH
1798 Возвращает 0
```

<a id="sym-416799"></a>

## ufbxi_parse_int64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1801 · function

```
ufbxi_forceinline int64_t ufbxi_parse_int64(const char * str,char ** end)
```

AST · строки 1801–1822

```
1803 Объявляет — uint64_t abs_val = 0;
1804 Объявляет — bool negative = *str == '-';
1805 Объявляет — bool positive = *str == '+';
1807 Объявляет — size_t init_len = (negative | positive) ? 1 : 0;
1808 Объявляет — size_t len = init_len;
1809 Цикл — for (; len < 30; len++)
1810   Объявляет — char c = str[len];
1811   Если (!(c >= '0' && c <= '9'))
1811     Выходит из ближайшего цикла или switch — break;
1812   Записывает в abs_val значение 10 * abs_val + (uint64_t)(c - '0')
1814 Если (len == 30 || len == init_len)
1815   Записывает в *end значение NULL
1816   Возвращает 0
1820 Записывает в *end значение (char*)str + len
1821 Возвращает negative ? (int64_t)(0 - abs_val) : (int64_t)abs_val
```

<a id="sym-416800"></a>

## ufbxi_parse_uint32_radix

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 1824 · function

```
ufbxi_noinline uint32_t ufbxi_parse_uint32_radix(const char * str,uint32_t radix)
```

AST · строки 1824–1840

```
1826 Объявляет — uint32_t value = 0;
1827 Цикл — for (const char *p = str; ; p++)
1828   Объявляет — char c = *p;
1829   Если (c >= '0' && c <= '9')
1830     Записывает в value значение value * radix + (uint32_t)(c - '0')
1831   Иначе
1831     Если (radix == 16 && (c >= 'a' && c <= 'f'))
1832       Записывает в value значение value * radix + (uint32_t)(c + (10 - 'a'))
1833     Иначе
1833       Если (radix == 16 && (c >= 'A' && c <= 'F'))
1834         Записывает в value значение value * radix + (uint32_t)(c + (10 - 'A'))
1835       Иначе
1836         Выходит из ближайшего цикла или switch — break;
1839 Возвращает value
```

<a id="sym-416801"></a>

## ufbxi_bit_reverse

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2031 · function

```
ufbxi_forceinline uint32_t ufbxi_bit_reverse(uint32_t mask,uint32_t num_bits)
```

AST · строки 2031–2040

```
2033 Вызывает ufbxi_dev_assert(num_bits <= 16)
2034 Объявляет — uint32_t x = mask;
2035 Записывает в x значение (((x & 0xaaaa) >> 1) | ((x & 0x5555) << 1))
2036 Записывает в x значение (((x & 0xcccc) >> 2) | ((x & 0x3333) << 2))
2037 Записывает в x значение (((x & 0xf0f0) >> 4) | ((x & 0x0f0f) << 4))
2038 Записывает в x значение (((x & 0xff00) >> 8) | ((x & 0x00ff) << 8))
2039 Возвращает x >> (16 - num_bits)
```

<a id="sym-416802"></a>

## ufbxi_bit_chunk_refill

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2043 · function

```
ufbxi_noinline const char * ufbxi_bit_chunk_refill(ufbxi_bit_stream * s,const char * ptr)
```

AST · строки 2043–2077

```
2046 Объявляет — size_t left = ufbxi_to_size(s->chunk_real_end - ptr);
2047 Вызывает ufbxi_dev_assert(left < 64)
2048 Если (left > 0)
2048   Вызывает memmove(s->buffer, ptr, left)
2050 Обновляет s->num_read_before_chunk операцией += с ufbxi_to_size(ptr - s->chunk_begin)
2054 Если (s->read_fn && !s->cancelled)
2055   Объявляет — size_t to_read = ufbxi_min_sz(s->input_left, s->buffer_size - left);
2056   Если (to_read > 0)
2057     Объявляет — size_t num_read = s->read_fn(s->read_user, s->buffer + left, to_read);
2059     Если (num_read > to_read)
2059       Записывает в num_read значение 0
2060     Вызывает ufbxi_dev_assert(s->input_left >= num_read)
2061     Обновляет s->input_left операцией -= с num_read
2062     Обновляет left операцией += с num_read
2067 Если (left < 64)
2068   Вызывает memset(s->buffer + left, 0, 64 - left)
2069   Записывает в left значение 64
2072 Записывает в s->chunk_begin значение s->buffer
2073 Записывает в s->chunk_ptr значение s->buffer
2074 Записывает в s->chunk_end значение s->buffer + left - 8
2075 Записывает в s->chunk_real_end значение s->buffer + left
2076 Возвращает s->buffer
```

<a id="sym-416803"></a>

## ufbxi_bit_stream_init

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2079 · function

```
ufbxi_noinline void ufbxi_bit_stream_init(ufbxi_bit_stream * s,const ufbx_inflate_input * input)
```

AST · строки 2079–2130

```
2081 Объявляет — size_t data_size = input->data_size;
2082 Если (data_size > input->total_size)
2083   Записывает в data_size значение input->total_size
2086 Записывает в s->read_fn значение input->read_fn
2087 Записывает в s->read_user значение input->read_user
2088 Записывает в s->progress_cb значение input->progress_cb
2089 Записывает в s->chunk_begin значение (const char*)input->data
2090 Записывает в s->chunk_ptr значение (const char*)input->data
2091 Записывает в s->chunk_end значение ufbxi_add_ptr((const char*)input->data, ufbxi_max_sz(8, data_size) - 8)
2092 Записывает в s->chunk_real_end значение ufbxi_add_ptr((const char*)input->data, data_size)
2093 Записывает в s->input_left значение input->total_size - data_size
2096 Если (input->buffer_size > sizeof(s->local_buffer))
2097   Записывает в s->buffer значение (char*)input->buffer
2098   Записывает в s->buffer_size значение input->buffer_size
2099 Иначе
2100   Записывает в s->buffer значение s->local_buffer
2101   Записывает в s->buffer_size значение sizeof(s->local_buffer)
2103 Записывает в s->num_read_before_chunk значение 0
2104 Записывает в s->progress_bias значение input->progress_size_before
2105 Записывает в s->progress_total значение input->total_size + input->progress_size_before + input->progress_size_after
2106 Если (!s->progress_cb.fn || input->progress_interval_hint >= SIZE_MAX)
2107   Записывает в s->progress_interval значение SIZE_MAX
2108 Иначе
2108   Если (input->progress_interval_hint > 0)
2109     Записывает в s->progress_interval значение (size_t)input->progress_interval_hint
2110   Иначе
2111     Записывает в s->progress_interval значение 0x4000
2113 Записывает в s->cancelled значение false
2116 Записывает в s->bits значение 0
2117 Записывает в s->left значение 0
2121 Если (data_size < 64)
2122   Вызывает ufbxi_bit_chunk_refill(s, s->chunk_begin)
2125 Если (s->progress_cb.fn && ufbxi_to_size(s->chunk_end - s->chunk_ptr) > s->progress_interval + 8)
2126   Записывает в s->chunk_yield значение s->chunk_ptr + s->progress_interval
2127 Иначе
2128   Записывает в s->chunk_yield значение s->chunk_end
```

<a id="sym-416804"></a>

## ufbxi_bit_yield

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2133 · function

```
ufbxi_noinline const char * ufbxi_bit_yield(ufbxi_bit_stream * s,const char * ptr)
```

AST · строки 2133–2165

```
2135 Если (ptr > s->chunk_end)
2136   Записывает в ptr значение ufbxi_bit_chunk_refill(s, ptr)
2139 Если (s->progress_cb.fn)
2140   Объявляет — size_t num_read = s->num_read_before_chunk + ufbxi_to_size(ptr - s->chunk_begin);
2142   Объявляет — ufbx_progress progress = { s->progress_bias + num_read, s->progress_total };
2143   Объявляет — uint32_t result = (uint32_t)s->progress_cb.fn(s->progress_cb.user, &progress);
2144   Вызывает ufbx_assert(result == UFBX_PROGRESS_CONTINUE || result == UFBX_PROGRESS_CANCEL)
2145   Если (result == UFBX_PROGRESS_CANCEL)
2146     Записывает в s->cancelled значение true
2147     Записывает в ptr значение s->local_buffer
2148     Записывает в s->buffer значение s->local_buffer
2149     Записывает в s->buffer_size значение sizeof(s->local_buffer)
2150     Записывает в s->chunk_begin значение ptr
2151     Записывает в s->chunk_ptr значение ptr
2152     Записывает в s->chunk_end значение ptr + sizeof(s->local_buffer) - 8
2153     Записывает в s->chunk_real_end значение ptr + sizeof(s->local_buffer)
2154     Вызывает memset(s->local_buffer, 0, sizeof(s->local_buffer))
2158 Если (s->progress_cb.fn && ufbxi_to_size(s->chunk_end - ptr) > s->progress_interval + 8)
2159   Записывает в s->chunk_yield значение ptr + s->progress_interval
2160 Иначе
2161   Записывает в s->chunk_yield значение s->chunk_end
2164 Возвращает ptr
```

<a id="sym-416805"></a>

## ufbxi_bit_refill

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2168 · function

```
ufbxi_forceinline void ufbxi_bit_refill(uint64_t * p_bits,size_t * p_left,const char ** p_data,ufbxi_bit_stream * s)
```

AST · строки 2168–2185

```
2170 Если (*p_data > s->chunk_yield)
2171   Записывает в *p_data значение ufbxi_bit_yield(s, *p_data)
2172   Если (s->cancelled)
2175     Записывает в *p_bits значение s->cancel_bits
2181 Вызывает ufbxi_regression_assert(*p_left <= 64)
2182 Обновляет *p_bits операцией |= с ufbxi_read_u64(*p_data) << *p_left
2183 Обновляет *p_data операцией += с (63 - *p_left) >> 3
2184 Обновляет *p_left операцией |= с 56
```

<a id="sym-416806"></a>

## ufbxi_bit_copy_bytes

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2196 · function

```
ufbxi_noinline int ufbxi_bit_copy_bytes(void * dst,ufbxi_bit_stream * s,size_t len)
```

AST · строки 2196–2234

```
2198 Вызывает ufbx_assert(s->left % 8 == 0)
2199 Объявляет — char *ptr = (char*)dst;
2202 Цикл с условием — while (len > 0 && s->left > 0)
2203   Записывает в *ptr++ значение (char)(uint8_t)s->bits
2204   Обновляет len операцией -= с 1
2205   Обновляет s->bits операцией >>= с 8
2206   Обновляет s->left операцией -= с 8
2211 Записывает в s->bits значение 0
2214 Объявляет — size_t chunk_left = ufbxi_to_size(s->chunk_real_end - s->chunk_ptr);
2215 Если (chunk_left >= len)
2216   Вызывает memcpy(ptr, s->chunk_ptr, len)
2217   Обновляет s->chunk_ptr операцией += с len
2218   Возвращает 1
2219 Иначе
2220   Вызывает memcpy(ptr, s->chunk_ptr, chunk_left)
2221   Обновляет s->chunk_ptr операцией += с chunk_left
2222   Обновляет ptr операцией += с chunk_left
2223   Обновляет len операцией -= с chunk_left
2227 Если (len > s->input_left)
2227   Возвращает 0
2228 Объявляет — size_t num_read = 0;
2229 Если (s->read_fn)
2230   Записывает в num_read значение s->read_fn(s->read_user, ptr, len)
2231   Обновляет s->input_left операцией -= с num_read
2233 Возвращает num_read == len
```

<a id="sym-416807"></a>

## ufbxi_huff_build_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2240 · function

```
ufbxi_noinline ptrdiff_t ufbxi_huff_build_imp(ufbxi_huff_tree * tree,uint8_t * sym_bits,uint32_t sym_count,const uint32_t * sym_extra,uint32_t sym_extra_offset,uint32_t fast_bits,uint32_t * bits_counts)
```

AST · строки 2240–2439

```
2242 Объявляет — uint32_t fast_mask = (1u << fast_bits) - 1;
2244 Вызывает ufbx_assert(sym_count <= UFBXI_HUFF_MAX_VALUE)
2245 Записывает в tree->num_symbols значение sym_count
2247 Объявляет — uint32_t nonzero_sym_count = sym_count - bits_counts[0];
2249 Объявляет — uint32_t total_syms[UFBXI_HUFF_MAX_BITS];
2250 Объявляет — uint32_t first_code[UFBXI_HUFF_MAX_BITS];
2252 Записывает в tree->code_to_sorted[0] значение INT16_MAX
2253 Записывает в tree->past_max_code[0] значение 0
2254 Записывает в total_syms[0] значение 0
2257 Ветка препроцессора — #if defined(UFBX_REGRESSION)
2259   Цикл — for (size_t i = 0; i < UFBXI_HUFF_FAST_SIZE; i++)
2260     Записывает в tree->fast_sym[i] значение UFBXI_HUFF_UNINITIALIZED_SYM
2262   Цикл — for (size_t i = 0; i < UFBXI_HUFF_MAX_VALUE; i++)
2263     Записывает в tree->sorted_to_sym[i] значение UFBXI_HUFF_UNINITIALIZED_SYM
2265   Цикл — for (size_t i = 0; i < UFBXI_HUFF_MAX_LONG_SYMS; i++)
2266     Записывает в tree->long_sym[i] значение UFBXI_HUFF_UNINITIALIZED_SYM
2271 Объявляет — uint32_t last_valid_prefix = 0;
2276 Объявляет — int num_codes_left = 1;
2277 Объявляет — uint32_t code = 0;
2278 Объявляет — uint32_t prev_count = 0;
2279 Объявляет — uint32_t long_offset = 0;
2280 Цикл — for (uint32_t bits = 1; bits < UFBXI_HUFF_MAX_BITS; bits++)
2281   Объявляет — uint32_t count = bits_counts[bits];
2282   Записывает в code значение (code + prev_count) << 1
2283   Записывает в first_code[bits] значение code
2284   Записывает в tree->past_max_code[bits] значение (uint16_t)(code + count)
2286   Объявляет — uint32_t prev_syms = total_syms[bits - 1];
2287   Записывает в total_syms[bits] значение prev_syms + count
2290   Записывает в num_codes_left значение (num_codes_left << 1) - (int32_t)count
2291   Если (num_codes_left < 0)
2292     Возвращает -1
2295   Если (count > 0 && bits > fast_bits && bits - fast_bits <= UFBXI_HUFF_MAX_LONG_BITS)
2296     Объявляет — uint32_t shift = bits - fast_bits;
2297     Объявляет — uint32_t last_inclusive = num_codes_left == 0 ? (1u<<shift) - 1u : 0u;
2298     Объявляет — uint32_t first_prefix = code >> shift;
2299     Объявляет — uint32_t last_prefix = (code + count + last_inclusive) >> shift;
2300     Объявляет — uint32_t mask = (1u << shift) - 1u;
2301     Объявляет — uint32_t half_step = 1u << (shift - 1u);
2302     Цикл — for (uint32_t prefix = first_prefix; prefix < last_prefix; prefix++)
2303       Объявляет — uint32_t rev_prefix = ufbxi_bit_reverse(prefix, fast_bits);
2304       Записывает в tree->fast_sym[rev_prefix] значение (ufbxi_huff_sym)(mask | (long_offset << 8))
2305       Обновляет long_offset операцией += с half_step
2308     Записывает в last_valid_prefix значение last_prefix
2311   Если (count > 0)
2312     Записывает в tree->code_to_sorted[bits] значение (int16_t)((int)prev_syms - (int)code)
2313   Иначе
2314     Записывает в tree->code_to_sorted[bits] значение INT16_MAX
2316   Записывает в prev_count значение count
2321 Если (nonzero_sym_count > 1 && num_codes_left != 0)
2322   Возвращает -2
2323 Иначе
2323   Если (nonzero_sym_count == 1 && total_syms[1] != 1)
2324     Возвращает -2
2330 Вызывает ufbx_assert(long_offset <= UFBXI_HUFF_MAX_LONG_SYMS)
2333 Записывает в tree->end_of_block_bits значение 0
2334 Объявляет — uint32_t num_extra = 0;
2335 Записывает в tree->extra_shift_base[0] значение 0
2336 Записывает в tree->extra_mask[0] значение 0
2340 Если (nonzero_sym_count <= 1)
2341   Цикл — for (uint32_t i = 0; i <= fast_mask; i++)
2342     Записывает в tree->fast_sym[i] значение UFBXI_HUFF_ERROR_SYM
2347 Объявляет — uint32_t bits_index[UFBXI_HUFF_MAX_BITS] = { 0 };
2348 Цикл — for (uint32_t i = 0; i < sym_count; i++)
2349   Объявляет — uint32_t bits = sym_bits[i];
2350   Если (bits == 0)
2350     Переходит к следующей итерации — continue;
2352   Объявляет — uint32_t sym = i << 8 | bits;
2353   Если (i >= sym_extra_offset)
2354     Объявляет — uint32_t extra = sym_extra[i - sym_extra_offset];
2355     Обновляет sym операцией += с extra
2359     Если ((extra & 0xffff001f) != 0 && (extra & 0x20) == 0)
2360       Объявляет — uint32_t ix = ++num_extra;
2361       Записывает в tree->extra_shift_base[ix] значение (extra & 0xffff0000) | bits
2362       Записывает в tree->extra_mask[ix] значение (uint16_t)((1u << (extra & 0x1f)) - 1)
2363       Записывает в sym значение (sym & 0xff) | ix << 8
2368   Объявляет — uint32_t index = bits_index[bits]++;
2369   Объявляет — uint32_t sorted = total_syms[bits - 1] + index;
2370   Записывает в tree->sorted_to_sym[sorted] значение (ufbxi_huff_sym)sym
2373   Объявляет — uint32_t code = first_code[bits] + index;
2374   Объявляет — uint32_t rev_code = ufbxi_bit_reverse(code, bits);
2376   Если (bits <= fast_bits)
2377     Объявляет — uint32_t fast_sym = sym;
2379     Если ((fast_sym & UFBXI_HUFF_SYM_END) == 0)
2380       Обновляет fast_sym операцией |= с UFBXI_HUFF_SYM_FAST
2382     Объявляет — uint32_t hi_max = 1u << (fast_bits - bits);
2383     Цикл — for (uint32_t hi = 0; hi < hi_max; hi++)
2384       Вызывает ufbxi_regression_assert(nonzero_sym_count <= 1 || tree->fast_sym[rev_code | hi << bits] == UFBXI_HUFF_UNINITIALIZED_SYM)
2385       Записывает в tree->fast_sym[rev_code | hi << bits] значение (ufbxi_huff_sym)fast_sym
2387   Иначе
2387     Если (bits <= fast_bits + UFBXI_HUFF_MAX_LONG_BITS && (code >> (bits - fast_bits)) < last_valid_prefix)
2388       Объявляет — uint32_t fast_sym = tree->fast_sym[rev_code & fast_mask];
2389       Вызывает ufbxi_regression_assert(fast_sym != UFBXI_HUFF_UNINITIALIZED_SYM)
2390       Объявляет — uint32_t long_bits = 0;
2392       Объявляет — uint32_t long_mask = fast_sym;
2393       Цикл с условием — while (long_bits < UFBXI_HUFF_MAX_LONG_BITS && (long_mask & 1) != 0)
2394         Обновляет long_mask операцией >>= с 1
2395         Обновляет long_bits операцией += с 1
2397       Вызывает ufbxi_dev_assert(long_bits >= 1)
2399       Объявляет — uint32_t long_base = fast_sym >> 7u;
2400       Объявляет — uint32_t lo_bits = bits - fast_bits;
2401       Объявляет — uint32_t hi_max = 1u << (long_bits - lo_bits);
2402       Объявляет — uint32_t rev_suffix = rev_code >> fast_bits;
2403       Цикл — for (uint32_t hi = 0; hi < hi_max; hi++)
2404         Вызывает ufbxi_regression_assert(tree->long_sym[long_base + (rev_suffix | hi << lo_bits)] == UFBXI_HUFF_UNINITIALIZED_SYM)
2405         Записывает в tree->long_sym[long_base + (rev_suffix | hi << lo_bits)] значение (ufbxi_huff_sym)sym
2407     Иначе
2408       Объявляет — uint32_t fast_sym = (code >> (bits - fast_bits)) << 8;
2409       Вызывает ufbxi_regression_assert( tree->fast_sym[rev_code & fast_mask] == UFBXI_HUFF_UNINITIALIZED_SYM || tree->fast_sym[rev_code & fast_mask] == (ufbxi_huff_sym)fast_sym)
2412       Записывает в tree->fast_sym[rev_code & fast_mask] значение (ufbxi_huff_sym)fast_sym
2417   Если (i == 256)
2418     Записывает в tree->end_of_block_bits значение rev_code
2423 Ветка препроцессора — #if defined(UFBX_REGRESSION)
2425   Цикл — for (size_t i = 0; i < UFBXI_HUFF_FAST_SIZE; i++)
2426     Если (i <= fast_mask)
2427       Вызывает ufbx_assert(tree->fast_sym[i] != UFBXI_HUFF_UNINITIALIZED_SYM)
2428     Иначе
2429       Вызывает ufbx_assert(tree->fast_sym[i] == UFBXI_HUFF_UNINITIALIZED_SYM)
2432   Цикл — for (size_t i = 0; i < nonzero_sym_count; i++)
2433     Вызывает ufbx_assert(tree->sorted_to_sym[i] != UFBXI_HUFF_UNINITIALIZED_SYM)
2438 Возвращает 0
```

<a id="sym-416808"></a>

## ufbxi_huff_build

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2445 · function

```
ufbxi_noinline ptrdiff_t ufbxi_huff_build(ufbxi_huff_tree * tree,uint8_t * sym_bits,uint32_t sym_count,const uint32_t * sym_extra,uint32_t sym_extra_offset,uint32_t fast_bits)
```

AST · строки 2445–2458

```
2449 Объявляет — uint32_t bits_counts[UFBXI_HUFF_MAX_BITS];
2450 Вызывает memset(bits_counts, 0, sizeof(bits_counts))
2451 Цикл — for (uint32_t i = 0; i < sym_count; i++)
2452   Объявляет — uint32_t bits = sym_bits[i];
2453   Вызывает ufbx_assert(bits < UFBXI_HUFF_MAX_BITS)
2454   Операция — bits_counts[bits]++
2457 Возвращает ufbxi_huff_build_imp(tree, sym_bits, sym_count, sym_extra, sym_extra_offset, fast_bits, bits_counts)
```

<a id="sym-416809"></a>

## ufbxi_huff_decode_bits

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2461 · function

```
ufbxi_forceinline ufbxi_huff_sym ufbxi_huff_decode_bits(const ufbxi_huff_tree * tree,uint64_t bits,uint32_t fast_bits,uint32_t fast_mask)
```

AST · строки 2461–2494

```
2463 Объявляет — ufbxi_huff_sym sym = tree->fast_sym[bits & fast_mask];
2464 Вызывает ufbxi_regression_assert(sym != UFBXI_HUFF_UNINITIALIZED_SYM)
2466 Если ((sym & (UFBXI_HUFF_SYM_FAST|UFBXI_HUFF_SYM_END)) != 0)
2467   Возвращает sym
2470 Объявляет — uint32_t tail = (uint32_t)(bits >> fast_bits);
2471 Объявляет — uint32_t long_mask = ufbxi_huff_sym_long_mask(sym);
2472 Если (long_mask)
2473   Записывает в sym значение tree->long_sym[ufbxi_huff_sym_long_offset(sym) + (tail & long_mask)]
2474   Вызывает ufbxi_regression_assert(sym != UFBXI_HUFF_UNINITIALIZED_SYM)
2475   Возвращает sym
2478 Вызывает ufbxi_dev_assert(fast_bits <= 8)
2480 Объявляет — uint32_t code = ufbxi_huff_sym_value(sym);
2481 Объявляет — uint32_t num_bits = fast_bits;
2482 Цикл — for (;;)
2483   Записывает в code значение code << 1 | (tail & 1)
2484   Обновляет tail операцией >>= с 1
2485   Операция — num_bits++
2487   Вызывает ufbxi_regression_assert(num_bits < UFBXI_HUFF_MAX_BITS)
2488   Если (code < tree->past_max_code[num_bits])
2489     Записывает в sym значение tree->sorted_to_sym[(int32_t)code + (int32_t)tree->code_to_sorted[num_bits]]
2490     Вызывает ufbxi_regression_assert(sym != UFBXI_HUFF_UNINITIALIZED_SYM)
2491     Возвращает sym
```

<a id="sym-416810"></a>

## ufbxi_init_static_huff

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2496 · function

```
ufbxi_noinline void ufbxi_init_static_huff(ufbxi_trees * trees,const ufbx_inflate_input * input)
```

AST · строки 2496–2524

```
2498 Объявляет — ptrdiff_t err = 0;
2501 Если (input && input->internal_fast_bits != 0)
2502   Записывает в trees->fast_bits значение (uint32_t)input->internal_fast_bits
2503   Вызывает ufbx_assert(!(trees->fast_bits < 1 || trees->fast_bits == 9 || trees->fast_bits > 10))
2504 Иначе
2505   Записывает в trees->fast_bits значение UFBXI_HUFF_FAST_BITS
2509 Объявляет — uint8_t lit_length_bits[288];
2510 Вызывает memset(lit_length_bits + 0, 8, 144 - 0)
2511 Вызывает memset(lit_length_bits + 144, 9, 256 - 144)
2512 Вызывает memset(lit_length_bits + 256, 7, 280 - 256)
2513 Вызывает memset(lit_length_bits + 280, 8, 288 - 280)
2514 Обновляет err операцией |= с ufbxi_huff_build(&trees->lit_length, lit_length_bits, sizeof(lit_length_bits), ufbxi_deflate_length_lut, 256, trees->fast_bits)
2517 Объявляет — uint8_t dist_bits[32];
2518 Вызывает memset(dist_bits + 0, 5, 32 - 0)
2519 Обновляет err операцией |= с ufbxi_huff_build(&trees->dist, dist_bits, sizeof(dist_bits), ufbxi_deflate_dist_lut, 0, trees->fast_bits)
2522 Вызывает ufbxi_ignore(err)
2523 Вызывает ufbx_assert(err == 0)
```

<a id="sym-416811"></a>

## ufbxi_init_dynamic_huff_tree

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2534 · function

```
ufbxi_noinline ptrdiff_t ufbxi_init_dynamic_huff_tree(ufbxi_deflate_context * dc,const ufbxi_huff_tree * huff_code_length,ufbxi_huff_tree * tree,uint32_t num_symbols,const uint32_t * sym_extra,uint32_t sym_extra_offset,uint32_t fast_bits)
```

AST · строки 2534–2608

```
2537 Объявляет — uint8_t code_lengths[UFBXI_HUFF_MAX_VALUE];
2538 Вызывает ufbx_assert(num_symbols <= UFBXI_HUFF_MAX_VALUE)
2540 Объявляет — uint64_t bits = dc->stream.bits;
2541 Объявляет — size_t left = dc->stream.left;
2542 Объявляет — const char *data = dc->stream.chunk_ptr;
2543 Объявляет — uint32_t bits_counts[UFBXI_HUFF_MAX_BITS];
2544 Вызывает memset(bits_counts, 0, sizeof(bits_counts))
2546 Объявляет — uint32_t symbol_index = 0;
2547 Объявляет — uint8_t prev = 0;
2548 Цикл с условием — while (symbol_index < num_symbols)
2549   Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc->stream)
2550   Если (dc->stream.cancelled)
2550     Возвращает -7
2552   Объявляет — ufbxi_huff_sym sym = ufbxi_huff_decode_bits(huff_code_length, bits, UFBXI_HUFF_CODELEN_FAST_BITS, UFBXI_HUFF_CODELEN_FAST_MASK);
2553   Вызывает ufbxi_regression_assert(sym != UFBXI_HUFF_UNINITIALIZED_SYM)
2555   Объявляет — uint32_t inst = ufbxi_huff_sym_value(sym);
2556   Объявляет — uint32_t sym_len = ufbxi_huff_sym_total_bits(sym);
2558   Обновляет bits операцией >>= с sym_len
2559   Обновляет left операцией -= с sym_len
2561   Если (inst <= 15)
2563     Записывает в prev значение (uint8_t)inst
2564     Записывает в code_lengths[symbol_index++] значение (uint8_t)inst
2565     Операция — bits_counts[(int32_t)inst]++
2566   Иначе
2566     Если (inst == 16)
2568       Объявляет — uint32_t num = 3 + ((uint32_t)bits & 0x3);
2569       Обновляет bits операцией >>= с 2
2570       Обновляет left операцией -= с 2
2571       Если (symbol_index + num > num_symbols)
2571         Возвращает -3
2572       Вызывает memset(code_lengths + symbol_index, prev, num)
2573       Обновляет symbol_index операцией += с num
2574       Обновляет bits_counts[(int32_t)prev] операцией += с num
2575     Иначе
2575       Если (inst == 17)
2577         Объявляет — uint32_t num = 3 + ((uint32_t)bits & 0x7);
2578         Обновляет bits операцией >>= с 3
2579         Обновляет left операцией -= с 3
2580         Если (symbol_index + num > num_symbols)
2580           Возвращает -4
2581         Вызывает memset(code_lengths + symbol_index, 0, num)
2582         Обновляет symbol_index операцией += с num
2583         Записывает в prev значение 0
2584         Обновляет bits_counts[0] операцией += с num
2585       Иначе
2585         Если (inst == 18)
2587           Объявляет — uint32_t num = 11 + ((uint32_t)bits & 0x7f);
2588           Обновляет bits операцией >>= с 7
2589           Обновляет left операцией -= с 7
2590           Если (symbol_index + num > num_symbols)
2590             Возвращает -5
2591           Вызывает memset(code_lengths + symbol_index, 0, num)
2592           Обновляет symbol_index операцией += с num
2593           Записывает в prev значение 0
2594           Обновляет bits_counts[0] операцией += с num
2595         Иначе
2596           Возвращает -6
2600 Объявляет — ptrdiff_t err = ufbxi_huff_build_imp(tree, code_lengths, num_symbols, sym_extra, sym_extra_offset, fast_bits, bits_counts);
2601 Если (err != 0)
2601   Возвращает err
2603 Записывает в dc->stream.bits значение bits
2604 Записывает в dc->stream.left значение left
2605 Записывает в dc->stream.chunk_ptr значение data
2607 Возвращает 0
```

<a id="sym-416812"></a>

## ufbxi_init_dynamic_huff

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2611 · function

```
ufbxi_noinline ptrdiff_t ufbxi_init_dynamic_huff(ufbxi_deflate_context * dc,ufbxi_trees * trees)
```

AST · строки 2611–2661

```
2613 Объявляет — uint64_t bits = dc->stream.bits;
2614 Объявляет — size_t left = dc->stream.left;
2615 Объявляет — const char *data = dc->stream.chunk_ptr;
2616 Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc->stream)
2617 Если (dc->stream.cancelled)
2617   Возвращает -28
2619 Записывает в trees->fast_bits значение dc->fast_bits
2622 Объявляет — uint32_t num_lit_lengths = 257 + (uint32_t)(bits & 0x1f);
2623 Объявляет — uint32_t num_dists = 1 + (uint32_t)(bits >> 5 & 0x1f);
2624 Объявляет — uint32_t num_code_lengths = 4 + (uint32_t)(bits >> 10 & 0xf);
2625 Обновляет bits операцией >>= с 14
2626 Обновляет left операцией -= с 14
2631 Объявляет — uint8_t code_lengths[19];
2632 Вызывает memset(code_lengths, 0, sizeof(code_lengths))
2633 Цикл — for (size_t len_i = 0; len_i < num_code_lengths; len_i++)
2634   Если (len_i == 14)
2635     Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc->stream)
2636     Если (dc->stream.cancelled)
2636       Возвращает -28
2638   Записывает в code_lengths[ufbxi_deflate_code_length_permutation[len_i]] значение (uint32_t)bits & 0x7
2639   Обновляет bits операцией >>= с 3
2640   Обновляет left операцией -= с 3
2643 Записывает в dc->stream.bits значение bits
2644 Записывает в dc->stream.left значение left
2645 Записывает в dc->stream.chunk_ptr значение data
2647 Объявляет — ufbxi_huff_tree huff_code_length;
2648 Объявляет — ptrdiff_t err;
2653 Записывает в err значение ufbxi_huff_build(&huff_code_length, code_lengths, ufbxi_arraycount(code_lengths), NULL, INT32_MAX, UFBXI_HUFF_CODELEN_FAST_BITS)
2654 Если (err)
2654   Возвращает -14 + 1 + err
2655 Записывает в err значение ufbxi_init_dynamic_huff_tree(dc, &huff_code_length, &trees->lit_length, num_lit_lengths, ufbxi_deflate_length_lut, 256, dc->fast_bits)
2656 Если (err)
2656   Возвращает err == -7 ? -28 : -16 + 1 + err
2657 Записывает в err значение ufbxi_init_dynamic_huff_tree(dc, &huff_code_length, &trees->dist, num_dists, ufbxi_deflate_dist_lut, 0, dc->fast_bits)
2658 Если (err)
2658   Возвращает err == -7 ? -28 : -22 + 1 + err
2660 Возвращает 0
```

<a id="sym-416813"></a>

## ufbxi_adler32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2663 · function

```
ufbxi_noinline uint32_t ufbxi_adler32(const void * data,size_t size)
```

AST с фрагментами · строки 2663–2802

```
2665 Объявляет — ufbxi_fast_uint a = 1, b = 0;
2666 Объявляет — const char *p = (const char*)data;
2671 Объявляет — const ufbxi_fast_uint num_before_wrap = sizeof(ufbxi_fast_uint) == 8 ? 380368439u : 5552u;
2673 Объявляет — ufbxi_fast_uint size_left = size;
2674 Цикл с условием — while (size_left > 0)
2675   Объявляет — ufbxi_fast_uint num = size_left <= num_before_wrap ? size_left : num_before_wrap;
2676   Обновляет size_left операцией -= с num
2677   Объявляет — const char *end = p + num;
2680   Цикл с условием — while (p != end && !ufbxi_is_aligned(p, 16))
2681     Обновляет a операцией += с (ufbxi_fast_uint)(uint8_t)p[0]
2681     Обновляет b операцией += с a
2682     Операция — p++
2685   Ветка препроцессора — #if UFBXI_HAS_SSE
2686     Объявляет — static const uint16_t factors[2][8] = { { 16, 15, 14, 13, 12, 11, 10, 9, }, { 8, 7, 6, 5, 4, 3, 2, 1, }, };
2691     Объявляет — const __m128i zero = _mm_setzero_si128();
2692     Объявляет — const __m128i factor_1 = _mm_set1_epi16(1);
2693     Объявляет — const __m128i factor_16 = _mm_set1_epi16(16);
2694     Объявляет — const __m128i factor_lo = _mm_loadu_si128((const __m128i*)factors[0]);
2695     Объявляет — const __m128i factor_hi = _mm_loadu_si128((const __m128i*)factors[1]);
2697     Цикл — for (;;)
2698       Объявляет — size_t chunk_size = ufbxi_min_sz(ufbxi_to_size(end - p), 5803) & ~(size_t)0xff;
2699       Если (chunk_size == 0)
2699         Выходит из ближайшего цикла или switch — break;
2700       Объявляет — const char *chunk_end = p + chunk_size;
2702       Объявляет — __m128i s1 = zero;
2703       Объявляет — __m128i s2 = zero;
2705       Цикл с условием — while (p != chunk_end)
2706         Объявляет — __m128i s1_lo = zero, s1_hi = zero;
2707         Объявляет — __m128i tmp_lo = zero, tmp_hi = zero;
2709         Объявляет — ufbxi_nounroll for (size_t i = 0;
2709         Операция — i < 256
2709         Фрагмент с неоднозначным синтаксисом — i += 32)
2710         Объявляет — __m128i d0 = _mm_load_si128((const __m128i*)(p + i + 0));
2711         Объявляет — __m128i d1 = _mm_load_si128((const __m128i*)(p + i + 16));
2713         Записывает в tmp_lo значение _mm_add_epi16(tmp_lo, s1_lo)
2714         Записывает в tmp_hi значение _mm_add_epi16(tmp_hi, s1_hi)
2715         Записывает в s1_lo значение _mm_add_epi16(s1_lo, _mm_unpacklo_epi8(d0, zero))
2716         Записывает в s1_hi значение _mm_add_epi16(s1_hi, _mm_unpackhi_epi8(d0, zero))
2718         Записывает в tmp_lo значение _mm_add_epi16(tmp_lo, s1_lo)
2719         Записывает в tmp_hi значение _mm_add_epi16(tmp_hi, s1_hi)
2720         Записывает в s1_lo значение _mm_add_epi16(s1_lo, _mm_unpacklo_epi8(d1, zero))
2721         Записывает в s1_hi значение _mm_add_epi16(s1_hi, _mm_unpackhi_epi8(d1, zero))
2724         Записывает в s2 значение _mm_add_epi32(s2, _mm_slli_epi32(s1, 8))
2725         Записывает в s1 значение _mm_add_epi32(s1, _mm_madd_epi16(s1_lo, factor_1))
2726         Записывает в s1 значение _mm_add_epi32(s1, _mm_madd_epi16(s1_hi, factor_1))
2728         Записывает в s2 значение _mm_add_epi32(s2, _mm_madd_epi16(tmp_lo, factor_16))
2729         Записывает в s2 значение _mm_add_epi32(s2, _mm_madd_epi16(tmp_hi, factor_16))
2730         Записывает в s2 значение _mm_add_epi32(s2, _mm_madd_epi16(s1_lo, factor_lo))
2731         Записывает в s2 значение _mm_add_epi32(s2, _mm_madd_epi16(s1_hi, factor_hi))
2733         Обновляет p операцией += с 256
2736       Записывает в s1 значение _mm_add_epi32(s1, _mm_shuffle_epi32(s1, _MM_SHUFFLE(2,3,0,1)))
2737       Записывает в s2 значение _mm_add_epi32(s2, _mm_shuffle_epi32(s2, _MM_SHUFFLE(2,3,0,1)))
2738       Записывает в s1 значение _mm_add_epi32(s1, _mm_shuffle_epi32(s1, _MM_SHUFFLE(1,0,3,2)))
2739       Записывает в s2 значение _mm_add_epi32(s2, _mm_shuffle_epi32(s2, _MM_SHUFFLE(1,0,3,2)))
2741       Обновляет b операцией += с chunk_size * a
2742       Обновляет a операцией += с (uint32_t)_mm_cvtsi128_si32(s1)
2743       Обновляет b операцией += с (uint32_t)_mm_cvtsi128_si32(s2)
2745     Ветка препроцессора — #elif UFBX_LITTLE_ENDIAN
2746       Цикл — for (;;)
2747         Объявляет — size_t chunk_size = ufbxi_min_sz(ufbxi_to_size(end - p), 256*8/4) & ~(size_t)0xf;
2748         Если (chunk_size == 0)
2748           Выходит из ближайшего цикла или switch — break;
2749         Объявляет — const char *chunk_end = p + chunk_size;
2751         Объявляет — uint64_t s1_lo = 0, s1_hi = 0;
2752         Объявляет — uint64_t tmp, s2 = 0;
2753         Объявляет — uint64_t mask8 = UINT64_C(0x00ff00ff00ff00ff);
2754         Объявляет — uint64_t mask16 = UINT64_C(0x0000ffff0000ffff);
2756         Цикл с условием — while (p != chunk_end)
2757           Объявляет — uint64_t d0 = *(const uint64_t*)p;
2758           Объявляет — uint64_t d1 = *(const uint64_t*)(p + 8);
2760           Записывает в tmp значение s1_lo + s1_hi
2761           Обновляет s1_lo операцией += с d0 & mask8
2762           Обновляет s1_hi операцией += с (d0 >> 8) & mask8
2764           Обновляет tmp операцией += с s1_lo + s1_hi
2765           Обновляет s1_lo операцией += с d1 & mask8
2766           Обновляет s1_hi операцией += с (d1 >> 8) & mask8
2768           Обновляет s2 операцией += с (tmp & mask16) + ((tmp >> 16) & mask16)
2769           Обновляет p операцией += с 16
2772         Объявляет — uint64_t s1 = s1_lo + s1_hi;
2773         Записывает в s1 значение (s1 & mask16) + ((s1 >> 16u) & mask16)
2774         Объявляет — ufbxi_fast_uint s1_sum = (ufbxi_fast_uint)(s1 + (s1 >> 32u));
2776         Объявляет — ufbxi_fast_uint s2_sum = (ufbxi_fast_uint)(s2 + (s2 >> 32u)) * 8;
2777         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_lo >> 0) & 0xffff) * 8
2778         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_hi >> 0) & 0xffff) * 7
2779         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_lo >> 16) & 0xffff) * 6
2780         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_hi >> 16) & 0xffff) * 5
2781         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_lo >> 32) & 0xffff) * 4
2782         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_hi >> 32) & 0xffff) * 3
2783         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_lo >> 48) & 0xffff) * 2
2784         Обновляет s2_sum операцией += с ((ufbxi_fast_uint)(s1_hi >> 48) & 0xffff) * 1
2786         Обновляет b операцией += с chunk_size * a
2787         Обновляет a операцией += с s1_sum & 0xffffffffu
2788         Обновляет b операцией += с s2_sum & 0xffffffffu
2792   Цикл с условием — while (p != end)
2793     Обновляет a операцией += с (size_t)(uint8_t)p[0]
2793     Обновляет b операцией += с a
2794     Операция — p++
2797   Обновляет a операцией %= с 65521u
2798   Обновляет b операцией %= с 65521u
2801 Возвращает (uint32_t)((b << 16) | (a & 0xffff))
```

<a id="sym-416814"></a>

## ufbxi_inflate_block_slow

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2805 · function

```
ufbxi_noinline int ufbxi_inflate_block_slow(ufbxi_deflate_context * dc,ufbxi_trees * trees,size_t max_symbols)
```

AST · строки 2805–2903

```
2807 Объявляет — char *out_ptr = dc->out_ptr;
2808 Объявляет — char *const out_begin = dc->out_begin;
2809 Объявляет — char *const out_end = dc->out_end;
2811 Объявляет — uint32_t fast_bits = trees->fast_bits;
2812 Объявляет — uint32_t fast_mask = (1u << fast_bits) - 1;
2814 Объявляет — uint64_t bits = dc->stream.bits;
2815 Объявляет — size_t left = dc->stream.left;
2816 Объявляет — const char *data = dc->stream.chunk_ptr;
2818 Цикл — for (;;)
2819   Если (max_symbols-- == 0)
2819     Выходит из ближайшего цикла или switch — break;
2821   Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc->stream)
2822   Объявляет — uint64_t sym_bits = bits;
2824   Объявляет — ufbxi_huff_sym sym0 = ufbxi_huff_decode_bits(&trees->lit_length, bits, fast_bits, fast_mask);
2825   Вызывает ufbxi_regression_assert(sym0 != UFBXI_HUFF_UNINITIALIZED_SYM)
2827   Объявляет — uint32_t sym0_bits = ufbxi_huff_sym_total_bits(sym0);
2829   Обновляет bits операцией >>= с sym0_bits
2830   Обновляет left операцией -= с sym0_bits
2831   Если (sym0 & UFBXI_HUFF_SYM_END)
2832     Если (ufbxi_huff_sym_value(sym0) != 0)
2832       Возвращает -13
2834     Записывает в dc->out_ptr значение out_ptr
2835     Записывает в dc->stream.bits значение bits
2836     Записывает в dc->stream.left значение left
2837     Записывает в dc->stream.chunk_ptr значение data
2838     Возвращает 0
2839   Иначе
2839     Если ((sym0 & UFBXI_HUFF_SYM_MATCH) == 0)
2840       Если (out_ptr == out_end)
2840         Возвращает -10
2841       Записывает в *out_ptr++ значение (char)ufbxi_huff_sym_value(sym0)
2842       Переходит к следующей итерации — continue;
2845   Объявляет — uint32_t sym0_value = ufbxi_huff_sym_value(sym0);
2846   Объявляет — uint32_t len_shift_base = trees->lit_length.extra_shift_base[sym0_value];
2847   Объявляет — uint16_t len_mask = trees->lit_length.extra_mask[sym0_value];
2848   Объявляет — uint32_t length = (len_shift_base >> 16) + (uint32_t)(ufbxi_wrap_shr64(sym_bits, len_shift_base) & len_mask);
2850   Объявляет — ufbxi_huff_sym sym1 = ufbxi_huff_decode_bits(&trees->dist, bits, fast_bits, fast_mask);
2851   Вызывает ufbxi_regression_assert(sym1 != UFBXI_HUFF_UNINITIALIZED_SYM)
2852   Если (sym1 & UFBXI_HUFF_SYM_END)
2852     Возвращает -11
2854   Объявляет — uint32_t sym1_bits = ufbxi_huff_sym_total_bits(sym1);
2856   Обновляет bits операцией >>= с sym1_bits
2857   Обновляет left операцией -= с sym1_bits
2859   Объявляет — uint32_t sym1_value = ufbxi_huff_sym_value(sym1);
2860   Объявляет — uint32_t dist_shift_base = trees->dist.extra_shift_base[sym1_value];
2861   Объявляет — uint16_t dist_mask = trees->dist.extra_mask[sym1_value];
2862   Объявляет — uint32_t distance = (dist_shift_base >> 16) + (uint32_t)(ufbxi_wrap_shr64(sym_bits, dist_shift_base + sym0) & dist_mask);
2865   Объявляет — size_t out_space = ufbxi_to_size(out_end - out_ptr);
2866   Если ((ptrdiff_t)distance > out_ptr - out_begin || length > out_space)
2867     Возвращает -12
2871   Объявляет — const char *src = out_ptr - distance;
2872   Объявляет — char *dst = out_ptr;
2873   Объявляет — char *end = dst + length;
2874   Обновляет out_ptr операцией += с length
2876   Если (out_space >= length + 16)
2877     Объявляет — uint32_t min_dist = length < 16 ? length : 16;
2878     Если (distance >= min_dist)
2879       Вызывает ufbxi_copy_16_bytes(dst, src)
2880       Цикл с условием — while (length > 16)
2881         Обновляет src операцией += с 16
2882         Обновляет dst операцией += с 16
2883         Обновляет length операцией -= с 16
2884         Вызывает ufbxi_copy_16_bytes(dst, src)
2886     Иначе
2887       Цикл с условием — while (dst != end)
2888         Записывает в *dst++ значение *src++
2891   Иначе
2892     Цикл с условием — while (dst != end)
2893       Записывает в *dst++ значение *src++
2898 Записывает в dc->out_ptr значение out_ptr
2899 Записывает в dc->stream.bits значение bits
2900 Записывает в dc->stream.left значение left
2901 Записывает в dc->stream.chunk_ptr значение data
2902 Возвращает 1
```

<a id="sym-416815"></a>

## ufbxi_inflate_block_fast

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 2911 · function

```
ufbxi_noinline int ufbxi_inflate_block_fast(ufbxi_deflate_context * dc,ufbxi_trees * trees)
```

AST · строки 2911–3091

```
2913 Вызывает ufbxi_dev_assert(!dc->stream.cancelled)
2914 Вызывает ufbxi_dev_assert(trees->fast_bits == UFBXI_HUFF_FAST_BITS)
2915 Вызывает ufbxi_dev_assert(dc->stream.chunk_yield - dc->stream.chunk_ptr >= UFBXI_INFLATE_FAST_MIN_IN)
2916 Вызывает ufbxi_dev_assert(dc->out_end - dc->out_ptr >= UFBXI_INFLATE_FAST_MIN_OUT)
2918 Объявляет — char *out_ptr = dc->out_ptr;
2919 Объявляет — char *const out_begin = dc->out_begin;
2920 Объявляет — char *const out_end = dc->out_end - UFBXI_INFLATE_FAST_MIN_OUT;
2922 Объявляет — const ufbxi_huff_tree *tree_lit_length = &trees->lit_length;
2923 Объявляет — const ufbxi_huff_tree *tree_dist = &trees->dist;
2925 Объявляет — uint64_t bits = dc->stream.bits;
2926 Объявляет — size_t left = dc->stream.left;
2927 Объявляет — const char *data = dc->stream.chunk_ptr;
2928 Объявляет — const char *data_end = dc->stream.chunk_yield - UFBXI_INFLATE_FAST_MIN_IN;
2930 Объявляет — uint64_t sym01_bits;
2931 Объявляет — ufbxi_huff_sym sym0, sym1;
2932 Объявляет — uint64_t refill_bits = ufbxi_read_u64(data);
2934 Операция — #define ufbxi_fast_inflate_refill_and_decode() do { \ ufbxi_macro_bit_refill_fast(bits, left, data, refill_bits); \ sym01_bits = bits; \ sym0 = tree_lit_length->fast_sym[sym01_bits & UFBXI_HUFF_FAST_MASK]; \ sym1 = ((sym0 & UFBXI_HUFF_SYM_MATCH) ? tree_dist : tree_lit_length)->fast_sym[ufbxi_wrap_shr64(sym01_bits, sym0) & UFBXI_HUFF_FAST_MASK]; \ refill_bits = ufbxi_read_u64(data); \ } while (0)
2942 Операция — #define ufbxi_fast_inflate_should_continue() \ (((data_end - data) | (out_end - out_ptr)) >= 0)
2945 Вызывает ufbxi_fast_inflate_refill_and_decode()
2947 Цикл — for (;;)
2948   Если ((sym0 & sym1) & UFBXI_HUFF_SYM_FAST)
2949     Записывает в bits значение ufbxi_wrap_shr64(sym01_bits, sym0 + sym1)
2950     Обновляет left операцией -= с (sym0 + sym1) & 0x3f
2952     Если (((sym0 | sym1) & UFBXI_HUFF_SYM_MATCH) == 0)
2956       Записывает в out_ptr[0] значение (char)ufbxi_huff_sym_value(sym0)
2957       Записывает в out_ptr[1] значение (char)ufbxi_huff_sym_value(sym1)
2958       Обновляет out_ptr операцией += с 2
2960       Вызывает ufbxi_fast_inflate_refill_and_decode()
2961       Если (ufbxi_fast_inflate_should_continue())
2961         Переходит к следующей итерации — continue;
2962       Выходит из ближайшего цикла или switch — break;
2964     Иначе
2964       Если ((sym0 & UFBXI_HUFF_SYM_MATCH) == 0)
2968         Записывает в out_ptr[0] значение (char)ufbxi_huff_sym_value(sym0)
2969         Обновляет out_ptr операцией += с 1
2971         Записывает в sym01_bits значение ufbxi_wrap_shr64(sym01_bits, sym0)
2975         Записывает в sym0 значение sym1
2976         Записывает в sym1 значение tree_dist->fast_sym[bits & UFBXI_HUFF_FAST_MASK]
2978         Если ((sym1 & UFBXI_HUFF_SYM_FAST) == 0)
2980           Если (sym1 & UFBXI_HUFF_SYM_END)
2980             Возвращает -11
2981           Объявляет — uint32_t tail = (uint32_t)(bits >> UFBXI_HUFF_FAST_BITS);
2982           Объявляет — uint32_t long_mask = ufbxi_huff_sym_long_mask(sym1);
2983           Записывает в sym1 значение tree_dist->long_sym[ufbxi_huff_sym_long_offset(sym1) + (tail & long_mask)]
2984           Если (sym1 & UFBXI_HUFF_SYM_END)
2984             Возвращает -11
2987         Записывает в bits значение ufbxi_wrap_shr64(bits, sym1)
2988         Обновляет left операцией -= с sym1 & 0x3f
2989       Иначе
2994   Иначе
2995     Если ((sym0 & (UFBXI_HUFF_SYM_FAST|UFBXI_HUFF_SYM_END)) == 0)
2997       Объявляет — uint32_t tail = (uint32_t)(sym01_bits >> UFBXI_HUFF_FAST_BITS);
2998       Объявляет — uint32_t long_mask = ufbxi_huff_sym_long_mask(sym0);
2999       Записывает в sym0 значение tree_lit_length->long_sym[ufbxi_huff_sym_long_offset(sym0) + (tail & long_mask)]
3002     Объявляет — uint32_t sym0_bits = ufbxi_huff_sym_total_bits(sym0);
3003     Обновляет bits операцией >>= с sym0_bits
3004     Обновляет left операцией -= с sym0_bits
3006     Если (sym0 & UFBXI_HUFF_SYM_END)
3007       Если (ufbxi_huff_sym_value(sym0) != 0)
3007         Возвращает -13
3008       Записывает в dc->out_ptr значение out_ptr
3009       Записывает в dc->stream.bits значение bits
3010       Записывает в dc->stream.left значение left
3011       Записывает в dc->stream.chunk_ptr значение data
3012       Возвращает 0
3015     Если (sym0 & UFBXI_HUFF_SYM_MATCH)
3016       Записывает в sym1 значение tree_dist->fast_sym[bits & UFBXI_HUFF_FAST_MASK]
3018       Если ((sym1 & UFBXI_HUFF_SYM_FAST) == 0)
3020         Если (sym1 & UFBXI_HUFF_SYM_END)
3020           Возвращает -11
3021         Объявляет — uint32_t tail = (uint32_t)(bits >> UFBXI_HUFF_FAST_BITS);
3022         Объявляет — uint32_t long_mask = ufbxi_huff_sym_long_mask(sym1);
3023         Записывает в sym1 значение tree_dist->long_sym[ufbxi_huff_sym_long_offset(sym1) + (tail & long_mask)]
3024         Если (sym1 & UFBXI_HUFF_SYM_END)
3024           Возвращает -11
3027       Записывает в bits значение ufbxi_wrap_shr64(bits, sym1)
3028       Обновляет left операцией -= с sym1 & 0x3f
3029     Иначе
3030       Записывает в *out_ptr++ значение (char)ufbxi_huff_sym_value(sym0)
3032       Вызывает ufbxi_fast_inflate_refill_and_decode()
3033       Если (ufbxi_fast_inflate_should_continue())
3033         Переходит к следующей итерации — continue;
3034       Выходит из ближайшего цикла или switch — break;
3038   Объявляет — uint32_t sym0_value = ufbxi_huff_sym_value(sym0);
3039   Объявляет — uint32_t len_shift_base = trees->lit_length.extra_shift_base[sym0_value];
3040   Объявляет — uint16_t len_mask = trees->lit_length.extra_mask[sym0_value];
3041   Объявляет — uint32_t length = (len_shift_base >> 16) + (uint32_t)(ufbxi_wrap_shr64(sym01_bits, len_shift_base) & len_mask);
3043   Объявляет — uint32_t sym1_value = ufbxi_huff_sym_value(sym1);
3044   Объявляет — uint32_t dist_shift_base = trees->dist.extra_shift_base[sym1_value];
3045   Объявляет — uint16_t dist_mask = trees->dist.extra_mask[sym1_value];
3046   Объявляет — uint32_t distance = (dist_shift_base >> 16) + (uint32_t)(ufbxi_wrap_shr64(sym01_bits, dist_shift_base + sym0) & dist_mask);
3048   Вызывает ufbxi_fast_inflate_refill_and_decode()
3051   Объявляет — ptrdiff_t dst_space = out_end - out_ptr - (ptrdiff_t)length + UFBXI_INFLATE_FAST_MIN_OUT;
3052   Объявляет — ptrdiff_t src_space = out_ptr - out_begin - (ptrdiff_t)distance;
3053   Если ((dst_space | src_space) < 0)
3054     Возвращает -12
3057   Объявляет — const char *src = out_ptr - distance;
3058   Объявляет — char *dst = out_ptr;
3059   Объявляет — char *end = dst + length;
3060   Обновляет out_ptr операцией += с length
3064   Объявляет — uint32_t min_dist = length < 16 ? length : 16;
3065   Если (distance >= min_dist && dst_space >= 16)
3066     Вызывает ufbxi_copy_16_bytes(dst, src)
3067     Цикл с условием — while (length > 16)
3068       Обновляет src операцией += с 16
3069       Обновляет dst операцией += с 16
3070       Обновляет length операцией -= с 16
3071       Вызывает ufbxi_copy_16_bytes(dst, src)
3073   Иначе
3074     Цикл с условием — while (dst != end)
3075       Записывает в *dst++ значение *src++
3079   Если (ufbxi_fast_inflate_should_continue())
3079     Переходит к следующей итерации — continue;
3080   Выходит из ближайшего цикла или switch — break;
3083 Записывает в dc->out_ptr значение out_ptr
3084 Записывает в dc->stream.bits значение bits
3085 Записывает в dc->stream.left значение left
3086 Записывает в dc->stream.chunk_ptr значение data
3087 Возвращает 1
3089 Операция — #undef ufbxi_fast_inflate_refill_and_decode
3090 Операция — #undef ufbxi_fast_inflate_should_continue
```

<a id="sym-416816"></a>

## ufbxi_inflate_init_retain

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3093 · function

```
void ufbxi_inflate_init_retain(ufbx_inflate_retain * retain)
```

AST · строки 3093–3100

```
3095 Объявляет — ufbxi_inflate_retain_imp *ret_imp = (ufbxi_inflate_retain_imp*)retain;
3096 Если (!ret_imp->initialized)
3097   Вызывает ufbxi_init_static_huff(&ret_imp->static_trees, NULL)
3098   Записывает в ret_imp->initialized значение true
```

<a id="sym-416817"></a>

## ufbx_inflate

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3123 · function

```
ufbxi_extern_c ptrdiff_t ufbx_inflate(void * dst,size_t dst_size,const ufbx_inflate_input * input,ufbx_inflate_retain * retain)
```

AST · строки 3123–3267

```
3125 Объявляет — ufbxi_inflate_retain_imp *ret_imp = (ufbxi_inflate_retain_imp*)retain;
3127 Объявляет — ptrdiff_t err;
3128 Объявляет — ufbxi_deflate_context dc;
3129 Вызывает ufbxi_bit_stream_init(&dc.stream, input)
3130 Записывает в dc.out_begin значение (char*)dst
3131 Записывает в dc.out_ptr значение (char*)dst
3132 Записывает в dc.out_end значение (char*)dst + dst_size
3133 Если (input->internal_fast_bits != 0)
3134   Записывает в dc.fast_bits значение (uint32_t)input->internal_fast_bits
3135   Если (dc.fast_bits < 1 || dc.fast_bits == 9 || dc.fast_bits > 10)
3135     Возвращает -29
3136 Иначе
3138   Записывает в dc.fast_bits значение input->total_size > 2048 ? 10 : 8
3141 Объявляет — uint64_t bits = dc.stream.bits;
3142 Объявляет — size_t left = dc.stream.left;
3143 Объявляет — const char *data = dc.stream.chunk_ptr;
3145 Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc.stream)
3146 Если (dc.stream.cancelled)
3146   Возвращает -28
3149 Если (!input->no_header)
3150   Объявляет — size_t cmf = (size_t)(bits & 0xff);
3151   Объявляет — size_t flg = (size_t)(bits >> 8) & 0xff;
3152   Обновляет bits операцией >>= с 16
3153   Обновляет left операцией -= с 16
3155   Если ((cmf & 0xf) != 0x8)
3155     Возвращает -1
3156   Если ((flg & 0x20) != 0)
3156     Возвращает -2
3157   Если ((cmf << 8 | flg) % 31u != 0)
3157     Возвращает -3
3160 Цикл — for (;;)
3161   Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc.stream)
3162   Если (dc.stream.cancelled)
3162     Возвращает -28
3165   Объявляет — size_t header = (size_t)bits & 0x7;
3166   Обновляет bits операцией >>= с 3
3167   Обновляет left операцией -= с 3
3169   Объявляет — size_t type = header >> 1;
3170   Если (type == 0)
3173     Объявляет — size_t align_bits = left & 0x7;
3174     Обновляет bits операцией >>= с align_bits
3175     Обновляет left операцией -= с align_bits
3177     Объявляет — size_t len = (size_t)(bits & 0xffff);
3178     Объявляет — size_t nlen = (size_t)((bits >> 16) & 0xffff);
3179     Если ((len ^ nlen) != 0xffff)
3179       Возвращает -4
3180     Если (dc.out_end - dc.out_ptr < (ptrdiff_t)len)
3180       Возвращает -6
3181     Обновляет bits операцией >>= с 32
3182     Обновляет left операцией -= с 32
3184     Записывает в dc.stream.bits значение bits
3185     Записывает в dc.stream.left значение left
3186     Записывает в dc.stream.chunk_ptr значение data
3189     Если (!ufbxi_bit_copy_bytes(dc.out_ptr, &dc.stream, len))
3189       Возвращает -5
3191     Обновляет dc.out_ptr операцией += с len
3193   Иначе
3193     Если (type <= 2)
3195       Записывает в dc.stream.bits значение bits
3196       Записывает в dc.stream.left значение left
3197       Записывает в dc.stream.chunk_ptr значение data
3199       Объявляет — ufbxi_trees tree_data;
3200       Объявляет — ufbxi_trees *trees;
3201       Если (type == 1)
3203         Если (!ret_imp->initialized)
3204           Вызывает ufbxi_init_static_huff(&ret_imp->static_trees, input)
3205           Записывает в ret_imp->initialized значение true
3207         Записывает в trees значение &ret_imp->static_trees
3208       Иначе
3210         Записывает в err значение ufbxi_init_dynamic_huff(&dc, &tree_data)
3211         Если (err)
3211           Возвращает err
3212         Записывает в trees значение &tree_data
3215       Цикл — for (;;)
3216         Объявляет — bool fast_viable = trees->fast_bits == UFBXI_HUFF_FAST_BITS && dc.out_end - dc.out_ptr >= UFBXI_INFLATE_FAST_MIN_OUT;
3219         Если (fast_viable && dc.stream.chunk_yield - dc.stream.chunk_ptr >= UFBXI_INFLATE_FAST_MIN_IN)
3220           Записывает в err значение ufbxi_inflate_block_fast(&dc, trees)
3221         Иначе
3222           Записывает в err значение ufbxi_inflate_block_slow(&dc, trees, fast_viable ? 32 : SIZE_MAX)
3225         Если (err < 0)
3225           Возвращает err
3228         Если (dc.stream.cancelled)
3228           Возвращает -28
3230         Если (err == 0)
3230           Выходит из ближайшего цикла или switch — break;
3233     Иначе
3235       Возвращает -7
3238   Записывает в bits значение dc.stream.bits
3239   Записывает в left значение dc.stream.left
3240   Записывает в data значение dc.stream.chunk_ptr
3243   Если (header & 1)
3243     Выходит из ближайшего цикла или switch — break;
3249 Объявляет — size_t align_bits = left & 0x7;
3250 Обновляет bits операцией >>= с align_bits
3251 Обновляет left операцией -= с align_bits
3252 Вызывает ufbxi_bit_refill(&bits, &left, &data, &dc.stream)
3253 Если (dc.stream.cancelled)
3253   Возвращает -28
3255 Если (!input->no_checksum)
3256   Объявляет — uint32_t ref = (uint32_t)bits;
3257   Записывает в ref значение (ref>>24) | ((ref>>8)&0xff00) | ((ref<<8)&0xff0000) | (ref<<24)
3259   Объявляет — uint32_t checksum = ufbxi_adler32(dc.out_begin, ufbxi_to_size(dc.out_ptr - dc.out_begin));
3260   Если (ref != checksum)
3261     Возвращает -9
3266 Возвращает dc.out_ptr - dc.out_begin
```

<a id="sym-416818"></a>

## ufbxi_print_append

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3283 · function

```
void ufbxi_print_append(ufbxi_print_buffer * buf,size_t min_width,size_t max_width,const char * str)
```

AST · строки 3283–3296

```
3285 Объявляет — size_t width = 0;
3286 Цикл — for (width = 0; width < max_width; width++)
3287   Если (!str[width])
3287     Выходит из ближайшего цикла или switch — break;
3289 Объявляет — size_t pad = min_width > width ? min_width - width : 0;
3290 Цикл — for (size_t i = 0; i < pad; i++)
3291   Если (buf->pos < buf->length)
3291     Записывает в buf->dst[buf->pos++] значение ' '
3293 Цикл — for (size_t i = 0; i < width; i++)
3294   Если (buf->pos < buf->length)
3294     Записывает в buf->dst[buf->pos++] значение str[i]
```

<a id="sym-416819"></a>

## ufbxi_print_format_int

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3298 · function

```
char * ufbxi_print_format_int(char * buffer,uint64_t value)
```

AST · строки 3298–3307

```
3300 Записывает в *--buffer значение '\0'
3301 Тело цикла — do
3302   Объявляет — uint32_t digit = (uint32_t)(value % 10);
3303   Записывает в value значение value / 10
3304   Записывает в *--buffer значение (char)('0' + digit)
3301 Условие продолжения — (value > 0)
3306 Возвращает buffer
```

<a id="sym-416820"></a>

## ufbxi_vprint

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3309 · function

```
void ufbxi_vprint(ufbxi_print_buffer * buf,const char * fmt,va_list args)
```

AST с фрагментами · строки 3309–3353

```
3311 Объявляет — char buffer[96];
3312 Цикл — for (const char *p = fmt; *p;)
3313   Если (*p == '%' && *++p != '%')
3314     Объявляет — size_t min_width = 0, max_width = SIZE_MAX;
3315     Если (*p == '*')
3316       Операция — p++
3317       Записывает в min_width значение (size_t)va_arg(args, int)
3319     Если (*p == '.')
3320       Вызывает ufbxi_dev_assert(p[1] == '*')
3321       Обновляет p операцией += с 2
3322       Записывает в max_width значение (size_t)va_arg(args, int)
3324     Объявляет — uint32_t flags = 0;
3325     Выбор ветви — switch (*p)
3326       Ветка 'z'
3326         Операция — p++
3326         Обновляет flags операцией |= с UFBXI_PRINT_SIZE_T
3326         Выходит из ближайшего цикла или switch — break;
3327       Ветка default
3327         Выходит из ближайшего цикла или switch — break;
3329     Выбор ветви — switch (*p++)
3330       Ветка 'u'
3330         Обновляет flags операцией |= с UFBXI_PRINT_UNSIGNED
3330         Выходит из ближайшего цикла или switch — break;
3331       Ветка 's'
3331         Обновляет flags операцией |= с UFBXI_PRINT_STRING
3331         Выходит из ближайшего цикла или switch — break;
3332       Ветка default
3332         Выходит из ближайшего цикла или switch — break;
3334     Если (flags & UFBXI_PRINT_STRING)
3335       Объявляет — const char *str = va_arg(args, const char*);
3336       Вызывает ufbxi_print_append(buf, min_width, max_width, str)
3337     Иначе
3337       Если (flags & UFBXI_PRINT_UNSIGNED)
3338         Объявляет — uint64_t value = (flags & UFBXI_PRINT_SIZE_T) != 0 ? (uint64_t)va_arg(args, size_t) : (uint64_t)va_arg(args, uint32_t);
3339         Объявляет — char *str = ufbxi_print_format_int(buffer + sizeof(buffer), value);
3340         Вызывает ufbxi_print_append(buf, min_width, max_width, str)
3341       Иначе
3342         Вызывает ufbxi_unreachable("Bad printf format")
3344   Иначе
3345     Если (buf->pos < buf->length)
3345       Записывает в buf->dst[buf->pos++] значение *p
3346     Операция — p++
3349 Если (buf->length && buf->dst)
3350   Объявляет — size_t end = buf->pos <= buf->length - 1 ? buf->pos : buf->length - 1;
3351   Записывает в buf->dst[end] значение '\0'
```

<a id="sym-416821"></a>

## ufbxi_vsnprintf

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3359 · function

```
ufbxi_noinline int ufbxi_vsnprintf(char * buf,size_t buf_size,const char * fmt,va_list args)
```

AST · строки 3359–3364

```
3361 Объявляет — ufbxi_print_buffer buffer = { buf, buf_size };
3362 Вызывает ufbxi_vprint(&buffer, fmt, args)
3363 Возвращает (int)ufbxi_min_sz(buffer.pos, buf_size - 1)
```

<a id="sym-416822"></a>

## ufbxi_snprintf

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3366 · function

```
ufbxi_noinline int ufbxi_snprintf(char * buf,size_t buf_size,const char * fmt,...)
```

AST · строки 3366–3373

```
3368 Объявляет — va_list args;
3369 Вызывает va_start(args, fmt)
3370 Объявляет — int result = ufbxi_vsnprintf(buf, buf_size, fmt, args);
3371 Вызывает va_end(args)
3372 Возвращает result
```

<a id="sym-416823"></a>

## ufbxi_panicf_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3375 · function

```
ufbxi_noinline void ufbxi_panicf_imp(ufbx_panic * panic,const char * fmt,...)
```

AST · строки 3375–3394

```
3377 Если (panic && panic->did_panic)
3377   Завершает вызов без значения
3379 Объявляет — va_list args;
3381 Если (panic)
3382   Вызывает va_start(args, fmt)
3383   Записывает в panic->did_panic значение true
3384   Записывает в panic->message_length значение (size_t)ufbxi_vsnprintf(panic->message, sizeof(panic->message), fmt, args)
3385   Вызывает va_end(args)
3386 Иначе
3387   Вызывает va_start(args, fmt)
3388   Объявляет — char message[UFBX_PANIC_MESSAGE_LENGTH];
3389   Вызывает ufbxi_vsnprintf(message, sizeof(message), fmt, args)
3390   Вызывает va_end(args)
3392   Вызывает ufbx_panic_handler(message)
```

<a id="sym-416824"></a>

## ufbxi_fail_imp_err

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3402 · function

```
ufbxi_noinline int ufbxi_fail_imp_err(ufbx_error * err,const char * cond,const char * func,uint32_t line)
```

AST · строки 3402–3435

```
3404 Если (cond && cond[0] == '$')
3405   Если (!err->description.data)
3406     Записывает в err->description.data значение cond + 1
3407     Записывает в err->description.length значение strlen(err->description.data)
3410   Ветка препроцессора — #if UFBXI_FEATURE_ERROR_STACK
3412     Записывает в cond значение cond + strlen(cond) + 1
3418 Ветка препроцессора — #if UFBXI_FEATURE_ERROR_STACK
3419   Вызывает ufbx_assert(cond)
3420   Вызывает ufbx_assert(func)
3421   Если (err->stack_size < UFBX_ERROR_STACK_MAX_DEPTH)
3422     Объявляет — ufbx_error_frame *frame = &err->stack[err->stack_size++];
3423     Записывает в frame->description.data значение cond
3424     Записывает в frame->description.length значение strlen(cond)
3425     Записывает в frame->function.data значение func
3426     Записывает в frame->function.length значение strlen(func)
3427     Записывает в frame->source_line значение line
3429   Ветка препроцессора — #else
3430     Вызывает ufbxi_ignore(func)
3431     Вызывает ufbxi_ignore(line)
3434 Возвращает 0
```

<a id="sym-416825"></a>

## ufbxi_utf8_valid_length

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3437 · function

```
ufbxi_nodiscard ufbxi_noinline size_t ufbxi_utf8_valid_length(const char * str,size_t length)
```

AST · строки 3437–3477

```
3439 Объявляет — size_t index = 0;
3440 Цикл с условием — while (index < length)
3441   Объявляет — uint8_t c = (uint8_t)str[index];
3442   Объявляет — size_t left = length - index;
3444   Если ((c & 0x80) == 0)
3445     Если (c != 0)
3446       Обновляет index операцией += с 1
3447       Переходит к следующей итерации — continue;
3449   Иначе
3449     Если ((c & 0xe0) == 0xc0 && left >= 2)
3450       Объявляет — uint8_t t0 = (uint8_t)str[index + 1];
3451       Объявляет — uint32_t code = (uint32_t)c << 8 | (uint32_t)t0;
3452       Если ((code & 0xc0) == 0x80 && code >= 0xc280)
3453         Обновляет index операцией += с 2
3454         Переходит к следующей итерации — continue;
3456     Иначе
3456       Если ((c & 0xf0) == 0xe0 && left >= 3)
3457         Объявляет — uint8_t t0 = (uint8_t)str[index + 1], t1 = (uint8_t)str[index + 2];
3458         Объявляет — uint32_t code = (uint32_t)c << 16 | (uint32_t)t0 << 8 | (uint32_t)t1;
3459         Если ((code & 0xc0c0) == 0x8080 && code >= 0xe0a080 && (code < 0xeda080 || code >= 0xee8080))
3460           Обновляет index операцией += с 3
3461           Переходит к следующей итерации — continue;
3463       Иначе
3463         Если ((c & 0xf8) == 0xf0 && left >= 4)
3464           Объявляет — uint8_t t0 = (uint8_t)str[index + 1], t1 = (uint8_t)str[index + 2], t2 = (uint8_t)str[index + 3];
3465           Объявляет — uint32_t code = (uint32_t)c << 24 | (uint32_t)t0 << 16 | (uint32_t)t1 << 8 | (uint32_t)t2;
3466           Если ((code & 0xc0c0c0) == 0x808080 && code >= 0xf0908080u && code <= 0xf48fbfbfu)
3467             Обновляет index операцией += с 4
3468             Переходит к следующей итерации — continue;
3472   Выходит из ближайшего цикла или switch — break;
3475 Вызывает ufbx_assert(index <= length)
3476 Возвращает index
```

<a id="sym-416826"></a>

## ufbxi_clean_string_utf8

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3479 · function

```
ufbxi_noinline void ufbxi_clean_string_utf8(char * str,size_t length)
```

AST · строки 3479–3487

```
3481 Объявляет — size_t pos = 0;
3482 Цикл — for (;;)
3483   Обновляет pos операцией += с ufbxi_utf8_valid_length(str + pos, length)
3484   Если (pos == length)
3484     Выходит из ближайшего цикла или switch — break;
3485   Записывает в str[pos++] значение '?'
```

<a id="sym-416827"></a>

## ufbxi_set_err_info

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3489 · function

```
ufbxi_noinline void ufbxi_set_err_info(ufbx_error * err,const char * data,size_t length)
```

AST · строки 3489–3499

```
3491 Если (!err)
3491   Завершает вызов без значения
3493 Если (length == SIZE_MAX)
3493   Записывает в length значение strlen(data)
3494 Объявляет — size_t to_copy = ufbxi_min_sz(sizeof(err->info) - 1, length);
3495 Вызывает memcpy(err->info, data, to_copy)
3496 Записывает в err->info[to_copy] значение '\0'
3497 Записывает в err->info_length значение to_copy
3498 Вызывает ufbxi_clean_string_utf8(err->info, err->info_length)
```

<a id="sym-416828"></a>

## ufbxi_fmt_err_info

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3501 · function

```
ufbxi_noinline void ufbxi_fmt_err_info(ufbx_error * err,const char * fmt,...)
```

AST · строки 3501–3510

```
3503 Если (!err)
3503   Завершает вызов без значения
3505 Объявляет — va_list args;
3506 Вызывает va_start(args, fmt)
3507 Записывает в err->info_length значение (size_t)ufbxi_vsnprintf(err->info, sizeof(err->info), fmt, args)
3508 Вызывает va_end(args)
3509 Вызывает ufbxi_clean_string_utf8(err->info, err->info_length)
```

<a id="sym-416829"></a>

## ufbxi_clear_error

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3512 · function

```
ufbxi_noinline void ufbxi_clear_error(ufbx_error * err)
```

AST · строки 3512–3522

```
3514 Если (!err)
3514   Завершает вызов без значения
3516 Записывает в err->type значение UFBX_ERROR_NONE
3517 Записывает в err->description.data значение ufbxi_empty_char
3518 Записывает в err->description.length значение 0
3519 Записывает в err->stack_size значение 0
3520 Записывает в err->info[0] значение '\0'
3521 Записывает в err->info_length значение 0
```

<a id="sym-416830"></a>

## ufbxi_fail_imp_err_no_stack

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3537 · function

```
ufbxi_noinline int ufbxi_fail_imp_err_no_stack(ufbx_error * err)
```

Возвращает результат ufbxi_fail_imp_err с аргументами err, NULL, NULL, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3537–3537

```
3537 Возвращает ufbxi_fail_imp_err(err, NULL, NULL, 0)
```

<a id="sym-416831"></a>

## ufbxi_fix_error_type

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3550 · function

```
ufbxi_noinline void ufbxi_fix_error_type(ufbx_error * error,const char * default_desc,ufbx_error * p_error)
```

AST · строки 3550–3603

```
3552 Объявляет — const char *desc = error->description.data;
3553 Если (!desc)
3553   Записывает в desc значение default_desc
3554 Записывает в error->type значение UFBX_ERROR_UNKNOWN
3555 Если (!strcmp(desc, "Out of memory"))
3556   Записывает в error->type значение UFBX_ERROR_OUT_OF_MEMORY
3557 Иначе
3557   Если (!strcmp(desc, "Memory limit exceeded"))
3558     Записывает в error->type значение UFBX_ERROR_MEMORY_LIMIT
3559   Иначе
3559     Если (!strcmp(desc, "Allocation limit exceeded"))
3560       Записывает в error->type значение UFBX_ERROR_ALLOCATION_LIMIT
3561     Иначе
3561       Если (!strcmp(desc, "Truncated file"))
3562         Записывает в error->type значение UFBX_ERROR_TRUNCATED_FILE
3563       Иначе
3563         Если (!strcmp(desc, "IO error"))
3564           Записывает в error->type значение UFBX_ERROR_IO
3565         Иначе
3565           Если (!strcmp(desc, "Cancelled"))
3566             Записывает в error->type значение UFBX_ERROR_CANCELLED
3567           Иначе
3567             Если (!strcmp(desc, "Unrecognized file format"))
3568               Записывает в error->type значение UFBX_ERROR_UNRECOGNIZED_FILE_FORMAT
3569             Иначе
3569               Если (!strcmp(desc, "File not found"))
3570                 Записывает в error->type значение UFBX_ERROR_FILE_NOT_FOUND
3571               Иначе
3571                 Если (!strcmp(desc, "Empty file"))
3572                   Записывает в error->type значение UFBX_ERROR_EMPTY_FILE
3573                 Иначе
3573                   Если (!strcmp(desc, "External file not found"))
3574                     Записывает в error->type значение UFBX_ERROR_EXTERNAL_FILE_NOT_FOUND
3575                   Иначе
3575                     Если (!strcmp(desc, "Uninitialized options"))
3576                       Записывает в error->type значение UFBX_ERROR_UNINITIALIZED_OPTIONS
3577                     Иначе
3577                       Если (!strcmp(desc, "Zero vertex size"))
3578                         Записывает в error->type значение UFBX_ERROR_ZERO_VERTEX_SIZE
3579                       Иначе
3579                         Если (!strcmp(desc, "Truncated vertex stream"))
3580                           Записывает в error->type значение UFBX_ERROR_TRUNCATED_VERTEX_STREAM
3581                         Иначе
3581                           Если (!strcmp(desc, "Invalid UTF-8"))
3582                             Записывает в error->type значение UFBX_ERROR_INVALID_UTF8
3583                           Иначе
3583                             Если (!strcmp(desc, "Feature disabled"))
3584                               Записывает в error->type значение UFBX_ERROR_FEATURE_DISABLED
3585                             Иначе
3585                               Если (!strcmp(desc, "Bad NURBS geometry"))
3586                                 Записывает в error->type значение UFBX_ERROR_BAD_NURBS
3587                               Иначе
3587                                 Если (!strcmp(desc, "Bad index"))
3588                                   Записывает в error->type значение UFBX_ERROR_BAD_INDEX
3589                                 Иначе
3589                                   Если (!strcmp(desc, "Node depth limit exceeded"))
3590                                     Записывает в error->type значение UFBX_ERROR_NODE_DEPTH_LIMIT
3591                                   Иначе
3591                                     Если (!strcmp(desc, "Threaded ASCII parse error"))
3592                                       Записывает в error->type значение UFBX_ERROR_THREADED_ASCII_PARSE
3593                                     Иначе
3593                                       Если (!strcmp(desc, "Unsafe options"))
3594                                         Записывает в error->type значение UFBX_ERROR_UNSAFE_OPTIONS
3595                                       Иначе
3595                                         Если (!strcmp(desc, "Duplicate override"))
3596                                           Записывает в error->type значение UFBX_ERROR_DUPLICATE_OVERRIDE
3598 Записывает в error->description.data значение desc
3599 Записывает в error->description.length значение strlen(desc)
3600 Если (p_error)
3601   Вызывает memcpy(p_error, error, sizeof(ufbx_error))
```

<a id="sym-416832"></a>

## ufbxi_align_to_mask

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3615 · function

```
ufbxi_forceinline size_t ufbxi_align_to_mask(size_t value,size_t align_mask)
```

AST · строки 3615–3618

```
3617 Возвращает value + (((size_t)0 - value) & align_mask)
```

<a id="sym-416833"></a>

## ufbxi_size_align_mask

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3620 · function

```
ufbxi_forceinline size_t ufbxi_size_align_mask(size_t size)
```

AST · строки 3620–3624

```
3623 Возвращает ((size ^ (size - 1)) >> 1) & (UFBX_MAXIMUM_ALIGNMENT - 1)
```

<a id="sym-416834"></a>

## ufbxi_does_overflow

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3638 · function

```
ufbxi_forceinline bool ufbxi_does_overflow(size_t total,size_t a,size_t b)
```

AST · строки 3638–3645

```
3641 Если (((a | b) >> sizeof(size_t)*4) != 0)
3642   Если (a != 0 && total / a != b)
3642     Возвращает true
3644 Возвращает false
```

<a id="sym-416835"></a>

## ufbxi_alloc_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3647 · function

```
ufbxi_noinline void * ufbxi_alloc_size(ufbxi_allocator * ator,size_t size,size_t n)
```

AST · строки 3647–3687

```
3650 Вызывает ufbx_assert(size > 0)
3651 Если (n == 0)
3651   Возвращает (void*)ufbxi_zero_size_buffer
3653 Объявляет — size_t total = size * n;
3654 Вызывает ufbxi_check_return_err(ator->error, !ufbxi_does_overflow(total, size, n), NULL)
3655 Вызывает ufbxi_check_return_err(ator->error, total <= SIZE_MAX / 2, NULL)
3656 Если (!(total < ator->max_size - ator->current_size))
3657   Вызывает ufbxi_report_err_msg(ator->error, "total <= ator->max_size - ator->current_size", "Memory limit exceeded")
3658   Вызывает ufbxi_fmt_err_info(ator->error, "%s", ator->name)
3659   Возвращает NULL
3661 Если (!(ator->num_allocs < ator->max_allocs))
3662   Вызывает ufbxi_report_err_msg(ator->error, "ator->num_allocs < ator->max_allocs", "Allocation limit exceeded")
3663   Вызывает ufbxi_fmt_err_info(ator->error, "%s", ator->name)
3664   Возвращает NULL
3666 Операция — ator->num_allocs++
3668 Объявляет — void *ptr;
3669 Если (ator->ator.allocator.alloc_fn)
3670   Записывает в ptr значение ator->ator.allocator.alloc_fn(ator->ator.allocator.user, total)
3671 Иначе
3671   Если (ator->ator.allocator.realloc_fn)
3672     Записывает в ptr значение ator->ator.allocator.realloc_fn(ator->ator.allocator.user, NULL, 0, total)
3673   Иначе
3674     Записывает в ptr значение ufbx_malloc(total)
3677 Если (!ptr)
3678   Вызывает ufbxi_report_err_msg(ator->error, "ptr", "Out of memory")
3679   Вызывает ufbxi_fmt_err_info(ator->error, "%s", ator->name)
3680   Возвращает NULL
3682 Вызывает ufbx_assert(ufbxi_is_aligned_mask(ptr, ufbxi_size_align_mask(total)))
3684 Обновляет ator->current_size операцией += с total
3686 Возвращает ptr
```

<a id="sym-416836"></a>

## ufbxi_free_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3689 · prototype

```
void ufbxi_free_size(ufbxi_allocator * ator,size_t size,void * ptr,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-416837"></a>

## ufbxi_realloc_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3690 · function

```
ufbxi_noinline void * ufbxi_realloc_size(ufbxi_allocator * ator,size_t size,void * old_ptr,size_t old_n,size_t n)
```

AST · строки 3690–3731

```
3692 Вызывает ufbx_assert(size > 0)
3694 Если (old_n == 0)
3694   Возвращает ufbxi_alloc_size(ator, size, n)
3695 Если (n == 0)
3695   Вызывает ufbxi_free_size(ator, size, old_ptr, old_n)
3695   Возвращает NULL
3697 Объявляет — size_t old_total = size * old_n;
3698 Объявляет — size_t total = size * n;
3701 Вызывает ufbx_assert(!ufbxi_does_overflow(old_total, size, old_n))
3702 Вызывает ufbx_assert(old_total <= ator->current_size)
3704 Вызывает ufbxi_check_return_err(ator->error, !ufbxi_does_overflow(total, size, n), NULL)
3705 Вызывает ufbxi_check_return_err(ator->error, total <= SIZE_MAX / 2, NULL)
3706 Вызывает ufbxi_check_return_err_msg(ator->error, total <= ator->max_size - ator->current_size, NULL, "Memory limit exceeded")
3707 Вызывает ufbxi_check_return_err_msg(ator->error, ator->num_allocs < ator->max_allocs, NULL, "Allocation limit exceeded")
3708 Операция — ator->num_allocs++
3710 Объявляет — void *ptr;
3711 Если (ator->ator.allocator.realloc_fn)
3712   Записывает в ptr значение ator->ator.allocator.realloc_fn(ator->ator.allocator.user, old_ptr, old_total, total)
3713 Иначе
3713   Если (ator->ator.allocator.alloc_fn)
3715     Записывает в ptr значение ator->ator.allocator.alloc_fn(ator->ator.allocator.user, total)
3716     Если (ptr)
3716       Вызывает memcpy(ptr, old_ptr, old_total)
3717     Если (ator->ator.allocator.free_fn)
3718       Вызывает ator->ator.allocator.free_fn(ator->ator.allocator.user, old_ptr, old_total)
3720   Иначе
3721     Записывает в ptr значение ufbx_realloc(old_ptr, old_total, total)
3724 Вызывает ufbxi_check_return_err_msg(ator->error, ptr, NULL, "Out of memory")
3725 Вызывает ufbx_assert(ufbxi_is_aligned_mask(ptr, ufbxi_size_align_mask(total)))
3727 Обновляет ator->current_size операцией += с total
3728 Обновляет ator->current_size операцией -= с old_total
3730 Возвращает ptr
```

<a id="sym-416838"></a>

## ufbxi_free_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3733 · function

```
ufbxi_noinline void ufbxi_free_size(ufbxi_allocator * ator,size_t size,void * ptr,size_t n)
```

AST · строки 3733–3757

```
3735 Вызывает ufbx_assert(size > 0)
3736 Если (n == 0)
3736   Завершает вызов без значения
3737 Вызывает ufbx_assert(ptr)
3739 Объявляет — size_t total = size * n;
3742 Вызывает ufbx_assert(!ufbxi_does_overflow(total, size, n))
3743 Вызывает ufbx_assert(total <= ator->current_size)
3745 Обновляет ator->current_size операцией -= с total
3747 Если (ator->ator.allocator.alloc_fn || ator->ator.allocator.realloc_fn)
3749   Если (ator->ator.allocator.free_fn)
3750     Вызывает ator->ator.allocator.free_fn(ator->ator.allocator.user, ptr, total)
3751   Иначе
3751     Если (ator->ator.allocator.realloc_fn)
3752       Вызывает ator->ator.allocator.realloc_fn(ator->ator.allocator.user, ptr, total, 0)
3754 Иначе
3755   Вызывает ufbx_free(ptr, total)
```

<a id="sym-416839"></a>

## ufbxi_grow_array_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3759 · function

```
ufbxi_noinline ufbxi_nodiscard bool ufbxi_grow_array_size(ufbxi_allocator * ator,size_t size,void * p_ptr,size_t * p_cap,size_t n)
```

AST · строки 3759–3778

```
3761 Ветка препроцессора — #if defined(UFBX_REGRESSION)
3763   Вызывает ufbxi_check_return_err_msg(ator->error, ator->num_allocs < ator->max_allocs, false, "Allocation limit exceeded")
3764   Операция — ator->num_allocs++
3768 Если (n <= *p_cap)
3768   Возвращает true
3769 Объявляет — void *ptr = *(void**)p_ptr;
3770 Объявляет — size_t old_n = *p_cap;
3771 Если (old_n >= n)
3771   Возвращает true
3772 Объявляет — size_t new_n = ufbxi_max_sz(old_n * 2, n);
3773 Объявляет — void *new_ptr = ufbxi_realloc_size(ator, size, ptr, old_n, new_n);
3774 Если (!new_ptr)
3774   Возвращает false
3775 Записывает в *(void**)p_ptr значение new_ptr
3776 Записывает в *p_cap значение new_n
3777 Возвращает true
```

<a id="sym-416840"></a>

## ufbxi_free_ator

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3780 · function

```
ufbxi_noinline void ufbxi_free_ator(ufbxi_allocator * ator)
```

AST · строки 3780–3789

```
3782 Вызывает ufbx_assert(ator->current_size == 0)
3784 Объявляет — ufbx_free_allocator_fn *free_fn = ator->ator.allocator.free_allocator_fn;
3785 Если (free_fn)
3786   Объявляет — void *user = ator->ator.allocator.user;
3787   Вызывает free_fn(user)
```

<a id="sym-416841"></a>

## ufbxi_push_size_new_block

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 3869 · function

```
ufbxi_noinline void * ufbxi_push_size_new_block(ufbxi_buf * b,size_t size)
```

AST · строки 3869–4011

```
3871 Объявляет — bool huge = size >= b->ator->huge_size;
3875 Объявляет — uint32_t list_ix = ((uint32_t)b->unordered & (uint32_t)huge);
3877 Объявляет — ufbxi_buf_chunk *chunk = b->chunks[list_ix];
3878 Если (chunk)
3879   Если (list_ix == 0)
3882     Обновляет b->pushed_size операцией += с b->pos
3883     Записывает в chunk->pushed_pos значение b->pos
3884     Объявляет — ufbxi_buf_chunk *next = chunk->next;
3885     Цикл с условием — while (next != NULL)
3886       Вызывает ufbx_assert(next->magic == UFBXI_BUF_CHUNK_IMP_MAGIC)
3887       Записывает в chunk значение next
3888       Вызывает ufbx_assert(b->unordered || chunk->pushed_pos == 0)
3889       Записывает в chunk->pushed_pos значение 0
3890       Если (size <= chunk->size)
3891         Записывает в b->chunks[0] значение chunk
3892         Записывает в b->pos значение (uint32_t)size
3893         Записывает в b->size значение chunk->size
3894         Возвращает chunk->data
3896       Записывает в next значение chunk->next
3898   Иначе
3898     Если (b->clearable)
3901       Объявляет — size_t align_mask = ufbxi_size_align_mask(size);
3902       Объявляет — ufbxi_buf_chunk *next = chunk;
3904       Объявляет — ufbxi_buf_chunk *best_chunk = NULL;
3905       Объявляет — size_t best_space = SIZE_MAX;
3912       Цикл — for (size_t i = 0; next && i < UFBXI_HUGE_MAX_SCAN; i++)
3913         Вызывает ufbx_assert(next->magic == UFBXI_BUF_CHUNK_IMP_MAGIC)
3914         Если (next->size < size)
3914           Выходит из ближайшего цикла или switch — break;
3915         Записывает в chunk значение next
3918         Объявляет — size_t pos = ufbxi_align_to_mask(chunk->pushed_pos, align_mask);
3919         Объявляет — size_t space = chunk->size - pos;
3920         Если (size <= space)
3921           Если (space < best_space)
3922             Записывает в best_chunk значение chunk
3923             Записывает в best_space значение space
3927         Записывает в next значение chunk->next
3931       Если (best_chunk)
3932         Объявляет — size_t pos = ufbxi_align_to_mask(best_chunk->pushed_pos, align_mask);
3933         Записывает в best_chunk->pushed_pos значение pos + size
3934         Обновляет b->pushed_size операцией += с size
3935         Возвращает best_chunk->data + pos
3942 Объявляет — size_t chunk_size, next_size;
3946 Если (huge)
3947   Записывает в next_size значение chunk ? chunk->next_size : 4096
3948   Если (next_size > b->ator->chunk_max)
3948     Записывает в next_size значение b->ator->chunk_max
3949   Записывает в chunk_size значение size
3950 Иначе
3951   Записывает в next_size значение chunk ? chunk->next_size * 2 : 4096
3952   Если (next_size > b->ator->chunk_max)
3952     Записывает в next_size значение b->ator->chunk_max
3953   Записывает в chunk_size значение next_size - sizeof(ufbxi_buf_chunk)
3954   Если (chunk_size < size)
3954     Записывает в chunk_size значение size
3958 Записывает в chunk_size значение ufbxi_align_to_mask(chunk_size, 0xf)
3960 Объявляет — ufbxi_buf_chunk *new_chunk = (ufbxi_buf_chunk*)ufbxi_alloc_size(b->ator, 1, sizeof(ufbxi_buf_chunk) + chunk_size);
3961 Если (!new_chunk)
3961   Возвращает NULL
3963 Записывает в new_chunk->prev значение chunk
3964 Записывает в new_chunk->size значение chunk_size
3965 Записывает в new_chunk->next_size значение next_size
3966 Записывает в new_chunk->magic значение UFBXI_BUF_CHUNK_IMP_MAGIC
3967 Записывает в new_chunk->padding_pos значение 0
3968 Записывает в new_chunk->pushed_pos значение 0
3971 Если (chunk)
3972   Объявляет — ufbxi_buf_chunk *next = chunk->next;
3973   Если (next)
3973     Записывает в next->prev значение new_chunk
3974   Записывает в new_chunk->next значение next
3975   Записывает в chunk->next значение new_chunk
3976   Записывает в new_chunk->root значение chunk->root
3977 Иначе
3978   Записывает в new_chunk->next значение NULL
3979   Записывает в new_chunk->root значение new_chunk
3982 Если (list_ix == 0)
3983   Записывает в b->chunks[0] значение new_chunk
3984   Записывает в b->pos значение size
3985   Записывает в b->size значение chunk_size
3986 Иначе
3987   Объявляет — ufbxi_buf_chunk *root = b->chunks[1];
3988   Обновляет b->pushed_size операцией += с size
3989   Если (!root)
3990     Записывает в b->chunks[1] значение new_chunk
3991   Иначе
3991     Если (root->size < chunk_size)
3998       Вызывает ufbx_assert(root->next == new_chunk)
3999       Вызывает ufbx_assert(new_chunk->prev == root)
4000       Если (new_chunk->next)
4000         Записывает в new_chunk->next->prev значение root
4001       Записывает в root->next значение new_chunk->next
4002       Записывает в new_chunk->next значение root
4003       Записывает в new_chunk->prev значение NULL
4004       Записывает в new_chunk->root значение new_chunk
4005       Записывает в b->chunks[1] значение new_chunk
4007   Записывает в new_chunk->pushed_pos значение size
4010 Возвращает new_chunk->data
```

<a id="sym-416842"></a>

## ufbxi_push_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4013 · function

```
ufbxi_noinline void * ufbxi_push_size(ufbxi_buf * b,size_t size,size_t n)
```

AST · строки 4013–4063

```
4016 Вызывает ufbx_assert(size > 0)
4017 Если (n == 0)
4017   Возвращает (void*)ufbxi_zero_size_buffer
4019 Объявляет — size_t total = size * n;
4020 Если (ufbxi_does_overflow(total, size, n))
4020   Возвращает NULL
4022 Ветка препроцессора — #if defined(UFBX_REGRESSION)
4024   Объявляет — ufbxi_allocator *ator = b->ator;
4025   Вызывает ufbxi_check_return_err_msg(ator->error, ator->num_allocs < ator->max_allocs, NULL, "Allocation limit exceeded")
4026   Операция — ator->num_allocs++
4030 Обновляет b->num_items операцией += с n
4033 Объявляет — size_t align_mask = ufbxi_size_align_mask(size);
4034 Объявляет — size_t pos = ufbxi_align_to_mask(b->pos, align_mask);
4036 Если (!b->unordered && pos != b->pos)
4041   Записывает в pos значение ufbxi_align_to_mask(b->pos, 0xf)
4042   Если (total < SIZE_MAX - 16 && total + 16 <= b->size - pos)
4043     Объявляет — ufbxi_buf_chunk *chunk = b->chunks[0];
4044     Объявляет — ufbxi_buf_padding *padding = (ufbxi_buf_padding*)(chunk->data + pos);
4045     Записывает в padding->original_pos значение b->pos
4046     Записывает в padding->prev_padding значение chunk->padding_pos
4047     Записывает в chunk->padding_pos значение pos + 16 + 1
4048     Записывает в b->pos значение pos + 16 + total
4049     Возвращает (char*)padding + 16
4050   Иначе
4051     Возвращает ufbxi_push_size_new_block(b, total)
4053 Иначе
4056   Если (total <= b->size - pos)
4057     Записывает в b->pos значение pos + total
4058     Возвращает b->chunks[0]->data + pos
4059   Иначе
4060     Возвращает ufbxi_push_size_new_block(b, total)
```

<a id="sym-416843"></a>

## ufbxi_push_size_fast

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4065 · function

```
ufbxi_forceinline void * ufbxi_push_size_fast(ufbxi_buf * b,size_t size,size_t n)
```

AST · строки 4065–4096

```
4068 Вызывает ufbxi_regression_assert(size > 0)
4069 Вызывает ufbxi_regression_assert(n > 0)
4071 Объявляет — size_t total = size * n;
4072 Вызывает ufbxi_regression_assert(!ufbxi_does_overflow(total, size, n))
4074 Ветка препроцессора — #if defined(UFBX_REGRESSION)
4076   Объявляет — ufbxi_allocator *ator = b->ator;
4077   Вызывает ufbxi_check_return_err_msg(ator->error, ator->num_allocs < ator->max_allocs, NULL, "Allocation limit exceeded")
4078   Операция — ator->num_allocs++
4082 Обновляет b->num_items операцией += с n
4085 Объявляет — size_t pos = b->pos;
4086 Вызывает ufbxi_regression_assert((pos & ufbxi_size_align_mask(size)) == 0)
4090 Если (total <= b->size - pos)
4091   Записывает в b->pos значение pos + total
4092   Возвращает b->chunks[0]->data + pos
4093 Иначе
4094   Возвращает ufbxi_push_size_new_block(b, total)
```

<a id="sym-416844"></a>

## ufbxi_push_size_zero

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4098 · function

```
ufbxi_noinline void * ufbxi_push_size_zero(ufbxi_buf * b,size_t size,size_t n)
```

AST · строки 4098–4103

```
4100 Объявляет — void *ptr = ufbxi_push_size(b, size, n);
4101 Если (ptr)
4101   Вызывает memset(ptr, 0, size * n)
4102 Возвращает ptr
```

<a id="sym-416845"></a>

## ufbxi_push_size_copy

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4105 · function

```
ufbxi_nodiscard ufbxi_noinline void * ufbxi_push_size_copy(ufbxi_buf * b,size_t size,size_t n,const void * data)
```

AST · строки 4105–4115

```
4108 Вызывает ufbx_assert(size > 0)
4109 Если (n == 0)
4109   Возвращает (void*)ufbxi_zero_size_buffer
4111 Вызывает ufbx_assert(data)
4112 Объявляет — void *ptr = ufbxi_push_size(b, size, n);
4113 Если (ptr)
4113   Вызывает memcpy(ptr, data, size * n)
4114 Возвращает ptr
```

<a id="sym-416846"></a>

## ufbxi_push_size_copy_fast

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4117 · function

```
ufbxi_nodiscard ufbxi_forceinline void * ufbxi_push_size_copy_fast(ufbxi_buf * b,size_t size,size_t n,const void * data)
```

AST · строки 4117–4127

```
4120 Вызывает ufbx_assert(size > 0)
4121 Если (n == 0)
4121   Возвращает (void*)ufbxi_zero_size_buffer
4123 Вызывает ufbx_assert(data)
4124 Объявляет — void *ptr = ufbxi_push_size_fast(b, size, n);
4125 Если (ptr)
4125   Вызывает memcpy(ptr, data, size * n)
4126 Возвращает ptr
```

<a id="sym-416847"></a>

## ufbxi_buf_free_unused

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4129 · function

```
ufbxi_noinline void ufbxi_buf_free_unused(ufbxi_buf * b)
```

AST · строки 4129–4162

```
4131 Вызывает ufbx_assert(!b->unordered)
4133 Объявляет — ufbxi_buf_chunk *chunk = b->chunks[0];
4134 Если (!chunk)
4134   Завершает вызов без значения
4136 Объявляет — ufbxi_buf_chunk *next = chunk->next;
4137 Цикл с условием — while (next)
4138   Объявляет — ufbxi_buf_chunk *to_free = next;
4139   Записывает в next значение next->next
4140   Вызывает ufbx_assert(to_free->magic == UFBXI_BUF_CHUNK_IMP_MAGIC)
4141   Записывает в to_free->magic значение 0
4142   Вызывает ufbxi_free_size(b->ator, 1, to_free, sizeof(ufbxi_buf_chunk) + to_free->size)
4144 Записывает в chunk->next значение NULL
4146 Цикл с условием — while (b->pos == 0 && chunk)
4147   Объявляет — ufbxi_buf_chunk *prev = chunk->prev;
4148   Вызывает ufbx_assert(chunk->magic == UFBXI_BUF_CHUNK_IMP_MAGIC)
4149   Записывает в chunk->magic значение 0
4150   Вызывает ufbxi_free_size(b->ator, 1, chunk, sizeof(ufbxi_buf_chunk) + chunk->size)
4151   Записывает в chunk значение prev
4152   Записывает в b->chunks[0] значение prev
4153   Если (prev)
4154     Записывает в prev->next значение NULL
4155     Записывает в b->pos значение prev->pushed_pos
4156     Записывает в b->size значение prev->size
4157   Иначе
4158     Записывает в b->pos значение 0
4159     Записывает в b->size значение 0
```

<a id="sym-416848"></a>

## ufbxi_pop_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4164 · function

```
ufbxi_noinline void ufbxi_pop_size(ufbxi_buf * b,size_t size,size_t n,void * dst,bool peek)
```

AST · строки 4164–4251

```
4166 Вызывает ufbx_assert(!b->unordered)
4167 Вызывает ufbx_assert(size > 0)
4168 Вызывает ufbx_assert(b->num_items >= n)
4169 Если (!peek)
4169   Обновляет b->num_items операцией -= с n
4171 Объявляет — char *ptr = (char*)dst;
4172 Объявляет — size_t bytes_left = size * n;
4175 Вызывает ufbx_assert(!ufbxi_does_overflow(bytes_left, size, n))
4177 Если (ptr)
4178   Обновляет ptr операцией += с bytes_left
4179   Объявляет — size_t pos = b->pos;
4180   Объявляет — ufbxi_buf_chunk *chunk = b->chunks[0];
4181   Цикл — for (;;)
4182     Если (bytes_left <= pos)
4184       Обновляет pos операцией -= с bytes_left
4185       Если (!peek)
4185         Записывает в b->pos значение pos
4186       Обновляет ptr операцией -= с bytes_left
4187       Если (bytes_left > 0)
4188         Вызывает memcpy(ptr, chunk->data + pos, bytes_left)
4190       Выходит из ближайшего цикла или switch — break;
4191     Иначе
4193       Обновляет ptr операцией -= с pos
4194       Обновляет bytes_left операцией -= с pos
4195       Вызывает memcpy(ptr, chunk->data, pos)
4196       Если (!peek)
4197         Записывает в chunk->pushed_pos значение 0
4198         Записывает в chunk значение chunk->prev
4199         Записывает в b->chunks[0] значение chunk
4200         Записывает в b->size значение chunk->size
4201       Иначе
4202         Записывает в chunk значение chunk->prev
4204       Записывает в pos значение chunk->pushed_pos
4207 Иначе
4208   Объявляет — size_t pos = b->pos;
4209   Объявляет — ufbxi_buf_chunk *chunk = b->chunks[0];
4210   Цикл — for (;;)
4211     Если (bytes_left <= pos)
4213       Обновляет pos операцией -= с bytes_left
4214       Если (!peek)
4214         Записывает в b->pos значение pos
4215       Выходит из ближайшего цикла или switch — break;
4216     Иначе
4218       Обновляет bytes_left операцией -= с pos
4219       Если (!peek)
4220         Записывает в chunk->pushed_pos значение 0
4221         Записывает в chunk значение chunk->prev
4222         Записывает в b->chunks[0] значение chunk
4223         Записывает в b->size значение chunk->size
4224       Иначе
4225         Записывает в chunk значение chunk->prev
4227       Записывает в pos значение chunk->pushed_pos
4232 Если (!peek)
4234   Объявляет — ufbxi_buf_chunk *chunk = b->chunks[0];
4235   Если (chunk)
4236     Объявляет — size_t pos = b->pos, padding_pos = chunk->padding_pos;
4237     Если (pos < padding_pos)
4238       Вызывает ufbx_assert(pos + 1 == padding_pos)
4239       Объявляет — ufbxi_buf_padding *padding = (ufbxi_buf_padding*)(chunk->data + padding_pos - 1 - 16);
4240       Записывает в b->pos значение padding->original_pos
4241       Записывает в chunk->padding_pos значение padding->prev_padding
4247   Если (b->ator->huge_size <= 1)
4248     Вызывает ufbxi_buf_free_unused(b)
```

<a id="sym-416849"></a>

## ufbxi_push_pop_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4253 · function

```
ufbxi_noinline void * ufbxi_push_pop_size(ufbxi_buf * dst,ufbxi_buf * src,size_t size,size_t n)
```

AST · строки 4253–4259

```
4255 Объявляет — void *data = ufbxi_push_size(dst, size, n);
4256 Если (!data)
4256   Возвращает NULL
4257 Вызывает ufbxi_pop_size(src, size, n, data, false)
4258 Возвращает data
```

<a id="sym-416850"></a>

## ufbxi_push_peek_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4261 · function

```
ufbxi_noinline void * ufbxi_push_peek_size(ufbxi_buf * dst,ufbxi_buf * src,size_t size,size_t n)
```

AST · строки 4261–4267

```
4263 Объявляет — void *data = ufbxi_push_size(dst, size, n);
4264 Если (!data)
4264   Возвращает NULL
4265 Вызывает ufbxi_pop_size(src, size, n, data, true)
4266 Возвращает data
```

<a id="sym-416851"></a>

## ufbxi_buf_free

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4269 · function

```
ufbxi_noinline void ufbxi_buf_free(ufbxi_buf * buf)
```

AST с фрагментами · строки 4269–4288

```
4271 Объявляет — ufbxi_nounroll for (size_t i = 0;
4271 Операция — i < 2
4271 Фрагмент с неоднозначным синтаксисом — i++)
4272 Объявляет — ufbxi_buf_chunk *chunk = buf->chunks[i];
4273 Если (chunk)
4274   Записывает в chunk значение chunk->root
4275   Цикл с условием — while (chunk)
4276     Объявляет — ufbxi_buf_chunk *next = chunk->next;
4277     Вызывает ufbx_assert(chunk->magic == UFBXI_BUF_CHUNK_IMP_MAGIC)
4278     Записывает в chunk->magic значение 0
4279     Вызывает ufbxi_free_size(buf->ator, 1, chunk, sizeof(ufbxi_buf_chunk) + chunk->size)
4280     Записывает в chunk значение next
4283 Записывает в buf->chunks[i] значение NULL
4285 Записывает в buf->pos значение 0
4286 Записывает в buf->size значение 0
4287 Записывает в buf->num_items значение 0
```

<a id="sym-416852"></a>

## ufbxi_buf_clear

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4290 · function

```
ufbxi_noinline void ufbxi_buf_clear(ufbxi_buf * buf)
```

AST · строки 4290–4335

```
4293 Вызывает ufbx_assert(!buf->unordered || buf->clearable)
4296 Если (buf->ator->huge_size <= 1)
4297   Вызывает ufbxi_buf_free(buf)
4298   Завершает вызов без значения
4302 Объявляет — ufbxi_buf_chunk *chunk = buf->chunks[0];
4303 Если (chunk)
4304   Объявляет — ufbxi_buf_chunk *root = chunk->root;
4305   Записывает в buf->chunks[0] значение root
4306   Записывает в buf->pos значение 0
4307   Записывает в buf->size значение root->size
4309 Записывает в buf->num_items значение 0
4310 Записывает в buf->pushed_size значение 0
4314 Объявляет — ufbxi_buf_chunk *huge = buf->chunks[1];
4315 Если (huge)
4317   Цикл — for (size_t i = 0; huge && i < UFBXI_HUGE_MAX_SCAN; i++)
4318     Записывает в huge->pushed_pos значение 0
4319     Записывает в huge значение huge->next
4324   Если (huge)
4325     Записывает в huge->prev->next значение NULL
4326     Цикл с условием — while (huge)
4327       Объявляет — ufbxi_buf_chunk *next = huge->next;
4328       Вызывает ufbx_assert(huge->magic == UFBXI_BUF_CHUNK_IMP_MAGIC)
4329       Записывает в huge->magic значение 0
4330       Вызывает ufbxi_free_size(buf->ator, 1, huge, sizeof(ufbxi_buf_chunk) + huge->size)
4331       Записывает в huge значение next
```

<a id="sym-416853"></a>

## ufbxi_map_init

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4384 · function

```
ufbxi_noinline void ufbxi_map_init(ufbxi_map * map,ufbxi_allocator * ator,ufbxi_cmp_fn * cmp_fn,void * cmp_user)
```

AST · строки 4384–4410

```
4386 Записывает в map->ator значение ator
4387 Ветка препроцессора — #if defined(UFBX_REGRESSION)
4394   Объявляет — ufbxi_allocator *regression_ator = (ufbxi_allocator*)ufbx_malloc(sizeof(ufbxi_allocator));
4395   Вызывает ufbx_assert(regression_ator)
4396   Вызывает memset(regression_ator, 0, sizeof(ufbxi_allocator))
4397   Записывает в regression_ator->name значение "regression"
4398   Записывает в regression_ator->error значение ator->error
4399   Записывает в regression_ator->huge_size значение ator->huge_size
4400   Записывает в regression_ator->max_size значение SIZE_MAX
4401   Записывает в regression_ator->max_allocs значение SIZE_MAX
4402   Записывает в regression_ator->chunk_max значение 0x1000000
4403   Записывает в map->aa_buf.ator значение regression_ator
4405   Ветка препроцессора — #else
4406     Записывает в map->aa_buf.ator значение ator
4408 Записывает в map->cmp_fn значение cmp_fn
4409 Записывает в map->cmp_user значение cmp_user
```

<a id="sym-416854"></a>

## ufbxi_map_free

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4412 · function

```
ufbxi_noinline void ufbxi_map_free(ufbxi_map * map)
```

AST с фрагментами · строки 4412–4431

```
4414 Ветка препроцессора — #if defined(UFBX_REGRESSION)
4415   Объявляет — ufbxi_allocator *regression_ator = map->aa_buf.ator;
4418 Вызывает ufbxi_buf_free(&map->aa_buf)
4419 Вызывает ufbxi_free(map->ator, char, map->entries, map->data_size)
4420 Записывает в map->entries значение NULL
4421 Записывает в map->items значение NULL
4422 Записывает в map->aa_root значение NULL
4423 Записывает в map->mask значение map->capacity = map->size = 0
4425 Ветка препроцессора — #if defined(UFBX_REGRESSION)
4426   Если (regression_ator)
4427     Вызывает ufbxi_free_ator(regression_ator)
4428     Вызывает ufbx_free(regression_ator, sizeof(ufbxi_allocator))
```

<a id="sym-416855"></a>

## ufbxi_aa_tree_insert

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4434 · function

```
ufbxi_noinline ufbxi_aa_node * ufbxi_aa_tree_insert(ufbxi_map * map,ufbxi_aa_node * node,const void * value,uint32_t index,size_t item_size)
```

Границы Ctags · строки 4434–4472

```
4438 Если (!node)
4439   Объявляет — ufbxi_aa_node *new_node = ufbxi_push(&map->aa_buf, ufbxi_aa_node, 1);
4440   Если (!new_node)
4440     Возвращает NULL
4441   Записывает в new_node->left значение NULL
4442   Записывает в new_node->right значение NULL
4443   Записывает в new_node->level значение 1
4444   Записывает в new_node->index значение index
4445   Возвращает new_node
4448 Объявляет — void *entry = (char*)map->items + node->index * item_size;
4449 Объявляет — int cmp = map->cmp_fn(map->cmp_user, value, entry);
4450 Если (cmp < 0)
4451   Записывает в node->left значение ufbxi_aa_tree_insert(map, node->left, value, index, item_size)
4452 Иначе
4452   Если (cmp >= 0)
4453     Записывает в node->right значение ufbxi_aa_tree_insert(map, node->right, value, index, item_size)
4456 Если (node->left && node->left->level == node->level)
4457   Объявляет — ufbxi_aa_node *left = node->left;
4458   Записывает в node->left значение left->right
4459   Записывает в left->right значение node
4460   Записывает в node значение left
4463 Если (node->right && node->right->right && node->right->right->level == node->level)
4464   Объявляет — ufbxi_aa_node *right = node->right;
4465   Записывает в node->right значение right->left
4466   Записывает в right->left значение node
4467   Обновляет right->level операцией += с 1
4468   Записывает в node значение right
4471 Возвращает node
```

<a id="sym-416856"></a>

## ufbxi_aa_tree_find

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4474 · function

```
ufbxi_noinline void * ufbxi_aa_tree_find(ufbxi_map * map,const void * value,size_t item_size)
```

AST · строки 4474–4489

```
4476 Объявляет — ufbxi_aa_node *node = map->aa_root;
4477 Цикл с условием — while (node)
4478   Объявляет — void *entry = (char*)map->items + node->index * item_size;
4479   Объявляет — int cmp = map->cmp_fn(map->cmp_user, value, entry);
4480   Если (cmp < 0)
4481     Записывает в node значение node->left
4482   Иначе
4482     Если (cmp > 0)
4483       Записывает в node значение node->right
4484     Иначе
4485       Возвращает entry
4488 Возвращает NULL
```

<a id="sym-416857"></a>

## ufbxi_map_grow_size_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4491 · function

```
ufbxi_noinline bool ufbxi_map_grow_size_imp(ufbxi_map * map,size_t item_size,size_t min_size)
```

AST с фрагментами · строки 4491–4565

```
4493 Вызывает ufbx_assert(min_size > 0)
4494 Объявляет — const double load_factor = 0.7;
4497 Объявляет — size_t num_entries = map->mask + 1;
4498 Объявляет — size_t new_size = (size_t)((double)num_entries * load_factor);
4499 Если (min_size < map->capacity + 1)
4499   Записывает в min_size значение map->capacity + 1
4500 Цикл с условием — while (new_size < min_size)
4501   Обновляет num_entries операцией *= с 2
4502   Записывает в new_size значение (size_t)((double)num_entries * load_factor)
4506 Вызывает ufbxi_check_return_err(map->ator->error, SIZE_MAX / num_entries > sizeof(uint64_t), false)
4507 Объявляет — size_t alloc_size = num_entries * sizeof(uint64_t);
4510 Вызывает ufbxi_check_return_err(map->ator->error, (SIZE_MAX - alloc_size) / new_size > item_size, false)
4511 Объявляет — size_t data_size = alloc_size + new_size * item_size;
4513 Объявляет — char *data = ufbxi_alloc(map->ator, char, data_size);
4514 Вызывает ufbxi_check_return_err(map->ator->error, data, false)
4517 Объявляет — uint64_t *old_entries = map->entries;
4518 Объявляет — uint64_t *new_entries = (uint64_t*)data;
4519 Объявляет — void *new_items = data + alloc_size;
4520 Если (map->size > 0)
4521   Вызывает memcpy(new_items, map->items, item_size * map->size)
4525 Объявляет — uint32_t old_mask = map->mask;
4526 Объявляет — uint32_t new_mask = (uint32_t)(num_entries) - 1;
4527 Вызывает memset(new_entries, 0, sizeof(uint64_t) * num_entries)
4528 Если (old_mask)
4529   Цикл — for (uint32_t i = 0; i <= old_mask; i++)
4530     Объявляет — uint64_t entry, new_entry = old_entries[i];
4531     Если (!new_entry)
4531       Переходит к следующей итерации — continue;
4534     Объявляет — uint32_t old_scan = (uint32_t)(new_entry & old_mask) - 1;
4535     Объявляет — uint32_t hash = ((uint32_t)new_entry & ~old_mask) | ((i - old_scan) & old_mask);
4536     Объявляет — uint32_t slot = hash & new_mask;
4537     Обновляет new_entry операцией &= с ~(uint64_t)new_mask
4541     Объявляет — uint32_t scan = 1;
4542     Цикл с условием — while ((entry = new_entries[slot]) != 0)
4543       Объявляет — uint32_t entry_scan = (uint32_t)(entry & new_mask);
4544       Если (entry_scan < scan)
4545         Записывает в new_entries[slot] значение new_entry + scan
4546         Записывает в new_entry значение (entry & ~(uint64_t)new_mask)
4547         Записывает в scan значение entry_scan
4549       Обновляет scan операцией += с 1
4550       Записывает в slot значение (slot + 1) & new_mask
4552     Записывает в new_entries[slot] значение new_entry + scan
4557 Вызывает ufbxi_free(map->ator, char, (char*)old_entries, map->data_size)
4558 Записывает в map->items значение new_items
4559 Записывает в map->data_size значение data_size
4560 Записывает в map->entries значение new_entries
4561 Записывает в map->mask значение new_mask
4562 Записывает в map->capacity значение (uint32_t)new_size
4564 Возвращает true
```

<a id="sym-416858"></a>

## ufbxi_map_grow_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4567 · function

```
ufbxi_forceinline bool ufbxi_map_grow_size(ufbxi_map * map,size_t size,size_t min_size)
```

AST · строки 4567–4579

```
4569 Ветка препроцессора — #if defined(UFBX_REGRESSION)
4571   Объявляет — ufbxi_allocator *ator = map->ator;
4572   Вызывает ufbxi_check_return_err_msg(ator->error, ator->num_allocs < ator->max_allocs, false, "Allocation limit exceeded")
4573   Операция — ator->num_allocs++
4577 Если (map->size < map->capacity && map->capacity >= min_size)
4577   Возвращает true
4578 Возвращает ufbxi_map_grow_size_imp(map, size, min_size)
```

<a id="sym-416859"></a>

## ufbxi_map_find_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4581 · function

```
ufbxi_noinline void * ufbxi_map_find_size(ufbxi_map * map,size_t size,uint32_t hash,const void * value)
```

AST · строки 4581–4608

```
4583 Объявляет — uint64_t *entries = map->entries;
4584 Объявляет — uint32_t mask = map->mask, scan = 0;
4586 Объявляет — uint32_t ref = hash & ~mask;
4587 Если (!mask || scan == UINT32_MAX)
4587   Возвращает 0
4592 Цикл — for (;;)
4593   Объявляет — uint64_t entry = entries[(hash + scan) & mask];
4594   Обновляет scan операцией += с 1
4595   Если ((uint32_t)entry == ref + scan)
4596     Объявляет — uint32_t index = (uint32_t)(entry >> 32u);
4597     Объявляет — void *data = (char*)map->items + size * index;
4598     Объявляет — int cmp = map->cmp_fn(map->cmp_user, value, data);
4599     Если (cmp == 0)
4599       Возвращает data
4600   Иначе
4600     Если ((entry & mask) < scan)
4601       Если (map->aa_root)
4602         Возвращает ufbxi_aa_tree_find(map, value, size)
4603       Иначе
4604         Возвращает NULL
```

<a id="sym-416860"></a>

## ufbxi_map_insert_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4610 · function

```
ufbxi_noinline void * ufbxi_map_insert_size(ufbxi_map * map,size_t size,uint32_t hash,const void * value)
```

AST · строки 4610–4646

```
4612 Если (!ufbxi_map_grow_size(map, size, 64))
4612   Возвращает NULL
4614 Вызывает ufbxi_regression_assert(ufbxi_map_find_size(map, size, hash, value) == NULL)
4616 Объявляет — uint32_t index = map->size++;
4618 Объявляет — uint64_t *entries = map->entries;
4619 Объявляет — uint32_t mask = map->mask;
4623 Объявляет — uint32_t slot = hash & mask;
4624 Объявляет — uint64_t entry, new_entry = (uint64_t)index << 32u | (hash & ~mask);
4625 Объявляет — uint32_t scan = 1;
4626 Цикл с условием — while ((entry = entries[slot]) != 0)
4627   Объявляет — uint32_t entry_scan = (uint32_t)(entry & mask);
4628   Если (entry_scan < scan)
4629     Записывает в entries[slot] значение new_entry + scan
4630     Записывает в new_entry значение (entry & ~(uint64_t)mask)
4631     Записывает в scan значение entry_scan
4633   Обновляет scan операцией += с 1
4634   Записывает в slot значение (slot + 1) & mask
4636   Если (scan > UFBXI_MAP_MAX_SCAN)
4637     Объявляет — uint32_t new_index = (uint32_t)(new_entry >> 32u);
4638     Объявляет — const void *new_value = new_index == index ? value : (const void*)((char*)map->items + size * new_index);
4639     Записывает в map->aa_root значение ufbxi_aa_tree_insert(map, map->aa_root, new_value, new_index, size)
4640     Возвращает (char*)map->items + size * index
4643 Записывает в entries[slot] значение new_entry + scan
4645 Возвращает (char*)map->items + size * index
```

<a id="sym-416861"></a>

## ufbxi_map_cmp_uint64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4652 · function

```
int ufbxi_map_cmp_uint64(void * user,const void * va,const void * vb)
```

AST · строки 4652–4659

```
4654 Операция — (void)user
4655 Объявляет — uint64_t a = *(const uint64_t*)va, b = *(const uint64_t*)vb;
4656 Если (a < b)
4656   Возвращает -1
4657 Если (a > b)
4657   Возвращает +1
4658 Возвращает 0
```

<a id="sym-416862"></a>

## ufbxi_map_cmp_const_char_ptr

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4661 · function

```
int ufbxi_map_cmp_const_char_ptr(void * user,const void * va,const void * vb)
```

AST · строки 4661–4668

```
4663 Операция — (void)user
4664 Объявляет — const char *a = *(const char **)va, *b = *(const char **)vb;
4665 Если (a < b)
4665   Возвращает -1
4666 Если (a > b)
4666   Возвращает +1
4667 Возвращает 0
```

<a id="sym-416863"></a>

## ufbxi_map_cmp_uintptr

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4670 · function

```
int ufbxi_map_cmp_uintptr(void * user,const void * va,const void * vb)
```

AST · строки 4670–4677

```
4672 Операция — (void)user
4673 Объявляет — uintptr_t a = *(const uintptr_t*)va, b = *(const uintptr_t*)vb;
4674 Если (a < b)
4674   Возвращает -1
4675 Если (a > b)
4675   Возвращает +1
4676 Возвращает 0
```

<a id="sym-416864"></a>

## ufbxi_map_cmp_ptr_id

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4684 · function

```
int ufbxi_map_cmp_ptr_id(void * user,const void * va,const void * vb)
```

AST · строки 4684–4691

```
4686 Операция — (void)user
4687 Объявляет — ufbxi_ptr_id a = *(const ufbxi_ptr_id*)va, b = *(const ufbxi_ptr_id*)vb;
4688 Если (a.id != b.id)
4688   Возвращает a.id < b.id ? -1 : +1
4689 Если (a.ptr != b.ptr)
4689   Возвращает a.ptr < b.ptr ? -1 : +1
4690 Возвращает 0
```

<a id="sym-416865"></a>

## ufbxi_hash_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4695 · function

```
ufbxi_noinline uint32_t ufbxi_hash_string(const char * str,size_t length)
```

AST · строки 4695–4720

```
4697 Объявляет — uint32_t hash = (uint32_t)length;
4698 Объявляет — uint32_t seed = UINT32_C(0x9e3779b9);
4699 Если (length >= 4)
4700   Тело цикла — do
4701     Объявляет — uint32_t word = ufbxi_read_u32(str);
4702     Записывает в hash значение ((hash << 5u | hash >> 27u) ^ word) * seed
4703     Обновляет str операцией += с 4
4704     Обновляет length операцией -= с 4
4700   Условие продолжения — (length >= 4)
4707   Объявляет — uint32_t word = ufbxi_read_u32(str + length - 4);
4708   Записывает в hash значение ((hash << 5u | hash >> 27u) ^ word) * seed
4709 Иначе
4710   Объявляет — uint32_t word = 0;
4711   Если (length >= 1)
4711     Обновляет word операцией |= с (uint32_t)(uint8_t)str[0] << 0
4712   Если (length >= 2)
4712     Обновляет word операцией |= с (uint32_t)(uint8_t)str[1] << 8
4713   Если (length >= 3)
4713     Обновляет word операцией |= с (uint32_t)(uint8_t)str[2] << 16
4714   Записывает в hash значение ((hash << 5u | hash >> 27u) ^ word) * seed
4716 Обновляет hash операцией ^= с hash >> 16
4717 Обновляет hash операцией *= с UINT32_C(0x7feb352d)
4718 Обновляет hash операцией ^= с hash >> 15
4719 Возвращает hash
```

<a id="sym-416866"></a>

## ufbxi_hash_string_check_ascii

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4723 · function

```
ufbxi_noinline uint32_t ufbxi_hash_string_check_ascii(const char * str,size_t length,bool * p_non_ascii)
```

AST · строки 4723–4770

```
4725 Объявляет — uint32_t ascii_mask = 0;
4726 Объявляет — uint32_t zero_mask = 0;
4728 Вызывает ufbx_assert(length > 0)
4730 Объявляет — uint32_t hash = (uint32_t)length;
4731 Объявляет — uint32_t seed = UINT32_C(0x9e3779b9);
4732 Если (length >= 4)
4733   Тело цикла — do
4734     Объявляет — uint32_t word = ufbxi_read_u32(str);
4735     Обновляет ascii_mask операцией |= с word
4736     Обновляет zero_mask операцией |= с UINT32_C(0x80808080) - word
4738     Записывает в hash значение ((hash << 5u | hash >> 27u) ^ word) * seed
4739     Обновляет str операцией += с 4
4740     Обновляет length операцией -= с 4
4733   Условие продолжения — (length >= 4)
4743   Объявляет — uint32_t word = ufbxi_read_u32(str + length - 4);
4744   Обновляет ascii_mask операцией |= с word
4745   Обновляет zero_mask операцией |= с UINT32_C(0x80808080) - word
4747   Записывает в hash значение ((hash << 5u | hash >> 27u) ^ word) * seed
4748 Иначе
4749   Объявляет — uint32_t word = 0;
4750   Если (length >= 1)
4750     Обновляет word операцией |= с (uint32_t)(uint8_t)str[0] << 0
4751   Если (length >= 2)
4751     Обновляет word операцией |= с (uint32_t)(uint8_t)str[1] << 8
4752   Если (length >= 3)
4752     Обновляет word операцией |= с (uint32_t)(uint8_t)str[2] << 16
4754   Обновляет ascii_mask операцией |= с word
4755   Обновляет zero_mask операцией |= с (UINT32_C(0x80808080) >> ((4u - length) * 8u)) - word
4757   Записывает в hash значение ((hash << 5u | hash >> 27u) ^ word) * seed
4761 Если (((ascii_mask | zero_mask) & 0x80808080u) != 0)
4762   Записывает в *p_non_ascii значение true
4765 Обновляет hash операцией ^= с hash >> 16
4766 Обновляет hash операцией *= с UINT32_C(0x7feb352d)
4767 Обновляет hash операцией ^= с hash >> 15
4769 Возвращает hash
```

<a id="sym-416867"></a>

## ufbxi_hash32

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4772 · function

```
ufbxi_unused ufbxi_forceinline uint32_t ufbxi_hash32(uint32_t x)
```

AST · строки 4772–4780

```
4774 Обновляет x операцией ^= с x >> 16
4775 Обновляет x операцией *= с UINT32_C(0x7feb352d)
4776 Обновляет x операцией ^= с x >> 15
4777 Обновляет x операцией *= с UINT32_C(0x846ca68b)
4778 Обновляет x операцией ^= с x >> 16
4779 Возвращает x
```

<a id="sym-416868"></a>

## ufbxi_hash64

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4782 · function

```
ufbxi_unused ufbxi_forceinline uint32_t ufbxi_hash64(uint64_t x)
```

AST · строки 4782–4790

```
4784 Обновляет x операцией ^= с x >> 32
4785 Обновляет x операцией *= с UINT64_C(0xd6e8feb86659fd93)
4786 Обновляет x операцией ^= с x >> 32
4787 Обновляет x операцией *= с UINT64_C(0xd6e8feb86659fd93)
4788 Обновляет x операцией ^= с x >> 32
4789 Возвращает (uint32_t)x
```

<a id="sym-416869"></a>

## ufbxi_hash_uptr

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4792 · function

```
ufbxi_forceinline uint32_t ufbxi_hash_uptr(uintptr_t ptr)
```

AST · строки 4792–4803

```
4794 Ветка препроцессора — #if UFBX_POINTER_SIZE == 8
4795   Возвращает ufbxi_hash64((uint64_t)ptr)
4796   Ветка препроцессора — #elif UFBX_POINTER_SIZE == 4
4797     Возвращает ufbxi_hash32((uint32_t)ptr)
4798     Ветка препроцессора — #else
4799       Если (sizeof(ptr) == 8)
4799         Возвращает ufbxi_hash64((uint64_t)ptr)
4800       Иначе
4800         Если (sizeof(ptr) == 4)
4800           Возвращает ufbxi_hash32((uint32_t)ptr)
4801         Иначе
4801           Возвращает ufbxi_hash_string((const char*)&ptr, sizeof(uintptr_t))
```

<a id="sym-416870"></a>

## ufbxi_hash_ptr_id

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4805 · function

```
ufbxi_forceinline uint32_t ufbxi_hash_ptr_id(ufbxi_ptr_id id)
```

AST · строки 4805–4809

```
4808 Возвращает ufbxi_hash_uptr(id.ptr) ^ ufbxi_hash64(id.id)
```

<a id="sym-416871"></a>

## ufbxi_vwarnf_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4824 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_vwarnf_imp(ufbxi_warnings * ws,ufbx_warning_type type,uint32_t element_id,const char * fmt,va_list args)
```

AST с фрагментами · строки 4824–4863

```
4826 Если (!ws)
4826   Возвращает 1
4831 Если (element_id == ~0u && ws->deferred_element_id_plus_one > 0)
4832   Записывает в element_id значение (ws->deferred_element_id_plus_one - 1) | 0x80000000u
4835 Объявляет — uint32_t has_element_id = element_id != ~0u;
4836 Если (type >= UFBX_WARNING_TYPE_FIRST_DEDUPLICATED)
4837   Объявляет — ufbx_warning *prev = ws->prev_warnings[type][has_element_id];
4838   Если (prev && prev->element_id == element_id)
4839     Операция — prev->count++
4840     Возвращает 1
4844 Объявляет — char desc[256];
4845 Объявляет — size_t desc_len = (size_t)ufbxi_vsnprintf(desc, sizeof(desc), fmt, args);
4847 Вызывает ufbxi_clean_string_utf8(desc, desc_len)
4849 Объявляет — char *desc_copy = ufbxi_push_copy(ws->result, char, desc_len + 1, desc);
4850 Вызывает ufbxi_check_err(ws->error, desc_copy)
4852 Объявляет — ufbx_warning *warning = ufbxi_push(&ws->tmp_stack, ufbx_warning, 1);
4853 Вызывает ufbxi_check_err(ws->error, warning)
4855 Записывает в warning->type значение type
4856 Записывает в warning->description.data значение desc_copy
4857 Записывает в warning->description.length значение desc_len
4858 Записывает в warning->element_id значение element_id
4859 Записывает в warning->count значение 1
4860 Записывает в ws->prev_warnings[type][has_element_id] значение warning
4862 Возвращает 1
```

<a id="sym-416872"></a>

## ufbxi_warnf_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4865 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_warnf_imp(ufbxi_warnings * ws,ufbx_warning_type type,uint32_t element_id,const char * fmt,...)
```

AST · строки 4865–4873

```
4868 Объявляет — va_list args;
4869 Вызывает va_start(args, fmt)
4870 Объявляет — int ok = ufbxi_vwarnf_imp(ws, type, element_id, fmt, args);
4871 Вызывает va_end(args)
4872 Возвращает ok
```

<a id="sym-416873"></a>

## ufbxi_pop_warnings

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4875 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_pop_warnings(ufbxi_warnings * ws,ufbx_warning_list * warnings,bool * p_has_warning)
```

AST с фрагментами · строки 4875–4884

```
4877 Записывает в warnings->count значение ws->tmp_stack.num_items
4878 Записывает в warnings->data значение ufbxi_push_pop(ws->result, &ws->tmp_stack, ufbx_warning, warnings->count)
4879 Вызывает ufbxi_check_err(ws->error, warnings->data)
4880 Вызывает ufbxi_for_list(ufbx_warning, warning, *warnings)
4881 Записывает в p_has_warning[warning->type] значение true
4883 Возвращает 1
```

<a id="sym-416874"></a>

## ufbxi_str_equal

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4909 · function

```
ufbxi_forceinline bool ufbxi_str_equal(ufbx_string a,ufbx_string b)
```

AST · строки 4909–4912

```
4911 Возвращает a.length == b.length && !memcmp(a.data, b.data, a.length)
```

<a id="sym-416875"></a>

## ufbxi_str_less

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4914 · function

```
ufbxi_forceinline bool ufbxi_str_less(ufbx_string a,ufbx_string b)
```

AST · строки 4914–4920

```
4916 Объявляет — size_t len = ufbxi_min_sz(a.length, b.length);
4917 Объявляет — int cmp = memcmp(a.data, b.data, len);
4918 Если (cmp != 0)
4918   Возвращает cmp < 0
4919 Возвращает a.length < b.length
```

<a id="sym-416876"></a>

## ufbxi_str_cmp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4922 · function

```
ufbxi_forceinline int ufbxi_str_cmp(ufbx_string a,ufbx_string b)
```

AST · строки 4922–4929

```
4924 Объявляет — size_t len = ufbxi_min_sz(a.length, b.length);
4925 Объявляет — int cmp = memcmp(a.data, b.data, len);
4926 Если (cmp != 0)
4926   Возвращает cmp
4927 Если (a.length != b.length)
4927   Возвращает a.length < b.length ? -1 : 1
4928 Возвращает 0
```

<a id="sym-416877"></a>

## ufbxi_str_c

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4931 · function

```
ufbxi_forceinline ufbx_string ufbxi_str_c(const char * str)
```

AST · строки 4931–4935

```
4933 Объявляет — ufbx_string s = { str, strlen(str) };
4934 Возвращает s
```

<a id="sym-416878"></a>

## ufbxi_get_concat_key

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4937 · function

```
ufbxi_noinline uint32_t ufbxi_get_concat_key(const ufbx_string * parts,size_t num_parts)
```

AST · строки 4937–4949

```
4939 Объявляет — uint32_t key = 0, shift = 32;
4940 Вложенное определение — ufbxi_for(const ufbx_string, part, parts, num_parts) {
4948 Возвращает key
```

<a id="sym-416879"></a>

## ufbxi_concat_str_cmp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4951 · function

```
ufbxi_noinline int ufbxi_concat_str_cmp(const ufbx_string * ref,const ufbx_string * parts,size_t num_parts)
```

AST · строки 4951–4963

```
4953 Объявляет — const char *ptr = ref->data, *end = ptr + ref->length;
4954 Вложенное определение — ufbxi_for(const ufbx_string, part, parts, num_parts) {
4962 Возвращает ptr == end ? 0 : +1
```

<a id="sym-416880"></a>

## ufbxi_starts_with

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4965 · function

```
ufbxi_forceinline bool ufbxi_starts_with(ufbx_string str,ufbx_string prefix)
```

AST · строки 4965–4968

```
4967 Возвращает str.length >= prefix.length && !memcmp(str.data, prefix.data, prefix.length)
```

<a id="sym-416881"></a>

## ufbxi_ends_with

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4970 · function

```
ufbxi_forceinline bool ufbxi_ends_with(ufbx_string str,ufbx_string suffix)
```

AST · строки 4970–4973

```
4972 Возвращает str.length >= suffix.length && !memcmp(str.data + str.length - suffix.length, suffix.data, suffix.length)
```

<a id="sym-416882"></a>

## ufbxi_remove_prefix_len

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4975 · function

```
ufbxi_noinline bool ufbxi_remove_prefix_len(ufbx_string * str,const char * prefix,size_t prefix_len)
```

AST · строки 4975–4984

```
4977 Объявляет — ufbx_string prefix_str = { prefix, prefix_len };
4978 Если (ufbxi_starts_with(*str, prefix_str))
4979   Обновляет str->data операцией += с prefix_len
4980   Обновляет str->length операцией -= с prefix_len
4981   Возвращает true
4983 Возвращает false
```

<a id="sym-416883"></a>

## ufbxi_remove_suffix_len

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4986 · function

```
ufbxi_noinline bool ufbxi_remove_suffix_len(ufbx_string * str,const char * suffix,size_t suffix_len)
```

AST · строки 4986–4994

```
4988 Объявляет — ufbx_string suffix_str = { suffix, suffix_len };
4989 Если (ufbxi_ends_with(*str, suffix_str))
4990   Обновляет str->length операцией -= с suffix_len
4991   Возвращает true
4993 Возвращает false
```

<a id="sym-416884"></a>

## ufbxi_remove_prefix_str

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 4996 · function

```
ufbxi_forceinline bool ufbxi_remove_prefix_str(ufbx_string * str,ufbx_string prefix)
```

Возвращает результат ufbxi_remove_prefix_len с аргументами str, prefix.data, prefix.length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4996–4999

```
4998 Возвращает ufbxi_remove_prefix_len(str, prefix.data, prefix.length)
```

<a id="sym-416885"></a>

## ufbxi_remove_suffix_c

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5001 · function

```
ufbxi_forceinline bool ufbxi_remove_suffix_c(ufbx_string * str,const char * suffix)
```

AST · строки 5001–5004

```
5003 Возвращает ufbxi_remove_suffix_len(str, suffix, strlen(suffix))
```

<a id="sym-416886"></a>

## ufbxi_map_cmp_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5006 · function

```
int ufbxi_map_cmp_string(void * user,const void * va,const void * vb)
```

AST · строки 5006–5011

```
5008 Операция — (void)user
5009 Объявляет — const ufbx_string *a = (const ufbx_string*)va, *b = (const ufbx_string*)vb;
5010 Возвращает ufbxi_str_cmp(*a, *b)
```

<a id="sym-416887"></a>

## ufbxi_safe_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5013 · function

```
ufbxi_forceinline ufbx_string ufbxi_safe_string(const char * data,size_t length)
```

AST · строки 5013–5017

```
5015 Объявляет — ufbx_string str = { length > 0 ? data : ufbxi_empty_char, length };
5016 Возвращает str
```

<a id="sym-416888"></a>

## ufbxi_string_pool_temp_free

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5019 · function

```
void ufbxi_string_pool_temp_free(ufbxi_string_pool * pool)
```

AST с фрагментами · строки 5019–5023

```
5021 Вызывает ufbxi_free(pool->map.ator, char, pool->temp_str, pool->temp_cap)
5022 Вызывает ufbxi_map_free(&pool->map)
```

<a id="sym-416889"></a>

## ufbxi_add_replacement_char

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5025 · function

```
ufbxi_nodiscard size_t ufbxi_add_replacement_char(ufbxi_string_pool * pool,char * dst,char c)
```

AST · строки 5025–5054

```
5027 Выбор ветви — switch (pool->error_handling)
5029   Ветка UFBX_UNICODE_ERROR_HANDLING_REPLACEMENT_CHARACTER
5030     Записывает в dst[0] значение (char)(uint8_t)0xefu
5031     Записывает в dst[1] значение (char)(uint8_t)0xbfu
5032     Записывает в dst[2] значение (char)(uint8_t)0xbdu
5033     Возвращает 3
5035   Ветка UFBX_UNICODE_ERROR_HANDLING_UNDERSCORE
5036     Записывает в dst[0] значение '_'
5037     Возвращает 1
5039   Ветка UFBX_UNICODE_ERROR_HANDLING_QUESTION_MARK
5040     Записывает в dst[0] значение '?'
5041     Возвращает 1
5043   Ветка UFBX_UNICODE_ERROR_HANDLING_REMOVE
5044     Возвращает 0
5046   Ветка UFBX_UNICODE_ERROR_HANDLING_UNSAFE_IGNORE
5047     Записывает в dst[0] значение c
5048     Возвращает 1
5050   Ветка default
5051     Возвращает 0
```

<a id="sym-416890"></a>

## ufbxi_sanitize_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5056 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_sanitize_string(ufbxi_string_pool * pool,ufbxi_sanitized_string * sanitized,const char * str,size_t length,size_t valid_length,bool push_both)
```

AST · строки 5056–5157

```
5059 Вызывает ufbx_assert(valid_length < length)
5060 Вызывает ufbxi_check_err_msg(pool->error, pool->error_handling != UFBX_UNICODE_ERROR_HANDLING_ABORT_LOADING, "Invalid UTF-8")
5061 Вызывает ufbxi_check_err(pool->error, ufbxi_warnf_imp(pool->warnings, UFBX_WARNING_BAD_UNICODE, ~0u, "Bad UTF-8 string"))
5063 Объявляет — size_t index = valid_length;
5064 Объявляет — size_t dst_len = index;
5065 Если (push_both)
5067   Вызывает ufbxi_check_err(pool->error, length <= SIZE_MAX / 2 - 64)
5068   Вызывает ufbxi_check_err(pool->error, ufbxi_grow_array(pool->map.ator, &pool->temp_str, &pool->temp_cap, length * 2 + 64))
5069   Вызывает memcpy(pool->temp_str, str, length)
5070   Записывает в pool->temp_str[length] значение '\0'
5071   Вызывает memcpy(pool->temp_str + length + 1, str, index)
5072   Обновляет dst_len операцией += с length + 1
5073 Иначе
5076   Вызывает ufbxi_check_err(pool->error, length <= SIZE_MAX - 64)
5077   Вызывает ufbxi_check_err(pool->error, ufbxi_grow_array(pool->map.ator, &pool->temp_str, &pool->temp_cap, length + 64))
5078   Вызывает memcpy(pool->temp_str, str, index)
5081 Объявляет — char *dst = pool->temp_str;
5082 Цикл с условием — while (index < length)
5083   Объявляет — uint8_t c = (uint8_t)str[index];
5084   Объявляет — size_t left = length - index;
5087   Если (pool->temp_cap - dst_len < 16)
5088     Вызывает ufbxi_check_err(pool->error, ufbxi_grow_array(pool->map.ator, &pool->temp_str, &pool->temp_cap, dst_len + 16))
5089     Записывает в dst значение pool->temp_str
5092   Если ((c & 0x80) == 0)
5093     Если (c != 0)
5094       Записывает в dst[dst_len] значение (char)c
5095       Обновляет dst_len операцией += с 1
5096       Обновляет index операцией += с 1
5097       Переходит к следующей итерации — continue;
5099   Иначе
5099     Если ((c & 0xe0) == 0xc0 && left >= 2)
5100       Объявляет — uint8_t t0 = (uint8_t)str[index + 1];
5101       Объявляет — uint32_t code = (uint32_t)c << 8 | (uint32_t)t0 << 0;
5102       Если ((code & 0xc0) == 0x80 && code >= 0xc280)
5103         Записывает в dst[dst_len + 0] значение (char)c
5104         Записывает в dst[dst_len + 1] значение (char)t0
5105         Обновляет dst_len операцией += с 2
5106         Обновляет index операцией += с 2
5107         Переходит к следующей итерации — continue;
5109     Иначе
5109       Если ((c & 0xf0) == 0xe0 && left >= 3)
5110         Объявляет — uint8_t t0 = (uint8_t)str[index + 1], t1 = (uint8_t)str[index + 2];
5111         Объявляет — uint32_t code = (uint32_t)c << 16 | (uint32_t)t0 << 8 | (uint32_t)t1;
5112         Если ((code & 0xc0c0) == 0x8080 && code >= 0xe0a080 && (code < 0xeda080 || code >= 0xee8080))
5113           Записывает в dst[dst_len + 0] значение (char)c
5114           Записывает в dst[dst_len + 1] значение (char)t0
5115           Записывает в dst[dst_len + 2] значение (char)t1
5116           Обновляет dst_len операцией += с 3
5117           Обновляет index операцией += с 3
5118           Переходит к следующей итерации — continue;
5120       Иначе
5120         Если ((c & 0xf8) == 0xf0 && left >= 4)
5121           Объявляет — uint8_t t0 = (uint8_t)str[index + 1], t1 = (uint8_t)str[index + 2], t2 = (uint8_t)str[index + 3];
5122           Объявляет — uint32_t code = (uint32_t)c << 24 | (uint32_t)t0 << 16 | (uint32_t)t1 << 8 | (uint32_t)t2;
5123           Если ((code & 0xc0c0c0) == 0x808080 && code >= 0xf0908080u && code <= 0xf48fbfbfu)
5124             Записывает в dst[dst_len + 0] значение (char)c
5125             Записывает в dst[dst_len + 1] значение (char)t0
5126             Записывает в dst[dst_len + 2] значение (char)t1
5127             Записывает в dst[dst_len + 3] значение (char)t2
5128             Обновляет dst_len операцией += с 4
5129             Обновляет index операцией += с 4
5130             Переходит к следующей итерации — continue;
5134   Обновляет dst_len операцией += с ufbxi_add_replacement_char(pool, dst + dst_len, (char)c)
5135   Операция — index++
5142 Вызывает ufbxi_check_err(pool->error, length <= UINT32_MAX)
5143 Записывает в sanitized->raw_data значение pool->temp_str
5144 Если (push_both)
5146   Объявляет — size_t utf8_length = dst_len - (length + 1);
5147   Вызывает ufbxi_check_err(pool->error, utf8_length < UINT32_MAX)
5148   Записывает в sanitized->raw_length значение (uint32_t)length
5149   Записывает в sanitized->utf8_length значение (uint32_t)utf8_length
5150 Иначе
5151   Вызывает ufbxi_check_err(pool->error, dst_len <= UINT32_MAX)
5152   Записывает в sanitized->raw_length значение (uint32_t)dst_len
5153   Записывает в sanitized->utf8_length значение 0
5156 Возвращает 1
```

<a id="sym-416891"></a>

## ufbxi_push_sanitized_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5159 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_push_sanitized_string(ufbxi_string_pool * pool,ufbxi_sanitized_string * sanitized,const char * str,size_t length,uint32_t hash,bool raw)
```

AST с фрагментами · строки 5159–5200

```
5161 Вызывает ufbxi_regression_assert(hash == ufbxi_hash_string(str, length))
5163 Вызывает ufbxi_check_err(pool->error, length <= UINT32_MAX)
5164 Вызывает ufbxi_check_err(pool->error, ufbxi_map_grow(&pool->map, ufbx_string, pool->initial_size))
5166 Объявляет — const char *total_data = str;
5167 Объявляет — size_t total_length = length;
5169 Записывает в sanitized->raw_length значение (uint32_t)length
5170 Записывает в sanitized->utf8_length значение 0
5172 Если (!raw)
5173   Объявляет — size_t valid_length = ufbxi_utf8_valid_length(str, length);
5174   Если (valid_length != length)
5175     Вызывает ufbxi_check_err(pool->error, ufbxi_sanitize_string(pool, sanitized, str, length, valid_length, true))
5176     Записывает в total_data значение sanitized->raw_data
5177     Записывает в total_length значение sanitized->raw_length + sanitized->utf8_length + 1
5178     Записывает в hash значение ufbxi_hash_string(str, length)
5182 Объявляет — ufbx_string ref = { total_data, total_length };
5184 Объявляет — ufbx_string *entry = ufbxi_map_find(&pool->map, ufbx_string, hash, &ref);
5185 Если (entry)
5186   Записывает в sanitized->raw_data значение entry->data
5187 Иначе
5188   Записывает в entry значение ufbxi_map_insert(&pool->map, ufbx_string, hash, &ref)
5189   Вызывает ufbxi_check_err(pool->error, entry)
5190   Записывает в entry->length значение total_length
5191   Объявляет — char *dst = ufbxi_push(&pool->buf, char, total_length + 1);
5192   Вызывает ufbxi_check_err(pool->error, dst)
5193   Вызывает memcpy(dst, total_data, total_length)
5194   Записывает в dst[total_length] значение '\0'
5195   Записывает в entry->data значение dst
5196   Записывает в sanitized->raw_data значение dst
5199 Возвращает 1
```

<a id="sym-416892"></a>

## ufbxi_push_string_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5202 · function

```
ufbxi_nodiscard ufbxi_noinline const char * ufbxi_push_string_imp(ufbxi_string_pool * pool,const char * str,size_t length,size_t * p_out_length,bool copy,bool raw)
```

AST с фрагментами · строки 5202–5244

```
5204 Если (length == 0)
5204   Возвращает ufbxi_empty_char
5206 Вызывает ufbxi_check_return_err(pool->error, ufbxi_map_grow(&pool->map, ufbx_string, pool->initial_size), NULL)
5208 Объявляет — uint32_t hash;
5209 Если (raw)
5210   Записывает в hash значение ufbxi_hash_string(str, length)
5211 Иначе
5212   Объявляет — bool non_ascii = false;
5213   Записывает в hash значение ufbxi_hash_string_check_ascii(str, length, &non_ascii)
5214   Если (non_ascii)
5215     Объявляет — size_t valid_length = ufbxi_utf8_valid_length(str, length);
5216     Если (valid_length < length)
5217       Объявляет — ufbxi_sanitized_string sanitized;
5218       Вызывает ufbxi_check_return_err(pool->error, ufbxi_sanitize_string(pool, &sanitized, str, length, valid_length, false), NULL)
5219       Записывает в str значение sanitized.raw_data
5220       Записывает в length значение sanitized.raw_length
5221       Записывает в hash значение ufbxi_hash_string(str, length)
5222       Записывает в *p_out_length значение length
5227 Объявляет — ufbx_string ref = { str, length };
5229 Объявляет — ufbx_string *entry = ufbxi_map_find(&pool->map, ufbx_string, hash, &ref);
5230 Если (entry)
5230   Возвращает entry->data
5231 Записывает в entry значение ufbxi_map_insert(&pool->map, ufbx_string, hash, &ref)
5232 Вызывает ufbxi_check_return_err(pool->error, entry, NULL)
5233 Записывает в entry->length значение length
5234 Если (copy)
5235   Объявляет — char *dst = ufbxi_push(&pool->buf, char, length + 1);
5236   Вызывает ufbxi_check_return_err(pool->error, dst, NULL)
5237   Вызывает memcpy(dst, str, length)
5238   Записывает в dst[length] значение '\0'
5239   Записывает в entry->data значение dst
5240 Иначе
5241   Записывает в entry->data значение str
5243 Возвращает entry->data
```

<a id="sym-416893"></a>

## ufbxi_push_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5246 · function

```
ufbxi_nodiscard ufbxi_forceinline const char * ufbxi_push_string(ufbxi_string_pool * pool,const char * str,size_t length,size_t * p_out_length,bool raw)
```

Возвращает результат ufbxi_push_string_imp с аргументами pool, str, length, p_out_length, true, raw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5246–5249

```
5248 Возвращает ufbxi_push_string_imp(pool, str, length, p_out_length, true, raw)
```

<a id="sym-416894"></a>

## ufbxi_push_string_place

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5251 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_push_string_place(ufbxi_string_pool * pool,const char ** p_str,size_t * p_length,bool raw)
```

AST · строки 5251–5260

```
5253 Объявляет — const char *str = *p_str;
5254 Объявляет — size_t length = *p_length;
5255 Вызывает ufbxi_check_err(pool->error, str || length == 0)
5256 Записывает в str значение ufbxi_push_string(pool, str, length, p_length, raw)
5257 Вызывает ufbxi_check_err(pool->error, str)
5258 Записывает в *p_str значение str
5259 Возвращает 1
```

<a id="sym-416895"></a>

## ufbxi_push_string_place_str

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5262 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_push_string_place_str(ufbxi_string_pool * pool,ufbx_string * p_str,bool raw)
```

AST · строки 5262–5266

```
5264 Вызывает ufbxi_check_err(pool->error, p_str)
5265 Возвращает ufbxi_push_string_place(pool, &p_str->data, &p_str->length, raw)
```

<a id="sym-416896"></a>

## ufbxi_push_string_place_blob

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5268 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_push_string_place_blob(ufbxi_string_pool * pool,ufbx_blob * p_blob,bool raw)
```

AST · строки 5268–5277

```
5270 Если (p_blob->size == 0)
5271   Записывает в p_blob->data значение NULL
5272   Возвращает 1
5274 Записывает в p_blob->data значение ufbxi_push_string(pool, (const char*)p_blob->data, p_blob->size, &p_blob->size, raw)
5275 Вызывает ufbxi_check_err(pool->error, p_blob->data)
5276 Возвращает 1
```

<a id="sym-416897"></a>

## ufbxi_add3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5897 · function

```
ufbx_inline ufbx_vec3 ufbxi_add3(ufbx_vec3 a,ufbx_vec3 b)
```

AST · строки 5897–5900

```
5898 Объявляет — ufbx_vec3 v = { a.x + b.x, a.y + b.y, a.z + b.z };
5899 Возвращает v
```

<a id="sym-416898"></a>

## ufbxi_sub3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5902 · function

```
ufbx_inline ufbx_vec3 ufbxi_sub3(ufbx_vec3 a,ufbx_vec3 b)
```

AST · строки 5902–5905

```
5903 Объявляет — ufbx_vec3 v = { a.x - b.x, a.y - b.y, a.z - b.z };
5904 Возвращает v
```

<a id="sym-416899"></a>

## ufbxi_mul3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5907 · function

```
ufbx_inline ufbx_vec3 ufbxi_mul3(ufbx_vec3 a,ufbx_real b)
```

AST · строки 5907–5910

```
5908 Объявляет — ufbx_vec3 v = { a.x * b, a.y * b, a.z * b };
5909 Возвращает v
```

<a id="sym-416900"></a>

## ufbxi_lerp3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5912 · function

```
ufbx_inline ufbx_vec3 ufbxi_lerp3(ufbx_vec3 a,ufbx_vec3 b,ufbx_real t)
```

AST · строки 5912–5916

```
5913 Объявляет — ufbx_real u = 1.0f - t;
5914 Объявляет — ufbx_vec3 v = { a.x*u + b.x*t, a.y*u + b.y*t, a.z*u + b.z*t };
5915 Возвращает v
```

<a id="sym-416901"></a>

## ufbxi_dot3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5918 · function

```
ufbx_inline ufbx_real ufbxi_dot3(ufbx_vec3 a,ufbx_vec3 b)
```

AST · строки 5918–5920

```
5919 Возвращает a.x*b.x + a.y*b.y + a.z*b.z
```

<a id="sym-416902"></a>

## ufbxi_length3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5922 · function

```
ufbx_inline ufbx_real ufbxi_length3(ufbx_vec3 v)
```

AST · строки 5922–5925

```
5924 Возвращает (ufbx_real)ufbx_sqrt(v.x*v.x + v.y*v.y + v.z*v.z)
```

<a id="sym-416903"></a>

## ufbxi_min3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5927 · function

```
ufbx_inline ufbx_real ufbxi_min3(ufbx_vec3 v)
```

AST · строки 5927–5930

```
5929 Возвращает ufbxi_min_real(ufbxi_min_real(v.x, v.y), v.z)
```

<a id="sym-416904"></a>

## ufbxi_cross3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5932 · function

```
ufbx_inline ufbx_vec3 ufbxi_cross3(ufbx_vec3 a,ufbx_vec3 b)
```

AST · строки 5932–5935

```
5933 Объявляет — ufbx_vec3 v = { a.y*b.z - a.z*b.y, a.z*b.x - a.x*b.z, a.x*b.y - a.y*b.x };
5934 Возвращает v
```

<a id="sym-416905"></a>

## ufbxi_normalize3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5937 · function

```
ufbx_inline ufbx_vec3 ufbxi_normalize3(ufbx_vec3 a)
```

AST · строки 5937–5945

```
5938 Объявляет — ufbx_real len = (ufbx_real)ufbx_sqrt(ufbxi_dot3(a, a));
5939 Если (len > UFBX_EPSILON)
5940   Возвращает ufbxi_mul3(a, (ufbx_real)1.0 / len)
5941 Иначе
5942   Объявляет — ufbx_vec3 zero = { (ufbx_real)0 };
5943   Возвращает zero
```

<a id="sym-416906"></a>

## ufbxi_distsq2

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5947 · function

```
ufbx_inline ufbx_real ufbxi_distsq2(ufbx_vec2 a,ufbx_vec2 b)
```

AST · строки 5947–5950

```
5948 Объявляет — ufbx_real dx = a.x - b.x, dy = a.y - b.y;
5949 Возвращает dx*dx + dy*dy
```

<a id="sym-416907"></a>

## ufbxi_slow_normalize3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5952 · function

```
ufbxi_noinline ufbx_vec3 ufbxi_slow_normalize3(const ufbx_vec3 * a)
```

Возвращает результат ufbxi_normalize3 с аргументами *a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5952–5954

```
5953 Возвращает ufbxi_normalize3(*a)
```

<a id="sym-416908"></a>

## ufbxi_slow_normalized_cross3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 5956 · function

```
ufbxi_noinline ufbx_vec3 ufbxi_slow_normalized_cross3(const ufbx_vec3 * a,const ufbx_vec3 * b)
```

AST · строки 5956–5958

```
5957 Возвращает ufbxi_normalize3(ufbxi_cross3(*a, *b))
```

<a id="sym-416909"></a>

## ufbxi_thread_pool_execute

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6004 · function

```
void ufbxi_thread_pool_execute(ufbxi_thread_pool * pool,uint32_t index)
```

AST · строки 6004–6012

```
6006 Объявляет — ufbxi_task_imp *imp = &pool->tasks[index % pool->num_tasks];
6007 Если (imp->fn(&imp->task))
6008   Записывает в imp->task.error значение NULL
6009 Иначе
6009   Если (!imp->task.error)
6010     Записывает в imp->task.error значение ""
```

<a id="sym-416910"></a>

## ufbxi_thread_pool_update_finished

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6014 · function

```
ufbxi_noinline void ufbxi_thread_pool_update_finished(ufbxi_thread_pool * pool,uint32_t max_index)
```

AST · строки 6014–6024

```
6016 Цикл с условием — while (pool->wait_index < max_index)
6017   Объявляет — ufbxi_task_imp *task = &pool->tasks[pool->wait_index % pool->num_tasks];
6018   Если (!pool->failed && task->task.error)
6019     Записывает в pool->failed значение true
6020     Записывает в pool->error_desc значение task->task.error
6022   Обновляет pool->wait_index операцией += с 1
```

<a id="sym-416911"></a>

## ufbxi_thread_pool_wait_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6026 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_thread_pool_wait_imp(ufbxi_thread_pool * pool,uint32_t group,bool can_fail)
```

AST · строки 6026–6045

```
6028 Объявляет — uint32_t max_index = pool->groups[group].max_index;
6030 Если (pool->groups[group].wait_index < max_index)
6031   Вызывает pool->opts.pool.wait_fn(pool->opts.pool.user, (ufbx_thread_pool_context)pool, group, max_index)
6032   Записывает в pool->groups[group].wait_index значение max_index
6034 Вызывает ufbxi_thread_pool_update_finished(pool, max_index)
6036 Если (pool->failed && can_fail)
6037   Объявляет — ufbx_error *error = pool->error;
6038   Если (pool->error_desc)
6039     Записывает в error->description.data значение pool->error_desc
6040     Записывает в error->description.length значение strlen(pool->error_desc)
6042   Вызывает ufbxi_fail_err(error, "Task failed")
6044 Возвращает 1
```

<a id="sym-416912"></a>

## ufbxi_thread_pool_wait_group

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6047 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_thread_pool_wait_group(ufbxi_thread_pool * pool)
```

AST · строки 6047–6051

```
6049 Вызывает ufbxi_check_err(pool->error, ufbxi_thread_pool_wait_imp(pool, pool->group, true))
6050 Возвращает 1
```

<a id="sym-416913"></a>

## ufbxi_thread_pool_wait_all

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6053 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_thread_pool_wait_all(ufbxi_thread_pool * pool)
```

AST · строки 6053–6060

```
6055 Цикл — for (uint32_t i = 0; i < UFBX_THREAD_GROUP_COUNT; i++)
6056   Вызывает ufbxi_check_err(pool->error, ufbxi_thread_pool_wait_imp(pool, pool->group, true))
6057   Записывает в pool->group значение (pool->group + 1) % UFBX_THREAD_GROUP_COUNT
6059 Возвращает 1
```

<a id="sym-416914"></a>

## ufbxi_thread_pool_init

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6062 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_thread_pool_init(ufbxi_thread_pool * pool,ufbx_error * error,ufbxi_allocator * ator,const ufbx_thread_opts * opts)
```

AST · строки 6062–6086

```
6064 Если (!(opts->pool.run_fn && opts->pool.wait_fn))
6064   Возвращает 1
6065 Записывает в pool->enabled значение true
6067 Объявляет — uint32_t num_tasks = (uint32_t)ufbxi_min_sz(opts->num_tasks, INT32_MAX);
6068 Если (num_tasks == 0)
6069   Записывает в num_tasks значение 2048
6072 Записывает в pool->opts значение *opts
6073 Если (pool->opts.pool.init_fn)
6074   Объявляет — ufbx_thread_pool_info info;
6075   Записывает в info.max_concurrent_tasks значение num_tasks
6076   Вызывает ufbxi_check_err(error, pool->opts.pool.init_fn(pool->opts.pool.user, (ufbx_thread_pool_context)pool, &info))
6078 Записывает в pool->ator значение ator
6079 Записывает в pool->error значение error
6081 Записывает в pool->num_tasks значение num_tasks
6082 Записывает в pool->tasks значение ufbxi_alloc(ator, ufbxi_task_imp, num_tasks)
6083 Вызывает ufbxi_check_err(error, pool->tasks)
6085 Возвращает 1
```

<a id="sym-416915"></a>

## ufbxi_thread_pool_free

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6088 · function

```
ufbxi_noinline void ufbxi_thread_pool_free(ufbxi_thread_pool * pool)
```

AST · строки 6088–6103

```
6090 Если (!pool->enabled)
6090   Завершает вызов без значения
6093 Цикл — for (uint32_t i = 0; i < UFBX_THREAD_GROUP_COUNT; i++)
6094   Записывает в pool->group значение (pool->group + 1) % UFBX_THREAD_GROUP_COUNT
6095   Вызывает ufbxi_ignore(ufbxi_thread_pool_wait_imp(pool, pool->group, false))
6098 Если (pool->opts.pool.free_fn)
6099   Вызывает pool->opts.pool.free_fn(pool->opts.pool.user, (ufbx_thread_pool_context)pool)
6102 Вызывает ufbxi_free(pool->ator, ufbxi_task_imp, pool->tasks, pool->num_tasks)
```

<a id="sym-416916"></a>

## ufbxi_thread_pool_available_tasks

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6105 · function

```
ufbxi_nodiscard ufbxi_noinline uint32_t ufbxi_thread_pool_available_tasks(ufbxi_thread_pool * pool)
```

AST · строки 6105–6108

```
6107 Возвращает pool->num_tasks - (pool->start_index - pool->wait_index)
```

<a id="sym-416917"></a>

## ufbxi_thread_pool_flush_group

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6110 · function

```
ufbxi_noinline void ufbxi_thread_pool_flush_group(ufbxi_thread_pool * pool)
```

AST · строки 6110–6123

```
6112 Объявляет — uint32_t group = pool->group;
6113 Объявляет — uint32_t start_index = pool->execute_index;
6114 Объявляет — uint32_t count = pool->start_index - start_index;
6115 Если (count > 0)
6116   Если (pool->opts.pool.run_fn)
6117     Вызывает pool->opts.pool.run_fn(pool->opts.pool.user, (ufbx_thread_pool_context)pool, group, start_index, count)
6119   Записывает в pool->groups[group].max_index значение start_index + count
6120   Записывает в pool->execute_index значение start_index + count
6122 Записывает в pool->group значение (group + 1) % UFBX_THREAD_GROUP_COUNT
```

<a id="sym-416918"></a>

## ufbxi_thread_pool_create_task

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6125 · function

```
ufbxi_nodiscard ufbxi_noinline ufbxi_task * ufbxi_thread_pool_create_task(ufbxi_thread_pool * pool,ufbxi_task_fn * fn)
```

AST · строки 6125–6146

```
6127 Объявляет — uint32_t index = pool->start_index;
6128 Если (index - pool->wait_index >= pool->num_tasks)
6129   Если (index - pool->wait_index >= pool->num_tasks)
6131     Возвращает NULL
6133 Иначе
6133   Если (index == INT32_MAX)
6135     Возвращает NULL
6138 Объявляет — ufbxi_task_imp *imp = &pool->tasks[index % pool->num_tasks];
6139 Если (index < pool->num_tasks)
6140   Вызывает memset(imp, 0, sizeof(ufbxi_task_imp))
6143 Записывает в imp->fn значение fn
6145 Возвращает &imp->task
```

<a id="sym-416919"></a>

## ufbxi_thread_pool_run_task

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6148 · function

```
void ufbxi_thread_pool_run_task(ufbxi_thread_pool * pool,ufbxi_task * task)
```

AST · строки 6148–6154

```
6150 Операция — (void)task
6151 Объявляет — uint32_t index = pool->start_index;
6152 Вызывает ufbx_assert(task == &pool->tasks[index % pool->num_tasks].task)
6153 Записывает в pool->start_index значение index + 1
```

<a id="sym-416920"></a>

## ufbxi_init_ref

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6210 · prototype

```
ufbxi_noinline void ufbxi_init_ref(ufbxi_refcount * refcount,uint32_t magic,ufbxi_refcount * parent)
```

[Разбор связанной реализации](symbols-0418.md#sym-417468)

<a id="sym-416921"></a>

## ufbxi_retain_ref

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6211 · prototype

```
ufbxi_noinline void ufbxi_retain_ref(ufbxi_refcount * refcount)
```

[Разбор связанной реализации](symbols-0418.md#sym-417469)

<a id="sym-416922"></a>

## ufbxi_fail_imp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6633 · function

```
ufbxi_noinline int ufbxi_fail_imp(ufbxi_context * uc,const char * cond,const char * func,uint32_t line)
```

Возвращает результат ufbxi_fail_imp_err с аргументами &uc->error, cond, func, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6633–6636

```
6635 Возвращает ufbxi_fail_imp_err(&uc->error, cond, func, line)
```

<a id="sym-416923"></a>

## ufbxi_fail_imp_no_stack

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6641 · function

```
ufbxi_noinline int ufbxi_fail_imp_no_stack(ufbxi_context * uc)
```

Возвращает результат ufbxi_fail_imp_err с аргументами &uc->error, NULL, NULL, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6641–6641

```
6641 Возвращает ufbxi_fail_imp_err(&uc->error, NULL, NULL, 0)
```

<a id="sym-416924"></a>

## ufbxi_get_read_offset

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6659 · function

```
ufbxi_forceinline uint64_t ufbxi_get_read_offset(ufbxi_context * uc)
```

AST · строки 6659–6662

```
6661 Возвращает uc->data_offset + ufbxi_to_size(uc->data - uc->data_begin)
```

<a id="sym-416925"></a>

## ufbxi_report_progress

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6664 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_report_progress(ufbxi_context * uc)
```

AST · строки 6664–6683

```
6666 Если (!uc->opts.progress_cb.fn)
6666   Возвращает 1
6668 Объявляет — uint64_t read_offset = ufbxi_get_read_offset(uc);
6669 Записывает в uc->latest_progress_bytes значение read_offset
6671 Объявляет — ufbx_progress progress = { 0 };
6672 Записывает в progress.bytes_read значение read_offset
6673 Записывает в progress.bytes_total значение uc->progress_bytes_total
6674 Если (progress.bytes_total < progress.bytes_read)
6675   Записывает в progress.bytes_total значение progress.bytes_read
6678 Записывает в uc->progress_timer значение 1024
6679 Объявляет — uint32_t result = (uint32_t)uc->opts.progress_cb.fn(uc->opts.progress_cb.user, &progress);
6680 Вызывает ufbx_assert(result == UFBX_PROGRESS_CONTINUE || result == UFBX_PROGRESS_CANCEL)
6681 Вызывает ufbxi_check_msg(result != UFBX_PROGRESS_CANCEL, "Cancelled")
6682 Возвращает 1
```

<a id="sym-416926"></a>

## ufbxi_progress

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6686 · function

```
ufbxi_unused ufbxi_nodiscard ufbxi_forceinline int ufbxi_progress(ufbxi_context * uc,size_t work_units)
```

AST · строки 6686–6693

```
6688 Если (!uc->opts.progress_cb.fn)
6688   Возвращает 1
6689 Объявляет — ptrdiff_t left = uc->progress_timer - (ptrdiff_t)work_units;
6690 Записывает в uc->progress_timer значение left
6691 Если (left > 0)
6691   Возвращает 1
6692 Возвращает ufbxi_report_progress(uc)
```

<a id="sym-416927"></a>

## ufbxi_refill

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6697 · function

```
ufbxi_noinline const char * ufbxi_refill(ufbxi_context * uc,size_t size,bool require_size)
```

AST с фрагментами · строки 6697–6762

```
6699 Вызывает ufbx_assert(uc->data_size < size)
6700 Вызывает ufbxi_check_return(!uc->eof, NULL)
6701 Если (require_size)
6702   Вызывает ufbxi_check_return_msg(uc->read_fn || uc->data_size > 0, NULL, "Empty file")
6703   Вызывает ufbxi_check_return_msg(uc->read_fn, NULL, "Truncated file")
6704 Иначе
6704   Если (!uc->read_fn)
6705     Записывает в uc->eof значение true
6706     Возвращает uc->data
6709 Объявляет — void *data_to_free = NULL;
6710 Объявляет — size_t size_to_free = 0;
6714 Если (size > uc->read_buffer_size)
6715   Объявляет — size_t new_size = ufbxi_max_sz(size, uc->opts.read_buffer_size);
6716   Записывает в new_size значение ufbxi_max_sz(new_size, uc->read_buffer_size * 2)
6717   Записывает в size_to_free значение uc->read_buffer_size
6718   Записывает в data_to_free значение uc->read_buffer
6719   Объявляет — char *new_buffer = ufbxi_alloc(&uc->ator_tmp, char, new_size);
6720   Вызывает ufbxi_check_return(new_buffer, NULL)
6721   Записывает в uc->read_buffer значение new_buffer
6722   Записывает в uc->read_buffer_size значение new_size
6726 Объявляет — size_t data_size = uc->data_size;
6727 Если (data_size > 0)
6728   Вызывает ufbx_assert(uc->read_buffer != NULL && uc->data != NULL)
6729   Вызывает memmove(uc->read_buffer, uc->data, data_size)
6732 Если (size_to_free)
6733   Вызывает ufbxi_free(&uc->ator_tmp, char, data_to_free, size_to_free)
6737 Объявляет — size_t data_capacity = uc->read_buffer_size;
6738 Цикл с условием — while (data_size < data_capacity)
6739   Объявляет — size_t to_read = data_capacity - data_size;
6740   Объявляет — size_t read_result = uc->read_fn(uc->read_user, uc->read_buffer + data_size, to_read);
6741   Вызывает ufbxi_check_return_msg(read_result != SIZE_MAX, NULL, "IO error")
6742   Вызывает ufbxi_check_return(read_result <= to_read, NULL)
6743   Обновляет data_size операцией += с read_result
6744   Если (read_result == 0)
6745     Записывает в uc->eof значение true
6746     Выходит из ближайшего цикла или switch — break;
6750 Если (require_size)
6751   Если (uc->data_offset == 0)
6752     Вызывает ufbxi_check_return_msg(data_size > 0, NULL, "Empty file")
6754   Вызывает ufbxi_check_return_msg(data_size >= size, NULL, "Truncated file")
6757 Обновляет uc->data_offset операцией += с ufbxi_to_size(uc->data - uc->data_begin)
6758 Записывает в uc->data_begin значение uc->data = uc->read_buffer
6759 Записывает в uc->data_size значение data_size
6761 Возвращает uc->read_buffer
```

<a id="sym-416928"></a>

## ufbxi_pause_progress

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6764 · function

```
ufbxi_forceinline void ufbxi_pause_progress(ufbxi_context * uc)
```

AST · строки 6764–6768

```
6766 Обновляет uc->data_size операцией += с uc->yield_size
6767 Записывает в uc->yield_size значение 0
```

<a id="sym-416929"></a>

## ufbxi_resume_progress

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6770 · function

```
ufbxi_noinline int ufbxi_resume_progress(ufbxi_context * uc)
```

AST · строки 6770–6780

```
6772 Записывает в uc->yield_size значение ufbxi_min_sz(uc->data_size, uc->progress_interval)
6773 Обновляет uc->data_size операцией -= с uc->yield_size
6775 Если (ufbxi_get_read_offset(uc) - uc->latest_progress_bytes >= uc->progress_interval)
6776   Вызывает ufbxi_check(ufbxi_report_progress(uc))
6779 Возвращает 1
```

<a id="sym-416930"></a>

## ufbxi_yield

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6782 · function

```
ufbxi_noinline const char * ufbxi_yield(ufbxi_context * uc,size_t size)
```

AST · строки 6782–6796

```
6784 Объявляет — const char *ret;
6785 Обновляет uc->data_size операцией += с uc->yield_size
6786 Если (uc->data_size >= size)
6787   Записывает в ret значение uc->data
6788 Иначе
6789   Записывает в ret значение ufbxi_refill(uc, size, true)
6791 Записывает в uc->yield_size значение ufbxi_min_sz(uc->data_size, ufbxi_max_sz(size, uc->progress_interval))
6792 Обновляет uc->data_size операцией -= с uc->yield_size
6794 Вызывает ufbxi_check_return(ufbxi_report_progress(uc), NULL)
6795 Возвращает ret
```

<a id="sym-416931"></a>

## ufbxi_peek_bytes

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6798 · function

```
ufbxi_forceinline const char * ufbxi_peek_bytes(ufbxi_context * uc,size_t size)
```

AST · строки 6798–6805

```
6800 Если (uc->yield_size >= size)
6801   Возвращает uc->data
6802 Иначе
6803   Возвращает ufbxi_yield(uc, size)
```

<a id="sym-416932"></a>

## ufbxi_read_bytes

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6807 · function

```
ufbxi_forceinline const char * ufbxi_read_bytes(ufbxi_context * uc,size_t size)
```

AST · строки 6807–6822

```
6810 Объявляет — const char *ret;
6811 Если (uc->yield_size >= size)
6812   Записывает в ret значение uc->data
6813 Иначе
6814   Записывает в ret значение ufbxi_yield(uc, size)
6815   Если (!ret)
6815     Возвращает NULL
6819 Обновляет uc->yield_size операцией -= с size
6820 Записывает в uc->data значение ret + size
6821 Возвращает ret
```

<a id="sym-416933"></a>

## ufbxi_consume_bytes

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6824 · function

```
ufbxi_forceinline void ufbxi_consume_bytes(ufbxi_context * uc,size_t size)
```

AST · строки 6824–6830

```
6827 Вызывает ufbx_assert(size <= uc->yield_size)
6828 Обновляет uc->yield_size операцией -= с size
6829 Обновляет uc->data операцией += с size
```

<a id="sym-416934"></a>

## ufbxi_skip_bytes

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6832 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_skip_bytes(ufbxi_context * uc,uint64_t size)
```

AST · строки 6832–6877

```
6834 Если (uc->skip_fn)
6835   Вызывает ufbxi_pause_progress(uc)
6837   Если (size > uc->data_size)
6838     Обновляет size операцией -= с uc->data_size
6839     Обновляет uc->data операцией += с uc->data_size
6840     Записывает в uc->data_size значение 0
6842     Обновляет uc->data_offset операцией += с size
6843     Цикл с условием — while (size >= UFBXI_MAX_SKIP_SIZE)
6844       Обновляет size операцией -= с UFBXI_MAX_SKIP_SIZE
6845       Вызывает ufbxi_check_msg(uc->skip_fn(uc->read_user, UFBXI_MAX_SKIP_SIZE - 1), "Truncated file")
6850       Объявляет — char single_byte[1];
6851       Объявляет — size_t num_read = uc->read_fn(uc->read_user, single_byte, 1);
6852       Вызывает ufbxi_check_msg(num_read <= 1, "IO error")
6853       Вызывает ufbxi_check_msg(num_read == 1, "Truncated file")
6856     Если (size > 0)
6857       Вызывает ufbxi_check_msg(uc->skip_fn(uc->read_user, (size_t)size), "Truncated file")
6860   Иначе
6861     Обновляет uc->data операцией += с (size_t)size
6862     Обновляет uc->data_size операцией -= с (size_t)size
6865   Вызывает ufbxi_check(ufbxi_resume_progress(uc))
6866 Иначе
6868   Объявляет — uint64_t skip_size = ufbxi_max64(uc->read_buffer_size, uc->opts.read_buffer_size);
6869   Цикл с условием — while (size > 0)
6870     Объявляет — uint64_t to_skip = ufbxi_min64(size, skip_size);
6871     Вызывает ufbxi_check(ufbxi_read_bytes(uc, (size_t)to_skip))
6872     Обновляет size операцией -= с to_skip
6876 Возвращает 1
```

<a id="sym-416935"></a>

## ufbxi_read_to

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6879 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_read_to(ufbxi_context * uc,void * dst,size_t size)
```

AST · строки 6879–6915

```
6881 Объявляет — char *ptr = (char*)dst;
6883 Вызывает ufbxi_pause_progress(uc)
6886 Объявляет — size_t len = ufbxi_min_sz(uc->data_size, size);
6887 Вызывает memcpy(ptr, uc->data, len)
6888 Обновляет uc->data операцией += с len
6889 Обновляет uc->data_size операцией -= с len
6890 Обновляет ptr операцией += с len
6891 Обновляет size операцией -= с len
6894 Если (size > 0)
6895   Обновляет uc->data_offset операцией += с ufbxi_to_size(uc->data - uc->data_begin)
6897   Записывает в uc->data_begin значение uc->data = NULL
6898   Записывает в uc->data_size значение 0
6899   Вызывает ufbxi_check(uc->read_fn)
6901   Цикл с условием — while (size > 0)
6902     Объявляет — size_t read_result = uc->read_fn(uc->read_user, ptr, size);
6903     Вызывает ufbxi_check_msg(read_result != SIZE_MAX, "IO error")
6904     Вызывает ufbxi_check(read_result != 0)
6906     Обновляет ptr операцией += с read_result
6907     Обновляет size операцией -= с read_result
6908     Обновляет uc->data_offset операцией += с read_result
6912 Вызывает ufbxi_check(ufbxi_resume_progress(uc))
6914 Возвращает 1
```

<a id="sym-416936"></a>

## ufbxi_init_ator

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6917 · function

```
ufbxi_noinline void ufbxi_init_ator(ufbx_error * error,ufbxi_allocator * ator,const ufbx_allocator_opts * opts,const char * name)
```

AST · строки 6917–6934

```
6919 Объявляет — ufbx_allocator_opts zero_opts;
6920 Если (!opts)
6921   Вызывает memset(&zero_opts, 0, sizeof(zero_opts))
6922   Записывает в opts значение &zero_opts
6927 Записывает в ator->ator значение *opts
6928 Записывает в ator->error значение error
6929 Записывает в ator->max_size значение opts->memory_limit ? opts->memory_limit : SIZE_MAX
6930 Записывает в ator->max_allocs значение opts->allocation_limit ? opts->allocation_limit : SIZE_MAX
6931 Записывает в ator->huge_size значение opts->huge_threshold ? opts->huge_threshold : 0x100000
6932 Записывает в ator->chunk_max значение opts->max_chunk_size ? opts->max_chunk_size : 0x1000000
6933 Записывает в ator->name значение name
```

<a id="sym-416937"></a>

## ufbxi_begin_file_context

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6943 · function

```
ufbxi_noinline void ufbxi_begin_file_context(ufbxi_file_context * fc,ufbx_open_file_context ctx,const ufbx_allocator_opts * ator_opts)
```

AST · строки 6943–6953

```
6945 Вызывает memset(fc, 0, sizeof(ufbxi_file_context))
6946 Если (ctx)
6947   Записывает в fc->parent_ator значение (ufbxi_allocator*)ctx
6948   Записывает в fc->ator значение *fc->parent_ator
6949   Записывает в fc->ator.error значение &fc->error
6950 Иначе
6951   Вызывает ufbxi_init_ator(&fc->error, &fc->ator, ator_opts, "file")
```

<a id="sym-416938"></a>

## ufbxi_end_file_context

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6955 · function

```
ufbxi_noinline void ufbxi_end_file_context(ufbxi_file_context * fc,ufbx_error * error,bool ok)
```

AST · строки 6955–6970

```
6957 Если (fc->parent_ator)
6958   Записывает в fc->ator.error значение fc->parent_ator->error
6959   Записывает в *fc->parent_ator значение fc->ator
6960 Иначе
6961   Вызывает ufbxi_free_ator(&fc->ator)
6963 Если (error)
6964   Если (!ok)
6965     Вызывает ufbxi_fix_error_type(&fc->error, "Failed to open file", error)
6966   Иначе
6967     Вызывает ufbxi_clear_error(error)
```

<a id="sym-416939"></a>

## ufbxi_fopen

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 6976 · function

```
ufbxi_noinline FILE * ufbxi_fopen(ufbxi_file_context * fc,const char * path,size_t path_len,bool null_terminated)
```

AST с фрагментами · строки 6976–7052

```
6978 Объявляет — FILE *file = NULL;
6979 Ветка препроцессора — #if !defined(UFBX_STANDARD_C) && defined(_WIN32)
6980   Операция — (void)null_terminated
6981   Объявляет — wchar_t wpath_buf[256], *wpath = NULL;
6982   Если (path_len < ufbxi_arraycount(wpath_buf) - 1)
6983     Записывает в wpath значение wpath_buf
6984   Иначе
6985     Записывает в wpath значение ufbxi_alloc(&fc->ator, wchar_t, path_len + 1)
6986     Если (!wpath)
6986       Возвращает NULL
6991   Объявляет — size_t wlen = 0;
6992   Цикл — for (size_t i = 0; i < path_len; )
6993     Объявляет — uint32_t code = UINT32_MAX;
6994     Объявляет — char c = path[i++];
6995     Если ((c & 0x80) == 0)
6996       Записывает в code значение (uint32_t)c
6997     Иначе
6997       Если ((c & 0xe0) == 0xc0)
6998         Записывает в code значение (uint32_t)(c & 0x1f)
6999         Если (i < path_len)
6999           Записывает в code значение code << 6 | (uint32_t)(path[i++] & 0x3f)
7000       Иначе
7000         Если ((c & 0xf0) == 0xe0)
7001           Записывает в code значение (uint32_t)(c & 0x0f)
7002           Если (i < path_len)
7002             Записывает в code значение code << 6 | (uint32_t)(path[i++] & 0x3f)
7003           Если (i < path_len)
7003             Записывает в code значение code << 6 | (uint32_t)(path[i++] & 0x3f)
7004         Иначе
7004           Если ((c & 0xf8) == 0xf0)
7005             Записывает в code значение (uint32_t)(c & 0x07)
7006             Если (i < path_len)
7006               Записывает в code значение code << 6 | (uint32_t)(path[i++] & 0x3f)
7007             Если (i < path_len)
7007               Записывает в code значение code << 6 | (uint32_t)(path[i++] & 0x3f)
7008             Если (i < path_len)
7008               Записывает в code значение code << 6 | (uint32_t)(path[i++] & 0x3f)
7010     Если (code < 0x10000)
7011       Записывает в wpath[wlen++] значение (wchar_t)code
7012     Иначе
7013       Обновляет code операцией -= с 0x10000
7014       Записывает в wpath[wlen++] значение (wchar_t)(0xd800 + (code >> 10))
7015       Записывает в wpath[wlen++] значение (wchar_t)(0xdc00 + (code & 0x3ff))
7018   Записывает в wpath[wlen] значение 0
7020   Ветка препроцессора — #if UFBXI_MSC_VER >= 1400
7021     Если (_wfopen_s(&file, wpath, L"rb") != 0)
7021       Записывает в file значение NULL
7022     Ветка препроцессора — #else
7023       Записывает в file значение _wfopen(wpath, L"rb")
7025   Если (wpath != wpath_buf)
7026     Вызывает ufbxi_free(&fc->ator, wchar_t, wpath, path_len + 1)
7028   Ветка препроцессора — #else
7029     Объявляет — char copy_buf[256], *copy = NULL;
7030     Если (null_terminated)
7031       Записывает в copy значение (char*)path
7032     Иначе
7033       Если (path_len < ufbxi_arraycount(copy_buf) - 1)
7034         Записывает в copy значение copy_buf
7035       Иначе
7036         Записывает в copy значение ufbxi_alloc(&fc->ator, char, path_len + 1)
7037         Если (!copy)
7037           Возвращает NULL
7039       Вызывает memcpy(copy, path, path_len)
7040       Записывает в copy[path_len] значение '\0'
7042     Записывает в file значение fopen(copy, "rb")
7043     Если (!null_terminated && copy != copy_buf)
7044       Вызывает ufbxi_free(&fc->ator, char, copy, path_len + 1)
7047 Если (!file)
7048   Вызывает ufbxi_set_err_info(&fc->error, path, path_len)
7049   Вызывает ufbxi_report_err_msg(&fc->error, "file", "File not found")
7051 Возвращает file
```

<a id="sym-416940"></a>

## ufbxi_ftell

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7054 · function

```
uint64_t ufbxi_ftell(FILE * file)
```

AST · строки 7054–7067

```
7056 Ветка препроцессора — #if !defined(UFBX_STANDARD_C) && defined(UFBX_HAS_FTELLO)
7057   Объявляет — off_t result = ftello(file);
7058   Если (result >= 0)
7058     Возвращает (uint64_t)result
7059   Ветка препроцессора — #elif !defined(UFBX_STANDARD_C) && defined(_MSC_VER)
7060     Объявляет — int64_t result = _ftelli64(file);
7061     Если (result >= 0)
7061       Возвращает (uint64_t)result
7062     Ветка препроцессора — #else
7063       Объявляет — int64_t result = ftell(file);
7064       Если (result >= 0)
7064         Возвращает (uint64_t)result
7066 Возвращает UINT64_MAX
```

<a id="sym-416941"></a>

## ufbxi_stdio_read

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7069 · function

```
size_t ufbxi_stdio_read(void * user,void * data,size_t max_size)
```

AST · строки 7069–7074

```
7071 Объявляет — FILE *file = (FILE*)user;
7072 Если (ferror(file))
7072   Возвращает SIZE_MAX
7073 Возвращает fread(data, 1, max_size, file)
```

<a id="sym-416942"></a>

## ufbxi_stdio_skip

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7076 · function

```
bool ufbxi_stdio_skip(void * user,size_t size)
```

AST · строки 7076–7083

```
7078 Объявляет — FILE *file = (FILE*)user;
7079 Вызывает ufbx_assert(size <= UFBXI_MAX_SKIP_SIZE)
7080 Если (fseek(file, (long)size, SEEK_CUR) != 0)
7080   Возвращает false
7081 Если (ferror(file))
7081   Возвращает false
7082 Возвращает true
```

<a id="sym-416943"></a>

## ufbxi_stdio_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7085 · function

```
uint64_t ufbxi_stdio_size(void * user)
```

AST · строки 7085–7105

```
7087 Объявляет — FILE *file = (FILE*)user;
7088 Объявляет — uint64_t result = 0;
7089 Объявляет — uint64_t begin = ufbxi_ftell(file);
7090 Если (begin < UINT64_MAX)
7091   Объявляет — fpos_t pos;
7092   Если (fgetpos(file, &pos) == 0)
7093     Если (fseek(file, 0, SEEK_END) == 0)
7094       Объявляет — uint64_t end = ufbxi_ftell(file);
7095       Если (end != UINT64_MAX && begin < end)
7096         Записывает в result значение end - begin
7099       Вызывает rewind(file)
7100       Вызывает fsetpos(file, &pos)
7104 Возвращает result
```

<a id="sym-416944"></a>

## ufbxi_stdio_close

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7107 · function

```
void ufbxi_stdio_close(void * user)
```

AST · строки 7107–7111

```
7109 Объявляет — FILE *file = (FILE*)user;
7110 Вызывает fclose(file)
```

<a id="sym-416945"></a>

## ufbxi_stdio_init

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7113 · function

```
ufbxi_noinline void ufbxi_stdio_init(ufbx_stream * stream,void * file,bool close)
```

AST · строки 7113–7120

```
7115 Записывает в stream->read_fn значение &ufbxi_stdio_read
7116 Записывает в stream->skip_fn значение &ufbxi_stdio_skip
7117 Записывает в stream->size_fn значение &ufbxi_stdio_size
7118 Записывает в stream->close_fn значение close ? &ufbxi_stdio_close : NULL
7119 Записывает в stream->user значение file
```

<a id="sym-416946"></a>

## ufbxi_stdio_open

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7122 · function

```
ufbxi_noinline bool ufbxi_stdio_open(ufbxi_file_context * fc,ufbx_stream * stream,const char * path,size_t path_len,bool null_terminated)
```

AST · строки 7122–7128

```
7124 Объявляет — FILE *file = ufbxi_fopen(fc, path, path_len, null_terminated);
7125 Если (!file)
7125   Возвращает false
7126 Вызывает ufbxi_stdio_init(stream, file, true)
7127 Возвращает true
```

<a id="sym-416947"></a>

## ufbxi_stdio_init

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7132 · function

```
ufbxi_noinline void ufbxi_stdio_init(ufbx_stream * stream,void * file,bool close)
```

AST · строки 7132–7139

```
7134 Записывает в stream->read_fn значение &ufbx_stdio_read
7135 Записывает в stream->skip_fn значение &ufbx_stdio_skip
7136 Записывает в stream->size_fn значение &ufbx_stdio_size
7137 Записывает в stream->close_fn значение close ? &ufbx_stdio_close : NULL
7138 Записывает в stream->user значение file
```

<a id="sym-416948"></a>

## ufbxi_stdio_open

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7141 · function

```
ufbxi_noinline bool ufbxi_stdio_open(ufbxi_file_context * fc,ufbx_stream * stream,const char * path,size_t path_len,bool null_terminated)
```

AST с фрагментами · строки 7141–7167

```
7143 Объявляет — char copy_buf[256], *copy = NULL;
7144 Если (null_terminated)
7145   Записывает в copy значение (char*)path
7146 Иначе
7147   Если (path_len < ufbxi_arraycount(copy_buf) - 1)
7148     Записывает в copy значение copy_buf
7149   Иначе
7150     Записывает в copy значение ufbxi_alloc(&fc->ator, char, path_len + 1)
7151     Если (!copy)
7151       Возвращает false
7153   Вызывает memcpy(copy, path, path_len)
7154   Записывает в copy[path_len] значение '\0'
7156 Объявляет — void *file = ufbx_stdio_open(copy, path_len);
7157 Если (!null_terminated && copy != copy_buf)
7158   Вызывает ufbxi_free(&fc->ator, char, copy, path_len + 1)
7160 Если (!file)
7161   Вызывает ufbxi_set_err_info(&fc->error, path, path_len)
7162   Вызывает ufbxi_report_err_msg(&fc->error, "file", "File not found")
7163   Возвращает false
7165 Вызывает ufbxi_stdio_init(stream, file, true)
7166 Возвращает true
```

<a id="sym-416949"></a>

## ufbxi_memory_read

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7187 · function

```
size_t ufbxi_memory_read(void * user,void * data,size_t max_size)
```

AST · строки 7187–7194

```
7189 Объявляет — ufbxi_memory_stream *stream = (ufbxi_memory_stream*)user;
7190 Объявляет — size_t to_read = ufbxi_min_sz(stream->size - stream->position, max_size);
7191 Вызывает memcpy(data, (const char*)stream->data + stream->position, to_read)
7192 Обновляет stream->position операцией += с to_read
7193 Возвращает to_read
```

<a id="sym-416950"></a>

## ufbxi_memory_skip

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7196 · function

```
bool ufbxi_memory_skip(void * user,size_t size)
```

AST · строки 7196–7202

```
7198 Объявляет — ufbxi_memory_stream *stream = (ufbxi_memory_stream*)user;
7199 Если (stream->size - stream->position < size)
7199   Возвращает false
7200 Обновляет stream->position операцией += с size
7201 Возвращает true
```

<a id="sym-416951"></a>

## ufbxi_memory_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7204 · function

```
uint64_t ufbxi_memory_size(void * user)
```

AST · строки 7204–7208

```
7206 Объявляет — ufbxi_memory_stream *stream = (ufbxi_memory_stream*)user;
7207 Возвращает stream->size
```

<a id="sym-416952"></a>

## ufbxi_memory_close

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7210 · function

```
void ufbxi_memory_close(void * user)
```

AST с фрагментами · строки 7210–7224

```
7212 Объявляет — ufbxi_memory_stream *stream = (ufbxi_memory_stream*)user;
7213 Если (stream->close_cb.fn)
7214   Вызывает stream->close_cb.fn(stream->close_cb.user, (void*)stream->data, stream->size)
7217 Если (stream->parent_ator)
7218   Вызывает ufbxi_free(stream->parent_ator, char, stream, stream->self_size)
7219 Иначе
7220   Объявляет — ufbxi_allocator ator = stream->local_ator;
7221   Вызывает ufbxi_free(&ator, char, stream, stream->self_size)
7222   Вызывает ufbxi_free_ator(&ator)
```

<a id="sym-416953"></a>

## ufbxi_xml_refill

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7293 · function

```
ufbxi_noinline void ufbxi_xml_refill(ufbxi_xml_context * xc)
```

AST · строки 7293–7302

```
7295 Объявляет — size_t num = xc->read_fn(xc->read_user, xc->data, sizeof(xc->data));
7296 Если (num == SIZE_MAX || num < sizeof(xc->data))
7296   Записывает в xc->io_error значение true
7297 Если (num < sizeof(xc->data))
7298   Записывает в xc->data[num++] значение '\0'
7300 Записывает в xc->pos значение xc->data
7301 Записывает в xc->pos_end значение xc->data + num
```

<a id="sym-416954"></a>

## ufbxi_xml_advance

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7304 · function

```
ufbxi_forceinline void ufbxi_xml_advance(ufbxi_xml_context * xc)
```

AST · строки 7304–7307

```
7306 Если (++xc->pos == xc->pos_end)
7306   Вызывает ufbxi_xml_refill(xc)
```

<a id="sym-416955"></a>

## ufbxi_xml_push_token_char

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7309 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_xml_push_token_char(ufbxi_xml_context * xc,char c)
```

AST · строки 7309–7316

```
7311 Если (xc->tok_len == xc->tok_cap || UFBXI_IS_REGRESSION)
7312   Вызывает ufbxi_check_err(&xc->error, ufbxi_grow_array(xc->ator, &xc->tok, &xc->tok_cap, xc->tok_len + 1))
7314 Записывает в xc->tok[xc->tok_len++] значение c
7315 Возвращает 1
```

<a id="sym-416956"></a>

## ufbxi_xml_accept

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7318 · function

```
ufbxi_noinline int ufbxi_xml_accept(ufbxi_xml_context * xc,char ch)
```

AST · строки 7318–7326

```
7320 Если (*xc->pos == ch)
7321   Вызывает ufbxi_xml_advance(xc)
7322   Возвращает 1
7323 Иначе
7324   Возвращает 0
```

<a id="sym-416957"></a>

## ufbxi_xml_skip_while

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7328 · function

```
ufbxi_noinline void ufbxi_xml_skip_while(ufbxi_xml_context * xc,uint32_t ctypes)
```

AST · строки 7328–7333

```
7330 Цикл с условием — while (ufbxi_xml_ctype[(uint8_t)*xc->pos] & ctypes)
7331   Вызывает ufbxi_xml_advance(xc)
```

<a id="sym-416958"></a>

## ufbxi_xml_skip_until_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7335 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_xml_skip_until_string(ufbxi_xml_context * xc,ufbx_string * dst,const char * suffix)
```

AST с фрагментами · строки 7335–7367

```
7337 Записывает в xc->tok_len значение 0
7338 Объявляет — size_t match_len = 0, ix = 0, suffix_len = strlen(suffix);
7339 Объявляет — char buf[16] = { 0 };
7340 Объявляет — size_t wrap_mask = sizeof(buf) - 1;
7341 Вызывает ufbx_assert(suffix_len < sizeof(buf))
7342 Цикл — for (;;)
7343   Объявляет — char c = *xc->pos;
7344   Вызывает ufbxi_check_err_msg(&xc->error, c != 0, "Truncated file")
7345   Вызывает ufbxi_xml_advance(xc)
7346   Если (ix >= suffix_len)
7347     Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, buf[(ix - suffix_len) & wrap_mask]))
7350   Записывает в buf[ix++ & wrap_mask] значение c
7351   Цикл — for (match_len = 0; match_len < suffix_len; match_len++)
7352     Если (buf[(ix - suffix_len + match_len) & wrap_mask] != suffix[match_len])
7353       Выходит из ближайшего цикла или switch — break;
7356   Если (match_len == suffix_len)
7356     Выходит из ближайшего цикла или switch — break;
7359 Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, '\0'))
7360 Если (dst)
7361   Записывает в dst->length значение xc->tok_len - 1
7362   Записывает в dst->data значение ufbxi_push_copy(&xc->result, char, xc->tok_len, xc->tok)
7363   Вызывает ufbxi_check_err(&xc->error, dst->data)
7366 Возвращает 1
```

<a id="sym-416959"></a>

## ufbxi_xml_read_until

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7369 · function

```
ufbxi_noinline int ufbxi_xml_read_until(ufbxi_xml_context * xc,ufbx_string * dst,uint32_t ctypes)
```

AST с фрагментами · строки 7369–7444

```
7371 Записывает в xc->tok_len значение 0
7372 Цикл — for (;;)
7373   Объявляет — char c = *xc->pos;
7375   Если (c == '&')
7376     Объявляет — size_t entity_begin = xc->tok_len;
7377     Цикл — for (;;)
7378       Вызывает ufbxi_xml_advance(xc)
7379       Записывает в c значение *xc->pos
7380       Вызывает ufbxi_check_err(&xc->error, c != '\0')
7381       Если (c == ';')
7381         Выходит из ближайшего цикла или switch — break;
7382       Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, c))
7384     Вызывает ufbxi_xml_advance(xc)
7385     Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, '\0'))
7387     Объявляет — char *entity = xc->tok + entity_begin;
7388     Записывает в xc->tok_len значение entity_begin
7390     Если (entity[0] == '#')
7391       Объявляет — unsigned long code = 0;
7392       Если (entity[1] == 'x')
7393         Записывает в code значение ufbxi_parse_uint32_radix(entity + 2, 16)
7394       Иначе
7395         Записывает в code значение ufbxi_parse_uint32_radix(entity + 1, 10)
7398       Объявляет — char bytes[5] = { 0 };
7399       Если (code < 0x80)
7400         Записывает в bytes[0] значение (char)code
7401       Иначе
7401         Если (code < 0x800)
7402           Записывает в bytes[0] значение (char)(0xc0 | (code>>6))
7403           Записывает в bytes[1] значение (char)(0x80 | (code & 0x3f))
7404         Иначе
7404           Если (code < 0x10000)
7405             Записывает в bytes[0] значение (char)(0xe0 | (code>>12))
7406             Записывает в bytes[1] значение (char)(0x80 | ((code>>6) & 0x3f))
7407             Записывает в bytes[2] значение (char)(0x80 | (code & 0x3f))
7408           Иначе
7409             Записывает в bytes[0] значение (char)(0xf0 | (code>>18))
7410             Записывает в bytes[1] значение (char)(0x80 | ((code>>12) & 0x3f))
7411             Записывает в bytes[2] значение (char)(0x80 | ((code>>6) & 0x3f))
7412             Записывает в bytes[3] значение (char)(0x80 | (code & 0x3f))
7414       Цикл — for (char *b = bytes; *b; b++)
7415         Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, *b))
7417     Иначе
7418       Объявляет — char ch = '\0';
7419       Если (!strcmp(entity, "lt"))
7419         Записывает в ch значение '<'
7420       Иначе
7420         Если (!strcmp(entity, "quot"))
7420           Записывает в ch значение '"'
7421         Иначе
7421           Если (!strcmp(entity, "amp"))
7421             Записывает в ch значение '&'
7422           Иначе
7422             Если (!strcmp(entity, "apos"))
7422               Записывает в ch значение '\''
7423             Иначе
7423               Если (!strcmp(entity, "gt"))
7423                 Записывает в ch значение '>'
7424       Если (ch)
7425         Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, ch))
7428   Иначе
7429     Если ((ufbxi_xml_ctype[(uint8_t)c] & ctypes) != 0)
7429       Выходит из ближайшего цикла или switch — break;
7430     Вызывает ufbxi_check_err_msg(&xc->error, c != 0, "Truncated file")
7431     Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, c))
7432     Вызывает ufbxi_xml_advance(xc)
7436 Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_push_token_char(xc, '\0'))
7437 Если (dst)
7438   Записывает в dst->length значение xc->tok_len - 1
7439   Записывает в dst->data значение ufbxi_push_copy(&xc->result, char, xc->tok_len, xc->tok)
7440   Вызывает ufbxi_check_err(&xc->error, dst->data)
7443 Возвращает 1
```

<a id="sym-416960"></a>

## ufbxi_xml_parse_tag

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7447 · function

```
ufbxi_noinline int ufbxi_xml_parse_tag(ufbxi_xml_context * xc,size_t depth,bool * p_closing,const char * opening)
```

Границы Ctags с фрагментами · строки 7447–7565

```
7451 Вызывает ufbxi_check_err(&xc->error, depth < UFBXI_MAX_XML_DEPTH)
7453 Если (!ufbxi_xml_accept(xc, '<'))
7454   Если (*xc->pos == '\0')
7455     Записывает в *p_closing значение true
7456   Иначе
7457     Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_read_until(xc, NULL, UFBXI_XML_CTYPE_TAG_START | UFBXI_XML_CTYPE_END_OF_FILE))
7458     Объявляет — bool has_text = false;
7459     Цикл — for (size_t i = 0; i < xc->tok_len; i++)
7460       Если ((ufbxi_xml_ctype[(uint8_t)xc->tok[i]] & UFBXI_XML_CTYPE_WHITESPACE) == 0)
7461         Записывает в has_text значение true
7462         Выходит из ближайшего цикла или switch — break;
7466     Если (has_text)
7467       Объявляет — ufbxi_xml_tag *tag = ufbxi_push_zero(&xc->tmp_stack, ufbxi_xml_tag, 1);
7468       Вызывает ufbxi_check_err(&xc->error, tag)
7469       Записывает в tag->name.data значение ufbxi_empty_char
7471       Записывает в tag->text.length значение xc->tok_len - 1
7472       Записывает в tag->text.data значение ufbxi_push_copy(&xc->result, char, xc->tok_len, xc->tok)
7473       Вызывает ufbxi_check_err(&xc->error, tag->text.data)
7476   Возвращает 1
7479 Если (ufbxi_xml_accept(xc, '/'))
7480   Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_read_until(xc, NULL, UFBXI_XML_CTYPE_NAME_END))
7481   Вызывает ufbxi_check_err(&xc->error, opening && !strcmp(xc->tok, opening))
7482   Вызывает ufbxi_xml_skip_while(xc, UFBXI_XML_CTYPE_WHITESPACE)
7483   Если (!ufbxi_xml_accept(xc, '>'))
7483     Возвращает 0
7484   Записывает в *p_closing значение true
7485   Возвращает 1
7486 Иначе
7486   Если (ufbxi_xml_accept(xc, '!'))
7487     Если (ufbxi_xml_accept(xc, '['))
7488       Цикл — for (const char *ch = "CDATA["; *ch; ch++)
7489         Если (!ufbxi_xml_accept(xc, *ch))
7489           Возвращает 0
7492       Объявляет — ufbxi_xml_tag *tag = ufbxi_push_zero(&xc->tmp_stack, ufbxi_xml_tag, 1);
7493       Вызывает ufbxi_check_err(&xc->error, tag)
7494       Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_skip_until_string(xc, &tag->text, "]]>"))
7495       Записывает в tag->name.data значение ufbxi_empty_char
7497     Иначе
7497       Если (ufbxi_xml_accept(xc, '-'))
7498         Если (!ufbxi_xml_accept(xc, '-'))
7498           Возвращает 0
7499         Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_skip_until_string(xc, NULL, "-->"))
7500       Иначе
7502         Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_skip_until_string(xc, NULL, ">"))
7504     Возвращает 1
7505   Иначе
7505     Если (ufbxi_xml_accept(xc, '?'))
7506       Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_skip_until_string(xc, NULL, "?>"))
7507       Возвращает 1
7510 Объявляет — ufbxi_xml_tag *tag = ufbxi_push_zero(&xc->tmp_stack, ufbxi_xml_tag, 1);
7511 Вызывает ufbxi_check_err(&xc->error, tag)
7512 Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_read_until(xc, &tag->name, UFBXI_XML_CTYPE_NAME_END))
7513 Записывает в tag->text.data значение ufbxi_empty_char
7515 Объявляет — bool has_children = false;
7517 Объявляет — size_t num_attribs = 0;
7518 Цикл — for (;;)
7519   Вызывает ufbxi_xml_skip_while(xc, UFBXI_XML_CTYPE_WHITESPACE)
7520   Если (ufbxi_xml_accept(xc, '/'))
7521     Если (!ufbxi_xml_accept(xc, '>'))
7521       Возвращает 0
7522     Выходит из ближайшего цикла или switch — break;
7523   Иначе
7523     Если (ufbxi_xml_accept(xc, '>'))
7524       Записывает в has_children значение true
7525       Выходит из ближайшего цикла или switch — break;
7526     Иначе
7527       Объявляет — ufbxi_xml_attrib *attrib = ufbxi_push_zero(&xc->tmp_stack, ufbxi_xml_attrib, 1);
7528       Вызывает ufbxi_check_err(&xc->error, attrib)
7529       Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_read_until(xc, &attrib->name, UFBXI_XML_CTYPE_NAME_END))
7530       Вызывает ufbxi_xml_skip_while(xc, UFBXI_XML_CTYPE_WHITESPACE)
7531       Если (!ufbxi_xml_accept(xc, '='))
7531         Возвращает 0
7532       Вызывает ufbxi_xml_skip_while(xc, UFBXI_XML_CTYPE_WHITESPACE)
7533       Объявляет — uint32_t quote_ctype = 0;
7534       Если (ufbxi_xml_accept(xc, '"'))
7535         Записывает в quote_ctype значение UFBXI_XML_CTYPE_DOUBLE_QUOTE
7536       Иначе
7536         Если (ufbxi_xml_accept(xc, '\''))
7537           Записывает в quote_ctype значение UFBXI_XML_CTYPE_SINGLE_QUOTE
7538         Иначе
7539           Вызывает ufbxi_fail_err(&xc->error, "Bad attrib value")
7541       Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_read_until(xc, &attrib->value, quote_ctype))
7542       Вызывает ufbxi_xml_advance(xc)
7543       Операция — num_attribs++
7547 Записывает в tag->num_attribs значение num_attribs
7548 Записывает в tag->attribs значение ufbxi_push_pop(&xc->result, &xc->tmp_stack, ufbxi_xml_attrib, num_attribs)
7549 Вызывает ufbxi_check_err(&xc->error, tag->attribs)
7551 Если (has_children)
7552   Объявляет — size_t children_begin = xc->tmp_stack.num_items;
7553   Цикл — for (;;)
7554     Объявляет — bool closing = false;
7555     Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_parse_tag(xc, depth + 1, &closing, tag->name.data))
7556     Если (closing)
7556       Выходит из ближайшего цикла или switch — break;
7559   Записывает в tag->num_children значение xc->tmp_stack.num_items - children_begin
7560   Записывает в tag->children значение ufbxi_push_pop(&xc->result, &xc->tmp_stack, ufbxi_xml_tag, tag->num_children)
7561   Вызывает ufbxi_check_err(&xc->error, tag->children)
7564 Возвращает 1
```

<a id="sym-416961"></a>

## ufbxi_xml_parse_root

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7567 · function

```
ufbxi_noinline int ufbxi_xml_parse_root(ufbxi_xml_context * xc)
```

AST · строки 7567–7591

```
7569 Объявляет — ufbxi_xml_tag *tag = ufbxi_push_zero(&xc->result, ufbxi_xml_tag, 1);
7570 Вызывает ufbxi_check_err(&xc->error, tag)
7571 Записывает в tag->name.data значение ufbxi_empty_char
7572 Записывает в tag->text.data значение ufbxi_empty_char
7574 Цикл — for (;;)
7575   Объявляет — bool closing = false;
7576   Вызывает ufbxi_check_err(&xc->error, ufbxi_xml_parse_tag(xc, 0, &closing, NULL))
7577   Если (closing)
7577     Выходит из ближайшего цикла или switch — break;
7580 Записывает в tag->num_children значение xc->tmp_stack.num_items
7581 Записывает в tag->children значение ufbxi_push_pop(&xc->result, &xc->tmp_stack, ufbxi_xml_tag, tag->num_children)
7582 Вызывает ufbxi_check_err(&xc->error, tag->children)
7584 Записывает в xc->doc значение ufbxi_push(&xc->result, ufbxi_xml_document, 1)
7585 Вызывает ufbxi_check_err(&xc->error, xc->doc)
7587 Записывает в xc->doc->root значение tag
7588 Записывает в xc->doc->buf значение xc->result
7590 Возвращает 1
```

<a id="sym-416962"></a>

## ufbxi_load_xml

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7601 · function

```
ufbxi_noinline ufbxi_xml_document * ufbxi_load_xml(ufbxi_xml_load_opts * opts,ufbx_error * error)
```

Границы Ctags с фрагментами · строки 7601–7635

```
7603 Объявляет — ufbxi_xml_context xc = { UFBX_ERROR_NONE };
7604 Записывает в xc.ator значение opts->ator
7605 Записывает в xc.read_fn значение opts->read_fn
7606 Записывает в xc.read_user значение opts->read_user
7608 Записывает в xc.tmp_stack.ator значение xc.ator
7609 Записывает в xc.result.ator значение xc.ator
7611 Записывает в xc.result.unordered значение true
7613 Если (opts->prefix_length > 0)
7614   Записывает в xc.pos значение opts->prefix
7615   Записывает в xc.pos_end значение opts->prefix + opts->prefix_length
7616 Иначе
7617   Вызывает ufbxi_xml_refill(&xc)
7620 Объявляет — int ok = ufbxi_xml_parse_root(&xc);
7622 Вызывает ufbxi_buf_free(&xc.tmp_stack)
7623 Вызывает ufbxi_free(xc.ator, char, xc.tok, xc.tok_cap)
7625 Если (ok)
7626   Возвращает xc.doc
7627 Иначе
7628   Вызывает ufbxi_buf_free(&xc.result)
7629   Если (error)
7630     Записывает в *error значение xc.error
7633   Возвращает NULL
```

<a id="sym-416963"></a>

## ufbxi_free_xml

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7637 · function

```
ufbxi_noinline void ufbxi_free_xml(ufbxi_xml_document * doc)
```

AST · строки 7637–7641

```
7639 Объявляет — ufbxi_buf buf = doc->buf;
7640 Вызывает ufbxi_buf_free(&buf)
```

<a id="sym-416964"></a>

## ufbxi_xml_find_child

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7643 · function

```
ufbxi_noinline ufbxi_xml_tag * ufbxi_xml_find_child(ufbxi_xml_tag * tag,const char * name)
```

Границы Ctags с фрагментами · строки 7643–7651

```
7645 Вызывает ufbxi_for(ufbxi_xml_tag, child, tag->children, tag->num_children)
7646 Если (!strcmp(child->name.data, name))
7647   Возвращает child
7650 Возвращает NULL
```

<a id="sym-416965"></a>

## ufbxi_xml_find_attrib

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7653 · function

```
ufbxi_noinline ufbxi_xml_attrib * ufbxi_xml_find_attrib(ufbxi_xml_tag * tag,const char * name)
```

Границы Ctags с фрагментами · строки 7653–7661

```
7655 Вызывает ufbxi_for(ufbxi_xml_attrib, attrib, tag->attribs, tag->num_attribs)
7656 Если (!strcmp(attrib->name.data, name))
7657   Возвращает attrib
7660 Возвращает NULL
```

<a id="sym-416966"></a>

## ufbxi_normalize_array_type

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7667 · function

```
char ufbxi_normalize_array_type(char type,char bool_type)
```

AST · строки 7667–7673

```
7668 Выбор ветви — switch (type)
7669   Ветка 'r'
7669     Возвращает sizeof(ufbx_real) == sizeof(float) ? 'f' : 'd'
7670   Ветка 'b'
7670     Возвращает bool_type
7671   Ветка default
7671     Возвращает type
```

<a id="sym-416967"></a>

## ufbxi_array_type_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7675 · function

```
ufbxi_noinline size_t ufbxi_array_type_size(char type)
```

AST · строки 7675–7690

```
7677 Выбор ветви — switch (type)
7678   Ветка 'r'
7678     Возвращает sizeof(ufbx_real)
7679   Ветка 'b'
7679     Возвращает sizeof(bool)
7680   Ветка 'c'
7680     Возвращает sizeof(uint8_t)
7681   Ветка 'i'
7681     Возвращает sizeof(int32_t)
7682   Ветка 'l'
7682     Возвращает sizeof(int64_t)
7683   Ветка 'f'
7683     Возвращает sizeof(float)
7684   Ветка 'd'
7684     Возвращает sizeof(double)
7685   Ветка 's'
7685     Возвращает sizeof(ufbx_string)
7686   Ветка 'S'
7686     Возвращает sizeof(ufbx_string)
7687   Ветка 'C'
7687     Возвращает sizeof(ufbx_string)
7688   Ветка default
7688     Возвращает 1
```

<a id="sym-416968"></a>

## ufbxi_find_child

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7694 · function

```
ufbxi_noinline ufbxi_node * ufbxi_find_child(ufbxi_node * node,const char * name)
```

AST с фрагментами · строки 7694–7700

```
7696 Вызывает ufbxi_for(ufbxi_node, c, node->children, node->num_children)
7697 Если (c->name == name)
7697   Возвращает c
7699 Возвращает NULL
```

<a id="sym-416969"></a>

## ufbxi_get_val_type

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7703 · function

```
ufbxi_forceinline ufbxi_value_type ufbxi_get_val_type(ufbxi_node * node,size_t ix)
```

AST · строки 7703–7706

```
7705 Возвращает (ufbxi_value_type)((node->value_type_mask >> (ix*2)) & 0x3)
```

<a id="sym-416970"></a>

## ufbxi_get_val_at

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7712 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_get_val_at(ufbxi_node * node,size_t ix,char fmt,void * v)
```

AST · строки 7712–7773

```
7714 Вызывает ufbxi_dev_assert(ix < UFBXI_MAX_NON_ARRAY_VALUES)
7715 Объявляет — ufbxi_value_type type = (ufbxi_value_type)((node->value_type_mask >> (ix*2)) & 0x3);
7716 Выбор ветви — switch (fmt)
7717   Ветка '_'
7717     Возвращает 1
7718   Ветка 'I'
7718     Если (type == UFBXI_VALUE_NUMBER)
7718       Записывает в *(int32_t*)v значение (int32_t)node->vals[ix].i
7718       Возвращает 1
7718     Иначе
7718       Возвращает 0
7719   Ветка 'L'
7719     Если (type == UFBXI_VALUE_NUMBER)
7719       Записывает в *(int64_t*)v значение (int64_t)node->vals[ix].i
7719       Возвращает 1
7719     Иначе
7719       Возвращает 0
7720   Ветка 'F'
7720     Если (type == UFBXI_VALUE_NUMBER)
7720       Записывает в *(float*)v значение (float)node->vals[ix].f
7720       Возвращает 1
7720     Иначе
7720       Возвращает 0
7721   Ветка 'D'
7721     Если (type == UFBXI_VALUE_NUMBER)
7721       Записывает в *(double*)v значение (double)node->vals[ix].f
7721       Возвращает 1
7721     Иначе
7721       Возвращает 0
7722   Ветка 'R'
7722     Если (type == UFBXI_VALUE_NUMBER)
7722       Записывает в *(ufbx_real*)v значение (ufbx_real)node->vals[ix].f
7722       Возвращает 1
7722     Иначе
7722       Возвращает 0
7723   Ветка 'B'
7723     Если (type == UFBXI_VALUE_NUMBER)
7723       Записывает в *(bool*)v значение node->vals[ix].i != 0
7723       Возвращает 1
7723     Иначе
7723       Возвращает 0
7724   Ветка 'Z'
7724     Если (type == UFBXI_VALUE_NUMBER)
7724       Если (node->vals[ix].i < 0)
7724         Возвращает 0
7724       Записывает в *(size_t*)v значение (size_t)node->vals[ix].i
7724       Возвращает 1
7724     Иначе
7724       Возвращает 0
7725   Ветка 'S'
7725     Если (type == UFBXI_VALUE_STRING)
7726       Объявляет — ufbxi_sanitized_string src = node->vals[ix].s;
7727       Объявляет — ufbx_string *dst = (ufbx_string*)v;
7728       Если (src.utf8_length > 0)
7729         Если (src.utf8_length == UINT32_MAX)
7729           Возвращает 0
7730         Записывает в dst->data значение src.raw_data + src.raw_length + 1
7731         Записывает в dst->length значение src.utf8_length
7732       Иначе
7733         Записывает в dst->data значение src.raw_data
7734         Записывает в dst->length значение src.raw_length
7736       Возвращает 1
7737     Иначе
7737       Возвращает 0
7738   Ветка 's'
7738     Если (type == UFBXI_VALUE_STRING)
7739       Объявляет — ufbxi_sanitized_string src = node->vals[ix].s;
7740       Объявляет — ufbx_string *dst = (ufbx_string*)v;
7741       Записывает в dst->data значение src.raw_data
7742       Записывает в dst->length значение src.raw_length
7743       Возвращает 1
7744     Иначе
7744       Возвращает 0
7745   Ветка 'C'
7745     Если (type == UFBXI_VALUE_STRING)
7746       Объявляет — ufbxi_sanitized_string src = node->vals[ix].s;
7747       Объявляет — const char **dst = (const char **)v;
7748       Если (src.utf8_length > 0)
7749         Если (src.utf8_length == UINT32_MAX)
7749           Возвращает 0
7750         Записывает в *dst значение src.raw_data + src.raw_length + 1
7751       Иначе
7752         Записывает в *dst значение src.raw_data
7754       Возвращает 1
7755     Иначе
7755       Возвращает 0
7756   Ветка 'c'
7756     Если (type == UFBXI_VALUE_STRING)
7757       Объявляет — ufbxi_sanitized_string src = node->vals[ix].s;
7758       Объявляет — const char **dst = (const char **)v;
7759       Записывает в *dst значение src.raw_data
7760       Возвращает 1
7761     Иначе
7761       Возвращает 0
7762   Ветка 'b'
7762     Если (type == UFBXI_VALUE_STRING)
7763       Объявляет — ufbxi_sanitized_string src = node->vals[ix].s;
7764       Объявляет — ufbx_blob *dst = (ufbx_blob*)v;
7765       Записывает в dst->data значение src.raw_data
7766       Записывает в dst->size значение src.raw_length
7767       Возвращает 1
7768     Иначе
7768       Возвращает 0
7769   Ветка default
7770     Вызывает ufbxi_unreachable("Bad format char")
7771     Возвращает 0
```

<a id="sym-416971"></a>

## ufbxi_get_array

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7775 · function

```
ufbxi_nodiscard ufbxi_noinline ufbxi_value_array * ufbxi_get_array(ufbxi_node * node,char fmt)
```

AST · строки 7775–7784

```
7777 Если (node->value_type_mask != UFBXI_VALUE_ARRAY)
7777   Возвращает NULL
7778 Объявляет — ufbxi_value_array *array = node->array;
7779 Если (fmt != '?')
7780   Записывает в fmt значение ufbxi_normalize_array_type(fmt, 'b')
7781   Если (array->type != fmt)
7781     Возвращает NULL
7783 Возвращает array
```

<a id="sym-416972"></a>

## ufbxi_get_val1

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7786 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_get_val1(ufbxi_node * node,const char * fmt,void * v0)
```

AST · строки 7786–7790

```
7788 Если (!ufbxi_get_val_at(node, 0, fmt[0], v0))
7788   Возвращает 0
7789 Возвращает 1
```

<a id="sym-416973"></a>

## ufbxi_get_val2

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7792 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_get_val2(ufbxi_node * node,const char * fmt,void * v0,void * v1)
```

AST · строки 7792–7797

```
7794 Если (!ufbxi_get_val_at(node, 0, fmt[0], v0))
7794   Возвращает 0
7795 Если (!ufbxi_get_val_at(node, 1, fmt[1], v1))
7795   Возвращает 0
7796 Возвращает 1
```

<a id="sym-416974"></a>

## ufbxi_get_val3

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7799 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_get_val3(ufbxi_node * node,const char * fmt,void * v0,void * v1,void * v2)
```

AST · строки 7799–7805

```
7801 Если (!ufbxi_get_val_at(node, 0, fmt[0], v0))
7801   Возвращает 0
7802 Если (!ufbxi_get_val_at(node, 1, fmt[1], v1))
7802   Возвращает 0
7803 Если (!ufbxi_get_val_at(node, 2, fmt[2], v2))
7803   Возвращает 0
7804 Возвращает 1
```

<a id="sym-416975"></a>

## ufbxi_get_val4

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7807 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_get_val4(ufbxi_node * node,const char * fmt,void * v0,void * v1,void * v2,void * v3)
```

AST · строки 7807–7814

```
7809 Если (!ufbxi_get_val_at(node, 0, fmt[0], v0))
7809   Возвращает 0
7810 Если (!ufbxi_get_val_at(node, 1, fmt[1], v1))
7810   Возвращает 0
7811 Если (!ufbxi_get_val_at(node, 2, fmt[2], v2))
7811   Возвращает 0
7812 Если (!ufbxi_get_val_at(node, 3, fmt[3], v3))
7812   Возвращает 0
7813 Возвращает 1
```

<a id="sym-416976"></a>

## ufbxi_get_val5

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7816 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_get_val5(ufbxi_node * node,const char * fmt,void * v0,void * v1,void * v2,void * v3,void * v4)
```

AST · строки 7816–7824

```
7818 Если (!ufbxi_get_val_at(node, 0, fmt[0], v0))
7818   Возвращает 0
7819 Если (!ufbxi_get_val_at(node, 1, fmt[1], v1))
7819   Возвращает 0
7820 Если (!ufbxi_get_val_at(node, 2, fmt[2], v2))
7820   Возвращает 0
7821 Если (!ufbxi_get_val_at(node, 3, fmt[3], v3))
7821   Возвращает 0
7822 Если (!ufbxi_get_val_at(node, 4, fmt[4], v4))
7822   Возвращает 0
7823 Возвращает 1
```

<a id="sym-416977"></a>

## ufbxi_find_val1

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7826 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_find_val1(ufbxi_node * node,const char * name,const char * fmt,void * v0)
```

AST · строки 7826–7832

```
7828 Объявляет — ufbxi_node *child = ufbxi_find_child(node, name);
7829 Если (!child)
7829   Возвращает 0
7830 Если (!ufbxi_get_val_at(child, 0, fmt[0], v0))
7830   Возвращает 0
7831 Возвращает 1
```

<a id="sym-416978"></a>

## ufbxi_find_val2

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7834 · function

```
ufbxi_nodiscard ufbxi_forceinline int ufbxi_find_val2(ufbxi_node * node,const char * name,const char * fmt,void * v0,void * v1)
```

AST · строки 7834–7841

```
7836 Объявляет — ufbxi_node *child = ufbxi_find_child(node, name);
7837 Если (!child)
7837   Возвращает 0
7838 Если (!ufbxi_get_val_at(child, 0, fmt[0], v0))
7838   Возвращает 0
7839 Если (!ufbxi_get_val_at(child, 1, fmt[1], v1))
7839   Возвращает 0
7840 Возвращает 1
```

<a id="sym-416979"></a>

## ufbxi_find_array

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7843 · function

```
ufbxi_nodiscard ufbxi_noinline ufbxi_value_array * ufbxi_find_array(ufbxi_node * node,const char * name,char fmt)
```

AST · строки 7843–7848

```
7845 Объявляет — ufbxi_node *child = ufbxi_find_child(node, name);
7846 Если (!child)
7846   Возвращает NULL
7847 Возвращает ufbxi_get_array(child, fmt)
```

<a id="sym-416980"></a>

## ufbxi_find_child_strcmp

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7850 · function

```
ufbxi_node * ufbxi_find_child_strcmp(ufbxi_node * node,const char * name)
```

AST с фрагментами · строки 7850–7858

```
7852 Объявляет — char leading = name[0];
7853 Вызывает ufbxi_for(ufbxi_node, c, node->children, node->num_children)
7854 Если (c->name[0] != leading)
7854   Переходит к следующей итерации — continue;
7855 Если (!strcmp(c->name, name))
7855   Возвращает c
7857 Возвращает NULL
```

<a id="sym-416981"></a>

## ufbxi_push_element_extra_size

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7862 · function

```
ufbxi_nodiscard ufbxi_noinline void * ufbxi_push_element_extra_size(ufbxi_context * uc,uint32_t id,size_t size)
```

AST · строки 7862–7877

```
7864 Если (uc->element_extra_cap <= id)
7865   Объявляет — size_t old_cap = uc->element_extra_cap;
7866   Вызывает ufbxi_check_return(ufbxi_grow_array(&uc->ator_tmp, &uc->element_extra_arr, &uc->element_extra_cap, id + 1), NULL)
7867   Вызывает memset(uc->element_extra_arr + old_cap, 0, (uc->element_extra_cap - old_cap) * sizeof(void*))
7870 Если (uc->element_extra_arr[id])
7870   Возвращает uc->element_extra_arr[id]
7872 Объявляет — void *extra = ufbxi_push_size_zero(&uc->tmp, size, 1);
7873 Вызывает ufbxi_check_return(extra, NULL)
7874 Записывает в uc->element_extra_arr[id] значение extra
7876 Возвращает extra
```

<a id="sym-416982"></a>

## ufbxi_get_element_extra

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7879 · function

```
ufbxi_noinline void * ufbxi_get_element_extra(ufbxi_context * uc,uint32_t id)
```

AST · строки 7879–7886

```
7881 Если (id < uc->element_extra_cap)
7882   Возвращает uc->element_extra_arr[id]
7883 Иначе
7884   Возвращает NULL
```

<a id="sym-416983"></a>

## ufbxi_update_parse_state

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 7963 · function

```
ufbxi_noinline ufbxi_parse_state ufbxi_update_parse_state(ufbxi_parse_state parent,const char * name)
```

AST · строки 7963–8071

```
7965 Выбор ветви — switch (parent)
7967   Ветка UFBXI_PARSE_ROOT
7968     Если (name == ufbxi_FBXHeaderExtension)
7968       Возвращает UFBXI_PARSE_FBX_HEADER_EXTENSION
7969     Если (name == ufbxi_Definitions)
7969       Возвращает UFBXI_PARSE_DEFINITIONS
7970     Если (name == ufbxi_Objects)
7970       Возвращает UFBXI_PARSE_OBJECTS
7971     Если (name == ufbxi_Connections)
7971       Возвращает UFBXI_PARSE_CONNECTIONS
7972     Если (name == ufbxi_Takes)
7972       Возвращает UFBXI_PARSE_TAKES
7973     Если (name == ufbxi_Model)
7973       Возвращает UFBXI_PARSE_LEGACY_MODEL
7974     Если (!strcmp(name, "References"))
7974       Возвращает UFBXI_PARSE_REFERENCES
7975     Если (!strcmp(name, "Relations"))
7975       Возвращает UFBXI_PARSE_RELATIONS
7976     Если (name == ufbxi_Media)
7976       Возвращает UFBXI_PARSE_LEGACY_MEDIA
7977     Если (!strcmp(name, "Switcher"))
7977       Возвращает UFBXI_PARSE_LEGACY_SWITCHER
7978     Если (!strcmp(name, "SceneGenericPersistence"))
7978       Возвращает UFBXI_PARSE_LEGACY_SCENE_PERSISTENCE
7979     Выходит из ближайшего цикла или switch — break;
7981   Ветка UFBXI_PARSE_FBX_HEADER_EXTENSION
7982     Если (name == ufbxi_FBXVersion)
7982       Возвращает UFBXI_PARSE_FBX_VERSION
7983     Если (name == ufbxi_SceneInfo)
7983       Возвращает UFBXI_PARSE_SCENE_INFO
7984     Выходит из ближайшего цикла или switch — break;
7986   Ветка UFBXI_PARSE_SCENE_INFO
7987     Если (name == ufbxi_Thumbnail)
7987       Возвращает UFBXI_PARSE_THUMBNAIL
7988     Выходит из ближайшего цикла или switch — break;
7990   Ветка UFBXI_PARSE_OBJECTS
7991     Если (name == ufbxi_Model)
7991       Возвращает UFBXI_PARSE_MODEL
7992     Если (name == ufbxi_Geometry)
7992       Возвращает UFBXI_PARSE_GEOMETRY
7993     Если (name == ufbxi_NodeAttribute)
7993       Возвращает UFBXI_PARSE_NODE_ATTRIBUTE
7994     Если (name == ufbxi_AnimationCurve)
7994       Возвращает UFBXI_PARSE_ANIMATION_CURVE
7995     Если (name == ufbxi_Deformer)
7995       Возвращает UFBXI_PARSE_DEFORMER
7996     Если (name == ufbxi_Pose)
7996       Возвращает UFBXI_PARSE_POSE
7997     Если (name == ufbxi_Texture)
7997       Возвращает UFBXI_PARSE_TEXTURE
7998     Если (name == ufbxi_Video)
7998       Возвращает UFBXI_PARSE_VIDEO
7999     Если (name == ufbxi_LayeredTexture)
7999       Возвращает UFBXI_PARSE_LAYERED_TEXTURE
8000     Если (name == ufbxi_SelectionNode)
8000       Возвращает UFBXI_PARSE_SELECTION_NODE
8001     Если (name == ufbxi_Collection)
8001       Возвращает UFBXI_PARSE_COLLECTION
8002     Если (name == ufbxi_Audio)
8002       Возвращает UFBXI_PARSE_AUDIO
8003     Возвращает UFBXI_PARSE_UNKNOWN_OBJECT
8005   Ветка UFBXI_PARSE_MODEL
8006   Ветка UFBXI_PARSE_GEOMETRY
8007     Если (name[0] == 'L')
8008       Если (name == ufbxi_LayerElementNormal)
8008         Возвращает UFBXI_PARSE_LAYER_ELEMENT_NORMAL
8009       Если (name == ufbxi_LayerElementBinormal)
8009         Возвращает UFBXI_PARSE_LAYER_ELEMENT_BINORMAL
8010       Если (name == ufbxi_LayerElementTangent)
8010         Возвращает UFBXI_PARSE_LAYER_ELEMENT_TANGENT
8011       Если (name == ufbxi_LayerElementUV)
8011         Возвращает UFBXI_PARSE_LAYER_ELEMENT_UV
8012       Если (name == ufbxi_LayerElementColor)
8012         Возвращает UFBXI_PARSE_LAYER_ELEMENT_COLOR
8013       Если (name == ufbxi_LayerElementVertexCrease)
8013         Возвращает UFBXI_PARSE_LAYER_ELEMENT_VERTEX_CREASE
8014       Если (name == ufbxi_LayerElementEdgeCrease)
8014         Возвращает UFBXI_PARSE_LAYER_ELEMENT_EDGE_CREASE
8015       Если (name == ufbxi_LayerElementSmoothing)
8015         Возвращает UFBXI_PARSE_LAYER_ELEMENT_SMOOTHING
8016       Если (name == ufbxi_LayerElementVisibility)
8016         Возвращает UFBXI_PARSE_LAYER_ELEMENT_VISIBILITY
8017       Если (name == ufbxi_LayerElementPolygonGroup)
8017         Возвращает UFBXI_PARSE_LAYER_ELEMENT_POLYGON_GROUP
8018       Если (name == ufbxi_LayerElementHole)
8018         Возвращает UFBXI_PARSE_LAYER_ELEMENT_HOLE
8019       Если (name == ufbxi_LayerElementMaterial)
8019         Возвращает UFBXI_PARSE_LAYER_ELEMENT_MATERIAL
8020       Если (!strncmp(name, "LayerElement", 12))
8020         Возвращает UFBXI_PARSE_LAYER_ELEMENT_OTHER
8022     Если (name == ufbxi_Shape)
8022       Возвращает UFBXI_PARSE_SHAPE
8023     Выходит из ближайшего цикла или switch — break;
8025   Ветка UFBXI_PARSE_DEFORMER
8026     Если (!strcmp(name, "AssociateModel"))
8026       Возвращает UFBXI_PARSE_ASSOCIATE_MODEL
8027     Выходит из ближайшего цикла или switch — break;
8029   Ветка UFBXI_PARSE_LEGACY_MEDIA
8030     Если (name == ufbxi_Video)
8030       Возвращает UFBXI_PARSE_LEGACY_VIDEO
8031     Выходит из ближайшего цикла или switch — break;
8033   Ветка UFBXI_PARSE_LEGACY_VIDEO
8034     Возвращает UFBXI_PARSE_VIDEO
8036   Ветка UFBXI_PARSE_LEGACY_MODEL
8037     Если (name == ufbxi_GeometryUVInfo)
8037       Возвращает UFBXI_PARSE_GEOMETRY_UV_INFO
8038     Если (name == ufbxi_Link)
8038       Возвращает UFBXI_PARSE_LEGACY_LINK
8039     Если (name == ufbxi_Channel)
8039       Возвращает UFBXI_PARSE_CHANNEL
8040     Если (name == ufbxi_Shape)
8040       Возвращает UFBXI_PARSE_SHAPE
8041     Выходит из ближайшего цикла или switch — break;
8043   Ветка UFBXI_PARSE_POSE
8044     Если (name == ufbxi_PoseNode)
8044       Возвращает UFBXI_PARSE_POSE_NODE
8045     Выходит из ближайшего цикла или switch — break;
8047   Ветка UFBXI_PARSE_TAKES
8048     Если (name == ufbxi_Take)
8048       Возвращает UFBXI_PARSE_TAKE
8049     Выходит из ближайшего цикла или switch — break;
8051   Ветка UFBXI_PARSE_TAKE
8052     Возвращает UFBXI_PARSE_TAKE_OBJECT
8054   Ветка UFBXI_PARSE_TAKE_OBJECT
8055     Если (name == ufbxi_Channel)
8055       Возвращает UFBXI_PARSE_CHANNEL
8056     Выходит из ближайшего цикла или switch — break;
8058   Ветка UFBXI_PARSE_CHANNEL
8059     Если (name == ufbxi_Channel)
8059       Возвращает UFBXI_PARSE_CHANNEL
8060     Выходит из ближайшего цикла или switch — break;
8062   Ветка UFBXI_PARSE_REFERENCES
8063     Возвращает UFBXI_PARSE_REFERENCE
8065   Ветка default
8066     Выходит из ближайшего цикла или switch — break;
8070 Возвращает UFBXI_PARSE_UNKNOWN
```

<a id="sym-416984"></a>

## ufbxi_is_array_node

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8073 · function

```
bool ufbxi_is_array_node(ufbxi_context * uc,ufbxi_parse_state parent,const char * name,ufbxi_array_info * info)
```

AST · строки 8073–8493

```
8075 Записывает в info->flags значение 0
8078 Если (uc->opts.retain_dom)
8079   Обновляет info->flags операцией |= с UFBXI_ARRAY_FLAG_RESULT
8082 Выбор ветви — switch (parent)
8084   Ветка UFBXI_PARSE_THUMBNAIL
8085     Если (name == ufbxi_ImageData)
8086       Записывает в info->type значение 'c'
8087       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8088       Возвращает true
8090     Выходит из ближайшего цикла или switch — break;
8092   Ветка UFBXI_PARSE_GEOMETRY
8093   Ветка UFBXI_PARSE_MODEL
8094     Если (name == ufbxi_Vertices)
8095       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8096       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8097       Возвращает true
8098     Иначе
8098       Если (name == ufbxi_PolygonVertexIndex)
8099         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8100         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8101         Возвращает true
8102       Иначе
8102         Если (name == ufbxi_Edges)
8103           Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8104           Возвращает true
8105         Иначе
8105           Если (name == ufbxi_Indexes)
8106             Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8107             Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8108             Возвращает true
8109           Иначе
8109             Если (name == ufbxi_Points)
8110               Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8111               Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8112               Возвращает true
8113             Иначе
8113               Если (name == ufbxi_KnotVector)
8114                 Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8115                 Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8116                 Возвращает true
8117               Иначе
8117                 Если (name == ufbxi_KnotVectorU)
8118                   Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8119                   Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8120                   Возвращает true
8121                 Иначе
8121                   Если (name == ufbxi_KnotVectorV)
8122                     Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8123                     Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8124                     Возвращает true
8125                   Иначе
8125                     Если (name == ufbxi_PointsIndex)
8126                       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8127                       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8128                       Возвращает true
8129                     Иначе
8129                       Если (name == ufbxi_Normals)
8130                         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8131                         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8132                         Возвращает true
8134     Выходит из ближайшего цикла или switch — break;
8136   Ветка UFBXI_PARSE_LEGACY_MODEL
8137     Если (name == ufbxi_Vertices)
8138       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8139       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8140       Возвращает true
8141     Иначе
8141       Если (name == ufbxi_Normals)
8142         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8143         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8144         Возвращает true
8145       Иначе
8145         Если (name == ufbxi_Materials)
8146           Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8147           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8148           Возвращает true
8149         Иначе
8149           Если (name == ufbxi_PolygonVertexIndex)
8150             Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8151             Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8152             Возвращает true
8153           Иначе
8153             Если (name == ufbxi_Children)
8154               Записывает в info->type значение 's'
8155               Возвращает true
8157     Выходит из ближайшего цикла или switch — break;
8159   Ветка UFBXI_PARSE_ANIMATION_CURVE
8160     Если (name == ufbxi_KeyTime)
8161       Записывает в info->type значение uc->opts.ignore_animation ? '-' : 'l'
8162       Возвращает true
8163     Иначе
8163       Если (name == ufbxi_KeyValueFloat)
8164         Записывает в info->type значение uc->opts.ignore_animation ? '-' : 'r'
8165         Возвращает true
8166       Иначе
8166         Если (name == ufbxi_KeyAttrFlags)
8167           Записывает в info->type значение uc->opts.ignore_animation ? '-' : 'i'
8168           Возвращает true
8169         Иначе
8169           Если (name == ufbxi_KeyAttrDataFloat)
8172             Записывает в info->type значение uc->from_ascii && uc->version >= 7200 ? 'i' : 'f'
8173             Если (uc->opts.ignore_animation)
8173               Записывает в info->type значение '-'
8174             Если (uc->from_ascii && uc->version >= 7200)
8175               Обновляет info->flags операцией |= с UFBXI_ARRAY_FLAG_ACCURATE_F32
8177             Возвращает true
8178           Иначе
8178             Если (name == ufbxi_KeyAttrRefCount)
8179               Записывает в info->type значение uc->opts.ignore_animation ? '-' : 'i'
8180               Возвращает true
8182     Выходит из ближайшего цикла или switch — break;
8184   Ветка UFBXI_PARSE_TEXTURE
8185     Если (!strcmp(name, "ModelUVTranslation") || !strcmp(name, "ModelUVScaling") || !strcmp(name, "Cropping"))
8186       Записывает в info->type значение uc->opts.retain_dom ? 'r' : '-'
8187       Возвращает true
8189     Выходит из ближайшего цикла или switch — break;
8191   Ветка UFBXI_PARSE_VIDEO
8192     Если (name == ufbxi_Content)
8193       Записывает в info->type значение uc->opts.ignore_embedded ? '-' : 'C'
8194       Возвращает true
8196     Выходит из ближайшего цикла или switch — break;
8198   Ветка UFBXI_PARSE_LAYERED_TEXTURE
8199     Если (name == ufbxi_BlendModes)
8200       Записывает в info->type значение 'i'
8201       Обновляет info->flags операцией |= с UFBXI_ARRAY_FLAG_TMP_BUF
8202       Возвращает true
8203     Иначе
8203       Если (name == ufbxi_Alphas)
8204         Записывает в info->type значение 'r'
8205         Обновляет info->flags операцией |= с UFBXI_ARRAY_FLAG_TMP_BUF
8206         Возвращает true
8208     Выходит из ближайшего цикла или switch — break;
8210   Ветка UFBXI_PARSE_SELECTION_NODE
8211     Если (name == ufbxi_VertexIndexArray)
8212       Записывает в info->type значение 'i'
8213       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8214       Возвращает true
8215     Иначе
8215       Если (name == ufbxi_EdgeIndexArray)
8216         Записывает в info->type значение 'i'
8217         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8218         Возвращает true
8219       Иначе
8219         Если (name == ufbxi_PolygonIndexArray)
8220           Записывает в info->type значение 'i'
8221           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8222           Возвращает true
8224     Выходит из ближайшего цикла или switch — break;
8226   Ветка UFBXI_PARSE_LAYER_ELEMENT_NORMAL
8227     Если (name == ufbxi_Normals)
8228       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8229       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8230       Возвращает true
8231     Иначе
8231       Если (name == ufbxi_NormalsIndex)
8232         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8233         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8234         Возвращает true
8235       Иначе
8235         Если (name == ufbxi_NormalsW)
8236           Записывает в info->type значение uc->retain_vertex_w ? 'r' : '-'
8237           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8238           Возвращает true
8240     Выходит из ближайшего цикла или switch — break;
8242   Ветка UFBXI_PARSE_LAYER_ELEMENT_BINORMAL
8243     Если (name == ufbxi_Binormals)
8244       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8245       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8246       Возвращает true
8247     Иначе
8247       Если (name == ufbxi_BinormalsIndex)
8248         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8249         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8250         Возвращает true
8251       Иначе
8251         Если (name == ufbxi_BinormalsW)
8252           Записывает в info->type значение uc->retain_vertex_w ? 'r' : '-'
8253           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8254           Возвращает true
8256     Выходит из ближайшего цикла или switch — break;
8258   Ветка UFBXI_PARSE_LAYER_ELEMENT_TANGENT
8259     Если (name == ufbxi_Tangents)
8260       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8261       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8262       Возвращает true
8263     Иначе
8263       Если (name == ufbxi_TangentsIndex)
8264         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8265         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8266         Возвращает true
8267       Иначе
8267         Если (name == ufbxi_TangentsW)
8268           Записывает в info->type значение uc->retain_vertex_w ? 'r' : '-'
8269           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8270           Возвращает true
8272     Выходит из ближайшего цикла или switch — break;
8274   Ветка UFBXI_PARSE_LAYER_ELEMENT_UV
8275     Если (name == ufbxi_UV)
8276       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8277       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8278       Возвращает true
8279     Иначе
8279       Если (name == ufbxi_UVIndex)
8280         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8281         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8282         Возвращает true
8284     Выходит из ближайшего цикла или switch — break;
8286   Ветка UFBXI_PARSE_LAYER_ELEMENT_COLOR
8287     Если (name == ufbxi_Colors)
8288       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8289       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8290       Возвращает true
8291     Иначе
8291       Если (name == ufbxi_ColorIndex)
8292         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8293         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8294         Возвращает true
8296     Выходит из ближайшего цикла или switch — break;
8298   Ветка UFBXI_PARSE_LAYER_ELEMENT_VERTEX_CREASE
8299     Если (name == ufbxi_VertexCrease)
8300       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8301       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8302       Возвращает true
8303     Иначе
8303       Если (name == ufbxi_VertexCreaseIndex)
8304         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8305         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8306         Возвращает true
8308     Выходит из ближайшего цикла или switch — break;
8310   Ветка UFBXI_PARSE_LAYER_ELEMENT_EDGE_CREASE
8311     Если (name == ufbxi_EdgeCrease)
8312       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8313       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8314       Возвращает true
8316     Выходит из ближайшего цикла или switch — break;
8318   Ветка UFBXI_PARSE_LAYER_ELEMENT_SMOOTHING
8319     Если (name == ufbxi_Smoothing)
8320       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'b'
8321       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8322       Возвращает true
8324     Выходит из ближайшего цикла или switch — break;
8326   Ветка UFBXI_PARSE_LAYER_ELEMENT_VISIBILITY
8327     Если (name == ufbxi_Visibility)
8328       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'b'
8329       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8330       Возвращает true
8332     Выходит из ближайшего цикла или switch — break;
8334   Ветка UFBXI_PARSE_LAYER_ELEMENT_POLYGON_GROUP
8335     Если (name == ufbxi_PolygonGroup)
8336       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8337       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8338       Возвращает true
8340     Выходит из ближайшего цикла или switch — break;
8342   Ветка UFBXI_PARSE_LAYER_ELEMENT_HOLE
8343     Если (name == ufbxi_Hole)
8344       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'b'
8345       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8346       Возвращает true
8348     Выходит из ближайшего цикла или switch — break;
8350   Ветка UFBXI_PARSE_LAYER_ELEMENT_MATERIAL
8351     Если (name == ufbxi_Materials)
8352       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8353       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8354       Возвращает true
8356     Выходит из ближайшего цикла или switch — break;
8358   Ветка UFBXI_PARSE_LAYER_ELEMENT_OTHER
8359     Если (name == ufbxi_TextureId)
8360       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8361       Обновляет info->flags операцией |= с UFBXI_ARRAY_FLAG_TMP_BUF
8362       Возвращает true
8363     Иначе
8363       Если (name == ufbxi_UV)
8364         Записывает в info->type значение uc->opts.retain_dom ? 'r' : '-'
8365         Возвращает true
8366       Иначе
8366         Если (name == ufbxi_UVIndex)
8367           Записывает в info->type значение uc->opts.retain_dom ? 'i' : '-'
8368           Возвращает true
8370     Выходит из ближайшего цикла или switch — break;
8372   Ветка UFBXI_PARSE_GEOMETRY_UV_INFO
8373     Если (name == ufbxi_TextureUV)
8374       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8375       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8376       Возвращает true
8377     Иначе
8377       Если (name == ufbxi_TextureUVVerticeIndex)
8378         Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8379         Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8380         Возвращает true
8382     Выходит из ближайшего цикла или switch — break;
8384   Ветка UFBXI_PARSE_SHAPE
8385     Если (name == ufbxi_Indexes)
8386       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8387       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8388       Возвращает true
8390     Если (name == ufbxi_Vertices)
8391       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8392       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8393       Возвращает true
8395     Если (name == ufbxi_Normals)
8396       Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8397       Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT | UFBXI_ARRAY_FLAG_PAD_BEGIN
8398       Возвращает true
8400     Выходит из ближайшего цикла или switch — break;
8402   Ветка UFBXI_PARSE_DEFORMER
8403     Если (name == ufbxi_Transform)
8404       Записывает в info->type значение 'r'
8405       Возвращает true
8406     Иначе
8406       Если (name == ufbxi_TransformLink)
8407         Записывает в info->type значение 'r'
8408         Возвращает true
8409       Иначе
8409         Если (name == ufbxi_Indexes)
8410           Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8411           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8412           Возвращает true
8413         Иначе
8413           Если (name == ufbxi_Weights)
8414             Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8415             Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8416             Возвращает true
8417           Иначе
8417             Если (name == ufbxi_BlendWeights)
8418               Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8419               Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8420               Возвращает true
8421             Иначе
8421               Если (name == ufbxi_FullWeights)
8425                 Записывает в info->type значение 'r'
8426                 Если (!uc->opts.disable_quirks && uc->exporter == UFBX_EXPORTER_BLENDER_BINARY)
8427                   Записывает в info->type значение '-'
8429                 Обновляет info->flags операцией |= с UFBXI_ARRAY_FLAG_TMP_BUF
8430                 Возвращает true
8431               Иначе
8431                 Если (!strcmp(name, "TransformAssociateModel"))
8432                   Записывает в info->type значение uc->opts.retain_dom ? 'r' : '-'
8433                   Возвращает true
8435     Выходит из ближайшего цикла или switch — break;
8437   Ветка UFBXI_PARSE_ASSOCIATE_MODEL
8438     Если (name == ufbxi_Transform)
8439       Записывает в info->type значение uc->opts.retain_dom ? 'r' : '-'
8440       Возвращает true
8442     Выходит из ближайшего цикла или switch — break;
8444   Ветка UFBXI_PARSE_LEGACY_LINK
8445     Если (name == ufbxi_Transform)
8446       Записывает в info->type значение 'r'
8447       Возвращает true
8448     Иначе
8448       Если (name == ufbxi_TransformLink)
8449         Записывает в info->type значение 'r'
8450         Возвращает true
8451       Иначе
8451         Если (name == ufbxi_Indexes)
8452           Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'i'
8453           Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8454           Возвращает true
8455         Иначе
8455           Если (name == ufbxi_Weights)
8456             Записывает в info->type значение uc->opts.ignore_geometry ? '-' : 'r'
8457             Записывает в info->flags значение UFBXI_ARRAY_FLAG_RESULT
8458             Возвращает true
8460     Выходит из ближайшего цикла или switch — break;
8462   Ветка UFBXI_PARSE_POSE_NODE
8463     Если (name == ufbxi_Matrix)
8464       Записывает в info->type значение 'r'
8465       Возвращает true
8467     Выходит из ближайшего цикла или switch — break;
8469   Ветка UFBXI_PARSE_CHANNEL
8470     Если (name == ufbxi_Key)
8471       Записывает в info->type значение uc->opts.ignore_animation ? '-' : 'd'
8472       Возвращает true
8474     Выходит из ближайшего цикла или switch — break;
8476   Ветка UFBXI_PARSE_AUDIO
8477     Если (name == ufbxi_Content)
8478       Записывает в info->type значение uc->opts.ignore_embedded ? '-' : 'C'
8479       Возвращает true
8481     Выходит из ближайшего цикла или switch — break;
8483   Ветка default
8484     Если (name == ufbxi_BinaryData)
8485       Записывает в info->type значение uc->opts.ignore_embedded ? '-' : 'C'
8486       Возвращает true
8488     Выходит из ближайшего цикла или switch — break;
8492 Возвращает false
```

<a id="sym-416985"></a>

## ufbxi_is_raw_string

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8495 · function

```
ufbxi_noinline bool ufbxi_is_raw_string(ufbxi_context * uc,ufbxi_parse_state parent,const char * name,size_t index)
```

AST · строки 8495–8592

```
8497 Операция — (void)index
8499 Выбор ветви — switch (parent)
8501   Ветка UFBXI_PARSE_ROOT
8502     Если (name == ufbxi_Model)
8502       Возвращает true
8503     Если (!strcmp(name, "FileId"))
8503       Возвращает true
8504     Выходит из ближайшего цикла или switch — break;
8506   Ветка UFBXI_PARSE_FBX_HEADER_EXTENSION
8507     Если (name == ufbxi_SceneInfo)
8507       Возвращает true
8508     Выходит из ближайшего цикла или switch — break;
8510   Ветка UFBXI_PARSE_OBJECTS
8511     Возвращает true
8513   Ветка UFBXI_PARSE_CONNECTIONS
8514   Ветка UFBXI_PARSE_RELATIONS
8517     Возвращает uc->version < 7000
8519   Ветка UFBXI_PARSE_MODEL
8520     Если (name == ufbxi_NodeAttributeName)
8520       Возвращает true
8521     Если (name == ufbxi_Name)
8521       Возвращает true
8522     Выходит из ближайшего цикла или switch — break;
8524   Ветка UFBXI_PARSE_VIDEO
8525     Если (name == ufbxi_Content)
8525       Возвращает true
8526     Выходит из ближайшего цикла или switch — break;
8528   Ветка UFBXI_PARSE_TEXTURE
8529     Если (!strcmp(name, "TextureName"))
8529       Возвращает true
8530     Если (name == ufbxi_Media)
8530       Возвращает true
8531     Выходит из ближайшего цикла или switch — break;
8533   Ветка UFBXI_PARSE_GEOMETRY
8534     Если (name == ufbxi_NodeAttributeName)
8534       Возвращает true
8535     Если (name == ufbxi_Name)
8535       Возвращает true
8536     Выходит из ближайшего цикла или switch — break;
8538   Ветка UFBXI_PARSE_NODE_ATTRIBUTE
8539     Если (name == ufbxi_NodeAttributeName)
8539       Возвращает true
8540     Если (name == ufbxi_Name)
8540       Возвращает true
8541     Выходит из ближайшего цикла или switch — break;
8543   Ветка UFBXI_PARSE_POSE_NODE
8544     Если (name == ufbxi_Node)
8544       Возвращает true
8545     Выходит из ближайшего цикла или switch — break;
8547   Ветка UFBXI_PARSE_SELECTION_NODE
8548     Если (name == ufbxi_Node)
8548       Возвращает true
8549     Выходит из ближайшего цикла или switch — break;
8551   Ветка UFBXI_PARSE_UNKNOWN_OBJECT
8552     Если (name == ufbxi_NodeAttributeName)
8552       Возвращает true
8553     Если (name == ufbxi_Name)
8553       Возвращает true
8554     Выходит из ближайшего цикла или switch — break;
8556   Ветка UFBXI_PARSE_COLLECTION
8557     Если (!strcmp(name, "Member"))
8557       Возвращает true
8558     Выходит из ближайшего цикла или switch — break;
8560   Ветка UFBXI_PARSE_AUDIO
8561     Если (name == ufbxi_Content)
8561       Возвращает true
8562     Выходит из ближайшего цикла или switch — break;
8564   Ветка UFBXI_PARSE_LEGACY_MODEL
8565     Если (name == ufbxi_Material)
8565       Возвращает true
8566     Если (name == ufbxi_Link)
8566       Возвращает true
8567     Если (name == ufbxi_Name)
8567       Возвращает true
8568     Выходит из ближайшего цикла или switch — break;
8570   Ветка UFBXI_PARSE_LEGACY_SWITCHER
8571     Если (!strcmp(name, "CameraIndexName"))
8571       Возвращает true
8572     Выходит из ближайшего цикла или switch — break;
8574   Ветка UFBXI_PARSE_LEGACY_SCENE_PERSISTENCE
8575     Если (name == ufbxi_SceneInfo)
8575       Возвращает true
8576     Выходит из ближайшего цикла или switch — break;
8578   Ветка UFBXI_PARSE_REFERENCE
8579     Если (!strcmp(name, "Object"))
8579       Возвращает true
8580     Выходит из ближайшего цикла или switch — break;
8582   Ветка UFBXI_PARSE_TAKE
8583     Если (name == ufbxi_Model)
8583       Возвращает true
8584     Выходит из ближайшего цикла или switch — break;
8586   Ветка default
8587     Выходит из ближайшего цикла или switch — break;
8591 Возвращает false
```

<a id="sym-416986"></a>

## ufbxi_swap_endian

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8596 · function

```
ufbxi_nodiscard ufbxi_noinline char * ufbxi_swap_endian(ufbxi_context * uc,const void * src,size_t count,size_t elem_size)
```

AST с фрагментами · строки 8596–8632

```
8598 Вызывает ufbxi_dev_assert(elem_size > 1)
8599 Объявляет — size_t total_size = count * elem_size;
8600 Вызывает ufbxi_check_return(!ufbxi_does_overflow(total_size, count, elem_size), NULL)
8601 Если (uc->swap_arr_size < total_size)
8602   Вызывает ufbxi_check_return(ufbxi_grow_array(&uc->ator_tmp, &uc->swap_arr, &uc->swap_arr_size, total_size), NULL)
8604 Объявляет — char *dst = uc->swap_arr, *d = dst;
8606 Объявляет — const char *s = (const char*)src;
8607 Выбор ветви — switch (elem_size)
8608   Ветка 2
8609     Объявляет — ufbxi_nounroll for (size_t i = 0;
8609     Операция — i < count
8609     Фрагмент с неоднозначным синтаксисом — i++)
8610     Записывает в d[0] значение s[1]
8610     Записывает в d[1] значение s[0]
8611     Обновляет d операцией += с 2
8611     Обновляет s операцией += с 2
8613     Выходит из ближайшего цикла или switch — break;
8614   Ветка 4
8615     Объявляет — ufbxi_nounroll for (size_t i = 0;
8615     Операция — i < count
8615     Фрагмент с неоднозначным синтаксисом — i++)
8616     Записывает в d[0] значение s[3]
8616     Записывает в d[1] значение s[2]
8616     Записывает в d[2] значение s[1]
8616     Записывает в d[3] значение s[0]
8617     Обновляет d операцией += с 4
8617     Обновляет s операцией += с 4
8619     Выходит из ближайшего цикла или switch — break;
8620   Ветка 8
8621     Объявляет — ufbxi_nounroll for (size_t i = 0;
8621     Операция — i < count
8621     Фрагмент с неоднозначным синтаксисом — i++)
8622     Записывает в d[0] значение s[7]
8622     Записывает в d[1] значение s[6]
8622     Записывает в d[2] значение s[5]
8622     Записывает в d[3] значение s[4]
8623     Записывает в d[4] значение s[3]
8623     Записывает в d[5] значение s[2]
8623     Записывает в d[6] значение s[1]
8623     Записывает в d[7] значение s[0]
8624     Обновляет d операцией += с 8
8624     Обновляет s операцией += с 8
8626     Выходит из ближайшего цикла или switch — break;
8627   Ветка default
8628     Вызывает ufbxi_unreachable("Bad endian swap size")
8631 Возвращает dst
```

<a id="sym-416987"></a>

## ufbxi_swap_endian_array

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8635 · function

```
ufbxi_nodiscard ufbxi_noinline const char * ufbxi_swap_endian_array(ufbxi_context * uc,const void * src,size_t count,char type)
```

AST · строки 8635–8642

```
8637 Выбор ветви — switch (type)
8638   Ветка 'i'
8638   Ветка 'f'
8638     Возвращает ufbxi_swap_endian(uc, src, count, 4)
8639   Ветка 'l'
8639   Ветка 'd'
8639     Возвращает ufbxi_swap_endian(uc, src, count, 8)
8640   Ветка default
8640     Возвращает (const char*)src
```

<a id="sym-416988"></a>

## ufbxi_swap_endian_value

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8645 · function

```
ufbxi_nodiscard ufbxi_noinline const char * ufbxi_swap_endian_value(ufbxi_context * uc,const void * src,char type)
```

AST · строки 8645–8655

```
8647 Выбор ветви — switch (type)
8648   Ветка 'Y'
8648     Возвращает ufbxi_swap_endian(uc, src, 1, 2)
8649   Ветка 'I'
8649   Ветка 'F'
8649     Возвращает ufbxi_swap_endian(uc, src, 1, 4)
8650   Ветка 'L'
8650   Ветка 'D'
8650     Возвращает ufbxi_swap_endian(uc, src, 1, 8)
8651   Ветка 'S'
8651   Ветка 'R'
8651     Возвращает ufbxi_swap_endian(uc, src, 1, 4)
8652   Ветка 'i'
8652   Ветка 'l'
8652   Ветка 'f'
8652   Ветка 'd'
8652   Ветка 'b'
8652     Возвращает ufbxi_swap_endian(uc, src, 3, 4)
8653   Ветка default
8653     Возвращает (const char*)src
```

<a id="sym-416989"></a>

## ufbxi_binary_convert_array

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8659 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_binary_convert_array(ufbxi_context * maybe_uc,char src_type,char dst_type,const void * src,void * dst,size_t size)
```

AST с фрагментами · строки 8659–8751

```
8663 Если (src_type == dst_type)
8664   Вызывает ufbx_assert(maybe_uc && maybe_uc->file_big_endian != maybe_uc->local_big_endian)
8665   Записывает в src значение ufbxi_swap_endian_array(maybe_uc, src, size, src_type)
8666   Вызывает ufbxi_check_err(&maybe_uc->error, src)
8667   Вызывает memcpy(dst, src, size * ufbxi_array_type_size(dst_type))
8668   Возвращает 1
8671 Если (maybe_uc && maybe_uc->file_big_endian)
8672   Записывает в src значение ufbxi_swap_endian_array(maybe_uc, src, size, src_type)
8673   Вызывает ufbxi_check_err(&maybe_uc->error, src)
8676 Выбор ветви — switch (dst_type)
8679   Операция — #define ufbxi_convert_loop_fast(m_dst, m_cast, m_size, m_expr) do { \ const char *val = (const char*)src, *val_end = val + size*m_size; \ m_dst *d = (m_dst*)dst; \ while (val != val_end) { *d++ = m_cast(m_expr); val += m_size; } \ } while (0)
8685   Операция — #define ufbxi_convert_loop_slow(m_dst, m_cast, m_size, m_expr) do { \ const char *val = (const char*)src, *val_end = val + size*m_size; \ m_dst *d = (m_dst*)dst; \ ufbxi_nounroll while (val != val_end) { *d++ = m_cast(m_expr); val += m_size; } \ } while (0)
8691   Ветка 'c'
8692     Выбор ветви — switch (src_type)
8694       Ветка 'i'
8694         Операция — ufbxi_convert_loop_slow(uint8_t, (uint8_t), 4, (uint8_t)ufbxi_read_i32(val)
8694         Выходит из ближайшего цикла или switch — break;
8695       Ветка 'l'
8695         Операция — ufbxi_convert_loop_slow(uint8_t, (uint8_t), 8, (uint8_t)ufbxi_read_i64(val)
8695         Выходит из ближайшего цикла или switch — break;
8696       Ветка 'f'
8696         Операция — ufbxi_convert_loop_slow(uint8_t, (uint8_t), 4, (uint8_t)ufbxi_read_f32(val)
8696         Выходит из ближайшего цикла или switch — break;
8697       Ветка 'd'
8697         Операция — ufbxi_convert_loop_slow(uint8_t, (uint8_t), 8, (uint8_t)ufbxi_read_f64(val)
8697         Выходит из ближайшего цикла или switch — break;
8698       Ветка default
8698         Если (maybe_uc)
8698           Вызывает ufbxi_fail_err(&maybe_uc->error, "Bad array source type")
8698         Возвращает 0
8700     Выходит из ближайшего цикла или switch — break;
8702   Ветка 'i'
8703     Выбор ветви — switch (src_type)
8704       Ветка 'c'
8704         Операция — ufbxi_convert_loop_slow(int32_t, (int32_t), 1, *val
8704         Выходит из ближайшего цикла или switch — break;
8706       Ветка 'l'
8706         Операция — ufbxi_convert_loop_slow(int32_t, (int32_t), 8, ufbxi_read_i64(val)
8706         Выходит из ближайшего цикла или switch — break;
8707       Ветка 'f'
8707         Вызывает ufbxi_convert_loop_slow(int32_t, ufbxi_f64_to_i32, 4, ufbxi_read_f32(val))
8707         Выходит из ближайшего цикла или switch — break;
8708       Ветка 'd'
8708         Вызывает ufbxi_convert_loop_slow(int32_t, ufbxi_f64_to_i32, 8, ufbxi_read_f64(val))
8708         Выходит из ближайшего цикла или switch — break;
8709       Ветка default
8709         Если (maybe_uc)
8709           Вызывает ufbxi_fail_err(&maybe_uc->error, "Bad array source type")
8709         Возвращает 0
8711     Выходит из ближайшего цикла или switch — break;
8713   Ветка 'l'
8714     Выбор ветви — switch (src_type)
8715       Ветка 'c'
8715         Операция — ufbxi_convert_loop_slow(int64_t, (int64_t), 1, *val
8715         Выходит из ближайшего цикла или switch — break;
8716       Ветка 'i'
8716         Операция — ufbxi_convert_loop_slow(int64_t, (int64_t), 4, ufbxi_read_i32(val)
8716         Выходит из ближайшего цикла или switch — break;
8718       Ветка 'f'
8718         Вызывает ufbxi_convert_loop_slow(int64_t, ufbxi_f64_to_i64, 4, ufbxi_read_f32(val))
8718         Выходит из ближайшего цикла или switch — break;
8719       Ветка 'd'
8719         Вызывает ufbxi_convert_loop_slow(int64_t, ufbxi_f64_to_i64, 8, ufbxi_read_f64(val))
8719         Выходит из ближайшего цикла или switch — break;
8720       Ветка default
8720         Если (maybe_uc)
8720           Вызывает ufbxi_fail_err(&maybe_uc->error, "Bad array source type")
8720         Возвращает 0
8722     Выходит из ближайшего цикла или switch — break;
8724   Ветка 'f'
8725     Выбор ветви — switch (src_type)
8726       Ветка 'c'
8726         Операция — ufbxi_convert_loop_slow(float, (float), 1, *val
8726         Выходит из ближайшего цикла или switch — break;
8727       Ветка 'i'
8727         Операция — ufbxi_convert_loop_slow(float, (float), 4, ufbxi_read_i32(val)
8727         Выходит из ближайшего цикла или switch — break;
8728       Ветка 'l'
8728         Операция — ufbxi_convert_loop_slow(float, (float), 8, ufbxi_read_i64(val)
8728         Выходит из ближайшего цикла или switch — break;
8730       Ветка 'd'
8730         Операция — ufbxi_convert_loop_fast(float, (float), 8, ufbxi_read_f64(val)
8730         Выходит из ближайшего цикла или switch — break;
8731       Ветка default
8731         Если (maybe_uc)
8731           Вызывает ufbxi_fail_err(&maybe_uc->error, "Bad array source type")
8731         Возвращает 0
8733     Выходит из ближайшего цикла или switch — break;
8735   Ветка 'd'
8736     Выбор ветви — switch (src_type)
8737       Ветка 'c'
8737         Операция — ufbxi_convert_loop_slow(double, (double), 1, *val
8737         Выходит из ближайшего цикла или switch — break;
8738       Ветка 'i'
8738         Операция — ufbxi_convert_loop_slow(double, (double), 4, ufbxi_read_i32(val)
8738         Выходит из ближайшего цикла или switch — break;
8739       Ветка 'l'
8739         Операция — ufbxi_convert_loop_slow(double, (double), 8, ufbxi_read_i64(val)
8739         Выходит из ближайшего цикла или switch — break;
8740       Ветка 'f'
8740         Операция — ufbxi_convert_loop_fast(double, (double), 4, ufbxi_read_f32(val)
8740         Выходит из ближайшего цикла или switch — break;
8742       Ветка default
8742         Если (maybe_uc)
8742           Вызывает ufbxi_fail_err(&maybe_uc->error, "Bad array source type")
8742         Возвращает 0
8744     Выходит из ближайшего цикла или switch — break;
8746   Ветка default
8746     Возвращает 0
8750 Возвращает 1
```

<a id="sym-416990"></a>

## ufbxi_binary_parse_multivalue_array

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8754 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_binary_parse_multivalue_array(ufbxi_context * uc,char dst_type,void * dst,size_t size,ufbxi_buf * tmp_buf)
```

AST с фрагментами · строки 8754–8860

```
8756 Если (size == 0)
8756   Возвращает 1
8757 Объявляет — const char *val;
8758 Объявляет — size_t val_size;
8760 Объявляет — bool file_big_endian = uc->file_big_endian;
8762 Операция — #define ufbxi_convert_parse_fast(m_dst, m_type, m_expr) do { \ m_dst *d = (m_dst*)dst; \ for (; base < size; base++) { \ val = ufbxi_peek_bytes(uc, 13); \ ufbxi_check(val); \ if (*val != m_type) break; \ val++; \ *d++ = (m_dst)(m_expr); \ ufbxi_consume_bytes(uc, 1 + sizeof(m_dst)); \ } \ } while (0)
8775 Если (dst_type == 's' || dst_type == 'S' || dst_type == 'C')
8776   Объявляет — bool raw = dst_type == 's';
8777   Объявляет — ufbx_string *d = (ufbx_string*)dst;
8778   Цикл — for (size_t i = 0; i < size; i++)
8779     Записывает в val значение ufbxi_peek_bytes(uc, 13)
8780     Вызывает ufbxi_check(val)
8781     Объявляет — char type = *val++;
8782     Вызывает ufbxi_check(type == 'S' || type == 'R')
8783     Если (file_big_endian)
8784       Записывает в val значение ufbxi_swap_endian_value(uc, val, type)
8785       Вызывает ufbxi_check(val)
8787     Объявляет — size_t len = ufbxi_read_u32(val);
8788     Вызывает ufbxi_consume_bytes(uc, 5)
8789     Записывает в d->data значение ufbxi_read_bytes(uc, len)
8790     Записывает в d->length значение len
8791     Вызывает ufbxi_check(d->data)
8792     Если (dst_type == 'C')
8793       Объявляет — ufbxi_buf *buf = size == 1 || uc->opts.retain_dom ? &uc->result : tmp_buf;
8794       Записывает в d->data значение ufbxi_push_copy(buf, char, len, d->data)
8795       Вызывает ufbxi_check(d->data)
8796     Иначе
8797       Вызывает ufbxi_check(ufbxi_push_string_place_str(&uc->string_pool, d, raw))
8799     Операция — d++
8801   Возвращает 1
8805 Объявляет — size_t base = 0;
8806 Если (!file_big_endian)
8807   Выбор ветви — switch (dst_type)
8808     Ветка 'i'
8808       Вызывает ufbxi_convert_parse_fast(int32_t, 'I', ufbxi_read_i32(val))
8808       Выходит из ближайшего цикла или switch — break;
8809     Ветка 'l'
8809       Вызывает ufbxi_convert_parse_fast(int64_t, 'L', ufbxi_read_i64(val))
8809       Выходит из ближайшего цикла или switch — break;
8810     Ветка 'f'
8810       Вызывает ufbxi_convert_parse_fast(float, 'F', ufbxi_read_f32(val))
8810       Выходит из ближайшего цикла или switch — break;
8811     Ветка 'd'
8811       Вызывает ufbxi_convert_parse_fast(double, 'D', ufbxi_read_f64(val))
8811       Выходит из ближайшего цикла или switch — break;
8812     Ветка default
8812       Выходит из ближайшего цикла или switch — break;
8816   Если (base == size)
8816     Возвращает 1
8819 Выбор ветви — switch (dst_type)
8822   Операция — #define ufbxi_convert_parse(m_cast, m_size, m_expr) \ *d++ = m_cast(m_expr); val_size = m_size + 1; \
8825   Операция — #define ufbxi_convert_parse_switch(m_dst, m_cast_int, m_cast_float) do { \ m_dst *d = (m_dst*)dst + base; \ for (size_t i = base; i < size; i++) { \ val = ufbxi_peek_bytes(uc, 13); \ ufbxi_check(val); \ char type = *val++; \ if (file_big_endian) { \ val = ufbxi_swap_endian_value(uc, val, type); \ ufbxi_check(val); \ } \ switch (type) { \ case 'C': \ case 'B': ufbxi_convert_parse(m_cast_int, 1, *val); break; \ case 'Y': ufbxi_convert_parse(m_cast_int, 2, ufbxi_read_i16(val)); break; \ case 'I': ufbxi_convert_parse(m_cast_int, 4, ufbxi_read_i32(val)); break; \ case 'L': ufbxi_convert_parse(m_cast_int, 8, ufbxi_read_i64(val)); break; \ case 'F': ufbxi_convert_parse(m_cast_float, 4, ufbxi_read_f32(val)); break; \ case 'D': ufbxi_convert_parse(m_cast_float, 8, ufbxi_read_f64(val)); break; \ default: ufbxi_fail("Bad multivalue array type"); \ } \ ufbxi_consume_bytes(uc, val_size); \ } \ } while (0)
8849   Ветка 'c'
8849     Операция — ufbxi_convert_parse_switch
8849     Выходит из ближайшего цикла или switch — break;
8850   Ветка 'i'
8850     Операция — ufbxi_convert_parse_switch(int32_t, (int32_t), ufbxi_f64_to_i32
8850     Выходит из ближайшего цикла или switch — break;
8851   Ветка 'l'
8851     Операция — ufbxi_convert_parse_switch(int64_t, (int64_t), ufbxi_f64_to_i64
8851     Выходит из ближайшего цикла или switch — break;
8852   Ветка 'f'
8852     Операция — ufbxi_convert_parse_switch
8852     Выходит из ближайшего цикла или switch — break;
8853   Ветка 'd'
8853     Операция — ufbxi_convert_parse_switch
8853     Выходит из ближайшего цикла или switch — break;
8855   Ветка default
8855     Возвращает 0
8859 Возвращает 1
```

<a id="sym-416991"></a>

## ufbxi_push_array_data

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8862 · function

```
ufbxi_nodiscard ufbxi_noinline void * ufbxi_push_array_data(ufbxi_context * uc,const ufbxi_array_info * info,size_t size,ufbxi_buf * tmp_buf)
```

AST · строки 8862–8882

```
8864 Объявляет — size_t elem_size = ufbxi_array_type_size(info->type);
8865 Объявляет — uint32_t flags = info->flags;
8866 Если (flags & UFBXI_ARRAY_FLAG_PAD_BEGIN)
8866   Обновляет size операцией += с 4
8870 Объявляет — ufbxi_buf *arr_buf = tmp_buf;
8871 Если (flags & UFBXI_ARRAY_FLAG_RESULT)
8871   Записывает в arr_buf значение &uc->result
8872 Иначе
8872   Если (flags & UFBXI_ARRAY_FLAG_TMP_BUF)
8872     Записывает в arr_buf значение &uc->tmp
8873 Объявляет — char *data = (char*)ufbxi_push_size(arr_buf, elem_size, size);
8874 Вызывает ufbxi_check_return(data, NULL)
8876 Если (flags & UFBXI_ARRAY_FLAG_PAD_BEGIN)
8877   Вызывает memset(data, 0, elem_size * 4)
8878   Обновляет data операцией += с elem_size * 4
8881 Возвращает data
```

<a id="sym-416992"></a>

## ufbxi_postprocess_bool_array

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8884 · function

```
ufbxi_noinline void ufbxi_postprocess_bool_array(char * data,size_t size)
```

Текст тела в диапазоне Ctags · строки 8884–8889

```
8886 Строка реализации — ufbxi_for(char, b, (char*)data, size) {
8887 Строка реализации — *b = (char)(*b != 0);
```

<a id="sym-416993"></a>

## ufbxi_deflate_task_fn

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8904 · function

```
bool ufbxi_deflate_task_fn(ufbxi_task * task)
```

AST · строки 8904–8948

```
8906 Объявляет — ufbxi_deflate_task *t = (ufbxi_deflate_task*)task->data;
8908 Объявляет — ufbx_inflate_input input;
8909 Записывает в input.total_size значение t->encoded_size
8910 Записывает в input.data значение t->encoded_data
8911 Записывает в input.data_size значение t->encoded_size
8912 Записывает в input.no_header значение false
8913 Записывает в input.no_checksum значение false
8914 Записывает в input.internal_fast_bits значение 0
8915 Записывает в input.progress_cb.fn значение NULL
8916 Записывает в input.progress_cb.user значение NULL
8917 Записывает в input.progress_size_before значение 0
8918 Записывает в input.progress_size_after значение 0
8919 Записывает в input.progress_interval_hint значение 0
8920 Записывает в input.buffer значение NULL
8921 Записывает в input.buffer_size значение 0
8922 Записывает в input.read_fn значение NULL
8923 Записывает в input.read_user значение NULL
8925 Объявляет — size_t decoded_data_size = t->src_elem_size * t->array_size;
8926 Объявляет — ptrdiff_t res = ufbx_inflate(t->decoded_data, decoded_data_size, &input, t->inflate_retain);
8927 Если (res == -28)
8928   Записывает в task->error значение "Cancelled"
8929   Возвращает false
8930 Иначе
8930   Если (res != (ptrdiff_t)decoded_data_size)
8931     Записывает в task->error значение "Bad DEFLATE data"
8932     Возвращает false
8935 Если (t->decoded_data != t->dst_data)
8936   Объявляет — int ok = ufbxi_binary_convert_array(NULL, t->src_type, t->dst_type, t->decoded_data, t->dst_data, t->array_size);
8937   Если (!ok)
8938     Записывает в task->error значение "Failed to convert array"
8939     Возвращает false
8943 Если (t->arr_type == 'b')
8944   Вызывает ufbxi_postprocess_bool_array((char*)t->dst_data, t->array_size)
8947 Возвращает true
```

<a id="sym-416994"></a>

## ufbxi_binary_parse_node

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 8951 · function

```
ufbxi_nodiscard ufbxi_noinline int ufbxi_binary_parse_node(ufbxi_context * uc,uint32_t depth,ufbxi_parse_state parent_state,bool * p_end,ufbxi_buf * tmp_buf,bool recursive)
```

Границы Ctags с фрагментами · строки 8951–9385

```
8957 Вызывает ufbxi_check(depth < UFBXI_MAX_NODE_DEPTH)
8961 Объявляет — uint64_t end_offset, num_values64, values_len;
8962 Объявляет — uint8_t name_len;
8963 Объявляет — size_t header_size = (uc->version >= 7500) ? 25 : 13;
8964 Объявляет — const char *header = ufbxi_read_bytes(uc, header_size), *header_words = header;
8965 Вызывает ufbxi_check(header)
8966 Если (uc->version >= 7500)
8967   Если (uc->file_big_endian)
8968     Записывает в header_words значение ufbxi_swap_endian(uc, header_words, 3, 8)
8969     Вызывает ufbxi_check(header_words)
8971   Записывает в end_offset значение ufbxi_read_u64(header_words + 0)
8972   Записывает в num_values64 значение ufbxi_read_u64(header_words + 8)
8973   Записывает в values_len значение ufbxi_read_u64(header_words + 16)
8974   Записывает в name_len значение ufbxi_read_u8(header + 24)
8975 Иначе
8976   Если (uc->file_big_endian)
8977     Записывает в header_words значение ufbxi_swap_endian(uc, header_words, 3, 4)
8978     Вызывает ufbxi_check(header_words)
8980   Записывает в end_offset значение ufbxi_read_u32(header_words + 0)
8981   Записывает в num_values64 значение ufbxi_read_u32(header_words + 4)
8982   Записывает в values_len значение ufbxi_read_u32(header_words + 8)
8983   Записывает в name_len значение ufbxi_read_u8(header + 12)
8986 Вызывает ufbxi_check(num_values64 <= UINT32_MAX)
8987 Объявляет — uint32_t num_values = (uint32_t)num_values64;
8991 Если (end_offset == 0 && name_len == 0)
8992   Записывает в *p_end значение true
8993   Возвращает 1
8997 Если (end_offset > uc->progress_bytes_total)
8998   Записывает в uc->progress_bytes_total значение end_offset
9003 Объявляет — ufbxi_node *node = ufbxi_push_zero(&uc->tmp_stack, ufbxi_node, 1);
9004 Вызывает ufbxi_check(node)
9007 Объявляет — const char *name = ufbxi_read_bytes(uc, name_len);
9008 Вызывает ufbxi_check(name)
9009 Записывает в name значение ufbxi_push_string(&uc->string_pool, name, name_len, NULL, true)
9010 Вызывает ufbxi_check(name)
9011 Записывает в node->name_len значение name_len
9012 Записывает в node->name значение name
9014 Объявляет — uint64_t values_end_offset = ufbxi_get_read_offset(uc) + values_len;
9018 Объявляет — ufbxi_array_info arr_info;
9019 Если (ufbxi_is_array_node(uc, parent_state, name, &arr_info))
9025   Объявляет — char dst_type = ufbxi_normalize_array_type(arr_info.type, 'c');
9027   Объявляет — ufbxi_value_array *arr = ufbxi_push(tmp_buf, ufbxi_value_array, 1);
9028   Вызывает ufbxi_check(arr)
9030   Записывает в node->value_type_mask значение UFBXI_VALUE_ARRAY
9031   Записывает в node->array значение arr
9032   Записывает в arr->type значение ufbxi_normalize_array_type(arr_info.type, 'b')
9036   Объявляет — const char *data = ufbxi_peek_bytes(uc, 13);
9037   Вызывает ufbxi_check(data)
9042   Объявляет — char c = data[0];
9046   Если (num_values == 0)
9046     Записывает в c значение '0'
9047   Если (dst_type == '-')
9047     Записывает в c значение '-'
9049   Объявляет — bool deferred = false;
9051   Если (c=='c' || c=='b' || c=='i' || c=='l' || c =='f' || c=='d')
9053     Объявляет — const char *arr_words = data + 1;
9054     Если (uc->file_big_endian)
9055       Записывает в arr_words значение ufbxi_swap_endian(uc, arr_words, 3, 4)
9056       Вызывает ufbxi_check(arr_words)
9060     Объявляет — char src_type = data[0];
9061     Объявляет — uint32_t size = ufbxi_read_u32(arr_words + 0);
9062     Объявляет — uint32_t encoding = ufbxi_read_u32(arr_words + 4);
9063     Объявляет — uint32_t encoded_size = ufbxi_read_u32(arr_words + 8);
9064     Вызывает ufbxi_consume_bytes(uc, 13)
9068     Если (src_type != 'r')
9068       Записывает в src_type значение ufbxi_normalize_array_type(src_type, 'c')
9069     Объявляет — size_t src_elem_size = ufbxi_array_type_size(src_type);
9070     Объявляет — size_t decoded_data_size = src_elem_size * size;
9073     Объявляет — char *arr_data = (char*)ufbxi_push_array_data(uc, &arr_info, size, tmp_buf);
9074     Вызывает ufbxi_check(arr_data)
9076     Объявляет — uint64_t arr_begin = ufbxi_get_read_offset(uc);
9077     Вызывает ufbxi_check(UINT64_MAX - encoded_size > arr_begin)
9078     Объявляет — uint64_t arr_end = arr_begin + encoded_size;
9079     Если (arr_end > uc->progress_bytes_total)
9080       Записывает в uc->progress_bytes_total значение arr_end
9084     Если (uc->parse_threaded && encoding == 1 && encoded_size >= UFBXI_MIN_THREADED_DEFLATE_BYTES && !uc->file_big_endian && !uc->local_big_endian)
9085       Объявляет — ufbxi_task *task = ufbxi_thread_pool_create_task(&uc->thread_pool, &ufbxi_deflate_task_fn);
9086       Если (task)
9087         Объявляет — ufbxi_deflate_task *t = ufbxi_push_zero(tmp_buf, ufbxi_deflate_task, 1);
9088         Вызывает ufbxi_check(t)
9090         Вызывает ufbxi_inflate_init_retain(uc->inflate_retain)
9092         Записывает в t->src_elem_size значение src_elem_size
9093         Записывает в t->encoded_size значение encoded_size
9094         Записывает в t->array_size значение size
9095         Записывает в t->src_type значение src_type
9096         Записывает в t->dst_type значение dst_type
9097         Записывает в t->arr_type значение arr->type
9098         Записывает в t->dst_data значение arr_data
9099         Записывает в t->inflate_retain значение uc->inflate_retain
9101         Если (!uc->read_fn)
9103           Записывает в t->encoded_data значение uc->data
9104         Иначе
9105           Объявляет — void *encoded_data = ufbxi_push(tmp_buf, char, encoded_size);
9106           Вызывает ufbxi_check(encoded_data)
9107           Вызывает ufbxi_check(ufbxi_read_to(uc, encoded_data, encoded_size))
9108           Записывает в t->encoded_data значение encoded_data
9111         Если (src_type != dst_type)
9112           Записывает в t->decoded_data значение ufbxi_push_size(tmp_buf, src_elem_size, size)
9113           Вызывает ufbxi_check(t->decoded_data)
9114         Иначе
9115           Записывает в t->decoded_data значение arr_data
9118         Записывает в task->data значение t
9119         Вызывает ufbxi_thread_pool_run_task(&uc->thread_pool, task)
9120         Записывает в deferred значение true
9127     Объявляет — void *decoded_data = arr_data;
9128     Если (!deferred && (src_type != dst_type || uc->local_big_endian != uc->file_big_endian))
9129       Вызывает ufbxi_check(ufbxi_grow_array(&uc->ator_tmp, &uc->tmp_arr, &uc->tmp_arr_size, decoded_data_size))
9130       Записывает в decoded_data значение uc->tmp_arr
9133     Если (deferred)
9135     Иначе
9135       Если (encoding == 0)
9137         Вызывает ufbxi_check(encoded_size == decoded_data_size)
9142         Если (uc->yield_size + uc->data_size >= encoded_size && decoded_data != arr_data)
9144           Если (encoded_size > uc->yield_size)
9145             Обновляет uc->data_size операцией += с uc->yield_size
9146             Записывает в uc->yield_size значение encoded_size
9147             Обновляет uc->data_size операцией -= с uc->yield_size
9150           Записывает в decoded_data значение (void*)uc->data
9151           Вызывает ufbxi_consume_bytes(uc, encoded_size)
9152         Иначе
9153           Вызывает ufbxi_check(ufbxi_read_to(uc, decoded_data, encoded_size))
9155       Иначе
9155         Если (encoding == 1)
9158           Вызывает ufbxi_pause_progress(uc)
9161           Объявляет — ufbx_inflate_input input;
9162           Записывает в input.total_size значение encoded_size
9163           Записывает в input.data значение uc->data
9164           Записывает в input.data_size значение uc->data_size
9165           Записывает в input.no_header значение false
9166           Записывает в input.no_checksum значение false
9167           Записывает в input.internal_fast_bits значение 0
9169           Если (uc->opts.progress_cb.fn)
9170             Записывает в input.progress_cb значение uc->opts.progress_cb
9171             Записывает в input.progress_size_before значение arr_begin
9172             Записывает в input.progress_size_after значение uc->progress_bytes_total - arr_end
9173             Записывает в input.progress_interval_hint значение uc->progress_interval
9174           Иначе
9175             Записывает в input.progress_cb.fn значение NULL
9176             Записывает в input.progress_cb.user значение NULL
9177             Записывает в input.progress_size_before значение 0
9178             Записывает в input.progress_size_after значение 0
9179             Записывает в input.progress_interval_hint значение 0
9190           Если (encoded_size > input.data_size)
9191             Записывает в input.buffer значение uc->read_buffer
9192             Записывает в input.buffer_size значение uc->read_buffer_size
9193             Записывает в input.read_fn значение uc->read_fn
9194             Записывает в input.read_user значение uc->read_user
9195             Обновляет uc->data_offset операцией += с encoded_size - input.data_size
9196             Обновляет uc->data операцией += с input.data_size
9197             Записывает в uc->data_size значение 0
9198           Иначе
9199             Записывает в input.buffer значение NULL
9200             Записывает в input.buffer_size значение 0
9201             Записывает в input.read_fn значение NULL
9202             Записывает в input.read_user значение NULL
9203             Обновляет uc->data операцией += с encoded_size
9204             Обновляет uc->data_size операцией -= с encoded_size
9205             Вызывает ufbxi_check(ufbxi_resume_progress(uc))
9208           Объявляет — ptrdiff_t res = ufbx_inflate(decoded_data, decoded_data_size, &input, uc->inflate_retain);
9209           Вызывает ufbxi_check_msg(res != -28, "Cancelled")
9210           Вызывает ufbxi_check_msg(res == (ptrdiff_t)decoded_data_size, "Bad DEFLATE data")
9212         Иначе
9213           Вызывает ufbxi_fail("Bad array encoding")
9217     Если (!deferred && decoded_data != arr_data)
9218       Вызывает ufbxi_check(ufbxi_binary_convert_array(uc, src_type, dst_type, decoded_data, arr_data, size))
9221     Записывает в arr->data значение arr_data
9222     Записывает в arr->size значение size
9224   Иначе
9224     Если (c == '0' || c == '-')
9226       Записывает в arr->type значение c == '-' ? '-' : dst_type
9227       Записывает в arr->data значение (char*)ufbxi_zero_size_buffer + 32
9228       Записывает в arr->size значение 0
9229     Иначе
9231       Объявляет — char *arr_data = (char*)ufbxi_push_array_data(uc, &arr_info, num_values, tmp_buf);
9232       Вызывает ufbxi_check(arr_data)
9233       Вызывает ufbxi_check(ufbxi_binary_parse_multivalue_array(uc, dst_type, arr_data, num_values, tmp_buf))
9234       Записывает в arr->data значение arr_data
9235       Записывает в arr->size значение num_values
9239   Если (!deferred && arr_info.type == 'b')
9240     Вызывает ufbxi_postprocess_bool_array((char*)arr->data, arr->size)
9243 Иначе
9245   Записывает в num_values значение ufbxi_min32(num_values, UFBXI_MAX_NON_ARRAY_VALUES)
9246   Объявляет — ufbxi_value *vals = ufbxi_push(tmp_buf, ufbxi_value, num_values);
9247   Вызывает ufbxi_check(vals)
9248   Записывает в node->vals значение vals
9250   Объявляет — uint32_t type_mask = 0;
9251   Цикл — for (size_t i = 0; i < (size_t)num_values; i++)
9254     Объявляет — const char *data = ufbxi_peek_bytes(uc, 13);
9255     Вызывает ufbxi_check(data)
9257     Объявляет — const char *value = data + 1;
9259     Объявляет — char type = data[0];
9260     Если (uc->file_big_endian)
9261       Записывает в value значение ufbxi_swap_endian_value(uc, value, type)
9262       Вызывает ufbxi_check(value)
9265     Выбор ветви — switch (type)
9267       Ветка 'C'
9267       Ветка 'B'
9267       Ветка 'Z'
9268         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_NUMBER << (i*2)
9269         Записывает в vals[i].f значение (double)(vals[i].i = (int64_t)(uint8_t)value[0])
9270         Вызывает ufbxi_consume_bytes(uc, 2)
9271         Выходит из ближайшего цикла или switch — break;
9273       Ветка 'Y'
9274         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_NUMBER << (i*2)
9275         Записывает в vals[i].f значение (double)(vals[i].i = ufbxi_read_i16(value))
9276         Вызывает ufbxi_consume_bytes(uc, 3)
9277         Выходит из ближайшего цикла или switch — break;
9279       Ветка 'I'
9280         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_NUMBER << (i*2)
9281         Записывает в vals[i].f значение (double)(vals[i].i = ufbxi_read_i32(value))
9282         Вызывает ufbxi_consume_bytes(uc, 5)
9283         Выходит из ближайшего цикла или switch — break;
9285       Ветка 'L'
9286         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_NUMBER << (i*2)
9287         Записывает в vals[i].f значение (double)(vals[i].i = ufbxi_read_i64(value))
9288         Вызывает ufbxi_consume_bytes(uc, 9)
9289         Выходит из ближайшего цикла или switch — break;
9291       Ветка 'F'
9292         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_NUMBER << (i*2)
9293         Записывает в vals[i].i значение ufbxi_f64_to_i64(vals[i].f = ufbxi_read_f32(value))
9294         Вызывает ufbxi_consume_bytes(uc, 5)
9295         Выходит из ближайшего цикла или switch — break;
9297       Ветка 'D'
9298         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_NUMBER << (i*2)
9299         Записывает в vals[i].i значение ufbxi_f64_to_i64(vals[i].f = ufbxi_read_f64(value))
9300         Вызывает ufbxi_consume_bytes(uc, 9)
9301         Выходит из ближайшего цикла или switch — break;
9303       Ветка 'S'
9303       Ветка 'R'
9305         Объявляет — uint32_t length = ufbxi_read_u32(value);
9306         Вызывает ufbxi_consume_bytes(uc, 5)
9307         Объявляет — const char *str = ufbxi_read_bytes(uc, length);
9308         Вызывает ufbxi_check(str)
9310         Если (length == 0)
9311           Записывает в vals[i].s.raw_data значение ufbxi_empty_char
9312           Записывает в vals[i].s.raw_length значение 0
9313           Записывает в vals[i].s.utf8_length значение 0
9314         Иначе
9315           Объявляет — bool non_ascii = false;
9316           Объявляет — uint32_t hash = ufbxi_hash_string_check_ascii(str, length, &non_ascii);
9317           Объявляет — bool raw = !non_ascii || ufbxi_is_raw_string(uc, parent_state, name, i);
9318           Вызывает ufbxi_check(ufbxi_push_sanitized_string(&uc->string_pool, &vals[i].s, str, length, hash, raw))
9321           Если (non_ascii && raw)
9321             Записывает в vals[i].s.utf8_length значение UINT32_MAX
9324         Обновляет type_mask операцией |= с (uint32_t)UFBXI_VALUE_STRING << (i*2)
9326         Выходит из ближайшего цикла или switch — break;
9329       Ветка 'c'
9329       Ветка 'b'
9329       Ветка 'i'
9329       Ветка 'l'
9329       Ветка 'f'
9329       Ветка 'd'
9331         Объявляет — uint32_t encoded_size = ufbxi_read_u32(value + 8);
9332         Вызывает ufbxi_consume_bytes(uc, 13)
9333         Вызывает ufbxi_check(ufbxi_skip_bytes(uc, encoded_size))
9335         Выходит из ближайшего цикла или switch — break;
9337       Ветка default
9338         Вызывает ufbxi_fail("Bad value type")
9343   Записывает в node->value_type_mask значение (uint16_t)type_mask
9348 Объявляет — uint64_t offset = ufbxi_get_read_offset(uc);
9349 Вызывает ufbxi_check(offset <= values_end_offset)
9350 Если (offset < values_end_offset)
9351   Вызывает ufbxi_check(ufbxi_skip_bytes(uc, values_end_offset - offset))
9354 Если (recursive)
9357   Объявляет — ufbxi_parse_state parse_state = ufbxi_update_parse_state(parent_state, node->name);
9358   Объявляет — uint32_t num_children = 0;
9359   Цикл — for (;;)
9361     Объявляет — uint64_t current_offset = ufbxi_get_read_offset(uc);
9362     Если (current_offset >= end_offset)
9363       Вызывает ufbxi_check(current_offset == end_offset || end_offset == 0)
9364       Выходит из ближайшего цикла или switch — break;
9367     Объявляет — bool end = false;
9368     Вызывает ufbxi_check(ufbxi_binary_parse_node(uc, depth + 1, parse_state, &end, tmp_buf, true))
9369     Если (end)
9369       Выходит из ближайшего цикла или switch — break;
9370     Операция — num_children++
9374   Записывает в node->num_children значение num_children
9375   Если (num_children > 0)
9376     Записывает в node->children значение ufbxi_push_pop(tmp_buf, &uc->tmp_stack, ufbxi_node, num_children)
9377     Вызывает ufbxi_check(node->children)
9379 Иначе
9380   Объявляет — uint64_t current_offset = ufbxi_get_read_offset(uc);
9381   Записывает в uc->has_next_child значение (current_offset < end_offset)
9384 Возвращает 1
```

<a id="sym-416995"></a>

## ufbxi_ascii_refill

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 9400 · function

```
ufbxi_noinline char ufbxi_ascii_refill(ufbxi_context * uc)
```

AST с фрагментами · строки 9400–9443

```
9402 Объявляет — ufbxi_ascii *ua = &uc->ascii;
9403 Обновляет uc->data_offset операцией += с ufbxi_to_size(ua->src - uc->data_begin)
9404 Если (uc->read_fn)
9405   Объявляет — char *dst_buffer = NULL;
9406   Объявляет — size_t dst_size = 0;
9408   Если (ua->retain_buf != NULL)
9409     Записывает в dst_size значение uc->opts.read_buffer_size
9410     Записывает в dst_buffer значение ufbxi_push(ua->retain_buf, char, dst_size)
9411     Вызывает ufbxi_check_return(dst_buffer, '\0')
9412     Записывает в ua->src_is_retained значение true
9413     Записывает в ua->src_buf значение ua->retain_buf
9414   Иначе
9416     Если (uc->read_buffer_size < uc->opts.read_buffer_size)
9417       Объявляет — size_t new_size = uc->opts.read_buffer_size;
9418       Вызывает ufbxi_check_return(ufbxi_grow_array(&uc->ator_tmp, &uc->read_buffer, &uc->read_buffer_size, new_size), '\0')
9420     Записывает в dst_buffer значение uc->read_buffer
9421     Записывает в dst_size значение uc->read_buffer_size
9422     Записывает в ua->src_is_retained значение false
9423     Записывает в ua->src_buf значение NULL
9428   Объявляет — size_t num_read = uc->read_fn(uc->read_user, dst_buffer, dst_size);
9429   Вызывает ufbxi_check_return_msg(num_read != SIZE_MAX, '\0', "IO error")
9430   Вызывает ufbxi_check_return(num_read <= dst_size, '\0')
9431   Если (num_read == 0)
9431     Возвращает '\0'
9433   Записывает в uc->data значение uc->data_begin = ua->src = dst_buffer
9434   Записывает в ua->src_end значение dst_buffer + num_read
9435   Возвращает *ua->src
9436 Иначе
9439   Записывает в uc->data значение uc->data_begin = ua->src = ""
9440   Записывает в ua->src_end значение ua->src + 1
9441   Возвращает '\0'
```

<a id="sym-416996"></a>

## ufbxi_ascii_yield

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 9445 · function

```
ufbxi_noinline char ufbxi_ascii_yield(ufbxi_context * uc)
```

AST · строки 9445–9466

```
9447 Объявляет — ufbxi_ascii *ua = &uc->ascii;
9449 Объявляет — char ret;
9450 Если (ua->src == ua->src_end)
9451   Записывает в ret значение ufbxi_ascii_refill(uc)
9452 Иначе
9453   Записывает в ret значение *ua->src
9456 Если (ufbxi_to_size(ua->src_end - ua->src) < uc->progress_interval)
9457   Записывает в ua->src_yield значение ua->src_end
9458 Иначе
9459   Записывает в ua->src_yield значение ua->src + uc->progress_interval
9463 Записывает в uc->data значение ua->src
9464 Вызывает ufbxi_check_return(ufbxi_report_progress(uc), '\0')
9465 Возвращает ret
```

<a id="sym-416997"></a>

## ufbxi_ascii_peek

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 9468 · function

```
ufbxi_forceinline char ufbxi_ascii_peek(ufbxi_context * uc)
```

AST · строки 9468–9473

```
9470 Объявляет — ufbxi_ascii *ua = &uc->ascii;
9471 Если (ua->src == ua->src_yield)
9471   Возвращает ufbxi_ascii_yield(uc)
9472 Возвращает *ua->src
```

<a id="sym-416998"></a>

## ufbxi_ascii_next

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 9475 · function

```
ufbxi_forceinline char ufbxi_ascii_next(ufbxi_context * uc)
```

AST · строки 9475–9482

```
9477 Объявляет — ufbxi_ascii *ua = &uc->ascii;
9478 Если (ua->src == ua->src_yield)
9478   Возвращает ufbxi_ascii_yield(uc)
9479 Операция — ua->src++
9480 Если (ua->src == ua->src_yield)
9480   Возвращает ufbxi_ascii_yield(uc)
9481 Возвращает *ua->src
```

<a id="sym-416999"></a>

## ufbxi_ascii_parse_version

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 9484 · function

```
ufbxi_noinline uint32_t ufbxi_ascii_parse_version(ufbxi_context * uc)
```

AST · строки 9484–9521

```
9486 Объявляет — uint8_t digits[3];
9487 Объявляет — uint32_t num_digits = 0;
9489 Объявляет — char c = ufbxi_ascii_next(uc);
9491 Объявляет — const char fmt[] = " FBX ?.?.?";
9492 Объявляет — uint32_t ix = 0;
9493 Цикл с условием — while (num_digits < 3)
9494   Объявляет — char ref = fmt[ix++];
9495   Выбор ветви — switch (ref)
9498     Ветка '?'
9499       Если (c < '0' || c > '9')
9499         Возвращает 0
9500       Записывает в digits[num_digits++] значение (uint8_t)(c - '0')
9501       Записывает в c значение ufbxi_ascii_next(uc)
9502       Выходит из ближайшего цикла или switch — break;
9505     Ветка ' '
9506       Цикл с условием — while (c == ' ' || c == '\t')
9507         Записывает в c значение ufbxi_ascii_next(uc)
9509       Выходит из ближайшего цикла или switch — break;
9512     Ветка default
9513       Если (c != ref)
9513         Возвращает 0
9514       Записывает в c значение ufbxi_ascii_next(uc)
9515       Выходит из ближайшего цикла или switch — break;
9519 Если (num_digits != 3)
9519   Возвращает 0
9520 Возвращает 1000u*(uint32_t)digits[0] + 100u*(uint32_t)digits[1] + 10u*(uint32_t)digits[2]
```

<a id="sym-417000"></a>

## ufbxi_is_space

Plugins/Interchange/Runtime/Source/Parsers/ThirdParty/uFBX/0.18.2/ufbx.c, строка 9533 · function

```
ufbxi_forceinline bool ufbxi_is_space(char c)
```

AST · строки 9533–9537

```
9535 Объявляет — uint32_t v = (uint32_t)(uint8_t)c - 1;
9536 Возвращает v < 32 && ((ufbxi_space_mask >> v) & 0x1) != 0
```

