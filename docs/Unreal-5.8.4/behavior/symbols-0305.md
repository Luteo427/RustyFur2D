# Записи 304001–305000

[По модулям](README.md) · [Предыдущий том](symbols-0304.md) · [Следующий том](symbols-0306.md)

<a id="sym-304001"></a>

## UE::PSDUIMaterialDesignerBridge::Private::MaterialDesignerCropFunction

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 64 · function

```
UMaterialFunctionInterface * UE::PSDUIMaterialDesignerBridge::Private::MaterialDesignerCropFunction()
```

AST · строки 64–68

```
66 Объявляет — const TSoftObjectPtr<UMaterialFunctionInterface> MaterialFunctionPtr = TSoftObjectPtr<UMaterialFunctionInterface>(FSoftObjectPath(MaterialDesignerCropFunctionPath));
67 Возвращает MaterialFunctionPtr.LoadSynchronous()
```

<a id="sym-304002"></a>

## UPSDImporterMDMaterialFactory::CanCreateMaterial

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 71 · function

```
bool UPSDImporterMDMaterialFactory::CanCreateMaterial(const UPSDDocument * InDocument) const
```

AST · строки 71–79

```
73 Если (!InDocument)
75   Возвращает false
78 Возвращает InDocument->GetTextureCount() <= UE::PSDImporter::MaxSamplerCount
```

<a id="sym-304003"></a>

## UPSDImporterMDMaterialFactory::CreateMaterial

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 81 · function

```
UDynamicMaterialInstance * UPSDImporterMDMaterialFactory::CreateMaterial(UPSDDocument * InDocument) const
```

AST · строки 81–122

```
83 Если (!InDocument)
85   Возвращает nullptr
88 Объявляет — FScopedSlowTask SlowTask(2.f, LOCTEXT("CreatingPSDMaterialDesignerMaterial", "Creating PSD Material Designer Material..."));
89 Вызывает SlowTask.MakeDialog()
90 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("CreatingMaterial", "Creating Material..."))
92 Объявляет — UDynamicMaterialInstance* MaterialInstance = CreateMaterialAsset(*InDocument);
94 Если (!MaterialInstance)
96   Возвращает nullptr
99 Объявляет — UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(MaterialInstance->GetMaterialModelBase());
101 Если (!MaterialModel)
103   Возвращает nullptr
106 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
108 Если (!EditorOnlyData)
110   Возвращает nullptr
113 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("CreatingLayers", "Creating Layers..."))
115 Вызывает EditorOnlyData->SetDomain(EMaterialDomain::MD_Surface)
116 Вызывает EditorOnlyData->SetBlendMode(EBlendMode::BLEND_Translucent)
117 Вызывает EditorOnlyData->SetShadingModel(EDMMaterialShadingModel::Unlit)
119 Вызывает CreateLayers(*EditorOnlyData, *InDocument)
121 Возвращает MaterialInstance
```

<a id="sym-304004"></a>

## UPSDImporterMDMaterialFactory::CreateMaterialAsset

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 124 · function

```
UDynamicMaterialInstance * UPSDImporterMDMaterialFactory::CreateMaterialAsset(UPSDDocument & InDocument) const
```

AST · строки 124–148

```
126 Объявляет — const FString BasePath = FPaths::GetPath(InDocument.GetPackage()->GetPathName());
127 Объявляет — FString AssetName = InDocument.GetName();
129 Если (AssetName.StartsWith(TEXT("PSD_")))
131   Записывает в AssetName значение TEXT("MD_") + AssetName.RightChop(4)
133 Иначе
135   Записывает в AssetName значение TEXT("MD_") + AssetName
138 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
139 Объявляет — FString PackageName;
140 Вызывает AssetTools.CreateUniqueAssetName(BasePath / AssetName, TEXT(""), PackageName, AssetName)
142 Возвращает Cast<UDynamicMaterialInstance>(AssetTools.CreateAsset( AssetName, FPaths::GetPath(PackageName), UDynamicMaterialInstance::StaticClass(), NewObject<UDynamicMaterialInstanceFactory>() ))
```

<a id="sym-304005"></a>

## UPSDImporterMDMaterialFactory::CreateLayers

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 150 · function

```
void UPSDImporterMDMaterialFactory::CreateLayers(UDynamicMaterialModelEditorOnlyData & InEditorOnlyData,UPSDDocument & InDocument) const
```

AST · строки 150–167

```
152 Объявляет — UDMMaterialSlot* EmissiveSlot = InEditorOnlyData.AddSlotForMaterialProperty(EDMMaterialPropertyType::EmissiveColor);
154 Если (!EmissiveSlot)
156   Завершает вызов без значения
159 Объявляет — bool bIsFirstLayer = true;
160 Объявляет — TArray<const FPSDFileLayer*> ValidLayers = InDocument.GetValidLayers();
162 Перебор — for (const FPSDFileLayer* PSDLayer : ValidLayers)
164   Вызывает CreateLayer(*EmissiveSlot, InDocument, *PSDLayer, bIsFirstLayer)
165   Записывает в bIsFirstLayer значение false
```

<a id="sym-304006"></a>

## UPSDImporterMDMaterialFactory::CreateLayer

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 169 · function

```
void UPSDImporterMDMaterialFactory::CreateLayer(UDMMaterialSlot & InSlot,UPSDDocument & InDocument,const FPSDFileLayer & InLayer,bool bInIsFirstLayer) const
```

AST · строки 169–222

```
172 Объявляет — UDMMaterialLayerObject* MaterialLayer = UDMMaterialSlotFunctionLibrary::AddTextureLayer( &InSlot, InLayer.Texture.LoadSynchronous(), EDMMaterialPropertyType::EmissiveColor, /* Replace Slot */ bInIsFirstLayer );
179 Если (!MaterialLayer)
181   Завершает вызов без значения
184 Вызывает CreateLayer_Base(*MaterialLayer, InLayer)
186 Объявляет — const FIntPoint& DocumentSize = InDocument.GetSize();
188 Если (DocumentSize.X <= 0 || DocumentSize.Y <= 0)
190   Завершает вызов без значения
193 Объявляет — const FIntRect& LayerBounds = InLayer.Bounds;
195 Если (LayerBounds.Width() <= 0 || LayerBounds.Height() <= 0)
197   Завершает вызов без значения
200 Если (!InLayer.IsLayerFullSize(DocumentSize))
202   Вызывает CreateLayer_Base_Crop(*MaterialLayer, InLayer, DocumentSize)
205 Объявляет — const FIntRect& MaskBounds = InLayer.MaskBounds;
207 Если (!InLayer.HasMask() || MaskBounds.Width() <= 0 || MaskBounds.Height() <= 0)
209   Вызывает CreateLayer_Mask_None(*MaterialLayer)
211 Иначе
213   Вызывает CreateLayer_Mask(*MaterialLayer, InLayer)
215   Если (!InLayer.IsLayerFullSize(DocumentSize) || LayerBounds != MaskBounds)
217     Вызывает CreateLayer_Mask_Crop(*MaterialLayer, InLayer, DocumentSize)
221 Вызывает MaterialLayer->Update(MaterialLayer, EDMUpdateType::Structure)
```

<a id="sym-304007"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Base

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 224 · function

```
void UPSDImporterMDMaterialFactory::CreateLayer_Base(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer) const
```

AST · строки 224–285

```
226 Объявляет — UDMMaterialStage* BaseStage = InMaterialLayer.GetStage(EDMMaterialLayerStage::Base);
228 Если (!ensure(BaseStage))
230   Завершает вызов без значения
233 Объявляет — UClass* BlendModeForLayer = GetMaterialDesignerBlendMode(InLayer.BlendMode);
235 Если (BlendModeForLayer && BlendModeForLayer != UDMMaterialStageBlendNormal::StaticClass())
237   Объявляет — UDMMaterialStageBlend* Blend = NewObject<UDMMaterialStageBlend>(BaseStage, BlendModeForLayer, NAME_None, RF_Transactional);
238   Вызывает BaseStage->SetSource(Blend)
241 Объявляет — UDMMaterialStageInputExpression* NewExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( BaseStage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
250 Если (!ensure(NewExpression))
252   Завершает вызов без значения
255 Если (UDMMaterialStageExpressionTextureSampleBase* TextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(NewExpression->GetMaterialStageExpression()))
257   Вызывает TextureSample->SetClampTextureEnabled(true)
260 Объявляет — UDMMaterialSubStage* BaseSubStage = NewExpression->GetSubStage();
262 Если (!ensure(BaseSubStage))
264   Завершает вызов без значения
267 Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( BaseSubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
275 Если (ensure(InputValue))
277   Объявляет — UDMMaterialValueTexture* InputTexture = Cast<UDMMaterialValueTexture>(InputValue->GetValue());
279   Если (ensure(InputTexture))
281     Вызывает InputTexture->SetDefaultValue(InLayer.Texture.LoadSynchronous())
282     Вызывает InputTexture->ApplyDefaultValue()
```

<a id="sym-304008"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Base_Crop

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 287 · function

```
void UPSDImporterMDMaterialFactory::CreateLayer_Base_Crop(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer,const FIntPoint & InDocumentSize) const
```

AST · строки 287–405

```
290 Объявляет — UDMMaterialStage* BaseStage = InMaterialLayer.GetStage(EDMMaterialLayerStage::Base);
292 Если (!BaseStage)
294   Завершает вызов без значения
297 Объявляет — const FIntRect& Bounds = InLayer.Bounds;
299 Объявляет — const float BoundsWidth = Bounds.Width();
300 Объявляет — const float BoundsHeight = Bounds.Height();
302 Объявляет — const float OffsetLeft = static_cast<float>(Bounds.Min.X) / static_cast<float>(BoundsWidth);
303 Объявляет — const float OffsetTop = static_cast<float>(Bounds.Min.Y) / static_cast<float>(BoundsHeight);
305 Объявляет — const float ScaleHorizontal = static_cast<float>(InDocumentSize.X) / static_cast<float>(BoundsWidth);
306 Объявляет — const float ScaleVertical = static_cast<float>(InDocumentSize.Y) / static_cast<float>(BoundsHeight);
309 Перебор — for (UDMMaterialStageInput* BaseInput : BaseStage->GetInputs())
311   Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(BaseInput))
313     Если (UDMMaterialSubStage* SubStage = InputExpression->GetSubStage())
315       Перебор — for (UDMMaterialStageInput* SubInput : SubStage->GetInputs())
317         Если (UDMMaterialStageInputTextureUV* InputTextureUV = Cast<UDMMaterialStageInputTextureUV>(SubInput))
319           Если (UDMTextureUV* TextureUV = InputTextureUV->GetTextureUV())
321             Вызывает TextureUV->SetOffset({OffsetLeft, -OffsetTop})
322             Вызывает TextureUV->SetTiling({ScaleHorizontal, ScaleVertical})
323             Вызывает TextureUV->SetPivot(FVector2D::ZeroVector)
326           Выходит из ближайшего цикла или switch — break;
334 Если (InLayer.HasMask() && !InLayer.MaskBounds.IsEmpty())
336   Завершает вызов без значения
340 Объявляет — UDMMaterialEffectStack* EffectStack = InMaterialLayer.GetEffectStack();
342 Если (!EffectStack)
344   Завершает вызов без значения
347 Объявляет — UMaterialFunctionInterface* CropFunction = UE::PSDUIMaterialDesignerBridge::Private::MaterialDesignerCropFunction();
349 Если (!CropFunction)
351   Завершает вызов без значения
354 Объявляет — UDMMaterialEffectFunction* CropEffect = UDMMaterialEffect::CreateEffect<UDMMaterialEffectFunction>(EffectStack);
355 Вызывает CropEffect->SetMaterialFunction(CropFunction)
357 Объявляет — const TArray<TObjectPtr<UDMMaterialValue>>& Inputs = CropEffect->GetInputValues();
359 Если (Inputs.Num() != 6)
361   Завершает вызов без значения
371 Объявляет — const float CropLeft = static_cast<float>(Bounds.Min.X) / static_cast<float>(InDocumentSize.X);
372 Объявляет — const float CropRight = 1.f - (static_cast<float>(Bounds.Max.X) / static_cast<float>(InDocumentSize.X));
373 Объявляет — const float CropTop = static_cast<float>(Bounds.Min.Y) / static_cast<float>(InDocumentSize.Y);
374 Объявляет — const float CropBottom = 1.f - (static_cast<float>(Bounds.Max.Y) / static_cast<float>(InDocumentSize.Y));
376 Объявляет — UDMMaterialValue* InputIn = Inputs[0];
377 Объявляет — UDMMaterialValueFloat1* InputCropRight = Cast<UDMMaterialValueFloat1>(Inputs[1]);
378 Объявляет — UDMMaterialValueFloat1* InputCropLeft = Cast<UDMMaterialValueFloat1>(Inputs[2]);
379 Объявляет — UDMMaterialValueFloat1* InputCropTop = Cast<UDMMaterialValueFloat1>(Inputs[3]);
380 Объявляет — UDMMaterialValueFloat1* InputCropBottom = Cast<UDMMaterialValueFloat1>(Inputs[4]);
381 Объявляет — UDMMaterialValueFloat1* InputAmount = Cast<UDMMaterialValueFloat1>(Inputs[5]);
384 Если (InputIn || !InputCropRight || !InputCropLeft || !InputCropTop || !InputCropBottom || !InputAmount)
386   Завершает вызов без значения
389 Вызывает InputCropLeft->SetDefaultValue(FMath::Clamp(CropLeft, 0.f, 1.f))
390 Вызывает InputCropLeft->ApplyDefaultValue()
392 Вызывает InputCropRight->SetDefaultValue(FMath::Clamp(CropRight, 0.f, 1.f))
393 Вызывает InputCropRight->ApplyDefaultValue()
395 Вызывает InputCropTop->SetDefaultValue(FMath::Clamp(CropTop, 0.f, 1.f))
396 Вызывает InputCropTop->ApplyDefaultValue()
398 Вызывает InputCropBottom->SetDefaultValue(FMath::Clamp(CropBottom, 0.f, 1.f))
399 Вызывает InputCropBottom->ApplyDefaultValue()
401 Вызывает InputAmount->SetDefaultValue(100.f)
402 Вызывает InputAmount->ApplyDefaultValue()
404 Вызывает EffectStack->AddEffect(CropEffect)
```

<a id="sym-304009"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Mask_None

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 407 · function

```
void UPSDImporterMDMaterialFactory::CreateLayer_Mask_None(UDMMaterialLayerObject & InMaterialLayer) const
```

AST · строки 407–428

```
409 Объявляет — UDMMaterialStage* MaskStage = InMaterialLayer.GetStage(EDMMaterialLayerStage::Mask);
411 Если (!ensure(MaskStage))
413   Завершает вызов без значения
416 Если (UDMMaterialStageThroughputLayerBlend* LayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(MaskStage->GetSource()))
418   Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(LayerBlend->GetInputMask()))
420     Если (UDMMaterialStageExpressionTextureSample* TextureSample = Cast<UDMMaterialStageExpressionTextureSample>(InputExpression->GetMaterialStageExpression()))
422       Вызывает TextureSample->SetUseBaseTexture(true)
426   Вызывает LayerBlend->SetMaskChannelOverride(EAvaColorChannel::Alpha)
```

<a id="sym-304010"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Mask

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 430 · function

```
void UPSDImporterMDMaterialFactory::CreateLayer_Mask(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer) const
```

AST · строки 430–482

```
432 Объявляет — UDMMaterialStage* MaskStage = InMaterialLayer.GetStage(EDMMaterialLayerStage::Mask);
434 Если (!ensure(MaskStage))
436   Завершает вызов без значения
439 Объявляет — UDMMaterialStageInputExpression* NewExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( MaskStage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
448 Если (!ensure(NewExpression))
450   Завершает вызов без значения
453 Если (UDMMaterialStageExpressionTextureSampleBase* TextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(NewExpression->GetMaterialStageExpression()))
455   Вызывает TextureSample->SetClampTextureEnabled(true)
458 Объявляет — UDMMaterialSubStage* MaskSubStage = NewExpression->GetSubStage();
460 Если (!ensure(MaskSubStage))
462   Завершает вызов без значения
465 Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( MaskSubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
473 Если (ensure(InputValue))
475   Объявляет — UDMMaterialValueTexture* InputTexture = Cast<UDMMaterialValueTexture>(InputValue->GetValue());
477   Если (ensure(InputTexture))
479     Вызывает InputTexture->SetValue(InLayer.Mask.LoadSynchronous())
```

<a id="sym-304011"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Mask_Crop

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 484 · function

```
void UPSDImporterMDMaterialFactory::CreateLayer_Mask_Crop(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer,const FIntPoint & InDocumentSize) const
```

AST · строки 484–599

```
487 Объявляет — UDMMaterialStage* MaskStage = InMaterialLayer.GetStage(EDMMaterialLayerStage::Mask);
489 Если (!MaskStage)
491   Завершает вызов без значения
494 Объявляет — const FIntRect& LayerBounds = InLayer.Bounds;
495 Объявляет — const FIntRect& MaskBounds = InLayer.MaskBounds;
497 Объявляет — const float MaskBoundsWidth = MaskBounds.Width();
498 Объявляет — const float MaskBoundsHeight = MaskBounds.Height();
500 Объявляет — const float MaskOffsetLeft = static_cast<float>(MaskBounds.Min.X) / static_cast<float>(MaskBoundsWidth);
501 Объявляет — const float MaskOffsetTop = static_cast<float>(MaskBounds.Min.Y) / static_cast<float>(MaskBoundsHeight);
503 Объявляет — const float MaskScaleHorizontal = static_cast<float>(InDocumentSize.X) / static_cast<float>(MaskBoundsWidth);
504 Объявляет — const float MaskScaleVertical = static_cast<float>(InDocumentSize.Y) / static_cast<float>(MaskBoundsHeight);
507 Перебор — for (UDMMaterialStageInput* MaskInput : MaskStage->GetInputs())
509   Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(MaskInput))
511     Если (UDMMaterialSubStage* SubStage = InputExpression->GetSubStage())
513       Перебор — for (UDMMaterialStageInput* SubInput : SubStage->GetInputs())
515         Если (UDMMaterialStageInputTextureUV* InputTextureUV = Cast<UDMMaterialStageInputTextureUV>(SubInput))
517           Если (UDMTextureUV* TextureUV = InputTextureUV->GetTextureUV())
519             Вызывает TextureUV->SetOffset({MaskOffsetLeft, -MaskOffsetTop})
520             Вызывает TextureUV->SetTiling({MaskScaleHorizontal, MaskScaleVertical})
521             Вызывает TextureUV->SetPivot(FVector2D::ZeroVector)
524           Выходит из ближайшего цикла или switch — break;
532 Объявляет — UDMMaterialEffectStack* EffectStack = InMaterialLayer.GetEffectStack();
534 Если (!EffectStack)
536   Завершает вызов без значения
539 Объявляет — UMaterialFunctionInterface* CropFunction = UE::PSDUIMaterialDesignerBridge::Private::MaterialDesignerCropFunction();
541 Если (!CropFunction)
543   Завершает вызов без значения
546 Объявляет — UDMMaterialEffectFunction* CropEffect = UDMMaterialEffect::CreateEffect<UDMMaterialEffectFunction>(EffectStack);
547 Вызывает CropEffect->SetMaterialFunction(CropFunction)
549 Объявляет — const TArray<TObjectPtr<UDMMaterialValue>>& Inputs = CropEffect->GetInputValues();
551 Если (Inputs.Num() != 6)
553   Завершает вызов без значения
563 Объявляет — const float CropLeft = static_cast<float>(FMath::Max(LayerBounds.Min.X, MaskBounds.Min.X)) / static_cast<float>(InDocumentSize.X);
564 Объявляет — const float CropRight = 1.f - (static_cast<float>(FMath::Min(LayerBounds.Max.X, MaskBounds.Max.X)) / static_cast<float>(InDocumentSize.X));
565 Объявляет — const float CropTop = static_cast<float>(FMath::Max(LayerBounds.Min.Y, MaskBounds.Min.Y)) / static_cast<float>(InDocumentSize.Y);
566 Объявляет — const float CropBottom = 1.f - (static_cast<float>(FMath::Min(LayerBounds.Max.Y, MaskBounds.Max.Y)) / static_cast<float>(InDocumentSize.Y));
568 Объявляет — UDMMaterialValue* InputIn = Inputs[0];
569 Объявляет — UDMMaterialValueFloat1* InputCropRight = Cast<UDMMaterialValueFloat1>(Inputs[1]);
570 Объявляет — UDMMaterialValueFloat1* InputCropLeft = Cast<UDMMaterialValueFloat1>(Inputs[2]);
571 Объявляет — UDMMaterialValueFloat1* InputCropTop = Cast<UDMMaterialValueFloat1>(Inputs[3]);
572 Объявляет — UDMMaterialValueFloat1* InputCropBottom = Cast<UDMMaterialValueFloat1>(Inputs[4]);
573 Объявляет — UDMMaterialValueFloat1* InputAmount = Cast<UDMMaterialValueFloat1>(Inputs[5]);
576 Если (InputIn || !InputCropRight || !InputCropLeft || !InputCropTop || !InputCropBottom || !InputAmount)
578   Завершает вызов без значения
581 Вызывает InputCropLeft->SetDefaultValue(FMath::Clamp(CropLeft, 0.f, 1.f))
582 Вызывает InputCropLeft->ApplyDefaultValue()
584 Вызывает InputCropRight->SetDefaultValue(FMath::Clamp(CropRight, 0.f, 1.f))
585 Вызывает InputCropRight->ApplyDefaultValue()
587 Вызывает InputCropTop->SetDefaultValue(FMath::Clamp(CropTop, 0.f, 1.f))
588 Вызывает InputCropTop->ApplyDefaultValue()
590 Вызывает InputCropBottom->SetDefaultValue(FMath::Clamp(CropBottom, 0.f, 1.f))
591 Вызывает InputCropBottom->ApplyDefaultValue()
593 Вызывает InputAmount->SetDefaultValue(100.f)
594 Вызывает InputAmount->ApplyDefaultValue()
596 Вызывает EffectStack->AddEffect(CropEffect)
598 Вызывает InMaterialLayer.SetTextureUVLinkEnabled(false)
```

<a id="sym-304012"></a>

## UPSDImporterMDMaterialFactory::GetMaterialDesignerBlendMode

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.cpp, строка 601 · function

```
UClass * UPSDImporterMDMaterialFactory::GetMaterialDesignerBlendMode(EPSDBlendMode InBlendMode) const
```

AST · строки 601–688

```
603 Выбор ветви — switch (InBlendMode)
605   Ветка default
606   Ветка EPSDBlendMode::PassThrough
607   Ветка EPSDBlendMode::Dissolve
608     Возвращает nullptr
610   Ветка EPSDBlendMode::Normal
611     Возвращает UDMMaterialStageBlendNormal::StaticClass()
613   Ветка EPSDBlendMode::Darken
614     Возвращает UDMMaterialStageBlendDarken::StaticClass()
616   Ветка EPSDBlendMode::Multiply
617     Возвращает UDMMaterialStageBlendMultiply::StaticClass()
619   Ветка EPSDBlendMode::ColorBurn
620     Возвращает UDMMaterialStageBlendColorBurn::StaticClass()
622   Ветка EPSDBlendMode::LinearBurn
623     Возвращает UDMMaterialStageBlendLinearBurn::StaticClass()
625   Ветка EPSDBlendMode::DarkerColor
626     Возвращает UDMMaterialStageBlendDarkenColor::StaticClass()
628   Ветка EPSDBlendMode::Lighten
629     Возвращает UDMMaterialStageBlendLighten::StaticClass()
631   Ветка EPSDBlendMode::Screen
632     Возвращает UDMMaterialStageBlendScreen::StaticClass()
634   Ветка EPSDBlendMode::ColorDodge
635     Возвращает UDMMaterialStageBlendColorDodge::StaticClass()
637   Ветка EPSDBlendMode::LinearDodge
638     Возвращает UDMMaterialStageBlendLinearDodge::StaticClass()
640   Ветка EPSDBlendMode::LighterColor
641     Возвращает UDMMaterialStageBlendLightenColor::StaticClass()
643   Ветка EPSDBlendMode::Overlay
644     Возвращает UDMMaterialStageBlendOverlay::StaticClass()
646   Ветка EPSDBlendMode::SoftLight
647     Возвращает UDMMaterialStageBlendSoftLight::StaticClass()
649   Ветка EPSDBlendMode::HardLight
650     Возвращает UDMMaterialStageBlendHardLight::StaticClass()
652   Ветка EPSDBlendMode::VividLight
653     Возвращает UDMMaterialStageBlendVividLight::StaticClass()
655   Ветка EPSDBlendMode::LinearLight
656     Возвращает UDMMaterialStageBlendLinearLight::StaticClass()
658   Ветка EPSDBlendMode::PinLight
659     Возвращает UDMMaterialStageBlendPinLight::StaticClass()
661   Ветка EPSDBlendMode::HardMix
662     Возвращает UDMMaterialStageBlendHardMix::StaticClass()
664   Ветка EPSDBlendMode::Difference
665     Возвращает UDMMaterialStageBlendDifference::StaticClass()
667   Ветка EPSDBlendMode::Exclusion
668     Возвращает UDMMaterialStageBlendExclusion::StaticClass()
670   Ветка EPSDBlendMode::Subtract
671     Возвращает UDMMaterialStageBlendSubtract::StaticClass()
673   Ветка EPSDBlendMode::Divide
674     Возвращает UDMMaterialStageBlendDivide::StaticClass()
676   Ветка EPSDBlendMode::Hue
677     Возвращает UDMMaterialStageBlendHue::StaticClass()
679   Ветка EPSDBlendMode::Saturation
680     Возвращает UDMMaterialStageBlendSaturation::StaticClass()
682   Ветка EPSDBlendMode::Color
683     Возвращает UDMMaterialStageBlendColor::StaticClass()
685   Ветка EPSDBlendMode::Luminosity
686     Возвращает UDMMaterialStageBlendLuminosity::StaticClass()
```

<a id="sym-304013"></a>

## UPSDImporterMDMaterialFactory::~UPSDImporterMDMaterialFactory

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 28 · prototype

```
UPSDImporterMDMaterialFactory::~UPSDImporterMDMaterialFactory()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304014"></a>

## UPSDImporterMDMaterialFactory::CanCreateMaterial

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 30 · prototype

```
bool UPSDImporterMDMaterialFactory::CanCreateMaterial(const UPSDDocument * InDocument) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304002)

<a id="sym-304015"></a>

## UPSDImporterMDMaterialFactory::CreateMaterial

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 32 · prototype

```
UDynamicMaterialInstance * UPSDImporterMDMaterialFactory::CreateMaterial(UPSDDocument * InDocument) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304003)

<a id="sym-304016"></a>

## UPSDImporterMDMaterialFactory::CreateMaterialAsset

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 35 · prototype

```
UDynamicMaterialInstance * UPSDImporterMDMaterialFactory::CreateMaterialAsset(UPSDDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304004)

<a id="sym-304017"></a>

## UPSDImporterMDMaterialFactory::CreateLayers

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 37 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayers(UDynamicMaterialModelEditorOnlyData & InEditorOnlyData,UPSDDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304005)

<a id="sym-304018"></a>

## UPSDImporterMDMaterialFactory::CreateLayer

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 39 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer(UDMMaterialSlot & InSlot,UPSDDocument & InDocument,const FPSDFileLayer & InLayer,bool bInIsFirstLayer) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304006)

<a id="sym-304019"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Base

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 41 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer_Base(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304007)

<a id="sym-304020"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Base_Crop

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 42 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer_Base_Crop(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer,const FIntPoint & InDocumentSize) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304008)

<a id="sym-304021"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Mask_None

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 44 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer_Mask_None(UDMMaterialLayerObject & InMaterialLayer) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304009)

<a id="sym-304022"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Mask

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 46 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer_Mask(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304010)

<a id="sym-304023"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Mask_Crop

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 47 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer_Mask_Crop(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer,const FIntPoint & InDocumentSize) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304011)

<a id="sym-304024"></a>

## UPSDImporterMDMaterialFactory::CreateLayer_Crop

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 49 · prototype

```
void UPSDImporterMDMaterialFactory::CreateLayer_Crop(UDMMaterialLayerObject & InMaterialLayer,const FPSDFileLayer & InLayer,const FIntPoint & InDocumentSize,UDMMaterialStage * InStage,const FIntRect & InBounds) const
```

Реализация для этой записи пока не установлена.

<a id="sym-304025"></a>

## UPSDImporterMDMaterialFactory::GetMaterialDesignerBlendMode

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDMaterialFactory.h, строка 52 · prototype

```
UClass * UPSDImporterMDMaterialFactory::GetMaterialDesignerBlendMode(EPSDBlendMode InBlendMode) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304012)

<a id="sym-304026"></a>

## UE::PSDUIMaterialDesignerBridge::Private::GetMaterialDesignerTemplate

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.cpp, строка 25 · function

```
UDynamicMaterialInstance * UE::PSDUIMaterialDesignerBridge::Private::GetMaterialDesignerTemplate(const TCHAR * InPath)
```

AST · строки 25–29

```
27 Объявляет — const TSoftObjectPtr<UDynamicMaterialInstance> MaterialPtr = TSoftObjectPtr<UDynamicMaterialInstance>(FSoftObjectPath(InPath));
28 Возвращает MaterialPtr.LoadSynchronous()
```

<a id="sym-304027"></a>

## UPSDImporterMDQuadsFactory::CreateQuadActor

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.cpp, строка 32 · function

```
APSDQuadActor * UPSDImporterMDQuadsFactory::CreateQuadActor(UWorld & InWorld,UPSDDocument & InDocument) const
```

AST · строки 32–43

```
34 Объявляет — FActorSpawnParameters SpawnParams;
35 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
36 Записывает в SpawnParams.bNoFail значение true
38 Объявляет — APSDQuadActor* QuadActor = InWorld.SpawnActor<APSDQuadActor>(SpawnParams);
39 Вызывает QuadActor->SetPSDDocument(InDocument)
40 Вызывает QuadActor->SetActorScale3D(FVector(0.1, 0.1, 0.1))
42 Возвращает QuadActor
```

<a id="sym-304028"></a>

## UPSDImporterMDQuadsFactory::CreateQuads

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.cpp, строка 45 · function

```
void UPSDImporterMDQuadsFactory::CreateQuads(APSDQuadActor & InQuadActor,EPSDImporterMaterialDesignerType InType) const
```

AST · строки 45–78

```
47 Объявляет — UPSDDocument* Document = InQuadActor.GetPSDDocument();
49 Если (!Document)
51   Завершает вызов без значения
54 Объявляет — const TArray<FPSDFileLayer>& Layers = Document->GetLayers();
56 Объявляет — const FText QuadPrompt = LOCTEXT("CreatingPSDMaterialDesignerQuads", "Creating PSD Material Designer Quads...");
57 Объявляет — FScopedSlowTask SlowTask(Layers.Num(), QuadPrompt);
58 Вызывает SlowTask.MakeDialog()
60 Цикл — for (int32 Index = 0; Index < Layers.Num(); ++Index)
62   Вызывает SlowTask.EnterProgressFrame(1.f, QuadPrompt)
64   Если (!Layers[Index].bIsVisible || Layers[Index].Clipping != 0 || !Layers[Index].bIsSupportedLayerType || FMath::IsNearlyZero(Layers[Index].Opacity) || (Layers[Index].Bounds.Area() == 0))
68     Переходит к следующей итерации — continue;
71   Если (APSDQuadMeshActor* QuadMesh = CreateQuad(InQuadActor, Index, InType))
73     Вызывает InQuadActor.AddQuadMesh(*QuadMesh)
77 Вызывает InQuadActor.InitComplete()
```

<a id="sym-304029"></a>

## UPSDImporterMDQuadsFactory::CreateQuad

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.cpp, строка 80 · function

```
APSDQuadMeshActor * UPSDImporterMDQuadsFactory::CreateQuad(APSDQuadActor & InQuadActor,int32 InLayerIndex,EPSDImporterMaterialDesignerType InType) const
```

AST · строки 80–212

```
83 Объявляет — using namespace UE::PSDUIMaterialDesignerBridge::Private;
85 Объявляет — UPSDDocument* Document = InQuadActor.GetPSDDocument();
87 Если (!Document)
89   Возвращает nullptr
92 Если (!Document->GetLayers().IsValidIndex(InLayerIndex))
94   Возвращает nullptr
97 Объявляет — const FPSDFileLayer& Layer = Document->GetLayers()[InLayerIndex];
98 Объявляет — const TCHAR* BaseMaterialPath = nullptr;
99 Объявляет — const FIntPoint DocumentSize = Document->GetSize();
101 Если (!Layer.NeedsCrop(DocumentSize))
103   Если (Layer.HasMask())
105     Записывает в BaseMaterialPath значение MaterialDesignerTemplatePath_Mask_NoCrop
107   Иначе
109     Записывает в BaseMaterialPath значение MaterialDesignerTemplatePath
112 Иначе
114   Записывает в BaseMaterialPath значение MaterialDesignerTemplatePath_Mask_Crop
117 Объявляет — UWorld* World = InQuadActor.GetWorld();
119 Если (!World)
121   Возвращает nullptr
124 Объявляет — FActorSpawnParameters Params;
125 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
126 Записывает в Params.bNoFail значение true
128 Если (InQuadActor.bIsEditorPreviewActor)
130   Записывает в Params.bTemporaryEditorActor значение true
131   Записывает в Params.bHideFromSceneOutliner значение true
134 Объявляет — APSDQuadMeshActor* QuadMesh = World->SpawnActor<APSDQuadMeshActor>(Params);
136 Если (!QuadMesh)
138   Возвращает nullptr
141 Объявляет — UDynamicMaterialInstance* Template = GetMaterialDesignerTemplate(BaseMaterialPath);
143 Если (!Template)
145   Вызывает QuadMesh->Destroy()
146   Возвращает nullptr
149 Объявляет — UDynamicMaterialModel* TemplateModel = Template->GetMaterialModel();
151 Если (!TemplateModel)
153   Вызывает QuadMesh->Destroy()
154   Возвращает nullptr
157 Объявляет — UDynamicMaterialInstanceFactory* MaterialInstanceFactory = NewObject<UDynamicMaterialInstanceFactory>();
158 Объявляет — UDynamicMaterialInstance* LayerMaterial = nullptr;
160 Выбор ветви — switch (InType)
162   Ветка EPSDImporterMaterialDesignerType::Instance
164     Объявляет — UDynamicMaterialModelDynamic* InstanceModel = UDynamicMaterialModelDynamic::Create(QuadMesh, TemplateModel);
166     Если (!InstanceModel)
168       Вызывает QuadMesh->Destroy()
169       Возвращает nullptr
172     Записывает в LayerMaterial значение Cast<UDynamicMaterialInstance>(MaterialInstanceFactory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), QuadMesh, NAME_None, RF_Transactional, InstanceModel, GWarn ))
181     Выходит из ближайшего цикла или switch — break;
184   Ветка EPSDImporterMaterialDesignerType::Copy
186     Записывает в LayerMaterial значение Cast<UDynamicMaterialInstance>(MaterialInstanceFactory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), QuadMesh, NAME_None, RF_Transactional, nullptr, GWarn ))
195     Вызывает UDMMaterialModelFunctionLibrary::DuplicateModelBetweenMaterials(TemplateModel, LayerMaterial)
196     Выходит из ближайшего цикла или switch — break;
199   Ветка default
200     Вызывает QuadMesh->Destroy()
201     Возвращает nullptr
204 Вызывает QuadMesh->InitLayer(InQuadActor, InLayerIndex, LayerMaterial)
206 Если (InQuadActor.bIsEditorPreviewActor)
208   Вызывает QuadMesh->SetActorEnableCollision(false)
211 Возвращает QuadMesh
```

<a id="sym-304030"></a>

## UPSDImporterMDQuadsFactory::~UPSDImporterMDQuadsFactory

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.h, строка 26 · prototype

```
UPSDImporterMDQuadsFactory::~UPSDImporterMDQuadsFactory()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304031"></a>

## UPSDImporterMDQuadsFactory::CreateQuadActor

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.h, строка 28 · prototype

```
APSDQuadActor * UPSDImporterMDQuadsFactory::CreateQuadActor(UWorld & InWorld,UPSDDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304027)

<a id="sym-304032"></a>

## UPSDImporterMDQuadsFactory::CreateQuads

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.h, строка 30 · prototype

```
void UPSDImporterMDQuadsFactory::CreateQuads(APSDQuadActor & InQuadActor,EPSDImporterMaterialDesignerType InType) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304028)

<a id="sym-304033"></a>

## UPSDImporterMDQuadsFactory::CreateQuad

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/Factories/PSDImporterMDQuadsFactory.h, строка 33 · prototype

```
APSDQuadMeshActor * UPSDImporterMDQuadsFactory::CreateQuad(APSDQuadActor & InQuadActor,int32 InLayerIndex,EPSDImporterMaterialDesignerType InType) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304029)

<a id="sym-304034"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPSDImporterMaterialDesignerBridge)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-304035"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPSDImporterMaterialDesignerBridge,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-304036"></a>

## FPSDImporterMaterialDesignerBridgeModule::StartupModule

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeModule.cpp, строка 12 · function

```
void FPSDImporterMaterialDesignerBridgeModule::StartupModule()
```

AST · строки 12–20

```
14 Вызывает FPSDImporterMaterialDesignerContentBrowserIntegration::Get().Integrate()
16 Если (!TextureResetDelegate.IsValid())
18   Записывает в TextureResetDelegate значение APSDQuadMeshActor::GetTextureResetDelegate().AddStatic(&FPSDImporterMDBridgeUtils::ResetTexture)
```

<a id="sym-304037"></a>

## FPSDImporterMaterialDesignerBridgeModule::ShutdownModule

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeModule.cpp, строка 22 · function

```
void FPSDImporterMaterialDesignerBridgeModule::ShutdownModule()
```

AST · строки 22–31

```
24 Вызывает FPSDImporterMaterialDesignerContentBrowserIntegration::Get().Disintegrate()
26 Если (TextureResetDelegate.IsValid())
28   Вызывает APSDQuadMeshActor::GetTextureResetDelegate().Remove(TextureResetDelegate)
29   Вызывает TextureResetDelegate.Reset()
```

<a id="sym-304038"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeModule.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FPSDImporterMaterialDesignerBridgeModule,PSDImporterMaterialDesignerBridge)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-304039"></a>

## FPSDImporterMaterialDesignerBridgeModule::StartupModule

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeModule.h, строка 14 · prototype

```
void FPSDImporterMaterialDesignerBridgeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0305.md#sym-304036)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-304040"></a>

## FPSDImporterMaterialDesignerBridgeModule::ShutdownModule

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeModule.h, строка 15 · prototype

```
void FPSDImporterMaterialDesignerBridgeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0305.md#sym-304037)

<a id="sym-304041"></a>

## UE::PSDImporterMaterialDesignerBridge::Private::SetTextureValue

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.cpp, строка 26 · function

```
void UE::PSDImporterMaterialDesignerBridge::Private::SetTextureValue(InValueType * InValue,const FName & InParameterName,UTexture * InLayerTexture,UTexture * InMaskTexture)
```

AST · строки 26–43

```
28 Если (InParameterName == TextureEmissiveParameterName)
30   Вызывает InValue->SetValue(InLayerTexture)
32 Иначе
32   Если (InParameterName == TextureOpacityParameterName)
34     Если (InMaskTexture)
36       Вызывает InValue->SetValue(InMaskTexture)
38     Иначе
40       Вызывает InValue->ApplyDefaultValue()
```

<a id="sym-304042"></a>

## UE::PSDImporterMaterialDesignerBridge::Private::CalculateMaskParams

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.cpp, строка 45 · function

```
FVector4 UE::PSDImporterMaterialDesignerBridge::Private::CalculateMaskParams(const FPSDFileLayer & InLayer)
```

AST · строки 45–54

```
47 Объявляет — const FIntRect LayerBounds = InLayer.Bounds;
48 Объявляет — const FIntRect MaskBounds = InLayer.MaskBounds;
49 Объявляет — const FVector2D LayerSizeFloat = FVector2D(LayerBounds.Size());
50 Объявляет — const FVector2D MaskSizeFloat = FVector2D(MaskBounds.Size());
51 Объявляет — const FVector2D Offset = FVector2D(MaskBounds.Min - LayerBounds.Min) / MaskSizeFloat;
52 Объявляет — const FVector2D Tiling = LayerSizeFloat / MaskSizeFloat;
53 Возвращает FVector4(Offset.X, Offset.Y, Tiling.X, Tiling.Y)
```

<a id="sym-304043"></a>

## UE::PSDImporterMaterialDesignerBridge::Private::CalculateCropParams

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.cpp, строка 56 · function

```
FVector4 UE::PSDImporterMaterialDesignerBridge::Private::CalculateCropParams(const FPSDFileLayer & InLayer)
```

AST · строки 56–64

```
58 Объявляет — const FIntRect LayerBounds = InLayer.Bounds;
59 Объявляет — const FIntRect MaskBounds = InLayer.MaskBounds;
60 Объявляет — const FVector2D LayerSizeFloat = FVector2D(LayerBounds.Size());
61 Объявляет — const FVector2D Min = FVector2D(MaskBounds.Min - LayerBounds.Min) / LayerSizeFloat;
62 Объявляет — const FVector2D Max = FVector2D(MaskBounds.Max - LayerBounds.Min) / LayerSizeFloat;
63 Возвращает FVector4(Min.X, Min.Y, Max.X, Max.Y)
```

<a id="sym-304044"></a>

## UE::PSDImporterMaterialDesignerBridge::Private::SetTextureUV

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.cpp, строка 67 · function

```
void UE::PSDImporterMaterialDesignerBridge::Private::SetTextureUV(InValueType * InValue,const FVector4 InUVParams)
```

AST · строки 67–73

```
69 Вызывает InValue->SetOffset({InUVParams.X, -InUVParams.Y})
70 Вызывает InValue->SetTiling({InUVParams.Z, InUVParams.W})
71 Вызывает InValue->SetPivot(FVector2D::ZeroVector)
72 Вызывает InValue->SetRotation(0.f)
```

<a id="sym-304045"></a>

## UE::PSDImporterMaterialDesignerBridge::Private::SetCropValue

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.cpp, строка 76 · function

```
void UE::PSDImporterMaterialDesignerBridge::Private::SetCropValue(InValueType * InValue,const FName & InParameterName,const FVector4 InCropParams)
```

AST · строки 76–94

```
78 Если (InParameterName == OpacityCropLeft)
80   Вызывает InValue->SetValue(FMath::Clamp(InCropParams.X, 0.f, 1.f))
82 Иначе
82   Если (InParameterName == OpacityCropTop)
84     Вызывает InValue->SetValue(FMath::Clamp(InCropParams.Y, 0.f, 1.f))
86   Иначе
86     Если (InParameterName == OpacityCropRight)
88       Вызывает InValue->SetValue(FMath::Clamp(1.f - InCropParams.Z, 0.f, 1.f))
90     Иначе
90       Если (InParameterName == OpacityCropBottom)
92         Вызывает InValue->SetValue(FMath::Clamp(1.f - InCropParams.W, 0.f, 1.f))
```

<a id="sym-304046"></a>

## FPSDImporterMDBridgeUtils::ResetTexture

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.cpp, строка 99 · function

```
void FPSDImporterMDBridgeUtils::ResetTexture(APSDQuadMeshActor & InQuadMeshActor)
```

AST · строки 99–228

```
101 Объявляет — using namespace UE::PSDImporterMaterialDesignerBridge::Private;
103 Объявляет — APSDQuadActor* QuadActor = InQuadMeshActor.GetQuadActor();
105 Если (!QuadActor)
107   Завершает вызов без значения
110 Объявляет — UPSDDocument* PSDDocument = QuadActor->GetPSDDocument();
112 Если (!PSDDocument)
114   Завершает вызов без значения
117 Объявляет — UMaterialInterface* Material = InQuadMeshActor.GetQuadMaterial();
119 Если (!Material)
121   Завершает вызов без значения
124 Объявляет — UDynamicMaterialInstance* MDI = Cast<UDynamicMaterialInstance>(Material);
126 Если (!MDI)
128   Завершает вызов без значения
131 Объявляет — const FPSDFileLayer* Layer = InQuadMeshActor.GetLayer();
133 Если (!Layer)
135   Завершает вызов без значения
138 Объявляет — UTexture* LayerTexture = Layer->Texture.LoadSynchronous();
139 Объявляет — UTexture* MaskTexture = Layer->Mask.LoadSynchronous();
140 Объявляет — const FIntPoint DocumentSize = PSDDocument->GetSize();
141 Объявляет — const bool bIsMaskFullSize = Layer->IsMaskFullSize(DocumentSize);
142 Объявляет — const FVector4 UVParams = bIsMaskFullSize ? FVector4(0.0, 0.0, 1.0, 1.0) : CalculateMaskParams(*Layer);
143 Объявляет — const FVector4 CropParams = bIsMaskFullSize ? FVector4::Zero() : CalculateCropParams(*Layer);
145 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(MDI->GetMaterialModelBase()))
147   Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponentDynamic>>& ComponentPair : MaterialModelDynamic->GetComponentMap())
149     Если (UDMMaterialValueTextureDynamic* TextureValue = Cast<UDMMaterialValueTextureDynamic>(ComponentPair.Value))
151       Если (UDMMaterialValue* ParentValue = TextureValue->GetParentValue())
153         Вызывает SetTextureValue(TextureValue, ParentValue->GetMaterialParameterName(), LayerTexture, MaskTexture)
158 Иначе
158   Если (UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(MDI->GetMaterialModelBase()))
160     Объявляет — const TSet<TObjectPtr<UDMMaterialComponent>> Components = MaterialModel->GetRuntimeComponents();
162     Перебор — for (const TObjectPtr<UDMMaterialComponent>& Component : Components)
164       Если (UDMMaterialValueTexture* TextureValue = Cast<UDMMaterialValueTexture>(Component))
166         Вызывает SetTextureValue(TextureValue, TextureValue->GetMaterialParameterName(), LayerTexture, MaskTexture)
171 Если (PSDDocument->WereLayersResizedOnImport())
173   Завершает вызов без значения
176 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(MDI->GetMaterialModelBase()))
178   Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponentDynamic>>& ComponentPair : MaterialModelDynamic->GetComponentMap())
180     Если (UDMTextureUVDynamic* TextureUV = Cast<UDMTextureUVDynamic>(ComponentPair.Value))
182       Если (UDMTextureUV* ParentUV = TextureUV->GetParentTextureUV())
184         Объявляет — const FName OffsetXParameterName = ParentUV->GetMaterialParameterName(UDMTextureUV::NAME_Offset, 0);
186         Если (OffsetXParameterName != UE::PSDImporterMaterialDesignerBridge::OpacityOffsetXParameterName)
188           Переходит к следующей итерации — continue;
191         Вызывает SetTextureUV(TextureUV, UVParams)
195     Если (UDMMaterialValueFloat1Dynamic* FloatValue = Cast<UDMMaterialValueFloat1Dynamic>(ComponentPair.Value))
197       Если (UDMMaterialValueFloat1* ParentValue = Cast<UDMMaterialValueFloat1>(FloatValue->GetParentValue()))
199         Вызывает SetCropValue(FloatValue, ParentValue->GetMaterialParameterName(), CropParams)
204 Иначе
204   Если (UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(MDI->GetMaterialModelBase()))
206     Объявляет — const TSet<TObjectPtr<UDMMaterialComponent>> Components = MaterialModel->GetRuntimeComponents();
208     Перебор — for (const TObjectPtr<UDMMaterialComponent>& Component : Components)
210       Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(Component))
212         Объявляет — const FName OffsetXParameterName = TextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Offset, 0);
214         Если (OffsetXParameterName != UE::PSDImporterMaterialDesignerBridge::OpacityOffsetXParameterName)
216           Переходит к следующей итерации — continue;
219         Вызывает SetTextureUV(TextureUV, UVParams)
222       Если (UDMMaterialValueFloat1* FloatValue = Cast<UDMMaterialValueFloat1>(Component))
224         Вызывает SetCropValue(FloatValue, FloatValue->GetMaterialParameterName(), CropParams)
```

<a id="sym-304047"></a>

## FPSDImporterMDBridgeUtils::ResetTexture

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDBridgeUtils.h, строка 10 · prototype

```
void FPSDImporterMDBridgeUtils::ResetTexture(APSDQuadMeshActor & InQuadMeshActor)
```

[Разбор связанной реализации](symbols-0305.md#sym-304046)

<a id="sym-304048"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Get

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 19 · function

```
FPSDImporterMaterialDesignerContentBrowserIntegration & FPSDImporterMaterialDesignerContentBrowserIntegration::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FPSDImporterMaterialDesignerContentBrowserIntegration Object;
22 Возвращает Object
```

<a id="sym-304049"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Integrate

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 25 · function

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::Integrate()
```

AST · строки 25–31

```
27 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
28 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
29 Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateRaw(this, &FPSDImporterMaterialDesignerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu))
30 Записывает в ContentBrowserHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-304050"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Disintegrate

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 33 · function

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::Disintegrate()
```

AST · строки 33–53

```
35 Если (!ContentBrowserHandle.IsValid())
37   Завершает вызов без значения
40 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
42   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule->GetAllAssetViewContextMenuExtenders();
44   Вызывает CBMenuExtenderDelegates.RemoveAll( [this](const FContentBrowserMenuExtender_SelectedAssets& InElement) { return InElement.GetHandle() == ContentBrowserHandle; } )
52 Вызывает ContentBrowserHandle.Reset()
```

<a id="sym-304051"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Disintegrate::__anon9fa30f450102

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 46 · function

```
FPSDImporterMaterialDesignerContentBrowserIntegration::Disintegrate::__anon9fa30f450102(const FContentBrowserMenuExtender_SelectedAssets& InElement)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this]
47 Возвращает InElement.GetHandle() == ContentBrowserHandle
```

<a id="sym-304052"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 55 · function

```
TSharedRef<FExtender> FPSDImporterMaterialDesignerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 55–85

```
57 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
58 Объявляет — bool bHasDocument = false;
60 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
62   Если (UClass* AssetClass = SelectedAsset.GetClass(EResolveClass::Yes))
64     Если (AssetClass->IsChildOf<UPSDDocument>())
66       Записывает в bHasDocument значение true
67       Выходит из ближайшего цикла или switch — break;
72 Если (!bHasDocument)
74   Возвращает Extender
77 Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FPSDImporterMaterialDesignerContentBrowserIntegration::CreateMenuEntries, InSelectedAssets) )
84 Возвращает Extender
```

<a id="sym-304053"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::CreateMenuEntries

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 87 · function

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::CreateMenuEntries(FMenuBuilder & InMenuBuilder,TArray<FAssetData> InSelectedAssets)
```

AST · строки 87–113

```
89 Вызывает InMenuBuilder.BeginSection(TEXT("PSDDocument"), LOCTEXT("PSDDocumentMaterialDesigner", "PSD Document (Material Designer)"))
91 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreatePSDDocumentMateriaMaterialDesigner", "Create Material From PSD Document (Material Designer)"), LOCTEXT("CreatePSDDocumentMateriaMaterialDesignerTooltip", "Creates a material comprising of the layer stack in the PSD Document using a Material Designer Material."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateRaw(this, &FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDMaterialMaterialDesigner, InSelectedAssets)) )
98 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreatePSDDocumentQuadsMaterialDesignerInstance", "Create Quads From PSD Document (Material Designer (Instance))"), LOCTEXT("CreatePSDDocumentQuadsMaterialDesignerInstanceTooltip", "Creates a series of quads representing each layer in the PSD Document using instances of a Material Designer Material."), FSlateIconFinder::FindIconForClass(UStaticMesh::StaticClass()), FUIAction(FExecuteAction::CreateRaw(this, &FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDQuadsMaterialDesigner, InSelectedAssets, EPSDImporterMaterialDesignerType::Instance)) )
105 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreatePSDDocumentQuadsMaterialDesignerMaterial", "Create Quads From PSD Document (Material Designer (Material))"), LOCTEXT("CreatePSDDocumentQuadsMaterialDesignerMaterialTooltip", "Creates a series of quads representing each layer in the PSD Document using new Material Designer Materials."), FSlateIconFinder::FindIconForClass(UStaticMesh::StaticClass()), FUIAction(FExecuteAction::CreateRaw(this, &FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDQuadsMaterialDesigner, InSelectedAssets, EPSDImporterMaterialDesignerType::Copy)) )
112 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-304054"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDMaterialMaterialDesigner

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 115 · function

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDMaterialMaterialDesigner(TArray<FAssetData> InSelectedAssets)
```

AST · строки 115–145

```
117 Объявляет — UPSDDocument* Document = nullptr;
119 Перебор — for (const FAssetData& AssetData : InSelectedAssets)
121   Объявляет — UClass* Class = AssetData.GetClass(EResolveClass::Yes);
123   Если (!Class || !Class->IsChildOf(UPSDDocument::StaticClass()))
125     Переходит к следующей итерации — continue;
128   Записывает в Document значение Cast<UPSDDocument>(AssetData.GetAsset())
130   Если (Document)
132     Выходит из ближайшего цикла или switch — break;
136 Если (!Document)
138   Завершает вызов без значения
141 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreatePSDMaterialDesignerMaterial", "Create PSD Material using Material Designer"));
143 Объявляет — UPSDImporterMDMaterialFactory* Factory = NewObject<UPSDImporterMDMaterialFactory>();
144 Вызывает Factory->CreateMaterial(Document)
```

<a id="sym-304055"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDQuadsMaterialDesigner

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.cpp, строка 147 · function

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDQuadsMaterialDesigner(TArray<FAssetData> InSelectedAssets,EPSDImporterMaterialDesignerType InType)
```

AST · строки 147–186

```
149 Если (!GWorld)
151   Завершает вызов без значения
154 Объявляет — UPSDDocument* Document = nullptr;
156 Перебор — for (const FAssetData& AssetData : InSelectedAssets)
158   Объявляет — UClass* Class = AssetData.GetClass(EResolveClass::Yes);
160   Если (!Class || !Class->IsChildOf(UPSDDocument::StaticClass()))
162     Переходит к следующей итерации — continue;
165   Записывает в Document значение Cast<UPSDDocument>(AssetData.GetAsset())
167   Если (Document)
169     Выходит из ближайшего цикла или switch — break;
173 Если (!Document)
175   Завершает вызов без значения
178 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreatePSDMaterialDesignerQuads", "Create PSD Quads using Material Designer"));
180 Объявляет — UPSDImporterMDQuadsFactory* QuadsFactory = GetMutableDefault<UPSDImporterMDQuadsFactory>();
182 Если (APSDQuadActor* QuadActor = QuadsFactory->CreateQuadActor(*GWorld, *Document))
184   Вызывает QuadsFactory->CreateQuads(*QuadActor, InType)
```

<a id="sym-304056"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Get

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 17 · prototype

```
FPSDImporterMaterialDesignerContentBrowserIntegration & FPSDImporterMaterialDesignerContentBrowserIntegration::Get()
```

[Разбор связанной реализации](symbols-0305.md#sym-304048)

<a id="sym-304057"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Integrate

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 19 · prototype

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::Integrate()
```

[Разбор связанной реализации](symbols-0305.md#sym-304049)

<a id="sym-304058"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::Disintegrate

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 21 · prototype

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::Disintegrate()
```

[Разбор связанной реализации](symbols-0305.md#sym-304050)

<a id="sym-304059"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 24 · prototype

```
TSharedRef<FExtender> FPSDImporterMaterialDesignerContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0305.md#sym-304052)

<a id="sym-304060"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::CreateMenuEntries

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 26 · prototype

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::CreateMenuEntries(FMenuBuilder & InMenuBuilder,TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0305.md#sym-304053)

<a id="sym-304061"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDMaterialMaterialDesigner

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 28 · prototype

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDMaterialMaterialDesigner(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0305.md#sym-304054)

<a id="sym-304062"></a>

## FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDQuadsMaterialDesigner

Plugins/Experimental/PSDImporterMaterialDesignerBridge/Source/PSDImporterMaterialDesignerBridge/Private/PSDImporterMDContentBrowserIntegration.h, строка 30 · prototype

```
void FPSDImporterMaterialDesignerContentBrowserIntegration::CreatePSDQuadsMaterialDesigner(TArray<FAssetData> InSelectedAssets,EPSDImporterMaterialDesignerType InType)
```

[Разбор связанной реализации](symbols-0305.md#sym-304055)

<a id="sym-304063"></a>

## USceneCapturer::InitCaptureComponent

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 92 · function

```
void USceneCapturer::InitCaptureComponent(USceneCaptureComponent2D * CaptureComponent,float HFov,float VFov)
```

AST · строки 92–111

```
94 Вызывает CaptureComponent->SetVisibility( true )
95 Вызывает CaptureComponent->SetHiddenInGame( false )
96 Записывает в CaptureComponent->FOVAngle значение FMath::Max( HFov, VFov )
97 Записывает в CaptureComponent->bCaptureEveryFrame значение false
98 Записывает в CaptureComponent->bCaptureOnMovement значение false
99 Записывает в CaptureComponent->CaptureSource значение ESceneCaptureSource::SCS_FinalColorLDR
100 Вызывает DisableUnsupportedPostProcesses(CaptureComponent)
102 Объявляет — const FName TargetName = MakeUniqueObjectName(this, UTextureRenderTarget2D::StaticClass(), TEXT("SceneCaptureTextureTarget"));
103 Записывает в CaptureComponent->TextureTarget значение NewObject<UTextureRenderTarget2D>(this, TargetName)
104 Вызывает CaptureComponent->TextureTarget->InitCustomFormat(CaptureWidth, CaptureHeight, PF_FloatRGBA, false)
105 Записывает в CaptureComponent->TextureTarget->ClearColor значение FLinearColor::Red
106 Записывает в CaptureComponent->TextureTarget->TargetGamma значение 2.2f
107 Вызывает CaptureComponent->RegisterComponentWithWorld( GetWorld() )
110 Вызывает CaptureComponent->AddToRoot()
```

<a id="sym-304064"></a>

## USceneCapturer::USceneCapturer

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 113 · function

```
USceneCapturer::USceneCapturer(FVTableHelper & Helper)
```

AST · строки 113–143

```
114 Инициализирует — : Super(Helper) , ImageWrapperModule(FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"))) , bIsTicking(false) , CapturePlayerController(NULL) , CaptureGameMode(NULL) , hAngIncrement(FStereoPanoramaManager::HorizontalAngularIncrement->GetFloat()) , vAngIncrement(FStereoPanoramaManager::VerticalAngularIncrement->GetFloat()) , eyeSeparation(FStereoPanoramaManager::EyeSeparation->GetFloat()) , NumberOfHorizontalSteps((int32)(360.0f / hAngIncrement)) , NumberOfVerticalSteps((int32)(180.0f / vAngIncrement) + 1) /* Need an extra b/c we only grab half of the top & bottom slices */ , SphericalAtlasWidth(FStereoPanoramaManager::StepCaptureWidth->GetInt()) , SphericalAtlasHeight(SphericalAtlasWidth / 2) , bForceAlpha(FStereoPanoramaManager::ForceAlpha->GetInt() != 0) , bEnableBilerp(FStereoPanoramaManager::EnableBilerp->GetInt() != 0) , SSMethod(FMath::Clamp<int32>(FStereoPanoramaManager::SuperSamplingMethod->GetInt(), 0, UE_ARRAY_COUNT(g_ssPatterns))) , bOverrideInitialYaw(FStereoPanoramaManager::ShouldOverrideInitialYaw->GetInt() != 0) , ForcedInitialYaw(FRotator::ClampAxis(FStereoPanoramaManager::ForcedInitialYaw->GetFloat())) , OutputDir(FStereoPanoramaManager::OutputDir->GetString().IsEmpty() ? FPaths::ProjectSavedDir() / TEXT("StereoPanorama") : FStereoPanoramaManager::OutputDir->GetString()) , UseCameraRotation(FStereoPanoramaManager::UseCameraRotation->GetInt()) , dbgDisableOffsetRotation(FStereoPanoramaManager::FadeStereoToZeroAtSides->GetInt() != 0) , OutputBitDepth(FStereoPanoramaManager::OutputBitDepth->GetInt()) , bOutputSceneDepth(FStereoPanoramaManager::OutputSceneDepth->GetInt() != 0) , bOutputFinalColor(FStereoPanoramaManager::OutputFinalColor->GetInt() != 0) , bOutputWorldNormal(FStereoPanoramaManager::OutputWorldNormal->GetInt() != 0) , bOutputRoughness(FStereoPanoramaManager::OutputRoughness->GetInt() != 0) , bOutputMetallic(FStereoPanoramaManager::OutputMetalic->GetInt() != 0) , bOutputBaseColor(FStereoPanoramaManager::OutputBaseColor->GetInt() != 0) , bOutputAmbientOcclusion(FStereoPanoramaManager::OutputAmbientOcclusion->GetInt() != 0) , bMonoscopicMode(FStereoPanoramaManager::MonoscopicMode->GetInt() != 0)
143 Пустое тело функции.
```

<a id="sym-304065"></a>

## USceneCapturer::USceneCapturer

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 145 · function

```
USceneCapturer::USceneCapturer()
```

AST с фрагментами · строки 145–389

```
146 Инициализирует — : ImageWrapperModule(FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"))) , bIsTicking(false) , CapturePlayerController(NULL) , CaptureGameMode(NULL) , hAngIncrement(FStereoPanoramaManager::HorizontalAngularIncrement->GetFloat()) , vAngIncrement(FStereoPanoramaManager::VerticalAngularIncrement->GetFloat()) , eyeSeparation(FStereoPanoramaManager::EyeSeparation->GetFloat()) , NumberOfHorizontalSteps((int32)(360.0f / hAngIncrement)) , NumberOfVerticalSteps((int32)(180.0f / vAngIncrement) + 1) /* Need an extra b/c we only grab half of the top & bottom slices */ , SphericalAtlasWidth(FStereoPanoramaManager::StepCaptureWidth->GetInt()) , SphericalAtlasHeight(SphericalAtlasWidth / 2) , bForceAlpha(FStereoPanoramaManager::ForceAlpha->GetInt() != 0) , bEnableBilerp(FStereoPanoramaManager::EnableBilerp->GetInt() != 0) , SSMethod(FMath::Clamp<int32>(FStereoPanoramaManager::SuperSamplingMethod->GetInt(), 0, UE_ARRAY_COUNT(g_ssPatterns))) , bOverrideInitialYaw(FStereoPanoramaManager::ShouldOverrideInitialYaw->GetInt() != 0) , ForcedInitialYaw(FRotator::ClampAxis(FStereoPanoramaManager::ForcedInitialYaw->GetFloat())) , OutputDir(FStereoPanoramaManager::OutputDir->GetString().IsEmpty() ? FPaths::ProjectSavedDir() / TEXT("StereoPanorama") : FStereoPanoramaManager::OutputDir->GetString()) , UseCameraRotation(FStereoPanoramaManager::UseCameraRotation->GetInt()) , dbgDisableOffsetRotation(FStereoPanoramaManager::FadeStereoToZeroAtSides->GetInt() != 0) , OutputBitDepth(FStereoPanoramaManager::OutputBitDepth->GetInt()) , bOutputSceneDepth(FStereoPanoramaManager::OutputSceneDepth->GetInt() != 0) , bOutputFinalColor(FStereoPanoramaManager::OutputFinalColor->GetInt() != 0) , bOutputWorldNormal(FStereoPanoramaManager::OutputWorldNormal->GetInt() != 0) , bOutputRoughness(FStereoPanoramaManager::OutputRoughness->GetInt() != 0) , bOutputMetallic(FStereoPanoramaManager::OutputMetalic->GetInt() != 0) , bOutputBaseColor(FStereoPanoramaManager::OutputBaseColor->GetInt() != 0) , bOutputAmbientOcclusion(FStereoPanoramaManager::OutputAmbientOcclusion->GetInt() != 0) , bMonoscopicMode(FStereoPanoramaManager::MonoscopicMode->GetInt() != 0)
175 Если (HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
177   Завершает вызов без значения
181 Записывает в dbgMatchCaptureSliceFovToAtlasSliceFov значение false
186 Если (bMonoscopicMode)
188   Записывает в eyeSeparation значение 0.0f
192 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
193 Объявляет — FMessageLogInitializationOptions MessageLogOptions;
194 Записывает в MessageLogOptions.bShowPages значение true
195 Записывает в MessageLogOptions.bAllowClear значение true
196 Записывает в MessageLogOptions.MaxPageCount значение 10
197 Вызывает MessageLogModule.RegisterLogListing(StereoPanoramaLogName, LOCTEXT("StereoPanoramaLogLabel", "Panoramic Capture Log"))
200 Объявляет — ConstructorHelpers::FObjectFinder<UMaterial> Tmp1(TEXT("/PanoramicCapture/Materials/WorldNormal.WorldNormal"));
201 Записывает в MaterialBlendableWorldNormal значение Tmp1.Object
203 Объявляет — ConstructorHelpers::FObjectFinder<UMaterial> Tmp2(TEXT("/PanoramicCapture/Materials/AmbientOcclusion.AmbientOcclusion"));
204 Записывает в MaterialBlendableAO значение Tmp2.Object
206 Объявляет — ConstructorHelpers::FObjectFinder<UMaterial> Tmp3(TEXT("/PanoramicCapture/Materials/BaseColor.BaseColor"));
207 Записывает в MaterialBlendableBaseColor значение Tmp3.Object
209 Объявляет — ConstructorHelpers::FObjectFinder<UMaterial> Tmp4(TEXT("/PanoramicCapture/Materials/Metallic.Metallic"));
210 Записывает в MaterialBlendableMetallic значение Tmp4.Object
212 Объявляет — ConstructorHelpers::FObjectFinder<UMaterial> Tmp5(TEXT("/PanoramicCapture/Materials/Roughness.Roughness"));
213 Записывает в MaterialBlendableRoughness значение Tmp5.Object
216 Вызывает CacheAllPostProcessVolumes()
218 Объявляет — float captureHFov = 0, captureVFov = 0;
220 Если (dbgMatchCaptureSliceFovToAtlasSliceFov)
224   Вызывает ensure(OutputBitDepth == 8 || OutputBitDepth == 32)
233   Записывает в sliceHFov значение hAngIncrement
234   Записывает в sliceVFov значение vAngIncrement
240   Записывает в captureHFov значение FStereoPanoramaManager::CaptureHorizontalFOV->GetFloat()
242   Вызывает ensure(captureHFov >= hAngIncrement)
247   Записывает в StripWidth значение SphericalAtlasWidth / NumberOfHorizontalSteps
249   Записывает в StripHeight значение StripWidth * FMath::Tan(FMath::DegreesToRadians(vAngIncrement / 2.0f)) / FMath::Tan(FMath::DegreesToRadians(hAngIncrement / 2.0f))
251   Объявляет — const FVector2D slicePlaneDim = FVector2D( 2.0f * FMath::Tan(FMath::DegreesToRadians(hAngIncrement) / 2.0f), 2.0f * FMath::Tan(FMath::DegreesToRadians(vAngIncrement) / 2.0f));
255   Объявляет — const float capturePlaneWidth = 2.0f * FMath::Tan(FMath::DegreesToRadians(captureHFov) / 2.0f);
262   Записывает в CaptureWidth значение capturePlaneWidth * StripWidth / slicePlaneDim.X
263   Записывает в CaptureHeight значение CaptureWidth * StripHeight / StripWidth
265   Записывает в captureVFov значение FMath::RadiansToDegrees(2 * FMath::Atan(FMath::Tan(FMath::DegreesToRadians(captureHFov / 2.0f)) * CaptureHeight / CaptureWidth))
270 Иначе
276   Записывает в captureVFov значение captureHFov = FStereoPanoramaManager::CaptureHorizontalFOV->GetFloat()
277   Записывает в sliceVFov значение sliceHFov = captureHFov
279   Вызывает ensure(captureHFov >= FMath::Max(hAngIncrement, vAngIncrement))
282   Объявляет — const FVector2D slicePlaneDim = FVector2D( 2.0f * FMath::Tan(FMath::DegreesToRadians(hAngIncrement) / 2.0f), 2.0f * FMath::Tan(FMath::DegreesToRadians(vAngIncrement) / 2.0f));
286   Объявляет — const FVector2D capturePlaneDim = FVector2D( 2.0f * FMath::Tan(FMath::DegreesToRadians(captureHFov) / 2.0f), 2.0f * FMath::Tan(FMath::DegreesToRadians(captureVFov) / 2.0f));
290   Записывает в CaptureHeight значение CaptureWidth = FStereoPanoramaManager::CaptureSlicePixelWidth->GetInt()
292   Записывает в StripWidth значение CaptureWidth * slicePlaneDim.X / capturePlaneDim.X
293   Записывает в StripHeight значение CaptureHeight * slicePlaneDim.Y / capturePlaneDim.Y
296   Вызывает check(StripWidth >= (SphericalAtlasWidth / NumberOfHorizontalSteps) && StripHeight >= (SphericalAtlasHeight / NumberOfVerticalSteps))
300   Обновляет StripWidth операцией += с StripWidth & 1
301   Обновляет StripHeight операцией += с StripHeight & 1
305 Записывает в UnprojectedAtlasWidth значение NumberOfHorizontalSteps * StripWidth
306 Записывает в UnprojectedAtlasHeight значение NumberOfVerticalSteps * StripHeight
311 Вызывает FSystemResolution::RequestResolutionChange(CaptureWidth, CaptureHeight, EWindowMode::Windowed)
317 Записывает в CaptureSceneComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("CaptureSceneComponent"))
318 Вызывает CaptureSceneComponent->AddToRoot()
320 Цикл — for( int CaptureIndex = 0; CaptureIndex < FStereoPanoramaManager::ConcurrentCaptures->GetInt(); CaptureIndex++ )
323   Объявляет — FString LeftCounter = FString::Printf(TEXT("LeftEyeCaptureComponent_%04d"), CaptureIndex);
324   Объявляет — USceneCaptureComponent2D* LeftEyeCaptureComponent = CreateDefaultSubobject<USceneCaptureComponent2D>(*LeftCounter);
325   Записывает в LeftEyeCaptureComponent->bTickInEditor значение false
326   Вызывает LeftEyeCaptureComponent->SetComponentTickEnabled(false)
327   Вызывает LeftEyeCaptureComponent->AttachToComponent(CaptureSceneComponent, FAttachmentTransformRules::KeepRelativeTransform)
328   Вызывает InitCaptureComponent( LeftEyeCaptureComponent, captureHFov, captureVFov)
329   Вызывает LeftEyeCaptureComponents.Add( LeftEyeCaptureComponent )
332   Объявляет — FString RightCounter = FString::Printf(TEXT("RightEyeCaptureComponent_%04d"), CaptureIndex);
333   Объявляет — USceneCaptureComponent2D* RightEyeCaptureComponent = CreateDefaultSubobject<USceneCaptureComponent2D>(*RightCounter);
334   Записывает в RightEyeCaptureComponent->bTickInEditor значение false
335   Вызывает RightEyeCaptureComponent->SetComponentTickEnabled(false)
336   Вызывает RightEyeCaptureComponent->AttachToComponent(CaptureSceneComponent, FAttachmentTransformRules::KeepRelativeTransform)
337   Вызывает InitCaptureComponent(RightEyeCaptureComponent, captureHFov, captureVFov)
338   Вызывает RightEyeCaptureComponents.Add(RightEyeCaptureComponent)
341 Записывает в CurrentStep значение 0
342 Записывает в TotalSteps значение 0
343 Записывает в FrameDescriptors значение TEXT( "FrameNumber, GameClock, TimeTaken(s)" LINE_TERMINATOR )
344 Записывает в CaptureStep значение ECaptureStep::Reset
347 Записывает в CurrentRenderPassIndex значение 0
348 Если (bOutputFinalColor)
350   Вызывает RenderPasses.Add(ERenderPass::FinalColor)
353 Если (bOutputSceneDepth)
355   Вызывает RenderPasses.Add(ERenderPass::SceneDepth)
358 Если (bOutputWorldNormal)
360   Вызывает RenderPasses.Add(ERenderPass::WorldNormal)
363 Если (bOutputRoughness)
365   Вызывает RenderPasses.Add(ERenderPass::Roughness)
368 Если (bOutputMetallic)
370   Вызывает RenderPasses.Add(ERenderPass::Metallic)
373 Если (bOutputBaseColor)
375   Вызывает RenderPasses.Add(ERenderPass::BaseColor)
378 Если (bOutputAmbientOcclusion)
380   Вызывает RenderPasses.Add(ERenderPass::AO)
384 Если (RenderPasses.Num() == 0)
386   Вызывает RenderPasses.Add(ERenderPass::FinalColor)
```

<a id="sym-304066"></a>

## USceneCapturer::GetCurrentRenderPassName

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 392 · function

```
FString USceneCapturer::GetCurrentRenderPassName()
```

AST · строки 392–407

```
394 Объявляет — FString RenderPassString;
395 Выбор ветви — switch (RenderPasses[CurrentRenderPassIndex])
397   Ветка ERenderPass::FinalColor
397     Записывает в RenderPassString значение "FinalColor"
397     Выходит из ближайшего цикла или switch — break;
398   Ветка ERenderPass::WorldNormal
398     Записывает в RenderPassString значение "WorldNormal"
398     Выходит из ближайшего цикла или switch — break;
399   Ветка ERenderPass::AO
399     Записывает в RenderPassString значение "AO"
399     Выходит из ближайшего цикла или switch — break;
400   Ветка ERenderPass::BaseColor
400     Записывает в RenderPassString значение "BaseColor"
400     Выходит из ближайшего цикла или switch — break;
401   Ветка ERenderPass::Metallic
401     Записывает в RenderPassString значение "Metallic"
401     Выходит из ближайшего цикла или switch — break;
402   Ветка ERenderPass::Roughness
402     Записывает в RenderPassString значение "Roughness"
402     Выходит из ближайшего цикла или switch — break;
403   Ветка ERenderPass::SceneDepth
403     Записывает в RenderPassString значение "SceneDepth"
403     Выходит из ближайшего цикла или switch — break;
404   Ветка default
404     Записывает в RenderPassString значение ""
404     Выходит из ближайшего цикла или switch — break;
406 Возвращает RenderPassString
```

<a id="sym-304067"></a>

## USceneCapturer::GetCurrentBlendableMaterial

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 409 · function

```
UMaterial * USceneCapturer::GetCurrentBlendableMaterial()
```

AST · строки 409–422

```
411 Объявляет — UMaterial* CurrentBlendable;
412 Выбор ветви — switch (RenderPasses[CurrentRenderPassIndex])
414   Ветка ERenderPass::WorldNormal
414     Записывает в CurrentBlendable значение MaterialBlendableWorldNormal
414     Выходит из ближайшего цикла или switch — break;
415   Ветка ERenderPass::AO
415     Записывает в CurrentBlendable значение MaterialBlendableAO
415     Выходит из ближайшего цикла или switch — break;
416   Ветка ERenderPass::BaseColor
416     Записывает в CurrentBlendable значение MaterialBlendableBaseColor
416     Выходит из ближайшего цикла или switch — break;
417   Ветка ERenderPass::Metallic
417     Записывает в CurrentBlendable значение MaterialBlendableMetallic
417     Выходит из ближайшего цикла или switch — break;
418   Ветка ERenderPass::Roughness
418     Записывает в CurrentBlendable значение MaterialBlendableRoughness
418     Выходит из ближайшего цикла или switch — break;
419   Ветка default
419     Записывает в CurrentBlendable значение NULL
419     Выходит из ближайшего цикла или switch — break;
421 Возвращает CurrentBlendable
```

<a id="sym-304068"></a>

## USceneCapturer::GetTickableGameObjectWorld

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 424 · function

```
UWorld * USceneCapturer::GetTickableGameObjectWorld() const
```

AST · строки 424–432

```
427 Если (LeftEyeCaptureComponents.Num() > 0 && IsValid(CaptureSceneComponent))
429   Возвращает CaptureSceneComponent->GetWorld()
431 Возвращает nullptr
```

<a id="sym-304069"></a>

## USceneCapturer::Reset

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 434 · function

```
void USceneCapturer::Reset()
```

AST · строки 434–460

```
437 Вызывает EnablePostProcessVolumes()
439 Цикл — for( int CaptureIndex = 0; CaptureIndex < FStereoPanoramaManager::ConcurrentCaptures->GetInt(); CaptureIndex++ )
441   Объявляет — USceneCaptureComponent2D* LeftEyeCaptureComponent = LeftEyeCaptureComponents[CaptureIndex];
442   Объявляет — USceneCaptureComponent2D* RightEyeCaptureComponent = RightEyeCaptureComponents[CaptureIndex];
444   Вызывает LeftEyeCaptureComponent->SetVisibility( false )
445   Вызывает LeftEyeCaptureComponent->SetHiddenInGame( true )
448   Вызывает LeftEyeCaptureComponent->RemoveFromRoot()
450   Вызывает RightEyeCaptureComponent->SetVisibility( false )
451   Вызывает RightEyeCaptureComponent->SetHiddenInGame( true )
454   Вызывает RightEyeCaptureComponent->RemoveFromRoot()
457 Вызывает UnprojectedLeftEyeAtlas.Empty()
458 Вызывает UnprojectedRightEyeAtlas.Empty()
459 Вызывает CaptureSceneComponent->RemoveFromRoot()
```

<a id="sym-304070"></a>

## USceneCapturer::RemoveAllBlendables

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 463 · function

```
void USceneCapturer::RemoveAllBlendables(USceneCaptureComponent2D * CaptureComponent)
```

AST · строки 463–470

```
465 Вызывает CaptureComponent->PostProcessSettings.RemoveBlendable(MaterialBlendableWorldNormal)
466 Вызывает CaptureComponent->PostProcessSettings.RemoveBlendable(MaterialBlendableAO)
467 Вызывает CaptureComponent->PostProcessSettings.RemoveBlendable(MaterialBlendableBaseColor)
468 Вызывает CaptureComponent->PostProcessSettings.RemoveBlendable(MaterialBlendableMetallic)
469 Вызывает CaptureComponent->PostProcessSettings.RemoveBlendable(MaterialBlendableRoughness)
```

<a id="sym-304071"></a>

## USceneCapturer::DisableUnsupportedPostProcesses

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 473 · function

```
void USceneCapturer::DisableUnsupportedPostProcesses(USceneCaptureComponent2D * CaptureComponent)
```

AST · строки 473–485

```
475 Записывает в CaptureComponent->PostProcessSettings.bOverride_FilmGrainIntensity значение true
476 Записывает в CaptureComponent->PostProcessSettings.FilmGrainIntensity значение 0.0f
477 Записывает в CaptureComponent->PostProcessSettings.bOverride_MotionBlurAmount значение true
478 Записывает в CaptureComponent->PostProcessSettings.MotionBlurAmount значение 0.0f
479 Записывает в CaptureComponent->PostProcessSettings.bOverride_ScreenSpaceReflectionIntensity значение true
480 Записывает в CaptureComponent->PostProcessSettings.ScreenSpaceReflectionIntensity значение 0.0f
481 Записывает в CaptureComponent->PostProcessSettings.bOverride_VignetteIntensity значение true
482 Записывает в CaptureComponent->PostProcessSettings.VignetteIntensity значение 0.0f
483 Записывает в CaptureComponent->PostProcessSettings.bOverride_LensFlareIntensity значение true
484 Записывает в CaptureComponent->PostProcessSettings.LensFlareIntensity значение 0.0f
```

<a id="sym-304072"></a>

## USceneCapturer::CacheAllPostProcessVolumes

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 488 · function

```
void USceneCapturer::CacheAllPostProcessVolumes()
```

AST · строки 488–500

```
490 Объявляет — TArray<AActor*> AllActors;
491 Вызывает UGameplayStatics::GetAllActorsOfClass(GetWorld(), APostProcessVolume::StaticClass(), AllActors)
492 Перебор — for (AActor* pp : AllActors)
494   Объявляет — APostProcessVolume * PPVolumeObject = CastChecked<APostProcessVolume>(pp);
495   Объявляет — FPostProcessVolumeData PPVolumeData;
496   Записывает в PPVolumeData.Object значение PPVolumeObject
497   Записывает в PPVolumeData.WasEnabled значение PPVolumeObject->bEnabled
498   Вызывает PPVolumeArray.Add(PPVolumeData)
```

<a id="sym-304073"></a>

## USceneCapturer::EnablePostProcessVolumes

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 503 · function

```
void USceneCapturer::EnablePostProcessVolumes()
```

AST · строки 503–509

```
505 Перебор — for (FPostProcessVolumeData &PPVolume : PPVolumeArray)
507   Записывает в PPVolume.Object->bEnabled значение PPVolume.WasEnabled
```

<a id="sym-304074"></a>

## USceneCapturer::DisableAllPostProcessVolumes

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 512 · function

```
void USceneCapturer::DisableAllPostProcessVolumes()
```

AST · строки 512–518

```
514 Перебор — for (FPostProcessVolumeData &PPVolume : PPVolumeArray)
516   Записывает в PPVolume.Object->bEnabled значение false
```

<a id="sym-304075"></a>

## USceneCapturer::SetCaptureComponentRequirements

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 521 · function

```
void USceneCapturer::SetCaptureComponentRequirements(int32 CaptureIndex)
```

AST · строки 521–576

```
524 Вызывает RemoveAllBlendables(LeftEyeCaptureComponents[CaptureIndex])
525 Вызывает RemoveAllBlendables(RightEyeCaptureComponents[CaptureIndex])
528 Если (RenderPasses[CurrentRenderPassIndex] == ERenderPass::FinalColor)
530   Записывает в LeftEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение false
531   Записывает в LeftEyeCaptureComponents[CaptureIndex]->CaptureSource значение ESceneCaptureSource::SCS_FinalColorLDR
532   Записывает в RightEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение false
533   Записывает в RightEyeCaptureComponents[CaptureIndex]->CaptureSource значение ESceneCaptureSource::SCS_FinalColorLDR
536   Объявляет — FVector CameraPosition = CapturePlayerController->PlayerCameraManager->GetCameraLocation();
537   Перебор — for (FPostProcessVolumeData &PPVolume : PPVolumeArray)
539     Объявляет — FBoxSphereBounds bounds = PPVolume.Object->GetBounds();
540     Объявляет — FBox BB = bounds.GetBox();
541     Если (BB.IsInsideOrOn(CameraPosition))
544       Если (PPVolume.Object->bEnabled && PPVolume.Object->Settings.WeightedBlendables.Array.Num() > 0)
546         Записывает в LeftEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение true
547         Записывает в RightEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение true
555 Если (RenderPasses[CurrentRenderPassIndex] == ERenderPass::SceneDepth)
557   Записывает в LeftEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение false
558   Записывает в LeftEyeCaptureComponents[CaptureIndex]->CaptureSource значение ESceneCaptureSource::SCS_DeviceDepth
559   Записывает в RightEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение false
560   Записывает в RightEyeCaptureComponents[CaptureIndex]->CaptureSource значение ESceneCaptureSource::SCS_DeviceDepth
564 Если (RenderPasses[CurrentRenderPassIndex] < ERenderPass::FinalColor)
566   Записывает в LeftEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение true
567   Записывает в LeftEyeCaptureComponents[CaptureIndex]->CaptureSource значение ESceneCaptureSource::SCS_FinalColorLDR
568   Вызывает LeftEyeCaptureComponents[CaptureIndex]->PostProcessSettings.AddBlendable(GetCurrentBlendableMaterial(), 1.0f)
569   Записывает в RightEyeCaptureComponents[CaptureIndex]->bCaptureEveryFrame значение true
570   Записывает в RightEyeCaptureComponents[CaptureIndex]->CaptureSource значение ESceneCaptureSource::SCS_FinalColorLDR
571   Вызывает RightEyeCaptureComponents[CaptureIndex]->PostProcessSettings.AddBlendable(GetCurrentBlendableMaterial(), 1.0f)
574 Вызывает DisableUnsupportedPostProcesses(LeftEyeCaptureComponents[CaptureIndex])
575 Вызывает DisableUnsupportedPostProcesses(RightEyeCaptureComponents[CaptureIndex])
```

<a id="sym-304076"></a>

## USceneCapturer::SetPositionAndRotation

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 579 · function

```
void USceneCapturer::SetPositionAndRotation(int32 CurrentHorizontalStep,int32 CurrentVerticalStep,int32 CaptureIndex)
```

AST · строки 579–625

```
582 Объявляет — FRotator Rotation = FRotator(90.0f - 1.0f * CurrentVerticalStep * vAngIncrement, 180.0f + CurrentHorizontalStep * hAngIncrement, 0);
584 Записывает в Rotation значение Rotation.Clamp()
586 Объявляет — FVector Offset( 0.0f, eyeSeparation / 2.0f, 0.0f );
587 Если (dbgDisableOffsetRotation)
591   Объявляет — const auto rotAngleOffset = FRotator::ClampAxis(Rotation.Yaw - StartRotation.Yaw);
592   Объявляет — float eyeSeparationDampeningFactor = 1.0f;
593   Если (rotAngleOffset <= 90.0f)
595     Записывает в eyeSeparationDampeningFactor значение FMath::Lerp(1.0f, 0.0f, rotAngleOffset / 90.0f)
597   Иначе
597     Если (rotAngleOffset <= 270.0f)
599       Записывает в eyeSeparationDampeningFactor значение 0.0f
601     Иначе
603       Записывает в eyeSeparationDampeningFactor значение FMath::Lerp(0.0f, 1.0f, (rotAngleOffset - 270.0f) / 90.0f)
606   Записывает в Offset значение StartRotation.RotateVector(Offset * eyeSeparationDampeningFactor)
608 Иначе
610   Записывает в Offset значение Rotation.RotateVector(Offset)
616 Вызывает LeftEyeCaptureComponents[CaptureIndex]->SetRelativeLocationAndRotation( -1.0f * Offset, Rotation )
617 Вызывает LeftEyeCaptureComponents[CaptureIndex]->CaptureSceneDeferred()
620 Если (!bMonoscopicMode)
622   Вызывает RightEyeCaptureComponents[CaptureIndex]->SetRelativeLocationAndRotation(1.0f * Offset, Rotation)
623   Вызывает RightEyeCaptureComponents[CaptureIndex]->CaptureSceneDeferred()
```

<a id="sym-304077"></a>

## USceneCapturer::ValidateParameters

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 627 · function

```
void USceneCapturer::ValidateParameters()
```

AST · строки 627–734

```
629 Записывает в ErrorFound значение false
631 Объявляет — FFormatNamedArguments Args;
632 Вызывает Args.Add(TEXT("CaptureWidth"), CaptureWidth)
633 Вызывает Args.Add(TEXT("CaptureHeight"), CaptureHeight)
634 Вызывает Args.Add(TEXT("SphericalAtlasWidth"), SphericalAtlasWidth)
635 Вызывает Args.Add(TEXT("SphericalAtlasHeight"), SphericalAtlasHeight)
636 Вызывает Args.Add(TEXT("UnprojectedAtlasWidth"), UnprojectedAtlasWidth)
637 Вызывает Args.Add(TEXT("UnprojectedAtlasHeight"), UnprojectedAtlasHeight)
638 Вызывает Args.Add(TEXT("StripWidth"), StripWidth)
639 Вызывает Args.Add(TEXT("StripHeight"), StripHeight)
640 Вызывает Args.Add(TEXT("NumberOfHorizontalSteps"), NumberOfHorizontalSteps)
641 Вызывает Args.Add(TEXT("NumberOfVerticalSteps"), NumberOfVerticalSteps)
642 Вызывает Args.Add(TEXT("vAngIncrement"), vAngIncrement)
643 Вызывает Args.Add(TEXT("hAngIncrement"), hAngIncrement)
647 Объявляет — int32 Index = OutputDir.Find(TEXT(":"), ESearchCase::CaseSensitive);
648 Объявляет — FString Drive = OutputDir.Left(Index + 1);
649 Если (!Drive.IsEmpty() && FPaths::IsDrive(Drive))
651   Если (!FPaths::DirectoryExists(Drive + FGenericPlatformMisc::GetDefaultPathSeparator()))
653     Записывает в ErrorFound значение true
654     Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Error, LOCTEXT("ValidationError_MissingOutputDirectory", "The output directory's drive doesn't exists. Plese set SP.OutputDir with a valid path. Skipping renders..."))
659 Если (MaterialBlendableAO == NULL || MaterialBlendableBaseColor == NULL || MaterialBlendableMetallic == NULL || MaterialBlendableRoughness == NULL || MaterialBlendableWorldNormal == NULL)
661   Записывает в ErrorFound значение true
662   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Error, LOCTEXT("ValidationError_MissingBlendableMaterials", "Missing blendable materials. Skipping renders..."))
666 Если ((int32)(NumberOfHorizontalSteps * hAngIncrement) != 360)
668   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidHorizonalAngularStep", "Horizontal angular step {hAngIncrement} is not a factor of 360! This will lead to a seam between the start and end points"), Args))
671 Если ((int32)((NumberOfVerticalSteps - 1) * vAngIncrement) != 180)
673   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidVerticalAngularStep", "Vertical angular step {vAngIncrement} is not a factor of 180! This will lead to a seam between the start and end points"), Args))
676 Записывает в TotalSteps значение NumberOfHorizontalSteps * NumberOfVerticalSteps
677 Если ((SphericalAtlasWidth & 1) != 0)
679   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidAtlasWidth", "The Atlas Width {SphericalAtlasWidth} must be even! Otherwise the Atlas height will not divide evenly."), Args))
683 Если ((StripWidth & 1) != 0)
685   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidStripWidth", "Strip width {StripWidth} needs to be even to avoid bad offsets"), Args))
688 Если ((StripHeight & 1) != 0)
690   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidStripHeight", "Strip height {StripHeight} needs to be even to avoid bad offsets"), Args))
694 Если (CaptureWidth % 2 != 0)
696   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidCaptureWidth", "The {CaptureWidth} needs to be an even number"), Args))
699 Если (CaptureHeight % 2 != 0)
701   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, FText::Format(LOCTEXT("ValidationWarning_InvalidCaptureHeight", "The {CaptureHeight} needs to be an even number"), Args))
717 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("ValidationInfo_PanoramicScreenshotParams", "Panoramic screenshot parameters"))
719 Если (bMonoscopicMode)
721   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("ValidationInfo_MonoscopicMode", " ... In Monoscopic mode"))
723 Иначе
725   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("ValidationInfo_StereoscopicMode", " ... In Stereoscopic mode"))
728 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("ValidationInfo_CaptureSize", " ... capture size: {CaptureWidth} x {CaptureHeight}"), Args))
729 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("ValidationInfo_SphericalAtlasSize", " ... spherical atlas size: {SphericalAtlasWidth} x {SphericalAtlasHeight}"), Args))
730 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("ValidationInfo_IntermediateAtlasSize", " ... intermediate atlas size: {UnprojectedAtlasWidth} x {UnprojectedAtlasHeight}"), Args))
731 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("ValidationInfo_StripSize", " ... strip size: {StripWidth} x {StripHeight}"), Args))
732 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("ValidationInfo_NumHorizonalSteps", " ... horizontal steps: {NumberOfHorizontalSteps} at {hAngIncrement} degrees"), Args))
733 Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("ValidationInfo_NumVerticalSteps", " ... vertical steps: {NumberOfVerticalSteps} at {vAngIncrement} degrees"), Args))
```

<a id="sym-304078"></a>

## USceneCapturer::SetInitialState

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 736 · function

```
void USceneCapturer::SetInitialState(int32 InStartFrame,int32 InEndFrame,FStereoCaptureDoneDelegate & InStereoCaptureDoneDelegate)
```

AST · строки 736–785

```
738 Если ( bIsTicking )
740   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, LOCTEXT("InitialStateWarning_AlreadyCapturing", "Already capturing a scene; concurrent captures are not allowed"))
741   Завершает вызов без значения
744 Записывает в CapturePlayerController значение UGameplayStatics::GetPlayerController(GetWorld(), 0 )
745 Записывает в CaptureGameMode значение UGameplayStatics::GetGameMode(GetWorld())
747 Если ( CaptureGameMode == NULL || CapturePlayerController == NULL )
749   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, LOCTEXT("InitialStateWarning_MissingGameModeOrPC", "Missing GameMode or PlayerController"))
750   Завершает вызов без значения
754 Вызывает ValidateParameters()
757 Записывает в StartFrame значение InStartFrame
758 Записывает в EndFrame значение InEndFrame
759 Записывает в CurrentFrameCount значение 0
760 Записывает в CurrentStep значение 0
761 Записывает в CaptureStep значение ECaptureStep::Unpause
762 Записывает в CurrentRenderPassIndex значение 0
764 Записывает в Timestamp значение FString::Printf( TEXT( "%s" ), *FDateTime::Now().ToString() )
769 Вызывает check( UnprojectedAtlasWidth * UnprojectedAtlasHeight <= MAX_int32 )
770 Вызывает UnprojectedLeftEyeAtlas.AddUninitialized( UnprojectedAtlasWidth * UnprojectedAtlasHeight )
771 Вызывает UnprojectedRightEyeAtlas.AddUninitialized( UnprojectedAtlasWidth * UnprojectedAtlasHeight )
773 Записывает в StartTime значение FDateTime::UtcNow()
774 Записывает в OverallStartTime значение StartTime
775 Записывает в bIsTicking значение true
777 Записывает в StereoCaptureDoneDelegate значение InStereoCaptureDoneDelegate
780 Если (FMessageLog(StereoPanoramaLogName).NumMessages(EMessageSeverity::Error) > 0)
782   Вызывает FMessageLog(StereoPanoramaLogName).Open()
```

<a id="sym-304079"></a>

## USceneCapturer::CopyToUnprojAtlas

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 787 · function

```
void USceneCapturer::CopyToUnprojAtlas(int32 CurrentHorizontalStep,int32 CurrentVerticalStep,TArray<FLinearColor> & Atlas,TArray<FLinearColor> & SurfaceData)
```

AST · строки 787–799

```
789 Объявляет — int32 XOffset = StripWidth * CurrentHorizontalStep;
790 Объявляет — int32 YOffset = StripHeight * CurrentVerticalStep;
792 Объявляет — int32 StripSize = StripWidth * sizeof(FLinearColor);
793 Цикл — for (int32 Y = 0; Y < StripHeight; Y++)
795   Объявляет — void* Destination = &Atlas[( ( Y + YOffset ) * UnprojectedAtlasWidth ) + XOffset];
796   Объявляет — void* Source = &SurfaceData[StripWidth * Y];
797   Вызывает FMemory::Memcpy( Destination, Source, StripSize )
```

<a id="sym-304080"></a>

## USceneCapturer::SaveAtlas

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 801 · function

```
TArray<FLinearColor> USceneCapturer::SaveAtlas(FString Folder,const TArray<FLinearColor> & SurfaceData)
```

AST · строки 801–993

```
803 Вызывает SCOPE_CYCLE_COUNTER(STAT_SPSavePNG)
805 Объявляет — TArray<FLinearColor> SphericalAtlas;
806 Вызывает SphericalAtlas.AddZeroed(SphericalAtlasWidth * SphericalAtlasHeight)
808 Объявляет — const FVector2D slicePlaneDim = FVector2D( 2.0f * FMath::Tan(FMath::DegreesToRadians(sliceHFov) / 2.0f), 2.0f * FMath::Tan(FMath::DegreesToRadians(sliceVFov) / 2.0f));
818 Вызывает SCOPE_CYCLE_COUNTER(STAT_SPSampleSpherical)
820 Объявляет — const FDateTime SamplingStartTime = FDateTime::UtcNow();
821 Цикл — for (int32 y = 0; y < SphericalAtlasHeight; y++)
823   Цикл — for (int32 x = 0; x < SphericalAtlasWidth; x++)
825     Объявляет — FLinearColor samplePixelAccum = FLinearColor(0, 0, 0, 0);
829     Объявляет — const SamplingPattern& ssPattern = g_ssPatterns[SSMethod];
831     Цикл — for (int32 SampleCount = 0; SampleCount < ssPattern.numSamples; SampleCount++)
833       Объявляет — const float sampleU = ((float)x + ssPattern.ssOffsets[SampleCount].X) / SphericalAtlasWidth;
834       Объявляет — const float sampleV = ((float)y + ssPattern.ssOffsets[SampleCount].Y) / SphericalAtlasHeight;
836       Объявляет — const float sampleTheta = sampleU * 360.0f;
837       Объявляет — const float samplePhi = sampleV * 180.0f;
839       Объявляет — const FVector sampleDir = FVector( FMath::Sin(FMath::DegreesToRadians(samplePhi)) * FMath::Cos(FMath::DegreesToRadians(sampleTheta)), FMath::Sin(FMath::DegreesToRadians(samplePhi)) * FMath::Sin(FMath::DegreesToRadians(sampleTheta)), FMath::Cos(FMath::DegreesToRadians(samplePhi)));
844       Объявляет — const int32 sliceXIndex = FMath::TruncToInt(FRotator::ClampAxis(sampleTheta + hAngIncrement / 2.0f) / hAngIncrement);
845       Объявляет — int32 sliceYIndex = 0;
849       Объявляет — float largestCosAngle = 0;
850       Цикл — for (int VerticalStep = 0; VerticalStep < NumberOfVerticalSteps; VerticalStep++)
852         Объявляет — const FVector2D sliceCenterThetaPhi = FVector2D( hAngIncrement * sliceXIndex, vAngIncrement * VerticalStep);
857         Объявляет — const FVector sliceDir = FVector( FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)) * FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.X)), FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)) * FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.X)), FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)));
862         Объявляет — const float cosAngle = sampleDir | sliceDir;
864         Если (cosAngle > largestCosAngle)
866           Записывает в largestCosAngle значение cosAngle
867           Записывает в sliceYIndex значение VerticalStep
873       Объявляет — const FVector2D sliceCenterThetaPhi = FVector2D( hAngIncrement * sliceXIndex, vAngIncrement * sliceYIndex);
881       Объявляет — const FVector sliceDir = FVector( FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)) * FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.X)), FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)) * FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.X)), FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)));
886       Объявляет — const FPlane slicePlane = FPlane(sliceDir, -sliceDir);
889       Объявляет — const FVector slicePlanePhiTangent = FVector( FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)) * FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.X)), FMath::Cos(FMath::DegreesToRadians(sliceCenterThetaPhi.Y)) * FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.X)), -FMath::Sin(FMath::DegreesToRadians(sliceCenterThetaPhi.Y))).GetSafeNormal();
895       Объявляет — const FVector slicePlaneThetaTangent = (sliceDir ^ slicePlanePhiTangent).GetSafeNormal();
901       Вызывает check(!slicePlaneThetaTangent.IsZero() && !slicePlanePhiTangent.IsZero())
903       Объявляет — const double t = (double)-slicePlane.W / (sampleDir | sliceDir);
904       Объявляет — const FVector sliceIntersection = FVector(t * sampleDir.X, t * sampleDir.Y, t * sampleDir.Z);
908       Объявляет — const float sliceU = (sliceIntersection | slicePlaneThetaTangent) / slicePlaneDim.X;
909       Объявляет — const float sliceV = (sliceIntersection | slicePlanePhiTangent) / slicePlaneDim.Y;
911       Вызывает check(sliceU >= -(0.5f + KINDA_SMALL_NUMBER) && sliceU <= (0.5f + KINDA_SMALL_NUMBER))
914       Вызывает check(sliceV >= -(0.5f + KINDA_SMALL_NUMBER) && sliceV <= (0.5f + KINDA_SMALL_NUMBER))
918       Объявляет — const int32 slicePixelX = FMath::TruncToInt(dbgMatchCaptureSliceFovToAtlasSliceFov ? sliceU * StripWidth : sliceU * CaptureWidth);
919       Объявляет — const int32 slicePixelY = FMath::TruncToInt(dbgMatchCaptureSliceFovToAtlasSliceFov ? sliceV * StripHeight : sliceV * CaptureHeight);
921       Объявляет — FLinearColor slicePixelSample;
923       Если (bEnableBilerp)
926         Объявляет — const int32 sliceCenterPixelX = (sliceXIndex + 0.5f) * StripWidth;
927         Объявляет — const int32 sliceCenterPixelY = (sliceYIndex + 0.5f) * StripHeight;
929         Объявляет — const FIntPoint atlasSampleTL(sliceCenterPixelX + FMath::Clamp(slicePixelX, -StripWidth / 2, StripWidth / 2), sliceCenterPixelY + FMath::Clamp(slicePixelY, -StripHeight / 2, StripHeight / 2));
930         Объявляет — const FIntPoint atlasSampleTR(sliceCenterPixelX + FMath::Clamp(slicePixelX + 1, -StripWidth / 2, StripWidth / 2), sliceCenterPixelY + FMath::Clamp(slicePixelY, -StripHeight / 2, StripHeight / 2));
931         Объявляет — const FIntPoint atlasSampleBL(sliceCenterPixelX + FMath::Clamp(slicePixelX, -StripWidth / 2, StripWidth / 2), sliceCenterPixelY + FMath::Clamp(slicePixelY + 1, -StripHeight / 2, StripHeight / 2));
932         Объявляет — const FIntPoint atlasSampleBR(sliceCenterPixelX + FMath::Clamp(slicePixelX + 1, -StripWidth / 2, StripWidth / 2), sliceCenterPixelY + FMath::Clamp(slicePixelY + 1, -StripHeight / 2, StripHeight / 2));
934         Объявляет — const FLinearColor pixelColorTL = SurfaceData[atlasSampleTL.Y * UnprojectedAtlasWidth + atlasSampleTL.X];
935         Объявляет — const FLinearColor pixelColorTR = SurfaceData[atlasSampleTR.Y * UnprojectedAtlasWidth + atlasSampleTR.X];
936         Объявляет — const FLinearColor pixelColorBL = SurfaceData[atlasSampleBL.Y * UnprojectedAtlasWidth + atlasSampleBL.X];
937         Объявляет — const FLinearColor pixelColorBR = SurfaceData[atlasSampleBR.Y * UnprojectedAtlasWidth + atlasSampleBR.X];
939         Объявляет — const float fracX = FMath::Frac(dbgMatchCaptureSliceFovToAtlasSliceFov ? sliceU * StripWidth : sliceU * CaptureWidth);
940         Объявляет — const float fracY = FMath::Frac(dbgMatchCaptureSliceFovToAtlasSliceFov ? sliceV * StripHeight : sliceV * CaptureHeight);
943         Записывает в slicePixelSample значение FMath::BiLerp(pixelColorTL, pixelColorTR, pixelColorBL, pixelColorBR, fracX, fracY)
945       Иначе
947         Объявляет — const int32 sliceCenterPixelX = (sliceXIndex + 0.5f) * StripWidth;
948         Объявляет — const int32 sliceCenterPixelY = (sliceYIndex + 0.5f) * StripHeight;
950         Объявляет — const int32 atlasSampleX = sliceCenterPixelX + slicePixelX;
951         Объявляет — const int32 atlasSampleY = sliceCenterPixelY + slicePixelY;
954         Записывает в slicePixelSample значение SurfaceData[atlasSampleY * UnprojectedAtlasWidth + atlasSampleX]
958       Обновляет samplePixelAccum операцией += с slicePixelSample
961     Записывает в SphericalAtlas[y * SphericalAtlasWidth + x] значение samplePixelAccum / ssPattern.numSamples
964     Если (bForceAlpha)
966       Записывает в SphericalAtlas[y * SphericalAtlasWidth + x].A значение 1.0f
972 Цикл — for (int32 y = 0; y < SphericalAtlasHeight; y++)
974   Записывает в SphericalAtlas[y * SphericalAtlasWidth + (SphericalAtlasWidth - 1)] значение SphericalAtlas[y * SphericalAtlasWidth + 0]
977 Объявляет — const FTimespan SamplingDuration = FDateTime::UtcNow() - SamplingStartTime;
981 Если (FStereoPanoramaManager::GenerateDebugImages->GetInt() != 0)
983   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
984   Объявляет — FString FrameStringUnprojected = FString::Printf(TEXT("%s_%05d_Unprojected.png"), *Folder, CurrentFrameCount);
985   Объявляет — FString AtlasNameUnprojected = OutputDir / Timestamp / FrameStringUnprojected;
986   Вызывает ImageWrapper->SetRaw(SurfaceData.GetData(), SurfaceData.GetAllocatedSize(), UnprojectedAtlasWidth, UnprojectedAtlasHeight, ERGBFormat::BGRA, 32)
987   Объявляет — const TArray64<uint8> PNGDataUnprojected = ImageWrapper->GetCompressed(100);
988   Вызывает FFileHelper::SaveArrayToFile(PNGDataUnprojected, *AtlasNameUnprojected)
989   Вызывает ImageWrapper.Reset()
992 Возвращает SphericalAtlas
```

<a id="sym-304081"></a>

## USceneCapturer::CaptureComponent

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 996 · function

```
void USceneCapturer::CaptureComponent(int32 CurrentHorizontalStep,int32 CurrentVerticalStep,FString Folder,USceneCaptureComponent2D * CaptureComponent,TArray<FLinearColor> & Atlas)
```

AST · строки 996–1089

```
998 Объявляет — TArray<FLinearColor> SurfaceData;
1001 Вызывает SCOPE_CYCLE_COUNTER(STAT_SPReadStrip)
1003 Объявляет — FTextureRenderTargetResource* RenderTarget = CaptureComponent->TextureTarget->GameThread_GetRenderTargetResource();
1004 Объявляет — int32 CenterX = CaptureWidth / 2;
1005 Объявляет — int32 CenterY = CaptureHeight / 2;
1007 Вызывает SurfaceData.AddUninitialized(StripWidth * StripHeight)
1010 Объявляет — FIntRect Area(CenterX - (StripWidth / 2), CenterY - (StripHeight / 2), CenterX + (StripWidth / 2), CenterY + (StripHeight / 2));
1011 Объявляет — FReadSurfaceDataFlags readSurfaceDataFlags = FReadSurfaceDataFlags();
1013 Вызывает RenderTarget->ReadLinearColorPixelsPtr(SurfaceData.GetData(), readSurfaceDataFlags, Area)
1017 Если (RenderPasses[CurrentRenderPassIndex] == ERenderPass::SceneDepth)
1020   Перебор — for (FLinearColor& Color : SurfaceData)
1022     Записывает в Color.R значение 1.0f - (Color.R + (Color.G / 255.0f) + (Color.B / 65025.0f) + (Color.A / 16581375.0f))
1023     Записывает в Color.R значение FMath::Pow(Color.R, 0.4545f)
1024     Записывает в Color.G значение Color.R
1025     Записывает в Color.B значение Color.R
1026     Записывает в Color.A значение 1.0f
1031 Вызывает CopyToUnprojAtlas(CurrentHorizontalStep, CurrentVerticalStep, Atlas, SurfaceData)
1034 Если (FStereoPanoramaManager::GenerateDebugImages->GetInt() != 0)
1036   Вызывает SCOPE_CYCLE_COUNTER(STAT_SPSavePNG)
1039   Объявляет — FString TickString = FString::Printf(TEXT("_%05d_%04d_%04d"), CurrentFrameCount, CurrentHorizontalStep, CurrentVerticalStep);
1040   Объявляет — FString CaptureName = OutputDir / Timestamp / Folder / TickString + TEXT(".png");
1043   Если (FStereoPanoramaManager::GenerateDebugImages->GetInt() == 2)
1046     Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
1048     Объявляет — TArray<FLinearColor> SurfaceDataWhole;
1049     Вызывает SurfaceDataWhole.AddUninitialized(CaptureWidth * CaptureHeight)
1052     Объявляет — FTextureRenderTargetResource* RenderTarget = CaptureComponent->TextureTarget->GameThread_GetRenderTargetResource();
1054     Вызывает RenderTarget->ReadLinearColorPixelsPtr(SurfaceData.GetData(), FReadSurfaceDataFlags())
1057     Если (bForceAlpha)
1059       Перебор — for (FLinearColor& Color : SurfaceDataWhole)
1061         Записывает в Color.A значение 1.0f
1065     Вызывает ImageWrapper->SetRaw(SurfaceDataWhole.GetData(), SurfaceDataWhole.GetAllocatedSize(), CaptureWidth, CaptureHeight, ERGBFormat::BGRA, 32)
1066     Объявляет — const TArray64<uint8> PNGData = ImageWrapper->GetCompressed(100);
1068     Вызывает FFileHelper::SaveArrayToFile(PNGData, *CaptureName)
1069     Вызывает ImageWrapper.Reset()
1071   Иначе
1073     Если (bForceAlpha)
1075       Перебор — for (FLinearColor& Color : SurfaceData)
1077         Записывает в Color.A значение 1.0f
1081     Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
1082     Вызывает ImageWrapper->SetRaw(SurfaceData.GetData(), SurfaceData.GetAllocatedSize(), StripWidth, StripHeight, ERGBFormat::BGRA, 32)
1083     Объявляет — const TArray64<uint8> PNGData = ImageWrapper->GetCompressed(100);
1085     Вызывает FFileHelper::SaveArrayToFile(PNGData, *CaptureName)
1086     Вызывает ImageWrapper.Reset()
```

<a id="sym-304082"></a>

## USceneCapturer::Tick

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 1095 · function

```
void USceneCapturer::Tick(float DeltaTime)
```

AST с фрагментами · строки 1095–1360

```
1098 Если (ErrorFound)
1100   Записывает в bIsTicking значение false
1103 Если ( !bIsTicking )
1105   Завершает вызов без значения
1108 Если ( CurrentFrameCount < StartFrame )
1111   Операция — CurrentFrameCount++
1112   Записывает в CaptureStep значение ECaptureStep::Pause
1114 Иначе
1114   Если ( CurrentStep < TotalSteps )
1116     Если (CaptureStep == ECaptureStep::Unpause)
1118       Вызывает FlushRenderingCommands()
1119       Вызывает CaptureGameMode->ClearPause()
1121       Записывает в CaptureStep значение ECaptureStep::Pause
1122       Вызывает FlushRenderingCommands()
1124     Иначе
1124       Если (CaptureStep == ECaptureStep::Pause)
1126         Вызывает FlushRenderingCommands()
1129         Если (!CaptureGameMode)
1131           Завершает вызов без значения
1134         Вызывает CaptureGameMode->SetPause(CapturePlayerController)
1136         Записывает в CaptureStep значение ECaptureStep::SetStartPosition
1137         Вызывает FlushRenderingCommands()
1139       Иначе
1139         Если (CaptureStep == ECaptureStep::SetStartPosition)
1142           Вызывает ENQUEUE_RENDER_COMMAND(SceneCapturer_HeartbeatTickTickables)( [](FRHICommandListImmediate& RHICmdList) { TickRenderingTickables(RHICmdList); })
1148           Вызывает FlushRenderingCommands()
1150           Объявляет — FRotator Rotation;
1151           Вызывает CapturePlayerController->GetPlayerViewPoint(StartLocation, Rotation)
1153           Записывает в Rotation значение FRotator( (UseCameraRotation & 1) ? Rotation.Pitch : 0.0f , (UseCameraRotation & 2) ? Rotation.Yaw : 0.0f , (UseCameraRotation & 4) ? Rotation.Roll : 0.0f )
1158           Записывает в Rotation.Yaw значение (bOverrideInitialYaw) ? ForcedInitialYaw : Rotation.Yaw
1159           Записывает в StartRotation значение Rotation
1162           Вызывает CaptureSceneComponent->SetWorldLocationAndRotation(StartLocation, Rotation)
1165           Цикл — for (int32 CaptureIndex = 0; CaptureIndex < FStereoPanoramaManager::ConcurrentCaptures->GetInt(); CaptureIndex++)
1167             Вызывает SetCaptureComponentRequirements(CaptureIndex)
1170           Объявляет — FString CurrentPassName = GetCurrentRenderPassName();
1171           Объявляет — FString Msg = FString("Processing pass: " + CurrentPassName);
1172           Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::FromString(Msg))
1174           Если (RenderPasses[CurrentRenderPassIndex] != ERenderPass::FinalColor)
1176             Вызывает DisableAllPostProcessVolumes()
1178           Иначе
1180             Вызывает EnablePostProcessVolumes()
1183           Записывает в CaptureStep значение ECaptureStep::SetPosition
1184           Вызывает FlushRenderingCommands()
1186         Иначе
1186           Если (CaptureStep == ECaptureStep::SetPosition)
1188             Вызывает FlushRenderingCommands()
1189             Цикл — for (int32 CaptureIndex = 0; CaptureIndex < FStereoPanoramaManager::ConcurrentCaptures->GetInt(); CaptureIndex++)
1191               Объявляет — int32 CurrentHorizontalStep;
1192               Объявляет — int32 CurrentVerticalStep;
1193               Если (GetComponentSteps(CurrentStep + CaptureIndex, CurrentHorizontalStep, CurrentVerticalStep))
1195                 Вызывает SetPositionAndRotation(CurrentHorizontalStep, CurrentVerticalStep, CaptureIndex)
1199             Записывает в CaptureStep значение ECaptureStep::Read
1200             Вызывает FlushRenderingCommands()
1202           Иначе
1202             Если (CaptureStep == ECaptureStep::Read)
1204               Вызывает FlushRenderingCommands()
1205               Цикл — for (int32 CaptureIndex = 0; CaptureIndex < FStereoPanoramaManager::ConcurrentCaptures->GetInt(); CaptureIndex++)
1207                 Объявляет — int32 CurrentHorizontalStep;
1208                 Объявляет — int32 CurrentVerticalStep;
1209                 Если (GetComponentSteps(CurrentStep, CurrentHorizontalStep, CurrentVerticalStep))
1211                   Вызывает CaptureComponent(CurrentHorizontalStep, CurrentVerticalStep, TEXT("Left"), LeftEyeCaptureComponents[CaptureIndex], UnprojectedLeftEyeAtlas)
1212                   Если (!bMonoscopicMode)
1214                     Вызывает CaptureComponent(CurrentHorizontalStep, CurrentVerticalStep, TEXT("Right"), RightEyeCaptureComponents[CaptureIndex], UnprojectedRightEyeAtlas)
1216                   Операция — CurrentStep++
1220               Записывает в CaptureStep значение ECaptureStep::SetPosition
1221               Вызывает FlushRenderingCommands()
1223             Иначе
1228   Иначе
1230     Объявляет — TArray<FLinearColor> SphericalLeftEyeAtlas = SaveAtlas(TEXT("Left"), UnprojectedLeftEyeAtlas);
1231     Объявляет — TArray<FLinearColor> SphericalRightEyeAtlas;
1233     Если (CombineAtlasesOnOutput)
1235       Объявляет — TArray<FLinearColor> CombinedAtlas;
1236       Вызывает CombinedAtlas.Append(SphericalLeftEyeAtlas)
1237       Объявляет — int32 EyeCount = 1;
1240       Если (!bMonoscopicMode)
1242         Записывает в SphericalRightEyeAtlas значение SaveAtlas(TEXT("Right"), UnprojectedRightEyeAtlas)
1243         Вызывает CombinedAtlas.Append(SphericalRightEyeAtlas)
1244         Операция — EyeCount++
1248       Объявляет — FString RenderPassString = GetCurrentRenderPassName();
1251       Если (OutputBitDepth == 8 && RenderPasses[CurrentRenderPassIndex] != ERenderPass::SceneDepth)
1254         Объявляет — TArray<FColor> CombinedAtlas8bit;
1255         Вызывает CombinedAtlas8bit.Empty( CombinedAtlas.Num() )
1256         Перебор — for (FLinearColor& Color : CombinedAtlas)
1258           Вызывает CombinedAtlas8bit.Add( Color.QuantizeRound() )
1262         Объявляет — FString FrameString = FString::Printf(TEXT("Frame_%05d_%s.png"), CurrentFrameCount, *RenderPassString);
1263         Объявляет — FString AtlasName = OutputDir / Timestamp / RenderPassString / FrameString;
1264         Объявляет — FString Msg = FString("Writing file: " + AtlasName);
1265         Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::FromString(Msg))
1268         Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
1269         Вызывает ImageWrapper->SetRaw(CombinedAtlas8bit.GetData(), CombinedAtlas8bit.GetAllocatedSize(), SphericalAtlasWidth, SphericalAtlasHeight * EyeCount, ERGBFormat::BGRA, 8)
1270         Объявляет — const TArray64<uint8> ImageData = ImageWrapper->GetCompressed(100);
1271         Вызывает FFileHelper::SaveArrayToFile(ImageData, *AtlasName)
1272         Вызывает ImageWrapper.Reset()
1273         Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("Done", "Done!"))
1275       Иначе
1278         Объявляет — FString FrameString = FString::Printf(TEXT("Frame_%05d_%s.exr"), CurrentFrameCount, *RenderPassString);
1279         Объявляет — FString AtlasName = OutputDir / Timestamp / RenderPassString / FrameString;
1280         Объявляет — FString Msg = FString("Writing file: " + AtlasName);
1281         Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::FromString(Msg))
1284         Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::EXR);
1285         Вызывает ImageWrapper->SetRaw(CombinedAtlas.GetData(), CombinedAtlas.GetAllocatedSize(), SphericalAtlasWidth, SphericalAtlasHeight * EyeCount, ERGBFormat::RGBAF, 32)
1286         Объявляет — const TArray64<uint8> ImageData = ImageWrapper->GetCompressed();
1287         Вызывает FFileHelper::SaveArrayToFile(ImageData, *AtlasName)
1288         Вызывает ImageWrapper.Reset()
1289         Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("Done", "Done!"))
1296     Операция — CurrentRenderPassIndex++
1297     Если (CurrentRenderPassIndex < RenderPasses.Num())
1300       Записывает в CurrentStep значение 0
1301       Записывает в CaptureStep значение ECaptureStep::SetStartPosition
1302       Вызывает UnprojectedLeftEyeAtlas.Empty()
1303       Вызывает UnprojectedRightEyeAtlas.Empty()
1304       Вызывает UnprojectedLeftEyeAtlas.AddUninitialized(UnprojectedAtlasWidth * UnprojectedAtlasHeight)
1305       Вызывает UnprojectedRightEyeAtlas.AddUninitialized(UnprojectedAtlasWidth * UnprojectedAtlasHeight)
1307     Иначе
1312       Объявляет — FDateTime EndTime = FDateTime::UtcNow();
1313       Объявляет — FTimespan Duration = EndTime - StartTime;
1315       Объявляет — FFormatNamedArguments Args;
1316       Вызывает Args.Add(TEXT("Duration"), Duration.GetTotalSeconds())
1317       Вызывает Args.Add(TEXT("CurrentFrameCount"), CurrentFrameCount)
1318       Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("FrameDuration", "Duration: {Duration} seconds for frame {CurrentFrameCount}"), Args))
1320       Записывает в StartTime значение EndTime
1324       Вызывает StereoCaptureDoneDelegate.ExecuteIfBound(SphericalLeftEyeAtlas, SphericalRightEyeAtlas)
1327       Обновляет FrameDescriptors операцией += с FString::Printf(TEXT("%d, %g, %g" LINE_TERMINATOR), CurrentFrameCount, FApp::GetCurrentTime() - FApp::GetLastTime(), Duration.GetTotalSeconds())
1329       Операция — CurrentFrameCount++
1330       Если (CurrentFrameCount <= EndFrame)
1332         Записывает в CurrentStep значение 0
1333         Записывает в CaptureStep значение ECaptureStep::Unpause
1334         Записывает в CurrentRenderPassIndex значение 0
1336       Иначе
1340         Вызывает CaptureGameMode->ClearPause()
1342         Объявляет — FTimespan OverallDuration = FDateTime::UtcNow() - OverallStartTime;
1344         Обновляет FrameDescriptors операцией += с FString::Printf(TEXT("Duration: %g minutes for frame range [%d,%d] "), OverallDuration.GetTotalMinutes(), StartFrame, EndFrame)
1346         Объявляет — FFormatNamedArguments ExitArgs;
1347         Вызывает ExitArgs.Add(TEXT("Duration"), OverallDuration.GetTotalMinutes())
1348         Вызывает ExitArgs.Add(TEXT("StartFrame"), StartFrame)
1349         Вызывает ExitArgs.Add(TEXT("EndFrame"), EndFrame)
1350         Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, FText::Format(LOCTEXT("CompleteDuration", "Duration: {Duration} minutes for frame range [{StartFrame},{EndFrame}] "), ExitArgs))
1352         Объявляет — FString FrameDescriptorName = OutputDir / Timestamp / TEXT("Frames.txt");
1353         Вызывает FFileHelper::SaveStringToFile(FrameDescriptors, *FrameDescriptorName, FFileHelper::EEncodingOptions::ForceUTF8)
1355         Записывает в bIsTicking значение false
1356         Вызывает FStereoPanoramaModule::Get()->Cleanup()
```

<a id="sym-304083"></a>

## USceneCapturer::Tick::__anon6e1a3fdc0102

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.cpp, строка 1144 · function

```
USceneCapturer::Tick::__anon6e1a3fdc0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1144–1146

```
1143 Захват лямбды — []
1145 Вызывает TickRenderingTickables(RHICmdList)
```

<a id="sym-304084"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStereoPanorama,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-304085"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 58 · prototype

```
DECLARE_DELEGATE_TwoParams(FStereoCaptureDoneDelegate,const TArray<FLinearColor> &,const TArray<FLinearColor> &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FStereoCaptureDoneDelegate,const TArray<FLinearColor> &,const TArray<FLinearColor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-304086"></a>

## USceneCapturer::USceneCapturer

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 70 · prototype

```
USceneCapturer::USceneCapturer()
```

[Разбор связанной реализации](symbols-0305.md#sym-304065)

<a id="sym-304087"></a>

## USceneCapturer::USceneCapturer

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 74 · prototype

```
USceneCapturer::USceneCapturer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0305.md#sym-304064)

Комментарий исходника

```
NOTE: ikrimae: Adding this ctor hack to fix the 4.8p2 problem with hot reload macros calling empty constructors
https://answers.unrealengine.com/questions/228042/48p2-compile-fails-on-class-with-non-default-const.html
```

<a id="sym-304088"></a>

## USceneCapturer::Tick

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 80 · prototype

```
void USceneCapturer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0305.md#sym-304082)

<a id="sym-304089"></a>

## USceneCapturer::GetTickableTickType

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 82 · function

```
ETickableTickType USceneCapturer::GetTickableTickType() const
```

AST · строки 82–85

```
84 Возвращает ETickableTickType::Always
```

<a id="sym-304090"></a>

## USceneCapturer::IsTickableWhenPaused

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 87 · function

```
bool USceneCapturer::IsTickableWhenPaused() const
```

AST · строки 87–90

```
89 Возвращает bIsTicking
```

<a id="sym-304091"></a>

## USceneCapturer::GetTickableGameObjectWorld

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 92 · prototype

```
UWorld * USceneCapturer::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304068)

<a id="sym-304092"></a>

## USceneCapturer::GetStatId

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 94 · function

```
TStatId USceneCapturer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами  USceneCapturer, STATGROUP_Tickables . Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT( USceneCapturer, STATGROUP_Tickables )
```

<a id="sym-304093"></a>

## USceneCapturer::InitCaptureComponent

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 101 · prototype

```
void USceneCapturer::InitCaptureComponent(USceneCaptureComponent2D * CaptureComponent,float HFov,float VFov)
```

[Разбор связанной реализации](symbols-0305.md#sym-304063)

<a id="sym-304094"></a>

## USceneCapturer::CaptureComponent

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 103 · prototype

```
void USceneCapturer::CaptureComponent(int32 CurrentHorizontalStep,int32 CurrentVerticalStep,FString Folder,USceneCaptureComponent2D * CaptureComponent,TArray<FLinearColor> & Atlas)
```

[Разбор связанной реализации](symbols-0305.md#sym-304081)

<a id="sym-304095"></a>

## USceneCapturer::CopyToUnprojAtlas

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 105 · prototype

```
void USceneCapturer::CopyToUnprojAtlas(int32 CurrentHorizontalStep,int32 CurrentVerticalStep,TArray<FLinearColor> & Atlas,TArray<FLinearColor> & SurfaceData)
```

[Разбор связанной реализации](symbols-0305.md#sym-304079)

<a id="sym-304096"></a>

## USceneCapturer::SaveAtlas

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 107 · prototype

```
TArray<FLinearColor> USceneCapturer::SaveAtlas(FString Folder,const TArray<FLinearColor> & SurfaceData)
```

[Разбор связанной реализации](symbols-0305.md#sym-304080)

<a id="sym-304097"></a>

## USceneCapturer::SetPositionAndRotation

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 109 · prototype

```
void USceneCapturer::SetPositionAndRotation(int32 CurrentHorizontalStep,int32 CurrentVerticalStep,int32 CaptureIndex)
```

[Разбор связанной реализации](symbols-0305.md#sym-304076)

<a id="sym-304098"></a>

## USceneCapturer::SetCaptureComponentRequirements

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 111 · prototype

```
void USceneCapturer::SetCaptureComponentRequirements(int32 CaptureIndex)
```

[Разбор связанной реализации](symbols-0305.md#sym-304075)

<a id="sym-304099"></a>

## USceneCapturer::DisableAllPostProcessVolumes

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 113 · prototype

```
void USceneCapturer::DisableAllPostProcessVolumes()
```

[Разбор связанной реализации](symbols-0305.md#sym-304074)

<a id="sym-304100"></a>

## USceneCapturer::CacheAllPostProcessVolumes

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 115 · prototype

```
void USceneCapturer::CacheAllPostProcessVolumes()
```

[Разбор связанной реализации](symbols-0305.md#sym-304072)

<a id="sym-304101"></a>

## USceneCapturer::EnablePostProcessVolumes

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 117 · prototype

```
void USceneCapturer::EnablePostProcessVolumes()
```

[Разбор связанной реализации](symbols-0305.md#sym-304073)

<a id="sym-304102"></a>

## USceneCapturer::DisableUnsupportedPostProcesses

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 119 · prototype

```
void USceneCapturer::DisableUnsupportedPostProcesses(USceneCaptureComponent2D * CaptureComponent)
```

[Разбор связанной реализации](symbols-0305.md#sym-304071)

<a id="sym-304103"></a>

## USceneCapturer::RemoveAllBlendables

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 121 · prototype

```
void USceneCapturer::RemoveAllBlendables(USceneCaptureComponent2D * CaptureComponent)
```

[Разбор связанной реализации](symbols-0305.md#sym-304070)

<a id="sym-304104"></a>

## USceneCapturer::ValidateParameters

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 123 · prototype

```
void USceneCapturer::ValidateParameters()
```

[Разбор связанной реализации](symbols-0305.md#sym-304077)

<a id="sym-304105"></a>

## USceneCapturer::SetInitialState

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 125 · prototype

```
void USceneCapturer::SetInitialState(int32 InStartFrame,int32 InEndFrame,FStereoCaptureDoneDelegate & InStereoCaptureDoneDelegate)
```

[Разбор связанной реализации](symbols-0305.md#sym-304078)

<a id="sym-304106"></a>

## USceneCapturer::GetCurrentRenderPassName

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 127 · prototype

```
FString USceneCapturer::GetCurrentRenderPassName()
```

[Разбор связанной реализации](symbols-0305.md#sym-304066)

<a id="sym-304107"></a>

## USceneCapturer::GetCurrentBlendableMaterial

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 129 · prototype

```
UMaterial * USceneCapturer::GetCurrentBlendableMaterial()
```

[Разбор связанной реализации](symbols-0305.md#sym-304067)

<a id="sym-304108"></a>

## USceneCapturer::Reset

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 131 · prototype

```
void USceneCapturer::Reset()
```

[Разбор связанной реализации](symbols-0305.md#sym-304069)

<a id="sym-304109"></a>

## USceneCapturer::GetComponentSteps

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/SceneCapturer.h, строка 181 · function

```
bool USceneCapturer::GetComponentSteps(int32 Step,int32 & CurrentHorizontalStep,int32 & CurrentVerticalStep)
```

AST · строки 181–191

```
183 Если ( Step < TotalSteps )
185   Записывает в CurrentHorizontalStep значение Step / NumberOfVerticalSteps
186   Записывает в CurrentVerticalStep значение Step - ( CurrentHorizontalStep * NumberOfVerticalSteps )
187   Возвращает true
190 Возвращает false
```

<a id="sym-304110"></a>

## AStereoCapturePawn::UpdateStereoAtlas

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoCapturePawn.cpp, строка 10 · function

```
void AStereoCapturePawn::UpdateStereoAtlas(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo)
```

AST · строки 10–60

```
12 Объявляет — TSharedPtr<FStereoPanoramaManager> StereoPanoramaManager = FStereoPanoramaModule::Get();
13 Если (!StereoPanoramaManager->ValidateRendererState())
15   Завершает вызов без значения
18 Объявляет — FIntPoint atlasDimensions(FStereoPanoramaManager::StepCaptureWidth->GetInt(), FStereoPanoramaManager::StepCaptureWidth->GetInt() / 2);
19 Если (!LeftEyeAtlas || !LeftEyeAtlas->IsValidLowLevel() || LeftEyeAtlas->GetSizeX() != atlasDimensions.X || LeftEyeAtlas->GetSizeY() != atlasDimensions.Y)
24   Записывает в LeftEyeAtlas значение UTexture2D::CreateTransient(atlasDimensions.X, atlasDimensions.Y, EPixelFormat::PF_B8G8R8A8)
25   Записывает в LeftEyeAtlas->SRGB значение false
27   Записывает в LeftEyeAtlas->Filter значение TextureFilter::TF_Trilinear
30 Если (!RightEyeAtlas || !RightEyeAtlas->IsValidLowLevel() || RightEyeAtlas->GetSizeX() != atlasDimensions.X || RightEyeAtlas->GetSizeY() != atlasDimensions.Y)
35   Записывает в RightEyeAtlas значение UTexture2D::CreateTransient(atlasDimensions.X, atlasDimensions.Y, EPixelFormat::PF_B8G8R8A8)
36   Записывает в RightEyeAtlas->SRGB значение false
38   Записывает в RightEyeAtlas->Filter значение TextureFilter::TF_Trilinear
40 Объявляет — FStereoCaptureDoneDelegate CopyAtlasToTexDelegate;
42 Вызывает CopyAtlasToTexDelegate.BindUObject(this, &AStereoCapturePawn::CopyAtlasDataToTextures)
44 Объявляет — UWorld* World = GEngine->GetWorldFromContextObjectChecked(WorldContextObject);
45 Вызывает StereoPanoramaManager->PanoramicScreenshot(0, 0, CopyAtlasToTexDelegate, World)
49 Записывает в StereoCaptureDoneAction значение new FStereoCaptureDoneAction(LatentInfo)
52 Если (World != nullptr)
54   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
55   Если (LatentActionManager.FindExistingAction<FStereoCaptureDoneAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == NULL)
57     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, StereoCaptureDoneAction)
```

<a id="sym-304111"></a>

## AStereoCapturePawn::CopyAtlasDataToTextures

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoCapturePawn.cpp, строка 63 · function

```
void AStereoCapturePawn::CopyAtlasDataToTextures(const TArray<FLinearColor> & InLeftEyeAtlasData,const TArray<FLinearColor> & InRightEyeAtlasData)
```

AST · строки 63–98

```
65 Если (LeftEyeAtlas && LeftEyeAtlas->IsValidLowLevel() && RightEyeAtlas && RightEyeAtlas->IsValidLowLevel())
71   Объявляет — const int32 TextureDataSize = InLeftEyeAtlasData.Num() * InLeftEyeAtlasData.GetTypeSize();
72   Вызывает check(TextureDataSize == LeftEyeAtlas->GetSizeX() * LeftEyeAtlas->GetSizeY() * sizeof(FLinearColor) )
74   Объявляет — FTexture2DMipMap& Mip = LeftEyeAtlas->GetPlatformData()->Mips[0];
75   Объявляет — void* Data = Mip.BulkData.Lock(LOCK_READ_WRITE);
76   Вызывает FMemory::Memcpy(Data, InLeftEyeAtlasData.GetData(), TextureDataSize)
77   Вызывает Mip.BulkData.Unlock()
78   Вызывает LeftEyeAtlas->UpdateResource()
82   Объявляет — const int32 TextureDataSize = InRightEyeAtlasData.Num() * InRightEyeAtlasData.GetTypeSize();
83   Вызывает check(TextureDataSize == RightEyeAtlas->GetSizeX() * RightEyeAtlas->GetSizeY() * sizeof(FLinearColor) )
85   Объявляет — FTexture2DMipMap& Mip = RightEyeAtlas->GetPlatformData()->Mips[0];
86   Объявляет — void* Data = Mip.BulkData.Lock(LOCK_READ_WRITE);
87   Вызывает FMemory::Memcpy(Data, InRightEyeAtlasData.GetData(), TextureDataSize)
89   Вызывает Mip.BulkData.Unlock()
90   Вызывает RightEyeAtlas->UpdateResource()
94 Если (StereoCaptureDoneAction)
96   Записывает в StereoCaptureDoneAction->IsStereoCaptureDone значение true
```

<a id="sym-304112"></a>

## FStereoPanoramaModule::StartupModule

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanorama.cpp, строка 11 · function

```
void FStereoPanoramaModule::StartupModule()
```

AST · строки 11–14

```
13 Записывает в StereoPanoramaManager значение MakeShareable(new FStereoPanoramaManager())
```

<a id="sym-304113"></a>

## FStereoPanoramaModule::ShutdownModule

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanorama.cpp, строка 17 · function

```
void FStereoPanoramaModule::ShutdownModule()
```

AST · строки 17–23

```
19 Если (StereoPanoramaManager.IsValid())
21   Вызывает StereoPanoramaManager.Reset()
```

<a id="sym-304114"></a>

## FStereoPanoramaModule::Get

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanorama.cpp, строка 26 · function

```
TSharedPtr<FStereoPanoramaManager> FStereoPanoramaModule::Get()
```

AST · строки 26–30

```
28 Вызывает check(StereoPanoramaManager.IsValid())
29 Возвращает StereoPanoramaManager
```

<a id="sym-304115"></a>

## FStereoPanoramaManager::ValidateRendererState

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 54 · function

```
bool FStereoPanoramaManager::ValidateRendererState() const
```

AST · строки 54–66

```
56 Объявляет — static const auto InstancedStereoCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("vr.InstancedStereo"));
57 Объявляет — const bool bIsInstancedStereoEnabled = (InstancedStereoCVar && InstancedStereoCVar->GetValueOnAnyThread() != 0);
59 Если (bIsInstancedStereoEnabled)
61   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Error, LOCTEXT("ValidateRendererState", "Panoramic capture not supported with instanced stereo rendering enabled."))
62   Возвращает false
65 Возвращает true
```

<a id="sym-304116"></a>

## FStereoPanoramaManager::CheckPreviousJobState

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 68 · function

```
bool FStereoPanoramaManager::CheckPreviousJobState() const
```

AST · строки 68–77

```
70 Если (SceneCapturer)
72   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Error, LOCTEXT("CheckPreviousJobState", "Previous Job is not finished."))
73   Возвращает true
75 Возвращает false
```

<a id="sym-304117"></a>

## FStereoPanoramaManager::PanoramicScreenshot

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 79 · function

```
void FStereoPanoramaManager::PanoramicScreenshot(const TArray<FString> & Args,UWorld * World)
```

AST · строки 79–94

```
82 Если (CheckPreviousJobState())
84   Завершает вызов без значения
87 Если (!ValidateRendererState())
89   Завершает вызов без значения
92 Объявляет — FStereoCaptureDoneDelegate EmptyDelegate;
93 Вызывает PanoramicScreenshot(0, 0, EmptyDelegate, World)
```

<a id="sym-304118"></a>

## FStereoPanoramaManager::PanoramicScreenshot

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 97 · function

```
void FStereoPanoramaManager::PanoramicScreenshot(const int32 InStartFrame,const int32 InEndFrame,FStereoCaptureDoneDelegate & InStereoCaptureDoneDelegate,UWorld * World)
```

AST · строки 97–118

```
100 Если (CheckPreviousJobState())
102   Завершает вызов без значения
105 Ветка препроцессора — #if WITH_EDITOR
106   Если (GIsEditor)
108     Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FStereoPanoramaManager::EndPIE)
113 Записывает в SceneCapturer значение NewObject<USceneCapturer>(World)
114 Вызывает SceneCapturer->AddToRoot()
117 Вызывает SceneCapturer->SetInitialState(InStartFrame, InEndFrame, InStereoCaptureDoneDelegate)
```

<a id="sym-304119"></a>

## FStereoPanoramaManager::EndPIE

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 121 · function

```
void FStereoPanoramaManager::EndPIE(bool bIsSimulating)
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Cleanup()
```

<a id="sym-304120"></a>

## FStereoPanoramaManager::Cleanup

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 127 · function

```
void FStereoPanoramaManager::Cleanup()
```

AST · строки 127–146

```
129 Если (SceneCapturer != nullptr)
131   Ветка препроцессора — #if WITH_EDITOR
132     Если (GIsEditor)
134       Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
138   Записывает в SceneCapturer->bIsTicking значение false
140   Вызывает SceneCapturer->Reset()
141   Вызывает SceneCapturer->RemoveFromRoot()
144   Записывает в SceneCapturer значение nullptr
```

<a id="sym-304121"></a>

## FStereoPanoramaManager::PanoramicMovie

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 149 · function

```
void FStereoPanoramaManager::PanoramicMovie(const TArray<FString> & Args,UWorld * World)
```

AST · строки 149–178

```
151 Если (CheckPreviousJobState())
153   Завершает вызов без значения
156 Если (!ValidateRendererState())
158   Завершает вызов без значения
161 Объявляет — int32 StartFrame = 0;
162 Объявляет — int32 EndFrame = 0;
164 Если (Args.Num() == 1)
166   Записывает в StartFrame значение 0
167   Записывает в EndFrame значение FCString::Atoi(*Args[0]) - 1
169 Иначе
169   Если (Args.Num() == 2)
171     Записывает в StartFrame значение FCString::Atoi(*Args[0])
172     Записывает в EndFrame значение FCString::Atoi(*Args[1])
173     Записывает в EndFrame значение FMath::Max(StartFrame, EndFrame)
176 Объявляет — FStereoCaptureDoneDelegate EmptyDelegate;
177 Вызывает PanoramicScreenshot(StartFrame, EndFrame, EmptyDelegate, World)
```

<a id="sym-304122"></a>

## FStereoPanoramaManager::PanoramicQuality

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 181 · function

```
void FStereoPanoramaManager::PanoramicQuality(const TArray<FString> & Args)
```

AST · строки 181–211

```
183 Если (Args.Contains(TEXT("preview")))
185   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("QualityInfo1", " ... setting 'preview' quality"))
186   Вызывает FStereoPanoramaManager::HorizontalAngularIncrement->Set(TEXT("5"))
187   Вызывает FStereoPanoramaManager::VerticalAngularIncrement->Set(TEXT("60"))
188   Вызывает FStereoPanoramaManager::CaptureHorizontalFOV->Set(TEXT("60"))
189   Вызывает FStereoPanoramaManager::StepCaptureWidth->Set(TEXT("720"))
191 Иначе
191   Если (Args.Contains(TEXT("average")))
193     Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("QualityInfo2", " ... setting 'average' quality"))
194     Вызывает FStereoPanoramaManager::HorizontalAngularIncrement->Set(TEXT("2"))
195     Вызывает FStereoPanoramaManager::VerticalAngularIncrement->Set(TEXT("30"))
196     Вызывает FStereoPanoramaManager::CaptureHorizontalFOV->Set(TEXT("30"))
197     Вызывает FStereoPanoramaManager::StepCaptureWidth->Set(TEXT("1440"))
199   Иначе
199     Если (Args.Contains(TEXT("improved")))
201       Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Info, LOCTEXT("QualityInfo3", " ... setting 'improved' quality"))
202       Вызывает FStereoPanoramaManager::HorizontalAngularIncrement->Set(TEXT("0.5"))
203       Вызывает FStereoPanoramaManager::VerticalAngularIncrement->Set(TEXT("22.5"))
204       Вызывает FStereoPanoramaManager::CaptureHorizontalFOV->Set(TEXT("22.5"))
205       Вызывает FStereoPanoramaManager::StepCaptureWidth->Set(TEXT("1440"))
207     Иначе
209       Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, LOCTEXT("QualityWarning1", "No quality setting found; options are 'preview | average | improved'"))
```

<a id="sym-304123"></a>

## FStereoPanoramaManager::PanoramicTogglePause

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.cpp, строка 214 · function

```
void FStereoPanoramaManager::PanoramicTogglePause(const TArray<FString> & Args)
```

AST · строки 214–239

```
216 Объявляет — UWorld* CurrentWorld = nullptr;
217 Если (SceneCapturer)
219   Записывает в CurrentWorld значение SceneCapturer->GetWorld()
222 Объявляет — auto CapturePlayerController = UGameplayStatics::GetPlayerController(CurrentWorld, 0);
223 Объявляет — auto CaptureGameMode = UGameplayStatics::GetGameMode(CurrentWorld);
225 Если (CaptureGameMode == nullptr || CapturePlayerController == nullptr || CurrentWorld == nullptr)
227   Вызывает FMessageLog(StereoPanoramaLogName).Message(EMessageSeverity::Warning, LOCTEXT("QualityWarning2", "Missing GameMode or PlayerController"))
228   Завершает вызов без значения
231 Если (CurrentWorld->IsPaused())
233   Вызывает CaptureGameMode->ClearPause()
235 Иначе
237   Вызывает CaptureGameMode->SetPause(CapturePlayerController)
```

<a id="sym-304124"></a>

## FStereoPanoramaManager::FStereoPanoramaManager

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 11 · function

```
FStereoPanoramaManager::FStereoPanoramaManager()
```

AST · строки 11–29

```
12 Инициализирует — : SceneCapturer(nullptr) , PanoramicScreenshotCommand( TEXT("SP.PanoramicScreenshot"), *NSLOCTEXT("StereoPanorama", "CommandText_ScreenShot", "Takes a panoramic screenshot").ToString(), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FStereoPanoramaManager::PanoramicScreenshot)) , PanoramicMovieCommand( TEXT("SP.PanoramicMovie"), *NSLOCTEXT("StereoPanorama", "CommandText_MovieCapture", "Takes a sequence of panoramic screenshots").ToString(), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FStereoPanoramaManager::PanoramicMovie)) , PanoramicQualityCommand( TEXT("SP.PanoramicQuality"), *NSLOCTEXT("StereoPanorama", "CommandText_Quality", "Sets the quality of the panoramic screenshot to 'preview | average | improved'").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStereoPanoramaManager::PanoramicQuality)) , PanoramicPauseCommand( TEXT("SP.TogglePause"), *NSLOCTEXT("StereoPanorama", "CommandText_PauseGame", "Toggles Pausing/Unpausing of the game through StereoPanorama Plugin").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStereoPanoramaManager::PanoramicTogglePause))
29 Пустое тело функции.
```

<a id="sym-304125"></a>

## FStereoPanoramaManager::Cleanup

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 33 · prototype

```
void FStereoPanoramaManager::Cleanup()
```

[Разбор связанной реализации](symbols-0305.md#sym-304120)

<a id="sym-304126"></a>

## FStereoPanoramaManager::ValidateRendererState

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 34 · prototype

```
bool FStereoPanoramaManager::ValidateRendererState() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304115)

<a id="sym-304127"></a>

## FStereoPanoramaManager::CheckPreviousJobState

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 37 · prototype

```
bool FStereoPanoramaManager::CheckPreviousJobState() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304116)

Комментарий исходника

```
To check previous job is finished.
```

<a id="sym-304128"></a>

## FStereoPanoramaManager::PanoramicScreenshot

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 39 · prototype

```
void FStereoPanoramaManager::PanoramicScreenshot(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0305.md#sym-304117)

<a id="sym-304129"></a>

## FStereoPanoramaManager::PanoramicScreenshot

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 40 · prototype

```
void FStereoPanoramaManager::PanoramicScreenshot(const int32 InStartFrame,const int32 InEndFrame,FStereoCaptureDoneDelegate & InStereoCaptureDoneDelegate,UWorld * World)
```

[Разбор связанной реализации](symbols-0305.md#sym-304118)

<a id="sym-304130"></a>

## FStereoPanoramaManager::PanoramicMovie

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 41 · prototype

```
void FStereoPanoramaManager::PanoramicMovie(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0305.md#sym-304121)

<a id="sym-304131"></a>

## FStereoPanoramaManager::PanoramicQuality

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 42 · prototype

```
void FStereoPanoramaManager::PanoramicQuality(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0305.md#sym-304122)

<a id="sym-304132"></a>

## FStereoPanoramaManager::PanoramicTogglePause

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 43 · prototype

```
void FStereoPanoramaManager::PanoramicTogglePause(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0305.md#sym-304123)

<a id="sym-304133"></a>

## FStereoPanoramaManager::EndPIE

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoPanoramaManager.h, строка 85 · prototype

```
void FStereoPanoramaManager::EndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0305.md#sym-304119)

<a id="sym-304134"></a>

## FStereoStaticMeshSceneProxy::GetTypeHash

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoStaticMeshComponent.cpp, строка 16 · function

```
SIZE_T FStereoStaticMeshSceneProxy::GetTypeHash() const
```

AST · строки 16–20

```
18 Объявляет — static size_t UniquePointer;
19 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-304135"></a>

## FStereoStaticMeshSceneProxy::FStereoStaticMeshSceneProxy

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoStaticMeshComponent.cpp, строка 22 · function

```
FStereoStaticMeshSceneProxy::FStereoStaticMeshSceneProxy(UStereoStaticMeshComponent * Component)
```

AST · строки 22–26

```
22 Инициализирует — : FStaticMeshSceneProxy(Component, false)
25 Записывает в EyeToRender значение Component->EyeToRender
```

<a id="sym-304136"></a>

## FStereoStaticMeshSceneProxy::GetViewRelevance

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoStaticMeshComponent.cpp, строка 28 · function

```
FPrimitiveViewRelevance FStereoStaticMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 28–52

```
30 Объявляет — FPrimitiveViewRelevance viewRelevance = FStaticMeshSceneProxy::GetViewRelevance(View);
31 Объявляет — bool bVisible = true;
33 Если (IStereoRendering::IsASecondaryView(*View))
35   Если ((EyeToRender != ESPStereoCameraLayer::RightEye) && (EyeToRender != ESPStereoCameraLayer::BothEyes))
37     Записывает в bVisible значение false
40 Иначе
40   Если (IStereoRendering::IsAPrimaryView(*View))
42     Если ((EyeToRender != ESPStereoCameraLayer::LeftEye) && (EyeToRender != ESPStereoCameraLayer::BothEyes))
44       Записывает в bVisible значение false
48 Обновляет viewRelevance.bDrawRelevance операцией &= с bVisible
50 Возвращает viewRelevance
```

<a id="sym-304137"></a>

## UStereoStaticMeshComponent::CreateSceneProxy

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoStaticMeshComponent.cpp, строка 56 · function

```
FPrimitiveSceneProxy * UStereoStaticMeshComponent::CreateSceneProxy()
```

AST · строки 56–69

```
58 Если ((GetStaticMesh() == nullptr) || (GetStaticMesh()->GetRenderData() == nullptr) || (GetStaticMesh()->GetRenderData()->LODResources.Num() == 0) || (GetStaticMesh()->GetRenderData()->LODResources[GetStaticMesh()->GetMinLODIdx()].VertexBuffers.PositionVertexBuffer.GetNumVertices() == 0))
63   Возвращает nullptr
66 Объявляет — FPrimitiveSceneProxy* Proxy = ::new FStereoStaticMeshSceneProxy(this);
68 Возвращает Proxy
```

<a id="sym-304138"></a>

## UStereoStaticMeshComponent::CreateSceneProxy

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Private/StereoStaticMeshComponent.h, строка 33 · prototype

```
FPrimitiveSceneProxy * UStereoStaticMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0305.md#sym-304137)

<a id="sym-304139"></a>

## FStereoCaptureDoneAction::FStereoCaptureDoneAction

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoCapturePawn.h, строка 25 · function

```
FStereoCaptureDoneAction::FStereoCaptureDoneAction(const FLatentActionInfo & LatentInfo)
```

AST · строки 25–31

```
26 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , IsStereoCaptureDone(false)
30 Пустое тело функции.
```

<a id="sym-304140"></a>

## FStereoCaptureDoneAction::UpdateOperation

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoCapturePawn.h, строка 33 · function

```
void FStereoCaptureDoneAction::UpdateOperation(FLatentResponse & Response)
```

Передаёт управление Response.FinishAndTriggerIf с аргументами IsStereoCaptureDone, ExecutionFunction, OutputLink, CallbackTarget. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Response.FinishAndTriggerIf(IsStereoCaptureDone, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-304141"></a>

## FStereoCaptureDoneAction::GetDescription

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoCapturePawn.h, строка 40 · function

```
FString FStereoCaptureDoneAction::GetDescription() const
```

AST · строки 40–43

```
42 Возвращает FText::Format(NSLOCTEXT("StereoCaptureDoneAction", "IsStereoCaptureDoneFmt", "Is Stereo Capture Done: {0}"), IsStereoCaptureDone).ToString()
```

<a id="sym-304142"></a>

## AStereoCapturePawn::UpdateStereoAtlas

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoCapturePawn.h, строка 60 · prototype

```
void AStereoCapturePawn::UpdateStereoAtlas(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-0305.md#sym-304110)

<a id="sym-304143"></a>

## AStereoCapturePawn::CopyAtlasDataToTextures

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoCapturePawn.h, строка 71 · prototype

```
void AStereoCapturePawn::CopyAtlasDataToTextures(const TArray<FLinearColor> & LeftEyeAtlasData,const TArray<FLinearColor> & RightEyeAtlasData)
```

[Разбор связанной реализации](symbols-0305.md#sym-304111)

<a id="sym-304144"></a>

## FStereoPanoramaModule::StartupModule

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoPanorama.h, строка 20 · prototype

```
void FStereoPanoramaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0305.md#sym-304112)

<a id="sym-304145"></a>

## FStereoPanoramaModule::ShutdownModule

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoPanorama.h, строка 21 · prototype

```
void FStereoPanoramaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0305.md#sym-304113)

<a id="sym-304146"></a>

## FStereoPanoramaModule::Get

Plugins/Experimental/PanoramicCapture/Source/PanoramicCapture/Public/StereoPanorama.h, строка 25 · prototype

```
TSharedPtr<FStereoPanoramaManager> FStereoPanoramaModule::Get()
```

[Разбор связанной реализации](symbols-0305.md#sym-304114)

<a id="sym-304147"></a>

## UAsyncAction_GetStreamers::Activate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/AsyncActionGetStreamers.cpp, строка 5 · function

```
void UAsyncAction_GetStreamers::Activate()
```

AST · строки 5–11

```
7 Вызывает SignallingConnectionComponent->AsyncRequestStreamerList([this](const TArray<FString>& StreamerList) { Completed.Broadcast(StreamerList); SetReadyToDestroy(); })
```

<a id="sym-304148"></a>

## UAsyncAction_GetStreamers::Activate::__anon8fcac3f00102

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/AsyncActionGetStreamers.cpp, строка 7 · function

```
UAsyncAction_GetStreamers::Activate::__anon8fcac3f00102(const TArray<FString>& StreamerList)
```

Лямбда AST · строки 7–10

```
7 Захват лямбды — [this]
8 Вызывает Completed.Broadcast(StreamerList)
9 Вызывает SetReadyToDestroy()
```

<a id="sym-304149"></a>

## UAsyncAction_GetStreamers::GetStreamerIdList

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/AsyncActionGetStreamers.cpp, строка 13 · function

```
UAsyncAction_GetStreamers * UAsyncAction_GetStreamers::GetStreamerIdList(UPixelStreamingSignallingComponent * SignallingComponent)
```

AST · строки 13–19

```
15 Объявляет — UAsyncAction_GetStreamers* Action = NewObject<UAsyncAction_GetStreamers>();
16 Записывает в Action->SignallingConnectionComponent значение SignallingComponent
17 Вызывает Action->RegisterWithGameInstance(SignallingComponent)
18 Возвращает Action
```

<a id="sym-304150"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/AsyncActionGetStreamers.h, строка 8 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnStreamerListCompleted,const TArray<FString> &,StreamerList)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStreamerListCompleted,const TArray<FString> &,StreamerList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-304151"></a>

## UAsyncAction_GetStreamers::Activate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/AsyncActionGetStreamers.h, строка 16 · prototype

```
void UAsyncAction_GetStreamers::Activate()
```

[Разбор связанной реализации](symbols-0305.md#sym-304147)

<a id="sym-304152"></a>

## UAsyncAction_GetStreamers::GetStreamerIdList

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/AsyncActionGetStreamers.h, строка 19 · prototype

```
UAsyncAction_GetStreamers * UAsyncAction_GetStreamers::GetStreamerIdList(UPixelStreamingSignallingComponent * SignallingComponent)
```

[Разбор связанной реализации](symbols-0305.md#sym-304149)

<a id="sym-304153"></a>

## UPixelStreamingMediaTexture::UPixelStreamingMediaTexture

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 13 · function

```
UPixelStreamingMediaTexture::UPixelStreamingMediaTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает SetResource(nullptr)
```

<a id="sym-304154"></a>

## UPixelStreamingMediaTexture::BeginDestroy

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 19 · function

```
void UPixelStreamingMediaTexture::BeginDestroy()
```

AST · строки 19–27

```
21 Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [this]() { FScopeLock Lock(&RenderSyncContext); RenderTarget = nullptr; })
26 Вызывает Super::BeginDestroy()
```

<a id="sym-304155"></a>

## UPixelStreamingMediaTexture::BeginDestroy::__anon625509bb0102

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 21 · function

```
UPixelStreamingMediaTexture::BeginDestroy::__anon625509bb0102()
```

Лямбда AST · строки 21–24

```
21 Захват лямбды — [this]
22 Объявляет — FScopeLock Lock(&RenderSyncContext);
23 Записывает в RenderTarget значение nullptr
```

<a id="sym-304156"></a>

## UPixelStreamingMediaTexture::GetResourceSizeEx

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 29 · function

```
void UPixelStreamingMediaTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 29–37

```
31 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
33 Если (CurrentResource != nullptr)
35   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(CurrentResource->GetResourceSize())
```

<a id="sym-304157"></a>

## UPixelStreamingMediaTexture::CreateResource

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 39 · function

```
FTextureResource * UPixelStreamingMediaTexture::CreateResource()
```

AST · строки 39–51

```
41 Если (CurrentResource != nullptr)
43   Вызывает SetResource(nullptr)
44   Операция — delete CurrentResource
47 Записывает в CurrentResource значение new FPixelStreamingMediaTextureResource(this)
48 Вызывает InitializeResources()
50 Возвращает CurrentResource
```

<a id="sym-304158"></a>

## UPixelStreamingMediaTexture::OnFrame

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 53 · function

```
void UPixelStreamingMediaTexture::OnFrame(FTextureRHIRef Frame)
```

AST · строки 53–61

```
55 Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [this, Frame]() { FScopeLock Lock(&RenderSyncContext); FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get(); UpdateTextureReference(RHICmdList, Frame); })
```

<a id="sym-304159"></a>

## UPixelStreamingMediaTexture::OnFrame::__anon625509bb0202

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 55 · function

```
UPixelStreamingMediaTexture::OnFrame::__anon625509bb0202()
```

Лямбда AST · строки 55–60

```
55 Захват лямбды — [this, Frame]
56 Объявляет — FScopeLock Lock(&RenderSyncContext);
58 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
59 Вызывает UpdateTextureReference(RHICmdList, Frame)
```

<a id="sym-304160"></a>

## UPixelStreamingMediaTexture::InitializeResources

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 63 · function

```
void UPixelStreamingMediaTexture::InitializeResources()
```

AST · строки 63–84

```
65 Вызывает ENQUEUE_RENDER_COMMAND(FPixelStreamingMediaTextureUpdateTextureReference) ([this](FRHICommandListImmediate& RHICmdList) { // Set the default video texture to reference nothing FTextureRHIRef ShaderTexture2D; FTextureRHIRef RenderableTexture; FRHITextureCreateDesc RenderTargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT(""), DEFAULT_WIDTH, DEFAULT_HEIGHT, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f))) .SetFlags(ETextureCreateFlags::ShaderResource | TexCreate_RenderTargetable) .SetInitialState(ERHIAccess::SRVMask); RenderableTexture = RHICmdList.CreateTexture(RenderTargetTextureDesc); ShaderTexture2D = RenderableTexture; CurrentResource->TextureRHI = RenderableTexture; RHICmdList.UpdateTextureReference(TextureReference.TextureReferenceRHI, CurrentResource->TextureRHI); })
```

<a id="sym-304161"></a>

## UPixelStreamingMediaTexture::InitializeResources::__anon625509bb0302

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 66 · function

```
UPixelStreamingMediaTexture::InitializeResources::__anon625509bb0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 66–83

```
66 Захват лямбды — [this]
68 Объявляет — FTextureRHIRef ShaderTexture2D;
69 Объявляет — FTextureRHIRef RenderableTexture;
71 Объявляет — FRHITextureCreateDesc RenderTargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT(""), DEFAULT_WIDTH, DEFAULT_HEIGHT, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f))) .SetFlags(ETextureCreateFlags::ShaderResource | TexCreate_RenderTargetable) .SetInitialState(ERHIAccess::SRVMask);
77 Записывает в RenderableTexture значение RHICmdList.CreateTexture(RenderTargetTextureDesc)
78 Записывает в ShaderTexture2D значение RenderableTexture
80 Записывает в CurrentResource->TextureRHI значение RenderableTexture
82 Вызывает RHICmdList.UpdateTextureReference(TextureReference.TextureReferenceRHI, CurrentResource->TextureRHI)
```

<a id="sym-304162"></a>

## UPixelStreamingMediaTexture::UpdateTextureReference

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTexture.cpp, строка 86 · function

```
void UPixelStreamingMediaTexture::UpdateTextureReference(FRHICommandList & RHICmdList,FTextureRHIRef Reference)
```

AST · строки 86–106

```
88 Если (CurrentResource != nullptr)
90   Если (Reference.IsValid() && CurrentResource->TextureRHI != Reference)
92     Записывает в CurrentResource->TextureRHI значение Reference
93     Вызывает RHICmdList.UpdateTextureReference(TextureReference.TextureReferenceRHI, CurrentResource->TextureRHI)
95   Иначе
95     Если (!Reference.IsValid())
97       Если (CurrentResource != nullptr)
99         Вызывает InitializeResources()
102         Вызывает FlushRenderingCommands()
```

<a id="sym-304163"></a>

## FPixelStreamingMediaTextureResource::FPixelStreamingMediaTextureResource

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.cpp, строка 8 · function

```
FPixelStreamingMediaTextureResource::FPixelStreamingMediaTextureResource(UPixelStreamingMediaTexture * Owner)
```

Выполняет присваивание MediaTexture из Owner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в MediaTexture значение Owner
```

<a id="sym-304164"></a>

## FPixelStreamingMediaTextureResource::InitRHI

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.cpp, строка 13 · function

```
void FPixelStreamingMediaTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 13–22

```
15 Если (MediaTexture != nullptr)
17   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer( (ESamplerFilter)UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetSamplerFilter(MediaTexture), AM_Border, AM_Border, AM_Wrap);
20   Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
```

<a id="sym-304165"></a>

## FPixelStreamingMediaTextureResource::ReleaseRHI

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.cpp, строка 24 · function

```
void FPixelStreamingMediaTextureResource::ReleaseRHI()
```

AST · строки 24–32

```
26 Вызывает TextureRHI.SafeRelease()
28 Если (MediaTexture != nullptr)
30   Вызывает RHIClearTextureReference(MediaTexture->TextureReference.TextureReferenceRHI)
```

<a id="sym-304166"></a>

## FPixelStreamingMediaTextureResource::GetSizeX

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.cpp, строка 34 · function

```
uint32 FPixelStreamingMediaTextureResource::GetSizeX() const
```

AST · строки 34–37

```
36 Возвращает TextureRHI.IsValid() ? TextureRHI->GetSizeXYZ().X : 0
```

<a id="sym-304167"></a>

## FPixelStreamingMediaTextureResource::GetSizeY

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.cpp, строка 39 · function

```
uint32 FPixelStreamingMediaTextureResource::GetSizeY() const
```

AST · строки 39–42

```
41 Возвращает TextureRHI.IsValid() ? TextureRHI->GetSizeXYZ().Y : 0
```

<a id="sym-304168"></a>

## FPixelStreamingMediaTextureResource::GetResourceSize

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.cpp, строка 44 · function

```
SIZE_T FPixelStreamingMediaTextureResource::GetResourceSize()
```

AST · строки 44–47

```
46 Возвращает CalcTextureSize(GetSizeX(), GetSizeY(), EPixelFormat::PF_A8R8G8B8, 1)
```

<a id="sym-304169"></a>

## FPixelStreamingMediaTextureResource::FPixelStreamingMediaTextureResource

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 15 · prototype

```
FPixelStreamingMediaTextureResource::FPixelStreamingMediaTextureResource(UPixelStreamingMediaTexture * Owner)
```

[Разбор связанной реализации](symbols-0305.md#sym-304163)

<a id="sym-304170"></a>

## FPixelStreamingMediaTextureResource::~FPixelStreamingMediaTextureResource

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 16 · function

```
FPixelStreamingMediaTextureResource::~FPixelStreamingMediaTextureResource()
```

Передаёт управление TextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–16

```
16 Вызывает TextureRHI.SafeRelease()
```

<a id="sym-304171"></a>

## FPixelStreamingMediaTextureResource::InitRHI

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 18 · prototype

```
void FPixelStreamingMediaTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0305.md#sym-304164)

<a id="sym-304172"></a>

## FPixelStreamingMediaTextureResource::ReleaseRHI

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 19 · prototype

```
void FPixelStreamingMediaTextureResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0305.md#sym-304165)

<a id="sym-304173"></a>

## FPixelStreamingMediaTextureResource::GetSizeX

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 20 · prototype

```
uint32 FPixelStreamingMediaTextureResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304166)

<a id="sym-304174"></a>

## FPixelStreamingMediaTextureResource::GetSizeY

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 21 · prototype

```
uint32 FPixelStreamingMediaTextureResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304167)

<a id="sym-304175"></a>

## FPixelStreamingMediaTextureResource::GetResourceSize

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingMediaTextureResource.h, строка 23 · prototype

```
SIZE_T FPixelStreamingMediaTextureResource::GetResourceSize()
```

[Разбор связанной реализации](symbols-0305.md#sym-304168)

<a id="sym-304176"></a>

## UPixelStreamingPeerComponent::UPixelStreamingPeerComponent

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 9 · function

```
UPixelStreamingPeerComponent::UPixelStreamingPeerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-304177"></a>

## UPixelStreamingPeerComponent::SetConfig

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 14 · function

```
void UPixelStreamingPeerComponent::SetConfig(const FPixelStreamingRTCConfigWrapper & Config)
```

AST · строки 14–43

```
16 Записывает в PeerConnection значение FPixelStreamingPeerConnection::Create(Config.Config)
24 Если (PeerConnection)
26   Вызывает PeerConnection->SetVideoSink(VideoSink)
27   Вызывает PeerConnection->OnEmitIceCandidate.AddLambda([this](const webrtc::IceCandidateInterface* Candidate) { FPixelStreamingIceCandidateWrapper CandidateWrapper(*Candidate); AsyncTask(ENamedThreads::GameThread, [this, CandidateWrapper]() { OnIceCandidate.Broadcast(CandidateWrapper); }); })
33   Вызывает PeerConnection->OnIceStateChanged.AddLambda([this](webrtc::PeerConnectionInterface::IceConnectionState NewState) { AsyncTask(ENamedThreads::GameThread, [this, NewState]() { OnIceConnectionChange(NewState); }); })
39 Иначе
41   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "SetConfig Failed.")
```

<a id="sym-304178"></a>

## UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90102

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 27 · function

```
UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90102(const webrtc::IceCandidateInterface* Candidate)
```

Лямбда AST · строки 27–32

```
27 Захват лямбды — [this]
28 Объявляет — FPixelStreamingIceCandidateWrapper CandidateWrapper(*Candidate);
29 Вызывает AsyncTask(ENamedThreads::GameThread, [this, CandidateWrapper]() { OnIceCandidate.Broadcast(CandidateWrapper); })
```

<a id="sym-304179"></a>

## UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90102::__anon7a09f5a90202

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 29 · function

```
UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90102::__anon7a09f5a90202()
```

Лямбда AST · строки 29–31

```
29 Захват лямбды — [this, CandidateWrapper]
30 Вызывает OnIceCandidate.Broadcast(CandidateWrapper)
```

<a id="sym-304180"></a>

## UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90302

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 33 · function

```
UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90302(webrtc::PeerConnectionInterface::IceConnectionState NewState)
```

Лямбда AST · строки 33–37

```
33 Захват лямбды — [this]
34 Вызывает AsyncTask(ENamedThreads::GameThread, [this, NewState]() { OnIceConnectionChange(NewState); })
```

<a id="sym-304181"></a>

## UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90302::__anon7a09f5a90402

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 34 · function

```
UPixelStreamingPeerComponent::SetConfig::__anon7a09f5a90302::__anon7a09f5a90402()
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — [this, NewState]
35 Вызывает OnIceConnectionChange(NewState)
```

<a id="sym-304182"></a>

## UPixelStreamingPeerComponent::CreateOffer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 45 · function

```
FPixelStreamingSessionDescriptionWrapper UPixelStreamingPeerComponent::CreateOffer()
```

AST · строки 45–80

```
47 Если (PeerConnection)
49   Объявляет — FPixelStreamingSessionDescriptionWrapper Wrapper;
50   Объявляет — FEvent* TaskEvent = FPlatformProcess::GetSynchEventFromPool();
51   Объявляет — const auto OnGeneralFailure = [&TaskEvent](const FString& ErrorMsg) { UE_LOGF(LogPixelStreamingPlayer, Error, "CreateOffer Failed: %ls", *ErrorMsg); TaskEvent->Trigger(); };
55   Вызывает AsyncTask(ENamedThreads::AnyNormalThreadNormalTask, [this, &TaskEvent, &Wrapper, &OnGeneralFailure]() { PeerConnection->CreateOffer( FPixelStreamingPeerConnection::EReceiveMediaOption::All, [&TaskEvent, &Wrapper](const webrtc::SessionDescriptionInterface* Sdp) { // success Wrapper.SDP = Sdp; TaskEvent->Trigger(); }, OnGeneralFailure); })
65   Вызывает TaskEvent->Wait()
66   Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskEvent)
68   Если (Wrapper.SDP == nullptr)
70     Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "CreateOffer Failed: Timeout")
73   Возвращает Wrapper
75 Иначе
77   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "Failed to create offer. Call SetConfig first.")
78   Возвращает {}
```

<a id="sym-304183"></a>

## UPixelStreamingPeerComponent::CreateOffer::__anon7a09f5a90502

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 51 · function

```
UPixelStreamingPeerComponent::CreateOffer::__anon7a09f5a90502(const FString& ErrorMsg)
```

Лямбда AST · строки 51–54

```
51 Захват лямбды — [&TaskEvent]
52 Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "CreateOffer Failed: %ls", *ErrorMsg)
53 Вызывает TaskEvent->Trigger()
```

<a id="sym-304184"></a>

## UPixelStreamingPeerComponent::CreateOffer::__anon7a09f5a90602

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 55 · function

```
UPixelStreamingPeerComponent::CreateOffer::__anon7a09f5a90602()
```

Лямбда AST · строки 55–64

```
55 Захват лямбды — [this, &TaskEvent, &Wrapper, &OnGeneralFailure]
56 Вызывает PeerConnection->CreateOffer( FPixelStreamingPeerConnection::EReceiveMediaOption::All, [&TaskEvent, &Wrapper](const webrtc::SessionDescriptionInterface* Sdp) { // success Wrapper.SDP = Sdp; TaskEvent->Trigger(); }, OnGeneralFailure)
```

<a id="sym-304185"></a>

## UPixelStreamingPeerComponent::CreateOffer::__anon7a09f5a90602::__anon7a09f5a90702

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 58 · function

```
UPixelStreamingPeerComponent::CreateOffer::__anon7a09f5a90602::__anon7a09f5a90702(const webrtc::SessionDescriptionInterface* Sdp)
```

Лямбда AST · строки 58–62

```
58 Захват лямбды — [&TaskEvent, &Wrapper]
60 Записывает в Wrapper.SDP значение Sdp
61 Вызывает TaskEvent->Trigger()
```

<a id="sym-304186"></a>

## UPixelStreamingPeerComponent::CreateAnswer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 82 · function

```
FPixelStreamingSessionDescriptionWrapper UPixelStreamingPeerComponent::CreateAnswer(const FString & Sdp)
```

AST · строки 82–123

```
84 Если (PeerConnection)
86   Объявляет — FPixelStreamingSessionDescriptionWrapper Wrapper;
87   Объявляет — FEvent* TaskEvent = FPlatformProcess::GetSynchEventFromPool();
88   Объявляет — const auto OnGeneralFailure = [&TaskEvent](const FString& ErrorMsg) { UE_LOGF(LogPixelStreamingPlayer, Error, "CreateAnswer Failed: %ls", *ErrorMsg); TaskEvent->Trigger(); };
92   Вызывает AsyncTask(ENamedThreads::AnyNormalThreadNormalTask, [this, &TaskEvent, &Sdp, &Wrapper, &OnGeneralFailure]() { PeerConnection->ReceiveOffer( Sdp, [this, &TaskEvent, &Wrapper, &OnGeneralFailure]() { // success PeerConnection->CreateAnswer( FPixelStreamingPeerConnection::EReceiveMediaOption::All, [&TaskEvent, &Wrapper](const webrtc::SessionDescriptionInterface* Sdp) { // success Wrapper.SDP = Sdp; TaskEvent->Trigger(); }, OnGeneralFailure); }, OnGeneralFailure); })
108   Вызывает TaskEvent->Wait()
109   Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskEvent)
111   Если (Wrapper.SDP == nullptr)
113     Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "CreateAnswer Failed: Timeout")
116   Возвращает Wrapper
118 Иначе
120   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "Failed to create answer. Call SetConfig first.")
121   Возвращает {}
```

<a id="sym-304187"></a>

## UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90802

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 88 · function

```
UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90802(const FString& ErrorMsg)
```

Лямбда AST · строки 88–91

```
88 Захват лямбды — [&TaskEvent]
89 Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "CreateAnswer Failed: %ls", *ErrorMsg)
90 Вызывает TaskEvent->Trigger()
```

<a id="sym-304188"></a>

## UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90902

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 92 · function

```
UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90902()
```

Лямбда AST · строки 92–107

```
92 Захват лямбды — [this, &TaskEvent, &Sdp, &Wrapper, &OnGeneralFailure]
93 Вызывает PeerConnection->ReceiveOffer( Sdp, [this, &TaskEvent, &Wrapper, &OnGeneralFailure]() { // success PeerConnection->CreateAnswer( FPixelStreamingPeerConnection::EReceiveMediaOption::All, [&TaskEvent, &Wrapper](const webrtc::SessionDescriptionInterface* Sdp) { // success Wrapper.SDP = Sdp; TaskEvent->Trigger(); }, OnGeneralFailure); }, OnGeneralFailure)
```

<a id="sym-304189"></a>

## UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90902::__anon7a09f5a90a02

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 95 · function

```
UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90902::__anon7a09f5a90a02()
```

Лямбда AST · строки 95–105

```
95 Захват лямбды — [this, &TaskEvent, &Wrapper, &OnGeneralFailure]
97 Вызывает PeerConnection->CreateAnswer( FPixelStreamingPeerConnection::EReceiveMediaOption::All, [&TaskEvent, &Wrapper](const webrtc::SessionDescriptionInterface* Sdp) { // success Wrapper.SDP = Sdp; TaskEvent->Trigger(); }, OnGeneralFailure)
```

<a id="sym-304190"></a>

## UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90902::__anon7a09f5a90a02::__anon7a09f5a90b02

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 99 · function

```
UPixelStreamingPeerComponent::CreateAnswer::__anon7a09f5a90902::__anon7a09f5a90a02::__anon7a09f5a90b02(const webrtc::SessionDescriptionInterface* Sdp)
```

Лямбда AST · строки 99–103

```
99 Захват лямбды — [&TaskEvent, &Wrapper]
101 Записывает в Wrapper.SDP значение Sdp
102 Вызывает TaskEvent->Trigger()
```

<a id="sym-304191"></a>

## UPixelStreamingPeerComponent::ReceiveAnswer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 125 · function

```
void UPixelStreamingPeerComponent::ReceiveAnswer(const FString & Answer)
```

AST · строки 125–150

```
127 Если (PeerConnection)
129   Объявляет — FEvent* TaskEvent = FPlatformProcess::GetSynchEventFromPool();
130   Объявляет — const auto OnGeneralFailure = [&TaskEvent](const FString& ErrorMsg) { UE_LOGF(LogPixelStreamingPlayer, Error, "ReceiveAnswer Failed: %ls", *ErrorMsg); TaskEvent->Trigger(); };
134   Вызывает AsyncTask(ENamedThreads::AnyNormalThreadNormalTask, [this, &TaskEvent, &Answer, &OnGeneralFailure]() { PeerConnection->ReceiveAnswer( Answer, [this, &TaskEvent, &OnGeneralFailure]() { // success TaskEvent->Trigger(); }, OnGeneralFailure); })
143   Вызывает TaskEvent->Wait()
144   Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskEvent)
146 Иначе
148   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "Failed to receive answer. Call SetConfig first.")
```

<a id="sym-304192"></a>

## UPixelStreamingPeerComponent::ReceiveAnswer::__anon7a09f5a90c02

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 130 · function

```
UPixelStreamingPeerComponent::ReceiveAnswer::__anon7a09f5a90c02(const FString& ErrorMsg)
```

Лямбда AST · строки 130–133

```
130 Захват лямбды — [&TaskEvent]
131 Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "ReceiveAnswer Failed: %ls", *ErrorMsg)
132 Вызывает TaskEvent->Trigger()
```

<a id="sym-304193"></a>

## UPixelStreamingPeerComponent::ReceiveAnswer::__anon7a09f5a90d02

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 134 · function

```
UPixelStreamingPeerComponent::ReceiveAnswer::__anon7a09f5a90d02()
```

Лямбда AST · строки 134–142

```
134 Захват лямбды — [this, &TaskEvent, &Answer, &OnGeneralFailure]
135 Вызывает PeerConnection->ReceiveAnswer( Answer, [this, &TaskEvent, &OnGeneralFailure]() { // success TaskEvent->Trigger(); }, OnGeneralFailure)
```

<a id="sym-304194"></a>

## UPixelStreamingPeerComponent::ReceiveAnswer::__anon7a09f5a90d02::__anon7a09f5a90e02

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 137 · function

```
UPixelStreamingPeerComponent::ReceiveAnswer::__anon7a09f5a90d02::__anon7a09f5a90e02()
```

Лямбда AST · строки 137–140

```
137 Захват лямбды — [this, &TaskEvent, &OnGeneralFailure]
139 Вызывает TaskEvent->Trigger()
```

<a id="sym-304195"></a>

## UPixelStreamingPeerComponent::ReceiveIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 152 · function

```
void UPixelStreamingPeerComponent::ReceiveIceCandidate(const FPixelStreamingIceCandidateWrapper & Candidate)
```

AST · строки 152–158

```
154 Если (PeerConnection)
156   Вызывает PeerConnection->AddRemoteIceCandidate(Candidate.Mid, Candidate.MLineIndex, Candidate.SDP)
```

<a id="sym-304196"></a>

## UPixelStreamingPeerComponent::OnIceConnectionChange

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPeerComponent.cpp, строка 160 · function

```
void UPixelStreamingPeerComponent::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState NewState)
```

AST · строки 160–170

```
162 Если (NewState == webrtc::PeerConnectionInterface::IceConnectionState::kIceConnectionConnected)
164   Вызывает OnIceConnection.Broadcast(0)
166 Иначе
166   Если (NewState == webrtc::PeerConnectionInterface::IceConnectionState::kIceConnectionDisconnected)
168     Вызывает OnIceDisconnection.Broadcast()
```

<a id="sym-304197"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPlayerModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreamingPlayer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-304198"></a>

## FPixelStreamingPlayerModule::StartupModule

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPlayerModule.cpp, строка 17 · function

```
void FPixelStreamingPlayerModule::StartupModule()
```

AST · строки 17–31

```
19 Вызывает FModuleManager::LoadModuleChecked<FWebSocketsModule>("WebSockets")
20 Вызывает rtc::InitializeSSL()
24 Вызывает AsyncTask(ENamedThreads::GameThread, []() { IConsoleVariable* CVarNegotiateCodecs = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.WebRTC.NegotiateCodecs")); if (CVarNegotiateCodecs) { CVarNegotiateCodecs->Set(true); } })
```

<a id="sym-304199"></a>

## FPixelStreamingPlayerModule::StartupModule::__anon5b4943fd0102

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPlayerModule.cpp, строка 24 · function

```
FPixelStreamingPlayerModule::StartupModule::__anon5b4943fd0102()
```

Лямбда AST · строки 24–30

```
24 Захват лямбды — []
25 Объявляет — IConsoleVariable* CVarNegotiateCodecs = IConsoleManager::Get().FindConsoleVariable(TEXT("PixelStreaming.WebRTC.NegotiateCodecs"));
26 Если (CVarNegotiateCodecs)
28   Вызывает CVarNegotiateCodecs->Set(true)
```

<a id="sym-304200"></a>

## FPixelStreamingPlayerModule::ShutdownModule

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPlayerModule.cpp, строка 32 · function

```
void FPixelStreamingPlayerModule::ShutdownModule()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-304201"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingPlayerPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreamingPlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-304202"></a>

## UPixelStreamingSignallingComponent::UPixelStreamingSignallingComponent

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 11 · function

```
UPixelStreamingSignallingComponent::UPixelStreamingSignallingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SignallingServerConnectionObserver значение MakeShared<FSignallingObserver>(this)
15 Записывает в SignallingConnection значение MakeUnique<FPixelStreamingSignallingConnection>(SignallingServerConnectionObserver)
```

<a id="sym-304203"></a>

## UPixelStreamingSignallingComponent::Connect

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 21 · function

```
void UPixelStreamingSignallingComponent::Connect(const FString & Url)
```

AST · строки 21–43

```
23 Вызывает SignallingConnection->SetKeepAlive(false)
24 Вызывает SignallingConnection->SetAutoReconnect(true)
25 Объявляет — FString URL = (MediaSource == nullptr ? Url : MediaSource->GetUrl());
27 Объявляет — TArray<FString> Components;
28 Вызывает URL.ParseIntoArray(Components, TEXT(":"), true)
30 Если (Components.Num() < 2)
32   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "Incorrectly formated connection URL. Ensure URL is in the format (protocol)://(ip):(port)")
33   Завершает вызов без значения
36 Если (Components.Num() == 2)
39   Обновляет URL операцией += с TEXT(":80")
42 Вызывает SignallingConnection->TryConnect(URL)
```

<a id="sym-304204"></a>

## UPixelStreamingSignallingComponent::Disconnect

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 45 · function

```
void UPixelStreamingSignallingComponent::Disconnect()
```

AST · строки 45–48

```
47 Вызывает SignallingConnection->Disconnect(TEXT("Pixel Streaming player plugin disconnected"))
```

<a id="sym-304205"></a>

## UPixelStreamingSignallingComponent::Subscribe

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 50 · function

```
void UPixelStreamingSignallingComponent::Subscribe(const FString & StreamerId)
```

Передаёт управление SignallingConnection->SendSubscribe с аргументами StreamerId. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает SignallingConnection->SendSubscribe(StreamerId)
```

<a id="sym-304206"></a>

## UPixelStreamingSignallingComponent::Unsubscribe

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 55 · function

```
void UPixelStreamingSignallingComponent::Unsubscribe()
```

Передаёт управление SignallingConnection->SendUnsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает SignallingConnection->SendUnsubscribe()
```

<a id="sym-304207"></a>

## UPixelStreamingSignallingComponent::SendOffer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 60 · function

```
void UPixelStreamingSignallingComponent::SendOffer(const FPixelStreamingSessionDescriptionWrapper & Offer)
```

AST · строки 60–70

```
62 Если (Offer.SDP == nullptr)
64   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "Send Offer failed: Offer was null")
66 Иначе
68   Вызывает SignallingConnection->SendOffer(*Offer.SDP)
```

<a id="sym-304208"></a>

## UPixelStreamingSignallingComponent::SendAnswer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 72 · function

```
void UPixelStreamingSignallingComponent::SendAnswer(const FPixelStreamingSessionDescriptionWrapper & Answer)
```

AST · строки 72–82

```
74 Если (Answer.SDP == nullptr)
76   Вызывает UE_LOGF(LogPixelStreamingPlayer, Error, "Send Answer failed: Answer was null")
78 Иначе
80   Вызывает SignallingConnection->SendAnswer(*Answer.SDP)
```

<a id="sym-304209"></a>

## UPixelStreamingSignallingComponent::SendIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 84 · function

```
void UPixelStreamingSignallingComponent::SendIceCandidate(const FPixelStreamingIceCandidateWrapper & CandidateWrapper)
```

AST · строки 84–87

```
86 Вызывает SignallingConnection->SendIceCandidate(*CandidateWrapper.ToWebRTC())
```

<a id="sym-304210"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 89 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConnected()
```

Передаёт управление Parent->OnConnected.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 89–92

```
91 Вызывает Parent->OnConnected.Broadcast()
```

<a id="sym-304211"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingDisconnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 94 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

Передаёт управление Parent->OnDisconnected.Broadcast с аргументами StatusCode, Reason, bWasClean. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 94–97

```
96 Вызывает Parent->OnDisconnected.Broadcast(StatusCode, Reason, bWasClean)
```

<a id="sym-304212"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingError

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 99 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingError(const FString & ErrorMsg)
```

Передаёт управление Parent->OnConnectionError.Broadcast с аргументами ErrorMsg. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 99–102

```
101 Вызывает Parent->OnConnectionError.Broadcast(ErrorMsg)
```

<a id="sym-304213"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConfig

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 104 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

Границы Ctags · строки 104–109

```
106 Объявляет — FPixelStreamingRTCConfigWrapper Wrapper;
107 Записывает в Wrapper.Config значение Config
108 Вызывает Parent->OnConfig.Broadcast(Wrapper)
```

<a id="sym-304214"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSessionDescription

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 111 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

Границы Ctags · строки 111–121

```
113 Если (Type == webrtc::SdpType::kOffer)
115   Вызывает Parent->OnOffer.Broadcast(Sdp)
117 Иначе
117   Если (Type == webrtc::SdpType::kAnswer)
119     Вызывает Parent->OnAnswer.Broadcast(Sdp)
```

<a id="sym-304215"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingRemoteIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 123 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

Границы Ctags · строки 123–127

```
125 Объявляет — FPixelStreamingIceCandidateWrapper CandidateWrapper(SdpMid, SdpMLineIndex, Sdp);
126 Вызывает Parent->OnIceCandidate.Broadcast(CandidateWrapper)
```

<a id="sym-304216"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPeerDataChannels

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 129 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

Границы Ctags · строки 129–132

```
130 Пустое тело функции.
```

<a id="sym-304217"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerCount

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 134 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerCount(uint32 Count)
```

Границы Ctags · строки 134–137

```
135 Пустое тело функции.
```

<a id="sym-304218"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerConnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 139 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

Границы Ctags · строки 139–143

```
142 Вызывает UE_LOGF(LogPixelStreamingPlayer, Warning, "Warning: Received message about player connected from SS, this very likely means you have misconfigured the Pixel Streaming player connection and entered the streamer port. Please check your connect node and ensure it using the player port, e.g. 80 (or no port).")
```

<a id="sym-304219"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerDisconnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 145 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

Границы Ctags · строки 145–149

```
148 Вызывает UE_LOGF(LogPixelStreamingPlayer, Warning, "Warning: Received message about player disconnected from SS, this very likely means you have misconfigured the Pixel Streaming player connection and entered the streamer port. Please check your connect node and ensure it using the player port, e.g. 80 (or no port).")
```

<a id="sym-304220"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSFUPeerDataChannels

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 151 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

Границы Ctags · строки 151–154

```
152 Пустое тело функции.
```

<a id="sym-304221"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingStreamerList

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 156 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

Передаёт управление Parent->OnStreamerListCallback с аргументами StreamerList. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 156–159

```
158 Вызывает Parent->OnStreamerListCallback(StreamerList)
```

<a id="sym-304222"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnPlayerRequestsBitrate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 161 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

Границы Ctags · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-304223"></a>

## UPixelStreamingSignallingComponent::AsyncRequestStreamerList

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Private/PixelStreamingSignallingComponent.cpp, строка 165 · function

```
void UPixelStreamingSignallingComponent::AsyncRequestStreamerList(const TFunction<void (const TArray<FString> &)> & Callback)
```

AST · строки 165–169

```
167 Записывает в OnStreamerListCallback значение Callback
168 Вызывает SignallingConnection->RequestStreamerList()
```

<a id="sym-304224"></a>

## UPixelStreamingMediaTexture::BeginDestroy

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingMediaTexture.h, строка 22 · prototype

```
void UPixelStreamingMediaTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0305.md#sym-304154)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-304225"></a>

## UPixelStreamingMediaTexture::GetResourceSizeEx

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingMediaTexture.h, строка 23 · prototype

```
void UPixelStreamingMediaTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0305.md#sym-304156)

<a id="sym-304226"></a>

## UPixelStreamingMediaTexture::CreateResource

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingMediaTexture.h, строка 26 · prototype

```
FTextureResource * UPixelStreamingMediaTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0305.md#sym-304157)

Комментарий исходника

```
UTexture implementation
```

<a id="sym-304227"></a>

## UPixelStreamingMediaTexture::OnFrame

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingMediaTexture.h, строка 29 · prototype

```
void UPixelStreamingMediaTexture::OnFrame(FTextureRHIRef Frame)
```

[Разбор связанной реализации](symbols-0305.md#sym-304158)

Комментарий исходника

```
FPixelStreamingVideoSink implementation
```

<a id="sym-304228"></a>

## UPixelStreamingMediaTexture::InitializeResources

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingMediaTexture.h, строка 32 · prototype

```
void UPixelStreamingMediaTexture::InitializeResources()
```

[Разбор связанной реализации](symbols-0305.md#sym-304160)

<a id="sym-304229"></a>

## UPixelStreamingMediaTexture::UpdateTextureReference

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingMediaTexture.h, строка 35 · prototype

```
void UPixelStreamingMediaTexture::UpdateTextureReference(FRHICommandList & RHICmdList,FTextureRHIRef Reference)
```

[Разбор связанной реализации](symbols-0305.md#sym-304162)

Комментарий исходника

```
updates the internal texture resource after each frame.
```

<a id="sym-304230"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingOnIceCandidate,UPixelStreamingPeerComponent,OnIceCandidate,FPixelStreamingIceCandidateWrapper,Candidate)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304231"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingOnIceConnection,UPixelStreamingPeerComponent,OnIceConnection,int,Number)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304232"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE(FPixelStreamingOnIceDisconnection,UPixelStreamingPeerComponent,OnIceDisconnection)
```

[Одноимённые определения макроса](macros.md#macro-292)

<a id="sym-304233"></a>

## UPixelStreamingPeerComponent::SetConfig

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 30 · prototype

```
void UPixelStreamingPeerComponent::SetConfig(const FPixelStreamingRTCConfigWrapper & Config)
```

[Разбор связанной реализации](symbols-0305.md#sym-304177)

Комментарий исходника

```
Sets the RTC Configuration for this Peer Connection.
@param Config The RTC configuration for this Peer Connection. Obtained from the signalling server On Config event.
```

<a id="sym-304234"></a>

## UPixelStreamingPeerComponent::CreateOffer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 37 · prototype

```
FPixelStreamingSessionDescriptionWrapper UPixelStreamingPeerComponent::CreateOffer()
```

[Разбор связанной реализации](symbols-0305.md#sym-304182)

Комментарий исходника

```
Creates an offer.
@return The offer object generated. Send this to the signalling server to initiate negotiation.
```

<a id="sym-304235"></a>

## UPixelStreamingPeerComponent::CreateAnswer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 45 · prototype

```
FPixelStreamingSessionDescriptionWrapper UPixelStreamingPeerComponent::CreateAnswer(const FString & Offer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304186)

Комментарий исходника

```
Creates an answer to the given offer objet that was provided.
@param Offer The offer SDP string to create an answer for. Should be obtained from the signalling server On Offer event.
@return The answer object generated. Send this to the signalling server to complete negotiation.
```

<a id="sym-304236"></a>

## UPixelStreamingPeerComponent::ReceiveAnswer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 52 · prototype

```
void UPixelStreamingPeerComponent::ReceiveAnswer(const FString & Offer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304191)

Комментарий исходника

```
Receives an answer from a streamer after we've sent an offer to receive.
@param Offer The answer SDP. Should be obtained from the signalling server On Answer event.
```

<a id="sym-304237"></a>

## UPixelStreamingPeerComponent::ReceiveIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 59 · prototype

```
void UPixelStreamingPeerComponent::ReceiveIceCandidate(const FPixelStreamingIceCandidateWrapper & Candidate)
```

[Разбор связанной реализации](symbols-0305.md#sym-304195)

Комментарий исходника

```
Notify the peer connection of an ICE candidate sent by the singalling connection.
@param Candidate Provided by the singalling connection.
```

<a id="sym-304238"></a>

## UPixelStreamingPeerComponent::OnIceConnectionChange

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingPeerComponent.h, строка 88 · prototype

```
void UPixelStreamingPeerComponent::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState)
```

[Разбор связанной реализации](symbols-0305.md#sym-304196)

<a id="sym-304239"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE(FPixelStreamingSignallingComponentConnected,UPixelStreamingSignallingComponent,OnConnected)
```

[Одноимённые определения макроса](macros.md#macro-292)

<a id="sym-304240"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingSignallingComponentConnectionError,UPixelStreamingSignallingComponent,OnConnectionError,const FString &,ErrorMsg)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304241"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams(FPixelStreamingSignallingComponentDisconnected,UPixelStreamingSignallingComponent,OnDisconnected,int32,StatusCode,const FString &,Reason,bool,bWasClean)
```

[Одноимённые определения макроса](macros.md#macro-299)

<a id="sym-304242"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingSignallingComponentConfig,UPixelStreamingSignallingComponent,OnConfig,FPixelStreamingRTCConfigWrapper,Config)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304243"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingSignallingComponentOffer,UPixelStreamingSignallingComponent,OnOffer,const FString &,Offer)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304244"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingSignallingComponentAnswer,UPixelStreamingSignallingComponent,OnAnswer,const FString &,Answer)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304245"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPixelStreamingSignallingComponentIceCandidate,UPixelStreamingSignallingComponent,OnIceCandidate,FPixelStreamingIceCandidateWrapper,Candidate)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-304246"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FPixelStreamingSignallingComponentDataChannels,UPixelStreamingSignallingComponent,OnDataChannels,int32,SendStreamId,int32,RecvStreamId)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-304247"></a>

## UPixelStreamingSignallingComponent::Connect

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 36 · prototype

```
void UPixelStreamingSignallingComponent::Connect(const FString & Url)
```

[Разбор связанной реализации](symbols-0305.md#sym-304203)

Комментарий исходника

```
Attempt to connect to a specified signalling server.
@param Url The url of the signalling server. Ignored if this component has a MediaSource. In that case the URL on the media source will be used instead.
```

<a id="sym-304248"></a>

## UPixelStreamingSignallingComponent::Disconnect

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 42 · prototype

```
void UPixelStreamingSignallingComponent::Disconnect()
```

[Разбор связанной реализации](symbols-0305.md#sym-304204)

Комментарий исходника

```
Disconnect from the signalling server. No action if no connection exists.
```

<a id="sym-304249"></a>

## UPixelStreamingSignallingComponent::Subscribe

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 49 · prototype

```
void UPixelStreamingSignallingComponent::Subscribe(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304205)

Комментарий исходника

```
Send a subscribe message to the signalling server to subscribe to a specific streamer.
@param StreamerId The name of the streamer to subscribe to.
```

<a id="sym-304250"></a>

## UPixelStreamingSignallingComponent::Unsubscribe

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 55 · prototype

```
void UPixelStreamingSignallingComponent::Unsubscribe()
```

[Разбор связанной реализации](symbols-0305.md#sym-304206)

Комментарий исходника

```
Send an unsubscribe message to the signalling server to unsubscribe from a streamer.
```

<a id="sym-304251"></a>

## UPixelStreamingSignallingComponent::SendOffer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 62 · prototype

```
void UPixelStreamingSignallingComponent::SendOffer(const FPixelStreamingSessionDescriptionWrapper & Offer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304207)

Комментарий исходника

```
Send an offer created from a Peer Connection to the signalling server.
@param Offer The answer object created from calling CreateAnswer on a Peer Connection.
```

<a id="sym-304252"></a>

## UPixelStreamingSignallingComponent::SendAnswer

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 69 · prototype

```
void UPixelStreamingSignallingComponent::SendAnswer(const FPixelStreamingSessionDescriptionWrapper & Answer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304208)

Комментарий исходника

```
Send an answer created from a Peer Connection to the signalling server.
@param Answer The answer object created from calling CreateAnswer on a Peer Connection.
```

<a id="sym-304253"></a>

## UPixelStreamingSignallingComponent::SendIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 76 · prototype

```
void UPixelStreamingSignallingComponent::SendIceCandidate(const FPixelStreamingIceCandidateWrapper & CandidateWrapper)
```

[Разбор связанной реализации](symbols-0305.md#sym-304209)

Комментарий исходника

```
Send an Ice Candidate to the signalling server that is generated from a Peer Connection.
@param Candidate The Ice Candidate object generated from a Peer Connection.
```

<a id="sym-304254"></a>

## UPixelStreamingSignallingComponent::AsyncRequestStreamerList

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 127 · prototype

```
void UPixelStreamingSignallingComponent::AsyncRequestStreamerList(const TFunction<void (const TArray<FString> &)> & Callback)
```

[Разбор связанной реализации](symbols-0305.md#sym-304223)

Комментарий исходника

```
Used by the async bp node
```

<a id="sym-304255"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::FSignallingObserver

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 133 · function

```
UPixelStreamingSignallingComponent::FSignallingObserver::FSignallingObserver(UPixelStreamingSignallingComponent * InParent)
```

AST · строки 133–134

```
134 Инициализирует — : Parent(InParent)
134 Пустое тело функции.
```

<a id="sym-304256"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 139 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConnected()
```

[Разбор связанной реализации](symbols-0305.md#sym-304210)

Комментарий исходника

```

ISignallingServerConnectionObserver implementation.
```

<a id="sym-304257"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingDisconnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 140 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingDisconnected(int32 StatusCode,const FString & Reason,bool bWasClean)
```

[Разбор связанной реализации](symbols-0305.md#sym-304211)

<a id="sym-304258"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingError

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 141 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingError(const FString & ErrorMsg)
```

[Разбор связанной реализации](symbols-0305.md#sym-304212)

<a id="sym-304259"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConfig

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 142 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingConfig(const webrtc::PeerConnectionInterface::RTCConfiguration & Config)
```

[Разбор связанной реализации](symbols-0305.md#sym-304213)

<a id="sym-304260"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSessionDescription

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 143 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSessionDescription(webrtc::SdpType Type,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0305.md#sym-304214)

<a id="sym-304261"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingRemoteIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 144 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingRemoteIceCandidate(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

[Разбор связанной реализации](symbols-0305.md#sym-304215)

<a id="sym-304262"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPeerDataChannels

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 145 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPeerDataChannels(int32 SendStreamId,int32 RecvStreamId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304216)

<a id="sym-304263"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerCount

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 146 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerCount(uint32 Count)
```

[Разбор связанной реализации](symbols-0305.md#sym-304217)

<a id="sym-304264"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerConnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 147 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerConnected(FPixelStreamingPlayerId PlayerId,const FPixelStreamingPlayerConfig & PlayerConfig,bool bSendOffer)
```

[Разбор связанной реализации](symbols-0305.md#sym-304218)

<a id="sym-304265"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerDisconnected

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 148 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingPlayerDisconnected(FPixelStreamingPlayerId PlayerId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304219)

<a id="sym-304266"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSFUPeerDataChannels

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 149 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSFUPeerDataChannels(FPixelStreamingPlayerId SFUId,FPixelStreamingPlayerId PlayerId,int32 SendStreamId,int32 RecvStreamId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304220)

<a id="sym-304267"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSessionDescription

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 150 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingSessionDescription(FPixelStreamingPlayerId PlayerId,webrtc::SdpType Type,const FString & Sdp)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-304268"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingRemoteIceCandidate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 151 · function

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingRemoteIceCandidate(FPixelStreamingPlayerId PlayerId,const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-304269"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingStreamerList

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 152 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnSignallingStreamerList(const TArray<FString> & StreamerList)
```

[Разбор связанной реализации](symbols-0305.md#sym-304221)

<a id="sym-304270"></a>

## UPixelStreamingSignallingComponent::FSignallingObserver::OnPlayerRequestsBitrate

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingSignallingComponent.h, строка 153 · prototype

```
void UPixelStreamingSignallingComponent::FSignallingObserver::OnPlayerRequestsBitrate(FPixelStreamingPlayerId PlayerId,int MinBitrate,int MaxBitrate)
```

[Разбор связанной реализации](symbols-0305.md#sym-304222)

<a id="sym-304271"></a>

## FPixelStreamingRTCConfigWrapper::GENERATED_USTRUCT_BODY

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingWebRTCWrappers.h, строка 14 · prototype

```
FPixelStreamingRTCConfigWrapper::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-304272"></a>

## FPixelStreamingSessionDescriptionWrapper::GENERATED_USTRUCT_BODY

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingWebRTCWrappers.h, строка 24 · prototype

```
FPixelStreamingSessionDescriptionWrapper::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-304273"></a>

## FPixelStreamingIceCandidateWrapper::FPixelStreamingIceCandidateWrapper

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingWebRTCWrappers.h, строка 36 · prototype

```
GENERATED_USTRUCT_BODY () FPixelStreamingIceCandidateWrapper::FPixelStreamingIceCandidateWrapper()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304274"></a>

## FPixelStreamingIceCandidateWrapper::FPixelStreamingIceCandidateWrapper

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingWebRTCWrappers.h, строка 38 · function

```
FPixelStreamingIceCandidateWrapper::FPixelStreamingIceCandidateWrapper(const webrtc::IceCandidateInterface & Candidate)
```

AST · строки 38–45

```
40 Записывает в Mid значение UTF8_TO_TCHAR(Candidate.sdp_mid().c_str())
41 Записывает в MLineIndex значение Candidate.sdp_mline_index()
42 Объявляет — std::string TempStr;
43 Вызывает verifyf(Candidate.ToString(&TempStr), TEXT("Failed to serialize IceCandidate"))
44 Записывает в SDP значение UTF8_TO_TCHAR(TempStr.c_str())
```

<a id="sym-304275"></a>

## FPixelStreamingIceCandidateWrapper::FPixelStreamingIceCandidateWrapper

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingWebRTCWrappers.h, строка 47 · function

```
FPixelStreamingIceCandidateWrapper::FPixelStreamingIceCandidateWrapper(const FString & SdpMid,int SdpMLineIndex,const FString & Sdp)
```

AST · строки 47–52

```
49 Записывает в Mid значение TCHAR_TO_UTF8(*SdpMid)
50 Записывает в MLineIndex значение SdpMLineIndex
51 Записывает в SDP значение TCHAR_TO_UTF8(*Sdp)
```

<a id="sym-304276"></a>

## FPixelStreamingIceCandidateWrapper::ToWebRTC

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayer/Public/PixelStreamingWebRTCWrappers.h, строка 54 · function

```
TUniquePtr<webrtc::IceCandidateInterface> FPixelStreamingIceCandidateWrapper::ToWebRTC() const
```

AST · строки 54–60

```
56 Объявляет — webrtc::SdpParseError Error;
57 Объявляет — TUniquePtr<webrtc::IceCandidateInterface> Candidate = TUniquePtr<webrtc::IceCandidateInterface>(webrtc::CreateIceCandidate(TCHAR_TO_UTF8(*Mid), MLineIndex, TCHAR_TO_UTF8(*SDP), &Error));
58 Вызывает verifyf(Candidate, TEXT("Failed to create ICE candicate: %hs"), Error.description.c_str())
59 Возвращает Candidate
```

<a id="sym-304277"></a>

## UPixelStreamingMediaTextureFactory::UPixelStreamingMediaTextureFactory

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.cpp, строка 10 · function

```
UPixelStreamingMediaTextureFactory::UPixelStreamingMediaTextureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UPixelStreamingMediaTexture::StaticClass()
```

<a id="sym-304278"></a>

## UPixelStreamingMediaTextureFactory::GetDisplayName

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.cpp, строка 19 · function

```
FText UPixelStreamingMediaTextureFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaTextureFactoryDisplayName", "Pixel Streaming Media Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("MediaTextureFactoryDisplayName", "Pixel Streaming Media Texture")
```

<a id="sym-304279"></a>

## UPixelStreamingMediaTextureFactory::GetMenuCategories

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.cpp, строка 24 · function

```
uint32 UPixelStreamingMediaTextureFactory::GetMenuCategories() const
```

AST · строки 24–27

```
26 Возвращает EAssetTypeCategories::Textures
```

<a id="sym-304280"></a>

## UPixelStreamingMediaTextureFactory::FactoryCreateNew

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.cpp, строка 29 · function

```
UObject * UPixelStreamingMediaTextureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 29–38

```
31 Если (UPixelStreamingMediaTexture* Resource = NewObject<UPixelStreamingMediaTexture>(InParent, InName, Flags | RF_Transactional))
33   Вызывает Resource->UpdateResource()
34   Возвращает Resource
37 Возвращает nullptr
```

<a id="sym-304281"></a>

## UPixelStreamingMediaTextureFactory::GetDisplayName

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.h, строка 17 · prototype

```
FText UPixelStreamingMediaTextureFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304278)

<a id="sym-304282"></a>

## UPixelStreamingMediaTextureFactory::GetMenuCategories

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.h, строка 18 · prototype

```
uint32 UPixelStreamingMediaTextureFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304279)

<a id="sym-304283"></a>

## UPixelStreamingMediaTextureFactory::FactoryCreateNew

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingMediaTextureFactory.h, строка 19 · prototype

```
UObject * UPixelStreamingMediaTextureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0305.md#sym-304280)

<a id="sym-304284"></a>

## FPixelStreamingPlayerEditorModule::StartupModule

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingPlayerEditorModule.cpp, строка 10 · function

```
void FPixelStreamingPlayerEditorModule::StartupModule()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-304285"></a>

## FPixelStreamingPlayerEditorModule::ShutdownModule

Plugins/Experimental/PixelStreamingPlayer/Source/PixelStreamingPlayerEditor/Private/PixelStreamingPlayerEditorModule.cpp, строка 11 · function

```
void FPixelStreamingPlayerEditorModule::ShutdownModule()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-304286"></a>

## PlainProps::FSchemaBinding::CalculateSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 28 · function

```
uint32 PlainProps::FSchemaBinding::CalculateSize() const
```

AST · строки 28–35

```
30 Объявляет — uint32 Out = sizeof(FSchemaBinding) + (NumMembers + NumInnerRanges) * sizeof(FMemberBindType);
31 Записывает в Out значение Align(Out + NumMembers * sizeof(uint32), sizeof(uint32))
32 Записывает в Out значение Align(Out + NumInnerIds * sizeof(FInnerId), sizeof(FInnerId))
33 Записывает в Out значение Align(Out + NumInnerRanges * sizeof(FRangeBinding), sizeof(FRangeBinding))
34 Возвращает Out
```

<a id="sym-304287"></a>

## PlainProps::ICustomBinding::DiffCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 39 · function

```
bool PlainProps::ICustomBinding::DiffCustom(const void * StructA,const void * StructB,FDiffContext & Ctx) const
```

AST · строки 39–43

```
42 Возвращает DiffCustom(StructA, StructB, static_cast<const FBindContext&>(Ctx))
```

<a id="sym-304288"></a>

## PlainProps::FMemberVisitor::FMemberVisitor

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 47 · function

```
PlainProps::FMemberVisitor::FMemberVisitor(const FSchemaBinding & InSchema)
```

AST · строки 47–50

```
48 Инициализирует — : Schema(InSchema) , NumMembers(InSchema.NumMembers)
50 Пустое тело функции.
```

<a id="sym-304289"></a>

## PlainProps::FMemberVisitor::PeekKind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 52 · function

```
EMemberKind PlainProps::FMemberVisitor::PeekKind() const
```

AST · строки 52–55

```
54 Возвращает PeekType().GetKind()
```

<a id="sym-304290"></a>

## PlainProps::FMemberVisitor::PeekType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 57 · function

```
FMemberBindType PlainProps::FMemberVisitor::PeekType() const
```

AST · строки 57–61

```
59 Вызывает check(HasMore())
60 Возвращает Schema.Members[MemberIdx]
```

<a id="sym-304291"></a>

## PlainProps::FMemberVisitor::PeekOffset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 63 · function

```
uint32 PlainProps::FMemberVisitor::PeekOffset() const
```

AST · строки 63–67

```
65 Вызывает check(HasMore())
66 Возвращает Schema.GetOffsets()[MemberIdx]
```

<a id="sym-304292"></a>

## PlainProps::FMemberVisitor::GrabMemberOffset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 69 · function

```
uint64 PlainProps::FMemberVisitor::GrabMemberOffset()
```

AST · строки 69–72

```
71 Возвращает Schema.GetOffsets()[MemberIdx++]
```

<a id="sym-304293"></a>

## PlainProps::FMemberVisitor::GrabLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 74 · function

```
FLeafMemberBinding PlainProps::FMemberVisitor::GrabLeaf()
```

AST · строки 74–81

```
76 Объявляет — FUnpackedLeafBindType Leaf = PeekType().AsLeaf();
77 Объявляет — FOptionalEnumId Enum = Leaf.Type == ELeafBindType::Enum ? ToOptional(GrabEnumSchema()) : NoId;
78 Объявляет — uint64 Offset = GrabMemberOffset();
80 Возвращает {Leaf, Enum, Offset}
```

<a id="sym-304294"></a>

## PlainProps::FMemberVisitor::GrabStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 83 · function

```
FStructMemberBinding PlainProps::FMemberVisitor::GrabStruct()
```

AST · строки 83–87

```
85 Вызывает checkf(!PeekType().AsStruct().IsDynamic, TEXT("Bound structs can't be dynamic"))
86 Возвращает { PeekType().AsStruct(), GrabInnerId().AsStructBindId(), GrabMemberOffset() }
```

<a id="sym-304295"></a>

## PlainProps::HasSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 89 · function

```
bool PlainProps::HasSchema(FMemberBindType Type)
```

AST · строки 89–92

```
91 Возвращает Type.IsStruct() || Type.AsLeaf().Bind.Type == ELeafBindType::Enum
```

<a id="sym-304296"></a>

## PlainProps::FMemberVisitor::GrabInnerTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 94 · function

```
TConstArrayView<FMemberBindType> PlainProps::FMemberVisitor::GrabInnerTypes()
```

AST · строки 94–100

```
96 Объявляет — const int32 Idx = InnerRangeIdx;
97 Объявляет — const TConstArrayView<FMemberBindType> All(Schema.GetInnerRangeTypes(), Schema.NumInnerRanges);
98 Цикл с условием — while (All[InnerRangeIdx++].IsRange())
99 Возвращает All.Slice(Idx, InnerRangeIdx - Idx)
```

<a id="sym-304297"></a>

## PlainProps::FMemberVisitor::GrabRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 102 · function

```
FRangeMemberBinding PlainProps::FMemberVisitor::GrabRange()
```

AST · строки 102–112

```
104 Объявляет — ESizeType MaxSize = PeekType().AsRange().MaxSize;
105 Объявляет — const FRangeBinding* RangeBindings = Schema.GetRangeBindings() + InnerRangeIdx;
106 Вызывает check(MaxSize == RangeBindings[0].GetSizeType())
107 Объявляет — FMemberBindTypeRange InnerTypes = GrabInnerTypes();
108 Объявляет — FOptionalInnerId InnermostId = HasSchema(InnerTypes.Last()) ? ToOptional(GrabInnerId()) : NoId;
109 Объявляет — uint64 Offset = GrabMemberOffset();
111 Возвращает { &InnerTypes[0], RangeBindings, static_cast<uint16>(InnerTypes.Num()), InnermostId, Offset}
```

<a id="sym-304298"></a>

## PlainProps::FMemberVisitor::SkipMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 114 · function

```
void PlainProps::FMemberVisitor::SkipMember()
```

AST · строки 114–128

```
116 Объявляет — FMemberBindType Type = PeekType();
117 Если (Type.IsRange())
119   Объявляет — FMemberBindTypeRange InnerTypes = GrabInnerTypes();
120   Обновляет InnerIdIdx операцией += с HasSchema(InnerTypes.Last())
122 Иначе
124   Обновляет InnerIdIdx операцией += с HasSchema(Type)
127 Операция — ++MemberIdx
```

<a id="sym-304299"></a>

## PlainProps::FMemberVisitor::GrabSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 130 · function

```
FBindId PlainProps::FMemberVisitor::GrabSuper()
```

AST · строки 130–137

```
132 Вызывает check(MemberIdx == 0)
133 Вызывает checkSlow(Schema.Members[0].AsByte() == SuperStructType.AsByte())
134 Записывает в MemberIdx значение 1
135 Записывает в InnerIdIdx значение 1
136 Возвращает Schema.GetInnerIds()[0].AsStructBindId()
```

<a id="sym-304300"></a>

## PlainProps::FMemberVisitor::GrabInnerId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 139 · function

```
FInnerId PlainProps::FMemberVisitor::GrabInnerId()
```

AST · строки 139–143

```
141 Вызывает check(InnerIdIdx < Schema.NumInnerIds)
142 Возвращает Schema.GetInnerIds()[InnerIdIdx++]
```

<a id="sym-304301"></a>

## PlainProps::FRangeBinding::FRangeBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 147 · function

```
PlainProps::FRangeBinding::FRangeBinding(const IItemRangeBinding & Binding,ESizeType SizeType)
```

AST · строки 147–152

```
148 Инициализирует — : Handle(uint64(&Binding) | uint8(SizeType))
150 Вызывает check(&Binding == &AsItemBinding())
151 Вызывает check(SizeType == GetSizeType())
```

<a id="sym-304302"></a>

## PlainProps::FRangeBinding::FRangeBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 154 · function

```
PlainProps::FRangeBinding::FRangeBinding(const ILeafRangeBinding & Binding,ESizeType SizeType)
```

AST · строки 154–159

```
155 Инициализирует — : Handle(uint64(&Binding) | uint8(SizeType) | LeafMask)
157 Вызывает check(&Binding == &AsLeafBinding())
158 Вызывает check(SizeType == GetSizeType())
```

<a id="sym-304303"></a>

## PlainProps::GetInnerRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 163 · function

```
FRangeMemberBinding PlainProps::GetInnerRange(FRangeMemberBinding In)
```

AST · строки 163–168

```
165 Вызывает check(In.NumRanges > 1)
166 Вызывает check(In.InnerTypes[0].IsRange())
167 Возвращает { In.InnerTypes + 1, In.RangeBindings + 1, static_cast<uint16>(In.NumRanges - 1), In.InnermostId }
```

<a id="sym-304304"></a>

## PlainProps::FLeafRangeAllocator::Allocate

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 172 · function

```
void * PlainProps::FLeafRangeAllocator::Allocate(uint64 Num,SIZE_T LeafSize)
```

AST · строки 172–177

```
174 Вызывает check(!Range)
175 Записывает в Range значение FBuiltRange::Create(Scratch, Num, LeafSize)
176 Возвращает Range->Data
```

<a id="sym-304305"></a>

## PlainProps::Cull

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 181 · function

```
bool PlainProps::Cull(FIdWindow Window,uint32 Id)
```

AST · строки 181–184

```
183 Возвращает Id - Window.Min < Window.Num
```

<a id="sym-304306"></a>

## PlainProps::UpdateCulling

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 186 · function

```
void PlainProps::UpdateCulling(FIdWindow & Window,uint32 Id)
```

AST · строки 186–200

```
188 Если (Window.Num == 0)
190   Записывает в Window значение { Id, 1 }
192 Иначе
192   Если (Id < Window.Min)
194     Записывает в Window значение { Id, Window.Num + Window.Min - Id }
196   Иначе
198     Записывает в Window.Num значение FMath::Max(1u + Id - Window.Min, Window.Num)
```

<a id="sym-304307"></a>

## PlainProps::FCustomBindingHandle::operator bool

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 207 · function

```
PlainProps::FCustomBindingHandle::operator bool()
```

Границы Ctags · строки 207–207

```
207 Возвращает !!Value
```

<a id="sym-304308"></a>

## PlainProps::FCustomBindingHandle::GetBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 208 · function

```
ICustomBinding * & PlainProps::FCustomBindingHandle::GetBinding()
```

Возвращает результат индексирования Value значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Value.

Границы Ctags · строки 208–208

```
208 Возвращает Value[0]
```

<a id="sym-304309"></a>

## PlainProps::FCustomBindingHandle::GetInners

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 209 · function

```
FInnersHandle & PlainProps::FCustomBindingHandle::GetInners()
```

Границы Ctags · строки 209–209

```
209 Возвращает reinterpret_cast<FInnersHandle&>(Value[Max])
```

<a id="sym-304310"></a>

## PlainProps::FCustomBindingHandle::GetDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 210 · function

```
FStructDeclarationPtr & PlainProps::FCustomBindingHandle::GetDeclaration()
```

Границы Ctags · строки 210–210

```
210 Возвращает reinterpret_cast<FStructDeclarationPtr&>(Value[Max*2])
```

<a id="sym-304311"></a>

## PlainProps::FCustomBindingHandle::Free

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 212 · function

```
void PlainProps::FCustomBindingHandle::Free()
```

AST · строки 212–212

```
212 Вызывает GetDeclaration().~FStructDeclarationPtr()
```

<a id="sym-304312"></a>

## PlainProps::FCustomBindingMap::FCustomBindingMap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 215 · function

```
PlainProps::FCustomBindingMap::FCustomBindingMap(FDebugIds Dbg)
```

AST · строки 215–217

```
216 Инициализирует — : Debug(Dbg)
217 Пустое тело функции.
```

<a id="sym-304313"></a>

## PlainProps::FCustomBindingMap::~FCustomBindingMap

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 219 · function

```
PlainProps::FCustomBindingMap::~FCustomBindingMap()
```

AST · строки 219–228

```
221 Цикл — for (TSparseSet<FBindId>::TConstIterator It(Keys); It; ++It)
223   Объявляет — int32 Idx = It.GetId().AsInteger();
224   Объявляет — FCustomBindingHandle Handle = {Values + Idx, MaxValues};
225   Вызывает Handle.Free()
227 Вызывает FMemory::Free(Values)
```

<a id="sym-304314"></a>

## PlainProps::FCustomBindingMap::Bind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 230 · function

```
void PlainProps::FCustomBindingMap::Bind(FBindId Id,ICustomBinding & Binding,FStructDeclarationPtr && Declaration,FInnersHandle LoweredInners)
```

AST · строки 230–265

```
233 Объявляет — bool bExists = false;
234 Объявляет — int32 SetIdx = Keys.Add(Id, &bExists).AsInteger();
235 Вызывает checkf(!bExists, TEXT("'%s' already bound"), *Debug.Print(Id))
238 Объявляет — uint32 MaxKeys = static_cast<uint32>(Keys.GetMaxIndex());
239 Если (MaxValues < MaxKeys)
241   Объявляет — constexpr SIZE_T ValueSize = sizeof(ICustomBinding*) + sizeof(FStructDeclarationPtr) + sizeof(FInnersHandle);
243   Объявляет — FCustomBindingHandle Old = { Values, MaxValues };
244   Записывает в MaxValues значение FMath::RoundUpToPowerOfTwo(FMath::Max(MaxKeys, 4u))
245   Записывает в Values значение static_cast<ICustomBinding**>(FMemory::MallocZeroed(MaxValues * ValueSize))
247   Если (Old)
249     Объявляет — FCustomBindingHandle New = { Values, MaxValues };
250     Вызывает FMemory::Memcpy(&New.GetBinding(), &Old.GetBinding(), Old.Max * sizeof(ICustomBinding*))
251     Вызывает FMemory::Memcpy(&New.GetDeclaration(), &Old.GetDeclaration(), Old.Max * sizeof(FStructDeclaration*))
252     Вызывает FMemory::Memcpy(&New.GetInners(), &Old.GetInners(), Old.Max * sizeof(FInnersHandle))
253     Вызывает FMemory::Free(Old.Value)
258 Объявляет — FCustomBindingHandle Value = {Values + SetIdx, MaxValues};
259 Записывает в Value.GetBinding() значение &Binding
260 Записывает в Value.GetInners() значение LoweredInners
261 Операция — new (&Value.GetDeclaration()) FStructDeclarationPtr(MoveTemp(Declaration))
262 Вызывает check(LoweredInners.Idx == Value.GetInners().Idx)
264 Вызывает UpdateCulling(/* in-out */ Window, Id.Idx)
```

<a id="sym-304315"></a>

## PlainProps::FCustomBindingMap::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 267 · function

```
FCustomBindingHandle PlainProps::FCustomBindingMap::Find(FBindId Id) const
```

AST · строки 267–277

```
269 Если (Cull(Window, Id.Idx))
271   Если (FSetElementId Idx = Keys.FindId(Id); Idx.IsValidId())
273     Возвращает {Values + Idx.AsInteger(), MaxValues}
276 Возвращает {}
```

<a id="sym-304316"></a>

## PlainProps::FCustomBindingMap::Drop

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 279 · function

```
void PlainProps::FCustomBindingMap::Drop(FBindId Id)
```

AST · строки 279–289

```
281 Если (FSetElementId Idx = Keys.FindId(Id); Idx.IsValidId())
283   Объявляет — FCustomBindingHandle Handle = {Values + Idx.AsInteger(), MaxValues};
284   Вызывает Handle.Free()
287 Объявляет — int32 NumRemoved = Keys.Remove(Id);
288 Вызывает checkf(NumRemoved == 1, TEXT("'%s' unbound"), *Debug.Print(Id))
```

<a id="sym-304317"></a>

## PlainProps::StoreInners

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 293 · function

```
FInnersHandle PlainProps::StoreInners(TArray<FInnerStruct> & All,TConstArrayView<FInnerStruct> In)
```

AST · строки 293–305

```
295 Если (uint32 Num = static_cast<uint32>(In.Num()))
299   Объявляет — FInnersHandle Out = { Num, static_cast<uint32>(All.Num()) };
300   Вызывает All.Append(In)
301   Возвращает Out
304 Возвращает {}
```

<a id="sym-304318"></a>

## PlainProps::FetchInners

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 307 · function

```
TConstArrayView<FInnerStruct> PlainProps::FetchInners(const TArray<FInnerStruct> & All,FInnersHandle In)
```

AST · строки 307–314

```
309 Если (int32 Num = static_cast<int32>(In.Num))
311   Возвращает { &All[In.Idx], Num }
313 Возвращает {}
```

<a id="sym-304319"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 316 · function

```
bool PlainProps::operator ==(FInnerStruct A,FInnerStruct B)
```

AST · строки 316–316

```
316 Возвращает A.Name == B.Name && A.Id == B.Id
```

<a id="sym-304320"></a>

## PlainProps::ValidateStructSpec

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 320 · function

```
void PlainProps::ValidateStructSpec(const FStructSpec & Spec,const FDebugIds & Ids)
```

AST · строки 320–330

```
322 Ветка препроцессора — #if DO_CHECK
323   Вызывает check(Spec.MemberNames.Num() == Spec.MemberTypes.Num())
324   Цикл — for (int32 Idx = 0, Num = Spec.MemberNames.Num(); Idx < Num; ++Idx)
326     Вызывает checkf(Spec.MemberTypes[Idx], TEXT("The declared member '%s' at member index '%d' in '%s' has not been specified"), *Ids.Print(Spec.MemberNames[Idx]), Idx, *Ids.Print(Spec.Id))
```

<a id="sym-304321"></a>

## PlainProps::FCustomBindings::FCustomBindings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 334 · function

```
PlainProps::FCustomBindings::FCustomBindings(TArray<FInnerStruct> & Inners,FDebugIds Dbg)
```

AST · строки 334–334

```
334 Инициализирует — : Map(Dbg), BottomInners(Inners)
334 Пустое тело функции.
```

<a id="sym-304322"></a>

## PlainProps::FCustomBindings::FCustomBindings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 335 · function

```
PlainProps::FCustomBindings::FCustomBindings(const FCustomBindings * Under)
```

AST · строки 335–335

```
335 Инициализирует — : Map(Under->Map.Debug), BottomInners(Under->BottomInners)
335 Пустое тело функции.
```

<a id="sym-304323"></a>

## PlainProps::FCustomBindings::~FCustomBindings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 336 · function

```
PlainProps::FCustomBindings::~FCustomBindings()
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-304324"></a>

## PlainProps::FCustomBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 338 · function

```
void PlainProps::FCustomBindings::BindStruct(FBindId Id,ICustomBinding & Binding,FStructDeclarationPtr && Declaration,TConstArrayView<FInnerStruct> LoweredInners)
```

AST · строки 338–343

```
340 Объявляет — FInnersHandle StoredInners = StoreInners(/* out */ BottomInners, LoweredInners);
341 Вызывает check(Algo::Compare(LoweredInners, FetchInners(BottomInners, StoredInners)))
342 Вызывает Map.Bind(Id, Binding, MoveTemp(Declaration), StoredInners)
```

<a id="sym-304325"></a>

## PlainProps::FCustomBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 345 · function

```
void PlainProps::FCustomBindings::BindStruct(FBindId Id,ICustomBinding & Binding,const FStructSpec & Spec,TConstArrayView<FInnerStruct> LoweredInners)
```

AST · строки 345–349

```
347 Вызывает ValidateStructSpec(Spec, Map.Debug)
348 Возвращает BindStruct(Id, Binding, Declare(Spec), LoweredInners)
```

<a id="sym-304326"></a>

## PlainProps::FCustomBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 351 · function

```
const ICustomBinding * PlainProps::FCustomBindings::FindStruct(FBindId Id) const
```

AST · строки 351–355

```
353 Объявляет — FCustomBindingHandle Handle = Find(Id);
354 Возвращает Handle ? Handle.GetBinding() : nullptr
```

<a id="sym-304327"></a>

## PlainProps::FCustomBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 357 · function

```
const ICustomBinding * PlainProps::FCustomBindings::FindStruct(FBindId Id,TConstArrayView<FInnerStruct> & OutLoweredInners) const
```

AST · строки 357–365

```
359 Если (FCustomBindingHandle Handle = Find(Id))
361   Записывает в OutLoweredInners значение FetchInners(BottomInners, Handle.GetInners())
362   Возвращает Handle.GetBinding()
364 Возвращает nullptr
```

<a id="sym-304328"></a>

## PlainProps::FCustomBindings::FindStructToSave

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 367 · function

```
ICustomBinding * PlainProps::FCustomBindings::FindStructToSave(FBindId Id,const FStructDeclaration * & OutDeclaration) const
```

AST · строки 367–377

```
369 Если (FCustomBindingHandle Handle = Find(Id))
371   Записывает в OutDeclaration значение Handle.GetDeclaration()
372   Возвращает Handle.GetBinding()
375 Записывает в OutDeclaration значение nullptr
376 Возвращает nullptr
```

<a id="sym-304329"></a>

## PlainProps::FCustomBindings::FindDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 379 · function

```
const FStructDeclaration * PlainProps::FCustomBindings::FindDeclaration(FBindId Id) const
```

AST · строки 379–383

```
381 Объявляет — FCustomBindingHandle Handle = Find(Id);
382 Возвращает Handle ? Handle.GetDeclaration() : nullptr
```

<a id="sym-304330"></a>

## PlainProps::FCustomBindings::DropStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 385 · function

```
void PlainProps::FCustomBindings::DropStruct(FBindId Id)
```

Передаёт управление Map.Drop с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает Map.Drop(Id)
```

<a id="sym-304331"></a>

## PlainProps::FCustomBindingsBottom::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 390 · function

```
FCustomBindingHandle PlainProps::FCustomBindingsBottom::Find(FBindId Id) const
```

Возвращает результат Map.Find с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает Map.Find(Id)
```

<a id="sym-304332"></a>

## PlainProps::FCustomBindingsOverlay::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 395 · function

```
FCustomBindingHandle PlainProps::FCustomBindingsOverlay::Find(FBindId Id) const
```

AST · строки 395–399

```
397 Объявляет — FCustomBindingHandle Handle = Map.Find(Id);
398 Возвращает Handle ? Handle : Underlay.Find(Id)
```

<a id="sym-304333"></a>

## PlainProps::IndexInnermost

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 403 · function

```
FType PlainProps::IndexInnermost(FIdIndexerBase & Ids,FMemberBindType Type,FOptionalInnerId Id)
```

AST · строки 403–417

```
405 Если (Type.IsStruct())
407   Возвращает Ids.Resolve(Id.Get().AsStruct())
410 Объявляет — FUnpackedLeafType Leaf = ToLeafType(Type.AsLeaf());
411 Если (Leaf.Type == ELeafType::Enum)
413   Возвращает Ids.Resolve(Id.Get().AsEnum())
416 Возвращает Ids.MakeLeafParameter(Leaf)
```

<a id="sym-304334"></a>

## PlainProps::FMemberBinding::IndexParameterName

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 419 · function

```
FBothType PlainProps::FMemberBinding::IndexParameterName(FIdIndexerBase & Ids) const
```

AST · строки 419–432

```
421 Объявляет — FType BindType = IndexInnermost(Ids, InnermostType, InnermostId);
422 Объявляет — FType DeclType = BindType;
423 Перебор — for (FRangeBinding Range : ReverseIterate(RangeBindings))
425   Объявляет — FType SizeType = Ids.MakeRangeParameter(Range.GetSizeType());
426   Объявляет — FType RangeBindName = {NoId, FTypenameId(Range.GetBindName())};
427   Записывает в DeclType значение Ids.MakeAnonymousParametricType({DeclType, SizeType})
428   Записывает в BindType значение Ids.MakeParametricType(RangeBindName, {BindType, SizeType})
431 Возвращает {BindType, DeclType}
```

<a id="sym-304335"></a>

## PlainProps::FSchemaBindings::FSchemaBindings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 434 · function

```
PlainProps::FSchemaBindings::FSchemaBindings(FDebugIds In)
```

AST · строки 434–434

```
434 Инициализирует — : Debug(In)
434 Пустое тело функции.
```

<a id="sym-304336"></a>

## PlainProps::FSchemaBindings::~FSchemaBindings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 435 · function

```
PlainProps::FSchemaBindings::~FSchemaBindings()
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-304337"></a>

## PlainProps::CountInnerIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 437 · function

```
uint16 PlainProps::CountInnerIds(TConstArrayView<FMemberBinding> Members)
```

AST · строки 437–445

```
439 Объявляет — uint32 Out = 0;
440 Перебор — for (const FMemberBinding& Member : Members)
442   Обновляет Out операцией += с !!Member.InnermostId
444 Возвращает IntCastChecked<uint16>(Out)
```

<a id="sym-304338"></a>

## PlainProps::CountRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 447 · function

```
uint16 PlainProps::CountRanges(TConstArrayView<FMemberBinding> Members)
```

AST · строки 447–455

```
449 Объявляет — int32 Out = 0;
450 Перебор — for (const FMemberBinding& Member : Members)
452   Обновляет Out операцией += с Member.RangeBindings.Num()
454 Возвращает IntCastChecked<uint16>(Out)
```

<a id="sym-304339"></a>

## PlainProps::FMemberBinder::FMemberBinder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 459 · function

```
PlainProps::FMemberBinder::FMemberBinder(FSchemaBinding & InSchema)
```

AST · строки 459–462

```
460 Инициализирует — : FMemberBinderBase(InSchema) , InnerIdIt(const_cast<FInnerId*>(InSchema.GetInnerIds()))
462 Пустое тело функции.
```

<a id="sym-304340"></a>

## PlainProps::FMemberBinder::~FMemberBinder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 464 · function

```
PlainProps::FMemberBinder::~FMemberBinder()
```

AST · строки 464–467

```
466 Вызывает check(Align(InnerIdIt, alignof(FRangeBinding)) == (const void*)Schema.GetRangeBindings() || Schema.NumInnerRanges == 0)
```

<a id="sym-304341"></a>

## PlainProps::FMemberBinder::AddInnerId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 469 · function

```
void PlainProps::FMemberBinder::AddInnerId(FInnerId InnermostId)
```

AST · строки 469–472

```
471 Записывает в *InnerIdIt++ значение InnermostId
```

<a id="sym-304342"></a>

## PlainProps::IncRef

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 477 · function

```
void PlainProps::IncRef(FStructDeclarationPtr & Ptr)
```

Передаёт управление Ptr->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает Ptr->AddRef()
```

<a id="sym-304343"></a>

## PlainProps::DecRef

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 482 · function

```
void PlainProps::DecRef(FStructDeclarationPtr & Ptr)
```

AST · строки 482–489

```
484 Если (Ptr->Release())
487   Операция — new (&Ptr) FStructDeclarationPtr()
```

<a id="sym-304344"></a>

## PlainProps::DeclareOrValidate

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 491 · function

```
void PlainProps::DeclareOrValidate(FStructDeclarationPtr & Out,FStructSpec Info,TConstArrayView<FInnerId> InnerIds,const FSchemaBinding & Binding)
```

AST · строки 491–530

```
493 Объявляет — const uint16 Num = IntCastChecked<uint16>(Info.MemberNames.Num());
495 Вызывает check(Info.Id == Binding.DeclId)
496 Вызывает check(Num == Binding.NumMembers)
497 Вызывает check(!!Info.Super == Binding.HasSuper())
499 Если (Out)
501   Вызывает check(Out->Id == Info.Id)
502   Вызывает check(Out->Super == Info.Super)
503   Вызывает check(Out->Version == Info.Version)
504   Вызывает check(Out->Occupancy == Info.Occupancy)
505   Вызывает check(Algo::Compare(Out->GetMemberOrder(), Info.MemberNames))
506   Вызывает check(Out->NumInnerIds == Binding.NumInnerIds)
507   Вызывает check(Out->NumInnerRanges == Binding.NumInnerRanges)
509   Вызывает IncRef(Out)
510   Завершает вызов без значения
514 Объявляет — FStructDeclaration Header = { 1, Info.Id, Info.Super, Info.Version, Num, Binding.NumInnerRanges, Binding.NumInnerIds, Info.Occupancy };
515 Объявляет — FStructDeclaration* Ptr = new (FMemory::MallocZeroed(Header.CalculateSize())) FStructDeclaration;
516 Вызывает FMemory::Memcpy(Ptr, &Header, sizeof(Header))
519 Вызывает FMemory::Memcpy(Ptr->MemberNames, Info.MemberNames.GetData(), Info.MemberNames.NumBytes())
520 Вызывает FMemory::Memcpy(const_cast<FInnerId*>(Ptr->GetInnerIds()), InnerIds.GetData(), InnerIds.NumBytes())
521 Объявляет — FMemberType* TypeIt = const_cast<FMemberType*>(Ptr->GetTypes());
522 Вызывает checkSlow(TypeIt + Num == Ptr->GetInnerRangeTypes() && Binding.Members + Num == Binding.GetInnerRangeTypes())
523 Перебор — for (FMemberBindType BindType : MakeArrayView(Binding.Members, Binding.NumMembers + Binding.NumInnerRanges))
525   Записывает в *TypeIt++ значение ToMemberType(BindType)
529 Операция — new (&Out) FStructDeclarationPtr(Ptr, /* add ref */ false)
```

<a id="sym-304345"></a>

## PlainProps::FSchemaBindings::Bind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 532 · function

```
FSchemaBinding * PlainProps::FSchemaBindings::Bind(FBindId Id,TConstArrayView<FMemberBinding> Members,FDeclId DeclId)
```

AST · строки 532–567

```
535 Объявляет — FSchemaBinding Header = { DeclId, IntCastChecked<uint16>(Members.Num()), CountInnerIds(Members), CountRanges(Members) };
536 Объявляет — FSchemaBinding* Out = new (FMemory::MallocZeroed(Header.CalculateSize())) FSchemaBinding {Header};
539 Объявляет — FMemberBinder Footer(*Out);
540 Перебор — for (const FMemberBinding& Member : Members)
542   Объявляет — TConstArrayView<FRangeBinding> Ranges = Member.RangeBindings;
543   Если (Ranges.IsEmpty())
545     Вызывает Footer.AddMember(Member.InnermostType, IntCastChecked<uint32>(Member.Offset))
547   Иначе
549     Вызывает Footer.AddRange(Ranges, Member.InnermostType, IntCastChecked<uint32>(Member.Offset))
552   Если (Member.InnermostId)
554     Вызывает Footer.AddInnerId(Member.InnermostId.Get())
559 Если (Id.Idx >= static_cast<uint32>(Bindings.Num()))
561   Вызывает Bindings.SetNum(Id.Idx + 1)
563 Вызывает checkf(!Bindings[Id.Idx], TEXT("'%s' already bound"), *Debug.Print(Id))
564 Вызывает Bindings[Id.Idx].Reset(Out)
566 Возвращает Out
```

<a id="sym-304346"></a>

## PlainProps::FSchemaBindings::At

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 569 · function

```
FStructDeclarationPtr & PlainProps::FSchemaBindings::At(FDeclId Id)
```

Границы Ctags · строки 569–576

```
571 Если (Id.Idx >= static_cast<uint32>(Declarations.Num()))
573   Вызывает Declarations.SetNum(Id.Idx + 1)
575 Возвращает Declarations[Id.Idx]
```

<a id="sym-304347"></a>

## PlainProps::FSchemaBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 578 · function

```
void PlainProps::FSchemaBindings::BindStruct(FBindId Id,TConstArrayView<FMemberBinding> Members,FStructSpec Spec)
```

AST · строки 578–593

```
580 Объявляет — FSchemaBinding* Schema = Bind(Id, Members, Spec.Id);
583 Объявляет — TArray<FInnerId, TInlineAllocator<16>> InnerIds;
584 Перебор — for (FMemberSpecView Member : Spec.MemberTypes)
586   Если (Member.InnermostId)
588     Вызывает InnerIds.Emplace(Member.InnermostId.Get())
591 Вызывает check(InnerIds.Num() == Schema->NumInnerIds)
592 Вызывает DeclareOrValidate(/* in-out */ At(Spec.Id), Spec, InnerIds, *Schema)
```

<a id="sym-304348"></a>

## PlainProps::FSchemaBindings::BindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 595 · function

```
void PlainProps::FSchemaBindings::BindStruct(FBindId Id,TConstArrayView<FMemberBinding> Members,FStructDeclarationPtr && InDecl)
```

AST · строки 595–602

```
597 Объявляет — FSchemaBinding* Schema = Bind(Id, Members, InDecl->Id);
599 Объявляет — FStructDeclarationPtr& OutDecl = At(InDecl->Id);
600 Вызывает check(OutDecl == nullptr || OutDecl == InDecl)
601 Записывает в OutDecl значение InDecl
```

<a id="sym-304349"></a>

## PlainProps::FSchemaBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 604 · function

```
const FSchemaBinding * PlainProps::FSchemaBindings::FindStruct(FBindId Id) const
```

AST · строки 604–607

```
606 Возвращает Id.Idx < (uint32)Bindings.Num() ? Bindings[Id.Idx].Get() : nullptr
```

<a id="sym-304350"></a>

## PlainProps::FSchemaBindings::FindStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 609 · function

```
const FSchemaBinding * PlainProps::FSchemaBindings::FindStruct(FBindId Id,const FStructDeclaration * & OutDeclaration) const
```

AST · строки 609–618

```
611 Если (const FSchemaBinding* Binding = FindStruct(Id))
613   Записывает в OutDeclaration значение Declarations[Binding->DeclId.Idx]
614   Возвращает Binding
616 Записывает в OutDeclaration значение nullptr
617 Возвращает nullptr
```

<a id="sym-304351"></a>

## PlainProps::FSchemaBindings::GetStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 620 · function

```
const FSchemaBinding & PlainProps::FSchemaBindings::GetStruct(FBindId Id) const
```

Границы Ctags · строки 620–624

```
622 Вызывает checkf(Id.Idx < (uint32)Bindings.Num() && Bindings[Id.Idx], TEXT("'%s' is unbound"), *Debug.Print(Id))
623 Возвращает *Bindings[Id.Idx].Get()
```

<a id="sym-304352"></a>

## PlainProps::FSchemaBindings::GetStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 626 · function

```
const FSchemaBinding & PlainProps::FSchemaBindings::GetStruct(FBindId Id,const FStructDeclaration * & OutDecl) const
```

Границы Ctags · строки 626–631

```
628 Объявляет — const FSchemaBinding& Out = GetStruct(Id);
629 Записывает в OutDecl значение Declarations[Out.DeclId.Idx]
630 Возвращает Out
```

<a id="sym-304353"></a>

## PlainProps::FSchemaBindings::GetDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 633 · function

```
const FStructDeclaration & PlainProps::FSchemaBindings::GetDeclaration(FBindId Id) const
```

Границы Ctags · строки 633–636

```
635 Возвращает *Declarations[GetStruct(Id).DeclId.Idx]
```

<a id="sym-304354"></a>

## PlainProps::FSchemaBindings::FindDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 638 · function

```
const FStructDeclaration * PlainProps::FSchemaBindings::FindDeclaration(FBindId Id) const
```

AST · строки 638–645

```
640 Если (const FSchemaBinding* Binding = FindStruct(Id))
642   Возвращает Declarations[Binding->DeclId.Idx]
644 Возвращает nullptr
```

<a id="sym-304355"></a>

## PlainProps::FSchemaBindings::DropStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 647 · function

```
void PlainProps::FSchemaBindings::DropStruct(FBindId Id)
```

AST · строки 647–653

```
649 Вызывает checkf(Id.Idx < (uint32)Bindings.Num() && Bindings[Id.Idx], TEXT("'%s' is unbound"), *Debug.Print(Id))
650 Объявляет — TUniquePtr<FSchemaBinding>& Binding = Bindings[Id.Idx];
651 Вызывает DecRef(Declarations[Binding->DeclId.Idx])
652 Вызывает Binding.Reset()
```

<a id="sym-304356"></a>

## PlainProps::FSchemaBindings::Lower

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 655 · function

```
FDeclId PlainProps::FSchemaBindings::Lower(FBindId Id) const
```

AST · строки 655–658

```
657 Возвращает GetStruct(Id).DeclId
```

<a id="sym-304357"></a>

## PlainProps::FBindContext::GetDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 662 · function

```
const FStructDeclaration & PlainProps::FBindContext::GetDeclaration(FBindId Id) const
```

Границы Ctags · строки 662–666

```
664 Объявляет — FCustomBindingHandle Handle = Customs.Find(Id);
665 Возвращает Handle ? *Handle.GetDeclaration() : Schemas.GetDeclaration(Id)
```

<a id="sym-304358"></a>

## PlainProps::FBindDeclarations::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 670 · function

```
const FEnumDeclaration * PlainProps::FBindDeclarations::Find(FEnumId Id) const
```

Возвращает результат Enums.Find с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает Enums.Find(Id)
```

<a id="sym-304359"></a>

## PlainProps::FBindDeclarations::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 675 · function

```
const FStructDeclaration * PlainProps::FBindDeclarations::Find(FStructId Id) const
```

AST · строки 675–679

```
677 Объявляет — FCustomBindingHandle Handle = Customs.Find(FBindId(Id));
678 Возвращает Handle ? &*Handle.GetDeclaration() : Schemas.FindDeclaration(FBindId(Id))
```

<a id="sym-304360"></a>

## PlainProps::FBindDeclarations::Lower

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 681 · function

```
FDeclId PlainProps::FBindDeclarations::Lower(FBindId Id) const
```

AST · строки 681–685

```
683 Объявляет — FCustomBindingHandle Handle = Customs.Find(Id);
684 Возвращает Handle ? Handle.GetDeclaration()->Id : Schemas.Lower(Id)
```

<a id="sym-304361"></a>

## PlainProps::IndexAllRuntimeIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 689 · function

```
TArray<FInnerId> PlainProps::IndexAllRuntimeIds(const FSchemaBatch & Schemas,FIdIndexerBase & Indexer)
```

AST · строки 689–709

```
691 Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(&Schemas);
692 Объявляет — const uint32* Offsets = Schemas.SchemaOffsets;
694 Объявляет — TArray<FInnerId> Out;
695 Вызывает Out.SetNumUninitialized(Schemas.NumSchemas)
696 Цикл — for (uint32 Idx = 0; Idx < Schemas.NumStructSchemas; ++Idx)
698   Объявляет — const FStructSchema& Schema = *reinterpret_cast<const FStructSchema*>(Base + Offsets[Idx]);
699   Записывает в Out[Idx] значение FInnerId(Indexer.IndexDeclId(Schema.Type))
702 Цикл — for (uint32 Idx = Schemas.NumStructSchemas; Idx < Schemas.NumSchemas; ++Idx)
704   Объявляет — const FEnumSchema& Schema = *reinterpret_cast<const FEnumSchema*>(Base + Offsets[Idx]);
705   Записывает в Out[Idx] значение FInnerId(Indexer.IndexEnum(Schema.Type))
708 Возвращает Out
```

<a id="sym-304362"></a>

## PlainProps::IndexStructRuntimeIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 711 · function

```
TArray<FStructId> PlainProps::IndexStructRuntimeIds(const FSchemaBatch & Schemas,FIdIndexerBase & Indexer)
```

AST · строки 711–725

```
713 Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(&Schemas);
714 Объявляет — const uint32* Offsets = Schemas.SchemaOffsets;
716 Объявляет — TArray<FStructId> Out;
717 Вызывает Out.SetNumUninitialized(Schemas.NumStructSchemas)
718 Цикл — for (int32 Idx = 0; Idx < Out.Num(); ++Idx)
720   Объявляет — const FStructSchema& Schema = *reinterpret_cast<const FStructSchema*>(Base + Offsets[Idx]);
721   Записывает в Out[Idx] значение Indexer.IndexDeclId(Schema.Type)
724 Возвращает Out
```

<a id="sym-304363"></a>

## PlainProps::FIdTranslatorBase::CalculateTranslationSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 727 · function

```
uint32 PlainProps::FIdTranslatorBase::CalculateTranslationSize(int32 NumSavedNames,const FSchemaBatch & Batch)
```

AST · строки 727–733

```
729 Операция — static_assert(sizeof(FNameId) == sizeof(FNestedScopeId));
730 Операция — static_assert(sizeof(FNameId) == sizeof(FParametricTypeId));
731 Операция — static_assert(sizeof(FNameId) == sizeof(FInnerId));
732 Возвращает sizeof(FNameId) * (NumSavedNames + Batch.NumNestedScopes + Batch.NumParametricTypes + Batch.NumSchemas)
```

<a id="sym-304364"></a>

## PlainProps::Translate

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 735 · function

```
FFlatScopeId PlainProps::Translate(FFlatScopeId From,TConstArrayView<FNameId> ToNames)
```

AST · строки 735–738

```
737 Возвращает { ToNames[From.Name.Idx] }
```

<a id="sym-304365"></a>

## PlainProps::TranslateScopeIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 740 · function

```
void PlainProps::TranslateScopeIds(TArrayView<FNestedScopeId> Out,FIdIndexerBase & Indexer,TConstArrayView<FNameId> ToNames,TConstArrayView<FNestedScope> From)
```

AST · строки 740–750

```
742 Объявляет — uint32 OutIdx = 0;
743 Перебор — for (FNestedScope Scope : From)
745   Вызывает check(Scope.Outer.IsFlat() || Scope.Outer.AsNested().Idx < OutIdx)
746   Объявляет — FScopeId Outer = Scope.Outer.IsFlat() ? FScopeId(Translate(Scope.Outer.AsFlat(), ToNames)) : FScopeId(Out[Scope.Outer.AsNested().Idx]);
747   Объявляет — FFlatScopeId Inner = Translate(Scope.Inner, ToNames);
748   Записывает в Out[OutIdx++] значение Indexer.NestFlatScope(Outer, Inner).AsNested()
```

<a id="sym-304366"></a>

## PlainProps::TranslateParametricTypeIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 752 · function

```
void PlainProps::TranslateParametricTypeIds(TArrayView<FParametricTypeId> Out,FIdIndexerBase & Indexer,const FIdBinding & To,TConstArrayView<FParametricType> From,const FType * FromParameters)
```

AST · строки 752–765

```
754 Объявляет — TArray<FType, TInlineAllocator<8>> Params;
755 Объявляет — uint32 OutIdx = 0;
756 Перебор — for (FParametricType Parametric : From)
758   Вызывает Params.Reset()
759   Перебор — for (FType FromParameter : MakeArrayView(FromParameters + Parametric.Parameters.Idx, Parametric.Parameters.NumParameters))
761     Вызывает Params.Add(To.Remap(FromParameter))
763   Записывает в Out[OutIdx++] значение Indexer.MakeParametricTypeId(To.Remap(Parametric.Name), Params)
```

<a id="sym-304367"></a>

## PlainProps::TranslateSchemaIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 767 · function

```
void PlainProps::TranslateSchemaIds(TArrayView<FInnerId> Out,FIdIndexerBase & Indexer,const FIdBinding & To,const FSchemaBatch & From)
```

AST · строки 767–782

```
769 Объявляет — uint32 OutIdx = 0;
770 Перебор — for (const FStructSchema& FromSchema : GetStructSchemas(From))
772   Объявляет — FType ToType = To.Remap(FromSchema.Type);
773   Вызывает checkSlow(ToType.Name.NumParameters == FromSchema.Type.Name.NumParameters)
774   Записывает в Out[OutIdx++] значение FInnerId(Indexer.IndexStruct(ToType))
777 Перебор — for (const FEnumSchema& FromSchema : GetEnumSchemas(From))
779   Объявляет — FType ToType = To.Remap(FromSchema.Type);
780   Записывает в Out[OutIdx++] значение FInnerId(Indexer.IndexEnum(ToType))
```

<a id="sym-304368"></a>

## PlainProps::FIdTranslatorBase::TranslateIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 784 · function

```
FIdBinding PlainProps::FIdTranslatorBase::TranslateIds(FMutableMemoryView To,FIdIndexerBase & Indexer,TConstArrayView<FNameId> ToNames,const FSchemaBatch & From)
```

AST · строки 784–797

```
786 Объявляет — TArrayView<FNestedScopeId> ToScopes(static_cast<FNestedScopeId*>(To.GetData()), From.NumNestedScopes);
787 Объявляет — TArrayView<FParametricTypeId> ToParametricTypes(reinterpret_cast<FParametricTypeId*>(ToScopes.end()), From.NumParametricTypes);
788 Объявляет — TArrayView<FInnerId> ToSchemas(reinterpret_cast<FInnerId*>(ToParametricTypes.end()), From.NumSchemas);
789 Объявляет — FIdBinding Out = {ToNames, ToScopes, ToParametricTypes, ToSchemas};
790 Вызывает check(uintptr_t(To.GetDataEnd()) == uintptr_t(ToSchemas.end()))
792 Вызывает TranslateScopeIds(ToScopes, Indexer, ToNames, From.GetNestedScopes())
793 Вызывает TranslateParametricTypeIds(ToParametricTypes, Indexer, Out, From.GetParametricTypes(), From.GetFirstParameter())
794 Вызывает TranslateSchemaIds(ToSchemas, Indexer, Out, From)
796 Возвращает Out
```

<a id="sym-304369"></a>

## PlainProps::RemapAll

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 802 · function

```
void PlainProps::RemapAll(TArrayView<IdType> Ids,FIdBinding NewIds)
```

AST · строки 802–808

```
804 Перебор — for (IdType& Id : Ids)
806   Записывает в Id значение NewIds.Remap(Id)
```

<a id="sym-304370"></a>

## PlainProps::CreateTranslatedSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 810 · function

```
FSchemaBatch * PlainProps::CreateTranslatedSchemas(const FSchemaBatch & In,FIdBinding NewIds)
```

AST · строки 810–843

```
812 Объявляет — const FMemoryView InSchemas = GetSchemaData(In);
813 Объявляет — const uint32 Num = In.NumSchemas;
814 Объявляет — const uint64 Size = sizeof(FSchemaBatch) + /* offsets */ sizeof(uint32) * Num + InSchemas.GetSize();
817 Объявляет — FSchemaBatch* Out = new (FMemory::Malloc(Size)) FSchemaBatch {In};
818 Записывает в Out->NumNestedScopes значение 0
819 Записывает в Out->NestedScopesOffset значение 0
820 Записывает в Out->NumParametricTypes значение 0
823 Объявляет — const uint32 DroppedBytes = IntCastChecked<uint32>(uintptr_t(InSchemas.GetData()) - uintptr_t(In.SchemaOffsets + Num));
824 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
826   Записывает в Out->SchemaOffsets[Idx] значение In.SchemaOffsets[Idx] - DroppedBytes
830 Вызывает FMemory::Memcpy(reinterpret_cast<uint8*>(Out) + Out->GetSchemaOffsets()[0], InSchemas.GetData(), InSchemas.GetSize())
831 Перебор — for (FStructSchema& Schema : GetStructSchemas(*Out))
833   Записывает в Schema.Type значение NewIds.Remap(Schema.Type)
834   Вызывает RemapAll(Schema.EditMemberNames(), NewIds)
836 Перебор — for (FEnumSchema& Schema : GetEnumSchemas(*Out))
838   Записывает в Schema.Type значение NewIds.Remap(Schema.Type)
839   Вызывает RemapAll(MakeArrayView(Schema.Footer, Schema.Num), NewIds)
842 Возвращает Out
```

<a id="sym-304371"></a>

## PlainProps::DestroyTranslatedSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBind.cpp, строка 845 · function

```
void PlainProps::DestroyTranslatedSchemas(const FSchemaBatch * Schemas)
```

AST · строки 845–848

```
847 Вызывает FMemory::Free(const_cast<FSchemaBatch*>(Schemas))
```

<a id="sym-304372"></a>

## PlainProps::FScratchAllocator::AllocateInNewPage

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 15 · function

```
uint8 * PlainProps::FScratchAllocator::AllocateInNewPage(SIZE_T Size,uint32 Alignment)
```

AST · строки 15–36

```
17 Объявляет — const uint32 Padding = Alignment > MIN_ALIGNMENT ? Alignment - MIN_ALIGNMENT : 0u;
19 Если (Size + Padding >= DataSize || (DataSize - Size - Padding) < static_cast<uint32>(PageEnd - Cursor))
21   Объявляет — SIZE_T LonePageSize = offsetof(FPage, Data) + Size + Padding;
23   Объявляет — FPage*& PrevPage = LastPage ? LastPage->PrevPage : LastPage;
24   Объявляет — FPage Header = { PrevPage };
25   Записывает в PrevPage значение new (FMemory::Malloc(LonePageSize)) FPage { Header }
26   Возвращает Align(PrevPage->Data, Alignment)
29 Объявляет — FPage Header = { LastPage };
30 Записывает в LastPage значение new (FMemory::Malloc(PageSize)) FPage { Header }
31 Объявляет — uint8* Out = Align(LastPage->Data, Alignment);
32 Записывает в Cursor значение Out + Size
33 Записывает в PageEnd значение LastPage->Data + DataSize
34 Вызывает check(Cursor <= PageEnd)
35 Возвращает Out
```

<a id="sym-304373"></a>

## PlainProps::FScratchAllocator::Reset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 38 · function

```
void PlainProps::FScratchAllocator::Reset()
```

AST · строки 38–50

```
40 Цикл — for (FPage* It = LastPage; It; )
42   Объявляет — FPage* Prev = It->PrevPage;
43   Вызывает FMemory::Free(It)
44   Записывает в It значение Prev
47 Записывает в Cursor значение nullptr
48 Записывает в PageEnd значение nullptr
49 Записывает в LastPage значение nullptr
```

<a id="sym-304374"></a>

## PlainProps::FMemberSchema::EditInnermostType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 52 · function

```
FMemberType & PlainProps::FMemberSchema::EditInnermostType(FScratchAllocator & Scratch)
```

Границы Ctags · строки 52–63

```
54 Если (NumInnerRanges > 1)
56   Объявляет — FMemberType* Clone = Scratch.AllocateArray<FMemberType>(NumInnerRanges);
57   Вызывает FMemory::Memcpy(Clone, NestedRangeTypes, NumInnerRanges * sizeof(FMemberType))
58   Записывает в NestedRangeTypes значение Clone
59   Возвращает Clone[NumInnerRanges - 1]
62 Возвращает NumInnerRanges == 0 ? Type : InnerRangeType
```

<a id="sym-304375"></a>

## PlainProps::FBuiltRange::Create

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 67 · function

```
FBuiltRange * PlainProps::FBuiltRange::Create(FScratchAllocator & Scratch,uint64 NumItems,SIZE_T ItemSize)
```

AST · строки 67–73

```
69 Вызывает check(NumItems > 0)
70 Объявляет — FBuiltRange* Out = new (Scratch.Allocate(sizeof(FBuiltRange) + NumItems * ItemSize, alignof(FBuiltRange))) FBuiltRange;
71 Записывает в Out->Num значение NumItems
72 Возвращает Out
```

<a id="sym-304376"></a>

## PlainProps::FBuiltRange::Create

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 75 · function

```
FBuiltRange * PlainProps::FBuiltRange::Create(FScratchAllocator & Scratch,uint64 NumItems,SIZE_T ItemSize,const void * Items)
```

AST · строки 75–80

```
77 Объявляет — FBuiltRange* Out = Create(Scratch, NumItems, ItemSize);
78 Вызывает FMemory::Memcpy(Out->Data, Items, NumItems * ItemSize)
79 Возвращает Out
```

<a id="sym-304377"></a>

## PlainProps::MakeNestedRangeSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 84 · function

```
FMemberSchema PlainProps::MakeNestedRangeSchema(FScratchAllocator & Scratch,ESizeType SizeType,FMemberSchema InnerRangeSchema)
```

AST · строки 84–93

```
86 Вызывает check(InnerRangeSchema.NumInnerRanges > 0)
87 Объявляет — uint16 NumInnerRanges = IntCastChecked<uint16>(1 + InnerRangeSchema.NumInnerRanges);
88 Объявляет — FMemberType* InnerRangeTypes = Scratch.AllocateArray<FMemberType>(NumInnerRanges);
89 Записывает в InnerRangeTypes[0] значение InnerRangeSchema.Type
90 Вызывает FMemory::Memcpy(&InnerRangeTypes[1], InnerRangeSchema.GetInnerRangeTypes().GetData(), InnerRangeSchema.NumInnerRanges * sizeof(FMemberType))
92 Возвращает { FMemberType(SizeType), InnerRangeSchema.Type, NumInnerRanges, InnerRangeSchema.InnerSchema, InnerRangeTypes }
```

<a id="sym-304378"></a>

## PlainProps::CloneLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 97 · function

```
FBuiltRange * PlainProps::CloneLeaves(FScratchAllocator & Scratch,uint64 Num,const void * InData,SIZE_T LeafSize)
```

Возвращает результат FBuiltRange::CreateIf с аргументами Scratch, Num, LeafSize, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FBuiltRange::CreateIf(Scratch, Num, LeafSize, InData)
```

<a id="sym-304379"></a>

## PlainProps::FMemberSchemaIterator::FMemberSchemaIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 132 · function

```
PlainProps::FMemberSchemaIterator::FMemberSchemaIterator(const FStructDeclaration & Declared)
```

AST · строки 132–136

```
133 Инициализирует — : Members(Declared.GetTypes(), Declared.NumMembers) , InnerRangeTypes(Declared.GetInnerRangeTypes(), Declared.NumInnerRanges) , InnerIds(Declared.GetInnerIds(), Declared.NumInnerIds)
136 Пустое тело функции.
```

<a id="sym-304380"></a>

## PlainProps::FMemberSchemaIterator::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 138 · function

```
bool PlainProps::FMemberSchemaIterator::HasMore() const
```

AST · строки 138–141

```
140 Возвращает MemberIdx < Members.Num()
```

<a id="sym-304381"></a>

## PlainProps::FMemberSchemaIterator::GrabSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 143 · function

```
FMemberSchema PlainProps::FMemberSchemaIterator::GrabSchema()
```

AST · строки 143–160

```
145 Вызывает check(HasMore())
146 Объявляет — FMemberType Type = Members[MemberIdx++];
147 Объявляет — FMemberType InnerRangeType = Type;
148 Объявляет — FMemberType InnermostType = Type;
149 Объявляет — TConstArrayView<FMemberType> InnerTypes;
150 Если (Type.IsRange())
152   Записывает в InnerTypes значение GrabInnerRangeTypes(InnerRangeTypes, /* in-out */ InnerRangeIdx)
153   Записывает в InnerRangeType значение InnerTypes[0]
154   Записывает в InnermostType значение InnerTypes.Last()
156 Объявляет — FOptionalInnerId InnerId = HasInnerId(InnermostType) ? ToOptional(InnerIds[InnerIdIdx++]) : NoId;
157 Объявляет — uint16 NumInnerRanges = IntCastChecked<uint16>(InnerTypes.Num());
158 Объявляет — const FMemberType* NestedRangeTypes = NumInnerRanges > 1 ? &InnerTypes[0] : nullptr;
159 Возвращает { Type, InnerRangeType, NumInnerRanges, InnerId, NestedRangeTypes }
```

<a id="sym-304382"></a>

## PlainProps::FMemberSchemaIterator::HasInnerId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 163 · function

```
bool PlainProps::FMemberSchemaIterator::HasInnerId(FMemberType Member) const
```

AST · строки 163–166

```
165 Возвращает Member.IsStruct() ? !Member.AsStruct().IsDynamic : IsEnum(Member)
```

<a id="sym-304383"></a>

## PlainProps::FMemberBuilder::AddSuperStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 178 · function

```
void PlainProps::FMemberBuilder::AddSuperStruct(FStructId SuperSchema,FBuiltStruct * SuperStruct)
```

AST · строки 178–184

```
180 Вызывает check(SuperStruct)
181 Вызывает check(Members.IsEmpty())
182 Вызывает Members.Emplace(FBuiltMember::MakeSuper(SuperSchema, SuperStruct))
183 Вызывает check(IsSuper(Members[0].Schema.Type))
```

<a id="sym-304384"></a>

## PlainProps::FMemberBuilder::BuildSuperStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 186 · function

```
void PlainProps::FMemberBuilder::BuildSuperStruct(FScratchAllocator & Scratch,const FStructDeclaration & Super,const FDebugIds & Debug)
```

AST · строки 186–198

```
190 Если (Members.IsEmpty() || (Members.Num() == 1 && IsSuper(Members[0].Schema.Type)))
192   Завершает вызов без значения
195 Объявляет — FBuiltStruct* OnlyMember = BuildAndReset(Scratch, Super, Debug);
196 Вызывает Members.Emplace(FBuiltMember::MakeSuper(Super.Id, MoveTemp(OnlyMember)))
197 Вызывает check(IsSuper(Members[0].Schema.Type))
```

<a id="sym-304385"></a>

## PlainProps::FMemberBuilder::BuildAndReset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 200 · function

```
FBuiltStruct * PlainProps::FMemberBuilder::BuildAndReset(FScratchAllocator & Scratch,const FStructDeclaration & Declared,const FDebugIds & Debug)
```

AST · строки 200–268

```
202 Ветка препроцессора — #if DO_CHECK
203   Если (Declared.Occupancy == EMemberPresence::RequireAll)
205     Вызывает checkf(!Declared.Super, TEXT("Bug, dense substructs should fail DeclareStruct() check."))
206     Вызывает checkf(Members.Num() == Declared.NumMembers, TEXT("'%s' requires exactly %d members but %d were added."), *Debug.Print(Declared.Id), Declared.NumMembers, Members.Num())
209   Объявляет — auto MatchesDeclaredSchema = [](FMemberSchema Built, FMemberSchema Declared) -> bool { // For structs, match anything since declared struct schema may be dynamic or type-erased if (Built.Type.IsStruct() && Declared.Type.IsStruct()) { return true; } // For struct ranges, match the range size and nested range sizes, but skip the innermost type and schema else if (Built.Type.IsRange() && Built.GetInnerRangeTypes().Last().IsStruct() && Declared.GetInnerRangeTypes().Last().IsStruct()) { return Built.Type == Declared.Type && Algo::Compare(Built.GetInnerRangeTypes().LeftChop(1), Declared.GetInnerRangeTypes().LeftChop(1)); } // Match all fields return Built.Type == Declared.Type && Built.InnerSchema == Declared.InnerSchema && Algo::Compare(Built.GetInnerRangeTypes(), Declared.GetInnerRangeTypes()); };
230   Если (int32 Num = Members.Num())
232     Объявляет — const bool HasSuper = IsSuper(Members[0].Schema.Type);
233     Объявляет — int32 OrderIdx = 0;
234     Объявляет — TConstArrayView<FMemberId> Order = Declared.GetMemberOrder();
235     Объявляет — int32 SkipSuper = Declared.Super && HasSuper;
236     Объявляет — FMemberSchemaIterator DeclaredIt(Declared);
237     Цикл — for (FBuiltMember* It = Members.GetData() + SkipSuper, *End = Members.GetData() + Num; It != End; ++It)
239       Объявляет — FBuiltMember& Member = *It;
240       Цикл — for (; OrderIdx < Order.Num() && Order[OrderIdx] != Member.Name; ++OrderIdx)
242         Операция — (void)DeclaredIt.GrabSchema()
244       Вызывает checkf(OrderIdx < Order.Num(), TEXT("Member '%s' in '%s' %s."), *Debug.Print(Member.Name), *Debug.Print(Declared.Id), Order.Contains(Member.Name) ? TEXT("appeared in non-declared order") : TEXT("is undeclared"))
249       Объявляет — const FMemberSchema DeclaredSchema = DeclaredIt.GrabSchema();
250       Вызывает checkf(MatchesDeclaredSchema(Member.Schema, DeclaredSchema), TEXT("Member '%s' in '%s' is saved as '%s' but the declared schema is '%s'."), *Debug.Print(Member.Name), *Debug.Print(Declared.Id), *Debug.Print(Member.Schema), *Debug.Print(DeclaredSchema))
254       Операция — ++OrderIdx
259 Объявляет — uint32 Num = static_cast<uint32>(Members.Num());
260 Объявляет — SIZE_T NumBytes = sizeof(FBuiltStruct) + Num * sizeof(FBuiltMember);
261 Объявляет — FBuiltStruct* Out = reinterpret_cast<FBuiltStruct*>(Scratch.Allocate(NumBytes, alignof(FBuiltStruct)));
262 Записывает в Out->NumMembers значение IntCastChecked<uint16>(Num)
263 Вызывает FMemory::Memcpy(Out->Members, Members.GetData(), Members.NumBytes())
265 Вызывает Members.Reset()
267 Возвращает Out
```

<a id="sym-304386"></a>

## PlainProps::FMemberBuilder::BuildAndReset::__anona9b06e5d0102

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 210 · function

```
bool PlainProps::FMemberBuilder::BuildAndReset::__anona9b06e5d0102(FMemberSchema Built, FMemberSchema Declared)
```

Лямбда AST · строки 210–227

```
209 Захват лямбды — []
212 Если (Built.Type.IsStruct() && Declared.Type.IsStruct())
214   Возвращает true
217 Иначе
217   Если (Built.Type.IsRange() && Built.GetInnerRangeTypes().Last().IsStruct() && Declared.GetInnerRangeTypes().Last().IsStruct())
220     Возвращает Built.Type == Declared.Type && Algo::Compare(Built.GetInnerRangeTypes().LeftChop(1), Declared.GetInnerRangeTypes().LeftChop(1))
224 Возвращает Built.Type == Declared.Type && Built.InnerSchema == Declared.InnerSchema && Algo::Compare(Built.GetInnerRangeTypes(), Declared.GetInnerRangeTypes())
```

<a id="sym-304387"></a>

## PlainProps::FDenseMemberBuilder::BuildHomo

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 272 · function

```
FBuiltStruct * PlainProps::FDenseMemberBuilder::BuildHomo(const FStructDeclaration & Declaration,FMemberType Leaf,TConstArrayView<FBuiltValue> Values) const
```

AST · строки 272–289

```
274 Вызывает check(Declaration.NumMembers == Values.Num())
276 Объявляет — FMemberSchema Schema = {Leaf, Leaf};
277 Объявляет — const uint32 Num = static_cast<uint32>(Values.Num());
278 Объявляет — SIZE_T NumBytes = sizeof(FBuiltStruct) + Num * sizeof(FBuiltMember);
279 Объявляет — FBuiltStruct* Out = reinterpret_cast<FBuiltStruct*>(Scratch.Allocate(NumBytes, alignof(FBuiltStruct)));
280 Записывает в Out->NumMembers значение static_cast<uint16>(Num)
282 Объявляет — const FMemberId* Names = Declaration.MemberNames;
283 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
285   Операция — new (Out->Members + Idx) FBuiltMember(Names[Idx], Schema, Values[Idx])
288 Возвращает Out
```

<a id="sym-304388"></a>

## PlainProps::CheckFiniteBitCast

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 294 · function

```
IntType PlainProps::CheckFiniteBitCast(FloatType Value)
```

AST · строки 294–299

```
298 Возвращает BitCast<IntType>(Value)
```

<a id="sym-304389"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 301 · function

```
uint64 PlainProps::ValueCast(float Value)
```

AST · строки 301–304

```
303 Возвращает CheckFiniteBitCast<uint32>(Value)
```

<a id="sym-304390"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 306 · function

```
uint64 PlainProps::ValueCast(double Value)
```

AST · строки 306–309

```
308 Возвращает CheckFiniteBitCast<uint64>(Value)
```

<a id="sym-304391"></a>

## PlainProps::MakeMemberSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 314 · function

```
FMemberSchema PlainProps::MakeMemberSchema(FMemberType Type,InnerIdType InnerSchema)
```

AST · строки 314–317

```
316 Возвращает {Type, Type, 0, FOptionalInnerId(InnerSchema), nullptr}
```

<a id="sym-304392"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 319 · function

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId Name,FUnpackedLeafType Leaf,FOptionalEnumId Enum,uint64 Value)
```

AST · строки 319–321

```
320 Инициализирует — : FBuiltMember(Name, MakeMemberSchema(Leaf.Pack(), Enum), { .Leaf = Value})
321 Пустое тело функции.
```

<a id="sym-304393"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 323 · function

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId Name,FTypedRange Range)
```

AST · строки 323–325

```
324 Инициализирует — : FBuiltMember(Name, MoveTemp(Range.Schema), { .Range = Range.Values })
325 Пустое тело функции.
```

<a id="sym-304394"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 327 · function

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId Name,FStructId Id,FBuiltStruct * Value)
```

AST · строки 327–329

```
328 Инициализирует — : FBuiltMember(Name, MakeMemberSchema(DefaultStructType, FInnerId(Id)), { .Struct = Value })
329 Пустое тело функции.
```

<a id="sym-304395"></a>

## PlainProps::FBuiltMember::MakeSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 331 · function

```
FBuiltMember PlainProps::FBuiltMember::MakeSuper(FStructId Id,FBuiltStruct * Value)
```

AST · строки 331–334

```
333 Возвращает FBuiltMember(NoId, MakeMemberSchema(SuperStructType, FInnerId(Id)), { .Struct = Value })
```

<a id="sym-304396"></a>

## PlainProps::FStructRangeBuilder::BuildAndReset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 338 · function

```
FTypedRange PlainProps::FStructRangeBuilder::BuildAndReset(FScratchAllocator & Scratch,const FStructDeclaration & Declared,const FDebugIds & Debug)
```

AST · строки 338–353

```
340 Объявляет — FTypedRange Out = { MakeStructRangeSchema(SizeType, Declared.Id) };
342 Если (int64 Num = Structs.Num())
344   Записывает в Out.Values значение FBuiltRange::Create(Scratch, Structs.Num(), sizeof(FBuiltStruct*))
345   Объявляет — FBuiltStruct** OutIt = reinterpret_cast<FBuiltStruct**>(Out.Values->Data);
346   Перебор — for (FMemberBuilder& Struct : Structs)
348     Записывает в *OutIt++ значение Struct.BuildAndReset(Scratch, Declared, Debug)
352 Возвращает Out
```

<a id="sym-304397"></a>

## PlainProps::FNestedRangeBuilder::~FNestedRangeBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 357 · function

```
PlainProps::FNestedRangeBuilder::~FNestedRangeBuilder()
```

AST · строки 357–360

```
359 Вызывает checkf(Ranges.IsEmpty(), TEXT("Half-built range, forgot to call BuildAndReset() before destruction?"))
```

<a id="sym-304398"></a>

## PlainProps::FNestedRangeBuilder::BuildAndReset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuild.cpp, строка 362 · function

```
FTypedRange PlainProps::FNestedRangeBuilder::BuildAndReset(FScratchAllocator & Scratch,ESizeType SizeType)
```

AST · строки 362–372

```
364 Объявляет — FBuiltRange* Out = nullptr;
365 Если (int64 Num = Ranges.Num())
367   Записывает в Out значение FBuiltRange::Create(Scratch, Num, sizeof(FBuiltRange*), Ranges.GetData())
368   Вызывает Ranges.Reset()
371 Возвращает { MakeNestedRangeSchema(Scratch, SizeType, Schema), Out }
```

<a id="sym-304399"></a>

## PlainProps::PrintMemberSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 16 · function

```
FString PlainProps::PrintMemberSchema(const FIds & Ids,FMemberSchema Schema)
```

AST · строки 16–41

```
18 Объявляет — TUtf8StringBuilder<256> Utf8SchemaStr;
19 Вызывает PrintMemberSchema(Utf8SchemaStr, Ids, Schema)
20 Объявляет — FString SchemaStr(FStringView(StringCast<TCHAR>(Utf8SchemaStr.GetData(), Utf8SchemaStr.Len())));
22 Объявляет — FMemberType InnermostType = Schema.GetInnermostType();
23 Если (InnermostType.IsStruct())
25   Возвращает FString::Printf(TEXT("%sstruct [%d]%s%s => %s"), Schema.Type.IsRange() ? TEXT("Range(s) of ") : TEXT(""), Schema.InnerSchema.Get().Idx, InnermostType.AsStruct().IsSuper ? TEXT(" (super)") : TEXT(""), InnermostType.AsStruct().IsDynamic ? TEXT(" (dynamic)") : TEXT(""), *SchemaStr)
32 Иначе
32   Если (IsEnum(InnermostType))
34     Возвращает FString::Printf(TEXT("%s%s [%d] => %s"), Schema.Type.IsRange() ? TEXT("Range(s) of ") : TEXT(""), StringCast<TCHAR>(ToString(InnermostType.AsLeaf()).GetData()).Get(), Schema.InnerSchema.Get().Idx, *SchemaStr)
40 Возвращает SchemaStr
```

<a id="sym-304400"></a>

## PlainProps::FStructSchemaBuilder::FStructSchemaBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 47 · prototype

```
PlainProps::FStructSchemaBuilder::FStructSchemaBuilder(FStructId InId,const FStructDeclaration & InDecl,FSchemasBuilder & InSchemas)
```

[Разбор связанной реализации](symbols-0305.md#sym-304414)

<a id="sym-304401"></a>

## PlainProps::FStructSchemaBuilder::NoteMembersRecursively

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 57 · prototype

```
void PlainProps::FStructSchemaBuilder::NoteMembersRecursively(const FBuiltStruct & Struct)
```

[Разбор связанной реализации](symbols-0305.md#sym-304418)

<a id="sym-304402"></a>

## PlainProps::FStructSchemaBuilder::NoteRangeRecursively

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 58 · prototype

```
void PlainProps::FStructSchemaBuilder::NoteRangeRecursively(ESizeType NumType,TConstArrayView<FMemberType> Types,void * InnermostSchemaBuilder,const FBuiltRange * Range,FMemberId Member)
```

[Разбор связанной реализации](symbols-0305.md#sym-304422)

<a id="sym-304403"></a>

## PlainProps::FStructSchemaBuilder::Build

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 59 · prototype

```
FBuiltStructSchema PlainProps::FStructSchemaBuilder::Build() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304423)

<a id="sym-304404"></a>

## PlainProps::FEnumSchemaBuilder::NoteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 70 · prototype

```
void PlainProps::FEnumSchemaBuilder::NoteValue(ELeafWidth Width,uint64 Value,FStructId Struct,FMemberId Member)
```

[Разбор связанной реализации](symbols-0305.md#sym-304425)

<a id="sym-304405"></a>

## PlainProps::FEnumSchemaBuilder::NoteEmpty

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 71 · prototype

```
void PlainProps::FEnumSchemaBuilder::NoteEmpty(ELeafWidth Width)
```

[Разбор связанной реализации](symbols-0305.md#sym-304426)

<a id="sym-304406"></a>

## PlainProps::FEnumSchemaBuilder::Build

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 72 · prototype

```
FBuiltEnumSchema PlainProps::FEnumSchemaBuilder::Build() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304424)

<a id="sym-304407"></a>

## PlainProps::FSchemasBuilder::FSchemasBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 77 · function

```
PlainProps::FSchemasBuilder::FSchemasBuilder(const FIds & Names,const IDeclarations & Types,FScratchAllocator & InScratch,ESchemaFormat InFormat)
```

AST · строки 77–83

```
78 Инициализирует — : Declarations(Types) , Ids(Names) , Format(InFormat) , Scratch(InScratch) , Debug(Names)
83 Пустое тело функции.
```

<a id="sym-304408"></a>

## PlainProps::FSchemasBuilder::~FSchemasBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 85 · function

```
PlainProps::FSchemasBuilder::~FSchemasBuilder()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-304409"></a>

## PlainProps::FSchemasBuilder::NoteEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 87 · function

```
FEnumSchemaBuilder & PlainProps::FSchemasBuilder::NoteEnum(FEnumId Id)
```

Границы Ctags · строки 87–105

```
89 Вызывает checkf(!bBuilt, TEXT("Noted new members after building"))
91 Объявляет — FSetElementId Idx = EnumIndices.FindId(Id);
92 Если (Idx.IsValidId())
94   Возвращает Enums[Idx.AsInteger()]
97 Объявляет — auto Declaration = Declarations.Find(Id);
98 Вызывает checkf(Declaration, TEXT("Undeclared enum '%s' noted"), *Debug.Print(Id))
100 Записывает в Idx значение EnumIndices.Emplace(Id)
101 Вызывает check(Idx.AsInteger() == Enums.Num())
102 Вызывает Enums.Emplace(*Declaration, Debug, Id)
104 Возвращает Enums.Last()
```

<a id="sym-304410"></a>

## PlainProps::FSchemasBuilder::NoteStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 107 · function

```
FStructSchemaBuilder & PlainProps::FSchemasBuilder::NoteStruct(FStructId Id)
```

Границы Ctags · строки 107–137

```
109 Вызывает checkf(!bBuilt, TEXT("Noted new members after building"))
113 Если (FSetElementId Idx = StructIndices.FindId(Id); Idx.IsValidId())
115   Возвращает Structs[Idx.AsInteger()]
118 Объявляет — const FStructDeclaration* Declaration = Declarations.Find(Id);
119 Вызывает checkf(Declaration, TEXT("Undeclared struct '%s' noted"), *Debug.Print(Id))
122 Объявляет — FStructId NoteId = (Format == ESchemaFormat::StableNames) ? FStructId(Declaration->Id) : Id;
123 Если (NoteId != Id)
125   Если (FSetElementId Idx = StructIndices.FindId(NoteId); Idx.IsValidId())
127     Возвращает Structs[Idx.AsInteger()]
132 Объявляет — FSetElementId Idx = StructIndices.Emplace(NoteId);
133 Вызывает check(Idx.AsInteger() == Structs.Num())
134 Вызывает Structs.Emplace(NoteId, *Declaration, *this)
136 Возвращает Structs.Last()
```

<a id="sym-304411"></a>

## PlainProps::FSchemasBuilder::NoteStructAndMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 139 · function

```
void PlainProps::FSchemasBuilder::NoteStructAndMembers(FStructId Id,const FBuiltStruct & Struct)
```

AST · строки 139–142

```
141 Вызывает NoteStruct(Id).NoteMembersRecursively(Struct)
```

<a id="sym-304412"></a>

## PlainProps::FSchemasBuilder::Build

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 144 · function

```
FBuiltSchemas PlainProps::FSchemasBuilder::Build()
```

AST · строки 144–165

```
146 Вызывает checkf(!bBuilt, TEXT("Already built"))
147 Записывает в bBuilt значение true
149 Вызывает NoteInheritanceChains()
151 Объявляет — FBuiltSchemas Out;
152 Вызывает Out.Structs.Reserve(Structs.Num())
153 Вызывает Out.Enums.Reserve(Enums.Num())
155 Перебор — for (FStructSchemaBuilder& Struct : Structs)
157   Вызывает Out.Structs.Emplace(Struct.Build())
159 Перебор — for (FEnumSchemaBuilder& Enum : Enums)
161   Вызывает Out.Enums.Emplace(Enum.Build())
164 Возвращает Out
```

<a id="sym-304413"></a>

## PlainProps::FSchemasBuilder::NoteInheritanceChains

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 167 · function

```
void PlainProps::FSchemasBuilder::NoteInheritanceChains()
```

AST · строки 167–188

```
169 Цикл — for (int Idx = 0, Num = Structs.Num(); Idx < Num; ++Idx)
171   Объявляет — const FStructDeclaration* Declaration = &Structs[Idx].Declaration;
172   Цикл с условием — while (Declaration->Super)
174     Объявляет — FDeclId Super = Declaration->Super.Get();
175     Если (StructIndices.Contains(Super))
177       Выходит из ближайшего цикла или switch — break;
180     Записывает в Declaration значение Declarations.Find(Super)
181     Вызывает checkf(Declaration, TEXT("Undeclared super struct '%s' noted"), *Debug.Print(Super))
183     Объявляет — FSetElementId ElemId = StructIndices.Emplace(Super);
184     Вызывает check(ElemId.AsInteger() == Structs.Num())
185     Вызывает Structs.Emplace(Super, *Declaration, *this)
```

<a id="sym-304414"></a>

## PlainProps::FStructSchemaBuilder::FStructSchemaBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 192 · function

```
PlainProps::FStructSchemaBuilder::FStructSchemaBuilder(FStructId InId,const FStructDeclaration & Decl,FSchemasBuilder & Schemas)
```

AST · строки 192–207

```
193 Инициализирует — : Declaration(Decl) , AllSchemas(Schemas) , Id(InId) , NotedMembers(false, Declaration.NumMembers + int32(!!Declaration.Super))
198 Если (int32 Num = NotedMembers.Num())
200   Записывает в MemberOrder значение Schemas.GetScratch().AllocateArray<FOptionalMemberId>(Num)
201   Записывает в NotedSchemas значение Schemas.GetScratch().AllocateArray<FMemberSchema>(Num)
203   Записывает в MemberOrder[0] значение NoId
204   Объявляет — TConstArrayView<FMemberId> Order = Declaration.GetMemberOrder();
205   Вызывает FMemory::Memcpy(MemberOrder + int32(!!Declaration.Super), Order.GetData(), Order.NumBytes())
```

<a id="sym-304415"></a>

## PlainProps::RequiresDynamicStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 209 · function

```
bool PlainProps::RequiresDynamicStructSchema(const FMemberSchema & A,const FMemberSchema & B)
```

AST · строки 209–226

```
211 Если (A.InnerSchema != B.InnerSchema && A.Type.GetKind() == B.Type.GetKind())
213   Если (A.Type.IsStruct())
215     Возвращает true
217   Иначе
217     Если (A.Type.IsRange() && A.GetInnermostType().IsStruct() && B.GetInnermostType().IsStruct())
220       Возвращает A.Type == B.Type && Algo::Compare( A.GetInnerRangeTypes().LeftChop(1), B.GetInnerRangeTypes().LeftChop(1))
225 Возвращает false
```

<a id="sym-304416"></a>

## PlainProps::SetIsDynamic

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 228 · function

```
void PlainProps::SetIsDynamic(FMemberType & InOut)
```

AST · строки 228–233

```
230 Объявляет — FStructType Type = InOut.AsStruct();
231 Записывает в Type.IsDynamic значение true
232 Записывает в InOut значение FMemberType(Type)
```

<a id="sym-304417"></a>

## PlainProps::NoteStructOrEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 235 · function

```
void * PlainProps::NoteStructOrEnum(FSchemasBuilder & AllSchemas,bool bStruct,FInnerId Id)
```

AST · строки 235–238

```
237 Возвращает bStruct ? static_cast<void*>(&AllSchemas.NoteStruct(Id.AsStructBindId())) : &AllSchemas.NoteEnum(Id.AsEnum())
```

<a id="sym-304418"></a>

## PlainProps::FStructSchemaBuilder::NoteMembersRecursively

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 240 · function

```
void PlainProps::FStructSchemaBuilder::NoteMembersRecursively(const FBuiltStruct & Struct)
```

AST · строки 240–316

```
242 Вызывает checkf(Declaration.Occupancy != EMemberPresence::RequireAll || Struct.NumMembers == Declaration.NumMembers, TEXT("'%s' with %d members noted while declared to always have all %d members"), *AllSchemas.GetDebug().Print(Declaration.Id), Struct.NumMembers, Declaration.NumMembers)
244 Записывает в MinMembers значение FMath::Min(MinMembers, Struct.NumMembers)
246 Если (Struct.NumMembers == 0)
248   Завершает вызов без значения
251 Объявляет — const int32 NumNoted = NotedMembers.Num();
252 Объявляет — int32 NoteIdx = 0;
253 Перебор — for (const FBuiltMember& Member : MakeArrayView(Struct.Members, Struct.NumMembers))
255   Цикл с условием — while (NoteIdx < NumNoted && MemberOrder[NoteIdx] != Member.Name)
257     Операция — ++NoteIdx
259   Вызывает checkf(NoteIdx < NumNoted, TEXT("Member '%s' has not been declared in '%s'"), *AllSchemas.GetDebug().Print(Member.Name), *AllSchemas.GetDebug().Print(Declaration.Id))
263   Если (NotedMembers[NoteIdx])
265     Объявляет — FMemberSchema& NotedSchema = NotedSchemas[NoteIdx];
266     Если (RequiresDynamicStructSchema(NotedSchema, Member.Schema))
268       Если (!NotedSchema.GetInnermostType().AsStruct().IsDynamic)
270         Вызывает SetIsDynamic(NotedSchema.EditInnermostType(AllSchemas.GetScratch()))
271         Записывает в NotedSchema.InnerSchema значение NoId
273       Вызывает check(NotedSchema.InnerSchema == NoId)
276     Иначе
278       Вызывает checkf(NotedSchema == Member.Schema, TEXT("Member '%s' in '%s' first added as '%s' and later as '%s'."), *AllSchemas.GetDebug().Print(Member.Name), *AllSchemas.GetDebug().Print(Declaration.Id), *PrintMemberSchema(AllSchemas.GetIds(), NotedSchema), *PrintMemberSchema(AllSchemas.GetIds(), Member.Schema))
285   Иначе
287     Записывает в NotedMembers[NoteIdx] значение true
288     Записывает в NotedSchemas[NoteIdx] значение Member.Schema
291   Операция — ++NoteIdx
293   Объявляет — const FMemberSchema& Schema = Member.Schema;
294   Если (Schema.InnerSchema)
296     Вызывает checkSlow(IsStructOrEnum(Schema.GetInnermostType()))
297     Объявляет — FInnerId InnerSchema = Schema.InnerSchema.Get();
299     Выбор ветви — switch (Schema.Type.GetKind())
301       Ветка EMemberKind::Leaf
302         Вызывает AllSchemas.NoteEnum(InnerSchema.AsEnum()).NoteValue(Schema.Type.AsLeaf().Width, Member.Value.Leaf, Id, Member.Name.Get())
303         Выходит из ближайшего цикла или switch — break;
305       Ветка EMemberKind::Struct
306         Вызывает AllSchemas.NoteStruct(InnerSchema.AsStructBindId()).NoteMembersRecursively(*Member.Value.Struct)
307         Выходит из ближайшего цикла или switch — break;
309       Ветка EMemberKind::Range
310         Объявляет — void* InnerSchemaBuilder = NoteStructOrEnum(AllSchemas, Schema.GetInnermostType().IsStruct(), InnerSchema);
311         Вызывает NoteRangeRecursively(Schema.Type.AsRange().MaxSize, Schema.GetInnerRangeTypes(), InnerSchemaBuilder, Member.Value.Range, Member.Name.Get())
312         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-304419"></a>

## PlainProps::NoteEnumValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 319 · function

```
void PlainProps::NoteEnumValues(FEnumSchemaBuilder & Schema,const IntType * Values,uint64 Num,FStructId Struct,FMemberId Member)
```

AST · строки 319–325

```
321 Перебор — for (IntType Value : TConstArrayView64<IntType>(Values, Num))
323   Вызывает Schema.NoteValue(LeafWidth<sizeof(IntType)>, Value, Struct, Member)
```

<a id="sym-304420"></a>

## PlainProps::NoteEnumRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 327 · function

```
void PlainProps::NoteEnumRange(FEnumSchemaBuilder & Out,FLeafType Leaf,const FBuiltRange & Range,FStructId Struct,FMemberId Member)
```

AST · строки 327–337

```
329 Вызывает check(Leaf.Type == ELeafType::Enum)
330 Выбор ветви — switch (Leaf.Width)
332   Ветка ELeafWidth::B8
332     Вызывает NoteEnumValues(Out, reinterpret_cast<const uint8* >(Range.Data), Range.Num, Struct, Member)
332     Выходит из ближайшего цикла или switch — break;
333   Ветка ELeafWidth::B16
333     Вызывает NoteEnumValues(Out, reinterpret_cast<const uint16*>(Range.Data), Range.Num, Struct, Member)
333     Выходит из ближайшего цикла или switch — break;
334   Ветка ELeafWidth::B32
334     Вызывает NoteEnumValues(Out, reinterpret_cast<const uint32*>(Range.Data), Range.Num, Struct, Member)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка ELeafWidth::B64
335     Вызывает NoteEnumValues(Out, reinterpret_cast<const uint64*>(Range.Data), Range.Num, Struct, Member)
335     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-304421"></a>

## PlainProps::NoteEmptyRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 339 · function

```
void PlainProps::NoteEmptyRange(ESizeType NumType,TConstArrayView<FMemberType> Types,void * InnermostSchema)
```

AST · строки 339–346

```
341 Объявляет — FMemberType InnermostType = Types.Last();
342 Если (IsEnum(InnermostType))
344   Вызывает static_cast<FEnumSchemaBuilder*>(InnermostSchema)->NoteEmpty(InnermostType.AsLeaf().Width)
```

<a id="sym-304422"></a>

## PlainProps::FStructSchemaBuilder::NoteRangeRecursively

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 348 · function

```
void PlainProps::FStructSchemaBuilder::NoteRangeRecursively(ESizeType NumType,TConstArrayView<FMemberType> Types,void * InnermostSchema,const FBuiltRange * Range,FMemberId Member)
```

AST · строки 348–375

```
350 Если (Range == nullptr)
352   Вызывает NoteEmptyRange(NumType, Types, InnermostSchema)
353   Завершает вызов без значения
355 Вызывает checkf(Range->Num > 0, TEXT("Range was built but without values"))
356 Объявляет — FMemberType Type = Types[0];
357 Выбор ветви — switch (Type.GetKind())
359   Ветка EMemberKind::Struct
360     Перебор — for (const FBuiltStruct* Struct : Range->AsStructs())
362       Вызывает static_cast<FStructSchemaBuilder*>(InnermostSchema)->NoteMembersRecursively(*Struct)
364     Выходит из ближайшего цикла или switch — break;
365   Ветка EMemberKind::Range
366     Перебор — for (const FBuiltRange* InnerRange : Range->AsRanges())
368       Вызывает NoteRangeRecursively(Type.AsRange().MaxSize, Types.RightChop(1), InnermostSchema, InnerRange, Member)
370     Выходит из ближайшего цикла или switch — break;
371   Ветка EMemberKind::Leaf
372     Вызывает NoteEnumRange(/* out */ *static_cast<FEnumSchemaBuilder*>(InnermostSchema), Type.AsLeaf(), *Range, Id, Member)
373     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-304423"></a>

## PlainProps::FStructSchemaBuilder::Build

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 377 · function

```
FBuiltStructSchema PlainProps::FStructSchemaBuilder::Build() const
```

AST · строки 377–403

```
379 Объявляет — FType Type = AllSchemas.GetIds().Resolve(Id);
380 Объявляет — FBuiltStructSchema Out = { Type, Id, ToOptionalStruct(Declaration.Super), /* dense */ true };
382 Если (int32 Num = NotedMembers.CountSetBits())
384   Записывает в Out.bDense значение Declaration.Occupancy == EMemberPresence::RequireAll || MinMembers == Num
385   Вызывает Out.MemberNames.Reserve(Num)
386   Вызывает Out.MemberSchemas.Reserve(Num)
387   Цикл — for (int32 NoteIdx = 0, NoteNum = NotedMembers.Num(); NoteIdx < NoteNum; ++NoteIdx)
389     Если (NotedMembers[NoteIdx])
391       Если (FOptionalMemberId Name = MemberOrder[NoteIdx])
393         Вызывает Out.MemberNames.Add(Name.Get())
395       Вызывает Out.MemberSchemas.Add(&NotedSchemas[NoteIdx])
399   Вызывает check(Num == Out.MemberSchemas.Num())
402 Возвращает Out
```

<a id="sym-304424"></a>

## PlainProps::FEnumSchemaBuilder::Build

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 407 · function

```
FBuiltEnumSchema PlainProps::FEnumSchemaBuilder::Build() const
```

AST · строки 407–432

```
409 Объявляет — FBuiltEnumSchema Out = { Declaration.Type, Id };
410 Записывает в Out.Mode значение Declaration.Mode
411 Записывает в Out.Width значение NotedWidth.GetValue()
413 Если (int32 Num = NotedConstants.Num())
415   Вызывает Out.Names.Reserve(Num)
416   Вызывает Out.Constants.Reserve(Num)
417   Перебор — for (FEnumerator Enumerator : Declaration.GetEnumerators())
419     Если (NotedConstants.Contains(Enumerator.Constant))
421       Вызывает Out.Names.Add(Enumerator.Name)
422       Вызывает Out.Constants.Add(Enumerator.Constant)
427 Вызывает checkf( NotedConstants.Num() == Out.Constants.Num() || NotedConstants.Num() == Out.Constants.Num() + (Out.Mode == EEnumMode::Flag), TEXT("Noted %d constants but included %d in fla%c enum %s"), NotedConstants.Num(), Out.Constants.Num(), "tg"[Out.Mode == EEnumMode::Flag], *Debug.Print(Id))
431 Возвращает Out
```

<a id="sym-304425"></a>

## PlainProps::FEnumSchemaBuilder::NoteValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 434 · function

```
void PlainProps::FEnumSchemaBuilder::NoteValue(ELeafWidth Width,uint64 Value,FStructId Struct,FMemberId Member)
```

AST · строки 434–482

```
436 Вызывает checkf(NotedWidth == NullOpt || NotedWidth == Width, TEXT("Enum '%s' in '%s' first added as '%.*hs' and later as '%.*hs' for value '%llx'."), *Debug.Print(Member), *Debug.Print(Struct), ToString(*NotedWidth).Len(), ToString(*NotedWidth).GetData(), ToString(Width).Len(), ToString(Width).GetData(), Value)
443 Записывает в NotedWidth значение Width
445 Если (Declaration.Mode == EEnumMode::Flag)
447   Если (Value == 0)
450     Вызывает NotedConstants.Add(Value)
452   Иначе
454     Объявляет — const int32 NumValidated = NotedConstants.Num();
455     Цикл с условием — while (Value != 0)
457       Объявляет — uint64 HiBit = uint64(1) << FMath::FloorLog2_64(Value);
458       Вызывает NotedConstants.Add(HiBit)
459       Обновляет Value операцией &= с ~HiBit
462     Цикл — for (int32 Idx = NumValidated, Num = NotedConstants.Num(); Idx < Num; ++Idx)
464       Объявляет — uint64 Flag = NotedConstants.Get(FSetElementId::FromInteger(Idx));
465       Вызывает checkf(Algo::FindBy(Declaration.GetEnumerators(), Flag, &FEnumerator::Constant), TEXT("Enum flag %llx is undeclared in %s, illegal value detected in %s::%s"), Flag, *Debug.Print(Id), *Debug.Print(Struct), *Debug.Print(Member))
471 Иначе
473   Объявляет — bool bValidated;
474   Вызывает NotedConstants.FindOrAdd(Value, /* out */ &bValidated)
475   Если (!bValidated)
477     Вызывает checkf(Algo::FindBy(Declaration.GetEnumerators(), Value, &FEnumerator::Constant), TEXT("Enum value %llu is undeclared in %s, illegal value detected in %s::%s"), Value, *Debug.Print(Id), *Debug.Print(Struct), *Debug.Print(Member))
```

<a id="sym-304426"></a>

## PlainProps::FEnumSchemaBuilder::NoteEmpty

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 484 · function

```
void PlainProps::FEnumSchemaBuilder::NoteEmpty(ELeafWidth Width)
```

AST · строки 484–488

```
486 Вызывает check(NotedWidth == NullOpt || NotedWidth == Width)
487 Записывает в NotedWidth значение Width
```

<a id="sym-304427"></a>

## PlainProps::ExtractRuntimeIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsBuildSchema.cpp, строка 492 · function

```
TArray<FStructId> PlainProps::ExtractRuntimeIds(const FBuiltSchemas & In)
```

AST · строки 492–502

```
494 Объявляет — TArray<FStructId> Out;
495 Вызывает Out.SetNumUninitialized(In.Structs.Num())
496 Объявляет — const FBuiltStructSchema* InIt = In.Structs.GetData();
497 Перебор — for (FStructId& Id : Out)
499   Записывает в Id значение (*InIt++).Id
501 Возвращает Out
```

<a id="sym-304428"></a>

## PlainProps::StripAliases

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 16 · function

```
TConstArrayView<FEnumerator> PlainProps::StripAliases(TArray<FEnumerator,TInlineAllocator<64>> & OutTmp,TConstArrayView<FEnumerator> In,EEnumMode Mode,const FDebugIds & Debug)
```

AST · строки 16–67

```
18 Объявляет — TBitArray<> Aliases;
19 Если (Mode == EEnumMode::Flag)
21   Объявляет — bool bSeen0 = false;
22   Объявляет — uint64 Seen = 0;
23   Перебор — for (FEnumerator E : In)
25     Объявляет — bool bAlias = E.Constant ? (Seen & E.Constant) == E.Constant : bSeen0;
26     Вызывает checkf(bAlias || FMath::CountBits64(E.Constant) <= 1, TEXT("Flag enums must use one bit per enumerator, %s is %llx"), *Debug.Print(E.Name), E.Constant)
28     Вызывает Aliases.Add(bAlias)
29     Обновляет Seen операцией |= с E.Constant
30     Обновляет bSeen0 операцией |= с E.Constant == 0
33 Иначе
35   Объявляет — TSet<uint64, DefaultKeyFuncs<uint64>,TInlineSetAllocator<64>> Seen;
36   Перебор — for (FEnumerator E : In)
38     Объявляет — bool bAlias;
39     Вызывает Seen.FindOrAdd(E.Constant, /* out*/ &bAlias)
40     Вызывает Aliases.Add(bAlias)
44 Если (int32 NumAliases = Aliases.CountSetBits())
47   Объявляет — int32 FirstAlias = Aliases.Find(true);
48   Если (FirstAlias == In.Num() - NumAliases)
50     Возвращает In.Slice(0, FirstAlias)
54   Объявляет — const FEnumerator* InIt = &In[0];
55   Перебор — for (bool bAlias : Aliases)
57     Если (!bAlias)
59       Вызывает OutTmp.Add(*InIt)
61     Операция — ++InIt
63   Возвращает OutTmp
66 Возвращает In
```

<a id="sym-304429"></a>

## PlainProps::ValidateDeclaration

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 69 · function

```
void PlainProps::ValidateDeclaration(const FEnumDeclaration & Enum)
```

AST · строки 69–98

```
71 Ветка препроцессора — #if DO_CHECK
72   Если (Enum.Mode == EEnumMode::Flag)
74     Перебор — for (FEnumerator E : Enum.GetEnumerators())
76       Вызывает checkf(FMath::CountBits64(E.Constant) <= 1, TEXT("Flag enums must use one bit per enumerator"))
80   Объявляет — TSet<uint32, DefaultKeyFuncs<uint32>, TInlineSetAllocator<64>> Names;
81   Объявляет — TSet<uint64, DefaultKeyFuncs<uint64>,TInlineSetAllocator<64>> Constants;
82   Перебор — for (FEnumerator E : Enum.GetEnumerators())
84     Объявляет — bool bDeclared;
85     Вызывает Names.FindOrAdd(E.Name.Idx, /* out*/ &bDeclared)
86     Вызывает checkf(!bDeclared, TEXT("Enumerator name declared twice"))
87     Вызывает Constants.FindOrAdd(E.Constant, /* out*/ &bDeclared)
88     Вызывает checkf(!bDeclared, TEXT("Enumerator constant declared twice"))
91   Объявляет — uint64 OverflowMasks[4] = { ~uint64(0) << 8, ~uint64(0) << 16, ~uint64(0) << 32, 0 };
92   Объявляет — uint64 OverflowMask = OverflowMasks[(uint8)Enum.Width];
93   Перебор — for (FEnumerator E : Enum.GetEnumerators())
95     Вызывает checkf(!(E.Constant & OverflowMask), TEXT("Enumerator constant %llx is larger than declared width"), E.Constant)
```

<a id="sym-304430"></a>

## PlainProps::CopyItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 101 · function

```
void PlainProps::CopyItems(T * It,TConstArrayView<T> Items)
```

AST · строки 101–107

```
103 Перебор — for (T Item : Items)
105   Записывает в (*It++) значение Item
```

<a id="sym-304431"></a>

## PlainProps::FEnumDeclarations::Declare

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 109 · function

```
const FEnumDeclaration & PlainProps::FEnumDeclarations::Declare(FEnumId Id,FType Type,EEnumMode Mode,ELeafWidth Width,TConstArrayView<FEnumerator> Enumerators,EEnumAliases Policy)
```

Границы Ctags · строки 109–133

```
111 Если (static_cast<int32>(Id.Idx) >= Declarations.Num())
113   Вызывает Declarations.SetNum(Id.Idx + 1)
116 Объявляет — TUniquePtr<FEnumDeclaration>& Ptr = Declarations[Id.Idx];
117 Вызывает checkf(!Ptr, TEXT("'%s' is already declared"), *Debug.Print(Id))
119 Объявляет — TArray<FEnumerator, TInlineAllocator<64>> Tmp;
120 Если (Policy == EEnumAliases::Strip)
122   Записывает в Enumerators значение StripAliases(/* out */ Tmp, Enumerators, Mode, Debug)
125 Объявляет — FEnumDeclaration Header{Type, Mode, Width, IntCastChecked<uint16>(Enumerators.Num())};
126 Объявляет — void* Data = FMemory::Malloc(sizeof(FEnumDeclaration) + Enumerators.Num() * Enumerators.GetTypeSize());
127 Вызывает Ptr.Reset(new (Data) FEnumDeclaration(Header))
128 Вызывает CopyItems(Ptr->Enumerators, Enumerators)
130 Вызывает ValidateDeclaration(*Ptr)
132 Возвращает *Ptr
```

<a id="sym-304432"></a>

## PlainProps::FEnumDeclarations::Check

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 136 · function

```
void PlainProps::FEnumDeclarations::Check(FEnumId Id) const
```

AST · строки 136–139

```
138 Вызывает checkf(Id.Idx < (uint32)Declarations.Num() && Declarations[Id.Idx], TEXT("'%s' is undeclared"), *Debug.Print(Id))
```

<a id="sym-304433"></a>

## PlainProps::FStructDeclaration::CalculateSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 144 · function

```
uint32 PlainProps::FStructDeclaration::CalculateSize() const
```

AST · строки 144–150

```
146 Объявляет — uint32 Out = sizeof(FStructDeclaration) + NumMembers * sizeof(FMemberId);
147 Записывает в Out значение Align(Out + NumInnerIds * sizeof(FInnerId), alignof(FInnerId))
148 Записывает в Out значение Align(Out + (NumMembers + NumInnerRanges) * sizeof(FMemberType), alignof(FMemberType))
149 Возвращает Out
```

<a id="sym-304434"></a>

## PlainProps::FStructDeclaration::Release

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 152 · function

```
bool PlainProps::FStructDeclaration::Release() const
```

AST · строки 152–160

```
154 Если (RefCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
156   Операция — delete this
157   Возвращает true
159 Возвращает false
```

<a id="sym-304435"></a>

## PlainProps::Declare

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 164 · function

```
FStructDeclarationPtr PlainProps::Declare(FStructSpec In)
```

AST · строки 164–214

```
166 Вызывает checkf(!(In.Super && In.Occupancy == EMemberPresence::RequireAll), TEXT("Dense substructs are not supported"))
167 Вызывает check(In.MemberNames.Num() == In.MemberTypes.Num())
170 Объявляет — TArray<FInnerId, TInlineAllocator<16>> InnerIds;
171 Объявляет — uint32 NumInnerRanges = 0;
172 Перебор — for (FMemberSpecView Member : In.MemberTypes)
174   Если (Member.InnermostId)
176     Вызывает InnerIds.Emplace(Member.InnermostId.Get())
178   Обновляет NumInnerRanges операцией += с Member.Ranges.Num()
182 Объявляет — uint16 NumMembers = IntCastChecked<uint16>(In.MemberNames.Num());
183 Объявляет — uint16 NumInnerIds = IntCastChecked<uint16>(InnerIds.Num());
184 Объявляет — FStructDeclaration Header{1, In.Id, In.Super, In.Version, NumMembers, IntCastChecked<uint16>(NumInnerRanges), NumInnerIds, In.Occupancy};
185 Объявляет — FStructDeclaration* Out = new (FMemory::Malloc(Header.CalculateSize())) FStructDeclaration;
186 Вызывает FMemory::Memcpy(Out, &Header, sizeof(Header))
189 Вызывает CopyItems(Out->MemberNames, In.MemberNames)
190 Вызывает CopyItems(const_cast<FInnerId*>(Out->GetInnerIds()), MakeConstArrayView(InnerIds))
191 Объявляет — FMemberType* TypeIt = const_cast<FMemberType*>(Out->GetTypes());
192 Объявляет — FMemberType* RangeIt = TypeIt + Header.NumMembers;
193 Перебор — for (FMemberSpecView Member : In.MemberTypes)
195   Если (int32 NumRanges = Member.Ranges.Num())
197     Записывает в *TypeIt++ значение FMemberType(Member.Ranges[0])
198     Перебор — for (ESizeType Range : Member.Ranges.RightChop(1))
200       Записывает в *RangeIt++ значение FMemberType(Range)
202     Записывает в *RangeIt++ значение Member.InnermostType
204   Иначе
206     Записывает в *TypeIt++ значение Member.InnermostType
209 Вызывает check(TypeIt == Out->GetInnerRangeTypes())
210 Вызывает check(RangeIt == Out->GetInnerRangeTypes() + NumInnerRanges)
213 Возвращает FStructDeclarationPtr(Out, /* bAddRef */ false)
```

<a id="sym-304436"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 218 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESizeType MaxSize,FMemberSpec Inner)
```

AST · строки 218–222

```
219 Инициализирует — : FMemberSpec(Inner)
221 Вызывает RangeWrap(MaxSize)
```

<a id="sym-304437"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 224 · function

```
PlainProps::FMemberSpec::FMemberSpec(TConstArrayView<FMemberType> Members,FOptionalInnerId InInnermostId)
```

AST · строки 224–232

```
225 Инициализирует — : FMemberSpec(Members.Last(), InInnermostId)
227 Объявляет — TConstArrayView<FMemberType> RangeTypes = Members.LeftChop(1);
228 Перебор — for (FMemberType Range : ReverseIterate(RangeTypes))
230   Вызывает RangeWrap(Range)
```

<a id="sym-304438"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 234 · function

```
PlainProps::FMemberSpec::FMemberSpec(FMemberType Type,TConstArrayView<FMemberType> InnerRangeTypes,FOptionalInnerId InInnermostId)
```

AST · строки 234–246

```
235 Инициализирует — : FMemberSpec(InnerRangeTypes.IsEmpty() ? Type : InnerRangeTypes.Last(), InInnermostId)
237 Если (int32 NumRanges = InnerRangeTypes.Num())
239   Объявляет — TConstArrayView<FMemberType> RangeTypes = InnerRangeTypes.Slice(0, NumRanges - 1);
240   Перебор — for (FMemberType Nested : ReverseIterate(RangeTypes))
242     Вызывает RangeWrap(Nested)
244   Вызывает RangeWrap(Type)
```

<a id="sym-304439"></a>

## PlainProps::IDeclarations::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 250 · function

```
const FEnumDeclaration & PlainProps::IDeclarations::Get(FEnumId Id) const
```

Границы Ctags · строки 250–255

```
252 Объявляет — const FEnumDeclaration* Out = Find(Id);
253 Вызывает check(Out)
254 Возвращает *Out
```

<a id="sym-304440"></a>

## PlainProps::IDeclarations::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDeclare.cpp, строка 257 · function

```
const FStructDeclaration & PlainProps::IDeclarations::Get(FStructId Id) const
```

Границы Ctags · строки 257–262

```
259 Объявляет — const FStructDeclaration* Out = Find(Id);
260 Вызывает check(Out)
261 Возвращает *Out
```

<a id="sym-304441"></a>

## PlainProps::FDiffContext::AddDiff

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 14 · function

```
int32 PlainProps::FDiffContext::AddDiff(FDiffNode && Node)
```

AST · строки 14–21

```
16 Объявляет — int32 Index = Diffs.Add(Node);
18 Записывает в LastSibling значение Index
20 Возвращает Index
```

<a id="sym-304442"></a>

## PlainProps::FDiffContext::Reset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 23 · function

```
void PlainProps::FDiffContext::Reset()
```

AST · строки 23–27

```
25 Вызывает Diffs.Reset()
26 Записывает в LastSibling значение INDEX_NONE
```

<a id="sym-304443"></a>

## PlainProps::DiffMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 29 · function

```
bool PlainProps::DiffMember(FLeafMemberBinding Member,const void * OwnerA,const void * OwnerB,const FBindContext &,FOptionalMemberId)
```

AST · строки 29–32

```
31 Возвращает !!DiffLeaf(At(OwnerA, Member.Offset), At(OwnerB, Member.Offset), Member.Leaf)
```

<a id="sym-304444"></a>

## PlainProps::DiffMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 33 · function

```
bool PlainProps::DiffMember(FLeafMemberBinding Member,const void * OwnerA,const void * OwnerB,FDiffContext & Ctx,FOptionalMemberId Name)
```

AST · строки 33–44

```
35 Объявляет — const uint8* A = At(OwnerA, Member.Offset);
36 Объявляет — const uint8* B = At(OwnerB, Member.Offset);
37 Если (DiffLeaf(A, B, Member.Leaf))
40   Вызывает Ctx.AddDiff({Member.Leaf.Pack(), Name, {Member.Enum}, A, B, Ctx.LastSibling})
41   Возвращает true
43 Возвращает false
```

<a id="sym-304445"></a>

## PlainProps::TLastSiblingScope::TLastSiblingScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 49 · function

```
PlainProps::TLastSiblingScope::TLastSiblingScope(ContextType & InCtx)
```

AST · строки 49–56

```
49 Инициализирует — : Ctx(InCtx)
51 Если (std::is_same_v<ContextType, FDiffContext>)
53   Записывает в OldLastSibling значение InCtx.LastSibling
54   Записывает в InCtx.LastSibling значение INDEX_NONE
```

<a id="sym-304446"></a>

## PlainProps::TLastSiblingScope::~TLastSiblingScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 58 · function

```
PlainProps::TLastSiblingScope::~TLastSiblingScope()
```

AST · строки 58–64

```
60 Если (std::is_same_v<ContextType, FDiffContext>)
62   Записывает в Ctx.LastSibling значение OldLastSibling
```

<a id="sym-304447"></a>

## PlainProps::DiffMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 71 · function

```
bool PlainProps::DiffMember(FRangeMemberBinding Member,const void * OwnerA,const void * OwnerB,ContextType & Ctx,FOptionalMemberId Name)
```

AST · строки 71–111

```
73 Объявляет — FRangeBinding Binding = Member.RangeBindings[0];
74 Объявляет — FMemberBindType InnerType = Member.InnerTypes[0];
75 Объявляет — EMemberKind InnerKind = InnerType.GetKind();
76 Объявляет — const uint8* A = At(OwnerA, Member.Offset);
77 Объявляет — const uint8* B = At(OwnerB, Member.Offset);
79 Объявляет — bool bDiff;
80 Если (Binding.IsLeafBinding())
82   Записывает в bDiff значение Binding.AsLeafBinding().DiffLeaves(A, B)
84 Иначе
86   Объявляет — const IItemRangeBinding& ItemBinding = Binding.AsItemBinding();
87   Если (InnerKind == EMemberKind::Struct)
89     Записывает в bDiff значение DiffItemRange(A, B, ItemBinding, Ctx, Member.InnermostId.Get().AsStructBindId())
91   Иначе
91     Если (InnerKind == EMemberKind::Leaf)
94       Записывает в bDiff значение DiffItemRange(A, B, ItemBinding, Ctx, SizeOf(GetItemWidth(InnerType.AsLeaf())))
96     Иначе
98       Записывает в bDiff значение DiffItemRange(A, B, ItemBinding, Ctx, GetInnerRange(Member))
102 Если (std::is_same_v<ContextType, FDiffContext>)
104   Если (bDiff)
107     Вызывает Ctx.AddDiff({FMemberBindType(Binding.GetSizeType()), Name, {.Range = Binding}, A, B, Ctx.LastSibling})
110 Возвращает bDiff
```

<a id="sym-304448"></a>

## PlainProps::DiffMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 114 · prototype

```
bool PlainProps::DiffMembers(FBindId Id,const void * A,const void * B,ContextType & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304453)

<a id="sym-304449"></a>

## PlainProps::DiffStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 117 · function

```
bool PlainProps::DiffStruct(FBindId Id,const void * A,const void * B,ContextType & Ctx)
```

AST · строки 117–124

```
119 Если (const ICustomBinding* Custom = Ctx.Customs.FindStruct(Id))
121   Возвращает Custom->DiffCustom(A, B, Ctx)
123 Возвращает DiffMembers(Id, A, B, Ctx)
```

<a id="sym-304450"></a>

## PlainProps::DiffMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 126 · function

```
bool PlainProps::DiffMember(FStructMemberBinding Member,const void * OwnerA,const void * OwnerB,const FBindContext & Ctx,FMemberId)
```

AST · строки 126–129

```
128 Возвращает DiffStruct(Member.Id, At(OwnerA, Member.Offset), At(OwnerB, Member.Offset), Ctx)
```

<a id="sym-304451"></a>

## PlainProps::DiffMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 131 · function

```
bool PlainProps::DiffMember(FStructMemberBinding Member,const void * OwnerA,const void * OwnerB,FDiffContext & Ctx,FMemberId Name)
```

AST · строки 131–142

```
133 Объявляет — const uint8* A = At(OwnerA, Member.Offset);
134 Объявляет — const uint8* B = At(OwnerB, Member.Offset);
135 Если (DiffStruct(Member.Id, A, B, Ctx))
138   Вызывает Ctx.AddDiff({FMemberBindType(Member.Type), Name, {.Struct = Member.Id}, A, B, Ctx.LastSibling})
139   Возвращает true
141 Возвращает false
```

<a id="sym-304452"></a>

## PlainProps::DiffMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 145 · function

```
bool PlainProps::DiffMember(FMemberVisitor & It,const void * A,const void * B,ContextType & Ctx,FMemberId Name)
```

AST · строки 145–154

```
147 Выбор ветви — switch (It.PeekKind())
149   Ветка EMemberKind::Leaf
149     Возвращает DiffMember(It.GrabLeaf(), A, B, Ctx, Name)
150   Ветка EMemberKind::Range
150     Возвращает DiffMember(It.GrabRange(), A, B, Ctx, Name)
151   Ветка EMemberKind::Struct
151     Возвращает DiffMember(It.GrabStruct(), A, B, Ctx, Name)
153 Возвращает true
```

<a id="sym-304453"></a>

## PlainProps::DiffMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 157 · function

```
bool PlainProps::DiffMembers(FBindId Id,const void * A,const void * B,ContextType & Ctx)
```

AST · строки 157–187

```
159 Объявляет — const FStructDeclaration* Declaration;
160 Объявляет — const FSchemaBinding& Schema = Ctx.Schemas.GetStruct(Id, /* out */ Declaration);
162 Объявляет — bool bDiff = false;
164 Объявляет — FMemberVisitor It(Schema);
165 Если (Schema.HasSuper())
167   Если (DiffMembers(It.GrabSuper(), A, B, Ctx))
169     Записывает в bDiff значение true
170     Если (StopOnFirstDiff(Ctx))
170       Возвращает true
174 Объявляет — TLastSiblingScope ScopeLastSibling(Ctx);
176 Перебор — for (FMemberId Name : Declaration->GetMemberOrder())
178   Если (DiffMember(/* in-out */It, A, B, Ctx, Name))
180     Записывает в bDiff значение true
181     Если (StopOnFirstDiff(Ctx))
181       Возвращает true
185 Вызывает check(!It.HasMore())
186 Возвращает bDiff
```

<a id="sym-304454"></a>

## PlainProps::DiffItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 190 · function

```
bool PlainProps::DiffItem(const void * A,const void * B,ContextType & Ctx,FRangeMemberBinding Range)
```

Возвращает результат DiffMember с аргументами Range, A, B, Ctx, NoId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает DiffMember(Range, A, B, Ctx, NoId)
```

<a id="sym-304455"></a>

## PlainProps::DiffItem

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 196 · function

```
bool PlainProps::DiffItem(const void * A,const void * B,ContextType & Ctx,FBindId Id)
```

Возвращает результат DiffStruct с аргументами Id, A, B, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает DiffStruct(Id, A, B, Ctx)
```

<a id="sym-304456"></a>

## PlainProps::DiffStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 203 · function

```
bool PlainProps::DiffStructs(const void * A,const void * B,FBindId Id,const FBindContext & Ctx)
```

Возвращает результат DiffStruct с аргументами Id, A, B, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает DiffStruct(Id, A, B, Ctx)
```

<a id="sym-304457"></a>

## PlainProps::DiffStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 208 · function

```
bool PlainProps::DiffStructs(const void * A,const void * B,FBindId Id,FDiffContext & Ctx)
```

Возвращает результат DiffStruct с аргументами Id, A, B, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает DiffStruct(Id, A, B, Ctx)
```

<a id="sym-304458"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 213 · function

```
bool PlainProps::DiffLeaves(float A,float B)
```

AST · строки 213–216

```
215 Возвращает !::UE::PreciseFPEqual(A, B)
```

<a id="sym-304459"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 218 · function

```
bool PlainProps::DiffLeaves(double A,double B)
```

AST · строки 218–221

```
220 Возвращает !::UE::PreciseFPEqual(A, B)
```

<a id="sym-304460"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 223 · function

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FUnpackedLeafType Leaf)
```

AST · строки 223–227

```
226 Возвращает DiffItemRange(A, B, Binding, /* dummy ctx */ Binding, SizeOf(Leaf.Width))
```

<a id="sym-304461"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 229 · function

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FBindId ItemType,const FBindContext & Ctx)
```

Возвращает результат DiffItemRange с аргументами A, B, Binding, Ctx, ItemType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает DiffItemRange(A, B, Binding, Ctx, ItemType)
```

<a id="sym-304462"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 234 · function

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FBindId ItemType,FDiffContext & Ctx)
```

Возвращает результат DiffItemRange с аргументами A, B, Binding, Ctx, ItemType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает DiffItemRange(A, B, Binding, Ctx, ItemType)
```

<a id="sym-304463"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 239 · function

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FRangeMemberBinding ItemType,const FBindContext & Ctx)
```

Возвращает результат DiffItemRange с аргументами A, B, Binding, Ctx, ItemType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает DiffItemRange(A, B, Binding, Ctx, ItemType)
```

<a id="sym-304464"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 244 · function

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FRangeMemberBinding ItemType,FDiffContext & Ctx)
```

Возвращает результат DiffItemRange с аргументами A, B, Binding, Ctx, ItemType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает DiffItemRange(A, B, Binding, Ctx, ItemType)
```

<a id="sym-304465"></a>

## PlainProps::CalculateSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 251 · function

```
uint64 PlainProps::CalculateSize(const FSchemaBatch & In)
```

AST · строки 251–261

```
253 Объявляет — uint32 NumParameters = 0;
254 Перебор — for (FParametricType ParametricType : In.GetParametricTypes())
256   Обновляет NumParameters операцией += с ParametricType.Parameters.NumParameters
258 Объявляет — const uint8* End = reinterpret_cast<const uint8*>(In.GetFirstParameter() + NumParameters);
259 Объявляет — const uint64 Size = End - reinterpret_cast<const uint8*>(&In);
260 Возвращает Size
```

<a id="sym-304466"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 263 · function

```
bool PlainProps::operator ==(const FSchemaBatch & A,const FSchemaBatch & B)
```

AST · строки 263–268

```
265 Объявляет — const uint64 SizeA = CalculateSize(A);
266 Объявляет — const uint64 SizeB = CalculateSize(B);
267 Возвращает SizeA == SizeB && FMemory::Memcmp(&A, &B, SizeA) == 0
```

<a id="sym-304467"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 270 · function

```
bool PlainProps::operator ==(const FStructSchema & A,const FStructSchema & B)
```

AST · строки 270–275

```
272 Объявляет — const uint64 SizeA = CalculateSize(A);
273 Объявляет — const uint64 SizeB = CalculateSize(B);
274 Возвращает SizeA == SizeB && FMemory::Memcmp(&A, &B, SizeA) == 0
```

<a id="sym-304468"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 277 · function

```
bool PlainProps::operator ==(const FEnumSchema & A,const FEnumSchema & B)
```

AST · строки 277–282

```
279 Объявляет — const uint64 SizeA = CalculateSize(A);
280 Объявляет — const uint64 SizeB = CalculateSize(B);
281 Возвращает SizeA == SizeB && FMemory::Memcmp(&A, &B, SizeA) == 0
```

<a id="sym-304469"></a>

## PlainProps::operator !=

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 284 · function

```
bool PlainProps::operator !=(const FSchemaBatch & A,const FSchemaBatch & B)
```

AST · строки 284–284

```
284 Возвращает !(A == B)
```

<a id="sym-304470"></a>

## PlainProps::operator !=

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 285 · function

```
bool PlainProps::operator !=(const FStructSchema & A,const FStructSchema & B)
```

AST · строки 285–285

```
285 Возвращает !(A == B)
```

<a id="sym-304471"></a>

## PlainProps::operator !=

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 286 · function

```
bool PlainProps::operator !=(const FEnumSchema & A,const FEnumSchema & B)
```

AST · строки 286–286

```
286 Возвращает !(A == B)
```

<a id="sym-304472"></a>

## PlainProps::DiffStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 290 · function

```
bool PlainProps::DiffStructSchema(const FStructSchema & A,const FStructSchema & B)
```

AST · строки 290–310

```
292 Объявляет — const bool Diff = A != B;
293 Ветка препроцессора — #if DO_CHECK
294   Вызывает check(A.Type == B.Type)
295   Вызывает check(A.NumMembers == B.NumMembers)
296   Вызывает check(A.NumRangeTypes == B.NumRangeTypes)
297   Вызывает check(A.NumInnerSchemas == B.NumInnerSchemas)
298   Вызывает check(A.Inheritance == B.Inheritance)
299   Вызывает check(A.IsDense == B.IsDense)
300   Вызывает check(EqualItems(A.GetMemberTypes(), B.GetMemberTypes()))
301   Вызывает check(EqualItems(A.GetRangeTypes(), B.GetRangeTypes()))
302   Вызывает check(EqualItems(A.GetMemberNames(), B.GetMemberNames()))
303   Вызывает check(EqualItems( MakeArrayView(A.GetInnerSchemas(), A.NumInnerSchemas), MakeArrayView(B.GetInnerSchemas(), B.NumInnerSchemas)))
306   Вызывает check(A.GetSuper() == B.GetSuper())
307   Вызывает check(A == B)
309 Возвращает Diff
```

<a id="sym-304473"></a>

## PlainProps::DiffEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 312 · function

```
bool PlainProps::DiffEnumSchema(const FEnumSchema & A,const FEnumSchema & B)
```

AST · строки 312–335

```
314 Объявляет — const bool Diff = A != B;
315 Ветка препроцессора — #if DO_CHECK
316   Вызывает check(A.Type == B.Type)
317   Вызывает check(A.FlagMode == B.FlagMode)
318   Вызывает check(A.ExplicitConstants == B.ExplicitConstants)
319   Вызывает check(A.Width == B.Width)
320   Вызывает check(A.Num == B.Num)
321   Вызывает check(EqualItems(MakeArrayView(A.Footer, A.Num), MakeArrayView(B.Footer, B.Num)))
322   Если (A.Width == B.Width)
324     Выбор ветви — switch (A.Width)
326       Ветка ELeafWidth::B8
326         Вызывает check(EqualItems(GetConstants<uint8 >(A), GetConstants<uint8 >(B)))
326         Выходит из ближайшего цикла или switch — break;
327       Ветка ELeafWidth::B16
327         Вызывает check(EqualItems(GetConstants<uint16>(A), GetConstants<uint16>(B)))
327         Выходит из ближайшего цикла или switch — break;
328       Ветка ELeafWidth::B32
328         Вызывает check(EqualItems(GetConstants<uint32>(A), GetConstants<uint32>(B)))
328         Выходит из ближайшего цикла или switch — break;
329       Ветка ELeafWidth::B64
329         Вызывает check(EqualItems(GetConstants<uint64>(A), GetConstants<uint64>(B)))
329         Выходит из ближайшего цикла или switch — break;
332   Вызывает check(A == B)
334 Возвращает Diff
```

<a id="sym-304474"></a>

## PlainProps::DiffSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 337 · function

```
bool PlainProps::DiffSchemas(const FSchemaBatch & A,const FSchemaBatch & B)
```

AST · строки 337–375

```
339 Объявляет — const bool Diff = A != B;
340 Ветка препроцессора — #if DO_CHECK
341   Вызывает check(A.NumNestedScopes == B.NumNestedScopes)
342   Вызывает check(A.NestedScopesOffset == B.NestedScopesOffset)
343   Вызывает check(A.NumParametricTypes == B.NumParametricTypes)
344   Вызывает check(A.NumSchemas == B.NumSchemas)
345   Вызывает check(A.NumStructSchemas == B.NumStructSchemas)
346   Вызывает check(EqualItems(A.GetSchemaOffsets(), B.GetSchemaOffsets()))
347   Вызывает check(EqualItems(A.GetNestedScopes(), B.GetNestedScopes()))
348   Вызывает check(EqualItems(A.GetParametricTypes(), B.GetParametricTypes()))
351   Объявляет — TSchemaRange<const FStructSchema> AA = GetStructSchemas(A);
352   Объявляет — TSchemaRange<const FStructSchema> BB = GetStructSchemas(B);
353   Объявляет — TSchemaIterator<const FStructSchema> ItA = AA.begin();
354   Объявляет — TSchemaIterator<const FStructSchema> ItB = BB.begin();
355   Цикл — for (; ItA != AA.end() && ItB != BB.end(); ++ItA, ++ItB)
357     Вызывает check(!DiffStructSchema(*ItA, *ItB))
362   Объявляет — TSchemaRange<const FEnumSchema> AA = GetEnumSchemas(A);
363   Объявляет — TSchemaRange<const FEnumSchema> BB = GetEnumSchemas(B);
364   Объявляет — TSchemaIterator<const FEnumSchema> ItA = AA.begin();
365   Объявляет — TSchemaIterator<const FEnumSchema> ItB = BB.begin();
366   Цикл — for (; ItA != AA.end() && ItB != BB.end(); ++ItA, ++ItB)
368     Вызывает check(!DiffEnumSchema(*ItA, *ItB))
372   Вызывает check(!Diff)
374 Возвращает Diff
```

<a id="sym-304475"></a>

## PlainProps::DiffSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 377 · function

```
bool PlainProps::DiffSchemas(FSchemaBatchId A,FSchemaBatchId B)
```

AST · строки 377–380

```
379 Возвращает DiffSchemas(GetReadSchemas(A), GetReadSchemas(B))
```

<a id="sym-304476"></a>

## PlainProps::DiffLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 384 · function

```
bool PlainProps::DiffLeaf(FLeafView A,FLeafView B)
```

AST · строки 384–406

```
386 Если (A.Leaf != B.Leaf || A.Enum != B.Enum)
388   Возвращает true
391 Если (A.Leaf.Type == ELeafType::Bool)
393   Возвращает A.Value.bValue != B.Value.bValue
396 Выбор ветви — switch (A.Leaf.Width)
398   Ветка ELeafWidth::B8
398     Возвращает !!FMemory::Memcmp(A.Value.Ptr, B.Value.Ptr, 1)
399   Ветка ELeafWidth::B16
399     Возвращает !!FMemory::Memcmp(A.Value.Ptr, B.Value.Ptr, 2)
400   Ветка ELeafWidth::B32
400     Возвращает !!FMemory::Memcmp(A.Value.Ptr, B.Value.Ptr, 4)
401   Ветка ELeafWidth::B64
401     Возвращает !!FMemory::Memcmp(A.Value.Ptr, B.Value.Ptr, 8)
404 Вызывает unimplemented()
405 Возвращает false
```

<a id="sym-304477"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 408 · function

```
bool PlainProps::DiffLeaves(FUnpackedLeafType Leaf,FLeafRangeView A,FLeafRangeView B,uint64 & OutIdx)
```

AST · строки 408–466

```
410 Записывает в OutIdx значение ~uint64(0)
411 Выбор ветви — switch (Leaf.Type)
413   Ветка ELeafType::Bool
414     Вызывает check(Leaf.Width == ELeafWidth::B8)
415     Возвращает DiffItems(A.AsBools(), B.AsBools(), OutIdx)
416   Ветка ELeafType::IntS
417     Выбор ветви — switch (Leaf.Width)
419       Ветка ELeafWidth::B8
419         Возвращает DiffItems(A.AsS8s(), B.AsS8s(), OutIdx)
420       Ветка ELeafWidth::B16
420         Возвращает DiffItems(A.AsS16s(), B.AsS16s(), OutIdx)
421       Ветка ELeafWidth::B32
421         Возвращает DiffItems(A.AsS32s(), B.AsS32s(), OutIdx)
422       Ветка ELeafWidth::B64
422         Возвращает DiffItems(A.AsS64s(), B.AsS64s(), OutIdx)
424   Ветка ELeafType::IntU
425     Выбор ветви — switch (Leaf.Width)
427       Ветка ELeafWidth::B8
427         Возвращает DiffItems(A.AsU8s(), B.AsU8s(), OutIdx)
428       Ветка ELeafWidth::B16
428         Возвращает DiffItems(A.AsU16s(), B.AsU16s(), OutIdx)
429       Ветка ELeafWidth::B32
429         Возвращает DiffItems(A.AsU32s(), B.AsU32s(), OutIdx)
430       Ветка ELeafWidth::B64
430         Возвращает DiffItems(A.AsU64s(), B.AsU64s(), OutIdx)
432   Ветка ELeafType::Float
433     Если (Leaf.Width == ELeafWidth::B32)
435       Возвращает DiffItems(A.AsFloats(), B.AsFloats(), OutIdx)
437     Вызывает check(Leaf.Width == ELeafWidth::B64)
438     Возвращает DiffItems(A.AsDoubles(), B.AsDoubles(), OutIdx)
439   Ветка ELeafType::Hex
440     Выбор ветви — switch (Leaf.Width)
442       Ветка ELeafWidth::B8
442         Возвращает DiffItems(A.AsHex8s(), B.AsHex8s(), OutIdx)
443       Ветка ELeafWidth::B16
443         Возвращает DiffItems(A.AsHex16s(), B.AsHex16s(), OutIdx)
444       Ветка ELeafWidth::B32
444         Возвращает DiffItems(A.AsHex32s(), B.AsHex32s(), OutIdx)
445       Ветка ELeafWidth::B64
445         Возвращает DiffItems(A.AsHex64s(), B.AsHex64s(), OutIdx)
447   Ветка ELeafType::Enum
448     Выбор ветви — switch (Leaf.Width)
450       Ветка ELeafWidth::B8
450         Возвращает DiffItems(A.AsUnderlyingValues<uint8>(), B.AsUnderlyingValues<uint8>(), OutIdx)
451       Ветка ELeafWidth::B16
451         Возвращает DiffItems(A.AsUnderlyingValues<uint16>(), B.AsUnderlyingValues<uint16>(), OutIdx)
452       Ветка ELeafWidth::B32
452         Возвращает DiffItems(A.AsUnderlyingValues<uint32>(), B.AsUnderlyingValues<uint32>(), OutIdx)
453       Ветка ELeafWidth::B64
453         Возвращает DiffItems(A.AsUnderlyingValues<uint64>(), B.AsUnderlyingValues<uint64>(), OutIdx)
455   Ветка ELeafType::Unicode
456     Выбор ветви — switch (Leaf.Width)
458       Ветка ELeafWidth::B8
458         Возвращает DiffItems(A.AsUtf8(), B.AsUtf8(), OutIdx)
459       Ветка ELeafWidth::B16
459         Возвращает DiffItems(A.AsUtf16(), B.AsUtf16(), OutIdx)
460       Ветка ELeafWidth::B32
460         Возвращает DiffItems(A.AsUtf32(), B.AsUtf32(), OutIdx)
461       Ветка ELeafWidth::B64
461         Вызывает check(false)
464 Вызывает unimplemented()
465 Возвращает false
```

<a id="sym-304478"></a>

## PlainProps::DiffMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 468 · prototype

```
bool PlainProps::DiffMembers(FStructView A,FStructView B,FReadDiffPath & Out)
```

[Разбор связанной реализации](symbols-0305.md#sym-304484)

<a id="sym-304479"></a>

## PlainProps::DiffRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 469 · prototype

```
bool PlainProps::DiffRange(ESizeType NumType,FRangeView A,FRangeView B,FReadDiffPath & Out)
```

[Разбор связанной реализации](symbols-0305.md#sym-304483)

<a id="sym-304480"></a>

## PlainProps::DiffStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 471 · function

```
bool PlainProps::DiffStructs(FStructType Struct,FStructRangeView A,FStructRangeView B,FReadDiffPath & Out)
```

AST · строки 471–499

```
473 Объявляет — uint64 NumA = A.Num();
474 Объявляет — uint64 NumB = B.Num();
476 Объявляет — uint64 DiffIdx = 0;
477 Объявляет — bool bDiff = false;
478 Объявляет — FStructRangeIterator ItB = B.begin();
479 Перебор — for (FStructView ItA : A)
481   Если (DiffIdx >= NumB)
483     Выходит из ближайшего цикла или switch — break;
485   Записывает в bDiff значение DiffMembers(ItA, *ItB, Out)
486   Если (bDiff)
488     Выходит из ближайшего цикла или switch — break;
490   Операция — ++ItB
491   Операция — ++DiffIdx
493 Если (bDiff || NumA != NumB)
495   Вызывает Out.Emplace(FMemberType(Struct), NoId, NoId, DiffIdx)
496   Возвращает true
498 Возвращает false
```

<a id="sym-304481"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 501 · function

```
bool PlainProps::DiffRanges(ESizeType NumType,FNestedRangeView A,FNestedRangeView B,FReadDiffPath & Out)
```

AST · строки 501–529

```
503 Объявляет — uint64 NumA = A.Num();
504 Объявляет — uint64 NumB = B.Num();
506 Объявляет — uint64 DiffIdx = 0;
507 Объявляет — bool bDiff = false;
508 Объявляет — FNestedRangeIterator ItB = B.begin();
509 Перебор — for (FRangeView ItA : A)
511   Если (DiffIdx >= NumB)
513     Выходит из ближайшего цикла или switch — break;
515   Записывает в bDiff значение DiffRange(NumType, ItA, *ItB, Out)
516   Если (bDiff)
518     Выходит из ближайшего цикла или switch — break;
520   Операция — ++ItB
521   Операция — ++DiffIdx
523 Если (bDiff || NumA != NumB)
525   Вызывает Out.Emplace(FMemberType(NumType), NoId, NoId, DiffIdx)
526   Возвращает true
528 Возвращает false
```

<a id="sym-304482"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 531 · function

```
bool PlainProps::DiffLeaves(FUnpackedLeafType Leaf,FLeafRangeView A,FLeafRangeView B,FReadDiffPath & Out)
```

AST · строки 531–540

```
533 Объявляет — uint64 DiffIdx;
534 Если (DiffLeaves(Leaf, A, B, DiffIdx))
536   Вызывает Out.Emplace(Leaf.Pack(), NoId, NoId, DiffIdx)
537   Возвращает true
539 Возвращает false
```

<a id="sym-304483"></a>

## PlainProps::DiffRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 542 · function

```
bool PlainProps::DiffRange(ESizeType NumType,FRangeView A,FRangeView B,FReadDiffPath & Out)
```

AST · строки 542–561

```
544 Объявляет — bool bDiff = A.GetItemType() != B.GetItemType();
545 Если (!bDiff)
547   Выбор ветви — switch (A.GetItemType().GetKind())
549     Ветка EMemberKind::Leaf
550       Записывает в bDiff значение DiffLeaves(A.GetItemType().AsLeaf(), A.AsLeaves(), B.AsLeaves(), Out)
551       Выходит из ближайшего цикла или switch — break;
552     Ветка EMemberKind::Struct
553       Записывает в bDiff значение DiffStructs(A.GetItemType().AsStruct(), A.AsStructs(), B.AsStructs(), Out)
554       Выходит из ближайшего цикла или switch — break;
555     Ветка EMemberKind::Range
556       Записывает в bDiff значение DiffRanges(A.GetItemType().AsRange().MaxSize, A.AsRanges(), B.AsRanges(), Out)
557       Выходит из ближайшего цикла или switch — break;
560 Возвращает bDiff
```

<a id="sym-304484"></a>

## PlainProps::DiffMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 563 · function

```
bool PlainProps::DiffMembers(FStructView A,FStructView B,FReadDiffPath & Out)
```

AST · строки 563–607

```
565 Объявляет — FMemberReader ItA(A);
566 Объявляет — FMemberReader ItB(B);
568 Цикл — for (; ItA.HasMore() && ItB.HasMore(); )
570   Объявляет — FOptionalMemberId NameA = ItA.PeekName();
571   Объявляет — FOptionalMemberId NameB = ItB.PeekName();
572   Объявляет — FMemberType TypeA = ItA.PeekType();
573   Объявляет — FMemberType TypeB = ItB.PeekType();
574   Объявляет — bool bDiff = TypeA != TypeB || NameA != NameB;
575   Если (!bDiff)
577     Выбор ветви — switch (TypeA.GetKind())
579       Ветка EMemberKind::Leaf
580         Записывает в bDiff значение DiffLeaf(ItA.GrabLeaf(), ItB.GrabLeaf())
581         Выходит из ближайшего цикла или switch — break;
582       Ветка EMemberKind::Struct
583         Записывает в bDiff значение DiffMembers(ItA.GrabStruct(), ItB.GrabStruct(), Out)
584         Выходит из ближайшего цикла или switch — break;
585       Ветка EMemberKind::Range
586         Записывает в bDiff значение DiffRange(TypeA.AsRange().MaxSize, ItA.GrabRange(), ItB.GrabRange(), Out)
587         Выходит из ближайшего цикла или switch — break;
590   Если (bDiff)
592     Вызывает Out.Emplace(TypeA, A.Schema.Id, NameA)
593     Возвращает true
596 Если (ItA.HasMore())
598   Вызывает Out.Emplace(ItA.PeekType(), A.Schema.Id, ItA.PeekName())
599   Возвращает true
601 Если (ItB.HasMore())
603   Вызывает Out.Emplace(ItB.PeekType(), A.Schema.Id, ItB.PeekName())
604   Возвращает true
606 Возвращает false
```

<a id="sym-304485"></a>

## PlainProps::DiffStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 609 · function

```
bool PlainProps::DiffStruct(FStructView A,FStructView B,FReadDiffPath & Out)
```

Возвращает результат DiffMembers с аргументами A, B, Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает DiffMembers(A, B, Out)
```

<a id="sym-304486"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 614 · function

```
bool PlainProps::operator ==(const FDiffPath & A,const FDiffPath & B)
```

AST · строки 614–632

```
616 Если (A.Num() != B.Num())
618   Возвращает false
620 Иначе
622   Цикл — for (int32 N = 0; N < A.Num(); ++N)
624     Если (A[N].Name != B[N].Name)
626       Возвращает false
631 Возвращает true
```

<a id="sym-304487"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Private/PlainPropsDiff.cpp, строка 634 · function

```
uint32 PlainProps::GetTypeHash(const FDiffPath & Path)
```

AST · строки 634–645

```
636 Объявляет — uint32 Hash = 0;
638 Перебор — for (const FDiffNode& Node : Path)
640   Объявляет — uint32 NameHash = GetTypeHash(Node.Name);
641   Записывает в Hash значение HashCombineFast(Hash, NameHash)
644 Возвращает Hash
```

<a id="sym-304488"></a>

## PlainProps::FNestedScopeIndexer::Index

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 9 · function

```
FNestedScopeId PlainProps::FNestedScopeIndexer::Index(FNestedScope Scope)
```

AST · строки 9–18

```
11 Объявляет — uint32 Hash = GetTypeHash(Scope);
12 Объявляет — FSetElementId Idx = Scopes.FindIdByHash(Hash, Scope);
13 Если (Idx == FSetElementId())
15   Записывает в Idx значение Scopes.AddByHash(Hash, Scope)
17 Возвращает { static_cast<uint32>(Idx.AsInteger()) }
```

<a id="sym-304489"></a>

## PlainProps::FNestedScopeIndexer::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 20 · function

```
FNestedScope PlainProps::FNestedScopeIndexer::Resolve(FNestedScopeId Id) const
```

AST · строки 20–23

```
22 Возвращает Scopes[FSetElementId::FromInteger(Id.Idx)]
```

<a id="sym-304490"></a>

## PlainProps::FParametricTypeView::FParametricTypeView

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 27 · function

```
PlainProps::FParametricTypeView::FParametricTypeView(FConcreteTypenameId InName,TConstArrayView<FType> Params)
```

AST · строки 27–29

```
28 Инициализирует — : FParametricTypeView(InName, IntCastChecked<uint8>(Params.Num()), Params.GetData())
29 Пустое тело функции.
```

<a id="sym-304491"></a>

## PlainProps::ParametricTypeHash::Calculate

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 34 · function

```
uint32 PlainProps::ParametricTypeHash::Calculate(FOptionalConcreteTypenameId Name,TConstArrayView<FType> Parameters)
```

AST · строки 34–38

```
36 Объявляет — uint64 ParametersHash = FXxHash64::HashBuffer(Parameters.GetData(), sizeof(FType) * Parameters.Num()).Hash;
37 Возвращает HashCombineFast(GetTypeHash(Name), static_cast<uint32>(ParametersHash))
```

<a id="sym-304492"></a>

## PlainProps::ParametricTypeHash::Rehash

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 43 · function

```
uint32 * PlainProps::ParametricTypeHash::Rehash(uint32 NumSlots,TConstArrayView<FParametricType> Types,TConstArrayView<FType> Parameters)
```

AST · строки 43–63

```
45 Объявляет — uint32* Slots = (uint32*)FMemory::Malloc(NumSlots * sizeof(uint32));
46 Вызывает FMemory::Memset(Slots, FreeSlotByte, NumSlots * sizeof(uint32))
48 Объявляет — const uint32 SlotMask = NumSlots - 1;
49 Объявляет — uint32 TypeIdx = 0;
50 Перебор — for (FParametricType Type : Types)
52   Объявляет — uint32 Hash = Calculate(Type.Name, Parameters.Slice(Type.Parameters.Idx, Type.Parameters.NumParameters));
53   Объявляет — uint32 SlotIdx = Hash & SlotMask;
54   Цикл с условием — while (Slots[SlotIdx] != FreeSlot)
56     Записывает в SlotIdx значение (SlotIdx + 1) & SlotMask
58   Записывает в Slots[SlotIdx] значение TypeIdx
59   Операция — ++TypeIdx
62 Возвращает Slots
```

<a id="sym-304493"></a>

## PlainProps::FParametricTypeIndexer::~FParametricTypeIndexer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 67 · function

```
PlainProps::FParametricTypeIndexer::~FParametricTypeIndexer()
```

Передаёт управление FMemory::Free с аргументами Slots. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает FMemory::Free(Slots)
```

<a id="sym-304494"></a>

## PlainProps::FParametricTypeIndexer::Index

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 72 · function

```
FParametricTypeId PlainProps::FParametricTypeIndexer::Index(FParametricTypeView View)
```

AST · строки 72–116

```
74 Объявляет — using namespace ParametricTypeHash;
76 Вызывает checkSlow(View.NumParameters)
78 Объявляет — static constexpr uint32 MinSlack = 4;
79 Объявляет — uint32 WantedSlots = FMath::RoundUpToPowerOfTwo((Types.Num() + MinSlack) * /* 90% load factor */ 10 / 9);
80 Если (WantedSlots > NumSlots)
82   Вызывает FMemory::Free(Slots)
83   Записывает в Slots значение Rehash(WantedSlots, Types, Parameters)
84   Записывает в NumSlots значение WantedSlots
87 Объявляет — const uint32 Hash = Calculate(View.Name, MakeArrayView(View.Parameters, View.NumParameters));
88 Объявляет — uint32 SlotIdx = Hash & (NumSlots - 1);
90 Перебор — for (TArrayView<uint32> SlotsPart : { MakeArrayView(Slots + SlotIdx, NumSlots - SlotIdx), MakeArrayView(Slots, SlotIdx) } )
92   Перебор — for (uint32& Slot : SlotsPart)
94     Если (Slot == FreeSlot)
96       Записывает в Slot значение Types.Num()
97       Объявляет — FParameterIndexRange ParameterIndices(View.NumParameters, Parameters.Num());
98       Вызывает Types.Add({View.Name, ParameterIndices})
99       Вызывает Parameters.Append(View.Parameters, View.NumParameters)
101       Возвращает FParametricTypeId(View.NumParameters, Slot)
104     Объявляет — FParametricType Existing = Types[Slot];
105     Если (View.Name == Existing.Name && View.NumParameters == Existing.Parameters.NumParameters && !FMemory::Memcmp(View.Parameters, &Parameters[Existing.Parameters.Idx], View.NumParameters * sizeof(FType)))
109       Возвращает FParametricTypeId(View.NumParameters, Slot)
114 Вызывает checkf(false, TEXT("No free slots despite MinSlack and load factor"))
115 Возвращает FParametricTypeId(0,0)
```

<a id="sym-304495"></a>

## PlainProps::FParametricTypeIndexer::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 118 · function

```
FParametricTypeView PlainProps::FParametricTypeIndexer::Resolve(FParametricTypeId Id) const
```

AST · строки 118–123

```
120 Объявляет — FParametricType Type = Types[Id.Idx];
121 Вызывает check(Id.NumParameters == Type.Parameters.NumParameters)
122 Возвращает { Type.Name, static_cast<uint8>(Id.NumParameters), &Parameters[Type.Parameters.Idx] }
```

<a id="sym-304496"></a>

## PlainProps::FIdIndexerBase::NestFlatScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 127 · function

```
FScopeId PlainProps::FIdIndexerBase::NestFlatScope(FScopeId Outer,FFlatScopeId Inner)
```

AST · строки 127–131

```
129 Вызывает check(Outer)
130 Возвращает FScopeId(NestedScopes.Index(Outer, Inner))
```

<a id="sym-304497"></a>

## PlainProps::FIdIndexerBase::NestReversedScopes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 133 · function

```
FScopeId PlainProps::FIdIndexerBase::NestReversedScopes(TConstArrayView<FFlatScopeId> Inners)
```

AST · строки 133–142

```
135 Объявляет — FScopeId Out = NoId;
136 Перебор — for (FFlatScopeId Inner : ReverseIterate(Inners))
138   Записывает в Out значение Out ? NestFlatScope(Out, Inner) : FScopeId(Inner)
141 Возвращает Out
```

<a id="sym-304498"></a>

## PlainProps::FIdIndexerBase::MakeParametricTypeId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 144 · function

```
FParametricTypeId PlainProps::FIdIndexerBase::MakeParametricTypeId(FOptionalConcreteTypenameId Name,TConstArrayView<FType> Params)
```

AST · строки 144–147

```
146 Возвращает ParametricTypes.Index({Name, IntCastChecked<uint8>(Params.Num()), Params.GetData()})
```

<a id="sym-304499"></a>

## PlainProps::FIdIndexerBase::MakeParametricType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 149 · function

```
FType PlainProps::FIdIndexerBase::MakeParametricType(FType Type,TConstArrayView<FType> Params)
```

AST · строки 149–152

```
151 Возвращает {Type.Scope, FTypenameId(MakeParametricTypeId(Type.Name.AsConcrete(), Params))}
```

<a id="sym-304500"></a>

## PlainProps::FIdIndexerBase::MakeAnonymousParametricType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 154 · function

```
FType PlainProps::FIdIndexerBase::MakeAnonymousParametricType(TConstArrayView<FType> Params)
```

AST · строки 154–157

```
156 Возвращает { NoId, FTypenameId(MakeParametricTypeId(NoId, Params)) }
```

<a id="sym-304501"></a>

## PlainProps::FIdIndexerBase::IndexEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 159 · function

```
FEnumId PlainProps::FIdIndexerBase::IndexEnum(FType Type)
```

AST · строки 159–162

```
161 Возвращает { IntCastChecked<uint32>(Enums.Add(Type).AsInteger()) }
```

<a id="sym-304502"></a>

## PlainProps::FIdIndexerBase::IndexStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 164 · function

```
FStructId PlainProps::FIdIndexerBase::IndexStruct(FType Type)
```

AST · строки 164–167

```
166 Возвращает { IntCastChecked<uint32>(Structs.Add(Type).AsInteger()) }
```

<a id="sym-304503"></a>

## PlainProps::FIdIndexerBase::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 169 · function

```
FType PlainProps::FIdIndexerBase::Resolve(FEnumId Id) const
```

AST · строки 169–173

```
171 Вызывает check(Id.Idx < uint32(Enums.Num()))
172 Возвращает Enums.Get(FSetElementId::FromInteger(Id.Idx))
```

<a id="sym-304504"></a>

## PlainProps::FIdIndexerBase::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsIndex.cpp, строка 175 · function

```
FType PlainProps::FIdIndexerBase::Resolve(FStructId Id) const
```

AST · строки 175–179

```
177 Вызывает check(Id.Idx < uint32(Structs.Num()))
178 Возвращает Structs.Get(FSetElementId::FromInteger(Id.Idx))
```

<a id="sym-304505"></a>

## PlainProps::FMemberBinderBase::FMemberBinderBase

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 13 · function

```
PlainProps::FMemberBinderBase::FMemberBinderBase(FSchemaBinding & InSchema)
```

AST · строки 13–19

```
14 Инициализирует — : Schema(InSchema) , MemberIt(Schema.Members) , RangeTypeIt(const_cast<FMemberBindType*>(Schema.GetInnerRangeTypes())) , OffsetIt(const_cast<uint32*>(Schema.GetOffsets())) , RangeBindingIt(const_cast<FRangeBinding*>(Schema.GetRangeBindings()))
19 Пустое тело функции.
```

<a id="sym-304506"></a>

## PlainProps::FMemberBinderBase::~FMemberBinderBase

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 21 · function

```
PlainProps::FMemberBinderBase::~FMemberBinderBase()
```

AST · строки 21–27

```
23 Вызывает check(MemberIt == Schema.GetInnerRangeTypes())
24 Вызывает check(Align(RangeTypeIt, alignof(uint32)) == (const void*)Schema.GetOffsets())
25 Вызывает check(OffsetIt == (const void*)Schema.GetInnerIds())
26 Вызывает check(Schema.NumInnerRanges == RangeBindingIt - Schema.GetRangeBindings())
```

<a id="sym-304507"></a>

## PlainProps::FMemberBinderBase::AddMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 29 · function

```
void PlainProps::FMemberBinderBase::AddMember(FMemberBindType Type,uint32 Offset)
```

AST · строки 29–33

```
31 Записывает в *MemberIt++ значение Type
32 Записывает в *OffsetIt++ значение Offset
```

<a id="sym-304508"></a>

## PlainProps::FMemberBinderBase::AddRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 35 · function

```
void PlainProps::FMemberBinderBase::AddRange(TConstArrayView<FRangeBinding> Ranges,FMemberBindType InnermostType,uint32 Offset)
```

AST · строки 35–48

```
37 Вызывает checkSlow(!Ranges.IsEmpty())
38 Вызывает AddMember(FMemberBindType(Ranges[0].GetSizeType()), Offset)
40 Перебор — for (FRangeBinding Range : Ranges.RightChop(1))
42   Записывает в *RangeTypeIt++ значение FMemberBindType(Range.GetSizeType())
44 Записывает в *RangeTypeIt++ значение InnermostType
46 Вызывает FMemory::Memcpy(RangeBindingIt, Ranges.GetData(), Ranges.Num() * Ranges.GetTypeSize())
47 Обновляет RangeBindingIt операцией += с Ranges.Num()
```

<a id="sym-304509"></a>

## PlainProps::ToMemberType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 60 · function

```
FMemberType PlainProps::ToMemberType(FMemberBindType In)
```

AST · строки 60–68

```
62 Выбор ветви — switch (In.GetKind())
64   Ветка EMemberKind::Leaf
64     Возвращает FMemberType(ToLeafType(In.AsLeaf()))
65   Ветка EMemberKind::Range
65     Возвращает FMemberType(In.AsRange())
66   Ветка default
66     Возвращает FMemberType(In.AsStruct())
```

<a id="sym-304510"></a>

## PlainProps::FInnerIds::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 77 · function

```
FInnerId PlainProps::FInnerIds::operator [](FSchemaId Schema) const
```

Возвращает результат индексирования Ids значением Schema.Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Ids.

AST · строки 77–77

```
77 Возвращает Ids[Schema.Idx]
```

<a id="sym-304511"></a>

## PlainProps::FInnerIds::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 78 · function

```
FEnumId PlainProps::FInnerIds::operator [](FEnumSchemaId Schema) const
```

AST · строки 78–78

```
78 Возвращает Ids[Schema.Idx].AsEnum()
```

<a id="sym-304512"></a>

## PlainProps::FInnerIds::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 79 · function

```
FDeclId PlainProps::FInnerIds::operator [](FStructSchemaId Schema) const
```

AST · строки 79–79

```
79 Возвращает Ids[Schema.Idx].AsStructDeclId()
```

<a id="sym-304513"></a>

## PlainProps::FInnerIds::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 80 · function

```
FOptionalInnerId PlainProps::FInnerIds::operator [](FOptionalSchemaId Schema) const
```

AST · строки 80–80

```
80 Возвращает Schema ? ToOptional((*this)[Schema.Get()]) : NoId
```

<a id="sym-304514"></a>

## PlainProps::FInnerIds::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 81 · function

```
FOptionalEnumId PlainProps::FInnerIds::operator [](FOptionalEnumSchemaId Schema) const
```

AST · строки 81–81

```
81 Возвращает Schema ? ToOptional((*this)[Schema.Get()]) : NoId
```

<a id="sym-304515"></a>

## PlainProps::FInnerIds::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 82 · function

```
FOptionalDeclId PlainProps::FInnerIds::operator [](FOptionalStructSchemaId Schema) const
```

AST · строки 82–82

```
82 Возвращает Schema ? ToOptional((*this)[Schema.Get()]) : NoId
```

<a id="sym-304516"></a>

## PlainProps::FInnerIds::Num

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 84 · function

```
int32 PlainProps::FInnerIds::Num() const
```

Возвращает результат Ids.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает Ids.Num()
```

<a id="sym-304517"></a>

## PlainProps::FInnerIds::GetDeclIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 85 · function

```
TConstArrayView<FDeclId> PlainProps::FInnerIds::GetDeclIds(uint32 NumStructs) const
```

AST · строки 85–85

```
85 Возвращает MakeArrayView(reinterpret_cast<const FDeclId*>(Ids.GetData()), NumStructs)
```

<a id="sym-304518"></a>

## PlainProps::FInnerIds::GetStructIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 86 · function

```
TConstArrayView<FStructId> PlainProps::FInnerIds::GetStructIds(uint32 NumStructs) const
```

AST · строки 86–86

```
86 Возвращает MakeArrayView(reinterpret_cast<const FStructId*>(Ids.GetData()), NumStructs)
```

<a id="sym-304519"></a>

## PlainProps::FInnerIds::GetEnumIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBind.h, строка 87 · function

```
TConstArrayView<FEnumId> PlainProps::FInnerIds::GetEnumIds(uint32 NumEnums) const
```

AST · строки 87–87

```
87 Возвращает MakeArrayView(reinterpret_cast<const FEnumId*>(Ids.GetData() + Ids.Num() - NumEnums), NumEnums)
```

<a id="sym-304520"></a>

## PlainProps::FBuiltStruct::~FBuiltStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 14 · prototype

```
PlainProps::FBuiltStruct::~FBuiltStruct()
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-304521"></a>

## PlainProps::FBuiltRange::~FBuiltRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 22 · prototype

```
PlainProps::FBuiltRange::~FBuiltRange()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-304522"></a>

## PlainProps::FBuiltRange::Create

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 24 · prototype

```
FBuiltRange * PlainProps::FBuiltRange::Create(FScratchAllocator & Scratch,uint64 NumItems,SIZE_T ItemSize)
```

[Разбор связанной реализации](symbols-0305.md#sym-304375)

<a id="sym-304523"></a>

## PlainProps::FBuiltRange::Create

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 25 · prototype

```
FBuiltRange * PlainProps::FBuiltRange::Create(FScratchAllocator & Scratch,uint64 NumItems,SIZE_T ItemSize,const void * Items)
```

[Разбор связанной реализации](symbols-0305.md#sym-304376)

<a id="sym-304524"></a>

## PlainProps::FBuiltRange::CreateIf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 26 · function

```
FBuiltRange * PlainProps::FBuiltRange::CreateIf(FScratchAllocator & Scratch,uint64 NumItems,SIZE_T ItemSize,const void * Items)
```

AST · строки 26–26

```
26 Возвращает NumItems ? Create(Scratch, NumItems, ItemSize, Items) : nullptr
```

<a id="sym-304525"></a>

## PlainProps::FBuiltRange::AsRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 31 · function

```
TConstArrayView64<const FBuiltRange * > PlainProps::FBuiltRange::AsRanges() const
```

AST · строки 31–31

```
31 Возвращает { reinterpret_cast<FBuiltRange const* const*>(Data), static_cast<int64>(Num) }
```

<a id="sym-304526"></a>

## PlainProps::FBuiltRange::AsStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalBuild.h, строка 32 · function

```
TConstArrayView64<const FBuiltStruct * > PlainProps::FBuiltRange::AsStructs() const
```

AST · строки 32–32

```
32 Возвращает { reinterpret_cast<FBuiltStruct const* const*>(Data), static_cast<int64>(Num) }
```

<a id="sym-304527"></a>

## PlainProps::At

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 12 · function

```
const uint8 * PlainProps::At(const void * Ptr,SIZE_T Offset)
```

AST · строки 12–15

```
14 Возвращает static_cast<const uint8*>(Ptr) + Offset
```

<a id="sym-304528"></a>

## PlainProps::DiffItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 19 · function

```
bool PlainProps::DiffItems(RangeTypeA && A,RangeTypeB && B,uint64 & OutIdx)
```

AST · строки 19–38

```
21 Объявляет — uint64 NumA = IntCastChecked<uint64>(GetNum(A));
22 Объявляет — uint64 NumB = IntCastChecked<uint64>(GetNum(B));
23 Записывает в OutIdx значение 0
24 Объявляет — auto BIt = std::begin(B);
25 Перебор — for (auto bA : A)
27   Если (OutIdx >= NumB)
29     Выходит из ближайшего цикла или switch — break;
31   Если (bA != *BIt++)
33     Возвращает true
35   Операция — ++OutIdx
37 Возвращает NumA != NumB
```

<a id="sym-304529"></a>

## PlainProps::DiffLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 40 · function

```
int64 PlainProps::DiffLeaf(const uint8 * A,const uint8 * B,FUnpackedLeafBindType Leaf)
```

AST · строки 40–72

```
42 Объявляет — bool bBitfield = Leaf.Type == ELeafBindType::BitfieldBool;
43 Объявляет — bool bFloat = Leaf.Type == ELeafBindType::Float;
44 Если (bBitfield | bFloat)
46   Если (bBitfield)
48     Возвращает ((*A ^ *B) >> Leaf.BitfieldIdx) & 1
51   Выбор ветви — switch (Leaf.Width)
53     Ветка ELeafWidth::B32
53       Возвращает !::UE::PreciseFPEqual(reinterpret_cast<const float&>(*A), reinterpret_cast<const float&>(*B))
54     Ветка ELeafWidth::B64
54       Возвращает !::UE::PreciseFPEqual(reinterpret_cast<const double&>(*A), reinterpret_cast<const double&>(*B))
55     Ветка default
55       Выходит из ближайшего цикла или switch — break;
59 Иначе
61   Выбор ветви — switch (Leaf.Width)
63     Ветка ELeafWidth::B8
63       Возвращает FMemory::Memcmp(A, B, 1)
64     Ветка ELeafWidth::B16
64       Возвращает FMemory::Memcmp(A, B, 2)
65     Ветка ELeafWidth::B32
65       Возвращает FMemory::Memcmp(A, B, 4)
66     Ветка ELeafWidth::B64
66       Возвращает FMemory::Memcmp(A, B, 8)
70 Вызывает unimplemented()
71 Возвращает 0
```

<a id="sym-304530"></a>

## PlainProps::GetItemWidth

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 74 · function

```
ELeafWidth PlainProps::GetItemWidth(FLeafBindType Leaf)
```

AST · строки 74–78

```
76 Вызывает checkf(Leaf.Bind.Type != ELeafBindType::BitfieldBool, TEXT("Range of bitfields is illegal"))
77 Возвращает Leaf.Basic.Width
```

<a id="sym-304531"></a>

## PlainProps::FItemRangeReader::FItemRangeReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 85 · function

```
PlainProps::FItemRangeReader::FItemRangeReader(const void * Range,const IItemRangeBinding & Binding)
```

AST · строки 85–89

```
86 Инициализирует — : Ctx{{Range}}
88 Вызывает ReadItems(Binding)
```

<a id="sym-304532"></a>

## PlainProps::FItemRangeReader::ReadItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 95 · function

```
void PlainProps::FItemRangeReader::ReadItems(const IItemRangeBinding & Binding)
```

AST · строки 95–100

```
97 Вызывает Binding.ReadItems(Ctx)
98 Записывает в SliceIt значение static_cast<const uint8*>(Ctx.Items.Slice.Data)
99 Записывает в SliceNum значение Ctx.Items.Slice.Num
```

<a id="sym-304533"></a>

## PlainProps::FItemRangeReader::RefillItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 102 · function

```
void PlainProps::FItemRangeReader::RefillItems(const IItemRangeBinding & Binding)
```

AST · строки 102–109

```
104 Если (SliceNum == 0)
106   Вызывает ReadItems(Binding)
107   Вызывает check(SliceNum > 0)
```

<a id="sym-304534"></a>

## PlainProps::FItemRangeReader::GrabItems

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 111 · function

```
const uint8 * PlainProps::FItemRangeReader::GrabItems(uint64 Num,uint32 Stride)
```

AST · строки 111–117

```
113 Объявляет — const uint8* Out = SliceIt;
114 Обновляет SliceIt операцией += с Num * Stride
115 Обновляет SliceNum операцией -= с Num
116 Возвращает Out
```

<a id="sym-304535"></a>

## PlainProps::DiffItemSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 121 · function

```
bool PlainProps::DiffItemSlice(const uint8 * A,const uint8 * B,uint64 Num,uint32 Stride,ContextType &,SIZE_T LeafSize)
```

AST · строки 121–124

```
123 Возвращает !!FMemory::Memcmp(A, B, Num * Stride)
```

<a id="sym-304536"></a>

## PlainProps::DiffItemSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 127 · function

```
bool PlainProps::DiffItemSlice(const uint8 * A,const uint8 * B,uint64 Num,uint32 Stride,ContextType & Ctx,ItemType && Member)
```

AST · строки 127–139

```
129 Цикл — for (const uint8* EndA = A + Num * Stride; A != EndA; A += Stride, B += Stride)
131   Если (DiffItem(A, B, Ctx, Member))
134     Возвращает true
138 Возвращает false
```

<a id="sym-304537"></a>

## PlainProps::DiffItemRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalDiff.h, строка 142 · function

```
bool PlainProps::DiffItemRange(const void * RangeA,const void * RangeB,const IItemRangeBinding & Binding,ContextType & OuterCtx,T && ItemSchema)
```

AST · строки 142–177

```
144 Объявляет — FItemRangeReader A(RangeA, Binding);
145 Объявляет — FItemRangeReader B(RangeB, Binding);
146 Если (A.Ctx.Items.NumTotal != B.Ctx.Items.NumTotal)
148   Возвращает true
151 Если (const uint64 NumTotal = A.Ctx.Items.NumTotal)
153   Вызывает check(A.Ctx.Items.Stride == B.Ctx.Items.Stride)
154   Объявляет — const uint32 Stride = A.Ctx.Items.Stride;
155   Цикл с условием — while (true)
157     Объявляет — uint64 Num = FMath::Min(A.SliceNum, B.SliceNum);
158     Если (DiffItemSlice(A.GrabItems(Num, Stride), B.GrabItems(Num, Stride), Num, Stride, OuterCtx, ItemSchema))
160       Возвращает true
162     Иначе
162       Если (A.Ctx.Request.NumRead + Num >= NumTotal)
164         Вызывает check(A.Ctx.Request.NumRead + Num == NumTotal)
165         Вызывает check(B.Ctx.Request.NumRead + Num == NumTotal)
166         Возвращает false
169     Обновляет A.Ctx.Request.NumRead операцией += с Num
170     Обновляет B.Ctx.Request.NumRead операцией += с Num
171     Вызывает A.RefillItems(Binding)
172     Вызывает B.RefillItems(Binding)
176 Возвращает false
```

<a id="sym-304538"></a>

## PlainProps::FSchemaBatch::GetSchemaOffsets

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 21 · function

```
TConstArrayView<uint32> PlainProps::FSchemaBatch::GetSchemaOffsets() const
```

Возвращает результат MakeArrayView с аргументами SchemaOffsets, NumSchemas. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeArrayView(SchemaOffsets, NumSchemas)
```

<a id="sym-304539"></a>

## PlainProps::FSchemaBatch::GetNestedScopes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 26 · function

```
TConstArrayView<FNestedScope> PlainProps::FSchemaBatch::GetNestedScopes() const
```

AST · строки 26–29

```
28 Возвращает MakeArrayView(reinterpret_cast<const FNestedScope*>(uintptr_t(this) + NestedScopesOffset), NumNestedScopes)
```

<a id="sym-304540"></a>

## PlainProps::FSchemaBatch::GetParametricTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 31 · function

```
TConstArrayView<FParametricType> PlainProps::FSchemaBatch::GetParametricTypes() const
```

AST · строки 31–34

```
33 Возвращает MakeArrayView(reinterpret_cast<const FParametricType*>(GetNestedScopes().end()), NumParametricTypes)
```

<a id="sym-304541"></a>

## PlainProps::FSchemaBatch::GetFirstParameter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 36 · function

```
const FType * PlainProps::FSchemaBatch::GetFirstParameter() const
```

AST · строки 36–39

```
38 Возвращает reinterpret_cast<const FType*>(GetParametricTypes().end())
```

<a id="sym-304542"></a>

## PlainProps::FSchemaBatch::ValidateBounds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 41 · prototype

```
void PlainProps::FSchemaBatch::ValidateBounds(uint64 NumBytes) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305256)

<a id="sym-304543"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 45 · prototype

```
static_assert (==0,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FSchemaBatch,NumNestedScopes)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304544"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 46 · prototype

```
static_assert (==4,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FSchemaBatch,NestedScopesOffset)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304545"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 47 · prototype

```
static_assert (==8,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FSchemaBatch,NumParametricTypes)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304546"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 48 · prototype

```
static_assert (==12,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FSchemaBatch,NumSchemas)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304547"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 49 · prototype

```
static_assert (==16,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FSchemaBatch,NumStructSchemas)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304548"></a>

## PlainProps::UsesSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 61 · function

```
bool PlainProps::UsesSuper(ESuper Inheritance)
```

AST · строки 61–61

```
61 Возвращает Inheritance == ESuper::Used || Inheritance == ESuper::Reused
```

<a id="sym-304549"></a>

## PlainProps::SkipDeclaredSuperSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 62 · function

```
bool PlainProps::SkipDeclaredSuperSchema(ESuper Inheritance)
```

AST · строки 62–62

```
62 Возвращает Inheritance == ESuper::Unused || Inheritance == ESuper::Used
```

<a id="sym-304550"></a>

## PlainProps::FStructSchema::NumNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 75 · function

```
uint32 PlainProps::FStructSchema::NumNames() const
```

AST · строки 75–75

```
75 Вызывает checkSlow(NumMembers > 0 || !UsesSuper(Inheritance))
75 Возвращает NumMembers - UsesSuper(Inheritance)
```

<a id="sym-304551"></a>

## PlainProps::FStructSchema::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 76 · function

```
TConstArrayView<FMemberType> PlainProps::FStructSchema::GetMemberTypes() const
```

AST · строки 76–76

```
76 Возвращает MakeArrayView(GetMemberTypes(Footer), NumMembers)
```

<a id="sym-304552"></a>

## PlainProps::FStructSchema::GetRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 77 · function

```
TConstArrayView<FMemberType> PlainProps::FStructSchema::GetRangeTypes() const
```

AST · строки 77–77

```
77 Возвращает MakeArrayView(GetRangeTypes(Footer, NumMembers), NumRangeTypes)
```

<a id="sym-304553"></a>

## PlainProps::FStructSchema::GetMemberNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 78 · function

```
TConstArrayView<FMemberId> PlainProps::FStructSchema::GetMemberNames() const
```

AST · строки 78–78

```
78 Возвращает MakeArrayView(GetMemberNames(Footer, NumMembers, NumRangeTypes), NumNames())
```

<a id="sym-304554"></a>

## PlainProps::FStructSchema::EditMemberNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 79 · function

```
TArrayView<FMemberId> PlainProps::FStructSchema::EditMemberNames()
```

AST · строки 79–79

```
79 Возвращает MakeArrayView(const_cast<FMemberId*>(GetMemberNames(Footer, NumMembers, NumRangeTypes)), NumNames())
```

<a id="sym-304555"></a>

## PlainProps::FStructSchema::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 80 · function

```
const FSchemaId * PlainProps::FStructSchema::GetInnerSchemas() const
```

AST · строки 80–80

```
80 Возвращает GetInnerSchemas(Footer, NumMembers, NumRangeTypes, NumNames())
```

<a id="sym-304556"></a>

## PlainProps::FStructSchema::GetSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 81 · function

```
FOptionalStructSchemaId PlainProps::FStructSchema::GetSuper() const
```

AST · строки 81–81

```
81 Возвращает Inheritance != ESuper::No ? ToOptional(static_cast<FStructSchemaId>(*GetInnerSchemas())) : NoId
```

<a id="sym-304557"></a>

## PlainProps::FStructSchema::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 83 · function

```
const FMemberType * PlainProps::FStructSchema::GetMemberTypes(const FMemberType * Footer)
```

AST · строки 83–86

```
85 Возвращает Footer
```

<a id="sym-304558"></a>

## PlainProps::FStructSchema::GetRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 88 · function

```
const FMemberType * PlainProps::FStructSchema::GetRangeTypes(const FMemberType * Footer,uint32 NumMembers)
```

AST · строки 88–91

```
90 Возвращает Footer + NumMembers
```

<a id="sym-304559"></a>

## PlainProps::FStructSchema::GetMemberNames

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 93 · function

```
const FMemberId * PlainProps::FStructSchema::GetMemberNames(const FMemberType * Footer,uint32 NumMembers,uint32 NumRangeTypes)
```

AST · строки 93–96

```
95 Возвращает AlignPtr<FMemberId>(Footer + NumMembers + NumRangeTypes)
```

<a id="sym-304560"></a>

## PlainProps::FStructSchema::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 98 · function

```
const FSchemaId * PlainProps::FStructSchema::GetInnerSchemas(const FMemberType * Footer,uint32 NumMembers,uint32 NumRangeTypes,uint32 NumNames)
```

AST · строки 98–101

```
100 Возвращает AlignPtr<FSchemaId>(GetMemberNames(Footer, NumMembers, NumRangeTypes) + NumNames)
```

<a id="sym-304561"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 105 · prototype

```
static_assert (==0,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FStructSchema,Type)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304562"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 106 · prototype

```
static_assert (==0,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FType,Scope)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304563"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 107 · prototype

```
static_assert (==4,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FType,Name)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304564"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 108 · prototype

```
static_assert (==8,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FStructSchema,Version)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304565"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 109 · prototype

```
static_assert (==10,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FStructSchema,NumMembers)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304566"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 110 · prototype

```
static_assert (==12,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FStructSchema,NumRangeTypes)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304567"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 111 · prototype

```
static_assert (==14,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FStructSchema,NumInnerSchemas)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304568"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 112 · prototype

```
static_assert (==17,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FStructSchema,Footer)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304569"></a>

## PlainProps::CalculateSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 114 · function

```
uint32 PlainProps::CalculateSize(const FStructSchema & In)
```

AST · строки 114–121

```
116 Операция — static_assert(alignof(FMemberType) == 1);
117 Объявляет — uint32 Out = offsetof(FStructSchema, Footer) + sizeof(FMemberType) * (uint32(In.NumMembers) + In.NumRangeTypes);
118 Записывает в Out значение Align(Out + In.NumNames() * sizeof(FMemberId), sizeof(FMemberId))
119 Записывает в Out значение Align(Out + (In.NumInnerSchemas) * sizeof(FSchemaId), sizeof(FSchemaId))
120 Возвращает Out
```

<a id="sym-304570"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 136 · prototype

```
static_assert (==0,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FEnumSchema,Type)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304571"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 137 · prototype

```
static_assert (==9,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FEnumSchema,Width)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304572"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 138 · prototype

```
static_assert (==10,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FEnumSchema,Num)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304573"></a>

## PlainProps::offsetof

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 139 · prototype

```
static_assert (==12,"Add binary format versioning and read old format in AllocateReadSchemas") PlainProps::offsetof(FEnumSchema,Footer)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-304574"></a>

## PlainProps::CalculateSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 141 · function

```
uint32 PlainProps::CalculateSize(const FEnumSchema & In)
```

AST · строки 141–144

```
143 Возвращает Align(offsetof(FEnumSchema, Footer) + In.Num * sizeof(In.Footer[0]) + In.ExplicitConstants * In.Num * SizeOf(In.Width), alignof(FEnumSchema))
```

<a id="sym-304575"></a>

## PlainProps::GetConstants

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 147 · function

```
TConstArrayView<T> PlainProps::GetConstants(const FEnumSchema & In)
```

AST · строки 147–151

```
149 Вызывает check(In.Width == ReflectLeaf<T>.Width)
150 Возвращает MakeConstArrayView<T>(reinterpret_cast<const T*>(In.Footer + In.Num), In.ExplicitConstants ? In.Num : 0)
```

<a id="sym-304576"></a>

## PlainProps::IsEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 154 · function

```
bool PlainProps::IsEnum(FMemberType Type)
```

AST · строки 154–157

```
156 Возвращает Type.GetKind() == EMemberKind::Leaf && ELeafType::Enum == Type.AsLeaf().Type
```

<a id="sym-304577"></a>

## PlainProps::IsStructOrEnum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 159 · function

```
bool PlainProps::IsStructOrEnum(FMemberType Type)
```

AST · строки 159–162

```
161 Возвращает Type.IsStruct() || IsEnum(Type)
```

<a id="sym-304578"></a>

## PlainProps::IsSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 164 · function

```
bool PlainProps::IsSuper(FMemberType Type)
```

AST · строки 164–167

```
166 Возвращает Type.IsStruct() && Type.AsStruct().IsSuper
```

<a id="sym-304579"></a>

## PlainProps::GetLeafRangeSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalFormat.h, строка 169 · function

```
uint64 PlainProps::GetLeafRangeSize(uint64 Num,FUnpackedLeafType Leaf)
```

AST · строки 169–172

```
171 Возвращает Leaf.Type == ELeafType::Bool ? (Num + 7) / 8 : Num * SizeOf(Leaf.Width)
```

<a id="sym-304580"></a>

## PlainProps::FToken::FToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 43 · prototype

```
PlainProps::FToken::FToken()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304581"></a>

## PlainProps::FToken::FToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 45 · function

```
PlainProps::FToken::FToken(EToken InToken,uint16 InDepth)
```

AST · строки 45–45

```
45 Инициализирует — : Token(InToken), Depth(InDepth)
45 Пустое тело функции.
```

<a id="sym-304582"></a>

## PlainProps::FToken::FToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 47 · function

```
PlainProps::FToken::FToken(EToken InToken,uint16 InDepth,FUtf8StringView InView)
```

AST · строки 47–49

```
48 Инициализирует — : Str(InView.GetData()), Len(InView.Len()), Token(InToken), Depth(InDepth)
49 Пустое тело функции.
```

<a id="sym-304583"></a>

## PlainProps::FToken::Value

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 51 · function

```
FUtf8StringView PlainProps::FToken::Value() const
```

Возвращает результат FUtf8StringView с аргументами Str, Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FUtf8StringView(Str, Len)
```

<a id="sym-304584"></a>

## PlainProps::FToken::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 53 · function

```
bool PlainProps::FToken::operator ==(FToken O) const
```

AST · строки 53–56

```
55 Возвращает Token == O.Token && Depth == O.Depth && Value() == O.Value()
```

<a id="sym-304585"></a>

## PlainProps::FSensitiveUtf8View::FSensitiveUtf8View

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 102 · function

```
PlainProps::FSensitiveUtf8View::FSensitiveUtf8View(FUtf8StringView View)
```

AST · строки 102–102

```
102 Инициализирует — : FUtf8StringView(View)
102 Пустое тело функции.
```

<a id="sym-304586"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 104 · function

```
bool PlainProps::operator ==(FSensitiveUtf8View Lhs,FSensitiveUtf8View Rhs)
```

Возвращает результат Lhs.Equals с аргументами Rhs, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Lhs.Equals(Rhs, ESearchCase::CaseSensitive)
```

<a id="sym-304587"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 108 · function

```
uint32 PlainProps::GetTypeHash(FSensitiveUtf8View View)
```

AST · строки 108–111

```
110 Возвращает static_cast<uint32>(FXxHash64::HashBuffer(View.GetData(), View.Len()).Hash)
```

<a id="sym-304588"></a>

## PlainProps::operator !=

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 112 · function

```
bool PlainProps::operator !=(FSensitiveUtf8View Lhs,FSensitiveUtf8View Rhs)
```

AST · строки 112–115

```
114 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-304589"></a>

## PlainProps::operator <

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 116 · function

```
bool PlainProps::operator <(FSensitiveUtf8View Lhs,FSensitiveUtf8View Rhs)
```

AST · строки 116–119

```
118 Возвращает Lhs.Compare(Rhs, ESearchCase::IgnoreCase) < 0
```

<a id="sym-304590"></a>

## PlainProps::FTextIndexer::GetMemberId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 125 · function

```
FOptionalMemberId PlainProps::FTextIndexer::GetMemberId(FUtf8StringView Name)
```

AST · строки 125–133

```
127 Объявляет — FSetElementId Id = Names.FindId(Name);
128 Если (Id.IsValidId())
130   Возвращает FMemberId{ IntCastChecked<uint32>(Id.AsInteger()) }
132 Возвращает NoId
```

<a id="sym-304591"></a>

## PlainProps::FTextIndexer::GetStructId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 135 · function

```
FOptionalDeclId PlainProps::FTextIndexer::GetStructId(FType Type) const
```

AST · строки 135–143

```
137 Объявляет — FSetElementId Id = Structs.FindId(Type);
138 Если (Id.IsValidId())
140   Возвращает FDeclId{ IntCastChecked<uint32>(Id.AsInteger()) }
142 Возвращает NoId
```

<a id="sym-304592"></a>

## PlainProps::FTextIndexer::GetEnumId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 145 · function

```
FOptionalEnumId PlainProps::FTextIndexer::GetEnumId(FType Type) const
```

AST · строки 145–153

```
147 Объявляет — FSetElementId Id = Enums.FindId(Type);
148 Если (Id.IsValidId())
150   Возвращает FEnumId{ IntCastChecked<uint32>(Id.AsInteger()) }
152 Возвращает NoId
```

<a id="sym-304593"></a>

## PlainProps::TokenizeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 165 · prototype

```
TOptional<FTypeTokens> PlainProps::TokenizeType(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304889)

<a id="sym-304594"></a>

## PlainProps::MakeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 167 · prototype

```
FType PlainProps::MakeType(const FTypeTokens & TypeTokens,FTextIndexer & Names)
```

[Разбор связанной реализации](symbols-0305.md#sym-304890)

<a id="sym-304595"></a>

## PlainProps::FParseDeclarations::FParseDeclarations

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 175 · function

```
PlainProps::FParseDeclarations::FParseDeclarations(FDebugIds Dbg)
```

AST · строки 175–175

```
175 Инициализирует — : Enums(Dbg)
175 Пустое тело функции.
```

<a id="sym-304596"></a>

## PlainProps::FParseDeclarations::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 177 · function

```
const FEnumDeclaration & PlainProps::FParseDeclarations::Get(FEnumId Id)
```

Возвращает результат Enums.Get с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–177

```
177 Возвращает Enums.Get(Id)
```

<a id="sym-304597"></a>

## PlainProps::FParseDeclarations::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 178 · function

```
const FStructDeclaration & PlainProps::FParseDeclarations::Get(FDeclId Id)
```

Границы Ctags · строки 178–178

```
178 Возвращает *Structs[Id.Idx]
```

<a id="sym-304598"></a>

## PlainProps::FParseDeclarations::Lower

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 180 · prototype

```
FDeclId PlainProps::FParseDeclarations::Lower(FBindId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305027)

<a id="sym-304599"></a>

## PlainProps::FParseDeclarations::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 181 · function

```
const FEnumDeclaration * PlainProps::FParseDeclarations::Find(FEnumId Id) const
```

Возвращает результат Enums.Find с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает Enums.Find(Id)
```

<a id="sym-304600"></a>

## PlainProps::FParseDeclarations::Find

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 182 · prototype

```
const FStructDeclaration * PlainProps::FParseDeclarations::Find(FStructId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305028)

<a id="sym-304601"></a>

## PlainProps::FBatchParser::FBatchParser

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 191 · function

```
PlainProps::FBatchParser::FBatchParser(FMarkupTokenizer & InTokenizer,FScratchAllocator & InScratch)
```

AST · строки 191–193

```
192 Инициализирует — : Tokenizer(InTokenizer), Scratch(InScratch), Types(FDebugIds(Names))
193 Пустое тело функции.
```

<a id="sym-304602"></a>

## PlainProps::FBatchParser::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 195 · prototype

```
void PlainProps::FBatchParser::Parse(TArray64<uint8> & Out)
```

[Разбор связанной реализации](symbols-0306.md#sym-305021)

<a id="sym-304603"></a>

## PlainProps::FBatchParser::Tokenize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 198 · prototype

```
void PlainProps::FBatchParser::Tokenize()
```

[Разбор связанной реализации](symbols-0306.md#sym-305022)

<a id="sym-304604"></a>

## PlainProps::FBatchParser::ParseAll

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 199 · prototype

```
void PlainProps::FBatchParser::ParseAll()
```

[Разбор связанной реализации](symbols-0306.md#sym-305023)

<a id="sym-304605"></a>

## PlainProps::FBatchParser::ParseStructSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 200 · prototype

```
void PlainProps::FBatchParser::ParseStructSchemas(TConstArrayView64<FToken> TokensView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305024)

<a id="sym-304606"></a>

## PlainProps::FBatchParser::ParseEnumSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 201 · prototype

```
void PlainProps::FBatchParser::ParseEnumSchemas(TConstArrayView64<FToken> TokensView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305025)

<a id="sym-304607"></a>

## PlainProps::FBatchParser::ParseObjects

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 202 · prototype

```
void PlainProps::FBatchParser::ParseObjects(TConstArrayView64<FToken> TokensView)
```

[Разбор связанной реализации](symbols-0306.md#sym-305026)

<a id="sym-304608"></a>

## PlainProps::FBatchParser::Write

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalParse.h, строка 203 · prototype

```
void PlainProps::FBatchParser::Write(TArray64<uint8> & Out)
```

[Разбор связанной реализации](symbols-0306.md#sym-305029)

<a id="sym-304609"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 19 · function

```
TStringBuilderWithBuffer<TCHAR,128> PlainProps::Print(FUtf8StringView View)
```

AST · строки 19–22

```
21 Возвращает WriteToString<128>(FStringView(StringCast<TCHAR>(View.GetData(), View.Len())))
```

<a id="sym-304610"></a>

## PlainProps::FMarkupBuilderDeleter::operator ()

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 28 · prototype

```
void PlainProps::FMarkupBuilderDeleter::operator ()(FMarkupBuilder * Ptr) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305191)

<a id="sym-304611"></a>

## PlainProps::MakeYamlBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 33 · prototype

```
FYamlBuilderPtr PlainProps::MakeYamlBuilder(FUtf8StringBuilderBase & StringBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-304612"></a>

## PlainProps::MakeJsonBuilder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 34 · prototype

```
FJsonBuilderPtr PlainProps::MakeJsonBuilder(FUtf8StringBuilderBase & StringBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-304613"></a>

## PlainProps::FBatchPrinter::FBatchPrinter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 41 · prototype

```
PlainProps::FBatchPrinter::FBatchPrinter(FMarkupBuilder & InMarkupBuilder,const FBatchIds & InIds)
```

[Разбор связанной реализации](symbols-0306.md#sym-305207)

<a id="sym-304614"></a>

## PlainProps::FBatchPrinter::~FBatchPrinter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 42 · prototype

```
PlainProps::FBatchPrinter::~FBatchPrinter()
```

[Разбор связанной реализации](symbols-0306.md#sym-305208)

<a id="sym-304615"></a>

## PlainProps::FBatchPrinter::PrintSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 44 · prototype

```
void PlainProps::FBatchPrinter::PrintSchemas()
```

[Разбор связанной реализации](symbols-0306.md#sym-305209)

<a id="sym-304616"></a>

## PlainProps::FBatchPrinter::PrintObjects

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 45 · prototype

```
void PlainProps::FBatchPrinter::PrintObjects(TConstArrayView<FStructView> Structs)
```

[Разбор связанной реализации](symbols-0306.md#sym-305210)

<a id="sym-304617"></a>

## PlainProps::FBatchPrinter::PrintStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 48 · prototype

```
void PlainProps::FBatchPrinter::PrintStructSchema(const FStructSchema & Struct,FSchemaBatchId BatchId)
```

[Разбор связанной реализации](symbols-0306.md#sym-305214)

<a id="sym-304618"></a>

## PlainProps::FBatchPrinter::PrintEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 49 · prototype

```
void PlainProps::FBatchPrinter::PrintEnumSchema(const FEnumSchema & Enum)
```

[Разбор связанной реализации](symbols-0306.md#sym-305215)

<a id="sym-304619"></a>

## PlainProps::FBatchPrinter::PrintEnumConstants

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalPrint.h, строка 52 · prototype

```
void PlainProps::FBatchPrinter::PrintEnumConstants(TConstArrayView<FNameId> EnumNames,TConstArrayView<IntType> Constants,bool bFlagMode)
```

[Разбор связанной реализации](symbols-0306.md#sym-305216)

<a id="sym-304620"></a>

## PlainProps::GetType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 13 · function

```
FUnpackedLeafType PlainProps::GetType(FLeafRangeView Range)
```

AST · строки 13–13

```
13 Возвращает { Range.Type, Range.Width }
```

<a id="sym-304621"></a>

## PlainProps::GetValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 14 · function

```
const uint8 * PlainProps::GetValues(FLeafRangeView Range)
```

AST · строки 14–14

```
14 Возвращает Range.Values
```

<a id="sym-304622"></a>

## PlainProps::GetSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 15 · function

```
FRangeSchema PlainProps::GetSchema(FRangeView Range)
```

AST · строки 15–15

```
15 Возвращает Range.Schema
```

<a id="sym-304623"></a>

## PlainProps::GetValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 16 · function

```
FMemoryView PlainProps::GetValues(FRangeView Range)
```

AST · строки 16–16

```
16 Возвращает Range.Values
```

<a id="sym-304624"></a>

## PlainProps::GetEnumSchemaId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 18 · function

```
FOptionalEnumSchemaId PlainProps::GetEnumSchemaId(FLeafRangeView Range)
```

AST · строки 18–21

```
20 Возвращает Range.Enum
```

<a id="sym-304625"></a>

## PlainProps::GrabInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 24 · function

```
TConstArrayView<MemberType> PlainProps::GrabInnerRangeTypes(TConstArrayView<MemberType> InnerRangeTypes,IndexType & InOutIdx)
```

AST · строки 24–32

```
26 Объявляет — const int32 StartIdx = InOutIdx;
27 Объявляет — int32 Idx = StartIdx;
28 Цикл с условием — while (InnerRangeTypes[Idx++].IsRange())
28   Операция — ;
30 Записывает в InOutIdx значение static_cast<IndexType>(Idx)
31 Возвращает MakeArrayView(&InnerRangeTypes[StartIdx], Idx - StartIdx)
```

<a id="sym-304626"></a>

## PlainProps::GrabRangeNum

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 34 · function

```
uint64 PlainProps::GrabRangeNum(ESizeType MaxSize,FByteReader & ByteIt,FBitCacheReader & BitIt)
```

AST · строки 34–50

```
36 Выбор ветви — switch(MaxSize)
38   Ветка ESizeType::Uni
38     Возвращает BitIt.GrabNext(/* in-out */ ByteIt) ? 1 : 0
39   Ветка ESizeType::S8
39     Возвращает IntCastChecked<uint64>( ByteIt.Grab<int8>())
40   Ветка ESizeType::U8
40     Возвращает ByteIt.Grab<uint8>()
41   Ветка ESizeType::S16
41     Возвращает IntCastChecked<uint64>( ByteIt.Grab<int16>())
42   Ветка ESizeType::U16
42     Возвращает ByteIt.Grab<uint16>()
43   Ветка ESizeType::S32
43     Возвращает IntCastChecked<uint64>( ByteIt.Grab<int32>())
44   Ветка ESizeType::U32
44     Возвращает ByteIt.Grab<uint32>()
45   Ветка ESizeType::S64
45     Возвращает IntCastChecked<uint64>( ByteIt.Grab<int64>())
46   Ветка ESizeType::U64
46     Возвращает ByteIt.Grab<uint64>()
48 Вызывает check(false)
49 Возвращает 0
```

<a id="sym-304627"></a>

## PlainProps::GrabRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 52 · function

```
FMemoryView PlainProps::GrabRangeValues(uint64 Num,FMemberType InnerType,FByteReader & ByteIt)
```

AST · строки 52–61

```
54 Если (Num == 0)
56   Возвращает FMemoryView()
59 Объявляет — uint64 NumBytes = InnerType.IsLeaf() ? GetLeafRangeSize(Num, InnerType.AsLeaf()) : ByteIt.GrabVarIntU();
60 Возвращает ByteIt.GrabSlice(NumBytes)
```

<a id="sym-304628"></a>

## PlainProps::GetInnermostType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 63 · function

```
FMemberType PlainProps::GetInnermostType(FRangeSchema Schema)
```

AST · строки 63–68

```
65 Объявляет — FMemberType Inner = Schema.ItemType;
66 Цикл — for (const FMemberType* It = Schema.NestedItemTypes; Inner.IsRange(); Inner = *It++)
67 Возвращает Inner
```

<a id="sym-304629"></a>

## PlainProps::TSchemaIterator::operator ++

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 78 · function

```
void PlainProps::TSchemaIterator::operator ++()
```

AST · строки 78–78

```
78 Операция — ++OffsetIt
```

<a id="sym-304630"></a>

## PlainProps::TSchemaIterator::operator !=

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 79 · function

```
bool PlainProps::TSchemaIterator::operator !=(TSchemaIterator O) const
```

Результат определяет оператор != для левого операнда OffsetIt и правого операнда O.OffsetIt.

AST · строки 79–79

```
79 Возвращает OffsetIt != O.OffsetIt
```

<a id="sym-304631"></a>

## PlainProps::TSchemaIterator::operator *

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 80 · function

```
T & PlainProps::TSchemaIterator::operator *() const
```

Границы Ctags · строки 80–80

```
80 Возвращает *reinterpret_cast<T*>(Base + *OffsetIt)
```

<a id="sym-304632"></a>

## PlainProps::TSchemaRange::TSchemaRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 88 · function

```
PlainProps::TSchemaRange::TSchemaRange(std::conditional_t<std::is_const_v<T>,const FSchemaBatch &,FSchemaBatch &> Batch)
```

AST · строки 88–93

```
89 Инициализирует — : Base(reinterpret_cast<uintptr_t>(&Batch)) , Offsets(Batch.SchemaOffsets + (bStructSchema ? 0 : Batch.NumStructSchemas), bStructSchema ? Batch.NumStructSchemas : Batch.NumSchemas - Batch.NumStructSchemas)
92 Операция — static_assert(bStructSchema ^ std::is_convertible_v<T, FEnumSchema>);
```

<a id="sym-304633"></a>

## PlainProps::TSchemaRange::begin

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 95 · function

```
TSchemaIterator<T> PlainProps::TSchemaRange::begin() const
```

AST · строки 95–95

```
95 Возвращает { Base, Offsets.begin() }
```

<a id="sym-304634"></a>

## PlainProps::TSchemaRange::end

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 96 · function

```
TSchemaIterator<T> PlainProps::TSchemaRange::end() const
```

AST · строки 96–96

```
96 Возвращает { Base, Offsets.end() }
```

<a id="sym-304635"></a>

## PlainProps::TSchemaRange::First

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 97 · function

```
T & PlainProps::TSchemaRange::First() const
```

Границы Ctags · строки 97–97

```
97 Возвращает *reinterpret_cast<T*>(Base + Offsets[0])
```

<a id="sym-304636"></a>

## PlainProps::TSchemaRange::Last

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 98 · function

```
T & PlainProps::TSchemaRange::Last() const
```

Границы Ctags · строки 98–98

```
98 Возвращает *reinterpret_cast<T*>(Base + Offsets.Last())
```

<a id="sym-304637"></a>

## PlainProps::TSchemaRange::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 99 · function

```
T & PlainProps::TSchemaRange::operator [](uint32 Idx) const
```

Границы Ctags · строки 99–99

```
99 Возвращает *reinterpret_cast<T*>(Base + Offsets[Idx])
```

<a id="sym-304638"></a>

## PlainProps::TSchemaRange::Num

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 100 · function

```
int32 PlainProps::TSchemaRange::Num() const
```

Возвращает результат Offsets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает Offsets.Num()
```

<a id="sym-304639"></a>

## PlainProps::GetEnumSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 106 · function

```
TSchemaRange<FEnumSchema> PlainProps::GetEnumSchemas(FSchemaBatch & Batch)
```

AST · строки 106–106

```
106 Возвращает { Batch }
```

<a id="sym-304640"></a>

## PlainProps::GetEnumSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 107 · function

```
TSchemaRange<const FEnumSchema> PlainProps::GetEnumSchemas(const FSchemaBatch & Batch)
```

AST · строки 107–107

```
107 Возвращает { Batch }
```

<a id="sym-304641"></a>

## PlainProps::GetStructSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 108 · function

```
TSchemaRange<FStructSchema> PlainProps::GetStructSchemas(FSchemaBatch & Batch)
```

AST · строки 108–108

```
108 Возвращает { Batch }
```

<a id="sym-304642"></a>

## PlainProps::GetStructSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 109 · function

```
TSchemaRange<const FStructSchema> PlainProps::GetStructSchemas(const FSchemaBatch & Batch)
```

AST · строки 109–109

```
109 Возвращает { Batch }
```

<a id="sym-304643"></a>

## PlainProps::GetReadSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 113 · prototype

```
const FSchemaBatch & PlainProps::GetReadSchemas(FSchemaBatchId Batch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305265)

<a id="sym-304644"></a>

## PlainProps::ResolveStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 115 · function

```
const FStructSchema & PlainProps::ResolveStructSchema(const FSchemaBatch & Batch,FSchemaId Id)
```

Границы Ctags · строки 115–119

```
117 Вызывает check(Id.Idx < Batch.NumSchemas)
118 Возвращает *reinterpret_cast<const FStructSchema*>(reinterpret_cast<const uint8*>(&Batch) + Batch.SchemaOffsets[Id.Idx])
```

<a id="sym-304645"></a>

## PlainProps::ResolveEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 121 · function

```
const FEnumSchema & PlainProps::ResolveEnumSchema(const FSchemaBatch & Batch,FSchemaId Id)
```

Границы Ctags · строки 121–125

```
123 Вызывает check(Id.Idx < Batch.NumSchemas)
124 Возвращает *reinterpret_cast<const FEnumSchema*>(reinterpret_cast<const uint8*>(&Batch) + Batch.SchemaOffsets[Id.Idx])
```

<a id="sym-304646"></a>

## PlainProps::ResolveNestedScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 127 · function

```
FNestedScope PlainProps::ResolveNestedScope(const FSchemaBatch & Batch,FNestedScopeId Id)
```

AST · строки 127–130

```
129 Возвращает Batch.GetNestedScopes()[Id.Idx]
```

<a id="sym-304647"></a>

## PlainProps::ResolveParametricType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 132 · function

```
FParametricTypeView PlainProps::ResolveParametricType(const FSchemaBatch & Batch,FParametricTypeId Id)
```

AST · строки 132–136

```
134 Объявляет — FParametricType Type = Batch.GetParametricTypes()[Id.Idx];
135 Возвращает {Type.Name, IntCastChecked<uint8>(Type.Parameters.NumParameters), Batch.GetFirstParameter() + Type.Parameters.Idx}
```

<a id="sym-304648"></a>

## PlainProps::GetSchemaData

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 140 · function

```
FMemoryView PlainProps::GetSchemaData(const FSchemaBatch & Batch)
```

AST · строки 140–150

```
142 Вызывает check(Batch.NumSchemas > 0)
143 Объявляет — const uint8* BatchPtr = reinterpret_cast<const uint8*>(&Batch);
144 Объявляет — TConstArrayView<uint32> Offsets(Batch.SchemaOffsets, Batch.NumSchemas);
146 Объявляет — bool bHasEnums = Batch.NumSchemas > Batch.NumStructSchemas;
147 Объявляет — uint32 LastSchemaSize = bHasEnums ? CalculateSize(GetEnumSchemas(Batch).Last()) : CalculateSize(GetStructSchemas(Batch).Last());
149 Возвращает FMemoryView(BatchPtr + Offsets[0], Offsets.Last() + LastSchemaSize - Offsets[0])
```

<a id="sym-304649"></a>

## PlainProps::GetEnd

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalRead.h, строка 155 · function

```
auto PlainProps::GetEnd(T && Container)
```

AST · строки 155–158

```
157 Возвращает Container.GetData() + Container.Num()
```

<a id="sym-304650"></a>

## PlainProps::ParseYamlBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalTest.h, строка 15 · prototype

```
FSchemaBatchId PlainProps::ParseYamlBatch(TArray64<uint8> & OutData,TArray<FStructView> & OutObjects,FUtf8StringView YamlView)
```

[Разбор связанной реализации](symbols-0308.md#sym-307287)

<a id="sym-304651"></a>

## PlainProps::ParseJsonBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalTest.h, строка 16 · prototype

```
FSchemaBatchId PlainProps::ParseJsonBatch(TArray64<uint8> & OutData,TArray<FStructView> & OutObjects,FUtf8StringView JsonView)
```

[Разбор связанной реализации](symbols-0308.md#sym-307288)

<a id="sym-304652"></a>

## PlainProps::Upgrade::FEnumeratorIndexer::FEnumeratorIndexer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 29 · function

```
PlainProps::Upgrade::FEnumeratorIndexer::FEnumeratorIndexer()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-304653"></a>

## PlainProps::Upgrade::FEnumeratorIndexer::FEnumeratorIndexer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 30 · function

```
PlainProps::Upgrade::FEnumeratorIndexer::FEnumeratorIndexer(TSet<FNameId> && DeclaredOrder)
```

AST · строки 30–30

```
30 Инициализирует — : TSet<FNameId>(MoveTemp(DeclaredOrder))
30 Пустое тело функции.
```

<a id="sym-304654"></a>

## PlainProps::Upgrade::FEnumeratorIndexer::Index

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 32 · function

```
FEnumeratorId PlainProps::Upgrade::FEnumeratorIndexer::Index(FNameId Member)
```

AST · строки 32–32

```
32 Возвращает { IntCastChecked<uint16>(Add(Member).AsInteger()) }
```

<a id="sym-304655"></a>

## PlainProps::Upgrade::FEnumeratorIndexer::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 33 · function

```
FNameId PlainProps::Upgrade::FEnumeratorIndexer::Resolve(FEnumeratorId Parameter) const
```

AST · строки 33–33

```
33 Возвращает Get(FSetElementId::FromInteger(Parameter.Idx))
```

<a id="sym-304656"></a>

## PlainProps::Upgrade::FParameterIndexer::FParameterIndexer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 39 · function

```
PlainProps::Upgrade::FParameterIndexer::FParameterIndexer()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-304657"></a>

## PlainProps::Upgrade::FParameterIndexer::FParameterIndexer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 40 · function

```
PlainProps::Upgrade::FParameterIndexer::FParameterIndexer(FParameterIdSet && DeclaredOrder)
```

AST · строки 40–40

```
40 Инициализирует — : FParameterIdSet(MoveTemp(DeclaredOrder))
40 Пустое тело функции.
```

<a id="sym-304658"></a>

## PlainProps::Upgrade::FParameterIndexer::Index

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 42 · function

```
FParameterId PlainProps::Upgrade::FParameterIndexer::Index(FMemberId Member)
```

AST · строки 42–42

```
42 Возвращает Index(ToOptional(Member))
```

<a id="sym-304659"></a>

## PlainProps::Upgrade::FParameterIndexer::Index

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 43 · function

```
FParameterId PlainProps::Upgrade::FParameterIndexer::Index(FOptionalMemberId Member)
```

AST · строки 43–43

```
43 Возвращает { IntCastChecked<uint16>(Add(Member).AsInteger()) }
```

<a id="sym-304660"></a>

## PlainProps::Upgrade::FParameterIndexer::IndexSuper

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 44 · function

```
FParameterId PlainProps::Upgrade::FParameterIndexer::IndexSuper()
```

AST · строки 44–44

```
44 Возвращает { IntCastChecked<uint16>(Add(NoId).AsInteger()) }
```

<a id="sym-304661"></a>

## PlainProps::Upgrade::FParameterIndexer::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 47 · function

```
FOptionalMemberId PlainProps::Upgrade::FParameterIndexer::Resolve(FParameterId Parameter) const
```

AST · строки 47–47

```
47 Возвращает Get(FSetElementId::FromInteger(Parameter.Idx))
```

<a id="sym-304662"></a>

## PlainProps::Upgrade::FParameterIndexer::Num

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 48 · function

```
uint32 PlainProps::Upgrade::FParameterIndexer::Num() const
```

AST · строки 48–48

```
48 Возвращает uint32(TSet<FOptionalMemberId>::Num())
```

<a id="sym-304663"></a>

## PlainProps::Upgrade::FLooseIndexers::FLooseIndexers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 54 · function

```
PlainProps::Upgrade::FLooseIndexers::FLooseIndexers(const IDeclarations & Types)
```

AST · строки 54–54

```
54 Инициализирует — : Declarations(Types)
54 Пустое тело функции.
```

<a id="sym-304664"></a>

## PlainProps::Upgrade::FLooseIndexers::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 56 · prototype

```
FEnumeratorIndexer & PlainProps::Upgrade::FLooseIndexers::Get(FEnumId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305391)

<a id="sym-304665"></a>

## PlainProps::Upgrade::FLooseIndexers::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 57 · prototype

```
FParameterIndexer & PlainProps::Upgrade::FLooseIndexers::Get(FDeclId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305392)

<a id="sym-304666"></a>

## PlainProps::Upgrade::FLooseIndexers::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 58 · function

```
const FEnumeratorIndexer & PlainProps::Upgrade::FLooseIndexers::Get(FEnumId Id) const
```

Границы Ctags · строки 58–58

```
58 Возвращает const_cast<FLooseIndexers&>(*this).Get(Id)
```

<a id="sym-304667"></a>

## PlainProps::Upgrade::FLooseIndexers::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 59 · function

```
const FParameterIndexer & PlainProps::Upgrade::FLooseIndexers::Get(FDeclId Id) const
```

Границы Ctags · строки 59–59

```
59 Возвращает const_cast<FLooseIndexers&>(*this).Get(Id)
```

<a id="sym-304668"></a>

## PlainProps::Upgrade::FLooseSchema::GetMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 96 · function

```
TConstArrayView<FLooseParameter> PlainProps::Upgrade::FLooseSchema::GetMembers() const
```

Возвращает результат MakeArrayView с аргументами Members, NumMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает MakeArrayView(Members, NumMembers)
```

<a id="sym-304669"></a>

## PlainProps::Upgrade::FEnumLooseners::FEnumLooseners

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 158 · prototype

```
PlainProps::Upgrade::FEnumLooseners::FEnumLooseners(TConstArrayView<FEnumTransformation> Xforms,uint32 InNumStructs)
```

[Разбор связанной реализации](symbols-0306.md#sym-305448)

<a id="sym-304670"></a>

## PlainProps::Upgrade::FEnumLooseners::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 159 · prototype

```
const FEnumLoosener & PlainProps::Upgrade::FEnumLooseners::operator [](FEnumSchemaId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305449)

<a id="sym-304671"></a>

## PlainProps::Upgrade::FLooseMemberReader::FLooseMemberReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 168 · prototype

```
PlainProps::Upgrade::FLooseMemberReader::FLooseMemberReader(const FLooseSchema & LooseSchema,FStructView Source,FEnumLooseners InLooseners,FScratchAllocator & InScratch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305459)

<a id="sym-304672"></a>

## PlainProps::Upgrade::FLooseMemberReader::Peek

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 171 · prototype

```
FLooseParameter PlainProps::Upgrade::FLooseMemberReader::Peek() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305460)

<a id="sym-304673"></a>

## PlainProps::Upgrade::FLooseMemberReader::Grab

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 172 · prototype

```
FLooseValue PlainProps::Upgrade::FLooseMemberReader::Grab()
```

[Разбор связанной реализации](symbols-0306.md#sym-305461)

<a id="sym-304674"></a>

## PlainProps::Upgrade::FLooseMemberReader::ToLooseRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 179 · prototype

```
FRangeMember PlainProps::Upgrade::FLooseMemberReader::ToLooseRange(FParameterId Name,FLooseType Type,FRangeView Range)
```

[Разбор связанной реализации](symbols-0306.md#sym-305462)

<a id="sym-304675"></a>

## PlainProps::Upgrade::FLooseMemberReader::LoosenRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 180 · prototype

```
FLooseNestedRange * PlainProps::Upgrade::FLooseMemberReader::LoosenRanges(FNestedRangeView Range)
```

[Разбор связанной реализации](symbols-0306.md#sym-305463)

<a id="sym-304676"></a>

## PlainProps::Upgrade::FOptionalVersion::FOptionalVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 189 · prototype

```
PlainProps::Upgrade::FOptionalVersion::FOptionalVersion()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304677"></a>

## PlainProps::Upgrade::FOptionalVersion::FOptionalVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 190 · function

```
PlainProps::Upgrade::FOptionalVersion::FOptionalVersion(FNullOpt)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-304678"></a>

## PlainProps::Upgrade::FOptionalVersion::FOptionalVersion

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 191 · function

```
PlainProps::Upgrade::FOptionalVersion::FOptionalVersion(uint16 Version)
```

AST · строки 191–191

```
191 Инициализирует — : No(Version)
191 Вызывает check(*this)
```

<a id="sym-304679"></a>

## PlainProps::Upgrade::FOptionalVersion::operator bool

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 193 · function

```
PlainProps::Upgrade::FOptionalVersion::operator bool() const
```

Границы Ctags · строки 193–193

```
193 Возвращает No != 0xFFFF
```

<a id="sym-304680"></a>

## PlainProps::Upgrade::FOptionalVersion::Get

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 194 · function

```
uint16 PlainProps::Upgrade::FOptionalVersion::Get() const
```

AST · строки 194–194

```
194 Вызывает check(*this)
194 Возвращает No
```

<a id="sym-304681"></a>

## PlainProps::Upgrade::FMiniSlice::FMiniSlice

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 202 · function

```
PlainProps::Upgrade::FMiniSlice::FMiniSlice(uint32 I,uint32 N)
```

AST · строки 202–202

```
202 Инициализирует — : Idx(I), Num(N)
202 Вызывает check(Idx == I && Num == N)
```

<a id="sym-304682"></a>

## PlainProps::Upgrade::FOp::NumInputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 217 · function

```
int32 PlainProps::Upgrade::FOp::NumInputs() const
```

AST · строки 217–217

```
217 Возвращает NumOptionalInputs + NumRequiredInputs
```

<a id="sym-304683"></a>

## PlainProps::Upgrade::FMemberMatch::Decomposes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 233 · function

```
bool PlainProps::Upgrade::FMemberMatch::Decomposes() const
```

Результат определяет оператор == для левого операнда Recipient и правого операнда DecomposeRecipient.

AST · строки 233–233

```
233 Возвращает Recipient == DecomposeRecipient
```

<a id="sym-304684"></a>

## PlainProps::Upgrade::FVersionUpgrades::At

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 267 · function

```
const T & PlainProps::Upgrade::FVersionUpgrades::At(uint32 Offset) const
```

Границы Ctags · строки 267–267

```
267 Возвращает *reinterpret_cast<const T*>(reinterpret_cast<const uint8*>(this) + Offset)
```

<a id="sym-304685"></a>

## PlainProps::Upgrade::FVersionUpgrades::GetMatches

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 269 · function

```
const FMemberMatch * PlainProps::Upgrade::FVersionUpgrades::GetMatches() const
```

AST · строки 269–269

```
269 Возвращает AlignPtr<FMemberMatch>(NameMatches + NumNames)
```

<a id="sym-304686"></a>

## PlainProps::Upgrade::FVersionUpgrades::GetOps

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 270 · function

```
const FOp * PlainProps::Upgrade::FVersionUpgrades::GetOps() const
```

AST · строки 270–270

```
270 Возвращает AlignPtr<FOp>(GetMatches() + NumMatches)
```

<a id="sym-304687"></a>

## PlainProps::Upgrade::FVersionUpgrades::GetDecompOffsets

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 271 · function

```
const uint32 * PlainProps::Upgrade::FVersionUpgrades::GetDecompOffsets() const
```

AST · строки 271–271

```
271 Возвращает AlignPtr<uint32>(GetOps() + NumOps)
```

<a id="sym-304688"></a>

## PlainProps::Upgrade::FVersionUpgrades::GetOptionalInputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 272 · function

```
const FLooseParameter * PlainProps::Upgrade::FVersionUpgrades::GetOptionalInputs() const
```

AST · строки 272–272

```
272 Возвращает AlignPtr<FLooseParameter>(GetDecompOffsets() + NumDecompositions)
```

<a id="sym-304689"></a>

## PlainProps::Upgrade::FVersionUpgrades::GetRecompJumps

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 273 · function

```
const uint16 * PlainProps::Upgrade::FVersionUpgrades::GetRecompJumps() const
```

AST · строки 273–273

```
273 Возвращает AlignPtr<uint16>(GetOptionalInputs() + NumOptionalInputs)
```

<a id="sym-304690"></a>

## PlainProps::Upgrade::FVersionUpgrades::GetOutputs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 274 · function

```
const FOutParameter * PlainProps::Upgrade::FVersionUpgrades::GetOutputs() const
```

AST · строки 274–274

```
274 Возвращает &At<FOutParameter>(OutputsOffset)
```

<a id="sym-304691"></a>

## PlainProps::Upgrade::FEnumLoosener::FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 300 · function

```
PlainProps::Upgrade::FEnumLoosener::FEnumLoosener(const void * Loosener,uint64 Flags)
```

AST · строки 300–300

```
300 Инициализирует — : Ptr(Flags | reinterpret_cast<uint64>(Loosener))
300 Пустое тело функции.
```

<a id="sym-304692"></a>

## PlainProps::Upgrade::FEnumLoosener::FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 302 · function

```
PlainProps::Upgrade::FEnumLoosener::FEnumLoosener()
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-304693"></a>

## PlainProps::Upgrade::FEnumLoosener::FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 303 · function

```
PlainProps::Upgrade::FEnumLoosener::FEnumLoosener(FEnumLoosener && O)
```

AST · строки 303–303

```
303 Инициализирует — : Ptr(O.Ptr)
303 Записывает в O.Ptr значение 0
```

<a id="sym-304694"></a>

## PlainProps::Upgrade::FEnumLoosener::FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 304 · prototype

```
PlainProps::Upgrade::FEnumLoosener::FEnumLoosener(const FEnumLoosener &)
```

Явное объявление · строки 304–304

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-304695"></a>

## PlainProps::Upgrade::FEnumLoosener::FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 305 · function

```
PlainProps::Upgrade::FEnumLoosener::FEnumLoosener(bool bNeeded,FFlatEnumLoosener * Flat UE_LIFETIMEBOUND)
```

AST · строки 305–305

```
305 Инициализирует — : FEnumLoosener(Flat, bNeeded * NeededBit)
305 Пустое тело функции.
```

<a id="sym-304696"></a>

## PlainProps::Upgrade::FEnumLoosener::FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 306 · function

```
PlainProps::Upgrade::FEnumLoosener::FEnumLoosener(bool bNeeded,const FFlagEnumLoosener & Flag UE_LIFETIMEBOUND)
```

AST · строки 306–306

```
306 Инициализирует — : FEnumLoosener(&Flag, bNeeded * NeededBit | FlagBit)
306 Пустое тело функции.
```

<a id="sym-304697"></a>

## PlainProps::Upgrade::FEnumLoosener::~FEnumLoosener

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 307 · prototype

```
PlainProps::Upgrade::FEnumLoosener::~FEnumLoosener()
```

[Разбор связанной реализации](symbols-0306.md#sym-305447)

<a id="sym-304698"></a>

## PlainProps::Upgrade::FEnumLoosener::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 308 · function

```
FEnumLoosener & PlainProps::Upgrade::FEnumLoosener::operator =(FEnumLoosener && O)
```

Границы Ctags · строки 308–308

```
308 Вызывает Swap(Ptr, O.Ptr)
308 Возвращает *this
```

<a id="sym-304699"></a>

## PlainProps::Upgrade::FEnumLoosener::operator =

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 309 · prototype

```
FEnumLoosener & PlainProps::Upgrade::FEnumLoosener::operator =(const FEnumLoosener &)
```

Явное объявление · строки 309–309

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-304700"></a>

## PlainProps::Upgrade::FEnumLoosener::Exists

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 311 · function

```
bool PlainProps::Upgrade::FEnumLoosener::Exists() const
```

AST · строки 311–311

```
311 Возвращает !!(Ptr)
```

<a id="sym-304701"></a>

## PlainProps::Upgrade::FEnumLoosener::Needed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 312 · function

```
bool PlainProps::Upgrade::FEnumLoosener::Needed() const
```

AST · строки 312–312

```
312 Возвращает !!(Ptr & NeededBit)
```

<a id="sym-304702"></a>

## PlainProps::Upgrade::FEnumLoosener::IsFlag

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 313 · function

```
bool PlainProps::Upgrade::FEnumLoosener::IsFlag() const
```

AST · строки 313–313

```
313 Возвращает !!(Ptr & FlagBit)
```

<a id="sym-304703"></a>

## PlainProps::Upgrade::FEnumLoosener::AsFlag

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 314 · function

```
const FFlagEnumLoosener & PlainProps::Upgrade::FEnumLoosener::AsFlag() const
```

Границы Ctags · строки 314–314

```
314 Вызывает checkSlow( IsFlag())
314 Возвращает *reinterpret_cast<FFlagEnumLoosener*>(Ptr & PtrMask)
```

<a id="sym-304704"></a>

## PlainProps::Upgrade::FEnumLoosener::AsFlat

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 315 · function

```
const FFlatEnumLoosener & PlainProps::Upgrade::FEnumLoosener::AsFlat() const
```

Границы Ctags · строки 315–315

```
315 Вызывает checkSlow(!IsFlag())
315 Возвращает *reinterpret_cast<FFlatEnumLoosener*>(Ptr & PtrMask)
```

<a id="sym-304705"></a>

## PlainProps::Upgrade::FTransformations::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 359 · function

```
const FTransformation & PlainProps::Upgrade::FTransformations::operator [](FStructSchemaId Id) const
```

Возвращает результат индексирования Structs значением Id.Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Structs.

Границы Ctags · строки 359–359

```
359 Возвращает Structs[Id.Idx]
```

<a id="sym-304706"></a>

## PlainProps::Upgrade::FTransformations::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 360 · function

```
const FTransformation & PlainProps::Upgrade::FTransformations::operator [](FDeclId Id) const
```

Границы Ctags · строки 360–360

```
360 Возвращает Structs[StructLookup.FindId(Id).AsInteger()]
```

<a id="sym-304707"></a>

## PlainProps::Upgrade::FTransformations::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 361 · function

```
const FEnumTransformation & PlainProps::Upgrade::FTransformations::operator [](FEnumSchemaId Id) const
```

Границы Ctags · строки 361–361

```
361 Возвращает Enums[Id.Idx - Schemas.NumStructs]
```

<a id="sym-304708"></a>

## PlainProps::Upgrade::FTransformations::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 362 · function

```
const FEnumTransformation & PlainProps::Upgrade::FTransformations::operator [](FEnumId Id) const
```

Границы Ctags · строки 362–362

```
362 Возвращает Enums[EnumLookup.FindId(Id).AsInteger()]
```

<a id="sym-304709"></a>

## PlainProps::Upgrade::FOutputStack::FOutputStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 395 · prototype

```
PlainProps::Upgrade::FOutputStack::FOutputStack(FScratchAllocator & InScratch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305466)

<a id="sym-304710"></a>

## PlainProps::Upgrade::FOutputStack::~FOutputStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 396 · function

```
PlainProps::Upgrade::FOutputStack::~FOutputStack()
```

Передаёт управление check с аргументами Num == 0. Сам вызов записан как отдельная инструкция.

AST · строки 396–396

```
396 Вызывает check(Num == 0)
```

<a id="sym-304711"></a>

## PlainProps::Upgrade::FOutputStack::Push

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 398 · prototype

```
FOuts PlainProps::Upgrade::FOutputStack::Push(TConstArrayView<FOutParameter> Params)
```

[Разбор связанной реализации](symbols-0306.md#sym-305468)

<a id="sym-304712"></a>

## PlainProps::Upgrade::FOutputStack::Pop

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 399 · prototype

```
void PlainProps::Upgrade::FOutputStack::Pop(int32 InNum)
```

[Разбор связанной реализации](symbols-0306.md#sym-305469)

<a id="sym-304713"></a>

## PlainProps::Upgrade::FOutputScope::FOutputScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 404 · prototype

```
PlainProps::Upgrade::FOutputScope::FOutputScope(FOutputStack & InStack,TConstArrayView<FOutParameter> Params)
```

[Разбор связанной реализации](symbols-0306.md#sym-305470)

<a id="sym-304714"></a>

## PlainProps::Upgrade::FOutputScope::~FOutputScope

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 405 · function

```
PlainProps::Upgrade::FOutputScope::~FOutputScope()
```

AST · строки 405–405

```
405 Вызывает Stack.Pop(Outputs.Num())
```

<a id="sym-304715"></a>

## PlainProps::Upgrade::FDebugPrinter::FDebugPrinter

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 416 · function

```
PlainProps::Upgrade::FDebugPrinter::FDebugPrinter(const FIds & Ids,FLooseIndexers & Loose)
```

AST · строки 416–416

```
416 Инициализирует — : FDebugIds(Ids), LooseIds(Loose)
416 Пустое тело функции.
```

<a id="sym-304716"></a>

## PlainProps::Upgrade::FDebugPrinter::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 419 · prototype

```
FString PlainProps::Upgrade::FDebugPrinter::Print(FLooseType Type) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305381)

<a id="sym-304717"></a>

## PlainProps::Upgrade::FDebugPrinter::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 420 · function

```
FString PlainProps::Upgrade::FDebugPrinter::Print(FDeclId Id,FParameterId Name) const
```

AST · строки 420–420

```
420 Возвращает Print(LooseIds.Get(Id).Resolve(Name))
```

<a id="sym-304718"></a>

## PlainProps::Upgrade::FDebugPrinter::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 421 · function

```
FString PlainProps::Upgrade::FDebugPrinter::Print(FEnumId Id,FEnumeratorId Name) const
```

AST · строки 421–421

```
421 Возвращает Print(LooseIds.Get(Id).Resolve(Name))
```

<a id="sym-304719"></a>

## PlainProps::Upgrade::FInstanceUpgrader::UE_NONCOPYABLE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 456 · prototype

```
PlainProps::Upgrade::FInstanceUpgrader::UE_NONCOPYABLE(FInstanceUpgrader)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-304720"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Expect

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 471 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Expect(const FLooseSchema * Target)
```

[Разбор связанной реализации](symbols-0306.md#sym-305482)

<a id="sym-304721"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Feed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 472 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Feed(FLooseMemberReader && SourceMembers)
```

[Разбор связанной реализации](symbols-0306.md#sym-305484)

<a id="sym-304722"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Feed

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 473 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Feed(TConstArrayView<FLooseMember> LooseMembers)
```

[Разбор связанной реализации](symbols-0306.md#sym-305485)

<a id="sym-304723"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Give

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 474 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Give(FLooseType Type,FLooseValue Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305497)

<a id="sym-304724"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Give

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 475 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Give(FLooseType Type,FLooseValue Value,FMatchHelper Helper)
```

[Разбор связанной реализации](symbols-0306.md#sym-305496)

<a id="sym-304725"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 476 · prototype

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FLooseType Type,FLooseValue Value,uint16 DecompIdx)
```

[Разбор связанной реализации](symbols-0306.md#sym-305503)

<a id="sym-304726"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 477 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Decompose(FLooseType Type,FLooseNestedRange Range,const void * Decomp)
```

[Разбор связанной реализации](symbols-0306.md#sym-305504)

<a id="sym-304727"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 478 · prototype

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FLooseType Type,FLooseValue Value,const FEnumDecomposition & Decomp)
```

[Разбор связанной реализации](symbols-0306.md#sym-305505)

<a id="sym-304728"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 479 · prototype

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FEnumMember Input,const FEnumDecomposition & Decomp)
```

[Разбор связанной реализации](symbols-0306.md#sym-305506)

<a id="sym-304729"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 480 · prototype

```
FLooseValue PlainProps::Upgrade::FInstanceUpgrader::Decompose(FStructMember Input,const FStructDecomposition & Decomp)
```

[Разбор связанной реализации](symbols-0306.md#sym-305517)

<a id="sym-304730"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Decompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 481 · prototype

```
TArrayView<FLooseMember> PlainProps::Upgrade::FInstanceUpgrader::Decompose(FStructView Input,const FStructDecomposition & Decomp,FParameterId Name,EMismatch & OutMismatch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305518)

<a id="sym-304731"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reorder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 482 · prototype

```
FEnumIndexData PlainProps::Upgrade::FInstanceUpgrader::Reorder(FEnumeratorData Input,const TSet<FEnumeratorId> & Order,bool bFlagMode)
```

[Разбор связанной реализации](symbols-0306.md#sym-305508)

<a id="sym-304732"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reorder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 483 · prototype

```
FEnumIndexData PlainProps::Upgrade::FInstanceUpgrader::Reorder(FEnumeratorId Flat,const TSet<FEnumeratorId> & Order)
```

[Разбор связанной реализации](symbols-0306.md#sym-305509)

<a id="sym-304733"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reorder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 484 · prototype

```
FEnumIndexData PlainProps::Upgrade::FInstanceUpgrader::Reorder(FEnumeratorIdSet Flags,const TSet<FEnumeratorId> & Order)
```

[Разбор связанной реализации](symbols-0306.md#sym-305510)

<a id="sym-304734"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Input

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 485 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Input(FMemberMatch Match,FLooseValue Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305499)

<a id="sym-304735"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Stash

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 486 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Stash(FLooseType Type,FLooseValue Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305498)

<a id="sym-304736"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Run

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 487 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Run(FOp Op,const FIn * Inputs,uint8 Recipient)
```

[Разбор связанной реализации](symbols-0306.md#sym-305524)

<a id="sym-304737"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Resolve

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 488 · prototype

```
FOuter PlainProps::Upgrade::FInstanceUpgrader::Resolve(uint8 Recipient)
```

[Разбор связанной реализации](symbols-0306.md#sym-305519)

<a id="sym-304738"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Recompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 489 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Recompose(TArrayView<FOut> Outputs,TConstArrayView<FOutParameter> Expected)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1784](symbols-0306.md#sym-305524)

<a id="sym-304739"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Recompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 490 · prototype

```
FEnumeratorData PlainProps::Upgrade::FInstanceUpgrader::Recompose(FEnumIndexData In,TConstArrayView<FEnumeratorId> Order,FInnermostEnumType Type)
```

[Разбор связанной реализации](symbols-0306.md#sym-305521)

<a id="sym-304740"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Recompose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 491 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Recompose(FRangeData Out,uint64 Num,uint8 Depth,TConstArrayView<FEnumeratorId> Order,FInnermostEnumType Type)
```

[Разбор связанной реализации](symbols-0306.md#sym-305520)

<a id="sym-304741"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Flush

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 492 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Flush()
```

[Разбор связанной реализации](symbols-0306.md#sym-305528)

<a id="sym-304742"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Finish

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 493 · prototype

```
FLooseStruct PlainProps::Upgrade::FInstanceUpgrader::Finish(EMismatch & OutMismatch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305530)

<a id="sym-304743"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 495 · prototype

```
FString PlainProps::Upgrade::FInstanceUpgrader::Print(FParameterId Parameter) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305532)

<a id="sym-304744"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 496 · prototype

```
FString PlainProps::Upgrade::FInstanceUpgrader::Print(FLooseType Type) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305533)

<a id="sym-304745"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 497 · function

```
FString PlainProps::Upgrade::FInstanceUpgrader::Print(T Item) const
```

Возвращает результат Ctx.Debug.Print с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–497

```
497 Возвращает Ctx.Debug.Print(Item)
```

<a id="sym-304746"></a>

## PlainProps::Upgrade::FInstanceUpgrader::FInstanceUpgrader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 500 · prototype

```
PlainProps::Upgrade::FInstanceUpgrader::FInstanceUpgrader(FBatchContext & Ctx,const FStructUpgrades & Upgrades,uint16 Version)
```

[Разбор связанной реализации](symbols-0306.md#sym-305478)

<a id="sym-304747"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 502 · prototype

```
FLooseStruct PlainProps::Upgrade::FInstanceUpgrader::Upgrade(FStructView Source,const FLooseSchema & From,const FLooseSchema * To,EMismatch & OutMismatch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305534)

<a id="sym-304748"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 503 · prototype

```
FLooseStruct PlainProps::Upgrade::FInstanceUpgrader::Upgrade(FLooseStruct In,const FLooseSchema * To,EMismatch & OutMismatch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305535)

<a id="sym-304749"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 504 · prototype

```
FStructMember PlainProps::Upgrade::FInstanceUpgrader::Upgrade(FStructMember In,const FLooseSchema * To,FOuter InOuter={})
```

[Разбор связанной реализации](symbols-0306.md#sym-305536)

<a id="sym-304750"></a>

## PlainProps::Upgrade::FInstanceUpgrader::Reuse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 506 · prototype

```
void PlainProps::Upgrade::FInstanceUpgrader::Reuse()
```

Реализация для этой записи пока не установлена.

<a id="sym-304751"></a>

## PlainProps::Upgrade::FSchemaCache::Obtain

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 513 · prototype

```
const FLooseSchema * PlainProps::Upgrade::FSchemaCache::Obtain(FDeclId Id,const IDeclarations & Types,FParameterIndexer & ParamIds)
```

[Разбор связанной реализации](symbols-0306.md#sym-305669)

<a id="sym-304752"></a>

## PlainProps::Upgrade::TDestroyOnly::operator ()

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 522 · function

```
void PlainProps::Upgrade::TDestroyOnly::operator ()(T * Ptr) const
```

AST · строки 522–528

```
524 Если (Ptr)
526   Вызывает Ptr->~T()
```

<a id="sym-304753"></a>

## PlainProps::Upgrade::FHistory::Compile

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 549 · prototype

```
void PlainProps::Upgrade::FHistory::Compile()
```

[Разбор связанной реализации](symbols-0306.md#sym-305684)

<a id="sym-304754"></a>

## PlainProps::Upgrade::FHistory::Erase

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 550 · prototype

```
void PlainProps::Upgrade::FHistory::Erase(FStructId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305686)

<a id="sym-304755"></a>

## PlainProps::Upgrade::FHistory::CompileStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 553 · prototype

```
void PlainProps::Upgrade::FHistory::CompileStruct(TArrayView<FOpsPtr> AllOps)
```

[Разбор связанной реализации](symbols-0306.md#sym-305682)

<a id="sym-304756"></a>

## PlainProps::Upgrade::FHistory::Link

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 554 · prototype

```
void PlainProps::Upgrade::FHistory::Link(TConstArrayView<FOpsPtr> Committed)
```

[Разбор связанной реализации](symbols-0306.md#sym-305688)

<a id="sym-304757"></a>

## PlainProps::Upgrade::FHistory::Link

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 555 · prototype

```
void PlainProps::Upgrade::FHistory::Link(FDeclId Compiled)
```

[Разбор связанной реализации](symbols-0306.md#sym-305690)

<a id="sym-304758"></a>

## PlainProps::Upgrade::FHistory::Link

Plugins/Experimental/PlainProps/Source/Private/PlainPropsInternalUpgrade.h, строка 556 · prototype

```
void PlainProps::Upgrade::FHistory::Link(FStructDecomposition & Dependency)
```

[Разбор связанной реализации](symbols-0306.md#sym-305694)

<a id="sym-304759"></a>

## PlainProps::FSchemaLoadPlan::GetMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 24 · function

```
TConstArrayView<FMemberBindType> PlainProps::FSchemaLoadPlan::GetMembers() const
```

Возвращает результат MakeArrayView с аргументами Clone.Members, Clone.NumMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает MakeArrayView(Clone.Members, Clone.NumMembers)
```

<a id="sym-304760"></a>

## PlainProps::FSchemaLoadPlan::GetOffsets

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 25 · function

```
const uint32 * PlainProps::FSchemaLoadPlan::GetOffsets() const
```

Возвращает результат Clone.GetOffsets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Clone.GetOffsets()
```

<a id="sym-304761"></a>

## PlainProps::FSchemaLoadPlan::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 26 · function

```
TConstArrayView<FStructSchemaId> PlainProps::FSchemaLoadPlan::GetInnerSchemas() const
```

AST · строки 26–26

```
26 Возвращает MakeArrayView(reinterpret_cast<const FStructSchemaId*>(Clone.GetInnerIds()), Clone.NumInnerIds)
```

<a id="sym-304762"></a>

## PlainProps::FSchemaLoadPlan::GetInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 27 · function

```
TConstArrayView<FMemberBindType> PlainProps::FSchemaLoadPlan::GetInnerRangeTypes() const
```

AST · строки 27–27

```
27 Возвращает MakeArrayView(Clone.GetInnerRangeTypes(), Clone.NumInnerRanges)
```

<a id="sym-304763"></a>

## PlainProps::FSchemaLoadPlan::GetRangeBindings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 28 · function

```
const FRangeBinding * PlainProps::FSchemaLoadPlan::GetRangeBindings() const
```

Возвращает результат Clone.GetRangeBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Clone.GetRangeBindings()
```

<a id="sym-304764"></a>

## PlainProps::FLoadStructPlan::FLoadStructPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 44 · prototype

```
PlainProps::FLoadStructPlan::FLoadStructPlan()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304765"></a>

## PlainProps::FLoadStructPlan::FLoadStructPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 46 · function

```
PlainProps::FLoadStructPlan::FLoadStructPlan(FMemcpyLoadPlan Memcpy)
```

AST · строки 46–50

```
47 Инициализирует — : Handle((uint64(Memcpy.Size) << 32) | (uint64(Memcpy.Offset) << 2) | MemcpyMask)
49 Вызывает check(Memcpy.Offset == AsMemcpy().Offset && Memcpy.Size == AsMemcpy().Size)
```

<a id="sym-304766"></a>

## PlainProps::FLoadStructPlan::FLoadStructPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 52 · function

```
PlainProps::FLoadStructPlan::FLoadStructPlan(const ICustomBinding & Custom)
```

AST · строки 52–56

```
53 Инициализирует — : Handle(uint64(&Custom) | CustomMask)
55 Вызывает check(&Custom == &AsCustom())
```

<a id="sym-304767"></a>

## PlainProps::FLoadStructPlan::FLoadStructPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 58 · function

```
PlainProps::FLoadStructPlan::FLoadStructPlan(const FCustomLoadPlan & Custom)
```

AST · строки 58–63

```
59 Инициализирует — : Handle(uint64(&Custom) | CustomMask | LoadIdsBit)
61 Вызывает check(Custom.Binding == &AsCustom())
62 Вызывает check(GetInnerLoadIds() == Custom.LoadIds)
```

<a id="sym-304768"></a>

## PlainProps::FLoadStructPlan::FLoadStructPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 66 · function

```
PlainProps::FLoadStructPlan::FLoadStructPlan(const FSchemaBinding & Schema,ELeafWidth OffsetWidth,bool bSparse)
```

AST · строки 66–73

```
67 Инициализирует — : Handle(uint64(&Schema) | SchemaBit | (bSparse ? SparseBit : 0) | (uint64(OffsetWidth) << SchemaOffsetShift))
69 Операция — static_assert(alignof(FSchemaBinding) >= 8);
70 Вызывает check(&Schema == &AsSchema().Clone)
71 Вызывает check(bSparse == IsSparseSchema())
72 Вызывает check(OffsetWidth == GetOffsetWidth())
```

<a id="sym-304769"></a>

## PlainProps::FLoadStructPlan::IsSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 78 · function

```
bool PlainProps::FLoadStructPlan::IsSchema() const
```

AST · строки 78–78

```
78 Возвращает (Handle & SchemaBit) == SchemaBit
```

<a id="sym-304770"></a>

## PlainProps::FLoadStructPlan::IsSparseSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 79 · function

```
bool PlainProps::FLoadStructPlan::IsSparseSchema() const
```

AST · строки 79–79

```
79 Возвращает (Handle & SparseSchemaMask) == SparseSchemaMask
```

<a id="sym-304771"></a>

## PlainProps::FLoadStructPlan::IsMemcpy

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 80 · function

```
bool PlainProps::FLoadStructPlan::IsMemcpy() const
```

AST · строки 80–80

```
80 Возвращает (Handle & LoMask) == MemcpyMask
```

<a id="sym-304772"></a>

## PlainProps::FLoadStructPlan::IsCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 81 · function

```
bool PlainProps::FLoadStructPlan::IsCustom() const
```

AST · строки 81–81

```
81 Возвращает (Handle & LoMask) == CustomMask
```

<a id="sym-304773"></a>

## PlainProps::FLoadStructPlan::AsMemcpy

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 82 · function

```
FMemcpyLoadPlan PlainProps::FLoadStructPlan::AsMemcpy() const
```

AST · строки 82–82

```
82 Вызывает check(IsMemcpy())
82 Возвращает { static_cast<uint32>(Handle >> 32), static_cast<uint32>(Handle) >> 2 }
```

<a id="sym-304774"></a>

## PlainProps::FLoadStructPlan::AsSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 83 · function

```
FSchemaLoadPlan PlainProps::FLoadStructPlan::AsSchema() const
```

AST · строки 83–83

```
83 Вызывает check(IsSchema())
83 Возвращает { *AsPtr<FSchemaBinding>() }
```

<a id="sym-304775"></a>

## PlainProps::FLoadStructPlan::AsCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 84 · prototype

```
const ICustomBinding & PlainProps::FLoadStructPlan::AsCustom() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304779)

<a id="sym-304776"></a>

## PlainProps::FLoadStructPlan::GetInnerLoadIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 86 · function

```
const FStructSchemaId * PlainProps::FLoadStructPlan::GetInnerLoadIds()
```

AST · строки 86–86

```
86 Возвращает (Handle & TagMask) == LoadIdsMask ? AsPtr<FCustomLoadPlan>()->LoadIds : nullptr
```

<a id="sym-304777"></a>

## PlainProps::FLoadStructPlan::GetOffsetWidth

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 87 · function

```
ELeafWidth PlainProps::FLoadStructPlan::GetOffsetWidth() const
```

AST · строки 87–87

```
87 Вызывает check(IsSchema())
87 Возвращает static_cast<ELeafWidth>((Handle & SchemaOffsetMask) >> SchemaOffsetShift)
```

<a id="sym-304778"></a>

## PlainProps::FLoadStructPlan::AsPtr

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 104 · function

```
const T * PlainProps::FLoadStructPlan::AsPtr() const
```

AST · строки 104–108

```
106 Вызывает check(Handle & PtrMask)
107 Возвращает reinterpret_cast<T*>(Handle & PtrMask)
```

<a id="sym-304779"></a>

## PlainProps::FLoadStructPlan::AsCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 113 · function

```
const ICustomBinding & PlainProps::FLoadStructPlan::AsCustom() const
```

Границы Ctags · строки 113–117

```
115 Вызывает check(IsCustom())
116 Возвращает (Handle & LoadIdsBit) ? *AsPtr<FCustomLoadPlan>()->Binding : *AsPtr<ICustomBinding>()
```

<a id="sym-304780"></a>

## PlainProps::CountEnums

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 121 · function

```
uint16 PlainProps::CountEnums(const FStructSchema & Schema)
```

AST · строки 121–154

```
123 Если (Schema.NumInnerSchemas == 0)
125   Возвращает 0
128 Объявляет — uint16 Num = 0;
129 Объявляет — TConstArrayView<FMemberType> RangeTypes = Schema.GetRangeTypes();
130 Если (RangeTypes.IsEmpty())
132   Перебор — for (FMemberType Member : Schema.GetMemberTypes())
134     Обновляет Num операцией += с IsEnum(Member)
136   Возвращает Num
139 Объявляет — uint16 RangeTypeIdx = 0;
140 Перебор — for (FMemberType Member : Schema.GetMemberTypes())
142   Если (Member.IsRange())
144     Объявляет — FMemberType InnermostType = GrabInnerRangeTypes(RangeTypes, /* in-out */ RangeTypeIdx).Last();
145     Обновляет Num операцией += с IsEnum(InnermostType)
147   Иначе
149     Обновляет Num операцией += с IsEnum(Member)
152 Вызывает check(RangeTypeIdx == Schema.NumRangeTypes)
153 Возвращает Num
```

<a id="sym-304781"></a>

## PlainProps::HasIncompatibleSupers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 156 · function

```
bool PlainProps::HasIncompatibleSupers(const FStructSchema & From,const FSchemaBinding & To,TConstArrayView<FStructId> ToStructIds)
```

AST · строки 156–175

```
158 Если (From.Inheritance == ESuper::No)
160   Возвращает To.HasSuper()
162 Иначе
162   Если (From.Inheritance == ESuper::Used)
165     Возвращает true
167   Иначе
167     Если (To.HasSuper())
169       Объявляет — FStructId FromSuper = ToStructIds[From.GetSuper().Get().Idx];
170       Объявляет — FStructId ToSuper = To.GetInnerIds()[0].AsStruct();
171       Возвращает FromSuper != ToSuper
174 Возвращает true
```

<a id="sym-304782"></a>

## PlainProps::FLoadIdBinder::FLoadIdBinder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 191 · function

```
PlainProps::FLoadIdBinder::FLoadIdBinder(TConstArrayView<FDeclId> Ids,uint32 NumPlans,FDebugIds Dbg)
```

AST · строки 191–197

```
192 Инициализирует — : DeclIds(Ids) , NextLoadIdx(NumPlans) , Debug(Dbg)
196 Вызывает check(NextLoadIdx >= static_cast<uint32>(Ids.Num()))
```

<a id="sym-304783"></a>

## PlainProps::FLoadIdBinder::BindLoadId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 199 · function

```
FStructSchemaId PlainProps::FLoadIdBinder::BindLoadId(FStructSchemaId ReadId,FBindId Id)
```

AST · строки 199–204

```
201 Объявляет — FStructId DeclId = DeclIds[ReadId.Idx];
202 Объявляет — FStructSchemaId LoadId = Id == DeclId ? ReadId : MapLoadId(ReadId, Id);
203 Возвращает LoadId
```

<a id="sym-304784"></a>

## PlainProps::FLoadIdBinder::GetMapping

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 205 · function

```
FLoadIdMapping PlainProps::FLoadIdBinder::GetMapping(int32 Idx) const
```

Возвращает результат индексирования Mappings значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Mappings.

AST · строки 205–205

```
205 Возвращает Mappings[Idx]
```

<a id="sym-304785"></a>

## PlainProps::FLoadIdBinder::NumMappings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 206 · function

```
int32 PlainProps::FLoadIdBinder::NumMappings() const
```

Возвращает результат Mappings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает Mappings.Num()
```

<a id="sym-304786"></a>

## PlainProps::FLoadIdBinder::MapLoadId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 213 · function

```
FStructSchemaId PlainProps::FLoadIdBinder::MapLoadId(FStructSchemaId ReadId,FBindId Id)
```

AST · строки 213–229

```
215 Перебор — for (FLoadIdMapping Mapping : Mappings)
217   Если (Mapping.Id == Id)
219     Вызывает check(Mapping.ReadId == ReadId)
220     Возвращает Mapping.LoadId
224 Объявляет — FLoadIdMapping& Mapping = Mappings.AddDefaulted_GetRef();
225 Записывает в Mapping.ReadId значение ReadId
226 Записывает в Mapping.LoadId значение { NextLoadIdx++ }
227 Записывает в Mapping.Id значение Id
228 Возвращает Mapping.LoadId
```

<a id="sym-304787"></a>

## PlainProps::FLoadIdBinderDummy::BindLoadId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 237 · function

```
FStructSchemaId PlainProps::FLoadIdBinderDummy::BindLoadId(FStructSchemaId ReadId,FBindId Id)
```

AST · строки 237–237

```
237 Возвращает ReadId
```

<a id="sym-304788"></a>

## PlainProps::FLoadIdBinderDummy::NumMappings

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 238 · function

```
int32 PlainProps::FLoadIdBinderDummy::NumMappings()
```

AST · строки 238–238

```
238 Возвращает 0
```

<a id="sym-304789"></a>

## PlainProps::FLoadIdBinderDummy::GetMapping

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 239 · function

```
FLoadIdMapping PlainProps::FLoadIdBinderDummy::GetMapping(int32 Idx)
```

AST · строки 239–239

```
239 Вызывает unimplemented()
239 Возвращает {}
```

<a id="sym-304790"></a>

## PlainProps::FLoadBatch::operator []

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 259 · function

```
FLoadStructPlan PlainProps::FLoadBatch::operator [](FStructSchemaId LoadId) const
```

AST · строки 259–263

```
261 Вызывает check(LoadId.Idx < NumPlans)
262 Возвращает Plans[LoadId.Idx]
```

<a id="sym-304791"></a>

## PlainProps::FLoadBatch::GetReadId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 265 · function

```
FStructSchemaId PlainProps::FLoadBatch::GetReadId(FStructSchemaId LoadId) const
```

AST · строки 265–271

```
267 Вызывает check(LoadId.Idx < NumPlans)
268 Операция — static_assert(alignof(FLoadStructPlan) >= alignof(FStructSchemaId));
269 Объявляет — const FStructSchemaId* SaveIds = reinterpret_cast<const FStructSchemaId*>(Plans + MaxPlans);
270 Возвращает LoadId.Idx < NumReadSchemas ? LoadId : SaveIds[LoadId.Idx - NumReadSchemas]
```

<a id="sym-304792"></a>

## PlainProps::FLoadBatchDeleter::operator ()

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 274 · function

```
void PlainProps::FLoadBatchDeleter::operator ()(FLoadBatch * Batch) const
```

AST · строки 274–285

```
276 Если (Batch)
278   Цикл — for (FLateLoadPlans *It = Batch->LatePlans, *Next; It; It = Next)
280     Записывает в Next значение It->Next
281     Вызывает FMemory::Free(It)
283   Вызывает FMemory::Free(Batch)
```

<a id="sym-304793"></a>

## PlainProps::FMemberLoadBinder::FMemberLoadBinder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 291 · function

```
PlainProps::FMemberLoadBinder::FMemberLoadBinder(FSchemaBinding & In)
```

AST · строки 291–294

```
292 Инициализирует — : FMemberBinderBase(In) , InnerIdIt(const_cast<FStructSchemaId*>(FSchemaLoadPlan(In).GetInnerSchemas().GetData()))
294 Пустое тело функции.
```

<a id="sym-304794"></a>

## PlainProps::FMemberLoadBinder::~FMemberLoadBinder

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 296 · function

```
PlainProps::FMemberLoadBinder::~FMemberLoadBinder()
```

AST · строки 296–299

```
298 Вызывает check(Align(InnerIdIt, alignof(FRangeBinding)) == (const void*)Schema.GetRangeBindings() || Schema.NumInnerRanges == 0)
```

<a id="sym-304795"></a>

## PlainProps::FMemberLoadBinder::AddInnerId

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 301 · function

```
void PlainProps::FMemberLoadBinder::AddInnerId(FStructSchemaId InnermostId)
```

AST · строки 301–304

```
303 Записывает в *InnerIdIt++ значение InnermostId
```

<a id="sym-304796"></a>

## PlainProps::FLoadBindingBase::SaveCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 312 · function

```
void PlainProps::FLoadBindingBase::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–312

```
312 Вызывает unimplemented()
```

<a id="sym-304797"></a>

## PlainProps::FLoadBindingBase::DiffCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 313 · function

```
bool PlainProps::FLoadBindingBase::DiffCustom(const void *,const void *,const FBindContext &) const
```

AST · строки 313–313

```
313 Вызывает unimplemented()
313 Возвращает false
```

<a id="sym-304798"></a>

## PlainProps::FTypeErasedLoadBinding::LoadCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 317 · function

```
void PlainProps::FTypeErasedLoadBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod) const
```

AST · строки 317–317

```
317 Вызывает checkf(false, TEXT("Can't load type-erased/lowered struct binding with load id %d"), Src.Schema.LoadId.Idx)
```

<a id="sym-304799"></a>

## PlainProps::FNoopLoadBinding::LoadCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 322 · function

```
void PlainProps::FNoopLoadBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-304800"></a>

## PlainProps::FLateLoadBinding::LoadCustom

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 327 · function

```
void PlainProps::FLateLoadBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod) const
```

AST · строки 327–327

```
327 Вызывает checkf(false, TEXT("Can't load missing/late struct binding with load id %d"), Src.Schema.LoadId.Idx)
```

<a id="sym-304801"></a>

## PlainProps::IsBound

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 331 · function

```
bool PlainProps::IsBound(FLoadStructPlan Plan)
```

AST · строки 331–334

```
333 Возвращает Plan != FLoadStructPlan(GLoadNotBoundError)
```

<a id="sym-304802"></a>

## PlainProps::HasLoadPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 336 · function

```
bool PlainProps::HasLoadPlan(FStructSchemaId LoadId,const FLoadBatch & Batch)
```

Возвращает результат IsBound с аргументами Batch[LoadId]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает IsBound(Batch[LoadId])
```

<a id="sym-304803"></a>

## PlainProps::GetContiguousSubset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 342 · function

```
TOptional<TConstArrayView<T>> PlainProps::GetContiguousSubset(TConstArrayView<T> View,const TBitArray<> & Keep)
```

AST · строки 342–368

```
344 Вызывает check(Keep.Num() == View.Num())
345 Объявляет — const int32 Num = Keep.CountSetBits();
346 Вызывает check(Num < Keep.Num())
348 Если (Num == 0)
350   Возвращает TConstArrayView<T>{}
353 Объявляет — int32 StartIdx = Keep.Find(true);
354 Вызывает check(StartIdx != INDEX_NONE)
355 Если (StartIdx + 1 == Keep.Num())
357   Возвращает View.Slice(StartIdx, Num)
360 Объявляет — int32 EndIdx = Keep.FindFrom(false, StartIdx + 1);
361 Вызывает check(EndIdx != INDEX_NONE)
362 Если (EndIdx - StartIdx == Num)
364   Возвращает View.Slice(StartIdx, Num)
367 Возвращает NullOpt
```

<a id="sym-304804"></a>

## PlainProps::FLoadPlanner::CreatePlans

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 388 · function

```
FLoadBatchPtr PlainProps::FLoadPlanner::CreatePlans()
```

AST · строки 388–452

```
390 Вызывает check(NumStructSchemas(BatchId) == RuntimeIds.Num())
393 Объявляет — const uint32 NumPlans = RuntimeIds.Num();
394 Вызывает Plans.SetNumUninitialized(NumPlans)
395 Вызывает SubsetSchemaSizes.SetNumUninitialized(NumPlans)
397 Если (bIsLoadIdBinderDummy)
399   Цикл — for (uint32 Idx = 0; Idx < NumPlans; ++Idx)
401     Объявляет — FLoadIdMapping Mapping;
402     Записывает в Mapping.ReadId значение { Idx }
403     Записывает в Mapping.LoadId значение { Idx }
404     Записывает в Mapping.Id значение FBindId(RuntimeIds[Idx])
405     Вызывает CreatePlan(Mapping)
407   Возвращает CreateBatch()
409 Иначе
411   Цикл — for (uint32 Idx = 0; Idx < NumPlans; ++Idx)
413     Объявляет — FLoadIdMapping Mapping;
414     Записывает в Mapping.ReadId значение { Idx }
415     Записывает в Mapping.LoadId значение { Idx }
416     Записывает в Mapping.Id значение FBindId(RuntimeIds[Idx])
417     Вызывает CreatePlan(Mapping)
421   Если (LoadIds.NumMappings() > 0)
423     Вызывает Plans.Reserve(NumPlans + LoadIds.NumMappings())
424     Вызывает SubsetSchemaSizes.Reserve(NumPlans + LoadIds.NumMappings())
425     Цикл — for (int32 Idx = 0; Idx < LoadIds.NumMappings(); ++Idx)
427       Вызывает check(LoadIds.GetMapping(Idx).LoadId.Idx == static_cast<uint32>(Plans.Num()))
428       Вызывает Plans.AddUninitialized()
429       Вызывает SubsetSchemaSizes.AddUninitialized()
430       Вызывает CreatePlan(LoadIds.GetMapping(Idx))
435     Цикл — for (int32 Idx = 0; !UnboundSaveIds.IsEmpty() && Idx < LoadIds.NumMappings(); ++Idx)
437       Объявляет — FStructSchemaId ReadId = LoadIds.GetMapping(Idx).ReadId;
438       Записывает в Plans[ReadId.Idx] значение FLoadStructPlan(GLoadTypeErasedError)
439       Вызывает UnboundSaveIds.Remove(ReadId)
450   Возвращает CreateBatch()
```

<a id="sym-304805"></a>

## PlainProps::FLoadPlanner::UpdatePlans

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 454 · function

```
void PlainProps::FLoadPlanner::UpdatePlans(FLoadBatch & Batch)
```

AST · строки 454–502

```
456 Вызывает check(Batch.NumReadSchemas == RuntimeIds.Num())
457 Вызывает check(Batch.NumPlans >= Batch.NumReadSchemas)
461 Объявляет — const uint32 NumMappings = Batch.NumPlans - Batch.NumReadSchemas;
462 Вызывает Plans.Init(FLoadStructPlan(GLoadNotBoundError), Batch.NumPlans)
463 Вызывает SubsetSchemaSizes.SetNumUninitialized(Batch.NumPlans)
466 Цикл — for (uint32 Idx = 0; Idx < Batch.NumReadSchemas; ++Idx)
468   Если (!IsBound(Batch.Plans[Idx]))
470     Объявляет — FLoadIdMapping Mapping;
471     Записывает в Mapping.ReadId значение { Idx }
472     Записывает в Mapping.LoadId значение { Idx }
473     Записывает в Mapping.Id значение FBindId(RuntimeIds[Idx])
474     Вызывает CreatePlan(Mapping)
479 Если (LoadIds.NumMappings() > 0)
481   Вызывает Plans.Reserve(Batch.NumPlans + LoadIds.NumMappings())
482   Вызывает SubsetSchemaSizes.Reserve(Batch.NumPlans + LoadIds.NumMappings())
483   Цикл — for (int32 Idx = 0; Idx < LoadIds.NumMappings(); ++Idx)
485     Вызывает check(LoadIds.GetMapping(Idx).LoadId.Idx == static_cast<uint32>(Plans.Num()))
486     Вызывает Plans.AddUninitialized()
487     Вызывает SubsetSchemaSizes.AddUninitialized()
488     Вызывает CreatePlan(LoadIds.GetMapping(Idx))
492   Цикл — for (int32 Idx = 0; !UnboundSaveIds.IsEmpty() && Idx < LoadIds.NumMappings(); ++Idx)
494     Объявляет — FStructSchemaId ReadId = LoadIds.GetMapping(Idx).ReadId;
495     Записывает в Plans[ReadId.Idx] значение FLoadStructPlan(GLoadTypeErasedError)
496     Вызывает UnboundSaveIds.Remove(ReadId)
501 Вызывает UpdateBatch(Batch)
```

<a id="sym-304806"></a>

## PlainProps::FLoadPlanner::CreateBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 506 · function

```
FLoadBatchPtr PlainProps::FLoadPlanner::CreateBatch() const
```

AST · строки 506–553

```
508 Объявляет — const uint32 NumPlans = Plans.Num();
509 Объявляет — const uint32 NumMappings = LoadIds.NumMappings();
510 Объявляет — const uint32 NumReadSchemas = RuntimeIds.Num();
511 Объявляет — const uint32 NumSlack = UnboundSaveIds.Num();
512 Объявляет — const uint32 MaxPlans = NumPlans + NumSlack;
513 Вызывает check(NumPlans == NumReadSchemas + NumMappings)
516 Объявляет — SIZE_T Bytes = sizeof(FLoadBatch) + sizeof(FLoadStructPlan) * MaxPlans + Align(sizeof(FStructSchemaId) * (NumMappings + NumSlack), alignof(FSchemaBinding)) + SubsetSchemaData.Num();
519 Объявляет — FLoadBatch Header = { BatchId, NumReadSchemas, NumPlans, MaxPlans };
520 Объявляет — FLoadBatch* Out = new (FMemory::Malloc(Bytes)) FLoadBatch{Header};
521 Вызывает FMemory::Memcpy(Out->Plans, Plans.GetData(), sizeof(FLoadStructPlan) * NumPlans)
524 Объявляет — FStructSchemaId* OutReadId = reinterpret_cast<FStructSchemaId*>(Out->Plans + MaxPlans);
525 Цикл — for (uint32 Idx = 0; Idx < NumMappings; ++Idx)
527   Записывает в *OutReadId++ значение LoadIds.GetMapping(Idx).ReadId
528   Вызывает check(OutReadId[-1].Idx < NumReadSchemas)
530 Обновляет OutReadId операцией += с NumSlack
533 Если (SubsetSchemaData.Num() > 0)
535   Объявляет — void* OutSubsetData = Align(OutReadId, alignof(FSchemaBinding));
536   Вызывает FMemory::Memcpy(OutSubsetData, SubsetSchemaData.GetData(), SubsetSchemaData.Num())
539   Объявляет — const uint8* It = static_cast<const uint8*>(OutSubsetData);
540   Цикл — for (uint32 Idx = 0; Idx < NumPlans; ++Idx)
542     Обновляет It операцией += с UpdatePlanPointer(*Out, Idx, It)
544   Вызывает check(It == (uint8*)OutSubsetData + SubsetSchemaData.Num())
545   Вызывает check(It == (uint8*)Out + Bytes)
547 Иначе
549   Вызывает check((uint8*)Align(OutReadId, alignof(FSchemaBinding)) == (uint8*)Out + Bytes)
552 Возвращает FLoadBatchPtr(Out)
```

<a id="sym-304807"></a>

## PlainProps::FLoadPlanner::UpdateBatch

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 555 · function

```
void PlainProps::FLoadPlanner::UpdateBatch(FLoadBatch & Batch) const
```

AST · строки 555–615

```
557 Объявляет — const uint32 NumPlans = Plans.Num();
558 Объявляет — const uint32 NumMappings = LoadIds.NumMappings();
559 Вызывает check(NumPlans <= Batch.MaxPlans)
560 Вызывает check(NumMappings <= Batch.MaxPlans - Batch.NumPlans)
561 Вызывает check(NumMappings == NumPlans - Batch.NumPlans)
564 Объявляет — FStructSchemaId* OutReadId = reinterpret_cast<FStructSchemaId*>(Batch.Plans + Batch.MaxPlans);
565 Обновляет OutReadId операцией += с Batch.NumPlans - Batch.NumReadSchemas
566 Цикл — for (uint32 Idx = 0; Idx < NumMappings; ++Idx)
568   Записывает в *OutReadId++ значение LoadIds.GetMapping(Idx).ReadId
569   Вызывает check(OutReadId[-1].Idx < Batch.NumReadSchemas)
573 Если (SubsetSchemaData.Num() > 0)
576   Объявляет — SIZE_T Bytes = Align(sizeof(FLateLoadPlans) + SubsetSchemaData.Num(), alignof(FSchemaBinding));
577   Объявляет — FLateLoadPlans LatePlans = { Batch.LatePlans };
578   Объявляет — FLateLoadPlans* Ptr = new (FMemory::Malloc(Bytes)) FLateLoadPlans{ LatePlans };
579   Записывает в Batch.LatePlans значение Ptr
581   Объявляет — void* OutSubsetData = Align(&Ptr[1], alignof(FSchemaBinding));
582   Вызывает FMemory::Memcpy(OutSubsetData, SubsetSchemaData.GetData(), SubsetSchemaData.Num())
585   Объявляет — const uint8* It = static_cast<const uint8*>(OutSubsetData);
586   Цикл — for (uint32 Idx = 0; Idx < NumPlans; ++Idx)
588     Если (IsBound(Plans[Idx]))
590       Если (uint32 Size = UpdatePlanPointer(Batch, Idx, It))
592         Обновляет It операцией += с Size
594       Иначе
596         Записывает в Batch.Plans[Idx] значение Plans[Idx]
600   Вызывает check(It == (uint8*)OutSubsetData + SubsetSchemaData.Num())
601   Вызывает check(It == (uint8*)Ptr + Bytes)
603 Иначе
605   Цикл — for (uint32 Idx = 0; Idx < NumPlans; ++Idx)
607     Если (IsBound(Plans[Idx]))
609       Записывает в Batch.Plans[Idx] значение Plans[Idx]
614 Записывает в Batch.NumPlans значение NumPlans
```

<a id="sym-304808"></a>

## PlainProps::FLoadPlanner::UpdatePlanPointer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 617 · function

```
uint32 PlainProps::FLoadPlanner::UpdatePlanPointer(FLoadBatch & Batch,uint32 Idx,const uint8 * Src) const
```

AST · строки 617–636

```
619 Объявляет — uint32 Size = SubsetSchemaSizes[Idx];
620 Если (Size)
622   Если (Plans[Idx].IsSchema())
624     Вызывает check(IsAligned(Size, alignof(FSchemaBinding)))
625     Объявляет — bool bSparse = Plans[Idx].IsSparseSchema();
626     Записывает в Batch.Plans[Idx] значение FLoadStructPlan(*reinterpret_cast<const FSchemaBinding*>(Src), ELeafWidth::B32, bSparse)
628   Иначе
630     Вызывает check(Plans[Idx].IsCustom())
631     Вызывает check(IsAligned(Size, alignof(FCustomLoadPlan)))
632     Записывает в Batch.Plans[Idx] значение FLoadStructPlan(*reinterpret_cast<const FCustomLoadPlan*>(Src))
635 Возвращает Size
```

<a id="sym-304809"></a>

## PlainProps::FLoadPlanner::CreatePlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 638 · function

```
void PlainProps::FLoadPlanner::CreatePlan(FLoadIdMapping Mapping)
```

AST · строки 638–644

```
640 Операция — static_assert(alignof(FCustomLoadPlan) == alignof(FSchemaBinding), "Alignment equality is expected by SubsetSchemaData");
641 Объявляет — const int32 SubsetSchemaOffset = SubsetSchemaData.Num();
642 Записывает в Plans[Mapping.LoadId.Idx] значение CreatePlanInner(Mapping)
643 Записывает в SubsetSchemaSizes[Mapping.LoadId.Idx] значение static_cast<uint32>(SubsetSchemaData.Num() - SubsetSchemaOffset)
```

<a id="sym-304810"></a>

## PlainProps::FLoadPlanner::FInnerStructSchemaIterator::FInnerStructSchemaIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 650 · function

```
PlainProps::FLoadPlanner::FInnerStructSchemaIterator::FInnerStructSchemaIterator(const FStructSchema & Schema)
```

AST · строки 650–650

```
650 Инициализирует — : FInnerStructSchemaIterator(Schema, UsesSuper(Schema.Inheritance))
650 Пустое тело функции.
```

<a id="sym-304811"></a>

## PlainProps::FLoadPlanner::FInnerStructSchemaIterator::GrabMemberStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 652 · function

```
FStructSchemaId PlainProps::FLoadPlanner::FInnerStructSchemaIterator::GrabMemberStruct(FMemberId InName)
```

AST · строки 652–668

```
654 Цикл с условием — while (true)
656   Объявляет — FMemberId Name = Names[NameIdx];
657   Объявляет — FMemberType Type = NamedTypes[NameIdx];
658   Объявляет — FMemberType InnermostType = Type.IsRange() ? GrabInnerRangeTypes(RangeTypes, /* in-out */ RangeTypeIdx).Last() : Type;
659   Операция — ++NameIdx
660   Обновляет InnerIdIt операцией += с IsStructOrEnum(InnermostType)
662   Если (Name == InName)
664     Вызывает check(InnermostType.IsStruct())
665     Возвращает static_cast<FStructSchemaId>(InnerIdIt[-1])
```

<a id="sym-304812"></a>

## PlainProps::FLoadPlanner::FInnerStructSchemaIterator::FInnerStructSchemaIterator

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 679 · function

```
PlainProps::FLoadPlanner::FInnerStructSchemaIterator::FInnerStructSchemaIterator(const FStructSchema & Schema,bool bSkipSuper)
```

AST · строки 679–684

```
680 Инициализирует — : NamedTypes(FStructSchema::GetMemberTypes(Schema.Footer) + bSkipSuper) , Names(Schema.GetMemberNames()) , RangeTypes(Schema.GetRangeTypes()) , InnerIdIt(Schema.GetInnerSchemas() + /* super schema */ (bSkipSuper && !Schema.GetMemberTypes()[0].AsStruct().IsDynamic))
684 Пустое тело функции.
```

<a id="sym-304813"></a>

## PlainProps::FLoadPlanner::CreateCustomLoadIdsPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 687 · function

```
FCustomLoadPlan * PlainProps::FLoadPlanner::CreateCustomLoadIdsPlan(const ICustomBinding * Custom,const FStructSchema & Schema,TConstArrayView<FInnerStruct> Inners)
```

AST · строки 687–716

```
689 Объявляет — const uint32 Num = static_cast<uint32>(Inners.Num());
690 Вызывает check(Num)
691 Вызывает check(Schema.NumInnerSchemas > 0)
692 Вызывает check(IsAligned(SubsetSchemaData.Num(), alignof(FCustomLoadPlan)))
695 Объявляет — uint32 Size = offsetof(FCustomLoadPlan, LoadIds) + sizeof(FStructSchemaId) * Num;
696 Объявляет — uint32 Pad = Align(SubsetSchemaData.Num(), alignof(FCustomLoadPlan)) - SubsetSchemaData.Num();
697 Вызывает SubsetSchemaData.AddUninitialized(Pad + Size)
700 Объявляет — FCustomLoadPlan Header = {Custom, Num};
701 Объявляет — FCustomLoadPlan* Out = new (&SubsetSchemaData[SubsetSchemaData.Num() - Size]) FCustomLoadPlan {Header};
702 Вызывает check(IsAligned(Out, alignof(FCustomLoadPlan)))
703 Объявляет — FStructSchemaId* OutLoadIdIt = Out->LoadIds;
706 Объявляет — FInnerStructSchemaIterator SchemaIt(Schema);
707 Перебор — for (FInnerStruct Inner : Inners)
709   Объявляет — FStructSchemaId ReadId = SchemaIt.GrabMemberStruct(Inner.Name);
710   Записывает в *OutLoadIdIt++ значение LoadIds.BindLoadId(ReadId, Inner.Id)
712 Вызывает check((void*)OutLoadIdIt == SubsetSchemaData.GetData() + SubsetSchemaData.Num())
715 Возвращает Out
```

<a id="sym-304814"></a>

## PlainProps::FLoadPlanner::GetLoweredMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 719 · function

```
TConstArrayView<FInnerStruct> PlainProps::FLoadPlanner::GetLoweredMembers(TConstArrayView<FInnerStruct> Inners,TConstArrayView<FMemberId> Names,TArray<FInnerStruct,TInlineAllocator<8>> & TmpSubset)
```

AST · строки 719–755

```
721 Объявляет — bool bKeepAll = true;
722 Объявляет — TBitArray<> Keep(true, Inners.Num());
723 Объявляет — TConstArrayView<FMemberId> ScanNames = Names;
724 Цикл — for (int32 Idx = 0; Idx < Inners.Num(); ++Idx)
726   Если (const FMemberId* Name = Algo::Find(ScanNames, Inners[Idx].Name))
729     Вызывает ScanNames.RightChopInline(1 + Name - &ScanNames[0])
731   Иначе
733     Записывает в bKeepAll значение false
734     Записывает в Keep[Idx] значение false
738 Если (bKeepAll)
740   Возвращает Inners
742 Иначе
742   Если (TOptional<TConstArrayView<FInnerStruct>> ContiguousSubset = GetContiguousSubset(Inners, Keep))
744     Возвращает ContiguousSubset.GetValue()
747 Цикл — for (int32 Idx = 0; Idx < Inners.Num(); ++Idx)
749   Если (Keep[Idx])
751     Вызывает TmpSubset.Add(Inners[Idx])
754 Возвращает TmpSubset
```

<a id="sym-304815"></a>

## PlainProps::FLoadPlanner::CreatePlanInner

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 757 · function

```
FLoadStructPlan PlainProps::FLoadPlanner::CreatePlanInner(FLoadIdMapping Mapping)
```

AST · строки 757–810

```
759 Объявляет — const FStructSchema& From = ResolveStructSchema(BatchId, Mapping.ReadId);
761 Объявляет — TConstArrayView<FInnerStruct> LoweredInners;
762 Если (bIsLoadIdBinderDummy)
764   Если (const ICustomBinding* Custom = Customs.FindStruct(Mapping.Id))
766     Объявляет — FMemcpyLoadPlan Memcpy;
767     Вызывает Custom->PlanCustom(Memcpy)
768     Возвращает Memcpy.Size ? FLoadStructPlan(Memcpy) : FLoadStructPlan(*Custom)
771 Иначе
771   Если (const ICustomBinding* Custom = Customs.FindStruct(Mapping.Id, /* out */ LoweredInners))
773     Объявляет — FMemcpyLoadPlan Memcpy;
774     Вызывает Custom->PlanCustom(Memcpy)
775     Если (Memcpy.Size)
777       Возвращает FLoadStructPlan(Memcpy)
780     Объявляет — TArray<FInnerStruct, TInlineAllocator<8>> TmpSubset;
781     Объявляет — TConstArrayView<FInnerStruct> LoweredMembers = GetLoweredMembers(LoweredInners, From.GetMemberNames(), /* out */ TmpSubset);
783     Если (LoweredMembers.IsEmpty())
785       Возвращает FLoadStructPlan(*Custom)
788     Возвращает FLoadStructPlan(*CreateCustomLoadIdsPlan(Custom, From, LoweredMembers))
791 Если (From.NumMembers)
793   Объявляет — const FStructDeclaration* Decl;
794   Если (const FSchemaBinding* To = Schemas.FindStruct(Mapping.Id, /* out */ Decl))
797     Объявляет — TConstArrayView<FMemberId> ToMemberIds = Decl->GetMemberOrder();
798     Возвращает MakeLoadPlan(From, *To, ToMemberIds)
805   Вызывает UnboundSaveIds.Add(Mapping.ReadId)
806   Возвращает FLoadStructPlan(GLoadNotBoundError)
809 Возвращает FLoadStructPlan(GLoadNoop)
```

<a id="sym-304816"></a>

## PlainProps::FLoadPlanner::CopyMemberBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 812 · function

```
void PlainProps::FLoadPlanner::CopyMemberBinding(FLeafMemberBinding Binding,const FSchemaId * & InnerIdIt,FMemberLoadBinder & Out)
```

AST · строки 812–816

```
814 Обновляет InnerIdIt операцией += с (Binding.Leaf.Type == ELeafBindType::Enum)
815 Вызывает Out.AddMember(Binding.Leaf.Pack(), static_cast<uint32>(Binding.Offset))
```

<a id="sym-304817"></a>

## PlainProps::FLoadPlanner::CopyMemberBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 818 · function

```
void PlainProps::FLoadPlanner::CopyMemberBinding(FStructMemberBinding Binding,const FSchemaId * & InnerIdIt,FMemberLoadBinder & Out)
```

AST · строки 818–826

```
820 Вызывает check(!Binding.Type.IsSuper)
821 Вызывает check(!Binding.Type.IsDynamic)
822 Объявляет — FStructSchemaId LoadId = LoadIds.BindLoadId(static_cast<FStructSchemaId>(*InnerIdIt), Binding.Id);
823 Вызывает Out.AddMember(FMemberBindType(Binding.Type), static_cast<uint32>(Binding.Offset))
824 Вызывает Out.AddInnerId(LoadId)
825 Операция — ++InnerIdIt
```

<a id="sym-304818"></a>

## PlainProps::FLoadPlanner::CopyMemberBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 828 · function

```
void PlainProps::FLoadPlanner::CopyMemberBinding(FRangeMemberBinding Binding,const FSchemaId * & InnerIdIt,FMemberLoadBinder & Out)
```

AST · строки 828–843

```
830 Объявляет — FMemberBindType InnermostType = Binding.InnerTypes[Binding.NumRanges - 1];
831 Вызывает Out.AddRange(MakeArrayView(Binding.RangeBindings, Binding.NumRanges), InnermostType, static_cast<uint32>(Binding.Offset))
832 Если (InnermostType.IsStruct())
834   Объявляет — FStructSchemaId ReadId = static_cast<FStructSchemaId>(*InnerIdIt);
835   Объявляет — FStructSchemaId LoadId = LoadIds.BindLoadId(ReadId, Binding.InnermostId.Get().AsStructBindId());
836   Вызывает Out.AddInnerId(LoadId)
837   Операция — ++InnerIdIt
839 Иначе
841   Обновляет InnerIdIt операцией += с (InnermostType.AsLeaf().Bind.Type == ELeafBindType::Enum)
```

<a id="sym-304819"></a>

## PlainProps::FLoadPlanner::CopyMemberBinding

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 845 · function

```
void PlainProps::FLoadPlanner::CopyMemberBinding(FMemberVisitor & BindIt,const FSchemaId * & InnerIdIt,FMemberLoadBinder & Out)
```

AST · строки 845–854

```
847 Выбор ветви — switch (BindIt.PeekKind())
849   Ветка EMemberKind::Leaf
849     Вызывает CopyMemberBinding(BindIt.GrabLeaf(), InnerIdIt, Out)
849     Выходит из ближайшего цикла или switch — break;
850   Ветка EMemberKind::Range
850     Вызывает CopyMemberBinding(BindIt.GrabRange(), InnerIdIt, Out)
850     Выходит из ближайшего цикла или switch — break;
851   Ветка EMemberKind::Struct
851     Вызывает CopyMemberBinding(BindIt.GrabStruct(), InnerIdIt, Out)
851     Выходит из ближайшего цикла или switch — break;
852   Ветка default
852     Вызывает check(false)
852     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-304820"></a>

## PlainProps::FLoadPlanner::CreateSubsetBindingWithoutEnumIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 857 · function

```
void PlainProps::FLoadPlanner::CreateSubsetBindingWithoutEnumIds(const FStructSchema & From,const FSchemaBinding & To,TConstArrayView<FMemberId> ToNames,uint16 NumEnums)
```

AST · строки 857–920

```
859 Вызывает check(To.NumMembers == ToNames.Num() + To.HasSuper())
860 Вызывает check(To.NumMembers >= From.NumMembers)
861 Вызывает check(IsAligned(SubsetSchemaData.Num(), alignof(FSchemaBinding)))
864 Объявляет — bool bSkipSuperSchema = SkipDeclaredSuperSchema(From.Inheritance);
865 Объявляет — FSchemaBinding Header = { To.DeclId, From.NumMembers, From.NumInnerSchemas - NumEnums - bSkipSuperSchema, From.NumRangeTypes };
866 Объявляет — int32 Offset = SubsetSchemaData.Num();
867 Вызывает SubsetSchemaData.AddUninitialized(Header.CalculateSize())
868 Объявляет — FSchemaBinding* Schema = new (&SubsetSchemaData[Offset]) FSchemaBinding {Header};
869 Вызывает check(IsAligned(Schema, alignof(FSchemaBinding)))
872 Объявляет — FMemberVisitor ToIt(To);
873 Объявляет — FMemberLoadBinder Footer(*Schema);
874 Объявляет — const FSchemaId* InnerIdIt = From.GetInnerSchemas() + bSkipSuperSchema;
877 Если (From.Inheritance != ESuper::No)
879   Объявляет — FBindId DeclBindId = ToIt.GrabSuper();
880   Если (UsesSuper(From.Inheritance))
882     Объявляет — FStructType FromType = From.Footer[0].AsStruct();
883     Вызывает check(FromType.IsSuper)
884     Вызывает Footer.AddMember(FMemberBindType(FromType), 0)
886     Если (!FromType.IsDynamic)
888       Объявляет — FStructSchemaId ReadId = static_cast<FStructSchemaId>(*InnerIdIt);
889       Объявляет — FStructSchemaId LoadId;
890       Если (From.Inheritance == ESuper::Reused)
892         Записывает в LoadId значение LoadIds.BindLoadId(ReadId, DeclBindId)
894       Иначе
896         Вызывает check(From.Inheritance == ESuper::Used)
899         Записывает в LoadId значение ReadId
901       Вызывает Footer.AddInnerId(LoadId)
902       Операция — ++InnerIdIt
908 Объявляет — const FMemberId* ToNameIt = ToNames.GetData();
909 Перебор — for (FMemberId FromName : From.GetMemberNames())
911   Цикл с условием — while (FromName != *ToNameIt++)
913     Вызывает ToIt.SkipMember()
914     Вызывает check(ToNameIt != ToNames.end())
917   Вызывает CopyMemberBinding(/* in-out */ ToIt, /* in-out */ InnerIdIt, /* out */ Footer)
919 Вызывает check(InnerIdIt == From.GetInnerSchemas() + From.NumInnerSchemas)
```

<a id="sym-304821"></a>

## PlainProps::FLoadPlanner::CloneBindingWithReplacedStructIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 923 · function

```
void PlainProps::FLoadPlanner::CloneBindingWithReplacedStructIds(const FSchemaId * FromIds,const FSchemaBinding & To)
```

AST · строки 923–942

```
925 Вызывает check(IsAligned(SubsetSchemaData.Num(), alignof(FSchemaBinding)))
928 Объявляет — uint32 Size = To.CalculateSize();
929 Вызывает SubsetSchemaData.AddUninitialized(Size)
930 Объявляет — FSchemaBinding* Schema = reinterpret_cast<FSchemaBinding*>(&SubsetSchemaData[SubsetSchemaData.Num() - Size]);
931 Вызывает check(IsAligned(Schema, alignof(FSchemaBinding)))
932 Вызывает FMemory::Memcpy(Schema, &To, Size)
935 Объявляет — const FStructSchemaId* ReadIdIt = static_cast<const FStructSchemaId*>(FromIds);
936 Объявляет — FInnerId* InnerIt = const_cast<FInnerId*>(Schema->GetInnerIds());
937 Перебор — for (FInnerId& Inner : MakeArrayView(InnerIt, To.NumInnerIds))
939   Объявляет — FBindId MemcopiedBindId = Inner.AsStructBindId();
940   Записывает в reinterpret_cast<FStructSchemaId&>(Inner) значение LoadIds.BindLoadId(*ReadIdIt++, MemcopiedBindId)
```

<a id="sym-304822"></a>

## PlainProps::FLoadPlanner::MakeSchemaLoadPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 944 · function

```
FLoadStructPlan PlainProps::FLoadPlanner::MakeSchemaLoadPlan(const FStructSchema & From,const FSchemaBinding & To,TConstArrayView<FMemberId> ToMemberIds)
```

AST · строки 944–966

```
946 Объявляет — uint16 NumEnums = CountEnums(From);
947 Если (From.NumMembers < To.NumMembers || NumEnums || HasIncompatibleSupers(From, To, RuntimeIds))
949   Вызывает CreateSubsetBindingWithoutEnumIds(From, To, ToMemberIds, NumEnums)
951 Иначе
953   Вызывает check(From.NumMembers == To.NumMembers)
954   Вызывает check(From.NumInnerSchemas == To.NumInnerIds)
955   Вызывает check(From.NumRangeTypes == To.NumInnerRanges)
957   Если (From.NumInnerSchemas > 0)
959     Вызывает CloneBindingWithReplacedStructIds(From.GetInnerSchemas(), To)
965 Возвращает FLoadStructPlan(To, ELeafWidth::B32, !From.IsDense)
```

<a id="sym-304823"></a>

## PlainProps::FLoadPlanner::TryMakeMemcpyPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 968 · function

```
TOptional<FMemcpyLoadPlan> PlainProps::FLoadPlanner::TryMakeMemcpyPlan(const FStructSchema & From,const FSchemaBinding & To,TConstArrayView<FMemberId> ToNames)
```

AST · строки 968–1004

```
971 Если (!From.IsDense || From.NumRangeTypes > 0 || UsesSuper(From.Inheritance))
973   Возвращает NullOpt
977 Объявляет — TConstArrayView<FMemberId> FromNames = From.GetMemberNames();
978 Объявляет — int32 SkipToIdx = ToNames.Find(FromNames[0]);
979 Вызывает check(SkipToIdx != INDEX_NONE)
980 Если (!Algo::Compare(FromNames, ToNames.Slice(SkipToIdx, FromNames.Num())))
982   Возвращает NullOpt
986 Объявляет — const uint32* OffsetIt = To.GetOffsets() + SkipToIdx + To.HasSuper();
987 Объявляет — const uint32 StartPos = *OffsetIt;
988 Объявляет — uint32 EndPos = *OffsetIt;
989 Перебор — for (FMemberType Member : From.GetMemberTypes())
992   Объявляет — uint32 Offset = *OffsetIt++;
993   Если (Offset != EndPos || // Non-contiguous or padded Member.IsStruct() || // Nested structs have a skippable size prefix that can't be memcopied Member.AsLeaf().Type == ELeafType::Bool)
997     Возвращает NullOpt
1000   Обновляет EndPos операцией += с SizeOf(Member.AsLeaf().Width)
1003 Возвращает FMemcpyLoadPlan(EndPos - StartPos, StartPos)
```

<a id="sym-304824"></a>

## PlainProps::FLoadPlanner::MakeLoadPlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1006 · function

```
FLoadStructPlan PlainProps::FLoadPlanner::MakeLoadPlan(const FStructSchema & From,const FSchemaBinding & To,TConstArrayView<FMemberId> ToMemberIds)
```

AST · строки 1006–1010

```
1008 Объявляет — TOptional<FMemcpyLoadPlan> Memcpy = TryMakeMemcpyPlan(From, To, ToMemberIds);
1009 Возвращает Memcpy ? FLoadStructPlan(Memcpy.GetValue()) : MakeSchemaLoadPlan(From, To, ToMemberIds)
```

<a id="sym-304825"></a>

## PlainProps::CreateLoadPlans

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1013 · function

```
FLoadBatchPtr PlainProps::CreateLoadPlans(FSchemaBatchId BatchId,const FCustomBindings & Customs,const FSchemaBindings & Schemas,TConstArrayView<FStructId> RuntimeIds,ESchemaFormat Format)
```

AST · строки 1013–1026

```
1015 Если (Format == ESchemaFormat::InMemoryNames)
1017   Объявляет — FLoadIdBinderDummy LoadIds{Schemas.GetDebug()};
1018   Возвращает FLoadPlanner{BatchId, Customs, Schemas, RuntimeIds, LoadIds}.CreatePlans()
1020 Иначе
1022   Объявляет — TConstArrayView<FDeclId> DeclIds(static_cast<const FDeclId*>(RuntimeIds.GetData()), RuntimeIds.Num());
1023   Объявляет — FLoadIdBinder LoadIds(DeclIds, static_cast<uint32>(DeclIds.Num()), Schemas.GetDebug());
1024   Возвращает FLoadPlanner{BatchId, Customs, Schemas, RuntimeIds, LoadIds}.CreatePlans()
```

<a id="sym-304826"></a>

## PlainProps::UpdateLoadPlans

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1028 · function

```
void PlainProps::UpdateLoadPlans(FLoadBatch & Batch,const FCustomBindings & Customs,const FSchemaBindings & Schemas,TConstArrayView<FStructId> RuntimeIds)
```

AST · строки 1028–1033

```
1030 Объявляет — TConstArrayView<FDeclId> DeclIds(static_cast<const FDeclId*>(RuntimeIds.GetData()), RuntimeIds.Num());
1031 Объявляет — FLoadIdBinder LoadIds(DeclIds, Batch.NumPlans, Schemas.GetDebug());
1032 Вызывает FLoadPlanner{Batch.BatchId, Customs, Schemas, RuntimeIds, LoadIds}.UpdatePlans(Batch)
```

<a id="sym-304827"></a>

## PlainProps::SetBit

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1037 · function

```
void PlainProps::SetBit(uint8 & Out,uint8 Idx,bool bValue)
```

AST · строки 1037–1049

```
1039 Вызывает checkSlow(Idx < 8)
1040 Объявляет — uint8 Mask(1 << Idx);
1041 Если (bValue)
1043   Обновляет Out операцией |= с Mask
1045 Иначе
1047   Обновляет Out операцией &= с ~Mask
```

<a id="sym-304828"></a>

## PlainProps::FLoadRangePlan::Tail

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1058 · function

```
FLoadRangePlan PlainProps::FLoadRangePlan::Tail() const
```

AST · строки 1058–1061

```
1060 Возвращает { InnerTypes[0].AsRange().MaxSize, InnermostStruct, InnerTypes.RightChop(1), Bindings + 1 }
```

<a id="sym-304829"></a>

## PlainProps::ToBindType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1064 · function

```
FMemberBindType PlainProps::ToBindType(FMemberType Member)
```

AST · строки 1064–1072

```
1066 Выбор ветви — switch (Member.GetKind())
1068   Ветка EMemberKind::Leaf
1068     Возвращает FMemberBindType(Member.AsLeaf())
1069   Ветка EMemberKind::Range
1069     Возвращает FMemberBindType(Member.AsRange())
1070   Ветка default
1070     Возвращает FMemberBindType(Member.AsStruct())
```

<a id="sym-304830"></a>

## PlainProps::FRangeLoader::LoadView

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1077 · function

```
void PlainProps::FRangeLoader::LoadView(uint8 * Member,FRangeLoadView Src,TConstArrayView<FRangeBinding> Bindings)
```

AST · строки 1077–1095

```
1079 Объявляет — TArray<FMemberBindType, TFixedAllocator<16>> InnerTypes;
1080 Вызывает InnerTypes.Add(ToBindType(Src.Schema.ItemType))
1081 Если (Src.Schema.ItemType.IsRange())
1083   Цикл — for (const FMemberType* It = Src.Schema.NestedItemTypes; It; It = It->IsRange() ? (It + 1) : nullptr)
1085     Вызывает InnerTypes.Add(ToBindType(*It))
1088 Вызывает check(Bindings.Num() == InnerTypes.Num())
1090 Объявляет — FOptionalStructSchemaId InnermostStruct = InnerTypes.Last().IsStruct() ? static_cast<FOptionalStructSchemaId>(Src.Schema.InnermostId) : NoId;
1091 Объявляет — ESizeType Unused = ESizeType::Uni;
1092 Объявляет — FLoadRangePlan Plan = { Unused, InnermostStruct, InnerTypes, Bindings.GetData() };
1094 Вызывает LoadRangePlan(Member, Src.NumItems, Src.Values, Src.Schema.Batch, Plan)
```

<a id="sym-304831"></a>

## PlainProps::FRangeLoader::LoadRangePlan

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1099 · function

```
void PlainProps::FRangeLoader::LoadRangePlan(uint8 * Member,uint64 Num,T & ByteItOrValues,const FLoadBatch & Batch,const FLoadRangePlan & Range)
```

AST · строки 1099–1123

```
1101 Объявляет — FRangeBinding Binding = Range.Bindings[0];
1102 Объявляет — FMemberBindType InnerType = Range.InnerTypes[0];
1104 Если (Binding.IsLeafBinding())
1106   Вызывает LoadLeafRange(Member, Num, Binding.AsLeafBinding(), ByteItOrValues, UnpackNonBitfield(InnerType.AsLeaf()))
1108 Иначе
1108   Если (Num)
1110     Объявляет — const IItemRangeBinding& ItemBinding = Binding.AsItemBinding();
1111     Выбор ветви — switch (InnerType.GetKind())
1113       Ветка EMemberKind::Leaf
1113         Вызывает LoadRangeValues(Member, Num, ItemBinding, ByteItOrValues, Batch, UnpackNonBitfield(InnerType.AsLeaf()))
1113         Выходит из ближайшего цикла или switch — break;
1114       Ветка EMemberKind::Range
1114         Вызывает LoadRangeValues(Member, Num, ItemBinding, ByteItOrValues, Batch, Range.Tail())
1114         Выходит из ближайшего цикла или switch — break;
1115       Ветка EMemberKind::Struct
1115         Вызывает LoadRangeValues(Member, Num, ItemBinding, ByteItOrValues, Batch, Range.InnermostStruct.Get())
1115         Выходит из ближайшего цикла или switch — break;
1118   Иначе
1120     Объявляет — FLoadRangeContext NoItemsCtx{.Request = {Member, 0}};
1121     Вызывает (Binding.AsItemBinding().MakeItems)(NoItemsCtx)
```

<a id="sym-304832"></a>

## PlainProps::FRangeLoader::LoadLeafRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1125 · function

```
void PlainProps::FRangeLoader::LoadLeafRange(uint8 * Member,uint64 Num,const ILeafRangeBinding & Binding,FByteReader & ByteIt,FUnpackedLeafType Leaf)
```

AST · строки 1125–1129

```
1127 Объявляет — FMemoryView Values = Num ? GrabRangeValues(ByteIt, Num, Leaf) : FMemoryView();
1128 Вызывает LoadLeafRange(Member, Num, Binding, Values, Leaf)
```

<a id="sym-304833"></a>

## PlainProps::FRangeLoader::LoadLeafRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1131 · function

```
void PlainProps::FRangeLoader::LoadLeafRange(uint8 * Member,uint64 Num,const ILeafRangeBinding & Binding,FMemoryView Values,FUnpackedLeafType Leaf)
```

AST · строки 1131–1134

```
1133 Вызывает Binding.LoadLeaves(Member, FLeafRangeLoadView(Values.GetData(), Num, Leaf))
```

<a id="sym-304834"></a>

## PlainProps::FRangeLoader::LoadRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1137 · function

```
void PlainProps::FRangeLoader::LoadRangeValues(uint8 * Member,uint64 Num,const IItemRangeBinding & Binding,FByteReader & ByteIt,const FLoadBatch & Batch,SchemaType && Schema)
```

AST · строки 1137–1140

```
1139 Вызывает LoadRangeValues(Member, Num, Binding, GrabRangeValues(ByteIt, Num, Schema), Batch, Forward<SchemaType>(Schema))
```

<a id="sym-304835"></a>

## PlainProps::FRangeLoader::LoadRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1143 · function

```
void PlainProps::FRangeLoader::LoadRangeValues(uint8 * Member,uint64 Num,const IItemRangeBinding & Binding,FMemoryView Values,const FLoadBatch & Batch,SchemaType && Schema)
```

AST · строки 1143–1161

```
1145 Объявляет — FByteReader ValueIt(Values);
1146 Объявляет — FBitCacheReader BitIt;
1147 Объявляет — FLoadRangeContext Ctx{.Request = {Member, Num}};
1149 Цикл с условием — while (Ctx.Request.Index < Num)
1151   Вызывает (Binding.MakeItems)(Ctx)
1152   Вызывает CopyRangeValues(Ctx.Items, ValueIt, BitIt, Batch, Schema)
1153   Обновляет Ctx.Request.Index операцией += с Ctx.Items.Num
1155 Вызывает ValueIt.CheckEmpty()
1157 Если (Ctx.Items.bNeedFinalize)
1159   Вызывает (Binding.MakeItems)(Ctx)
```

<a id="sym-304836"></a>

## PlainProps::FRangeLoader::GrabRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1163 · function

```
FMemoryView PlainProps::FRangeLoader::GrabRangeValues(FByteReader & ByteIt,uint64 Num,FUnpackedLeafType Leaf)
```

AST · строки 1163–1167

```
1165 Вызывает check(Num > 0)
1166 Возвращает ByteIt.GrabSlice(GetLeafRangeSize(Num, Leaf))
```

<a id="sym-304837"></a>

## PlainProps::FRangeLoader::GrabRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1170 · function

```
FMemoryView PlainProps::FRangeLoader::GrabRangeValues(FByteReader & ByteIt,uint64,SchemaType &&)
```

Возвращает результат ByteIt.GrabSkippableSlice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает ByteIt.GrabSkippableSlice()
```

<a id="sym-304838"></a>

## PlainProps::FRangeLoader::CopyRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1175 · function

```
void PlainProps::FRangeLoader::CopyRangeValues(const FConstructedItems & Items,FByteReader & ByteIt,FBitCacheReader &,const FLoadBatch & Batch,FUnpackedLeafType Leaf)
```

AST · строки 1175–1198

```
1177 Если (Items.Size == SizeOf(Leaf.Width))
1179   Если (Leaf.Type != ELeafType::Bool)
1181     Вызывает FMemory::Memcpy(Items.Data, ByteIt.GrabBytes(Items.NumBytes()), Items.NumBytes())
1183   Иначе
1185     Объявляет — FBoolRangeView Bits(ByteIt.GrabBytes(Align(Items.Num, 8)/8), Items.Num);
1186     Объявляет — uint8* It = Items.Data;
1187     Перебор — for (bool bBit : Bits)
1189       Записывает в reinterpret_cast<bool&>(*It++) значение bBit
1193 Иначе
1195   Вызывает check(Items.Size > SizeOf(Leaf.Width))
1196   Вызывает check(false)
```

<a id="sym-304839"></a>

## PlainProps::FRangeLoader::CopyRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1200 · function

```
void PlainProps::FRangeLoader::CopyRangeValues(const FConstructedItems & Items,FByteReader & ByteIt,FBitCacheReader &,const FLoadBatch & Batch,FStructSchemaId Id)
```

AST · строки 1200–1218

```
1202 Объявляет — uint64 ItemSize = Items.Size;
1203 Объявляет — uint8* End = Items.Data + Items.NumBytes();
1204 Если (Items.bUnconstructed)
1206   Цикл — for (uint8* It = Items.Data; It != End; It += ItemSize)
1208     Вызывает PlainProps::ConstructAndLoadStruct(It, FByteReader(ByteIt.GrabSkippableSlice()), Id, Batch)
1211 Иначе
1213   Цикл — for (uint8* It = Items.Data; It != End; It += ItemSize)
1215     Вызывает PlainProps::LoadStruct(It, FByteReader(ByteIt.GrabSkippableSlice()), Id, Batch)
```

<a id="sym-304840"></a>

## PlainProps::FRangeLoader::CopyRangeValues

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1220 · function

```
void PlainProps::FRangeLoader::CopyRangeValues(const FConstructedItems & Items,FByteReader & ByteIt,FBitCacheReader & BitIt,const FLoadBatch & Batch,const FLoadRangePlan & Plan)
```

AST · строки 1220–1228

```
1222 Объявляет — uint64 ItemSize = Items.Size;
1223 Цикл — for (uint8* It = Items.Data, *End = It + Items.NumBytes(); It != End; It += ItemSize)
1225   Объявляет — uint64 Num = GrabRangeNum(Plan.MaxSize, ByteIt, BitIt);
1226   Вызывает LoadRangePlan(It, Num, ByteIt, Batch, Plan)
```

<a id="sym-304841"></a>

## PlainProps::TMemberLoader::TMemberLoader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1237 · function

```
PlainProps::TMemberLoader::TMemberLoader(FByteReader Values,FSchemaLoadPlan Schema,const FLoadBatch & InBatch)
```

AST · строки 1237–1245

```
1238 Инициализирует — : Types(Schema.GetMembers()) , Offsets(Schema.GetOffsets()) , InnerStructSchemas(Schema.GetInnerSchemas()) , InnerRangeTypes(Schema.GetInnerRangeTypes()) , RangeBindings(Schema.GetRangeBindings()) , Batch(InBatch) , ByteIt(Values)
1245 Пустое тело функции.
```

<a id="sym-304842"></a>

## PlainProps::TMemberLoader::Load

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1247 · function

```
void PlainProps::TMemberLoader::Load(void * Struct)
```

AST · строки 1247–1257

```
1249 Вызывает SkipMissingSparseMembers()
1251 Цикл с условием — while (MemberIdx < Types.Num())
1253   Вызывает LoadMember(Struct)
1254   Операция — ++MemberIdx
1255   Вызывает SkipMissingSparseMembers()
```

<a id="sym-304843"></a>

## PlainProps::TMemberLoader::SkipMissingSparseMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1273 · function

```
void PlainProps::TMemberLoader::SkipMissingSparseMembers()
```

AST · строки 1273–1273

```
1273 Пустое тело функции.
```

<a id="sym-304844"></a>

## PlainProps::TMemberLoader::SkipMissingSparseMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1274 · function

```
void PlainProps::TMemberLoader::SkipMissingSparseMembers()
```

AST · строки 1274–1293

```
1278 Цикл с условием — while (MemberIdx < Types.Num() && BitIt.GrabNext(ByteIt))
1280   Объявляет — FMemberBindType Type = Types.GetData()[MemberIdx];
1281   Объявляет — EMemberKind Kind = Type.GetKind();
1282   Если (Kind == EMemberKind::Struct)
1284     Обновляет InnerStructIdx операцией += с !(Type.AsStruct().IsDynamic)
1286   Иначе
1286     Если (Kind == EMemberKind::Range)
1288       Объявляет — FMemberBindType InnermostType = GrabInnerRangeTypes(InnerRangeTypes, /* in-out */ InnerRangeIdx).Last();
1289       Обновляет InnerStructIdx операцией += с InnermostType.IsStruct() && !(InnermostType.AsStruct().IsDynamic)
1291   Операция — ++MemberIdx
```

<a id="sym-304845"></a>

## PlainProps::TMemberLoader::LoadMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1295 · function

```
void PlainProps::TMemberLoader::LoadMember(void * Struct)
```

AST · строки 1295–1306

```
1297 Объявляет — FMemberBindType Type = Types[MemberIdx];
1298 Объявляет — uint8* Member = static_cast<uint8*>(Struct) + Offsets[MemberIdx];
1300 Выбор ветви — switch (Type.GetKind())
1302   Ветка EMemberKind::Leaf
1302     Вызывает LoadMemberLeaf(Member, Type.AsLeaf())
1302     Выходит из ближайшего цикла или switch — break;
1303   Ветка EMemberKind::Range
1303     Вызывает LoadMemberRange(Member, GrabInnerRanges(Type.AsRange()))
1303     Выходит из ближайшего цикла или switch — break;
1304   Ветка EMemberKind::Struct
1304     Вызывает LoadMemberStruct(Member, GrabInnerStruct(Type.AsStruct()))
1304     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-304846"></a>

## PlainProps::TMemberLoader::GrabInnerStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1308 · function

```
FStructSchemaId PlainProps::TMemberLoader::GrabInnerStruct(FStructBindType Type)
```

AST · строки 1308–1311

```
1310 Возвращает Type.IsDynamic ? FStructSchemaId { ByteIt.Grab<uint32>() } : InnerStructSchemas[InnerStructIdx++]
```

<a id="sym-304847"></a>

## PlainProps::TMemberLoader::GrabInnerRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1313 · function

```
FLoadRangePlan PlainProps::TMemberLoader::GrabInnerRanges(FRangeBindType Type)
```

AST · строки 1313–1319

```
1315 Объявляет — const FRangeBinding* Bindings = RangeBindings + InnerRangeIdx;
1316 Объявляет — TConstArrayView<FMemberBindType> InnerTypes = GrabInnerRangeTypes(InnerRangeTypes, /* in-out */ InnerRangeIdx);
1317 Объявляет — FOptionalStructSchemaId InnermostStruct = InnerTypes.Last().IsStruct() ? ToOptional(GrabInnerStruct(InnerTypes.Last().AsStruct())) : NoId;
1318 Возвращает { Type.MaxSize, InnermostStruct, InnerTypes, Bindings }
```

<a id="sym-304848"></a>

## PlainProps::TMemberLoader::LoadMemberLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1321 · function

```
void PlainProps::TMemberLoader::LoadMemberLeaf(uint8 * Member,FLeafBindType Leaf)
```

AST · строки 1321–1341

```
1323 Выбор ветви — switch (Leaf.Bind.Type)
1325   Ветка ELeafBindType::Bool
1326     Записывает в reinterpret_cast<bool&>(*Member) значение BitIt.GrabNext(ByteIt)
1327     Выходит из ближайшего цикла или switch — break;
1328   Ветка ELeafBindType::BitfieldBool
1329     Вызывает SetBit(*Member, Leaf.Bitfield.Idx, BitIt.GrabNext(ByteIt))
1330     Выходит из ближайшего цикла или switch — break;
1331   Ветка default
1332     Выбор ветви — switch (Leaf.Basic.Width)
1334       Ветка ELeafWidth::B8
1334         Вызывает FMemory::Memcpy(Member, ByteIt.GrabBytes(1), 1)
1334         Выходит из ближайшего цикла или switch — break;
1335       Ветка ELeafWidth::B16
1335         Вызывает FMemory::Memcpy(Member, ByteIt.GrabBytes(2), 2)
1335         Выходит из ближайшего цикла или switch — break;
1336       Ветка ELeafWidth::B32
1336         Вызывает FMemory::Memcpy(Member, ByteIt.GrabBytes(4), 4)
1336         Выходит из ближайшего цикла или switch — break;
1337       Ветка ELeafWidth::B64
1337         Вызывает FMemory::Memcpy(Member, ByteIt.GrabBytes(8), 8)
1337         Выходит из ближайшего цикла или switch — break;
1339     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-304849"></a>

## PlainProps::TMemberLoader::LoadMemberStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1343 · function

```
void PlainProps::TMemberLoader::LoadMemberStruct(uint8 * Member,FStructSchemaId Id)
```

AST · строки 1343–1346

```
1345 Вызывает PlainProps::LoadStruct(Member, FByteReader(ByteIt.GrabSkippableSlice()), Id, Batch)
```

<a id="sym-304850"></a>

## PlainProps::TMemberLoader::LoadMemberRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1348 · function

```
void PlainProps::TMemberLoader::LoadMemberRange(uint8 * Member,const FLoadRangePlan & Plan)
```

AST · строки 1348–1352

```
1350 Объявляет — uint64 Num = GrabRangeNum(Plan.MaxSize, ByteIt, BitIt);
1351 Вызывает LoadRangePlan(Member, Num, ByteIt, Batch, Plan)
```

<a id="sym-304851"></a>

## PlainProps::LoadStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1357 · function

```
void PlainProps::LoadStruct(void * Dst,FByteReader Src,FStructSchemaId LoadId,const FLoadBatch & Batch)
```

AST · строки 1357–1384

```
1359 Объявляет — FLoadStructPlan Plan = Batch[LoadId];
1361 Если (Plan.IsSchema())
1363   Если (Plan.IsSparseSchema())
1365     Вызывает TMemberLoader< true, uint32>(Src, Plan.AsSchema(), Batch).Load(Dst)
1367   Иначе
1369     Вызывает TMemberLoader<false, uint32>(Src, Plan.AsSchema(), Batch).Load(Dst)
1372 Иначе
1372   Если (Plan.IsMemcpy())
1374     Операция — static_assert(PLATFORM_LITTLE_ENDIAN);
1375     Объявляет — FMemcpyLoadPlan MemcpyPlan = Plan.AsMemcpy();
1376     Вызывает Src.CheckSize(MemcpyPlan.Size)
1377     Вызывает FMemory::Memcpy(static_cast<uint8*>(Dst) + MemcpyPlan.Offset, Src.Peek(), MemcpyPlan.Size)
1379   Иначе
1381     Объявляет — FSchemaLoadHandle Schema{LoadId, Batch};
1382     Вызывает Plan.AsCustom().LoadCustom(Dst, { Schema, Src }, ECustomLoadMethod::Assign)
```

<a id="sym-304852"></a>

## PlainProps::ConstructAndLoadStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1386 · function

```
void PlainProps::ConstructAndLoadStruct(void * Dst,FByteReader Src,FStructSchemaId Id,const FLoadBatch & Batch)
```

AST · строки 1386–1401

```
1388 Объявляет — FLoadStructPlan Plan = Batch[Id];
1389 Вызывает checkf(!Plan.IsSchema(), TEXT("Non-default constructible types requires ICustomBinding or in rare cases memcpying"))
1391 Если (Plan.IsMemcpy())
1393   Вызывает Src.CheckSize(Plan.AsMemcpy().Size)
1394   Вызывает FMemory::Memcpy(static_cast<uint8*>(Dst) + Plan.AsMemcpy().Offset, Src.Peek(), Plan.AsMemcpy().Size)
1396 Иначе
1398   Объявляет — FSchemaLoadHandle Schema{Id, Batch};
1399   Вызывает Plan.AsCustom().LoadCustom(Dst, { Schema, Src }, ECustomLoadMethod::Construct)
```

<a id="sym-304853"></a>

## PlainProps::FNestedRangeLoadIterator::operator *

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1405 · function

```
FRangeLoadView PlainProps::FNestedRangeLoadIterator::operator *() const
```

AST · строки 1405–1415

```
1407 Объявляет — FByteReader PeekBytes = ByteIt;
1408 Объявляет — FBitCacheReader PeekBits = BitIt;
1410 Объявляет — FRangeLoadSchema OutSchema = { Schema.NestedItemTypes[0], Schema.InnermostId, /* Only valid for nested ranges */ Schema.NestedItemTypes + 1, Schema.Batch };
1411 Объявляет — uint64 OutNumItems = GrabRangeNum(Schema.ItemType.AsRange().MaxSize, /* in-out */ PeekBytes, /* in-out */ PeekBits);
1412 Объявляет — FMemoryView OutValues = GrabRangeValues(OutNumItems, OutSchema.ItemType, /* in-out */ PeekBytes);
1414 Возвращает { OutSchema, OutNumItems, OutValues }
```

<a id="sym-304854"></a>

## PlainProps::FNestedRangeLoadIterator::operator ++

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1417 · function

```
void PlainProps::FNestedRangeLoadIterator::operator ++()
```

AST · строки 1417–1421

```
1419 Объявляет — uint64 Num = GrabRangeNum(Schema.ItemType.AsRange().MaxSize, /* in-out */ ByteIt, /* in-out */ BitIt);
1420 Операция — (void)GrabRangeValues(Num, Schema.NestedItemTypes[0], /* in-out */ ByteIt)
```

<a id="sym-304855"></a>

## PlainProps::FRangeLoadView::AsStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1425 · function

```
FStructRangeLoadView PlainProps::FRangeLoadView::AsStructs() const
```

AST · строки 1425–1430

```
1427 Вызывает check(IsStructRange())
1428 Объявляет — FStructSchemaId LoadId = static_cast<FStructSchemaId>(Schema.InnermostId.Get());
1429 Возвращает { NumItems, Values, {LoadId, Schema.Batch} }
```

<a id="sym-304856"></a>

## PlainProps::FRangeLoadView::AsRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1432 · function

```
FNestedRangeLoadView PlainProps::FRangeLoadView::AsRanges() const
```

AST · строки 1432–1436

```
1434 Вызывает check(IsNestedRange())
1435 Возвращает { NumItems, Values, Schema }
```

<a id="sym-304857"></a>

## PlainProps::ToReadView

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1440 · function

```
FStructView PlainProps::ToReadView(FStructLoadView In)
```

AST · строки 1440–1444

```
1442 Объявляет — FStructSchemaHandle ReadSchema = { In.Schema.Batch.GetReadId(In.Schema.LoadId), In.Schema.Batch.BatchId };
1443 Возвращает { ReadSchema, In.Values }
```

<a id="sym-304858"></a>

## PlainProps::FMemberLoader::FMemberLoader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1446 · function

```
PlainProps::FMemberLoader::FMemberLoader(FStructLoadView In)
```

AST · строки 1446–1450

```
1447 Инициализирует — : Reader(ToReadView(In)) , LoadIdIt(In.Schema.Batch[In.Schema.LoadId].GetInnerLoadIds()) , Batch(In.Schema.Batch)
1450 Пустое тело функции.
```

<a id="sym-304859"></a>

## PlainProps::FMemberLoader::GrabRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1452 · function

```
FRangeLoadView PlainProps::FMemberLoader::GrabRange()
```

AST · строки 1452–1468

```
1454 Объявляет — const FRangeView In = Reader.GrabRange();
1457 Объявляет — FRangeSchema InSchema = GetSchema(In);
1458 Объявляет — FOptionalSchemaId InnermostId = InSchema.InnermostSchema;
1459 Если (LoadIdIt && InnermostId && GetInnermostType(InSchema).IsStruct())
1461   Вызывает check(LoadIdIt->Idx > InnermostId.Get().Idx)
1462   Вызывает check(InnermostId == Batch.GetReadId(*LoadIdIt))
1463   Записывает в InnermostId значение *LoadIdIt++
1466 Объявляет — FRangeLoadSchema OutSchema = { InSchema.ItemType, InnermostId, InSchema.NestedItemTypes, Batch };
1467 Возвращает { OutSchema, In.Num(), GetValues(In) }
```

<a id="sym-304860"></a>

## PlainProps::FMemberLoader::GrabStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1470 · function

```
FStructLoadView PlainProps::FMemberLoader::GrabStruct()
```

AST · строки 1470–1477

```
1472 Объявляет — const FStructView In = Reader.GrabStruct();
1473 Объявляет — FStructSchemaId LoadId = LoadIdIt ? *LoadIdIt++ : In.Schema.Id;
1474 Вызывает check(In.Schema.Id == Batch.GetReadId(LoadId))
1476 Возвращает { {LoadId, Batch}, In.Values }
```

<a id="sym-304861"></a>

## PlainProps::LoadRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1481 · function

```
void PlainProps::LoadRange(void * Dst,FRangeLoadView Src,TConstArrayView<FRangeBinding> Bindings)
```

AST · строки 1481–1484

```
1483 Вызывает FRangeLoader::LoadView(static_cast<uint8*>(Dst), Src, Bindings)
```

<a id="sym-304862"></a>

## PlainProps::LoadRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1486 · function

```
void PlainProps::LoadRange(void * Dst,FByteReader & SrcBytes,FBitCacheReader & SrcBits,ESizeType MaxSize,FRangeLoadSchema Schema,TConstArrayView<FRangeBinding> Bindings)
```

AST · строки 1486–1493

```
1488 Если (uint64 Num = GrabRangeNum(MaxSize, SrcBytes, SrcBits))
1490   Объявляет — FMemoryView Values = GrabRangeValues(Num, Schema.ItemType, SrcBytes);
1491   Вызывает LoadRange(Dst, {Schema, Num, Values}, Bindings)
```

<a id="sym-304863"></a>

## PlainProps::LoadStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1495 · function

```
void PlainProps::LoadStruct(void * Dst,FStructLoadView Src)
```

Передаёт управление LoadStruct с аргументами Dst, Src.Values, Src.Schema.LoadId, Src.Schema.Batch. Сам вызов записан как отдельная инструкция.

AST · строки 1495–1498

```
1497 Вызывает LoadStruct(Dst, Src.Values, Src.Schema.LoadId, Src.Schema.Batch)
```

<a id="sym-304864"></a>

## PlainProps::ConstructAndLoadStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1500 · function

```
void PlainProps::ConstructAndLoadStruct(void * Dst,FStructLoadView Src)
```

Передаёт управление ConstructAndLoadStruct с аргументами Dst, Src.Values, Src.Schema.LoadId, Src.Schema.Batch. Сам вызов записан как отдельная инструкция.

AST · строки 1500–1503

```
1502 Вызывает ConstructAndLoadStruct(Dst, Src.Values, Src.Schema.LoadId, Src.Schema.Batch)
```

<a id="sym-304865"></a>

## PlainProps::FSchemaLoadHandle::GetInnerLoadIds

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1505 · function

```
void PlainProps::FSchemaLoadHandle::GetInnerLoadIds(TArrayView<FOptionalSchemaId> Out) const
```

AST · строки 1505–1540

```
1507 Объявляет — const FStructSchema& ReadSchema = FStructSchemaHandle{ Batch.GetReadId(LoadId), Batch.BatchId }.Resolve();
1508 Объявляет — TConstArrayView<FMemberType> MemberTypes = ReadSchema.GetMemberTypes();
1509 Объявляет — TConstArrayView<FMemberType> RangeTypes = ReadSchema.GetRangeTypes();
1510 Вызывает check(Out.Num() == MemberTypes.Num())
1512 Объявляет — FOptionalSchemaId* OutIt = Out.GetData();
1513 Объявляет — uint32 RangeTypeIdx = 0;
1514 Если (const FStructSchemaId* InnerLoadIds = Batch[LoadId].GetInnerLoadIds())
1516   Перебор — for (FMemberType Member : MemberTypes)
1518     Объявляет — FMemberType Innermost = Member.IsRange() ? GrabInnerRangeTypes(RangeTypes, /* in-out */ RangeTypeIdx).Last() : Member;
1519     Записывает в *OutIt++ значение Innermost.IsStruct() ? ToOptional(FSchemaId(*InnerLoadIds++)) : NoId
1522 Иначе
1524   Объявляет — const FSchemaId* InnerIdIt = ReadSchema.GetInnerSchemas();
1525   Перебор — for (FMemberType Member : MemberTypes)
1527     Объявляет — FMemberType Innermost = Member.IsRange() ? GrabInnerRangeTypes(RangeTypes, /* in-out */ RangeTypeIdx).Last() : Member;
1528     Если (Innermost.IsStruct())
1530       Записывает в *OutIt++ значение *InnerIdIt++
1532     Иначе
1534       Записывает в *OutIt++ значение NoId
1535       Обновляет InnerIdIt операцией += с Innermost.AsLeaf().Type == ELeafType::Enum
1539 Вызывает check (OutIt == Out.end())
```

<a id="sym-304866"></a>

## PlainProps::LoadSoleStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsLoad.cpp, строка 1542 · function

```
void PlainProps::LoadSoleStruct(void * Dst,FStructLoadView Src)
```

AST · строки 1542–1547

```
1545 Вызывает LoadStruct(Dst, FMemberLoader(Src).GrabStruct())
```

<a id="sym-304867"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlainProps/Source/Private/PlainPropsModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FPlainPropsModule,PlainProps)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-304868"></a>

## PlainProps::AppendString

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 25 · function

```
void PlainProps::AppendString(FUtf8StringBuilderBase & Out,const FSensitiveUtf8View & Str)
```

Передаёт управление Out.Append с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Out.Append(Str)
```

<a id="sym-304869"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 30 · function

```
TStringBuilderWithBuffer<TCHAR,128> PlainProps::Print(FToken Token)
```

AST · строки 30–33

```
32 Возвращает WriteToString<128>(FStringView(StringCast<TCHAR>(Token.Str, Token.Len)))
```

<a id="sym-304870"></a>

## PlainProps::ResolveStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 35 · function

```
const FParsedStructSchema & PlainProps::ResolveStructSchema(const FParsedSchemas & Schemas,FStructId Id)
```

Границы Ctags · строки 35–39

```
37 Вызывает check(Id.Idx < static_cast<uint32>(Schemas.Structs.Num()))
38 Возвращает Schemas.Structs[Id.Idx]
```

<a id="sym-304871"></a>

## PlainProps::ResolveEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 41 · function

```
const FParsedEnumSchema & PlainProps::ResolveEnumSchema(const FParsedSchemas & Schemas,FEnumId Id)
```

Границы Ctags · строки 41–45

```
43 Вызывает check(Id.Idx < static_cast<uint32>(Schemas.Enums.Num()))
44 Возвращает Schemas.Enums[Id.Idx]
```

<a id="sym-304872"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 75 · function

```
TOptional<ESizeType> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 75–89

```
77 Если (String.Len() >= 2)
79   Объявляет — constexpr uint8 N = sizeof(GLiterals.Ranges)/sizeof(GLiterals.Ranges[0]);
80   Цикл — for (uint8 I = (String[0] == 'i'); I < N; I += 2)
82     Если (String == GLiterals.Ranges[I])
84       Возвращает ESizeType{ I }
88 Возвращает NullOpt
```

<a id="sym-304873"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 92 · function

```
TOptional<FUnpackedLeafType> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 92–120

```
94 Объявляет — static int32 MaxLeafLen = 0;
95 Объявляет — static TMap<FUtf8StringView, FUnpackedLeafType> LeavesMap = [](int32& MaxLeafLen) { TMap<FUtf8StringView, FUnpackedLeafType> Map; for (FUnpackedLeafType Leaf : GLeaves) { FAnsiStringView String = ToString(Leaf); LeavesMap.Add(String, Leaf); if (String.Len() > MaxLeafLen) { MaxLeafLen = String.Len(); } } return Map; }(MaxLeafLen);
110 Если (String.Len() > MaxLeafLen)
112   Возвращает NullOpt
115 Если (FUnpackedLeafType* Leaf = LeavesMap.Find(String))
117   Возвращает *Leaf
119 Возвращает NullOpt
```

<a id="sym-304874"></a>

## PlainProps::Parse::__anon588c52880102

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 96 · function

```
PlainProps::Parse::__anon588c52880102(int32& MaxLeafLen)
```

Лямбда AST · строки 96–108

```
95 Захват лямбды — []
97 Объявляет — TMap<FUtf8StringView, FUnpackedLeafType> Map;
98 Перебор — for (FUnpackedLeafType Leaf : GLeaves)
100   Объявляет — FAnsiStringView String = ToString(Leaf);
101   Вызывает LeavesMap.Add(String, Leaf)
102   Если (String.Len() > MaxLeafLen)
104     Записывает в MaxLeafLen значение String.Len()
107 Возвращает Map
```

<a id="sym-304875"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 123 · function

```
TOptional<ELeafWidth> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 123–134

```
125 Объявляет — constexpr uint8 N = sizeof(GLiterals.Widths)/sizeof(GLiterals.Widths[0]);
126 Цикл — for (uint8 I = 0; I < N; ++I)
128   Если (String == GLiterals.Widths[I])
130     Возвращает ELeafWidth{ I }
133 Возвращает NullOpt
```

<a id="sym-304876"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 139 · function

```
TOptional<T> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 139–146

```
141 Объявляет — const char* First = reinterpret_cast<const char*>(String.GetData());
142 Объявляет — const char* Last = First + String.Len();
143 Объявляет — T Out;
144 Объявляет — std::from_chars_result Result = std::from_chars(First, Last, Out, 10);
145 Возвращает Result.ec == std::errc{} ? Out : TOptional<T>{ NullOpt }
```

<a id="sym-304877"></a>

## PlainProps::ParseHex

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 149 · function

```
TOptional<T> PlainProps::ParseHex(FUtf8StringView String)
```

AST · строки 149–156

```
151 Объявляет — const char* First = reinterpret_cast<const char*>(String.GetData());
152 Объявляет — const char* Last = First + String.Len();
153 Объявляет — T Out;
154 Объявляет — std::from_chars_result Result = std::from_chars(First, Last, Out, 16);
155 Возвращает Result.ec == std::errc{} ? Out : TOptional<T>{ NullOpt }
```

<a id="sym-304878"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 159 · function

```
TOptional<T> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 159–166

```
161 Объявляет — const char* First = reinterpret_cast<const char*>(String.GetData());
162 Объявляет — const char* Last = First + String.Len();
163 Объявляет — T Out;
164 Объявляет — std::from_chars_result Result = std::from_chars(First, Last, Out, std::chars_format::general);
165 Возвращает Result.ec == std::errc{} ? Out : TOptional<T>{ NullOpt }
```

<a id="sym-304879"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 169 · function

```
TOptional<bool> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 169–180

```
171 Если (String == GLiterals.True)
173   Возвращает true
175 Если (String == GLiterals.False)
177   Возвращает false
179 Возвращает NullOpt
```

<a id="sym-304880"></a>

## PlainProps::ParseCodepoint4

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 182 · function

```
TOptional<uint32> PlainProps::ParseCodepoint4(FUtf8StringView HexString)
```

AST · строки 182–208

```
184 Вызывает check(HexString.Len() == 4)
185 Объявляет — uint32 Codepoint = 0;
186 Цикл — for (int32 I = 0; I < 4; ++I)
188   Обновляет Codepoint операцией <<= с 4
189   Объявляет — UTF8CHAR C = HexString[I];
190   Если (C >= '0' && C <= '9')
192     Обновляет Codepoint операцией += с C - '0'
194   Иначе
194     Если (C >= 'a' && C <= 'f')
196       Обновляет Codepoint операцией += с C + 10 - 'a'
198     Иначе
198       Если (C >= 'A' && C <= 'F')
200         Обновляет Codepoint операцией += с C + 10 - 'A'
202       Иначе
204         Возвращает NullOpt
207 Возвращает Codepoint
```

<a id="sym-304881"></a>

## PlainProps::GrabEscapedCodepoint

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 215 · function

```
TOptional<uint32> PlainProps::GrabEscapedCodepoint(FUtf8StringView & String)
```

AST · строки 215–255

```
217 Если (String.Len() < 2)
219   Возвращает NullOpt
221 Объявляет — const UTF8CHAR* C = String.GetData();
222 Если (*C++ != '\\')
224   Возвращает NullOpt
226 Объявляет — int32 Len = 2;
227 Объявляет — TOptional<uint32> Codepoint;
228 Выбор ветви — switch (*C)
230   Ветка '"'
230     Записывает в Codepoint значение *C
230     Выходит из ближайшего цикла или switch — break;
231   Ветка '\\'
231     Записывает в Codepoint значение *C
231     Выходит из ближайшего цикла или switch — break;
232   Ветка 'b'
232     Записывает в Codepoint значение '\b'
232     Выходит из ближайшего цикла или switch — break;
233   Ветка 'f'
233     Записывает в Codepoint значение '\f'
233     Выходит из ближайшего цикла или switch — break;
234   Ветка 'n'
234     Записывает в Codepoint значение '\n'
234     Выходит из ближайшего цикла или switch — break;
235   Ветка 'r'
235     Записывает в Codepoint значение '\r'
235     Выходит из ближайшего цикла или switch — break;
236   Ветка 't'
236     Записывает в Codepoint значение '\t'
236     Выходит из ближайшего цикла или switch — break;
237   Ветка 'u'
238     Если (String.Len() >= 6)
240       Если ((Codepoint = ParseCodepoint4(String.Mid(2, 4))))
242         Записывает в Len значение 6
243         Выходит из ближайшего цикла или switch — break;
246   Ветка default
247     Вызывает checkf(false, TEXT("Invalid escape sequence '%s'"), *Print(String))
248     Выходит из ближайшего цикла или switch — break;
250 Если (Codepoint)
252   Вызывает String.RightChopInline(Len)
254 Возвращает Codepoint
```

<a id="sym-304882"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 258 · function

```
TOptional<char8_t> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 258–272

```
260 Если (String.Len() == 1 && String[0] <= 127)
262   Возвращает static_cast<char8_t>(String[0])
264 Если (TOptional<uint32> Codepoint = GrabEscapedCodepoint(String))
266   Если (Codepoint.GetValue() <= 127)
268     Возвращает static_cast<char8_t>(Codepoint.GetValue())
271 Возвращает NullOpt
```

<a id="sym-304883"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 275 · function

```
TOptional<char16_t> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 275–295

```
277 Если (String.Len() == 1 && String[0] <= 127)
279   Возвращает static_cast<char16_t>(String[0])
281 Если (TOptional<uint32> Codepoint = GrabEscapedCodepoint(String))
283   Если (Codepoint.GetValue() <= 0xFFFF)
285     Возвращает static_cast<char16_t>(Codepoint.GetValue())
288 Объявляет — UTF16CHAR Dest;
289 Если (UTF16CHAR* DestEnd = FPlatformString::Convert(&Dest, 1, String.GetData(), String.Len()))
291   Вызывает check(DestEnd == &Dest + 1)
292   Возвращает static_cast<char16_t>(Dest)
294 Возвращает NullOpt
```

<a id="sym-304884"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 298 · function

```
TOptional<char32_t> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 298–314

```
300 Если (String.Len() == 1 && String[0] <= 127)
302   Возвращает static_cast<char32_t>(String[0])
304 Если (TOptional<uint32> Codepoint = GrabEscapedCodepoint(String))
306   Если (Codepoint.GetValue() <= 0xFFFF)
308     Возвращает static_cast<char32_t>(Codepoint.GetValue())
312 Вызывает checkf(false, TEXT("Missing conversion from UTF8CHAR to UTF32CHAR"))
313 Возвращает NullOpt
```

<a id="sym-304885"></a>

## PlainProps::PeekIsColon

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 332 · function

```
bool PlainProps::PeekIsColon(FUtf8StringView View)
```

AST · строки 332–332

```
332 Возвращает *View.GetData() == ':'
```

<a id="sym-304886"></a>

## PlainProps::IsRangeTokenLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 333 · function

```
bool PlainProps::IsRangeTokenLine(FUtf8StringView View)
```

AST · строки 333–333

```
333 Возвращает *View.GetData() == '-'
```

<a id="sym-304887"></a>

## PlainProps::IsEmptyOrCommentLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 334 · function

```
bool PlainProps::IsEmptyOrCommentLine(FUtf8StringView View)
```

AST · строки 334–334

```
334 Возвращает View.IsEmpty() || *View.GetData() == '#'
```

<a id="sym-304888"></a>

## PlainProps::TokenizeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 338 · function

```
bool PlainProps::TokenizeType(FTypeTokens & Out,FUtf8StringView & String)
```

AST · строки 338–412

```
340 Вызывает check(String != GLiterals.Dynamic)
343 Объявляет — FUtf8StringView Typename = FAsciiSet::FindPrefixWithout(String, ParameterSet);
344 Если (int32 Len = Typename.Len())
346   Объявляет — FUtf8StringView Scope = FAsciiSet::FindPrefixWithout(Typename, ScopeSet);
347   Цикл с условием — while (Scope.Len() < Typename.Len())
349     Вызывает Out.Scopes.Add(Scope)
350     Вызывает Typename.RightChopInline(Scope.Len() + 1)
351     Записывает в Scope значение FAsciiSet::FindPrefixWithout(Typename, ScopeSet)
353   Вызывает String.RightChopInline(Len)
355 Записывает в Out.Typename значение Typename
358 Объявляет — UTF8CHAR OpenDelimiter{ };
359 Цикл с условием — while (String.Len() > 0)
361   Объявляет — UTF8CHAR C = String[0];
363   Если (OpenParameterSet.Contains(C))
365     Записывает в OpenDelimiter значение C
366     Вызывает String.RightChopInline(1)
367     Объявляет — FTypeTokens Param;
368     Если (!TokenizeType(Param, String))
370       Возвращает false
372     Вызывает Out.Parameters.Add(Param)
374   Иначе
374     Если (CloseParameterSet.Contains(C))
377       Если ((OpenDelimiter == '<' && C == '>') || (OpenDelimiter == '[' && C == ']'))
379         Вызывает String.RightChopInline(1)
381       Иначе
381         Если (OpenDelimiter)
383           Вызывает checkf(false, TEXT("Mismatched delimiter '%s'"), *Print(String))
384           Возвращает false
386       Возвращает true
388     Иначе
388       Если (C == ',')
390         Если (OpenDelimiter)
392           Вызывает String.RightChopInline(1)
393           Объявляет — FTypeTokens Param;
394           Если (!TokenizeType(Param, String))
396             Возвращает false
398           Вызывает Out.Parameters.Add(Param)
400         Иначе
402           Возвращает true
405       Иначе
407         Вызывает checkf(false, TEXT("Invalid or unexpected type character '%s'"), *Print(String))
408         Возвращает false
411 Возвращает true
```

<a id="sym-304889"></a>

## PlainProps::TokenizeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 414 · function

```
TOptional<FTypeTokens> PlainProps::TokenizeType(FUtf8StringView String)
```

AST · строки 414–422

```
416 Объявляет — FTypeTokens Out;
417 Если (TokenizeType(Out, String))
419   Возвращает MoveTemp(Out)
421 Возвращает NullOpt
```

<a id="sym-304890"></a>

## PlainProps::MakeType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 424 · function

```
FType PlainProps::MakeType(const FTypeTokens & TypeTokens,FTextIndexer & Names)
```

AST · строки 424–455

```
427 Объявляет — TArray<FType> Params;
428 Если (int32 Num = TypeTokens.Parameters.Num())
430   Вызывает Params.Reserve(Num)
431   Перебор — for (const FTypeTokens& Parameter : TypeTokens.Parameters)
433     Вызывает Params.Emplace(MakeType(Parameter, Names))
438 Объявляет — const FTypenameId TypenameId = Names.MakeTypename(TypeTokens.Typename);
439 Объявляет — FScopeId ScopeId = TypeTokens.Scopes.Num() ? Names.MakeScope(TypeTokens.Scopes[0]) : FScopeId{ NoId };
440 Перебор — for (const FUtf8StringView& Scope : MakeArrayView(TypeTokens.Scopes).RightChop(1))
442   Записывает в ScopeId значение Names.NestScope(ScopeId, Scope)
446 Если (Params.Num())
448   Если (TypeTokens.Typename.Len())
450     Возвращает Names.MakeParametricType({ ScopeId, TypenameId }, Params)
452   Возвращает Names.MakeAnonymousParametricType(Params)
454 Возвращает { ScopeId, TypenameId }
```

<a id="sym-304891"></a>

## PlainProps::ParseEnumValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 460 · function

```
void PlainProps::ParseEnumValue(FUtf8StringView String,T & OutValue,const FParsedEnumSchema & Schema,const FTextIndexer & Names)
```

AST · строки 460–499

```
466 Записывает в OutValue значение 0
468 Если (String == GLiterals.UnsetFlagEnum)
470   Завершает вызов без значения
473 Цикл с условием — while (!String.IsEmpty())
475   Объявляет — static constexpr FAsciiSet Separators(" |");
477   Записывает в String значение FAsciiSet::TrimPrefixWith(String, Separators)
478   Объявляет — FUtf8StringView Element = FAsciiSet::FindPrefixWithout(String, Separators);
479   Вызывает check(!Element.IsEmpty())
481   Записывает в String значение String.Mid(Element.Len())
483   Объявляет — bool bEnumeratorFound = false;
484   Перебор — for (const auto& [Name, Constant] : Schema.Enumerators)
486     Объявляет — FUtf8StringView NameView = Names.ResolveName(Name);
487     Если (NameView != Element)
489       Переходит к следующей итерации — continue;
492     Обновляет OutValue операцией |= с Constant
493     Записывает в bEnumeratorFound значение true
494     Выходит из ближайшего цикла или switch — break;
497   Вызывает checkf(bEnumeratorFound, TEXT("Unable to match enumerator '%.*hs'"), String.Len(), String.GetData())
```

<a id="sym-304892"></a>

## PlainProps::FMarkupTokenizer::~FMarkupTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 516 · prototype

```
PlainProps::FMarkupTokenizer::~FMarkupTokenizer()
```

Явное объявление · строки 516–516

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-304893"></a>

## PlainProps::FMarkupTokenizer::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 517 · prototype

```
bool PlainProps::FMarkupTokenizer::HasMore() const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-304894"></a>

## PlainProps::FMarkupTokenizer::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 518 · prototype

```
TOptional<FToken> PlainProps::FMarkupTokenizer::GrabToken()
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-304895"></a>

## PlainProps::FMarkupTokenizer::GetLastError

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 521 · prototype

```
FUtf8StringView PlainProps::FMarkupTokenizer::GetLastError() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304900)

Комментарий исходника

```
PP-TEXT: GetLastError is a very temporary API while errors are unexpected
```

<a id="sym-304896"></a>

## PlainProps::FMarkupTokenizer::FMarkupTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 524 · prototype

```
PlainProps::FMarkupTokenizer::FMarkupTokenizer(FUtf8StringView InStringView)
```

[Разбор связанной реализации](symbols-0305.md#sym-304899)

<a id="sym-304897"></a>

## PlainProps::FMarkupTokenizer::ReadOneLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 525 · prototype

```
FLineInfo PlainProps::FMarkupTokenizer::ReadOneLine()
```

[Разбор связанной реализации](symbols-0305.md#sym-304901)

<a id="sym-304898"></a>

## PlainProps::FMarkupTokenizer::SetLastError

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 526 · prototype

```
void PlainProps::FMarkupTokenizer::SetLastError(FUtf8StringView Message,FUtf8StringView Context)
```

[Разбор связанной реализации](symbols-0305.md#sym-304902)

<a id="sym-304899"></a>

## PlainProps::FMarkupTokenizer::FMarkupTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 534 · function

```
PlainProps::FMarkupTokenizer::FMarkupTokenizer(FUtf8StringView InStringView)
```

AST · строки 534–537

```
535 Инициализирует — : ReadView(InStringView)
536 Пустое тело функции.
```

<a id="sym-304900"></a>

## PlainProps::FMarkupTokenizer::GetLastError

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 539 · function

```
FUtf8StringView PlainProps::FMarkupTokenizer::GetLastError() const
```

AST · строки 539–542

```
541 Возвращает LastError
```

<a id="sym-304901"></a>

## PlainProps::FMarkupTokenizer::ReadOneLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 544 · function

```
FLineInfo PlainProps::FMarkupTokenizer::ReadOneLine()
```

AST · строки 544–566

```
546 Если (ReadView.IsEmpty())
548   Возвращает { .View = ReadView, .FullView = ReadView, .LineNumber = LineNumber, .EndOfFile = true }
556 Объявляет — const FUtf8StringView LeadingSpaces = FAsciiSet::FindPrefixWith(ReadView, WhitespaceSet);
557 Вызывает ReadView.RightChopInline(LeadingSpaces.Len())
559 Объявляет — const FUtf8StringView Line = FAsciiSet::FindPrefixWithout(ReadView, LinebreakSet);
560 Вызывает ReadView.RightChopInline(Line.Len())
562 Объявляет — const FUtf8StringView TrailingLineBreaks = FAsciiSet::FindPrefixWith(ReadView, LinebreakSet);
563 Вызывает ReadView.RightChopInline(TrailingLineBreaks.Len())
565 Возвращает { Line, Line, ++LineNumber, LeadingSpaces.Len() }
```

<a id="sym-304902"></a>

## PlainProps::FMarkupTokenizer::SetLastError

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 568 · function

```
void PlainProps::FMarkupTokenizer::SetLastError(FUtf8StringView Message,FUtf8StringView Context)
```

AST · строки 568–579

```
570 Вызывает LastError.Reset()
571 Если (Message.Len())
573   Вызывает LastError.Appendf("'%.*s' in line %u: '%.*s'", Message.Len(), Message.GetData(), LineNumber, Context.Len(), Context.GetData())
```

<a id="sym-304903"></a>

## PlainProps::FYamlTokenizer::FYamlTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 587 · prototype

```
PlainProps::FYamlTokenizer::FYamlTokenizer(FUtf8StringView InStringView)
```

[Разбор связанной реализации](symbols-0305.md#sym-304952)

<a id="sym-304904"></a>

## PlainProps::FYamlTokenizer::~FYamlTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 588 · prototype

```
PlainProps::FYamlTokenizer::~FYamlTokenizer()
```

[Разбор связанной реализации](symbols-0305.md#sym-304953)

<a id="sym-304905"></a>

## PlainProps::FYamlTokenizer::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 590 · function

```
bool PlainProps::FYamlTokenizer::HasMore() const
```

AST · строки 590–590

```
590 Возвращает ReadLine.EndOfFile == false || ScopeStack.Num() > 0
```

<a id="sym-304906"></a>

## PlainProps::FYamlTokenizer::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 591 · prototype

```
TOptional<FToken> PlainProps::FYamlTokenizer::GrabToken()
```

[Разбор связанной реализации](symbols-0305.md#sym-304955)

<a id="sym-304907"></a>

## PlainProps::FYamlTokenizer::GrabBeginDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 614 · prototype

```
TOptional<FToken> PlainProps::FYamlTokenizer::GrabBeginDocument()
```

[Разбор связанной реализации](symbols-0305.md#sym-304956)

<a id="sym-304908"></a>

## PlainProps::FYamlTokenizer::GrabTokenInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 615 · prototype

```
TOptional<FToken> PlainProps::FYamlTokenizer::GrabTokenInternal()
```

[Разбор связанной реализации](symbols-0305.md#sym-304959)

<a id="sym-304909"></a>

## PlainProps::FYamlTokenizer::PushScopeStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 617 · prototype

```
void PlainProps::FYamlTokenizer::PushScopeStack(EScope Scope)
```

[Разбор связанной реализации](symbols-0305.md#sym-304960)

<a id="sym-304910"></a>

## PlainProps::FYamlTokenizer::PopScopeStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 618 · prototype

```
FToken PlainProps::FYamlTokenizer::PopScopeStack()
```

[Разбор связанной реализации](symbols-0305.md#sym-304961)

<a id="sym-304911"></a>

## PlainProps::FYamlTokenizer::AdvanceReadLines

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 620 · prototype

```
void PlainProps::FYamlTokenizer::AdvanceReadLines()
```

[Разбор связанной реализации](symbols-0305.md#sym-304962)

<a id="sym-304912"></a>

## PlainProps::FTokenReader::FTokenReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 636 · function

```
PlainProps::FTokenReader::FTokenReader(TConstArrayView64<FToken> Tokens)
```

AST · строки 636–639

```
637 Инициализирует — : It(Tokens.GetData()) , End(Tokens.GetData() + Tokens.Num())
639 Пустое тело функции.
```

<a id="sym-304913"></a>

## PlainProps::FTokenReader::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 641 · function

```
bool PlainProps::FTokenReader::HasMore() const
```

Результат определяет оператор < для левого операнда It и правого операнда End.

AST · строки 641–641

```
641 Возвращает It < End
```

<a id="sym-304914"></a>

## PlainProps::FTokenReader::Peek

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 642 · function

```
const FToken * PlainProps::FTokenReader::Peek() const
```

AST · строки 642–642

```
642 Вызывает check(It < End)
642 Возвращает It
```

<a id="sym-304915"></a>

## PlainProps::FTokenReader::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 643 · function

```
FToken PlainProps::FTokenReader::GrabToken()
```

AST · строки 643–643

```
643 Вызывает check(It < End)
643 Возвращает *It++
```

<a id="sym-304916"></a>

## PlainProps::FTokenReader::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 644 · function

```
FToken PlainProps::FTokenReader::GrabToken(EToken Token)
```

AST · строки 644–644

```
644 Вызывает check(It->Token == Token)
644 Возвращает GrabToken()
```

<a id="sym-304917"></a>

## PlainProps::FScopedTokenReader::FScopedTokenReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 650 · function

```
PlainProps::FScopedTokenReader::FScopedTokenReader(FTokenReader & InTokens)
```

AST · строки 650–652

```
651 Инициализирует — : Tokens(InTokens), Depth(InTokens.Peek()->Depth)
652 Пустое тело функции.
```

<a id="sym-304918"></a>

## PlainProps::FScopedTokenReader::FScopedTokenReader

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 654 · function

```
PlainProps::FScopedTokenReader::FScopedTokenReader(FTokenReader & InTokens,FToken ParentToken)
```

AST · строки 654–656

```
655 Инициализирует — : Tokens(InTokens), Depth(ParentToken.Depth + 1)
656 Пустое тело функции.
```

<a id="sym-304919"></a>

## PlainProps::FScopedTokenReader::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 658 · function

```
bool PlainProps::FScopedTokenReader::HasMore() const
```

AST · строки 658–658

```
658 Возвращает Tokens.Peek()->Depth >= Depth
```

<a id="sym-304920"></a>

## PlainProps::FScopedTokenReader::GetDepth

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 659 · function

```
uint16 PlainProps::FScopedTokenReader::GetDepth() const
```

AST · строки 659–659

```
659 Возвращает Depth
```

<a id="sym-304921"></a>

## PlainProps::FScopedTokenReader::GetTokens

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 660 · function

```
FTokenReader & PlainProps::FScopedTokenReader::GetTokens()
```

Границы Ctags · строки 660–660

```
660 Возвращает Tokens
```

<a id="sym-304922"></a>

## PlainProps::FScopedTokenReader::Peek

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 661 · function

```
const FToken * PlainProps::FScopedTokenReader::Peek() const
```

Возвращает результат Tokens.Peek без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–661

```
661 Возвращает Tokens.Peek()
```

<a id="sym-304923"></a>

## PlainProps::FScopedTokenReader::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 662 · function

```
FToken PlainProps::FScopedTokenReader::GrabToken()
```

AST · строки 662–662

```
662 Вызывает check(HasMore())
662 Возвращает Tokens.GrabToken()
```

<a id="sym-304924"></a>

## PlainProps::FScopedTokenReader::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 663 · function

```
FToken PlainProps::FScopedTokenReader::GrabToken(EToken Token)
```

Возвращает результат Tokens.GrabToken с аргументами Token. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–663

```
663 Возвращает Tokens.GrabToken(Token)
```

<a id="sym-304925"></a>

## PlainProps::FEnumSchemaParser::FEnumSchemaParser

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 675 · function

```
PlainProps::FEnumSchemaParser::FEnumSchemaParser(FTokenReader & InTokens,FTextIndexer & InNames,FEnumDeclarations & InEnums)
```

AST · строки 675–679

```
676 Инициализирует — : ScopedReader(InTokens) , Names(InNames) , Declarations(InEnums)
679 Пустое тело функции.
```

<a id="sym-304926"></a>

## PlainProps::FEnumSchemaParser::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 681 · function

```
bool PlainProps::FEnumSchemaParser::HasMore() const
```

Возвращает результат ScopedReader.HasMore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–681

```
681 Возвращает ScopedReader.HasMore()
```

<a id="sym-304927"></a>

## PlainProps::FEnumSchemaParser::ParseEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 683 · prototype

```
bool PlainProps::FEnumSchemaParser::ParseEnumSchema(FParsedEnumSchema & Out)
```

[Разбор связанной реализации](symbols-0305.md#sym-304990)

<a id="sym-304928"></a>

## PlainProps::FEnumSchemaParser::DeclareEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 686 · prototype

```
FParsedEnumSchema PlainProps::FEnumSchemaParser::DeclareEnumSchema(const FTypeTokens & TypeTokens,EEnumMode Mode,ELeafWidth Width,TConstArrayView<FUtf8StringView> ConstantNames,TConstArrayView<uint64> ConstantValues)
```

[Разбор связанной реализации](symbols-0305.md#sym-304991)

<a id="sym-304929"></a>

## PlainProps::FStructSchemaParser::FStructSchemaParser

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 703 · function

```
PlainProps::FStructSchemaParser::FStructSchemaParser(FTokenReader & InTokens,FTextIndexer & InNames,FStructDeclarations & InStructs,FParsedSchemas & InSchemas)
```

AST · строки 703–705

```
704 Инициализирует — : ScopedReader(InTokens), Names(InNames), Declarations(InStructs), Schemas(InSchemas)
705 Пустое тело функции.
```

<a id="sym-304930"></a>

## PlainProps::FStructSchemaParser::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 707 · function

```
bool PlainProps::FStructSchemaParser::HasMore() const
```

Возвращает результат ScopedReader.HasMore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–707

```
707 Возвращает ScopedReader.HasMore()
```

<a id="sym-304931"></a>

## PlainProps::FStructSchemaParser::ParseStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 709 · prototype

```
bool PlainProps::FStructSchemaParser::ParseStructSchema(FParsedStructSchema & Out)
```

[Разбор связанной реализации](symbols-0305.md#sym-304992)

<a id="sym-304932"></a>

## PlainProps::FStructSchemaParser::ParseMemberSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 712 · prototype

```
bool PlainProps::FStructSchemaParser::ParseMemberSchema(FParsedMemberSchema & Out,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304995)

<a id="sym-304933"></a>

## PlainProps::FStructSchemaParser::ParseMembersAndDeclare

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 714 · prototype

```
FParsedStructSchema PlainProps::FStructSchemaParser::ParseMembersAndDeclare(const FTypeTokens & TypeTokens,const TOptional<FTypeTokens> & ParsedSuper,uint16 Version,TConstArrayView<FUtf8StringView> MemberNames,TConstArrayView<FUtf8StringView> MemberTypes)
```

[Разбор связанной реализации](symbols-0305.md#sym-304993)

<a id="sym-304934"></a>

## PlainProps::FMemberParser::FMemberParser

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 732 · prototype

```
PlainProps::FMemberParser::FMemberParser(FScratchAllocator & InScratch,const FParsedStructSchema & Schema,FScopedTokenReader InMemberTokens,FTextIndexer & InNames,FParseDeclarations & InTypes,FParsedSchemas & InSchemas)
```

[Разбор связанной реализации](symbols-0305.md#sym-304996)

<a id="sym-304935"></a>

## PlainProps::FMemberParser::ParseMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 740 · prototype

```
FBuiltStruct * PlainProps::FMemberParser::ParseMembers(FDeclId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304997)

<a id="sym-304936"></a>

## PlainProps::FMemberParser::GetDebug

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 743 · function

```
FDebugIds PlainProps::FMemberParser::GetDebug() const
```

Возвращает результат FDebugIds с аргументами Names. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает FDebugIds(Names)
```

<a id="sym-304937"></a>

## PlainProps::FMemberParser::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 744 · function

```
bool PlainProps::FMemberParser::HasMore() const
```

Возвращает результат MemberTokens.HasMore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает MemberTokens.HasMore()
```

<a id="sym-304938"></a>

## PlainProps::FMemberParser::PeekKind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 745 · prototype

```
bool PlainProps::FMemberParser::PeekKind(EMemberKind & MemberKind) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304998)

<a id="sym-304939"></a>

## PlainProps::FMemberParser::ParseAll

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 746 · prototype

```
bool PlainProps::FMemberParser::ParseAll()
```

[Разбор связанной реализации](symbols-0305.md#sym-304999)

<a id="sym-304940"></a>

## PlainProps::FMemberParser::ParseLeaf

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 747 · prototype

```
bool PlainProps::FMemberParser::ParseLeaf()
```

[Разбор связанной реализации](symbols-0306.md#sym-305004)

<a id="sym-304941"></a>

## PlainProps::FMemberParser::ParseStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 748 · prototype

```
bool PlainProps::FMemberParser::ParseStruct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305005)

<a id="sym-304942"></a>

## PlainProps::FMemberParser::ParseRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 749 · prototype

```
bool PlainProps::FMemberParser::ParseRange()
```

[Разбор связанной реализации](symbols-0306.md#sym-305006)

<a id="sym-304943"></a>

## PlainProps::FMemberParser::AdvanceToNextMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 751 · prototype

```
bool PlainProps::FMemberParser::AdvanceToNextMember()
```

[Разбор связанной реализации](symbols-0306.md#sym-305007)

<a id="sym-304944"></a>

## PlainProps::FMemberParser::ParseDynamicStructType

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 752 · prototype

```
FDeclId PlainProps::FMemberParser::ParseDynamicStructType()
```

[Разбор связанной реализации](symbols-0306.md#sym-305008)

<a id="sym-304945"></a>

## PlainProps::FMemberParser::BuildAndReset

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 754 · prototype

```
FBuiltStruct * PlainProps::FMemberParser::BuildAndReset(FDeclId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305009)

<a id="sym-304946"></a>

## PlainProps::FMemberParser::ParseLeaves

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 756 · prototype

```
FTypedRange PlainProps::FMemberParser::ParseLeaves(const FMemberSchema & RangeSchema,FScopedTokenReader RangeTokens)
```

[Разбор связанной реализации](symbols-0306.md#sym-305013)

<a id="sym-304947"></a>

## PlainProps::FMemberParser::ParseStructs

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 757 · prototype

```
FTypedRange PlainProps::FMemberParser::ParseStructs(const FMemberSchema & RangeSchema,FScopedTokenReader RangeTokens)
```

[Разбор связанной реализации](symbols-0306.md#sym-305014)

<a id="sym-304948"></a>

## PlainProps::FMemberParser::ParseRanges

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 758 · prototype

```
FTypedRange PlainProps::FMemberParser::ParseRanges(const FMemberSchema & RangeSchema,FScopedTokenReader RangeTokens)
```

[Разбор связанной реализации](symbols-0306.md#sym-305015)

<a id="sym-304949"></a>

## PlainProps::FMemberParser::ParseRangeInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 760 · prototype

```
FTypedRange PlainProps::FMemberParser::ParseRangeInternal(const FMemberSchema & RangeSchema)
```

[Разбор связанной реализации](symbols-0306.md#sym-305017)

<a id="sym-304950"></a>

## PlainProps::FMemberParser::ParseMembersInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 762 · prototype

```
FBuiltStruct * PlainProps::FMemberParser::ParseMembersInternal(FStructType StructType,FDeclId Id,FScopedTokenReader InnerTokens)
```

[Разбор связанной реализации](symbols-0306.md#sym-305018)

<a id="sym-304951"></a>

## PlainProps::FMemberParser::ParseUnicodeLeafValueAsRange

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 767 · prototype

```
FTypedRange PlainProps::FMemberParser::ParseUnicodeLeafValueAsRange(ESizeType NumType,FUnpackedLeafType Leaf,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0306.md#sym-305020)

<a id="sym-304952"></a>

## PlainProps::FYamlTokenizer::FYamlTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 788 · function

```
PlainProps::FYamlTokenizer::FYamlTokenizer(FUtf8StringView InStringView)
```

AST · строки 788–793

```
789 Инициализирует — : FMarkupTokenizer(InStringView)
791 Вызывает AdvanceReadLines()
792 Вызывает AdvanceReadLines()
```

<a id="sym-304953"></a>

## PlainProps::FYamlTokenizer::~FYamlTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 795 · function

```
PlainProps::FYamlTokenizer::~FYamlTokenizer()
```

AST · строки 795–798

```
797 Вызывает checkf(!HasMore(), TEXT("FYamlTokenizer has ungrabbed tokens"))
```

<a id="sym-304954"></a>

## PlainProps::StealToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 800 · function

```
FToken PlainProps::StealToken(TOptional<FToken> & Opt)
```

AST · строки 800–805

```
802 Объявляет — FToken Token = Opt.GetValue();
803 Вызывает Opt.Reset()
804 Возвращает Token
```

<a id="sym-304955"></a>

## PlainProps::FYamlTokenizer::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 807 · function

```
TOptional<FToken> PlainProps::FYamlTokenizer::GrabToken()
```

AST · строки 807–830

```
809 Если (ScopeStack.IsEmpty())
811   Возвращает GrabBeginDocument()
814 Если (CachedToken.IsSet())
816   Возвращает StealToken(CachedToken)
820 Если (ReadLine.NumSpaces < ScopeStack.Last().NumSpaces || ReadLine.EndOfFile)
822   Возвращает PopScopeStack()
825 Объявляет — TOptional<FToken> Result = GrabTokenInternal();
827 Вызывает AdvanceReadLines()
829 Возвращает Result
```

<a id="sym-304956"></a>

## PlainProps::FYamlTokenizer::GrabBeginDocument

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 832 · function

```
TOptional<FToken> PlainProps::FYamlTokenizer::GrabBeginDocument()
```

AST · строки 832–847

```
834 Если (ReadLine.EndOfFile)
836   Возвращает NullOpt
838 Объявляет — FUtf8StringView View;
839 Если (ReadLine.FullView.StartsWith("---"))
841   Записывает в View значение ReadLine.FullView
842   Вызывает AdvanceReadLines()
844 Вызывает check(ScopeStack.IsEmpty())
845 Вызывает ScopeStack.Emplace(EScope::Document)
846 Возвращает FToken{ EToken::BeginDocument, /*Depth*/ 0, View }
```

<a id="sym-304957"></a>

## PlainProps::GrabTokenFromLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 849 · function

```
FUtf8StringView PlainProps::GrabTokenFromLine(FLineInfo & Line)
```

AST · строки 849–901

```
851 Если (SingleQuoteSet.Contains(*Line.View.GetData()))
853   Вызывает Line.View.RightChopInline(1)
855   Объявляет — const FUtf8StringView Token = FAsciiSet::FindPrefixWithout(Line.View, SingleQuoteSet);
856   Вызывает Line.View.RightChopInline(Token.Len())
858   Вызывает check(SingleQuoteSet.Contains(*Line.View.GetData()))
859   Вызывает Line.View.RightChopInline(1)
861   Объявляет — const FUtf8StringView Skip = FAsciiSet::FindPrefixWith(Line.View, WhitespaceSet);
862   Вызывает Line.View.RightChopInline(Skip.Len())
864   Возвращает Token
866 Иначе
866   Если (DoubleQuoteSet.Contains(*Line.View.GetData()))
868     Вызывает Line.View.RightChopInline(1)
869     Объявляет — int32 Len = 0;
870     Объявляет — const UTF8CHAR* Start = Line.View.GetData();
872     Объявляет — FUtf8StringView Part = FAsciiSet::FindPrefixWithout(Line.View, DoubleQuoteSet);
873     Вызывает Line.View.RightChopInline(Part.Len())
874     Обновляет Len операцией += с Part.Len()
878     Объявляет — FUtf8StringView PartEscapeSuffix = FAsciiSet::FindSuffixWith(Part, BackslashSet);
879     Цикл с условием — while ((PartEscapeSuffix.Len() % 2))
881       Вызывает check(DoubleQuoteSet.Contains(*Line.View.GetData()))
882       Вызывает Line.View.RightChopInline(1)
883       Обновляет Len операцией += с 1
885       Записывает в Part значение FAsciiSet::FindPrefixWithout(Line.View, DoubleQuoteSet)
886       Вызывает Line.View.RightChopInline(Part.Len())
887       Обновляет Len операцией += с Part.Len()
889       Записывает в PartEscapeSuffix значение FAsciiSet::FindSuffixWith(Part, BackslashSet)
892     Вызывает check(DoubleQuoteSet.Contains(*Line.View.GetData()))
893     Вызывает Line.View.RightChopInline(1)
895     Объявляет — const FUtf8StringView Skip = FAsciiSet::FindPrefixWith(Line.View, WhitespaceSet);
896     Вызывает Line.View.RightChopInline(Skip.Len())
898     Возвращает FUtf8StringView(Start, Len)
900 Возвращает {}
```

<a id="sym-304958"></a>

## PlainProps::GrabColonFromLine

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 903 · function

```
bool PlainProps::GrabColonFromLine(FLineInfo & Line)
```

AST · строки 903–915

```
905 Если (PeekIsColon(Line.View))
907   Вызывает Line.View.RightChopInline(1)
909   Объявляет — const FUtf8StringView Skip = FAsciiSet::FindPrefixWith(Line.View, WhitespaceSet);
910   Вызывает Line.View.RightChopInline(Skip.Len())
912   Возвращает true
914 Возвращает false
```

<a id="sym-304959"></a>

## PlainProps::FYamlTokenizer::GrabTokenInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 917 · function

```
TOptional<FToken> PlainProps::FYamlTokenizer::GrabTokenInternal()
```

AST · строки 917–1004

```
919 Объявляет — const int32 TokenDepth = ScopeStack.Num();
920 Объявляет — TOptional<FToken> ParsedToken;
921 Объявляет — FUtf8StringView Error;
924 Объявляет — FUtf8StringView FirstToken = GrabTokenFromLine(ReadLine);
925 Объявляет — const bool HasColon = !FirstToken.IsEmpty() && GrabColonFromLine(ReadLine);
926 Объявляет — FUtf8StringView SecondToken = HasColon ? GrabTokenFromLine(ReadLine) : FUtf8StringView{};
929 Если (SecondToken.GetData() != nullptr)
931   Если (FirstToken.Len() > 0)
933     Вызывает ParsedToken.Emplace(EToken::LeafId, TokenDepth, FirstToken)
934     Вызывает CachedToken.Emplace(EToken::LeafValue, TokenDepth, SecondToken)
936   Иначе
938     Записывает в Error значение UTF8TEXTVIEW("EmptyLeafId")
942 Иначе
942   Если (FirstToken.GetData() != nullptr && !HasColon)
944     Если (FirstToken.Len() > 0)
946       Вызывает ParsedToken.Emplace(EToken::Leaf, TokenDepth, FirstToken)
948     Иначе
950       Записывает в Error значение UTF8TEXTVIEW("EmptyValue")
957   Иначе
957     Если (*ReadLine.View.GetData() == '{')
959       Вызывает ParsedToken.Emplace(EToken::BeginStruct, TokenDepth, FirstToken)
960       Вызывает CachedToken.Emplace(EToken::EndStruct, TokenDepth, ReadLine.View)
963     Иначе
963       Если (*ReadLine.View.GetData() == '[')
965         Вызывает ParsedToken.Emplace(EToken::BeginRange, TokenDepth, FirstToken)
966         Вызывает CachedToken.Emplace(EToken::EndRange, TokenDepth, ReadLine.View)
969       Иначе
969         Если (*ReadLine.View.GetData() == '.')
971           Если (ReadLine.NumSpaces == 0 && ReadLine.View.StartsWith("..."))
973             Вызывает ParsedToken.Emplace(PopScopeStack())
975           Иначе
977             Записывает в Error значение UTF8TEXTVIEW("InvalidEndDocument")
981         Иначе
981           Если (NextLine.NumSpaces > ReadLine.NumSpaces)
983             Если (*ReadLine.View.GetData() == '\n' || *ReadLine.View.GetData() == '#')
985               Объявляет — const EToken Token = NextLine.HasRangeToken ? EToken::BeginRange : EToken::BeginStruct;
986               Объявляет — const EScope Scope = NextLine.HasRangeToken ? EScope::Range : EScope::Struct;
987               Вызывает ParsedToken.Emplace(Token, TokenDepth, FirstToken)
988               Вызывает PushScopeStack(Scope)
990             Иначе
992               Записывает в Error значение NextLine.HasRangeToken ? UTF8TEXTVIEW("InvalidRange") : UTF8TEXTVIEW("InvalidStruct")
995           Иначе
997             Записывает в Error значение UTF8TEXTVIEW("UnknownToken")
1000 Вызывает check(ParsedToken.IsSet() == Error.IsEmpty())
1002 Вызывает SetLastError(Error, ReadLine.View)
1003 Возвращает ParsedToken
```

<a id="sym-304960"></a>

## PlainProps::FYamlTokenizer::PushScopeStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1006 · function

```
void PlainProps::FYamlTokenizer::PushScopeStack(EScope Scope)
```

Передаёт управление ScopeStack.Emplace с аргументами Scope, NextLine.NumSpaces. Сам вызов записан как отдельная инструкция.

AST · строки 1006–1009

```
1008 Вызывает ScopeStack.Emplace(Scope, NextLine.NumSpaces)
```

<a id="sym-304961"></a>

## PlainProps::FYamlTokenizer::PopScopeStack

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1011 · function

```
FToken PlainProps::FYamlTokenizer::PopScopeStack()
```

AST · строки 1011–1015

```
1013 Объявляет — FScopeInfo Last = ScopeStack.Pop(EAllowShrinking::No);
1014 Возвращает { ScopeEndTokens[static_cast<uint8>(Last.Scope)], IntCastChecked<uint16>(ScopeStack.Num()) }
```

<a id="sym-304962"></a>

## PlainProps::FYamlTokenizer::AdvanceReadLines

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1017 · function

```
void PlainProps::FYamlTokenizer::AdvanceReadLines()
```

AST · строки 1017–1034

```
1019 Записывает в ReadLine значение NextLine
1020 Записывает в NextLine значение ReadOneLine()
1022 Цикл с условием — while (IsEmptyOrCommentLine(NextLine.View) && !NextLine.EndOfFile)
1024   Записывает в NextLine значение ReadOneLine()
1027 Записывает в NextLine.HasRangeToken значение IsRangeTokenLine(NextLine.View)
1028 Если (NextLine.HasRangeToken)
1030   Вызывает NextLine.View.RightChopInline(NextLine.HasRangeToken)
1031   Объявляет — FUtf8StringView Skip = FAsciiSet::FindPrefixWith(NextLine.View, WhitespaceSet);
1032   Вызывает NextLine.View.RightChopInline(Skip.Len())
```

<a id="sym-304963"></a>

## PlainProps::FJsonTokenizer::FJsonTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1044 · prototype

```
PlainProps::FJsonTokenizer::FJsonTokenizer(FUtf8StringView InData)
```

[Разбор связанной реализации](symbols-0305.md#sym-304976)

<a id="sym-304964"></a>

## PlainProps::FJsonTokenizer::~FJsonTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1045 · prototype

```
PlainProps::FJsonTokenizer::~FJsonTokenizer()
```

[Разбор связанной реализации](symbols-0305.md#sym-304977)

<a id="sym-304965"></a>

## PlainProps::FJsonTokenizer::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1046 · prototype

```
bool PlainProps::FJsonTokenizer::HasMore() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304978)

<a id="sym-304966"></a>

## PlainProps::FJsonTokenizer::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1047 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::GrabToken()
```

[Разбор связанной реализации](symbols-0305.md#sym-304988)

<a id="sym-304967"></a>

## PlainProps::FJsonTokenizer::GrabTokenInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1071 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::GrabTokenInternal()
```

[Разбор связанной реализации](symbols-0305.md#sym-304987)

<a id="sym-304968"></a>

## PlainProps::FJsonTokenizer::SetLastError

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1072 · prototype

```
FToken PlainProps::FJsonTokenizer::SetLastError(FUtf8StringView Msg)
```

[Разбор связанной реализации](symbols-0305.md#sym-304980)

<a id="sym-304969"></a>

## PlainProps::FJsonTokenizer::AdvanceData

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1073 · prototype

```
void PlainProps::FJsonTokenizer::AdvanceData(uint32 ChopLength)
```

[Разбор связанной реализации](symbols-0305.md#sym-304979)

<a id="sym-304970"></a>

## PlainProps::FJsonTokenizer::ParseOpen

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1074 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseOpen()
```

[Разбор связанной реализации](symbols-0305.md#sym-304981)

<a id="sym-304971"></a>

## PlainProps::FJsonTokenizer::ParseClose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1075 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseClose()
```

[Разбор связанной реализации](symbols-0305.md#sym-304982)

<a id="sym-304972"></a>

## PlainProps::FJsonTokenizer::ParseKey

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1076 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseKey()
```

[Разбор связанной реализации](symbols-0305.md#sym-304983)

<a id="sym-304973"></a>

## PlainProps::FJsonTokenizer::ParseColon

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1077 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseColon()
```

[Разбор связанной реализации](symbols-0305.md#sym-304984)

<a id="sym-304974"></a>

## PlainProps::FJsonTokenizer::ParseValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1078 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseValue()
```

[Разбор связанной реализации](symbols-0305.md#sym-304985)

<a id="sym-304975"></a>

## PlainProps::FJsonTokenizer::ParseComma

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1079 · prototype

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseComma()
```

[Разбор связанной реализации](symbols-0305.md#sym-304986)

<a id="sym-304976"></a>

## PlainProps::FJsonTokenizer::FJsonTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1086 · function

```
PlainProps::FJsonTokenizer::FJsonTokenizer(FUtf8StringView InData)
```

AST · строки 1086–1094

```
1087 Инициализирует — : FMarkupTokenizer(InData)
1089 Вызывает Scopes.Emplace(FScopeInfo{ .Flags = Flag_AllowStruct, })
1093 Вызывает AdvanceData(0)
```

<a id="sym-304977"></a>

## PlainProps::FJsonTokenizer::~FJsonTokenizer

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1096 · function

```
PlainProps::FJsonTokenizer::~FJsonTokenizer()
```

AST · строки 1096–1100

```
1098 Вызывает check(!PendingToken.IsSet())
1099 Вызывает check(Scopes.IsEmpty())
```

<a id="sym-304978"></a>

## PlainProps::FJsonTokenizer::HasMore

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1102 · function

```
bool PlainProps::FJsonTokenizer::HasMore() const
```

AST · строки 1102–1105

```
1104 Возвращает !Scopes.IsEmpty()
```

<a id="sym-304979"></a>

## PlainProps::FJsonTokenizer::AdvanceData

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1107 · function

```
void PlainProps::FJsonTokenizer::AdvanceData(uint32 ChopLength)
```

AST · строки 1107–1130

```
1109 Вызывает Data.RightChopInline(ChopLength)
1110 Объявляет — FUtf8StringView Trim = FAsciiSet::FindPrefixWith(Data, WhitespaceSet);
1111 Вызывает Data.RightChopInline(Trim.Len())
1113 Если (!Data.IsEmpty())
1115   Завершает вызов без значения
1118 Объявляет — FLineInfo Line;
1119 Тело цикла — do
1121   Записывает в Line значение ReadOneLine()
1122   Если (Line.EndOfFile)
1124     Завершает вызов без значения
1119 Условие продолжения — (Line.View.IsEmpty())
1129 Записывает в Data значение Line.View
```

<a id="sym-304980"></a>

## PlainProps::FJsonTokenizer::SetLastError

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1132 · function

```
FToken PlainProps::FJsonTokenizer::SetLastError(FUtf8StringView Msg)
```

AST · строки 1132–1137

```
1134 Вызывает FMarkupTokenizer::SetLastError(Msg, Data)
1135 Вызывает Scopes.Reset()
1136 Возвращает FToken{ EToken::Invalid, 0 }
```

<a id="sym-304981"></a>

## PlainProps::FJsonTokenizer::ParseOpen

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1139 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseOpen()
```

AST · строки 1139–1189

```
1141 Объявляет — FScopeInfo& Last = Scopes.Last();
1143 Объявляет — int32 Char = Data[0];
1144 Если (Char == '[')
1146   Вызывает AdvanceData(1)
1148   Если ((Last.Flags & Flag_AllowRange) == 0)
1150     Возвращает SetLastError("Range not allowed here")
1153   Записывает в Last.Flags значение Flag_ExpectComma | Flag_AllowClose
1155   Вызывает Scopes.Emplace(FScopeInfo{ .Scope = EScope::Range, .Flags = Flag_ExpectValue | Flag_AllowClose, })
1159   Объявляет — uint16 Depth = uint16(Scopes.Num() - 1);
1161   Возвращает FToken{ EToken::BeginRange, Depth }
1164 Если (Char == '{')
1166   Вызывает check(Last.Flags & Flag_AllowStruct)
1168   Вызывает AdvanceData(1)
1170   Если (Last.Flags == Flag_AllowStruct)
1172     Вызывает check(Scopes.Num() == 1)
1173     Записывает в Last.Flags значение Flag_ExpectKey | Flag_AllowClose
1174     Возвращает FToken{ EToken::BeginDocument, 0 }
1177   Записывает в Last.Flags значение Flag_ExpectComma | Flag_AllowClose
1179   Вызывает Scopes.Emplace(FScopeInfo{ .Scope = EScope::Struct, .Flags = Flag_ExpectKey | Flag_AllowClose, })
1183   Объявляет — uint16 Depth = uint16(Scopes.Num() - 1);
1185   Возвращает FToken{ EToken::BeginStruct, Depth }
1188 Возвращает {}
```

<a id="sym-304982"></a>

## PlainProps::FJsonTokenizer::ParseClose

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1191 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseClose()
```

AST · строки 1191–1224

```
1193 Объявляет — int32 Char = Data[0];
1194 Если ((Char != ']') && (Char != '}'))
1196   Возвращает {}
1199 Объявляет — const FScopeInfo& Last = Scopes.Last();
1201 Если (Last.Flags & Flag_HasComma)
1203   Возвращает SetLastError("Trailing seperator")
1206 Объявляет — bool bValid = (Char == '}') & (Last.Scope != EScope::Range);
1207 Обновляет bValid операцией |= с (Char == ']') & (Last.Scope == EScope::Range)
1208 Если (!bValid)
1210   Возвращает SetLastError("Mismatched scope")
1213 Вызывает AdvanceData(1)
1215 Вызывает Scopes.Pop(EAllowShrinking::No)
1217 Объявляет — EToken Token = EToken::EndRange;
1218 Если (Char == '}')
1220   Записывает в Token значение (Scopes.IsEmpty()) ? EToken::EndDocument : EToken::EndStruct
1223 Возвращает FToken{ Token, uint16(Scopes.Num()) }
```

<a id="sym-304983"></a>

## PlainProps::FJsonTokenizer::ParseKey

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1226 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseKey()
```

AST · строки 1226–1245

```
1228 Объявляет — int32 Char = Data[0];
1229 Если (Char != '\"')
1231   Возвращает SetLastError("Key string expected")
1234 Объявляет — FLineInfo LineInfo = { .View = Data, };
1235 Объявляет — FUtf8StringView Key = GrabTokenFromLine(LineInfo);
1236 Если (Key.IsEmpty())
1238   Возвращает SetLastError("Empty key")
1241 Вызывает AdvanceData(Key.Len() + 2)
1243 Записывает в Scopes.Last().Flags значение Flag_ExpectColon
1244 Возвращает FToken{ EToken::LeafId, uint16(Scopes.Num()), Key }
```

<a id="sym-304984"></a>

## PlainProps::FJsonTokenizer::ParseColon

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1247 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseColon()
```

AST · строки 1247–1259

```
1249 Объявляет — int32 Char = Data[0];
1250 Если (Char != ':')
1252   Возвращает SetLastError("Key should be followed by a colon")
1255 Вызывает AdvanceData(1)
1257 Записывает в Scopes.Last().Flags значение Flag_ExpectValue
1258 Возвращает {}
```

<a id="sym-304985"></a>

## PlainProps::FJsonTokenizer::ParseValue

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1261 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseValue()
```

AST · строки 1261–1283

```
1263 Объявляет — int32 Char = Data[0];
1265 Если (TOptional<FToken> Token = ParseOpen(); Token.IsSet())
1267   Возвращает Token
1270 Если (Char != '\"')
1272   Возвращает SetLastError("Only string-type values are supported")
1275 Объявляет — FLineInfo LineInfo = { .View = Data, };
1276 Объявляет — FUtf8StringView Value = GrabTokenFromLine(LineInfo);
1277 Вызывает AdvanceData(Value.Len() + 2)
1279 Записывает в Scopes.Last().Flags значение Flag_ExpectComma | Flag_AllowClose
1281 Объявляет — EToken Token = (Scopes.Last().Scope == EScope::Range) ? EToken::Leaf : EToken::LeafValue;
1282 Возвращает FToken{ Token, uint16(Scopes.Num()), Value }
```

<a id="sym-304986"></a>

## PlainProps::FJsonTokenizer::ParseComma

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1285 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::ParseComma()
```

AST · строки 1285–1299

```
1287 Объявляет — int32 Char = Data[0];
1288 Если (Char != ',')
1290   Возвращает SetLastError("Comma separator expected")
1293 Вызывает AdvanceData(1)
1295 Объявляет — FScopeInfo& Last = Scopes.Last();
1296 Записывает в Last.Flags значение (Last.Scope == EScope::Range) ? Flag_ExpectValue : Flag_ExpectKey
1297 Обновляет Last.Flags операцией |= с Flag_HasComma
1298 Возвращает {}
```

<a id="sym-304987"></a>

## PlainProps::FJsonTokenizer::GrabTokenInternal

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1301 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::GrabTokenInternal()
```

AST с фрагментами · строки 1301–1346

```
1303 Если (Data.IsEmpty())
1305   Возвращает SetLastError("Encountered EOF")
1308 Если (Scopes.IsEmpty())
1310   Возвращает SetLastError("Unexpected token")
1313 Объявляет — static constexpr struct { uint32 Flag; TOptional<FToken> (FJsonTokenizer::*Method)(void); } Rota[] = { { Flag_AllowOpen, &FJsonTokenizer::ParseOpen }, { Flag_AllowClose, &FJsonTokenizer::ParseClose }, { Flag_ExpectComma, &FJsonTokenizer::ParseComma }, { Flag_ExpectKey, &FJsonTokenizer::ParseKey }, { Flag_ExpectColon, &FJsonTokenizer::ParseColon }, { Flag_ExpectValue, &FJsonTokenizer::ParseValue }, };
1325 Цикл — for (const FScopeInfo& Last = Scopes.Last();;)
1327   Перебор — for (const auto& [RotaFlag, Method] : Rota)
1329     Если (Last.Flags & RotaFlag)
1331       Если (TOptional<FToken> Token = (this->*Method)(); Token.IsSet())
1333         Возвращает Token
1338   Если (Last.Flags & (Flag_ExpectKey | Flag_ExpectValue))
1340     Переходит к следующей итерации — continue;
1343   Вызывает SetLastError("Parsing reached the unreachable")
1344   Возвращает {}
```

<a id="sym-304988"></a>

## PlainProps::FJsonTokenizer::GrabToken

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1348 · function

```
TOptional<FToken> PlainProps::FJsonTokenizer::GrabToken()
```

AST · строки 1348–1383

```
1350 Объявляет — TOptional<FToken> Token;
1351 Если (PendingToken.IsSet())
1353   Записывает в Token значение PendingToken.GetValue()
1354   Вызывает PendingToken.Reset()
1356 Иначе
1358   Записывает в Token значение GrabTokenInternal()
1361 Если (!Token.IsSet())
1361   Возвращает {}
1362 Если (Token->Token == EToken::Invalid)
1362   Возвращает {}
1363 Если (Token->Token != EToken::LeafId)
1363   Возвращает Token
1365 Объявляет — TOptional<FToken> NextToken = GrabTokenInternal();
1366 Если (NextToken.IsSet())
1368   Если (NextToken->Token == EToken::Invalid)
1370     Возвращает {}
1373   Если (NextToken->Token == EToken::BeginStruct || NextToken->Token == EToken::BeginRange)
1375     Записывает в NextToken->Str значение Token->Str
1376     Записывает в NextToken->Len значение Token->Len
1377     Возвращает NextToken
1381 Записывает в PendingToken значение NextToken
1382 Возвращает Token
```

<a id="sym-304989"></a>

## PlainProps::GrabToNextBeginStruct

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1389 · function

```
bool PlainProps::GrabToNextBeginStruct(FToken & Out,FScopedTokenReader & ScopedReader)
```

AST · строки 1389–1402

```
1391 Цикл с условием — while (ScopedReader.HasMore())
1393   Объявляет — FToken Token = ScopedReader.GrabToken();
1394   Если (Token.Depth == ScopedReader.GetDepth() && Token.Token == EToken::BeginStruct)
1396     Записывает в Out значение Token
1397     Возвращает true
1400 Вызывает check(!ScopedReader.HasMore())
1401 Возвращает false
```

<a id="sym-304990"></a>

## PlainProps::FEnumSchemaParser::ParseEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1404 · function

```
bool PlainProps::FEnumSchemaParser::ParseEnumSchema(FParsedEnumSchema & Out)
```

AST · строки 1404–1495

```
1406 Объявляет — FToken Token;
1407 Если (!GrabToNextBeginStruct(Token, ScopedReader))
1409   Возвращает false
1412 Объявляет — TOptional<FTypeTokens> TypeTokens = TokenizeType(Token.Value());
1413 Если (!TypeTokens)
1415   Вызывает checkf(false, TEXT("Invalid enum schema typename '%s'"), *Print(Token))
1416   Возвращает false
1420 Объявляет — TOptional<EEnumMode> Mode;
1421 Объявляет — TOptional<ELeafWidth> Width;
1422 Объявляет — uint16 TokenDepth = Token.Depth + 1;
1423 Цикл с условием — while (ScopedReader.Peek()->Depth == TokenDepth)
1425   Записывает в Token значение ScopedReader.GrabToken()
1426   Если (Token.Token == EToken::LeafId)
1428     Если (Token.Value() == UTF8TEXTVIEW("FlagMode"))
1430       Записывает в Token значение ScopedReader.GrabToken()
1431       Объявляет — TOptional<bool> FlagMode = Parse<bool>(Token.Value());
1432       Если (FlagMode.IsSet())
1434         Записывает в Mode значение FlagMode.GetValue() ? EEnumMode::Flag : EEnumMode::Flat
1436       Иначе
1438         Вызывает checkf(false, TEXT("Unknown value '%s' for enum flag mode"), *Print(Token))
1441     Иначе
1441       Если (Token.Value() == UTF8TEXTVIEW("Width"))
1443         Записывает в Token значение ScopedReader.GrabToken()
1444         Записывает в Width значение Parse<ELeafWidth>(Token.Value())
1445         Вызывает checkf(Width, TEXT("Unknown value '%s' for enum width"), *Print(Token))
1447       Иначе
1449         Вызывает checkf(false, TEXT("Unknown property '%s' for enum"), *Print(Token))
1450         Операция — (void)ScopedReader.GrabToken()
1453   Иначе
1453     Если (Token.Token == EToken::BeginStruct)
1455       Вызывает checkf(Token.Value() == GLiterals.Constants, TEXT("Invalid range '%s' for enum"), *Print(Token))
1457       Операция — ++TokenDepth
1458       Выходит из ближайшего цикла или switch — break;
1460     Иначе
1462       Вызывает checkf(false, TEXT("Invalid token %d '%s' for enum"), EnumToUnderlyingType(Token.Token), *Print(Token))
1467 Объявляет — TArray<FUtf8StringView, TInlineAllocator<64>> ConstantNames;
1468 Объявляет — TArray<uint64, TInlineAllocator<64>> ConstantValues;
1469 Цикл с условием — while (ScopedReader.Peek()->Depth == TokenDepth)
1471   Записывает в Token значение ScopedReader.GrabToken()
1472   Если (Token.Token == EToken::LeafId)
1475     Объявляет — FToken TokenValue = ScopedReader.GrabToken();
1476     Если (TOptional<uint64> ParsedValue = Parse<uint64>(TokenValue.Value()))
1478       Вызывает ConstantNames.Add(Token.Value())
1479       Вызывает ConstantValues.Add(ParsedValue.GetValue())
1481     Иначе
1483       Вызывает checkf(false, TEXT("Invalid value '%s' for enum constant '%s'"), *Print(TokenValue), *Print(Token))
1487   Иначе
1489     Вызывает checkf(false, TEXT("Invalid token %d '%s' in enum constants"), EnumToUnderlyingType(Token.Token), *Print(Token))
1493 Записывает в Out значение DeclareEnumSchema(TypeTokens.GetValue(), Mode.GetValue(), Width.GetValue(), ConstantNames, ConstantValues)
1494 Возвращает true
```

<a id="sym-304991"></a>

## PlainProps::FEnumSchemaParser::DeclareEnumSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1497 · function

```
FParsedEnumSchema PlainProps::FEnumSchemaParser::DeclareEnumSchema(const FTypeTokens & TypeTokens,EEnumMode Mode,ELeafWidth Width,TConstArrayView<FUtf8StringView> ConstantNames,TConstArrayView<uint64> ConstantValues)
```

AST · строки 1497–1517

```
1504 Объявляет — FType Type = MakeType(TypeTokens, Names);
1505 Объявляет — FEnumId Id = Names.IndexEnum(Type);
1507 Объявляет — TArray<FEnumerator, TInlineAllocator<64>> Enumerators;
1508 Вызывает Enumerators.Reserve(ConstantNames.Num())
1509 Цикл — for (int32 I = 0, N = ConstantNames.Num(); I < N; ++I)
1511   Вызывает Enumerators.Emplace(Names.MakeName(ConstantNames[I]), ConstantValues[I])
1514 Объявляет — const FEnumDeclaration& Decl = Declarations.Declare(Id, Type, Mode, Width, Enumerators, EEnumAliases::Strip);
1516 Возвращает { Id, Width, Decl.GetEnumerators() }
```

<a id="sym-304992"></a>

## PlainProps::FStructSchemaParser::ParseStructSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1521 · function

```
bool PlainProps::FStructSchemaParser::ParseStructSchema(FParsedStructSchema & Out)
```

AST · строки 1521–1597

```
1524 Объявляет — FToken Token;
1525 Если (!GrabToNextBeginStruct(Token, ScopedReader))
1527   Возвращает false
1530 Объявляет — TOptional<FTypeTokens> TypeTokens = TokenizeType(Token.Value());
1531 Если (!TypeTokens)
1533   Вызывает checkf(false, TEXT("Invalid struct schema typename '%s'"), *Print(Token))
1534   Возвращает false
1538 Объявляет — TOptional<FTypeTokens> ParsedSuper;
1539 Объявляет — uint16 TokenDepth = Token.Depth + 1;
1540 Объявляет — uint16 Version = 0;
1541 Цикл с условием — while (ScopedReader.Peek()->Depth == TokenDepth)
1543   Записывает в Token значение ScopedReader.GrabToken()
1544   Если (Token.Token == EToken::LeafId)
1546     Если (Token.Value() == GLiterals.Version)
1548       Записывает в Token значение ScopedReader.GrabToken()
1549       Записывает в Version значение *Parse<uint16>(Token.Value())
1551     Иначе
1551       Если (Token.Value() == GLiterals.DeclaredSuper)
1553         Записывает в Token значение ScopedReader.GrabToken()
1554         Записывает в ParsedSuper значение TokenizeType(Token.Value())
1555         Вызывает checkf(ParsedSuper, TEXT("Invalid typename '%s' for declared super"), *Print(Token))
1557       Иначе
1559         Вызывает checkf(false, TEXT("Unknown property '%s' for struct"), *Print(Token))
1560         Операция — (void)ScopedReader.GrabToken()
1563   Иначе
1563     Если (Token.Token == EToken::BeginStruct)
1565       Вызывает checkf(Token.Value() == GLiterals.Members, TEXT("Invalid range '%s' for struct"), *Print(Token))
1567       Операция — ++TokenDepth
1568       Выходит из ближайшего цикла или switch — break;
1570     Иначе
1572       Вызывает checkf(false, TEXT("Invalid token %d '%s' for struct"), EnumToUnderlyingType(Token.Token), *Print(Token))
1577 Объявляет — TArray<FUtf8StringView, TInlineAllocator<64>> MemberNames;
1578 Объявляет — TArray<FUtf8StringView, TInlineAllocator<64>> MemberTypes;
1579 Цикл с условием — while (ScopedReader.Peek()->Depth == TokenDepth)
1581   Записывает в Token значение ScopedReader.GrabToken()
1582   Если (Token.Token == EToken::LeafId)
1584     Вызывает MemberNames.Add(Token.Value())
1585     Записывает в Token значение ScopedReader.GrabToken()
1586     Вызывает MemberTypes.Add(Token.Value())
1588   Иначе
1590     Вызывает checkf(false, TEXT("Invalid token %d '%s' in struct members"), EnumToUnderlyingType(Token.Token), *Print(Token))
1594 Записывает в Out значение ParseMembersAndDeclare(TypeTokens.GetValue(), ParsedSuper, Version, MemberNames, MemberTypes)
1596 Возвращает true
```

<a id="sym-304993"></a>

## PlainProps::FStructSchemaParser::ParseMembersAndDeclare

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1599 · function

```
FParsedStructSchema PlainProps::FStructSchemaParser::ParseMembersAndDeclare(const FTypeTokens & TypeTokens,const TOptional<FTypeTokens> & ParsedSuper,uint16 Version,TConstArrayView<FUtf8StringView> MemberNames,TConstArrayView<FUtf8StringView> MemberTypes)
```

AST · строки 1599–1659

```
1606 Объявляет — const int32 Num = MemberNames.Num();
1607 Объявляет — const FDeclId Id = Names.IndexDeclId(MakeType(TypeTokens, Names));
1608 Объявляет — const FOptionalDeclId DeclaredSuper = ParsedSuper ? ToOptional(Names.IndexDeclId(MakeType(ParsedSuper.GetValue(), Names))) : NoId;
1610 Объявляет — FOptionalDeclId UsedSuper;
1612 Объявляет — TArray<FMemberId, TInlineAllocator<64>> MemberIds;
1613 Объявляет — TArray<FParsedMemberSchema> MemberSchemas;
1614 Вызывает MemberIds.Reserve(Num)
1615 Вызывает MemberSchemas.Reserve(Num)
1617 Объявляет — const int32 HasSuper = DeclaredSuper && Num && MemberNames[0] == GLiterals.Super;
1618 Если (HasSuper)
1620   Если (MemberTypes[0] != GLiterals.Dynamic)
1622     Объявляет — TOptional<FTypeTokens> ParsedSuperMember = TokenizeType(MemberTypes[0]);
1623     Вызывает check(ParsedSuperMember)
1624     Объявляет — FType UsedSuperType = MakeType(ParsedSuperMember.GetValue(), Names);
1625     Записывает в UsedSuper значение Names.IndexDeclId(UsedSuperType)
1629 Цикл — for (int32 I = HasSuper; I < Num; ++I)
1631   Объявляет — FParsedMemberSchema MemberSchema;
1632   Если (ParseMemberSchema(MemberSchema, MemberTypes[I]))
1634     Вызывает MemberIds.Emplace(Names.MakeName(MemberNames[I]))
1635     Вызывает MemberSchemas.Emplace(MoveTemp(MemberSchema))
1637   Иначе
1639     Вызывает checkf(false, TEXT("Failed to parse member schema %d '%s'"), I - HasSuper, *Print(MemberTypes[I]))
1643 Объявляет — TArray<FMemberSpec, TInlineAllocator<64>> MemberSpecs;
1644 Вызывает MemberSpecs.Reserve(MemberIds.Num())
1645 Перебор — for (const FParsedMemberSchema& Member : MemberSchemas)
1647   Вызывает MemberSpecs.Emplace(Member.Type, Member.InnerRangeTypes, Member.InnerSchema)
1651 Если (Id.Idx >= (uint32)Declarations.Num())
1653   Вызывает Declarations.SetNum(Id.Idx + 1)
1655 Вызывает check(!Declarations[Id.Idx])
1656 Записывает в Declarations[Id.Idx] значение Declare({Id, DeclaredSuper, Version, EMemberPresence::AllowSparse, MemberIds, MemberSpecs})
1658 Возвращает { Id, Version, DeclaredSuper, UsedSuper, Declarations[Id.Idx]->GetMemberOrder(), MoveTemp(MemberSchemas) }
```

<a id="sym-304994"></a>

## PlainProps::GrabRangeSize

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1661 · function

```
TOptional<ESizeType> PlainProps::GrabRangeSize(FUtf8StringView & String)
```

AST · строки 1661–1679

```
1663 Если (String.Len() > 2 && OpenRangeSet.Contains(String[0]))
1665   Объявляет — FUtf8StringView Remainder = String.RightChop(1);
1666   Объявляет — FUtf8StringView Skip = FAsciiSet::FindPrefixWith(Remainder, WhitespaceSet | OpenRangeSet);
1667   Вызывает Remainder.RightChopInline(Skip.Len())
1668   Объявляет — FUtf8StringView SizeStr = FAsciiSet::FindPrefixWithout(Remainder, WhitespaceSet | CloseRangeSet);
1669   Вызывает Remainder.RightChopInline(SizeStr.Len())
1670   Записывает в Skip значение FAsciiSet::FindPrefixWith(Remainder, WhitespaceSet | CloseRangeSet)
1671   Вызывает Remainder.RightChopInline(Skip.Len())
1672   Если (TOptional<ESizeType> MaxSize = Parse<ESizeType>(SizeStr))
1674     Записывает в String значение Remainder
1675     Возвращает MaxSize
1678 Возвращает NullOpt
```

<a id="sym-304995"></a>

## PlainProps::FStructSchemaParser::ParseMemberSchema

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1683 · function

```
bool PlainProps::FStructSchemaParser::ParseMemberSchema(FParsedMemberSchema & Out,FUtf8StringView String)
```

AST · строки 1683–1739

```
1685 Объявляет — FUtf8StringView TypeOrLeaf = FAsciiSet::FindPrefixWithout(String, RangeSet);
1687 Если (TOptional<FUnpackedLeafType> Leaf = Parse<FUnpackedLeafType>(TypeOrLeaf))
1689   Записывает в Out.Type значение FMemberType(Leaf.GetValue().Pack())
1691 Иначе
1691   Если (TypeOrLeaf == GLiterals.Super)
1693     Вызывает checkf(TypeOrLeaf.Len() == String.Len(), TEXT("Super can't be used in a range"))
1694     Записывает в Out.Type значение SuperStructType
1695     Возвращает true
1697   Иначе
1697     Если (TypeOrLeaf == GLiterals.Dynamic)
1699       Записывает в Out.Type значение DynamicStructType
1701     Иначе
1701       Если (TOptional<FTypeTokens> TypeTokens = TokenizeType(TypeOrLeaf))
1703         Объявляет — FType Type = MakeType(TypeTokens.GetValue(), Names);
1704         Объявляет — FOptionalEnumId Enum = Names.GetEnumId(Type);
1705         Если (Enum)
1708           Объявляет — const FParsedEnumSchema& EnumSchema = ResolveEnumSchema(Schemas, Enum.Get());
1709           Записывает в Out.Type значение FMemberType(ELeafType::Enum, EnumSchema.Width)
1710           Записывает в Out.InnerSchema значение FInnerId(Enum.Get())
1712         Иначе
1715           Записывает в Out.Type значение DefaultStructType
1716           Записывает в Out.InnerSchema значение FInnerId(Names.IndexStruct(Type))
1720 Если (TypeOrLeaf.Len() < String.Len())
1722   Объявляет — FUtf8StringView RangeSizes = String.RightChop(TypeOrLeaf.Len());
1723   Объявляет — FMemberType InnermostType = Out.Type;
1724   Если (TOptional<ESizeType> RangeSize = GrabRangeSize(RangeSizes))
1726     Записывает в Out.Type значение FMemberType(RangeSize.GetValue())
1727     Цикл с условием — while ((RangeSize = GrabRangeSize(RangeSizes)))
1729       Вызывает Out.InnerRangeTypes.Emplace(RangeSize.GetValue())
1731     Вызывает Out.InnerRangeTypes.Add(InnermostType)
1733   Иначе
1735     Возвращает false
1738 Возвращает true
```

<a id="sym-304996"></a>

## PlainProps::FMemberParser::FMemberParser

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1743 · function

```
PlainProps::FMemberParser::FMemberParser(FScratchAllocator & InScratch,const FParsedStructSchema & Schema,FScopedTokenReader InMemberTokens,FTextIndexer & InNames,FParseDeclarations & InTypes,FParsedSchemas & InSchemas)
```

AST · строки 1743–1760

```
1750 Инициализирует — : Scratch(InScratch) , MemberNames(Schema.MemberNames) , MemberSchemas(Schema.MemberSchemas) , MemberTokens(InMemberTokens) , Names(InNames) , Types(InTypes) , Schemas(InSchemas) , UsedSuper(Schema.UsedSuper) , HasSuper(Schema.DeclaredSuper)
1759 Пустое тело функции.
```

<a id="sym-304997"></a>

## PlainProps::FMemberParser::ParseMembers

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1762 · function

```
FBuiltStruct * PlainProps::FMemberParser::ParseMembers(FDeclId Id)
```

AST · строки 1762–1766

```
1764 Вызывает ParseAll()
1765 Возвращает BuildAndReset(Id)
```

<a id="sym-304998"></a>

## PlainProps::FMemberParser::PeekKind

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1768 · function

```
bool PlainProps::FMemberParser::PeekKind(EMemberKind & MemberKind) const
```

AST · строки 1768–1778

```
1770 Выбор ветви — switch (MemberTokens.Peek()->Token)
1772   Ветка EToken::BeginStruct
1772     Записывает в MemberKind значение EMemberKind::Struct
1772     Возвращает true
1773   Ветка EToken::BeginRange
1773     Записывает в MemberKind значение EMemberKind::Range
1773     Возвращает true
1774   Ветка EToken::LeafId
1774     Записывает в MemberKind значение EMemberKind::Leaf
1774     Возвращает true
1775   Ветка EToken::Leaf
1775     Записывает в MemberKind значение EMemberKind::Leaf
1775     Возвращает true
1777 Возвращает false
```

<a id="sym-304999"></a>

## PlainProps::FMemberParser::ParseAll

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1780 · function

```
bool PlainProps::FMemberParser::ParseAll()
```

AST с фрагментами · строки 1780–1807

```
1782 Цикл с условием — while (HasMore())
1784   Объявляет — EMemberKind Kind;
1785   Если (PeekKind(Kind))
1787     Выбор ветви — switch (Kind)
1789       Ветка EMemberKind::Leaf
1790         Вызывает verify(ParseLeaf())
1791         Выходит из ближайшего цикла или switch — break;
1792       Ветка EMemberKind::Struct
1793         Вызывает verify(ParseStruct())
1794         Выходит из ближайшего цикла или switch — break;
1795       Ветка EMemberKind::Range
1796         Вызывает verify(ParseRange())
1797         Выходит из ближайшего цикла или switch — break;
1800   Иначе
1802     Объявляет — FToken Token = MemberTokens.GrabToken();
1803     Вызывает checkf(false, TEXT("Invalid member token %d '%s'"), EnumToUnderlyingType(Token.Token), *Print(Token))
1806 Возвращает true
```

<a id="sym-305000"></a>

## PlainProps::AddMember

Plugins/Experimental/PlainProps/Source/Private/PlainPropsParse.cpp, строка 1810 · function

```
void PlainProps::AddMember(FMemberBuilder & Members,FMemberId Id,FUtf8StringView String)
```

AST · строки 1810–1816

```
1812 Если (TOptional<T> Value = Parse<T>(String))
1814   Вызывает Members.Add(Id, Value.GetValue())
```

