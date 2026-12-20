# Записи 197001–198000

[По модулям](README.md) · [Предыдущий том](symbols-0197.md) · [Следующий том](symbols-0199.md)

<a id="sym-197001"></a>

## FGLTFMaterialUtilities::GetMaskComponentCount

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 214 · function

```
uint32 FGLTFMaterialUtilities::GetMaskComponentCount(const FExpressionInput & ExpressionInput)
```

AST · строки 214–217

```
216 Возвращает ExpressionInput.MaskR + ExpressionInput.MaskG + ExpressionInput.MaskB + ExpressionInput.MaskA
```

<a id="sym-197002"></a>

## FGLTFMaterialUtilities::TryGetMaxTextureSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 219 · function

```
bool FGLTFMaterialUtilities::TryGetMaxTextureSize(const UMaterialInterface * Material,const FMaterialPropertyEx & Property,FIntPoint & OutMaxSize)
```

AST · строки 219–247

```
221 Объявляет — TArray<UMaterialExpressionTextureSample*> TextureSamples;
222 Вызывает GetAllInputExpressionsOfType(Material, Property, TextureSamples)
224 Если (TextureSamples.Num() == 0)
226   Возвращает false
229 Объявляет — FIntPoint MaxSize = { 0, 0 };
231 Перебор — for (const UMaterialExpressionTextureSample* TextureSample : TextureSamples)
233   Объявляет — const UTexture* Texture = GetTextureFromSample(Material, TextureSample);
234   Если (Texture == nullptr || !FGLTFTextureUtilities::Is2D(Texture))
236     Возвращает false
239   Вызывает FGLTFTextureUtilities::FullyLoad(Texture)
240   Объявляет — FIntPoint TextureSize = FGLTFTextureUtilities::GetInGameSize(Texture);
242   Записывает в MaxSize значение MaxSize.ComponentMax(TextureSize)
245 Записывает в OutMaxSize значение MaxSize
246 Возвращает true
```

<a id="sym-197003"></a>

## FGLTFMaterialUtilities::TryGetMaxTextureSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 249 · function

```
bool FGLTFMaterialUtilities::TryGetMaxTextureSize(const UMaterialInterface * Material,const FMaterialPropertyEx & PropertyA,const FMaterialPropertyEx & PropertyB,FIntPoint & OutMaxSize)
```

AST · строки 249–265

```
251 Объявляет — FIntPoint MaxSizeA;
252 Если (!TryGetMaxTextureSize(Material, PropertyA, MaxSizeA))
254   Возвращает false
257 Объявляет — FIntPoint MaxSizeB;
258 Если (!TryGetMaxTextureSize(Material, PropertyB, MaxSizeB))
260   Возвращает false
263 Записывает в OutMaxSize значение MaxSizeA.ComponentMax(MaxSizeB)
264 Возвращает true
```

<a id="sym-197004"></a>

## FGLTFMaterialUtilities::GetTextureFromSample

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 267 · function

```
UTexture * FGLTFMaterialUtilities::GetTextureFromSample(const UMaterialInterface * Material,const UMaterialExpressionTextureSample * SampleExpression)
```

AST · строки 267–310

```
269 Если (const UMaterialExpressionTextureSampleParameter2D* SampleParameter = ExactCast<UMaterialExpressionTextureSampleParameter2D>(SampleExpression))
271   Объявляет — UTexture* ParameterValue = SampleParameter->Texture;
273   Если (!Material->GetTextureParameterValue(SampleParameter->GetParameterName(), ParameterValue))
275     Возвращает nullptr
278   Возвращает ParameterValue
281 Если (const UMaterialExpressionTextureSample* Sample = ExactCast<UMaterialExpressionTextureSample>(SampleExpression))
283   Объявляет — UMaterialExpression* ObjectExpression = Sample->TextureObject.Expression;
284   Если (ObjectExpression == nullptr)
286     Возвращает Sample->Texture
289   Если (const UMaterialExpressionTextureObjectParameter* ObjectParameter = ExactCast<UMaterialExpressionTextureObjectParameter>(ObjectExpression))
291     Объявляет — UTexture* ParameterValue = ObjectParameter->Texture;
293     Если (!Material->GetTextureParameterValue(ObjectParameter->GetParameterName(), ParameterValue))
295       Возвращает nullptr
298     Возвращает ParameterValue
301   Если (const UMaterialExpressionTextureObject* Object = ExactCast<UMaterialExpressionTextureObject>(ObjectExpression))
303     Возвращает Object->Texture
306   Возвращает nullptr
309 Возвращает nullptr
```

<a id="sym-197005"></a>

## FGLTFMaterialUtilities::TryGetTextureCoordinateIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 312 · function

```
bool FGLTFMaterialUtilities::TryGetTextureCoordinateIndex(const UMaterialExpressionTextureSample * TextureSample,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform)
```

AST · строки 312–336

```
314 Объявляет — const UMaterialExpression* Expression = TextureSample->Coordinates.Expression;
315 Если (Expression == nullptr)
317   Записывает в OutTexCoord значение TextureSample->ConstCoordinate
318   Записывает в OutTransform значение {}
319   Возвращает true
322 Если (const UMaterialExpressionTextureCoordinate* TextureCoordinate = Cast<UMaterialExpressionTextureCoordinate>(Expression))
324   Записывает в OutTexCoord значение TextureCoordinate->CoordinateIndex
325   Записывает в OutTransform.Offset.X значение TextureCoordinate->UnMirrorU ? TextureCoordinate->UTiling * 0.5f : 0.0f
326   Записывает в OutTransform.Offset.Y значение TextureCoordinate->UnMirrorV ? TextureCoordinate->VTiling * 0.5f : 0.0f
327   Записывает в OutTransform.Scale.X значение TextureCoordinate->UTiling * (TextureCoordinate->UnMirrorU ? 0.5f : 1.0f)
328   Записывает в OutTransform.Scale.Y значение TextureCoordinate->VTiling * (TextureCoordinate->UnMirrorV ? 0.5f : 1.0f)
329   Записывает в OutTransform.Rotation значение 0
330   Возвращает true
335 Возвращает false
```

<a id="sym-197006"></a>

## FGLTFMaterialUtilities::GetAllTextureCoordinateIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 338 · function

```
void FGLTFMaterialUtilities::GetAllTextureCoordinateIndices(const UMaterialInterface * Material,const FMaterialPropertyEx & Property,FGLTFIndexArray & OutTexCoords)
```

AST · строки 338–351

```
340 Объявляет — FMaterialAnalysisResult Analysis;
341 Вызывает AnalyzeMaterialProperty(Material, Property, Analysis)
343 Объявляет — const TBitArray<>& TexCoords = Analysis.TextureCoordinates;
344 Цикл — for (int32 Index = 0; Index < TexCoords.Num(); Index++)
346   Если (TexCoords[Index])
348     Вызывает OutTexCoords.Add(Index)
```

<a id="sym-197007"></a>

## FGLTFMaterialUtilities::AnalyzeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 353 · function

```
void FGLTFMaterialUtilities::AnalyzeMaterialProperty(const UMaterialInterface * InMaterial,const FMaterialPropertyEx & InProperty,FMaterialAnalysisResult & OutAnalysis)
```

AST · строки 353–386

```
355 Если (GetInputForProperty(InMaterial, InProperty) == nullptr)
357   Записывает в OutAnalysis значение FMaterialAnalysisResult()
358   Завершает вызов без значения
361 Объявляет — UMaterial* BaseMaterial = const_cast<UMaterial*>(InMaterial->GetMaterial());
362 Объявляет — bool bRequiresPrimitiveData = false;
365 Вызывает BaseMaterial->AnalyzeMaterialCompilationInCallback([InProperty, BaseMaterial, &bRequiresPrimitiveData](FMaterialCompiler* Compiler) { FGLTFProxyMaterialCompiler ProxyCompiler(Compiler); if (InProperty.IsCustomOutput()) { UMaterialExpressionCustomOutput* CustomOutput = GetCustomOutputByName(BaseMaterial, InProperty.CustomOutput.ToString()); ProxyCompiler.SetMaterialProperty(MP_MAX, CustomOutput->GetShaderFrequency(0), false); CustomOutput->Compile(&ProxyCompiler, 0); } else { ProxyCompiler.SetMaterialProperty(InProperty.Type, SF_NumFrequencies, false); BaseMaterial->CompileProperty(&ProxyCompiler, InProperty.Type); } bRequiresPrimitiveData = ProxyCompiler.UsesPrimitiveData(); }, OutAnalysis)
385 Обновляет OutAnalysis.bRequiresVertexData операцией |= с bRequiresPrimitiveData
```

<a id="sym-197008"></a>

## FGLTFMaterialUtilities::AnalyzeMaterialProperty::__anon88f0755d0102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 366 · function

```
FGLTFMaterialUtilities::AnalyzeMaterialProperty::__anon88f0755d0102(FMaterialCompiler* Compiler)
```

Лямбда AST · строки 366–382

```
365 Захват лямбды — [InProperty, BaseMaterial, &bRequiresPrimitiveData]
367 Объявляет — FGLTFProxyMaterialCompiler ProxyCompiler(Compiler);
369 Если (InProperty.IsCustomOutput())
371   Объявляет — UMaterialExpressionCustomOutput* CustomOutput = GetCustomOutputByName(BaseMaterial, InProperty.CustomOutput.ToString());
372   Вызывает ProxyCompiler.SetMaterialProperty(MP_MAX, CustomOutput->GetShaderFrequency(0), false)
373   Вызывает CustomOutput->Compile(&ProxyCompiler, 0)
375 Иначе
377   Вызывает ProxyCompiler.SetMaterialProperty(InProperty.Type, SF_NumFrequencies, false)
378   Вызывает BaseMaterial->CompileProperty(&ProxyCompiler, InProperty.Type)
381 Записывает в bRequiresPrimitiveData значение ProxyCompiler.UsesPrimitiveData()
```

<a id="sym-197009"></a>

## FGLTFMaterialUtilities::EvaluateShadingModelExpression

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 388 · function

```
FMaterialShadingModelField FGLTFMaterialUtilities::EvaluateShadingModelExpression(const UMaterialInterface * Material)
```

AST · строки 388–393

```
390 Объявляет — FMaterialAnalysisResult Analysis;
391 Вызывает AnalyzeMaterialProperty(Material, MP_ShadingModel, Analysis)
392 Возвращает Analysis.ShadingModels
```

<a id="sym-197010"></a>

## FGLTFMaterialUtilities::GetAllInputExpressionsOfType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 396 · function

```
void FGLTFMaterialUtilities::GetAllInputExpressionsOfType(const UMaterialInterface * Material,const FMaterialPropertyEx & Property,TArray<ExpressionType * > & OutExpressions)
```

AST · строки 396–443

```
398 Объявляет — const FExpressionInput* Input = GetInputForProperty(Material, Property);
399 Если (Input == nullptr)
401   Завершает вызов без значения
404 Объявляет — UMaterialExpression* InputExpression = Input->Expression;
405 Если (InputExpression == nullptr)
407   Завершает вызов без значения
410 Объявляет — TArray<UMaterialExpression*> AllInputExpressions;
411 Вызывает InputExpression->GetAllInputExpressions(AllInputExpressions)
413 Перебор — for (UMaterialExpression* Expression : AllInputExpressions)
415   Если (ExpressionType* ExpressionOfType = Cast<ExpressionType>(Expression))
417     Вызывает OutExpressions.Add(ExpressionOfType)
420   Если (UMaterialFunctionInterface* MaterialFunction = UMaterial::GetExpressionFunctionPointer(Expression))
422     Вызывает MaterialFunction->GetAllExpressionsOfType<ExpressionType>(OutExpressions)
424   Иначе
424     Если (TOptional<UMaterial::FLayersInterfaces> LayersInterfaces = UMaterial::GetExpressionLayers(Expression))
426       Перебор — for (UMaterialFunctionInterface* Layer : LayersInterfaces->Layers)
428         Если (Layer != nullptr)
430           Вызывает Layer->GetAllExpressionsOfType<ExpressionType>(OutExpressions)
434       Перебор — for (UMaterialFunctionInterface* Blend : LayersInterfaces->Blends)
436         Если (Blend != nullptr)
438           Вызывает Blend->GetAllExpressionsOfType<ExpressionType>(OutExpressions)
```

<a id="sym-197011"></a>

## FGLTFMaterialUtilities::GetRichestShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 447 · function

```
EMaterialShadingModel FGLTFMaterialUtilities::GetRichestShadingModel(const FMaterialShadingModelField & ShadingModels)
```

AST · строки 447–467

```
449 Если (ShadingModels.HasShadingModel(MSM_ClearCoat))
451   Возвращает MSM_ClearCoat
454 Если (ShadingModels.HasShadingModel(MSM_DefaultLit))
456   Возвращает MSM_DefaultLit
459 Если (ShadingModels.HasShadingModel(MSM_Unlit))
461   Возвращает MSM_Unlit
466 Возвращает ShadingModels.GetFirstShadingModel()
```

<a id="sym-197012"></a>

## FGLTFMaterialUtilities::ShadingModelsToString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 469 · function

```
FString FGLTFMaterialUtilities::ShadingModelsToString(const FMaterialShadingModelField & ShadingModels)
```

AST · строки 469–484

```
471 Объявляет — FString Result;
473 Цикл — for (uint32 Index = 0; Index < MSM_NUM; Index++)
475   Объявляет — const EMaterialShadingModel ShadingModel = static_cast<EMaterialShadingModel>(Index);
476   Если (ShadingModels.HasShadingModel(ShadingModel))
478     Объявляет — FString Name = FGLTFNameUtilities::GetName(ShadingModel);
479     Обновляет Result операцией += с Result.IsEmpty() ? Name : TEXT(", ") + Name
483 Возвращает Result
```

<a id="sym-197013"></a>

## FGLTFMaterialUtilities::NeedsMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 486 · function

```
bool FGLTFMaterialUtilities::NeedsMeshData(const UMaterialInterface * Material)
```

AST · строки 486–526

```
488 Ветка препроцессора — #if WITH_EDITOR
489   Если (Material != nullptr && !FGLTFProxyMaterialUtilities::IsProxyMaterial(Material))
492     Объявляет — const TArray<FMaterialPropertyEx> Properties = { MP_BaseColor, MP_EmissiveColor, MP_Opacity, MP_OpacityMask, MP_Metallic, MP_Roughness, MP_Normal, MP_AmbientOcclusion, MP_CustomData0, MP_CustomData1, FMaterialPropertyEx::ClearCoatBottomNormal, // TODO: add TransmittanceColor when supported // TODO: add Refraction when supported // TODO: add Specular when supported };
510     Объявляет — bool bNeedsMeshData = false;
511     Объявляет — FMaterialAnalysisResult Analysis;
515     Перебор — for (const FMaterialPropertyEx& Property: Properties)
517       Вызывает AnalyzeMaterialProperty(Material, Property, Analysis)
518       Обновляет bNeedsMeshData операцией |= с Analysis.bRequiresVertexData
521     Возвращает bNeedsMeshData
525 Возвращает false
```

<a id="sym-197014"></a>

## FGLTFMaterialUtilities::NeedsMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 528 · function

```
bool FGLTFMaterialUtilities::NeedsMeshData(const TArray<const UMaterialInterface * > & Materials)
```

AST · строки 528–541

```
530 Ветка препроцессора — #if WITH_EDITOR
531   Перебор — for (const UMaterialInterface* Material: Materials)
533     Если (NeedsMeshData(Material))
535       Возвращает true
540 Возвращает false
```

<a id="sym-197015"></a>

## FGLTFMaterialUtilities::GetShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 543 · function

```
EMaterialShadingModel FGLTFMaterialUtilities::GetShadingModel(const UMaterialInterface * Material,FString & OutMessage)
```

AST · строки 543–612

```
545 Объявляет — const FMaterialShadingModelField Possibilities = Material->GetShadingModels();
546 Объявляет — const int32 PossibilitiesCount = Possibilities.CountShadingModels();
548 Если (PossibilitiesCount == 0)
550   Объявляет — const EMaterialShadingModel ShadingModel = MSM_DefaultLit;
551   Записывает в OutMessage значение FString::Printf( TEXT("No shading model defined for material %s, will export as %s"), *Material->GetName(), *FGLTFNameUtilities::GetName(ShadingModel))
555   Возвращает ShadingModel
558 Если (PossibilitiesCount > 1)
560   Ветка препроцессора — #if WITH_EDITOR
561     Если (!FApp::CanEverRender())
563       Объявляет — const EMaterialShadingModel ShadingModel = FGLTFMaterialUtilities::GetRichestShadingModel(Possibilities);
564       Записывает в OutMessage значение FString::Printf( TEXT("Can't evaluate shading model expression in material %s because renderer missing, will export as %s"), *Material->GetName(), *FGLTFNameUtilities::GetName(ShadingModel))
568       Возвращает ShadingModel
571     Если (Material->IsShadingModelFromMaterialExpression())
573       Объявляет — const FMaterialShadingModelField Evaluation = FGLTFMaterialUtilities::EvaluateShadingModelExpression(Material);
574       Объявляет — const int32 EvaluationCount = Evaluation.CountShadingModels();
576       Если (EvaluationCount == 0)
578         Объявляет — const EMaterialShadingModel ShadingModel = FGLTFMaterialUtilities::GetRichestShadingModel(Possibilities);
579         Записывает в OutMessage значение FString::Printf( TEXT("Evaluation of shading model expression in material %s returned none, will export as %s"), *Material->GetName(), *FGLTFNameUtilities::GetName(ShadingModel))
583         Возвращает ShadingModel
586       Если (EvaluationCount > 1)
588         Объявляет — const EMaterialShadingModel ShadingModel = FGLTFMaterialUtilities::GetRichestShadingModel(Evaluation);
589         Записывает в OutMessage значение FString::Printf( TEXT("Evaluation of shading model expression in material %s is inconclusive (%s), will export as %s"), *Material->GetName(), *FGLTFMaterialUtilities::ShadingModelsToString(Evaluation), *FGLTFNameUtilities::GetName(ShadingModel))
594         Возвращает ShadingModel
597       Возвращает Evaluation.GetFirstShadingModel()
601     Ветка препроцессора — #else
602       Объявляет — const EMaterialShadingModel ShadingModel = FGLTFMaterialUtilities::GetRichestShadingModel(Possibilities);
603       Записывает в OutMessage значение FString::Printf( TEXT("Can't evaluate shading model expression in material %s without editor, will export as %s"), *Material->GetName(), *FGLTFNameUtilities::GetName(ShadingModel))
607       Возвращает ShadingModel
611 Возвращает Possibilities.GetFirstShadingModel()
```

<a id="sym-197016"></a>

## FGLTFMaterialUtilities::ToTextureAddress

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 615 · function

```
TextureAddress FGLTFMaterialUtilities::ToTextureAddress(float Value)
```

AST · строки 615–629

```
620 Объявляет — int ValueInt = FMath::RoundToInt(Value);
622 Выбор ветви — switch (ValueInt)
624   Ветка 0
624     Возвращает TextureAddress::TA_Wrap
625   Ветка 1
625     Возвращает TextureAddress::TA_Clamp
626   Ветка 2
626     Возвращает TextureAddress::TA_Mirror
627   Ветка default
627     Возвращает TextureAddress::TA_MAX
```

<a id="sym-197017"></a>

## FGLTFMaterialUtilities::FromTextureWrap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 630 · function

```
float FGLTFMaterialUtilities::FromTextureWrap(EGLTFJsonTextureWrap Value)
```

AST · строки 630–644

```
636 Выбор ветви — switch (Value)
638   Ветка EGLTFJsonTextureWrap::Repeat
638     Возвращает 0
639   Ветка EGLTFJsonTextureWrap::ClampToEdge
639     Возвращает 1
640   Ветка EGLTFJsonTextureWrap::MirroredRepeat
640     Возвращает 2
643 Возвращает 1
```

<a id="sym-197018"></a>

## FGLTFImportMaterialMatchMakingHelper::FGLTFImportMaterialMatchMakingHelper

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 646 · function

```
FGLTFImportMaterialMatchMakingHelper::FGLTFImportMaterialMatchMakingHelper(FGLTFConvertBuilder & InBuilder,const UMaterialInterface * InMaterial,FGLTFJsonMaterial & InJsonMaterial)
```

AST · строки 646–738

```
649 Инициализирует — : Builder(InBuilder) , JsonMaterial(InJsonMaterial) , Material(InMaterial) , bMaterialInstance(InMaterial ? InMaterial->IsA(UMaterialInstance::StaticClass()) : false) , bIsGLTFImportedMaterial(false)
655 Ветка препроцессора — #if GLTF_EXPORT_ENABLE
656   Если (!Material)
658     Завершает вызов без значения
661   Объявляет — using namespace UE::Interchange::GLTFMaterials;
663   Объявляет — const UMaterial* TopMostParentMaterial = Material->GetMaterial();
665   Если (bMaterialInstance)
667     Объявляет — FString PathName = TopMostParentMaterial->GetPathName();
669     Объявляет — TMap<FString, EShadingModel> MaterialPathsToShadingModels = GetMaterialPathsToShadingModels();
671     Если (MaterialPathsToShadingModels.Contains(PathName))
673       Записывает в bIsGLTFImportedMaterial значение true
675       Записывает в JsonMaterial.ShadingModel значение EGLTFJsonShadingModel(MaterialPathsToShadingModels[PathName])
678   Иначе
680     Ветка препроцессора — #if WITH_EDITOR
682       Объявляет — TMap<FString, EShadingModel> MaterialFunctionPathsToShadingModels = GetMaterialFunctionPathsToShadingModels();
685       Объявляет — TConstArrayView<TObjectPtr<UMaterialExpression>> MaterialExpressions = TopMostParentMaterial->GetExpressions();
687       Объявляет — UMaterialExpressionMaterialFunctionCall* GLTFImportedMaterialFunction = nullptr;
688       Объявляет — EShadingModel GLTFImportedShadingModel = EShadingModel::DEFAULT;
690       Перебор — for (const TObjectPtr<UMaterialExpression>& MaterialExpression : MaterialExpressions)
692         Если (UMaterialExpressionMaterialFunctionCall* FunctionCallExpression = Cast<UMaterialExpressionMaterialFunctionCall>(MaterialExpression))
694           Если (FunctionCallExpression->MaterialFunction)
696             Объявляет — FString PathName = FunctionCallExpression->MaterialFunction->GetPathName();
698             Если (MaterialFunctionPathsToShadingModels.Contains(PathName))
701               Записывает в GLTFImportedMaterialFunction значение FunctionCallExpression
702               Записывает в GLTFImportedShadingModel значение MaterialFunctionPathsToShadingModels[PathName]
704               Выходит из ближайшего цикла или switch — break;
710       Если (!GLTFImportedMaterialFunction)
712         Завершает вызов без значения
715       Записывает в bIsGLTFImportedMaterial значение true
717       Записывает в JsonMaterial.ShadingModel значение EGLTFJsonShadingModel(GLTFImportedShadingModel)
720       Если (!bMaterialInstance)
722         Цикл — for (FExpressionInputIterator It{ GLTFImportedMaterialFunction}; It; ++It)
724           Если (!It->IsConnected())
726             Переходит к следующей итерации — continue;
729           Объявляет — FString Name = It->InputName.ToString();
730           Объявляет — UMaterialExpression* InputExpression = It->GetTracedInput().Expression;
732           Вызывает Inputs.Add(Name, InputExpression)
```

<a id="sym-197019"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 740 · function

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,float & OutValue)
```

AST · строки 740–769

```
742 Если (bMaterialInstance)
744   Если (!Material->GetScalarParameterValue(*InputKey, OutValue, true))
746     Возвращает false
749 Иначе
751   Если (!Inputs.Contains(InputKey))
753     Возвращает false
756   Объявляет — UMaterialExpression* InputExpression = Inputs[InputKey];
758   Если (UMaterialExpressionConstant* ConstExpr1 = Cast<UMaterialExpressionConstant>(InputExpression))
760     Записывает в OutValue значение ConstExpr1->R
762   Иначе
764     Возвращает false
768 Возвращает true
```

<a id="sym-197020"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 771 · function

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,FGLTFJsonColor3 & OutValue)
```

AST · строки 771–804

```
773 Объявляет — FLinearColor Value;
775 Если (bMaterialInstance)
777   Если (!Material->GetVectorParameterValue(*InputKey, Value, true))
779     Возвращает false
782 Иначе
784   Если (!Inputs.Contains(InputKey))
786     Возвращает false
789   Объявляет — UMaterialExpression* InputExpression = Inputs[InputKey];
791   Если (UMaterialExpressionConstant3Vector* ConstExpr3 = Cast<UMaterialExpressionConstant3Vector>(InputExpression))
793     Записывает в Value значение ConstExpr3->Constant
795   Иначе
797     Возвращает false
801 Записывает в OutValue значение FGLTFCoreUtilities::ConvertColor3(Value)
803 Возвращает true
```

<a id="sym-197021"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 806 · function

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,FGLTFJsonColor4 & OutValue,bool HandleAsColor)
```

AST · строки 806–864

```
808 Ветка препроцессора — #if GLTF_EXPORT_ENABLE
809   Объявляет — using namespace UE::Interchange::GLTFMaterials::Inputs::PostFix;
811   Объявляет — FLinearColor Value;
813   Если (bMaterialInstance)
815     Если (!Material->GetVectorParameterValue(*InputKey, Value, true))
817       Возвращает false
820   Иначе
822     Если (!Inputs.Contains(InputKey))
824       Если (HandleAsColor)
826         Объявляет — float Alpha = 1;
827         Объявляет — FGLTFJsonColor3 RGB = FGLTFJsonColor3::White;
828         Если (GetValue(InputKey + Color_RGB, RGB) || GetValue(InputKey + Color_A, Alpha))
830           Записывает в OutValue значение { RGB.R, RGB.G, RGB.B, FMath::Clamp(Alpha, 0.0f, 1.0f) }
831           Возвращает true
835       Возвращает false
838     Объявляет — UMaterialExpression* InputExpression = Inputs[InputKey];
841     Если (UMaterialExpressionConstant4Vector* ConstExpr4 = Cast<UMaterialExpressionConstant4Vector>(InputExpression))
843       Записывает в Value значение ConstExpr4->Constant
845     Иначе
847       Возвращает false
851   Если (HandleAsColor)
853     Записывает в OutValue значение FGLTFCoreUtilities::ConvertColor(Value)
855   Иначе
857     Записывает в OutValue значение { Value.R, Value.G, Value.B, Value.A }
860   Возвращает true
861   Ветка препроцессора — #else
862     Возвращает false
```

<a id="sym-197022"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 866 · function

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,FGLTFJsonTextureInfo & OutValue)
```

AST · строки 866–977

```
868 Ветка препроцессора — #if GLTF_EXPORT_ENABLE
869   Объявляет — using namespace UE::Interchange::GLTFMaterials::Inputs;
871   Объявляет — UTexture* Texture = nullptr;
873   Если (bMaterialInstance)
875     Если (!Material->GetTextureParameterValue(*InputKey, Texture, true))
877       Возвращает false
880   Иначе
883     Если (!Inputs.Contains(InputKey))
885       Возвращает false
888     Объявляет — UMaterialExpression* InputExpression = Inputs[InputKey];
890     Если (UMaterialExpressionTextureObject* TextureObject = Cast<UMaterialExpressionTextureObject>(InputExpression))
892       Если (TextureObject->Texture)
894         Записывает в Texture значение TextureObject->Texture.Get()
897     Иначе
899       Возвращает false
903   Если (!Texture)
905     Возвращает false
908   Объявляет — TextureAddress TextureAddressX = TextureAddress::TA_Wrap;
909   Объявляет — TextureAddress TextureAddressY = TextureAddress::TA_Wrap;
911   Объявляет — FGLTFJsonColor4 TilingMethod = FGLTFColor4{ 0.f, 0.f, 0.f, 0.f };
912   Если (GetValue(InputKey + PostFix::TilingMethod, TilingMethod, false))
914     Записывает в TextureAddressX значение FGLTFMaterialUtilities::ToTextureAddress(TilingMethod.R)
915     Записывает в TextureAddressY значение FGLTFMaterialUtilities::ToTextureAddress(TilingMethod.G)
918   Объявляет — const bool bSRGB = InputKey == BaseColorTexture || InputKey == EmissiveTexture;
919   Записывает в OutValue.Index значение Builder.AddUniqueTexture(Texture, bSRGB, TextureAddressX, TextureAddressY)
921   Объявляет — float UVIndex;
922   Если (GetValue(InputKey + PostFix::TexCoord, UVIndex))
924     Записывает в OutValue.TexCoord значение FMath::RoundToInt(UVIndex)
927   Объявляет — FGLTFJsonColor4 UVOffsetScale = FGLTFColor4{ 0.f, 0.f, 1.f, 1.f };
928   Если (GetValue(InputKey + PostFix::OffsetScale, UVOffsetScale, false))
930     Записывает в OutValue.Transform.Offset.X значение UVOffsetScale.R
931     Записывает в OutValue.Transform.Offset.Y значение UVOffsetScale.G
933     Записывает в OutValue.Transform.Scale.X значение UVOffsetScale.B
934     Записывает в OutValue.Transform.Scale.Y значение UVOffsetScale.A
936   Иначе
938     Если (GetValue(InputKey + PostFix::OffsetX, UVOffsetScale.R))
940       Записывает в OutValue.Transform.Offset.X значение UVOffsetScale.R
942     Если (GetValue(InputKey + PostFix::OffsetY, UVOffsetScale.G))
944       Записывает в OutValue.Transform.Offset.Y значение UVOffsetScale.G
947     Если (GetValue(InputKey + PostFix::ScaleX, UVOffsetScale.B))
949       Записывает в OutValue.Transform.Scale.X значение UVOffsetScale.B
951     Если (GetValue(InputKey + PostFix::ScaleY, UVOffsetScale.A))
953       Записывает в OutValue.Transform.Scale.Y значение UVOffsetScale.A
957   Объявляет — float UVRotation;
958   Если (GetValue(InputKey + PostFix::Rotation, UVRotation))
960     Записывает в OutValue.Transform.Rotation значение UVRotation
963   Если (!Builder.ExportOptions->bExportTextureTransforms && !OutValue.Transform.IsExactlyDefault())
965     Вызывает Builder.LogWarning(FString::Printf( TEXT("Texture coordinates [%d] in %s for material %s are transformed, but texture transform is disabled by export options"), OutValue.TexCoord, *InputKey, *Material->GetName()))
970     Записывает в OutValue.Transform значение {}
973   Возвращает true
974   Ветка препроцессора — #else
975     Возвращает false
```

<a id="sym-197023"></a>

## FGLTFImportMaterialMatchMakingHelper::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 979 · function

```
void FGLTFImportMaterialMatchMakingHelper::Process()
```

AST · строки 979–1072

```
981 Ветка препроцессора — #if GLTF_EXPORT_ENABLE
982   Объявляет — using namespace UE::Interchange::GLTFMaterials;
984   Вызывает GetValue(Inputs::AlphaCutoff, JsonMaterial.AlphaCutoff)
986   Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::SpecularGlossiness)
988     Вызывает GetValue(Inputs::DiffuseTexture, JsonMaterial.PBRSpecularGlossiness.DiffuseTexture)
989     Вызывает GetValue(Inputs::DiffuseFactor, JsonMaterial.PBRSpecularGlossiness.DiffuseFactor, true)
991   Иначе
993     Вызывает GetValue(Inputs::BaseColorTexture, JsonMaterial.PBRMetallicRoughness.BaseColorTexture)
994     Вызывает GetValue(Inputs::BaseColorFactor, JsonMaterial.PBRMetallicRoughness.BaseColorFactor, true)
997   Если (JsonMaterial.ShadingModel != EGLTFJsonShadingModel::Unlit)
999     Если (JsonMaterial.ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness)
1001       Вызывает GetValue(Inputs::MetallicRoughnessTexture, JsonMaterial.PBRMetallicRoughness.MetallicRoughnessTexture)
1002       Вызывает GetValue(Inputs::MetallicFactor, JsonMaterial.PBRMetallicRoughness.MetallicFactor)
1003       Вызывает GetValue(Inputs::RoughnessFactor, JsonMaterial.PBRMetallicRoughness.RoughnessFactor)
1005       Вызывает GetValue(Inputs::SpecularFactor, JsonMaterial.Specular.Factor)
1006       Вызывает GetValue(Inputs::SpecularTexture, JsonMaterial.Specular.Texture)
1008       Вызывает GetValue(Inputs::IOR, JsonMaterial.IOR.Value)
1011       Вызывает GetValue(Inputs::IridescenceFactor, JsonMaterial.Iridescence.IridescenceFactor)
1012       Вызывает GetValue(Inputs::IridescenceTexture, JsonMaterial.Iridescence.IridescenceTexture)
1013       Вызывает GetValue(Inputs::IridescenceIOR, JsonMaterial.Iridescence.IridescenceIOR)
1014       Вызывает GetValue(Inputs::IridescenceThicknessMinimum, JsonMaterial.Iridescence.IridescenceThicknessMinimum)
1015       Вызывает GetValue(Inputs::IridescenceThicknessMaximum, JsonMaterial.Iridescence.IridescenceThicknessMaximum)
1016       Вызывает GetValue(Inputs::IridescenceThicknessTexture, JsonMaterial.Iridescence.IridescenceThicknessTexture)
1019       Вызывает GetValue(Inputs::AnisotropyStrength, JsonMaterial.Anisotropy.AnisotropyStrength)
1020       Вызывает GetValue(Inputs::AnisotropyRotation, JsonMaterial.Anisotropy.AnisotropyRotation)
1021       Вызывает GetValue(Inputs::AnisotropyTexture, JsonMaterial.Anisotropy.AnisotropyTexture)
1025     Вызывает GetValue(Inputs::EmissiveTexture, JsonMaterial.EmissiveTexture)
1026     Вызывает GetValue(Inputs::EmissiveFactor, JsonMaterial.EmissiveFactor)
1027     Вызывает GetValue(Inputs::EmissiveStrength, JsonMaterial.EmissiveStrength)
1029     Вызывает GetValue(Inputs::NormalTexture, JsonMaterial.NormalTexture)
1030     Вызывает GetValue(Inputs::NormalScale, JsonMaterial.NormalTexture.Scale)
1032     Вызывает GetValue(Inputs::OcclusionTexture, JsonMaterial.OcclusionTexture)
1033     Вызывает GetValue(Inputs::OcclusionStrength, JsonMaterial.OcclusionTexture.Strength)
1035     Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::ClearCoat)
1037       Вызывает GetValue(Inputs::ClearCoatTexture, JsonMaterial.ClearCoat.ClearCoatTexture)
1038       Вызывает GetValue(Inputs::ClearCoatFactor, JsonMaterial.ClearCoat.ClearCoatFactor)
1040       Вызывает GetValue(Inputs::ClearCoatRoughnessTexture, JsonMaterial.ClearCoat.ClearCoatRoughnessTexture)
1041       Вызывает GetValue(Inputs::ClearCoatRoughnessFactor, JsonMaterial.ClearCoat.ClearCoatRoughnessFactor)
1043       Вызывает GetValue(Inputs::ClearCoatNormalTexture, JsonMaterial.ClearCoat.ClearCoatNormalTexture)
1044       Вызывает GetValue(Inputs::ClearCoatNormalScale, JsonMaterial.ClearCoat.ClearCoatNormalTexture.Scale)
1046     Иначе
1046       Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::Sheen)
1048         Вызывает GetValue(Inputs::SheenColorFactor, JsonMaterial.Sheen.ColorFactor)
1049         Вызывает GetValue(Inputs::SheenColorTexture, JsonMaterial.Sheen.ColorTexture)
1050         Вызывает GetValue(Inputs::SheenRoughnessFactor, JsonMaterial.Sheen.RoughnessFactor)
1051         Вызывает GetValue(Inputs::SheenRoughnessTexture, JsonMaterial.Sheen.RoughnessTexture)
1053       Иначе
1053         Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::Transmission)
1055           Вызывает GetValue(Inputs::TransmissionFactor, JsonMaterial.Transmission.Factor)
1056           Вызывает GetValue(Inputs::TransmissionTexture, JsonMaterial.Transmission.Texture)
1058           Объявляет — float AlphaMode;
1059           Если (GetValue(Inputs::AlphaMode, AlphaMode))
1061             Записывает в JsonMaterial.AlphaMode значение EGLTFJsonAlphaMode(FMath::RoundToInt(AlphaMode))
1064         Иначе
1064           Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::SpecularGlossiness)
1066             Вызывает GetValue(Inputs::SpecFactor, JsonMaterial.PBRSpecularGlossiness.SpecularFactor)
1067             Вызывает GetValue(Inputs::GlossinessFactor, JsonMaterial.PBRSpecularGlossiness.GlossinessFactor)
1068             Вызывает GetValue(Inputs::SpecularGlossinessTexture, JsonMaterial.PBRSpecularGlossiness.SpecularGlossinessTexture)
```

<a id="sym-197024"></a>

## FGLTFPropertyBakeOutput::FGLTFPropertyBakeOutput

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 18 · function

```
FGLTFPropertyBakeOutput::FGLTFPropertyBakeOutput(const TGLTFSharedArray<FColor> & Pixels,FIntPoint Size,float EmissiveScale,bool bSRGB)
```

AST · строки 18–29

```
19 Инициализирует — : Pixels(Pixels) , Size(Size) , EmissiveScale(EmissiveScale) , bIsConstant(Pixels->Num() == 1)
24 Если (bIsConstant)
26   Объявляет — const FColor& Pixel = (*Pixels)[0];
27   Записывает в ConstantValue значение bSRGB ? FLinearColor(Pixel) : Pixel.ReinterpretAsLinear()
```

<a id="sym-197025"></a>

## FGLTFMaterialUtilities::GetDefaultMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 40 · prototype

```
UMaterialInterface * FGLTFMaterialUtilities::GetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0197.md#sym-196988)

<a id="sym-197026"></a>

## FGLTFMaterialUtilities::IsClearCoatBottomNormalEnabled

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 42 · prototype

```
bool FGLTFMaterialUtilities::IsClearCoatBottomNormalEnabled()
```

[Разбор связанной реализации](symbols-0197.md#sym-196989)

<a id="sym-197027"></a>

## FGLTFMaterialUtilities::GetRichestShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 44 · prototype

```
EMaterialShadingModel FGLTFMaterialUtilities::GetRichestShadingModel(const FMaterialShadingModelField & ShadingModels)
```

[Разбор связанной реализации](symbols-0198.md#sym-197011)

<a id="sym-197028"></a>

## FGLTFMaterialUtilities::ShadingModelsToString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 45 · prototype

```
FString FGLTFMaterialUtilities::ShadingModelsToString(const FMaterialShadingModelField & ShadingModels)
```

[Разбор связанной реализации](symbols-0198.md#sym-197012)

<a id="sym-197029"></a>

## FGLTFMaterialUtilities::NeedsMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 47 · prototype

```
bool FGLTFMaterialUtilities::NeedsMeshData(const UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197013)

<a id="sym-197030"></a>

## FGLTFMaterialUtilities::NeedsMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 48 · prototype

```
bool FGLTFMaterialUtilities::NeedsMeshData(const TArray<const UMaterialInterface * > & Materials)
```

[Разбор связанной реализации](symbols-0198.md#sym-197014)

<a id="sym-197031"></a>

## FGLTFMaterialUtilities::GetShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 50 · prototype

```
EMaterialShadingModel FGLTFMaterialUtilities::GetShadingModel(const UMaterialInterface * Material,FString & OutMessage)
```

[Разбор связанной реализации](symbols-0198.md#sym-197015)

<a id="sym-197032"></a>

## FGLTFMaterialUtilities::ToTextureAddress

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 52 · prototype

```
TextureAddress FGLTFMaterialUtilities::ToTextureAddress(float Value)
```

[Разбор связанной реализации](symbols-0198.md#sym-197016)

<a id="sym-197033"></a>

## FGLTFMaterialUtilities::FromTextureWrap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 53 · prototype

```
float FGLTFMaterialUtilities::FromTextureWrap(EGLTFJsonTextureWrap Value)
```

[Разбор связанной реализации](symbols-0198.md#sym-197017)

<a id="sym-197034"></a>

## FGLTFMaterialUtilities::IsNormalMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 56 · prototype

```
bool FGLTFMaterialUtilities::IsNormalMap(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196990)

<a id="sym-197035"></a>

## FGLTFMaterialUtilities::IsSRGB

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 57 · prototype

```
bool FGLTFMaterialUtilities::IsSRGB(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196991)

<a id="sym-197036"></a>

## FGLTFMaterialUtilities::GetAttributeID

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 59 · prototype

```
FGuid FGLTFMaterialUtilities::GetAttributeID(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196992)

<a id="sym-197037"></a>

## FGLTFMaterialUtilities::GetAttributeIDChecked

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 60 · prototype

```
FGuid FGLTFMaterialUtilities::GetAttributeIDChecked(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196993)

<a id="sym-197038"></a>

## FGLTFMaterialUtilities::GetPropertyDefaultValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 62 · prototype

```
FVector4f FGLTFMaterialUtilities::GetPropertyDefaultValue(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196994)

<a id="sym-197039"></a>

## FGLTFMaterialUtilities::GetPropertyMask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 63 · prototype

```
FVector4f FGLTFMaterialUtilities::GetPropertyMask(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196995)

<a id="sym-197040"></a>

## FGLTFMaterialUtilities::GetInputForProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 65 · prototype

```
const FExpressionInput * FGLTFMaterialUtilities::GetInputForProperty(const UMaterialInterface * Material,const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196996)

<a id="sym-197041"></a>

## FGLTFMaterialUtilities::GetInputForProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 68 · function

```
const FMaterialInput<InputType> * FGLTFMaterialUtilities::GetInputForProperty(const UMaterialInterface * Material,const FMaterialPropertyEx & Property)
```

AST · строки 68–72

```
70 Объявляет — const FExpressionInput* ExpressionInput = GetInputForProperty(Material, Property);
71 Возвращает static_cast<const FMaterialInput<InputType>*>(ExpressionInput)
```

<a id="sym-197042"></a>

## FGLTFMaterialUtilities::GetCustomOutputByName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 74 · prototype

```
UMaterialExpressionCustomOutput * FGLTFMaterialUtilities::GetCustomOutputByName(const UMaterialInterface * Material,const FString & FunctionName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196997)

<a id="sym-197043"></a>

## FGLTFMaterialUtilities::BakeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 76 · prototype

```
FGLTFPropertyBakeOutput FGLTFMaterialUtilities::BakeMaterialProperty(const FIntPoint & OutputSize,const FMaterialPropertyEx & Property,const UMaterialInterface * Material,const FBox2f & TexCoordBounds,int32 TexCoordIndex,const FGLTFMeshData * MeshData,const FGLTFIndexArray & MeshSectionIndices,bool bFillAlpha,bool bAdjustNormalmaps)
```

[Разбор связанной реализации](symbols-0197.md#sym-196998)

<a id="sym-197044"></a>

## FGLTFMaterialUtilities::AddTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 78 · prototype

```
FGLTFJsonTexture * FGLTFMaterialUtilities::AddTexture(FGLTFConvertBuilder & Builder,TGLTFSharedArray<FColor> & Pixels,const FIntPoint & TextureSize,bool bIgnoreAlpha,bool bIsNormalMap,const FString & TextureName,TextureAddress TextureAddress,TextureFilter TextureFilter)
```

[Разбор связанной реализации](symbols-0197.md#sym-196999)

<a id="sym-197045"></a>

## FGLTFMaterialUtilities::GetMask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 80 · prototype

```
FLinearColor FGLTFMaterialUtilities::GetMask(const FExpressionInput & ExpressionInput)
```

[Разбор связанной реализации](symbols-0197.md#sym-197000)

<a id="sym-197046"></a>

## FGLTFMaterialUtilities::GetMaskComponentCount

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 81 · prototype

```
uint32 FGLTFMaterialUtilities::GetMaskComponentCount(const FExpressionInput & ExpressionInput)
```

[Разбор связанной реализации](symbols-0198.md#sym-197001)

<a id="sym-197047"></a>

## FGLTFMaterialUtilities::TryGetMaxTextureSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 83 · prototype

```
bool FGLTFMaterialUtilities::TryGetMaxTextureSize(const UMaterialInterface * Material,const FMaterialPropertyEx & Property,FIntPoint & OutMaxSize)
```

[Разбор связанной реализации](symbols-0198.md#sym-197002)

<a id="sym-197048"></a>

## FGLTFMaterialUtilities::TryGetMaxTextureSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 84 · prototype

```
bool FGLTFMaterialUtilities::TryGetMaxTextureSize(const UMaterialInterface * Material,const FMaterialPropertyEx & PropertyA,const FMaterialPropertyEx & PropertyB,FIntPoint & OutMaxSize)
```

[Разбор связанной реализации](symbols-0198.md#sym-197003)

<a id="sym-197049"></a>

## FGLTFMaterialUtilities::GetTextureFromSample

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 86 · prototype

```
UTexture * FGLTFMaterialUtilities::GetTextureFromSample(const UMaterialInterface * Material,const UMaterialExpressionTextureSample * SampleExpression)
```

[Разбор связанной реализации](symbols-0198.md#sym-197004)

<a id="sym-197050"></a>

## FGLTFMaterialUtilities::TryGetTextureCoordinateIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 88 · prototype

```
bool FGLTFMaterialUtilities::TryGetTextureCoordinateIndex(const UMaterialExpressionTextureSample * TextureSample,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0198.md#sym-197005)

<a id="sym-197051"></a>

## FGLTFMaterialUtilities::GetAllTextureCoordinateIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 89 · prototype

```
void FGLTFMaterialUtilities::GetAllTextureCoordinateIndices(const UMaterialInterface * Material,const FMaterialPropertyEx & Property,FGLTFIndexArray & OutTexCoords)
```

[Разбор связанной реализации](symbols-0198.md#sym-197006)

<a id="sym-197052"></a>

## FGLTFMaterialUtilities::AnalyzeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 91 · prototype

```
void FGLTFMaterialUtilities::AnalyzeMaterialProperty(const UMaterialInterface * Material,const FMaterialPropertyEx & InProperty,FMaterialAnalysisResult & OutAnalysis)
```

[Разбор связанной реализации](symbols-0198.md#sym-197007)

<a id="sym-197053"></a>

## FGLTFMaterialUtilities::EvaluateShadingModelExpression

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 93 · prototype

```
FMaterialShadingModelField FGLTFMaterialUtilities::EvaluateShadingModelExpression(const UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197009)

<a id="sym-197054"></a>

## FGLTFMaterialUtilities::GetAllInputExpressionsOfType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 97 · prototype

```
void FGLTFMaterialUtilities::GetAllInputExpressionsOfType(const UMaterialInterface * Material,const FMaterialPropertyEx & Property,TArray<ExpressionType * > & OutExpressions)
```

[Разбор связанной реализации](symbols-0198.md#sym-197010)

<a id="sym-197055"></a>

## FGLTFImportMaterialMatchMakingHelper::FGLTFImportMaterialMatchMakingHelper

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 112 · prototype

```
FGLTFImportMaterialMatchMakingHelper::FGLTFImportMaterialMatchMakingHelper(FGLTFConvertBuilder & InBuilder,const UMaterialInterface * InMaterial,FGLTFJsonMaterial & InJsonMaterial)
```

[Разбор связанной реализации](symbols-0198.md#sym-197018)

<a id="sym-197056"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 116 · prototype

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,float & OutValue)
```

[Разбор связанной реализации](symbols-0198.md#sym-197019)

<a id="sym-197057"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 117 · prototype

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,FGLTFJsonColor3 & OutValue)
```

[Разбор связанной реализации](symbols-0198.md#sym-197020)

<a id="sym-197058"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 118 · prototype

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,FGLTFJsonColor4 & OutValue,bool HandleAsColor)
```

[Разбор связанной реализации](symbols-0198.md#sym-197021)

<a id="sym-197059"></a>

## FGLTFImportMaterialMatchMakingHelper::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 119 · prototype

```
bool FGLTFImportMaterialMatchMakingHelper::GetValue(const FString & InputKey,FGLTFJsonTextureInfo & OutValue)
```

[Разбор связанной реализации](symbols-0198.md#sym-197022)

<a id="sym-197060"></a>

## FGLTFImportMaterialMatchMakingHelper::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.h, строка 121 · prototype

```
void FGLTFImportMaterialMatchMakingHelper::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197023)

<a id="sym-197061"></a>

## FGLTFMaterialVariantConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialVariantConverters.cpp, строка 12 · function

```
FGLTFJsonMaterialVariant * FGLTFMaterialVariantConverter::Convert(const UVariant * Variant)
```

AST · строки 12–83

```
14 Если (Variant == nullptr || Builder.ExportOptions->ExportMaterialVariants == EGLTFMaterialVariantMode::None)
16   Возвращает nullptr
19 Операция — typedef TTuple<FGLTFJsonPrimitive*, FGLTFJsonMaterial*> FGLTFPrimitiveMaterial;
20 Объявляет — TArray<TTuple<FGLTFJsonPrimitive*, FGLTFJsonMaterial*>> PrimitiveMaterials;
22 Перебор — for (const UVariantObjectBinding* Binding: Variant->GetBindings())
24   Перебор — for (const UPropertyValue* Property: Binding->GetCapturedProperties())
26     Если (!const_cast<UPropertyValue*>(Property)->Resolve() || !Property->HasRecordedData())
28       Переходит к следующей итерации — continue;
31     Если (const UPropertyValueMaterial* MaterialProperty = Cast<UPropertyValueMaterial>(Property))
33       Объявляет — FGLTFJsonPrimitive* Primitive = nullptr;
34       Объявляет — FGLTFJsonMaterial* JsonMaterial;
36       Если (TryParseMaterialProperty(Primitive, JsonMaterial, MaterialProperty))
38         Вызывает PrimitiveMaterials.Add(MakeTuple(Primitive, JsonMaterial))
44 Если (PrimitiveMaterials.Num() < 1)
48   Возвращает nullptr
51 Объявляет — FGLTFJsonMaterialVariant* MaterialVariant = Builder.AddMaterialVariant();
55 Записывает в MaterialVariant->Name значение Variant->GetDisplayText().ToString()
57 Перебор — for (const FGLTFPrimitiveMaterial& PrimitiveMaterial: PrimitiveMaterials)
59   Объявляет — FGLTFJsonPrimitive* Primitive = PrimitiveMaterial.Key;
60   Объявляет — FGLTFJsonMaterial* Material = PrimitiveMaterial.Value;
62   Объявляет — FGLTFJsonMaterialVariantMapping* ExistingMapping = Primitive->MaterialVariantMappings.FindByPredicate( [Material](const FGLTFJsonMaterialVariantMapping& Mapping) { return Mapping.Material == Material; });
68   Если (ExistingMapping != nullptr)
70     Вызывает ExistingMapping->Variants.AddUnique(MaterialVariant)
72   Иначе
74     Объявляет — FGLTFJsonMaterialVariantMapping Mapping;
75     Записывает в Mapping.Material значение Material
76     Вызывает Mapping.Variants.Add(MaterialVariant)
78     Вызывает Primitive->MaterialVariantMappings.Add(Mapping)
82 Возвращает MaterialVariant
```

<a id="sym-197062"></a>

## FGLTFMaterialVariantConverter::Convert::__anona74e1b010102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialVariantConverters.cpp, строка 64 · function

```
FGLTFMaterialVariantConverter::Convert::__anona74e1b010102(const FGLTFJsonMaterialVariantMapping& Mapping)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [Material]
65 Возвращает Mapping.Material == Material
```

<a id="sym-197063"></a>

## FGLTFMaterialVariantConverter::TryParseMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialVariantConverters.cpp, строка 85 · function

```
bool FGLTFMaterialVariantConverter::TryParseMaterialProperty(FGLTFJsonPrimitive * & OutPrimitive,FGLTFJsonMaterial * & OutMaterial,const UPropertyValueMaterial * Property) const
```

AST · строки 85–149

```
87 Объявляет — const UMeshComponent* Target = static_cast<UMeshComponent*>(Property->GetPropertyParentContainerAddress());
88 Если (Target == nullptr)
90   Вызывает Builder.LogWarning(FString::Printf( TEXT("Variant property %s must belong to a mesh component, the property will be skipped"), *FGLTFVariantUtilities::GetLogContext(Property)))
93   Возвращает false
96 Объявляет — const AActor* Owner = Target->GetOwner();
97 Если (Owner == nullptr)
99   Вызывает Builder.LogWarning(FString::Printf( TEXT("Variant property %s must belong to an actor, the property will be skipped"), *FGLTFVariantUtilities::GetLogContext(Property)))
102   Возвращает false
105 Если (!Builder.IsSelectedActor(Owner))
107   Вызывает Builder.LogWarning(FString::Printf( TEXT("Variant property %s doesn't belong to an actor selected for export, the property will be skipped"), *FGLTFVariantUtilities::GetLogContext(Property)))
110   Возвращает false
113 Объявляет — const TArray<FCapturedPropSegment>& CapturedPropSegments = Property->GetCapturedPropSegments();
114 Объявляет — const int32 NumPropSegments = CapturedPropSegments.Num();
116 Если (NumPropSegments < 1)
118   Вызывает Builder.LogWarning(FString::Printf( TEXT("Failed to parse material index for variant property %s, the property will be skipped"), *FGLTFVariantUtilities::GetLogContext(Property)))
121   Возвращает false
126 Вызывает const_cast<UPropertyValueMaterial*>(Property)->GetRecordedData()
128 Объявляет — const UMaterialInterface* Material = const_cast<UPropertyValueMaterial*>(Property)->GetMaterial();
129 Если (Material == nullptr)
133   Вызывает Builder.LogWarning(FString::Printf( TEXT("No material assigned, the property will be skipped. Context: %s"), *FGLTFVariantUtilities::GetLogContext(Property)))
136   Возвращает false
139 Вызывает Builder.RegisterObjectVariant(Target, Property)
140 Вызывает Builder.RegisterObjectVariant(Owner, Property)
142 Объявляет — const int32 MaterialIndex = CapturedPropSegments[NumPropSegments - 1].PropertyIndex;
143 Объявляет — FGLTFJsonMesh* JsonMesh = Builder.AddUniqueMesh(Target);
145 Записывает в OutPrimitive значение &JsonMesh->Primitives[MaterialIndex]
146 Записывает в OutMaterial значение FGLTFVariantUtilities::AddUniqueMaterial(Builder, Material, Target, MaterialIndex)
148 Возвращает true
```

<a id="sym-197064"></a>

## FGLTFStaticMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 17 · function

```
void FGLTFStaticMeshConverter::Sanitize(const UStaticMesh * & StaticMesh,const UStaticMeshComponent * & StaticMeshComponent,FGLTFMaterialArray & Materials,int32 & LODIndex)
```

AST · строки 17–38

```
19 Вызывает FGLTFMeshUtilities::ResolveMaterials(Materials, StaticMeshComponent, StaticMesh)
20 Вызывает Builder.ResolveProxies(Materials)
22 Записывает в LODIndex значение Builder.SanitizeLOD(StaticMesh, StaticMeshComponent, LODIndex)
24 Если (StaticMeshComponent != nullptr)
26   Объявляет — const bool bUsesMeshData = Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::UseMeshData && FGLTFMaterialUtilities::NeedsMeshData(Materials);
29   Объявляет — const bool bIsReferencedByVariant = Builder.GetObjectVariants(StaticMeshComponent) != nullptr;
33   Если (!bUsesMeshData && !bIsReferencedByVariant)
35     Записывает в StaticMeshComponent значение nullptr
```

<a id="sym-197065"></a>

## FGLTFStaticMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 40 · function

```
FGLTFJsonMesh * FGLTFStaticMeshConverter::Convert(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,FGLTFMaterialArray Materials,int32 LODIndex)
```

AST с фрагментами · строки 40–71

```
42 Ветка препроцессора — #if !WITH_EDITOR
43   Если (StaticMesh && !StaticMesh->bAllowCPUAccess)
45     Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Export of mesh %s can in runtime be speed-up by checking 'Allow CPU Access' in asset settings"), *StaticMesh->GetName()))
51 Объявляет — int32 MaterialCount = 0;
52 Если (StaticMesh)
54   Ветка препроцессора — #if WITH_EDITORONLY_DATA
55     Если (Builder.ExportOptions->bExportSourceModel)
57       Записывает в MaterialCount значение UE::MeshParser::Private::GetNumberOfValidPolygons(StaticMesh, LODIndex)
59     Фрагмент с неоднозначным синтаксисом — else
62   Записывает в MaterialCount значение FGLTFMeshUtilities::GetMaterials(StaticMesh).Num()
66 Объявляет — FGLTFJsonMesh* JsonMesh = Builder.AddMesh();
67 Вызывает JsonMesh->Primitives.AddDefaulted(MaterialCount)
69 Вызывает Builder.ScheduleSlowTask<FGLTFDelayedStaticMeshTask>(Builder, MeshSectionConverter, StaticMesh, StaticMeshComponent, Materials, LODIndex, JsonMesh)
70 Возвращает JsonMesh
```

<a id="sym-197066"></a>

## FGLTFSkeletalMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 73 · function

```
void FGLTFSkeletalMeshConverter::Sanitize(const USkeletalMesh * & SkeletalMesh,const USkeletalMeshComponent * & SkeletalMeshComponent,FGLTFMaterialArray & Materials,int32 & LODIndex)
```

AST · строки 73–94

```
75 Вызывает FGLTFMeshUtilities::ResolveMaterials(Materials, SkeletalMeshComponent, SkeletalMesh)
76 Вызывает Builder.ResolveProxies(Materials)
78 Записывает в LODIndex значение Builder.SanitizeLOD(SkeletalMesh, SkeletalMeshComponent, LODIndex)
80 Если (SkeletalMeshComponent != nullptr)
82   Объявляет — const bool bUsesMeshData = Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::UseMeshData && FGLTFMaterialUtilities::NeedsMeshData(Materials);
85   Объявляет — const bool bIsReferencedByVariant = Builder.GetObjectVariants(SkeletalMeshComponent) != nullptr;
89   Если (!bUsesMeshData && !bIsReferencedByVariant)
91     Записывает в SkeletalMeshComponent значение nullptr
```

<a id="sym-197067"></a>

## FGLTFSkeletalMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 96 · function

```
FGLTFJsonMesh * FGLTFSkeletalMeshConverter::Convert(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,FGLTFMaterialArray Materials,int32 LODIndex)
```

AST с фрагментами · строки 96–128

```
98 Ветка препроцессора — #if !WITH_EDITOR
99   Если (SkeletalMesh && !SkeletalMesh->GetLODInfo(LODIndex)->bAllowCPUAccess)
101     Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Export of mesh %s (LOD %d) can in runtime be speed-up by checking 'Allow CPU Access' in asset settings"), *SkeletalMesh->GetName(), LODIndex))
108 Объявляет — int32 MaterialCount = 0;
109 Если (SkeletalMesh)
111   Ветка препроцессора — #if WITH_EDITORONLY_DATA
112     Если (Builder.ExportOptions->bExportSourceModel)
114       Записывает в MaterialCount значение UE::MeshParser::Private::GetNumberOfValidPolygons(SkeletalMesh, LODIndex)
116     Фрагмент с неоднозначным синтаксисом — else
119   Записывает в MaterialCount значение FGLTFMeshUtilities::GetMaterials(SkeletalMesh).Num()
123 Объявляет — FGLTFJsonMesh* JsonMesh = Builder.AddMesh();
124 Вызывает JsonMesh->Primitives.AddDefaulted(MaterialCount)
126 Вызывает Builder.ScheduleSlowTask<FGLTFDelayedSkeletalMeshTask>(Builder, MeshSectionConverter, SkeletalMesh, SkeletalMeshComponent, Materials, LODIndex, JsonMesh)
127 Возвращает JsonMesh
```

<a id="sym-197068"></a>

## FGLTFSplineMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 131 · function

```
void FGLTFSplineMeshConverter::Sanitize(const UStaticMesh * & StaticMesh,const USplineMeshComponent * & SplineMeshComponent,FGLTFMaterialArray & Materials,int32 & LODIndex)
```

AST · строки 131–139

```
135 Вызывает FGLTFMeshUtilities::ResolveMaterials(Materials, SplineMeshComponent, StaticMesh)
136 Вызывает Builder.ResolveProxies(Materials)
138 Записывает в LODIndex значение Builder.SanitizeLOD(StaticMesh, SplineMeshComponent, LODIndex)
```

<a id="sym-197069"></a>

## FGLTFSplineMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 141 · function

```
FGLTFJsonMesh * FGLTFSplineMeshConverter::Convert(const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,FGLTFMaterialArray Materials,int32 LODIndex)
```

AST с фрагментами · строки 141–176

```
143 Ветка препроцессора — #if !WITH_EDITOR
144   Если (StaticMesh && !StaticMesh->bAllowCPUAccess)
146     Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Export of mesh %s can in runtime be speed-up by checking 'Allow CPU Access' in asset settings"), *StaticMesh->GetName()))
152 Объявляет — int32 MaterialCount = 0;
153 Если (StaticMesh)
155   Ветка препроцессора — #if WITH_EDITORONLY_DATA
156     Если (Builder.ExportOptions->bExportSourceModel)
158       Записывает в MaterialCount значение UE::MeshParser::Private::GetNumberOfValidPolygons(StaticMesh, LODIndex)
160     Фрагмент с неоднозначным синтаксисом — else
163   Записывает в MaterialCount значение FGLTFMeshUtilities::GetMaterials(StaticMesh).Num()
167 Объявляет — FGLTFJsonMesh* JsonMesh = Builder.AddMesh();
168 Вызывает JsonMesh->Primitives.AddDefaulted(MaterialCount)
170 Если (StaticMesh && SplineMeshComponent)
172   Вызывает Builder.ScheduleSlowTask<FGLTFDelayedSplineMeshTask>(Builder, /*PositionBuffer,*/ MeshSectionConverter, StaticMesh, SplineMeshComponent, Materials, LODIndex, JsonMesh)
175 Возвращает JsonMesh
```

<a id="sym-197070"></a>

## FGLTFLandscapeMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 178 · function

```
void FGLTFLandscapeMeshConverter::Sanitize(const ULandscapeComponent * & LandscapeComponent,const UMaterialInterface * & LandscapeMaterial)
```

AST · строки 178–182

```
180 Вызывает FGLTFMeshUtilities::ResolveMaterials(LandscapeMaterial, LandscapeComponent)
181 Вызывает UGLTFMaterialExportOptions::ResolveProxy(LandscapeMaterial)
```

<a id="sym-197071"></a>

## FGLTFLandscapeMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshConverters.cpp, строка 184 · function

```
FGLTFJsonMesh * FGLTFLandscapeMeshConverter::Convert(const ULandscapeComponent * LandscapeComponent,const UMaterialInterface * LandscapeMaterial)
```

AST · строки 184–196

```
186 Объявляет — const int32 MaterialCount = 1;
187 Объявляет — FGLTFJsonMesh* JsonMesh = Builder.AddMesh();
188 Вызывает JsonMesh->Primitives.AddDefaulted(MaterialCount)
190 Если (LandscapeComponent && LandscapeMaterial)
192   Вызывает Builder.ScheduleSlowTask<FGLTFDelayedLandscapeTask>(Builder, *LandscapeComponent, JsonMesh, *LandscapeMaterial)
195 Возвращает JsonMesh
```

<a id="sym-197072"></a>

## FGLTFMeshData::FGLTFMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshData.cpp, строка 21 · function

```
FGLTFMeshData::FGLTFMeshData(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex)
```

AST · строки 21–75

```
22 Инициализирует — : Parent(nullptr) , LODIndex(LODIndex) #if WITH_EDITOR , LightMap(nullptr) , LightMapResourceCluster(nullptr) , LightMapTexCoord(0)
30 Ветка препроцессора — #if WITH_EDITOR
31   Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
32   Вызывает FStaticMeshAttributes(Description).Register()
35 Если (StaticMeshComponent != nullptr)
37   Записывает в Name значение FGLTFNameUtilities::GetName(StaticMeshComponent)
39   Ветка препроцессора — #if WITH_EDITOR
40     Записывает в PrimitiveData значение { StaticMeshComponent }
44     Вызывает MeshMergeUtilities.RetrieveMeshDescription(StaticMeshComponent, LODIndex, Description, true)
46     Объявляет — constexpr int32 LightMapLODIndex = 0;
47     Если (StaticMeshComponent->LODData.IsValidIndex(LightMapLODIndex))
49       Объявляет — const FStaticMeshComponentLODInfo& LODData = StaticMeshComponent->LODData[LightMapLODIndex];
50       Объявляет — const FMeshMapBuildData* BuildData = StaticMeshComponent->GetMeshMapBuildData(LODData);
51       Если (BuildData != nullptr)
53         Записывает в LightMap значение BuildData->LightMap
54         Записывает в LightMapResourceCluster значение BuildData->ResourceCluster
59 Иначе
61   Вызывает StaticMesh->GetName(Name)
63   Ветка препроцессора — #if WITH_EDITOR
64     Записывает в PrimitiveData значение { StaticMesh }
65     Вызывает MeshMergeUtilities.RetrieveMeshDescription(StaticMesh, LODIndex, Description)
69 Ветка препроцессора — #if WITH_EDITOR
70   Записывает в LightMapTexCoord значение StaticMesh->GetLightMapCoordinateIndex()
71   Объявляет — const int32 NumTexCoords = FGLTFMeshUtilities::GetRenderData(StaticMesh, LODIndex).VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
72   Записывает в BakeUsingTexCoord значение FMath::Min(LightMapTexCoord, NumTexCoords - 1)
```

<a id="sym-197073"></a>

## FGLTFMeshData::FGLTFMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshData.cpp, строка 77 · function

```
FGLTFMeshData::FGLTFMeshData(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex)
```

AST · строки 77–139

```
78 Инициализирует — : Parent(nullptr) , LODIndex(LODIndex) #if WITH_EDITOR , LightMap(nullptr) , LightMapResourceCluster(nullptr) , LightMapTexCoord(0)
86 Ветка препроцессора — #if WITH_EDITOR
87   Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
88   Вызывает FStaticMeshAttributes(Description).Register()
91 Если (SkeletalMeshComponent != nullptr)
93   Записывает в Name значение FGLTFNameUtilities::GetName(SkeletalMeshComponent)
95   Ветка препроцессора — #if WITH_EDITOR
96     Записывает в PrimitiveData значение { SkeletalMeshComponent }
97     Вызывает MeshMergeUtilities.RetrieveMeshDescription(SkeletalMeshComponent, LODIndex, Description, true)
100 Иначе
102   Вызывает SkeletalMesh->GetName(Name)
104   Ветка препроцессора — #if WITH_EDITOR
105     Записывает в PrimitiveData значение { SkeletalMesh }
112     Если (UWorld* World = GEditor->GetEditorWorldContext().World())
114       Объявляет — FActorSpawnParameters SpawnParams;
115       Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
116       Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
117       Записывает в SpawnParams.bAllowDuringConstructionScript значение true
119       Если (AActor* TempActor = World->SpawnActor<AActor>(SpawnParams))
121         Объявляет — USkeletalMeshComponent* TempComponent = NewObject<USkeletalMeshComponent>(TempActor, TEXT(""), RF_Transient);
122         Вызывает TempComponent->RegisterComponent()
123         Вызывает TempComponent->SetSkeletalMesh(const_cast<USkeletalMesh*>(SkeletalMesh))
125         Вызывает MeshMergeUtilities.RetrieveMeshDescription(TempComponent, LODIndex, Description, true)
127         Вызывает World->DestroyActor(TempActor, false, false)
133 Ветка препроцессора — #if WITH_EDITOR
135   Объявляет — const int32 NumTexCoords = FGLTFMeshUtilities::GetRenderData(SkeletalMesh, LODIndex).StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
136   Записывает в BakeUsingTexCoord значение NumTexCoords - 1
```

<a id="sym-197074"></a>

## FGLTFMeshData::GetParent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshData.cpp, строка 141 · function

```
const FGLTFMeshData * FGLTFMeshData::GetParent() const
```

AST · строки 141–144

```
143 Возвращает Parent != nullptr ? Parent : this
```

<a id="sym-197075"></a>

## TGLTFMeshDataConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshDataConverters.cpp, строка 10 · function

```
void TGLTFMeshDataConverter::Sanitize(const MeshType * & Mesh,const MeshComponentType * & MeshComponent,int32 & LODIndex)
```

AST · строки 10–13

```
12 Записывает в LODIndex значение Builder.SanitizeLOD(Mesh, MeshComponent, LODIndex)
```

<a id="sym-197076"></a>

## TGLTFMeshDataConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshDataConverters.cpp, строка 16 · function

```
const FGLTFMeshData * TGLTFMeshDataConverter::Convert(const MeshType * Mesh,const MeshComponentType * MeshComponent,int32 LODIndex)
```

AST · строки 16–26

```
18 Объявляет — TUniquePtr<FGLTFMeshData> Output = MakeUnique<FGLTFMeshData>(Mesh, MeshComponent, LODIndex);
20 Если (MeshComponent != nullptr)
22   Записывает в Output->Parent значение this->GetOrAdd(Mesh, nullptr, LODIndex)
25 Возвращает Outputs.Add_GetRef(MoveTemp(Output)).Get()
```

<a id="sym-197077"></a>

## FGLTFMeshSection::FGLTFMeshSection

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 12 · function

```
FGLTFMeshSection::FGLTFMeshSection(const UStaticMesh * StaticMesh,int32 LODIndex,const FGLTFIndexArray & SectionIndices)
```

AST · строки 12–30

```
13 Инициализирует — : SectionIndices(SectionIndices) , MaxBoneIndex(0)
16 Вызывает StaticMesh->GetName(Name)
18 Объявляет — const FStaticMeshLODResources& RenderData = FGLTFMeshUtilities::GetRenderData(StaticMesh, LODIndex);
19 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetIndices(&RenderData.IndexBuffer);
20 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
22 Если (RenderData.IndexBuffer.Is32Bit())
24   Вызывает Init(RenderData.Sections, reinterpret_cast<const uint32*>(SourceData))
26 Иначе
28   Вызывает Init(RenderData.Sections, reinterpret_cast<const uint16*>(SourceData))
```

<a id="sym-197078"></a>

## FGLTFMeshSection::FGLTFMeshSection

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 32 · function

```
FGLTFMeshSection::FGLTFMeshSection(const USkeletalMesh * SkeletalMesh,int32 LODIndex,const FGLTFIndexArray & SectionIndices)
```

AST · строки 32–50

```
33 Инициализирует — : SectionIndices(SectionIndices) , MaxBoneIndex(0)
36 Вызывает SkeletalMesh->GetName(Name)
38 Объявляет — const FSkeletalMeshLODRenderData& RenderData = FGLTFMeshUtilities::GetRenderData(SkeletalMesh, LODIndex);
39 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetIndices(RenderData.MultiSizeIndexContainer.GetIndexBuffer());
40 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
42 Если (RenderData.MultiSizeIndexContainer.GetDataTypeSize() != sizeof(uint16))
44   Вызывает Init(RenderData.RenderSections, reinterpret_cast<const uint32*>(SourceData))
46 Иначе
48   Вызывает Init(RenderData.RenderSections, reinterpret_cast<const uint16*>(SourceData))
```

<a id="sym-197079"></a>

## FGLTFMeshSection::Init

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 53 · function

```
void FGLTFMeshSection::Init(const SectionArrayType & Sections,const IndexType * SourceData)
```

AST · строки 53–116

```
55 Если (SourceData == nullptr)
58   Завершает вызов без значения
61 Объявляет — uint32 TotalIndexCount = 0;
62 Перебор — for (const int32 SectionIndex : SectionIndices)
64   Обновляет TotalIndexCount операцией += с Sections[SectionIndex].NumTriangles * 3
67 Вызывает IndexMap.Reserve(TotalIndexCount)
68 Вызывает IndexBuffer.AddUninitialized(TotalIndexCount)
69 Вызывает BoneMapLookup.Reserve(TotalIndexCount)
71 Объявляет — TMap<uint32, uint32> IndexLookup;
73 Перебор — for (const int32 SectionIndex : SectionIndices)
75   Объявляет — const typename SectionArrayType::ElementType& Section = Sections[SectionIndex];
76   Объявляет — const TArray<FBoneIndexType>& BoneMap = GetBoneMap(Section);
78   Объявляет — const uint32 IndexOffset = GetIndexOffset(Section);
79   Объявляет — const uint32 IndexCount = Section.NumTriangles * 3;
80   Объявляет — const uint32 BoneMapIndex = BoneMaps.Num();
82   Цикл — for (uint32 Index = 0; Index < IndexCount; Index++)
84     Объявляет — const uint32 OldIndex = SourceData[IndexOffset + Index];
85     Объявляет — uint32 NewIndex;
87     Если (const uint32* FoundIndex = IndexLookup.Find(OldIndex))
89       Записывает в NewIndex значение *FoundIndex
91     Иначе
93       Записывает в NewIndex значение IndexMap.Num()
94       Вызывает IndexLookup.Add(OldIndex, NewIndex)
95       Вызывает IndexMap.Add(OldIndex)
97       Если (BoneMap.Num() > 0)
99         Вызывает BoneMapLookup.Add(BoneMapIndex)
103     Записывает в IndexBuffer[Index] значение NewIndex
106   Если (BoneMap.Num() > 0)
108     Вызывает BoneMaps.Add(BoneMap)
110     Если (const FBoneIndexType* MaxSectionBoneIndex = Algo::MaxElement(BoneMap))
112       Записывает в MaxBoneIndex значение FMath::Max(*MaxSectionBoneIndex, MaxBoneIndex)
```

<a id="sym-197080"></a>

## FGLTFMeshSection::ToString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 118 · function

```
FString FGLTFMeshSection::ToString() const
```

AST · строки 118–126

```
120 Возвращает FString::Printf( TEXT("%s (section%s %s)"), *Name, SectionIndices.Num() > 1 ? TEXT("s") : TEXT(""), *FString::JoinBy(SectionIndices, TEXT(", "), FString::FromInt) )
```

<a id="sym-197081"></a>

## FGLTFMeshSection::GetIndexOffset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 128 · function

```
uint32 FGLTFMeshSection::GetIndexOffset(const FStaticMeshSection & Section)
```

AST · строки 128–131

```
130 Возвращает Section.FirstIndex
```

<a id="sym-197082"></a>

## FGLTFMeshSection::GetIndexOffset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 133 · function

```
uint32 FGLTFMeshSection::GetIndexOffset(const FSkelMeshRenderSection & Section)
```

AST · строки 133–136

```
135 Возвращает Section.BaseIndex
```

<a id="sym-197083"></a>

## FGLTFMeshSection::GetBoneMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 138 · function

```
const TArray<FBoneIndexType> & FGLTFMeshSection::GetBoneMap(const FStaticMeshSection & Section)
```

Границы Ctags · строки 138–142

```
140 Объявляет — static const TArray<FBoneIndexType> BoneMap = {};
141 Возвращает BoneMap
```

<a id="sym-197084"></a>

## FGLTFMeshSection::GetBoneMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshSection.cpp, строка 144 · function

```
const TArray<FBoneIndexType> & FGLTFMeshSection::GetBoneMap(const FSkelMeshRenderSection & Section)
```

Границы Ctags · строки 144–147

```
146 Возвращает Section.BoneMap
```

<a id="sym-197085"></a>

## FGLTFMeshUtilities::FullyLoad

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 17 · function

```
void FGLTFMeshUtilities::FullyLoad(const UStaticMesh * InStaticMesh)
```

AST · строки 17–27

```
19 Объявляет — UStaticMesh* StaticMesh = const_cast<UStaticMesh*>(InStaticMesh);
21 Ветка препроцессора — #if WITH_EDITOR
22   Вызывает FStaticMeshCompilingManager::Get().FinishCompilation({ StaticMesh })
25 Вызывает StaticMesh->SetForceMipLevelsToBeResident(30.0f)
26 Вызывает StaticMesh->WaitForStreaming()
```

<a id="sym-197086"></a>

## FGLTFMeshUtilities::FullyLoad

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 29 · function

```
void FGLTFMeshUtilities::FullyLoad(const USkeletalMesh * InSkeletalMesh)
```

AST · строки 29–39

```
31 Объявляет — USkeletalMesh* SkeletalMesh = const_cast<USkeletalMesh*>(InSkeletalMesh);
33 Ветка препроцессора — #if WITH_EDITOR
34   Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ SkeletalMesh })
37 Вызывает SkeletalMesh->SetForceMipLevelsToBeResident(30.0f)
38 Вызывает SkeletalMesh->WaitForStreaming()
```

<a id="sym-197087"></a>

## FGLTFMeshUtilities::GetDefaultMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 41 · function

```
const UMaterialInterface * FGLTFMeshUtilities::GetDefaultMaterial()
```

AST · строки 41–45

```
43 Объявляет — static UMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
44 Возвращает DefaultMaterial
```

<a id="sym-197088"></a>

## FGLTFMeshUtilities::GetMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 47 · function

```
const TArray<FStaticMaterial> & FGLTFMeshUtilities::GetMaterials(const UStaticMesh * StaticMesh)
```

Возвращает результат StaticMesh->GetStaticMaterials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает StaticMesh->GetStaticMaterials()
```

<a id="sym-197089"></a>

## FGLTFMeshUtilities::GetMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 52 · function

```
const TArray<FSkeletalMaterial> & FGLTFMeshUtilities::GetMaterials(const USkeletalMesh * SkeletalMesh)
```

Возвращает результат SkeletalMesh->GetMaterials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает SkeletalMesh->GetMaterials()
```

<a id="sym-197090"></a>

## FGLTFMeshUtilities::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 57 · function

```
const UMaterialInterface * FGLTFMeshUtilities::GetMaterial(const UMaterialInterface * Material)
```

AST · строки 57–60

```
59 Возвращает Material
```

<a id="sym-197091"></a>

## FGLTFMeshUtilities::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 62 · function

```
const UMaterialInterface * FGLTFMeshUtilities::GetMaterial(const FStaticMaterial & Material)
```

AST · строки 62–65

```
64 Возвращает Material.MaterialInterface
```

<a id="sym-197092"></a>

## FGLTFMeshUtilities::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 67 · function

```
const UMaterialInterface * FGLTFMeshUtilities::GetMaterial(const FSkeletalMaterial & Material)
```

AST · строки 67–70

```
69 Возвращает Material.MaterialInterface
```

<a id="sym-197093"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 72 · function

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const UStaticMeshComponent * StaticMeshComponent,const UStaticMesh * StaticMesh)
```

AST · строки 72–85

```
74 Если (StaticMeshComponent != nullptr)
76   Вызывает ResolveMaterials(Materials, StaticMeshComponent->GetMaterials())
79 Если (StaticMesh != nullptr)
81   Вызывает ResolveMaterials(Materials, GetMaterials(StaticMesh))
84 Вызывает ResolveMaterials(Materials, GetDefaultMaterial())
```

<a id="sym-197094"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 87 · function

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh)
```

AST · строки 87–100

```
89 Если (SkeletalMeshComponent != nullptr)
91   Вызывает ResolveMaterials(Materials, SkeletalMeshComponent->GetMaterials())
94 Если (SkeletalMesh != nullptr)
96   Вызывает ResolveMaterials(Materials, GetMaterials(SkeletalMesh))
99 Вызывает ResolveMaterials(Materials, GetDefaultMaterial())
```

<a id="sym-197095"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 102 · function

```
void FGLTFMeshUtilities::ResolveMaterials(const UMaterialInterface * & LandscapeMaterial,const ULandscapeComponent * LandscapeComponent)
```

AST · строки 102–110

```
104 Записывает в LandscapeMaterial значение LandscapeComponent->GetLandscapeMaterial()
106 Если (LandscapeMaterial == nullptr)
108   Записывает в LandscapeMaterial значение GetDefaultMaterial()
```

<a id="sym-197096"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 113 · function

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const TArray<MaterialType> & Defaults)
```

AST · строки 113–126

```
115 Объявляет — const int32 Count = Defaults.Num();
116 Вызывает Materials.SetNumZeroed(Count)
118 Цикл — for (int32 Index = 0; Index < Count; ++Index)
120   Объявляет — const UMaterialInterface*& Material = Materials[Index];
121   Если (Material == nullptr)
123     Записывает в Material значение GetMaterial(Defaults[Index])
```

<a id="sym-197097"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 128 · function

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const UMaterialInterface * Default)
```

AST · строки 128–137

```
130 Перебор — for (const UMaterialInterface*& Material : Materials)
132   Если (Material == nullptr)
134     Записывает в Material значение Default
```

<a id="sym-197098"></a>

## FGLTFMeshUtilities::GetRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 139 · function

```
const FStaticMeshLODResources & FGLTFMeshUtilities::GetRenderData(const UStaticMesh * StaticMesh,int32 LODIndex)
```

Возвращает результат StaticMesh->GetLODForExport с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–142

```
141 Возвращает StaticMesh->GetLODForExport(LODIndex)
```

<a id="sym-197099"></a>

## FGLTFMeshUtilities::GetRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 144 · function

```
const FSkeletalMeshLODRenderData & FGLTFMeshUtilities::GetRenderData(const USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

Границы Ctags · строки 144–147

```
146 Возвращает SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex]
```

<a id="sym-197100"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 149 · function

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const UStaticMesh * StaticMesh,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 149–157

```
151 Если (StaticMesh == nullptr)
153   Возвращает {}
156 Возвращает GetSectionIndices(GetRenderData(StaticMesh, LODIndex), MaterialIndex)
```

<a id="sym-197101"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 159 · function

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const USkeletalMesh * SkeletalMesh,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 159–167

```
161 Если (SkeletalMesh == nullptr)
163   Возвращает {}
166 Возвращает GetSectionIndices(GetRenderData(SkeletalMesh, LODIndex), MaterialIndex)
```

<a id="sym-197102"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 169 · function

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const FStaticMeshLODResources & RenderData,int32 MaterialIndex)
```

AST · строки 169–185

```
171 Объявляет — const FStaticMeshSectionArray& Sections = RenderData.Sections;
173 Объявляет — FGLTFIndexArray SectionIndices;
174 Вызывает SectionIndices.Reserve(Sections.Num())
176 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
178   Если (Sections[SectionIndex].MaterialIndex == MaterialIndex)
180     Вызывает SectionIndices.Add(SectionIndex)
184 Возвращает SectionIndices
```

<a id="sym-197103"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 187 · function

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const FSkeletalMeshLODRenderData & RenderData,int32 MaterialIndex)
```

AST · строки 187–203

```
189 Объявляет — const TArray<FSkelMeshRenderSection>& Sections = RenderData.RenderSections;
191 Объявляет — FGLTFIndexArray SectionIndices;
192 Вызывает SectionIndices.Reserve(Sections.Num())
194 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
196   Если (Sections[SectionIndex].MaterialIndex == MaterialIndex)
198     Вызывает SectionIndices.Add(SectionIndex)
202 Возвращает SectionIndices
```

<a id="sym-197104"></a>

## FGLTFMeshUtilities::GetLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 205 · function

```
int32 FGLTFMeshUtilities::GetLOD(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 DefaultLOD)
```

AST · строки 205–210

```
207 Объявляет — const int32 ForcedLOD = StaticMeshComponent != nullptr ? StaticMeshComponent->ForcedLodModel - 1 : -1;
208 Объявляет — const int32 LOD = ForcedLOD > 0 ? ForcedLOD : FMath::Max(DefaultLOD, GetMinimumLOD(StaticMesh, StaticMeshComponent));
209 Возвращает FMath::Min(LOD, GetMaximumLOD(StaticMesh))
```

<a id="sym-197105"></a>

## FGLTFMeshUtilities::GetLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 212 · function

```
int32 FGLTFMeshUtilities::GetLOD(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 DefaultLOD)
```

AST · строки 212–217

```
214 Объявляет — const int32 ForcedLOD = SkeletalMeshComponent != nullptr ? SkeletalMeshComponent->GetForcedLOD() - 1 : -1;
215 Объявляет — const int32 LOD = ForcedLOD > 0 ? ForcedLOD : FMath::Max(DefaultLOD, GetMinimumLOD(SkeletalMesh, SkeletalMeshComponent));
216 Возвращает FMath::Min(LOD, GetMaximumLOD(SkeletalMesh))
```

<a id="sym-197106"></a>

## FGLTFMeshUtilities::GetLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 219 · function

```
int32 FGLTFMeshUtilities::GetLOD(const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,int32 DefaultLOD)
```

AST · строки 219–224

```
221 Объявляет — const int32 ForcedLOD = SplineMeshComponent != nullptr ? SplineMeshComponent->ForcedLodModel - 1 : -1;
222 Объявляет — const int32 LOD = ForcedLOD > 0 ? ForcedLOD : FMath::Max(DefaultLOD, GetMinimumLOD(StaticMesh, SplineMeshComponent));
223 Возвращает FMath::Min(LOD, GetMaximumLOD(StaticMesh))
```

<a id="sym-197107"></a>

## FGLTFMeshUtilities::GetMaximumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 226 · function

```
int32 FGLTFMeshUtilities::GetMaximumLOD(const UStaticMesh * StaticMesh)
```

AST · строки 226–229

```
228 Возвращает StaticMesh != nullptr ? StaticMesh->GetNumLODs() - 1 : -1
```

<a id="sym-197108"></a>

## FGLTFMeshUtilities::GetMaximumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 231 · function

```
int32 FGLTFMeshUtilities::GetMaximumLOD(const USkeletalMesh * SkeletalMesh)
```

AST · строки 231–243

```
233 Если (SkeletalMesh != nullptr)
235   Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
236   Если (RenderData != nullptr)
238     Возвращает RenderData->LODRenderData.Num() - 1
242 Возвращает -1
```

<a id="sym-197109"></a>

## FGLTFMeshUtilities::GetMinimumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 245 · function

```
int32 FGLTFMeshUtilities::GetMinimumLOD(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 245–258

```
247 Если (StaticMeshComponent != nullptr && StaticMeshComponent->bOverrideMinLOD)
249   Возвращает StaticMeshComponent->MinLOD
252 Если (StaticMesh != nullptr)
254   Возвращает StaticMesh->GetMinLOD().Default
257 Возвращает -1
```

<a id="sym-197110"></a>

## FGLTFMeshUtilities::GetMinimumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.cpp, строка 260 · function

```
int32 FGLTFMeshUtilities::GetMinimumLOD(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 260–273

```
262 Если (SkeletalMeshComponent != nullptr && SkeletalMeshComponent->bOverrideMinLod)
264   Возвращает SkeletalMeshComponent->MinLodModel
267 Если (SkeletalMesh != nullptr)
269   Возвращает SkeletalMesh->GetMinLod().Default
272 Возвращает -1
```

<a id="sym-197111"></a>

## FGLTFMeshUtilities::FullyLoad

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 21 · prototype

```
void FGLTFMeshUtilities::FullyLoad(const UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197085)

<a id="sym-197112"></a>

## FGLTFMeshUtilities::FullyLoad

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 22 · prototype

```
void FGLTFMeshUtilities::FullyLoad(const USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197086)

<a id="sym-197113"></a>

## FGLTFMeshUtilities::GetDefaultMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 24 · prototype

```
const UMaterialInterface * FGLTFMeshUtilities::GetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0198.md#sym-197087)

<a id="sym-197114"></a>

## FGLTFMeshUtilities::GetMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 26 · prototype

```
const TArray<FStaticMaterial> & FGLTFMeshUtilities::GetMaterials(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197088)

<a id="sym-197115"></a>

## FGLTFMeshUtilities::GetMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 27 · prototype

```
const TArray<FSkeletalMaterial> & FGLTFMeshUtilities::GetMaterials(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197089)

<a id="sym-197116"></a>

## FGLTFMeshUtilities::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 29 · prototype

```
const UMaterialInterface * FGLTFMeshUtilities::GetMaterial(const UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197090)

<a id="sym-197117"></a>

## FGLTFMeshUtilities::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 30 · prototype

```
const UMaterialInterface * FGLTFMeshUtilities::GetMaterial(const FStaticMaterial & Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197091)

<a id="sym-197118"></a>

## FGLTFMeshUtilities::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 31 · prototype

```
const UMaterialInterface * FGLTFMeshUtilities::GetMaterial(const FSkeletalMaterial & Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197092)

<a id="sym-197119"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 33 · prototype

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const UStaticMeshComponent * StaticMeshComponent,const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197093)

<a id="sym-197120"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 34 · prototype

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197094)

<a id="sym-197121"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 35 · prototype

```
void FGLTFMeshUtilities::ResolveMaterials(const UMaterialInterface * & LandscapeMaterial,const ULandscapeComponent * LandscapeComponent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197095)

<a id="sym-197122"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 38 · prototype

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const TArray<MaterialType> & Defaults)
```

[Разбор связанной реализации](symbols-0198.md#sym-197096)

<a id="sym-197123"></a>

## FGLTFMeshUtilities::ResolveMaterials

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 39 · prototype

```
void FGLTFMeshUtilities::ResolveMaterials(TArray<const UMaterialInterface * > & Materials,const UMaterialInterface * Default)
```

[Разбор связанной реализации](symbols-0198.md#sym-197097)

<a id="sym-197124"></a>

## FGLTFMeshUtilities::GetRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 41 · prototype

```
const FStaticMeshLODResources & FGLTFMeshUtilities::GetRenderData(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197098)

<a id="sym-197125"></a>

## FGLTFMeshUtilities::GetRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 42 · prototype

```
const FSkeletalMeshLODRenderData & FGLTFMeshUtilities::GetRenderData(const USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197099)

<a id="sym-197126"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 44 · prototype

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const UStaticMesh * StaticMesh,int32 LODIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197100)

<a id="sym-197127"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 45 · prototype

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const USkeletalMesh * SkeletalMesh,int32 LODIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197101)

<a id="sym-197128"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 47 · prototype

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const FStaticMeshLODResources & RenderData,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197102)

<a id="sym-197129"></a>

## FGLTFMeshUtilities::GetSectionIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 48 · prototype

```
FGLTFIndexArray FGLTFMeshUtilities::GetSectionIndices(const FSkeletalMeshLODRenderData & RenderData,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197103)

<a id="sym-197130"></a>

## FGLTFMeshUtilities::GetLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 50 · prototype

```
int32 FGLTFMeshUtilities::GetLOD(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 DefaultLOD)
```

[Разбор связанной реализации](symbols-0198.md#sym-197104)

<a id="sym-197131"></a>

## FGLTFMeshUtilities::GetLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 51 · prototype

```
int32 FGLTFMeshUtilities::GetLOD(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 DefaultLOD)
```

[Разбор связанной реализации](symbols-0198.md#sym-197105)

<a id="sym-197132"></a>

## FGLTFMeshUtilities::GetLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 52 · prototype

```
int32 FGLTFMeshUtilities::GetLOD(const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,int32 DefaultLOD)
```

[Разбор связанной реализации](symbols-0198.md#sym-197106)

<a id="sym-197133"></a>

## FGLTFMeshUtilities::GetMaximumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 54 · prototype

```
int32 FGLTFMeshUtilities::GetMaximumLOD(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197107)

<a id="sym-197134"></a>

## FGLTFMeshUtilities::GetMaximumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 55 · prototype

```
int32 FGLTFMeshUtilities::GetMaximumLOD(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197108)

<a id="sym-197135"></a>

## FGLTFMeshUtilities::GetMinimumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 57 · prototype

```
int32 FGLTFMeshUtilities::GetMinimumLOD(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197109)

<a id="sym-197136"></a>

## FGLTFMeshUtilities::GetMinimumLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMeshUtilities.h, строка 58 · prototype

```
int32 FGLTFMeshUtilities::GetMinimumLOD(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197110)

<a id="sym-197137"></a>

## FGLTFNameUtilities::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNameUtilities.cpp, строка 7 · function

```
FString FGLTFNameUtilities::GetName(const UEnum * Enum,int32 Value)
```

AST · строки 7–12

```
9 Вызывает check(Enum != nullptr)
10 Объявляет — const FString DisplayName = Enum->GetDisplayNameTextByValue(Value).ToString();
11 Возвращает DisplayName.IsEmpty() ? FString::FromInt(Value) : DisplayName
```

<a id="sym-197138"></a>

## FGLTFNameUtilities::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNameUtilities.cpp, строка 14 · function

```
FString FGLTFNameUtilities::GetName(const USceneComponent * Component)
```

AST · строки 14–29

```
16 Если (const AActor* Owner = Component->GetOwner())
18   Если (Component == Owner->GetRootComponent())
20     Ветка препроцессора — #if WITH_EDITOR
21       Возвращает Owner->GetActorLabel()
22       Ветка препроцессора — #else
23         Возвращает Owner->GetName()
28 Возвращает Component->GetName()
```

<a id="sym-197139"></a>

## FGLTFNameUtilities::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNameUtilities.h, строка 13 · function

```
FString FGLTFNameUtilities::GetName(EnumType Value)
```

AST · строки 13–16

```
15 Возвращает GetName(StaticEnum<EnumType>(), static_cast<int32>(Value))
```

<a id="sym-197140"></a>

## FGLTFNameUtilities::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNameUtilities.h, строка 18 · prototype

```
FString FGLTFNameUtilities::GetName(const UEnum * Enum,int32 Value)
```

[Разбор связанной реализации](symbols-0198.md#sym-197137)

<a id="sym-197141"></a>

## FGLTFNameUtilities::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNameUtilities.h, строка 20 · prototype

```
FString FGLTFNameUtilities::GetName(const USceneComponent * Component)
```

[Разбор связанной реализации](symbols-0198.md#sym-197138)

<a id="sym-197142"></a>

## FGLTFActorConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 28 · function

```
FGLTFJsonNode * FGLTFActorConverter::Convert(const AActor * Actor)
```

AST · строки 28–77

```
30 Если (!Actor || !Actor->IsValidLowLevel() || Actor->HasAnyFlags(RF_Transient) || Actor->IsEditorOnly() || !Builder.IsSelectedActor(Actor))
32   Возвращает nullptr
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (const ALevelInstanceEditorInstanceActor* LevelInstanceEditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(Actor))
38     Возвращает nullptr
42 Если (const ALandscapeStreamingProxy* LevelInstanceEditorInstanceActor = Cast<ALandscapeStreamingProxy>(Actor))
45   Возвращает nullptr
49 Объявляет — const USceneComponent* RootComponent = Actor->GetRootComponent();
50 Объявляет — FGLTFJsonNode* RootNode = Builder.AddUniqueNode(RootComponent);
54 Если (const ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(Actor))
56   Если (Builder.ExportOptions->bExportLevelSequences)
58     Вызывает Builder.AddUniqueAnimation(LevelSequenceActor)
61 Иначе
66   Перебор — for (const UActorComponent* Component : Actor->GetComponents())
68     Объявляет — const USceneComponent* SceneComponent = Cast<USceneComponent>(Component);
69     Если (SceneComponent != nullptr)
71       Вызывает Builder.AddUniqueNode(SceneComponent)
76 Возвращает RootNode
```

<a id="sym-197143"></a>

## FGLTFComponentConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 79 · function

```
FGLTFJsonNode * FGLTFComponentConverter::Convert(const USceneComponent * SceneComponent)
```

AST · строки 79–149

```
81 Если (!SceneComponent || SceneComponent->IsEditorOnly())
83   Возвращает nullptr
86 Объявляет — const AActor* Owner = SceneComponent->GetOwner();
87 Если (Owner == nullptr)
90   Возвращает nullptr
93 Ветка препроцессора — #if WITH_EDITOR
94   Если (const ALevelInstanceEditorInstanceActor* LevelInstanceEditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(Owner))
97     Возвращает nullptr
101 Если (const ALandscapeStreamingProxy* LevelInstanceEditorInstanceActor = Cast<ALandscapeStreamingProxy>(Owner))
104   Возвращает nullptr
107 Если (!Builder.IsSelectedActor(Owner))
109   Возвращает nullptr
112 Объявляет — const bool bIsRootComponent = Owner->GetRootComponent() == SceneComponent;
113 Объявляет — const bool bIsRootNode = bIsRootComponent && Builder.IsRootActor(Owner);
114 Объявляет — const USceneComponent* ParentComponent = !bIsRootNode ? SceneComponent->GetAttachParent() : nullptr;
116 Объявляет — const FName SocketName = SceneComponent->GetAttachSocketName();
117 Объявляет — FGLTFJsonNode* ParentNode = Builder.AddUniqueNode(ParentComponent, SocketName);
119 Если (ParentComponent != nullptr && !SceneComponent->IsUsingAbsoluteScale())
121   Объявляет — const FVector ParentScale = ParentComponent->GetComponentScale();
122   Если (!ParentScale.IsUniform())
124     Вызывает Builder.LogWarning( FString::Printf(TEXT("Non-uniform parent scale (%s) for component %s (in actor %s) may be represented differently in glTF"), *ParentScale.ToString(), *SceneComponent->GetName(), *Owner->GetName()))
132 Объявляет — const FTransform3f Transform = FTransform3f(SceneComponent->GetComponentTransform());
133 Объявляет — const FTransform3f ParentTransform = ParentComponent != nullptr ? FTransform3f(ParentComponent->GetSocketTransform(SocketName)) : FTransform3f::Identity;
134 Объявляет — const FTransform3f RelativeTransform = bIsRootNode ? Transform : Transform.GetRelativeTransform(ParentTransform);
136 Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
137 Записывает в Node->Name значение FGLTFNameUtilities::GetName(SceneComponent)
138 Записывает в Node->Translation значение FGLTFCoreUtilities::ConvertPosition(RelativeTransform.GetTranslation(), Builder.ExportOptions->ExportUniformScale)
139 Записывает в Node->Rotation значение FGLTFCoreUtilities::ConvertRotation(RelativeTransform.GetRotation())
140 Записывает в Node->Scale значение FGLTFCoreUtilities::ConvertScale(RelativeTransform.GetScale3D())
142 Если (ParentNode != nullptr)
144   Вызывает ParentNode->Children.Add(Node)
147 Вызывает ConvertComponentSpecialization(SceneComponent, Owner, Node)
148 Возвращает Node
```

<a id="sym-197144"></a>

## FGLTFComponentConverter::ConvertComponentSpecialization

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 151 · function

```
void FGLTFComponentConverter::ConvertComponentSpecialization(const USceneComponent * SceneComponent,const AActor * Owner,FGLTFJsonNode * Node)
```

AST · строки 151–312

```
155 Если (!Builder.ExportOptions->bExportHiddenInGame && (SceneComponent->bHiddenInGame || Owner->IsHidden()))
157   Завершает вызов без значения
160 Если (Owner->IsA<ALevelSequenceActor>() || Owner->IsA<APawn>())
162   Завершает вызов без значения
165 Если (const UInstancedStaticMeshComponent* InstancedMeshComp = Cast<UInstancedStaticMeshComponent>(SceneComponent))
167   Объявляет — const UStaticMesh* StaticMesh = InstancedMeshComp->GetStaticMesh();
169   Объявляет — FGLTFJsonMesh* Mesh = Builder.AddUniqueMesh(StaticMesh);
171   Объявляет — const int32 NumInstances = InstancedMeshComp->GetInstanceCount();
172   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
174     Объявляет — FTransform RelativeTransform;
175     Если (ensure(InstancedMeshComp->GetInstanceTransform(InstanceIndex, RelativeTransform, /*bWorldSpace=*/false)))
177       Объявляет — FGLTFJsonNode* InstanceNode = Builder.AddNode();
178       Записывает в InstanceNode->Mesh значение Mesh
179       Записывает в InstanceNode->Name значение FString::Printf(TEXT("%s:%d"), *(InstancedMeshComp->GetName()), InstanceIndex)
180       Объявляет — const FTransform3f Transform = FTransform3f(RelativeTransform);
182       Записывает в InstanceNode->Translation значение FGLTFCoreUtilities::ConvertPosition(Transform.GetTranslation(), Builder.ExportOptions->ExportUniformScale)
183       Записывает в InstanceNode->Rotation значение FGLTFCoreUtilities::ConvertRotation(Transform.GetRotation())
184       Записывает в InstanceNode->Scale значение FGLTFCoreUtilities::ConvertScale(Transform.GetScale3D())
185       Вызывает Node->Children.Add(InstanceNode)
189   Если (Builder.ExportOptions->bExportLightmaps)
191     Записывает в Node->LightMap значение Builder.AddUniqueLightMap(InstancedMeshComp)
194 Иначе
194   Если (const USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(SceneComponent))
196     Объявляет — FGLTFJsonNode* SplineNode = Builder.AddNode();
197     Записывает в SplineNode->Name значение SplineMeshComponent->GetName()
198     Записывает в SplineNode->Mesh значение Builder.AddUniqueMesh(SplineMeshComponent)
200     Объявляет — const FTransform3f Transform;
201     Записывает в SplineNode->Translation значение FGLTFCoreUtilities::ConvertPosition(Transform.GetTranslation(), Builder.ExportOptions->ExportUniformScale)
202     Записывает в SplineNode->Rotation значение FGLTFCoreUtilities::ConvertRotation(Transform.GetRotation())
203     Записывает в SplineNode->Scale значение FGLTFCoreUtilities::ConvertScale(Transform.GetScale3D())
205     Вызывает Node->Children.Add(SplineNode)
207   Иначе
207     Если (const ULandscapeComponent* LandscapeComponent = Cast<ULandscapeComponent>(SceneComponent))
209       Объявляет — FGLTFJsonNode* LandscapeNode = Builder.AddNode();
210       Записывает в LandscapeNode->Name значение LandscapeComponent->GetName()
211       Записывает в LandscapeNode->Mesh значение Builder.AddUniqueMesh(LandscapeComponent)
213       Объявляет — const FTransform3f Transform;
214       Записывает в LandscapeNode->Translation значение FGLTFCoreUtilities::ConvertPosition(Transform.GetTranslation(), Builder.ExportOptions->ExportUniformScale)
215       Записывает в LandscapeNode->Rotation значение FGLTFCoreUtilities::ConvertRotation(Transform.GetRotation())
216       Записывает в LandscapeNode->Scale значение FGLTFCoreUtilities::ConvertScale(Transform.GetScale3D())
218       Вызывает Node->Children.Add(LandscapeNode)
220     Иначе
220       Если (const ULevelInstanceComponent* LevelInstanceComponent = Cast<ULevelInstanceComponent>(SceneComponent))
222         Объявляет — const ALevelInstance* LevelInstance = Cast<ALevelInstance>(Owner);
224         Объявляет — TArray<TObjectPtr<AActor>> Actors;
225         Если (const ULevel* LoadedLevel = LevelInstance->GetLoadedLevel())
227           Записывает в Actors значение LoadedLevel->Actors
230         Перебор — for (const AActor* LevelActor : Actors)
232           Объявляет — FGLTFJsonNode* LevelActorNode = Builder.AddUniqueNode(LevelActor);
234           Если (LevelActorNode == nullptr)
236             Переходит к следующей итерации — continue;
238           Объявляет — const USceneComponent* LevelActorComponent = LevelActor->GetRootComponent();
239           Объявляет — const USceneComponent* ParentComponent = SceneComponent;
241           Объявляет — const FName SocketName = LevelActorComponent->GetAttachSocketName();
242           Объявляет — const FTransform3f Transform = FTransform3f(LevelActorComponent->GetComponentTransform());
243           Объявляет — const FTransform3f ParentTransform = ParentComponent != nullptr ? FTransform3f(ParentComponent->GetSocketTransform(SocketName)) : FTransform3f::Identity;
244           Объявляет — const FTransform3f RelativeTransform = Transform.GetRelativeTransform(ParentTransform);
246           Записывает в LevelActorNode->Translation значение FGLTFCoreUtilities::ConvertPosition(RelativeTransform.GetTranslation(), Builder.ExportOptions->ExportUniformScale)
247           Записывает в LevelActorNode->Rotation значение FGLTFCoreUtilities::ConvertRotation(RelativeTransform.GetRotation())
248           Записывает в LevelActorNode->Scale значение FGLTFCoreUtilities::ConvertScale(RelativeTransform.GetScale3D())
250           Если (LevelActorNode != nullptr)
252             Вызывает Node->Children.Add(LevelActorNode)
256       Иначе
256         Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SceneComponent))
258           Записывает в Node->Mesh значение Builder.AddUniqueMesh(StaticMeshComponent)
260           Если (Builder.ExportOptions->bExportLightmaps)
262             Записывает в Node->LightMap значение Builder.AddUniqueLightMap(StaticMeshComponent)
265         Иначе
265           Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(SceneComponent))
267             Записывает в Node->Mesh значение Builder.AddUniqueMesh(SkeletalMeshComponent)
269             Если (Builder.ExportOptions->bExportVertexSkinWeights)
271               Записывает в Node->Skin значение Builder.AddUniqueSkin(Node, SkeletalMeshComponent)
272               Если (Node->Skin != nullptr)
274                 Если (Builder.ExportOptions->bExportAnimationSequences)
276                   Вызывает Builder.AddUniqueAnimation(Node, SkeletalMeshComponent)
281           Иначе
281             Если (const UCameraComponent* CameraComponent = Cast<UCameraComponent>(SceneComponent))
283               Если (Builder.ExportOptions->bExportCameras)
286                 Объявляет — FGLTFJsonNode* CameraNode = Builder.AddNode();
287                 Записывает в CameraNode->Name значение FGLTFNameUtilities::GetName(CameraComponent)
288                 Записывает в CameraNode->Rotation значение FGLTFCoreUtilities::GetLocalCameraRotation()
289                 Записывает в CameraNode->Camera значение Builder.AddUniqueCamera(CameraComponent)
290                 Вызывает Node->Children.Add(CameraNode)
293             Иначе
293               Если (const ULightComponent* LightComponent = Cast<ULightComponent>(SceneComponent))
295                 Если (Builder.ExportOptions->bExportLights)
298                   Объявляет — FGLTFJsonNode* LightNode = Builder.AddNode();
299                   Записывает в LightNode->Name значение TEXT("LightNode_") + FGLTFNameUtilities::GetName(LightComponent)
300                   Записывает в LightNode->Rotation значение FGLTFCoreUtilities::GetLocalLightRotation()
302                   Записывает в LightNode->Light значение Builder.AddUniqueLight(LightComponent)
304                   Если (LightComponent->IESTexture)
306                     Записывает в LightNode->LightIESInstance значение Builder.AddUniqueLightIESInstance(LightComponent)
309                   Вызывает Node->Children.Add(LightNode)
```

<a id="sym-197145"></a>

## FGLTFComponentSocketConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 314 · function

```
FGLTFJsonNode * FGLTFComponentSocketConverter::Convert(const USceneComponent * SceneComponent,FName SocketName)
```

AST · строки 314–342

```
316 Объявляет — FGLTFJsonNode* JsonNode = Builder.AddUniqueNode(SceneComponent);
318 Если (SocketName != NAME_None)
320   Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SceneComponent))
322     Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
323     Возвращает Builder.AddUniqueNode(JsonNode, StaticMesh, SocketName)
326   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(SceneComponent))
329     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
330     Возвращает Builder.AddUniqueNode(JsonNode, SkeletalMesh, SocketName)
335   Вызывает Builder.LogWarning( FString::Printf(TEXT("Can't export socket %s because it belongs to an unsupported mesh component %s"), *SocketName.ToString(), *SceneComponent->GetName()))
341 Возвращает JsonNode
```

<a id="sym-197146"></a>

## FGLTFStaticSocketConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 344 · function

```
FGLTFJsonNode * FGLTFStaticSocketConverter::Convert(FGLTFJsonNode * RootNode,const UStaticMesh * StaticMesh,FName SocketName)
```

AST · строки 344–363

```
346 Объявляет — const UStaticMeshSocket* Socket = StaticMesh->FindSocket(SocketName);
347 Если (Socket == nullptr)
350   Возвращает nullptr
353 Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
354 Записывает в Node->Name значение SocketName.ToString()
357 Записывает в Node->Translation значение FGLTFCoreUtilities::ConvertPosition(FVector3f(Socket->RelativeLocation), Builder.ExportOptions->ExportUniformScale)
358 Записывает в Node->Rotation значение FGLTFCoreUtilities::ConvertRotation(FRotator3f(Socket->RelativeRotation).Quaternion())
359 Записывает в Node->Scale значение FGLTFCoreUtilities::ConvertScale(FVector3f(Socket->RelativeScale))
361 Вызывает RootNode->Children.Add(Node)
362 Возвращает Node
```

<a id="sym-197147"></a>

## FGLTFSkeletalSocketConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 365 · function

```
FGLTFJsonNode * FGLTFSkeletalSocketConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,FName SocketName)
```

AST · строки 365–395

```
367 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
369 Объявляет — const USkeletalMeshSocket* Socket = SkeletalMesh->FindSocket(SocketName);
370 Если (Socket != nullptr)
372   Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
373   Записывает в Node->Name значение SocketName.ToString()
376   Записывает в Node->Translation значение FGLTFCoreUtilities::ConvertPosition(FVector3f(Socket->RelativeLocation), Builder.ExportOptions->ExportUniformScale)
377   Записывает в Node->Rotation значение FGLTFCoreUtilities::ConvertRotation(FRotator3f(Socket->RelativeRotation).Quaternion())
378   Записывает в Node->Scale значение FGLTFCoreUtilities::ConvertScale(FVector3f(Socket->RelativeScale))
380   Объявляет — const int32 ParentBone = ReferenceSkeleton.FindBoneIndex(Socket->BoneName);
381   Объявляет — FGLTFJsonNode* ParentNode = ParentBone != INDEX_NONE ? Builder.AddUniqueNode(RootNode, SkeletalMesh, ParentBone) : RootNode;
383   Вызывает ParentNode->Children.Add(Node)
384   Возвращает Node
387 Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(SocketName);
388 Если (BoneIndex != INDEX_NONE)
390   Возвращает Builder.AddUniqueNode(RootNode, SkeletalMesh, BoneIndex)
394 Возвращает nullptr
```

<a id="sym-197148"></a>

## FGLTFSkeletalBoneConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNodeConverters.cpp, строка 397 · function

```
FGLTFJsonNode * FGLTFSkeletalBoneConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,int32 BoneIndex)
```

AST · строки 397–432

```
399 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
403 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton.GetRefBoneInfo();
404 Если (!BoneInfos.IsValidIndex(BoneIndex))
407   Возвращает nullptr
410 Объявляет — const FMeshBoneInfo& BoneInfo = BoneInfos[BoneIndex];
412 Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
413 Записывает в Node->Name значение BoneInfo.Name.ToString()
415 Объявляет — const TArray<FTransform>& BonePoses = ReferenceSkeleton.GetRefBonePose();
416 Если (BonePoses.IsValidIndex(BoneIndex))
419   Объявляет — const FTransform3f BonePose = FTransform3f(BonePoses[BoneIndex]);
420   Записывает в Node->Translation значение FGLTFCoreUtilities::ConvertPosition(BonePose.GetTranslation(), Builder.ExportOptions->ExportUniformScale)
421   Записывает в Node->Rotation значение FGLTFCoreUtilities::ConvertRotation(BonePose.GetRotation())
422   Записывает в Node->Scale значение FGLTFCoreUtilities::ConvertScale(BonePose.GetScale3D())
424 Иначе
429 Объявляет — FGLTFJsonNode* ParentNode = BoneInfo.ParentIndex != INDEX_NONE ? Builder.AddUniqueNode(RootNode, SkeletalMesh, BoneInfo.ParentIndex) : RootNode;
430 Вызывает ParentNode->Children.Add(Node)
431 Возвращает Node
```

<a id="sym-197149"></a>

## FGLTFSimpleElementNormalMapPS::DECLARE_SHADER_TYPE

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 25 · prototype

```
FGLTFSimpleElementNormalMapPS::DECLARE_SHADER_TYPE(FGLTFSimpleElementNormalMapPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-197150"></a>

## FGLTFSimpleElementNormalMapPS::ShouldCompilePermutation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 29 · function

```
bool FGLTFSimpleElementNormalMapPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsPCPlatform с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает IsPCPlatform(Parameters.Platform)
```

<a id="sym-197151"></a>

## FGLTFSimpleElementNormalMapPS::FGLTFSimpleElementNormalMapPS

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 35 · function

```
FGLTFSimpleElementNormalMapPS::FGLTFSimpleElementNormalMapPS()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-197152"></a>

## FGLTFSimpleElementNormalMapPS::FGLTFSimpleElementNormalMapPS

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 41 · function

```
FGLTFSimpleElementNormalMapPS::FGLTFSimpleElementNormalMapPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 41–46

```
42 Инициализирует — : FGlobalShader(Initializer)
44 Вызывает Texture.Bind(Initializer.ParameterMap,TEXT("NormalMapTexture"))
45 Вызывает TextureSampler.Bind(Initializer.ParameterMap,TEXT("NormalMapTextureSampler"))
```

<a id="sym-197153"></a>

## FGLTFSimpleElementNormalMapPS::SetParameters

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 52 · function

```
void FGLTFSimpleElementNormalMapPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * NormalMapTexture)
```

Передаёт управление SetTextureParameter с аргументами BatchedParameters, Texture, TextureSampler, NormalMapTexture. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает SetTextureParameter(BatchedParameters, Texture, TextureSampler, NormalMapTexture)
```

<a id="sym-197154"></a>

## FGLTFSimpleElementNormalMapPS::LAYOUT_FIELD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 59 · prototype

```
FGLTFSimpleElementNormalMapPS::LAYOUT_FIELD(FShaderResourceParameter,Texture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The texture to sample.
```

<a id="sym-197155"></a>

## FGLTFSimpleElementNormalMapPS::LAYOUT_FIELD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 60 · prototype

```
FGLTFSimpleElementNormalMapPS::LAYOUT_FIELD(FShaderResourceParameter,TextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-197156"></a>

## FGLTFNormalMapPreview::BindShaders

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.cpp, строка 65 · function

```
void FGLTFNormalMapPreview::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 65–88

```
74 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
75 Объявляет — TShaderMapRef<FGLTFSimpleElementNormalMapPS> PixelShader(GetGlobalShaderMap(InFeatureLevel));
77 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
78 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
79 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
80 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
82 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
84 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0, EApplyRendertargetOption::CheckApply)
86 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
87 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, Texture)
```

<a id="sym-197157"></a>

## FGLTFNormalMapPreview::BindShaders

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFNormalMapPreview.h, строка 18 · prototype

```
void FGLTFNormalMapPreview::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197156)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-197158"></a>

## FGLTFProxyMaterialCompiler::UsesPrimitiveData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 25 · function

```
bool FGLTFProxyMaterialCompiler::UsesPrimitiveData() const
```

AST · строки 25–37

```
27 Возвращает bUsesActorPosition || bUsesObjectPosition || bUsesObjectOrientation || bUsesObjectRadius || bUsesObjectBounds || bUsesObjectLocalBounds || bUsesPreSkinnedLocalBounds || bUsesCustomPrimitiveData || bUsesTransformVector || bUsesTransformPosition
```

<a id="sym-197159"></a>

## FGLTFProxyMaterialCompiler::ActorWorldPosition

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 41 · function

```
int32 FGLTFProxyMaterialCompiler::ActorWorldPosition(EPositionOrigin OriginType)
```

AST · строки 41–45

```
43 Записывает в bUsesActorPosition значение true
44 Возвращает Compiler->ActorWorldPosition(OriginType)
```

<a id="sym-197160"></a>

## FGLTFProxyMaterialCompiler::ObjectWorldPosition

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 47 · function

```
int32 FGLTFProxyMaterialCompiler::ObjectWorldPosition(EPositionOrigin OriginType)
```

AST · строки 47–51

```
49 Записывает в bUsesObjectPosition значение true
50 Возвращает Compiler->ObjectWorldPosition(OriginType)
```

<a id="sym-197161"></a>

## FGLTFProxyMaterialCompiler::ObjectOrientation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 53 · function

```
int32 FGLTFProxyMaterialCompiler::ObjectOrientation()
```

AST · строки 53–57

```
55 Записывает в bUsesObjectOrientation значение true
56 Возвращает Compiler->ObjectOrientation()
```

<a id="sym-197162"></a>

## FGLTFProxyMaterialCompiler::ObjectRadius

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 59 · function

```
int32 FGLTFProxyMaterialCompiler::ObjectRadius()
```

AST · строки 59–63

```
61 Записывает в bUsesObjectRadius значение true
62 Возвращает Compiler->ObjectRadius()
```

<a id="sym-197163"></a>

## FGLTFProxyMaterialCompiler::ObjectBounds

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 65 · function

```
int32 FGLTFProxyMaterialCompiler::ObjectBounds()
```

AST · строки 65–69

```
67 Записывает в bUsesObjectBounds значение true
68 Возвращает Compiler->ObjectBounds()
```

<a id="sym-197164"></a>

## FGLTFProxyMaterialCompiler::ObjectLocalBounds

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 71 · function

```
int32 FGLTFProxyMaterialCompiler::ObjectLocalBounds(int32 OutputIndex)
```

AST · строки 71–75

```
73 Записывает в bUsesObjectLocalBounds значение true
74 Возвращает Compiler->ObjectLocalBounds(OutputIndex)
```

<a id="sym-197165"></a>

## FGLTFProxyMaterialCompiler::CustomExpression

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 78 · function

```
int32 FGLTFProxyMaterialCompiler::CustomExpression(class UMaterialExpressionCustom * Custom,int32 OutputIndex,TArray<int32> & CompiledInputs)
```

AST · строки 78–86

```
80 Если (Custom->Code.Contains(TEXT("GetPrimitiveData(Parameters).LocalObjectBounds")))
82   Записывает в bUsesObjectLocalBounds значение true
85 Возвращает Compiler->CustomExpression(Custom, OutputIndex, CompiledInputs)
```

<a id="sym-197166"></a>

## FGLTFProxyMaterialCompiler::PreSkinnedLocalBounds

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 88 · function

```
int32 FGLTFProxyMaterialCompiler::PreSkinnedLocalBounds(int32 OutputIndex)
```

AST · строки 88–92

```
90 Записывает в bUsesPreSkinnedLocalBounds значение true
91 Возвращает Compiler->PreSkinnedLocalBounds(OutputIndex)
```

<a id="sym-197167"></a>

## FGLTFProxyMaterialCompiler::CustomPrimitiveData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 94 · function

```
int32 FGLTFProxyMaterialCompiler::CustomPrimitiveData(int32 OutputIndex,EMaterialValueType Type)
```

AST · строки 94–98

```
96 Записывает в bUsesCustomPrimitiveData значение true
97 Возвращает Compiler->CustomPrimitiveData(OutputIndex, Type)
```

<a id="sym-197168"></a>

## FGLTFProxyMaterialCompiler::TransformVector

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 100 · function

```
int32 FGLTFProxyMaterialCompiler::TransformVector(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

AST · строки 100–104

```
102 Если (SourceCoordBasis != DestCoordBasis)
102   Записывает в bUsesTransformVector значение true
103 Возвращает Compiler->TransformVector(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-197169"></a>

## FGLTFProxyMaterialCompiler::TransformPosition

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 106 · function

```
int32 FGLTFProxyMaterialCompiler::TransformPosition(EMaterialCommonBasis SourceCoordBasis,EMaterialCommonBasis DestCoordBasis,FTransformParameters & Parameters,int32 A)
```

AST · строки 106–110

```
108 Если (SourceCoordBasis != DestCoordBasis)
108   Записывает в bUsesTransformPosition значение true
109 Возвращает Compiler->TransformPosition(SourceCoordBasis, DestCoordBasis, Parameters, A)
```

<a id="sym-197170"></a>

## FGLTFProxyMaterialCompiler::GIReplace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 112 · function

```
int32 FGLTFProxyMaterialCompiler::GIReplace(int32 Direct,int32 StaticIndirect,int32 DynamicIndirect)
```

AST · строки 112–115

```
114 Возвращает Direct
```

<a id="sym-197171"></a>

## FGLTFProxyMaterialCompiler::ShadowReplace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 117 · function

```
int32 FGLTFProxyMaterialCompiler::ShadowReplace(int32 Default,int32 Shadow)
```

AST · строки 117–120

```
119 Возвращает Default
```

<a id="sym-197172"></a>

## FGLTFProxyMaterialCompiler::RayTracingQualitySwitchReplace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 122 · function

```
int32 FGLTFProxyMaterialCompiler::RayTracingQualitySwitchReplace(int32 Normal,int32 RayTraced)
```

AST · строки 122–125

```
124 Возвращает Normal
```

<a id="sym-197173"></a>

## FGLTFProxyMaterialCompiler::ReflectionCapturePassSwitch

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 127 · function

```
int32 FGLTFProxyMaterialCompiler::ReflectionCapturePassSwitch(int32 Default,int32 Reflection)
```

AST · строки 127–130

```
129 Возвращает Default
```

<a id="sym-197174"></a>

## FGLTFProxyMaterialCompiler::ReflectionAboutCustomWorldNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 132 · function

```
int32 FGLTFProxyMaterialCompiler::ReflectionAboutCustomWorldNormal(int32 CustomWorldNormal,int32 bNormalizeCustomWorldNormal)
```

Возвращает результат Compiler->ReflectionAboutCustomWorldNormal с аргументами CustomWorldNormal, bNormalizeCustomWorldNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Compiler->ReflectionAboutCustomWorldNormal(CustomWorldNormal, bNormalizeCustomWorldNormal)
```

<a id="sym-197175"></a>

## FGLTFProxyMaterialCompiler::ParticleRelativeTime

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 137 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleRelativeTime()
```

Возвращает результат Compiler->ParticleRelativeTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает Compiler->ParticleRelativeTime()
```

<a id="sym-197176"></a>

## FGLTFProxyMaterialCompiler::ParticleMotionBlurFade

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 142 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleMotionBlurFade()
```

Возвращает результат Compiler->ParticleMotionBlurFade без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Compiler->ParticleMotionBlurFade()
```

<a id="sym-197177"></a>

## FGLTFProxyMaterialCompiler::ParticleRandom

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 147 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleRandom()
```

Возвращает результат Compiler->ParticleRandom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Compiler->ParticleRandom()
```

<a id="sym-197178"></a>

## FGLTFProxyMaterialCompiler::ParticleDirection

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 152 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleDirection()
```

Возвращает результат Compiler->ParticleDirection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Compiler->ParticleDirection()
```

<a id="sym-197179"></a>

## FGLTFProxyMaterialCompiler::ParticleSpeed

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 157 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleSpeed()
```

Возвращает результат Compiler->ParticleSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Compiler->ParticleSpeed()
```

<a id="sym-197180"></a>

## FGLTFProxyMaterialCompiler::ParticleSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 162 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleSize()
```

Возвращает результат Compiler->ParticleSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Compiler->ParticleSize()
```

<a id="sym-197181"></a>

## FGLTFProxyMaterialCompiler::ParticleSpriteRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 167 · function

```
int32 FGLTFProxyMaterialCompiler::ParticleSpriteRotation()
```

Возвращает результат Compiler->ParticleSpriteRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Compiler->ParticleSpriteRotation()
```

<a id="sym-197182"></a>

## FGLTFProxyMaterialCompiler::VertexInterpolator

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 172 · function

```
int32 FGLTFProxyMaterialCompiler::VertexInterpolator(uint32 InterpolatorIndex)
```

Возвращает результат Compiler->VertexInterpolator с аргументами InterpolatorIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает Compiler->VertexInterpolator(InterpolatorIndex)
```

<a id="sym-197183"></a>

## FGLTFProxyMaterialCompiler::MaterialBakingWorldPosition

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 177 · function

```
int32 FGLTFProxyMaterialCompiler::MaterialBakingWorldPosition()
```

Возвращает результат Compiler->MaterialBakingWorldPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Compiler->MaterialBakingWorldPosition()
```

<a id="sym-197184"></a>

## FGLTFProxyMaterialCompiler::GetCompilerType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFProxyMaterialCompiler.h, строка 182 · function

```
EMaterialCompilerType FGLTFProxyMaterialCompiler::GetCompilerType() const
```

AST · строки 182–185

```
184 Возвращает EMaterialCompilerType::MaterialProxy
```

<a id="sym-197185"></a>

## FGLTFSamplerConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSamplerConverters.cpp, строка 8 · function

```
void FGLTFSamplerConverter::Sanitize(TextureAddress & AddressX,TextureAddress & AddressY,TextureFilter & Filter,TextureGroup & LODGroup)
```

AST · строки 8–16

```
10 Если (Filter == TF_Default)
12   Записывает в Filter значение FGLTFTextureUtilities::GetDefaultFilter(LODGroup)
15 Записывает в LODGroup значение TEXTUREGROUP_MAX
```

<a id="sym-197186"></a>

## FGLTFSamplerConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSamplerConverters.cpp, строка 18 · function

```
FGLTFJsonSampler * FGLTFSamplerConverter::Convert(TextureAddress AddressX,TextureAddress AddressY,TextureFilter Filter,TextureGroup LODGroup)
```

AST · строки 18–26

```
20 Объявляет — FGLTFJsonSampler* JsonSampler = Builder.AddSampler();
21 Записывает в JsonSampler->MinFilter значение FGLTFCoreUtilities::ConvertMinFilter(Filter)
22 Записывает в JsonSampler->MagFilter значение FGLTFCoreUtilities::ConvertMagFilter(Filter)
23 Записывает в JsonSampler->WrapS значение FGLTFCoreUtilities::ConvertWrap(AddressX)
24 Записывает в JsonSampler->WrapT значение FGLTFCoreUtilities::ConvertWrap(AddressY)
25 Возвращает JsonSampler
```

<a id="sym-197187"></a>

## FGLTFSceneConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSceneConverters.cpp, строка 11 · function

```
FGLTFJsonScene * FGLTFSceneConverter::Convert(const UWorld * World)
```

AST · строки 11–79

```
13 Объявляет — FGLTFJsonScene* Scene = Builder.AddScene();
14 Вызывает World->GetName(Scene->Name)
16 Объявляет — const TArray<ULevel*>& Levels = World->GetLevels();
17 Если (Levels.Num() > 0)
19   Перебор — for (const ULevel* Level : Levels)
21     Если (Level == nullptr || (Level->IsInstancedLevel() && !Level->IsCurrentLevel()))
24       Переходит к следующей итерации — continue;
29     Объявляет — TArray<AActor*> LevelActors(Level->Actors);
31     Если (Builder.ExportOptions->ExportMaterialVariants != EGLTFMaterialVariantMode::None)
33       Перебор — for (const AActor* Actor : LevelActors)
36         Если (const ALevelVariantSetsActor *LevelVariantSetsActor = Cast<ALevelVariantSetsActor>(Actor))
38           Объявляет — const ULevelVariantSets* LevelVariantSets = const_cast<ALevelVariantSetsActor*>(LevelVariantSetsActor)->GetLevelVariantSets(true);
40           Если (LevelVariantSets != nullptr)
42             Перебор — for (const UVariantSet* VariantSet: LevelVariantSets->GetVariantSets())
44               Перебор — for (const UVariant* Variant: VariantSet->GetVariants())
46                 Вызывает Builder.AddUniqueMaterialVariant(Variant)
54     Перебор — for (const AActor* Actor : LevelActors)
56       Объявляет — FGLTFJsonNode* Node = Builder.AddUniqueNode(Actor);
57       Если (Node != nullptr && Builder.IsRootActor(Actor))
61         Вызывает Scene->Nodes.Add(Node)
65     Если (Builder.ExportOptions->bMakeSkinnedMeshesRoot)
67       Вызывает MakeSkinnedMeshesRoot(Scene)
71 Иначе
73   Вызывает Builder.LogWarning( FString::Printf(TEXT("World %s has no levels. Please make sure the world has been fully initialized"), *World->GetName()))
78 Возвращает Scene
```

<a id="sym-197188"></a>

## FGLTFSceneConverter::MakeSkinnedMeshesRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSceneConverters.cpp, строка 81 · function

```
void FGLTFSceneConverter::MakeSkinnedMeshesRoot(FGLTFJsonScene * Scene)
```

AST · строки 81–89

```
83 Объявляет — TArray<FGLTFJsonNode*> OriginalRootNodes = Scene->Nodes;
85 Перебор — for (FGLTFJsonNode* RootNode : OriginalRootNodes)
87   Вызывает MakeSkinnedMeshesRoot(RootNode, true, Scene)
```

<a id="sym-197189"></a>

## FGLTFSceneConverter::MakeSkinnedMeshesRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSceneConverters.cpp, строка 91 · function

```
void FGLTFSceneConverter::MakeSkinnedMeshesRoot(FGLTFJsonNode * Node,bool bIsRootNode,FGLTFJsonScene * Scene)
```

AST · строки 91–112

```
93 Если (Node->Mesh != nullptr && Node->Skin != nullptr && (!bIsRootNode || *Node != FGLTFJsonTransform::Identity))
99   Объявляет — FGLTFJsonNode* SkinnedMeshNode = Builder.AddNode();
100   Записывает в SkinnedMeshNode->Mesh значение Node->Mesh
101   Записывает в SkinnedMeshNode->Skin значение Node->Skin
103   Записывает в Node->Mesh значение nullptr
104   Записывает в Node->Skin значение nullptr
105   Вызывает Scene->Nodes.Add(SkinnedMeshNode)
108 Перебор — for (FGLTFJsonNode* ChildNode : Node->Children)
110   Вызывает MakeSkinnedMeshesRoot(ChildNode, false, Scene)
```

<a id="sym-197190"></a>

## FGLTFSimpleTexture2DPS::DECLARE_SHADER_TYPE

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 18 · prototype

```
FGLTFSimpleTexture2DPS::DECLARE_SHADER_TYPE(FGLTFSimpleTexture2DPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-197191"></a>

## FGLTFSimpleTexture2DPS::ShouldCompilePermutation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 21 · function

```
bool FGLTFSimpleTexture2DPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsPCPlatform с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает IsPCPlatform(Parameters.Platform)
```

<a id="sym-197192"></a>

## FGLTFSimpleTexture2DPS::FGLTFSimpleTexture2DPS

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 26 · function

```
FGLTFSimpleTexture2DPS::FGLTFSimpleTexture2DPS()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-197193"></a>

## FGLTFSimpleTexture2DPS::FGLTFSimpleTexture2DPS

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 32 · function

```
FGLTFSimpleTexture2DPS::FGLTFSimpleTexture2DPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 32–37

```
33 Инициализирует — : FGlobalShader(Initializer)
35 Вызывает Texture.Bind(Initializer.ParameterMap,TEXT("Texture"))
36 Вызывает TextureSampler.Bind(Initializer.ParameterMap,TEXT("TextureSampler"))
```

<a id="sym-197194"></a>

## FGLTFSimpleTexture2DPS::SetParameters

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 43 · function

```
void FGLTFSimpleTexture2DPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * SampleTexture)
```

Передаёт управление SetTextureParameter с аргументами BatchedParameters, Texture, TextureSampler, SampleTexture. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает SetTextureParameter(BatchedParameters, Texture, TextureSampler, SampleTexture)
```

<a id="sym-197195"></a>

## FGLTFSimpleTexture2DPS::LAYOUT_FIELD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 50 · prototype

```
FGLTFSimpleTexture2DPS::LAYOUT_FIELD(FShaderResourceParameter,Texture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The texture to sample.
```

<a id="sym-197196"></a>

## FGLTFSimpleTexture2DPS::LAYOUT_FIELD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 51 · prototype

```
FGLTFSimpleTexture2DPS::LAYOUT_FIELD(FShaderResourceParameter,TextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-197197"></a>

## FGLTFSimpleTexture2DPreview::BindShaders

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.cpp, строка 56 · function

```
void FGLTFSimpleTexture2DPreview::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 56–79

```
65 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
66 Объявляет — TShaderMapRef<FGLTFSimpleTexture2DPS> PixelShader(GetGlobalShaderMap(InFeatureLevel));
68 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
69 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
70 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
71 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
73 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
75 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0, EApplyRendertargetOption::CheckApply)
77 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
78 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, Texture)
```

<a id="sym-197198"></a>

## FGLTFSimpleTexture2DPreview::BindShaders

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSimpleTexture2DPreview.h, строка 11 · prototype

```
void FGLTFSimpleTexture2DPreview::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197197)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-197199"></a>

## FGLTFSkinConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFSkinConverters.cpp, строка 9 · function

```
FGLTFJsonSkin * FGLTFSkinConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh)
```

AST · строки 9–47

```
11 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
13 Объявляет — const int32 BoneCount = ReferenceSkeleton.GetNum();
14 Если (BoneCount == 0)
17   Возвращает nullptr
20 Объявляет — FGLTFJsonSkin* JsonSkin = Builder.AddSkin();
21 Записывает в JsonSkin->Name значение SkeletalMesh->GetName()
22 Записывает в JsonSkin->Skeleton значение RootNode
23 Вызывает JsonSkin->Joints.AddUninitialized(BoneCount)
25 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
27   Записывает в JsonSkin->Joints[BoneIndex] значение Builder.AddUniqueNode(RootNode, SkeletalMesh, BoneIndex)
30 Объявляет — TArray<FGLTFMatrix4> InverseBindMatrices;
31 Вызывает InverseBindMatrices.AddUninitialized(BoneCount)
33 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
35   Объявляет — const FTransform3f InverseBindTransform = FTransform3f(FGLTFBoneUtilities::GetBindTransform(ReferenceSkeleton, BoneIndex).Inverse());
36   Записывает в InverseBindMatrices[BoneIndex] значение FGLTFCoreUtilities::ConvertTransform(InverseBindTransform, Builder.ExportOptions->ExportUniformScale)
39 Объявляет — FGLTFJsonAccessor* JsonBindMatricesAccessor = Builder.AddAccessor();
40 Записывает в JsonBindMatricesAccessor->BufferView значение Builder.AddBufferView(InverseBindMatrices)
41 Записывает в JsonBindMatricesAccessor->ComponentType значение EGLTFJsonComponentType::Float
42 Записывает в JsonBindMatricesAccessor->Count значение BoneCount
43 Записывает в JsonBindMatricesAccessor->Type значение EGLTFJsonAccessorType::Mat4
45 Записывает в JsonSkin->InverseBindMatrices значение JsonBindMatricesAccessor
46 Возвращает JsonSkin
```

<a id="sym-197200"></a>

## FGLTFTexture2DConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureConverters.cpp, строка 6 · function

```
FGLTFJsonTexture * FGLTFTexture2DConverter::Convert(const UTexture2D * Texture2D,bool bToSRGB,TextureAddress WrapS,TextureAddress WrapT)
```

AST · строки 6–16

```
8 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
10   Возвращает nullptr
13 Объявляет — FGLTFJsonTexture* JsonTexture = Builder.AddTexture();
14 Вызывает Builder.ScheduleSlowTask<FGLTFDelayedTexture2DTask>(Builder, Texture2D, bToSRGB, JsonTexture, WrapS, WrapT)
15 Возвращает JsonTexture
```

<a id="sym-197201"></a>

## FGLTFTextureRenderTarget2DConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureConverters.cpp, строка 18 · function

```
FGLTFJsonTexture * FGLTFTextureRenderTarget2DConverter::Convert(const UTextureRenderTarget2D * RenderTarget2D,bool bToSRGB)
```

AST · строки 18–28

```
20 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
22   Возвращает nullptr
25 Объявляет — FGLTFJsonTexture* JsonTexture = Builder.AddTexture();
26 Вызывает Builder.ScheduleSlowTask<FGLTFDelayedTextureRenderTarget2DTask>(Builder, RenderTarget2D, bToSRGB, JsonTexture)
27 Возвращает JsonTexture
```

<a id="sym-197202"></a>

## FGLTFTextureLightMapConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureConverters.cpp, строка 30 · function

```
FGLTFJsonTexture * FGLTFTextureLightMapConverter::Convert(const ULightMapTexture2D * LightMap)
```

AST · строки 30–44

```
32 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
34   Возвращает nullptr
37 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — FGLTFJsonTexture* JsonTexture = Builder.AddTexture();
39   Вызывает Builder.ScheduleSlowTask<FGLTFDelayedTextureLightMapTask>(Builder, LightMap, JsonTexture)
40   Возвращает JsonTexture
41   Ветка препроцессора — #else
42     Возвращает nullptr
```

<a id="sym-197203"></a>

## FGLTFTextureUtilities::IsAlphaless

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 18 · function

```
bool FGLTFTextureUtilities::IsAlphaless(EPixelFormat PixelFormat)
```

AST · строки 18–36

```
20 Выбор ветви — switch (PixelFormat)
22   Ветка PF_ATC_RGB
23   Ветка PF_BC4
24   Ветка PF_BC5
25   Ветка PF_DXT1
26   Ветка PF_ETC1
27   Ветка PF_ETC2_RGB
28   Ветка PF_FloatR11G11B10
29   Ветка PF_FloatRGB
30   Ветка PF_R5G6B5_UNORM
32     Возвращает true
33   Ветка default
34     Возвращает false
```

<a id="sym-197204"></a>

## FGLTFTextureUtilities::FullyLoad

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 38 · function

```
void FGLTFTextureUtilities::FullyLoad(const UTexture * InTexture)
```

AST · строки 38–48

```
40 Объявляет — UTexture* Texture = const_cast<UTexture*>(InTexture);
42 Ветка препроцессора — #if WITH_EDITOR
43   Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
46 Вызывает Texture->SetForceMipLevelsToBeResident(30.0f)
47 Вызывает Texture->WaitForStreaming()
```

<a id="sym-197205"></a>

## FGLTFTextureUtilities::Is2D

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 50 · function

```
bool FGLTFTextureUtilities::Is2D(const UTexture * Texture)
```

AST · строки 50–53

```
52 Возвращает Texture->IsA<UTexture2D>() || Texture->IsA<UTextureRenderTarget2D>()
```

<a id="sym-197206"></a>

## FGLTFTextureUtilities::IsCubemap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 55 · function

```
bool FGLTFTextureUtilities::IsCubemap(const UTexture * Texture)
```

AST · строки 55–58

```
57 Возвращает Texture->IsA<UTextureCube>() || Texture->IsA<UTextureRenderTargetCube>()
```

<a id="sym-197207"></a>

## FGLTFTextureUtilities::IsHDR

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 60 · function

```
bool FGLTFTextureUtilities::IsHDR(const UTexture * Texture)
```

AST · строки 60–71

```
62 Выбор ветви — switch (Texture->CompressionSettings)
64   Ветка TC_HDR
65   Ветка TC_HDR_Compressed
66   Ветка TC_HalfFloat
67     Возвращает true
68   Ветка default
69     Возвращает false
```

<a id="sym-197208"></a>

## FGLTFTextureUtilities::GetDefaultFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 73 · function

```
TextureFilter FGLTFTextureUtilities::GetDefaultFilter(TextureGroup LODGroup)
```

AST · строки 73–87

```
75 Объявляет — const UTextureLODSettings* TextureLODSettings = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings();
76 Объявляет — const ETextureSamplerFilter Filter = TextureLODSettings->GetTextureLODGroup(LODGroup).Filter;
78 Выбор ветви — switch (Filter)
80   Ветка ETextureSamplerFilter::Point
80     Возвращает TF_Nearest
81   Ветка ETextureSamplerFilter::Bilinear
81     Возвращает TF_Bilinear
82   Ветка ETextureSamplerFilter::Trilinear
82     Возвращает TF_Trilinear
83   Ветка ETextureSamplerFilter::AnisotropicPoint
83     Возвращает TF_Trilinear
84   Ветка ETextureSamplerFilter::AnisotropicLinear
84     Возвращает TF_Trilinear
85   Ветка default
85     Возвращает TF_MAX
```

<a id="sym-197209"></a>

## FGLTFTextureUtilities::GetMipBias

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 89 · function

```
int32 FGLTFTextureUtilities::GetMipBias(const UTexture * Texture)
```

AST · строки 89–97

```
91 Если (const UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
93   Возвращает Texture2D->GetNumMips() - Texture2D->GetNumMipsAllowed(true)
96 Возвращает Texture->GetCachedLODBias()
```

<a id="sym-197210"></a>

## FGLTFTextureUtilities::GetInGameSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 99 · function

```
FIntPoint FGLTFTextureUtilities::GetInGameSize(const UTexture * Texture)
```

AST · строки 99–110

```
101 Объявляет — const int32 Width = FMath::CeilToInt(Texture->GetSurfaceWidth());
102 Объявляет — const int32 Height = FMath::CeilToInt(Texture->GetSurfaceHeight());
104 Объявляет — const int32 MipBias = GetMipBias(Texture);
106 Объявляет — const int32 InGameWidth = FMath::Max(Width >> MipBias, 1);
107 Объявляет — const int32 InGameHeight = FMath::Max(Height >> MipBias, 1);
109 Возвращает { InGameWidth, InGameHeight }
```

<a id="sym-197211"></a>

## FGLTFTextureUtilities::CreateRenderTarget

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 112 · function

```
UTextureRenderTarget2D * FGLTFTextureUtilities::CreateRenderTarget(const FIntPoint & Size,bool bHDR)
```

AST · строки 112–127

```
115 Объявляет — const EPixelFormat PixelFormat = bHDR ? PF_FloatRGBA : PF_B8G8R8A8;
119 Объявляет — constexpr bool bForceLinearGamma = true;
120 Объявляет — constexpr float TargetGamma = 2.2f;
122 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>();
123 Вызывает RenderTarget->InitCustomFormat(Size.X, Size.Y, PixelFormat, bForceLinearGamma)
125 Записывает в RenderTarget->TargetGamma значение TargetGamma
126 Возвращает RenderTarget
```

<a id="sym-197212"></a>

## FGLTFTextureUtilities::DrawTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 129 · function

```
bool FGLTFTextureUtilities::DrawTexture(UTextureRenderTarget2D * OutTarget,const UTexture2D * InSource)
```

AST · строки 129–162

```
131 Объявляет — FRenderTarget* RenderTarget = OutTarget->GameThread_GetRenderTargetResource();
132 Если (RenderTarget == nullptr)
134   Возвращает false
137 Объявляет — TRefCountPtr<FBatchedElementParameters> BatchedElementParameters;
139 Если (InSource->IsNormalMap())
141   Записывает в BatchedElementParameters значение new FGLTFNormalMapPreview()
143 Иначе
143   Если (IsHDR(InSource))
147     Записывает в BatchedElementParameters значение new FGLTFSimpleTexture2DPreview()
150 Объявляет — FCanvas Canvas(RenderTarget, nullptr, FGameTime::CreateDilated(0.0f, 0.0f, 0.0f, 0.0f), GMaxRHIFeatureLevel);
151 Объявляет — FCanvasTileItem TileItem(FVector2D::ZeroVector, InSource->GetResource(), FLinearColor::White);
153 Записывает в TileItem.BatchedElementParameters значение BatchedElementParameters
154 Вызывает TileItem.Draw(&Canvas)
156 Вызывает Canvas.Flush_GameThread()
157 Вызывает FlushRenderingCommands()
158 Вызывает Canvas.SetRenderTarget_GameThread(nullptr)
159 Вызывает FlushRenderingCommands()
161 Возвращает true
```

<a id="sym-197213"></a>

## FGLTFTextureUtilities::ReadPixels

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 164 · function

```
bool FGLTFTextureUtilities::ReadPixels(const UTextureRenderTarget2D * InRenderTarget,TArray<FColor> & OutPixels)
```

AST · строки 164–175

```
166 Объявляет — FTextureRenderTarget2DResource* Resource = static_cast<FTextureRenderTarget2DResource*>(const_cast<UTextureRenderTarget2D*>(InRenderTarget)->GetResource());
167 Если (Resource == nullptr)
169   Возвращает false
172 Объявляет — FReadSurfaceDataFlags ReadSurfaceDataFlags(RCM_UNorm, CubeFace_MAX);
173 Вызывает ReadSurfaceDataFlags.SetLinearToGamma(false)
174 Возвращает Resource->ReadPixels(OutPixels, ReadSurfaceDataFlags)
```

<a id="sym-197214"></a>

## FGLTFTextureUtilities::FlipGreenChannel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 177 · function

```
void FGLTFTextureUtilities::FlipGreenChannel(TArray<FColor> & Pixels)
```

AST · строки 177–183

```
179 Перебор — for (FColor& Pixel: Pixels)
181   Записывает в Pixel.G значение 255 - Pixel.G
```

<a id="sym-197215"></a>

## FGLTFTextureUtilities::TransformColorSpace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.cpp, строка 185 · function

```
void FGLTFTextureUtilities::TransformColorSpace(TArray<FColor> & Pixels,bool bFromSRGB,bool bToSRGB)
```

AST · строки 185–206

```
187 Если (bFromSRGB == bToSRGB)
189   Завершает вызов без значения
192 Если (bToSRGB)
194   Перебор — for (FColor& Pixel: Pixels)
196     Записывает в Pixel значение Pixel.ReinterpretAsLinear().ToFColor(true)
199 Иначе
201   Перебор — for (FColor& Pixel: Pixels)
203     Записывает в Pixel значение FLinearColor(Pixel).ToFColor(false)
```

<a id="sym-197216"></a>

## FGLTFTextureUtilities::IsAlphaless

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 14 · prototype

```
bool FGLTFTextureUtilities::IsAlphaless(EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0198.md#sym-197203)

<a id="sym-197217"></a>

## FGLTFTextureUtilities::FullyLoad

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 16 · prototype

```
void FGLTFTextureUtilities::FullyLoad(const UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197204)

<a id="sym-197218"></a>

## FGLTFTextureUtilities::Is2D

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 18 · prototype

```
bool FGLTFTextureUtilities::Is2D(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197205)

<a id="sym-197219"></a>

## FGLTFTextureUtilities::IsCubemap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 19 · prototype

```
bool FGLTFTextureUtilities::IsCubemap(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197206)

<a id="sym-197220"></a>

## FGLTFTextureUtilities::IsHDR

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 20 · prototype

```
bool FGLTFTextureUtilities::IsHDR(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197207)

<a id="sym-197221"></a>

## FGLTFTextureUtilities::GetDefaultFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 22 · prototype

```
TextureFilter FGLTFTextureUtilities::GetDefaultFilter(TextureGroup Group)
```

[Разбор связанной реализации](symbols-0198.md#sym-197208)

<a id="sym-197222"></a>

## FGLTFTextureUtilities::GetMipBias

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 24 · prototype

```
int32 FGLTFTextureUtilities::GetMipBias(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197209)

<a id="sym-197223"></a>

## FGLTFTextureUtilities::GetInGameSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 26 · prototype

```
FIntPoint FGLTFTextureUtilities::GetInGameSize(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0198.md#sym-197210)

<a id="sym-197224"></a>

## FGLTFTextureUtilities::CreateRenderTarget

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 28 · prototype

```
UTextureRenderTarget2D * FGLTFTextureUtilities::CreateRenderTarget(const FIntPoint & Size,bool bIsHDR)
```

[Разбор связанной реализации](symbols-0198.md#sym-197211)

<a id="sym-197225"></a>

## FGLTFTextureUtilities::DrawTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 30 · prototype

```
bool FGLTFTextureUtilities::DrawTexture(UTextureRenderTarget2D * OutTarget,const UTexture2D * InSource)
```

[Разбор связанной реализации](symbols-0198.md#sym-197212)

<a id="sym-197226"></a>

## FGLTFTextureUtilities::ReadPixels

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 32 · prototype

```
bool FGLTFTextureUtilities::ReadPixels(const UTextureRenderTarget2D * InRenderTarget,TArray<FColor> & OutPixels)
```

[Разбор связанной реализации](symbols-0198.md#sym-197213)

<a id="sym-197227"></a>

## FGLTFTextureUtilities::FlipGreenChannel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 34 · prototype

```
void FGLTFTextureUtilities::FlipGreenChannel(TArray<FColor> & Pixels)
```

[Разбор связанной реализации](symbols-0198.md#sym-197214)

<a id="sym-197228"></a>

## FGLTFTextureUtilities::TransformColorSpace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFTextureUtilities.h, строка 35 · prototype

```
void FGLTFTextureUtilities::TransformColorSpace(TArray<FColor> & Pixels,bool bFromSRGB,bool bToSRGB)
```

[Разбор связанной реализации](symbols-0198.md#sym-197215)

<a id="sym-197229"></a>

## FGLTFUVBoundsCalculator::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFUVBoundsCalculator.cpp, строка 9 · function

```
FBox2f FGLTFUVBoundsCalculator::Convert(const FMeshDescription * Description,FGLTFIndexArray SectionIndices,int32 TexCoord)
```

AST · строки 9–37

```
11 Объявляет — FBox2f UVBounds(ForceInit);
13 Ветка препроцессора — #if WITH_EDITOR
14   Если (Description != nullptr)
16     Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> UVs = Description->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
19     Перебор — for (const int32 SectionIndex : SectionIndices)
21       Перебор — for (const FPolygonID PolygonID : Description->GetPolygonGroupPolygonIDs(FPolygonGroupID(SectionIndex)))
23         Перебор — for (const FTriangleID TriangleID : Description->GetPolygonTriangles(PolygonID))
25           Перебор — for (const FVertexInstanceID TriangleVertexInstanceID : Description->GetTriangleVertexInstances(TriangleID))
27             Объявляет — const FVector2f UV = UVs.Get(TriangleVertexInstanceID, TexCoord);
28             Обновляет UVBounds операцией += с UV
36 Возвращает UVBounds
```

<a id="sym-197230"></a>

## FGLTFUVDegenerateChecker::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFUVDegenerateChecker.cpp, строка 9 · function

```
float FGLTFUVDegenerateChecker::Convert(const FMeshDescription * Description,FGLTFIndexArray SectionIndices,int32 TexCoord)
```

AST · строки 9–68

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Если (Description != nullptr)
14     Объявляет — const TVertexAttributesConstRef<FVector3f> Positions = Description->VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
16     Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> UVs = Description->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
19     Объявляет — int32 TriangleCount = 0;
20     Объявляет — int32 DegenerateCount = 0;
22     Перебор — for (const int32 SectionIndex : SectionIndices)
24       Перебор — for (const FPolygonID PolygonID : Description->GetPolygonGroupPolygonIDs(FPolygonGroupID(SectionIndex)))
26         Перебор — for (const FTriangleID TriangleID : Description->GetPolygonTriangles(PolygonID))
28           Объявляет — const TArrayView<const FVertexID> TriangleVertexIDs = Description->GetTriangleVertices(TriangleID);
29           Объявляет — const TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = Description->GetTriangleVertexInstances(TriangleID);
31           Объявляет — TStaticArray<FVector3f, 3> TrianglePositions;
32           Объявляет — TStaticArray<FVector2f, 3> TriangleUVs;
34           Цикл — for (int32 Index = 0; Index < 3; Index++)
36             Записывает в TrianglePositions[Index] значение Positions.Get(TriangleVertexIDs[Index])
37             Записывает в TriangleUVs[Index] значение UVs.Get(TriangleVertexInstanceIDs[Index], TexCoord)
40           Если (!IsDegenerateTriangle(TrianglePositions))
42             Операция — TriangleCount++
44             Если (IsDegenerateTriangle(TriangleUVs))
46               Операция — DegenerateCount++
53     Если (TriangleCount == 0)
55       Возвращает -1
58     Если (TriangleCount == DegenerateCount)
60       Возвращает 1
63     Возвращает static_cast<float>(DegenerateCount) / static_cast<float>(TriangleCount)
67 Возвращает -1
```

<a id="sym-197231"></a>

## FGLTFUVDegenerateChecker::IsDegenerateTriangle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFUVDegenerateChecker.cpp, строка 70 · function

```
bool FGLTFUVDegenerateChecker::IsDegenerateTriangle(const TStaticArray<FVector2f,3> & Points)
```

AST · строки 70–76

```
72 Объявляет — const FVector2f AB = Points[1] - Points[0];
73 Объявляет — const FVector2f AC = Points[2] - Points[0];
74 Объявляет — const float DoubleArea = FMath::Abs(AB ^ AC);
75 Возвращает DoubleArea < 2 * SMALL_NUMBER
```

<a id="sym-197232"></a>

## FGLTFUVDegenerateChecker::IsDegenerateTriangle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFUVDegenerateChecker.cpp, строка 78 · function

```
bool FGLTFUVDegenerateChecker::IsDegenerateTriangle(const TStaticArray<FVector3f,3> & Points)
```

AST · строки 78–84

```
80 Объявляет — const FVector3f AB = Points[1] - Points[0];
81 Объявляет — const FVector3f AC = Points[2] - Points[0];
82 Объявляет — const float DoubleAreaSquared = (AB ^ AC).SizeSquared();
83 Возвращает DoubleAreaSquared < 2 * SMALL_NUMBER * SMALL_NUMBER
```

<a id="sym-197233"></a>

## FGLTFUVOverlapChecker::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFUVOverlapChecker.cpp, строка 15 · function

```
float FGLTFUVOverlapChecker::Convert(const FMeshDescription * Description,FGLTFIndexArray SectionIndices,int32 TexCoord)
```

AST · строки 15–90

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Если (Description != nullptr)
21     Объявляет — const FIntPoint TextureSize(512, 512);
22     Объявляет — const FMaterialPropertyEx Property = MP_Opacity;
24     Объявляет — FMeshData MeshSet;
25     Записывает в MeshSet.TextureCoordinateBox значение { { 0.0f, 0.0f }, { 1.0f, 1.0f } }
26     Записывает в MeshSet.TextureCoordinateIndex значение TexCoord
27     Записывает в MeshSet.MeshDescription значение const_cast<FMeshDescription*>(Description)
28     Записывает в MeshSet.MaterialIndices значение SectionIndices
30     Объявляет — FMaterialDataEx MatSet;
31     Записывает в MatSet.Material значение GetMaterial()
32     Вызывает MatSet.PropertySizes.Add(Property, TextureSize)
33     Записывает в MatSet.BlendMode значение MatSet.Material->GetBlendMode()
34     Записывает в MatSet.BackgroundColor значение FColor::Black
35     Записывает в MatSet.bPerformBorderSmear значение false
37     Объявляет — TArray<FMeshData*> MeshSettings;
38     Объявляет — TArray<FMaterialDataEx*> MatSettings;
39     Вызывает MeshSettings.Add(&MeshSet)
40     Вызывает MatSettings.Add(&MatSet)
42     Объявляет — TArray<FBakeOutputEx> BakeOutputs;
43     Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
45     Вызывает Module.BakeMaterials(MatSettings, MeshSettings, BakeOutputs)
47     Объявляет — const FBakeOutputEx& BakeOutput = BakeOutputs[0];
48     Объявляет — const TArray<FColor>& BakedPixels = BakeOutput.PropertyData.FindChecked(Property);
50     Если (BakedPixels.Num() <= 0)
52       Возвращает -1
55     Объявляет — int32 TotalCount = 0;
56     Объявляет — int32 OverlapCount = 0;
58     Перебор — for (const FColor& Pixel: BakedPixels)
60       Объявляет — const bool bIsBackground = Pixel.G < 64;
61       Если (bIsBackground)
63         Переходит к следующей итерации — continue;
66       Операция — TotalCount++
68       Объявляет — const bool bIsOverlapping = Pixel.G > 192;
69       Если (bIsOverlapping)
71         Операция — OverlapCount++
75     Если (TotalCount == 0)
77       Возвращает -1
80     Если (TotalCount == OverlapCount)
82       Возвращает 1
85     Возвращает static_cast<float>(OverlapCount) / static_cast<float>(TotalCount)
89 Возвращает -1
```

<a id="sym-197234"></a>

## FGLTFUVOverlapChecker::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFUVOverlapChecker.cpp, строка 92 · function

```
UMaterialInterface * FGLTFUVOverlapChecker::GetMaterial()
```

AST · строки 92–97

```
94 Объявляет — static UMaterialInterface* Material = LoadObject<UMaterialInterface>(nullptr, TEXT("/GLTFExporter/Materials/M_UVOverlapChecker.M_UVOverlapChecker"));
95 Вызывает check(Material)
96 Возвращает Material
```

<a id="sym-197235"></a>

## FGLTFVariantUtilities::TryGetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 11 · function

```
bool FGLTFVariantUtilities::TryGetPropertyValue(UPropertyValue * Property,void * OutData,uint32 OutSize)
```

AST · строки 11–23

```
13 Если (Property == nullptr || !Property->HasRecordedData())
15   Возвращает false
18 Объявляет — const TArray<uint8>& RecordedData = Property->GetRecordedData();
19 Вызывает check(OutSize == RecordedData.Num())
21 Вызывает FMemory::Memcpy(OutData, RecordedData.GetData(), OutSize)
22 Возвращает true
```

<a id="sym-197236"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 25 · function

```
FString FGLTFVariantUtilities::GetLogContext(const UPropertyValue * Property)
```

AST · строки 25–29

```
27 Объявляет — const UVariantObjectBinding* Parent = Property->GetParent();
28 Возвращает GetLogContext(Parent) + TEXT("/") + Property->GetFullDisplayString()
```

<a id="sym-197237"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 31 · function

```
FString FGLTFVariantUtilities::GetLogContext(const UVariantObjectBinding * Binding)
```

AST · строки 31–35

```
33 Объявляет — const UVariant* Parent = const_cast<UVariantObjectBinding*>(Binding)->GetParent();
34 Возвращает GetLogContext(Parent) + TEXT("/") + Binding->GetDisplayText().ToString()
```

<a id="sym-197238"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 37 · function

```
FString FGLTFVariantUtilities::GetLogContext(const UVariant * Variant)
```

AST · строки 37–41

```
39 Объявляет — const UVariantSet* Parent = const_cast<UVariant*>(Variant)->GetParent();
40 Возвращает GetLogContext(Parent) + TEXT("/") + Variant->GetDisplayText().ToString()
```

<a id="sym-197239"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 43 · function

```
FString FGLTFVariantUtilities::GetLogContext(const UVariantSet * VariantSet)
```

AST · строки 43–47

```
45 Объявляет — const ULevelVariantSets* Parent = const_cast<UVariantSet*>(VariantSet)->GetParent();
46 Возвращает GetLogContext(Parent) + TEXT("/") + VariantSet->GetDisplayText().ToString()
```

<a id="sym-197240"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 49 · function

```
FString FGLTFVariantUtilities::GetLogContext(const ULevelVariantSets * LevelVariantSets)
```

Возвращает результат LevelVariantSets->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LevelVariantSets->GetName()
```

<a id="sym-197241"></a>

## FGLTFVariantUtilities::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.cpp, строка 54 · function

```
FGLTFJsonMaterial * FGLTFVariantUtilities::AddUniqueMaterial(FGLTFConvertBuilder & Builder,const UMaterialInterface * Material,const UMeshComponent * MeshComponent,int32 MaterialIndex)
```

AST · строки 54–67

```
56 Если (Builder.ExportOptions->ExportMaterialVariants == EGLTFMaterialVariantMode::UseMeshData)
58   Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::UseMeshData)
60     Возвращает Builder.AddUniqueMaterial(Material, MeshComponent, -1, MaterialIndex)
66 Возвращает Builder.AddUniqueMaterial(Material)
```

<a id="sym-197242"></a>

## FGLTFVariantUtilities::TryGetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 20 · function

```
bool FGLTFVariantUtilities::TryGetPropertyValue(UPropertyValue * Property,T & OutValue)
```

AST · строки 20–23

```
22 Возвращает TryGetPropertyValue(Property, &OutValue, sizeof(T))
```

<a id="sym-197243"></a>

## FGLTFVariantUtilities::TryGetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 25 · prototype

```
bool FGLTFVariantUtilities::TryGetPropertyValue(UPropertyValue * Property,void * OutData,uint32 OutSize)
```

[Разбор связанной реализации](symbols-0198.md#sym-197235)

<a id="sym-197244"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 27 · prototype

```
FString FGLTFVariantUtilities::GetLogContext(const UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0198.md#sym-197236)

<a id="sym-197245"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 28 · prototype

```
FString FGLTFVariantUtilities::GetLogContext(const UVariantObjectBinding * Binding)
```

[Разбор связанной реализации](symbols-0198.md#sym-197237)

<a id="sym-197246"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 29 · prototype

```
FString FGLTFVariantUtilities::GetLogContext(const UVariant * Variant)
```

[Разбор связанной реализации](symbols-0198.md#sym-197238)

<a id="sym-197247"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 30 · prototype

```
FString FGLTFVariantUtilities::GetLogContext(const UVariantSet * VariantSet)
```

[Разбор связанной реализации](symbols-0198.md#sym-197239)

<a id="sym-197248"></a>

## FGLTFVariantUtilities::GetLogContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 31 · prototype

```
FString FGLTFVariantUtilities::GetLogContext(const ULevelVariantSets * LevelVariantSets)
```

[Разбор связанной реализации](symbols-0198.md#sym-197240)

<a id="sym-197249"></a>

## FGLTFVariantUtilities::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFVariantUtilities.h, строка 33 · prototype

```
FGLTFJsonMaterial * FGLTFVariantUtilities::AddUniqueMaterial(FGLTFConvertBuilder & Builder,const UMaterialInterface * Material,const UMeshComponent * MeshComponent,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197241)

<a id="sym-197250"></a>

## UGLTFAnimSequenceExporter::UGLTFAnimSequenceExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFAnimSequenceExporter.cpp, строка 11 · function

```
UGLTFAnimSequenceExporter::UGLTFAnimSequenceExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UAnimSequence::StaticClass()
```

<a id="sym-197251"></a>

## UGLTFAnimSequenceExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFAnimSequenceExporter.cpp, строка 17 · function

```
bool UGLTFAnimSequenceExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 17–85

```
19 Объявляет — const UAnimSequence* AnimSequence = CastChecked<UAnimSequence>(Object);
21 Если (!Builder.ExportOptions->bExportAnimationSequences)
23   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export animation sequence %s because animation sequences are disabled by export options"), *AnimSequence->GetName()))
26   Возвращает false
29 Если (!Builder.ExportOptions->bExportVertexSkinWeights)
31   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export animation sequence %s because vertex skin weights are disabled by export options"), *AnimSequence->GetName()))
34   Возвращает false
37 Объявляет — const USkeletalMesh* SkeletalMesh = FGLTFExporterUtilities::GetPreviewMesh(AnimSequence);
38 Если (SkeletalMesh == nullptr)
40   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export animation sequence %s because of missing preview mesh"), *AnimSequence->GetName()))
43   Возвращает false
46 Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
48 Если (Builder.ExportOptions->bExportPreviewMesh)
50   Записывает в Node->Mesh значение Builder.AddUniqueMesh(SkeletalMesh)
51   Если (Node->Mesh == nullptr)
53     Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export skeletal mesh %s for animation sequence %s"), *SkeletalMesh->GetName(), *AnimSequence->GetName()))
57     Возвращает false
61 Записывает в Node->Skin значение Builder.AddUniqueSkin(Node, SkeletalMesh)
62 Если (Node->Skin == nullptr)
64   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export bones in skeletal mesh %s for animation sequence %s"), *SkeletalMesh->GetName(), *AnimSequence->GetName()))
68   Возвращает false
71 Объявляет — FGLTFJsonAnimation* Animation = Builder.AddUniqueAnimation(Node, SkeletalMesh, AnimSequence);
72 Если (Animation == nullptr)
74   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export animation sequence %s"), *AnimSequence->GetName()))
77   Возвращает false
80 Объявляет — FGLTFJsonScene* Scene = Builder.AddScene();
81 Вызывает Scene->Nodes.Add(Node)
83 Записывает в Builder.DefaultScene значение Scene
84 Возвращает true
```

<a id="sym-197252"></a>

## UGLTFExporter::UGLTFExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 20 · function

```
UGLTFExporter::UGLTFExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–34

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в SupportedClass значение nullptr
24 Записывает в bText значение false
25 Записывает в PreferredFormatIndex значение 0
27 Ветка препроцессора — #if GLTF_EXPORT_ENABLE
28   Вызывает FormatExtension.Add(TEXT("gltf"))
29   Вызывает FormatDescription.Add(TEXT("GL Transmission Format"))
31   Вызывает FormatExtension.Add(TEXT("glb"))
32   Вызывает FormatDescription.Add(TEXT("GL Transmission Format (Binary)"))
```

<a id="sym-197253"></a>

## UGLTFExporter::ExportBinary

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 36 · function

```
bool UGLTFExporter::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Archive,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 36–82

```
38 Объявляет — const UGLTFExportOptions* Options = GetExportOptions();
39 Если (Options == nullptr)
42   Возвращает false
45 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
47 Объявляет — FGCObjectScopeGuard OptionsGuard(Options);
49 Объявляет — TSet<AActor*> SelectedActors;
50 Если (bSelectedOnly)
52   Вызывает FGLTFExporterUtilities::GetSelectedActors(SelectedActors)
57 Объявляет — const FString FilePath = GetFilePath();
58 Объявляет — const FString FileName = FPaths::GetCleanFilename(FilePath);
59 Объявляет — const FString DirPath = FPaths::GetPath(FilePath);
61 Объявляет — FGLTFContainerBuilder Builder(FileName, Options, SelectedActors);
62 Вызывает Builder.ClearLog()
64 Объявляет — bool bSuccess = AddObject(Builder, Object);
65 Если (bSuccess)
67   Вызывает Builder.ProcessSlowTasks(Warn)
68   Вызывает Builder.WriteInternalArchive(Archive)
69   Записывает в bSuccess значение Builder.WriteExternalFiles(DirPath)
72 Вызывает FGLTFExporterAnalytics(Object, Builder, true, IsAutomated(), bSuccess, StartTime).Send()
76 Если (!FApp::IsUnattended() && Builder.HasLoggedMessages())
78   Вызывает Builder.OpenLog()
81 Возвращает bSuccess
```

<a id="sym-197254"></a>

## UGLTFExporter::ExportToGLTF

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 84 · function

```
bool UGLTFExporter::ExportToGLTF(UObject * Object,const FString & FilePath,const UGLTFExportOptions * Options,const TSet<AActor * > & SelectedActors,FGLTFExportMessages & OutMessages)
```

AST · строки 84–131

```
86 Если (Object == nullptr)
88   Записывает в Object значение GEngine->GetCurrentPlayWorld()
89   Ветка препроцессора — #if WITH_EDITOR
90     Если (Object == nullptr)
92       Записывает в Object значение GEditor->GetEditorWorldContext().World()
96   Если (Object == nullptr)
98     Вызывает OutMessages.Errors.Add(TEXT("No object to export"))
99     Возвращает false
103 Объявляет — UGLTFExporter* Exporter = Cast<UGLTFExporter>(FindExporter(Object, TEXT("gltf")));
104 Если (Exporter == nullptr)
106   Вызывает OutMessages.Errors.Add(FString::Printf(TEXT("Couldn't find exporter for object of type %s"), *Object->GetClass()->GetName()))
107   Возвращает false
110 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
112 Объявляет — const FString FileName = FPaths::GetCleanFilename(FilePath);
113 Объявляет — const FString DirPath = FPaths::GetPath(FilePath);
115 Объявляет — FGLTFContainerBuilder Builder(FileName, Options, SelectedActors);
116 Объявляет — bool bSuccess = Exporter->AddObject(Builder, Object);
118 Записывает в OutMessages.Suggestions значение Builder.GetLoggedSuggestions()
119 Записывает в OutMessages.Warnings значение Builder.GetLoggedWarnings()
120 Записывает в OutMessages.Errors значение Builder.GetLoggedErrors()
122 Если (bSuccess)
124   Вызывает Builder.ProcessSlowTasks()
125   Записывает в bSuccess значение Builder.WriteAllFiles(DirPath)
128 Вызывает FGLTFExporterAnalytics(Object, Builder, false, FApp::IsUnattended(), bSuccess, StartTime).Send()
130 Возвращает bSuccess
```

<a id="sym-197255"></a>

## UGLTFExporter::ExportToGLTF

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 133 · function

```
bool UGLTFExporter::ExportToGLTF(UObject * Object,const FString & FilePath,const UGLTFExportOptions * Options,const TSet<AActor * > & SelectedActors)
```

AST · строки 133–137

```
135 Объявляет — FGLTFExportMessages Messages;
136 Возвращает ExportToGLTF(Object, FilePath, Options, SelectedActors, Messages)
```

<a id="sym-197256"></a>

## UGLTFExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 139 · function

```
bool UGLTFExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–142

```
141 Возвращает false
```

<a id="sym-197257"></a>

## UGLTFExporter::GetExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 144 · function

```
const UGLTFExportOptions * UGLTFExporter::GetExportOptions()
```

AST · строки 144–179

```
146 Объявляет — UGLTFExportOptions* Options = nullptr;
148 Если (ExportTask != nullptr)
150   Записывает в Options значение Cast<UGLTFExportOptions>(ExportTask->Options)
153 Если (Options == nullptr)
155   Записывает в Options значение NewObject<UGLTFExportOptions>()
158 Ветка препроцессора — #if WITH_EDITOR
159   Если (GetShowExportOption() && !IsAutomated())
161     Объявляет — bool bExportAll = GetBatchMode();
162     Объявляет — bool bOperationCanceled = false;
164     Объявляет — FGCObjectScopeGuard OptionsGuard(Options);
165     Вызывает SGLTFExportOptionsWindow::ShowDialog(Options, CurrentFilename, GetBatchMode(), bOperationCanceled, bExportAll)
167     Если (bOperationCanceled)
169       Вызывает SetCancelBatch(GetBatchMode())
170       Возвращает nullptr
173     Вызывает SetShowExportOption(!bExportAll)
174     Вызывает Options->SaveConfig()
178 Возвращает Options
```

<a id="sym-197258"></a>

## UGLTFExporter::GetFilePath

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 181 · function

```
FString UGLTFExporter::GetFilePath() const
```

AST · строки 181–184

```
183 Возвращает ExportTask != nullptr ? ExportTask->Filename : CurrentFilename
```

<a id="sym-197259"></a>

## UGLTFExporter::IsAutomated

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporter.cpp, строка 186 · function

```
bool UGLTFExporter::IsAutomated() const
```

AST · строки 186–190

```
189 Возвращает FApp::IsUnattended() || (ExportTask != nullptr && ExportTask->bAutomated)
```

<a id="sym-197260"></a>

## FGLTFExporterAnalytics::FGLTFExporterAnalytics

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.cpp, строка 9 · function

```
FGLTFExporterAnalytics::FGLTFExporterAnalytics(const UObject * Object,const FGLTFConvertBuilder & InBuilder,bool bInitiatedByTask,bool bExportAutomated,bool bExportSuccessful,uint64 StartTime)
```

AST · строки 9–12

```
10 Инициализирует — : FGLTFExporterAnalytics(Object, InBuilder, bInitiatedByTask, bExportAutomated, bExportSuccessful, StartTime, FPlatformTime::Cycles64())
11 Пустое тело функции.
```

<a id="sym-197261"></a>

## FGLTFExporterAnalytics::FGLTFExporterAnalytics

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.cpp, строка 14 · function

```
FGLTFExporterAnalytics::FGLTFExporterAnalytics(const UObject * Object,const FGLTFConvertBuilder & InBuilder,bool bInitiatedByTask,bool bExportAutomated,bool bExportSuccessful,uint64 StartTime,uint64 EndTime)
```

AST · строки 14–25

```
15 Инициализирует — : AssetType(Object != nullptr ? Object->GetClass() : nullptr) , ExportOptions(InBuilder.ExportOptions) , bExportAsGLB(InBuilder.bIsGLB) , bSelectedOnly(!InBuilder.SelectedActors.IsEmpty()) , bInitiatedByTask(bInitiatedByTask) , bExportAutomated(bExportAutomated) , bExportSuccessful(bExportSuccessful) , ExportDuration(FPlatformTime::ToSeconds64(EndTime - StartTime)) , Builder(InBuilder)
24 Пустое тело функции.
```

<a id="sym-197262"></a>

## FGLTFExporterAnalytics::Send

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.cpp, строка 27 · function

```
void FGLTFExporterAnalytics::Send() const
```

AST · строки 27–51

```
29 Если (!FEngineAnalytics::IsAvailable())
31   Завершает вызов без значения
34 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
35 Вызывает EventAttributes.Emplace(TEXT("AssetType"), AssetType != nullptr ? AssetType->GetName() : "null")
36 Если (AssetType == UWorld::StaticClass())
36   Вызывает EventAttributes.Emplace(TEXT("bSelectedOnly"), bSelectedOnly)
37 Вызывает EventAttributes.Emplace(TEXT("bExportAsGLB"), bExportAsGLB)
38 Вызывает EventAttributes.Emplace(TEXT("bInitiatedByTask"), bInitiatedByTask)
39 Вызывает EventAttributes.Emplace(TEXT("bExportAutomated"), bExportAutomated)
40 Вызывает EventAttributes.Emplace(TEXT("ExportDuration"), ExportDuration)
42 Вызывает GetAttributesFromStruct(ExportOptions->GetClass(), ExportOptions, TEXT("ExportOptions"), EventAttributes)
44 Вызывает EventAttributes.Emplace(TEXT("Platform"), FPlatformProperties::IniPlatformName())
45 Вызывает EventAttributes.Emplace(TEXT("EngineMode"), FPlatformMisc::GetEngineMode())
47 Вызывает EventAttributes.Append(Builder.GenerateAnalytics())
49 Объявляет — const FString EventName = bExportSuccessful ? TEXT("GLTFExporter.Export") : TEXT("GLTFExporter.ExportFailure");
50 Вызывает FEngineAnalytics::GetProvider().RecordEvent(EventName, EventAttributes)
```

<a id="sym-197263"></a>

## FGLTFExporterAnalytics::GetAttributesFromStruct

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.cpp, строка 53 · function

```
void FGLTFExporterAnalytics::GetAttributesFromStruct(const UStruct * Struct,const void * ContainerPtr,const FString & AttributeName,TArray<FAnalyticsEventAttribute> & OutAttributes)
```

AST · строки 53–85

```
55 Цикл — for (const FProperty* Property = Struct->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
57   Если (Property->HasAnyPropertyFlags(CPF_Deprecated | CPF_Transient))
59     Переходит к следующей итерации — continue;
62   Ветка препроцессора — #if WITH_EDITORONLY_DATA
63     Если (Property->HasMetaData("InlineEditConditionToggle"))
65       Переходит к следующей итерации — continue;
68     Объявляет — FString EditCondition = Property->GetMetaData("EditCondition");
69     Если (!EditCondition.IsEmpty())
71       Если (const FBoolProperty* EditProperty = CastField<FBoolProperty>(Struct->FindPropertyByName(*EditCondition)))
73         Объявляет — const void* ValuePtr = EditProperty->ContainerPtrToValuePtr<void>(ContainerPtr);
74         Если (!EditProperty->GetPropertyValue(ValuePtr))
76           Переходит к следующей итерации — continue;
82   Объявляет — const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(ContainerPtr);
83   Вызывает GetAttributesFromProperty(Property, ValuePtr, AttributeName + TEXT(".") + Property->GetAuthoredName(), OutAttributes)
```

<a id="sym-197264"></a>

## FGLTFExporterAnalytics::GetAttributesFromProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.cpp, строка 87 · function

```
void FGLTFExporterAnalytics::GetAttributesFromProperty(const FProperty * Property,const void * ValuePtr,const FString & AttributeName,TArray<FAnalyticsEventAttribute> & OutAttributes)
```

AST · строки 87–132

```
89 Если (Property->ArrayDim != 1)
92   Вызывает UE_LOGF(LogGLTFExporter, Warning, "GLTFExporterAnalytics doesn't support attribute %ls with array dimension %d", *AttributeName, Property->ArrayDim)
93   Завершает вызов без значения
96 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
98   Вызывает OutAttributes.Emplace(AttributeName, BoolProperty->GetPropertyValue(ValuePtr))
100 Иначе
100   Если (const FStrProperty* StringProperty = CastField<FStrProperty>(Property))
102     Вызывает OutAttributes.Emplace(AttributeName, StringProperty->GetPropertyValue(ValuePtr))
104   Иначе
104     Если (Property->IsA<FEnumProperty>() || Property->IsA<FNumericProperty>())
106       Объявляет — FString ValueString;
107       Вызывает Property->ExportTextItem_Direct(ValueString, ValuePtr, NULL, NULL, PPF_None)
108       Вызывает OutAttributes.Emplace(AttributeName, ValueString)
110     Иначе
110       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
112         Объявляет — FScriptMapHelper Helper(MapProperty, ValuePtr);
113         Вызывает OutAttributes.Emplace(AttributeName, Helper.Num() > 0)
115         Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
117           Объявляет — FString KeyString;
118           Вызывает MapProperty->KeyProp->ExportTextItem_Direct(KeyString, Helper.GetKeyPtr(It), nullptr, nullptr, PPF_None)
120           Вызывает GetAttributesFromProperty(MapProperty->ValueProp, Helper.GetValuePtr(It), AttributeName + TEXT(".") + KeyString, OutAttributes)
123       Иначе
123         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
125           Вызывает GetAttributesFromStruct(StructProperty->Struct, ValuePtr, AttributeName, OutAttributes)
127         Иначе
130           Вызывает UE_LOGF(LogGLTFExporter, Warning, "GLTFExporterAnalytics doesn't support attribute %ls with property class %ls", *AttributeName, *Property->GetClass()->GetName())
```

<a id="sym-197265"></a>

## FGLTFExporterAnalytics::FGLTFExporterAnalytics

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.h, строка 22 · prototype

```
FGLTFExporterAnalytics::FGLTFExporterAnalytics(const UObject * Object,const FGLTFConvertBuilder & InBuilder,bool bInitiatedByTask,bool bExportAutomated,bool bExportSuccessful,uint64 StartTime)
```

[Разбор связанной реализации](symbols-0198.md#sym-197260)

<a id="sym-197266"></a>

## FGLTFExporterAnalytics::FGLTFExporterAnalytics

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.h, строка 23 · prototype

```
FGLTFExporterAnalytics::FGLTFExporterAnalytics(const UObject * Object,const FGLTFConvertBuilder & InBuilder,bool bInitiatedByTask,bool bExportAutomated,bool bExportSuccessful,uint64 StartTime,uint64 EndTime)
```

[Разбор связанной реализации](symbols-0198.md#sym-197261)

<a id="sym-197267"></a>

## FGLTFExporterAnalytics::Send

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.h, строка 25 · prototype

```
void FGLTFExporterAnalytics::Send() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197262)

<a id="sym-197268"></a>

## FGLTFExporterAnalytics::GetAttributesFromStruct

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.h, строка 30 · prototype

```
void FGLTFExporterAnalytics::GetAttributesFromStruct(const UStruct * Struct,const void * ContainerPtr,const FString & AttributeName,TArray<FAnalyticsEventAttribute> & OutAttributes)
```

[Разбор связанной реализации](symbols-0198.md#sym-197263)

<a id="sym-197269"></a>

## FGLTFExporterAnalytics::GetAttributesFromProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterAnalytics.h, строка 31 · prototype

```
void FGLTFExporterAnalytics::GetAttributesFromProperty(const FProperty * Property,const void * ValuePtr,const FString & AttributeName,TArray<FAnalyticsEventAttribute> & OutAttributes)
```

[Разбор связанной реализации](symbols-0198.md#sym-197264)

<a id="sym-197270"></a>

## FGLTFExporterUtilities::GetSelectedActors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.cpp, строка 17 · function

```
void FGLTFExporterUtilities::GetSelectedActors(TSet<AActor * > & OutSelectedActors)
```

AST · строки 17–29

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — USelection* Selection = GEditor->GetSelectedActors();
21   Цикл — for (FSelectionIterator SelectedObject(*Selection); SelectedObject; ++SelectedObject)
23     Если (AActor* SelectedActor = Cast<AActor>(*SelectedObject))
25       Вызывает OutSelectedActors.Add(SelectedActor)
```

<a id="sym-197271"></a>

## FGLTFExporterUtilities::GetPreviewMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.cpp, строка 31 · function

```
const UStaticMesh * FGLTFExporterUtilities::GetPreviewMesh(const UMaterialInterface * Material)
```

AST · строки 31–49

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Тело цикла — do
36     Объявляет — const UStaticMesh* PreviewMesh = Cast<UStaticMesh>(Material->PreviewMesh.TryLoad());
37     Если (PreviewMesh != nullptr)
39       Возвращает PreviewMesh
42     Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
43     Записывает в Material значение MaterialInstance != nullptr ? MaterialInstance->Parent.Get() : nullptr
34   Условие продолжения — (Material != nullptr)
47 Объявляет — static const UStaticMesh* DefaultPreviewMesh = GetSphereMesh();
48 Возвращает DefaultPreviewMesh
```

<a id="sym-197272"></a>

## FGLTFExporterUtilities::GetSphereMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.cpp, строка 51 · function

```
const UStaticMesh * FGLTFExporterUtilities::GetSphereMesh()
```

AST · строки 51–64

```
53 Объявляет — const UStaticMesh* SphereMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/EditorMeshes/EditorSphere.EditorSphere"));
54 Если (SphereMesh == nullptr)
56   Записывает в SphereMesh значение LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Sphere.Sphere"))
57   Если (SphereMesh == nullptr)
59     Записывает в SphereMesh значение LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/EngineMeshes/Sphere.Sphere"))
63 Возвращает SphereMesh
```

<a id="sym-197273"></a>

## FGLTFExporterUtilities::GetPreviewMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.cpp, строка 66 · function

```
const USkeletalMesh * FGLTFExporterUtilities::GetPreviewMesh(const UAnimSequence * AnimSequence)
```

AST · строки 66–83

```
68 Объявляет — const USkeletalMesh* PreviewMesh = AnimSequence->GetPreviewMesh();
69 Если (PreviewMesh == nullptr)
71   Объявляет — const USkeleton* Skeleton = AnimSequence->GetSkeleton();
72   Если (Skeleton != nullptr)
74     Записывает в PreviewMesh значение Skeleton->GetPreviewMesh()
75     Если (PreviewMesh == nullptr)
77       Записывает в PreviewMesh значение FindCompatibleMesh(Skeleton)
82 Возвращает PreviewMesh
```

<a id="sym-197274"></a>

## FGLTFExporterUtilities::FindCompatibleMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.cpp, строка 85 · function

```
const USkeletalMesh * FGLTFExporterUtilities::FindCompatibleMesh(const USkeleton * Skeleton)
```

AST · строки 85–106

```
87 Объявляет — const FName SkeletonMemberName = USkeletalMesh::GetSkeletonMemberName();
89 Объявляет — FARFilter Filter;
90 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
91 Вызывает Filter.TagsAndValues.Add(SkeletonMemberName, FAssetData(Skeleton).GetExportTextName())
93 Объявляет — TArray<FAssetData> FilteredAssets;
94 Вызывает FAssetRegistryModule::GetRegistry().GetAssets(Filter, FilteredAssets)
96 Перебор — for (const FAssetData& Asset : FilteredAssets)
98   Объявляет — const USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset.GetAsset());
99   Если (SkeletalMesh != nullptr)
101     Возвращает SkeletalMesh
105 Возвращает nullptr
```

<a id="sym-197275"></a>

## FGLTFExporterUtilities::GetAssociatedWorlds

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.cpp, строка 108 · function

```
TArray<UWorld * > FGLTFExporterUtilities::GetAssociatedWorlds(const UObject * Object)
```

AST · строки 108–127

```
110 Объявляет — TArray<UWorld*> Worlds;
111 Объявляет — TArray<FAssetIdentifier> Dependencies;
113 Объявляет — const FName OuterPathName = *Object->GetOutermost()->GetPathName();
114 Вызывает FAssetRegistryModule::GetRegistry().GetDependencies(OuterPathName, Dependencies)
116 Перебор — for (FAssetIdentifier& Dependency : Dependencies)
118   Объявляет — FString PackageName = Dependency.PackageName.ToString();
119   Объявляет — UWorld* World = LoadObject<UWorld>(nullptr, *PackageName, nullptr, LOAD_NoWarn);
120   Если (World != nullptr)
122     Вызывает Worlds.AddUnique(World)
126 Возвращает Worlds
```

<a id="sym-197276"></a>

## FGLTFExporterUtilities::GetSelectedActors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.h, строка 16 · prototype

```
void FGLTFExporterUtilities::GetSelectedActors(TSet<AActor * > & OutSelectedActors)
```

[Разбор связанной реализации](symbols-0198.md#sym-197270)

<a id="sym-197277"></a>

## FGLTFExporterUtilities::GetPreviewMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.h, строка 18 · prototype

```
const UStaticMesh * FGLTFExporterUtilities::GetPreviewMesh(const UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0198.md#sym-197271)

<a id="sym-197278"></a>

## FGLTFExporterUtilities::GetSphereMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.h, строка 19 · prototype

```
const UStaticMesh * FGLTFExporterUtilities::GetSphereMesh()
```

[Разбор связанной реализации](symbols-0198.md#sym-197272)

<a id="sym-197279"></a>

## FGLTFExporterUtilities::GetPreviewMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.h, строка 21 · prototype

```
const USkeletalMesh * FGLTFExporterUtilities::GetPreviewMesh(const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0198.md#sym-197273)

<a id="sym-197280"></a>

## FGLTFExporterUtilities::FindCompatibleMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.h, строка 22 · prototype

```
const USkeletalMesh * FGLTFExporterUtilities::FindCompatibleMesh(const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0198.md#sym-197274)

<a id="sym-197281"></a>

## FGLTFExporterUtilities::GetAssociatedWorlds

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFExporterUtilities.h, строка 24 · prototype

```
TArray<UWorld * > FGLTFExporterUtilities::GetAssociatedWorlds(const UObject * Object)
```

[Разбор связанной реализации](symbols-0198.md#sym-197275)

<a id="sym-197282"></a>

## UGLTFLevelExporter::UGLTFLevelExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFLevelExporter.cpp, строка 9 · function

```
UGLTFLevelExporter::UGLTFLevelExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UWorld::StaticClass()
```

<a id="sym-197283"></a>

## UGLTFLevelExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFLevelExporter.cpp, строка 15 · function

```
bool UGLTFLevelExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 15–28

```
17 Объявляет — const UWorld* World = CastChecked<UWorld>(Object);
19 Объявляет — FGLTFJsonScene* Scene = Builder.AddUniqueScene(World);
20 Если (Scene == nullptr)
22   Вызывает Builder.LogError(FString::Printf(TEXT("Failed to export level %s"), *World->GetName()))
23   Возвращает false
26 Записывает в Builder.DefaultScene значение Scene
27 Возвращает true
```

<a id="sym-197284"></a>

## UGLTFLevelSequenceExporter::UGLTFLevelSequenceExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFLevelSequenceExporter.cpp, строка 10 · function

```
UGLTFLevelSequenceExporter::UGLTFLevelSequenceExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SupportedClass значение ULevelSequence::StaticClass()
```

<a id="sym-197285"></a>

## UGLTFLevelSequenceExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFLevelSequenceExporter.cpp, строка 16 · function

```
bool UGLTFLevelSequenceExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 16–67

```
18 Объявляет — const ULevelSequence* LevelSequence = CastChecked<ULevelSequence>(Object);
20 Если (!Builder.ExportOptions->bExportLevelSequences)
22   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level sequence %s because level sequences are disabled by export options"), *LevelSequence->GetName()))
25   Возвращает false
28 Объявляет — TArray<UWorld*> Worlds = FGLTFExporterUtilities::GetAssociatedWorlds(LevelSequence);
29 Если (Worlds.Num() == 0)
31   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level sequence %s because no associated level"), *LevelSequence->GetName()))
34   Возвращает false
37 Если (Worlds.Num() > 1)
39   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level sequence %s because more than one associated level"), *LevelSequence->GetName()))
42   Возвращает false
45 Объявляет — const UWorld* World = Worlds[0];
46 Объявляет — FGLTFJsonScene* Scene = Builder.AddUniqueScene(World);
47 Если (Scene == nullptr)
49   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level %s for level sequence %s"), *World->GetName(), *LevelSequence->GetName()))
53   Возвращает false
56 Объявляет — FGLTFJsonAnimation* Animation = Builder.AddUniqueAnimation(World->PersistentLevel, LevelSequence);
57 Если (Animation == nullptr)
59   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level sequence %s"), *LevelSequence->GetName()))
62   Возвращает false
65 Записывает в Builder.DefaultScene значение Scene
66 Возвращает true
```

<a id="sym-197286"></a>

## UGLTFLevelVariantSetsExporter::UGLTFLevelVariantSetsExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFLevelVariantSetsExporter.cpp, строка 11 · function

```
UGLTFLevelVariantSetsExporter::UGLTFLevelVariantSetsExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение ULevelVariantSets::StaticClass()
```

<a id="sym-197287"></a>

## UGLTFLevelVariantSetsExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFLevelVariantSetsExporter.cpp, строка 17 · function

```
bool UGLTFLevelVariantSetsExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 17–67

```
19 Объявляет — const ULevelVariantSets* LevelVariantSets = CastChecked<ULevelVariantSets>(Object);
21 Если (Builder.ExportOptions->ExportMaterialVariants == EGLTFMaterialVariantMode::None)
23   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level variant sets %s because material variants are disabled by export options"), *LevelVariantSets->GetName()))
26   Возвращает false
29 Объявляет — TArray<UWorld*> Worlds = FGLTFExporterUtilities::GetAssociatedWorlds(LevelVariantSets);
30 Если (Worlds.Num() == 0)
32   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level variant sets %s because no associated level"), *LevelVariantSets->GetName()))
35   Возвращает false
38 Если (Worlds.Num() > 1)
40   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level variant sets %s because more than one associated level"), *LevelVariantSets->GetName()))
43   Возвращает false
46 Объявляет — const UWorld* World = Worlds[0];
47 Объявляет — FGLTFJsonScene* Scene = Builder.AddUniqueScene(World);
48 Если (Scene == nullptr)
50   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export level %s for level variant sets %s"), *World->GetName(), *LevelVariantSets->GetName()))
54   Возвращает false
57 Если (Builder.GetRoot().MaterialVariants.Num() < 1)
59   Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export any supported variant from level variant sets %s"), *LevelVariantSets->GetName()))
62   Возвращает false
65 Записывает в Builder.DefaultScene значение Scene
66 Возвращает true
```

<a id="sym-197288"></a>

## UGLTFMaterialExporter::UGLTFMaterialExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFMaterialExporter.cpp, строка 12 · function

```
UGLTFMaterialExporter::UGLTFMaterialExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UMaterialInterface::StaticClass()
```

<a id="sym-197289"></a>

## UGLTFMaterialExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFMaterialExporter.cpp, строка 18 · function

```
bool UGLTFMaterialExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 18–59

```
20 Объявляет — const UMaterialInterface* Material = CastChecked<UMaterialInterface>(Object);
22 Если (Builder.ExportOptions->bExportPreviewMesh)
24   Объявляет — const UStaticMesh* PreviewMesh = FGLTFExporterUtilities::GetPreviewMesh(Material);
25   Если (PreviewMesh != nullptr)
27     Объявляет — FGLTFJsonMesh* Mesh = Builder.AddUniqueMesh(PreviewMesh, { Material });
28     Если (Mesh == nullptr)
30       Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export preview mesh %s for material %s"), *Material->GetName(), *PreviewMesh->GetName()))
34       Возвращает false
37     Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
38     Записывает в Node->Mesh значение Mesh
40     Объявляет — FGLTFJsonScene* Scene = Builder.AddScene();
41     Вызывает Scene->Nodes.Add(Node)
43     Записывает в Builder.DefaultScene значение Scene
45   Иначе
47     Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export material %s because of missing preview mesh"), *Material->GetName()))
50     Возвращает false
53 Иначе
55   Вызывает Builder.AddUniqueMaterial(Material)
58 Возвращает true
```

<a id="sym-197290"></a>

## UGLTFSkeletalMeshExporter::UGLTFSkeletalMeshExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFSkeletalMeshExporter.cpp, строка 9 · function

```
UGLTFSkeletalMeshExporter::UGLTFSkeletalMeshExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение USkeletalMesh::StaticClass()
```

<a id="sym-197291"></a>

## UGLTFSkeletalMeshExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFSkeletalMeshExporter.cpp, строка 15 · function

```
bool UGLTFSkeletalMeshExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 15–44

```
17 Объявляет — const USkeletalMesh* SkeletalMesh = CastChecked<USkeletalMesh>(Object);
19 Объявляет — FGLTFJsonMesh* Mesh = Builder.AddUniqueMesh(SkeletalMesh);
20 Если (Mesh == nullptr)
22   Вызывает Builder.LogError(FString::Printf(TEXT("Failed to export skeletal mesh %s"), *SkeletalMesh->GetName()))
23   Возвращает false
26 Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
27 Записывает в Node->Mesh значение Mesh
29 Если (Builder.ExportOptions->bExportVertexSkinWeights)
31   Записывает в Node->Skin значение Builder.AddUniqueSkin(Node, SkeletalMesh)
32   Если (Node->Skin == nullptr)
34     Вызывает Builder.LogError(FString::Printf(TEXT("Failed to export bones in skeletal mesh %s"), *SkeletalMesh->GetName()))
35     Возвращает false
39 Объявляет — FGLTFJsonScene* Scene = Builder.AddScene();
40 Вызывает Scene->Nodes.Add(Node)
42 Записывает в Builder.DefaultScene значение Scene
43 Возвращает true
```

<a id="sym-197292"></a>

## UGLTFStaticMeshExporter::UGLTFStaticMeshExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFStaticMeshExporter.cpp, строка 9 · function

```
UGLTFStaticMeshExporter::UGLTFStaticMeshExporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UStaticMesh::StaticClass()
```

<a id="sym-197293"></a>

## UGLTFStaticMeshExporter::AddObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Exporters/GLTFStaticMeshExporter.cpp, строка 15 · function

```
bool UGLTFStaticMeshExporter::AddObject(FGLTFContainerBuilder & Builder,const UObject * Object)
```

AST · строки 15–34

```
17 Объявляет — const UStaticMesh* StaticMesh = CastChecked<UStaticMesh>(Object);
19 Объявляет — FGLTFJsonMesh* Mesh = Builder.AddUniqueMesh(StaticMesh);
20 Если (Mesh == nullptr)
22   Вызывает Builder.LogError(FString::Printf(TEXT("Failed to export static mesh %s"), *StaticMesh->GetName()))
23   Возвращает false
26 Объявляет — FGLTFJsonNode* Node = Builder.AddNode();
27 Записывает в Node->Mesh значение Mesh
29 Объявляет — FGLTFJsonScene* Scene = Builder.AddScene();
30 Вызывает Scene->Nodes.Add(Node)
32 Записывает в Builder.DefaultScene значение Scene
33 Возвращает true
```

<a id="sym-197294"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/GLTFExporterModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogGLTFExporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-197295"></a>

## FGLTFExporterModule::StartupModule

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/GLTFExporterModule.cpp, строка 17 · function

```
void FGLTFExporterModule::StartupModule()
```

AST · строки 17–28

```
20 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("GLTFExporter"))->GetBaseDir(), TEXT("Shaders"));
21 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/GLTFExporter"), PluginShaderDir)
23 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(&FGLTFMaterialBakeSizeCustomization::Register)
26   Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(&FGLTFProxyAssetActions::AddMenuEntry)
```

<a id="sym-197296"></a>

## FGLTFExporterModule::ShutdownModule

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/GLTFExporterModule.cpp, строка 30 · function

```
void FGLTFExporterModule::ShutdownModule()
```

AST · строки 30–36

```
32 Ветка препроцессора — #if WITH_EDITOR
33   Вызывает FGLTFMaterialBakeSizeCustomization::Unregister()
34   Вызывает FGLTFProxyAssetActions::RemoveMenuEntry()
```

<a id="sym-197297"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/GLTFExporterModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(FGLTFExporterModule,GLTFExporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-197298"></a>

## FGLTFJsonAccessor::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonAccessor.cpp, строка 6 · function

```
void FGLTFJsonAccessor::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–34

```
8 Если (!Name.IsEmpty())
10   Вызывает Writer.Write(TEXT("name"), Name)
13 Вызывает Writer.Write(TEXT("bufferView"), BufferView)
15 Если (ByteOffset != 0)
17   Вызывает Writer.Write(TEXT("byteOffset"), ByteOffset)
20 Вызывает Writer.Write(TEXT("count"), Count)
21 Вызывает Writer.Write(TEXT("type"), Type)
22 Вызывает Writer.Write(TEXT("componentType"), ComponentType)
24 Если (bNormalized)
26   Вызывает Writer.Write(TEXT("normalized"), bNormalized)
29 Если (MinMaxLength > 0)
31   Вызывает Writer.Write(TEXT("min"), Min, MinMaxLength)
32   Вызывает Writer.Write(TEXT("max"), Max, MinMaxLength)
```

<a id="sym-197299"></a>

## FGLTFJsonAnimationChannelTarget::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonAnimation.cpp, строка 7 · function

```
void FGLTFJsonAnimationChannelTarget::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 7–11

```
9 Вызывает Writer.Write(TEXT("node"), Node)
10 Вызывает Writer.Write(TEXT("path"), Path)
```

<a id="sym-197300"></a>

## FGLTFJsonAnimationChannel::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonAnimation.cpp, строка 13 · function

```
void FGLTFJsonAnimationChannel::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 13–18

```
15 Вызывает Writer.Write(TEXT("sampler"), Sampler)
17 Вызывает Writer.Write(TEXT("target"), Target)
```

<a id="sym-197301"></a>

## FGLTFJsonAnimationSampler::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonAnimation.cpp, строка 20 · function

```
void FGLTFJsonAnimationSampler::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 20–29

```
22 Вызывает Writer.Write(TEXT("input"), Input)
23 Вызывает Writer.Write(TEXT("output"), Output)
25 Если (Interpolation != EGLTFJsonInterpolation::Linear)
27   Вызывает Writer.Write(TEXT("interpolation"), Interpolation)
```

<a id="sym-197302"></a>

## FGLTFJsonAnimation::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonAnimation.cpp, строка 31 · function

```
void FGLTFJsonAnimation::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 31–40

```
33 Если (!Name.IsEmpty())
35   Вызывает Writer.Write(TEXT("name"), Name)
38 Вызывает Writer.Write(TEXT("channels"), Channels)
39 Вызывает Writer.Write(TEXT("samplers"), Samplers)
```

<a id="sym-197303"></a>

## IGLTFJsonArray::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonArray.cpp, строка 6 · function

```
void IGLTFJsonArray::WriteValue(IGLTFJsonWriter & Writer) const
```

AST · строки 6–11

```
8 Вызывает Writer.StartArray()
9 Вызывает WriteArray(Writer)
10 Вызывает Writer.EndArray()
```

<a id="sym-197304"></a>

## FGLTFJsonAsset::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonAsset.cpp, строка 5 · function

```
void FGLTFJsonAsset::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–18

```
7 Вызывает Writer.Write(TEXT("version"), Version)
9 Если (!Generator.IsEmpty())
11   Вызывает Writer.Write(TEXT("generator"), Generator)
14 Если (!Copyright.IsEmpty())
16   Вызывает Writer.Write(TEXT("copyright"), Copyright)
```

<a id="sym-197305"></a>

## FGLTFJsonBuffer::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonBuffer.cpp, строка 5 · function

```
void FGLTFJsonBuffer::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–18

```
7 Если (!Name.IsEmpty())
9   Вызывает Writer.Write(TEXT("name"), Name)
12 Если (!URI.IsEmpty())
14   Вызывает Writer.Write(TEXT("uri"), URI)
17 Вызывает Writer.Write(TEXT("byteLength"), ByteLength)
```

<a id="sym-197306"></a>

## FGLTFJsonBufferView::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonBufferView.cpp, строка 6 · function

```
void FGLTFJsonBufferView::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–30

```
8 Если (!Name.IsEmpty())
10   Вызывает Writer.Write(TEXT("name"), Name)
13 Вызывает Writer.Write(TEXT("buffer"), Buffer)
14 Вызывает Writer.Write(TEXT("byteLength"), ByteLength)
16 Если (ByteOffset != 0)
18   Вызывает Writer.Write(TEXT("byteOffset"), ByteOffset)
21 Если (ByteStride != 0)
23   Вызывает Writer.Write(TEXT("byteStride"), ByteStride)
26 Если (Target != EGLTFJsonBufferTarget::None)
28   Вызывает Writer.Write(TEXT("target"), Target)
```

<a id="sym-197307"></a>

## FGLTFJsonOrthographic::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonCamera.cpp, строка 5 · function

```
void FGLTFJsonOrthographic::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–11

```
7 Вызывает Writer.Write(TEXT("xmag"), XMag)
8 Вызывает Writer.Write(TEXT("ymag"), YMag)
9 Вызывает Writer.Write(TEXT("zfar"), ZFar)
10 Вызывает Writer.Write(TEXT("znear"), ZNear)
```

<a id="sym-197308"></a>

## FGLTFJsonPerspective::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonCamera.cpp, строка 13 · function

```
void FGLTFJsonPerspective::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 13–28

```
15 Если (!FMath::IsNearlyEqual(AspectRatio, 0, Writer.DefaultTolerance))
17   Вызывает Writer.Write(TEXT("aspectRatio"), AspectRatio)
20 Вызывает Writer.Write(TEXT("yfov"), YFov)
22 Если (!FMath::IsNearlyEqual(ZFar, 0, Writer.DefaultTolerance))
24   Вызывает Writer.Write(TEXT("zfar"), ZFar)
27 Вызывает Writer.Write(TEXT("znear"), ZNear)
```

<a id="sym-197309"></a>

## FGLTFJsonCamera::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonCamera.cpp, строка 30 · function

```
void FGLTFJsonCamera::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 30–52

```
32 Если (!Name.IsEmpty())
34   Вызывает Writer.Write(TEXT("name"), Name)
37 Вызывает Writer.Write(TEXT("type"), Type)
39 Выбор ветви — switch (Type)
41   Ветка EGLTFJsonCameraType::Orthographic
42     Вызывает Writer.Write(TEXT("orthographic"), Orthographic)
43     Выходит из ближайшего цикла или switch — break;
45   Ветка EGLTFJsonCameraType::Perspective
46     Вызывает Writer.Write(TEXT("perspective"), Perspective)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-197310"></a>

## FGLTFJsonImage::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonImage.cpp, строка 6 · function

```
void FGLTFJsonImage::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–27

```
8 Если (!Name.IsEmpty())
10   Вызывает Writer.Write(TEXT("name"), Name)
13 Если (!URI.IsEmpty())
15   Вызывает Writer.Write(TEXT("uri"), URI)
18 Если (MimeType != EGLTFJsonMimeType::None)
20   Вызывает Writer.Write(TEXT("mimeType"), MimeType)
23 Если (BufferView != nullptr)
25   Вызывает Writer.Write(TEXT("bufferView"), BufferView)
```

<a id="sym-197311"></a>

## FGLTFJsonSpotLight::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonLight.cpp, строка 6 · function

```
void FGLTFJsonSpotLight::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–17

```
8 Если (!FMath::IsNearlyEqual(InnerConeAngle, 0, Writer.DefaultTolerance))
10   Вызывает Writer.Write(TEXT("innerConeAngle"), InnerConeAngle)
13 Если (!FMath::IsNearlyEqual(OuterConeAngle, HALF_PI, Writer.DefaultTolerance))
15   Вызывает Writer.Write(TEXT("outerConeAngle"), OuterConeAngle)
```

<a id="sym-197312"></a>

## FGLTFJsonLight::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonLight.cpp, строка 19 · function

```
void FGLTFJsonLight::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 19–50

```
21 Если (!Name.IsEmpty())
23   Вызывает Writer.Write(TEXT("name"), Name)
26 Вызывает Writer.Write(TEXT("type"), Type)
28 Если (!Color.IsNearlyEqual(FGLTFJsonColor3::White, Writer.DefaultTolerance))
30   Вызывает Writer.Write(TEXT("color"), Color)
33 Если (!FMath::IsNearlyEqual(Intensity, 1, Writer.DefaultTolerance))
35   Вызывает Writer.Write(TEXT("intensity"), Intensity)
38 Если (Type == EGLTFJsonLightType::Point || Type == EGLTFJsonLightType::Spot)
40   Если (!FMath::IsNearlyEqual(Range, 0, Writer.DefaultTolerance))
42     Вызывает Writer.Write(TEXT("range"), Range)
45   Если (Type == EGLTFJsonLightType::Spot)
47     Вызывает Writer.Write(TEXT("spot"), Spot)
```

<a id="sym-197313"></a>

## FGLTFJsonLightIES::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonLight.cpp, строка 52 · function

```
void FGLTFJsonLightIES::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 52–73

```
54 Если (!Name.IsEmpty())
56   Вызывает Writer.Write(TEXT("name"), Name)
59 Если (!URI.IsEmpty())
61   Вызывает Writer.Write(TEXT("uri"), URI)
64 Если (BufferView && !MimeType.IsEmpty())
66   Вызывает Writer.Write(TEXT("mimeType"), MimeType)
69 Если (BufferView != nullptr)
71   Вызывает Writer.Write(TEXT("bufferView"), BufferView)
```

<a id="sym-197314"></a>

## FGLTFJsonLightIESInstance::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonLight.cpp, строка 75 · function

```
void FGLTFJsonLightIESInstance::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 75–83

```
77 Если (!FMath::IsNearlyEqual(Multiplier, 1, Writer.DefaultTolerance))
79   Вызывает Writer.Write(TEXT("multiplier"), Multiplier)
82 Вызывает Writer.Write(TEXT("light"), LightIES)
```

<a id="sym-197315"></a>

## FGLTFJsonLightMap::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonLightMap.cpp, строка 5 · function

```
void FGLTFJsonLightMap::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–20

```
7 Если (!Name.IsEmpty())
9   Вызывает Writer.Write(TEXT("name"), Name)
12 Если (Texture.Index != nullptr)
14   Вызывает Writer.Write(TEXT("texture"), Texture)
17 Вызывает Writer.Write(TEXT("lightmapScale"), LightMapScale)
18 Вызывает Writer.Write(TEXT("lightmapAdd"), LightMapAdd)
19 Вызывает Writer.Write(TEXT("coordinateScaleBias"), CoordinateScaleBias)
```

<a id="sym-197316"></a>

## FGLTFJsonTextureInfo::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 6 · function

```
void FGLTFJsonTextureInfo::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–21

```
8 Вызывает Writer.Write(TEXT("index"), Index)
10 Если (TexCoord != 0)
12   Вызывает Writer.Write(TEXT("texCoord"), TexCoord)
15 Если (!Transform.IsNearlyDefault(Writer.DefaultTolerance))
17   Вызывает Writer.StartExtensions()
18   Вызывает Writer.Write(EGLTFJsonExtension::KHR_TextureTransform, Transform)
19   Вызывает Writer.EndExtensions()
```

<a id="sym-197317"></a>

## FGLTFJsonNormalTextureInfo::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 23 · function

```
void FGLTFJsonNormalTextureInfo::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 23–43

```
25 Вызывает Writer.Write(TEXT("index"), Index)
27 Если (TexCoord != 0)
29   Вызывает Writer.Write(TEXT("texCoord"), TexCoord)
32 Если (!FMath::IsNearlyEqual(Scale, 1, Writer.DefaultTolerance))
34   Вызывает Writer.Write(TEXT("scale"), Scale)
37 Если (!Transform.IsNearlyDefault(Writer.DefaultTolerance))
39   Вызывает Writer.StartExtensions()
40   Вызывает Writer.Write(EGLTFJsonExtension::KHR_TextureTransform, Transform)
41   Вызывает Writer.EndExtensions()
```

<a id="sym-197318"></a>

## FGLTFJsonOcclusionTextureInfo::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 45 · function

```
void FGLTFJsonOcclusionTextureInfo::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 45–65

```
47 Вызывает Writer.Write(TEXT("index"), Index)
49 Если (TexCoord != 0)
51   Вызывает Writer.Write(TEXT("texCoord"), TexCoord)
54 Если (!FMath::IsNearlyEqual(Strength, 1, Writer.DefaultTolerance))
56   Вызывает Writer.Write(TEXT("strength"), Strength)
59 Если (!Transform.IsNearlyDefault(Writer.DefaultTolerance))
61   Вызывает Writer.StartExtensions()
62   Вызывает Writer.Write(EGLTFJsonExtension::KHR_TextureTransform, Transform)
63   Вызывает Writer.EndExtensions()
```

<a id="sym-197319"></a>

## FGLTFJsonPBRMetallicRoughness::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 67 · function

```
void FGLTFJsonPBRMetallicRoughness::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 67–93

```
69 Если (!BaseColorFactor.IsNearlyEqual(FGLTFJsonColor4::White, Writer.DefaultTolerance))
71   Вызывает Writer.Write(TEXT("baseColorFactor"), BaseColorFactor)
74 Если (BaseColorTexture.Index != nullptr)
76   Вызывает Writer.Write(TEXT("baseColorTexture"), BaseColorTexture)
79 Если (!FMath::IsNearlyEqual(MetallicFactor, 1, Writer.DefaultTolerance))
81   Вызывает Writer.Write(TEXT("metallicFactor"), MetallicFactor)
84 Если (!FMath::IsNearlyEqual(RoughnessFactor, 1, Writer.DefaultTolerance))
86   Вызывает Writer.Write(TEXT("roughnessFactor"), RoughnessFactor)
89 Если (MetallicRoughnessTexture.Index != nullptr)
91   Вызывает Writer.Write(TEXT("metallicRoughnessTexture"), MetallicRoughnessTexture)
```

<a id="sym-197320"></a>

## FGLTFJsonClearCoatExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 95 · function

```
void FGLTFJsonClearCoatExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 95–121

```
97 Если (!FMath::IsNearlyEqual(ClearCoatFactor, 0, Writer.DefaultTolerance))
99   Вызывает Writer.Write(TEXT("clearcoatFactor"), ClearCoatFactor)
102 Если (ClearCoatTexture.Index != nullptr)
104   Вызывает Writer.Write(TEXT("clearcoatTexture"), ClearCoatTexture)
107 Если (!FMath::IsNearlyEqual(ClearCoatRoughnessFactor, 0, Writer.DefaultTolerance))
109   Вызывает Writer.Write(TEXT("clearcoatRoughnessFactor"), ClearCoatRoughnessFactor)
112 Если (ClearCoatRoughnessTexture.Index != nullptr)
114   Вызывает Writer.Write(TEXT("clearcoatRoughnessTexture"), ClearCoatRoughnessTexture)
117 Если (ClearCoatNormalTexture.Index != nullptr)
119   Вызывает Writer.Write(TEXT("clearcoatNormalTexture"), ClearCoatNormalTexture)
```

<a id="sym-197321"></a>

## FGLTFJsonSpecularExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 123 · function

```
void FGLTFJsonSpecularExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 123–134

```
125 Если (!FMath::IsNearlyEqual(Factor, 1, Writer.DefaultTolerance))
127   Вызывает Writer.Write(TEXT("specularFactor"), Factor)
130 Если (Texture.Index != nullptr)
132   Вызывает Writer.Write(TEXT("specularTexture"), Texture)
```

<a id="sym-197322"></a>

## FGLTFJsonIORExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 136 · function

```
void FGLTFJsonIORExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 136–142

```
138 Если (!FMath::IsNearlyEqual(Value, 1.5, Writer.DefaultTolerance))
140   Вызывает Writer.Write(TEXT("ior"), Value)
```

<a id="sym-197323"></a>

## FGLTFJsonSheenExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 144 · function

```
void FGLTFJsonSheenExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 144–165

```
146 Если (!ColorFactor.IsNearlyEqual(FGLTFJsonColor3::Black))
148   Вызывает Writer.Write(TEXT("sheenColorFactor"), ColorFactor)
151 Если (ColorTexture.Index != nullptr)
153   Вызывает Writer.Write(TEXT("sheenColorTexture"), ColorTexture)
156 Если (!FMath::IsNearlyEqual(RoughnessFactor, 0.f))
158   Вызывает Writer.Write(TEXT("sheenRoughnessFactor"), RoughnessFactor)
161 Если (RoughnessTexture.Index != nullptr)
163   Вызывает Writer.Write(TEXT("sheenRoughnessTexture"), RoughnessTexture)
```

<a id="sym-197324"></a>

## FGLTFJsonTransmissionExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 167 · function

```
void FGLTFJsonTransmissionExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 167–178

```
169 Если (!FMath::IsNearlyEqual(Factor, 0.f))
171   Вызывает Writer.Write(TEXT("transmissionFactor"), Factor)
174 Если (Texture.Index != nullptr)
176   Вызывает Writer.Write(TEXT("transmissionTexture"), Texture)
```

<a id="sym-197325"></a>

## FGLTFJsonSpecularGlossinessExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 180 · function

```
void FGLTFJsonSpecularGlossinessExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 180–206

```
182 Если (!DiffuseFactor.IsNearlyEqual(FGLTFJsonColor4::White))
184   Вызывает Writer.Write(TEXT("diffuseFactor"), DiffuseFactor)
187 Если (DiffuseTexture.Index != nullptr)
189   Вызывает Writer.Write(TEXT("diffuseTexture"), DiffuseTexture)
192 Если (!SpecularFactor.IsNearlyEqual(FGLTFJsonColor3::White))
194   Вызывает Writer.Write(TEXT("specularFactor"), SpecularFactor)
197 Если (!FMath::IsNearlyEqual(GlossinessFactor, 1.0f))
199   Вызывает Writer.Write(TEXT("glossinessFactor"), GlossinessFactor)
202 Если (SpecularGlossinessTexture.Index != nullptr)
204   Вызывает Writer.Write(TEXT("specularGlossinessTexture"), SpecularGlossinessTexture)
```

<a id="sym-197326"></a>

## FGLTFJsonIridescenceExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 208 · function

```
void FGLTFJsonIridescenceExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 208–240

```
210 Если (!FMath::IsNearlyEqual(IridescenceFactor, 0.f))
212   Вызывает Writer.Write(TEXT("iridescenceFactor"), IridescenceFactor)
215 Если (IridescenceTexture.Index != nullptr)
217   Вызывает Writer.Write(TEXT("iridescenceTexture"), IridescenceTexture)
220 Если (!FMath::IsNearlyEqual(IridescenceIOR, 1.3f))
222   Вызывает Writer.Write(TEXT("iridescenceIor"), IridescenceIOR)
226 Если (!FMath::IsNearlyEqual(IridescenceThicknessMinimum, 100.f))
228   Вызывает Writer.Write(TEXT("iridescenceThicknessMinimum"), IridescenceThicknessMinimum)
231 Если (!FMath::IsNearlyEqual(IridescenceThicknessMaximum, 100.f))
233   Вызывает Writer.Write(TEXT("iridescenceThicknessMaximum"), IridescenceThicknessMaximum)
236 Если (IridescenceThicknessTexture.Index != nullptr)
238   Вызывает Writer.Write(TEXT("iridescenceThicknessTexture"), IridescenceThicknessTexture)
```

<a id="sym-197327"></a>

## FGLTFJsonAnisotropyExtension::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 242 · function

```
void FGLTFJsonAnisotropyExtension::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 242–258

```
244 Если (!FMath::IsNearlyEqual(AnisotropyStrength, 0.f))
246   Вызывает Writer.Write(TEXT("anisotropyStrength"), AnisotropyStrength)
249 Если (!FMath::IsNearlyEqual(AnisotropyRotation, 0.f))
251   Вызывает Writer.Write(TEXT("anisotropyRotation"), AnisotropyRotation)
254 Если (AnisotropyTexture.Index != nullptr)
256   Вызывает Writer.Write(TEXT("anisotropyTexture"), AnisotropyTexture)
```

<a id="sym-197328"></a>

## FGLTFJsonMaterial::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterial.cpp, строка 260 · function

```
void FGLTFJsonMaterial::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 260–383

```
262 Если (!Name.IsEmpty())
264   Вызывает Writer.Write(TEXT("name"), Name)
267 Если (ShadingModel != EGLTFJsonShadingModel::None && ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness)
270   Вызывает Writer.Write(TEXT("pbrMetallicRoughness"), PBRMetallicRoughness)
273 Если (NormalTexture.Index != nullptr)
275   Вызывает Writer.Write(TEXT("normalTexture"), NormalTexture)
278 Если (OcclusionTexture.Index != nullptr)
280   Вызывает Writer.Write(TEXT("occlusionTexture"), OcclusionTexture)
283 Если (EmissiveTexture.Index != nullptr)
285   Вызывает Writer.Write(TEXT("emissiveTexture"), EmissiveTexture)
288 Если (!EmissiveFactor.IsNearlyEqual(FGLTFJsonColor3::Black, Writer.DefaultTolerance))
290   Вызывает Writer.Write(TEXT("emissiveFactor"), EmissiveFactor)
293 Если (AlphaMode != EGLTFJsonAlphaMode::Opaque)
295   Вызывает Writer.Write(TEXT("alphaMode"), AlphaMode)
297   Если (AlphaMode == EGLTFJsonAlphaMode::Mask && !FMath::IsNearlyEqual(AlphaCutoff, 0.5f, Writer.DefaultTolerance))
299     Вызывает Writer.Write(TEXT("alphaCutoff"), AlphaCutoff)
303 Если (DoubleSided)
305   Вызывает Writer.Write(TEXT("doubleSided"), DoubleSided)
308 Объявляет — const bool HasEmissiveStrength = !FMath::IsNearlyEqual(EmissiveStrength, 1.0f, Writer.DefaultTolerance);
309 Если (ShadingModel == EGLTFJsonShadingModel::Unlit || ShadingModel == EGLTFJsonShadingModel::ClearCoat || (ShadingModel == EGLTFJsonShadingModel::Transmission && Transmission.HasValue()) || (ShadingModel == EGLTFJsonShadingModel::SpecularGlossiness && PBRSpecularGlossiness.HasValue()) || HasEmissiveStrength || Specular.HasValue() || IOR.HasValue() || Sheen.HasValue() || Iridescence.HasValue() || Anisotropy.HasValue() )
321   Вызывает Writer.StartExtensions()
323   Если (ShadingModel != EGLTFJsonShadingModel::Unlit && ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness && Specular.HasValue())
325     Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsSpecular, Specular)
328   Если (ShadingModel != EGLTFJsonShadingModel::Unlit && ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness && IOR.HasValue())
330     Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsIOR, IOR)
333   Если (ShadingModel != EGLTFJsonShadingModel::Unlit && ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness && Sheen.HasValue())
335     Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsSheen, Sheen)
338   Если (ShadingModel != EGLTFJsonShadingModel::Unlit && ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness && Iridescence.HasValue())
340     Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsIridescence, Iridescence)
343   Если (ShadingModel != EGLTFJsonShadingModel::Unlit && ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness && Anisotropy.HasValue())
345     Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsAnisotropy, Anisotropy)
348   Если (ShadingModel == EGLTFJsonShadingModel::Unlit)
351     Вызывает Writer.StartExtension(EGLTFJsonExtension::KHR_MaterialsUnlit)
352     Вызывает Writer.EndExtension()
354   Иначе
354     Если (ShadingModel == EGLTFJsonShadingModel::ClearCoat)
356       Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsClearCoat, ClearCoat)
358     Иначе
358       Если (ShadingModel == EGLTFJsonShadingModel::Transmission && Transmission.HasValue())
360         Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsTransmission, Transmission)
362       Иначе
362         Если (ShadingModel == EGLTFJsonShadingModel::SpecularGlossiness && PBRSpecularGlossiness.HasValue())
364           Вызывает Writer.Write(EGLTFJsonExtension::KHR_MaterialsSpecularGlossiness, PBRSpecularGlossiness)
367   Если (ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness && ShadingModel != EGLTFJsonShadingModel::Unlit && Anisotropy.HasValue())
374   Если (HasEmissiveStrength)
376     Вызывает Writer.StartExtension(EGLTFJsonExtension::KHR_MaterialsEmissiveStrength)
377     Вызывает Writer.Write(TEXT("emissiveStrength"), EmissiveStrength)
378     Вызывает Writer.EndExtension()
381   Вызывает Writer.EndExtensions()
```

<a id="sym-197329"></a>

## FGLTFJsonMaterialVariantMapping::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterialVariant.cpp, строка 6 · function

```
void FGLTFJsonMaterialVariantMapping::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–10

```
8 Вызывает Writer.Write(TEXT("material"), Material)
9 Вызывает Writer.Write(TEXT("variants"), Variants)
```

<a id="sym-197330"></a>

## FGLTFJsonMaterialVariant::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMaterialVariant.cpp, строка 12 · function

```
void FGLTFJsonMaterialVariant::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 12–15

```
14 Вызывает Writer.Write(TEXT("name"), Name)
```

<a id="sym-197331"></a>

## FGLTFJsonTarget::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 7 · function

```
void FGLTFJsonTarget::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 7–11

```
9 Если (Position != nullptr)
9   Вызывает Writer.Write(TEXT("POSITION"), Position)
10 Если (Normal != nullptr)
10   Вызывает Writer.Write(TEXT("NORMAL"), Normal)
```

<a id="sym-197332"></a>

## FGLTFJsonTarget::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 13 · function

```
bool FGLTFJsonTarget::HasValue() const
```

AST · строки 13–17

```
15 Возвращает (Position && Position->Count) || (Normal && Normal->Count)
```

<a id="sym-197333"></a>

## FGLTFJsonAttributes::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 20 · function

```
void FGLTFJsonAttributes::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 20–44

```
22 Если (Position != nullptr)
22   Вызывает Writer.Write(TEXT("POSITION"), Position)
23 Если (Color0 != nullptr)
23   Вызывает Writer.Write(TEXT("COLOR_0"), Color0)
24 Если (Normal != nullptr)
24   Вызывает Writer.Write(TEXT("NORMAL"), Normal)
25 Если (Tangent != nullptr)
25   Вызывает Writer.Write(TEXT("TANGENT"), Tangent)
27 Цикл — for (int32 Index = 0; Index < TexCoords.Num(); ++Index)
29   Объявляет — const FGLTFJsonAccessor* TexCoord = TexCoords[Index];
30   Если (TexCoord != nullptr)
30     Вызывает Writer.Write(TEXT("TEXCOORD_") + FString::FromInt(Index), TexCoord)
33 Цикл — for (int32 Index = 0; Index < Joints.Num(); ++Index)
35   Объявляет — const FGLTFJsonAccessor* Joint = Joints[Index];
36   Если (Joint != nullptr)
36     Вызывает Writer.Write(TEXT("JOINTS_") + FString::FromInt(Index), Joint)
39 Цикл — for (int32 Index = 0; Index < Weights.Num(); ++Index)
41   Объявляет — const FGLTFJsonAccessor* Weight = Weights[Index];
42   Если (Weight != nullptr)
42     Вызывает Writer.Write(TEXT("WEIGHTS_") + FString::FromInt(Index), Weight)
```

<a id="sym-197334"></a>

## FGLTFJsonAttributes::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 46 · function

```
bool FGLTFJsonAttributes::HasValue() const
```

AST · строки 46–55

```
48 Возвращает (Position && Position->Count) || (Color0 && Color0->Count) || (Normal && Normal->Count) || (Tangent && Tangent->Count) || TexCoords.Num() || Joints.Num() || Weights.Num()
```

<a id="sym-197335"></a>

## FGLTFJsonPrimitive::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 57 · function

```
void FGLTFJsonPrimitive::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 57–99

```
59 Если (!(Attributes.HasValue() && Indices != nullptr))
61   Завершает вызов без значения
64 Если (Attributes.HasValue())
66   Вызывает Writer.Write(TEXT("attributes"), Attributes)
69 Если (Indices != nullptr)
71   Вызывает Writer.Write(TEXT("indices"), Indices)
74 Если (Material != nullptr)
76   Вызывает Writer.Write(TEXT("material"), Material)
79 Если (Mode != EGLTFJsonPrimitiveMode::Triangles)
81   Вызывает Writer.Write(TEXT("mode"), Mode)
84 Если (MaterialVariantMappings.Num() > 0)
86   Вызывает Writer.StartExtensions()
88   Вызывает Writer.StartExtension(EGLTFJsonExtension::KHR_MaterialsVariants)
89   Вызывает Writer.Write(TEXT("mappings"), MaterialVariantMappings)
90   Вызывает Writer.EndExtension()
92   Вызывает Writer.EndExtensions()
95 Если (Targets.Num() > 0)
97   Вызывает Writer.Write(TEXT("targets"), Targets)
```

<a id="sym-197336"></a>

## FGLTFJsonPrimitive::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 101 · function

```
bool FGLTFJsonPrimitive::HasValue() const
```

AST · строки 101–104

```
103 Возвращает (Attributes.HasValue() && Indices != nullptr)
```

<a id="sym-197337"></a>

## FGLTFJsonMesh::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 106 · function

```
void FGLTFJsonMesh::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 106–135

```
108 Если (!Name.IsEmpty())
110   Вызывает Writer.Write(TEXT("name"), Name)
113 Вызывает Writer.SetIdentifier(TEXT("primitives"))
114 Вызывает Writer.StartArray()
115 Перебор — for (const FGLTFJsonPrimitive& Primitive : Primitives)
117   Если (Primitive.HasValue())
119     Вызывает Writer.Write(Primitive)
122 Вызывает Writer.EndArray()
124 Если (TargetNames.Num())
126   Вызывает Writer.StartObject(TEXT("extras"))
127   Вызывает Writer.StartArray(TEXT("targetNames"))
128   Перебор — for (const FString& TargetName : TargetNames)
130     Вызывает Writer.Write(TargetName)
132   Вызывает Writer.EndArray()
133   Вызывает Writer.EndObject()
```

<a id="sym-197338"></a>

## FGLTFJsonMesh::HasValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonMesh.cpp, строка 137 · function

```
bool FGLTFJsonMesh::HasValue() const
```

AST · строки 137–147

```
139 Перебор — for (const FGLTFJsonPrimitive& Primitive : Primitives)
141   Если (Primitive.HasValue())
143     Возвращает true
146 Возвращает false
```

<a id="sym-197339"></a>

## FGLTFJsonNode::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonNode.cpp, строка 10 · function

```
void FGLTFJsonNode::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 10–68

```
12 Если (!Name.IsEmpty())
14   Вызывает Writer.Write(TEXT("name"), Name)
17 Вызывает FGLTFJsonTransform::WriteValue(Writer)
19 Если (Camera != nullptr)
21   Вызывает Writer.Write(TEXT("camera"), Camera)
24 Если (Skin != nullptr)
26   Вызывает Writer.Write(TEXT("skin"), Skin)
29 Если (Mesh != nullptr)
31   Вызывает Writer.Write(TEXT("mesh"), Mesh)
34 Если (Light != nullptr || (LightIESInstance != nullptr && LightIESInstance->HasValue()) || LightMap != nullptr)
38   Вызывает Writer.StartExtensions()
40   Если (Light != nullptr)
42     Вызывает Writer.StartExtension(EGLTFJsonExtension::KHR_LightsPunctual)
43     Вызывает Writer.Write(TEXT("light"), Light)
44     Вызывает Writer.EndExtension()
47   Если (LightMap != nullptr)
49     Вызывает Writer.StartExtension(EGLTFJsonExtension::EPIC_LightmapTextures)
50     Вызывает Writer.Write(TEXT("lightmap"), LightMap)
51     Вызывает Writer.EndExtension()
55   Если ((LightIESInstance != nullptr && LightIESInstance->HasValue()))
56     Вызывает Writer.StartExtension(EGLTFJsonExtension::EXT_LightsIES)
57     Вызывает LightIESInstance->WriteObject(Writer)
58     Вызывает Writer.EndExtension()
61   Вызывает Writer.EndExtensions()
64 Если (Children.Num() > 0)
66   Вызывает Writer.Write(TEXT("children"), Children)
```

<a id="sym-197340"></a>

## IGLTFJsonObject::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonObject.cpp, строка 6 · function

```
void IGLTFJsonObject::WriteValue(IGLTFJsonWriter & Writer) const
```

AST · строки 6–11

```
8 Вызывает Writer.StartObject()
9 Вызывает WriteObject(Writer)
10 Вызывает Writer.EndObject()
```

<a id="sym-197341"></a>

## FGLTFJsonRoot::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonRoot.cpp, строка 5 · function

```
void FGLTFJsonRoot::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–75

```
7 Вызывает Writer.Write(TEXT("asset"), Asset)
9 Если (DefaultScene != nullptr)
11   Вызывает Writer.Write(TEXT("scene"), DefaultScene)
14 Если (Accessors.Num() > 0)
14   Вызывает Writer.Write(TEXT("accessors"), Accessors)
15 Если (Animations.Num() > 0)
15   Вызывает Writer.Write(TEXT("animations"), Animations)
16 Если (Buffers.Num() > 0)
16   Вызывает Writer.Write(TEXT("buffers"), Buffers)
17 Если (BufferViews.Num() > 0)
17   Вызывает Writer.Write(TEXT("bufferViews"), BufferViews)
18 Если (Cameras.Num() > 0)
18   Вызывает Writer.Write(TEXT("cameras"), Cameras)
19 Если (Images.Num() > 0)
19   Вызывает Writer.Write(TEXT("images"), Images)
20 Если (Materials.Num() > 0)
20   Вызывает Writer.Write(TEXT("materials"), Materials)
21 Если (Meshes.Num() > 0)
21   Вызывает Writer.Write(TEXT("meshes"), Meshes)
22 Если (Nodes.Num() > 0)
22   Вызывает Writer.Write(TEXT("nodes"), Nodes)
23 Если (Samplers.Num() > 0)
23   Вызывает Writer.Write(TEXT("samplers"), Samplers)
24 Если (Scenes.Num() > 0)
24   Вызывает Writer.Write(TEXT("scenes"), Scenes)
25 Если (Skins.Num() > 0)
25   Вызывает Writer.Write(TEXT("skins"), Skins)
26 Если (Textures.Num() > 0)
26   Вызывает Writer.Write(TEXT("textures"), Textures)
28 Если (MaterialVariants.Num() > 0 || Lights.Num() > 0 || LightMaps.Num() > 0 || LightIESs.Num() > 0)
33   Вызывает Writer.StartExtensions()
35   Если (MaterialVariants.Num() > 0)
37     Вызывает Writer.StartExtension(EGLTFJsonExtension::KHR_MaterialsVariants)
38     Вызывает Writer.Write(TEXT("variants"), MaterialVariants)
39     Вызывает Writer.EndExtension()
42   Если (Lights.Num() > 0)
44     Вызывает Writer.StartExtension(EGLTFJsonExtension::KHR_LightsPunctual)
45     Вызывает Writer.Write(TEXT("lights"), Lights)
46     Вызывает Writer.EndExtension()
49   Если (LightMaps.Num() > 0)
51     Вызывает Writer.StartExtension(EGLTFJsonExtension::EPIC_LightmapTextures)
52     Вызывает Writer.Write(TEXT("lightmaps"), LightMaps)
53     Вызывает Writer.EndExtension()
56   Если (LightIESs.Num() > 0)
58     Вызывает Writer.StartExtension(EGLTFJsonExtension::EXT_LightsIES)
59     Вызывает Writer.Write(TEXT("lights"), LightIESs)
60     Вызывает Writer.EndExtension()
63   Вызывает Writer.EndExtensions()
66 Если (Extensions.Used.Num() > 0)
68   Вызывает Writer.Write(TEXT("extensionsUsed"), Extensions.Used)
71 Если (Extensions.Required.Num() > 0)
73   Вызывает Writer.Write(TEXT("extensionsRequired"), Extensions.Required)
```

<a id="sym-197342"></a>

## FGLTFJsonRoot::WriteJson

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonRoot.cpp, строка 77 · function

```
void FGLTFJsonRoot::WriteJson(FArchive & Archive,bool bPrettyJson,float DefaultTolerance)
```

AST · строки 77–83

```
79 Объявляет — const TSharedRef<IGLTFJsonWriter> Writer = IGLTFJsonWriter::Create(Archive, bPrettyJson, Extensions);
80 Записывает в Writer->DefaultTolerance значение DefaultTolerance
81 Вызывает Writer->Write(*this)
82 Вызывает Writer->Close()
```

<a id="sym-197343"></a>

## FGLTFJsonSampler::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonSampler.cpp, строка 5 · function

```
void FGLTFJsonSampler::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–31

```
7 Если (!Name.IsEmpty())
9   Вызывает Writer.Write(TEXT("name"), Name)
12 Если (MinFilter != EGLTFJsonTextureFilter::None)
14   Вызывает Writer.Write(TEXT("minFilter"), MinFilter)
17 Если (MagFilter != EGLTFJsonTextureFilter::None)
19   Вызывает Writer.Write(TEXT("magFilter"), MagFilter)
22 Если (WrapS != EGLTFJsonTextureWrap::Repeat)
24   Вызывает Writer.Write(TEXT("wrapS"), WrapS)
27 Если (WrapT != EGLTFJsonTextureWrap::Repeat)
29   Вызывает Writer.Write(TEXT("wrapT"), WrapT)
```

<a id="sym-197344"></a>

## FGLTFJsonScene::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonScene.cpp, строка 6 · function

```
void FGLTFJsonScene::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 6–17

```
8 Если (!Name.IsEmpty())
10   Вызывает Writer.Write(TEXT("name"), Name)
13 Если (Nodes.Num() > 0)
15   Вызывает Writer.Write(TEXT("nodes"), Nodes)
```

<a id="sym-197345"></a>

## FGLTFJsonSkin::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonSkin.cpp, строка 7 · function

```
void FGLTFJsonSkin::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 7–28

```
9 Если (!Name.IsEmpty())
11   Вызывает Writer.Write(TEXT("name"), Name)
14 Если (InverseBindMatrices != nullptr)
16   Вызывает Writer.Write(TEXT("inverseBindMatrices"), InverseBindMatrices)
19 Если (Skeleton != nullptr)
21   Вызывает Writer.Write(TEXT("skeleton"), Skeleton)
24 Если (Joints.Num() > 0)
26   Вызывает Writer.Write(TEXT("joints"), Joints)
```

<a id="sym-197346"></a>

## FGLTFJsonTexture::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTexture.cpp, строка 7 · function

```
void FGLTFJsonTexture::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 7–23

```
9 Если (!Name.IsEmpty())
11   Вызывает Writer.Write(TEXT("name"), Name)
14 Если (Sampler != nullptr)
16   Вызывает Writer.Write(TEXT("sampler"), Sampler)
19 Если (Source != nullptr)
21   Вызывает Writer.Write(TEXT("source"), Source)
```

<a id="sym-197347"></a>

## FGLTFJsonTextureTransform::WriteObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTextureTransform.cpp, строка 5 · function

```
void FGLTFJsonTextureTransform::WriteObject(IGLTFJsonWriter & Writer) const
```

AST · строки 5–21

```
7 Если (!Offset.IsNearlyEqual(FGLTFJsonVector2::Zero, Writer.DefaultTolerance))
9   Вызывает Writer.Write(TEXT("offset"), Offset)
12 Если (!Scale.IsNearlyEqual(FGLTFJsonVector2::One, Writer.DefaultTolerance))
14   Вызывает Writer.Write(TEXT("scale"), Scale)
17 Если (!FMath::IsNearlyEqual(Rotation, 0, Writer.DefaultTolerance))
19   Вызывает Writer.Write(TEXT("rotation"), Rotation)
```

<a id="sym-197348"></a>

## FGLTFJsonTextureTransform::IsNearlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTextureTransform.cpp, строка 23 · function

```
bool FGLTFJsonTextureTransform::IsNearlyEqual(const FGLTFJsonTextureTransform & Other,float Tolerance) const
```

AST · строки 23–28

```
25 Возвращает Offset.IsNearlyEqual(Other.Offset, Tolerance) && Scale.IsNearlyEqual(Other.Scale, Tolerance) && FMath::IsNearlyEqual(Rotation, Other.Rotation, Tolerance)
```

<a id="sym-197349"></a>

## FGLTFJsonTextureTransform::IsExactlyEqual

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTextureTransform.cpp, строка 30 · function

```
bool FGLTFJsonTextureTransform::IsExactlyEqual(const FGLTFJsonTextureTransform & Other) const
```

AST · строки 30–35

```
32 Возвращает Offset.X == Other.Offset.X && Offset.Y == Other.Offset.Y && Scale.X == Other.Scale.X && Scale.Y == Other.Scale.Y && Rotation == Other.Rotation
```

<a id="sym-197350"></a>

## FGLTFJsonTextureTransform::IsNearlyDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTextureTransform.cpp, строка 37 · function

```
bool FGLTFJsonTextureTransform::IsNearlyDefault(float Tolerance) const
```

Возвращает результат IsNearlyEqual с аргументами {}, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает IsNearlyEqual({}, Tolerance)
```

<a id="sym-197351"></a>

## FGLTFJsonTextureTransform::IsExactlyDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTextureTransform.cpp, строка 42 · function

```
bool FGLTFJsonTextureTransform::IsExactlyDefault() const
```

Возвращает результат IsExactlyEqual с аргументами {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает IsExactlyEqual({})
```

<a id="sym-197352"></a>

## FGLTFJsonTransform::WriteValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonTransform.cpp, строка 7 · function

```
void FGLTFJsonTransform::WriteValue(IGLTFJsonWriter & Writer) const
```

AST · строки 7–23

```
9 Если (!Translation.IsNearlyEqual(FGLTFJsonVector3::Zero, Writer.DefaultTolerance))
11   Вызывает Writer.Write(TEXT("translation"), Translation)
14 Если (!Rotation.IsNearlyEqual(FGLTFJsonQuaternion::Identity, Writer.DefaultTolerance))
16   Вызывает Writer.Write(TEXT("rotation"), Rotation)
19 Если (!Scale.IsNearlyEqual(FGLTFJsonVector3::One, Writer.DefaultTolerance))
21   Вызывает Writer.Write(TEXT("scale"), Scale)
```

<a id="sym-197353"></a>

## TGLTFJsonWriterImpl::TGLTFJsonWriterImpl

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 11 · function

```
TGLTFJsonWriterImpl::TGLTFJsonWriterImpl(FArchive & Archive,FGLTFJsonExtensions & Extensions)
```

AST · строки 11–15

```
12 Инициализирует — : IGLTFJsonWriter(Extensions) , JsonWriter(TJsonWriterFactory<CharType, PrintPolicy>::Create(&Archive))
14 Пустое тело функции.
```

<a id="sym-197354"></a>

## TGLTFJsonWriterImpl::Close

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 17 · function

```
void TGLTFJsonWriterImpl::Close()
```

Передаёт управление JsonWriter->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает JsonWriter->Close()
```

<a id="sym-197355"></a>

## TGLTFJsonWriterImpl::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 22 · function

```
void TGLTFJsonWriterImpl::Write(bool Boolean)
```

AST · строки 22–33

```
24 Если (CurrentIdentifier.IsEmpty())
26   Вызывает JsonWriter->WriteValue(Boolean)
28 Иначе
30   Вызывает JsonWriter->WriteValue(CurrentIdentifier, Boolean)
31   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197356"></a>

## TGLTFJsonWriterImpl::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 35 · function

```
void TGLTFJsonWriterImpl::Write(int32 Number)
```

AST · строки 35–46

```
37 Если (CurrentIdentifier.IsEmpty())
39   Вызывает JsonWriter->WriteValue(Number)
41 Иначе
43   Вызывает JsonWriter->WriteValue(CurrentIdentifier, Number)
44   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197357"></a>

## TGLTFJsonWriterImpl::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 48 · function

```
void TGLTFJsonWriterImpl::Write(int64 Number)
```

AST · строки 48–59

```
50 Если (CurrentIdentifier.IsEmpty())
52   Вызывает JsonWriter->WriteValue(Number)
54 Иначе
56   Вызывает JsonWriter->WriteValue(CurrentIdentifier, Number)
57   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197358"></a>

## TGLTFJsonWriterImpl::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 61 · function

```
void TGLTFJsonWriterImpl::Write(float Number)
```

AST · строки 61–72

```
63 Если (CurrentIdentifier.IsEmpty())
65   Вызывает JsonWriter->WriteValue(Number)
67 Иначе
69   Вызывает JsonWriter->WriteValue(CurrentIdentifier, Number)
70   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197359"></a>

## TGLTFJsonWriterImpl::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 74 · function

```
void TGLTFJsonWriterImpl::Write(const FString & String)
```

AST · строки 74–85

```
76 Если (CurrentIdentifier.IsEmpty())
78   Вызывает JsonWriter->WriteValue(String)
80 Иначе
82   Вызывает JsonWriter->WriteValue(CurrentIdentifier, String)
83   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197360"></a>

## TGLTFJsonWriterImpl::Write

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 87 · function

```
void TGLTFJsonWriterImpl::Write(TYPE_OF_NULLPTR)
```

AST · строки 87–98

```
89 Если (CurrentIdentifier.IsEmpty())
91   Вызывает JsonWriter->WriteValue(nullptr)
93 Иначе
95   Вызывает JsonWriter->WriteValue(CurrentIdentifier, nullptr)
96   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197361"></a>

## TGLTFJsonWriterImpl::SetIdentifier

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 100 · function

```
void TGLTFJsonWriterImpl::SetIdentifier(const FString & Identifier)
```

Выполняет присваивание this->CurrentIdentifier из Identifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в this->CurrentIdentifier значение Identifier
```

<a id="sym-197362"></a>

## TGLTFJsonWriterImpl::StartObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 105 · function

```
void TGLTFJsonWriterImpl::StartObject()
```

AST · строки 105–116

```
107 Если (CurrentIdentifier.IsEmpty())
109   Вызывает JsonWriter->WriteObjectStart()
111 Иначе
113   Вызывает JsonWriter->WriteObjectStart(CurrentIdentifier)
114   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197363"></a>

## TGLTFJsonWriterImpl::EndObject

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 118 · function

```
void TGLTFJsonWriterImpl::EndObject()
```

Передаёт управление JsonWriter->WriteObjectEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-197364"></a>

## TGLTFJsonWriterImpl::StartArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 123 · function

```
void TGLTFJsonWriterImpl::StartArray()
```

AST · строки 123–134

```
125 Если (CurrentIdentifier.IsEmpty())
127   Вызывает JsonWriter->WriteArrayStart()
129 Иначе
131   Вызывает JsonWriter->WriteArrayStart(CurrentIdentifier)
132   Вызывает CurrentIdentifier.Empty()
```

<a id="sym-197365"></a>

## TGLTFJsonWriterImpl::EndArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 136 · function

```
void TGLTFJsonWriterImpl::EndArray()
```

Передаёт управление JsonWriter->WriteArrayEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-197366"></a>

## TGLTFJsonPrintPolicyUTF8::WriteChar

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 149 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteChar(FArchive * Stream,UTF8CHAR Char)
```

AST · строки 149–152

```
151 Вызывает Stream->Serialize(&Char, sizeof(Char))
```

<a id="sym-197367"></a>

## TGLTFJsonPrintPolicyUTF8::WriteChar

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 154 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteChar(FArchive * Stream,TCHAR Char)
```

AST · строки 154–159

```
156 Объявляет — ANSICHAR Buffer[8] = { 0 };
157 Объявляет — const int32 Length = FTCHARToUTF8_Convert::Utf8FromCodepoint(Char, Buffer, UE_ARRAY_COUNT(Buffer));
158 Вызывает Stream->Serialize(Buffer, Length)
```

<a id="sym-197368"></a>

## TGLTFJsonPrintPolicyUTF8::WriteStringView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 162 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteStringView(FArchive * Stream,TStringView<CharType> String)
```

AST · строки 162–170

```
164 Объявляет — const CharType* CharPtr = String.GetData();
166 Цикл — for (int32 CharIndex = 0; CharIndex < String.Len(); ++CharIndex, ++CharPtr)
168   Вызывает WriteChar(Stream, *CharPtr)
```

<a id="sym-197369"></a>

## TGLTFJsonPrintPolicyUTF8::WriteString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 172 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteString(FArchive * Stream,FStringView String)
```

Передаёт управление WriteStringView с аргументами Stream, String. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает WriteStringView(Stream, String)
```

<a id="sym-197370"></a>

## TGLTFJsonPrintPolicyUTF8::WriteString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 177 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteString(FArchive * Stream,FUtf8StringView String)
```

Передаёт управление WriteStringView с аргументами Stream, String. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает WriteStringView(Stream, String)
```

<a id="sym-197371"></a>

## TGLTFJsonPrintPolicyUTF8::WriteFloat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 182 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteFloat(FArchive * Stream,float Number)
```

AST · строки 182–185

```
184 Вызывает WriteString(Stream, FString::Printf(TEXT("%.9g"), Number))
```

<a id="sym-197372"></a>

## TGLTFJsonPrintPolicyUTF8::WriteDouble

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 187 · function

```
void TGLTFJsonPrintPolicyUTF8::WriteDouble(FArchive * Stream,double Number)
```

AST · строки 187–190

```
189 Вызывает WriteString(Stream, FString::Printf(TEXT("%.17g"), Number))
```

<a id="sym-197373"></a>

## TGLTFCondensedJsonPrintPolicyUTF8::WriteLineTerminator

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 195 · function

```
void TGLTFCondensedJsonPrintPolicyUTF8::WriteLineTerminator(FArchive * Stream)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-197374"></a>

## TGLTFCondensedJsonPrintPolicyUTF8::WriteTabs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 196 · function

```
void TGLTFCondensedJsonPrintPolicyUTF8::WriteTabs(FArchive * Stream,int32 Count)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-197375"></a>

## TGLTFCondensedJsonPrintPolicyUTF8::WriteSpace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 197 · function

```
void TGLTFCondensedJsonPrintPolicyUTF8::WriteSpace(FArchive * Stream)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-197376"></a>

## TGLTFPrettyJsonPrintPolicyUTF8::WriteLineTerminator

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 202 · function

```
void TGLTFPrettyJsonPrintPolicyUTF8::WriteLineTerminator(FArchive * Stream)
```

AST · строки 202–205

```
204 Вызывает WriteChar(Stream, static_cast<UTF8CHAR>('\n'))
```

<a id="sym-197377"></a>

## TGLTFPrettyJsonPrintPolicyUTF8::WriteTabs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 207 · function

```
void TGLTFPrettyJsonPrintPolicyUTF8::WriteTabs(FArchive * Stream,int32 Count)
```

AST · строки 207–213

```
209 Цикл — for (int32 i = 0; i < Count; ++i)
211   Вызывает WriteChar(Stream, static_cast<UTF8CHAR>('\t'))
```

<a id="sym-197378"></a>

## TGLTFPrettyJsonPrintPolicyUTF8::WriteSpace

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 215 · function

```
void TGLTFPrettyJsonPrintPolicyUTF8::WriteSpace(FArchive * Stream)
```

AST · строки 215–218

```
217 Вызывает WriteChar(Stream, static_cast<UTF8CHAR>(' '))
```

<a id="sym-197379"></a>

## IGLTFJsonWriter::Create

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Json/GLTFJsonWriter.cpp, строка 221 · function

```
TSharedRef<IGLTFJsonWriter> IGLTFJsonWriter::Create(FArchive & Archive,bool bPrettyJson,FGLTFJsonExtensions & Extensions)
```

AST · строки 221–227

```
223 Возвращает MakeShareable(bPrettyJson ? static_cast<IGLTFJsonWriter*>(new TGLTFJsonWriterImpl<UTF8CHAR, TGLTFPrettyJsonPrintPolicyUTF8>(Archive, Extensions)) : static_cast<IGLTFJsonWriter*>(new TGLTFJsonWriterImpl<UTF8CHAR, TGLTFCondensedJsonPrintPolicyUTF8>(Archive, Extensions)) )
```

<a id="sym-197380"></a>

## TGLTFProxyMaterialParameterInfo::TGLTFProxyMaterialParameterInfo

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 16 · function

```
TGLTFProxyMaterialParameterInfo::TGLTFProxyMaterialParameterInfo(const FString & ParameterName)
```

AST · строки 16–19

```
17 Инициализирует — : ParameterInfo(*ParameterName)
18 Пустое тело функции.
```

<a id="sym-197381"></a>

## TGLTFProxyMaterialParameterInfo::Get

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 21 · function

```
bool TGLTFProxyMaterialParameterInfo::Get(const UMaterialInterface * Material,ParameterType & OutValue,bool NonDefaultOnly=false) const
```

Возвращает результат FGLTFProxyMaterialUtilities::GetParameterValue с аргументами Material, ParameterInfo, OutValue, NonDefaultOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FGLTFProxyMaterialUtilities::GetParameterValue(Material, ParameterInfo, OutValue, NonDefaultOnly)
```

<a id="sym-197382"></a>

## TGLTFProxyMaterialParameterInfo::Set

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 27 · function

```
void TGLTFProxyMaterialParameterInfo::Set(UMaterialInstanceConstant * Material,const ParameterType & Value,bool NonDefaultOnly=false) const
```

Передаёт управление FGLTFProxyMaterialUtilities::SetParameterValue с аргументами Material, ParameterInfo, Value, NonDefaultOnly. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FGLTFProxyMaterialUtilities::SetParameterValue(Material, ParameterInfo, Value, NonDefaultOnly)
```

<a id="sym-197383"></a>

## TGLTFProxyMaterialParameterInfo::ToString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 33 · function

```
FString TGLTFProxyMaterialParameterInfo::ToString() const
```

Возвращает результат ParameterInfo.Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ParameterInfo.Name.ToString()
```

<a id="sym-197384"></a>

## TGLTFProxyMaterialParameterInfo::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 38 · function

```
bool TGLTFProxyMaterialParameterInfo::operator ==(const TGLTFProxyMaterialParameterInfo<ParameterType> & Other) const
```

AST · строки 38–43

```
40 Возвращает ParameterInfo.Name == Other.ParameterInfo.Name && ParameterInfo.Index == Other.ParameterInfo.Index && ParameterInfo.Association == Other.ParameterInfo.Association
```

<a id="sym-197385"></a>

## TGLTFProxyMaterialParameterInfo::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 45 · function

```
bool TGLTFProxyMaterialParameterInfo::operator !=(const TGLTFProxyMaterialParameterInfo<ParameterType> & Other) const
```

AST · строки 45–48

```
47 Возвращает !(*this == Other)
```

<a id="sym-197386"></a>

## FGLTFProxyMaterialTextureParameterInfo::FGLTFProxyMaterialTextureParameterInfo

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 59 · function

```
FGLTFProxyMaterialTextureParameterInfo::FGLTFProxyMaterialTextureParameterInfo(const FString & ParameterName)
```

AST · строки 59–67

```
60 Инициализирует — : Texture(ParameterName + TEXT(" Texture")) , UVIndex(ParameterName + TEXT(" UV Index")) , UVOffset(ParameterName + TEXT(" UV Offset")) , UVScale(ParameterName + TEXT(" UV Scale")) , UVRotation(ParameterName + TEXT(" UV Rotation")) , TilingMethod(ParameterName + TEXT(" Tiling Method"))
66 Пустое тело функции.
```

<a id="sym-197387"></a>

## FGLTFProxyMaterialTextureParameterInfo::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 69 · function

```
bool FGLTFProxyMaterialTextureParameterInfo::operator ==(const FGLTFProxyMaterialTextureParameterInfo & Other) const
```

Результат определяет оператор == для левого операнда Texture и правого операнда Other.Texture.

AST · строки 69–72

```
71 Возвращает Texture == Other.Texture
```

<a id="sym-197388"></a>

## FGLTFProxyMaterialTextureParameterInfo::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Materials/GLTFProxyMaterialParameterInfo.h, строка 74 · function

```
bool FGLTFProxyMaterialTextureParameterInfo::operator !=(const FGLTFProxyMaterialTextureParameterInfo & Other) const
```

AST · строки 74–77

```
76 Возвращает !(*this == Other)
```

<a id="sym-197389"></a>

## UGLTFExportOptions::UGLTFExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Options/GLTFExportOptions.cpp, строка 7 · function

```
UGLTFExportOptions::UGLTFExportOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Вызывает ResetToDefault()
```

<a id="sym-197390"></a>

## UGLTFExportOptions::ResetToDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Options/GLTFExportOptions.cpp, строка 13 · function

```
void UGLTFExportOptions::ResetToDefault()
```

AST · строки 13–49

```
15 Записывает в ExportUniformScale значение 0.01f
16 Записывает в bExportPreviewMesh значение true
17 Записывает в bSkipNearDefaultValues значение true
18 Записывает в bIncludeCopyrightNotice значение false
19 Записывает в bExportProxyMaterials значение true
20 Записывает в bUseImporterMaterialMapping значение true
21 Записывает в bExportUnlitMaterials значение true
22 Записывает в bExportClearCoatMaterials значение true
23 Записывает в bExportClothMaterials значение true
24 Записывает в bExportThinTranslucentMaterials значение false
25 Записывает в bExportEmissiveStrength значение true
26 Записывает в bExportSpecularGlossinessMaterials значение true
27 Записывает в BakeMaterialInputs значение EGLTFMaterialBakeMode::UseMeshData
28 Записывает в DefaultMaterialBakeSize значение FGLTFMaterialBakeSize::Default
29 Записывает в DefaultMaterialBakeFilter значение TF_Trilinear
30 Записывает в DefaultMaterialBakeTiling значение TA_Wrap
31 Записывает в DefaultLevelOfDetail значение 0
32 Записывает в bExportSourceModel значение false
33 Записывает в bExportVertexColors значение false
34 Записывает в bExportVertexSkinWeights значение true
35 Записывает в bMakeSkinnedMeshesRoot значение true
36 Записывает в bUseMeshQuantization значение false
37 Записывает в bExportMorphTargets значение true
38 Записывает в bExportLevelSequences значение true
39 Записывает в bExportAnimationSequences значение true
40 Записывает в TextureImageFormat значение EGLTFTextureImageFormat::PNG
41 Записывает в TextureImageQuality значение 0
42 Записывает в bExportTextureTransforms значение true
43 Записывает в bExportLightmaps значение false
44 Записывает в bAdjustNormalmaps значение true
45 Записывает в bExportHiddenInGame значение false
46 Записывает в bExportLights значение true
47 Записывает в bExportCameras значение true
48 Записывает в ExportMaterialVariants значение EGLTFMaterialVariantMode::UseMeshData
```

<a id="sym-197391"></a>

## UGLTFProxyOptions::UGLTFProxyOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Options/GLTFProxyOptions.cpp, строка 7 · function

```
UGLTFProxyOptions::UGLTFProxyOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Вызывает ResetToDefault()
```

<a id="sym-197392"></a>

## UGLTFProxyOptions::ResetToDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Options/GLTFProxyOptions.cpp, строка 13 · function

```
void UGLTFProxyOptions::ResetToDefault()
```

AST · строки 13–20

```
15 Записывает в bBakeMaterialInputs значение true
16 Записывает в bUseThinTranslucentShadingModel значение false
17 Записывает в DefaultMaterialBakeSize значение FGLTFMaterialBakeSize::Default
18 Записывает в DefaultMaterialBakeFilter значение TF_Trilinear
19 Записывает в DefaultMaterialBakeTiling значение TA_Wrap
```

<a id="sym-197393"></a>

## FGLTFDelayedAnimSequenceTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.cpp, строка 19 · function

```
void FGLTFDelayedAnimSequenceTask::Process()
```

AST · строки 19–143

```
23 Записывает в JsonAnimation->Name значение AnimSequence->GetName() + TEXT("_") + FString::FromInt(JsonAnimation->Index)
25 Объявляет — TArray<float> Timestamps;
26 Вызывает FGLTFBoneUtilities::GetFrameTimestamps(AnimSequence, Timestamps)
27 Объявляет — const int32 FrameCount = Timestamps.Num();
31 Объявляет — FGLTFJsonAccessor* JsonInputAccessor = Builder.AddAccessor();
32 Записывает в JsonInputAccessor->BufferView значение Builder.AddBufferView(Timestamps)
33 Записывает в JsonInputAccessor->ComponentType значение EGLTFJsonComponentType::Float
34 Записывает в JsonInputAccessor->Type значение EGLTFJsonAccessorType::Scalar
35 Записывает в JsonInputAccessor->Count значение FrameCount
36 Записывает в JsonInputAccessor->MinMaxLength значение 1
37 Записывает в JsonInputAccessor->Min[0] значение 0
38 Записывает в JsonInputAccessor->Max[0] значение Timestamps[FrameCount - 1]
40 Объявляет — EGLTFJsonInterpolation Interpolation = FGLTFCoreUtilities::ConvertInterpolation(AnimSequence->Interpolation);
41 Если (Interpolation == EGLTFJsonInterpolation::None)
43   Записывает в Interpolation значение EGLTFJsonInterpolation::Linear
47 Объявляет — TArray<FBoneIndexType> BoneIndices;
48 Вызывает FGLTFBoneUtilities::GetBoneIndices(SkeletalMesh->GetRefSkeleton(), BoneIndices)
50 Объявляет — TArray<TArray<FTransform>> FrameTransforms;
51 Вызывает FGLTFBoneUtilities::GetBoneTransformsByFrame(SkeletalMesh, AnimSequence, BoneIndices, Timestamps, FrameTransforms)
53 Перебор — for (const FBoneIndexType BoneIndex : BoneIndices)
55   Объявляет — FGLTFJsonNode* Node = Builder.AddUniqueNode(RootNode, SkeletalMesh, BoneIndex);
60   Объявляет — TArray<FGLTFVector3> Translations;
61   Вызывает Translations.AddUninitialized(FrameCount)
63   Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
65     Объявляет — const FVector3f KeyPosition = FVector3f(FrameTransforms[Frame][BoneIndex].GetTranslation());
66     Записывает в Translations[Frame] значение FGLTFCoreUtilities::ConvertPosition(KeyPosition, Builder.ExportOptions->ExportUniformScale)
69   Объявляет — FGLTFJsonAccessor* JsonOutputAccessor = Builder.AddAccessor();
70   Записывает в JsonOutputAccessor->BufferView значение Builder.AddBufferView(Translations)
71   Записывает в JsonOutputAccessor->ComponentType значение EGLTFJsonComponentType::Float
72   Записывает в JsonOutputAccessor->Count значение Translations.Num()
73   Записывает в JsonOutputAccessor->Type значение EGLTFJsonAccessorType::Vec3
75   Объявляет — FGLTFJsonAnimationSampler* JsonSampler = JsonAnimation->Samplers.Add();
76   Записывает в JsonSampler->Input значение JsonInputAccessor
77   Записывает в JsonSampler->Output значение JsonOutputAccessor
78   Записывает в JsonSampler->Interpolation значение Interpolation
80   Объявляет — FGLTFJsonAnimationChannel JsonChannel;
81   Записывает в JsonChannel.Sampler значение JsonSampler
82   Записывает в JsonChannel.Target.Path значение EGLTFJsonTargetPath::Translation
83   Записывает в JsonChannel.Target.Node значение Node
84   Вызывает JsonAnimation->Channels.Add(JsonChannel)
88   Объявляет — TArray<FGLTFQuaternion> Rotations;
89   Вызывает Rotations.AddUninitialized(FrameCount)
91   Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
93     Объявляет — const FQuat4f KeyRotation = FQuat4f(FrameTransforms[Frame][BoneIndex].GetRotation());
94     Записывает в Rotations[Frame] значение FGLTFCoreUtilities::ConvertRotation(KeyRotation)
97   Объявляет — FGLTFJsonAccessor* JsonOutputAccessor = Builder.AddAccessor();
98   Записывает в JsonOutputAccessor->BufferView значение Builder.AddBufferView(Rotations)
99   Записывает в JsonOutputAccessor->ComponentType значение EGLTFJsonComponentType::Float
100   Записывает в JsonOutputAccessor->Count значение Rotations.Num()
101   Записывает в JsonOutputAccessor->Type значение EGLTFJsonAccessorType::Vec4
103   Объявляет — FGLTFJsonAnimationSampler* JsonSampler = JsonAnimation->Samplers.Add();
104   Записывает в JsonSampler->Input значение JsonInputAccessor
105   Записывает в JsonSampler->Output значение JsonOutputAccessor
106   Записывает в JsonSampler->Interpolation значение Interpolation
108   Объявляет — FGLTFJsonAnimationChannel JsonChannel;
109   Записывает в JsonChannel.Sampler значение JsonSampler
110   Записывает в JsonChannel.Target.Path значение EGLTFJsonTargetPath::Rotation
111   Записывает в JsonChannel.Target.Node значение Node
112   Вызывает JsonAnimation->Channels.Add(JsonChannel)
116   Объявляет — TArray<FGLTFVector3> Scales;
117   Вызывает Scales.AddUninitialized(FrameCount)
119   Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
121     Объявляет — const FVector3f KeyScale = FVector3f(FrameTransforms[Frame][BoneIndex].GetScale3D());
122     Записывает в Scales[Frame] значение FGLTFCoreUtilities::ConvertScale(KeyScale)
125   Объявляет — FGLTFJsonAccessor* JsonOutputAccessor = Builder.AddAccessor();
126   Записывает в JsonOutputAccessor->BufferView значение Builder.AddBufferView(Scales)
127   Записывает в JsonOutputAccessor->ComponentType значение EGLTFJsonComponentType::Float
128   Записывает в JsonOutputAccessor->Count значение Scales.Num()
129   Записывает в JsonOutputAccessor->Type значение EGLTFJsonAccessorType::Vec3
131   Объявляет — FGLTFJsonAnimationSampler* JsonSampler = JsonAnimation->Samplers.Add();
132   Записывает в JsonSampler->Input значение JsonInputAccessor
133   Записывает в JsonSampler->Output значение JsonOutputAccessor
134   Записывает в JsonSampler->Interpolation значение Interpolation
136   Объявляет — FGLTFJsonAnimationChannel JsonChannel;
137   Записывает в JsonChannel.Sampler значение JsonSampler
138   Записывает в JsonChannel.Target.Path значение EGLTFJsonTargetPath::Scale
139   Записывает в JsonChannel.Target.Node значение Node
140   Вызывает JsonAnimation->Channels.Add(JsonChannel)
```

<a id="sym-197394"></a>

## FGLTFDelayedLevelSequenceTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.cpp, строка 145 · function

```
void FGLTFDelayedLevelSequenceTask::Process()
```

AST · строки 145–384

```
147 Объявляет — ULevelSequence* Sequence = const_cast<ULevelSequence*>(LevelSequence);
148 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
150 Объявляет — ALevelSequenceActor* LevelSequenceActor;
151 Объявляет — UWorld* World = Level->GetWorld();
152 Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(World, Sequence, FMovieSceneSequencePlaybackSettings(), LevelSequenceActor);
154 Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
155 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
156 Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
158 Объявляет — int32 FrameOffset = FFrameRate::TransformTime(FFrameTime(MovieScene::DiscreteInclusiveLower(PlaybackRange)), TickResolution, DisplayRate).RoundToFrame().Value;
159 Объявляет — int32 FrameCount = FFrameRate::TransformTime(FFrameTime(FFrameNumber(MovieScene::DiscreteSize(PlaybackRange))), TickResolution, DisplayRate).RoundToFrame().Value + 1;
161 Записывает в JsonAnimation->Name значение Sequence->GetName() + TEXT("_") + FString::FromInt(JsonAnimation->Index)
163 Объявляет — TArray<float> Timestamps;
164 Объявляет — TArray<FFrameTime> FrameTimes;
165 Вызывает Timestamps.AddUninitialized(FrameCount)
166 Вызывает FrameTimes.AddUninitialized(FrameCount)
168 Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
170   Записывает в Timestamps[Frame] значение static_cast<float>(DisplayRate.AsSeconds(Frame))
171   Записывает в FrameTimes[Frame] значение FFrameRate::TransformTime(FFrameTime(FrameOffset + Frame), DisplayRate, TickResolution)
176 Объявляет — FGLTFJsonAccessor* JsonInputAccessor = Builder.AddAccessor();
177 Записывает в JsonInputAccessor->BufferView значение Builder.AddBufferView(Timestamps)
178 Записывает в JsonInputAccessor->ComponentType значение EGLTFJsonComponentType::Float
179 Записывает в JsonInputAccessor->Type значение EGLTFJsonAccessorType::Scalar
180 Записывает в JsonInputAccessor->Count значение FrameCount
181 Записывает в JsonInputAccessor->MinMaxLength значение 1
182 Записывает в JsonInputAccessor->Min[0] значение 0
183 Записывает в JsonInputAccessor->Max[0] значение Timestamps[FrameCount - 1]
185 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
187   Перебор — for (TWeakObjectPtr<UObject> Object : Player->FindBoundObjects(Binding.GetObjectGuid(), MovieSceneSequenceID::Root))
189     Объявляет — FGLTFJsonNode* Node;
190     Объявляет — FTransform DefaultTransform;
192     Если (const AActor* Actor = Cast<AActor>(Object.Get()))
194       Записывает в Node значение Builder.AddUniqueNode(Actor)
195       Записывает в DefaultTransform значение Actor->GetRootComponent()->GetRelativeTransform()
197     Иначе
197       Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Object.Get()))
199         Записывает в Node значение Builder.AddUniqueNode(SceneComponent)
200         Записывает в DefaultTransform значение SceneComponent->GetRelativeTransform()
202       Иначе
205         Переходит к следующей итерации — continue;
208     Если (Node == nullptr)
211       Переходит к следующей итерации — continue;
214     Объявляет — FVector3f DefaultTranslation = FVector3f(DefaultTransform.GetTranslation());
215     Объявляет — FRotator3f DefaultRotator = FRotator3f(DefaultTransform.GetRotation().Rotator());
216     Объявляет — FVector3f DefaultScale = FVector3f(DefaultTransform.GetScale3D());
218     Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
220       Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(Track);
221       Если (TransformTrack == nullptr)
224         Переходит к следующей итерации — continue;
227       Перебор — for (UMovieSceneSection* Section : TransformTrack->GetAllSections())
231         Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
232         Если (TransformSection == nullptr)
235           Переходит к следующей итерации — continue;
238         Объявляет — const FOptionalMovieSceneBlendType BlendType = TransformSection->GetBlendType();
239         Если (BlendType.IsValid() && BlendType.Get() != EMovieSceneBlendType::Absolute)
242           Переходит к следующей итерации — continue;
247         Объявляет — TArrayView<FMovieSceneDoubleChannel*> Channels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
248         Объявляет — const EMovieSceneTransformChannel ChannelMask = TransformSection->GetMask().GetChannels();
250         Если (EnumHasAnyFlags(ChannelMask, EMovieSceneTransformChannel::Translation))
252           Объявляет — constexpr int32 IndexX = 0;
253           Объявляет — constexpr int32 IndexY = 1;
254           Объявляет — constexpr int32 IndexZ = 2;
256           Объявляет — const bool MaskX = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::TranslationX) && Channels.IsValidIndex(IndexX);
257           Объявляет — const bool MaskY = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::TranslationY) && Channels.IsValidIndex(IndexY);
258           Объявляет — const bool MaskZ = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::TranslationZ) && Channels.IsValidIndex(IndexZ);
260           Объявляет — TArray<FGLTFVector3> Translations;
261           Вызывает Translations.AddUninitialized(FrameCount)
263           Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
265             Объявляет — const FFrameTime& FrameTime = FrameTimes[Frame];
267             Объявляет — FVector3f Translation = DefaultTranslation;
268             Если (MaskX)
268               Вызывает Channels[IndexX]->Evaluate(FrameTime, Translation.X)
269             Если (MaskY)
269               Вызывает Channels[IndexY]->Evaluate(FrameTime, Translation.Y)
270             Если (MaskZ)
270               Вызывает Channels[IndexZ]->Evaluate(FrameTime, Translation.Z)
272             Записывает в Translations[Frame] значение FGLTFCoreUtilities::ConvertPosition(Translation, Builder.ExportOptions->ExportUniformScale)
275           Объявляет — FGLTFJsonAccessor* JsonOutputAccessor = Builder.AddAccessor();
276           Записывает в JsonOutputAccessor->BufferView значение Builder.AddBufferView(Translations)
277           Записывает в JsonOutputAccessor->ComponentType значение EGLTFJsonComponentType::Float
278           Записывает в JsonOutputAccessor->Count значение Translations.Num()
279           Записывает в JsonOutputAccessor->Type значение EGLTFJsonAccessorType::Vec3
281           Объявляет — FGLTFJsonAnimationSampler* JsonSampler = JsonAnimation->Samplers.Add();
282           Записывает в JsonSampler->Input значение JsonInputAccessor
283           Записывает в JsonSampler->Output значение JsonOutputAccessor
284           Записывает в JsonSampler->Interpolation значение EGLTFJsonInterpolation::Linear
286           Объявляет — FGLTFJsonAnimationChannel JsonChannel;
287           Записывает в JsonChannel.Sampler значение JsonSampler
288           Записывает в JsonChannel.Target.Path значение EGLTFJsonTargetPath::Translation
289           Записывает в JsonChannel.Target.Node значение Node
290           Вызывает JsonAnimation->Channels.Add(JsonChannel)
293         Если (EnumHasAnyFlags(ChannelMask, EMovieSceneTransformChannel::Rotation))
295           Объявляет — constexpr int32 IndexX = 3;
296           Объявляет — constexpr int32 IndexY = 4;
297           Объявляет — constexpr int32 IndexZ = 5;
299           Объявляет — const bool MaskX = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::RotationX) && Channels.IsValidIndex(IndexX);
300           Объявляет — const bool MaskY = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::RotationY) && Channels.IsValidIndex(IndexY);
301           Объявляет — const bool MaskZ = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::RotationZ) && Channels.IsValidIndex(IndexZ);
303           Объявляет — TArray<FGLTFQuaternion> Rotations;
304           Вызывает Rotations.AddUninitialized(FrameCount)
306           Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
308             Объявляет — const FFrameTime& FrameTime = FrameTimes[Frame];
310             Объявляет — FRotator3f Rotator = DefaultRotator;
311             Если (MaskX)
311               Вызывает Channels[IndexX]->Evaluate(FrameTime, Rotator.Roll)
312             Если (MaskY)
312               Вызывает Channels[IndexY]->Evaluate(FrameTime, Rotator.Pitch)
313             Если (MaskZ)
313               Вызывает Channels[IndexZ]->Evaluate(FrameTime, Rotator.Yaw)
315             Записывает в Rotations[Frame] значение FGLTFCoreUtilities::ConvertRotation(Rotator.Quaternion())
318           Объявляет — FGLTFJsonAccessor* JsonOutputAccessor = Builder.AddAccessor();
319           Записывает в JsonOutputAccessor->BufferView значение Builder.AddBufferView(Rotations)
320           Записывает в JsonOutputAccessor->ComponentType значение EGLTFJsonComponentType::Float
321           Записывает в JsonOutputAccessor->Count значение Rotations.Num()
322           Записывает в JsonOutputAccessor->Type значение EGLTFJsonAccessorType::Vec4
324           Объявляет — FGLTFJsonAnimationSampler* JsonSampler = JsonAnimation->Samplers.Add();
325           Записывает в JsonSampler->Input значение JsonInputAccessor
326           Записывает в JsonSampler->Output значение JsonOutputAccessor
327           Записывает в JsonSampler->Interpolation значение EGLTFJsonInterpolation::Linear
329           Объявляет — FGLTFJsonAnimationChannel JsonChannel;
330           Записывает в JsonChannel.Sampler значение JsonSampler
331           Записывает в JsonChannel.Target.Path значение EGLTFJsonTargetPath::Rotation
332           Записывает в JsonChannel.Target.Node значение Node
333           Вызывает JsonAnimation->Channels.Add(JsonChannel)
336         Если (EnumHasAnyFlags(ChannelMask, EMovieSceneTransformChannel::Scale))
338           Объявляет — constexpr int32 IndexX = 6;
339           Объявляет — constexpr int32 IndexY = 7;
340           Объявляет — constexpr int32 IndexZ = 8;
342           Объявляет — const bool MaskX = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::ScaleX) && Channels.IsValidIndex(IndexX);
343           Объявляет — const bool MaskY = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::ScaleY) && Channels.IsValidIndex(IndexY);
344           Объявляет — const bool MaskZ = EnumHasAllFlags(ChannelMask, EMovieSceneTransformChannel::ScaleZ) && Channels.IsValidIndex(IndexZ);
346           Объявляет — TArray<FGLTFVector3> Scales;
347           Вызывает Scales.AddUninitialized(FrameCount)
349           Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
351             Объявляет — const FFrameTime& FrameTime = FrameTimes[Frame];
353             Объявляет — FVector3f Scale = DefaultScale;
354             Если (MaskX)
354               Вызывает Channels[IndexX]->Evaluate(FrameTime, Scale.X)
355             Если (MaskY)
355               Вызывает Channels[IndexY]->Evaluate(FrameTime, Scale.Y)
356             Если (MaskZ)
356               Вызывает Channels[IndexZ]->Evaluate(FrameTime, Scale.Z)
358             Записывает в Scales[Frame] значение FGLTFCoreUtilities::ConvertScale(Scale)
361           Объявляет — FGLTFJsonAccessor* JsonOutputAccessor = Builder.AddAccessor();
362           Записывает в JsonOutputAccessor->BufferView значение Builder.AddBufferView(Scales)
363           Записывает в JsonOutputAccessor->ComponentType значение EGLTFJsonComponentType::Float
364           Записывает в JsonOutputAccessor->Count значение Scales.Num()
365           Записывает в JsonOutputAccessor->Type значение EGLTFJsonAccessorType::Vec3
367           Объявляет — FGLTFJsonAnimationSampler* JsonSampler = JsonAnimation->Samplers.Add();
368           Записывает в JsonSampler->Input значение JsonInputAccessor
369           Записывает в JsonSampler->Output значение JsonOutputAccessor
370           Записывает в JsonSampler->Interpolation значение EGLTFJsonInterpolation::Linear
372           Объявляет — FGLTFJsonAnimationChannel JsonChannel;
373           Записывает в JsonChannel.Sampler значение JsonSampler
374           Записывает в JsonChannel.Target.Path значение EGLTFJsonTargetPath::Scale
375           Записывает в JsonChannel.Target.Node значение Node
376           Вызывает JsonAnimation->Channels.Add(JsonChannel)
383 Вызывает World->DestroyActor(LevelSequenceActor)
```

<a id="sym-197395"></a>

## FGLTFDelayedAnimSequenceTask::FGLTFDelayedAnimSequenceTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.h, строка 14 · function

```
FGLTFDelayedAnimSequenceTask::FGLTFDelayedAnimSequenceTask(FGLTFConvertBuilder & Builder,FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,const UAnimSequence * AnimSequence,FGLTFJsonAnimation * JsonAnimation)
```

AST · строки 14–22

```
15 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Animation) , Builder(Builder) , RootNode(RootNode) , SkeletalMesh(SkeletalMesh) , AnimSequence(AnimSequence) , JsonAnimation(JsonAnimation)
21 Пустое тело функции.
```

<a id="sym-197396"></a>

## FGLTFDelayedAnimSequenceTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.h, строка 24 · function

```
FString FGLTFDelayedAnimSequenceTask::GetName()
```

Возвращает результат AnimSequence->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает AnimSequence->GetName()
```

<a id="sym-197397"></a>

## FGLTFDelayedAnimSequenceTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.h, строка 29 · prototype

```
void FGLTFDelayedAnimSequenceTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197393)

<a id="sym-197398"></a>

## FGLTFDelayedLevelSequenceTask::FGLTFDelayedLevelSequenceTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.h, строка 44 · function

```
FGLTFDelayedLevelSequenceTask::FGLTFDelayedLevelSequenceTask(FGLTFConvertBuilder & Builder,const ULevel * Level,const ULevelSequence * LevelSequence,FGLTFJsonAnimation * JsonAnimation)
```

AST · строки 44–51

```
45 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Animation) , Builder(Builder) , Level(Level) , LevelSequence(LevelSequence) , JsonAnimation(JsonAnimation)
50 Пустое тело функции.
```

<a id="sym-197399"></a>

## FGLTFDelayedLevelSequenceTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.h, строка 53 · function

```
FString FGLTFDelayedLevelSequenceTask::GetName()
```

Возвращает результат LevelSequence->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LevelSequence->GetName()
```

<a id="sym-197400"></a>

## FGLTFDelayedLevelSequenceTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedAnimationTasks.h, строка 58 · prototype

```
void FGLTFDelayedLevelSequenceTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197394)

<a id="sym-197401"></a>

## FGLTFDelayedMaterialTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 52 · function

```
void FGLTFDelayedMaterialTask::Process()
```

AST · строки 52–314

```
54 Объявляет — const UMaterial* BaseMaterial = Material->GetMaterial();
55 Если (!BaseMaterial)
57   Вызывает Builder.LogWarning(FString::Printf( TEXT("Material %s does not have a base material. Aborting."), *Material->GetName()))
60   Завершает вызов без значения
63 Если (BaseMaterial->MaterialDomain != MD_Surface)
65   Вызывает Builder.LogWarning(FString::Printf( TEXT("Non-surface materials not supported, Material %s will be treated as surface."), *Material->GetName()))
72 Если (!Material->GetMaterialResource(GMaxRHIShaderPlatform))
74   Вызывает Builder.LogWarning(FString::Printf( TEXT("Cannot bake material %s because it has no valid resource."), *Material->GetName()))
77   Завершает вызов без значения
80 Записывает в JsonMaterial->Name значение GetMaterialName()
81 Записывает в JsonMaterial->DoubleSided значение Material->IsTwoSided()
82 Вызывает ConvertAlphaMode(JsonMaterial->AlphaMode)
84 Объявляет — FString WarningMessages;
85 Объявляет — EMaterialShadingModel UEShadingModel = FGLTFMaterialUtilities::GetShadingModel(Material, WarningMessages);
86 Если (!WarningMessages.IsEmpty())
88   Вызывает Builder.LogWarning(WarningMessages)
91 Если (HandleGLTFImported(UEShadingModel))
93   Завершает вызов без значения
96 Записывает в JsonMaterial->AlphaCutoff значение Material->GetOpacityMaskClipValue()
98 Вызывает ConvertShadingModel(UEShadingModel, JsonMaterial->ShadingModel)
99 Вызывает ApplyExportOptionsToShadingModel(JsonMaterial->ShadingModel, UEShadingModel)
101 Если (!ensure((JsonMaterial->ShadingModel != EGLTFJsonShadingModel::None) && ((int)JsonMaterial->ShadingModel < (int)EGLTFJsonShadingModel::NumShadingModels)))
103   Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s material. ShadingModel is unexpected."), *Material->GetName()))
104   Завершает вызов без значения
107 Если (FGLTFProxyMaterialUtilities::IsProxyMaterial(BaseMaterial))
109   Вызывает GetProxyParameters(*JsonMaterial)
110   Завершает вызов без значения
113 Ветка препроцессора — #if WITH_EDITOR
115   Если (JsonMaterial->ShadingModel == EGLTFJsonShadingModel::Transmission)
117     Объявляет — const FMaterialPropertyEx BaseColorProperty = MP_BaseColor;
118     Объявляет — const FMaterialPropertyEx OpacityProperty = MP_Opacity;
120     Вызывает TryGetTransmissionBaseColorAndOpacity(*JsonMaterial, BaseColorProperty, OpacityProperty)
122   Иначе
124     Объявляет — const FMaterialPropertyEx BaseColorProperty = JsonMaterial->ShadingModel == EGLTFJsonShadingModel::Unlit ? MP_EmissiveColor : MP_BaseColor;
125     Объявляет — const FMaterialPropertyEx OpacityProperty = JsonMaterial->AlphaMode == EGLTFJsonAlphaMode::Mask ? MP_OpacityMask : MP_Opacity;
128     Если (JsonMaterial->AlphaMode == EGLTFJsonAlphaMode::Opaque)
130       Если (!TryGetConstantColor(JsonMaterial->PBRMetallicRoughness.BaseColorFactor, BaseColorProperty))
132         Если (!TryGetSourceTexture(JsonMaterial->PBRMetallicRoughness.BaseColorTexture, BaseColorProperty, DefaultColorInputMasks))
134           Если (!TryGetBakedMaterialProperty(JsonMaterial->PBRMetallicRoughness.BaseColorTexture, JsonMaterial->PBRMetallicRoughness.BaseColorFactor, BaseColorProperty, TEXT("BaseColor")))
136             Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *BaseColorProperty.ToString(), *Material->GetName()))
141       Записывает в JsonMaterial->PBRMetallicRoughness.BaseColorFactor.A значение 1.0f
143     Иначе
145       Если (!TryGetBaseColorAndOpacity(JsonMaterial->PBRMetallicRoughness, BaseColorProperty, OpacityProperty))
147         Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s and %s for material %s"), *BaseColorProperty.ToString(), *OpacityProperty.ToString(), *Material->GetName()))
152   Если (JsonMaterial->ShadingModel != EGLTFJsonShadingModel::Unlit)
154     Объявляет — const FMaterialPropertyEx MetallicProperty = MP_Metallic;
155     Объявляет — const FMaterialPropertyEx RoughnessProperty = MP_Roughness;
157     Если (!TryGetMetallicAndRoughness(JsonMaterial->PBRMetallicRoughness, MetallicProperty, RoughnessProperty))
159       Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s and %s for material %s"), *MetallicProperty.ToString(), *RoughnessProperty.ToString(), *Material->GetName()))
162     Объявляет — const FMaterialPropertyEx EmissiveProperty = MP_EmissiveColor;
163     Если (!TryGetEmissive(*JsonMaterial, EmissiveProperty))
165       Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *EmissiveProperty.ToString(), *Material->GetName()))
168     Объявляет — const FMaterialPropertyEx NormalProperty = JsonMaterial->ShadingModel == EGLTFJsonShadingModel::ClearCoat ? FMaterialPropertyEx::ClearCoatBottomNormal : FMaterialPropertyEx(MP_Normal);
169     Если (IsPropertyNonDefault(NormalProperty))
171       Если (!TryGetSourceTexture(JsonMaterial->NormalTexture, NormalProperty, DefaultColorInputMasks))
173         Если (!TryGetBakedMaterialProperty(JsonMaterial->NormalTexture, NormalProperty, TEXT("Normal")))
175           Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *NormalProperty.ToString(), *Material->GetName()))
180     Объявляет — const FMaterialPropertyEx AmbientOcclusionProperty = MP_AmbientOcclusion;
181     Если (IsPropertyNonDefault(AmbientOcclusionProperty))
183       Если (!TryGetSourceTexture(JsonMaterial->OcclusionTexture, AmbientOcclusionProperty, OcclusionInputMasks))
185         Если (!TryGetBakedMaterialProperty(JsonMaterial->OcclusionTexture, AmbientOcclusionProperty, TEXT("Occlusion")))
187           Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *AmbientOcclusionProperty.ToString(), *Material->GetName()))
192     Объявляет — const FMaterialPropertyEx SpecularProperty = MP_Specular;
193     Если (IsPropertyNonDefault(SpecularProperty))
195       Если (!TryGetSpecular(*JsonMaterial, SpecularProperty))
197         Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *SpecularProperty.ToString(), *Material->GetName()))
201     Если (JsonMaterial->AlphaMode == EGLTFJsonAlphaMode::Blend)
203       Объявляет — bool bRefractionSet = false;
204       Если (BaseMaterial->RefractionMethod == ERefractionMode::RM_IndexOfRefraction)
206         Объявляет — const FMaterialPropertyEx RefractionProperty = MP_Refraction;
207         Если (IsPropertyNonDefault(RefractionProperty))
209           Если (!TryGetRefraction(*JsonMaterial, RefractionProperty))
211             Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *RefractionProperty.ToString(), *Material->GetName()))
213           Иначе
215             Записывает в bRefractionSet значение true
219       Если (!bRefractionSet)
222         Записывает в JsonMaterial->IOR.Value значение 1.0f
226     Если (JsonMaterial->ShadingModel == EGLTFJsonShadingModel::ClearCoat)
228       Объявляет — const FMaterialPropertyEx ClearCoatProperty = MP_CustomData0;
229       Объявляет — const FMaterialPropertyEx ClearCoatRoughnessProperty = MP_CustomData1;
231       Если (!TryGetClearCoatRoughness(JsonMaterial->ClearCoat, ClearCoatProperty, ClearCoatRoughnessProperty))
233         Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s and %s for material %s"), *ClearCoatProperty.ToString(), *ClearCoatRoughnessProperty.ToString(), *Material->GetName()))
236       Объявляет — const FMaterialPropertyEx ClearCoatNormalProperty = MP_Normal;
237       Если (IsPropertyNonDefault(ClearCoatNormalProperty))
239         Если (!TryGetSourceTexture(JsonMaterial->ClearCoat.ClearCoatNormalTexture, ClearCoatNormalProperty, DefaultColorInputMasks))
241           Если (!TryGetBakedMaterialProperty(JsonMaterial->ClearCoat.ClearCoatNormalTexture, ClearCoatNormalProperty, TEXT("ClearCoatNormal")))
243             Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *ClearCoatNormalProperty.ToString(), *Material->GetName()))
248     Иначе
248       Если (JsonMaterial->ShadingModel == EGLTFJsonShadingModel::Sheen)
250         Объявляет — const FMaterialPropertyEx FuzzColorProperty = MP_SubsurfaceColor;
251         Объявляет — const FMaterialPropertyEx ClothProperty = MP_CustomData0;
254         Если (!TryGetFuzzColorAndCloth(*JsonMaterial, FuzzColorProperty, ClothProperty))
256           Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s and %s for material %s"), *FuzzColorProperty.ToString(), *ClothProperty.ToString(), *Material->GetName()))
260     Если (JsonMaterial->ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness)
262       Объявляет — const FMaterialPropertyEx AnisotropyProperty = MP_Anisotropy;
263       Если (IsPropertyNonDefault(AnisotropyProperty))
265         Если (!TryGetSourceTexture(JsonMaterial->Anisotropy.AnisotropyTexture, AnisotropyProperty, DefaultColorInputMasks))
267           Если (!TryGetBakedMaterialProperty(JsonMaterial->Anisotropy.AnisotropyTexture, JsonMaterial->Anisotropy.AnisotropyStrength, 1.0f, AnisotropyProperty, [](FColor& Color, const uint8& ChannelValueToMove) { Color.B = ChannelValueToMove; Color.R = 255; Color.G = 255; Color.A = 255; } ))
278             Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to export %s for material %s"), *AnisotropyProperty.ToString(), *Material->GetName()))
287   Если (MeshData != nullptr && MeshDataBakedProperties.Num() > 0)
289     Объявляет — const FGLTFMeshData* ParentMeshData = MeshData->GetParent();
291     Объявляет — const float UVOverlapThreshold = 1.0f / 100.0f;
292     Объявляет — const float UVOverlap = UVOverlapChecker.GetOrAdd(&ParentMeshData->Description, SectionIndices, MeshData->BakeUsingTexCoord);
294     Если (UVOverlap > UVOverlapThreshold)
296       Объявляет — FString SectionString = TEXT("mesh section");
297       Обновляет SectionString операцией += с SectionIndices.Num() > 1 ? TEXT("s ") : TEXT(" ")
298       Обновляет SectionString операцией += с FString::JoinBy(SectionIndices, TEXT(", "), FString::FromInt)
300       Вызывает Builder.LogWarning(FString::Printf( TEXT("Material %s is baked using mesh data from %s but the lightmap UV (channel %d) are overlapping by %.2f%% (in %s) and may produce incorrect results"), *Material->GetName(), *ParentMeshData->Name, MeshData->BakeUsingTexCoord, UVOverlap * 100, *SectionString))
309   Ветка препроцессора — #else
310     Вызывает Builder.LogError(FString::Printf( TEXT("Can't properly export material %s in a runtime environment without a glTF proxy. In the Unreal Editor's Content Browser, please right-click on the material, then select Create glTF Proxy Material"), *Material->GetName()))
```

<a id="sym-197402"></a>

## FGLTFDelayedMaterialTask::Process::__anon2447353a0202

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 269 · function

```
FGLTFDelayedMaterialTask::Process::__anon2447353a0202(FColor& Color, const uint8& ChannelValueToMove)
```

Лямбда AST · строки 269–275

```
268 Захват лямбды — []
270 Записывает в Color.B значение ChannelValueToMove
272 Записывает в Color.R значение 255
273 Записывает в Color.G значение 255
274 Записывает в Color.A значение 255
```

<a id="sym-197403"></a>

## FGLTFDelayedMaterialTask::GetMaterialName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 316 · function

```
FString FGLTFDelayedMaterialTask::GetMaterialName() const
```

AST · строки 316–326

```
318 Объявляет — FString MaterialName = Material->GetName();
320 Если (MeshData != nullptr)
322   Обновляет MaterialName операцией += с TEXT("_") + MeshData->Name
325 Возвращает MaterialName
```

<a id="sym-197404"></a>

## FGLTFDelayedMaterialTask::GetBakedTextureName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 328 · function

```
FString FGLTFDelayedMaterialTask::GetBakedTextureName(const FString & PropertyName) const
```

AST · строки 328–331

```
330 Возвращает GetMaterialName() + TEXT("_") + PropertyName
```

<a id="sym-197405"></a>

## FGLTFDelayedMaterialTask::GetProxyParameters

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 333 · function

```
void FGLTFDelayedMaterialTask::GetProxyParameters(FGLTFJsonMaterial & OutMaterial) const
```

AST · строки 333–409

```
335 Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::BaseColor, OutMaterial.PBRMetallicRoughness.BaseColorTexture)
336 Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::BaseColorFactor, OutMaterial.PBRMetallicRoughness.BaseColorFactor)
338 Если (OutMaterial.ShadingModel != EGLTFJsonShadingModel::Unlit)
340   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::Emissive, OutMaterial.EmissiveTexture)
341   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::EmissiveFactor, OutMaterial.EmissiveFactor)
342   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::EmissiveStrength, OutMaterial.EmissiveStrength)
344   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::MetallicRoughness, OutMaterial.PBRMetallicRoughness.MetallicRoughnessTexture)
345   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::MetallicFactor, OutMaterial.PBRMetallicRoughness.MetallicFactor)
346   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::RoughnessFactor, OutMaterial.PBRMetallicRoughness.RoughnessFactor)
348   Если (HasProxyParameter(FGLTFProxyMaterialInfo::Normal.Texture))
350     Если (OutMaterial.ShadingModel == EGLTFJsonShadingModel::ClearCoat && !FGLTFMaterialUtilities::IsClearCoatBottomNormalEnabled())
352       Вызывает Builder.LogWarning(FString::Printf( TEXT("Proxy material %s won't be exported with (bottom) normal because ClearCoatEnableSecondNormal in project rendering settings is disabled"), *Material->GetName()))
356     Иначе
358       Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::Normal, OutMaterial.NormalTexture)
359       Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::NormalScale, OutMaterial.NormalTexture.Scale)
363   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::Occlusion, OutMaterial.OcclusionTexture)
364   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::OcclusionStrength, OutMaterial.OcclusionTexture.Strength)
366   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::SpecularFactor, OutMaterial.Specular.Factor)
367   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::SpecularTexture, OutMaterial.Specular.Texture)
369   Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IOR, OutMaterial.IOR.Value)
371   Если (OutMaterial.ShadingModel == EGLTFJsonShadingModel::ClearCoat)
373     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::ClearCoat, OutMaterial.ClearCoat.ClearCoatTexture)
374     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::ClearCoatFactor, OutMaterial.ClearCoat.ClearCoatFactor)
376     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::ClearCoatRoughness, OutMaterial.ClearCoat.ClearCoatRoughnessTexture)
377     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::ClearCoatRoughnessFactor, OutMaterial.ClearCoat.ClearCoatRoughnessFactor)
379     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::ClearCoatNormal, OutMaterial.ClearCoat.ClearCoatNormalTexture)
380     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::ClearCoatNormalScale, OutMaterial.ClearCoat.ClearCoatNormalTexture.Scale)
382   Иначе
382     Если (OutMaterial.ShadingModel == EGLTFJsonShadingModel::Sheen)
384       Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::SheenColorFactor, OutMaterial.Sheen.ColorFactor)
385       Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::SheenColorTexture , OutMaterial.Sheen.ColorTexture)
386       Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::SheenRoughnessFactor, OutMaterial.Sheen.RoughnessFactor)
387       Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::SheenRoughnessTexture, OutMaterial.Sheen.RoughnessTexture)
389     Иначе
389       Если (OutMaterial.ShadingModel == EGLTFJsonShadingModel::Transmission)
391         Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::TransmissionFactor, OutMaterial.Transmission.Factor)
392         Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::TransmissionTexture, OutMaterial.Transmission.Texture)
395   Если (OutMaterial.ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness)
397     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IridescenceFactor, OutMaterial.Iridescence.IridescenceFactor)
398     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IridescenceTexture, OutMaterial.Iridescence.IridescenceTexture)
399     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IridescenceIOR, OutMaterial.Iridescence.IridescenceIOR)
400     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IridescenceThicknessMinimum, OutMaterial.Iridescence.IridescenceThicknessMinimum)
401     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IridescenceThicknessMaximum, OutMaterial.Iridescence.IridescenceThicknessMaximum)
402     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::IridescenceThicknessTexture, OutMaterial.Iridescence.IridescenceThicknessTexture)
404     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::AnisotropyStrength, OutMaterial.Anisotropy.AnisotropyStrength)
405     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::AnisotropyRotation, OutMaterial.Anisotropy.AnisotropyRotation)
406     Вызывает GetProxyParameter(FGLTFProxyMaterialInfo::AnisotropyTexture, OutMaterial.Anisotropy.AnisotropyTexture)
```

<a id="sym-197406"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 411 · function

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const TGLTFProxyMaterialParameterInfo<float> & ParameterInfo,float & OutValue) const
```

Передаёт управление ParameterInfo.Get с аргументами Material, OutValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает ParameterInfo.Get(Material, OutValue, true)
```

<a id="sym-197407"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 416 · function

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,FGLTFJsonColor3 & OutValue) const
```

AST · строки 416–423

```
418 Объявляет — FLinearColor Value;
419 Если (ParameterInfo.Get(Material, Value, true))
421   Записывает в OutValue значение FGLTFCoreUtilities::ConvertColor3(Value)
```

<a id="sym-197408"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 425 · function

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,FGLTFJsonColor4 & OutValue) const
```

AST · строки 425–432

```
427 Объявляет — FLinearColor Value;
428 Если (ParameterInfo.Get(Material, Value, true))
430   Записывает в OutValue значение FGLTFCoreUtilities::ConvertColor(Value)
```

<a id="sym-197409"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 434 · function

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo,FGLTFJsonTextureInfo & OutValue) const
```

AST · строки 434–490

```
436 Объявляет — UTexture* Texture;
437 Если (!ParameterInfo.Texture.Get(Material, Texture, true) || Texture == nullptr)
439   Завершает вызов без значения
442 Объявляет — TextureAddress TextureAddressX = TextureAddress::TA_Wrap;
443 Объявляет — TextureAddress TextureAddressY = TextureAddress::TA_Wrap;
445 Объявляет — FLinearColor TilingMethod;
446 Если (ParameterInfo.TilingMethod.Get(Material, TilingMethod, true))
448   Записывает в TextureAddressX значение FGLTFMaterialUtilities::ToTextureAddress(TilingMethod.R)
449   Записывает в TextureAddressY значение FGLTFMaterialUtilities::ToTextureAddress(TilingMethod.G)
452 Объявляет — const bool bSRGB = ParameterInfo == FGLTFProxyMaterialInfo::BaseColor || ParameterInfo == FGLTFProxyMaterialInfo::Emissive;
453 Записывает в OutValue.Index значение Builder.AddUniqueTexture(Texture, bSRGB, TextureAddressX, TextureAddressY)
455 Объявляет — float UVIndex;
456 Если (ParameterInfo.UVIndex.Get(Material, UVIndex, true))
458   Записывает в OutValue.TexCoord значение FMath::RoundToInt(UVIndex)
461 Объявляет — FLinearColor UVOffset;
462 Если (ParameterInfo.UVOffset.Get(Material, UVOffset, true))
464   Записывает в OutValue.Transform.Offset.X значение UVOffset.R
465   Записывает в OutValue.Transform.Offset.Y значение UVOffset.G
468 Объявляет — FLinearColor UVScale;
469 Если (ParameterInfo.UVScale.Get(Material, UVScale, true))
471   Записывает в OutValue.Transform.Scale.X значение UVScale.R
472   Записывает в OutValue.Transform.Scale.Y значение UVScale.G
475 Объявляет — float UVRotation;
476 Если (ParameterInfo.UVRotation.Get(Material, UVRotation, true))
478   Записывает в OutValue.Transform.Rotation значение UVRotation
481 Если (!Builder.ExportOptions->bExportTextureTransforms && !OutValue.Transform.IsExactlyDefault())
483   Вызывает Builder.LogWarning(FString::Printf( TEXT("Texture coordinates [%d] in %s for material %s are transformed, but texture transform is disabled by export options"), OutValue.TexCoord, *ParameterInfo.Texture.ToString(), *Material->GetName()))
488   Записывает в OutValue.Transform значение {}
```

<a id="sym-197410"></a>

## FGLTFDelayedMaterialTask::ConvertShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 492 · function

```
void FGLTFDelayedMaterialTask::ConvertShadingModel(EMaterialShadingModel & UEShadingModel,EGLTFJsonShadingModel & OutGLTFShadingModel) const
```

AST · строки 492–502

```
494 Объявляет — const EBlendMode BlendMode = Material->GetBlendMode();
495 Если (UEShadingModel == MSM_ClearCoat && BlendMode != BLEND_Opaque && BlendMode != BLEND_Masked)
498   Записывает в UEShadingModel значение MSM_DefaultLit
501 Записывает в OutGLTFShadingModel значение FGLTFCoreUtilities::ConvertShadingModel(UEShadingModel)
```

<a id="sym-197411"></a>

## FGLTFDelayedMaterialTask::ApplyExportOptionsToShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 504 · function

```
void FGLTFDelayedMaterialTask::ApplyExportOptionsToShadingModel(EGLTFJsonShadingModel & ShadingModel,const EMaterialShadingModel & UEMaterialShadingModel) const
```

AST · строки 504–588

```
506 Выбор ветви — switch (ShadingModel)
508   Ветка EGLTFJsonShadingModel::Default
509     Выходит из ближайшего цикла или switch — break;
511   Ветка EGLTFJsonShadingModel::Unlit
512     Если (!Builder.ExportOptions->bExportUnlitMaterials)
514       Вызывает Builder.LogWarning(FString::Printf( TEXT("Shading model (%s) in material %s disabled by export options, will export as %s"), *FGLTFNameUtilities::GetName(UEMaterialShadingModel), *Material->GetName(), *FGLTFNameUtilities::GetName(MSM_DefaultLit)))
520       Записывает в ShadingModel значение EGLTFJsonShadingModel::Default
522     Выходит из ближайшего цикла или switch — break;
524   Ветка EGLTFJsonShadingModel::ClearCoat
525     Если (!Builder.ExportOptions->bExportClearCoatMaterials)
527       Вызывает Builder.LogWarning(FString::Printf( TEXT("Shading model (%s) in material %s disabled by export options, will export as %s"), *FGLTFNameUtilities::GetName(UEMaterialShadingModel), *Material->GetName(), *FGLTFNameUtilities::GetName(MSM_DefaultLit)))
533       Записывает в ShadingModel значение EGLTFJsonShadingModel::Default
535     Выходит из ближайшего цикла или switch — break;
537   Ветка EGLTFJsonShadingModel::Sheen
538     Если (ShadingModel == EGLTFJsonShadingModel::Sheen && !Builder.ExportOptions->bExportClothMaterials)
540       Вызывает Builder.LogWarning(FString::Printf( TEXT("Shading model (%s) in material %s disabled by export options, will export as %s"), *FGLTFNameUtilities::GetName(UEMaterialShadingModel), *Material->GetName(), *FGLTFNameUtilities::GetName(MSM_DefaultLit)))
546       Записывает в ShadingModel значение EGLTFJsonShadingModel::Default
548     Выходит из ближайшего цикла или switch — break;
550   Ветка EGLTFJsonShadingModel::Transmission
551     Если (!Builder.ExportOptions->bExportThinTranslucentMaterials)
553       Вызывает Builder.LogWarning(FString::Printf( TEXT("Shading model (%s) in material %s disabled by export options, will export as %s"), *FGLTFNameUtilities::GetName(UEMaterialShadingModel), *Material->GetName(), *FGLTFNameUtilities::GetName(MSM_DefaultLit)))
559       Записывает в ShadingModel значение EGLTFJsonShadingModel::Default
561     Выходит из ближайшего цикла или switch — break;
563   Ветка EGLTFJsonShadingModel::SpecularGlossiness
564     Если (!Builder.ExportOptions->bExportSpecularGlossinessMaterials)
566       Вызывает Builder.LogWarning(FString::Printf( TEXT("Shading model (%s) in material %s disabled by export options, will export as %s"), *FGLTFNameUtilities::GetName(UEMaterialShadingModel), *Material->GetName(), *FGLTFNameUtilities::GetName(MSM_DefaultLit)))
572       Записывает в ShadingModel значение EGLTFJsonShadingModel::Default
574     Выходит из ближайшего цикла или switch — break;
576   Ветка default
578     Вызывает Builder.LogWarning(FString::Printf( TEXT("Unsupported shading model (%s) in material %s, will export as %s"), *FGLTFNameUtilities::GetName(UEMaterialShadingModel), *Material->GetName(), *FGLTFNameUtilities::GetName(MSM_DefaultLit)))
584     Записывает в ShadingModel значение EGLTFJsonShadingModel::Default
586     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-197412"></a>

## FGLTFDelayedMaterialTask::ConvertAlphaMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 590 · function

```
void FGLTFDelayedMaterialTask::ConvertAlphaMode(EGLTFJsonAlphaMode & OutAlphaMode) const
```

AST · строки 590–606

```
592 Объявляет — const EBlendMode BlendMode = Material->GetBlendMode();
594 Записывает в OutAlphaMode значение FGLTFCoreUtilities::ConvertAlphaMode(BlendMode)
595 Если (OutAlphaMode == EGLTFJsonAlphaMode::None)
597   Записывает в OutAlphaMode значение EGLTFJsonAlphaMode::Blend
599   Вызывает Builder.LogWarning(FString::Printf( TEXT("Unsupported blend mode (%s) in material %s, will export as %s"), *FGLTFNameUtilities::GetName(BlendMode), *Material->GetName(), *FGLTFNameUtilities::GetName(BLEND_Translucent)))
604   Завершает вызов без значения
```

<a id="sym-197413"></a>

## FGLTFDelayedMaterialTask::TryGetBaseColorAndOpacity

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 610 · function

```
bool FGLTFDelayedMaterialTask::TryGetBaseColorAndOpacity(FGLTFJsonPBRMetallicRoughness & OutPBRParams,const FMaterialPropertyEx & BaseColorProperty,const FMaterialPropertyEx & OpacityProperty)
```

AST · строки 610–729

```
612 Объявляет — const bool bIsBaseColorConstant = TryGetConstantColor(OutPBRParams.BaseColorFactor, BaseColorProperty);
613 Объявляет — const bool bIsOpacityConstant = TryGetConstantScalar(OutPBRParams.BaseColorFactor.A, OpacityProperty);
615 Если (bIsBaseColorConstant && bIsOpacityConstant)
617   Возвращает true
623 Записывает в OutPBRParams.BaseColorFactor значение { 1.0f, 1.0f, 1.0f, 1.0f }
625 Объявляет — const UTexture2D* BaseColorTexture;
626 Объявляет — const UTexture2D* OpacityTexture;
627 Объявляет — int32 BaseColorTexCoord;
628 Объявляет — int32 OpacityTexCoord;
629 Объявляет — FGLTFJsonTextureTransform BaseColorTransform;
630 Объявляет — FGLTFJsonTextureTransform OpacityTransform;
632 Объявляет — const bool bHasBaseColorSourceTexture = TryGetSourceTexture(BaseColorTexture, BaseColorTexCoord, BaseColorTransform, BaseColorProperty, BaseColorInputMasks);
633 Объявляет — const bool bHasOpacitySourceTexture = TryGetSourceTexture(OpacityTexture, OpacityTexCoord, OpacityTransform, OpacityProperty, OpacityInputMasks);
636 Если (bHasBaseColorSourceTexture && bHasOpacitySourceTexture && BaseColorTexture == OpacityTexture && BaseColorTexCoord == OpacityTexCoord && BaseColorTransform.IsExactlyEqual(OpacityTransform))
642   Записывает в OutPBRParams.BaseColorTexture.Index значение Builder.AddUniqueTexture(BaseColorTexture, true)
643   Записывает в OutPBRParams.BaseColorTexture.TexCoord значение BaseColorTexCoord
644   Записывает в OutPBRParams.BaseColorTexture.Transform значение BaseColorTransform
645   Возвращает true
648 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
650   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s and %s for material %s needs to bake, but material baking is disabled by export options"), *BaseColorProperty.ToString(), *OpacityProperty.ToString(), *Material->GetName()))
655   Возвращает false
658 Объявляет — const FIntPoint TextureSize = GetBakeSize(BaseColorProperty, OpacityProperty);
659 Объявляет — const TextureAddress TextureAddress = Builder.GetBakeTilingForMaterialProperty(Material, GetPropertyGroup(BaseColorProperty));
660 Объявляет — const TextureFilter TextureFilter = Builder.GetBakeFilterForMaterialProperty(Material, GetPropertyGroup(BaseColorProperty));
662 Объявляет — const FGLTFPropertyBakeOutput BaseColorBakeOutput = BakeMaterialProperty(BaseColorProperty, BaseColorTexCoord, BaseColorTransform, TextureSize, false);
663 Объявляет — const FGLTFPropertyBakeOutput OpacityBakeOutput = BakeMaterialProperty(OpacityProperty, OpacityTexCoord, OpacityTransform, TextureSize, false);
664 Объявляет — const float BaseColorScale = BaseColorProperty == MP_EmissiveColor ? BaseColorBakeOutput.EmissiveScale : 1;
667 Если (BaseColorBakeOutput.bIsConstant && OpacityBakeOutput.bIsConstant)
669   Объявляет — FLinearColor BaseColorFactor(BaseColorBakeOutput.ConstantValue * BaseColorScale);
670   Записывает в BaseColorFactor.A значение OpacityBakeOutput.ConstantValue.R
672   Записывает в OutPBRParams.BaseColorFactor значение FGLTFCoreUtilities::ConvertColor(BaseColorFactor)
673   Возвращает true
676 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
678   Возвращает true
681 Объявляет — int32 CombinedTexCoord;
682 Объявляет — FGLTFJsonTextureTransform CombinedTransform;
685 Если (BaseColorBakeOutput.bIsConstant || BaseColorTexCoord == OpacityTexCoord)
687   Записывает в CombinedTexCoord значение OpacityTexCoord
688   Записывает в CombinedTransform значение OpacityTransform
690 Иначе
690   Если (OpacityBakeOutput.bIsConstant)
692     Записывает в CombinedTexCoord значение BaseColorTexCoord
693     Записывает в CombinedTransform значение BaseColorTransform
695   Иначе
698     Возвращает false
701 Объявляет — TGLTFSharedArray<FColor> CombinedPixels;
702 Вызывает CombinePixels( *BaseColorBakeOutput.Pixels, *OpacityBakeOutput.Pixels, *CombinedPixels, [](const FColor& BaseColor, const FColor& Opacity) -> FColor { return FColor(BaseColor.R, BaseColor.G, BaseColor.B, Opacity.R); })
711 Объявляет — FGLTFJsonTexture* CombinedTexture = FGLTFMaterialUtilities::AddTexture( Builder, CombinedPixels, TextureSize, false, false, GetBakedTextureName(TEXT("BaseColor")), TextureAddress, TextureFilter);
721 Записывает в OutPBRParams.BaseColorTexture.Index значение CombinedTexture
722 Записывает в OutPBRParams.BaseColorTexture.TexCoord значение CombinedTexCoord
723 Записывает в OutPBRParams.BaseColorTexture.Transform значение CombinedTransform
726 Записывает в OutPBRParams.BaseColorFactor значение FGLTFCoreUtilities::ConvertColor(FLinearColor(BaseColorScale, BaseColorScale, BaseColorScale))
728 Возвращает true
```

<a id="sym-197414"></a>

## FGLTFDelayedMaterialTask::TryGetBaseColorAndOpacity::__anon2447353a0302

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 707 · function

```
FColor FGLTFDelayedMaterialTask::TryGetBaseColorAndOpacity::__anon2447353a0302(const FColor& BaseColor, const FColor& Opacity)
```

Лямбда AST · строки 707–709

```
706 Захват лямбды — []
708 Возвращает FColor(BaseColor.R, BaseColor.G, BaseColor.B, Opacity.R)
```

<a id="sym-197415"></a>

## FGLTFDelayedMaterialTask::TryGetMetallicAndRoughness

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 731 · function

```
bool FGLTFDelayedMaterialTask::TryGetMetallicAndRoughness(FGLTFJsonPBRMetallicRoughness & OutPBRParams,const FMaterialPropertyEx & MetallicProperty,const FMaterialPropertyEx & RoughnessProperty)
```

AST · строки 731–845

```
733 Объявляет — const bool bIsMetallicConstant = TryGetConstantScalar(OutPBRParams.MetallicFactor, MetallicProperty);
734 Объявляет — const bool bIsRoughnessConstant = TryGetConstantScalar(OutPBRParams.RoughnessFactor, RoughnessProperty);
736 Если (bIsMetallicConstant && bIsRoughnessConstant)
738   Возвращает true
744 Записывает в OutPBRParams.MetallicFactor значение 1.0f
745 Записывает в OutPBRParams.RoughnessFactor значение 1.0f
747 Объявляет — const UTexture2D* MetallicTexture;
748 Объявляет — const UTexture2D* RoughnessTexture;
749 Объявляет — int32 MetallicTexCoord;
750 Объявляет — int32 RoughnessTexCoord;
751 Объявляет — FGLTFJsonTextureTransform MetallicTransform;
752 Объявляет — FGLTFJsonTextureTransform RoughnessTransform;
754 Объявляет — const bool bHasMetallicSourceTexture = TryGetSourceTexture(MetallicTexture, MetallicTexCoord, MetallicTransform, MetallicProperty, MetallicInputMasks);
755 Объявляет — const bool bHasRoughnessSourceTexture = TryGetSourceTexture(RoughnessTexture, RoughnessTexCoord, RoughnessTransform, RoughnessProperty, RoughnessInputMasks);
758 Если (bHasMetallicSourceTexture && bHasRoughnessSourceTexture && MetallicTexture == RoughnessTexture && MetallicTexCoord == RoughnessTexCoord && MetallicTransform.IsExactlyEqual(RoughnessTransform))
764   Записывает в OutPBRParams.MetallicRoughnessTexture.Index значение Builder.AddUniqueTexture(MetallicTexture, false)
765   Записывает в OutPBRParams.MetallicRoughnessTexture.TexCoord значение MetallicTexCoord
766   Записывает в OutPBRParams.MetallicRoughnessTexture.Transform значение MetallicTransform
767   Возвращает true
770 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
772   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s and %s for material %s needs to bake, but material baking is disabled by export options"), *MetallicProperty.ToString(), *RoughnessProperty.ToString(), *Material->GetName()))
777   Возвращает false
780 Объявляет — const FIntPoint TextureSize = GetBakeSize(MetallicProperty, RoughnessProperty);
781 Объявляет — const TextureAddress TextureAddress = Builder.GetBakeTilingForMaterialProperty(Material, GetPropertyGroup(MetallicProperty));
782 Объявляет — const TextureFilter TextureFilter = Builder.GetBakeFilterForMaterialProperty(Material, GetPropertyGroup(MetallicProperty));
784 Объявляет — FGLTFPropertyBakeOutput MetallicBakeOutput = BakeMaterialProperty(MetallicProperty, MetallicTexCoord, MetallicTransform, TextureSize, false);
785 Объявляет — FGLTFPropertyBakeOutput RoughnessBakeOutput = BakeMaterialProperty(RoughnessProperty, RoughnessTexCoord, RoughnessTransform, TextureSize, false);
788 Если (MetallicBakeOutput.bIsConstant && RoughnessBakeOutput.bIsConstant)
790   Записывает в OutPBRParams.MetallicFactor значение MetallicBakeOutput.ConstantValue.R
791   Записывает в OutPBRParams.RoughnessFactor значение RoughnessBakeOutput.ConstantValue.R
792   Возвращает true
795 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
797   Возвращает true
800 Объявляет — int32 CombinedTexCoord;
801 Объявляет — FGLTFJsonTextureTransform CombinedTransform;
804 Если (MetallicBakeOutput.bIsConstant || MetallicTexCoord == RoughnessTexCoord)
806   Записывает в CombinedTexCoord значение RoughnessTexCoord
807   Записывает в CombinedTransform значение RoughnessTransform
809 Иначе
809   Если (RoughnessBakeOutput.bIsConstant)
811     Записывает в CombinedTexCoord значение MetallicTexCoord
812     Записывает в CombinedTransform значение MetallicTransform
814   Иначе
817     Возвращает false
820 Объявляет — TGLTFSharedArray<FColor> CombinedPixels;
821 Вызывает CombinePixels( *MetallicBakeOutput.Pixels, *RoughnessBakeOutput.Pixels, *CombinedPixels, [](const FColor& Metallic, const FColor& Roughness) -> FColor { return FColor(0, Roughness.R, Metallic.R); })
830 Объявляет — FGLTFJsonTexture* CombinedTexture = FGLTFMaterialUtilities::AddTexture( Builder, CombinedPixels, TextureSize, true, // NOTE: we can ignore alpha in everything but TryGetBaseColorAndOpacity and TryGetSpecular false, GetBakedTextureName(TEXT("MetallicRoughness")), TextureAddress, TextureFilter);
840 Записывает в OutPBRParams.MetallicRoughnessTexture.Index значение CombinedTexture
841 Записывает в OutPBRParams.MetallicRoughnessTexture.TexCoord значение CombinedTexCoord
842 Записывает в OutPBRParams.MetallicRoughnessTexture.Transform значение CombinedTransform
844 Возвращает true
```

<a id="sym-197416"></a>

## FGLTFDelayedMaterialTask::TryGetMetallicAndRoughness::__anon2447353a0402

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 826 · function

```
FColor FGLTFDelayedMaterialTask::TryGetMetallicAndRoughness::__anon2447353a0402(const FColor& Metallic, const FColor& Roughness)
```

Лямбда AST · строки 826–828

```
825 Захват лямбды — []
827 Возвращает FColor(0, Roughness.R, Metallic.R)
```

<a id="sym-197417"></a>

## FGLTFDelayedMaterialTask::TryGetClearCoatRoughness

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 847 · function

```
bool FGLTFDelayedMaterialTask::TryGetClearCoatRoughness(FGLTFJsonClearCoatExtension & OutExtParams,const FMaterialPropertyEx & IntensityProperty,const FMaterialPropertyEx & RoughnessProperty)
```

AST · строки 847–967

```
849 Объявляет — const bool bIsIntensityConstant = TryGetConstantScalar(OutExtParams.ClearCoatFactor, IntensityProperty);
850 Объявляет — const bool bIsRoughnessConstant = TryGetConstantScalar(OutExtParams.ClearCoatRoughnessFactor, RoughnessProperty);
852 Если (bIsIntensityConstant && bIsRoughnessConstant)
854   Возвращает true
860 Записывает в OutExtParams.ClearCoatFactor значение 1.0f
861 Записывает в OutExtParams.ClearCoatRoughnessFactor значение 1.0f
863 Объявляет — const UTexture2D* IntensityTexture;
864 Объявляет — const UTexture2D* RoughnessTexture;
865 Объявляет — int32 IntensityTexCoord;
866 Объявляет — int32 RoughnessTexCoord;
867 Объявляет — FGLTFJsonTextureTransform IntensityTransform;
868 Объявляет — FGLTFJsonTextureTransform RoughnessTransform;
870 Объявляет — const bool bHasIntensitySourceTexture = TryGetSourceTexture(IntensityTexture, IntensityTexCoord, IntensityTransform, IntensityProperty, ClearCoatInputMasks);
871 Объявляет — const bool bHasRoughnessSourceTexture = TryGetSourceTexture(RoughnessTexture, RoughnessTexCoord, RoughnessTransform, RoughnessProperty, ClearCoatRoughnessInputMasks);
874 Если (bHasIntensitySourceTexture && bHasRoughnessSourceTexture && IntensityTexture == RoughnessTexture && IntensityTexCoord == RoughnessTexCoord && IntensityTransform.IsExactlyEqual(RoughnessTransform))
880   Объявляет — FGLTFJsonTexture* Texture = Builder.AddUniqueTexture(IntensityTexture, false);
881   Записывает в OutExtParams.ClearCoatTexture.Index значение Texture
882   Записывает в OutExtParams.ClearCoatTexture.TexCoord значение IntensityTexCoord
883   Записывает в OutExtParams.ClearCoatRoughnessTexture.Index значение Texture
884   Записывает в OutExtParams.ClearCoatRoughnessTexture.TexCoord значение IntensityTexCoord
885   Записывает в OutExtParams.ClearCoatRoughnessTexture.Transform значение IntensityTransform
886   Возвращает true
889 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
891   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s and %s for material %s needs to bake, but material baking is disabled by export options"), *IntensityProperty.ToString(), *RoughnessProperty.ToString(), *Material->GetName()))
896   Возвращает false
899 Объявляет — const FIntPoint TextureSize = GetBakeSize(IntensityProperty, RoughnessProperty);
900 Объявляет — const TextureAddress TextureAddress = Builder.GetBakeTilingForMaterialProperty(Material,GetPropertyGroup(IntensityProperty));
901 Объявляет — const TextureFilter TextureFilter = Builder.GetBakeFilterForMaterialProperty(Material, GetPropertyGroup(IntensityProperty));
903 Объявляет — const FGLTFPropertyBakeOutput IntensityBakeOutput = BakeMaterialProperty(IntensityProperty, IntensityTexCoord, IntensityTransform, TextureSize, false);
904 Объявляет — const FGLTFPropertyBakeOutput RoughnessBakeOutput = BakeMaterialProperty(RoughnessProperty, RoughnessTexCoord, RoughnessTransform, TextureSize, false);
907 Если (IntensityBakeOutput.bIsConstant && RoughnessBakeOutput.bIsConstant)
909   Записывает в OutExtParams.ClearCoatFactor значение IntensityBakeOutput.ConstantValue.R
910   Записывает в OutExtParams.ClearCoatRoughnessFactor значение RoughnessBakeOutput.ConstantValue.R
911   Возвращает true
914 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
916   Возвращает true
919 Объявляет — int32 CombinedTexCoord;
920 Объявляет — FGLTFJsonTextureTransform CombinedTransform;
923 Если (IntensityBakeOutput.bIsConstant || IntensityTexCoord == RoughnessTexCoord)
925   Записывает в CombinedTexCoord значение RoughnessTexCoord
926   Записывает в CombinedTransform значение RoughnessTransform
928 Иначе
928   Если (RoughnessBakeOutput.bIsConstant)
930     Записывает в CombinedTexCoord значение IntensityTexCoord
931     Записывает в CombinedTransform значение IntensityTransform
933   Иначе
936     Возвращает false
939 Объявляет — TGLTFSharedArray<FColor> CombinedPixels;
940 Вызывает CombinePixels( *IntensityBakeOutput.Pixels, *RoughnessBakeOutput.Pixels, *CombinedPixels, [](const FColor& Intensity, const FColor& Roughness) -> FColor { return FColor(Intensity.R, Roughness.R, 0); })
949 Объявляет — FGLTFJsonTexture* CombinedTexture = FGLTFMaterialUtilities::AddTexture( Builder, CombinedPixels, TextureSize, true, // NOTE: we can ignore alpha in everything but TryGetBaseColorAndOpacity false, GetBakedTextureName(TEXT("ClearCoatRoughness")), TextureAddress, TextureFilter);
959 Записывает в OutExtParams.ClearCoatTexture.Index значение CombinedTexture
960 Записывает в OutExtParams.ClearCoatTexture.TexCoord значение CombinedTexCoord
961 Записывает в OutExtParams.ClearCoatTexture.Transform значение CombinedTransform
962 Записывает в OutExtParams.ClearCoatRoughnessTexture.Index значение CombinedTexture
963 Записывает в OutExtParams.ClearCoatRoughnessTexture.TexCoord значение CombinedTexCoord
964 Записывает в OutExtParams.ClearCoatRoughnessTexture.Transform значение CombinedTransform
966 Возвращает true
```

<a id="sym-197418"></a>

## FGLTFDelayedMaterialTask::TryGetClearCoatRoughness::__anon2447353a0502

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 945 · function

```
FColor FGLTFDelayedMaterialTask::TryGetClearCoatRoughness::__anon2447353a0502(const FColor& Intensity, const FColor& Roughness)
```

Лямбда AST · строки 945–947

```
944 Захват лямбды — []
946 Возвращает FColor(Intensity.R, Roughness.R, 0)
```

<a id="sym-197419"></a>

## FGLTFDelayedMaterialTask::TryGetEmissive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 969 · function

```
bool FGLTFDelayedMaterialTask::TryGetEmissive(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & EmissiveProperty)
```

AST · строки 969–1050

```
971 Объявляет — FLinearColor ConstantColor;
972 Если (TryGetConstantColor(ConstantColor, MP_EmissiveColor))
974   Объявляет — const float EmissiveStrength = ConstantColor.GetMax();
975   Если (EmissiveStrength > 1.0)
977     Обновляет ConstantColor операцией *= с 1.0f / EmissiveStrength
978     Записывает в OutMaterial.EmissiveStrength значение EmissiveStrength
981   Записывает в OutMaterial.EmissiveFactor значение FGLTFCoreUtilities::ConvertColor3(ConstantColor)
983 Иначе
983   Если (TryGetSourceTexture(OutMaterial.EmissiveTexture, EmissiveProperty, DefaultColorInputMasks))
986     Записывает в OutMaterial.EmissiveFactor значение FGLTFJsonColor3::White
988   Иначе
990     Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
992       Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), *EmissiveProperty.ToString(), *Material->GetName()))
996       Возвращает false
999     Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(EmissiveProperty, OutMaterial.EmissiveTexture.TexCoord, OutMaterial.EmissiveTexture.Transform);
1001     Если (PropertyBakeOutput.bIsConstant)
1003       Объявляет — FLinearColor EmissiveColor = PropertyBakeOutput.ConstantValue;
1004       Объявляет — const float EmissiveScale = PropertyBakeOutput.EmissiveScale;
1006       Если (EmissiveScale < 1.0f)
1008         Обновляет EmissiveColor операцией *= с EmissiveScale
1010       Иначе
1012         Записывает в OutMaterial.EmissiveStrength значение EmissiveScale
1015       Записывает в OutMaterial.EmissiveFactor значение FGLTFCoreUtilities::ConvertColor3(EmissiveColor)
1017     Иначе
1019       Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1021         Записывает в OutMaterial.EmissiveTexture.Index значение nullptr
1022         Возвращает true
1025       Если (!StoreBakedPropertyTexture(EmissiveProperty, OutMaterial.EmissiveTexture, PropertyBakeOutput, TEXT("Emissive")))
1027         Возвращает false
1030       Объявляет — const float EmissiveScale = PropertyBakeOutput.EmissiveScale;
1031       Если (EmissiveScale < 1.0f)
1033         Записывает в OutMaterial.EmissiveFactor значение { EmissiveScale, EmissiveScale, EmissiveScale }
1035       Иначе
1037         Записывает в OutMaterial.EmissiveFactor значение FGLTFJsonColor3::White
1038         Записывает в OutMaterial.EmissiveStrength значение EmissiveScale
1043 Если (OutMaterial.EmissiveStrength > 1.0f && !Builder.ExportOptions->bExportEmissiveStrength)
1046   Записывает в OutMaterial.EmissiveStrength значение 1.0f
1049 Возвращает true
```

<a id="sym-197420"></a>

## FGLTFDelayedMaterialTask::TryGetSpecular

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1052 · function

```
bool FGLTFDelayedMaterialTask::TryGetSpecular(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & SpecularProperty)
```

AST · строки 1052–1081

```
1054 Объявляет — float Factor;
1055 Если (TryGetConstantScalar(Factor, MP_Specular))
1057   Записывает в OutMaterial.Specular.Factor значение Factor
1059 Иначе
1059   Если (TryGetSourceTexture(OutMaterial.Specular.Texture, SpecularProperty, { AlphaMask }))
1061     Записывает в OutMaterial.Specular.Factor значение 1.0f
1063   Иначе
1065     Если (!TryGetBakedMaterialProperty(OutMaterial.Specular.Texture, OutMaterial.Specular.Factor, 1.0f, SpecularProperty, [](FColor& Color, const uint8& ChannelValueToMove) { Color.A = ChannelValueToMove; Color.R = 255; Color.G = 255; Color.B = 255; } ))
1076       Возвращает false
1080 Возвращает true
```

<a id="sym-197421"></a>

## FGLTFDelayedMaterialTask::TryGetSpecular::__anon2447353a0602

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1067 · function

```
FGLTFDelayedMaterialTask::TryGetSpecular::__anon2447353a0602(FColor& Color, const uint8& ChannelValueToMove)
```

Лямбда AST · строки 1067–1073

```
1066 Захват лямбды — []
1068 Записывает в Color.A значение ChannelValueToMove
1070 Записывает в Color.R значение 255
1071 Записывает в Color.G значение 255
1072 Записывает в Color.B значение 255
```

<a id="sym-197422"></a>

## FGLTFDelayedMaterialTask::TryGetRefraction

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1083 · function

```
bool FGLTFDelayedMaterialTask::TryGetRefraction(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & RefractionProperty)
```

AST · строки 1083–1131

```
1085 Если (!TryGetConstantScalar(OutMaterial.IOR.Value, RefractionProperty))
1087   Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
1089     Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), *RefractionProperty.ToString(), *Material->GetName()))
1093     Возвращает false
1096   Объявляет — int32 TempTexCoord;
1097   Объявляет — FGLTFJsonTextureTransform TempTransform;
1098   Объявляет — const FIntPoint TextureSize(128);
1100   Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(RefractionProperty, TempTexCoord, TempTransform, TextureSize, false);
1101   Если (PropertyBakeOutput.bIsConstant)
1103     Записывает в OutMaterial.IOR.Value значение PropertyBakeOutput.ConstantValue.R
1105   Иначе
1108     Вызывает Builder.LogWarning(FString::Printf( TEXT("In material %s : The %s property is using non const value. Avarage const value approximation is used as the glTF 2.0 standard only supports const value for said property (via khr_materials_ior). "), *Material->GetName(), *RefractionProperty.ToString()))
1113     Объявляет — uint64 Red, Green, Blue;
1114     Записывает в Red значение Green = Blue = 0
1115     Перебор — for (const FColor& Pixel : *PropertyBakeOutput.Pixels)
1117       Обновляет Red операцией += с Pixel.R
1118       Обновляет Green операцией += с Pixel.G
1119       Обновляет Blue операцией += с Pixel.B
1122     Записывает в OutMaterial.IOR.Value значение (Red + Green + Blue) / (3 * PropertyBakeOutput.Pixels.Get().Num() * 255.)
1127   Записывает в OutMaterial.IOR.Value значение 1. / OutMaterial.IOR.Value
1130 Возвращает true
```

<a id="sym-197423"></a>

## FGLTFDelayedMaterialTask::TryGetFuzzColorAndCloth

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1133 · function

```
bool FGLTFDelayedMaterialTask::TryGetFuzzColorAndCloth(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & FuzzColorProperty,const FMaterialPropertyEx & ClothProperty)
```

AST · строки 1133–1177

```
1136 Если (!TryGetConstantColor(OutMaterial.Sheen.ColorFactor, FuzzColorProperty))
1138   Если (!TryGetSourceTexture(OutMaterial.Sheen.ColorTexture, FuzzColorProperty, { RgbMask }))
1140     Если (!TryGetBakedMaterialProperty(OutMaterial.Sheen.ColorTexture, OutMaterial.Sheen.ColorFactor, FuzzColorProperty, TEXT("SheenColorTexture")))
1142       Возвращает false
1145   Иначе
1147     Записывает в OutMaterial.Sheen.ColorFactor значение FGLTFJsonColor3::White
1152 Если (!TryGetConstantScalar(OutMaterial.Sheen.RoughnessFactor, ClothProperty))
1154   Если (!TryGetSourceTexture(OutMaterial.Sheen.RoughnessTexture, ClothProperty, { AlphaMask }))
1156     Если (!TryGetBakedMaterialProperty(OutMaterial.Sheen.RoughnessTexture, OutMaterial.Sheen.RoughnessFactor, 1.0f, ClothProperty, [](FColor& Color, const uint8& ChannelValueToMove) { Color.A = ChannelValueToMove; Color.R = 255; Color.G = 255; Color.B = 255; }, TEXT("SheenRoughnessTexture")))
1167       Возвращает false
1170   Иначе
1172     Записывает в OutMaterial.Sheen.RoughnessFactor значение 1.0f
1176 Возвращает true
```

<a id="sym-197424"></a>

## FGLTFDelayedMaterialTask::TryGetFuzzColorAndCloth::__anon2447353a0702

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1158 · function

```
FGLTFDelayedMaterialTask::TryGetFuzzColorAndCloth::__anon2447353a0702(FColor& Color, const uint8& ChannelValueToMove)
```

Лямбда AST · строки 1158–1164

```
1157 Захват лямбды — []
1159 Записывает в Color.A значение ChannelValueToMove
1161 Записывает в Color.R значение 255
1162 Записывает в Color.G значение 255
1163 Записывает в Color.B значение 255
```

<a id="sym-197425"></a>

## FGLTFDelayedMaterialTask::TryGetTransmissionBaseColorAndOpacity

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1179 · function

```
bool FGLTFDelayedMaterialTask::TryGetTransmissionBaseColorAndOpacity(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & BaseColorProperty,const FMaterialPropertyEx & OpacityProperty)
```

AST · строки 1179–1226

```
1181 Объявляет — const bool bIsBaseColorConstant = TryGetConstantColor(OutMaterial.PBRMetallicRoughness.BaseColorFactor, BaseColorProperty);
1183 Объявляет — float Opacity = 0.0f;
1184 Объявляет — const bool bIsOpacityConstant = TryGetConstantScalar(Opacity, OpacityProperty);
1186 Если (bIsBaseColorConstant)
1188   Записывает в OutMaterial.PBRMetallicRoughness.BaseColorFactor.A значение 1.0f
1190 Если (bIsOpacityConstant)
1192   Записывает в OutMaterial.Transmission.Factor значение 1 - Opacity
1195 Если (bIsBaseColorConstant && bIsOpacityConstant)
1197   Возвращает true
1200 Если (!bIsBaseColorConstant)
1202   Если (!TryGetBakedMaterialProperty(OutMaterial.PBRMetallicRoughness.BaseColorTexture, OutMaterial.PBRMetallicRoughness.BaseColorFactor, BaseColorProperty, TEXT("BaseColor")))
1204     Возвращает false
1208 Если (!bIsOpacityConstant)
1210   Если (!TryGetBakedMaterialProperty(OutMaterial.Transmission.Texture, OutMaterial.Transmission.Factor, 1.0f, OpacityProperty, [](FColor& Color, const uint8& ChannelValueToMove) { Color.R = 255 - ChannelValueToMove; Color.G = 255; Color.B = 255; Color.A = 255; }, TEXT("TransmissionTexture")))
1221     Возвращает false
1225 Возвращает true
```

<a id="sym-197426"></a>

## FGLTFDelayedMaterialTask::TryGetTransmissionBaseColorAndOpacity::__anon2447353a0802

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1212 · function

```
FGLTFDelayedMaterialTask::TryGetTransmissionBaseColorAndOpacity::__anon2447353a0802(FColor& Color, const uint8& ChannelValueToMove)
```

Лямбда AST · строки 1212–1218

```
1211 Захват лямбды — []
1213 Записывает в Color.R значение 255 - ChannelValueToMove
1215 Записывает в Color.G значение 255
1216 Записывает в Color.B значение 255
1217 Записывает в Color.A значение 255
```

<a id="sym-197427"></a>

## FGLTFDelayedMaterialTask::IsPropertyNonDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1228 · function

```
bool FGLTFDelayedMaterialTask::IsPropertyNonDefault(const FMaterialPropertyEx & Property) const
```

AST · строки 1228–1262

```
1231 Если (!Property.IsCustomOutput())
1233   Объявляет — const bool bUseMaterialAttributes = Material->GetMaterial()->bUseMaterialAttributes;
1234   Если (bUseMaterialAttributes)
1237     Возвращает true
1241 Объявляет — const FExpressionInput* MaterialInput = FGLTFMaterialUtilities::GetInputForProperty(Material, Property);
1242 Если (MaterialInput == nullptr)
1244   Возвращает false
1247 Объявляет — const UMaterialExpression* Expression = MaterialInput->Expression;
1248 Если (Expression == nullptr)
1250   Возвращает false
1253 Если (Property == FMaterialPropertyEx::ClearCoatBottomNormal && !FGLTFMaterialUtilities::IsClearCoatBottomNormalEnabled())
1255   Вызывает Builder.LogWarning(FString::Printf( TEXT("Material %s won't be exported with clear coat bottom normal because ClearCoatEnableSecondNormal in project rendering settings is disabled"), *Material->GetName()))
1258   Возвращает false
1261 Возвращает true
```

<a id="sym-197428"></a>

## FGLTFDelayedMaterialTask::TryGetConstantColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1264 · function

```
bool FGLTFDelayedMaterialTask::TryGetConstantColor(FGLTFJsonColor3 & OutValue,const FMaterialPropertyEx & Property) const
```

AST · строки 1264–1274

```
1266 Объявляет — FLinearColor Value;
1267 Если (TryGetConstantColor(Value, Property))
1269   Записывает в OutValue значение FGLTFCoreUtilities::ConvertColor3(Value)
1270   Возвращает true
1273 Возвращает false
```

<a id="sym-197429"></a>

## FGLTFDelayedMaterialTask::TryGetConstantColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1276 · function

```
bool FGLTFDelayedMaterialTask::TryGetConstantColor(FGLTFJsonColor4 & OutValue,const FMaterialPropertyEx & Property) const
```

AST · строки 1276–1286

```
1278 Объявляет — FLinearColor Value;
1279 Если (TryGetConstantColor(Value, Property))
1281   Записывает в OutValue значение FGLTFCoreUtilities::ConvertColor(Value)
1282   Возвращает true
1285 Возвращает false
```

<a id="sym-197430"></a>

## FGLTFDelayedMaterialTask::TryGetConstantColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1288 · function

```
bool FGLTFDelayedMaterialTask::TryGetConstantColor(FLinearColor & OutValue,const FMaterialPropertyEx & Property) const
```

AST · строки 1288–1393

```
1290 Объявляет — const bool bUseMaterialAttributes = Material->GetMaterial()->bUseMaterialAttributes;
1291 Если (bUseMaterialAttributes)
1294   Возвращает false
1297 Объявляет — const FMaterialInput<FLinearColor>* MaterialInput = FGLTFMaterialUtilities::GetInputForProperty<FLinearColor>(Material, Property);
1298 Если (MaterialInput == nullptr)
1301   Возвращает false
1304 Если (MaterialInput->UseConstant)
1306   Записывает в OutValue значение { MaterialInput->Constant }
1307   Возвращает true
1310 Объявляет — const UMaterialExpression* Expression = MaterialInput->Expression;
1311 Если (Expression == nullptr)
1313   Записывает в OutValue значение FLinearColor(FGLTFMaterialUtilities::GetPropertyDefaultValue(Property))
1314   Возвращает true
1317 Если (const UMaterialExpressionVectorParameter* VectorParameter = ExactCast<UMaterialExpressionVectorParameter>(Expression))
1319   Объявляет — FLinearColor Value = VectorParameter->DefaultValue;
1321   Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
1322   Если (MaterialInstance != nullptr)
1324     Объявляет — const FHashedMaterialParameterInfo ParameterInfo(VectorParameter->GetParameterName());
1325     Если (!MaterialInstance->GetVectorParameterValue(ParameterInfo, Value))
1331   Объявляет — const uint32 MaskComponentCount = FGLTFMaterialUtilities::GetMaskComponentCount(*MaterialInput);
1333   Если (MaskComponentCount > 0)
1335     Объявляет — const FLinearColor Mask = FGLTFMaterialUtilities::GetMask(*MaterialInput);
1337     Обновляет Value операцией *= с Mask
1339     Если (MaskComponentCount == 1)
1341       Объявляет — const float ComponentValue = Value.R + Value.G + Value.B + Value.A;
1342       Записывает в Value значение { ComponentValue, ComponentValue, ComponentValue, ComponentValue }
1346   Записывает в OutValue значение Value
1347   Возвращает true
1350 Если (const UMaterialExpressionScalarParameter* ScalarParameter = ExactCast<UMaterialExpressionScalarParameter>(Expression))
1352   Объявляет — float Value = ScalarParameter->DefaultValue;
1354   Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
1355   Если (MaterialInstance != nullptr)
1357     Объявляет — const FHashedMaterialParameterInfo ParameterInfo(ScalarParameter->GetParameterName());
1358     Если (!MaterialInstance->GetScalarParameterValue(ParameterInfo, Value))
1364   Записывает в OutValue значение { Value, Value, Value, Value }
1365   Возвращает true
1368 Если (const UMaterialExpressionConstant4Vector* Constant4Vector = ExactCast<UMaterialExpressionConstant4Vector>(Expression))
1370   Записывает в OutValue значение Constant4Vector->Constant
1371   Возвращает true
1374 Если (const UMaterialExpressionConstant3Vector* Constant3Vector = ExactCast<UMaterialExpressionConstant3Vector>(Expression))
1376   Записывает в OutValue значение Constant3Vector->Constant
1377   Возвращает true
1380 Если (const UMaterialExpressionConstant2Vector* Constant2Vector = ExactCast<UMaterialExpressionConstant2Vector>(Expression))
1382   Записывает в OutValue значение { Constant2Vector->R, Constant2Vector->G, 0, 0 }
1383   Возвращает true
1386 Если (const UMaterialExpressionConstant* Constant = ExactCast<UMaterialExpressionConstant>(Expression))
1388   Записывает в OutValue значение { Constant->R, Constant->R, Constant->R, Constant->R }
1389   Возвращает true
1392 Возвращает false
```

<a id="sym-197431"></a>

## FGLTFDelayedMaterialTask::TryGetConstantScalar

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1395 · function

```
bool FGLTFDelayedMaterialTask::TryGetConstantScalar(float & OutValue,const FMaterialPropertyEx & Property) const
```

AST · строки 1395–1494

```
1397 Объявляет — const bool bUseMaterialAttributes = Material->GetMaterial()->bUseMaterialAttributes;
1398 Если (bUseMaterialAttributes)
1401   Возвращает false
1404 Объявляет — const FMaterialInput<float>* MaterialInput = FGLTFMaterialUtilities::GetInputForProperty<float>(Material, Property);
1405 Если (MaterialInput == nullptr)
1408   Возвращает false
1411 Если (MaterialInput->UseConstant)
1413   Записывает в OutValue значение MaterialInput->Constant
1414   Возвращает true
1417 Объявляет — const UMaterialExpression* Expression = MaterialInput->Expression;
1418 Если (Expression == nullptr)
1420   Записывает в OutValue значение FGLTFMaterialUtilities::GetPropertyDefaultValue(Property).X
1421   Возвращает true
1424 Если (const UMaterialExpressionVectorParameter* VectorParameter = ExactCast<UMaterialExpressionVectorParameter>(Expression))
1426   Объявляет — FLinearColor Value = VectorParameter->DefaultValue;
1428   Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
1429   Если (MaterialInstance != nullptr)
1431     Объявляет — const FHashedMaterialParameterInfo ParameterInfo(VectorParameter->GetParameterName());
1432     Если (!MaterialInstance->GetVectorParameterValue(ParameterInfo, Value))
1438   Объявляет — const uint32 MaskComponentCount = FGLTFMaterialUtilities::GetMaskComponentCount(*MaterialInput);
1440   Если (MaskComponentCount > 0)
1442     Объявляет — const FLinearColor Mask = FGLTFMaterialUtilities::GetMask(*MaterialInput);
1443     Обновляет Value операцией *= с Mask
1447   Записывает в OutValue значение Value.GetMax()
1448   Возвращает true
1451 Если (const UMaterialExpressionScalarParameter* ScalarParameter = ExactCast<UMaterialExpressionScalarParameter>(Expression))
1453   Объявляет — float Value = ScalarParameter->DefaultValue;
1455   Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
1456   Если (MaterialInstance != nullptr)
1458     Объявляет — const FHashedMaterialParameterInfo ParameterInfo(ScalarParameter->GetParameterName());
1459     Если (!MaterialInstance->GetScalarParameterValue(ParameterInfo, Value))
1465   Записывает в OutValue значение Value
1466   Возвращает true
1469 Если (const UMaterialExpressionConstant4Vector* Constant4Vector = ExactCast<UMaterialExpressionConstant4Vector>(Expression))
1471   Записывает в OutValue значение Constant4Vector->Constant.R
1472   Возвращает true
1475 Если (const UMaterialExpressionConstant3Vector* Constant3Vector = ExactCast<UMaterialExpressionConstant3Vector>(Expression))
1477   Записывает в OutValue значение Constant3Vector->Constant.R
1478   Возвращает true
1481 Если (const UMaterialExpressionConstant2Vector* Constant2Vector = ExactCast<UMaterialExpressionConstant2Vector>(Expression))
1483   Записывает в OutValue значение Constant2Vector->R
1484   Возвращает true
1487 Если (const UMaterialExpressionConstant* Constant = ExactCast<UMaterialExpressionConstant>(Expression))
1489   Записывает в OutValue значение Constant->R
1490   Возвращает true
1493 Возвращает false
```

<a id="sym-197432"></a>

## FGLTFDelayedMaterialTask::TryGetSourceTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1496 · function

```
bool FGLTFDelayedMaterialTask::TryGetSourceTexture(FGLTFJsonTextureInfo & OutTexInfo,const FMaterialPropertyEx & Property,const TArray<FLinearColor> & AllowedMasks) const
```

AST · строки 1496–1511

```
1498 Объявляет — const UTexture2D* Texture;
1499 Объявляет — int32 TexCoord;
1500 Объявляет — FGLTFJsonTextureTransform Transform;
1502 Если (TryGetSourceTexture(Texture, TexCoord, Transform, Property, AllowedMasks))
1504   Записывает в OutTexInfo.Index значение Builder.AddUniqueTexture(Texture, FGLTFMaterialUtilities::IsSRGB(Property) || (Property == MP_Specular && Texture->SRGB))
1505   Записывает в OutTexInfo.TexCoord значение TexCoord
1506   Записывает в OutTexInfo.Transform значение Transform
1507   Возвращает true
1510 Возвращает false
```

<a id="sym-197433"></a>

## FGLTFDelayedMaterialTask::TryGetSourceTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1513 · function

```
bool FGLTFDelayedMaterialTask::TryGetSourceTexture(const UTexture2D * & OutTexture,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform,const FMaterialPropertyEx & Property,const TArray<FLinearColor> & AllowedMasks) const
```

AST · строки 1513–1634

```
1515 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1517   Возвращает false
1520 Объявляет — const FExpressionInput* MaterialInput = FGLTFMaterialUtilities::GetInputForProperty(Material, Property);
1521 Если (MaterialInput == nullptr)
1524   Возвращает false
1527 Объявляет — const UMaterialExpression* Expression = MaterialInput->Expression;
1528 Если (Expression == nullptr)
1530   Возвращает false
1533 Объявляет — const FLinearColor InputMask = FGLTFMaterialUtilities::GetMask(*MaterialInput);
1534 Если (AllowedMasks.Num() > 0 && !AllowedMasks.Contains(InputMask))
1536   Возвращает false
1541 Если (const UMaterialExpressionTextureSampleParameter2D* TextureParameter = ExactCast<UMaterialExpressionTextureSampleParameter2D>(Expression))
1545   Объявляет — UTexture* ParameterValue = TextureParameter->Texture;
1547   Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
1548   Если (MaterialInstance != nullptr)
1550     Объявляет — const FHashedMaterialParameterInfo ParameterInfo(TextureParameter->GetParameterName());
1551     Если (!MaterialInstance->GetTextureParameterValue(ParameterInfo, ParameterValue))
1558   Записывает в OutTexture значение Cast<UTexture2D>(ParameterValue)
1560   Если (OutTexture == nullptr)
1562     Если (ParameterValue == nullptr)
1566     Иначе
1570     Возвращает false
1573   Если (!FGLTFMaterialUtilities::TryGetTextureCoordinateIndex(TextureParameter, OutTexCoord, OutTransform))
1576     Возвращает false
1579   Если (!Builder.ExportOptions->bExportTextureTransforms && !OutTransform.IsExactlyDefault())
1581     Вызывает Builder.LogWarning(FString::Printf( TEXT("Texture coordinates [%d] in %s for material %s are transformed, but texture transform is disabled by export options"), OutTexCoord, *Property.ToString(), *Material->GetName()))
1586     Записывает в OutTransform значение {}
1589   Возвращает true
1592 Если (const UMaterialExpressionTextureSample* TextureSampler = ExactCast<UMaterialExpressionTextureSample>(Expression))
1599   Записывает в OutTexture значение Cast<UTexture2D>(TextureSampler->Texture)
1601   Если (OutTexture == nullptr)
1603     Если (TextureSampler->Texture == nullptr)
1607     Иначе
1611     Возвращает false
1614   Если (!FGLTFMaterialUtilities::TryGetTextureCoordinateIndex(TextureSampler, OutTexCoord, OutTransform))
1617     Возвращает false
1620   Если (!Builder.ExportOptions->bExportTextureTransforms && !OutTransform.IsExactlyDefault())
1622     Вызывает Builder.LogWarning(FString::Printf( TEXT("Texture coordinates [%d] in %s for material %s are transformed, but texture transform is disabled by export options"), OutTexCoord, *Property.ToString(), *Material->GetName()))
1627     Записывает в OutTransform значение {}
1630   Возвращает true
1633 Возвращает false
```

<a id="sym-197434"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1636 · function

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,FGLTFJsonColor3 & OutConstant,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

AST · строки 1636–1668

```
1638 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
1640   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), *Property.ToString(), *Material->GetName()))
1644   Возвращает false
1647 Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(Property, OutTexInfo.TexCoord, OutTexInfo.Transform);
1649 Если (PropertyBakeOutput.bIsConstant)
1651   Записывает в OutConstant значение FGLTFCoreUtilities::ConvertColor3(PropertyBakeOutput.ConstantValue)
1652   Возвращает true
1655 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1657   Записывает в OutTexInfo.Index значение nullptr
1658   Возвращает true
1661 Если (StoreBakedPropertyTexture(Property, OutTexInfo, PropertyBakeOutput, PropertyName))
1663   Записывает в OutConstant значение FGLTFJsonColor3::White
1664   Возвращает true
1667 Возвращает false
```

<a id="sym-197435"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1670 · function

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,FGLTFJsonColor4 & OutConstant,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

AST · строки 1670–1702

```
1672 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
1674   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), *Property.ToString(), *Material->GetName()))
1678   Возвращает false
1681 Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(Property, OutTexInfo.TexCoord, OutTexInfo.Transform);
1683 Если (PropertyBakeOutput.bIsConstant)
1685   Записывает в OutConstant значение FGLTFCoreUtilities::ConvertColor(PropertyBakeOutput.ConstantValue)
1686   Возвращает true
1689 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1691   Записывает в OutTexInfo.Index значение nullptr
1692   Возвращает true
1695 Если (StoreBakedPropertyTexture(Property, OutTexInfo, PropertyBakeOutput, PropertyName))
1697   Записывает в OutConstant значение FGLTFJsonColor4::White
1698   Возвращает true
1701 Возвращает false
```

<a id="sym-197436"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1704 · function

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,float & OutConstant,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

AST · строки 1704–1736

```
1706 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
1708   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), *Property.ToString(), *Material->GetName()))
1712   Возвращает false
1715 Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(Property, OutTexInfo.TexCoord, OutTexInfo.Transform);
1717 Если (PropertyBakeOutput.bIsConstant)
1719   Записывает в OutConstant значение PropertyBakeOutput.ConstantValue.R
1720   Возвращает true
1723 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1725   Записывает в OutTexInfo.Index значение nullptr
1726   Возвращает true
1729 Если (StoreBakedPropertyTexture(Property, OutTexInfo, PropertyBakeOutput, PropertyName))
1731   Записывает в OutConstant значение 1
1732   Возвращает true
1735 Возвращает false
```

<a id="sym-197437"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1738 · function

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

AST · строки 1738–1796

```
1740 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
1742   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), *Property.ToString(), *Material->GetName()))
1746   Возвращает false
1749 Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(Property, OutTexInfo.TexCoord, OutTexInfo.Transform);
1751 Если (!PropertyBakeOutput.bIsConstant)
1753   Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1755     Записывает в OutTexInfo.Index значение nullptr
1756     Возвращает true
1759   Возвращает StoreBakedPropertyTexture(Property, OutTexInfo, PropertyBakeOutput, PropertyName)
1762 Объявляет — const FVector4f MaskedConstant = FVector4f(PropertyBakeOutput.ConstantValue) * FGLTFMaterialUtilities::GetPropertyMask(Property);
1763 Если (MaskedConstant == FGLTFMaterialUtilities::GetPropertyDefaultValue(Property))
1766   Записывает в OutTexInfo.Index значение nullptr
1767   Возвращает true
1770 Если (FGLTFMaterialUtilities::IsNormalMap(Property))
1775   Записывает в OutTexInfo.Index значение nullptr
1776   Возвращает true
1784 Объявляет — FGLTFJsonTexture* Texture = FGLTFMaterialUtilities::AddTexture( Builder, PropertyBakeOutput.Pixels, PropertyBakeOutput.Size, true, // NOTE: we can ignore alpha in everything but TryGetBaseColorAndOpacity false, // Normal and ClearCoatBottomNormal are handled above GetBakedTextureName(PropertyName), TA_Clamp, TF_Nearest);
1794 Записывает в OutTexInfo.Index значение Texture
1795 Возвращает true
```

<a id="sym-197438"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1799 · function

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & Texture,float & Factor,const float & DefaultFactorValue,const FMaterialPropertyEx & Property,CallbackType Callback,const FString & TextureName)
```

AST · строки 1799–1914

```
1801 Если (Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::Disabled)
1803   Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s needs to bake, but material baking is disabled by export options"), TextureName.IsEmpty() ? *Property.ToString() : *TextureName, *Material->GetName()))
1807   Возвращает false
1810 Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput = BakeMaterialProperty(Property, Texture.TexCoord, Texture.Transform);
1812 Если (PropertyBakeOutput.bIsConstant)
1814   Записывает в Factor значение PropertyBakeOutput.ConstantValue.R
1816 Иначе
1818   Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
1820     Записывает в Texture.Index значение nullptr
1821     Возвращает true
1827   Объявляет — const FExpressionInput* MaterialInput = FGLTFMaterialUtilities::GetInputForProperty(Material, Property);
1828   Если (MaterialInput == nullptr)
1831     Возвращает false
1833   Объявляет — const FLinearColor Mask = FGLTFMaterialUtilities::GetMask(*MaterialInput);
1835   Операция — enum ERGBMask { RED = 0, GREEN = 1, BLUE = 2, ALPHA = 3, RGB = 4 }
1844   Объявляет — ERGBMask IndexOfMask = ERGBMask(0);
1846   Объявляет — const TArray<FLinearColor> AllChannelMasks = { RedMask, GreenMask, BlueMask, AlphaMask, RgbMask };
1848   Если (AllChannelMasks.Contains(Mask))
1850     Записывает в IndexOfMask значение ERGBMask(AllChannelMasks.IndexOfByKey(Mask))
1853   Объявляет — auto SwapValues = [](FColor& Color) {};
1855   Выбор ветви — switch (IndexOfMask)
1857     Ветка RED
1858     Ветка RGB
1859       Перебор — for (FColor& Pixel : *PropertyBakeOutput.Pixels)
1861         Вызывает Callback(Pixel, Pixel.R)
1863       Выходит из ближайшего цикла или switch — break;
1865     Ветка GREEN
1866       Перебор — for (FColor& Pixel : *PropertyBakeOutput.Pixels)
1868         Вызывает Callback(Pixel, Pixel.G)
1870       Выходит из ближайшего цикла или switch — break;
1872     Ветка BLUE
1873       Перебор — for (FColor& Pixel : *PropertyBakeOutput.Pixels)
1875         Вызывает Callback(Pixel, Pixel.B)
1877       Выходит из ближайшего цикла или switch — break;
1879     Ветка ALPHA
1880       Перебор — for (FColor& Pixel : *PropertyBakeOutput.Pixels)
1882         Вызывает Callback(Pixel, Pixel.A)
1884       Выходит из ближайшего цикла или switch — break;
1886     Ветка default
1887       Выходит из ближайшего цикла или switch — break;
1891   Объявляет — const EGLTFMaterialPropertyGroup PropertyGroup = GetPropertyGroup(Property);
1892   Объявляет — const TextureAddress TextureAddress = Builder.GetBakeTilingForMaterialProperty(Material, PropertyGroup);
1893   Объявляет — const TextureFilter TextureFilter = Builder.GetBakeFilterForMaterialProperty(Material, PropertyGroup);
1895   Объявляет — FGLTFJsonTexture* JsonTexture = FGLTFMaterialUtilities::AddTexture( Builder, PropertyBakeOutput.Pixels, PropertyBakeOutput.Size, false, FGLTFMaterialUtilities::IsNormalMap(Property), GetBakedTextureName(TextureName.IsEmpty() ? Property.ToString() : TextureName), TextureAddress, TextureFilter);
1905   Записывает в Texture.Index значение JsonTexture
1907   Если (!PropertyBakeOutput.bIsConstant)
1909     Записывает в Factor значение DefaultFactorValue
1913 Возвращает true
```

<a id="sym-197439"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty::__anon2447353a0902

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1853 · function

```
FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty::__anon2447353a0902(FColor& Color)
```

Лямбда AST · строки 1853–1853

```
1853 Захват лямбды — []
1853 Пустое тело функции.
```

<a id="sym-197440"></a>

## FGLTFDelayedMaterialTask::BakeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1916 · function

```
FGLTFPropertyBakeOutput FGLTFDelayedMaterialTask::BakeMaterialProperty(const FMaterialPropertyEx & Property,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform)
```

AST · строки 1916–1920

```
1918 Объявляет — const FIntPoint TextureSize = GetBakeSize(Property);
1919 Возвращает BakeMaterialProperty(Property, OutTexCoord, OutTransform, TextureSize, true)
```

<a id="sym-197441"></a>

## FGLTFDelayedMaterialTask::BakeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1922 · function

```
FGLTFPropertyBakeOutput FGLTFDelayedMaterialTask::BakeMaterialProperty(const FMaterialPropertyEx & Property,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform,const FIntPoint & TextureSize,bool bFillAlpha)
```

AST · строки 1922–1988

```
1924 Объявляет — const FBox2f DefaultTexCoordBounds = { { 0.0f, 0.0f }, { 1.0f, 1.0f } };
1925 Объявляет — FBox2f TexCoordBounds;
1927 Если (MeshData == nullptr)
1929   Объявляет — FGLTFIndexArray TexCoords;
1930   Вызывает FGLTFMaterialUtilities::GetAllTextureCoordinateIndices(Material, Property, TexCoords)
1932   Если (TexCoords.Num() > 0)
1934     Записывает в OutTexCoord значение TexCoords[0]
1936     Если (TexCoords.Num() > 1)
1938       Вызывает Builder.LogWarning(FString::Printf( TEXT("%s for material %s uses multiple texture coordinates (%s), baked texture will be sampled using only the first (%d)"), *Property.ToString(), *Material->GetName(), *FString::JoinBy(TexCoords, TEXT(", "), FString::FromInt), OutTexCoord))
1946   Иначе
1948     Записывает в OutTexCoord значение 0
1951   Записывает в TexCoordBounds значение DefaultTexCoordBounds
1953 Иначе
1955   Вызывает MeshDataBakedProperties.Add(Property)
1956   Записывает в OutTexCoord значение MeshData->BakeUsingTexCoord
1957   Записывает в TexCoordBounds значение UVBoundsCalculator.GetOrAdd(&MeshData->Description, SectionIndices, OutTexCoord)
1959   Если (Builder.ExportOptions->bExportTextureTransforms)
1961     Объявляет — const FVector2f Scale = { 1.0f / (TexCoordBounds.Max.X - TexCoordBounds.Min.X), 1.0f / (TexCoordBounds.Max.Y - TexCoordBounds.Min.Y) };
1962     Объявляет — const FVector2f Offset = -TexCoordBounds.Min * Scale;
1963     Записывает в OutTransform.Offset значение FGLTFCoreUtilities::ConvertUV(Offset)
1964     Записывает в OutTransform.Scale значение FGLTFCoreUtilities::ConvertUV(Scale)
1966   Иначе
1966     Если (!TexCoordBounds.Equals(DefaultTexCoordBounds))
1968       Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Export and baking of %s for material %s could be improved, by enabling texture transform in export options"), *Property.ToString(), *Material->GetName()))
1972       Записывает в TexCoordBounds значение DefaultTexCoordBounds
1978 Возвращает FGLTFMaterialUtilities::BakeMaterialProperty( TextureSize, Property, Material, TexCoordBounds, OutTexCoord, MeshData, SectionIndices, bFillAlpha, Builder.ExportOptions->bAdjustNormalmaps)
```

<a id="sym-197442"></a>

## FGLTFDelayedMaterialTask::StoreBakedPropertyTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 1990 · function

```
bool FGLTFDelayedMaterialTask::StoreBakedPropertyTexture(const FMaterialPropertyEx & Property,FGLTFJsonTextureInfo & OutTexInfo,FGLTFPropertyBakeOutput & PropertyBakeOutput,const FString & PropertyName) const
```

AST · строки 1990–2008

```
1992 Объявляет — const EGLTFMaterialPropertyGroup PropertyGroup = GetPropertyGroup(Property);
1993 Объявляет — const TextureAddress TextureAddress = Builder.GetBakeTilingForMaterialProperty(Material, PropertyGroup);
1994 Объявляет — const TextureFilter TextureFilter = Builder.GetBakeFilterForMaterialProperty(Material, PropertyGroup);
1996 Объявляет — FGLTFJsonTexture* Texture = FGLTFMaterialUtilities::AddTexture( Builder, PropertyBakeOutput.Pixels, PropertyBakeOutput.Size, true, // NOTE: we can ignore alpha in everything but TryGetBaseColorAndOpacity FGLTFMaterialUtilities::IsNormalMap(Property), GetBakedTextureName(PropertyName), TextureAddress, TextureFilter);
2006 Записывает в OutTexInfo.Index значение Texture
2007 Возвращает true
```

<a id="sym-197443"></a>

## FGLTFDelayedMaterialTask::GetBakeSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 2010 · function

```
FIntPoint FGLTFDelayedMaterialTask::GetBakeSize(const FMaterialPropertyEx & Property) const
```

AST · строки 2010–2021

```
2012 Объявляет — FGLTFMaterialBakeSize BakeSize = Builder.GetBakeSizeForMaterialProperty(Material, GetPropertyGroup(Property));
2014 Объявляет — FIntPoint MaxSize;
2015 Если (BakeSize.bAutoDetect && FGLTFMaterialUtilities::TryGetMaxTextureSize(Material, Property, MaxSize))
2017   Возвращает MaxSize
2020 Возвращает { BakeSize.X, BakeSize.Y }
```

<a id="sym-197444"></a>

## FGLTFDelayedMaterialTask::GetBakeSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 2023 · function

```
FIntPoint FGLTFDelayedMaterialTask::GetBakeSize(const FMaterialPropertyEx & PropertyA,const FMaterialPropertyEx & PropertyB) const
```

AST · строки 2023–2034

```
2025 Объявляет — FGLTFMaterialBakeSize BakeSize = Builder.GetBakeSizeForMaterialProperty(Material, GetPropertyGroup(PropertyA));
2027 Объявляет — FIntPoint MaxSize;
2028 Если (BakeSize.bAutoDetect && FGLTFMaterialUtilities::TryGetMaxTextureSize(Material, PropertyA, PropertyB, MaxSize))
2030   Возвращает MaxSize
2033 Возвращает { BakeSize.X, BakeSize.Y }
```

<a id="sym-197445"></a>

## FGLTFDelayedMaterialTask::GetPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 2036 · function

```
EGLTFMaterialPropertyGroup FGLTFDelayedMaterialTask::GetPropertyGroup(const FMaterialPropertyEx & Property)
```

AST · строки 2036–2064

```
2038 Выбор ветви — switch (Property.Type)
2040   Ветка MP_BaseColor
2041   Ветка MP_Opacity
2042   Ветка MP_OpacityMask
2043     Возвращает EGLTFMaterialPropertyGroup::BaseColorOpacity
2044   Ветка MP_Metallic
2045   Ветка MP_Roughness
2046     Возвращает EGLTFMaterialPropertyGroup::MetallicRoughness
2047   Ветка MP_EmissiveColor
2048     Возвращает EGLTFMaterialPropertyGroup::EmissiveColor
2049   Ветка MP_Normal
2050     Возвращает EGLTFMaterialPropertyGroup::Normal
2051   Ветка MP_AmbientOcclusion
2052     Возвращает EGLTFMaterialPropertyGroup::AmbientOcclusion
2053   Ветка MP_CustomData0
2054   Ветка MP_CustomData1
2055     Возвращает EGLTFMaterialPropertyGroup::ClearCoatRoughness
2056   Ветка MP_CustomOutput
2057     Если (Property == FMaterialPropertyEx::ClearCoatBottomNormal)
2059       Возвращает EGLTFMaterialPropertyGroup::ClearCoatBottomNormal
2061   Ветка default
2062     Возвращает EGLTFMaterialPropertyGroup::None
```

<a id="sym-197446"></a>

## FGLTFDelayedMaterialTask::CombinePixels

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 2067 · function

```
void FGLTFDelayedMaterialTask::CombinePixels(const TArray<FColor> & FirstPixels,const TArray<FColor> & SecondPixels,TArray<FColor> & OutPixels,CallbackType Callback)
```

AST · строки 2067–2100

```
2069 Объявляет — const int32 Count = FMath::Max(FirstPixels.Num(), SecondPixels.Num());
2070 Вызывает OutPixels.AddUninitialized(Count)
2072 Если (FirstPixels.Num() == 1)
2074   Объявляет — const FColor& FirstPixel = FirstPixels[0];
2075   Цикл — for (int32 Index = 0; Index < Count; ++Index)
2077     Объявляет — const FColor& SecondPixel = SecondPixels[Index];
2078     Записывает в OutPixels[Index] значение Callback(FirstPixel, SecondPixel)
2081 Иначе
2081   Если (SecondPixels.Num() == 1)
2083     Объявляет — const FColor& SecondPixel = SecondPixels[0];
2084     Цикл — for (int32 Index = 0; Index < Count; ++Index)
2086       Объявляет — const FColor& FirstPixel = FirstPixels[Index];
2087       Записывает в OutPixels[Index] значение Callback(FirstPixel, SecondPixel)
2090   Иначе
2092     Вызывает check(FirstPixels.Num() == SecondPixels.Num())
2093     Цикл — for (int32 Index = 0; Index < Count; ++Index)
2095       Объявляет — const FColor& FirstPixel = FirstPixels[Index];
2096       Объявляет — const FColor& SecondPixel = SecondPixels[Index];
2097       Записывает в OutPixels[Index] значение Callback(FirstPixel, SecondPixel)
```

<a id="sym-197447"></a>

## FGLTFDelayedMaterialTask::HandleGLTFImported

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.cpp, строка 2104 · function

```
bool FGLTFDelayedMaterialTask::HandleGLTFImported(const EMaterialShadingModel & UEMaterialShadingModel)
```

AST · строки 2104–2123

```
2106 Если (!Builder.ExportOptions->bExportUnlitMaterials)
2108   Возвращает false
2111 Объявляет — FGLTFImportMaterialMatchMakingHelper GLTFImportedProcesser(Builder, Material, *JsonMaterial);
2113 Если (!GLTFImportedProcesser.bIsGLTFImportedMaterial)
2115   Возвращает false
2118 Вызывает ApplyExportOptionsToShadingModel(JsonMaterial->ShadingModel, UEMaterialShadingModel)
2120 Вызывает GLTFImportedProcesser.Process()
2122 Возвращает true
```

<a id="sym-197448"></a>

## FGLTFDelayedMaterialTask::FGLTFDelayedMaterialTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 22 · function

```
FGLTFDelayedMaterialTask::FGLTFDelayedMaterialTask(FGLTFConvertBuilder & Builder,FGLTFUVOverlapChecker & UVOverlapChecker,FGLTFUVBoundsCalculator & UVBoundsCalculator,const UMaterialInterface * Material,const FGLTFMeshData * MeshData,FGLTFIndexArray & SectionIndices,FGLTFJsonMaterial * JsonMaterial)
```

AST · строки 22–32

```
23 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Material) , Builder(Builder) , UVOverlapChecker(UVOverlapChecker) , UVBoundsCalculator(UVBoundsCalculator) , Material(Material) , MeshData(MeshData) , SectionIndices(SectionIndices) , JsonMaterial(JsonMaterial)
31 Пустое тело функции.
```

<a id="sym-197449"></a>

## FGLTFDelayedMaterialTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 34 · function

```
FString FGLTFDelayedMaterialTask::GetName()
```

Возвращает результат Material->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Material->GetName()
```

<a id="sym-197450"></a>

## FGLTFDelayedMaterialTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 39 · prototype

```
void FGLTFDelayedMaterialTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197401)

<a id="sym-197451"></a>

## FGLTFDelayedMaterialTask::GetMaterialName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 51 · prototype

```
FString FGLTFDelayedMaterialTask::GetMaterialName() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197403)

<a id="sym-197452"></a>

## FGLTFDelayedMaterialTask::GetBakedTextureName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 52 · prototype

```
FString FGLTFDelayedMaterialTask::GetBakedTextureName(const FString & PropertyName) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197404)

<a id="sym-197453"></a>

## FGLTFDelayedMaterialTask::GetProxyParameters

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 54 · prototype

```
void FGLTFDelayedMaterialTask::GetProxyParameters(FGLTFJsonMaterial & OutMaterial) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197405)

<a id="sym-197454"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 55 · prototype

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const TGLTFProxyMaterialParameterInfo<float> & ParameterInfo,float & OutValue) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197406)

<a id="sym-197455"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 56 · prototype

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,FGLTFJsonColor3 & OutValue) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197407)

<a id="sym-197456"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 57 · prototype

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,FGLTFJsonColor4 & OutValue) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197408)

<a id="sym-197457"></a>

## FGLTFDelayedMaterialTask::GetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 58 · prototype

```
void FGLTFDelayedMaterialTask::GetProxyParameter(const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo,FGLTFJsonTextureInfo & OutValue) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197409)

<a id="sym-197458"></a>

## FGLTFDelayedMaterialTask::HasProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 61 · function

```
bool FGLTFDelayedMaterialTask::HasProxyParameter(const TGLTFProxyMaterialParameterInfo<ParameterType> & ParameterInfo) const
```

AST · строки 61–65

```
63 Объявляет — ParameterType Value;
64 Возвращает ParameterInfo.Get(Material, Value, true)
```

<a id="sym-197459"></a>

## FGLTFDelayedMaterialTask::ConvertShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 67 · prototype

```
void FGLTFDelayedMaterialTask::ConvertShadingModel(EMaterialShadingModel & UEShadingModel,EGLTFJsonShadingModel & OutGLTFShadingModel) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197410)

<a id="sym-197460"></a>

## FGLTFDelayedMaterialTask::ApplyExportOptionsToShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 68 · prototype

```
void FGLTFDelayedMaterialTask::ApplyExportOptionsToShadingModel(EGLTFJsonShadingModel & ShadingModel,const EMaterialShadingModel & UEMaterialShadingModel) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197411)

<a id="sym-197461"></a>

## FGLTFDelayedMaterialTask::ConvertAlphaMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 70 · prototype

```
void FGLTFDelayedMaterialTask::ConvertAlphaMode(EGLTFJsonAlphaMode & OutAlphaMode) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197412)

<a id="sym-197462"></a>

## FGLTFDelayedMaterialTask::TryGetBaseColorAndOpacity

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 75 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetBaseColorAndOpacity(FGLTFJsonPBRMetallicRoughness & OutPBRParams,const FMaterialPropertyEx & BaseColorProperty,const FMaterialPropertyEx & OpacityProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197413)

<a id="sym-197463"></a>

## FGLTFDelayedMaterialTask::TryGetMetallicAndRoughness

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 76 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetMetallicAndRoughness(FGLTFJsonPBRMetallicRoughness & OutPBRParams,const FMaterialPropertyEx & MetallicProperty,const FMaterialPropertyEx & RoughnessProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197415)

<a id="sym-197464"></a>

## FGLTFDelayedMaterialTask::TryGetClearCoatRoughness

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 77 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetClearCoatRoughness(FGLTFJsonClearCoatExtension & OutExtParams,const FMaterialPropertyEx & IntensityProperty,const FMaterialPropertyEx & RoughnessProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197417)

<a id="sym-197465"></a>

## FGLTFDelayedMaterialTask::TryGetEmissive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 78 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetEmissive(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & EmissiveProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197419)

<a id="sym-197466"></a>

## FGLTFDelayedMaterialTask::TryGetSpecular

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 79 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetSpecular(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & SpecularProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197420)

<a id="sym-197467"></a>

## FGLTFDelayedMaterialTask::TryGetRefraction

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 80 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetRefraction(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & RefractionProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197422)

<a id="sym-197468"></a>

## FGLTFDelayedMaterialTask::TryGetFuzzColorAndCloth

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 81 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetFuzzColorAndCloth(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & FuzzColorProperty,const FMaterialPropertyEx & ClothProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197423)

<a id="sym-197469"></a>

## FGLTFDelayedMaterialTask::TryGetTransmissionBaseColorAndOpacity

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 82 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetTransmissionBaseColorAndOpacity(FGLTFJsonMaterial & OutMaterial,const FMaterialPropertyEx & BaseColorProperty,const FMaterialPropertyEx & OpacityProperty)
```

[Разбор связанной реализации](symbols-0198.md#sym-197425)

<a id="sym-197470"></a>

## FGLTFDelayedMaterialTask::IsPropertyNonDefault

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 84 · prototype

```
bool FGLTFDelayedMaterialTask::IsPropertyNonDefault(const FMaterialPropertyEx & Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197427)

<a id="sym-197471"></a>

## FGLTFDelayedMaterialTask::TryGetConstantColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 85 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetConstantColor(FGLTFJsonColor3 & OutValue,const FMaterialPropertyEx & Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197428)

<a id="sym-197472"></a>

## FGLTFDelayedMaterialTask::TryGetConstantColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 86 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetConstantColor(FGLTFJsonColor4 & OutValue,const FMaterialPropertyEx & Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197429)

<a id="sym-197473"></a>

## FGLTFDelayedMaterialTask::TryGetConstantColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 87 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetConstantColor(FLinearColor & OutValue,const FMaterialPropertyEx & Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197430)

<a id="sym-197474"></a>

## FGLTFDelayedMaterialTask::TryGetConstantScalar

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 88 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetConstantScalar(float & OutValue,const FMaterialPropertyEx & Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197431)

<a id="sym-197475"></a>

## FGLTFDelayedMaterialTask::TryGetSourceTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 90 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetSourceTexture(FGLTFJsonTextureInfo & OutTexInfo,const FMaterialPropertyEx & Property,const TArray<FLinearColor> & AllowedMasks={}) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197432)

<a id="sym-197476"></a>

## FGLTFDelayedMaterialTask::TryGetSourceTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 91 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetSourceTexture(const UTexture2D * & OutTexture,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform,const FMaterialPropertyEx & Property,const TArray<FLinearColor> & AllowedMasks={}) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197433)

<a id="sym-197477"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 93 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,FGLTFJsonColor3 & OutConstant,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197434)

<a id="sym-197478"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 94 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,FGLTFJsonColor4 & OutConstant,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197435)

<a id="sym-197479"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 95 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,float & OutConstant,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197436)

<a id="sym-197480"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 96 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & OutTexInfo,const FMaterialPropertyEx & Property,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197437)

<a id="sym-197481"></a>

## FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 99 · prototype

```
bool FGLTFDelayedMaterialTask::TryGetBakedMaterialProperty(FGLTFJsonTextureInfo & Texture,float & Factor,const float & DefaultFactorValue,const FMaterialPropertyEx & Property,CallbackType Callback,const FString & TextureName=TEXT (""))
```

[Разбор связанной реализации](symbols-0198.md#sym-197438)

<a id="sym-197482"></a>

## FGLTFDelayedMaterialTask::BakeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 101 · prototype

```
FGLTFPropertyBakeOutput FGLTFDelayedMaterialTask::BakeMaterialProperty(const FMaterialPropertyEx & Property,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0198.md#sym-197440)

<a id="sym-197483"></a>

## FGLTFDelayedMaterialTask::BakeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 102 · prototype

```
FGLTFPropertyBakeOutput FGLTFDelayedMaterialTask::BakeMaterialProperty(const FMaterialPropertyEx & Property,int32 & OutTexCoord,FGLTFJsonTextureTransform & OutTransform,const FIntPoint & TextureSize,bool bFillAlpha)
```

[Разбор связанной реализации](symbols-0198.md#sym-197441)

<a id="sym-197484"></a>

## FGLTFDelayedMaterialTask::StoreBakedPropertyTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 104 · prototype

```
bool FGLTFDelayedMaterialTask::StoreBakedPropertyTexture(const FMaterialPropertyEx & Property,FGLTFJsonTextureInfo & OutTexInfo,FGLTFPropertyBakeOutput & PropertyBakeOutput,const FString & PropertyName) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197442)

<a id="sym-197485"></a>

## FGLTFDelayedMaterialTask::GetBakeSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 106 · prototype

```
FIntPoint FGLTFDelayedMaterialTask::GetBakeSize(const FMaterialPropertyEx & Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197443)

<a id="sym-197486"></a>

## FGLTFDelayedMaterialTask::GetBakeSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 107 · prototype

```
FIntPoint FGLTFDelayedMaterialTask::GetBakeSize(const FMaterialPropertyEx & PropertyA,const FMaterialPropertyEx & PropertyB) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197444)

<a id="sym-197487"></a>

## FGLTFDelayedMaterialTask::GetPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 109 · prototype

```
EGLTFMaterialPropertyGroup FGLTFDelayedMaterialTask::GetPropertyGroup(const FMaterialPropertyEx & Property)
```

[Разбор связанной реализации](symbols-0198.md#sym-197445)

<a id="sym-197488"></a>

## FGLTFDelayedMaterialTask::CombinePixels

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 112 · prototype

```
void FGLTFDelayedMaterialTask::CombinePixels(const TArray<FColor> & FirstPixels,const TArray<FColor> & SecondPixels,TArray<FColor> & OutPixels,CallbackType Callback)
```

[Разбор связанной реализации](symbols-0198.md#sym-197446)

<a id="sym-197489"></a>

## FGLTFDelayedMaterialTask::HandleGLTFImported

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMaterialTasks.h, строка 115 · prototype

```
bool FGLTFDelayedMaterialTask::HandleGLTFImported(const EMaterialShadingModel & UEMaterialShadingModel)
```

[Разбор связанной реализации](symbols-0198.md#sym-197447)

<a id="sym-197490"></a>

## __anonee5a33980111::CheckTangentVectors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 35 · function

```
void __anonee5a33980111::CheckTangentVectors(const void * SourceData,uint32 VertexCount,bool & bOutZeroNormals,bool & bOutZeroTangents)
```

AST · строки 35–52

```
37 Объявляет — bool bZeroNormals = false;
38 Объявляет — bool bZeroTangents = false;
40 Операция — typedef TStaticMeshVertexTangentDatum<VectorType> VertexTangentType;
41 Объявляет — const VertexTangentType* VertexTangents = static_cast<const VertexTangentType*>(SourceData);
43 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
45   Объявляет — const VertexTangentType& VertexTangent = VertexTangents[VertexIndex];
46   Обновляет bZeroNormals операцией |= с VertexTangent.TangentZ.ToFVector().IsNearlyZero()
47   Обновляет bZeroTangents операцией |= с VertexTangent.TangentX.ToFVector().IsNearlyZero()
50 Записывает в bOutZeroNormals значение bZeroNormals
51 Записывает в bOutZeroTangents значение bZeroTangents
```

<a id="sym-197491"></a>

## __anonee5a33980111::ValidateVertexBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 54 · function

```
void __anonee5a33980111::ValidateVertexBuffer(FGLTFConvertBuilder & Builder,const FStaticMeshVertexBuffer * VertexBuffer,const TCHAR * MeshName)
```

AST · строки 54–95

```
56 Если (VertexBuffer == nullptr)
58   Завершает вызов без значения
61 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetTangents(VertexBuffer);
62 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
64 Если (SourceData == nullptr)
66   Завершает вызов без значения
69 Объявляет — const uint32 VertexCount = VertexBuffer->GetNumVertices();
70 Объявляет — bool bZeroNormals;
71 Объявляет — bool bZeroTangents;
73 Если (VertexBuffer->GetUseHighPrecisionTangentBasis())
75   Вызывает CheckTangentVectors<FPackedRGBA16N>(SourceData, VertexCount, bZeroNormals, bZeroTangents)
77 Иначе
79   Вызывает CheckTangentVectors<FPackedNormal>(SourceData, VertexCount, bZeroNormals, bZeroTangents)
82 Если (bZeroNormals)
84   Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Mesh %s has some nearly zero-length normals which may not be supported in some glTF applications. Consider checking 'Recompute Normals' in the asset settings"), MeshName))
89 Если (bZeroTangents)
91   Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Mesh %s has some nearly zero-length tangents which may not be supported in some glTF applications. Consider checking 'Recompute Tangents' in the asset settings"), MeshName))
```

<a id="sym-197492"></a>

## __anonee5a33980111::HasVertexColors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 97 · function

```
bool __anonee5a33980111::HasVertexColors(const FColorVertexBuffer * VertexBuffer)
```

AST · строки 97–125

```
99 Если (VertexBuffer == nullptr)
101   Возвращает false
104 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetColors(VertexBuffer);
105 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
107 Если (SourceData == nullptr)
109   Возвращает false
112 Объявляет — const uint32 VertexCount = VertexBuffer->GetNumVertices();
113 Объявляет — const uint32 Stride = VertexBuffer->GetStride();
115 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; VertexIndex++)
117   Объявляет — const FColor& Color = *reinterpret_cast<const FColor*>(SourceData + Stride * VertexIndex);
118   Если (Color != FColor::White)
120     Возвращает true
124 Возвращает false
```

<a id="sym-197493"></a>

## __anonee5a33980111::DoesBufferHasZeroVector

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 128 · function

```
bool __anonee5a33980111::DoesBufferHasZeroVector(TArray<T> Buffer,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 128–140

```
130 Перебор — for (const T& Value : Buffer)
132   Если (FMath::Abs(Value.X) <= Tolerance && FMath::Abs(Value.Y) <= Tolerance && FMath::Abs(Value.Z) <= Tolerance)
136     Возвращает true
139 Возвращает false
```

<a id="sym-197494"></a>

## FGLTFDelayedStaticAndSplineMeshTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 143 · function

```
FString FGLTFDelayedStaticAndSplineMeshTask::GetName()
```

AST · строки 143–146

```
145 Возвращает StaticMeshComponent != nullptr ? FGLTFNameUtilities::GetName(StaticMeshComponent) : (SplineMeshComponent != nullptr ? FGLTFNameUtilities::GetName(SplineMeshComponent) : StaticMesh->GetName())
```

<a id="sym-197495"></a>

## FGLTFDelayedStaticAndSplineMeshTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 148 · function

```
void FGLTFDelayedStaticAndSplineMeshTask::Process()
```

AST с фрагментами · строки 148–187

```
150 Вызывает FGLTFMeshUtilities::FullyLoad(StaticMesh)
152 Объявляет — const UMeshComponent* MeshComponent = StaticMeshComponent != nullptr ? StaticMeshComponent : (SplineMeshComponent != nullptr ? SplineMeshComponent : nullptr);
154 Записывает в JsonMesh->Name значение MeshComponent != nullptr ? FGLTFNameUtilities::GetName(MeshComponent) : StaticMesh->GetName()
156 Объявляет — const TArray<FStaticMaterial>& MaterialSlots = FGLTFMeshUtilities::GetMaterials(StaticMesh);
158 Объявляет — const FGLTFMeshData* MeshData = Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::UseMeshData ? Builder.AddUniqueMeshData(StaticMesh, StaticMeshComponent, LODIndex) : nullptr;
161 Ветка препроцессора — #if WITH_EDITOR
162   Если (MeshData != nullptr)
164     Если (MeshData->Description.IsEmpty())
167       Записывает в MeshData значение nullptr
169     Иначе
169       Если (MeshData->BakeUsingTexCoord < 0)
172         Записывает в MeshData значение nullptr
177 Ветка препроцессора — #if WITH_EDITORONLY_DATA
178   Если (Builder.ExportOptions->bExportSourceModel)
180     Вызывает ProcessMeshDescription(MaterialSlots, MeshData)
182   Фрагмент с неоднозначным синтаксисом — else
185 Вызывает ProcessRenderData(MaterialSlots, MeshData)
```

<a id="sym-197496"></a>

## FGLTFDelayedStaticAndSplineMeshTask::ProcessMeshDescription

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 191 · function

```
void FGLTFDelayedStaticAndSplineMeshTask::ProcessMeshDescription(const TArray<FStaticMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

AST · строки 191–252

```
193 Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
195 Объявляет — using namespace UE::MeshParser;
197 Объявляет — FMeshDescriptionParser MeshDescriptionParser(MeshDescription, MaterialSlots);
199 Объявляет — constexpr bool bExportVertexSkinWeights_False = false;
200 Объявляет — constexpr bool bExportMorphTargets_False = false;
201 Объявляет — constexpr int32 SkeletonInfluenceCountPerGroup_4 = 4;
202 Объявляет — FExportConfigs ExportConfigs(bExportVertexSkinWeights_False, Builder.ExportOptions->bExportVertexColors, SplineMeshComponent, SkeletonInfluenceCountPerGroup_4, bExportMorphTargets_False);
204 Объявляет — TArray<FMeshPrimitiveDescription> MeshPrimitiveDescriptions;
205 Объявляет — TArray<FString> TargetNames;
206 Вызывает MeshDescriptionParser.Parse(MeshPrimitiveDescriptions, TargetNames, ExportConfigs)
208 Если (MeshPrimitiveDescriptions.Num() != JsonMesh->Primitives.Num())
210   Завершает вызов без значения
213 Объявляет — int32 PrimitiveIndex = 0;
214 Перебор — for (FMeshPrimitiveDescription& MeshPrimitiveDescription : MeshPrimitiveDescriptions)
216   Если (MeshPrimitiveDescription.IsEmpty())
218     Операция — PrimitiveIndex++
219     Переходит к следующей итерации — continue;
222   Объявляет — FGLTFJsonPrimitive& JsonPrimitive = JsonMesh->Primitives[PrimitiveIndex];
225   Записывает в JsonPrimitive.Indices значение Builder.AddUniqueIndexAccessor(MeshPrimitiveDescription.Indices, StaticMesh->GetName() + (MeshDescriptionParser.MeshDetails.NumberOfPrimitives > 1 ? (TEXT("_") + FString::FromInt(PrimitiveIndex)) : TEXT("")))
226   Записывает в JsonPrimitive.Attributes.Position значение Builder.AddUniquePositionAccessor(MeshPrimitiveDescription.Positions)
227   Если (!MeshPrimitiveDescription.VertexColors.IsEmpty())
227     Записывает в JsonPrimitive.Attributes.Color0 значение Builder.AddUniqueColorAccessor(MeshPrimitiveDescription.VertexColors)
228   Записывает в JsonPrimitive.Attributes.Normal значение Builder.AddUniqueNormalAccessor(MeshPrimitiveDescription.Normals)
229   Записывает в JsonPrimitive.Attributes.Tangent значение Builder.AddUniqueTangentAccessor(MeshPrimitiveDescription.Tangents)
230   Вызывает JsonPrimitive.Attributes.TexCoords.AddUninitialized(MeshDescriptionParser.MeshDetails.UVCount)
231   Цикл — for (size_t UVIndex = 0; UVIndex < MeshDescriptionParser.MeshDetails.UVCount; UVIndex++)
233     Записывает в JsonPrimitive.Attributes.TexCoords[UVIndex] значение Builder.AddUniqueUVAccessor(FGLTFUVArray(MeshPrimitiveDescription.UVs[UVIndex]))
236   Объявляет — const UMaterialInterface* Material = Materials.IsValidIndex(MeshPrimitiveDescription.MaterialIndex) ? Materials[MeshPrimitiveDescription.MaterialIndex] : MaterialSlots[MeshPrimitiveDescription.MaterialIndex].MaterialInterface;
237   Записывает в JsonPrimitive.Material значение Builder.AddUniqueMaterial(Material, MeshData, { MeshPrimitiveDescription.MaterialIndex })
240   Если (JsonPrimitive.Attributes.Position == nullptr)
242     Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export vertex positions related to material slot %d (%s) in static mesh %s"), 0, *JsonPrimitive.Material->Name, *JsonMesh->Name ))
250   Операция — PrimitiveIndex++
```

<a id="sym-197497"></a>

## FGLTFDelayedStaticAndSplineMeshTask::ProcessRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 255 · function

```
void FGLTFDelayedStaticAndSplineMeshTask::ProcessRenderData(const TArray<FStaticMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

AST · строки 255–362

```
257 Объявляет — const FStaticMeshLODResources& RenderData = FGLTFMeshUtilities::GetRenderData(StaticMesh, LODIndex);
259 Объявляет — const FPositionVertexBuffer& PositionBuffer = RenderData.VertexBuffers.PositionVertexBuffer;
260 Объявляет — const FStaticMeshVertexBuffer& VertexBuffer = RenderData.VertexBuffers.StaticMeshVertexBuffer;
261 Объявляет — const FColorVertexBuffer* ColorBuffer = &RenderData.VertexBuffers.ColorVertexBuffer;
263 Если (Builder.ExportOptions->bExportVertexColors && HasVertexColors(ColorBuffer))
265   Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Vertex colors in mesh %s will act as a multiplier for base color in glTF, regardless of material, which may produce undesirable results"), *StaticMesh->GetName()))
269 Иначе
271   Записывает в ColorBuffer значение nullptr
274 Если (StaticMeshComponent != nullptr && StaticMeshComponent->LODData.IsValidIndex(LODIndex))
276   Объявляет — const FStaticMeshComponentLODInfo& LODInfo = StaticMeshComponent->LODData[LODIndex];
277   Записывает в ColorBuffer значение LODInfo.OverrideVertexColors != nullptr ? LODInfo.OverrideVertexColors : ColorBuffer
279 Иначе
279   Если (SplineMeshComponent != nullptr && SplineMeshComponent->LODData.IsValidIndex(LODIndex))
281     Объявляет — const FStaticMeshComponentLODInfo& LODInfo = SplineMeshComponent->LODData[LODIndex];
282     Записывает в ColorBuffer значение LODInfo.OverrideVertexColors != nullptr ? LODInfo.OverrideVertexColors : ColorBuffer
285 Вызывает ValidateVertexBuffer(Builder, &VertexBuffer, *StaticMesh->GetName())
287 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialSlots.Num(); ++MaterialIndex)
289   Объявляет — const FGLTFIndexArray SectionIndices = FGLTFMeshUtilities::GetSectionIndices(RenderData, MaterialIndex);
290   Объявляет — const FGLTFMeshSection* ConvertedSection = MeshSectionConverter.GetOrAdd(StaticMesh, LODIndex, SectionIndices);
292   Объявляет — FGLTFJsonPrimitive& JsonPrimitive = JsonMesh->Primitives[MaterialIndex];
293   Записывает в JsonPrimitive.Indices значение Builder.AddUniqueIndexAccessor(ConvertedSection)
295   Если (!JsonPrimitive.Indices || JsonPrimitive.Indices->Count == 0)
298     Переходит к следующей итерации — continue;
301   Если (SplineMeshComponent)
304     Объявляет — FPositionVertexBuffer* TransformedPositionBuffer = new FPositionVertexBuffer();
306     Вызывает TransformedPositionBuffer->Init(PositionBuffer.GetNumVertices(), true)
308     Объявляет — const uint32 VertexCount = PositionBuffer.GetNumVertices();
309     Объявляет — const uint32 Stride = PositionBuffer.GetStride();
311     Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetPositions(&PositionBuffer);
312     Объявляет — const uint8* SourceData = SourceBuffer->GetData();
314     Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex, SourceData+=Stride)
316       Объявляет — FVector3f& VertexPosition = TransformedPositionBuffer->VertexPosition(VertexIndex);
317       Записывает в VertexPosition значение *reinterpret_cast<const FVector3f*>(SourceData)
319       Объявляет — const FTransform3f SliceTransform = FTransform3f(SplineMeshComponent->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(VertexPosition, SplineMeshComponent->ForwardAxis)));
320       Записывает в USplineMeshComponent::GetAxisValueRef(VertexPosition, SplineMeshComponent->ForwardAxis) значение 0
321       Записывает в VertexPosition значение SliceTransform.TransformPosition(VertexPosition)
324     Записывает в JsonPrimitive.Attributes.Position значение Builder.AddUniquePositionAccessor(ConvertedSection, TransformedPositionBuffer)
326   Иначе
328     Записывает в JsonPrimitive.Attributes.Position значение Builder.AddUniquePositionAccessor(ConvertedSection, &PositionBuffer)
331   Если (JsonPrimitive.Attributes.Position == nullptr)
333     Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export vertex positions related to material slot %d (%s) in static mesh %s"), MaterialIndex, *MaterialSlots[MaterialIndex].MaterialSlotName.ToString(), *ConvertedSection->ToString() ))
341   Если (ColorBuffer != nullptr)
343     Записывает в JsonPrimitive.Attributes.Color0 значение Builder.AddUniqueColorAccessor(ConvertedSection, ColorBuffer)
347   Записывает в JsonPrimitive.Attributes.Normal значение Builder.AddUniqueNormalAccessor(ConvertedSection, &VertexBuffer)
348   Записывает в JsonPrimitive.Attributes.Tangent значение Builder.AddUniqueTangentAccessor(ConvertedSection, &VertexBuffer)
350   Объявляет — const uint32 UVCount = VertexBuffer.GetNumTexCoords();
352   Вызывает JsonPrimitive.Attributes.TexCoords.AddUninitialized(UVCount)
354   Цикл — for (uint32 UVIndex = 0; UVIndex < UVCount; ++UVIndex)
356     Записывает в JsonPrimitive.Attributes.TexCoords[UVIndex] значение Builder.AddUniqueUVAccessor(ConvertedSection, &VertexBuffer, UVIndex)
359   Объявляет — const UMaterialInterface* Material = Materials[MaterialIndex];
360   Записывает в JsonPrimitive.Material значение Builder.AddUniqueMaterial(Material, MeshData, SectionIndices)
```

<a id="sym-197498"></a>

## FGLTFDelayedSkeletalMeshTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 365 · function

```
FString FGLTFDelayedSkeletalMeshTask::GetName()
```

AST · строки 365–368

```
367 Возвращает SkeletalMeshComponent != nullptr ? FGLTFNameUtilities::GetName(SkeletalMeshComponent) : SkeletalMesh->GetName()
```

<a id="sym-197499"></a>

## FGLTFDelayedSkeletalMeshTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 370 · function

```
void FGLTFDelayedSkeletalMeshTask::Process()
```

AST с фрагментами · строки 370–406

```
372 Вызывает FGLTFMeshUtilities::FullyLoad(SkeletalMesh)
373 Записывает в JsonMesh->Name значение SkeletalMeshComponent != nullptr ? FGLTFNameUtilities::GetName(SkeletalMeshComponent) : SkeletalMesh->GetName()
375 Объявляет — const FGLTFMeshData* MeshData = Builder.ExportOptions->BakeMaterialInputs == EGLTFMaterialBakeMode::UseMeshData ? Builder.AddUniqueMeshData(SkeletalMesh, SkeletalMeshComponent, LODIndex) : nullptr;
378 Ветка препроцессора — #if WITH_EDITOR
379   Если (MeshData != nullptr)
381     Если (MeshData->Description.IsEmpty())
384       Записывает в MeshData значение nullptr
386     Иначе
386       Если (MeshData->BakeUsingTexCoord < 0)
389         Записывает в MeshData значение nullptr
394 Объявляет — const TArray<FSkeletalMaterial>& MaterialSlots = FGLTFMeshUtilities::GetMaterials(SkeletalMesh);
396 Ветка препроцессора — #if WITH_EDITORONLY_DATA
397   Если (Builder.ExportOptions->bExportSourceModel)
399     Вызывает ProcessSourceModel(MaterialSlots, MeshData)
401   Фрагмент с неоднозначным синтаксисом — else
404 Вызывает ProcessRenderData(MaterialSlots, MeshData)
```

<a id="sym-197500"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessSourceModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 409 · function

```
void FGLTFDelayedSkeletalMeshTask::ProcessSourceModel(const TArray<FSkeletalMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

AST · строки 409–500

```
411 Если (SkeletalMesh->GetNumSourceModels() < LODIndex)
413   Завершает вызов без значения
415 Объявляет — const FSkeletalMeshSourceModel& MeshSourceModel = SkeletalMesh->GetSourceModel(LODIndex);
416 Объявляет — const FMeshDescription* MeshDescription = MeshSourceModel.GetMeshDescription();
418 Объявляет — using namespace UE::MeshParser;
420 Объявляет — FMeshDescriptionParser MeshDescriptionParser(MeshDescription, MaterialSlots);
422 Объявляет — constexpr bool bExportVertexSkinWeights_True = true;
423 Объявляет — constexpr int32 SkeletonInfluenceCountPerGroup_4 = 4;
424 Объявляет — FExportConfigs ExportConfigs(bExportVertexSkinWeights_True, Builder.ExportOptions->bExportVertexColors, nullptr, SkeletonInfluenceCountPerGroup_4, Builder.ExportOptions->bExportMorphTargets);
427 Объявляет — TArray<FMeshPrimitiveDescription> MeshPrimitiveDescriptions;
428 Вызывает MeshDescriptionParser.Parse(MeshPrimitiveDescriptions, JsonMesh->TargetNames, ExportConfigs)
430 Если (MeshPrimitiveDescriptions.Num() != JsonMesh->Primitives.Num())
432   Завершает вызов без значения
435 Объявляет — int32 PrimitiveIndex = 0;
436 Перебор — for (FMeshPrimitiveDescription& MeshPrimitiveDescription : MeshPrimitiveDescriptions)
438   Если (MeshPrimitiveDescription.IsEmpty())
440     Операция — PrimitiveIndex++
441     Переходит к следующей итерации — continue;
444   Объявляет — FGLTFJsonPrimitive& JsonPrimitive = JsonMesh->Primitives[PrimitiveIndex];
447   Записывает в JsonPrimitive.Indices значение Builder.AddUniqueIndexAccessor(MeshPrimitiveDescription.Indices, SkeletalMesh->GetName() + (MeshDescriptionParser.MeshDetails.NumberOfPrimitives > 1 ? (TEXT("_") + FString::FromInt(PrimitiveIndex)) : TEXT("")))
448   Записывает в JsonPrimitive.Attributes.Position значение Builder.AddUniquePositionAccessor(MeshPrimitiveDescription.Positions)
449   Если (!MeshPrimitiveDescription.VertexColors.IsEmpty())
449     Записывает в JsonPrimitive.Attributes.Color0 значение Builder.AddUniqueColorAccessor(MeshPrimitiveDescription.VertexColors)
450   Записывает в JsonPrimitive.Attributes.Normal значение Builder.AddUniqueNormalAccessor(MeshPrimitiveDescription.Normals)
451   Записывает в JsonPrimitive.Attributes.Tangent значение Builder.AddUniqueTangentAccessor(MeshPrimitiveDescription.Tangents)
452   Вызывает JsonPrimitive.Attributes.TexCoords.AddUninitialized(MeshDescriptionParser.MeshDetails.UVCount)
453   Цикл — for (size_t UVIndex = 0; UVIndex < MeshDescriptionParser.MeshDetails.UVCount; UVIndex++)
455     Записывает в JsonPrimitive.Attributes.TexCoords[UVIndex] значение Builder.AddUniqueUVAccessor(MeshPrimitiveDescription.UVs[UVIndex])
458   Перебор — for (FPrimitiveTargetDescription& PrimitiveTargetDescription : MeshPrimitiveDescription.Targets)
460     Если (PrimitiveTargetDescription.bHasPositions || PrimitiveTargetDescription.bHasNormals)
462       Объявляет — FGLTFJsonTarget& JSONMorphTarget = JsonPrimitive.Targets.AddDefaulted_GetRef();
463       Если (PrimitiveTargetDescription.bHasPositions)
463         Записывает в JSONMorphTarget.Position значение Builder.AddUniquePositionAccessor(PrimitiveTargetDescription.Positions)
464       Если (PrimitiveTargetDescription.bHasNormals)
464         Записывает в JSONMorphTarget.Normal значение Builder.AddUniqueNormalAccessor(PrimitiveTargetDescription.Normals, false)
468   Если (Builder.ExportOptions->bExportVertexSkinWeights)
470     Объявляет — int32 GroupCount = MeshPrimitiveDescription.JointInfluences.Num();
471     Если (GroupCount == MeshPrimitiveDescription.JointWeights.Num())
473       Вызывает JsonPrimitive.Attributes.Joints.AddUninitialized(GroupCount)
474       Вызывает JsonPrimitive.Attributes.Weights.AddUninitialized(GroupCount)
475       Цикл — for (size_t GroupCountIndex = 0; GroupCountIndex < GroupCount; GroupCountIndex++)
477         Записывает в JsonPrimitive.Attributes.Joints[GroupCountIndex] значение Builder.AddUniqueJointAccessor(MeshPrimitiveDescription.JointInfluences[GroupCountIndex])
478         Записывает в JsonPrimitive.Attributes.Weights[GroupCountIndex] значение Builder.AddUniqueWeightAccessor(MeshPrimitiveDescription.JointWeights[GroupCountIndex])
484   Объявляет — const UMaterialInterface* Material = Materials.IsValidIndex(MeshPrimitiveDescription.MaterialIndex) ? Materials[MeshPrimitiveDescription.MaterialIndex] : MaterialSlots[MeshPrimitiveDescription.MaterialIndex].MaterialInterface;
485   Записывает в JsonPrimitive.Material значение Builder.AddUniqueMaterial(Material, MeshData, { MeshPrimitiveDescription.MaterialIndex })
488   Если (JsonPrimitive.Attributes.Position == nullptr)
490     Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export vertex positions related to material slot %d (%s) in static mesh %s"), 0, *JsonPrimitive.Material->Name, *JsonMesh->Name ))
498   Операция — PrimitiveIndex++
```

<a id="sym-197501"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 503 · function

```
void FGLTFDelayedSkeletalMeshTask::ProcessRenderData(const TArray<FSkeletalMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

AST · строки 503–651

```
505 Объявляет — const FSkeletalMeshLODRenderData& RenderData = FGLTFMeshUtilities::GetRenderData(SkeletalMesh, LODIndex);
506 Объявляет — const FPositionVertexBuffer& PositionBuffer = RenderData.StaticVertexBuffers.PositionVertexBuffer;
507 Объявляет — const FStaticMeshVertexBuffer& VertexBuffer = RenderData.StaticVertexBuffers.StaticMeshVertexBuffer;
508 Объявляет — const FColorVertexBuffer* ColorBuffer = &RenderData.StaticVertexBuffers.ColorVertexBuffer;
509 Объявляет — const FSkinWeightVertexBuffer* SkinWeightBuffer = RenderData.GetSkinWeightVertexBuffer();
513 Если (Builder.ExportOptions->bExportVertexColors && HasVertexColors(ColorBuffer))
515   Вызывает Builder.LogSuggestion(FString::Printf( TEXT("Vertex colors in mesh %s will act as a multiplier for base color in glTF, regardless of material, which may produce undesirable results"), *SkeletalMesh->GetName()))
519 Иначе
521   Записывает в ColorBuffer значение nullptr
524 Если (SkeletalMeshComponent != nullptr && SkeletalMeshComponent->LODInfo.IsValidIndex(LODIndex))
526   Объявляет — const FSkelMeshComponentLODInfo& LODInfo = SkeletalMeshComponent->LODInfo[LODIndex];
527   Записывает в ColorBuffer значение LODInfo.OverrideVertexColors != nullptr ? LODInfo.OverrideVertexColors : ColorBuffer
528   Записывает в SkinWeightBuffer значение LODInfo.OverrideSkinWeights != nullptr ? LODInfo.OverrideSkinWeights : SkinWeightBuffer
531 Вызывает ValidateVertexBuffer(Builder, &VertexBuffer, *SkeletalMesh->GetName())
533 Объявляет — const int32 MaterialCount = MaterialSlots.Num();
535 Операция — struct FTargetDeltas { TMap<uint32, FVector3f> Deltas; bool bIsValid = false; void Add(const uint32 VertexIndex, const FVector3f& Delta) { Deltas.Add(VertexIndex, Delta); } void GenerateIsValid() { bIsValid = Deltas.Num() && !Algo::AllOf(Deltas, [](const TPair<uint32, FVector3f>& Element) { return Element.Value.IsZero(); }); } }
553 Объявляет — TArray<FTargetDeltas> MorphTargetsPositions;
554 Объявляет — TArray<FTargetDeltas> MorphTargetsNormals;
556 Если (Builder.ExportOptions->bExportMorphTargets)
558   Объявляет — const TArray<TObjectPtr<UMorphTarget>>& MorphTargetObjectPtrs = SkeletalMesh->GetMorphTargets();
559   Перебор — for (const TObjectPtr<UMorphTarget>& MorphTargetObjectPtr : MorphTargetObjectPtrs)
561     Объявляет — const UMorphTarget* MorphTarget = MorphTargetObjectPtr;
563     Объявляет — FTargetDeltas& PositionsDeltas = MorphTargetsPositions.AddDefaulted_GetRef();
564     Объявляет — FTargetDeltas& NormalsDeltas = MorphTargetsNormals.AddDefaulted_GetRef();
566     Цикл — for (FMorphTargetDeltaIterator DeltaIt = MorphTarget->GetDeltaIteratorForLOD(LODIndex); !DeltaIt.AtEnd(); ++DeltaIt)
568       Вызывает PositionsDeltas.Add(DeltaIt->SourceIdx, DeltaIt->PositionDelta)
569       Вызывает NormalsDeltas.Add(DeltaIt->SourceIdx, DeltaIt->TangentZDelta)
572     Вызывает PositionsDeltas.GenerateIsValid()
573     Вызывает NormalsDeltas.GenerateIsValid()
577 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
579   Объявляет — const FGLTFIndexArray SectionIndices = FGLTFMeshUtilities::GetSectionIndices(RenderData, MaterialIndex);
580   Объявляет — const FGLTFMeshSection* ConvertedSection = MeshSectionConverter.GetOrAdd(SkeletalMesh, LODIndex, SectionIndices);
582   Объявляет — FGLTFJsonPrimitive& JsonPrimitive = JsonMesh->Primitives[MaterialIndex];
583   Записывает в JsonPrimitive.Indices значение Builder.AddUniqueIndexAccessor(ConvertedSection)
585   Записывает в JsonPrimitive.Attributes.Position значение Builder.AddUniquePositionAccessor(ConvertedSection, &PositionBuffer)
586   Если (JsonPrimitive.Attributes.Position == nullptr)
588     Вызывает Builder.LogError( FString::Printf(TEXT("Failed to export vertex positions related to material slot %d (%s) in skeletal mesh %s"), MaterialIndex, *MaterialSlots[MaterialIndex].MaterialSlotName.ToString(), *ConvertedSection->ToString() ))
596   Объявляет — const bool bHighPrecision = VertexBuffer.GetUseHighPrecisionTangentBasis();
598   Если (MorphTargetsPositions.Num() > 0)
600     Вызывает JsonPrimitive.Targets.Reserve(MorphTargetsPositions.Num())
602     Цикл — for (size_t TargetCounter = 0; TargetCounter < MorphTargetsPositions.Num(); TargetCounter++)
604       Объявляет — FTargetDeltas& PositionsDeltas = MorphTargetsPositions[TargetCounter];
605       Объявляет — FTargetDeltas& NormalsDeltas = MorphTargetsNormals[TargetCounter];
607       Если (PositionsDeltas.bIsValid || NormalsDeltas.bIsValid)
609         Объявляет — FGLTFJsonTarget& JSONMorphTarget = JsonPrimitive.Targets.AddDefaulted_GetRef();
610         Если (PositionsDeltas.bIsValid)
610           Записывает в JSONMorphTarget.Position значение Builder.AddUniquePositionDeltaAccessor(ConvertedSection, &PositionsDeltas.Deltas)
611         Если (NormalsDeltas.bIsValid)
611           Записывает в JSONMorphTarget.Normal значение Builder.AddUniqueNormalDeltaAccessor(ConvertedSection, &NormalsDeltas.Deltas, bHighPrecision)
616   Если (ColorBuffer != nullptr)
618     Записывает в JsonPrimitive.Attributes.Color0 значение Builder.AddUniqueColorAccessor(ConvertedSection, ColorBuffer)
622   Записывает в JsonPrimitive.Attributes.Normal значение Builder.AddUniqueNormalAccessor(ConvertedSection, &VertexBuffer)
623   Записывает в JsonPrimitive.Attributes.Tangent значение Builder.AddUniqueTangentAccessor(ConvertedSection, &VertexBuffer)
625   Объявляет — const uint32 UVCount = VertexBuffer.GetNumTexCoords();
627   Вызывает JsonPrimitive.Attributes.TexCoords.AddUninitialized(UVCount)
629   Цикл — for (uint32 UVIndex = 0; UVIndex < UVCount; ++UVIndex)
631     Записывает в JsonPrimitive.Attributes.TexCoords[UVIndex] значение Builder.AddUniqueUVAccessor(ConvertedSection, &VertexBuffer, UVIndex)
634   Если (Builder.ExportOptions->bExportVertexSkinWeights)
636     Объявляет — const uint32 GroupCount = (SkinWeightBuffer->GetMaxBoneInfluences() + 3) / 4;
638     Вызывает JsonPrimitive.Attributes.Joints.AddUninitialized(GroupCount)
639     Вызывает JsonPrimitive.Attributes.Weights.AddUninitialized(GroupCount)
641     Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
643       Записывает в JsonPrimitive.Attributes.Joints[GroupIndex] значение Builder.AddUniqueJointAccessor(ConvertedSection, SkinWeightBuffer, GroupIndex * 4)
644       Записывает в JsonPrimitive.Attributes.Weights[GroupIndex] значение Builder.AddUniqueWeightAccessor(ConvertedSection, SkinWeightBuffer, GroupIndex * 4)
648   Объявляет — const UMaterialInterface* Material = Materials[MaterialIndex];
649   Записывает в JsonPrimitive.Material значение Builder.AddUniqueMaterial(Material, MeshData, SectionIndices)
```

<a id="sym-197502"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessRenderData::FTargetDeltas::Add

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 540 · function

```
void FGLTFDelayedSkeletalMeshTask::ProcessRenderData::FTargetDeltas::Add(const uint32 VertexIndex,const FVector3f & Delta)
```

Передаёт управление Deltas.Add с аргументами VertexIndex, Delta. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает Deltas.Add(VertexIndex, Delta)
```

<a id="sym-197503"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessRenderData::FTargetDeltas::GenerateIsValid

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 545 · function

```
void FGLTFDelayedSkeletalMeshTask::ProcessRenderData::FTargetDeltas::GenerateIsValid()
```

AST · строки 545–550

```
547 Записывает в bIsValid значение Deltas.Num() && !Algo::AllOf(Deltas, [](const TPair<uint32, FVector3f>& Element) { return Element.Value.IsZero(); })
```

<a id="sym-197504"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessRenderData::FTargetDeltas::GenerateIsValid::__anonee5a33980202

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 547 · function

```
FGLTFDelayedSkeletalMeshTask::ProcessRenderData::FTargetDeltas::GenerateIsValid::__anonee5a33980202(const TPair<uint32, FVector3f>& Element)
```

Лямбда AST · строки 547–549

```
547 Захват лямбды — []
548 Возвращает Element.Value.IsZero()
```

<a id="sym-197505"></a>

## FGLTFDelayedLandscapeTask::FGLTFDelayedLandscapeTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 654 · function

```
FGLTFDelayedLandscapeTask::FGLTFDelayedLandscapeTask(FGLTFConvertBuilder & Builder,const ULandscapeComponent & LandscapeComponent,FGLTFJsonMesh * JsonMesh,const UMaterialInterface & LandscapeMaterial)
```

AST · строки 654–661

```
655 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Mesh) , Builder(Builder) , LandscapeComponent(LandscapeComponent) , JsonMesh(JsonMesh) , LandscapeMaterial(LandscapeMaterial)
660 Пустое тело функции.
```

<a id="sym-197506"></a>

## FGLTFDelayedLandscapeTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 663 · function

```
FString FGLTFDelayedLandscapeTask::GetName()
```

Возвращает результат LandscapeComponent.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает LandscapeComponent.GetName()
```

<a id="sym-197507"></a>

## FGLTFDelayedLandscapeTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.cpp, строка 668 · function

```
void FGLTFDelayedLandscapeTask::Process()
```

AST · строки 668–776

```
670 Объявляет — const ALandscapeProxy* Landscape = Cast<ALandscapeProxy>(LandscapeComponent.GetOwner());
671 Записывает в JsonMesh->Name значение LandscapeComponent.GetName()
673 Объявляет — int32 MinX = MAX_int32, MinY = MAX_int32;
674 Объявляет — int32 MaxX = MIN_int32, MaxY = MIN_int32;
677 Объявляет — int32 ExportLOD = 0;
678 Ветка препроцессора — #if WITH_EDITOR
679   Записывает в ExportLOD значение Landscape->ExportLOD
681 Объявляет — const int32 ComponentSizeQuads = ((Landscape->ComponentSizeQuads + 1) >> ExportLOD) - 1;
682 Объявляет — const float ScaleFactor = (float)Landscape->ComponentSizeQuads / (float)ComponentSizeQuads;
683 Объявляет — const int32 VertexCount = FMath::Square(ComponentSizeQuads + 1);
684 Объявляет — const int32 TriangleCount = FMath::Square(ComponentSizeQuads) * 2;
686 Объявляет — FGLTFIndexArray Indices;
687 Объявляет — FGLTFPositionArray PositionBuffer;
688 Объявляет — FGLTFColorArray VertexColorBuffer;
689 Объявляет — FGLTFNormalArray Normals;
690 Объявляет — FGLTFTangentArray Tangents;
691 Объявляет — FGLTFUVArray UV;
693 Вызывает Indices.Reserve(FMath::Square(ComponentSizeQuads) * 2 * 3)
694 Вызывает PositionBuffer.SetNumZeroed(VertexCount)
695 Вызывает VertexColorBuffer.SetNumZeroed(VertexCount)
696 Вызывает Normals.SetNumZeroed(VertexCount)
697 Вызывает Tangents.SetNumZeroed(VertexCount)
698 Вызывает UV.SetNumZeroed(VertexCount)
700 Объявляет — FGLTFJsonPrimitive& JsonPrimitive = JsonMesh->Primitives[0];
701 Объявляет — TArray<uint8> VisibilityData;
702 Вызывает VisibilityData.SetNumZeroed(VertexCount)
704 Объявляет — int OffsetX = Landscape->GetSectionBase().X;
705 Объявляет — int OffsetY = Landscape->GetSectionBase().Y;
707 Объявляет — FGLTFLandscapeComponentDataInterface CDI(LandscapeComponent, ExportLOD);
709 Объявляет — TArray<uint8> CompVisData;
710 Объявляет — const TArray<FWeightmapLayerAllocationInfo>& ComponentWeightmapLayerAllocations = LandscapeComponent.GetWeightmapLayerAllocations();
712 Цикл — for (int32 AllocIdx = 0; AllocIdx < ComponentWeightmapLayerAllocations.Num(); AllocIdx++)
714   Объявляет — const FWeightmapLayerAllocationInfo& AllocInfo = ComponentWeightmapLayerAllocations[AllocIdx];
718   Объявляет — FString LayerName = AllocInfo.LayerInfo->GetLayerName().ToString();
719   Если (LayerName == TEXT("__LANDSCAPE_VISIBILITY__"))
721     Вызывает CDI.GetWeightmapTextureData(AllocInfo.LayerInfo, CompVisData)
725 Если (CompVisData.Num() > 0)
727   Цикл — for (int32 i = 0; i < VertexCount; ++i)
729     Записывает в VisibilityData[i] значение CompVisData[CDI.VertexIndexToTexel(i)]
733 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; VertexIndex++)
735   Объявляет — int32 VertX, VertY;
736   Вызывает CDI.VertexIndexToXY(VertexIndex, VertX, VertY)
738   Объявляет — FVector3f Position;
739   Объявляет — FVector3f Normal;
740   Объявляет — FVector2f UVElement;
741   Вызывает CDI.GetPositionNormalUV(VertX, VertY, Position, Normal, UVElement)
743   Записывает в PositionBuffer[VertexIndex] значение Position
744   Записывает в Normals[VertexIndex] значение Normal
745   Записывает в UV[VertexIndex] значение UVElement
748 Объявляет — const int32 VisThreshold = 170;
750 Цикл — for (int32 Y = 0; Y < ComponentSizeQuads; Y++)
752   Цикл — for (int32 X = 0; X < ComponentSizeQuads; X++)
754     Если (VisibilityData[Y * (ComponentSizeQuads + 1) + X] < VisThreshold)
756       Вызывает Indices.Push((X + 0) + (Y + 0) * (ComponentSizeQuads + 1))
757       Вызывает Indices.Push((X + 1) + (Y + 1) * (ComponentSizeQuads + 1))
758       Вызывает Indices.Push((X + 1) + (Y + 0) * (ComponentSizeQuads + 1))
760       Вызывает Indices.Push((X + 0) + (Y + 0) * (ComponentSizeQuads + 1))
761       Вызывает Indices.Push((X + 0) + (Y + 1) * (ComponentSizeQuads + 1))
762       Вызывает Indices.Push((X + 1) + (Y + 1) * (ComponentSizeQuads + 1))
767 Если (Indices.Num())
769   Записывает в JsonPrimitive.Attributes.Position значение Builder.AddUniquePositionAccessor(PositionBuffer)
770   Записывает в JsonPrimitive.Attributes.Normal значение Builder.AddUniqueNormalAccessor(Normals)
771   Вызывает JsonPrimitive.Attributes.TexCoords.AddUninitialized(1)
772   Записывает в JsonPrimitive.Attributes.TexCoords[0] значение Builder.AddUniqueUVAccessor(UV)
773   Записывает в JsonPrimitive.Indices значение Builder.AddUniqueIndexAccessor(Indices, JsonMesh->Name)
774   Записывает в JsonPrimitive.Material значение Builder.AddUniqueMaterial(&LandscapeMaterial)
```

<a id="sym-197508"></a>

## FGLTFDelayedStaticAndSplineMeshTask::FGLTFDelayedStaticAndSplineMeshTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 19 · function

```
FGLTFDelayedStaticAndSplineMeshTask::FGLTFDelayedStaticAndSplineMeshTask(FGLTFConvertBuilder & Builder,FGLTFStaticMeshSectionConverter & MeshSectionConverter,const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,const USplineMeshComponent * SplineMeshComponent,FGLTFMaterialArray & Materials,int32 LODIndex,FGLTFJsonMesh * JsonMesh)
```

AST · строки 19–32

```
22 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Mesh) , Builder(Builder) , MeshSectionConverter(MeshSectionConverter) , StaticMesh(StaticMesh) , StaticMeshComponent(StaticMeshComponent) , SplineMeshComponent(SplineMeshComponent) , Materials(Materials) , LODIndex(LODIndex) , JsonMesh(JsonMesh)
31 Пустое тело функции.
```

<a id="sym-197509"></a>

## FGLTFDelayedStaticAndSplineMeshTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 34 · prototype

```
FString FGLTFDelayedStaticAndSplineMeshTask::GetName()
```

[Разбор связанной реализации](symbols-0198.md#sym-197494)

<a id="sym-197510"></a>

## FGLTFDelayedStaticAndSplineMeshTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 36 · prototype

```
void FGLTFDelayedStaticAndSplineMeshTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197495)

<a id="sym-197511"></a>

## FGLTFDelayedStaticAndSplineMeshTask::ProcessMeshDescription

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 40 · prototype

```
void FGLTFDelayedStaticAndSplineMeshTask::ProcessMeshDescription(const TArray<FStaticMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

[Разбор связанной реализации](symbols-0198.md#sym-197496)

<a id="sym-197512"></a>

## FGLTFDelayedStaticAndSplineMeshTask::ProcessRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 42 · prototype

```
void FGLTFDelayedStaticAndSplineMeshTask::ProcessRenderData(const TArray<FStaticMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

[Разбор связанной реализации](symbols-0198.md#sym-197497)

<a id="sym-197513"></a>

## FGLTFDelayedStaticMeshTask::FGLTFDelayedStaticMeshTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 58 · function

```
FGLTFDelayedStaticMeshTask::FGLTFDelayedStaticMeshTask(FGLTFConvertBuilder & Builder,FGLTFStaticMeshSectionConverter & MeshSectionConverter,const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,FGLTFMaterialArray & Materials,int32 LODIndex,FGLTFJsonMesh * JsonMesh)
```

AST · строки 58–61

```
59 Инициализирует — : FGLTFDelayedStaticAndSplineMeshTask(Builder, MeshSectionConverter, StaticMesh, StaticMeshComponent, nullptr, Materials, LODIndex, JsonMesh)
60 Пустое тело функции.
```

<a id="sym-197514"></a>

## FGLTFDelayedSplineMeshTask::FGLTFDelayedSplineMeshTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 68 · function

```
FGLTFDelayedSplineMeshTask::FGLTFDelayedSplineMeshTask(FGLTFConvertBuilder & Builder,FGLTFStaticMeshSectionConverter & MeshSectionConverter,const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,FGLTFMaterialArray & Materials,int32 LODIndex,FGLTFJsonMesh * JsonMesh)
```

AST · строки 68–71

```
69 Инициализирует — : FGLTFDelayedStaticAndSplineMeshTask(Builder, MeshSectionConverter, StaticMesh, nullptr, SplineMeshComponent, Materials, LODIndex, JsonMesh)
70 Пустое тело функции.
```

<a id="sym-197515"></a>

## FGLTFDelayedSkeletalMeshTask::FGLTFDelayedSkeletalMeshTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 78 · function

```
FGLTFDelayedSkeletalMeshTask::FGLTFDelayedSkeletalMeshTask(FGLTFConvertBuilder & Builder,FGLTFSkeletalMeshSectionConverter & MeshSectionConverter,const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,FGLTFMaterialArray & Materials,int32 LODIndex,FGLTFJsonMesh * JsonMesh)
```

AST · строки 78–88

```
79 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Mesh) , Builder(Builder) , MeshSectionConverter(MeshSectionConverter) , SkeletalMesh(SkeletalMesh) , SkeletalMeshComponent(SkeletalMeshComponent) , Materials(Materials) , LODIndex(LODIndex) , JsonMesh(JsonMesh)
87 Пустое тело функции.
```

<a id="sym-197516"></a>

## FGLTFDelayedSkeletalMeshTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 90 · prototype

```
FString FGLTFDelayedSkeletalMeshTask::GetName()
```

[Разбор связанной реализации](symbols-0198.md#sym-197498)

<a id="sym-197517"></a>

## FGLTFDelayedSkeletalMeshTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 92 · prototype

```
void FGLTFDelayedSkeletalMeshTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197499)

<a id="sym-197518"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessSourceModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 96 · prototype

```
void FGLTFDelayedSkeletalMeshTask::ProcessSourceModel(const TArray<FSkeletalMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

[Разбор связанной реализации](symbols-0198.md#sym-197500)

<a id="sym-197519"></a>

## FGLTFDelayedSkeletalMeshTask::ProcessRenderData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 98 · prototype

```
void FGLTFDelayedSkeletalMeshTask::ProcessRenderData(const TArray<FSkeletalMaterial> & MaterialSlots,const FGLTFMeshData * MeshData)
```

[Разбор связанной реализации](symbols-0198.md#sym-197501)

<a id="sym-197520"></a>

## FGLTFDelayedLandscapeTask::FGLTFDelayedLandscapeTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 113 · prototype

```
FGLTFDelayedLandscapeTask::FGLTFDelayedLandscapeTask(FGLTFConvertBuilder & Builder,const ULandscapeComponent & LandscapeComponent,FGLTFJsonMesh * JsonMesh,const UMaterialInterface & LandscapeMaterial)
```

[Разбор связанной реализации](symbols-0198.md#sym-197505)

<a id="sym-197521"></a>

## FGLTFDelayedLandscapeTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 115 · prototype

```
FString FGLTFDelayedLandscapeTask::GetName()
```

[Разбор связанной реализации](symbols-0198.md#sym-197506)

<a id="sym-197522"></a>

## FGLTFDelayedLandscapeTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedMeshTasks.h, строка 117 · prototype

```
void FGLTFDelayedLandscapeTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197507)

<a id="sym-197523"></a>

## FGLTFDelayedTexture2DTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.cpp, строка 11 · function

```
FString FGLTFDelayedTexture2DTask::GetName()
```

AST · строки 11–18

```
13 Если (!Texture2D)
15   Возвращает TEXT("")
17 Возвращает Texture2D->GetName()
```

<a id="sym-197524"></a>

## FGLTFDelayedTexture2DTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.cpp, строка 20 · function

```
void FGLTFDelayedTexture2DTask::Process()
```

AST · строки 20–60

```
22 Вызывает FGLTFTextureUtilities::FullyLoad(Texture2D)
23 Вызывает Texture2D->GetName(JsonTexture->Name)
25 Объявляет — const bool bFromSRGB = Texture2D->SRGB;
26 Если (bFromSRGB != bToSRGB)
28   Обновляет JsonTexture->Name операцией += с bToSRGB ? TEXT("_sRGB") : TEXT("_Linear")
31 Объявляет — const FIntPoint Size = FGLTFTextureUtilities::GetInGameSize(Texture2D);
32 Объявляет — UTextureRenderTarget2D* RenderTarget = FGLTFTextureUtilities::CreateRenderTarget(Size, false);
35 Вызывает FGLTFTextureUtilities::DrawTexture(RenderTarget, Texture2D)
37 Объявляет — TGLTFSharedArray<FColor> Pixels;
38 Если (!FGLTFTextureUtilities::ReadPixels(RenderTarget, *Pixels))
40   Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to read pixels for 2D texture %s"), *JsonTexture->Name))
41   Завершает вызов без значения
44 Если (Builder.ExportOptions->bAdjustNormalmaps && Texture2D->IsNormalMap())
47   Вызывает FGLTFTextureUtilities::FlipGreenChannel(*Pixels)
50 Вызывает FGLTFTextureUtilities::TransformColorSpace(*Pixels, bFromSRGB, bToSRGB)
52 Объявляет — const bool bIgnoreAlpha = FGLTFTextureUtilities::IsAlphaless(Texture2D->GetPixelFormat());
54 Записывает в JsonTexture->Source значение Builder.AddUniqueImage(Pixels, Size, bIgnoreAlpha, JsonTexture->Name)
56 Если (TextureAddressX == TextureAddress::TA_MAX)
56   Записывает в TextureAddressX значение Texture2D->GetTextureAddressX()
57 Если (TextureAddressY == TextureAddress::TA_MAX)
57   Записывает в TextureAddressY значение Texture2D->GetTextureAddressX()
59 Записывает в JsonTexture->Sampler значение Builder.AddUniqueSampler(TextureAddressX, TextureAddressY, Texture2D->Filter, Texture2D->LODGroup)
```

<a id="sym-197525"></a>

## FGLTFDelayedTextureRenderTarget2DTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.cpp, строка 62 · function

```
FString FGLTFDelayedTextureRenderTarget2DTask::GetName()
```

AST · строки 62–69

```
64 Если (!RenderTarget2D)
66   Возвращает TEXT("")
68 Возвращает RenderTarget2D->GetName()
```

<a id="sym-197526"></a>

## FGLTFDelayedTextureRenderTarget2DTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.cpp, строка 71 · function

```
void FGLTFDelayedTextureRenderTarget2DTask::Process()
```

AST · строки 71–96

```
73 Вызывает FGLTFTextureUtilities::FullyLoad(RenderTarget2D)
74 Вызывает RenderTarget2D->GetName(JsonTexture->Name)
76 Объявляет — const bool bFromSRGB = RenderTarget2D->SRGB;
77 Если (bFromSRGB != bToSRGB)
79   Обновляет JsonTexture->Name операцией += с bToSRGB ? TEXT("_sRGB") : TEXT("_Linear")
82 Объявляет — TGLTFSharedArray<FColor> Pixels;
83 Если (!FGLTFTextureUtilities::ReadPixels(RenderTarget2D, *Pixels))
85   Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to read pixels for 2D render target %s"), *JsonTexture->Name))
86   Завершает вызов без значения
89 Вызывает FGLTFTextureUtilities::TransformColorSpace(*Pixels, bFromSRGB, bToSRGB)
91 Объявляет — const FIntPoint Size = { RenderTarget2D->SizeX, RenderTarget2D->SizeY };
92 Объявляет — const bool bIgnoreAlpha = FGLTFTextureUtilities::IsAlphaless(RenderTarget2D->GetFormat());
94 Записывает в JsonTexture->Source значение Builder.AddUniqueImage(Pixels, Size, bIgnoreAlpha, JsonTexture->Name)
95 Записывает в JsonTexture->Sampler значение Builder.AddUniqueSampler(RenderTarget2D)
```

<a id="sym-197527"></a>

## FGLTFDelayedTextureLightMapTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.cpp, строка 100 · function

```
FString FGLTFDelayedTextureLightMapTask::GetName()
```

AST · строки 100–107

```
102 Если (!LightMap)
104   Возвращает TEXT("")
106 Возвращает LightMap->GetName()
```

<a id="sym-197528"></a>

## FGLTFDelayedTextureLightMapTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.cpp, строка 109 · function

```
void FGLTFDelayedTextureLightMapTask::Process()
```

AST · строки 109–137

```
111 Вызывает FGLTFTextureUtilities::FullyLoad(LightMap)
112 Вызывает LightMap->GetName(JsonTexture->Name)
114 Объявляет — const FIntPoint Size = FGLTFTextureUtilities::GetInGameSize(LightMap);
115 Объявляет — UTextureRenderTarget2D* RenderTarget = FGLTFTextureUtilities::CreateRenderTarget(Size, false);
118 Вызывает FGLTFTextureUtilities::DrawTexture(RenderTarget, LightMap)
120 Объявляет — TGLTFSharedArray<FColor> Pixels;
121 Если (!FGLTFTextureUtilities::ReadPixels(RenderTarget, *Pixels))
123   Вызывает Builder.LogWarning(FString::Printf(TEXT("Failed to read pixels for 2D texture %s"), *JsonTexture->Name))
124   Завершает вызов без значения
127 Если (Builder.ExportOptions->bAdjustNormalmaps && LightMap->IsNormalMap())
130   Вызывает FGLTFTextureUtilities::FlipGreenChannel(*Pixels)
133 Объявляет — const bool bIgnoreAlpha = FGLTFTextureUtilities::IsAlphaless(LightMap->GetPixelFormat());
135 Записывает в JsonTexture->Source значение Builder.AddUniqueImage(Pixels, Size, bIgnoreAlpha, JsonTexture->Name)
136 Записывает в JsonTexture->Sampler значение Builder.AddUniqueSampler(LightMap->GetTextureAddressX(), LightMap->GetTextureAddressX(), LightMap->Filter, LightMap->LODGroup)
```

<a id="sym-197529"></a>

## FGLTFDelayedTexture2DTask::FGLTFDelayedTexture2DTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 12 · function

```
FGLTFDelayedTexture2DTask::FGLTFDelayedTexture2DTask(FGLTFConvertBuilder & Builder,const UTexture2D * Texture2D,bool bToSRGB,FGLTFJsonTexture * JsonTexture,TextureAddress InTextureAddressX,TextureAddress InTextureAddressY)
```

AST · строки 12–21

```
13 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Texture) , Builder(Builder) , Texture2D(Texture2D) , bToSRGB(bToSRGB) , TextureAddressX(InTextureAddressX) , TextureAddressY(InTextureAddressY) , JsonTexture(JsonTexture)
20 Пустое тело функции.
```

<a id="sym-197530"></a>

## FGLTFDelayedTexture2DTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 23 · prototype

```
FString FGLTFDelayedTexture2DTask::GetName()
```

[Разбор связанной реализации](symbols-0198.md#sym-197523)

<a id="sym-197531"></a>

## FGLTFDelayedTexture2DTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 25 · prototype

```
void FGLTFDelayedTexture2DTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197524)

<a id="sym-197532"></a>

## FGLTFDelayedTextureRenderTarget2DTask::FGLTFDelayedTextureRenderTarget2DTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 41 · function

```
FGLTFDelayedTextureRenderTarget2DTask::FGLTFDelayedTextureRenderTarget2DTask(FGLTFConvertBuilder & Builder,const UTextureRenderTarget2D * RenderTarget2D,bool bToSRGB,FGLTFJsonTexture * JsonTexture)
```

AST · строки 41–48

```
42 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Texture) , Builder(Builder) , RenderTarget2D(RenderTarget2D) , bToSRGB(bToSRGB) , JsonTexture(JsonTexture)
47 Пустое тело функции.
```

<a id="sym-197533"></a>

## FGLTFDelayedTextureRenderTarget2DTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 50 · prototype

```
FString FGLTFDelayedTextureRenderTarget2DTask::GetName()
```

[Разбор связанной реализации](symbols-0198.md#sym-197525)

<a id="sym-197534"></a>

## FGLTFDelayedTextureRenderTarget2DTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 52 · prototype

```
void FGLTFDelayedTextureRenderTarget2DTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197526)

<a id="sym-197535"></a>

## FGLTFDelayedTextureLightMapTask::FGLTFDelayedTextureLightMapTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 68 · function

```
FGLTFDelayedTextureLightMapTask::FGLTFDelayedTextureLightMapTask(FGLTFConvertBuilder & Builder,const ULightMapTexture2D * LightMap,FGLTFJsonTexture * JsonTexture)
```

AST · строки 68–74

```
69 Инициализирует — : FGLTFDelayedTask(EGLTFTaskPriority::Texture) , Builder(Builder) , LightMap(LightMap) , JsonTexture(JsonTexture)
73 Пустое тело функции.
```

<a id="sym-197536"></a>

## FGLTFDelayedTextureLightMapTask::GetName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 76 · prototype

```
FString FGLTFDelayedTextureLightMapTask::GetName()
```

[Разбор связанной реализации](symbols-0198.md#sym-197527)

<a id="sym-197537"></a>

## FGLTFDelayedTextureLightMapTask::Process

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Tasks/GLTFDelayedTextureTasks.h, строка 78 · prototype

```
void FGLTFDelayedTextureLightMapTask::Process()
```

[Разбор связанной реализации](symbols-0198.md#sym-197528)

<a id="sym-197538"></a>

## SGLTFExportOptionsWindow::SGLTFExportOptionsWindow

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 21 · function

```
SGLTFExportOptionsWindow::SGLTFExportOptionsWindow()
```

AST · строки 21–26

```
22 Инициализирует — : ExportOptions(nullptr) , bShouldExport(false) , bShouldExportAll(false)
25 Пустое тело функции.
```

<a id="sym-197539"></a>

## SGLTFExportOptionsWindow::Construct

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 28 · function

```
void SGLTFExportOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 28–152

```
30 Записывает в ExportOptions значение InArgs._ExportOptions
31 Записывает в WidgetWindow значение InArgs._WidgetWindow
33 Объявляет — const FText CancelText = InArgs._BatchMode ? LOCTEXT("CancelBatch", "Cancel All") : LOCTEXT("Cancel", "Cancel");
34 Объявляет — const FText CancelTooltipText = InArgs._BatchMode ? LOCTEXT("CancelBatch_ToolTip", "Cancel the batch export.") : LOCTEXT("Cancel_ToolTip", "Cancel the current glTF export.");
36 Объявляет — TSharedPtr<SBox> HeaderToolBox;
37 Объявляет — TSharedPtr<SHorizontalBox> HeaderButtons;
38 Объявляет — TSharedPtr<SBox> InspectorBox;
39 Операция — this->ChildSlot [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(HeaderToolBox, SBox) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SBorder) .Padding(FMargin(3.0f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Export_CurrentFileTitle", "Current File: ")) ] +SHorizontalBox::Slot() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SAssignNew(InspectorBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2.0f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ExportAll", "Export All")) .ToolTipText(LOCTEXT("ExportAll_ToolTip", "Export all files with these same settings")) .Visibility(InArgs._BatchMode ? EVisibility::All : EVisibility::Hidden) .OnClicked(this, &SGLTFExportOptionsWindow::OnExportAll) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(ExportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Export", "Export")) .OnClicked(this, &SGLTFExportOptionsWindow::OnExport) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(CancelText) .ToolTipText(CancelTooltipText) .OnClicked(this, &SGLTFExportOptionsWindow::OnCancel) ] ] ] ]
118 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
119 Объявляет — FDetailsViewArgs DetailsViewArgs;
120 Записывает в DetailsViewArgs.bAllowSearch значение false
121 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
122 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
124 Вызывает InspectorBox->SetContent(DetailsView->AsShared())
126 Вызывает HeaderToolBox->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBox) .HAlign(HAlign_Right) [ SAssignNew(HeaderButtons, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("Reset", "Reset to Default")) .OnClicked(this, &SGLTFExportOptionsWindow::OnReset) ] ] ] ] )
151 Вызывает DetailsView->SetObject(ExportOptions)
```

<a id="sym-197540"></a>

## SGLTFExportOptionsWindow::OnReset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 154 · function

```
FReply SGLTFExportOptionsWindow::OnReset() const
```

AST · строки 154–160

```
156 Вызывает ExportOptions->ResetToDefault()
158 Вызывает DetailsView->SetObject(ExportOptions, true)
159 Возвращает FReply::Handled()
```

<a id="sym-197541"></a>

## SGLTFExportOptionsWindow::OnExport

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 162 · function

```
FReply SGLTFExportOptionsWindow::OnExport()
```

AST · строки 162–170

```
164 Записывает в bShouldExport значение true
165 Если (WidgetWindow.IsValid())
167   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
169 Возвращает FReply::Handled()
```

<a id="sym-197542"></a>

## SGLTFExportOptionsWindow::OnExportAll

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 172 · function

```
FReply SGLTFExportOptionsWindow::OnExportAll()
```

AST · строки 172–176

```
174 Записывает в bShouldExportAll значение true
175 Возвращает OnExport()
```

<a id="sym-197543"></a>

## SGLTFExportOptionsWindow::OnCancel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 178 · function

```
FReply SGLTFExportOptionsWindow::OnCancel()
```

AST · строки 178–187

```
180 Записывает в bShouldExport значение false
181 Записывает в bShouldExportAll значение false
182 Если (WidgetWindow.IsValid())
184   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
186 Возвращает FReply::Handled()
```

<a id="sym-197544"></a>

## SGLTFExportOptionsWindow::OnKeyDown

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 189 · function

```
FReply SGLTFExportOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 189–197

```
191 Если (InKeyEvent.GetKey() == EKeys::Escape)
193   Возвращает OnCancel()
196 Возвращает FReply::Unhandled()
```

<a id="sym-197545"></a>

## SGLTFExportOptionsWindow::ShouldExport

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 199 · function

```
bool SGLTFExportOptionsWindow::ShouldExport() const
```

AST · строки 199–202

```
201 Возвращает bShouldExport
```

<a id="sym-197546"></a>

## SGLTFExportOptionsWindow::ShouldExportAll

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 204 · function

```
bool SGLTFExportOptionsWindow::ShouldExportAll() const
```

AST · строки 204–207

```
206 Возвращает bShouldExportAll
```

<a id="sym-197547"></a>

## SGLTFExportOptionsWindow::ShowDialog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.cpp, строка 209 · function

```
void SGLTFExportOptionsWindow::ShowDialog(UGLTFExportOptions * ExportOptions,const FString & FullPath,bool bBatchMode,bool & bOutOperationCanceled,bool & bOutExportAll)
```

AST · строки 209–248

```
211 Записывает в bOutOperationCanceled значение false
212 Записывает в bOutExportAll значение false
214 Объявляет — const bool bBinaryFile = FPaths::GetExtension(FullPath, false).Compare(TEXT("glb"), ESearchCase::IgnoreCase) == 0;
215 Объявляет — const FText Title = bBinaryFile ? LOCTEXT("TitleBinary", "glTF (Binary) Export Options") : LOCTEXT("Title", "glTF Export Options");
219 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(Title) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PrimaryWorkArea) .ClientSize(FVector2D(500, 500));
225 Объявляет — TSharedPtr<SGLTFExportOptionsWindow> OptionsWindow;
226 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SGLTFExportOptionsWindow) .ExportOptions(ExportOptions) .WidgetWindow(Window) .FullPath(FText::FromString(FullPath)) .BatchMode(bBatchMode) )
235 Объявляет — IMainFrameModule* MainFrame = FModuleManager::LoadModulePtr<IMainFrameModule>("MainFrame");
236 Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrame != nullptr ? MainFrame->GetParentWindow() : nullptr;
238 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
240 Если (OptionsWindow->ShouldExport())
242   Записывает в bOutExportAll значение OptionsWindow->ShouldExportAll()
244 Иначе
246   Записывает в bOutOperationCanceled значение true
```

<a id="sym-197548"></a>

## SGLTFExportOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 19 · function

```
SGLTFExportOptionsWindow::SLATE_BEGIN_ARGS(SGLTFExportOptionsWindow)
```

AST · строки 19–22

```
20 Инициализирует — : _ExportOptions(nullptr) , _BatchMode()
22 Пустое тело функции.
```

<a id="sym-197549"></a>

## SGLTFExportOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 24 · prototype

```
SGLTFExportOptionsWindow::SLATE_ARGUMENT(UGLTFExportOptions *,ExportOptions)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-197550"></a>

## SGLTFExportOptionsWindow::Construct

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 32 · prototype

```
void SGLTFExportOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0198.md#sym-197539)

<a id="sym-197551"></a>

## SGLTFExportOptionsWindow::OnReset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 34 · prototype

```
FReply SGLTFExportOptionsWindow::OnReset() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197540)

<a id="sym-197552"></a>

## SGLTFExportOptionsWindow::OnExport

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 35 · prototype

```
FReply SGLTFExportOptionsWindow::OnExport()
```

[Разбор связанной реализации](symbols-0198.md#sym-197541)

<a id="sym-197553"></a>

## SGLTFExportOptionsWindow::OnExportAll

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 36 · prototype

```
FReply SGLTFExportOptionsWindow::OnExportAll()
```

[Разбор связанной реализации](symbols-0198.md#sym-197542)

<a id="sym-197554"></a>

## SGLTFExportOptionsWindow::OnCancel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 37 · prototype

```
FReply SGLTFExportOptionsWindow::OnCancel()
```

[Разбор связанной реализации](symbols-0198.md#sym-197543)

<a id="sym-197555"></a>

## SGLTFExportOptionsWindow::SupportsKeyboardFocus

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 40 · function

```
bool SGLTFExportOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-197556"></a>

## SGLTFExportOptionsWindow::OnKeyDown

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 41 · prototype

```
FReply SGLTFExportOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197544)

<a id="sym-197557"></a>

## SGLTFExportOptionsWindow::ShouldExport

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 44 · prototype

```
bool SGLTFExportOptionsWindow::ShouldExport() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197545)

<a id="sym-197558"></a>

## SGLTFExportOptionsWindow::ShouldExportAll

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 45 · prototype

```
bool SGLTFExportOptionsWindow::ShouldExportAll() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197546)

<a id="sym-197559"></a>

## SGLTFExportOptionsWindow::ShowDialog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFExportOptionsWindow.h, строка 47 · prototype

```
void SGLTFExportOptionsWindow::ShowDialog(UGLTFExportOptions * ExportOptions,const FString & FullPath,bool bBatchMode,bool & bOutOperationCanceled,bool & bOutExportAll)
```

[Разбор связанной реализации](symbols-0198.md#sym-197547)

<a id="sym-197560"></a>

## FGLTFMaterialBakeSizeCustomization::Register

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 16 · function

```
void FGLTFMaterialBakeSizeCustomization::Register()
```

AST · строки 16–22

```
18 Объявляет — static FName PropertyTypeName("GLTFMaterialBakeSize");
19 Объявляет — static FName PropertyEditor("PropertyEditor");
20 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(PropertyTypeName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGLTFMaterialBakeSizeCustomization::MakeInstance))
```

<a id="sym-197561"></a>

## FGLTFMaterialBakeSizeCustomization::Unregister

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 24 · function

```
void FGLTFMaterialBakeSizeCustomization::Unregister()
```

AST · строки 24–30

```
26 Объявляет — static FName PropertyTypeName("GLTFMaterialBakeSize");
27 Объявляет — static FName PropertyEditor("PropertyEditor");
28 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
29 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(PropertyTypeName)
```

<a id="sym-197562"></a>

## FGLTFMaterialBakeSizeCustomization::MakeInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 32 · function

```
TSharedRef<IPropertyTypeCustomization> FGLTFMaterialBakeSizeCustomization::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShared<FGLTFMaterialBakeSizeCustomization>()
```

<a id="sym-197563"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 37 · function

```
void FGLTFMaterialBakeSizeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 37–127

```
39 Вызывает UE_LOGF(LogTemp, Warning, "FGLTFMaterialBakeSettingsDetails: %ls", *FGLTFMaterialBakeSize::StaticStruct()->GetName())
40 Записывает в StructPropertyHandle значение PropertyHandle
42 Объявляет — UStruct* Struct = FGLTFMaterialBakeSize::StaticStruct();
44 Объявляет — FProperty* Property = Struct->FindPropertyByName(TEXT("bAutoDetect"));
46 Объявляет — FText AutoDetectToolTip = FText::FromString(Property->GetMetaData(TEXT("ToolTip")));
48 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
50 Объявляет — int32 Size = 1;
51 Цикл с условием — while (Size <= 8192)
53   Вызывает OptionsSource.Add(MakeShared<FString>(FString::Printf(TEXT("%d x %d"), Size, Size)))
54   Обновляет Size операцией *= с 2
57 Объявляет — FSlateFontInfo SmallFont = FCoreStyle::Get().GetFontStyle("SmallFont");
59 Вызывает HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSearchableComboBox) //.ContentPadding(0) .OptionsSource(&OptionsSource) .OnGenerateWidget_Lambda([SmallFont](const TSharedPtr<FString>& Item) { return SNew(STextBlock) .Text(FText::FromString(*Item)) .Font(SmallFont); }) .OnSelectionChanged_Lambda([this](const TSharedPtr<FString>& SelectedItem, ESelectInfo::Type Type) { SetSizeString(*SelectedItem); }) .InitiallySelectedItem(GetSelectedOption()) .SearchVisibility(EVisibility::Collapsed) .Content() [ SNew(SEditableText) .MinDesiredWidth(89.0f) // TODO: instead of hardcoded value, should calculate it based on something .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text_Lambda([this]() { return FText::FromString(GetSizeString()); }) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type Type) { SetSizeString(NewText.ToString()); }) .Font(SmallFont) ] ] +SHorizontalBox::Slot() .Padding(10.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { bool bAutoDetect; return TryGetPropertyValue<bool>(bAutoDetect, [](const FGLTFMaterialBakeSize& Size){ return Size.bAutoDetect; }) ? (bAutoDetect ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bool bAutoDetect = NewState == ECheckBoxState::Checked; SetPropertyValue([bAutoDetect](FGLTFMaterialBakeSize& Size){ Size.bAutoDetect = bAutoDetect; }); }) .ToolTipText(AutoDetectToolTip) [ SNew(STextBlock) .Margin(FMargin(3.0f, 0.0f, 0.0f, 0.0f)) .Text(LOCTEXT("AutoDetectLabel", "Auto-detect")) .Font(SmallFont) ] ] ].IsEnabled(MakeAttributeLambda([=] { return !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-197564"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 74 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0102(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 74–78

```
73 Захват лямбды — [SmallFont]
75 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item)) .Font(SmallFont)
```

<a id="sym-197565"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0202

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 80 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0202(const TSharedPtr<FString>& SelectedItem, ESelectInfo::Type Type)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Вызывает SetSizeString(*SelectedItem)
```

<a id="sym-197566"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0302

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 92 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0302()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this]
93 Возвращает FText::FromString(GetSizeString())
```

<a id="sym-197567"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0402

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 96 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0402(const FText& NewText, ETextCommit::Type Type)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [this]
97 Вызывает SetSizeString(NewText.ToString())
```

<a id="sym-197568"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0502

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 108 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0502()
```

Лямбда AST · строки 108–112

```
107 Захват лямбды — [this]
109 Объявляет — bool bAutoDetect;
110 Возвращает TryGetPropertyValue<bool>(bAutoDetect, [](const FGLTFMaterialBakeSize& Size){ return Size.bAutoDetect; }) ? (bAutoDetect ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
```

<a id="sym-197569"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0502::__anon685ab97b0602

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 110 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0502::__anon685ab97b0602(const FGLTFMaterialBakeSize& Size)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Возвращает Size.bAutoDetect
```

<a id="sym-197570"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0702

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 114 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0702(ECheckBoxState NewState)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [this]
115 Объявляет — bool bAutoDetect = NewState == ECheckBoxState::Checked;
116 Вызывает SetPropertyValue([bAutoDetect](FGLTFMaterialBakeSize& Size){ Size.bAutoDetect = bAutoDetect; })
```

<a id="sym-197571"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0702::__anon685ab97b0802

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 116 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0702::__anon685ab97b0802(FGLTFMaterialBakeSize& Size)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [bAutoDetect]
116 Записывает в Size.bAutoDetect значение bAutoDetect
```

<a id="sym-197572"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0902

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 126 · function

```
FGLTFMaterialBakeSizeCustomization::CustomizeHeader::__anon685ab97b0902
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [=]
126 Возвращает !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-197573"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeChildren

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 129 · function

```
void FGLTFMaterialBakeSizeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-197574"></a>

## FGLTFMaterialBakeSizeCustomization::GetSizeString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 133 · function

```
FString FGLTFMaterialBakeSizeCustomization::GetSizeString() const
```

AST · строки 133–142

```
135 Объявляет — FIntPoint Value;
136 Если (!TryGetPropertyValue<FIntPoint>(Value, [](const FGLTFMaterialBakeSize& Size) { return FIntPoint(Size.X, Size.Y); }))
138   Возвращает TEXT("")
141 Возвращает FString::Printf(TEXT("%d x %d"), Value.X, Value.Y)
```

<a id="sym-197575"></a>

## FGLTFMaterialBakeSizeCustomization::GetSizeString::__anon685ab97b0a02

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 136 · function

```
FGLTFMaterialBakeSizeCustomization::GetSizeString::__anon685ab97b0a02(const FGLTFMaterialBakeSize& Size)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает FIntPoint(Size.X, Size.Y)
```

<a id="sym-197576"></a>

## FGLTFMaterialBakeSizeCustomization::SetSizeString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 144 · function

```
void FGLTFMaterialBakeSizeCustomization::SetSizeString(const FString & String) const
```

AST · строки 144–177

```
146 Объявляет — auto ParseInt = [](const FString& Text, int32& OutValue, int32 DefaultValue) { const TCHAR* TextStart = *Text; TCHAR* TextEnd; OutValue = FCString::Strtoi(TextStart, &TextEnd, 10); if (TextEnd == TextStart || OutValue <= 0) { OutValue = DefaultValue; } };
158 Объявляет — FIntPoint Value;
160 Объявляет — FString Left, Right;
161 Если (String.Split(TEXT("x"), &Left, &Right))
163   Вызывает ParseInt(*Left, Value.X, FGLTFMaterialBakeSize().X)
164   Вызывает ParseInt(*Right, Value.Y, FGLTFMaterialBakeSize().Y)
166 Иначе
168   Вызывает ParseInt(*String, Value.X, FGLTFMaterialBakeSize().X)
169   Записывает в Value.Y значение Value.X
172 Вызывает SetPropertyValue([Value](FGLTFMaterialBakeSize& Size) { Size.X = Value.X; Size.Y = Value.Y; })
```

<a id="sym-197577"></a>

## FGLTFMaterialBakeSizeCustomization::SetSizeString::__anon685ab97b0b02

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 147 · function

```
FGLTFMaterialBakeSizeCustomization::SetSizeString::__anon685ab97b0b02(const FString& Text, int32& OutValue, int32 DefaultValue)
```

Лямбда AST · строки 147–156

```
146 Захват лямбды — []
148 Объявляет — const TCHAR* TextStart = *Text;
149 Объявляет — TCHAR* TextEnd;
151 Записывает в OutValue значение FCString::Strtoi(TextStart, &TextEnd, 10)
152 Если (TextEnd == TextStart || OutValue <= 0)
154   Записывает в OutValue значение DefaultValue
```

<a id="sym-197578"></a>

## FGLTFMaterialBakeSizeCustomization::SetSizeString::__anon685ab97b0c02

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 173 · function

```
FGLTFMaterialBakeSizeCustomization::SetSizeString::__anon685ab97b0c02(FGLTFMaterialBakeSize& Size)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [Value]
174 Записывает в Size.X значение Value.X
175 Записывает в Size.Y значение Value.Y
```

<a id="sym-197579"></a>

## FGLTFMaterialBakeSizeCustomization::GetSelectedOption

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 179 · function

```
TSharedPtr<FString> FGLTFMaterialBakeSizeCustomization::GetSelectedOption() const
```

AST · строки 179–184

```
181 Объявляет — const FString CurrentValue = GetSizeString();
182 Объявляет — const TSharedPtr<FString>* CurrentItem = OptionsSource.FindByPredicate([CurrentValue](const TSharedPtr<FString>& Item) { return *Item == CurrentValue; });
183 Возвращает CurrentItem != nullptr ? *CurrentItem : nullptr
```

<a id="sym-197580"></a>

## FGLTFMaterialBakeSizeCustomization::GetSelectedOption::__anon685ab97b0d02

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 182 · function

```
FGLTFMaterialBakeSizeCustomization::GetSelectedOption::__anon685ab97b0d02(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [CurrentValue]
182 Возвращает *Item == CurrentValue
```

<a id="sym-197581"></a>

## FGLTFMaterialBakeSizeCustomization::SetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 187 · function

```
void FGLTFMaterialBakeSizeCustomization::SetPropertyValue(SetterType Setter) const
```

AST · строки 187–203

```
189 Объявляет — TArray<void*> RawPtrs;
190 Вызывает StructPropertyHandle->AccessRawData(RawPtrs)
191 Вызывает StructPropertyHandle->NotifyPreChange()
193 Перебор — for (void* RawPtr : RawPtrs)
195   Если (FGLTFMaterialBakeSize* Ptr = static_cast<FGLTFMaterialBakeSize*>(RawPtr))
197     Вызывает Setter(*Ptr)
201 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
202 Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-197582"></a>

## FGLTFMaterialBakeSizeCustomization::TryGetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.cpp, строка 206 · function

```
bool FGLTFMaterialBakeSizeCustomization::TryGetPropertyValue(ValueType & OutValue,GetterType Getter) const
```

AST · строки 206–238

```
208 Объявляет — TArray<const void*> RawPtrs;
209 Вызывает StructPropertyHandle->AccessRawData(RawPtrs)
211 Если (RawPtrs.Num() == 0)
213   Возвращает false
216 Объявляет — const FGLTFMaterialBakeSize* FirstPtr = static_cast<const FGLTFMaterialBakeSize*>(RawPtrs[0]);
217 Если (FirstPtr == nullptr)
219   Возвращает false
222 Объявляет — ValueType FirstValue = Getter(*FirstPtr);
224 Цикл — for (int32 Index = 1; Index < RawPtrs.Num(); ++Index)
226   Если (const FGLTFMaterialBakeSize* Ptr = static_cast<const FGLTFMaterialBakeSize*>(RawPtrs[Index]))
228     Объявляет — ValueType Value = Getter(*Ptr);
229     Если (Value != FirstValue)
231       Возвращает false
236 Записывает в OutValue значение FirstValue
237 Возвращает true
```

<a id="sym-197583"></a>

## FGLTFMaterialBakeSizeCustomization::Register

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 22 · prototype

```
void FGLTFMaterialBakeSizeCustomization::Register()
```

[Разбор связанной реализации](symbols-0198.md#sym-197560)

<a id="sym-197584"></a>

## FGLTFMaterialBakeSizeCustomization::Unregister

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 23 · prototype

```
void FGLTFMaterialBakeSizeCustomization::Unregister()
```

[Разбор связанной реализации](symbols-0198.md#sym-197561)

<a id="sym-197585"></a>

## FGLTFMaterialBakeSizeCustomization::MakeInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 25 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGLTFMaterialBakeSizeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0198.md#sym-197562)

<a id="sym-197586"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeHeader

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 27 · prototype

```
void FGLTFMaterialBakeSizeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0198.md#sym-197563)

<a id="sym-197587"></a>

## FGLTFMaterialBakeSizeCustomization::CustomizeChildren

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 28 · prototype

```
void FGLTFMaterialBakeSizeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0198.md#sym-197573)

<a id="sym-197588"></a>

## FGLTFMaterialBakeSizeCustomization::GetSizeString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 32 · prototype

```
FString FGLTFMaterialBakeSizeCustomization::GetSizeString() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197574)

<a id="sym-197589"></a>

## FGLTFMaterialBakeSizeCustomization::SetSizeString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 33 · prototype

```
void FGLTFMaterialBakeSizeCustomization::SetSizeString(const FString & String) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197576)

<a id="sym-197590"></a>

## FGLTFMaterialBakeSizeCustomization::GetSelectedOption

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 34 · prototype

```
TSharedPtr<FString> FGLTFMaterialBakeSizeCustomization::GetSelectedOption() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197579)

<a id="sym-197591"></a>

## FGLTFMaterialBakeSizeCustomization::SetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 37 · prototype

```
void FGLTFMaterialBakeSizeCustomization::SetPropertyValue(SetterType Setter) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197581)

<a id="sym-197592"></a>

## FGLTFMaterialBakeSizeCustomization::TryGetPropertyValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFMaterialBakeSizeCustomization.h, строка 40 · prototype

```
bool FGLTFMaterialBakeSizeCustomization::TryGetPropertyValue(ValueType & OutValue,GetterType Getter) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197582)

<a id="sym-197593"></a>

## SGLTFProxyOptionsWindow::SGLTFProxyOptionsWindow

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.cpp, строка 17 · function

```
SGLTFProxyOptionsWindow::SGLTFProxyOptionsWindow()
```

AST · строки 17–21

```
18 Инициализирует — : ProxyOptions(nullptr) , bUserCancelled(true)
20 Пустое тело функции.
```

<a id="sym-197594"></a>

## SGLTFProxyOptionsWindow::Construct

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.cpp, строка 23 · function

```
void SGLTFProxyOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 23–73

```
25 Записывает в ProxyOptions значение InArgs._ProxyOptions
26 Записывает в WidgetWindow значение InArgs._WidgetWindow
28 Объявляет — TSharedPtr<SBox> InspectorBox;
29 Операция — this->ChildSlot [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SAssignNew(InspectorBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2.0f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ConfirmButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Confirm", "Confirm")) .OnClicked(this, &SGLTFProxyOptionsWindow::OnConfirm) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SGLTFProxyOptionsWindow::OnCancel) ] ] ] ]
65 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
66 Объявляет — FDetailsViewArgs DetailsViewArgs;
67 Записывает в DetailsViewArgs.bAllowSearch значение false
68 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
70 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
71 Вызывает InspectorBox->SetContent(DetailsView->AsShared())
72 Вызывает DetailsView->SetObject(ProxyOptions)
```

<a id="sym-197595"></a>

## SGLTFProxyOptionsWindow::OnConfirm

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.cpp, строка 75 · function

```
FReply SGLTFProxyOptionsWindow::OnConfirm()
```

AST · строки 75–83

```
77 Записывает в bUserCancelled значение false
78 Если (WidgetWindow.IsValid())
80   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
82 Возвращает FReply::Handled()
```

<a id="sym-197596"></a>

## SGLTFProxyOptionsWindow::OnCancel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.cpp, строка 85 · function

```
FReply SGLTFProxyOptionsWindow::OnCancel()
```

AST · строки 85–93

```
87 Записывает в bUserCancelled значение true
88 Если (WidgetWindow.IsValid())
90   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
92 Возвращает FReply::Handled()
```

<a id="sym-197597"></a>

## SGLTFProxyOptionsWindow::OnKeyDown

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.cpp, строка 95 · function

```
FReply SGLTFProxyOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 95–103

```
97 Если (InKeyEvent.GetKey() == EKeys::Escape)
99   Возвращает OnCancel()
102 Возвращает FReply::Unhandled()
```

<a id="sym-197598"></a>

## SGLTFProxyOptionsWindow::ShowDialog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.cpp, строка 105 · function

```
bool SGLTFProxyOptionsWindow::ShowDialog(UGLTFProxyOptions * ProxyOptions)
```

AST · строки 105–127

```
107 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("Title", "Create glTF Proxy Material")) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PrimaryWorkArea) .ClientSize(FVector2D(500, 250));
113 Объявляет — TSharedPtr<SGLTFProxyOptionsWindow> OptionsWindow;
115 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SGLTFProxyOptionsWindow) .WidgetWindow(Window) .ProxyOptions(ProxyOptions) )
122 Объявляет — IMainFrameModule* MainFrame = FModuleManager::LoadModulePtr<IMainFrameModule>("MainFrame");
123 Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrame != nullptr ? MainFrame->GetParentWindow() : nullptr;
125 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
126 Возвращает !OptionsWindow->bUserCancelled
```

<a id="sym-197599"></a>

## SGLTFProxyOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 19 · function

```
SGLTFProxyOptionsWindow::SLATE_BEGIN_ARGS(SGLTFProxyOptionsWindow)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-197600"></a>

## SGLTFProxyOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 21 · prototype

```
SGLTFProxyOptionsWindow::SLATE_ARGUMENT(UGLTFProxyOptions *,ProxyOptions)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-197601"></a>

## SGLTFProxyOptionsWindow::Construct

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 27 · prototype

```
void SGLTFProxyOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0198.md#sym-197594)

<a id="sym-197602"></a>

## SGLTFProxyOptionsWindow::OnConfirm

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 29 · prototype

```
FReply SGLTFProxyOptionsWindow::OnConfirm()
```

[Разбор связанной реализации](symbols-0198.md#sym-197595)

<a id="sym-197603"></a>

## SGLTFProxyOptionsWindow::OnCancel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 30 · prototype

```
FReply SGLTFProxyOptionsWindow::OnCancel()
```

[Разбор связанной реализации](symbols-0198.md#sym-197596)

<a id="sym-197604"></a>

## SGLTFProxyOptionsWindow::SupportsKeyboardFocus

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 33 · function

```
bool SGLTFProxyOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-197605"></a>

## SGLTFProxyOptionsWindow::OnKeyDown

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 34 · prototype

```
FReply SGLTFProxyOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197597)

<a id="sym-197606"></a>

## SGLTFProxyOptionsWindow::ShowDialog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UI/GLTFProxyOptionsWindow.h, строка 37 · prototype

```
bool SGLTFProxyOptionsWindow::ShowDialog(UGLTFProxyOptions * ProxyOptions)
```

[Разбор связанной реализации](symbols-0198.md#sym-197598)

<a id="sym-197607"></a>

## FGLTFOverrideMaterialBakeSettings::FGLTFOverrideMaterialBakeSettings

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 11 · function

```
FGLTFOverrideMaterialBakeSettings::FGLTFOverrideMaterialBakeSettings()
```

AST · строки 11–19

```
12 Инициализирует — : bOverrideSize(false) , Size(FGLTFMaterialBakeSize::Default) , bOverrideFilter(false) , Filter(TF_Trilinear) , bOverrideTiling(false) , Tiling(TA_Wrap)
18 Пустое тело функции.
```

<a id="sym-197608"></a>

## UGLTFMaterialExportOptions::ResolveProxy

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 21 · function

```
const UMaterialInterface * UGLTFMaterialExportOptions::ResolveProxy(const UMaterialInterface * Material)
```

AST · строки 21–53

```
23 Если (Material == nullptr)
25   Возвращает nullptr
28 Объявляет — TSet<const UMaterialInterface*> PreviousProxies;
30 Цикл — for (;;)
32   Объявляет — const UGLTFMaterialExportOptions* UserData = const_cast<UMaterialInterface*>(Material)->GetAssetUserData<UGLTFMaterialExportOptions>();
33   Если (UserData == nullptr)
35     Возвращает Material
38   Объявляет — const UMaterialInterface* Proxy = UserData->Proxy;
39   Если (Proxy == nullptr)
41     Возвращает Material
44   Если (PreviousProxies.Contains(Proxy))
47     Возвращает Material
50   Вызывает PreviousProxies.Add(Proxy)
51   Записывает в Material значение Proxy
```

<a id="sym-197609"></a>

## UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 55 · function

```
FGLTFMaterialBakeSize UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,FGLTFMaterialBakeSize DefaultValue)
```

AST · строки 55–63

```
57 Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = GetBakeSettingsByPredicate(Material, PropertyGroup, [](const FGLTFOverrideMaterialBakeSettings& Settings) { return Settings.bOverrideSize; }))
59   Возвращает BakeSettings->Size
62 Возвращает DefaultValue
```

<a id="sym-197610"></a>

## UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup::__anone6c85d880102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 57 · function

```
UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup::__anone6c85d880102(const FGLTFOverrideMaterialBakeSettings& Settings)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает Settings.bOverrideSize
```

<a id="sym-197611"></a>

## UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 65 · function

```
TextureFilter UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,TextureFilter DefaultValue)
```

AST · строки 65–73

```
67 Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = GetBakeSettingsByPredicate(Material, PropertyGroup, [](const FGLTFOverrideMaterialBakeSettings& Settings) { return Settings.bOverrideFilter; }))
69   Возвращает BakeSettings->Filter
72 Возвращает DefaultValue
```

<a id="sym-197612"></a>

## UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup::__anone6c85d880202

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 67 · function

```
UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup::__anone6c85d880202(const FGLTFOverrideMaterialBakeSettings& Settings)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Settings.bOverrideFilter
```

<a id="sym-197613"></a>

## UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 75 · function

```
TextureAddress UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,TextureAddress DefaultValue)
```

AST · строки 75–83

```
77 Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = GetBakeSettingsByPredicate(Material, PropertyGroup, [](const FGLTFOverrideMaterialBakeSettings& Settings) { return Settings.bOverrideTiling; }))
79   Возвращает BakeSettings->Tiling
82 Возвращает DefaultValue
```

<a id="sym-197614"></a>

## UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup::__anone6c85d880302

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 77 · function

```
UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup::__anone6c85d880302(const FGLTFOverrideMaterialBakeSettings& Settings)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает Settings.bOverrideTiling
```

<a id="sym-197615"></a>

## UGLTFMaterialExportOptions::GetBakeSettingsByPredicate

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/UserData/GLTFMaterialUserData.cpp, строка 86 · function

```
const FGLTFOverrideMaterialBakeSettings * UGLTFMaterialExportOptions::GetBakeSettingsByPredicate(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup,Predicate Pred)
```

AST · строки 86–111

```
88 Цикл с условием — while (Material != nullptr)
90   Если (const UGLTFMaterialExportOptions* UserData = const_cast<UMaterialInterface*>(Material)->GetAssetUserData<UGLTFMaterialExportOptions>())
92     Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = UserData->Inputs.Find(PropertyGroup))
94       Если (Pred(*BakeSettings))
96         Возвращает BakeSettings
100     Если (Pred(UserData->Default))
102       Возвращает &UserData->Default
106   Объявляет — const UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
107   Записывает в Material значение MaterialInstance != nullptr ? MaterialInstance->Parent.Get() : nullptr
110 Возвращает nullptr
```

<a id="sym-197616"></a>

## FGLTFCoreUtilities::ConvertLength

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 6 · function

```
float FGLTFCoreUtilities::ConvertLength(const float Length,const float ConversionScale)
```

AST · строки 6–9

```
8 Возвращает Length * ConversionScale
```

<a id="sym-197617"></a>

## FGLTFCoreUtilities::ConvertVector

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 11 · function

```
FGLTFVector3 FGLTFCoreUtilities::ConvertVector(const FVector3f & Vector)
```

AST · строки 11–16

```
15 Возвращает { Vector.X, Vector.Z, Vector.Y }
```

<a id="sym-197618"></a>

## FGLTFCoreUtilities::ConvertPosition

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 18 · function

```
FGLTFVector3 FGLTFCoreUtilities::ConvertPosition(const FVector3f & Position,const float ConversionScale)
```

Возвращает результат ConvertVector с аргументами Position * ConversionScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает ConvertVector(Position * ConversionScale)
```

<a id="sym-197619"></a>

## FGLTFCoreUtilities::ConvertScale

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 23 · function

```
FGLTFVector3 FGLTFCoreUtilities::ConvertScale(const FVector3f & Scale)
```

Возвращает результат ConvertVector с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает ConvertVector(Scale)
```

<a id="sym-197620"></a>

## FGLTFCoreUtilities::ConvertNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 28 · function

```
FGLTFVector3 FGLTFCoreUtilities::ConvertNormal(const FVector3f & Normal)
```

AST · строки 28–32

```
30 Объявляет — const FVector3f SafeNormal = Normal.GetSafeNormal();
31 Возвращает ConvertVector(SafeNormal)
```

<a id="sym-197621"></a>

## FGLTFCoreUtilities::ConvertNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 34 · function

```
FGLTFInt8Vector4 FGLTFCoreUtilities::ConvertNormal(const FPackedNormal & Normal)
```

AST · строки 34–38

```
36 Объявляет — const FPackedNormal SafeNormal = Normal.ToFVector3f().GetSafeNormal();
37 Возвращает { SafeNormal.Vector.X, SafeNormal.Vector.Z, SafeNormal.Vector.Y, 0 }
```

<a id="sym-197622"></a>

## FGLTFCoreUtilities::ConvertNormal

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 40 · function

```
FGLTFInt16Vector4 FGLTFCoreUtilities::ConvertNormal(const FPackedRGBA16N & Normal)
```

AST · строки 40–44

```
42 Объявляет — const FPackedRGBA16N SafeNormal = Normal.ToFVector3f().GetSafeNormal();
43 Возвращает { SafeNormal.X, SafeNormal.Z, SafeNormal.Y, 0 }
```

<a id="sym-197623"></a>

## FGLTFCoreUtilities::ConvertNormalDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 46 · function

```
FGLTFVector3 FGLTFCoreUtilities::ConvertNormalDelta(const FVector3f & NormalDelta)
```

Возвращает результат ConvertVector с аргументами NormalDelta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ConvertVector(NormalDelta)
```

<a id="sym-197624"></a>

## FGLTFCoreUtilities::ConvertNormalDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 51 · function

```
FGLTFInt8Vector4 FGLTFCoreUtilities::ConvertNormalDelta(const FPackedNormal & NormalDelta)
```

AST · строки 51–54

```
53 Возвращает { NormalDelta.Vector.X, NormalDelta.Vector.Z, NormalDelta.Vector.Y, 0 }
```

<a id="sym-197625"></a>

## FGLTFCoreUtilities::ConvertNormalDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 56 · function

```
FGLTFInt16Vector4 FGLTFCoreUtilities::ConvertNormalDelta(const FPackedRGBA16N & NormalDelta)
```

AST · строки 56–59

```
58 Возвращает { NormalDelta.X, NormalDelta.Z, NormalDelta.Y, 0 }
```

<a id="sym-197626"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 62 · function

```
FGLTFVector4 FGLTFCoreUtilities::ConvertTangent(const FVector3f & Tangent,const FVector4f & Normal)
```

AST · строки 62–68

```
66 Объявляет — const FVector3f SafeTangent = Tangent.GetSafeNormal();
67 Возвращает { SafeTangent.X, SafeTangent.Z, SafeTangent.Y, Normal.W >= 0 ? 1.0f : -1.0f }
```

<a id="sym-197627"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 70 · function

```
FGLTFVector4 FGLTFCoreUtilities::ConvertTangent(const FVector4f & Tangent)
```

AST · строки 70–76

```
74 Объявляет — const FVector3f SafeTangent = FVector3f(Tangent).GetSafeNormal();
75 Возвращает { SafeTangent.X, SafeTangent.Z, SafeTangent.Y, Tangent.W >= 0 ? 1.0f : -1.0f }
```

<a id="sym-197628"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 78 · function

```
FGLTFInt8Vector4 FGLTFCoreUtilities::ConvertTangent(const FPackedNormal & Tangent,const FPackedNormal & Normal)
```

AST · строки 78–82

```
80 Объявляет — const FPackedNormal SafeTangent = Tangent.ToFVector3f().GetSafeNormal();
81 Возвращает { SafeTangent.Vector.X, SafeTangent.Vector.Z, SafeTangent.Vector.Y, Normal.Vector.W >= 0 ? MAX_int8 : MIN_int8 }
```

<a id="sym-197629"></a>

## FGLTFCoreUtilities::ConvertTangent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 84 · function

```
FGLTFInt16Vector4 FGLTFCoreUtilities::ConvertTangent(const FPackedRGBA16N & Tangent,const FPackedRGBA16N & Normal)
```

AST · строки 84–88

```
86 Объявляет — const FPackedRGBA16N SafeTangent = Tangent.ToFVector3f().GetSafeNormal();
87 Возвращает { SafeTangent.X, SafeTangent.Z, SafeTangent.Y, Normal.W >= 0 ? MAX_int16 : MIN_int16 }
```

<a id="sym-197630"></a>

## FGLTFCoreUtilities::ConvertUV

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 90 · function

```
FGLTFVector2 FGLTFCoreUtilities::ConvertUV(const FVector2f & UV)
```

AST · строки 90–94

```
93 Возвращает { UV.X, UV.Y }
```

<a id="sym-197631"></a>

## FGLTFCoreUtilities::ConvertUV

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 96 · function

```
FGLTFVector2 FGLTFCoreUtilities::ConvertUV(const FVector2DHalf & UV)
```

AST · строки 96–99

```
98 Возвращает ConvertUV(FVector2f(UV))
```

<a id="sym-197632"></a>

## FGLTFCoreUtilities::ConvertColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 101 · function

```
FGLTFColor4 FGLTFCoreUtilities::ConvertColor(const FLinearColor & Color)
```

AST · строки 101–110

```
104 Возвращает { FMath::Clamp(Color.R, 0.0f, 1.0f), FMath::Clamp(Color.G, 0.0f, 1.0f), FMath::Clamp(Color.B, 0.0f, 1.0f), FMath::Clamp(Color.A, 0.0f, 1.0f) }
```

<a id="sym-197633"></a>

## FGLTFCoreUtilities::ConvertColor3

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 112 · function

```
FGLTFColor3 FGLTFCoreUtilities::ConvertColor3(const FLinearColor & Color)
```

AST · строки 112–120

```
115 Возвращает { FMath::Clamp(Color.R, 0.0f, 1.0f), FMath::Clamp(Color.G, 0.0f, 1.0f), FMath::Clamp(Color.B, 0.0f, 1.0f) }
```

<a id="sym-197634"></a>

## FGLTFCoreUtilities::ConvertColor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 122 · function

```
FGLTFUInt8Color4 FGLTFCoreUtilities::ConvertColor(const FColor & Color)
```

AST · строки 122–127

```
126 Возвращает { Color.R, Color.G, Color.B, Color.A }
```

<a id="sym-197635"></a>

## FGLTFCoreUtilities::ConvertRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 129 · function

```
FGLTFQuaternion FGLTFCoreUtilities::ConvertRotation(const FRotator3f & Rotation)
```

AST · строки 129–132

```
131 Возвращает ConvertRotation(Rotation.Quaternion())
```

<a id="sym-197636"></a>

## FGLTFCoreUtilities::ConvertRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 134 · function

```
FGLTFQuaternion FGLTFCoreUtilities::ConvertRotation(const FQuat4f & Rotation)
```

AST · строки 134–146

```
144 Объявляет — const FQuat4f Normalized = Rotation.GetNormalized();
145 Возвращает { -Normalized.X, -Normalized.Z, -Normalized.Y, Normalized.W }
```

<a id="sym-197637"></a>

## FGLTFCoreUtilities::ConvertMatrix

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 148 · function

```
FGLTFMatrix4 FGLTFCoreUtilities::ConvertMatrix(const FMatrix44f & Matrix)
```

AST · строки 148–162

```
153 Объявляет — FGLTFMatrix4 Result;
154 Цикл — for (int32 Row = 0; Row < 4; ++Row)
156   Цикл — for (int32 Col = 0; Col < 4; ++Col)
158     Записывает в Result(Row, Col) значение Matrix.M[Row][Col]
161 Возвращает Result
```

<a id="sym-197638"></a>

## FGLTFCoreUtilities::ConvertTransform

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 164 · function

```
FGLTFMatrix4 FGLTFCoreUtilities::ConvertTransform(const FTransform3f & Transform,const float ConversionScale)
```

AST · строки 164–177

```
166 Объявляет — const FQuat4f Rotation = Transform.GetRotation();
167 Объявляет — const FVector3f Translation = Transform.GetTranslation();
168 Объявляет — const FVector3f Scale = Transform.GetScale3D();
170 Объявляет — const FQuat4f ConvertedRotation(-Rotation.X, -Rotation.Z, -Rotation.Y, Rotation.W);
171 Объявляет — const FVector3f ConvertedTranslation = FVector3f(Translation.X, Translation.Z, Translation.Y) * ConversionScale;
172 Объявляет — const FVector3f ConvertedScale(Scale.X, Scale.Z, Scale.Y);
174 Объявляет — const FTransform3f ConvertedTransform(ConvertedRotation, ConvertedTranslation, ConvertedScale);
175 Объявляет — const FMatrix44f Matrix = ConvertedTransform.ToMatrixWithScale();
176 Возвращает ConvertMatrix(Matrix)
```

<a id="sym-197639"></a>

## FGLTFCoreUtilities::ConvertFieldOfView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 179 · function

```
float FGLTFCoreUtilities::ConvertFieldOfView(float FOVInDegrees,float AspectRatio)
```

AST · строки 179–184

```
181 Объявляет — const float HorizontalFOV = FMath::DegreesToRadians(FOVInDegrees);
182 Объявляет — const float VerticalFOV = 2 * FMath::Atan(FMath::Tan(HorizontalFOV / 2) / AspectRatio);
183 Возвращает VerticalFOV
```

<a id="sym-197640"></a>

## FGLTFCoreUtilities::ConvertLightAngle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 186 · function

```
float FGLTFCoreUtilities::ConvertLightAngle(const float Angle)
```

Возвращает результат FMath::DegreesToRadians с аргументами Angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–191

```
190 Возвращает FMath::DegreesToRadians(Angle)
```

<a id="sym-197641"></a>

## FGLTFCoreUtilities::GetLocalCameraRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 193 · function

```
FGLTFQuaternion FGLTFCoreUtilities::GetLocalCameraRotation()
```

AST · строки 193–200

```
198 Объявляет — static FGLTFQuaternion Rotation = ConvertRotation(FRotator3f(0, 90, 0));
199 Возвращает Rotation
```

<a id="sym-197642"></a>

## FGLTFCoreUtilities::GetLocalLightRotation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 202 · function

```
FGLTFQuaternion FGLTFCoreUtilities::GetLocalLightRotation()
```

AST · строки 202–209

```
207 Объявляет — static FGLTFQuaternion Rotation = ConvertRotation(FRotator3f(0, 90, 0));
208 Возвращает Rotation
```

<a id="sym-197643"></a>

## FGLTFCoreUtilities::ConvertCameraType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 211 · function

```
EGLTFJsonCameraType FGLTFCoreUtilities::ConvertCameraType(ECameraProjectionMode::Type ProjectionMode)
```

AST · строки 211–219

```
213 Выбор ветви — switch (ProjectionMode)
215   Ветка ECameraProjectionMode::Perspective
215     Возвращает EGLTFJsonCameraType::Perspective
216   Ветка ECameraProjectionMode::Orthographic
216     Возвращает EGLTFJsonCameraType::Orthographic
217   Ветка default
217     Возвращает EGLTFJsonCameraType::None
```

<a id="sym-197644"></a>

## FGLTFCoreUtilities::ConvertLightType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 221 · function

```
EGLTFJsonLightType FGLTFCoreUtilities::ConvertLightType(ELightComponentType ComponentType)
```

AST · строки 221–230

```
223 Выбор ветви — switch (ComponentType)
225   Ветка LightType_Directional
225     Возвращает EGLTFJsonLightType::Directional
226   Ветка LightType_Point
226     Возвращает EGLTFJsonLightType::Point
227   Ветка LightType_Spot
227     Возвращает EGLTFJsonLightType::Spot
228   Ветка default
228     Возвращает EGLTFJsonLightType::None
```

<a id="sym-197645"></a>

## FGLTFCoreUtilities::ConvertInterpolation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 232 · function

```
EGLTFJsonInterpolation FGLTFCoreUtilities::ConvertInterpolation(const EAnimInterpolationType Type)
```

AST · строки 232–240

```
234 Выбор ветви — switch (Type)
236   Ветка EAnimInterpolationType::Linear
236     Возвращает EGLTFJsonInterpolation::Linear
237   Ветка EAnimInterpolationType::Step
237     Возвращает EGLTFJsonInterpolation::Step
238   Ветка default
238     Возвращает EGLTFJsonInterpolation::None
```

<a id="sym-197646"></a>

## FGLTFCoreUtilities::ConvertShadingModel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 242 · function

```
EGLTFJsonShadingModel FGLTFCoreUtilities::ConvertShadingModel(EMaterialShadingModel ShadingModel)
```

AST · строки 242–253

```
244 Выбор ветви — switch (ShadingModel)
246   Ветка MSM_Unlit
246     Возвращает EGLTFJsonShadingModel::Unlit
247   Ветка MSM_DefaultLit
247     Возвращает EGLTFJsonShadingModel::Default
248   Ветка MSM_ClearCoat
248     Возвращает EGLTFJsonShadingModel::ClearCoat
249   Ветка MSM_Cloth
249     Возвращает EGLTFJsonShadingModel::Sheen
250   Ветка MSM_ThinTranslucent
250     Возвращает EGLTFJsonShadingModel::Transmission
251   Ветка default
251     Возвращает EGLTFJsonShadingModel::None
```

<a id="sym-197647"></a>

## FGLTFCoreUtilities::GetShadingModelString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 255 · function

```
FString FGLTFCoreUtilities::GetShadingModelString(EGLTFJsonShadingModel ShadingModel)
```

AST · строки 255–268

```
257 Выбор ветви — switch (ShadingModel)
259   Ветка EGLTFJsonShadingModel::None
259     Возвращает TEXT("Unknown")
260   Ветка EGLTFJsonShadingModel::Default
260     Возвращает TEXT("Default")
261   Ветка EGLTFJsonShadingModel::Unlit
261     Возвращает TEXT("Unlit")
262   Ветка EGLTFJsonShadingModel::ClearCoat
262     Возвращает TEXT("ClearCoat")
263   Ветка EGLTFJsonShadingModel::Sheen
263     Возвращает TEXT("Cloth")
264   Ветка EGLTFJsonShadingModel::Transmission
264     Возвращает TEXT("ThinTranslucent")
265   Ветка EGLTFJsonShadingModel::NumShadingModels
265     Возвращает TEXT("Unknown")
266   Ветка default
266     Возвращает TEXT("Unknown")
```

<a id="sym-197648"></a>

## FGLTFCoreUtilities::ConvertAlphaMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 270 · function

```
EGLTFJsonAlphaMode FGLTFCoreUtilities::ConvertAlphaMode(EBlendMode Mode)
```

AST · строки 270–279

```
272 Выбор ветви — switch (Mode)
274   Ветка BLEND_Opaque
274     Возвращает EGLTFJsonAlphaMode::Opaque
275   Ветка BLEND_Masked
275     Возвращает EGLTFJsonAlphaMode::Mask
276   Ветка BLEND_Translucent
276     Возвращает EGLTFJsonAlphaMode::Blend
277   Ветка default
277     Возвращает EGLTFJsonAlphaMode::None
```

<a id="sym-197649"></a>

## FGLTFCoreUtilities::ConvertWrap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 281 · function

```
EGLTFJsonTextureWrap FGLTFCoreUtilities::ConvertWrap(TextureAddress Address)
```

AST · строки 281–290

```
283 Выбор ветви — switch (Address)
285   Ветка TA_Wrap
285     Возвращает EGLTFJsonTextureWrap::Repeat
286   Ветка TA_Mirror
286     Возвращает EGLTFJsonTextureWrap::MirroredRepeat
287   Ветка TA_Clamp
287     Возвращает EGLTFJsonTextureWrap::ClampToEdge
288   Ветка default
288     Возвращает EGLTFJsonTextureWrap::None
```

<a id="sym-197650"></a>

## FGLTFCoreUtilities::ConvertMinFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 292 · function

```
EGLTFJsonTextureFilter FGLTFCoreUtilities::ConvertMinFilter(TextureFilter Filter)
```

AST · строки 292–301

```
294 Выбор ветви — switch (Filter)
296   Ветка TF_Nearest
296     Возвращает EGLTFJsonTextureFilter::NearestMipmapNearest
297   Ветка TF_Bilinear
297     Возвращает EGLTFJsonTextureFilter::LinearMipmapNearest
298   Ветка TF_Trilinear
298     Возвращает EGLTFJsonTextureFilter::LinearMipmapLinear
299   Ветка default
299     Возвращает EGLTFJsonTextureFilter::None
```

<a id="sym-197651"></a>

## FGLTFCoreUtilities::ConvertMagFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFCoreUtilities.cpp, строка 303 · function

```
EGLTFJsonTextureFilter FGLTFCoreUtilities::ConvertMagFilter(TextureFilter Filter)
```

AST · строки 303–312

```
305 Выбор ветви — switch (Filter)
307   Ветка TF_Nearest
307     Возвращает EGLTFJsonTextureFilter::Nearest
308   Ветка TF_Bilinear
308     Возвращает EGLTFJsonTextureFilter::Linear
309   Ветка TF_Trilinear
309     Возвращает EGLTFJsonTextureFilter::Linear
310   Ветка default
310     Возвращает EGLTFJsonTextureFilter::None
```

<a id="sym-197652"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 5 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonExtension Enum)
```

AST · строки 5–29

```
7 Выбор ветви — switch (Enum)
9   Ветка EGLTFJsonExtension::KHR_LightsPunctual
9     Возвращает TEXT("KHR_lights_punctual")
10   Ветка EGLTFJsonExtension::EXT_LightsIES
10     Возвращает TEXT("EXT_lights_ies")
11   Ветка EGLTFJsonExtension::KHR_MaterialsClearCoat
11     Возвращает TEXT("KHR_materials_clearcoat")
12   Ветка EGLTFJsonExtension::KHR_MaterialsEmissiveStrength
12     Возвращает TEXT("KHR_materials_emissive_strength")
13   Ветка EGLTFJsonExtension::KHR_MaterialsUnlit
13     Возвращает TEXT("KHR_materials_unlit")
14   Ветка EGLTFJsonExtension::KHR_MaterialsVariants
14     Возвращает TEXT("KHR_materials_variants")
15   Ветка EGLTFJsonExtension::KHR_MaterialsIOR
15     Возвращает TEXT("KHR_materials_ior")
16   Ветка EGLTFJsonExtension::KHR_MaterialsSheen
16     Возвращает TEXT("KHR_materials_sheen")
17   Ветка EGLTFJsonExtension::KHR_MaterialsTransmission
17     Возвращает TEXT("KHR_materials_transmission")
18   Ветка EGLTFJsonExtension::KHR_MaterialsSpecularGlossiness
18     Возвращает TEXT("KHR_materials_pbrSpecularGlossiness")
19   Ветка EGLTFJsonExtension::KHR_MaterialsIridescence
19     Возвращает TEXT("KHR_materials_iridescence")
20   Ветка EGLTFJsonExtension::KHR_MaterialsAnisotropy
20     Возвращает TEXT("KHR_materials_anisotropy")
21   Ветка EGLTFJsonExtension::KHR_MeshQuantization
21     Возвращает TEXT("KHR_mesh_quantization")
22   Ветка EGLTFJsonExtension::KHR_TextureTransform
22     Возвращает TEXT("KHR_texture_transform")
23   Ветка EGLTFJsonExtension::KHR_MaterialsSpecular
23     Возвращает TEXT("KHR_materials_specular")
24   Ветка EGLTFJsonExtension::EPIC_LightmapTextures
24     Возвращает TEXT("EPIC_lightmap_textures")
25   Ветка default
26     Вызывает checkNoEntry()
27     Возвращает TEXT("")
```

<a id="sym-197653"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 31 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonAlphaMode Enum)
```

AST · строки 31–42

```
33 Выбор ветви — switch (Enum)
35   Ветка EGLTFJsonAlphaMode::Opaque
35     Возвращает TEXT("OPAQUE")
36   Ветка EGLTFJsonAlphaMode::Blend
36     Возвращает TEXT("BLEND")
37   Ветка EGLTFJsonAlphaMode::Mask
37     Возвращает TEXT("MASK")
38   Ветка default
39     Вызывает checkNoEntry()
40     Возвращает TEXT("")
```

<a id="sym-197654"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 44 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonMimeType Enum)
```

AST · строки 44–54

```
46 Выбор ветви — switch (Enum)
48   Ветка EGLTFJsonMimeType::PNG
48     Возвращает TEXT("image/png")
49   Ветка EGLTFJsonMimeType::JPEG
49     Возвращает TEXT("image/jpeg")
50   Ветка default
51     Вызывает checkNoEntry()
52     Возвращает TEXT("")
```

<a id="sym-197655"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 56 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonAccessorType Enum)
```

AST · строки 56–71

```
58 Выбор ветви — switch (Enum)
60   Ветка EGLTFJsonAccessorType::Scalar
60     Возвращает TEXT("SCALAR")
61   Ветка EGLTFJsonAccessorType::Vec2
61     Возвращает TEXT("VEC2")
62   Ветка EGLTFJsonAccessorType::Vec3
62     Возвращает TEXT("VEC3")
63   Ветка EGLTFJsonAccessorType::Vec4
63     Возвращает TEXT("VEC4")
64   Ветка EGLTFJsonAccessorType::Mat2
64     Возвращает TEXT("MAT2")
65   Ветка EGLTFJsonAccessorType::Mat3
65     Возвращает TEXT("MAT3")
66   Ветка EGLTFJsonAccessorType::Mat4
66     Возвращает TEXT("MAT4")
67   Ветка default
68     Вызывает checkNoEntry()
69     Возвращает TEXT("")
```

<a id="sym-197656"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 73 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonCameraType Enum)
```

AST · строки 73–83

```
75 Выбор ветви — switch (Enum)
77   Ветка EGLTFJsonCameraType::Perspective
77     Возвращает TEXT("perspective")
78   Ветка EGLTFJsonCameraType::Orthographic
78     Возвращает TEXT("orthographic")
79   Ветка default
80     Вызывает checkNoEntry()
81     Возвращает TEXT("")
```

<a id="sym-197657"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 85 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonLightType Enum)
```

AST · строки 85–96

```
87 Выбор ветви — switch (Enum)
89   Ветка EGLTFJsonLightType::Directional
89     Возвращает TEXT("directional")
90   Ветка EGLTFJsonLightType::Point
90     Возвращает TEXT("point")
91   Ветка EGLTFJsonLightType::Spot
91     Возвращает TEXT("spot")
92   Ветка default
93     Вызывает checkNoEntry()
94     Возвращает TEXT("")
```

<a id="sym-197658"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 98 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonInterpolation Enum)
```

AST · строки 98–109

```
100 Выбор ветви — switch (Enum)
102   Ветка EGLTFJsonInterpolation::Linear
102     Возвращает TEXT("LINEAR")
103   Ветка EGLTFJsonInterpolation::Step
103     Возвращает TEXT("STEP")
104   Ветка EGLTFJsonInterpolation::CubicSpline
104     Возвращает TEXT("CUBICSPLINE")
105   Ветка default
106     Вызывает checkNoEntry()
107     Возвращает TEXT("")
```

<a id="sym-197659"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 111 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonTargetPath Enum)
```

AST · строки 111–123

```
113 Выбор ветви — switch (Enum)
115   Ветка EGLTFJsonTargetPath::Translation
115     Возвращает TEXT("translation")
116   Ветка EGLTFJsonTargetPath::Rotation
116     Возвращает TEXT("rotation")
117   Ветка EGLTFJsonTargetPath::Scale
117     Возвращает TEXT("scale")
118   Ветка EGLTFJsonTargetPath::Weights
118     Возвращает TEXT("weights")
119   Ветка default
120     Вызывает checkNoEntry()
121     Возвращает TEXT("")
```

<a id="sym-197660"></a>

## FGLTFJsonUtilities::GetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFJsonUtilities.cpp, строка 125 · function

```
const TCHAR * FGLTFJsonUtilities::GetValue(EGLTFJsonShadingModel Enum)
```

AST · строки 125–139

```
127 Выбор ветви — switch (Enum)
129   Ветка EGLTFJsonShadingModel::Default
129     Возвращает TEXT("Default")
130   Ветка EGLTFJsonShadingModel::Unlit
130     Возвращает TEXT("Unlit")
131   Ветка EGLTFJsonShadingModel::ClearCoat
131     Возвращает TEXT("ClearCoat")
132   Ветка EGLTFJsonShadingModel::Sheen
132     Возвращает TEXT("Sheen")
133   Ветка EGLTFJsonShadingModel::Transmission
133     Возвращает TEXT("Transmission")
134   Ветка EGLTFJsonShadingModel::SpecularGlossiness
134     Возвращает TEXT("SpecularGlossiness")
135   Ветка default
136     Вызывает checkNoEntry()
137     Возвращает TEXT("")
```

<a id="sym-197661"></a>

## FGLTFLandscapeComponentDataInterface::FGLTFLandscapeComponentDataInterface

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 10 · function

```
FGLTFLandscapeComponentDataInterface::FGLTFLandscapeComponentDataInterface(const ULandscapeComponent & Component,int32 ExportLOD)
```

AST · строки 10–52

```
11 Инициализирует — : Component(Component) , MipLevel(ExportLOD)
15 Объявляет — UTexture2D* HeightMapTexture = Component.GetHeightmap(true);
16 Ветка препроцессора — #if WITH_EDITOR
17   Если (HeightMapTexture)
19     Если (MipLevel < HeightMapTexture->Source.GetNumMips())
21       Вызывает HeightMapTexture->Source.GetMipData(HeightMipDataSource, MipLevel)
22       Записывает в HeightMipData значение (FColor*)HeightMipDataSource.GetData()
25   Ветка препроцессора — #else
26     Если (HeightMapTexture)
28       Объявляет — FTexturePlatformData* PlatformData = HeightMapTexture->GetPlatformData();
29       Если (MipLevel < PlatformData->Mips.Num())
31         Объявляет — void* MipData = nullptr;
32         Вызывает PlatformData->Mips[MipLevel].BulkData.GetCopy(&MipData, false)
33         Записывает в HeightMipData значение (FColor*)MipData
37 Записывает в ComponentSubsectionSizeQuads значение Component.SubsectionSizeQuads
39 Записывает в ComponentSizeQuads значение Component.ComponentSizeQuads
40 Записывает в ComponentSizeVerts значение (Component.ComponentSizeQuads + 1) >> MipLevel
41 Записывает в ComponentSubsectionSizeVerts значение (ComponentSubsectionSizeQuads + 1) >> MipLevel
42 Записывает в ComponentNumSubsections значение Component.NumSubsections
44 Если (HeightMapTexture)
46   Записывает в HeightmapStride значение HeightMapTexture->GetSizeX() >> MipLevel
47   Записывает в HeightmapComponentOffsetX значение FMath::RoundToInt((HeightMapTexture->GetSizeX() >> MipLevel) * Component.HeightmapScaleBias.Z)
48   Записывает в HeightmapComponentOffsetY значение FMath::RoundToInt((HeightMapTexture->GetSizeY() >> MipLevel) * Component.HeightmapScaleBias.W)
51 Записывает в HeightmapSubsectionOffset значение (ComponentSubsectionSizeQuads + 1) >> MipLevel
```

<a id="sym-197662"></a>

## FGLTFLandscapeComponentDataInterface::ComponentXYToSubsectionXY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 54 · function

```
void FGLTFLandscapeComponentDataInterface::ComponentXYToSubsectionXY(int32 CompX,int32 CompY,int32 & SubNumX,int32 & SubNumY,int32 & SubX,int32 & SubY) const
```

AST · строки 54–76

```
58 Записывает в SubNumX значение (CompX - 1) / (ComponentSubsectionSizeVerts - 1)
59 Записывает в SubNumY значение (CompY - 1) / (ComponentSubsectionSizeVerts - 1)
60 Записывает в SubX значение (CompX - 1) % (ComponentSubsectionSizeVerts - 1) + 1
61 Записывает в SubY значение (CompY - 1) % (ComponentSubsectionSizeVerts - 1) + 1
65 Если (SubNumX < 0)
67   Записывает в SubNumX значение 0
68   Записывает в SubX значение 0
71 Если (SubNumY < 0)
73   Записывает в SubNumY значение 0
74   Записывает в SubY значение 0
```

<a id="sym-197663"></a>

## FGLTFLandscapeComponentDataInterface::TexelXYToIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 78 · function

```
int32 FGLTFLandscapeComponentDataInterface::TexelXYToIndex(int32 TexelX,int32 TexelY) const
```

AST · строки 78–81

```
80 Возвращает TexelY * ComponentNumSubsections * ComponentSubsectionSizeVerts + TexelX
```

<a id="sym-197664"></a>

## FGLTFLandscapeComponentDataInterface::VertexXYToTexelXY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 83 · function

```
void FGLTFLandscapeComponentDataInterface::VertexXYToTexelXY(int32 VertX,int32 VertY,int32 & OutX,int32 & OutY) const
```

AST · строки 83–90

```
85 Объявляет — int32 SubNumX, SubNumY, SubX, SubY;
86 Вызывает ComponentXYToSubsectionXY(VertX, VertY, SubNumX, SubNumY, SubX, SubY)
88 Записывает в OutX значение SubNumX * ComponentSubsectionSizeVerts + SubX
89 Записывает в OutY значение SubNumY * ComponentSubsectionSizeVerts + SubY
```

<a id="sym-197665"></a>

## FGLTFLandscapeComponentDataInterface::VertexIndexToXY

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 92 · function

```
void FGLTFLandscapeComponentDataInterface::VertexIndexToXY(int32 VertexIndex,int32 & OutX,int32 & OutY) const
```

AST · строки 92–96

```
94 Записывает в OutX значение VertexIndex % ComponentSizeVerts
95 Записывает в OutY значение VertexIndex / ComponentSizeVerts
```

<a id="sym-197666"></a>

## FGLTFLandscapeComponentDataInterface::VertexIndexToTexel

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 98 · function

```
int32 FGLTFLandscapeComponentDataInterface::VertexIndexToTexel(int32 VertexIndex) const
```

AST · строки 98–105

```
100 Объявляет — int32 VertX, VertY;
101 Вызывает VertexIndexToXY(VertexIndex, VertX, VertY)
102 Объявляет — int32 TexelX, TexelY;
103 Вызывает VertexXYToTexelXY(VertX, VertY, TexelX, TexelY)
104 Возвращает TexelXYToIndex(TexelX, TexelY)
```

<a id="sym-197667"></a>

## FGLTFLandscapeComponentDataInterface::GetWeightmapTextureData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 107 · function

```
bool FGLTFLandscapeComponentDataInterface::GetWeightmapTextureData(ULandscapeLayerInfoObject * InLayerInfo,TArray<uint8> & OutData,bool bInUseEditingWeightmap,bool bInRemoveSubsectionDuplicates)
```

AST · строки 107–187

```
111 Объявляет — int32 LayerIdx = INDEX_NONE;
112 Объявляет — const TArray<FWeightmapLayerAllocationInfo>& ComponentWeightmapLayerAllocations = Component.GetWeightmapLayerAllocations(bInUseEditingWeightmap);
113 Объявляет — const TArray<UTexture2D*>& ComponentWeightmapTextures = Component.GetWeightmapTextures(bInUseEditingWeightmap);
115 Цикл — for (int32 Idx = 0; Idx < ComponentWeightmapLayerAllocations.Num(); Idx++)
117   Если (ComponentWeightmapLayerAllocations[Idx].LayerInfo == InLayerInfo)
119     Записывает в LayerIdx значение Idx
120     Выходит из ближайшего цикла или switch — break;
123 Если (LayerIdx < 0)
125   Возвращает false
127 Если (ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureIndex >= ComponentWeightmapTextures.Num())
129   Возвращает false
131 Если (ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureChannel >= 4)
133   Возвращает false
136 Объявляет — UTexture2D* WeightMapTexture = ComponentWeightmapTextures[ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureIndex];
138 Если (!WeightMapTexture)
140   Возвращает false
144 Объявляет — int32 WeightmapSize = bInRemoveSubsectionDuplicates ? ((ComponentSubsectionSizeQuads * Component.NumSubsections) + 1) >> MipLevel : ((ComponentSubsectionSizeQuads + 1) * Component.NumSubsections) >> MipLevel;
148 Вызывает OutData.Empty(FMath::Square(WeightmapSize))
149 Вызывает OutData.AddUninitialized(FMath::Square(WeightmapSize))
151 Ветка препроцессора — #if WITH_EDITOR
152   Если (MipLevel >= WeightMapTexture->Source.GetNumMips())
154     Возвращает false
156   Объявляет — TArray64<uint8> MipData;
157   Вызывает WeightMapTexture->Source.GetMipData(MipData, MipLevel)
158   Объявляет — const FColor* WeightMipData = (FColor*)MipData.GetData();
159   Ветка препроцессора — #else
160     Объявляет — FTexturePlatformData* PlatformData = WeightMapTexture->GetPlatformData();
161     Если (MipLevel >= PlatformData->Mips.Num())
163       Возвращает false
165     Объявляет — void* MipData = nullptr;
166     Вызывает PlatformData->Mips[MipLevel].BulkData.GetCopy(&MipData, false)
167     Объявляет — const FColor* WeightMipData = (FColor*)MipData;
170 Если (!WeightMipData)
172   Возвращает false
176 Объявляет — int32 ChannelOffsets[4] = { (int32)STRUCT_OFFSET(FColor, R), (int32)STRUCT_OFFSET(FColor, G), (int32)STRUCT_OFFSET(FColor, B), (int32)STRUCT_OFFSET(FColor, A) };
178 Объявляет — const uint8* SrcTextureData = (const uint8*)WeightMipData + ChannelOffsets[ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureChannel];
180 Цикл — for (int32 i = 0; i < FMath::Square(WeightmapSize); i++)
183   Записывает в OutData[i] значение bInRemoveSubsectionDuplicates ? SrcTextureData[VertexIndexToTexel(i) * sizeof(FColor)] : SrcTextureData[i * sizeof(FColor)]
186 Возвращает true
```

<a id="sym-197668"></a>

## FGLTFLandscapeComponentDataInterface::GetHeightData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 189 · function

```
FColor FGLTFLandscapeComponentDataInterface::GetHeightData(int32 LocalX,int32 LocalY) const
```

AST · строки 189–200

```
191 Если (HeightMipData == nullptr)
193   Возвращает FColor(0, 0, 0, 0)
196 Объявляет — int32 TexelX, TexelY;
197 Вызывает VertexXYToTexelXY(LocalX, LocalY, TexelX, TexelY)
199 Возвращает HeightMipData[TexelX + HeightmapComponentOffsetX + (TexelY + HeightmapComponentOffsetY) * HeightmapStride]
```

<a id="sym-197669"></a>

## FGLTFLandscapeComponentDataInterface::GetXYOffsetData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 203 · function

```
FColor FGLTFLandscapeComponentDataInterface::GetXYOffsetData(int32 LocalX,int32 LocalY) const
```

Возвращает результат FColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает FColor()
```

<a id="sym-197670"></a>

## FGLTFLandscapeComponentDataInterface::GetXYOffset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 209 · function

```
void FGLTFLandscapeComponentDataInterface::GetXYOffset(int32 X,int32 Y,float & XOffset,float & YOffset) const
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-197671"></a>

## FGLTFLandscapeComponentDataInterface::GetPositionNormalUV

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFLandscapeComponentDataInterface.cpp, строка 213 · function

```
void FGLTFLandscapeComponentDataInterface::GetPositionNormalUV(int32 LocalX,int32 LocalY,FVector3f & Position,FVector3f & Normal,FVector2f & UV) const
```

AST · строки 213–232

```
219 Объявляет — FColor Data = GetHeightData(LocalX, LocalY);
220 Объявляет — FVector TangentZ = LandscapeDataAccess::UnpackNormal(Data);
221 Объявляет — FVector TangentX = FVector(TangentZ.Z, 0.f, -TangentZ.X);
222 Объявляет — FVector TangentY = TangentZ ^ TangentX;
224 Объявляет — float Height = LandscapeDataAccess::UnpackHeight(Data);
226 Объявляет — const float ScaleFactor = (float)ComponentSizeQuads / (float)(ComponentSizeVerts - 1);
227 Записывает в Position значение FVector3f(LocalX * ScaleFactor, LocalY * ScaleFactor, Height)
229 Записывает в Normal значение FVector3f(TangentZ.X, TangentZ.Y, TangentZ.Z)
230 Записывает в UV значение FVector2f(Component.GetSectionBase().X + LocalX * ScaleFactor, Component.GetSectionBase().Y + LocalY * ScaleFactor)
```

<a id="sym-197672"></a>

## FGLTFProxyMaterialUtilities::CreateProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 13 · function

```
UMaterialInstanceConstant * FGLTFProxyMaterialUtilities::CreateProxyMaterial(EGLTFJsonShadingModel ShadingModel,UObject * Outer,FName Name,EObjectFlags Flags)
```

AST · строки 13–19

```
16 Объявляет — UMaterialInstanceConstant* MaterialInstance = NewObject<UMaterialInstanceConstant>(Outer, Name, Flags);
17 Записывает в MaterialInstance->Parent значение GetBaseMaterial(ShadingModel)
18 Возвращает MaterialInstance
```

<a id="sym-197673"></a>

## FGLTFProxyMaterialUtilities::IsProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 22 · function

```
bool FGLTFProxyMaterialUtilities::IsProxyMaterial(const UMaterial * Material)
```

AST с фрагментами · строки 22–25

```
24 Возвращает Material != nullptr && Material->GetPathName().StartsWith(PROXY_MATERIAL_ROOT_PATH PROXY_MATERIAL_NAME_PREFIX)
```

<a id="sym-197674"></a>

## FGLTFProxyMaterialUtilities::IsProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 27 · function

```
bool FGLTFProxyMaterialUtilities::IsProxyMaterial(const UMaterialInterface * Material)
```

AST · строки 27–30

```
29 Возвращает Material != nullptr && IsProxyMaterial(Material->GetMaterial())
```

<a id="sym-197675"></a>

## FGLTFProxyMaterialUtilities::GetBaseMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 32 · function

```
UMaterial * FGLTFProxyMaterialUtilities::GetBaseMaterial(EGLTFJsonShadingModel ShadingModel)
```

AST с фрагментами · строки 32–55

```
34 Объявляет — constexpr int32 NumMaterials = static_cast<int32>(EGLTFJsonShadingModel::NumShadingModels);
35 Объявляет — static UMaterial* Materials[NumMaterials] = { nullptr };
37 Объявляет — const int32 Index = static_cast<int32>(ShadingModel);
38 Если (Index < 0 || NumMaterials <= Index)
40   Вызывает checkNoEntry()
41   Возвращает nullptr
44 Объявляет — UMaterial* Material = Materials[Index];
45 Если (Material == nullptr)
47   Объявляет — const FString Name = FGLTFJsonUtilities::GetValue(ShadingModel);
48   Объявляет — const FString Path = PROXY_MATERIAL_ROOT_PATH PROXY_MATERIAL_NAME_PREFIX + Name + TEXT(".") PROXY_MATERIAL_NAME_PREFIX + Name;
50   Записывает в Material значение LoadObject<UMaterial>(nullptr, *Path)
51   Записывает в Materials[Index] значение Material
54 Возвращает Material
```

<a id="sym-197676"></a>

## FGLTFProxyMaterialUtilities::GetProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 57 · function

```
UMaterialInterface * FGLTFProxyMaterialUtilities::GetProxyMaterial(UMaterialInterface * OriginalMaterial)
```

AST · строки 57–61

```
59 Объявляет — UGLTFMaterialExportOptions* UserData = OriginalMaterial->GetAssetUserData<UGLTFMaterialExportOptions>();
60 Возвращает UserData != nullptr ? UserData->Proxy : nullptr
```

<a id="sym-197677"></a>

## FGLTFProxyMaterialUtilities::SetProxyMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 63 · function

```
void FGLTFProxyMaterialUtilities::SetProxyMaterial(UMaterialInterface * OriginalMaterial,UMaterialInterface * ProxyMaterial)
```

AST · строки 63–74

```
65 Объявляет — UGLTFMaterialExportOptions* UserData = OriginalMaterial->GetAssetUserData<UGLTFMaterialExportOptions>();
66 Если (UserData == nullptr)
68   Записывает в UserData значение NewObject<UGLTFMaterialExportOptions>(OriginalMaterial, NAME_None, RF_Public | RF_Transactional)
69   Вызывает OriginalMaterial->AddAssetUserData(UserData)
72 Записывает в UserData->Proxy значение ProxyMaterial
73 Вызывает OriginalMaterial->Modify()
```

<a id="sym-197678"></a>

## FGLTFProxyMaterialUtilities::GetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 76 · function

```
bool FGLTFProxyMaterialUtilities::GetParameterValue(const UMaterialInterface * Material,const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue,bool NonDefaultOnly)
```

AST · строки 76–95

```
78 Объявляет — float Value;
79 Если (!Material->GetScalarParameterValue(ParameterInfo, Value, NonDefaultOnly))
81   Возвращает false
84 Если (NonDefaultOnly)
86   Объявляет — float DefaultValue;
87   Если (!Material->GetScalarParameterDefaultValue(ParameterInfo, DefaultValue) || DefaultValue == Value)
89     Возвращает false
93 Записывает в OutValue значение Value
94 Возвращает true
```

<a id="sym-197679"></a>

## FGLTFProxyMaterialUtilities::GetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 97 · function

```
bool FGLTFProxyMaterialUtilities::GetParameterValue(const UMaterialInterface * Material,const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue,bool NonDefaultOnly)
```

AST · строки 97–116

```
99 Объявляет — FLinearColor Value;
100 Если (!Material->GetVectorParameterValue(ParameterInfo, Value, NonDefaultOnly))
102   Возвращает false
105 Если (NonDefaultOnly)
107   Объявляет — FLinearColor DefaultValue;
108   Если (!Material->GetVectorParameterDefaultValue(ParameterInfo, DefaultValue) || DefaultValue == Value)
110     Возвращает false
114 Записывает в OutValue значение Value
115 Возвращает true
```

<a id="sym-197680"></a>

## FGLTFProxyMaterialUtilities::GetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 118 · function

```
bool FGLTFProxyMaterialUtilities::GetParameterValue(const UMaterialInterface * Material,const FHashedMaterialParameterInfo & ParameterInfo,UTexture * & OutValue,bool NonDefaultOnly)
```

AST · строки 118–137

```
120 Объявляет — UTexture* Value;
121 Если (!Material->GetTextureParameterValue(ParameterInfo, Value, NonDefaultOnly))
123   Возвращает false
126 Если (NonDefaultOnly)
128   Объявляет — UTexture* DefaultValue;
129   Если (!Material->GetTextureParameterDefaultValue(ParameterInfo, DefaultValue) || DefaultValue == Value)
131     Возвращает false
135 Записывает в OutValue значение Value
136 Возвращает true
```

<a id="sym-197681"></a>

## FGLTFProxyMaterialUtilities::SetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 141 · function

```
void FGLTFProxyMaterialUtilities::SetParameterValue(UMaterialInstanceConstant * Material,const FHashedMaterialParameterInfo & ParameterInfo,float Value,bool NonDefaultOnly)
```

AST · строки 141–153

```
143 Если (NonDefaultOnly)
145   Объявляет — float DefaultValue;
146   Если (!Material->GetScalarParameterDefaultValue(ParameterInfo, DefaultValue) || DefaultValue == Value)
148     Завершает вызов без значения
152 Вызывает Material->SetScalarParameterValueEditorOnly(FMaterialParameterInfo(ParameterInfo), Value)
```

<a id="sym-197682"></a>

## FGLTFProxyMaterialUtilities::SetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 155 · function

```
void FGLTFProxyMaterialUtilities::SetParameterValue(UMaterialInstanceConstant * Material,const FHashedMaterialParameterInfo & ParameterInfo,const FLinearColor & Value,bool NonDefaultOnly)
```

AST · строки 155–167

```
157 Если (NonDefaultOnly)
159   Объявляет — FLinearColor DefaultValue;
160   Если (!Material->GetVectorParameterDefaultValue(ParameterInfo, DefaultValue) || DefaultValue == Value)
162     Завершает вызов без значения
166 Вызывает Material->SetVectorParameterValueEditorOnly(FMaterialParameterInfo(ParameterInfo), Value)
```

<a id="sym-197683"></a>

## FGLTFProxyMaterialUtilities::SetParameterValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 169 · function

```
void FGLTFProxyMaterialUtilities::SetParameterValue(UMaterialInstanceConstant * Material,const FHashedMaterialParameterInfo & ParameterInfo,UTexture * Value,bool NonDefaultOnly)
```

AST · строки 169–181

```
171 Если (NonDefaultOnly)
173   Объявляет — UTexture* DefaultValue;
174   Если (!Material->GetTextureParameterDefaultValue(ParameterInfo, DefaultValue) || DefaultValue == Value)
176     Завершает вызов без значения
180 Вызывает Material->SetTextureParameterValueEditorOnly(FMaterialParameterInfo(ParameterInfo), Value)
```

<a id="sym-197684"></a>

## FGLTFProxyMaterialUtilities::GetTwoSided

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 185 · function

```
bool FGLTFProxyMaterialUtilities::GetTwoSided(const UMaterialInterface * Material,bool & OutValue,bool NonDefaultOnly)
```

AST · строки 185–197

```
187 Объявляет — const bool DefaultValue = Material->GetMaterial()->IsTwoSided();
188 Объявляет — const bool Value = Material->IsTwoSided();
190 Если (NonDefaultOnly && Value == DefaultValue)
192   Возвращает false
195 Записывает в OutValue значение Value
196 Возвращает true
```

<a id="sym-197685"></a>

## FGLTFProxyMaterialUtilities::GetIsThinSurface

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 199 · function

```
bool FGLTFProxyMaterialUtilities::GetIsThinSurface(const UMaterialInterface * Material,bool & OutValue,bool NonDefaultOnly)
```

AST · строки 199–211

```
201 Объявляет — const bool DefaultValue = Material->GetMaterial()->IsThinSurface();
202 Объявляет — const bool Value = Material->IsThinSurface();
204 Если (NonDefaultOnly && Value == DefaultValue)
206   Возвращает false
209 Записывает в OutValue значение Value
210 Возвращает true
```

<a id="sym-197686"></a>

## FGLTFProxyMaterialUtilities::GetBlendMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 213 · function

```
bool FGLTFProxyMaterialUtilities::GetBlendMode(const UMaterialInterface * Material,EBlendMode & OutValue,bool NonDefaultOnly)
```

AST · строки 213–225

```
215 Объявляет — const EBlendMode DefaultValue = Material->GetMaterial()->GetBlendMode();
216 Объявляет — const EBlendMode Value = Material->GetBlendMode();
218 Если (NonDefaultOnly && Value == DefaultValue)
220   Возвращает false
223 Записывает в OutValue значение Value
224 Возвращает true
```

<a id="sym-197687"></a>

## FGLTFProxyMaterialUtilities::GetOpacityMaskClipValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 227 · function

```
bool FGLTFProxyMaterialUtilities::GetOpacityMaskClipValue(const UMaterialInterface * Material,float & OutValue,bool NonDefaultOnly)
```

AST · строки 227–239

```
229 Объявляет — const float DefaultValue = Material->GetMaterial()->GetOpacityMaskClipValue();
230 Объявляет — const float Value = Material->GetOpacityMaskClipValue();
232 Если (NonDefaultOnly && Value == DefaultValue)
234   Возвращает false
237 Записывает в OutValue значение Value
238 Возвращает true
```

<a id="sym-197688"></a>

## FGLTFProxyMaterialUtilities::SetTwoSided

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 242 · function

```
void FGLTFProxyMaterialUtilities::SetTwoSided(UMaterialInstanceConstant * Material,bool Value,bool NonDefaultOnly)
```

AST · строки 242–256

```
244 Если (NonDefaultOnly)
246   Объявляет — const bool DefaultValue = Material->Parent->IsTwoSided();
247   Если (DefaultValue == Value)
249     Завершает вызов без значения
253 Записывает в Material->BasePropertyOverrides.bOverride_TwoSided значение true
254 Записывает в Material->BasePropertyOverrides.TwoSided значение Value
255 Записывает в Material->TwoSided значение Value
```

<a id="sym-197689"></a>

## FGLTFProxyMaterialUtilities::SetIsThinSurface

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 258 · function

```
void FGLTFProxyMaterialUtilities::SetIsThinSurface(UMaterialInstanceConstant * Material,bool Value,bool NonDefaultOnly)
```

AST · строки 258–272

```
260 Если (NonDefaultOnly)
262   Объявляет — const bool DefaultValue = Material->Parent->IsThinSurface();
263   Если (DefaultValue == Value)
265     Завершает вызов без значения
269 Записывает в Material->BasePropertyOverrides.bOverride_bIsThinSurface значение true
270 Записывает в Material->BasePropertyOverrides.bIsThinSurface значение Value
271 Записывает в Material->bIsThinSurface значение Value
```

<a id="sym-197690"></a>

## FGLTFProxyMaterialUtilities::SetBlendMode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 274 · function

```
void FGLTFProxyMaterialUtilities::SetBlendMode(UMaterialInstanceConstant * Material,EBlendMode Value,bool NonDefaultOnly)
```

AST · строки 274–288

```
276 Если (NonDefaultOnly)
278   Объявляет — const EBlendMode DefaultValue = Material->Parent->GetBlendMode();
279   Если (DefaultValue == Value)
281     Завершает вызов без значения
285 Записывает в Material->BasePropertyOverrides.bOverride_BlendMode значение true
286 Записывает в Material->BasePropertyOverrides.BlendMode значение Value
287 Записывает в Material->BlendMode значение Value
```

<a id="sym-197691"></a>

## FGLTFProxyMaterialUtilities::SetOpacityMaskClipValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/GLTFProxyMaterialUtilities.cpp, строка 290 · function

```
void FGLTFProxyMaterialUtilities::SetOpacityMaskClipValue(UMaterialInstanceConstant * Material,float Value,bool NonDefaultOnly)
```

AST · строки 290–304

```
292 Если (NonDefaultOnly)
294   Объявляет — const float DefaultValue = Material->Parent->GetOpacityMaskClipValue();
295   Если (DefaultValue == Value)
297     Завершает вызов без значения
301 Записывает в Material->BasePropertyOverrides.bOverride_OpacityMaskClipValue значение true
302 Записывает в Material->BasePropertyOverrides.OpacityMaskClipValue значение Value
303 Записывает в Material->OpacityMaskClipValue значение Value
```

<a id="sym-197692"></a>

## UE::MeshParser::Private::Equals

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 18 · function

```
bool UE::MeshParser::Private::Equals(const T & A,const T & B)
```

Возвращает результат A.Equals с аргументами B, UE_SMALL_NUMBER. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает A.Equals(B, UE_SMALL_NUMBER)
```

<a id="sym-197693"></a>

## UE::MeshParser::Private::Equals

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 23 · function

```
bool UE::MeshParser::Private::Equals(const FColor & A,const FColor & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 23–26

```
25 Возвращает A == B
```

<a id="sym-197694"></a>

## UE::MeshParser::Private::CheckCompareSetValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 29 · function

```
bool UE::MeshParser::Private::CheckCompareSetValue(bool & IsSet,T & StoredValue,const T & ToSetValue)
```

AST · строки 29–40

```
31 Если (IsSet)
33   Возвращает Equals(StoredValue, ToSetValue)
36 Записывает в IsSet значение true
37 Записывает в StoredValue значение ToSetValue
39 Возвращает true
```

<a id="sym-197695"></a>

## UE::MeshParser::Private::DoesBufferHasZeroVector

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 43 · function

```
bool UE::MeshParser::Private::DoesBufferHasZeroVector(TArray<T> Buffer,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 43–55

```
45 Перебор — for (const T& Value : Buffer)
47   Если (FMath::Abs(Value.X) <= Tolerance && FMath::Abs(Value.Y) <= Tolerance && FMath::Abs(Value.Z) <= Tolerance)
51     Возвращает true
54 Возвращает false
```

<a id="sym-197696"></a>

## UE::MeshParser::Private::FVertexIdTracker::FVertexIdTracker

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 63 · function

```
UE::MeshParser::Private::FVertexIdTracker::FVertexIdTracker(const int32 & InExportedVertexId,const FVertexID & InVertexId,const FVertexInstanceID & InVertexInstanceId)
```

AST · строки 63–68

```
64 Инициализирует — : ExportedVertexId(InExportedVertexId) , VertexId(InVertexId) , VertexInstanceId(InVertexInstanceId)
67 Пустое тело функции.
```

<a id="sym-197697"></a>

## UE::MeshParser::FMeshPrimitiveDescription::IsEmpty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 76 · function

```
bool UE::MeshParser::FMeshPrimitiveDescription::IsEmpty()
```

AST · строки 76–79

```
78 Возвращает !(Indices.Num() && Positions.Num())
```

<a id="sym-197698"></a>

## UE::MeshParser::FMeshPrimitiveDescription::PrepareContainers

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 82 · function

```
void UE::MeshParser::FMeshPrimitiveDescription::PrepareContainers(const int32 & IndexCount,const int32 & AttributesCount,const int32 & UVCount,bool bPrepareVertexColors,const int32 & TargetCount)
```

AST · строки 82–102

```
84 Вызывает Indices.Reserve(IndexCount)
85 Вызывает Positions.SetNumZeroed(AttributesCount)
86 Если (bPrepareVertexColors)
86   Вызывает VertexColors.SetNumZeroed(AttributesCount)
87 Вызывает Normals.SetNumZeroed(AttributesCount)
88 Вызывает Tangents.SetNumZeroed(AttributesCount)
89 Вызывает UVs.AddDefaulted(UVCount)
90 Цикл — for (size_t UVIndex = 0; UVIndex < UVCount; UVIndex++)
92   Вызывает UVs[UVIndex].SetNumZeroed(AttributesCount)
95 Вызывает Targets.SetNum(TargetCount)
96 Цикл — for (size_t TargetCounter = 0; TargetCounter < TargetCount; TargetCounter++)
98   Объявляет — FPrimitiveTargetDescription& TargetDescription = Targets[TargetCounter];
99   Вызывает TargetDescription.Positions.SetNumZeroed(AttributesCount)
100   Вызывает TargetDescription.Normals.SetNumZeroed(AttributesCount)
```

<a id="sym-197699"></a>

## UE::MeshParser::FMeshPrimitiveDescription::PrepareJointContainers

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 104 · function

```
void UE::MeshParser::FMeshPrimitiveDescription::PrepareJointContainers(const uint32 & JointGroupCount,const int32 & AttributesCount)
```

AST · строки 104–113

```
106 Вызывает JointInfluences.AddDefaulted(JointGroupCount)
107 Вызывает JointWeights.AddDefaulted(JointGroupCount)
108 Цикл — for (size_t GroupIndex = 0; GroupIndex < JointGroupCount; GroupIndex++)
110   Вызывает JointInfluences[GroupIndex].SetNumZeroed(AttributesCount)
111   Вызывает JointWeights[GroupIndex].SetNumZeroed(AttributesCount)
```

<a id="sym-197700"></a>

## UE::MeshParser::FExportConfigs::FExportConfigs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 115 · function

```
UE::MeshParser::FExportConfigs::FExportConfigs(bool bInExportVertexSkinWeights,bool bInExportVertexColors,const USplineMeshComponent * InSplineMeshComponent,int32 InSkeletonInfluenceCountPerGroup,bool bInExportMorphTargets)
```

AST · строки 115–126

```
120 Инициализирует — : bExportVertexSkinWeights(bInExportVertexSkinWeights) , bExportVertexColors(bInExportVertexColors) , SplineMeshComponent(InSplineMeshComponent) , SkeletonInfluenceCountPerGroup(InSkeletonInfluenceCountPerGroup) , bExportMorphTargets(bInExportMorphTargets)
125 Пустое тело функции.
```

<a id="sym-197701"></a>

## UE::MeshParser::FMeshDescriptionParser::FMeshDescriptionParser

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 133 · function

```
UE::MeshParser::FMeshDescriptionParser::FMeshDescriptionParser(const FMeshDescription * InMeshDescription,const TArray<T> & InMaterialSlots)
```

AST · строки 133–206

```
134 Инициализирует — : MeshDescription(InMeshDescription) , MaterialSlots(InMaterialSlots)
137 Объявляет — FStaticMeshConstAttributes MeshAttributes(*MeshDescription);
140 Записывает в VertexPositions значение MeshAttributes.GetVertexPositions()
141 Записывает в VertexInstanceNormals значение MeshAttributes.GetVertexInstanceNormals()
142 Записывает в VertexInstanceTangents значение MeshAttributes.GetVertexInstanceTangents()
143 Записывает в VertexInstanceBinormalSigns значение MeshAttributes.GetVertexInstanceBinormalSigns()
144 Записывает в VertexInstanceUVs значение MeshAttributes.GetVertexInstanceUVs()
145 Записывает в VertexInstanceColors значение MeshAttributes.GetVertexInstanceColors()
147 Записывает в VertexInstanceIdToVertexId значение MeshAttributes.GetVertexInstanceVertexIndices().GetRawArray()
148 Записывает в PolygonGroupMaterialSlotNames значение MeshAttributes.GetPolygonGroupMaterialSlotNames()
151 Если (std::is_same_v<T, FSkeletalMaterial>)
153   Объявляет — FSkeletalMeshConstAttributes SkeletalMeshAttributes(*MeshDescription);
154   Объявляет — TArray<FName> MorphTargetNames = SkeletalMeshAttributes.GetMorphTargetNames();
156   Вызывает MorphTargetNames.Sort([](const FName& Left, const FName Right) { return Left.ToString() < Right.ToString(); })
161   Вызывает TargetVertexPositionDeltas.Reserve(MorphTargetNames.Num())
162   Вызывает TargetVertexInstanceNormalDeltas.Reserve(MorphTargetNames.Num())
163   Вызывает TargetNames.Reserve(MorphTargetNames.Num())
165   Перебор — for (const FName& MorphTargetName : MorphTargetNames)
167     Если (SkeletalMeshAttributes.HasMorphTargetPositionsAttribute(MorphTargetName) || SkeletalMeshAttributes.HasMorphTargetNormalsAttribute(MorphTargetName))
169       Вызывает TargetNames.Add(MorphTargetName.ToString())
171     Иначе
173       Переходит к следующей итерации — continue;
176     Если (SkeletalMeshAttributes.HasMorphTargetPositionsAttribute(MorphTargetName))
178       Вызывает TargetVertexPositionDeltas.Add(SkeletalMeshAttributes.GetVertexMorphPositionDelta(MorphTargetName))
180     Иначе
182       Вызывает TargetVertexPositionDeltas.AddDefaulted()
185     Если (SkeletalMeshAttributes.HasMorphTargetNormalsAttribute(MorphTargetName))
187       Вызывает TargetVertexInstanceNormalDeltas.Add(SkeletalMeshAttributes.GetVertexInstanceMorphNormalDelta(MorphTargetName))
189     Иначе
191       Вызывает TargetVertexInstanceNormalDeltas.AddDefaulted()
195   Записывает в NumOfTargets значение TargetNames.Num()
197 Иначе
199   Записывает в NumOfTargets значение 0
203 Записывает в MeshDetails.UVCount значение VertexInstanceUVs.GetNumChannels()
204 Записывает в MeshDetails.NumberOfPrimitives значение MeshDescription->PolygonGroups().Num()
205 Записывает в MeshDetails.bHasVertexColors значение MeshDescription->VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::Color)
```

<a id="sym-197702"></a>

## UE::MeshParser::FMeshDescriptionParser::FMeshDescriptionParser::__anonfe4e35130102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 157 · function

```
UE::MeshParser::FMeshDescriptionParser::FMeshDescriptionParser::__anonfe4e35130102(const FName& Left, const FName Right)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — []
158 Возвращает Left.ToString() < Right.ToString()
```

<a id="sym-197703"></a>

## UE::MeshParser::FMeshDescriptionParser::Parse

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 209 · function

```
void UE::MeshParser::FMeshDescriptionParser::Parse(TArray<FMeshPrimitiveDescription> & OutMeshPrimitiveDescriptions,TArray<FString> & OutTargetNames,const FExportConfigs & ExportConfigs)
```

AST · строки 209–257

```
211 Объявляет — using namespace Private;
213 Записывает в OutTargetNames значение TargetNames
216 Перебор — for (const FPolygonGroupID& PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
219   Объявляет — const TArrayView<const FTriangleID>& TriangleIDs = MeshDescription->GetPolygonGroupTriangles(PolygonGroupID);
222   Объявляет — FMeshPrimitiveDescription& MeshPrimitiveDescription = OutMeshPrimitiveDescriptions.AddDefaulted_GetRef();
224   Если (TriangleIDs.Num() == 0)
227     Переходит к следующей итерации — continue;
234   Если (!ParseVertexBased(TriangleIDs, MeshPrimitiveDescription, ExportConfigs))
237     Записывает в MeshPrimitiveDescription значение FMeshPrimitiveDescription()
239     Вызывает ParseVertexInstanceBased(TriangleIDs, MeshPrimitiveDescription, ExportConfigs)
243   Записывает в MeshPrimitiveDescription.MaterialIndex значение GetMaterialIndex(PolygonGroupID)
245   Если (MeshPrimitiveDescription.Tangents.Num() > 0 && DoesBufferHasZeroVector(MeshPrimitiveDescription.Tangents))
248     Вызывает MeshPrimitiveDescription.Tangents.Reset()
251   Если (MeshPrimitiveDescription.Normals.Num() > 0 && DoesBufferHasZeroVector(MeshPrimitiveDescription.Normals))
254     Вызывает MeshPrimitiveDescription.Normals.Reset()
```

<a id="sym-197704"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexBased

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 260 · function

```
bool UE::MeshParser::FMeshDescriptionParser::ParseVertexBased(const TArrayView<const FTriangleID> & TriangleIDs,FMeshPrimitiveDescription & MeshPrimitiveDescription,const FExportConfigs & ExportConfigs)
```

AST · строки 260–513

```
262 Объявляет — using namespace Private;
264 Объявляет — const int32 TrianglesCount = TriangleIDs.Num();
265 Объявляет — const int32 VertexInstanceCount = TrianglesCount * 3;
267 Объявляет — TSet<FVertexID> UniqueVertexIDs;
268 Вызывает UniqueVertexIDs.Reserve(VertexInstanceCount)
269 Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
271   Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
272   Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
274     Объявляет — FVertexID VertexID = VertexInstanceIdToVertexId[VertexInstanceID];
275     Вызывает UniqueVertexIDs.Add(VertexID)
278 Объявляет — const int32 VertexCount = UniqueVertexIDs.Num();
279 Объявляет — TMap<int32, int32> OriginalToExportedVertexIdMap;
281 Объявляет — auto GetOriginalAndExportedVertexIDs = [&OriginalToExportedVertexIdMap](TConstArrayView<FVertexID>& LocalVertexInstanceIdToVertexId, const FVertexID& VertexInstanceID, FVertexID& VertexID, int32& ExportedVertexID) { if (LocalVertexInstanceIdToVertexId.Num() < VertexInstanceID) { return false; } VertexID = LocalVertexInstanceIdToVertexId[VertexInstanceID]; int32* ExportedVertexIDPtr = OriginalToExportedVertexIdMap.Find(VertexID); if (!ExportedVertexIDPtr) { return false; } ExportedVertexID = *ExportedVertexIDPtr; return true; };
303 Операция — struct FVertexAttributesSetTracker { TArray<bool> VertexColors; TArray<bool> Normals; TArray<bool> Tangents; TArray<TArray<bool>> UVs; TArray<TArray<bool>> TargetNormals; FVertexAttributesSetTracker(int32 VertexCount, int32 UVCount, int32 TargetCount) { VertexColors.SetNumZeroed(VertexCount); Normals.SetNumZeroed(VertexCount); Tangents.SetNumZeroed(VertexCount); for (size_t UVIndex = 0; UVIndex < UVCount; UVIndex++) { UVs.AddDefaulted_GetRef().SetNumZeroed(VertexCount); } for (size_t TargetCounter = 0; TargetCounter < TargetCount; TargetCounter++) { TargetNormals.AddDefaulted_GetRef().SetNumZeroed(VertexCount); } } }
326 Объявляет — FVertexAttributesSetTracker AttributesSetTracker(VertexCount, MeshDetails.UVCount, NumOfTargets);
328 Объявляет — const bool bCanExportVertexColors = MeshDetails.bHasVertexColors && ExportConfigs.bExportVertexColors;
332 Вызывает MeshPrimitiveDescription.PrepareContainers(VertexInstanceCount, VertexCount, MeshDetails.UVCount, bCanExportVertexColors, NumOfTargets)
334 Объявляет — TArray<FVertexIdTracker> VertexIdTrackers;
335 Вызывает VertexIdTrackers.Reserve(TriangleIDs.Num() * 3)
337 Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
339   Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
340   Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
342     Объявляет — FVertexID OriginalVertexID = VertexInstanceIdToVertexId[VertexInstanceID];
343     Объявляет — int32* ExportedVertexIDPtr = OriginalToExportedVertexIdMap.Find(OriginalVertexID);
344     Объявляет — int32 ExportedVertexID = ExportedVertexIDPtr ? *ExportedVertexIDPtr : OriginalToExportedVertexIdMap.Num();
346     Вызывает VertexIdTrackers.Add(FVertexIdTracker(ExportedVertexID, OriginalVertexID, VertexInstanceID))
348     Вызывает MeshPrimitiveDescription.Indices.Add(ExportedVertexID)
351     Если (!ExportedVertexIDPtr)
353       Вызывает OriginalToExportedVertexIdMap.Add(OriginalVertexID, ExportedVertexID)
355       Записывает в MeshPrimitiveDescription.Positions[ExportedVertexID] значение VertexPositions[OriginalVertexID]
360     Если (!CheckCompareSetValue(AttributesSetTracker.Normals[ExportedVertexID], MeshPrimitiveDescription.Normals[ExportedVertexID], VertexInstanceNormals[VertexInstanceID]))
362       Возвращает false
364     Если (!CheckCompareSetValue(AttributesSetTracker.Tangents[ExportedVertexID], MeshPrimitiveDescription.Tangents[ExportedVertexID], FVector4f(VertexInstanceTangents[VertexInstanceID], VertexInstanceBinormalSigns[VertexInstanceID])))
366       Возвращает false
369     Цикл — for (size_t UVIndex = 0; UVIndex < MeshDetails.UVCount; UVIndex++)
371       Если (!CheckCompareSetValue(AttributesSetTracker.UVs[UVIndex][ExportedVertexID], MeshPrimitiveDescription.UVs[UVIndex][ExportedVertexID], VertexInstanceUVs.Get(VertexInstanceID, UVIndex)))
373         Возвращает false
379 Если (ExportConfigs.bExportMorphTargets)
382   Цикл — for (size_t TargetCounter = 0; TargetCounter < NumOfTargets; TargetCounter++)
384     Записывает в MeshPrimitiveDescription.Targets[TargetCounter].bHasPositions значение TargetVertexPositionDeltas[TargetCounter].IsValid()
385     Записывает в MeshPrimitiveDescription.Targets[TargetCounter].bHasNormals значение TargetVertexInstanceNormalDeltas[TargetCounter].IsValid()
387     Если (MeshPrimitiveDescription.Targets[TargetCounter].bHasPositions)
389       Если (MeshPrimitiveDescription.Targets[TargetCounter].bHasNormals)
392         Перебор — for (const FVertexIdTracker& VertexIdTracker : VertexIdTrackers)
394           Объявляет — int32 ExportedVertexID = VertexIdTracker.ExportedVertexId;
395           Объявляет — FVertexID OriginalVertexID = VertexIdTracker.VertexId;
396           Объявляет — FVertexInstanceID VertexInstanceID = VertexIdTracker.VertexInstanceId;
398           Записывает в MeshPrimitiveDescription.Targets[TargetCounter].Positions[ExportedVertexID] значение TargetVertexPositionDeltas[TargetCounter][OriginalVertexID]
400           Если (!CheckCompareSetValue(AttributesSetTracker.TargetNormals[TargetCounter][ExportedVertexID], MeshPrimitiveDescription.Targets[TargetCounter].Normals[ExportedVertexID], TargetVertexInstanceNormalDeltas[TargetCounter][VertexInstanceID]))
404             Возвращает false
408       Иначе
411         Перебор — for (const FVertexIdTracker& VertexIdTracker : VertexIdTrackers)
413           Объявляет — int32 ExportedVertexID = VertexIdTracker.ExportedVertexId;
414           Объявляет — FVertexID OriginalVertexID = VertexIdTracker.VertexId;
415           Объявляет — FVertexInstanceID VertexInstanceID = VertexIdTracker.VertexInstanceId;
417           Записывает в MeshPrimitiveDescription.Targets[TargetCounter].Positions[ExportedVertexID] значение TargetVertexPositionDeltas[TargetCounter][OriginalVertexID]
421     Иначе
421       Если (MeshPrimitiveDescription.Targets[TargetCounter].bHasNormals)
425         Перебор — for (const FVertexIdTracker& VertexIdTracker : VertexIdTrackers)
427           Объявляет — int32 ExportedVertexID = VertexIdTracker.ExportedVertexId;
428           Объявляет — FVertexID OriginalVertexID = VertexIdTracker.VertexId;
429           Объявляет — FVertexInstanceID VertexInstanceID = VertexIdTracker.VertexInstanceId;
431           Если (!CheckCompareSetValue(AttributesSetTracker.TargetNormals[TargetCounter][ExportedVertexID], MeshPrimitiveDescription.Targets[TargetCounter].Normals[ExportedVertexID], TargetVertexInstanceNormalDeltas[TargetCounter][VertexInstanceID]))
435             Возвращает false
443 Если (bCanExportVertexColors)
445   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
447     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
448     Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
450       Объявляет — FVertexID VertexID = INDEX_NONE;
450       Объявляет — int32 ExportedVertexID = INDEX_NONE;
451       Если (!GetOriginalAndExportedVertexIDs(VertexInstanceIdToVertexId, VertexInstanceID, VertexID, ExportedVertexID))
453         Возвращает false
456       Объявляет — const FVector4f& SourceVertexColor = VertexInstanceColors[VertexInstanceID];
457       Если (!CheckCompareSetValue(AttributesSetTracker.VertexColors[ExportedVertexID], MeshPrimitiveDescription.VertexColors[ExportedVertexID], FLinearColor(SourceVertexColor).ToFColor(true)))
459         Возвращает false
465 Если (ExportConfigs.bExportVertexSkinWeights)
467   Объявляет — FSkeletalMeshConstAttributes SkeletalMeshAttributes(*MeshDescription);
468   Объявляет — FSkinWeightsVertexAttributesConstRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights();
471   Объявляет — int32 MaxBoneInfluences = 0;
472   Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
474     Объявляет — const FVertexBoneWeightsConst BoneWeights = VertexSkinWeights.Get(VertexID);
475     Если (MaxBoneInfluences < BoneWeights.Num())
477       Записывает в MaxBoneInfluences значение BoneWeights.Num()
481   Объявляет — const uint32 JointGroupCount = (MaxBoneInfluences + 3) / 4;
482   Вызывает MeshPrimitiveDescription.PrepareJointContainers(JointGroupCount, VertexCount)
484   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
486     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
487     Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
489       Объявляет — FVertexID VertexID = INDEX_NONE;
489       Объявляет — int32 ExportedVertexID = INDEX_NONE;
490       Если (!GetOriginalAndExportedVertexIDs(VertexInstanceIdToVertexId, VertexInstanceID, VertexID, ExportedVertexID))
492         Возвращает false
495       Объявляет — int32 GroupCounter = 0;
496       Объявляет — int32 NumInfluences = 0;
497       Объявляет — int32 InGroupInfluenceCounter = 0;
498       Объявляет — const FVertexBoneWeightsConst BoneWeights = VertexSkinWeights.Get(VertexID);
499       Перебор — for (const UE::AnimationCore::FBoneWeight BoneWeight : BoneWeights)
501         Записывает в MeshPrimitiveDescription.JointInfluences[GroupCounter][ExportedVertexID][InGroupInfluenceCounter] значение BoneWeight.GetBoneIndex()
502         Записывает в MeshPrimitiveDescription.JointWeights[GroupCounter][ExportedVertexID][InGroupInfluenceCounter] значение BoneWeight.GetRawWeight()
504         Операция — NumInfluences++
505         Записывает в GroupCounter значение (NumInfluences / ExportConfigs.SkeletonInfluenceCountPerGroup)
506         Записывает в InGroupInfluenceCounter значение NumInfluences % ExportConfigs.SkeletonInfluenceCountPerGroup
512 Возвращает true
```

<a id="sym-197705"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexBased::__anonfe4e35130202

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 282 · function

```
UE::MeshParser::FMeshDescriptionParser::ParseVertexBased::__anonfe4e35130202(TConstArrayView<FVertexID>& LocalVertexInstanceIdToVertexId, const FVertexID& VertexInstanceID, FVertexID& VertexID, int32& ExportedVertexID)
```

Лямбда AST · строки 282–296

```
281 Захват лямбды — [&OriginalToExportedVertexIdMap]
283 Если (LocalVertexInstanceIdToVertexId.Num() < VertexInstanceID)
285   Возвращает false
287 Записывает в VertexID значение LocalVertexInstanceIdToVertexId[VertexInstanceID]
288 Объявляет — int32* ExportedVertexIDPtr = OriginalToExportedVertexIdMap.Find(VertexID);
289 Если (!ExportedVertexIDPtr)
291   Возвращает false
293 Записывает в ExportedVertexID значение *ExportedVertexIDPtr
295 Возвращает true
```

<a id="sym-197706"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexBased::FVertexAttributesSetTracker::FVertexAttributesSetTracker

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 311 · function

```
UE::MeshParser::FMeshDescriptionParser::ParseVertexBased::FVertexAttributesSetTracker::FVertexAttributesSetTracker(int32 VertexCount,int32 UVCount,int32 TargetCount)
```

AST · строки 311–324

```
313 Вызывает VertexColors.SetNumZeroed(VertexCount)
314 Вызывает Normals.SetNumZeroed(VertexCount)
315 Вызывает Tangents.SetNumZeroed(VertexCount)
316 Цикл — for (size_t UVIndex = 0; UVIndex < UVCount; UVIndex++)
318   Вызывает UVs.AddDefaulted_GetRef().SetNumZeroed(VertexCount)
320 Цикл — for (size_t TargetCounter = 0; TargetCounter < TargetCount; TargetCounter++)
322   Вызывает TargetNormals.AddDefaulted_GetRef().SetNumZeroed(VertexCount)
```

<a id="sym-197707"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexInstanceBased

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 516 · function

```
void UE::MeshParser::FMeshDescriptionParser::ParseVertexInstanceBased(const TArrayView<const FTriangleID> & TriangleIDs,FMeshPrimitiveDescription & MeshPrimitiveDescription,const FExportConfigs & ExportConfigs)
```

AST · строки 516–704

```
521 Объявляет — using namespace Private;
523 Объявляет — const int32 TrianglesCount = TriangleIDs.Num();
524 Объявляет — const int32 MaxVertexInstanceCount = TrianglesCount * 3;
527 Объявляет — TSet<FVertexID> UniqueVertexInstanceIDs;
528 Вызывает UniqueVertexInstanceIDs.Reserve(MaxVertexInstanceCount)
529 Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
531   Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
532   Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
534     Вызывает UniqueVertexInstanceIDs.Add(VertexInstanceID)
537 Объявляет — const int32 VertexInstanceCount = UniqueVertexInstanceIDs.Num();
538 Объявляет — TMap<int32, int32> OriginalToExportedVertexIdMap;
539 Объявляет — auto GetOriginalAndExportedVertexIDs = [&OriginalToExportedVertexIdMap](const FVertexID& VertexInstanceID, int32& ExportedVertexID) { int32* ExportedVertexIDPtr = OriginalToExportedVertexIdMap.Find(VertexInstanceID); if (!ExportedVertexIDPtr) { return false; } ExportedVertexID = *ExportedVertexIDPtr; return true; };
551 Объявляет — const bool bCanExportVertexColors = MeshDetails.bHasVertexColors && ExportConfigs.bExportVertexColors;
554 Вызывает MeshPrimitiveDescription.PrepareContainers(VertexInstanceCount, VertexInstanceCount, MeshDetails.UVCount, bCanExportVertexColors, TargetNames.Num())
556 Объявляет — TArray<FVertexIdTracker> VertexIdTrackers;
557 Вызывает VertexIdTrackers.Reserve(TriangleIDs.Num() * 3)
560 Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
562   Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
563   Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
565     Объявляет — FVertexID OriginalVertexID = VertexInstanceIdToVertexId[VertexInstanceID];
566     Объявляет — int32* ExportedVertexIDPtr = OriginalToExportedVertexIdMap.Find(VertexInstanceID);
567     Объявляет — int32 ExportedVertexID = ExportedVertexIDPtr ? *ExportedVertexIDPtr : OriginalToExportedVertexIdMap.Num();
569     Вызывает VertexIdTrackers.Add(FVertexIdTracker(ExportedVertexID, OriginalVertexID, VertexInstanceID))
571     Вызывает MeshPrimitiveDescription.Indices.Add(ExportedVertexID)
574     Если (!ExportedVertexIDPtr)
576       Вызывает OriginalToExportedVertexIdMap.Add(VertexInstanceID, ExportedVertexID)
578       Записывает в MeshPrimitiveDescription.Positions[ExportedVertexID] значение VertexPositions[OriginalVertexID]
580       Записывает в MeshPrimitiveDescription.Normals[ExportedVertexID] значение VertexInstanceNormals[VertexInstanceID]
581       Записывает в MeshPrimitiveDescription.Tangents[ExportedVertexID] значение FVector4f(VertexInstanceTangents[VertexInstanceID], VertexInstanceBinormalSigns[VertexInstanceID])
583       Цикл — for (size_t UVIndex = 0; UVIndex < MeshDetails.UVCount; UVIndex++)
585         Записывает в MeshPrimitiveDescription.UVs[UVIndex][ExportedVertexID] значение VertexInstanceUVs.Get(VertexInstanceID, UVIndex)
592 Если (ExportConfigs.bExportMorphTargets)
595   Цикл — for (size_t TargetCounter = 0; TargetCounter < NumOfTargets; TargetCounter++)
597     Записывает в MeshPrimitiveDescription.Targets[TargetCounter].bHasPositions значение TargetVertexPositionDeltas[TargetCounter].IsValid()
598     Записывает в MeshPrimitiveDescription.Targets[TargetCounter].bHasNormals значение TargetVertexInstanceNormalDeltas[TargetCounter].IsValid()
600     Если (MeshPrimitiveDescription.Targets[TargetCounter].bHasPositions)
602       Если (MeshPrimitiveDescription.Targets[TargetCounter].bHasNormals)
605         Перебор — for (const FVertexIdTracker& VertexIdTracker : VertexIdTrackers)
607           Объявляет — int32 ExportedVertexID = VertexIdTracker.ExportedVertexId;
608           Объявляет — FVertexID OriginalVertexID = VertexIdTracker.VertexId;
609           Объявляет — FVertexInstanceID VertexInstanceID = VertexIdTracker.VertexInstanceId;
611           Записывает в MeshPrimitiveDescription.Targets[TargetCounter].Positions[ExportedVertexID] значение TargetVertexPositionDeltas[TargetCounter][OriginalVertexID]
612           Записывает в MeshPrimitiveDescription.Targets[TargetCounter].Normals[ExportedVertexID] значение TargetVertexInstanceNormalDeltas[TargetCounter][VertexInstanceID]
615       Иначе
618         Перебор — for (const FVertexIdTracker& VertexIdTracker : VertexIdTrackers)
620           Объявляет — int32 ExportedVertexID = VertexIdTracker.ExportedVertexId;
621           Объявляет — FVertexID OriginalVertexID = VertexIdTracker.VertexId;
622           Объявляет — FVertexInstanceID VertexInstanceID = VertexIdTracker.VertexInstanceId;
624           Записывает в MeshPrimitiveDescription.Targets[TargetCounter].Positions[ExportedVertexID] значение TargetVertexPositionDeltas[TargetCounter][OriginalVertexID]
628     Иначе
628       Если (MeshPrimitiveDescription.Targets[TargetCounter].bHasNormals)
631         Перебор — for (const FVertexIdTracker& VertexIdTracker : VertexIdTrackers)
633           Объявляет — int32 ExportedVertexID = VertexIdTracker.ExportedVertexId;
634           Объявляет — FVertexID OriginalVertexID = VertexIdTracker.VertexId;
635           Объявляет — FVertexInstanceID VertexInstanceID = VertexIdTracker.VertexInstanceId;
637           Записывает в MeshPrimitiveDescription.Targets[TargetCounter].Normals[ExportedVertexID] значение TargetVertexInstanceNormalDeltas[TargetCounter][VertexInstanceID]
644 Если (bCanExportVertexColors)
646   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
648     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
649     Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
651       Объявляет — int32 ExportedVertexID = INDEX_NONE;
652       Если (!GetOriginalAndExportedVertexIDs(VertexInstanceID, ExportedVertexID))
652         Завершает вызов без значения
654       Объявляет — const FVector4f& SourceVertexColor = VertexInstanceColors[VertexInstanceID];
656       Записывает в MeshPrimitiveDescription.VertexColors[ExportedVertexID] значение FLinearColor(SourceVertexColor).ToFColor(true)
661 Если (ExportConfigs.bExportVertexSkinWeights)
663   Объявляет — FSkeletalMeshConstAttributes SkeletalMeshAttributes(*MeshDescription);
664   Объявляет — FSkinWeightsVertexAttributesConstRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights();
666   Объявляет — int32 MaxBoneInfluences = 0;
667   Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
669     Объявляет — const FVertexBoneWeightsConst BoneWeights = VertexSkinWeights.Get(VertexID);
670     Если (MaxBoneInfluences < BoneWeights.Num())
672       Записывает в MaxBoneInfluences значение BoneWeights.Num()
675   Объявляет — const uint32 JointGroupCount = (MaxBoneInfluences + 3) / 4;
677   Вызывает MeshPrimitiveDescription.PrepareJointContainers(JointGroupCount, VertexInstanceCount)
679   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
681     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
682     Перебор — for (const FVertexInstanceID& VertexInstanceID : TriangleVertexInstanceIDs)
684       Объявляет — int32 ExportedVertexID = INDEX_NONE;
685       Если (!GetOriginalAndExportedVertexIDs(VertexInstanceID, ExportedVertexID))
685         Завершает вызов без значения
686       Объявляет — FVertexID OriginalVertexID = VertexInstanceIdToVertexId[VertexInstanceID];
688       Объявляет — int32 GroupCounter = 0;
689       Объявляет — int32 NumInfluences = 0;
690       Объявляет — int32 InGroupInfluenceCounter = 0;
691       Объявляет — const FVertexBoneWeightsConst BoneWeights = VertexSkinWeights.Get(OriginalVertexID);
692       Перебор — for (const UE::AnimationCore::FBoneWeight BoneWeight : BoneWeights)
694         Записывает в MeshPrimitiveDescription.JointInfluences[GroupCounter][ExportedVertexID][InGroupInfluenceCounter] значение BoneWeight.GetBoneIndex()
695         Записывает в MeshPrimitiveDescription.JointWeights[GroupCounter][ExportedVertexID][InGroupInfluenceCounter] значение BoneWeight.GetRawWeight()
697         Операция — NumInfluences++
698         Записывает в GroupCounter значение (NumInfluences / ExportConfigs.SkeletonInfluenceCountPerGroup)
699         Записывает в InGroupInfluenceCounter значение NumInfluences % ExportConfigs.SkeletonInfluenceCountPerGroup
```

<a id="sym-197708"></a>

## UE::MeshParser::FMeshDescriptionParser::ParseVertexInstanceBased::__anonfe4e35130302

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 540 · function

```
UE::MeshParser::FMeshDescriptionParser::ParseVertexInstanceBased::__anonfe4e35130302(const FVertexID& VertexInstanceID, int32& ExportedVertexID)
```

Лямбда AST · строки 540–549

```
539 Захват лямбды — [&OriginalToExportedVertexIdMap]
541 Объявляет — int32* ExportedVertexIDPtr = OriginalToExportedVertexIdMap.Find(VertexInstanceID);
542 Если (!ExportedVertexIDPtr)
544   Возвращает false
546 Записывает в ExportedVertexID значение *ExportedVertexIDPtr
548 Возвращает true
```

<a id="sym-197709"></a>

## UE::MeshParser::FMeshDescriptionParser::GetMaterialIndex

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 707 · function

```
int32 UE::MeshParser::FMeshDescriptionParser::GetMaterialIndex(const FPolygonGroupID & PolygonGroupID)
```

AST · строки 707–732

```
709 Объявляет — FName MaterialSlotName = PolygonGroupMaterialSlotNames[PolygonGroupID];
711 Объявляет — int32 MaterialIndex = INDEX_NONE;
713 Цикл — for (size_t MatIndex = 0; MatIndex < MaterialSlots.Num(); MatIndex++)
715   Если (MaterialSlots[MatIndex].ImportedMaterialSlotName == MaterialSlotName)
717     Записывает в MaterialIndex значение MatIndex
718     Выходит из ближайшего цикла или switch — break;
722 Если (MaterialIndex == INDEX_NONE)
724   Записывает в MaterialIndex значение PolygonGroupID.GetValue()
726 Если (!MaterialSlots.IsValidIndex(MaterialIndex))
728   Записывает в MaterialIndex значение 0
731 Возвращает MaterialIndex
```

<a id="sym-197710"></a>

## UE::MeshParser::Private::GetNumberOfValidPolygons

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 739 · function

```
int32 UE::MeshParser::Private::GetNumberOfValidPolygons(const T * Mesh,const int32 LODIndex)
```

Границы Ctags · строки 739–789

```
741 Если (!Mesh)
743   Возвращает 0
746 Объявляет — FMeshDescription* MeshDescription = nullptr;
747 Если (std::is_same_v<T, UStaticMesh>)
749   Записывает в MeshDescription значение Mesh->GetMeshDescription(LODIndex)
751 Иначе
751   Если (std::is_same_v<T, USkeletalMesh>)
753     Если (Mesh->GetNumSourceModels() <= LODIndex || !Mesh->IsSourceModelValid(LODIndex))
755       Возвращает 0
757     Объявляет — const FSkeletalMeshSourceModel& MeshSourceModel = Mesh->GetSourceModel(LODIndex);
758     Записывает в MeshDescription значение MeshSourceModel.GetMeshDescription()
760   Иначе
762     Вызывает ensure(false)
763     Возвращает 0
766 Если (!MeshDescription)
768   Возвращает 0
771 Объявляет — int PolygonCounter = 0;
774 Перебор — for (const FPolygonGroupID& PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
777   Объявляет — const TArrayView<const FTriangleID>& TriangleIDs = MeshDescription->GetPolygonGroupTriangles(PolygonGroupID);
779   Если (TriangleIDs.Num() == 0)
782     Переходит к следующей итерации — continue;
785   Операция — PolygonCounter++
788 Возвращает PolygonCounter
```

<a id="sym-197711"></a>

## UE::MeshParser::Private::GetNumberOfValidPolygons

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 791 · prototype

```
int32 UE::MeshParser::Private::GetNumberOfValidPolygons(const UStaticMesh *,const int32 LODIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-197712"></a>

## UE::MeshParser::Private::GetNumberOfValidPolygons

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Utilities/MeshParsingUtilities.cpp, строка 792 · prototype

```
int32 UE::MeshParser::Private::GetNumberOfValidPolygons(const USkeletalMesh *,const int32 LODIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-197713"></a>

## FGLTFAnalyticsBuilder::FGLTFAnalyticsBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 27 · prototype

```
UE_API FGLTFAnalyticsBuilder::FGLTFAnalyticsBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

[Разбор связанной реализации](symbols-0197.md#sym-196670)

<a id="sym-197714"></a>

## FGLTFAnalyticsBuilder::GenerateAnalytics

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 29 · prototype

```
UE_API TArray<FAnalyticsEventAttribute> FGLTFAnalyticsBuilder::GenerateAnalytics() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196671)

<a id="sym-197715"></a>

## FGLTFAnalyticsBuilder::RecordActor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 33 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordActor(const AActor * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196673)

<a id="sym-197716"></a>

## FGLTFAnalyticsBuilder::RecordStaticMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 34 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordStaticMesh(const UStaticMesh * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196674)

<a id="sym-197717"></a>

## FGLTFAnalyticsBuilder::RecordSkeletalMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 35 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordSkeletalMesh(const USkeletalMesh * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196675)

<a id="sym-197718"></a>

## FGLTFAnalyticsBuilder::RecordSplineStaticMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 36 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordSplineStaticMesh(const UStaticMesh * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196676)

<a id="sym-197719"></a>

## FGLTFAnalyticsBuilder::RecordLandscapeComponent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 37 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordLandscapeComponent(const ULandscapeComponent * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196677)

<a id="sym-197720"></a>

## FGLTFAnalyticsBuilder::RecordLevelSequence

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 38 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordLevelSequence(const ULevelSequence * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196678)

<a id="sym-197721"></a>

## FGLTFAnalyticsBuilder::RecordAnimSequence

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 39 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordAnimSequence(const UAnimSequence * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196679)

<a id="sym-197722"></a>

## FGLTFAnalyticsBuilder::RecordMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 40 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordMaterial(const UMaterialInterface * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196680)

<a id="sym-197723"></a>

## FGLTFAnalyticsBuilder::RecordTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 41 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordTexture(const UTexture * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196681)

<a id="sym-197724"></a>

## FGLTFAnalyticsBuilder::RecordCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 42 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordCamera(const UCameraComponent * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196682)

<a id="sym-197725"></a>

## FGLTFAnalyticsBuilder::RecordLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFAnalyticsBuilder.h, строка 43 · prototype

```
UE_API void FGLTFAnalyticsBuilder::RecordLight(const ULightComponent * Object)
```

[Разбор связанной реализации](symbols-0197.md#sym-196683)

<a id="sym-197726"></a>

## FGLTFBufferBuilder::FGLTFBufferBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBufferBuilder.h, строка 13 · prototype

```
UE_API FGLTFBufferBuilder::FGLTFBufferBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196684)

<a id="sym-197727"></a>

## FGLTFBufferBuilder::~FGLTFBufferBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBufferBuilder.h, строка 14 · prototype

```
UE_API FGLTFBufferBuilder::~FGLTFBufferBuilder()
```

[Разбор связанной реализации](symbols-0197.md#sym-196685)

<a id="sym-197728"></a>

## FGLTFBufferBuilder::GetBufferData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBufferBuilder.h, строка 16 · prototype

```
UE_API const FGLTFMemoryArchive * FGLTFBufferBuilder::GetBufferData() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196687)

<a id="sym-197729"></a>

## FGLTFBufferBuilder::AddBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBufferBuilder.h, строка 20 · prototype

```
UE_API FGLTFJsonBufferView * FGLTFBufferBuilder::AddBufferView(const void * RawData,uint64 ByteLength,EGLTFJsonBufferTarget BufferTarget=EGLTFJsonBufferTarget::None,uint8 DataAlignment=4)
```

[Разбор связанной реализации](symbols-0197.md#sym-196688)

<a id="sym-197730"></a>

## FGLTFBufferBuilder::AddBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBufferBuilder.h, строка 23 · function

```
FGLTFJsonBufferView * FGLTFBufferBuilder::AddBufferView(const TArray<ElementType> & Array,EGLTFJsonBufferTarget BufferTarget=EGLTFJsonBufferTarget::None,uint8 DataAlignment=4)
```

AST · строки 23–26

```
25 Возвращает AddBufferView(Array.GetData(), Array.Num() * sizeof(ElementType), BufferTarget, DataAlignment)
```

<a id="sym-197731"></a>

## FGLTFBufferBuilder::InitializeBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBufferBuilder.h, строка 30 · prototype

```
UE_API void FGLTFBufferBuilder::InitializeBuffer()
```

[Разбор связанной реализации](symbols-0197.md#sym-196686)

<a id="sym-197732"></a>

## FGLTFBuilder::FGLTFBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 27 · prototype

```
UE_API FGLTFBuilder::FGLTFBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196689)

<a id="sym-197733"></a>

## FGLTFBuilder::ResolveProxy

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 29 · prototype

```
UE_API const UMaterialInterface * FGLTFBuilder::ResolveProxy(const UMaterialInterface * Material) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196690)

<a id="sym-197734"></a>

## FGLTFBuilder::ResolveProxies

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 30 · prototype

```
UE_API void FGLTFBuilder::ResolveProxies(TArray<const UMaterialInterface * > & Materials) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196691)

<a id="sym-197735"></a>

## FGLTFBuilder::GetBakeSizeForMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 32 · prototype

```
UE_API FGLTFMaterialBakeSize FGLTFBuilder::GetBakeSizeForMaterialProperty(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196692)

<a id="sym-197736"></a>

## FGLTFBuilder::GetBakeFilterForMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 33 · prototype

```
UE_API TextureFilter FGLTFBuilder::GetBakeFilterForMaterialProperty(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196693)

<a id="sym-197737"></a>

## FGLTFBuilder::GetBakeTilingForMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 34 · prototype

```
UE_API TextureAddress FGLTFBuilder::GetBakeTilingForMaterialProperty(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196694)

<a id="sym-197738"></a>

## FGLTFBuilder::SanitizeLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 36 · prototype

```
UE_API int32 FGLTFBuilder::SanitizeLOD(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196695)

<a id="sym-197739"></a>

## FGLTFBuilder::SanitizeLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 37 · prototype

```
UE_API int32 FGLTFBuilder::SanitizeLOD(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196696)

<a id="sym-197740"></a>

## FGLTFBuilder::SanitizeLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 38 · prototype

```
UE_API int32 FGLTFBuilder::SanitizeLOD(const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196697)

<a id="sym-197741"></a>

## FGLTFBuilder::SanitizeExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFBuilder.h, строка 44 · prototype

```
const UGLTFExportOptions * FGLTFBuilder::SanitizeExportOptions(const UGLTFExportOptions * Options)
```

[Разбор связанной реализации](symbols-0197.md#sym-196698)

<a id="sym-197742"></a>

## FGLTFContainerBuilder::FGLTFContainerBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 13 · prototype

```
UE_API FGLTFContainerBuilder::FGLTFContainerBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr,const TSet<AActor * > & SelectedActors={})
```

[Разбор связанной реализации](symbols-0197.md#sym-196699)

<a id="sym-197743"></a>

## FGLTFContainerBuilder::WriteInternalArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 15 · prototype

```
UE_API bool FGLTFContainerBuilder::WriteInternalArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0197.md#sym-196700)

<a id="sym-197744"></a>

## FGLTFContainerBuilder::WriteAllFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 17 · prototype

```
UE_API bool FGLTFContainerBuilder::WriteAllFiles(const FString & DirPath,uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-0197.md#sym-196701)

<a id="sym-197745"></a>

## FGLTFContainerBuilder::WriteAllFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 18 · prototype

```
UE_API bool FGLTFContainerBuilder::WriteAllFiles(const FString & DirPath,TArray<FString> & OutFilePaths,uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-0197.md#sym-196702)

<a id="sym-197746"></a>

## FGLTFContainerBuilder::GetAllFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 20 · prototype

```
UE_API void FGLTFContainerBuilder::GetAllFiles(TArray<FString> & OutFilePaths,const FString & DirPath=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196703)

<a id="sym-197747"></a>

## FGLTFContainerBuilder::WriteGlbArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 24 · prototype

```
UE_API bool FGLTFContainerBuilder::WriteGlbArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0197.md#sym-196704)

<a id="sym-197748"></a>

## FGLTFContainerBuilder::WriteGlb

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 28 · prototype

```
bool FGLTFContainerBuilder::WriteGlb(FArchive & Archive,const TArray64<uint8> & JsonData,const TArray64<uint8> * BinaryData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196705)

<a id="sym-197749"></a>

## FGLTFContainerBuilder::WriteHeader

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 30 · prototype

```
void FGLTFContainerBuilder::WriteHeader(FArchive & Archive,uint32 FileSize)
```

[Разбор связанной реализации](symbols-0197.md#sym-196706)

<a id="sym-197750"></a>

## FGLTFContainerBuilder::WriteChunk

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 31 · prototype

```
void FGLTFContainerBuilder::WriteChunk(FArchive & Archive,uint32 ChunkType,const TArray64<uint8> & ChunkData,uint8 PaddingValue)
```

[Разбор связанной реализации](symbols-0197.md#sym-196707)

<a id="sym-197751"></a>

## FGLTFContainerBuilder::WriteInt

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 33 · prototype

```
void FGLTFContainerBuilder::WriteInt(FArchive & Archive,uint32 Value)
```

[Разбор связанной реализации](symbols-0197.md#sym-196708)

<a id="sym-197752"></a>

## FGLTFContainerBuilder::WriteData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 34 · prototype

```
void FGLTFContainerBuilder::WriteData(FArchive & Archive,const TArray64<uint8> & Data)
```

[Разбор связанной реализации](symbols-0197.md#sym-196709)

<a id="sym-197753"></a>

## FGLTFContainerBuilder::WriteFill

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 35 · prototype

```
void FGLTFContainerBuilder::WriteFill(FArchive & Archive,uint32 Size,uint8 Value)
```

[Разбор связанной реализации](symbols-0197.md#sym-196710)

<a id="sym-197754"></a>

## FGLTFContainerBuilder::GetChunkPaddingLength

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFContainerBuilder.h, строка 37 · prototype

```
uint32 FGLTFContainerBuilder::GetChunkPaddingLength(uint64 Size)
```

[Разбор связанной реализации](symbols-0197.md#sym-196711)

<a id="sym-197755"></a>

## FGLTFConvertBuilder::FGLTFConvertBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 34 · prototype

```
UE_API FGLTFConvertBuilder::FGLTFConvertBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr,const TSet<AActor * > & SelectedActors={})
```

[Разбор связанной реализации](symbols-0197.md#sym-196712)

<a id="sym-197756"></a>

## FGLTFConvertBuilder::IsSelectedActor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 36 · prototype

```
UE_API bool FGLTFConvertBuilder::IsSelectedActor(const AActor * Object) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196713)

<a id="sym-197757"></a>

## FGLTFConvertBuilder::IsRootActor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 37 · prototype

```
UE_API bool FGLTFConvertBuilder::IsRootActor(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196714)

<a id="sym-197758"></a>

## FGLTFConvertBuilder::AddUniquePositionAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 39 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniquePositionAccessor(const FGLTFMeshSection * MeshSection,const FPositionVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196715)

<a id="sym-197759"></a>

## FGLTFConvertBuilder::AddUniquePositionDeltaAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 40 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniquePositionDeltaAccessor(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetPositionDeltas)
```

[Разбор связанной реализации](symbols-0197.md#sym-196716)

<a id="sym-197760"></a>

## FGLTFConvertBuilder::AddUniquePositionAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 41 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniquePositionAccessor(const FGLTFPositionArray & VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196717)

<a id="sym-197761"></a>

## FGLTFConvertBuilder::AddUniqueColorAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 42 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueColorAccessor(const FGLTFMeshSection * MeshSection,const FColorVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196718)

<a id="sym-197762"></a>

## FGLTFConvertBuilder::AddUniqueColorAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 43 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueColorAccessor(const FGLTFColorArray & VertexColorBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196719)

<a id="sym-197763"></a>

## FGLTFConvertBuilder::AddUniqueNormalAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 44 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueNormalAccessor(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196720)

<a id="sym-197764"></a>

## FGLTFConvertBuilder::AddUniqueNormalDeltaAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 45 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueNormalDeltaAccessor(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetNormalDeltas,const bool & bHighPrecision)
```

[Разбор связанной реализации](symbols-0197.md#sym-196721)

<a id="sym-197765"></a>

## FGLTFConvertBuilder::AddUniqueNormalAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 46 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueNormalAccessor(const FGLTFNormalArray & Normals,const bool & bNormalize=true)
```

[Разбор связанной реализации](symbols-0197.md#sym-196722)

<a id="sym-197766"></a>

## FGLTFConvertBuilder::AddUniqueTangentAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 47 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueTangentAccessor(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196723)

<a id="sym-197767"></a>

## FGLTFConvertBuilder::AddUniqueTangentAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 48 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueTangentAccessor(const FGLTFTangentArray & Tangents)
```

[Разбор связанной реализации](symbols-0197.md#sym-196724)

<a id="sym-197768"></a>

## FGLTFConvertBuilder::AddUniqueUVAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 49 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueUVAccessor(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer,int32 UVIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196725)

<a id="sym-197769"></a>

## FGLTFConvertBuilder::AddUniqueUVAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 50 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueUVAccessor(const FGLTFUVArray & UVs)
```

[Разбор связанной реализации](symbols-0197.md#sym-196726)

<a id="sym-197770"></a>

## FGLTFConvertBuilder::AddUniqueJointAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 51 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueJointAccessor(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,int32 InfluenceOffset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196727)

<a id="sym-197771"></a>

## FGLTFConvertBuilder::AddUniqueWeightAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 52 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueWeightAccessor(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,int32 InfluenceOffset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196728)

<a id="sym-197772"></a>

## FGLTFConvertBuilder::AddUniqueJointAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 53 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueJointAccessor(const FGLTFJointInfluenceArray & BoneIndices)
```

[Разбор связанной реализации](symbols-0197.md#sym-196729)

<a id="sym-197773"></a>

## FGLTFConvertBuilder::AddUniqueWeightAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 54 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueWeightAccessor(const FGLTFJointWeightArray & Weights)
```

[Разбор связанной реализации](symbols-0197.md#sym-196730)

<a id="sym-197774"></a>

## FGLTFConvertBuilder::AddUniqueIndexAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 55 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueIndexAccessor(const FGLTFMeshSection * MeshSection)
```

[Разбор связанной реализации](symbols-0197.md#sym-196731)

<a id="sym-197775"></a>

## FGLTFConvertBuilder::AddUniqueIndexAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 56 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueIndexAccessor(const FGLTFIndexArray & IndexBuffer,const FString & MeshName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196732)

<a id="sym-197776"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 58 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const UStaticMesh * StaticMesh,const FGLTFMaterialArray & Materials={},int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196733)

<a id="sym-197777"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 59 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const USkeletalMesh * SkeletalMesh,const FGLTFMaterialArray & Materials={},int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196734)

<a id="sym-197778"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 60 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const UMeshComponent * MeshComponent,const FGLTFMaterialArray & Materials={},int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196735)

<a id="sym-197779"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 61 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const UStaticMeshComponent * StaticMeshComponent,const FGLTFMaterialArray & Materials={},int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196736)

<a id="sym-197780"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 62 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const USkeletalMeshComponent * SkeletalMeshComponent,const FGLTFMaterialArray & Materials={},int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196737)

<a id="sym-197781"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 63 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const USplineMeshComponent * SplineMeshComponent,const FGLTFMaterialArray & Materials={},int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196739)

<a id="sym-197782"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 64 · prototype

```
UE_API FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const ULandscapeComponent * LandscapeComponent,const UMaterialInterface * LandscapeMaterial=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196738)

<a id="sym-197783"></a>

## FGLTFConvertBuilder::AddUniqueMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 66 · prototype

```
UE_API const FGLTFMeshData * FGLTFConvertBuilder::AddUniqueMeshData(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent=nullptr,int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196740)

<a id="sym-197784"></a>

## FGLTFConvertBuilder::AddUniqueMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 67 · prototype

```
UE_API const FGLTFMeshData * FGLTFConvertBuilder::AddUniqueMeshData(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent=nullptr,int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196741)

<a id="sym-197785"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 69 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const UStaticMesh * StaticMesh,int32 LODIndex=INDEX_NONE,int32 MaterialIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196742)

<a id="sym-197786"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 70 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const USkeletalMesh * SkeletalMesh,int32 LODIndex=INDEX_NONE,int32 MaterialIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196743)

<a id="sym-197787"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 71 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const UMeshComponent * MeshComponent,int32 LODIndex=INDEX_NONE,int32 MaterialIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196744)

<a id="sym-197788"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 72 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex=INDEX_NONE,int32 MaterialIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196745)

<a id="sym-197789"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 73 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex=INDEX_NONE,int32 MaterialIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0197.md#sym-196746)

<a id="sym-197790"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 74 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const FGLTFMeshData * MeshData=nullptr,const FGLTFIndexArray & SectionIndices={})
```

[Разбор связанной реализации](symbols-0197.md#sym-196747)

<a id="sym-197791"></a>

## FGLTFConvertBuilder::AddUniqueSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 76 · prototype

```
UE_API FGLTFJsonSampler * FGLTFConvertBuilder::AddUniqueSampler(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0197.md#sym-196748)

<a id="sym-197792"></a>

## FGLTFConvertBuilder::AddUniqueSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 77 · prototype

```
UE_API FGLTFJsonSampler * FGLTFConvertBuilder::AddUniqueSampler(TextureAddress Address,TextureFilter Filter,TextureGroup LODGroup=TEXTUREGROUP_MAX)
```

[Разбор связанной реализации](symbols-0197.md#sym-196749)

<a id="sym-197793"></a>

## FGLTFConvertBuilder::AddUniqueSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 78 · prototype

```
UE_API FGLTFJsonSampler * FGLTFConvertBuilder::AddUniqueSampler(TextureAddress AddressX,TextureAddress AddressY,TextureFilter Filter,TextureGroup LODGroup=TEXTUREGROUP_MAX)
```

[Разбор связанной реализации](symbols-0197.md#sym-196750)

<a id="sym-197794"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 80 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0197.md#sym-196751)

<a id="sym-197795"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 81 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0197.md#sym-196752)

<a id="sym-197796"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 82 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTextureRenderTarget2D * Texture)
```

[Разбор связанной реализации](symbols-0197.md#sym-196753)

<a id="sym-197797"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 83 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture * Texture,bool bToSRGB,TextureAddress TextureAddressX=TextureAddress::TA_MAX,TextureAddress TextureAddressY=TextureAddress::TA_MAX)
```

[Разбор связанной реализации](symbols-0197.md#sym-196754)

<a id="sym-197798"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 84 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture2D * Texture,bool bToSRGB,TextureAddress TextureAddressX,TextureAddress TextureAddressY)
```

[Разбор связанной реализации](symbols-0197.md#sym-196755)

<a id="sym-197799"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 85 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTextureRenderTarget2D * Texture,bool bToSRGB)
```

[Разбор связанной реализации](symbols-0197.md#sym-196756)

<a id="sym-197800"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 86 · prototype

```
UE_API FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const ULightMapTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0197.md#sym-196757)

<a id="sym-197801"></a>

## FGLTFConvertBuilder::AddUniqueImage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 88 · prototype

```
UE_API FGLTFJsonImage * FGLTFConvertBuilder::AddUniqueImage(TGLTFSharedArray<FColor> & Pixels,FIntPoint Size,bool bIgnoreAlpha,const FString & Name)
```

[Разбор связанной реализации](symbols-0197.md#sym-196758)

<a id="sym-197802"></a>

## FGLTFConvertBuilder::AddUniqueSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 90 · prototype

```
UE_API FGLTFJsonSkin * FGLTFConvertBuilder::AddUniqueSkin(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196759)

<a id="sym-197803"></a>

## FGLTFConvertBuilder::AddUniqueSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 91 · prototype

```
UE_API FGLTFJsonSkin * FGLTFConvertBuilder::AddUniqueSkin(FGLTFJsonNode * RootNode,const USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196760)

<a id="sym-197804"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 92 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0197.md#sym-196761)

<a id="sym-197805"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 93 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(FGLTFJsonNode * RootNode,const USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196762)

<a id="sym-197806"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 94 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(const ULevel * Level,const ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0197.md#sym-196763)

<a id="sym-197807"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 95 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(const ALevelSequenceActor * LevelSequenceActor)
```

[Разбор связанной реализации](symbols-0197.md#sym-196764)

<a id="sym-197808"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 97 · prototype

```
UE_API FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0197.md#sym-196765)

<a id="sym-197809"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 98 · prototype

```
UE_API FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(const USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196766)

<a id="sym-197810"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 99 · prototype

```
UE_API FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(const USceneComponent * SceneComponent,FName SocketName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196767)

<a id="sym-197811"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 100 · prototype

```
UE_API FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(FGLTFJsonNode * RootNode,const UStaticMesh * StaticMesh,FName SocketName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196768)

<a id="sym-197812"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 101 · prototype

```
UE_API FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,FName SocketName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196769)

<a id="sym-197813"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 102 · prototype

```
UE_API FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196770)

<a id="sym-197814"></a>

## FGLTFConvertBuilder::AddUniqueScene

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 103 · prototype

```
UE_API FGLTFJsonScene * FGLTFConvertBuilder::AddUniqueScene(const UWorld * World)
```

[Разбор связанной реализации](symbols-0197.md#sym-196771)

<a id="sym-197815"></a>

## FGLTFConvertBuilder::AddUniqueCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 105 · prototype

```
UE_API FGLTFJsonCamera * FGLTFConvertBuilder::AddUniqueCamera(const UCameraComponent * CameraComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196772)

<a id="sym-197816"></a>

## FGLTFConvertBuilder::AddUniqueLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 106 · prototype

```
UE_API FGLTFJsonLight * FGLTFConvertBuilder::AddUniqueLight(const ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196773)

<a id="sym-197817"></a>

## FGLTFConvertBuilder::AddUniqueLightIES

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 107 · prototype

```
UE_API FGLTFJsonLightIES * FGLTFConvertBuilder::AddUniqueLightIES(const ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196774)

<a id="sym-197818"></a>

## FGLTFConvertBuilder::AddUniqueLightIESInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 108 · prototype

```
UE_API FGLTFJsonLightIESInstance * FGLTFConvertBuilder::AddUniqueLightIESInstance(const ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196775)

<a id="sym-197819"></a>

## FGLTFConvertBuilder::AddUniqueMaterialVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 109 · prototype

```
UE_API FGLTFJsonMaterialVariant * FGLTFConvertBuilder::AddUniqueMaterialVariant(const UVariant * Variant)
```

[Разбор связанной реализации](symbols-0197.md#sym-196776)

<a id="sym-197820"></a>

## FGLTFConvertBuilder::AddUniqueLightMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 110 · prototype

```
UE_API FGLTFJsonLightMap * FGLTFConvertBuilder::AddUniqueLightMap(const UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196777)

<a id="sym-197821"></a>

## FGLTFConvertBuilder::RegisterObjectVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 112 · prototype

```
UE_API void FGLTFConvertBuilder::RegisterObjectVariant(const UObject * Object,const UPropertyValue * Property)
```

[Разбор связанной реализации](symbols-0197.md#sym-196778)

<a id="sym-197822"></a>

## FGLTFConvertBuilder::GetObjectVariants

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFConvertBuilder.h, строка 113 · prototype

```
UE_API const TArray<const UPropertyValue * > * FGLTFConvertBuilder::GetObjectVariants(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196779)

<a id="sym-197823"></a>

## FGLTFFileBuilder::FGLTFFileBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 14 · prototype

```
UE_API FGLTFFileBuilder::FGLTFFileBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196780)

<a id="sym-197824"></a>

## FGLTFFileBuilder::AddExternalFile

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 16 · prototype

```
UE_API FString FGLTFFileBuilder::AddExternalFile(const FString & DesiredURI,const TSharedPtr<FGLTFMemoryArchive> & Archive)
```

[Разбор связанной реализации](symbols-0197.md#sym-196781)

<a id="sym-197825"></a>

## FGLTFFileBuilder::GetExternalFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 18 · prototype

```
UE_API void FGLTFFileBuilder::GetExternalFiles(TArray<FString> & OutFilePaths,const FString & DirPath=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196782)

<a id="sym-197826"></a>

## FGLTFFileBuilder::GetExternalArchives

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 20 · prototype

```
UE_API const TMap<FString,TSharedPtr<FGLTFMemoryArchive>> & FGLTFFileBuilder::GetExternalArchives() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196783)

<a id="sym-197827"></a>

## FGLTFFileBuilder::WriteExternalFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 22 · prototype

```
UE_API bool FGLTFFileBuilder::WriteExternalFiles(const FString & DirPath,uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-0197.md#sym-196784)

<a id="sym-197828"></a>

## FGLTFFileBuilder::GetUniqueFileName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 28 · prototype

```
FString FGLTFFileBuilder::GetUniqueFileName(const FString & InFileName) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196785)

<a id="sym-197829"></a>

## FGLTFFileBuilder::SanitizeFileName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 30 · prototype

```
FString FGLTFFileBuilder::SanitizeFileName(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196786)

<a id="sym-197830"></a>

## FGLTFFileBuilder::EncodeURI

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 32 · prototype

```
FString FGLTFFileBuilder::EncodeURI(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196787)

<a id="sym-197831"></a>

## FGLTFFileBuilder::SaveToFile

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFFileBuilder.h, строка 36 · prototype

```
UE_API bool FGLTFFileBuilder::SaveToFile(const FString & FilePath,const TArray64<uint8> & FileData,uint32 WriteFlags)
```

[Разбор связанной реализации](symbols-0197.md#sym-196788)

<a id="sym-197832"></a>

## FGLTFJsonBuilder::FGLTFJsonBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 16 · prototype

```
UE_API FGLTFJsonBuilder::FGLTFJsonBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196789)

<a id="sym-197833"></a>

## FGLTFJsonBuilder::AddExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 18 · prototype

```
UE_API void FGLTFJsonBuilder::AddExtension(EGLTFJsonExtension Extension,bool bIsRequired=false)
```

[Разбор связанной реализации](symbols-0197.md#sym-196791)

<a id="sym-197834"></a>

## FGLTFJsonBuilder::AddAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 20 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFJsonBuilder::AddAccessor()
```

[Разбор связанной реализации](symbols-0197.md#sym-196792)

<a id="sym-197835"></a>

## FGLTFJsonBuilder::AddAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 21 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFJsonBuilder::AddAnimation()
```

[Разбор связанной реализации](symbols-0197.md#sym-196793)

<a id="sym-197836"></a>

## FGLTFJsonBuilder::AddBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 22 · prototype

```
UE_API FGLTFJsonBuffer * FGLTFJsonBuilder::AddBuffer()
```

[Разбор связанной реализации](symbols-0197.md#sym-196794)

<a id="sym-197837"></a>

## FGLTFJsonBuilder::AddBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 23 · prototype

```
UE_API FGLTFJsonBufferView * FGLTFJsonBuilder::AddBufferView()
```

[Разбор связанной реализации](symbols-0197.md#sym-196795)

<a id="sym-197838"></a>

## FGLTFJsonBuilder::AddCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 24 · prototype

```
UE_API FGLTFJsonCamera * FGLTFJsonBuilder::AddCamera()
```

[Разбор связанной реализации](symbols-0197.md#sym-196796)

<a id="sym-197839"></a>

## FGLTFJsonBuilder::AddImage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 25 · prototype

```
UE_API FGLTFJsonImage * FGLTFJsonBuilder::AddImage()
```

[Разбор связанной реализации](symbols-0197.md#sym-196797)

<a id="sym-197840"></a>

## FGLTFJsonBuilder::AddMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 26 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFJsonBuilder::AddMaterial()
```

[Разбор связанной реализации](symbols-0197.md#sym-196798)

<a id="sym-197841"></a>

## FGLTFJsonBuilder::AddMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 27 · prototype

```
UE_API FGLTFJsonMesh * FGLTFJsonBuilder::AddMesh()
```

[Разбор связанной реализации](symbols-0197.md#sym-196799)

<a id="sym-197842"></a>

## FGLTFJsonBuilder::AddNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 28 · prototype

```
UE_API FGLTFJsonNode * FGLTFJsonBuilder::AddNode()
```

[Разбор связанной реализации](symbols-0197.md#sym-196800)

<a id="sym-197843"></a>

## FGLTFJsonBuilder::AddSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 29 · prototype

```
UE_API FGLTFJsonSampler * FGLTFJsonBuilder::AddSampler()
```

[Разбор связанной реализации](symbols-0197.md#sym-196801)

<a id="sym-197844"></a>

## FGLTFJsonBuilder::AddScene

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 30 · prototype

```
UE_API FGLTFJsonScene * FGLTFJsonBuilder::AddScene()
```

[Разбор связанной реализации](symbols-0197.md#sym-196802)

<a id="sym-197845"></a>

## FGLTFJsonBuilder::AddSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 31 · prototype

```
UE_API FGLTFJsonSkin * FGLTFJsonBuilder::AddSkin()
```

[Разбор связанной реализации](symbols-0197.md#sym-196803)

<a id="sym-197846"></a>

## FGLTFJsonBuilder::AddTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 32 · prototype

```
UE_API FGLTFJsonTexture * FGLTFJsonBuilder::AddTexture()
```

[Разбор связанной реализации](symbols-0197.md#sym-196804)

<a id="sym-197847"></a>

## FGLTFJsonBuilder::AddLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 33 · prototype

```
UE_API FGLTFJsonLight * FGLTFJsonBuilder::AddLight()
```

[Разбор связанной реализации](symbols-0197.md#sym-196805)

<a id="sym-197848"></a>

## FGLTFJsonBuilder::AddLightMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 34 · prototype

```
UE_API FGLTFJsonLightMap * FGLTFJsonBuilder::AddLightMap()
```

[Разбор связанной реализации](symbols-0197.md#sym-196806)

<a id="sym-197849"></a>

## FGLTFJsonBuilder::AddLightIES

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 35 · prototype

```
UE_API FGLTFJsonLightIES * FGLTFJsonBuilder::AddLightIES()
```

[Разбор связанной реализации](symbols-0197.md#sym-196807)

<a id="sym-197850"></a>

## FGLTFJsonBuilder::AddLightIESInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 36 · prototype

```
UE_API FGLTFJsonLightIESInstance * FGLTFJsonBuilder::AddLightIESInstance()
```

[Разбор связанной реализации](symbols-0197.md#sym-196808)

<a id="sym-197851"></a>

## FGLTFJsonBuilder::AddMaterialVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 37 · prototype

```
UE_API FGLTFJsonMaterialVariant * FGLTFJsonBuilder::AddMaterialVariant()
```

[Разбор связанной реализации](symbols-0197.md#sym-196809)

<a id="sym-197852"></a>

## FGLTFJsonBuilder::GetRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 39 · prototype

```
UE_API const FGLTFJsonRoot & FGLTFJsonBuilder::GetRoot() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196810)

<a id="sym-197853"></a>

## FGLTFJsonBuilder::WriteJsonArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 43 · prototype

```
UE_API bool FGLTFJsonBuilder::WriteJsonArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0197.md#sym-196790)

<a id="sym-197854"></a>

## FGLTFJsonBuilder::GetGeneratorString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 47 · prototype

```
FString FGLTFJsonBuilder::GetGeneratorString()
```

[Разбор связанной реализации](symbols-0197.md#sym-196811)

<a id="sym-197855"></a>

## FGLTFJsonBuilder::GetCopyrightString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 48 · prototype

```
FString FGLTFJsonBuilder::GetCopyrightString()
```

[Разбор связанной реализации](symbols-0197.md#sym-196812)

<a id="sym-197856"></a>

## FGLTFJsonBuilder::ValidateAndFixGLTFJson

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFJsonBuilder.h, строка 52 · prototype

```
void FGLTFJsonBuilder::ValidateAndFixGLTFJson()
```

[Разбор связанной реализации](symbols-0197.md#sym-196813)

<a id="sym-197857"></a>

## FGLTFLogBuilder::FGLTFLogBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 17 · prototype

```
UE_API FGLTFLogBuilder::FGLTFLogBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196815)

<a id="sym-197858"></a>

## FGLTFLogBuilder::LogSuggestion

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 19 · prototype

```
UE_API void FGLTFLogBuilder::LogSuggestion(const FString & Message)
```

[Разбор связанной реализации](symbols-0197.md#sym-196816)

<a id="sym-197859"></a>

## FGLTFLogBuilder::LogWarning

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 21 · prototype

```
UE_API void FGLTFLogBuilder::LogWarning(const FString & Message)
```

[Разбор связанной реализации](symbols-0197.md#sym-196817)

<a id="sym-197860"></a>

## FGLTFLogBuilder::LogError

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 23 · prototype

```
UE_API void FGLTFLogBuilder::LogError(const FString & Message)
```

[Разбор связанной реализации](symbols-0197.md#sym-196818)

<a id="sym-197861"></a>

## FGLTFLogBuilder::GetLoggedSuggestions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 25 · prototype

```
UE_API const TArray<FString> & FGLTFLogBuilder::GetLoggedSuggestions() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196819)

<a id="sym-197862"></a>

## FGLTFLogBuilder::GetLoggedWarnings

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 27 · prototype

```
UE_API const TArray<FString> & FGLTFLogBuilder::GetLoggedWarnings() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196820)

<a id="sym-197863"></a>

## FGLTFLogBuilder::GetLoggedErrors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 29 · prototype

```
UE_API const TArray<FString> & FGLTFLogBuilder::GetLoggedErrors() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196821)

<a id="sym-197864"></a>

## FGLTFLogBuilder::HasLoggedMessages

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 31 · prototype

```
UE_API bool FGLTFLogBuilder::HasLoggedMessages() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196822)

<a id="sym-197865"></a>

## FGLTFLogBuilder::OpenLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 33 · prototype

```
UE_API void FGLTFLogBuilder::OpenLog() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196823)

<a id="sym-197866"></a>

## FGLTFLogBuilder::ClearLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 35 · prototype

```
UE_API void FGLTFLogBuilder::ClearLog()
```

[Разбор связанной реализации](symbols-0197.md#sym-196824)

<a id="sym-197867"></a>

## FGLTFLogBuilder::PrintToLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFLogBuilder.h, строка 46 · prototype

```
void FGLTFLogBuilder::PrintToLog(ELogLevel Level,const FString & Message) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196825)

<a id="sym-197868"></a>

## FGLTFMemoryArchive::FGLTFMemoryArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFMemoryArchive.h, строка 12 · function

```
FGLTFMemoryArchive::FGLTFMemoryArchive()
```

Передаёт управление FMemoryArchive::SetIsSaving с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FMemoryArchive::SetIsSaving(true)
```

<a id="sym-197869"></a>

## FGLTFMemoryArchive::Serialize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFMemoryArchive.h, строка 17 · function

```
void FGLTFMemoryArchive::Serialize(void * Data,int64 Length)
```

AST · строки 17–26

```
19 Вызывает check(Length >= 0)
21 Объявляет — const int64 NumBytesToAdd = Offset + Length - Num();
22 Вызывает AddUninitialized(NumBytesToAdd)
24 Вызывает FMemory::Memcpy(GetData() + Offset, Data, Length)
25 Обновляет Offset операцией += с Length
```

<a id="sym-197870"></a>

## FGLTFMemoryArchive::TotalSize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFMemoryArchive.h, строка 28 · function

```
int64 FGLTFMemoryArchive::TotalSize()
```

Возвращает результат Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Num()
```

<a id="sym-197871"></a>

## FGLTFTaskBuilder::FGLTFTaskBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFTaskBuilder.h, строка 14 · prototype

```
UE_API FGLTFTaskBuilder::FGLTFTaskBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196826)

<a id="sym-197872"></a>

## FGLTFTaskBuilder::ScheduleSlowTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFTaskBuilder.h, строка 17 · function

```
bool FGLTFTaskBuilder::ScheduleSlowTask(TaskArgTypes &&...Args)
```

AST · строки 17–20

```
19 Возвращает ScheduleSlowTask(MakeUnique<TaskType>(Forward<TaskArgTypes>(Args)...))
```

<a id="sym-197873"></a>

## FGLTFTaskBuilder::ScheduleSlowTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFTaskBuilder.h, строка 23 · function

```
bool FGLTFTaskBuilder::ScheduleSlowTask(TUniquePtr<TaskType> Task)
```

AST · строки 23–26

```
25 Возвращает ScheduleSlowTask(TUniquePtr<FGLTFDelayedTask>(Task.Release()))
```

<a id="sym-197874"></a>

## FGLTFTaskBuilder::ScheduleSlowTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFTaskBuilder.h, строка 28 · prototype

```
UE_API bool FGLTFTaskBuilder::ScheduleSlowTask(TUniquePtr<FGLTFDelayedTask> Task)
```

[Разбор связанной реализации](symbols-0197.md#sym-196828)

<a id="sym-197875"></a>

## FGLTFTaskBuilder::ProcessSlowTasks

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFTaskBuilder.h, строка 30 · prototype

```
UE_API void FGLTFTaskBuilder::ProcessSlowTasks(FFeedbackContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196827)

<a id="sym-197876"></a>

## FGLTFTaskBuilder::GetPriorityMessageFormat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Builders/GLTFTaskBuilder.h, строка 34 · prototype

```
UE_API FText FGLTFTaskBuilder::GetPriorityMessageFormat(EGLTFTaskPriority Priority)
```

[Разбор связанной реализации](symbols-0197.md#sym-196829)

<a id="sym-197877"></a>

## FGLTFPositionBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 47 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFPositionBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FPositionVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196838)

<a id="sym-197878"></a>

## FGLTFPositionDeltaBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 58 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFPositionDeltaBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetPositionDeltas)
```

[Разбор связанной реализации](symbols-0197.md#sym-196839)

<a id="sym-197879"></a>

## FGLTFColorBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 69 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFColorBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FColorVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196840)

<a id="sym-197880"></a>

## FGLTFNormalBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 80 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFNormalBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196841)

<a id="sym-197881"></a>

## FGLTFNormalBufferConverter::ConvertBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 85 · prototype

```
FGLTFJsonBufferView * FGLTFNormalBufferConverter::ConvertBufferView(const FGLTFMeshSection * MeshSection,const void * TangentData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196842)

<a id="sym-197882"></a>

## FGLTFNormalDeltaBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 96 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFNormalDeltaBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetNormalDeltas,bool bHighPrecision)
```

[Разбор связанной реализации](symbols-0197.md#sym-196843)

<a id="sym-197883"></a>

## FGLTFNormalDeltaBufferConverter::ConvertBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 101 · prototype

```
FGLTFJsonBufferView * FGLTFNormalDeltaBufferConverter::ConvertBufferView(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetNormalDeltas)
```

[Разбор связанной реализации](symbols-0197.md#sym-196844)

<a id="sym-197884"></a>

## FGLTFTangentBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 112 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFTangentBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196845)

<a id="sym-197885"></a>

## FGLTFTangentBufferConverter::ConvertBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 117 · prototype

```
FGLTFJsonBufferView * FGLTFTangentBufferConverter::ConvertBufferView(const FGLTFMeshSection * MeshSection,const void * TangentData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196846)

<a id="sym-197886"></a>

## FGLTFUVBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 128 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFUVBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer,uint32 UVIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196847)

<a id="sym-197887"></a>

## FGLTFUVBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 133 · prototype

```
FGLTFJsonAccessor * FGLTFUVBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer,uint32 UVIndex,const uint8 * SourceData) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196848)

<a id="sym-197888"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 144 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196849)

<a id="sym-197889"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 149 · prototype

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0197.md#sym-196850) · [вариант 2](symbols-0197.md#sym-196851)

<a id="sym-197890"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 152 · prototype

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0197.md#sym-196850) · [вариант 2](symbols-0197.md#sym-196851)

<a id="sym-197891"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 155 · prototype

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData,CallbackType GetVertexInfluenceOffsetCount) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196854)

<a id="sym-197892"></a>

## FGLTFBoneWeightBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 166 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFBoneWeightBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196855)

<a id="sym-197893"></a>

## FGLTFBoneWeightBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 171 · prototype

```
FGLTFJsonAccessor * FGLTFBoneWeightBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196856)

<a id="sym-197894"></a>

## FGLTFBoneWeightBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 174 · prototype

```
FGLTFJsonAccessor * FGLTFBoneWeightBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData,CallbackType GetVertexInfluenceOffsetCount) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196859)

<a id="sym-197895"></a>

## FGLTFIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 185 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection)
```

[Разбор связанной реализации](symbols-0197.md#sym-196860)

<a id="sym-197896"></a>

## FGLTFPositionBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 195 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFPositionBufferConverterRaw::Convert(FGLTFPositionArray VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196861)

<a id="sym-197897"></a>

## FGLTFIndexBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 204 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFIndexBufferConverterRaw::Convert(FGLTFIndexArray IndexBuffer,FString MeshName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196862)

<a id="sym-197898"></a>

## FGLTFNormalBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 213 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFNormalBufferConverterRaw::Convert(FGLTFNormalArray NormalsSource,bool bNormalize)
```

[Разбор связанной реализации](symbols-0197.md#sym-196863)

<a id="sym-197899"></a>

## FGLTFUVBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 223 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFUVBufferConverterRaw::Convert(FGLTFUVArray UVSource)
```

[Разбор связанной реализации](symbols-0197.md#sym-196864)

<a id="sym-197900"></a>

## FGLTFColorBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 232 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFColorBufferConverterRaw::Convert(FGLTFColorArray VertexColorBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196865)

<a id="sym-197901"></a>

## FGLTFTangentBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 241 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFTangentBufferConverterRaw::Convert(FGLTFTangentArray TangentSource)
```

[Разбор связанной реализации](symbols-0197.md#sym-196866)

<a id="sym-197902"></a>

## FGLTFBoneIndexBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 250 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFBoneIndexBufferConverterRaw::Convert(FGLTFJointInfluenceArray Joints)
```

[Разбор связанной реализации](symbols-0197.md#sym-196867)

<a id="sym-197903"></a>

## FGLTFBoneWeightBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAccessorConverters.h, строка 259 · prototype

```
UE_API FGLTFJsonAccessor * FGLTFBoneWeightBufferConverterRaw::Convert(FGLTFJointWeightArray Weights)
```

[Разбор связанной реализации](symbols-0197.md#sym-196868)

<a id="sym-197904"></a>

## FGLTFAnimationConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAnimationConverters.h, строка 31 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFAnimationConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0197.md#sym-196869)

<a id="sym-197905"></a>

## FGLTFAnimationDataConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAnimationConverters.h, строка 42 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFAnimationDataConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196870)

<a id="sym-197906"></a>

## FGLTFLevelSequenceConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAnimationConverters.h, строка 53 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFLevelSequenceConverter::Convert(const ULevel * Level,const ULevelSequence *)
```

[Разбор связанной реализации](symbols-0197.md#sym-196871)

<a id="sym-197907"></a>

## FGLTFLevelSequenceDataConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFAnimationConverters.h, строка 64 · prototype

```
UE_API FGLTFJsonAnimation * FGLTFLevelSequenceDataConverter::Convert(const ALevelSequenceActor * LevelSequenceActor)
```

[Разбор связанной реализации](symbols-0197.md#sym-196872)

<a id="sym-197908"></a>

## FGLTFBuilderContext::FGLTFBuilderContext

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFBuilderContext.h, строка 13 · function

```
FGLTFBuilderContext::FGLTFBuilderContext(FGLTFConvertBuilder & Builder)
```

AST · строки 13–16

```
14 Инициализирует — : Builder(Builder)
15 Пустое тело функции.
```

<a id="sym-197909"></a>

## FGLTFCameraConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFCameraConverters.h, строка 23 · prototype

```
UE_API FGLTFJsonCamera * FGLTFCameraConverter::Convert(const UCameraComponent * CameraComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196922)

<a id="sym-197910"></a>

## TGLTFConverter::~TGLTFConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFConverter.h, строка 14 · prototype

```
TGLTFConverter::~TGLTFConverter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-197911"></a>

## TGLTFConverter::Get

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFConverter.h, строка 16 · function

```
OutputType TGLTFConverter::Get(InputTypes...Inputs)
```

AST · строки 16–28

```
18 Вызывает Sanitize(Inputs...)
19 Объявляет — InputTupleType InputTuple(MoveTemp(Inputs)...);
20 Объявляет — const uint32 InputHash = GetTypeHash(InputTuple);
22 Если (OutputType* CachedOutput = CachedOutputs.FindByHash(InputHash, InputTuple))
24   Возвращает *CachedOutput
27 Возвращает {}
```

<a id="sym-197912"></a>

## TGLTFConverter::GetOrAdd

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFConverter.h, строка 30 · function

```
OutputType TGLTFConverter::GetOrAdd(InputTypes...Inputs)
```

AST · строки 30–44

```
32 Вызывает Sanitize(Inputs...)
33 Объявляет — InputTupleType InputTuple(MoveTemp(Inputs)...);
34 Объявляет — const uint32 InputHash = GetTypeHash(InputTuple);
36 Если (OutputType* CachedOutput = CachedOutputs.FindByHash(InputHash, InputTuple))
38   Возвращает *CachedOutput
41 Объявляет — OutputType NewOutput = InputTuple.ApplyAfter(&TGLTFConverter::Convert, this);
42 Вызывает CachedOutputs.AddByHash(InputHash, MoveTemp(InputTuple), NewOutput)
43 Возвращает NewOutput
```

<a id="sym-197913"></a>

## TGLTFConverter::GetOutputs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFConverter.h, строка 46 · function

```
const TMap<InputTupleType,OutputType> & TGLTFConverter::GetOutputs() const
```

Границы Ctags · строки 46–49

```
48 Возвращает CachedOutputs
```

<a id="sym-197914"></a>

## TGLTFConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFConverter.h, строка 53 · function

```
void TGLTFConverter::Sanitize(InputTypes &...Inputs)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-197915"></a>

## TGLTFConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFConverter.h, строка 55 · prototype

```
OutputType TGLTFConverter::Convert(InputTypes...Inputs)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-197916"></a>

## FGLTFImageConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFImageConverters.h, строка 23 · prototype

```
UE_API FGLTFJsonImage * FGLTFImageConverter::Convert(TGLTFSuperfluous<FString> Name,bool bIgnoreAlpha,FIntPoint Size,TGLTFSharedArray<FColor> Pixels)
```

[Разбор связанной реализации](symbols-0197.md#sym-196923)

<a id="sym-197917"></a>

## FGLTFImageConverter::GetMimeType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFImageConverters.h, строка 27 · prototype

```
EGLTFJsonMimeType FGLTFImageConverter::GetMimeType(const FColor * Pixels,FIntPoint Size,bool bIgnoreAlpha) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196924)

<a id="sym-197918"></a>

## FGLTFLightConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFLightConverters.h, строка 26 · prototype

```
UE_API FGLTFJsonLight * FGLTFLightConverter::Convert(const ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196939)

<a id="sym-197919"></a>

## FGLTFLightIESConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFLightConverters.h, строка 38 · prototype

```
UE_API FGLTFJsonLightIES * FGLTFLightIESConverter::Convert(const ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196940)

<a id="sym-197920"></a>

## FGLTFLightIESInstanceConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFLightConverters.h, строка 50 · prototype

```
UE_API FGLTFJsonLightIESInstance * FGLTFLightIESInstanceConverter::Convert(const ULightComponent * LightComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196941)

<a id="sym-197921"></a>

## FGLTFLightMapConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFLightMapConverters.h, строка 23 · prototype

```
UE_API FGLTFJsonLightMap * FGLTFLightMapConverter::Convert(const UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196942)

<a id="sym-197922"></a>

## GetTypeHash

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMaterialArray.h, строка 17 · function

```
uint32 GetTypeHash(const FGLTFMaterialArray & MaterialArray)
```

AST · строки 17–25

```
19 Объявляет — uint32 Hash = GetTypeHash(MaterialArray.Num());
20 Перебор — for (const UMaterialInterface* Material : MaterialArray)
22   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Material))
24 Возвращает Hash
```

<a id="sym-197923"></a>

## FGLTFMaterialConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMaterialConverters.h, строка 26 · prototype

```
UE_API void FGLTFMaterialConverter::Sanitize(const UMaterialInterface * & Material,const FGLTFMeshData * & MeshData,FGLTFIndexArray & SectionIndices)
```

[Разбор связанной реализации](symbols-0197.md#sym-196943)

<a id="sym-197924"></a>

## FGLTFMaterialConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMaterialConverters.h, строка 28 · prototype

```
UE_API FGLTFJsonMaterial * FGLTFMaterialConverter::Convert(const UMaterialInterface * Material,const FGLTFMeshData * MeshData,FGLTFIndexArray SectionIndices)
```

[Разбор связанной реализации](symbols-0197.md#sym-196944)

<a id="sym-197925"></a>

## FGLTFMaterialVariantConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMaterialVariantConverters.h, строка 25 · prototype

```
UE_API FGLTFJsonMaterialVariant * FGLTFMaterialVariantConverter::Convert(const UVariant * Variant)
```

[Разбор связанной реализации](symbols-0198.md#sym-197061)

<a id="sym-197926"></a>

## FGLTFMaterialVariantConverter::TryParseMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMaterialVariantConverters.h, строка 29 · prototype

```
bool FGLTFMaterialVariantConverter::TryParseMaterialProperty(FGLTFJsonPrimitive * & OutPrimitive,FGLTFJsonMaterial * & OutMaterial,const UPropertyValueMaterial * Property) const
```

[Разбор связанной реализации](symbols-0198.md#sym-197063)

<a id="sym-197927"></a>

## FGLTFStaticMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 33 · prototype

```
UE_API void FGLTFStaticMeshConverter::Sanitize(const UStaticMesh * & StaticMesh,const UStaticMeshComponent * & StaticMeshComponent,FGLTFMaterialArray & Materials,int32 & LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197064)

<a id="sym-197928"></a>

## FGLTFStaticMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 35 · prototype

```
UE_API FGLTFJsonMesh * FGLTFStaticMeshConverter::Convert(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,FGLTFMaterialArray Materials,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197065)

<a id="sym-197929"></a>

## FGLTFSkeletalMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 50 · prototype

```
UE_API void FGLTFSkeletalMeshConverter::Sanitize(const USkeletalMesh * & SkeletalMesh,const USkeletalMeshComponent * & SkeletalMeshComponent,FGLTFMaterialArray & Materials,int32 & LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197066)

<a id="sym-197930"></a>

## FGLTFSkeletalMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 52 · prototype

```
UE_API FGLTFJsonMesh * FGLTFSkeletalMeshConverter::Convert(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,FGLTFMaterialArray Materials,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197067)

<a id="sym-197931"></a>

## FGLTFSplineMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 67 · prototype

```
UE_API void FGLTFSplineMeshConverter::Sanitize(const UStaticMesh * & StaticMesh,const USplineMeshComponent * & SplineMeshComponent,FGLTFMaterialArray & Materials,int32 & LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197068)

<a id="sym-197932"></a>

## FGLTFSplineMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 69 · prototype

```
UE_API FGLTFJsonMesh * FGLTFSplineMeshConverter::Convert(const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,FGLTFMaterialArray Materials,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197069)

<a id="sym-197933"></a>

## FGLTFLandscapeMeshConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 84 · prototype

```
UE_API void FGLTFLandscapeMeshConverter::Sanitize(const ULandscapeComponent * & LandscapeComponent,const UMaterialInterface * & LandscapeMaterial)
```

[Разбор связанной реализации](symbols-0198.md#sym-197070)

<a id="sym-197934"></a>

## FGLTFLandscapeMeshConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshConverters.h, строка 86 · prototype

```
UE_API FGLTFJsonMesh * FGLTFLandscapeMeshConverter::Convert(const ULandscapeComponent * LandscapeComponent,const UMaterialInterface * LandscapeMaterial)
```

[Разбор связанной реализации](symbols-0198.md#sym-197071)

<a id="sym-197935"></a>

## FGLTFMeshData::FGLTFMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshData.h, строка 22 · prototype

```
FGLTFMeshData::FGLTFMeshData(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197072)

<a id="sym-197936"></a>

## FGLTFMeshData::FGLTFMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshData.h, строка 23 · prototype

```
FGLTFMeshData::FGLTFMeshData(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197073)

<a id="sym-197937"></a>

## FGLTFMeshData::GetParent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshData.h, строка 25 · prototype

```
const FGLTFMeshData * FGLTFMeshData::GetParent() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197074)

<a id="sym-197938"></a>

## TGLTFMeshDataConverter::TGLTFMeshDataConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshDataConverters.h, строка 19 · prototype

```
TGLTFMeshDataConverter::TGLTFMeshDataConverter(TGLTFMeshDataConverter &&)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-197939"></a>

## TGLTFMeshDataConverter::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshDataConverters.h, строка 20 · prototype

```
TGLTFMeshDataConverter & TGLTFMeshDataConverter::operator =(TGLTFMeshDataConverter &&)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-197940"></a>

## TGLTFMeshDataConverter::TGLTFMeshDataConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshDataConverters.h, строка 22 · prototype

```
TGLTFMeshDataConverter::TGLTFMeshDataConverter(const TGLTFMeshDataConverter &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-197941"></a>

## TGLTFMeshDataConverter::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshDataConverters.h, строка 23 · prototype

```
TGLTFMeshDataConverter & TGLTFMeshDataConverter::operator =(const TGLTFMeshDataConverter &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-197942"></a>

## TGLTFMeshDataConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshDataConverters.h, строка 27 · prototype

```
void TGLTFMeshDataConverter::Sanitize(const MeshType * & Mesh,const MeshComponentType * & MeshComponent,int32 & LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197075)

<a id="sym-197943"></a>

## TGLTFMeshDataConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshDataConverters.h, строка 29 · prototype

```
const FGLTFMeshData * TGLTFMeshDataConverter::Convert(const MeshType * Mesh,const MeshComponentType * MeshComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197076)

<a id="sym-197944"></a>

## FGLTFMeshSection::FGLTFMeshSection

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 18 · prototype

```
UE_API FGLTFMeshSection::FGLTFMeshSection(const UStaticMesh * Mesh,int32 LODIndex,const FGLTFIndexArray & SectionIndices)
```

[Разбор связанной реализации](symbols-0198.md#sym-197077)

<a id="sym-197945"></a>

## FGLTFMeshSection::FGLTFMeshSection

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 19 · prototype

```
UE_API FGLTFMeshSection::FGLTFMeshSection(const USkeletalMesh * Mesh,int32 LODIndex,const FGLTFIndexArray & SectionIndices)
```

[Разбор связанной реализации](symbols-0198.md#sym-197078)

<a id="sym-197946"></a>

## FGLTFMeshSection::ToString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 31 · prototype

```
UE_API FString FGLTFMeshSection::ToString() const
```

[Разбор связанной реализации](symbols-0198.md#sym-197080)

<a id="sym-197947"></a>

## FGLTFMeshSection::Init

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 36 · prototype

```
void FGLTFMeshSection::Init(const SectionArrayType & Sections,const IndexType * SourceData)
```

[Разбор связанной реализации](symbols-0198.md#sym-197079)

<a id="sym-197948"></a>

## FGLTFMeshSection::GetIndexOffset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 38 · prototype

```
uint32 FGLTFMeshSection::GetIndexOffset(const FStaticMeshSection & Section)
```

[Разбор связанной реализации](symbols-0198.md#sym-197081)

<a id="sym-197949"></a>

## FGLTFMeshSection::GetIndexOffset

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 39 · prototype

```
uint32 FGLTFMeshSection::GetIndexOffset(const FSkelMeshRenderSection & Section)
```

[Разбор связанной реализации](symbols-0198.md#sym-197082)

<a id="sym-197950"></a>

## FGLTFMeshSection::GetBoneMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 41 · prototype

```
const TArray<FBoneIndexType> & FGLTFMeshSection::GetBoneMap(const FStaticMeshSection & Section)
```

[Разбор связанной реализации](symbols-0198.md#sym-197083)

<a id="sym-197951"></a>

## FGLTFMeshSection::GetBoneMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSection.h, строка 42 · prototype

```
const TArray<FBoneIndexType> & FGLTFMeshSection::GetBoneMap(const FSkelMeshRenderSection & Section)
```

[Разбор связанной реализации](symbols-0198.md#sym-197084)

<a id="sym-197952"></a>

## TGLTFMeshSectionConverter::TGLTFMeshSectionConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSectionConverters.h, строка 14 · prototype

```
TGLTFMeshSectionConverter::TGLTFMeshSectionConverter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-197953"></a>

## TGLTFMeshSectionConverter::TGLTFMeshSectionConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSectionConverters.h, строка 15 · prototype

```
TGLTFMeshSectionConverter::TGLTFMeshSectionConverter(TGLTFMeshSectionConverter &&)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-197954"></a>

## TGLTFMeshSectionConverter::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSectionConverters.h, строка 16 · prototype

```
TGLTFMeshSectionConverter & TGLTFMeshSectionConverter::operator =(TGLTFMeshSectionConverter &&)
```

Явное объявление · строки 16–16

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-197955"></a>

## TGLTFMeshSectionConverter::TGLTFMeshSectionConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSectionConverters.h, строка 18 · prototype

```
TGLTFMeshSectionConverter::TGLTFMeshSectionConverter(const TGLTFMeshSectionConverter &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-197956"></a>

## TGLTFMeshSectionConverter::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSectionConverters.h, строка 19 · prototype

```
TGLTFMeshSectionConverter & TGLTFMeshSectionConverter::operator =(const TGLTFMeshSectionConverter &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-197957"></a>

## TGLTFMeshSectionConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFMeshSectionConverters.h, строка 23 · function

```
const FGLTFMeshSection * TGLTFMeshSectionConverter::Convert(const MeshType * Mesh,int32 LODIndex,FGLTFIndexArray SectionIndices)
```

AST · строки 23–26

```
25 Возвращает Outputs.Add_GetRef(MakeUnique<FGLTFMeshSection>(Mesh, LODIndex, SectionIndices)).Get()
```

<a id="sym-197958"></a>

## FGLTFActorConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 32 · prototype

```
UE_API FGLTFJsonNode * FGLTFActorConverter::Convert(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0198.md#sym-197142)

<a id="sym-197959"></a>

## FGLTFComponentConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 43 · prototype

```
UE_API FGLTFJsonNode * FGLTFComponentConverter::Convert(const USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0198.md#sym-197143)

<a id="sym-197960"></a>

## FGLTFComponentConverter::ConvertComponentSpecialization

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 45 · prototype

```
UE_API void FGLTFComponentConverter::ConvertComponentSpecialization(const USceneComponent * SceneComponent,const AActor * Owner,FGLTFJsonNode * Node)
```

[Разбор связанной реализации](symbols-0198.md#sym-197144)

<a id="sym-197961"></a>

## FGLTFComponentSocketConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 56 · prototype

```
UE_API FGLTFJsonNode * FGLTFComponentSocketConverter::Convert(const USceneComponent * SceneComponent,FName SocketName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197145)

<a id="sym-197962"></a>

## FGLTFStaticSocketConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 67 · prototype

```
UE_API FGLTFJsonNode * FGLTFStaticSocketConverter::Convert(FGLTFJsonNode * RootNode,const UStaticMesh * StaticMesh,FName SocketName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197146)

<a id="sym-197963"></a>

## FGLTFSkeletalSocketConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 78 · prototype

```
UE_API FGLTFJsonNode * FGLTFSkeletalSocketConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,FName SocketName)
```

[Разбор связанной реализации](symbols-0198.md#sym-197147)

<a id="sym-197964"></a>

## FGLTFSkeletalBoneConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFNodeConverters.h, строка 89 · prototype

```
UE_API FGLTFJsonNode * FGLTFSkeletalBoneConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0198.md#sym-197148)

<a id="sym-197965"></a>

## FGLTFObjectArrayScopeGuard::FGLTFObjectArrayScopeGuard

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFObjectArrayScopeGuard.h, строка 13 · function

```
FGLTFObjectArrayScopeGuard::FGLTFObjectArrayScopeGuard()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-197966"></a>

## FGLTFObjectArrayScopeGuard::FGLTFObjectArrayScopeGuard

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFObjectArrayScopeGuard.h, строка 20 · prototype

```
FGLTFObjectArrayScopeGuard::FGLTFObjectArrayScopeGuard(const FGLTFObjectArrayScopeGuard &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-197967"></a>

## FGLTFObjectArrayScopeGuard::operator =

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFObjectArrayScopeGuard.h, строка 21 · prototype

```
FGLTFObjectArrayScopeGuard & FGLTFObjectArrayScopeGuard::operator =(const FGLTFObjectArrayScopeGuard &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-197968"></a>

## FGLTFObjectArrayScopeGuard::AddReferencedObjects

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFObjectArrayScopeGuard.h, строка 23 · function

```
void FGLTFObjectArrayScopeGuard::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 23–26

```
25 Вызывает Collector.AddReferencedObjects<ObjectType>(*this)
```

<a id="sym-197969"></a>

## FGLTFObjectArrayScopeGuard::GetReferencerName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFObjectArrayScopeGuard.h, строка 28 · function

```
FString FGLTFObjectArrayScopeGuard::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGLTFObjectArrayScopeGuard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TEXT("FGLTFObjectArrayScopeGuard")
```

<a id="sym-197970"></a>

## FGLTFSamplerConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSamplerConverters.h, строка 22 · prototype

```
UE_API void FGLTFSamplerConverter::Sanitize(TextureAddress & AddressX,TextureAddress & AddressY,TextureFilter & Filter,TextureGroup & LODGroup)
```

[Разбор связанной реализации](symbols-0198.md#sym-197185)

<a id="sym-197971"></a>

## FGLTFSamplerConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSamplerConverters.h, строка 24 · prototype

```
UE_API FGLTFJsonSampler * FGLTFSamplerConverter::Convert(TextureAddress AddressX,TextureAddress AddressY,TextureFilter Filter,TextureGroup LODGroup)
```

[Разбор связанной реализации](symbols-0198.md#sym-197186)

<a id="sym-197972"></a>

## FGLTFSceneConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSceneConverters.h, строка 21 · prototype

```
UE_API FGLTFJsonScene * FGLTFSceneConverter::Convert(const UWorld * Level)
```

[Разбор связанной реализации](symbols-0198.md#sym-197187)

<a id="sym-197973"></a>

## FGLTFSceneConverter::MakeSkinnedMeshesRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSceneConverters.h, строка 23 · prototype

```
UE_API void FGLTFSceneConverter::MakeSkinnedMeshesRoot(FGLTFJsonScene * Scene)
```

[Разбор связанной реализации](symbols-0198.md#sym-197188)

<a id="sym-197974"></a>

## FGLTFSceneConverter::MakeSkinnedMeshesRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSceneConverters.h, строка 24 · prototype

```
UE_API void FGLTFSceneConverter::MakeSkinnedMeshesRoot(FGLTFJsonNode * Node,bool bIsRootNode,FGLTFJsonScene * Scene)
```

[Разбор связанной реализации](symbols-0198.md#sym-197189)

<a id="sym-197975"></a>

## TGLTFSharedArray::TGLTFSharedArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSharedArray.h, строка 15 · function

```
TGLTFSharedArray::TGLTFSharedArray()
```

AST · строки 15–18

```
16 Инициализирует — : TSharedRef<ArrayType, Mode>(MakeShared<ArrayType>())
17 Пустое тело функции.
```

<a id="sym-197976"></a>

## TGLTFSharedArray::TGLTFSharedArray

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSharedArray.h, строка 24 · function

```
TGLTFSharedArray::TGLTFSharedArray(const TSharedRef<OtherType,Mode> & SharedRef)
```

AST · строки 24–27

```
25 Инициализирует — : TSharedRef<ArrayType, Mode>(SharedRef)
26 Пустое тело функции.
```

<a id="sym-197977"></a>

## TGLTFSharedArray::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSharedArray.h, строка 32 · function

```
bool TGLTFSharedArray::operator ==(const TGLTFSharedArray & Other) const
```

AST · строки 32–35

```
34 Возвращает this->Get() == Other.Get()
```

<a id="sym-197978"></a>

## TGLTFSharedArray::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSharedArray.h, строка 37 · function

```
bool TGLTFSharedArray::operator !=(const TGLTFSharedArray & Other) const
```

AST · строки 37–40

```
39 Возвращает this->Get() != Other.Get()
```

<a id="sym-197979"></a>

## GetTypeHash

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSharedArray.h, строка 42 · function

```
uint32 GetTypeHash(const TGLTFSharedArray & SharedArray)
```

AST · строки 42–53

```
44 Объявляет — const ArrayType& Array = SharedArray.Get();
45 Объявляет — uint32 Hash = GetTypeHash(Array.Num());
47 Перебор — for (const auto& Element : Array)
49   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Element))
52 Возвращает Hash
```

<a id="sym-197980"></a>

## FGLTFSkinConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSkinConverters.h, строка 23 · prototype

```
UE_API FGLTFJsonSkin * FGLTFSkinConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0198.md#sym-197199)

<a id="sym-197981"></a>

## TGLTFSuperfluous::TGLTFSuperfluous

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSuperfluous.h, строка 12 · function

```
TGLTFSuperfluous::TGLTFSuperfluous(const Type & Other)
```

AST · строки 12–15

```
13 Инициализирует — : Type(Other)
14 Пустое тело функции.
```

<a id="sym-197982"></a>

## TGLTFSuperfluous::operator ==

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSuperfluous.h, строка 20 · function

```
bool TGLTFSuperfluous::operator ==(const TGLTFSuperfluous & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-197983"></a>

## TGLTFSuperfluous::operator !=

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSuperfluous.h, строка 25 · function

```
bool TGLTFSuperfluous::operator !=(const TGLTFSuperfluous & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-197984"></a>

## GetTypeHash

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFSuperfluous.h, строка 30 · function

```
uint32 GetTypeHash(const TGLTFSuperfluous & Superfluous)
```

AST · строки 30–33

```
32 Возвращает 0
```

<a id="sym-197985"></a>

## FGLTFTexture2DConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFTextureConverters.h, строка 31 · prototype

```
UE_API FGLTFJsonTexture * FGLTFTexture2DConverter::Convert(const UTexture2D * Texture2D,bool bToSRGB,TextureAddress WrapS,TextureAddress WrapT)
```

[Разбор связанной реализации](symbols-0198.md#sym-197200)

<a id="sym-197986"></a>

## FGLTFTextureRenderTarget2DConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFTextureConverters.h, строка 42 · prototype

```
UE_API FGLTFJsonTexture * FGLTFTextureRenderTarget2DConverter::Convert(const UTextureRenderTarget2D * RenderTarget2D,bool bToSRGB)
```

[Разбор связанной реализации](symbols-0198.md#sym-197201)

<a id="sym-197987"></a>

## FGLTFTextureLightMapConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFTextureConverters.h, строка 53 · prototype

```
UE_API FGLTFJsonTexture * FGLTFTextureLightMapConverter::Convert(const ULightMapTexture2D * LightMap)
```

[Разбор связанной реализации](symbols-0198.md#sym-197202)

<a id="sym-197988"></a>

## FGLTFUVBoundsCalculator::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFUVBoundsCalculator.h, строка 16 · prototype

```
UE_API FBox2f FGLTFUVBoundsCalculator::Convert(const FMeshDescription * Description,FGLTFIndexArray SectionIndices,int32 TexCoord)
```

[Разбор связанной реализации](symbols-0198.md#sym-197229)

<a id="sym-197989"></a>

## FGLTFUVDegenerateChecker::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFUVDegenerateChecker.h, строка 17 · prototype

```
UE_API float FGLTFUVDegenerateChecker::Convert(const FMeshDescription * Description,FGLTFIndexArray SectionIndices,int32 TexCoord)
```

[Разбор связанной реализации](symbols-0198.md#sym-197230)

<a id="sym-197990"></a>

## FGLTFUVDegenerateChecker::IsDegenerateTriangle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFUVDegenerateChecker.h, строка 21 · prototype

```
bool FGLTFUVDegenerateChecker::IsDegenerateTriangle(const TStaticArray<FVector2f,3> & Points)
```

[Разбор связанной реализации](symbols-0198.md#sym-197231)

<a id="sym-197991"></a>

## FGLTFUVDegenerateChecker::IsDegenerateTriangle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFUVDegenerateChecker.h, строка 22 · prototype

```
bool FGLTFUVDegenerateChecker::IsDegenerateTriangle(const TStaticArray<FVector3f,3> & Points)
```

[Разбор связанной реализации](symbols-0198.md#sym-197232)

<a id="sym-197992"></a>

## FGLTFUVOverlapChecker::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFUVOverlapChecker.h, строка 17 · prototype

```
UE_API float FGLTFUVOverlapChecker::Convert(const FMeshDescription * Description,FGLTFIndexArray SectionIndices,int32 TexCoord)
```

[Разбор связанной реализации](symbols-0198.md#sym-197233)

<a id="sym-197993"></a>

## FGLTFUVOverlapChecker::GetMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Converters/GLTFUVOverlapChecker.h, строка 21 · prototype

```
UMaterialInterface * FGLTFUVOverlapChecker::GetMaterial()
```

[Разбор связанной реализации](symbols-0198.md#sym-197234)

<a id="sym-197994"></a>

## TGLTFColor3::TGLTFColor3

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFColor.h, строка 26 · function

```
TGLTFColor3::TGLTFColor3(ComponentType R,ComponentType G,ComponentType B)
```

AST · строки 26–34

```
31 Инициализирует — : R(R) , G(G) , B(B)
34 Пустое тело функции.
```

<a id="sym-197995"></a>

## TGLTFColor4::TGLTFColor4

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFColor.h, строка 53 · function

```
TGLTFColor4::TGLTFColor4(ComponentType R,ComponentType G,ComponentType B,ComponentType A)
```

AST · строки 53–63

```
59 Инициализирует — : R(R) , G(G) , B(B) , A(A)
63 Пустое тело функции.
```

<a id="sym-197996"></a>

## TGLTFMatrix::operator ()

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFMatrix.h, строка 16 · function

```
ElementType & TGLTFMatrix::operator ()(uint32 Column,uint32 Row)
```

Границы Ctags · строки 16–19

```
18 Возвращает Elements[Column * Dimensions + Row]
```

<a id="sym-197997"></a>

## TGLTFMatrix::operator ()

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFMatrix.h, строка 21 · function

```
const ElementType & TGLTFMatrix::operator ()(uint32 Column,uint32 Row) const
```

Границы Ctags · строки 21–24

```
23 Возвращает Elements[Column * Dimensions + Row]
```

<a id="sym-197998"></a>

## TGLTFQuaternion::TGLTFQuaternion

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFQuaternion.h, строка 27 · function

```
TGLTFQuaternion::TGLTFQuaternion(ComponentType X,ComponentType Y,ComponentType Z,ComponentType W)
```

AST · строки 27–37

```
33 Инициализирует — : X(X) , Y(Y) , Z(Z) , W(W)
37 Пустое тело функции.
```

<a id="sym-197999"></a>

## TGLTFVector2::TGLTFVector2

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFVector.h, строка 25 · function

```
TGLTFVector2::TGLTFVector2(ComponentType X,ComponentType Y)
```

AST · строки 25–31

```
29 Инициализирует — : X(X) , Y(Y)
31 Пустое тело функции.
```

<a id="sym-198000"></a>

## TGLTFVector3::TGLTFVector3

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Public/Core/GLTFVector.h, строка 49 · function

```
TGLTFVector3::TGLTFVector3(ComponentType X,ComponentType Y,ComponentType Z)
```

AST · строки 49–57

```
54 Инициализирует — : X(X) , Y(Y) , Z(Z)
57 Пустое тело функции.
```

