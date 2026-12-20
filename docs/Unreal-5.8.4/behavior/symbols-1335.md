# Записи 1334001–1335000

[По модулям](README.md) · [Предыдущий том](symbols-1334.md) · [Следующий том](symbols-1336.md)

<a id="sym-1334001"></a>

## UMaterial::GetAllCustomOutputExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6629 · function

```
void UMaterial::GetAllCustomOutputExpressions(TArray<class UMaterialExpressionCustomOutput * > & OutCustomOutputs) const
```

AST · строки 6629–6639

```
6631 Перебор — for (UMaterialExpression* Expression : GetExpressions())
6633   Объявляет — UMaterialExpressionCustomOutput* CustomOutput = Cast<UMaterialExpressionCustomOutput>(Expression);
6634   Если (CustomOutput)
6636     Вызывает OutCustomOutputs.Add(CustomOutput)
```

<a id="sym-1334002"></a>

## UMaterial::GetAllExpressionsForCustomInterpolators

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6641 · function

```
void UMaterial::GetAllExpressionsForCustomInterpolators(TArray<class UMaterialExpression * > & OutExpressions) const
```

AST · строки 6641–6653

```
6643 Перебор — for (UMaterialExpression* Expression : GetExpressions())
6645   Если (Expression && (Expression->IsA(UMaterialExpressionVertexInterpolator::StaticClass()) || Expression->IsA(UMaterialExpressionMaterialFunctionCall::StaticClass()) || Expression->IsA(UMaterialExpressionMaterialAttributeLayers::StaticClass())) )
6650     Вызывает OutExpressions.Add(Expression)
```

<a id="sym-1334003"></a>

## UMaterial::SupportsShadingModelOverride

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6655 · function

```
bool UMaterial::SupportsShadingModelOverride() const
```

AST · строки 6655–6672

```
6659 Объявляет — bool Out = true;
6660 Если (Substrate::IsSubstrateEnabled() && !Substrate::IsHiddenMaterialAssetConversionEnabled())
6662   Перебор — for (UMaterialExpression* Expression : GetExpressions())
6664     Если (UMaterialExpressionSubstrateShadingModels* ShadingModelNode = Cast<UMaterialExpressionSubstrateShadingModels>(Expression))
6666       Возвращает true
6669   Записывает в Out значение false
6671 Возвращает Out
```

<a id="sym-1334004"></a>

## UMaterial::GetAllReferencedExpressions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6676 · function

```
bool UMaterial::GetAllReferencedExpressions(TArray<UMaterialExpression * > & OutExpressions,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality,ERHIShadingPath::Type InShadingPath,const bool bInRecurseIntoMaterialFunctions,TSet<UClass * > * InMobileCustomOutputExpressionTypesToQuery)
```

AST · строки 6676–6770

```
6679 Объявляет — using namespace MaterialImpl;
6681 Объявляет — TSet<UMaterialExpression*> TmpExpressions;
6682 Вызывает OutExpressions.Empty()
6685 Если (InFeatureLevel <= ERHIFeatureLevel::ES3_1)
6687   Если (bUseMaterialAttributes)
6689     Объявляет — TArray<UMaterialExpression*> MPRefdExpressions;
6690     Если (GetExpressionsInPropertyChain(MP_MaterialAttributes, MPRefdExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, bInRecurseIntoMaterialFunctions) == true)
6692       Цикл — for (int32 AddIdx = 0; AddIdx < MPRefdExpressions.Num(); AddIdx++)
6694         Вызывает TmpExpressions.Add(MPRefdExpressions[AddIdx])
6698   Иначе
6700     Перебор — for (FMobileProperty MobileProperty : GMobileRelevantMaterialProperties)
6702       Объявляет — EMaterialProperty MaterialProp = MobileProperty.Property;
6703       Объявляет — TArray<UMaterialExpression*> MPRefdExpressions;
6704       Если (GetExpressionsInPropertyChain(MaterialProp, MPRefdExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, bInRecurseIntoMaterialFunctions) == true)
6706         Цикл — for (int32 AddIdx = 0; AddIdx < MPRefdExpressions.Num(); AddIdx++)
6708           Вызывает TmpExpressions.Add(MPRefdExpressions[AddIdx])
6715   Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(ERHIFeatureLevel::ES3_1);
6717   Объявляет — bool bMobileUseVirtualTexturing = UseVirtualTexturing(ShaderPlatform);
6718   Если (bMobileUseVirtualTexturing || (InMobileCustomOutputExpressionTypesToQuery && InMobileCustomOutputExpressionTypesToQuery->Num() > 0))
6720     Объявляет — TArray<class UMaterialExpressionCustomOutput*> CustomOutputExpressions;
6721     Вызывает GetAllCustomOutputExpressions(CustomOutputExpressions)
6722     Перебор — for (UMaterialExpressionCustomOutput* Expression : CustomOutputExpressions)
6724       Если ((bMobileUseVirtualTexturing && Expression->IsA<UMaterialExpressionRuntimeVirtualTextureOutput>()) || (InMobileCustomOutputExpressionTypesToQuery && InMobileCustomOutputExpressionTypesToQuery->Contains(Expression->GetClass())))
6727         Объявляет — TSet<FExpressionInput*> ProcessedInputs;
6728         Вызывает RecursiveGetExpressionChain(Expression, ProcessedInputs, TmpExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, SF_NumFrequencies, MP_MAX, bInRecurseIntoMaterialFunctions)
6733 Иначе
6735   Цикл — for (int32 MPIdx = 0; MPIdx < MP_MAX; MPIdx++)
6737     Объявляет — EMaterialProperty MaterialProp = EMaterialProperty(MPIdx);
6738     Объявляет — TArray<UMaterialExpression*> MPRefdExpressions;
6739     Если (GetExpressionsInPropertyChain(MaterialProp, MPRefdExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, bInRecurseIntoMaterialFunctions) == true)
6741       Цикл — for (int32 AddIdx = 0; AddIdx < MPRefdExpressions.Num(); AddIdx++)
6743         Вызывает TmpExpressions.Add(MPRefdExpressions[AddIdx])
6748   Объявляет — TArray<class UMaterialExpressionCustomOutput*> CustomOutputExpressions;
6749   Вызывает GetAllCustomOutputExpressions(CustomOutputExpressions)
6750   Перебор — for (UMaterialExpressionCustomOutput* Expression : CustomOutputExpressions)
6752     Объявляет — TSet<FExpressionInput*> ProcessedInputs;
6753     Вызывает RecursiveGetExpressionChain(Expression, ProcessedInputs, TmpExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, SF_NumFrequencies, MP_MAX, bInRecurseIntoMaterialFunctions)
6757   Объявляет — TArray<class UMaterialExpressionFunctionOutput*> FunctionOutputExpressions;
6758   Вызывает GetAllFunctionOutputExpressions(FunctionOutputExpressions)
6759   Перебор — for (UMaterialExpressionFunctionOutput* Expression : FunctionOutputExpressions)
6761     Объявляет — TSet<FExpressionInput*> ProcessedInputs;
6762     Вызывает RecursiveGetExpressionChain(Expression, ProcessedInputs, TmpExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, SF_NumFrequencies, MP_MAX, bInRecurseIntoMaterialFunctions)
6767 Записывает в OutExpressions значение TmpExpressions.Array()
6769 Возвращает true
```

<a id="sym-1334005"></a>

## UMaterial::GetExpressionsInPropertyChain

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6773 · function

```
bool UMaterial::GetExpressionsInPropertyChain(EMaterialProperty InProperty,TArray<UMaterialExpression * > & OutExpressions,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality,ERHIShadingPath::Type InShadingPath,const bool bInRecurseIntoMaterialFunctions)
```

AST · строки 6773–6803

```
6777 Объявляет — TSet<UMaterialExpression*> TmpExpressions;
6778 Вызывает OutExpressions.Empty()
6779 Объявляет — FExpressionInput* StartingExpression = GetExpressionInputForProperty(InProperty);
6781 Если (StartingExpression == NULL)
6784   Возвращает false
6787 Объявляет — TSet<FExpressionInput*> ProcessedInputs;
6788 Если (StartingExpression->Expression)
6790   Вызывает ProcessedInputs.Add(StartingExpression)
6792   Объявляет — EShaderFrequency ShaderFrequency = SF_NumFrequencies;
6794   Если (!(InProperty == MP_MaterialAttributes || InProperty == MP_CustomOutput))
6796     Записывает в ShaderFrequency значение FMaterialAttributeDefinitionMap::GetShaderFrequency(InProperty)
6799   Вызывает RecursiveGetExpressionChain(StartingExpression->Expression, ProcessedInputs, TmpExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, ShaderFrequency, InProperty, bInRecurseIntoMaterialFunctions)
6801 Записывает в OutExpressions значение TmpExpressions.Array()
6802 Возвращает true
```

<a id="sym-1334006"></a>

## UMaterial::GetGroupSortPriority

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6805 · function

```
bool UMaterial::GetGroupSortPriority(const FString & InGroupName,int32 & OutSortPriority) const
```

AST · строки 6805–6821

```
6807 Объявляет — const UMaterialEditorOnlyData* LocalData = GetEditorOnlyData();
6808 Если (LocalData)
6810   Объявляет — const FParameterGroupData* ParameterGroupDataElement = LocalData->ParameterGroupData.FindByPredicate([&InGroupName](const FParameterGroupData& DataElement) { return InGroupName == DataElement.GroupName; });
6814   Если (ParameterGroupDataElement != nullptr)
6816     Записывает в OutSortPriority значение ParameterGroupDataElement->GroupSortPriority
6817     Возвращает true
6820 Возвращает false
```

<a id="sym-1334007"></a>

## UMaterial::GetGroupSortPriority::__anon2a9f60581702

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6811 · function

```
UMaterial::GetGroupSortPriority::__anon2a9f60581702(const FParameterGroupData& DataElement)
```

Лямбда AST · строки 6811–6813

```
6810 Захват лямбды — [&InGroupName]
6812 Возвращает InGroupName == DataElement.GroupName
```

<a id="sym-1334008"></a>

## UMaterial::GetTexturesInPropertyChain

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6823 · function

```
bool UMaterial::GetTexturesInPropertyChain(EMaterialProperty InProperty,TArray<UTexture * > & OutTextures,TArray<FName> * OutTextureParamNames,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality)
```

AST · строки 6823–6863

```
6827 Объявляет — TArray<UMaterialExpression*> ChainExpressions;
6828 Если (GetExpressionsInPropertyChain(InProperty, ChainExpressions, InStaticParameterSet, InFeatureLevel, InQuality) == true)
6831   Цикл — for (int32 ExpressionIdx = 0; ExpressionIdx < ChainExpressions.Num(); ExpressionIdx++)
6833     Объявляет — UMaterialExpression* MatExp = ChainExpressions[ExpressionIdx];
6834     Если (MatExp != NULL)
6837       Объявляет — UMaterialExpressionTextureBase* TextureSampleExp = Cast<UMaterialExpressionTextureBase>(MatExp);
6838       Если (TextureSampleExp != NULL)
6841         Если (TextureSampleExp->Texture != NULL)
6843           Вызывает OutTextures.Add(TextureSampleExp->Texture)
6846         Если (OutTextureParamNames != NULL)
6849           Объявляет — UMaterialExpressionTextureSampleParameter* TextureSampleParamExp = Cast<UMaterialExpressionTextureSampleParameter>(MatExp);
6850           Если (TextureSampleParamExp != NULL)
6852             Вызывает OutTextureParamNames->AddUnique(TextureSampleParamExp->ParameterName)
6859   Возвращает true
6862 Возвращает false
```

<a id="sym-1334009"></a>

## UMaterial::RecursiveGetExpressionChain

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6865 · function

```
bool UMaterial::RecursiveGetExpressionChain(UMaterialExpression * InExpression,TSet<FExpressionInput * > & InOutProcessedInputs,TSet<UMaterialExpression * > & OutExpressions,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality,ERHIShadingPath::Type InShadingPath,EShaderFrequency InShaderFrequency,EMaterialProperty InProperty,const bool bInRecurseIntoMaterialFunctions)
```

AST · строки 6865–7155

```
6870 Объявляет — using namespace MaterialImpl;
6872 Вызывает OutExpressions.Add(InExpression)
6873 Объявляет — TArray<FExpressionInput*, TInlineAllocator<8>> Inputs;
6874 Объявляет — TArray<EShaderFrequency, TInlineAllocator<8>> InputsFrequency;
6876 Объявляет — UMaterialExpressionFeatureLevelSwitch* FeatureLevelSwitchExp;
6877 Объявляет — UMaterialExpressionQualitySwitch* QualitySwitchExp;
6878 Объявляет — UMaterialExpressionShadingPathSwitch* ShadingPathSwitchExp;
6879 Объявляет — UMaterialExpressionMakeMaterialAttributes* MakeMaterialAttributesExp;
6880 Объявляет — UMaterialExpressionSetMaterialAttributes* SetMaterialAttributesExp;
6881 Объявляет — UMaterialExpressionShaderStageSwitch* ShaderStageSwitchExp;
6882 Объявляет — UMaterialExpressionNamedRerouteUsage* RerouteUsageExp;
6883 Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionCallExp;
6885 Объявляет — const bool bMobileOnly = InFeatureLevel <= ERHIFeatureLevel::ES3_1;
6888 Если (InFeatureLevel != ERHIFeatureLevel::Num && (FeatureLevelSwitchExp = Cast<UMaterialExpressionFeatureLevelSwitch>(InExpression)) != nullptr)
6890   Если (FeatureLevelSwitchExp->Inputs[InFeatureLevel].IsConnected())
6892     Вызывает Inputs.Add(&FeatureLevelSwitchExp->Inputs[InFeatureLevel])
6893     Вызывает InputsFrequency.Add(InShaderFrequency)
6895   Иначе
6897     Вызывает Inputs.Add(&FeatureLevelSwitchExp->Default)
6898     Вызывает InputsFrequency.Add(InShaderFrequency)
6901 Иначе
6901   Если (InQuality != EMaterialQualityLevel::Num && (QualitySwitchExp = Cast<UMaterialExpressionQualitySwitch>(InExpression)) != nullptr)
6903     Если (QualitySwitchExp->Inputs[InQuality].IsConnected())
6905       Вызывает Inputs.Add(&QualitySwitchExp->Inputs[InQuality])
6906       Вызывает InputsFrequency.Add(InShaderFrequency)
6908     Иначе
6910       Вызывает Inputs.Add(&QualitySwitchExp->Default)
6911       Вызывает InputsFrequency.Add(InShaderFrequency)
6914   Иначе
6914     Если (InShadingPath != ERHIShadingPath::Num && (ShadingPathSwitchExp = Cast<UMaterialExpressionShadingPathSwitch>(InExpression)) != nullptr)
6916       Если (ShadingPathSwitchExp->Inputs[InShadingPath].IsConnected())
6918         Вызывает Inputs.Add(&ShadingPathSwitchExp->Inputs[InShadingPath])
6919         Вызывает InputsFrequency.Add(InShaderFrequency)
6921       Иначе
6923         Вызывает Inputs.Add(&ShadingPathSwitchExp->Default)
6924         Вызывает InputsFrequency.Add(InShaderFrequency)
6927     Иначе
6927       Если (InShaderFrequency != SF_NumFrequencies && (ShaderStageSwitchExp = Cast<UMaterialExpressionShaderStageSwitch>(InExpression)) != nullptr)
6929         Если (UMaterialExpressionShaderStageSwitch::ShouldUsePixelShaderInput(InShaderFrequency))
6931           Вызывает Inputs.Add(&ShaderStageSwitchExp->PixelShader)
6932           Вызывает InputsFrequency.Add(InShaderFrequency)
6934         Иначе
6936           Вызывает Inputs.Add(&ShaderStageSwitchExp->VertexShader)
6937           Вызывает InputsFrequency.Add(InShaderFrequency)
6940       Иначе
6940         Если ((MakeMaterialAttributesExp = Cast<UMaterialExpressionMakeMaterialAttributes>(InExpression)) != nullptr)
6944           Если ((InProperty == MP_MAX) || (InProperty == MP_MaterialAttributes))
6947             Если (bMobileOnly)
6949               Перебор — for (FMobileProperty MobileProperty : GMobileRelevantMaterialProperties)
6951                 Объявляет — FExpressionInput* Input = MakeMaterialAttributesExp->GetExpressionInput(MobileProperty.Property);
6952                 Если (Input != nullptr)
6954                   Вызывает Inputs.Add(Input)
6955                   Вызывает InputsFrequency.Add(MobileProperty.Frequency)
6959             Иначе
6962               Вызывает Inputs.Empty(InExpression->CountInputs())
6963               Цикл — for (FExpressionInputIterator It{ InExpression }; It; ++It)
6965                 Вызывает Inputs.Push(It.Input)
6968               Вызывает InputsFrequency.Init(InShaderFrequency, Inputs.Num())
6971           Иначе
6974             Объявляет — FExpressionInput* Input = MakeMaterialAttributesExp->GetExpressionInput(InProperty);
6975             Если ((Input != nullptr) && (!bMobileOnly || IsPropertyRelevantForMobile(InProperty)))
6978               Вызывает Inputs.Add(Input)
6979               Вызывает InputsFrequency.Add(InShaderFrequency)
6983         Иначе
6983           Если ((SetMaterialAttributesExp = Cast<UMaterialExpressionSetMaterialAttributes>(InExpression)) != nullptr)
6985             Вызывает checkf(SetMaterialAttributesExp->GetInput(0) && (SetMaterialAttributesExp->GetInputValueType(0) == MCT_MaterialAttributes), TEXT("There must always be one input at least : the material attribute pin"))
6987             Вызывает Inputs.Add(SetMaterialAttributesExp->GetInput(0))
6988             Вызывает InputsFrequency.Add(InShaderFrequency)
6990             Объявляет — TArray<EMaterialProperty> AttributeProperties;
6991             Вызывает AttributeProperties.Reserve(SetMaterialAttributesExp->AttributeSetTypes.Num())
6992             Вызывает Algo::Transform(SetMaterialAttributesExp->AttributeSetTypes, AttributeProperties, [](const FGuid& InAttributeID) { return FMaterialAttributeDefinitionMap::GetProperty(InAttributeID); })
6996             Если ((InProperty == MP_MAX) || (InProperty == MP_MaterialAttributes))
6999               Если (bMobileOnly)
7001                 Перебор — for (FMobileProperty MobileProperty : GMobileRelevantMaterialProperties)
7003                   Объявляет — int32 FoundAttributeIndex = INDEX_NONE;
7004                   Если (AttributeProperties.Find(MobileProperty.Property, FoundAttributeIndex))
7006                     Объявляет — FExpressionInput* AttributeInput = SetMaterialAttributesExp->GetInput(FoundAttributeIndex + 1);
7007                     Вызывает Inputs.Add(AttributeInput)
7008                     Вызывает InputsFrequency.Add(MobileProperty.Frequency)
7012               Иначе
7015                 Вызывает Inputs.Empty(InExpression->CountInputs())
7016                 Цикл — for (FExpressionInputIterator It{ InExpression }; It; ++It)
7018                   Вызывает Inputs.Push(It.Input)
7020                 Вызывает InputsFrequency.Init(InShaderFrequency, Inputs.Num())
7023             Иначе
7026               Объявляет — int32 FoundAttributeIndex = INDEX_NONE;
7027               Если (AttributeProperties.Find(InProperty, FoundAttributeIndex))
7029                 Объявляет — FExpressionInput* AttributeInput = SetMaterialAttributesExp->GetInput(FoundAttributeIndex + 1);
7030                 Если ((AttributeInput != nullptr) && (!bMobileOnly || IsPropertyRelevantForMobile(InProperty)))
7033                   Вызывает Inputs.Add(AttributeInput)
7034                   Вызывает InputsFrequency.Add(InShaderFrequency)
7039           Иначе
7039             Если ((RerouteUsageExp = Cast<UMaterialExpressionNamedRerouteUsage>(InExpression)) != nullptr)
7042               Если (RerouteUsageExp->Declaration != nullptr)
7044                 Вызывает RecursiveGetExpressionChain(RerouteUsageExp->Declaration, InOutProcessedInputs, OutExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, InShaderFrequency, InProperty, bInRecurseIntoMaterialFunctions)
7047             Иначе
7047               Если (bInRecurseIntoMaterialFunctions && (MaterialFunctionCallExp = Cast<UMaterialExpressionMaterialFunctionCall>(InExpression)) != nullptr)
7054                 Объявляет — UMaterialFunctionInterface* MFI = MaterialFunctionCallExp->MaterialFunction.Get();
7055                 Если (MFI != nullptr)
7057                   Объявляет — TArray<FFunctionExpressionInput> FuncInputs;
7058                   Объявляет — TArray<FFunctionExpressionOutput> FuncOutputs;
7059                   Вызывает MFI->GetInputsAndOutputs(FuncInputs, FuncOutputs)
7062                   Перебор — for (FFunctionExpressionOutput& Out : FuncOutputs)
7064                     Если (Out.ExpressionOutput)
7066                       Вызывает Inputs.Add(&Out.ExpressionOutput->A)
7067                       Вызывает InputsFrequency.Add(InShaderFrequency)
7073                 Вызывает Inputs.Reserve(Inputs.Num() + InExpression->CountInputs())
7074                 Цикл — for (FExpressionInputIterator It{ InExpression }; It; ++It)
7076                   Вызывает Inputs.Push(It.Input)
7077                   Вызывает InputsFrequency.Push(InShaderFrequency)
7080               Иначе
7082                 Вызывает Inputs.Empty(InExpression->CountInputs())
7083                 Цикл — for (FExpressionInputIterator It{ InExpression }; It; ++It)
7085                   Вызывает Inputs.Push(It.Input)
7088                 Вызывает InputsFrequency.Init(InShaderFrequency, Inputs.Num())
7091 Вызывает check(Inputs.Num() == InputsFrequency.Num())
7093 Цикл — for (int32 InputIdx = 0; InputIdx < Inputs.Num(); InputIdx++)
7095   Объявляет — FExpressionInput* InnerInput = Inputs[InputIdx];
7096   Если (InnerInput != NULL)
7098     Если (!InOutProcessedInputs.Contains(InnerInput))
7100       Если (InnerInput->Expression)
7102         Объявляет — bool bProcessInput = true;
7103         Если (InStaticParameterSet != NULL)
7108           Объявляет — UMaterialExpressionStaticSwitchParameter* StaticSwitchExp = Cast<UMaterialExpressionStaticSwitchParameter>(InExpression);
7109           Если (StaticSwitchExp != NULL)
7111             Объявляет — bool bUseInputA = StaticSwitchExp->DefaultValue;
7112             Объявляет — FName StaticSwitchExpName = StaticSwitchExp->ParameterName;
7113             Цикл — for (int32 CheckIdx = 0; CheckIdx < InStaticParameterSet->StaticSwitchParameters.Num(); CheckIdx++)
7115               Объявляет — FStaticSwitchParameter& SwitchParam = InStaticParameterSet->StaticSwitchParameters[CheckIdx];
7116               Если (SwitchParam.ParameterInfo.Name == StaticSwitchExpName)
7119                 Если (SwitchParam.bOverride == true)
7121                   Записывает в bUseInputA значение SwitchParam.Value
7122                   Выходит из ближайшего цикла или switch — break;
7127             Если (bUseInputA == true)
7129               Если (InnerInput->Expression != StaticSwitchExp->A.Expression)
7131                 Записывает в bProcessInput значение false
7134             Иначе
7136               Если (InnerInput->Expression != StaticSwitchExp->B.Expression)
7138                 Записывает в bProcessInput значение false
7144         Если (bProcessInput == true)
7146           Вызывает InOutProcessedInputs.Add(InnerInput)
7147           Вызывает RecursiveGetExpressionChain(InnerInput->Expression, InOutProcessedInputs, OutExpressions, InStaticParameterSet, InFeatureLevel, InQuality, InShadingPath, InputsFrequency[InputIdx], InProperty, bInRecurseIntoMaterialFunctions)
7154 Возвращает true
```

<a id="sym-1334010"></a>

## UMaterial::RecursiveGetExpressionChain::__anon2a9f60581802

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 6992 · function

```
UMaterial::RecursiveGetExpressionChain::__anon2a9f60581802(const FGuid& InAttributeID)
```

Лямбда AST · строки 6992–6992

```
6992 Захват лямбды — []
6992 Возвращает FMaterialAttributeDefinitionMap::GetProperty(InAttributeID)
```

<a id="sym-1334011"></a>

## UMaterial::RecursiveUpdateRealtimePreview

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7159 · function

```
void UMaterial::RecursiveUpdateRealtimePreview(UMaterialExpression * InExpression,TArray<UMaterialExpression * > & InOutExpressionsToProcess)
```

AST · строки 7159–7208

```
7162 Вызывает InOutExpressionsToProcess.Remove(InExpression)
7164 Объявляет — bool bOldRealtimePreview = InExpression->bRealtimePreview;
7167 Записывает в InExpression->bRealtimePreview значение InExpression->NeedsRealtimePreview()
7169 Если ( InExpression->bRealtimePreview )
7171   Если ( InExpression->bRealtimePreview != bOldRealtimePreview )
7173     Записывает в InExpression->bNeedToUpdatePreview значение true
7176   Завершает вызов без значения
7180 Цикл — for (FExpressionInputIterator It{ InExpression }; It; ++It)
7182   Если (It.Input != NULL && It.Input->Expression != NULL)
7185     Если (InOutExpressionsToProcess.Find(It.Input->Expression) != INDEX_NONE)
7187       Вызывает RecursiveUpdateRealtimePreview(It.Input->Expression, InOutExpressionsToProcess)
7191     Если ( It.Input->Expression->bRealtimePreview )
7194       Записывает в InExpression->bRealtimePreview значение true
7195       Если ( InExpression->bRealtimePreview != bOldRealtimePreview )
7197         Записывает в InExpression->bNeedToUpdatePreview значение true
7199       Завершает вызов без значения
7204 Если ( InExpression->bRealtimePreview != bOldRealtimePreview )
7206   Записывает в InExpression->bNeedToUpdatePreview значение true
```

<a id="sym-1334012"></a>

## UMaterial::CompilePropertyEx

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7212 · function

```
int32 UMaterial::CompilePropertyEx(FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

AST · строки 7212–7274

```
7214 Объявляет — const EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(AttributeID);
7215 Объявляет — UMaterialEditorOnlyData* EditorOnly = GetEditorOnlyData();
7217 Если ( bUseMaterialAttributes && MP_DiffuseColor != Property && MP_SpecularColor != Property && MP_FrontMaterial != Property)
7219   Возвращает EditorOnly->MaterialAttributes.CompileWithDefault(Compiler, AttributeID)
7222 Выбор ветви — switch (Property)
7224   Ветка MP_Opacity
7224     Возвращает EditorOnly->Opacity.CompileWithDefault(Compiler, Property)
7225   Ветка MP_OpacityMask
7225     Возвращает EditorOnly->OpacityMask.CompileWithDefault(Compiler, Property)
7226   Ветка MP_Metallic
7226     Возвращает EditorOnly->Metallic.CompileWithDefault(Compiler, Property)
7227   Ветка MP_Specular
7227     Возвращает EditorOnly->Specular.CompileWithDefault(Compiler, Property)
7228   Ветка MP_Roughness
7228     Возвращает EditorOnly->Roughness.CompileWithDefault(Compiler, Property)
7229   Ветка MP_Anisotropy
7229     Возвращает EditorOnly->Anisotropy.CompileWithDefault(Compiler, Property)
7230   Ветка MP_CustomData0
7230     Возвращает EditorOnly->ClearCoat.CompileWithDefault(Compiler, Property)
7231   Ветка MP_CustomData1
7231     Возвращает EditorOnly->ClearCoatRoughness.CompileWithDefault(Compiler, Property)
7232   Ветка MP_AmbientOcclusion
7232     Возвращает EditorOnly->AmbientOcclusion.CompileWithDefault(Compiler, Property)
7233   Ветка MP_Refraction
7233     Возвращает EditorOnly->Refraction.CompileWithDefault(Compiler, Property)
7234   Ветка MP_EmissiveColor
7234     Возвращает EditorOnly->EmissiveColor.CompileWithDefault(Compiler, Property)
7235   Ветка MP_BaseColor
7235     Возвращает EditorOnly->BaseColor.CompileWithDefault(Compiler, Property)
7236   Ветка MP_SubsurfaceColor
7236     Возвращает EditorOnly->SubsurfaceColor.CompileWithDefault(Compiler, Property)
7237   Ветка MP_Tangent
7237     Возвращает EditorOnly->Tangent.CompileWithDefault(Compiler, Property)
7238   Ветка MP_WorldPositionOffset
7238     Возвращает EditorOnly->WorldPositionOffset.CompileWithDefault(Compiler, Property)
7239   Ветка MP_Displacement
7239     Возвращает EditorOnly->Displacement.CompileWithDefault(Compiler, Property)
7240   Ветка MP_PixelDepthOffset
7240     Возвращает EditorOnly->PixelDepthOffset.CompileWithDefault(Compiler, Property)
7241   Ветка MP_ShadingModel
7241     Возвращает EditorOnly->ShadingModelFromMaterialExpression.CompileWithDefault(Compiler, Property)
7242   Ветка MP_SurfaceThickness
7242     Возвращает EditorOnly->SurfaceThickness.CompileWithDefault(Compiler, Property)
7243   Ветка MP_FrontMaterial
7243     Возвращает EditorOnly->FrontMaterial.CompileWithDefault(Compiler, Property)
7245   Ветка MP_Normal
7248     Если (!this->bTangentSpaceNormal && EditorOnly->Normal.UseConstant)
7250       Возвращает Compiler->VertexNormal()
7252     Возвращает EditorOnly->Normal.CompileWithDefault(Compiler, Property)
7254   Ветка default
7255     Если (Property >= MP_CustomizedUVs0 && Property <= MP_CustomizedUVs7)
7257       Объявляет — const int32 TextureCoordinateIndex = Property - MP_CustomizedUVs0;
7259       Если (TextureCoordinateIndex < NumCustomizedUVs && EditorOnly->CustomizedUVs[TextureCoordinateIndex].Expression)
7261         Возвращает EditorOnly->CustomizedUVs[TextureCoordinateIndex].CompileWithDefault(Compiler, Property)
7263       Иначе
7266         Возвращает Compiler->TextureCoordinate(TextureCoordinateIndex, false, false)
7272 Вызывает check(0)
7273 Возвращает INDEX_NONE
```

<a id="sym-1334013"></a>

## UMaterial::ShouldForcePlanePreview

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7276 · function

```
bool UMaterial::ShouldForcePlanePreview()
```

AST с фрагментами · строки 7276–7288

```
7278 Объявляет — const USceneThumbnailInfoWithPrimitive* MaterialThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(ThumbnailInfo);
7279 Если (!MaterialThumbnailInfo)
7281   Записывает в MaterialThumbnailInfo значение USceneThumbnailInfoWithPrimitive::StaticClass()->GetDefaultObject<USceneThumbnailInfoWithPrimitive>()
7284 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bUsedWithNiagara = bUsedWithNiagaraSprites || bUsedWithNiagaraRibbons || bUsedWithNiagaraMeshParticles;
7286 Возвращает Super::ShouldForcePlanePreview() || IsUIMaterial() || (bUsedWithParticleSprites && !MaterialThumbnailInfo->bUserModifiedShape) || (bUsedWithNiagara && !MaterialThumbnailInfo->bUserModifiedShape)
7287 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1334014"></a>

## UMaterial::NotifyCompilationFinished

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7290 · function

```
void UMaterial::NotifyCompilationFinished(UMaterialInterface * Material)
```

AST · строки 7290–7293

```
7292 Вызывает UMaterial::OnMaterialCompilationFinished().Broadcast(Material)
```

<a id="sym-1334015"></a>

## UMaterial::ForceRecompileForRendering

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7295 · function

```
void UMaterial::ForceRecompileForRendering(EMaterialShaderPrecompileMode CompileMode)
```

AST · строки 7295–7299

```
7297 Вызывает UpdateCachedExpressionData()
7298 Вызывает CacheResourceShadersForRendering(false, CompileMode)
```

<a id="sym-1334016"></a>

## UMaterial::TryGetUsedTexturesInCookCache

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7302 · function

```
bool UMaterial::TryGetUsedTexturesInCookCache(TArray<TObjectPtr<UObject>> & OutTextures)
```

AST · строки 7302–7324

```
7304 Вызывает OutTextures.Empty()
7305 Объявляет — const FMaterialCachedExpressionData& UsedCachedData = GetCachedExpressionData();
7306 Объявляет — TArray<const FMaterialResource*, TInlineAllocator<4>> MatchedResources = GetCookedCacheMaterialResources();
7308 Перебор — for (const FMaterialResource* CurrentResource : MatchedResources)
7310   Объявляет — const FUniformExpressionSet& CurrentSet = CurrentResource->GetUniformExpressions();
7312   Цикл — for (int32 TypeIdx = 0; TypeIdx < NumMaterialTextureParameterTypes; ++TypeIdx)
7314     Цикл — for (int32 TextureIdx = 0; TextureIdx < CurrentSet.GetNumTextures((EMaterialTextureParameterType)TypeIdx); ++TextureIdx)
7316       Объявляет — const FMaterialTextureParameterInfo& Parameter = CurrentSet.GetTextureParameter((EMaterialTextureParameterType)TypeIdx, TextureIdx);
7317       Вызывает OutTextures.AddUnique(UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures[Parameter.TextureIndex])
7322 Объявляет — const bool bValidCompilationOutput = MatchedResources.Num() > 0;
7323 Возвращает bValidCompilationOutput
```

<a id="sym-1334017"></a>

## UMaterial::CheckInValidStateForCompilation

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7327 · function

```
bool UMaterial::CheckInValidStateForCompilation(class FMaterialCompiler * Compiler) const
```

AST · строки 7327–7352

```
7329 Объявляет — bool bSuccess = true;
7332 Перебор — for (const auto& Param : CachedExpressionData->ParameterExpressionsAndValues)
7334   Объявляет — const FString ParamName = Param.Key.ToString();
7335   Объявляет — const FMaterialCachedExpressionData::FParamExpressionsValues& ParameterExpressionsValues = Param.Value;
7336   Если (ParameterExpressionsValues.bHasDuplicatesWithDifferentValues)
7338     Записывает в bSuccess значение false
7339     Перебор — for (const auto& ExpressionsValues : ParameterExpressionsValues.ExpressionsValues)
7341       Объявляет — UMaterialExpression* Expression = ExpressionsValues.Get<0>();
7342       Объявляет — const FString& ParamValue = ExpressionsValues.Get<1>();
7344       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Parameter %s with default value %s from asset %s has duplicates with different default values."), *ParamName, *ParamValue, *Expression->GetAssetPathName());
7347       Вызывает Compiler->AppendExpressionError(Expression, *ErrorMessage)
7351 Возвращает bSuccess
```

<a id="sym-1334018"></a>

## UMaterial::OnMaterialCompilationFinished

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7355 · function

```
UMaterial::FMaterialCompilationFinished & UMaterial::OnMaterialCompilationFinished()
```

Границы Ctags · строки 7355–7358

```
7357 Возвращает MaterialCompilationFinishedEvent
```

<a id="sym-1334019"></a>

## UMaterial::AllMaterialsCacheResourceShadersForRendering

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7361 · function

```
void UMaterial::AllMaterialsCacheResourceShadersForRendering(bool bUpdateProgressDialog,bool bCacheAllRemainingShaders)
```

AST · строки 7361–7395

```
7363 Ветка препроцессора — #if WITH_EDITOR
7364   Объявляет — FScopedSlowTask SlowTask(100.f, NSLOCTEXT("Engine", "CacheMaterialShadersMessage", "Caching material shaders"), true);
7365   Если (bUpdateProgressDialog)
7367     Записывает в SlowTask.Visibility значение ESlowTaskVisibility::ForceVisible
7368     Вызывает SlowTask.MakeDialog()
7372 Объявляет — TArray<UObject*> MaterialArray;
7373 Вызывает GetObjectsOfClass(UMaterial::StaticClass(), MaterialArray, true, RF_ClassDefaultObject, EInternalObjectFlags::None)
7374 Объявляет — float TaskIncrement = (float)100.0f / MaterialArray.Num();
7377 Вызывает MaterialArray.Sort([](const UObject& L, const UObject& R) { return ((const UMaterial&)L).IsDefaultMaterial() > ((const UMaterial&)R).IsDefaultMaterial(); })
7382 Перебор — for (UObject* MaterialObj : MaterialArray)
7384   Объявляет — UMaterial* Material = (UMaterial*)MaterialObj;
7386   Вызывает Material->CacheResourceShadersForRendering(false, bCacheAllRemainingShaders ? EMaterialShaderPrecompileMode::Default : EMaterialShaderPrecompileMode::None)
7388   Ветка препроцессора — #if WITH_EDITOR
7389     Если (bUpdateProgressDialog)
7391       Вызывает SlowTask.EnterProgressFrame(TaskIncrement)
```

<a id="sym-1334020"></a>

## UMaterial::AllMaterialsCacheResourceShadersForRendering::__anon2a9f60581902

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7378 · function

```
UMaterial::AllMaterialsCacheResourceShadersForRendering::__anon2a9f60581902(const UObject& L, const UObject& R)
```

Лямбда AST · строки 7378–7380

```
7377 Захват лямбды — []
7379 Возвращает ((const UMaterial&)L).IsDefaultMaterial() > ((const UMaterial&)R).IsDefaultMaterial()
```

<a id="sym-1334021"></a>

## ListSceneColorMaterials

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7400 · function

```
void ListSceneColorMaterials()
```

AST · строки 7400–7426

```
7402 Объявляет — int32 NumSceneColorMaterials = 0;
7404 Вызывает UMaterialInterface::IterateOverActiveFeatureLevels([&](ERHIFeatureLevel::Type FeatureLevel) { FString FeatureLevelName; GetFeatureLevelName(FeatureLevel, FeatureLevelName); for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It) { UMaterialInterface* Mat = *It; const FMaterial* MatRes = Mat->GetRenderProxy()->GetMaterialNoFallback(FeatureLevel); if (MatRes && MatRes->RequiresSceneColorCopy_GameThread()) { UMaterial* BaseMat = Mat->GetMaterial(); UE_LOGF(LogConsoleResponse, Display, "[TransPass=%d][FeatureLevel=%ls] %ls", BaseMat ? (int32)BaseMat->TranslucencyPass : (int32)MTP_MAX, *FeatureLevelName, *Mat->GetPathName() ); NumSceneColorMaterials++; } } })
7425 Вызывает UE_LOGF(LogConsoleResponse,Display,"%d loaded materials read from scene color.",NumSceneColorMaterials)
```

<a id="sym-1334022"></a>

## ListSceneColorMaterials::__anon2a9f60581a02

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7405 · function

```
ListSceneColorMaterials::__anon2a9f60581a02(ERHIFeatureLevel::Type FeatureLevel)
```

Лямбда AST · строки 7405–7424

```
7404 Захват лямбды — [&]
7406 Объявляет — FString FeatureLevelName;
7407 Вызывает GetFeatureLevelName(FeatureLevel, FeatureLevelName)
7409 Цикл — for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
7411   Объявляет — UMaterialInterface* Mat = *It;
7412   Объявляет — const FMaterial* MatRes = Mat->GetRenderProxy()->GetMaterialNoFallback(FeatureLevel);
7413   Если (MatRes && MatRes->RequiresSceneColorCopy_GameThread())
7415     Объявляет — UMaterial* BaseMat = Mat->GetMaterial();
7416     Вызывает UE_LOGF(LogConsoleResponse, Display, "[TransPass=%d][FeatureLevel=%ls] %ls", BaseMat ? (int32)BaseMat->TranslucencyPass : (int32)MTP_MAX, *FeatureLevelName, *Mat->GetPathName() )
7421     Операция — NumSceneColorMaterials++
```

<a id="sym-1334023"></a>

## UMaterial::GetOpacityMaskClipValue

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7434 · function

```
float UMaterial::GetOpacityMaskClipValue() const
```

AST · строки 7434–7437

```
7436 Возвращает OpacityMaskClipValue
```

<a id="sym-1334024"></a>

## UMaterial::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7439 · function

```
bool UMaterial::GetCastDynamicShadowAsMasked() const
```

AST · строки 7439–7442

```
7441 Возвращает bCastDynamicShadowAsMasked
```

<a id="sym-1334025"></a>

## UMaterial::GetBlendMode

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7444 · function

```
EBlendMode UMaterial::GetBlendMode() const
```

AST · строки 7444–7466

```
7446 Если (EBlendMode(BlendMode) == BLEND_Masked)
7448   Если (bCanMaskedBeAssumedOpaque)
7450     Возвращает BLEND_Opaque
7452   Иначе
7454     Возвращает BLEND_Masked
7457 Иначе
7459   Если (GetShadingModels() == MSM_ThinTranslucent && !HasSubstrateFrontMaterialConnected() && Substrate::IsHiddenMaterialAssetConversionEnabled())
7462     Возвращает BLEND_TranslucentColoredTransmittance
7464   Возвращает BlendMode
```

<a id="sym-1334026"></a>

## UMaterial::GetShadingModels

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7468 · function

```
FMaterialShadingModelField UMaterial::GetShadingModels() const
```

AST · строки 7468–7489

```
7470 Выбор ветви — switch (MaterialDomain)
7472   Ветка MD_Surface
7473   Ветка MD_Volume
7474     Возвращает ShadingModels
7475   Ветка MD_DeferredDecal
7476   Ветка MD_RuntimeVirtualTexture
7477     Возвращает MSM_DefaultLit
7480   Ветка MD_PostProcess
7481   Ветка MD_LightFunction
7482   Ветка MD_UI
7483     Возвращает MSM_Unlit
7485   Ветка default
7486     Вызывает checkNoEntry()
7487     Возвращает MSM_Unlit
```

<a id="sym-1334027"></a>

## UMaterial::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7491 · function

```
bool UMaterial::IsShadingModelFromMaterialExpression() const
```

Результат определяет оператор == для левого операнда ShadingModel и правого операнда MSM_FromMaterialExpression.

AST · строки 7491–7494

```
7493 Возвращает ShadingModel == MSM_FromMaterialExpression
```

<a id="sym-1334028"></a>

## UMaterial::IsTwoSided

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7496 · function

```
bool UMaterial::IsTwoSided() const
```

Результат определяет оператор != для левого операнда TwoSided и правого операнда 0.

AST · строки 7496–7499

```
7498 Возвращает TwoSided != 0
```

<a id="sym-1334029"></a>

## UMaterial::IsThinSurface

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7501 · function

```
bool UMaterial::IsThinSurface() const
```

Результат определяет оператор != для левого операнда bIsThinSurface и правого операнда 0.

AST · строки 7501–7504

```
7503 Возвращает bIsThinSurface != 0
```

<a id="sym-1334030"></a>

## UMaterial::IsDitheredLODTransition

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7506 · function

```
bool UMaterial::IsDitheredLODTransition() const
```

Результат определяет оператор != для левого операнда DitheredLODTransition и правого операнда 0.

AST · строки 7506–7509

```
7508 Возвращает DitheredLODTransition != 0
```

<a id="sym-1334031"></a>

## UMaterial::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7511 · function

```
bool UMaterial::IsTranslucencyWritingCustomDepth() const
```

AST · строки 7511–7514

```
7513 Возвращает AllowTranslucentCustomDepthWrites != 0 && IsTranslucentBlendMode(GetBlendMode())
```

<a id="sym-1334032"></a>

## UMaterial::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7516 · function

```
bool UMaterial::IsTranslucencyWritingVelocity() const
```

AST · строки 7516–7519

```
7518 Возвращает bOutputTranslucentVelocity && IsTranslucentBlendMode(GetBlendMode())
```

<a id="sym-1334033"></a>

## UMaterial::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7521 · function

```
bool UMaterial::IsTranslucencyVelocityFromDepth() const
```

AST · строки 7521–7524

```
7523 Возвращает bIsTranslucencyVelocityFromDepth
```

<a id="sym-1334034"></a>

## UMaterial::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7526 · function

```
bool UMaterial::IsTranslucencyWritingFrontLayerTransparency() const
```

AST · строки 7526–7531

```
7528 Возвращает IsTranslucentBlendMode(GetBlendMode()) && (TranslucencyLightingMode == TLM_Surface || TranslucencyLightingMode == TLM_SurfacePerPixelLighting) && bAllowFrontLayerTranslucency
```

<a id="sym-1334035"></a>

## UMaterial::IsMasked

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7533 · function

```
bool UMaterial::IsMasked() const
```

AST · строки 7533–7536

```
7535 Возвращает IsMaskedBlendMode(GetBlendMode()) || (IsTranslucentOnlyBlendMode(GetBlendMode()) && GetCastDynamicShadowAsMasked())
```

<a id="sym-1334036"></a>

## UMaterial::IsDeferredDecal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7538 · function

```
bool UMaterial::IsDeferredDecal() const
```

Результат определяет оператор == для левого операнда MaterialDomain и правого операнда MD_DeferredDecal.

AST · строки 7538–7541

```
7540 Возвращает MaterialDomain == MD_DeferredDecal
```

<a id="sym-1334037"></a>

## UMaterial::IsUIMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7543 · function

```
bool UMaterial::IsUIMaterial() const
```

Результат определяет оператор == для левого операнда MaterialDomain и правого операнда MD_UI.

AST · строки 7543–7546

```
7545 Возвращает MaterialDomain == MD_UI
```

<a id="sym-1334038"></a>

## UMaterial::IsPostProcessMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7548 · function

```
bool UMaterial::IsPostProcessMaterial() const
```

Результат определяет оператор == для левого операнда MaterialDomain и правого операнда MD_PostProcess.

AST · строки 7548–7551

```
7550 Возвращает MaterialDomain == MD_PostProcess
```

<a id="sym-1334039"></a>

## UMaterial::IsLightFunctionMaterial

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7553 · function

```
bool UMaterial::IsLightFunctionMaterial() const
```

Результат определяет оператор == для левого операнда MaterialDomain и правого операнда MD_LightFunction.

AST · строки 7553–7556

```
7555 Возвращает MaterialDomain == MD_LightFunction
```

<a id="sym-1334040"></a>

## UMaterial::IsPostProcessMaterialOutputingAlpha

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7558 · function

```
bool UMaterial::IsPostProcessMaterialOutputingAlpha() const
```

AST · строки 7558–7561

```
7560 Возвращает UMaterial::IsPostProcessMaterial() && (BlendableOutputAlpha || BlendableLocation == BL_TranslucencyAfterDOF)
```

<a id="sym-1334041"></a>

## UMaterial::WritesToRuntimeVirtualTexture

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7563 · function

```
bool UMaterial::WritesToRuntimeVirtualTexture() const
```

AST · строки 7563–7566

```
7565 Возвращает GetCachedExpressionData().bHasRuntimeVirtualTextureOutput
```

<a id="sym-1334042"></a>

## UMaterial::HasMeshPaintTexture

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7568 · function

```
bool UMaterial::HasMeshPaintTexture() const
```

AST · строки 7568–7571

```
7570 Возвращает GetCachedExpressionData().bHasMeshPaintTexture
```

<a id="sym-1334043"></a>

## UMaterial::HasVertexInterpolator

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7573 · function

```
bool UMaterial::HasVertexInterpolator() const
```

AST · строки 7573–7576

```
7575 Возвращает GetCachedExpressionData().bHasVertexInterpolator
```

<a id="sym-1334044"></a>

## UMaterial::HasCustomizedUVs

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7578 · function

```
bool UMaterial::HasCustomizedUVs() const
```

AST · строки 7578–7581

```
7580 Возвращает GetCachedExpressionData().bHasCustomizedUVs
```

<a id="sym-1334045"></a>

## UMaterial::HasCustomPrimitiveData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7583 · function

```
bool UMaterial::HasCustomPrimitiveData() const
```

AST · строки 7583–7601

```
7585 Объявляет — const FMaterialCachedExpressionData& CachedData = GetCachedExpressionData();
7586 Перебор — for (int32 Index : CachedData.ScalarPrimitiveDataIndexValues)
7588   Если (Index != INDEX_NONE)
7590     Возвращает true
7593 Перебор — for (int32 Index : CachedData.VectorPrimitiveDataIndexValues)
7595   Если (Index != INDEX_NONE)
7597     Возвращает true
7600 Возвращает false
```

<a id="sym-1334046"></a>

## UMaterial::GetSubsurfaceProfile_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7603 · function

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfile_Internal() const
```

AST · строки 7603–7607

```
7605 Вызывает checkSlow(IsInGameThread())
7606 Возвращает SubsurfaceProfile
```

<a id="sym-1334047"></a>

## UMaterial::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7609 · function

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfileRoot_Internal() const
```

AST · строки 7609–7613

```
7611 Вызывает checkSlow(IsInGameThread())
7612 Возвращает SubsurfaceProfile
```

<a id="sym-1334048"></a>

## UMaterial::NumSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7615 · function

```
uint32 UMaterial::NumSubsurfaceProfileRoot_Internal() const
```

Возвращает результат SubsurfaceProfiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7615–7618

```
7617 Возвращает SubsurfaceProfiles.Num()
```

<a id="sym-1334049"></a>

## UMaterial::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7620 · function

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfileRoot_Internal(uint32 Index) const
```

AST · строки 7620–7625

```
7622 Вызывает checkSlow(IsInGameThread())
7623 Вызывает check(Index<uint32(SubsurfaceProfiles.Num()))
7624 Возвращает SubsurfaceProfiles[Index]
```

<a id="sym-1334050"></a>

## UMaterial::GetSubsurfaceProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7627 · function

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfileOverride_Internal() const
```

AST · строки 7627–7631

```
7629 Вызывает checkSlow(IsInGameThread())
7630 Возвращает nullptr
```

<a id="sym-1334051"></a>

## UMaterial::NumSpecularProfile_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7633 · function

```
uint32 UMaterial::NumSpecularProfile_Internal() const
```

Возвращает результат SpecularProfiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7633–7636

```
7635 Возвращает SpecularProfiles.Num()
```

<a id="sym-1334052"></a>

## UMaterial::GetSpecularProfile_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7638 · function

```
USpecularProfile * UMaterial::GetSpecularProfile_Internal(uint32 Index) const
```

AST · строки 7638–7643

```
7640 Вызывает checkSlow(IsInGameThread())
7641 Вызывает check(Index<uint32(SpecularProfiles.Num()))
7642 Возвращает SpecularProfiles[Index]
```

<a id="sym-1334053"></a>

## UMaterial::NumToonProfile_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7645 · function

```
uint32 UMaterial::NumToonProfile_Internal() const
```

Возвращает результат ToonProfiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7645–7648

```
7647 Возвращает ToonProfiles.Num()
```

<a id="sym-1334054"></a>

## UMaterial::GetToonProfile_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7650 · function

```
UToonProfile * UMaterial::GetToonProfile_Internal(uint32 Index) const
```

AST · строки 7650–7655

```
7652 Вызывает checkSlow(IsInGameThread())
7653 Вызывает check(Index<uint32(ToonProfiles.Num()))
7654 Возвращает ToonProfiles[Index]
```

<a id="sym-1334055"></a>

## UMaterial::GetNeuralProfile_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7657 · function

```
UNeuralProfile * UMaterial::GetNeuralProfile_Internal() const
```

AST · строки 7657–7661

```
7659 Вызывает checkSlow(IsInGameThread())
7660 Возвращает NeuralProfile
```

<a id="sym-1334056"></a>

## UMaterial::CastsRayTracedShadows

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7663 · function

```
bool UMaterial::CastsRayTracedShadows() const
```

AST · строки 7663–7666

```
7665 Возвращает bCastRayTracedShadows
```

<a id="sym-1334057"></a>

## UMaterial::IsTessellationEnabled

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7668 · function

```
bool UMaterial::IsTessellationEnabled() const
```

AST · строки 7668–7671

```
7670 Возвращает bEnableTessellation
```

<a id="sym-1334058"></a>

## UMaterial::GetDisplacementScaling

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7673 · function

```
FDisplacementScaling UMaterial::GetDisplacementScaling() const
```

AST · строки 7673–7676

```
7675 Возвращает DisplacementScaling
```

<a id="sym-1334059"></a>

## UMaterial::IsDisplacementFadeEnabled

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7678 · function

```
bool UMaterial::IsDisplacementFadeEnabled() const
```

AST · строки 7678–7681

```
7680 Возвращает bEnableDisplacementFade
```

<a id="sym-1334060"></a>

## UMaterial::GetDisplacementFadeRange

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7683 · function

```
FDisplacementFadeRange UMaterial::GetDisplacementFadeRange() const
```

AST · строки 7683–7686

```
7685 Возвращает DisplacementFadeRange
```

<a id="sym-1334061"></a>

## UMaterial::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7688 · function

```
float UMaterial::GetMaxWorldPositionOffsetDisplacement() const
```

AST · строки 7688–7691

```
7690 Возвращает MaxWorldPositionOffsetDisplacement
```

<a id="sym-1334062"></a>

## UMaterial::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7693 · function

```
bool UMaterial::ShouldAlwaysEvaluateWorldPositionOffset() const
```

AST · строки 7693–7696

```
7695 Возвращает bAlwaysEvaluateWorldPositionOffset
```

<a id="sym-1334063"></a>

## UMaterial::HasPixelAnimation

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7698 · function

```
bool UMaterial::HasPixelAnimation() const
```

AST · строки 7698–7701

```
7700 Возвращает bHasPixelAnimation
```

<a id="sym-1334064"></a>

## UMaterial::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7703 · function

```
bool UMaterial::HasSubstrateRoughnessTracking() const
```

AST · строки 7703–7706

```
7705 Возвращает bSubstrateRoughnessTracking
```

<a id="sym-1334065"></a>

## UMaterial::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7708 · function

```
bool UMaterial::IsCompatibleWithLumenCardSharing() const
```

AST · строки 7708–7711

```
7710 Возвращает bCompatibleWithLumenCardSharing
```

<a id="sym-1334066"></a>

## UMaterial::IsMobileSeparateTranslucencyEnabled

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7713 · function

```
bool UMaterial::IsMobileSeparateTranslucencyEnabled() const
```

AST · строки 7713–7716

```
7715 Возвращает bEnableMobileSeparateTranslucency && !IsUIMaterial() && !IsDeferredDecal()
```

<a id="sym-1334067"></a>

## UMaterial::SetShadingModel

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7718 · function

```
void UMaterial::SetShadingModel(EMaterialShadingModel NewModel)
```

AST · строки 7718–7723

```
7720 Вызывает ensure(ShadingModel < MSM_NUM)
7721 Записывает в ShadingModel значение NewModel
7722 Записывает в ShadingModels значение FMaterialShadingModelField(ShadingModel)
```

<a id="sym-1334068"></a>

## UMaterial::IsPropertySupported

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7726 · function

```
bool UMaterial::IsPropertySupported(EMaterialProperty InProperty) const
```

AST · строки 7726–7758

```
7728 Объявляет — bool bSupported = true;
7730 Если (Substrate::IsSubstrateEnabled() && !Substrate::IsHiddenMaterialAssetConversionEnabled())
7732   Записывает в bSupported значение false
7733   Выбор ветви — switch (InProperty)
7735     Ветка MP_Refraction
7736     Ветка MP_Opacity
7737     Ветка MP_OpacityMask
7738     Ветка MP_AmbientOcclusion
7739     Ветка MP_WorldPositionOffset
7740     Ветка MP_Displacement
7741     Ветка MP_PixelDepthOffset
7742     Ветка MP_SurfaceThickness
7743     Ветка MP_FrontMaterial
7744       Записывает в bSupported значение true
7745       Выходит из ближайшего цикла или switch — break;
7746     Ветка MP_MaterialAttributes
7747       Записывает в bSupported значение bUseMaterialAttributes
7748       Выходит из ближайшего цикла или switch — break;
7751   Если (InProperty >= MP_CustomizedUVs0 && InProperty <= MP_CustomizedUVs7)
7754     Записывает в bSupported значение bUseMaterialAttributes || (InProperty - MP_CustomizedUVs0) < NumCustomizedUVs
7757 Возвращает bSupported
```

<a id="sym-1334069"></a>

## UMaterial::IsPropertyRelevantForMobile

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7760 · function

```
bool UMaterial::IsPropertyRelevantForMobile(EMaterialProperty InProperty)
```

AST · строки 7760–7772

```
7762 Объявляет — using namespace MaterialImpl;
7764 Перебор — for (FMobileProperty MobileProperty : GMobileRelevantMaterialProperties)
7766   Если (MobileProperty.Property == InProperty)
7768     Возвращает true
7771 Возвращает false
```

<a id="sym-1334070"></a>

## IsPropertyActive_Internal

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 7774 · function

```
bool IsPropertyActive_Internal(EMaterialProperty InProperty,EMaterialDomain Domain,EBlendMode BlendMode,FMaterialShadingModelField ShadingModels,ETranslucencyLightingMode TranslucencyLightingMode,ERefractionMode RefractionMethod,bool bIsTessellationEnabled,bool bBlendableOutputAlpha,bool bUsesDistortion,bool bUsesShadingModelFromMaterialExpression,bool bIsTranslucencyWritingVelocity,bool bIsThinSurface,bool bIsSupported,bool bFrontMaterialIsConnected)
```

AST · строки 7774–8054

```
7789 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
7790 Объявляет — const bool bSubstrateHiddenConversion = Substrate::IsHiddenMaterialAssetConversionEnabled();
7791 Объявляет — const bool bShowAsSubstrate = bSubstrateEnabled && (!bSubstrateHiddenConversion || bFrontMaterialIsConnected);
7793 Если (bSubstrateEnabled && bSubstrateHiddenConversion && InProperty == MP_FrontMaterial)
7795   Возвращает true
7798 Объявляет — const bool bSubstrateOpacityOverrideAllowed = BlendMode == BLEND_AlphaComposite;
7800 Если (Domain == MD_PostProcess)
7802   Если (bShowAsSubstrate)
7804     Возвращает InProperty == MP_FrontMaterial || (InProperty == MP_Opacity && bSubstrateOpacityOverrideAllowed)
7806   Иначе
7808     Возвращает InProperty == MP_EmissiveColor || (bBlendableOutputAlpha && InProperty == MP_Opacity)
7811 Иначе
7811   Если (Domain == MD_LightFunction)
7814     Если (bShowAsSubstrate)
7816       Возвращает InProperty == MP_FrontMaterial
7818     Иначе
7820       Возвращает InProperty == MP_EmissiveColor
7823   Иначе
7823     Если (Domain == MD_DeferredDecal)
7825       Если (bShowAsSubstrate)
7827         Возвращает InProperty == MP_FrontMaterial || InProperty == MP_WorldPositionOffset || InProperty == MP_AmbientOcclusion || (InProperty == MP_Opacity && bSubstrateOpacityOverrideAllowed)
7832       Иначе
7832         Если (InProperty >= MP_CustomizedUVs0 && InProperty <= MP_CustomizedUVs7)
7834           Возвращает true
7836         Иначе
7836           Если (InProperty == MP_MaterialAttributes)
7839             Возвращает true
7841           Иначе
7841             Если (InProperty == MP_WorldPositionOffset)
7844               Возвращает true
7847       Если (BlendMode == BLEND_Translucent)
7849         Возвращает InProperty == MP_EmissiveColor || InProperty == MP_Normal || InProperty == MP_Metallic || InProperty == MP_Specular || InProperty == MP_BaseColor || InProperty == MP_Roughness || InProperty == MP_Opacity || InProperty == MP_AmbientOcclusion
7858       Иначе
7858         Если (BlendMode == BLEND_AlphaComposite)
7861           Возвращает InProperty == MP_EmissiveColor || InProperty == MP_Metallic || InProperty == MP_Specular || InProperty == MP_BaseColor || InProperty == MP_Roughness || InProperty == MP_Opacity
7868         Иначе
7868           Если (BlendMode == BLEND_Modulate)
7870             Возвращает InProperty == MP_EmissiveColor || InProperty == MP_Normal || InProperty == MP_Metallic || InProperty == MP_Specular || InProperty == MP_BaseColor || InProperty == MP_Roughness || InProperty == MP_Opacity
7878           Иначе
7880             Возвращает false
7883     Иначе
7883       Если (Domain == MD_Volume)
7885         Если (bShowAsSubstrate)
7887           Возвращает InProperty == MP_FrontMaterial
7889         Возвращает InProperty == MP_EmissiveColor || InProperty == MP_SubsurfaceColor || InProperty == MP_BaseColor || InProperty == MP_AmbientOcclusion
7894       Иначе
7894         Если (Domain == MD_UI)
7896           Если (bShowAsSubstrate)
7898             Возвращает InProperty == MP_FrontMaterial || (InProperty == MP_WorldPositionOffset) || (InProperty == MP_OpacityMask && IsMaskedBlendMode(BlendMode)) || (InProperty == MP_Opacity && bSubstrateOpacityOverrideAllowed) || (InProperty >= MP_CustomizedUVs0 && InProperty <= MP_CustomizedUVs7)
7904           Иначе
7906             Возвращает InProperty == MP_EmissiveColor || (InProperty == MP_WorldPositionOffset) || (InProperty == MP_OpacityMask && IsMaskedBlendMode(BlendMode)) || (InProperty == MP_Opacity && IsTranslucentBlendMode(BlendMode) && BlendMode != BLEND_Modulate) || (InProperty >= MP_CustomizedUVs0 && InProperty <= MP_CustomizedUVs7)
7916 Объявляет — const bool bIsTranslucentBlendMode = IsTranslucentBlendMode(BlendMode);
7917 Объявляет — const bool bIsNonDirectionalTranslucencyLightingMode = TranslucencyLightingMode == TLM_VolumetricNonDirectional || TranslucencyLightingMode == TLM_VolumetricPerVertexNonDirectional;
7918 Объявляет — const bool bIsVolumetricTranslucencyLightingMode = TranslucencyLightingMode == TLM_VolumetricNonDirectional || TranslucencyLightingMode == TLM_VolumetricDirectional || TranslucencyLightingMode == TLM_VolumetricPerVertexNonDirectional || TranslucencyLightingMode == TLM_VolumetricPerVertexDirectional;
7923 Объявляет — bool Active = true;
7925 Если (bShowAsSubstrate)
7927   Записывает в Active значение false
7928   Если (bIsSupported)
7930     Выбор ветви — switch (InProperty)
7932       Ветка MP_Refraction
7933         Записывает в Active значение (bIsTranslucentBlendMode && !IsAlphaHoldoutBlendMode(BlendMode) && !IsModulateBlendMode(BlendMode) && bUsesDistortion && RefractionMethod != RM_IndexOfRefractionFromF0) || ShadingModels.HasShadingModel(MSM_SingleLayerWater)
7934         Выходит из ближайшего цикла или switch — break;
7935       Ветка MP_Opacity
7937         Записывает в Active значение bSubstrateOpacityOverrideAllowed
7938         Выходит из ближайшего цикла или switch — break;
7939       Ветка MP_OpacityMask
7940         Записывает в Active значение IsMaskedBlendMode(BlendMode)
7941         Выходит из ближайшего цикла или switch — break;
7942       Ветка MP_AmbientOcclusion
7943         Записывает в Active значение ShadingModels.IsLit()
7944         Выходит из ближайшего цикла или switch — break;
7945       Ветка MP_WorldPositionOffset
7946         Записывает в Active значение true
7947         Выходит из ближайшего цикла или switch — break;
7948       Ветка MP_Displacement
7949         Записывает в Active значение bIsTessellationEnabled
7950         Выходит из ближайшего цикла или switch — break;
7951       Ветка MP_PixelDepthOffset
7952         Записывает в Active значение (!bIsTranslucentBlendMode) || (bIsTranslucencyWritingVelocity)
7953         Выходит из ближайшего цикла или switch — break;
7954       Ветка MP_SurfaceThickness
7955         Записывает в Active значение bIsThinSurface
7956         Выходит из ближайшего цикла или switch — break;
7957       Ветка MP_FrontMaterial
7958         Записывает в Active значение true
7959         Выходит из ближайшего цикла или switch — break;
7960       Ветка MP_MaterialAttributes
7961         Записывает в Active значение true
7962         Выходит из ближайшего цикла или switch — break;
7965     Если (InProperty >= MP_CustomizedUVs0 && InProperty <= MP_CustomizedUVs7)
7967       Записывает в Active значение true
7971 Иначе
7973   Выбор ветви — switch (InProperty)
7975     Ветка MP_DiffuseColor
7976     Ветка MP_SpecularColor
7977       Записывает в Active значение false
7978       Выходит из ближайшего цикла или switch — break;
7979     Ветка MP_Refraction
7980       Записывает в Active значение (bIsTranslucentBlendMode && !IsAlphaHoldoutBlendMode(BlendMode) && !IsModulateBlendMode(BlendMode) && bUsesDistortion && RefractionMethod != RM_IndexOfRefractionFromF0) || ShadingModels.HasShadingModel(MSM_SingleLayerWater)
7981       Выходит из ближайшего цикла или switch — break;
7982     Ветка MP_Opacity
7983       Записывает в Active значение (bIsTranslucentBlendMode && !IsModulateBlendMode(BlendMode)) || ShadingModels.HasShadingModel(MSM_SingleLayerWater)
7984       Если (IsSubsurfaceShadingModel(ShadingModels))
7986         Записывает в Active значение true
7988       Выходит из ближайшего цикла или switch — break;
7989     Ветка MP_OpacityMask
7990       Записывает в Active значение IsMaskedBlendMode(BlendMode)
7991       Выходит из ближайшего цикла или switch — break;
7992     Ветка MP_BaseColor
7993     Ветка MP_AmbientOcclusion
7994       Записывает в Active значение ShadingModels.IsLit()
7995       Выходит из ближайшего цикла или switch — break;
7996     Ветка MP_Specular
7997     Ветка MP_Roughness
7998       Записывает в Active значение ShadingModels.IsLit() && (!bIsTranslucentBlendMode || !bIsVolumetricTranslucencyLightingMode)
7999       Выходит из ближайшего цикла или switch — break;
8000     Ветка MP_Anisotropy
8001       Записывает в Active значение ShadingModels.HasAnyShadingModel({ MSM_DefaultLit, MSM_ClearCoat }) && (!bIsTranslucentBlendMode || !bIsVolumetricTranslucencyLightingMode)
8002       Выходит из ближайшего цикла или switch — break;
8003     Ветка MP_Metallic
8005       Записывает в Active значение ShadingModels.IsLit() && (!bIsTranslucentBlendMode || !bIsVolumetricTranslucencyLightingMode)
8006       Выходит из ближайшего цикла или switch — break;
8007     Ветка MP_Normal
8008       Записывает в Active значение (ShadingModels.IsLit() && (!bIsTranslucentBlendMode || !bIsNonDirectionalTranslucencyLightingMode)) || bUsesDistortion
8009       Выходит из ближайшего цикла или switch — break;
8010     Ветка MP_Tangent
8011       Записывает в Active значение ShadingModels.HasAnyShadingModel({ MSM_DefaultLit, MSM_ClearCoat }) && (!bIsTranslucentBlendMode || !bIsVolumetricTranslucencyLightingMode)
8012       Выходит из ближайшего цикла или switch — break;
8013     Ветка MP_SubsurfaceColor
8014       Записывает в Active значение ShadingModels.HasAnyShadingModel({ MSM_Subsurface, MSM_PreintegratedSkin, MSM_TwoSidedFoliage, MSM_Cloth })
8015       Выходит из ближайшего цикла или switch — break;
8016     Ветка MP_CustomData0
8017       Записывает в Active значение ShadingModels.HasAnyShadingModel({ MSM_ClearCoat, MSM_Hair, MSM_Cloth, MSM_Eye, MSM_SubsurfaceProfile })
8018       Выходит из ближайшего цикла или switch — break;
8019     Ветка MP_CustomData1
8020       Записывает в Active значение ShadingModels.HasAnyShadingModel({ MSM_ClearCoat, MSM_Eye })
8021       Выходит из ближайшего цикла или switch — break;
8022     Ветка MP_EmissiveColor
8025       Записывает в Active значение !IsAlphaHoldoutBlendMode(BlendMode)
8026       Выходит из ближайшего цикла или switch — break;
8027     Ветка MP_WorldPositionOffset
8028       Записывает в Active значение true
8029       Выходит из ближайшего цикла или switch — break;
8030     Ветка MP_Displacement
8031       Записывает в Active значение bIsTessellationEnabled
8032       Выходит из ближайшего цикла или switch — break;
8033     Ветка MP_PixelDepthOffset
8034       Записывает в Active значение (!bIsTranslucentBlendMode) || (bIsTranslucencyWritingVelocity)
8035       Выходит из ближайшего цикла или switch — break;
8036     Ветка MP_ShadingModel
8037       Записывает в Active значение bUsesShadingModelFromMaterialExpression
8038       Выходит из ближайшего цикла или switch — break;
8039     Ветка MP_SurfaceThickness
8040       Записывает в Active значение false
8041       Выходит из ближайшего цикла или switch — break;
8042     Ветка MP_FrontMaterial
8044       Записывает в Active значение bSubstrateHiddenConversion
8045       Выходит из ближайшего цикла или switch — break;
8047     Ветка MP_MaterialAttributes
8048     Ветка default
8049       Записывает в Active значение true
8050       Выходит из ближайшего цикла или switch — break;
8053 Возвращает Active
```

<a id="sym-1334071"></a>

## UMaterial::IsPropertyActive

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8056 · function

```
bool UMaterial::IsPropertyActive(EMaterialProperty InProperty) const
```

Возвращает результат IsPropertyActiveInDerived с аргументами InProperty, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8056–8059

```
8058 Возвращает IsPropertyActiveInDerived(InProperty, this)
```

<a id="sym-1334072"></a>

## UMaterial::IsPropertyActiveInEditor

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8062 · function

```
bool UMaterial::IsPropertyActiveInEditor(EMaterialProperty InProperty) const
```

AST · строки 8062–8080

```
8066 Возвращает IsPropertyActive_Internal(InProperty, MaterialDomain, BlendMode, ShadingModels, TranslucencyLightingMode, RefractionMethod, IsTessellationEnabled(), IsPostProcessMaterialOutputingAlpha(), bUsesDistortion, IsShadingModelFromMaterialExpression(), IsTranslucencyWritingVelocity(), IsThinSurface(), IsPropertySupported(InProperty), GetEditorOnlyData()->FrontMaterial.IsConnected())
```

<a id="sym-1334073"></a>

## UMaterial::IsPropertyActiveInDerived

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8083 · function

```
bool UMaterial::IsPropertyActiveInDerived(EMaterialProperty InProperty,const UMaterialInterface * DerivedMaterial) const
```

AST · строки 8083–8110

```
8085 Объявляет — bool bFrontMaterialConnected = false;
8086 Ветка препроцессора — #if WITH_EDITOR
8087   Если (!bUseMaterialAttributes)
8091     Вызывает ensureMsgf(!(GetEditorOnlyData()->Refraction.IsConnected() && !GetCachedExpressionData().IsPropertyConnected(MP_Refraction)), TEXT("GetCachedExpressionData() says refraction isn't connected, but GetEditorOnlyData() says it is"))
8094   Записывает в bFrontMaterialConnected значение GetEditorOnlyData()->FrontMaterial.IsConnected()
8096 Возвращает IsPropertyActive_Internal(InProperty, MaterialDomain, DerivedMaterial->GetBlendMode(), DerivedMaterial->GetShadingModels(), TranslucencyLightingMode, RefractionMethod, DerivedMaterial->IsTessellationEnabled(), IsPostProcessMaterialOutputingAlpha(), bUsesDistortion, DerivedMaterial->IsShadingModelFromMaterialExpression(), IsTranslucencyWritingVelocity(), IsThinSurface(), IsPropertySupported(InProperty), bFrontMaterialConnected)
```

<a id="sym-1334074"></a>

## UMaterial::FlipExpressionPositions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8113 · function

```
void UMaterial::FlipExpressionPositions(TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,TConstArrayView<TObjectPtr<UMaterialExpressionComment>> Comments,bool bScaleCoords,UMaterial * InMaterial)
```

AST · строки 8113–8142

```
8116 Объявляет — const float PosScaling = bScaleCoords ? 1.25f : 1.0f;
8118 Если (InMaterial)
8120   Записывает в InMaterial->EditorX значение -InMaterial->EditorX
8122 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < Expressions.Num(); ExpressionIndex++)
8124   Объявляет — UMaterialExpression* Expression = Expressions[ExpressionIndex];
8125   Если (Expression)
8127     Записывает в Expression->MaterialExpressionEditorX значение -Expression->MaterialExpressionEditorX * PosScaling
8128     Обновляет Expression->MaterialExpressionEditorY операцией *= с PosScaling
8131 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < Comments.Num(); ExpressionIndex++)
8133   Объявляет — UMaterialExpressionComment* Comment = Comments[ExpressionIndex];
8134   Если (Comment)
8136     Записывает в Comment->MaterialExpressionEditorX значение (-Comment->MaterialExpressionEditorX - Comment->SizeX) * PosScaling
8137     Обновляет Comment->MaterialExpressionEditorY операцией *= с PosScaling
8138     Обновляет Comment->SizeX операцией *= с PosScaling
8139     Обновляет Comment->SizeY операцией *= с PosScaling
```

<a id="sym-1334075"></a>

## UMaterial::FixCommentPositions

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8144 · function

```
void UMaterial::FixCommentPositions(TConstArrayView<TObjectPtr<UMaterialExpressionComment>> Comments)
```

AST · строки 8144–8154

```
8147 Объявляет — const float SizeScaling = 0.2f;
8149 Цикл — for (int32 Index = 0; Index < Comments.Num(); Index++)
8151   Объявляет — UMaterialExpressionComment* Comment = Comments[Index];
8152   Обновляет Comment->MaterialExpressionEditorX операцией -= с Comment->SizeX * SizeScaling
```

<a id="sym-1334076"></a>

## UMaterial::HasFlippedCoordinates

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8156 · function

```
bool UMaterial::HasFlippedCoordinates()
```

AST · строки 8156–8180

```
8158 Объявляет — uint32 ReversedInputCount = 0;
8159 Объявляет — uint32 StandardInputCount = 0;
8162 Цикл — for (int32 InputIndex = 0; InputIndex < MP_MAX; InputIndex++)
8164   Объявляет — FExpressionInput* Input = GetExpressionInputForProperty((EMaterialProperty)InputIndex);
8165   Если (Input && Input->Expression)
8167     Если (Input->Expression->MaterialExpressionEditorX > EditorX)
8169       Операция — ++ReversedInputCount
8171     Иначе
8173       Операция — ++StandardInputCount
8179 Возвращает ReversedInputCount > StandardInputCount
```

<a id="sym-1334077"></a>

## UMaterial::FixFeatureLevelNodesForSM6

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8182 · function

```
bool UMaterial::FixFeatureLevelNodesForSM6(TArray<UMaterialExpression * > const & InExpressions)
```

AST · строки 8182–8202

```
8184 Объявляет — bool bRequiredChange = false;
8185 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < InExpressions.Num(); ExpressionIndex++)
8187   Объявляет — UMaterialExpressionFeatureLevelSwitch* Expression = Cast<UMaterialExpressionFeatureLevelSwitch>(InExpressions[ExpressionIndex]);
8188   Если (Expression != nullptr)
8190     Объявляет — FExpressionInput const& ExpressionSM5 = Expression->Inputs[ERHIFeatureLevel::SM5];
8191     Объявляет — FExpressionInput& ExpressionSM6 = Expression->Inputs[ERHIFeatureLevel::SM6];
8193     Если (ExpressionSM5.IsConnected() && !ExpressionSM6.IsConnected())
8195       Вызывает ExpressionSM6.Connect(ExpressionSM5.OutputIndex, ExpressionSM5.Expression)
8196       Записывает в bRequiredChange значение true
8201 Возвращает bRequiredChange
```

<a id="sym-1334078"></a>

## UMaterial::GetLightingGuidChain

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8206 · function

```
void UMaterial::GetLightingGuidChain(bool bIncludeTextures,TArray<FGuid> & OutGuids) const
```

AST · строки 8206–8217

```
8208 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8209   Если (bIncludeTextures)
8211     Вызывает OutGuids.Append(ReferencedTextureGuids)
8214   Вызывает OutGuids.Add(StateId)
8215   Вызывает Super::GetLightingGuidChain(bIncludeTextures, OutGuids)
```

<a id="sym-1334079"></a>

## UMaterial::ComputeAllStateCRC

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8220 · function

```
uint32 UMaterial::ComputeAllStateCRC() const
```

AST · строки 8220–8226

```
8222 Объявляет — uint32 CRC = Super::ComputeAllStateCRC();
8224 Записывает в CRC значение FCrc::TypeCrc32(StateId, CRC)
8225 Возвращает CRC
```

<a id="sym-1334080"></a>

## UMaterial::IsRefractionPinPluggedIn

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8228 · function

```
bool UMaterial::IsRefractionPinPluggedIn(const UMaterialEditorOnlyData * EditorOnly)
```

AST · строки 8228–8273

```
8231 Если (EditorOnly->Refraction.Expression || (EditorOnly->Refraction.UseConstant && FMath::Abs(EditorOnly->Refraction.Constant - 1.0f) >= UE_KINDA_SMALL_NUMBER))
8234   Возвращает true
8238 Если (EditorOnly->MaterialAttributes.Expression)
8247   Объявляет — TArray<UMaterialExpressionMakeMaterialAttributes*> MakeAttributeExpressions;
8248   Вызывает GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionMakeMaterialAttributes>(MakeAttributeExpressions)
8249   Перебор — for (UMaterialExpressionMakeMaterialAttributes* MakeAttributeExpression : MakeAttributeExpressions)
8251     Если (MakeAttributeExpression && MakeAttributeExpression->Refraction.Expression)
8253       Возвращает true
8257   Объявляет — TArray<UMaterialExpressionSetMaterialAttributes*> SetMaterialAttributesExpressions;
8258   Вызывает GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionSetMaterialAttributes>(SetMaterialAttributesExpressions)
8259   Перебор — for (UMaterialExpressionSetMaterialAttributes* SetMaterialAttributesExpression : SetMaterialAttributesExpressions)
8261     Цикл — for (int32 InputIndex = 0; InputIndex < SetMaterialAttributesExpression->Inputs.Num(); InputIndex++)
8263       Объявляет — FName InputName = SetMaterialAttributesExpression->GetInputName(InputIndex);
8264       Если (InputName == TEXT("Refraction"))
8266         Возвращает true
8272 Возвращает false
```

<a id="sym-1334081"></a>

## UMaterialEditorOnlyData::UMaterialEditorOnlyData

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8276 · function

```
UMaterialEditorOnlyData::UMaterialEditorOnlyData()
```

AST · строки 8276–8298

```
8278 Записывает в BaseColor.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_BaseColor)
8279 Записывает в Metallic.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Metallic).X
8280 Записывает в Specular.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Specular).X
8281 Записывает в Roughness.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Roughness).X
8282 Записывает в Anisotropy.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Anisotropy).X
8283 Записывает в Normal.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Normal)
8284 Записывает в Tangent.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Tangent)
8285 Записывает в EmissiveColor.Constant значение FLinearColor(FMaterialAttributeDefinitionMap::GetDefaultValue(MP_EmissiveColor))
8286 Записывает в Opacity.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Opacity).X
8287 Записывает в OpacityMask.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_OpacityMask).X
8288 Записывает в WorldPositionOffset.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_WorldPositionOffset)
8289 Записывает в Displacement.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Displacement).X
8290 Записывает в SubsurfaceColor.Constant значение FLinearColor(FMaterialAttributeDefinitionMap::GetDefaultValue(MP_SubsurfaceColor))
8291 Записывает в ClearCoat.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_CustomData0).X
8292 Записывает в ClearCoatRoughness.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_CustomData1).X
8293 Записывает в AmbientOcclusion.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_AmbientOcclusion).X
8294 Записывает в Refraction.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Refraction).X
8295 Записывает в SurfaceThickness.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_SurfaceThickness).X
8296 Записывает в SubstrateConversionVersion значение GetSubstrateInvalidVersion()
8297 Записывает в SubstrateVersion значение GetSubstrateInvalidVersion()
```

<a id="sym-1334082"></a>

## UMaterialEditorOnlyData::ResetSubstrateConversionVersion

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8300 · function

```
void UMaterialEditorOnlyData::ResetSubstrateConversionVersion()
```

AST с фрагментами · строки 8300–8308

```
8302 Ветка препроцессора — #if WITH_EDITOR
8303   Если (ShouldAllowSubstrateReset(this))
8303     Операция — 
8306 Записывает в SubstrateConversionVersion значение GetSubstrateNoConversionVersion()
```

<a id="sym-1334083"></a>

## UMaterialEditorOnlyData::IsSubstrateAutoConverted

Source/Runtime/Engine/Private/Materials/Material.cpp, строка 8310 · function

```
bool UMaterialEditorOnlyData::IsSubstrateAutoConverted() const
```

AST · строки 8310–8313

```
8312 Возвращает SubstrateConversionVersion > GetSubstrateNoConversionVersion()
```

<a id="sym-1334084"></a>

## FMaterialAggregateAttribute::ToMaterialValueType

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 17 · function

```
EMaterialValueType FMaterialAggregateAttribute::ToMaterialValueType() const
```

AST · строки 17–48

```
19 Выбор ветви — switch (Type)
21   Ветка EMaterialAggregateAttributeType::Bool1
21     Возвращает MCT_Bool
22   Ветка EMaterialAggregateAttributeType::Bool2
22     Возвращает MCT_Unknown
23   Ветка EMaterialAggregateAttributeType::Bool3
23     Возвращает MCT_Unknown
24   Ветка EMaterialAggregateAttributeType::Bool4
24     Возвращает MCT_Unknown
26   Ветка EMaterialAggregateAttributeType::UInt1
26     Возвращает MCT_UInt1
27   Ветка EMaterialAggregateAttributeType::UInt2
27     Возвращает MCT_UInt2
28   Ветка EMaterialAggregateAttributeType::UInt3
28     Возвращает MCT_UInt3
29   Ветка EMaterialAggregateAttributeType::UInt4
29     Возвращает MCT_UInt4
31   Ветка EMaterialAggregateAttributeType::Float1
31     Возвращает MCT_Float1
32   Ветка EMaterialAggregateAttributeType::Float2
32     Возвращает MCT_Float2
33   Ветка EMaterialAggregateAttributeType::Float3
33     Возвращает MCT_Float3
34   Ветка EMaterialAggregateAttributeType::Float4
34     Возвращает MCT_Float4
36   Ветка EMaterialAggregateAttributeType::Normal
36     Возвращает MCT_Float3
37   Ветка EMaterialAggregateAttributeType::ShadingModel
37     Возвращает MCT_ShadingModel
38   Ветка EMaterialAggregateAttributeType::MaterialAttributes
38     Возвращает MCT_MaterialAttributes
39   Ветка EMaterialAggregateAttributeType::SubstrateData
39     Возвращает MCT_Substrate
41   Ветка EMaterialAggregateAttributeType::Aggregate
42     Возвращает Aggregate.Get() == MaterialAttributesAggregate::Get() ? MCT_MaterialAttributes : MCT_Unknown
44   Ветка default
45     Вызывает checkNoEntry()
46     Возвращает {}
```

<a id="sym-1334085"></a>

## ContainsCyclicReference

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 50 · function

```
bool ContainsCyclicReference(const UMaterialAggregate * Aggregate,TArray<const UMaterialAggregate * > & Stack)
```

AST · строки 50–79

```
52 Если (!Aggregate)
54   Возвращает false
58 Если (Stack.Contains(Aggregate))
60   Возвращает true
63 Вызывает Stack.Push(Aggregate)
66 Перебор — for (const FMaterialAggregateAttribute& Attr : Aggregate->Attributes)
68   Если (Attr.Type == EMaterialAggregateAttributeType::Aggregate && Attr.Aggregate)
70     Если (ContainsCyclicReference(Attr.Aggregate, Stack))
72       Возвращает true
77 Вызывает Stack.Pop()
78 Возвращает false
```

<a id="sym-1334086"></a>

## ClearCyclicDependencies

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 82 · function

```
void ClearCyclicDependencies(UMaterialAggregate * Aggregate,bool bDisplayNotifications)
```

AST · строки 82–105

```
84 Объявляет — TArray<const UMaterialAggregate*> Stack;
85 Перебор — for (FMaterialAggregateAttribute& Attr : Aggregate->Attributes)
87   Вызывает Stack.Empty(Stack.Num())
88   Если (Attr.Type == EMaterialAggregateAttributeType::Aggregate && ContainsCyclicReference(Aggregate, Stack))
90     Если (bDisplayNotifications)
93       Объявляет — FString Message = FString::Printf(TEXT("Setting '%s' to reference material aggregate '%s' would introduce a cyclic dependency."), *Attr.Name.ToString(), *Aggregate->GetName());
95       Объявляет — FNotificationInfo Info(FText::FromString(Message));
96       Записывает в Info.ExpireDuration значение 2.5f
97       Записывает в Info.bFireAndForget значение true
98       Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
102     Записывает в Attr.Aggregate значение nullptr
```

<a id="sym-1334087"></a>

## UMaterialAggregate::FindAttributeIndexByName

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 107 · function

```
int32 UMaterialAggregate::FindAttributeIndexByName(FName Name) const
```

AST · строки 107–114

```
110 Возвращает Attributes.IndexOfByPredicate([Name](const FMaterialAggregateAttribute& Attribute) { return Attribute.Name.IsEqual(Name, ENameCase::CaseSensitive); })
```

<a id="sym-1334088"></a>

## UMaterialAggregate::FindAttributeIndexByName::__anon2b7672bf0102

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 111 · function

```
UMaterialAggregate::FindAttributeIndexByName::__anon2b7672bf0102(const FMaterialAggregateAttribute& Attribute)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [Name]
112 Возвращает Attribute.Name.IsEqual(Name, ENameCase::CaseSensitive)
```

<a id="sym-1334089"></a>

## UMaterialAggregate::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 116 · function

```
void UMaterialAggregate::PostLoad()
```

AST · строки 116–121

```
118 Вызывает ClearCyclicDependencies(this, false)
120 Вызывает Super::PostLoad()
```

<a id="sym-1334090"></a>

## UMaterialAggregate::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 123 · function

```
void UMaterialAggregate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 123–148

```
125 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
127 Если (!(PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet))
129   Завершает вызов без значения
132 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
134 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMaterialAggregateAttribute, Type))
136   Перебор — for (FMaterialAggregateAttribute& Attr : Attributes)
138     Если (Attr.Type != EMaterialAggregateAttributeType::Aggregate)
140       Записывает в Attr.Aggregate значение nullptr
144 Иначе
144   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMaterialAggregateAttribute, Aggregate))
146     Вызывает ClearCyclicDependencies(this, true)
```

<a id="sym-1334091"></a>

## MaterialAttributesAggregate::MaterialValueTypeToMaterialAggregateAttributeType

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 156 · function

```
EMaterialAggregateAttributeType MaterialAttributesAggregate::MaterialValueTypeToMaterialAggregateAttributeType(EMaterialValueType Type)
```

AST · строки 156–186

```
158 Выбор ветви — switch (Type)
160   Ветка MCT_Float
165   Ветка MCT_Float1
165     Возвращает EMaterialAggregateAttributeType::Float1
166   Ветка MCT_Float2
166     Возвращает EMaterialAggregateAttributeType::Float2
167   Ветка MCT_Float3
167     Возвращает EMaterialAggregateAttributeType::Float3
168   Ветка MCT_Float4
168     Возвращает EMaterialAggregateAttributeType::Float4
170   Ветка MCT_UInt
171   Ветка MCT_UInt1
171     Возвращает EMaterialAggregateAttributeType::UInt1
172   Ветка MCT_UInt2
172     Возвращает EMaterialAggregateAttributeType::UInt2
173   Ветка MCT_UInt3
173     Возвращает EMaterialAggregateAttributeType::UInt3
174   Ветка MCT_UInt4
174     Возвращает EMaterialAggregateAttributeType::UInt4
176   Ветка MCT_Bool
176     Возвращает EMaterialAggregateAttributeType::Bool1
178   Ветка MCT_ShadingModel
178     Возвращает EMaterialAggregateAttributeType::ShadingModel
179   Ветка MCT_MaterialAttributes
179     Возвращает EMaterialAggregateAttributeType::MaterialAttributes
180   Ветка MCT_Substrate
180     Возвращает EMaterialAggregateAttributeType::SubstrateData
182   Ветка default
183     Вызывает checkf(false, TEXT("This material value type '%d' cannot be expressed to a material aggregate attribute type."), (int32)Type)
184     Возвращает {}
```

<a id="sym-1334092"></a>

## MaterialAttributesAggregate::GetPropertyType

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 188 · function

```
EMaterialAggregateAttributeType MaterialAttributesAggregate::GetPropertyType(EMaterialProperty Property)
```

AST · строки 188–196

```
190 Выбор ветви — switch (Property)
192   Ветка MP_Normal
192     Возвращает EMaterialAggregateAttributeType::Normal
193   Ветка MP_SubsurfaceColor
193     Возвращает EMaterialAggregateAttributeType::Float4
194   Ветка default
194     Возвращает MaterialValueTypeToMaterialAggregateAttributeType(FMaterialAttributeDefinitionMap::GetValueType(Property))
```

<a id="sym-1334093"></a>

## MaterialAttributesAggregate::MakeAttributeFromProperty

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 198 · function

```
FMaterialAggregateAttribute MaterialAttributesAggregate::MakeAttributeFromProperty(EMaterialProperty Property)
```

AST · строки 198–208

```
200 Объявляет — FMaterialAggregateAttribute Attribute;
201 Записывает в Attribute.Name значение FName(FMaterialAttributeDefinitionMap::GetAttributeName(Property))
202 Записывает в Attribute.Type значение GetPropertyType(Property)
205 Записывает в Attribute.DefaultValue значение (Property == MP_ShadingModel) ? FVector4f(1.0f, 0.0f, 0.0f, 0.0f) : FMaterialAttributeDefinitionMap::GetDefaultValue(Property)
207 Возвращает Attribute
```

<a id="sym-1334094"></a>

## MaterialAttributesAggregate::FAttributePropertyIndexMap::Get

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 223 · function

```
const FAttributePropertyIndexMap & MaterialAttributesAggregate::FAttributePropertyIndexMap::Get()
```

Границы Ctags · строки 223–227

```
225 Объявляет — static const FAttributePropertyIndexMap Instance;
226 Возвращает Instance
```

<a id="sym-1334095"></a>

## MaterialAttributesAggregate::FAttributePropertyIndexMap::FAttributePropertyIndexMap

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 231 · function

```
MaterialAttributesAggregate::FAttributePropertyIndexMap::FAttributePropertyIndexMap()
```

AST · строки 231–278

```
234 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < MP_MAX; ArrayIndex++)
236   Записывает в IndexToProperty[ArrayIndex] значение MP_MAX
237   Записывает в PropertyToIndex[ArrayIndex] значение INDEX_NONE
243 Вызывает PushAttribute(MP_Normal)
245 Вызывает PushAttribute(MP_BaseColor)
246 Вызывает PushAttribute(MP_Metallic)
247 Вызывает PushAttribute(MP_Specular)
248 Вызывает PushAttribute(MP_Roughness)
249 Вызывает PushAttribute(MP_Anisotropy)
250 Вызывает PushAttribute(MP_EmissiveColor)
251 Вызывает PushAttribute(MP_Opacity)
252 Вызывает PushAttribute(MP_OpacityMask)
253 Вызывает PushAttribute(MP_Tangent)
254 Вызывает PushAttribute(MP_WorldPositionOffset)
255 Вызывает PushAttribute(MP_SubsurfaceColor)
256 Вызывает PushAttribute(MP_CustomData0)
257 Вызывает PushAttribute(MP_CustomData1)
258 Вызывает PushAttribute(MP_AmbientOcclusion)
259 Вызывает PushAttribute(MP_Refraction)
260 Вызывает PushAttribute(MP_CustomizedUVs0)
261 Вызывает PushAttribute(MP_CustomizedUVs1)
262 Вызывает PushAttribute(MP_CustomizedUVs2)
263 Вызывает PushAttribute(MP_CustomizedUVs3)
264 Вызывает PushAttribute(MP_CustomizedUVs4)
265 Вызывает PushAttribute(MP_CustomizedUVs5)
266 Вызывает PushAttribute(MP_CustomizedUVs6)
267 Вызывает PushAttribute(MP_CustomizedUVs7)
268 Вызывает PushAttribute(MP_PixelDepthOffset)
269 Вызывает PushAttribute(MP_ShadingModel)
270 Вызывает PushAttribute(MP_Displacement)
273 Если (Substrate::IsSubstrateEnabled())
275   Вызывает PushAttribute(MP_FrontMaterial)
276   Вызывает PushAttribute(MP_SurfaceThickness)
```

<a id="sym-1334096"></a>

## MaterialAttributesAggregate::FAttributePropertyIndexMap::PushAttribute

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 280 · function

```
void MaterialAttributesAggregate::FAttributePropertyIndexMap::PushAttribute(EMaterialProperty Property)
```

AST · строки 280–284

```
282 Записывает в IndexToProperty[NumAttributes] значение Property
283 Записывает в PropertyToIndex[Property] значение NumAttributes++
```

<a id="sym-1334097"></a>

## MaterialAttributesAggregate::FAttributePropertyIndexMap::IsValidIndex

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 286 · function

```
bool MaterialAttributesAggregate::FAttributePropertyIndexMap::IsValidIndex(int32 Index) const
```

AST · строки 286–289

```
288 Возвращает Index >= 0 && Index < NumAttributes
```

<a id="sym-1334098"></a>

## MaterialAttributesAggregate::GetMaterialProperties

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 292 · function

```
const TConstArrayView<EMaterialProperty> MaterialAttributesAggregate::GetMaterialProperties()
```

AST · строки 292–296

```
294 Объявляет — const auto& Properties = FAttributePropertyIndexMap::Get();
295 Возвращает { Properties.IndexToProperty, Properties.NumAttributes }
```

<a id="sym-1334099"></a>

## MaterialAttributesAggregate::Get

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 298 · function

```
const UMaterialAggregate * MaterialAttributesAggregate::Get()
```

AST · строки 298–311

```
300 Объявляет — static const TObjectPtr<UMaterialAggregate> Instance = [] () { TObjectPtr<UMaterialAggregate> MA = NewObject<UMaterialAggregate>(GetTransientPackage()); MA->Rename(TEXT("MaterialAttributes")); MA->AddToRoot(); for (EMaterialProperty Property : GetMaterialProperties()) { MA->Attributes.Add(MakeAttributeFromProperty(Property)); } return MA; }();
310 Возвращает Instance.Get()
```

<a id="sym-1334100"></a>

## MaterialAttributesAggregate::Get::__anon2b7672bf0202

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 300 · function

```
MaterialAttributesAggregate::Get::__anon2b7672bf0202()
```

Лямбда AST · строки 300–309

```
300 Захват лямбды — []
301 Объявляет — TObjectPtr<UMaterialAggregate> MA = NewObject<UMaterialAggregate>(GetTransientPackage());
302 Вызывает MA->Rename(TEXT("MaterialAttributes"))
303 Вызывает MA->AddToRoot()
304 Перебор — for (EMaterialProperty Property : GetMaterialProperties())
306   Вызывает MA->Attributes.Add(MakeAttributeFromProperty(Property))
308 Возвращает MA
```

<a id="sym-1334101"></a>

## MaterialAttributesAggregate::GetAttribute

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 313 · function

```
const FMaterialAggregateAttribute * MaterialAttributesAggregate::GetAttribute(EMaterialProperty Property)
```

AST · строки 313–321

```
315 Объявляет — int32 PropertyIndex = MaterialPropertyToAttributeIndex( Property);
316 Если (FAttributePropertyIndexMap::Get().IsValidIndex(PropertyIndex))
318   Возвращает &Get()->Attributes[PropertyIndex]
320 Возвращает nullptr
```

<a id="sym-1334102"></a>

## MaterialAttributesAggregate::MaterialPropertyToAttributeIndex

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 323 · function

```
int32 MaterialAttributesAggregate::MaterialPropertyToAttributeIndex(EMaterialProperty Property)
```

AST · строки 323–327

```
325 Вызывает check(Property < MP_MAX)
326 Возвращает (Property < MP_MAX) ? FAttributePropertyIndexMap::Get().PropertyToIndex[Property] : INDEX_NONE
```

<a id="sym-1334103"></a>

## MaterialAttributesAggregate::AttributeIndexToMaterialProperty

Source/Runtime/Engine/Private/Materials/MaterialAggregate.cpp, строка 329 · function

```
EMaterialProperty MaterialAttributesAggregate::AttributeIndexToMaterialProperty(int32 MaterialAttributeIndex)
```

AST · строки 329–333

```
331 Вызывает ensure(FAttributePropertyIndexMap::Get().IsValidIndex(MaterialAttributeIndex))
332 Возвращает FAttributePropertyIndexMap::Get().IndexToProperty[MaterialAttributeIndex]
```

<a id="sym-1334104"></a>

## FMaterialAttributeDefintion::FMaterialAttributeDefintion

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 29 · function

```
FMaterialAttributeDefintion::FMaterialAttributeDefintion(const FGuid & InAttributeID,const FString & InAttributeName,EMaterialProperty InProperty,EMaterialValueType InValueType,const FVector4 & InDefaultValue,EShaderFrequency InShaderFrequency,int32 InTexCoordIndex,bool bInIsHidden,MaterialAttributeBlendFunction InBlendFunction)
```

AST с фрагментами · строки 29–44

```
33 Инициализирует — : AttributeID(InAttributeID) , DefaultValue(InDefaultValue) , AttributeName(InAttributeName) , Property(InProperty) , ValueType(InValueType) , ShaderFrequency(InShaderFrequency) , TexCoordIndex(InTexCoordIndex) , BlendFunction(InBlendFunction) , bIsHidden(bInIsHidden)
43 Вызывает checkf(ValueType & MCT_Float || ValueType == MCT_ShadingModel || ValueType == MCT_Substrate || ValueType == MCT_MaterialAttributes, TEXT("Unsupported material attribute type %" UINT64_FMT), ValueType)
```

<a id="sym-1334105"></a>

## FMaterialAttributeDefintion::CompileDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 46 · function

```
int32 FMaterialAttributeDefintion::CompileDefaultValue(FMaterialCompiler * Compiler) const
```

AST · строки 46–113

```
48 Объявляет — int32 Ret;
51 Если (Property == MP_SubsurfaceColor && Compiler->GetCompiledShadingModels().HasShadingModel(MSM_TwoSidedFoliage))
53   Вызывает check(ValueType == MCT_Float3)
54   Возвращает Compiler->Constant3(0, 0, 0)
57 Если (Property == MP_ShadingModel)
59   Вызывает check(ValueType == MCT_ShadingModel)
61   Возвращает Compiler->ShadingModel(Compiler->GetMaterialShadingModels().GetFirstShadingModel())
64 Если (Property == MP_Normal)
66   Если (Compiler->IsTangentSpaceNormal())
68     Возвращает Compiler->Constant3(0.0f, 0.0f, 1.0f)
70   Возвращает Compiler->VertexNormal()
73 Если (Property == MP_Tangent)
75   Если (Compiler->IsTangentSpaceNormal())
77     Возвращает Compiler->Constant3(1.0f, 0.0f, 0.0f)
79   Возвращает Compiler->VertexTangent()
82 Если (Property == MP_FrontMaterial)
84   Вызывает check(ValueType == MCT_Substrate)
85   Возвращает Compiler->SubstrateCreateAndRegisterNullMaterial()
88 Если (Property == MP_Displacement)
91   Возвращает Compiler->Constant(-1.0f)
94 Если (TexCoordIndex == INDEX_NONE)
97   Выбор ветви — switch (ValueType)
99     Ветка MCT_Float
100     Ветка MCT_Float1
100       Записывает в Ret значение Compiler->Constant(DefaultValue.X)
100       Выходит из ближайшего цикла или switch — break;
101     Ветка MCT_Float2
101       Записывает в Ret значение Compiler->Constant2(DefaultValue.X, DefaultValue.Y)
101       Выходит из ближайшего цикла или switch — break;
102     Ветка MCT_Float3
102       Записывает в Ret значение Compiler->Constant3(DefaultValue.X, DefaultValue.Y, DefaultValue.Z)
102       Выходит из ближайшего цикла или switch — break;
103     Ветка default
103       Записывает в Ret значение Compiler->Constant4(DefaultValue.X, DefaultValue.Y, DefaultValue.Z, DefaultValue.W)
106 Иначе
109   Записывает в Ret значение Compiler->TextureCoordinate(TexCoordIndex, false, false)
112 Возвращает Ret
```

<a id="sym-1334106"></a>

## FMaterialCustomOutputAttributeDefintion::FMaterialCustomOutputAttributeDefintion

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 117 · function

```
FMaterialCustomOutputAttributeDefintion::FMaterialCustomOutputAttributeDefintion(const FGuid & InAttributeID,UClass * InExpressionClass,const FString & InAttributeName,const FString & InFunctionName,int32 InOutputIndex,bool bInNeedsPreviousFrameEvaluation,EMaterialProperty InProperty,EMaterialValueType InValueType,const FVector4 & InDefaultValue,EShaderFrequency InShaderFrequency,MaterialAttributeBlendFunction InBlendFunction)
```

AST · строки 117–126

```
120 Инициализирует — : FMaterialAttributeDefintion(InAttributeID, InAttributeName, InProperty, InValueType, InDefaultValue, InShaderFrequency, INDEX_NONE, false, InBlendFunction) , CustomOutputExpressionStaticClass(InExpressionClass) , FunctionName(InFunctionName) , OutputIndex(InOutputIndex) , bNeedsPreviousFrameEvaluation(bInNeedsPreviousFrameEvaluation)
125 Пустое тело функции.
```

<a id="sym-1334107"></a>

## FMaterialAttributeDefinitionMap::FMaterialAttributeDefinitionMap

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 138 · function

```
FMaterialAttributeDefinitionMap::FMaterialAttributeDefinitionMap()
```

AST · строки 138–144

```
139 Инициализирует — : AttributeDDCString(TEXT("")) , bIsInitialized(false)
142 Вызывает AttributeMap.Empty(MP_MAX)
143 Вызывает InitializeAttributeMap()
```

<a id="sym-1334108"></a>

## FMaterialAttributeDefinitionMap::CompileDefaultExpression

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 147 · function

```
int32 FMaterialAttributeDefinitionMap::CompileDefaultExpression(FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 147–153

```
149 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
151 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
152 Возвращает Attribute->CompileDefaultValue(Compiler)
```

<a id="sym-1334109"></a>

## FMaterialAttributeDefinitionMap::CompileDefaultExpression

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 156 · function

```
int32 FMaterialAttributeDefinitionMap::CompileDefaultExpression(FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

AST · строки 156–162

```
158 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
160 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
161 Возвращает Attribute->CompileDefaultValue(Compiler)
```

<a id="sym-1334110"></a>

## FMaterialAttributeDefinitionMap::GetAttributeName

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 165 · function

```
const FString & FMaterialAttributeDefinitionMap::GetAttributeName(EMaterialProperty Property)
```

Границы Ctags · строки 165–171

```
167 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
169 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
170 Возвращает Attribute->AttributeName
```

<a id="sym-1334111"></a>

## FMaterialAttributeDefinitionMap::GetAttributeName

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 174 · function

```
const FString & FMaterialAttributeDefinitionMap::GetAttributeName(const FGuid & AttributeID)
```

Границы Ctags · строки 174–180

```
176 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
178 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
179 Возвращает Attribute->AttributeName
```

<a id="sym-1334112"></a>

## FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 183 · function

```
FText FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(EMaterialProperty Property,UMaterial * Material)
```

AST · строки 183–193

```
185 Если (!Material)
187   Возвращает FText::FromString(GetAttributeName(Property))
190 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
191 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
192 Возвращает GetAttributeOverrideForMaterialInLock(Attribute->AttributeID, Material)
```

<a id="sym-1334113"></a>

## FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 196 · function

```
FText FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(const FGuid & AttributeID,UMaterial * Material)
```

AST · строки 196–206

```
198 Если (!Material)
200   Возвращает FText::FromString(GetAttributeName(AttributeID))
203 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
204 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
205 Возвращает GetAttributeOverrideForMaterialInLock(AttributeID, Material)
```

<a id="sym-1334114"></a>

## FMaterialAttributeDefinitionMap::GetValueType

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 209 · function

```
EMaterialValueType FMaterialAttributeDefinitionMap::GetValueType(EMaterialProperty Property)
```

AST · строки 209–215

```
211 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
213 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
214 Возвращает Attribute->ValueType
```

<a id="sym-1334115"></a>

## FMaterialAttributeDefinitionMap::GetValueType

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 218 · function

```
EMaterialValueType FMaterialAttributeDefinitionMap::GetValueType(const FGuid & AttributeID)
```

AST · строки 218–224

```
220 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
222 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
223 Возвращает Attribute->ValueType
```

<a id="sym-1334116"></a>

## FMaterialAttributeDefinitionMap::GetDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 227 · function

```
FVector4f FMaterialAttributeDefinitionMap::GetDefaultValue(EMaterialProperty Property)
```

AST · строки 227–233

```
229 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
231 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
232 Возвращает (FVector4f)Attribute->DefaultValue
```

<a id="sym-1334117"></a>

## FMaterialAttributeDefinitionMap::GetDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 236 · function

```
FVector4f FMaterialAttributeDefinitionMap::GetDefaultValue(const FGuid & AttributeID)
```

AST · строки 236–242

```
238 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
240 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
241 Возвращает (FVector4f)Attribute->DefaultValue
```

<a id="sym-1334118"></a>

## FMaterialAttributeDefinitionMap::GetShaderFrequency

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 245 · function

```
EShaderFrequency FMaterialAttributeDefinitionMap::GetShaderFrequency(EMaterialProperty Property)
```

AST · строки 245–251

```
247 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
249 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
250 Возвращает Attribute->ShaderFrequency
```

<a id="sym-1334119"></a>

## FMaterialAttributeDefinitionMap::GetShaderFrequency

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 254 · function

```
EShaderFrequency FMaterialAttributeDefinitionMap::GetShaderFrequency(const FGuid & AttributeID)
```

AST · строки 254–260

```
256 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
258 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
259 Возвращает Attribute->ShaderFrequency
```

<a id="sym-1334120"></a>

## FMaterialAttributeDefinitionMap::GetIndex

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 262 · function

```
int32 FMaterialAttributeDefinitionMap::GetIndex(EMaterialProperty Property)
```

Возвращает результат GetIndexInLock с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–267

```
266 Возвращает GetIndexInLock(Property)
```

<a id="sym-1334121"></a>

## FMaterialAttributeDefinitionMap::GetIndexInLock

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 269 · function

```
int32 FMaterialAttributeDefinitionMap::GetIndexInLock(EMaterialProperty Property)
```

AST · строки 269–276

```
271 Если (Property == MP_CustomOutput || Property == MP_MAX)
273   Возвращает INDEX_NONE
275 Возвращает static_cast<int32>(Property)
```

<a id="sym-1334122"></a>

## FMaterialAttributeDefinitionMap::GetIndex

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 278 · function

```
int32 FMaterialAttributeDefinitionMap::GetIndex(const FGuid & AttributeID)
```

AST · строки 278–282

```
280 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
281 Возвращает GetIndexInLock(AttributeID)
```

<a id="sym-1334123"></a>

## FMaterialAttributeDefinitionMap::GetIndexInLock

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 284 · function

```
int32 FMaterialAttributeDefinitionMap::GetIndexInLock(const FGuid & AttributeID)
```

AST · строки 284–300

```
286 Если (FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID))
288   Если (Attribute->Property == MP_CustomOutput)
290     Объявляет — const int32 CustomIndex = GMaterialPropertyAttributesMap.CustomAttributes.IndexOfByPredicate([Attribute](const FMaterialCustomOutputAttributeDefintion& A) { return A.AttributeID == Attribute->AttributeID; });
291     Объявляет — const int32 ResultIndex = MP_MAX + CustomIndex;
292     Возвращает ResultIndex
294   Иначе
294     Если (Attribute->Property != MP_MAX)
296       Возвращает static_cast<int32>(Attribute->Property)
299 Возвращает INDEX_NONE
```

<a id="sym-1334124"></a>

## FMaterialAttributeDefinitionMap::GetIndexInLock::__anone5c585530102

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 290 · function

```
FMaterialAttributeDefinitionMap::GetIndexInLock::__anone5c585530102(const FMaterialCustomOutputAttributeDefintion& A)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [Attribute]
290 Возвращает A.AttributeID == Attribute->AttributeID
```

<a id="sym-1334125"></a>

## FMaterialAttributeDefinitionMap::GetBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 302 · function

```
uint64 FMaterialAttributeDefinitionMap::GetBitmask(EMaterialProperty Property)
```

Возвращает результат GetBitmaskInLock с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–307

```
306 Возвращает GetBitmaskInLock(Property)
```

<a id="sym-1334126"></a>

## FMaterialAttributeDefinitionMap::GetBitmaskInLock

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 309 · function

```
uint64 FMaterialAttributeDefinitionMap::GetBitmaskInLock(EMaterialProperty Property)
```

AST · строки 309–318

```
311 Объявляет — const int32 Index = FMaterialAttributeDefinitionMap::GetIndexInLock(Property);
312 Если (Index != INDEX_NONE)
314   Объявляет — const uint64 Result = 1ull << static_cast<uint32>(Index);
315   Возвращает Result
317 Возвращает 0
```

<a id="sym-1334127"></a>

## FMaterialAttributeDefinitionMap::GetBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 320 · function

```
uint64 FMaterialAttributeDefinitionMap::GetBitmask(const FGuid & AttributeID)
```

AST · строки 320–325

```
322 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
324 Возвращает GetBitmaskInLock(AttributeID)
```

<a id="sym-1334128"></a>

## FMaterialAttributeDefinitionMap::GetBitmaskInLock

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 327 · function

```
uint64 FMaterialAttributeDefinitionMap::GetBitmaskInLock(const FGuid & AttributeID)
```

AST · строки 327–336

```
329 Объявляет — const int32 Index = FMaterialAttributeDefinitionMap::GetIndexInLock(AttributeID);
330 Если (Index != INDEX_NONE)
332   Объявляет — const uint64 Result = 1ull << static_cast<uint32>(Index);
333   Возвращает Result
335 Возвращает 0
```

<a id="sym-1334129"></a>

## FMaterialAttributeDefinitionMap::IsAttributeInBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 338 · function

```
bool FMaterialAttributeDefinitionMap::IsAttributeInBitmask(uint64 Bitmask,EMaterialProperty Property)
```

AST · строки 338–342

```
340 Объявляет — const uint64 AttributeMask = GetBitmask(Property);
341 Возвращает (AttributeMask & Bitmask) != 0
```

<a id="sym-1334130"></a>

## FMaterialAttributeDefinitionMap::IsAttributeInBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 344 · function

```
bool FMaterialAttributeDefinitionMap::IsAttributeInBitmask(uint64 Bitmask,const FGuid & AttributeID)
```

AST · строки 344–348

```
346 Объявляет — const uint64 AttributeMask = GetBitmask(AttributeID);
347 Возвращает (AttributeMask & Bitmask) != 0
```

<a id="sym-1334131"></a>

## FMaterialAttributeDefinitionMap::GetID

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 350 · function

```
FGuid FMaterialAttributeDefinitionMap::GetID(EMaterialProperty Property)
```

AST · строки 350–356

```
352 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
354 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(Property);
355 Возвращает Attribute->AttributeID
```

<a id="sym-1334132"></a>

## FMaterialAttributeDefinitionMap::GetProperty

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 358 · function

```
EMaterialProperty FMaterialAttributeDefinitionMap::GetProperty(const FGuid & AttributeID)
```

AST · строки 358–367

```
360 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
362 Если (FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID))
364   Возвращает Attribute->Property
366 Возвращает MP_MAX
```

<a id="sym-1334133"></a>

## FMaterialAttributeDefinitionMap::GetBlendFunction

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 369 · function

```
MaterialAttributeBlendFunction FMaterialAttributeDefinitionMap::GetBlendFunction(const FGuid & AttributeID)
```

AST · строки 369–375

```
371 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
373 Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
374 Возвращает Attribute->BlendFunction
```

<a id="sym-1334134"></a>

## FMaterialAttributeDefinitionMap::GetDefaultID

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 377 · function

```
FGuid FMaterialAttributeDefinitionMap::GetDefaultID()
```

AST · строки 377–382

```
379 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
381 Возвращает GMaterialPropertyAttributesMap.Find(MP_MAX)->AttributeID
```

<a id="sym-1334135"></a>

## FMaterialAttributeDefinitionMap::InitializeAttributeMap

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 384 · function

```
void FMaterialAttributeDefinitionMap::InitializeAttributeMap()
```

AST · строки 384–453

```
386 Вызывает check(!bIsInitialized)
387 Записывает в bIsInitialized значение true
388 Объявляет — const bool bHideAttribute = true;
389 Вызывает LLM_SCOPE(ELLMTag::Materials)
392 Вызывает AttributeMap.Empty(MP_MAX + 1)
395 Вызывает Add(FGuid(0x69B8D336, 0x16ED4D49, 0x9AA49729, 0x2F050F7A), TEXT("BaseColor"), MP_BaseColor, MCT_Float3, FVector4(0,0,0,1), SF_Pixel)
396 Вызывает Add(FGuid(0x57C3A161, 0x7F064296, 0xB00B24A5, 0xA496F34C), TEXT("Metallic"), MP_Metallic, MCT_Float, FVector4(0,0,0,0), SF_Pixel)
397 Вызывает Add(FGuid(0x9FDAB399, 0x25564CC9, 0x8CD2D572, 0xC12C8FED), TEXT("Specular"), MP_Specular, MCT_Float, FVector4(.5,0,0,0), SF_Pixel)
398 Вызывает Add(FGuid(0xD1DD967C, 0x4CAD47D3, 0x9E6346FB, 0x08ECF210), TEXT("Roughness"), MP_Roughness, MCT_Float, FVector4(.5,0,0,0), SF_Pixel)
399 Вызывает Add(FGuid(0x55E2B4FB, 0xC1C54DB2, 0x9F11875F, 0x7231EB1E), TEXT("Anisotropy"), MP_Anisotropy, MCT_Float, FVector4(0,0,0,0), SF_Pixel)
400 Вызывает Add(FGuid(0xB769B54D, 0xD08D4440, 0xABC21BA6, 0xCD27D0E2), TEXT("EmissiveColor"), MP_EmissiveColor, MCT_Float3, FVector4(0,0,0,0), SF_Pixel)
401 Вызывает Add(FGuid(0xB8F50FBA, 0x2A754EC1, 0x9EF672CF, 0xEB27BF51), TEXT("Opacity"), MP_Opacity, MCT_Float, FVector4(1,0,0,0), SF_Pixel)
402 Вызывает Add(FGuid(0x679FFB17, 0x2BB5422C, 0xAD520483, 0x166E0C75), TEXT("OpacityMask"), MP_OpacityMask, MCT_Float, FVector4(1,0,0,0), SF_Pixel)
403 Вызывает Add(FGuid(0x0FA2821A, 0x200F4A4A, 0xB719B789, 0xC1259C64), TEXT("Normal"), MP_Normal, MCT_Float3, FVector4(0,0,1,0), SF_Pixel)
404 Вызывает Add(FGuid(0xD5F8E9CF, 0xCDC3468D, 0xB10E4465, 0x596A7BBA), TEXT("Tangent"), MP_Tangent, MCT_Float3, FVector4(1,0,0,0), SF_Pixel)
407 Вызывает Add(FGuid(0xF905F895, 0xD5814314, 0x916D2434, 0x8C40CE9E), TEXT("WorldPositionOffset"), MP_WorldPositionOffset, MCT_Float3, FVector4(0,0,0,0), SF_Vertex)
408 Вызывает Add(FGuid(0x199A7166, 0xC67041DC, 0xA68EAD0D, 0x7017D0AD), TEXT("Displacement"), MP_Displacement, MCT_Float, FVector4(0.5,0,0,0), SF_Pixel)
409 Вызывает Add(FGuid(0x5B8FC679, 0x51CE4082, 0x9D777BEE, 0xF4F72C44), TEXT("SubsurfaceColor"), MP_SubsurfaceColor, MCT_Float3, FVector4(1,1,1,0), SF_Pixel)
410 Вызывает Add(FGuid(0x9E502E69, 0x3C8F48FA, 0x94645CFD, 0x28E5428D), TEXT("CustomData0"), MP_CustomData0, MCT_Float, FVector4(1,0,0,0), SF_Pixel)
411 Вызывает Add(FGuid(0xBE4F2FFD, 0x12FC4296, 0xB0124EEA, 0x12C28D92), TEXT("CustomData1"), MP_CustomData1, MCT_Float, FVector4(.1,0,0,0), SF_Pixel)
412 Вызывает Add(FGuid(0xE8EBD0AD, 0xB1654CBE, 0xB079C3A8, 0xB39B9F15), TEXT("AmbientOcclusion"), MP_AmbientOcclusion, MCT_Float, FVector4(1,0,0,0), SF_Pixel)
413 Вызывает Add(FGuid(0xD0B0FA03, 0x14D74455, 0xA851BAC5, 0x81A0788B), TEXT("Refraction"), MP_Refraction, MCT_Float3, FVector4(1,0,0,0), SF_Pixel)
414 Вызывает Add(FGuid(0x0AC97EC3, 0xE3D047BA, 0xB610167D, 0xC4D919FF), TEXT("PixelDepthOffset"), MP_PixelDepthOffset, MCT_Float, FVector4(0,0,0,0), SF_Pixel)
415 Вызывает Add(FGuid(0xD9423FFF, 0xD77E4D82, 0x8FF9CF5E, 0x055D1255), TEXT("ShadingModel"), MP_ShadingModel, MCT_ShadingModel, FVector4(0, 0, 0, 0), SF_Pixel, INDEX_NONE, false, &CompileShadingModelBlendFunction)
416 Вызывает Add(FGuid(0x42BDD2E0, 0xBE714189, 0xA0984BC3, 0xDD0BE872), TEXT("SurfaceThickness"), MP_SurfaceThickness, MCT_Float, FVector4(SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM, 0, 0, 0), SF_Pixel)
417 Вызывает Add(FGuid(0x5973A03E, 0x13A74E08, 0x92D0CEDD, 0xF2936CF8), TEXT("FrontMaterial"), MP_FrontMaterial, MCT_Substrate, FVector4(0,0,0,0), SF_Pixel)
420 Вызывает Add(FGuid(0xE0ED040B, 0x82794D93, 0xBD2D59B2, 0xA5BBF41C), TEXT("MaterialAttributes"), MP_MaterialAttributes, MCT_MaterialAttributes, FVector4(0,0,0,0), SF_Pixel, INDEX_NONE, bHideAttribute)
423 Вызывает Add(FGuid(0xD30EC284, 0xE13A4160, 0x87BB5230, 0x2ED115DC), TEXT("CustomizedUV0"), MP_CustomizedUVs0, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 0)
424 Вызывает Add(FGuid(0xC67B093C, 0x2A5249AA, 0xABC97ADE, 0x4A1F49C5), TEXT("CustomizedUV1"), MP_CustomizedUVs1, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 1)
425 Вызывает Add(FGuid(0x85C15B24, 0xF3E047CA, 0x85856872, 0x01AE0F4F), TEXT("CustomizedUV2"), MP_CustomizedUVs2, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 2)
426 Вызывает Add(FGuid(0x777819DC, 0x31AE4676, 0xB864EF77, 0xB807E873), TEXT("CustomizedUV3"), MP_CustomizedUVs3, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 3)
427 Вызывает Add(FGuid(0xDA63B233, 0xDDF44CAD, 0xB93D867B, 0x8DAFDBCC), TEXT("CustomizedUV4"), MP_CustomizedUVs4, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 4)
428 Вызывает Add(FGuid(0xC2F52B76, 0x4A034388, 0x89119528, 0x2071B190), TEXT("CustomizedUV5"), MP_CustomizedUVs5, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 5)
429 Вызывает Add(FGuid(0x8214A8CA, 0x0CB944CF, 0x9DFD78DB, 0xE48BB55F), TEXT("CustomizedUV6"), MP_CustomizedUVs6, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 6)
430 Вызывает Add(FGuid(0xD8F8D01F, 0xC6F74715, 0xA3CFB4FF, 0x9EF51FAC), TEXT("CustomizedUV7"), MP_CustomizedUVs7, MCT_Float2, FVector4(0,0,0,0), SF_Vertex, 7)
433 Вызывает Add(FGuid(0x68934E1B, 0x70EB411B, 0x86DF5AA5, 0xDF2F626C), TEXT("DiffuseColor"), MP_DiffuseColor, MCT_Float3, FVector4(0,0,0,0), SF_Pixel, INDEX_NONE, bHideAttribute)
434 Вызывает Add(FGuid(0xE89CBD84, 0x62EA48BE, 0x80F88521, 0x2B0C403C), TEXT("SpecularColor"), MP_SpecularColor, MCT_Float3, FVector4(0,0,0,0), SF_Pixel, INDEX_NONE, bHideAttribute)
437 Вызывает Add(FGuid(0x5BF6BA94, 0xA3264629, 0xA253A05B, 0x0EABBB86), TEXT("Missing"), MP_MAX, MCT_Float, FVector4(0,0,0,0), SF_Pixel, INDEX_NONE, bHideAttribute)
440 Вызывает Add(FGuid(0x2091ECA2, 0xB59248EE, 0x8E2CD578, 0xD371926D), TEXT("WorldDisplacement"), MP_WorldDisplacement_DEPRECATED, MCT_Float3, FVector4(0, 0, 0, 0), SF_Vertex, INDEX_NONE, bHideAttribute)
441 Вызывает Add(FGuid(0xA0119D44, 0xC456450D, 0x9C39C933, 0x1F72D8D1), TEXT("TessellationMultiplier"), MP_TessellationMultiplier_DEPRECATED, MCT_Float, FVector4(1, 0, 0, 0), SF_Vertex, INDEX_NONE, bHideAttribute)
444 Вызывает AddCustomAttributeInner(FGuid(0xfbd7b46e, 0xb1234824, 0xbde76b23, 0x609f984c), UMaterialExpressionBentNormalCustomOutput::StaticClass(), "BentNormal", "GetBentNormal", 0, MCT_Float3, FVector4(0, 0, 1, 0), SF_Pixel)
445 Вызывает AddCustomAttributeInner(FGuid(0xAA3D5C04, 0x16294716, 0xBBDEC869, 0x6A27DD72), UMaterialExpressionClearCoatNormalCustomOutput::StaticClass(), "ClearCoatBottomNormal", "ClearCoatBottomNormal", 0, MCT_Float3, FVector4(0, 0, 1, 0), SF_Pixel)
446 Вызывает AddCustomAttributeInner(FGuid(0x8EAB2CB2, 0x73634A24, 0x8CD14F47, 0x3F9C8E55), UMaterialExpressionTangentOutput::StaticClass(), "CustomEyeTangent", "GetTangentOutput", 0, MCT_Float3, FVector4(0, 0, 0, 0), SF_Pixel)
447 Вызывает AddCustomAttributeInner(FGuid(0xF2D8C70E, 0x42ECA0D1, 0x4652D0AD, 0xB785A065), UMaterialExpressionThinTranslucentMaterialOutput::StaticClass(), "TransmittanceColor", "GetThinTranslucentMaterialOutput", 0, MCT_Float3, FVector4(0.5, 0.5, 0.5, 0), SF_Pixel)
448 Вызывает AddCustomAttributeInner(FGuid(0xAAA1D0E0, 0xE312458E, 0xF3556BAD, 0xA01277CD), UMaterialExpressionThinTranslucentMaterialOutput::StaticClass(), "ThinTranslucentSurfaceCoverage", "GetThinTranslucentMaterialOutput", 1, MCT_Float, FVector4(1, 0, 0, 0), SF_Pixel)
449 Вызывает AddCustomAttributeInner(FGuid(0xDB380E51, 0xBDED47B6, 0xB185A8BE, 0x8EACBFA4), UMaterialExpressionFirstPersonOutput::StaticClass(), "FirstPersonInterpolationAlpha", "GetFirstPersonOutput", 0, MCT_Float, FVector4(1, 0, 0, 0), SF_Vertex, true /*bNeedsPreviousFrameEvaluation*/)
450 Вызывает AddCustomAttributeInner(FGuid(0x6B1237CA, 0x1B8C43C2, 0xA9C8A020, 0x430F1258), UMaterialExpressionMaterialCache::StaticClass(), "MaterialCache", "MaterialCache", 0, MCT_Float4, FVector4(0, 0, 0, 0), SF_Pixel)
451 Вызывает AddCustomAttributeInner(FGuid(0xB58CD3FB, 0x8CB4411D, 0x83C4C11E, 0xF89953AD), UMaterialExpressionTemporalResponsivenessOutput::StaticClass(), "TemporalResponsiveness", "GetTemporalResponsivenessOutput", 0, MCT_Float, FVector4(0, 0, 0, 0), SF_Pixel)
452 Вызывает AddCustomAttributeInner(FGuid(0x48A2CEAB, 0x8E63473F, 0x821345BC, 0x6FA907F7), UMaterialExpressionMotionVectorWorldOffsetOutput::StaticClass(), "MotionVectorWorldOffset", "GetMotionVectorWorldOffsetOutput", 0, MCT_Float3, FVector4(0, 0, 0, 0), SF_Pixel)
```

<a id="sym-1334136"></a>

## FMaterialAttributeDefinitionMap::Add

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 455 · function

```
void FMaterialAttributeDefinitionMap::Add(const FGuid & AttributeID,const FString & AttributeName,EMaterialProperty Property,EMaterialValueType ValueType,const FVector4 & DefaultValue,EShaderFrequency ShaderFrequency,int32 TexCoordIndex,bool bIsHidden,MaterialAttributeBlendFunction BlendFunction)
```

AST · строки 455–465

```
459 Вызывает checkf(!AttributeMap.Contains(Property), TEXT("Tried to add duplicate material property."))
460 Вызывает AttributeMap.Add(Property, FMaterialAttributeDefintion(AttributeID, AttributeName, Property, ValueType, DefaultValue, ShaderFrequency, TexCoordIndex, bIsHidden, BlendFunction))
461 Если (!bIsHidden)
463   Вызывает OrderedVisibleAttributeList.Add(AttributeID)
```

<a id="sym-1334137"></a>

## FMaterialAttributeDefinitionMap::Find

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 467 · function

```
FMaterialAttributeDefintion * FMaterialAttributeDefinitionMap::Find(const FGuid & AttributeID)
```

AST · строки 467–487

```
469 Перебор — for (auto& Attribute : CustomAttributes)
471   Если (Attribute.AttributeID == AttributeID)
473     Возвращает &Attribute
477 Перебор — for (auto& Attribute : AttributeMap)
479   Если (Attribute.Value.AttributeID == AttributeID)
481     Возвращает &Attribute.Value
485 Вызывает UE_LOGF(LogMaterial, Warning, "Failed to find material attribute, AttributeID: %ls.", *AttributeID.ToString(EGuidFormats::Digits))
486 Возвращает Find(MP_MAX)
```

<a id="sym-1334138"></a>

## FMaterialAttributeDefinitionMap::Find

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 489 · function

```
FMaterialAttributeDefintion * FMaterialAttributeDefinitionMap::Find(EMaterialProperty Property)
```

AST · строки 489–498

```
491 Если (FMaterialAttributeDefintion* Attribute = AttributeMap.Find(Property))
493   Возвращает Attribute
496 Вызывает UE_LOGF(LogMaterial, Warning, "Failed to find material attribute, PropertyType: %i.", (uint32)Property)
497 Возвращает Find(MP_MAX)
```

<a id="sym-1334139"></a>

## FMaterialAttributeDefinitionMap::GetAttributeOverrideForMaterialInLock

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 500 · function

```
FText FMaterialAttributeDefinitionMap::GetAttributeOverrideForMaterialInLock(const FGuid & AttributeID,UMaterial * Material)
```

AST · строки 500–601

```
502 Объявляет — TArray<TKeyValuePair<EMaterialShadingModel, FString>> CustomPinNames;
503 Объявляет — EMaterialProperty Property = GMaterialPropertyAttributesMap.Find(AttributeID)->Property;
505 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
506 Объявляет — const bool bHasSubstrateFrontMaterialConnected = Material->HasSubstrateFrontMaterialConnected();
508 Выбор ветви — switch (Property)
510   Ветка MP_EmissiveColor
511     Возвращает Material->IsUIMaterial() ? LOCTEXT("UIOutputColor", "Final Color") : LOCTEXT("EmissiveColor", "Emissive Color")
512   Ветка MP_Opacity
513     Возвращает bSubstrateEnabled && bHasSubstrateFrontMaterialConnected ? LOCTEXT("OpacityOverride", "Opacity Override") : LOCTEXT("Opacity", "Opacity")
514   Ветка MP_OpacityMask
515     Возвращает LOCTEXT("OpacityMask", "Opacity Mask")
516   Ветка MP_DiffuseColor
517     Возвращает LOCTEXT("DiffuseColor", "Diffuse Color")
518   Ветка MP_SpecularColor
519     Возвращает LOCTEXT("SpecularColor", "Specular Color")
520   Ветка MP_BaseColor
521     Возвращает Material->MaterialDomain == MD_Volume ? LOCTEXT("Albedo", "Albedo") : LOCTEXT("BaseColor", "Base Color")
522   Ветка MP_Metallic
523     Вызывает CustomPinNames.Add({ MSM_Hair, LOCTEXT("Scatter", "Scatter").ToString()})
524     Вызывает CustomPinNames.Add({ MSM_Eye, LOCTEXT("Curvature", "Curvature").ToString()})
525     Возвращает FText::FromString(GetPinNameFromShadingModelFieldInLock(Material->GetShadingModels(), CustomPinNames, LOCTEXT("Metallic", "Metallic").ToString()))
527   Ветка MP_Specular
528     Возвращает LOCTEXT("Specular", "Specular")
529   Ветка MP_Roughness
530     Возвращает LOCTEXT("Roughness", "Roughness")
531   Ветка MP_Anisotropy
532     Возвращает LOCTEXT("Anisotropy", "Anisotropy")
533   Ветка MP_Normal
534     Вызывает CustomPinNames.Add({ MSM_Hair, LOCTEXT("Tangent", "Tangent").ToString() })
535     Возвращает FText::FromString(GetPinNameFromShadingModelFieldInLock(Material->GetShadingModels(), CustomPinNames, LOCTEXT("Normal", "Normal").ToString()))
537   Ветка MP_Tangent
538     Возвращает LOCTEXT("Tangent", "Tangent")
539   Ветка MP_WorldPositionOffset
540     Возвращает Material->IsUIMaterial() ? LOCTEXT("ScreenPosition", "Screen Position") : LOCTEXT("WorldPositionOffset", "World Position Offset")
541   Ветка MP_Displacement
542     Возвращает LOCTEXT("Displacement", "Displacement")
543   Ветка MP_WorldDisplacement_DEPRECATED
544     Возвращает LOCTEXT("WorldDisplacement", "World Displacement")
545   Ветка MP_TessellationMultiplier_DEPRECATED
546     Возвращает LOCTEXT("TessellationMultiplier", "Tessellation Multiplier")
547   Ветка MP_SubsurfaceColor
548     Если (Material->MaterialDomain == MD_Volume)
550       Возвращает LOCTEXT("Extinction", "Extinction")
552     Вызывает CustomPinNames.Add({ MSM_Cloth, LOCTEXT("FuzzColor", "Fuzz Color").ToString() })
553     Возвращает FText::FromString(GetPinNameFromShadingModelFieldInLock(Material->GetShadingModels(), CustomPinNames, LOCTEXT("SubsurfaceColor", "Subsurface Color").ToString()))
555   Ветка MP_CustomData0
556     Вызывает CustomPinNames.Add({ MSM_ClearCoat, LOCTEXT("ClearCoat", "Clear Coat").ToString() })
557     Вызывает CustomPinNames.Add({ MSM_Hair, LOCTEXT("Backlit", "Backlit").ToString() })
558     Вызывает CustomPinNames.Add({ MSM_Cloth, LOCTEXT("Cloth", "Cloth").ToString() })
559     Вызывает CustomPinNames.Add({ MSM_Eye, LOCTEXT("IrisMask", "Iris Mask").ToString() })
560     Вызывает CustomPinNames.Add({ MSM_SubsurfaceProfile, LOCTEXT("Curvature", "Curvature").ToString() })
561     Возвращает FText::FromString(GetPinNameFromShadingModelFieldInLock(Material->GetShadingModels(), CustomPinNames, LOCTEXT("CustomData0", "Custom Data 0").ToString()))
563   Ветка MP_CustomData1
564     Вызывает CustomPinNames.Add({ MSM_ClearCoat, LOCTEXT("ClearCoatRoughness", "Clear Coat Roughness").ToString() })
565     Вызывает CustomPinNames.Add({ MSM_Eye, LOCTEXT("IrisDistance", "Iris Distance").ToString() })
566     Возвращает FText::FromString(GetPinNameFromShadingModelFieldInLock(Material->GetShadingModels(), CustomPinNames, LOCTEXT("CustomData1", "Custom Data 1").ToString()))
568   Ветка MP_AmbientOcclusion
569     Возвращает LOCTEXT("AmbientOcclusion", "Ambient Occlusion")
570   Ветка MP_Refraction
571     Возвращает LOCTEXT("Refraction", "Refraction")
572   Ветка MP_CustomizedUVs0
573     Возвращает LOCTEXT("CustomizedUV0", "Customized UV 0")
574   Ветка MP_CustomizedUVs1
575     Возвращает LOCTEXT("CustomizedUV1", "Customized UV 1")
576   Ветка MP_CustomizedUVs2
577     Возвращает LOCTEXT("CustomizedUV2", "Customized UV 2")
578   Ветка MP_CustomizedUVs3
579     Возвращает LOCTEXT("CustomizedUV3", "Customized UV 3")
580   Ветка MP_CustomizedUVs4
581     Возвращает LOCTEXT("CustomizedUV4", "Customized UV 4")
582   Ветка MP_CustomizedUVs5
583     Возвращает LOCTEXT("CustomizedUV5", "Customized UV 5")
584   Ветка MP_CustomizedUVs6
585     Возвращает LOCTEXT("CustomizedUV6", "Customized UV 6")
586   Ветка MP_CustomizedUVs7
587     Возвращает LOCTEXT("CustomizedUV7", "Customized UV 7")
588   Ветка MP_PixelDepthOffset
589     Возвращает LOCTEXT("PixelDepthOffset", "Pixel Depth Offset")
590   Ветка MP_ShadingModel
591     Возвращает LOCTEXT("ShadingModel", "Shading Model")
592   Ветка MP_SurfaceThickness
593     Возвращает LOCTEXT("SurfaceThickness", "Surface Thickness")
594   Ветка MP_FrontMaterial
595     Возвращает LOCTEXT("FrontMaterial", "Front Material")
596   Ветка MP_CustomOutput
597     Возвращает FText::FromString(GetAttributeName(AttributeID))
600 Возвращает LOCTEXT("Missing", "Missing")
```

<a id="sym-1334140"></a>

## FMaterialAttributeDefinitionMap::GetPinNameFromShadingModelFieldInLock

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 603 · function

```
FString FMaterialAttributeDefinitionMap::GetPinNameFromShadingModelFieldInLock(FMaterialShadingModelField InShadingModels,const TArray<TKeyValuePair<EMaterialShadingModel,FString>> & InCustomShadingModelPinNames,const FString & InDefaultPinName)
```

AST · строки 603–638

```
607 Объявляет — FString OutPinName;
608 Перебор — for (const TKeyValuePair<EMaterialShadingModel, FString>& CustomShadingModelPinName : InCustomShadingModelPinNames)
610   Если (InShadingModels.HasShadingModel(CustomShadingModelPinName.Key))
613     Если (!OutPinName.IsEmpty())
615       Вызывает OutPinName.Append(" or ")
619     Вызывает OutPinName.Append(CustomShadingModelPinName.Value)
620     Вызывает InShadingModels.RemoveShadingModel(CustomShadingModelPinName.Key)
625 Если (InShadingModels.CountShadingModels() != 0)
628   Если (!OutPinName.IsEmpty())
630     Вызывает OutPinName.Append(" or ")
633   Вызывает OutPinName.Append(InDefaultPinName)
636 Вызывает ensure(!OutPinName.IsEmpty())
637 Возвращает OutPinName
```

<a id="sym-1334141"></a>

## FMaterialAttributeDefinitionMap::AppendDDCKeyString

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 640 · function

```
void FMaterialAttributeDefinitionMap::AppendDDCKeyString(FString & String)
```

AST · строки 640–644

```
642 Объявляет — FShaderKeyGenerator KeyGen(String);
643 Вызывает AppendDDCKey(KeyGen)
```

<a id="sym-1334142"></a>

## FMaterialAttributeDefinitionMap::AppendDDCKey

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 646 · function

```
void FMaterialAttributeDefinitionMap::AppendDDCKey(FShaderKeyGenerator & KeyGen)
```

AST · строки 646–689

```
649 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
650 Объявляет — const FString& DDCString = GMaterialPropertyAttributesMap.AttributeDDCString;
651 Если (DDCString.Len() != 0)
654   Вызывает KeyGen.Append(DDCString)
655   Завершает вызов без значения
659 Объявляет — FWriteScopeLock WriteScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
660 Объявляет — FString& DDCString = GMaterialPropertyAttributesMap.AttributeDDCString;
661 Если (DDCString.Len() == 0)
663   Объявляет — FString AttributeIDs;
665   Перебор — for (const auto& Attribute : GMaterialPropertyAttributesMap.AttributeMap)
667     Обновляет AttributeIDs операцией += с Attribute.Value.AttributeID.ToString(EGuidFormats::Digits)
670   Перебор — for (const auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
672     Обновляет AttributeIDs операцией += с Attribute.AttributeID.ToString(EGuidFormats::Digits)
675   Объявляет — FSHA1 HashState;
676   Вызывает HashState.UpdateWithString(*AttributeIDs, AttributeIDs.Len())
677   Вызывает HashState.Final()
679   Объявляет — FSHAHash Hash;
680   Вызывает HashState.GetHash(&Hash.Hash[0])
681   Записывает в DDCString значение Hash.ToString()
683 Иначе
688 Вызывает KeyGen.Append(DDCString)
```

<a id="sym-1334143"></a>

## FMaterialAttributeDefinitionMap::AddCustomAttribute

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 691 · function

```
void FMaterialAttributeDefinitionMap::AddCustomAttribute(const FGuid & AttributeID,UClass * ExpressionClass,const FString & AttributeName,const FString & FunctionName,int32 OutputIndex,EMaterialValueType ValueType,const FVector4 & DefaultValue,EShaderFrequency ShaderFrequency,bool bNeedsPreviousFrameEvaluation,MaterialAttributeBlendFunction BlendFunction)
```

AST · строки 691–707

```
703 Объявляет — FWriteScopeLock WriteScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
705 Вызывает GMaterialPropertyAttributesMap.AddCustomAttributeInner(AttributeID, ExpressionClass, AttributeName, FunctionName, OutputIndex, ValueType, DefaultValue, ShaderFrequency, bNeedsPreviousFrameEvaluation, BlendFunction)
```

<a id="sym-1334144"></a>

## FMaterialAttributeDefinitionMap::AddCustomAttributeInner

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 709 · function

```
void FMaterialAttributeDefinitionMap::AddCustomAttributeInner(const FGuid & AttributeID,UClass * ExpressionClass,const FString & AttributeName,const FString & FunctionName,int32 OutputIndex,EMaterialValueType ValueType,const FVector4 & DefaultValue,EShaderFrequency ShaderFrequency,bool bNeedsPreviousFrameEvaluation,MaterialAttributeBlendFunction BlendFunction)
```

AST · строки 709–738

```
722 Вызывает check(AttributeDDCString.Len() == 0)
724 Объявляет — FMaterialCustomOutputAttributeDefintion UserAttribute(AttributeID, ExpressionClass, AttributeName, FunctionName, OutputIndex, bNeedsPreviousFrameEvaluation, MP_CustomOutput, ValueType, DefaultValue, ShaderFrequency, BlendFunction);
725 Ветка препроцессора — #if DO_CHECK
726   Перебор — for (auto& Attribute : AttributeMap)
728     Вызывает checkf(Attribute.Value.AttributeID != AttributeID, TEXT("Tried to add duplicate custom output attribute (%s) already in base attributes (%s)."), *AttributeName, *(Attribute.Value.AttributeName))
730   Вызывает checkf(!CustomAttributes.Contains(UserAttribute), TEXT("Tried to add duplicate custom output attribute (%s)."), *AttributeName)
732 Вызывает CustomAttributes.Add(UserAttribute)
734 Если (!UserAttribute.bIsHidden)
736   Вызывает OrderedVisibleAttributeList.Add(AttributeID)
```

<a id="sym-1334145"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeID

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 740 · function

```
FGuid FMaterialAttributeDefinitionMap::GetCustomAttributeID(const FString & AttributeName)
```

AST · строки 740–753

```
742 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
744 Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
746   Если (Attribute.AttributeName == AttributeName)
748     Возвращает Attribute.AttributeID
752 Возвращает GMaterialPropertyAttributesMap.Find(MP_MAX)->AttributeID
```

<a id="sym-1334146"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttribute

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 755 · function

```
const FMaterialCustomOutputAttributeDefintion * FMaterialAttributeDefinitionMap::GetCustomAttribute(const FString & AttributeName)
```

AST · строки 755–769

```
758 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
760 Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
762   Если (Attribute.AttributeName == AttributeName)
764     Возвращает &Attribute
768 Возвращает nullptr
```

<a id="sym-1334147"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeCopy

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 771 · function

```
TOptional<FMaterialCustomOutputAttributeDefintion> FMaterialAttributeDefinitionMap::GetCustomAttributeCopy(const FString & AttributeName)
```

AST · строки 771–784

```
773 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
775 Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
777   Если (Attribute.AttributeName == AttributeName)
779     Возвращает Attribute
783 Возвращает TOptional<FMaterialCustomOutputAttributeDefintion>()
```

<a id="sym-1334148"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttribute

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 786 · function

```
const FMaterialCustomOutputAttributeDefintion * FMaterialAttributeDefinitionMap::GetCustomAttribute(const FGuid & AttributeID)
```

AST · строки 786–800

```
789 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
791 Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
793   Если (Attribute.AttributeID == AttributeID)
795     Возвращает &Attribute
799 Возвращает nullptr
```

<a id="sym-1334149"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeCopy

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 802 · function

```
TOptional<FMaterialCustomOutputAttributeDefintion> FMaterialAttributeDefinitionMap::GetCustomAttributeCopy(const FGuid & AttributeID)
```

AST · строки 802–815

```
804 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
806 Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
808   Если (Attribute.AttributeID == AttributeID)
810     Возвращает Attribute
814 Возвращает TOptional<FMaterialCustomOutputAttributeDefintion>()
```

<a id="sym-1334150"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeList

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 817 · function

```
void FMaterialAttributeDefinitionMap::GetCustomAttributeList(TArray<FMaterialCustomOutputAttributeDefintion> & CustomAttributeList)
```

AST · строки 817–826

```
819 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
821 Вызывает CustomAttributeList.Empty(GMaterialPropertyAttributesMap.CustomAttributes.Num())
822 Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
824   Вызывает CustomAttributeList.Add(Attribute)
```

<a id="sym-1334151"></a>

## FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 828 · function

```
const TArray<FGuid> & FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList()
```

Границы Ctags · строки 828–833

```
831 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
832 Возвращает GMaterialPropertyAttributesMap.OrderedVisibleAttributeList
```

<a id="sym-1334152"></a>

## FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::FReadLockedOrderVisibleAttributeList

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 835 · function

```
FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::FReadLockedOrderVisibleAttributeList()
```

Передаёт управление UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 835–839

```
838 Вызывает UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock.ReadLock()
```

<a id="sym-1334153"></a>

## FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::~FReadLockedOrderVisibleAttributeList

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 841 · function

```
FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::~FReadLockedOrderVisibleAttributeList()
```

Передаёт управление UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 841–844

```
843 Вызывает UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock.ReadUnlock()
```

<a id="sym-1334154"></a>

## FMaterialAttributeDefinitionMap::GetReadLockedOrderedVisibleAttributeList

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 846 · function

```
FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList FMaterialAttributeDefinitionMap::GetReadLockedOrderedVisibleAttributeList()
```

Возвращает результат FReadLockedOrderVisibleAttributeList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает FReadLockedOrderVisibleAttributeList()
```

<a id="sym-1334155"></a>

## FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 852 · function

```
uint64 FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask(TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions)
```

Возвращает результат GetConnectedMaterialAttributesBitmask_Internal с аргументами Expressions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает GetConnectedMaterialAttributesBitmask_Internal(Expressions)
```

<a id="sym-1334156"></a>

## FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 857 · function

```
uint64 FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask(TConstArrayView<UMaterialExpression * > Expressions)
```

Возвращает результат GetConnectedMaterialAttributesBitmask_Internal с аргументами Expressions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает GetConnectedMaterialAttributesBitmask_Internal(Expressions)
```

<a id="sym-1334157"></a>

## FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask_Internal

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 863 · function

```
uint64 FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask_Internal(const ExpressionsArrayType & Expressions)
```

AST · строки 863–891

```
865 Объявляет — uint64 Out = 0ull;
866 Перебор — for (const UMaterialExpression* Expression : Expressions)
868   Если (Expression)
870     Если (Expression->IsA(UMaterialExpressionSetMaterialAttributes::StaticClass()))
872       Объявляет — const UMaterialExpressionSetMaterialAttributes* Attr = Cast<UMaterialExpressionSetMaterialAttributes>(Expression);
873       Обновляет Out операцией |= с Attr->GetConnectedInputs()
875     Иначе
875       Если (Expression->IsA(UMaterialExpressionMakeMaterialAttributes::StaticClass()))
877         Объявляет — const UMaterialExpressionMakeMaterialAttributes* Attr = Cast<UMaterialExpressionMakeMaterialAttributes>(Expression);
878         Обновляет Out операцией |= с Attr->GetConnectedInputs()
880       Иначе
880         Если (Expression->IsA(UMaterialExpressionMaterialFunctionCall::StaticClass()))
882           Объявляет — const UMaterialExpressionMaterialFunctionCall* Attr = Cast<UMaterialExpressionMaterialFunctionCall>(Expression);
883           Если (Attr->MaterialFunction)
885             Обновляет Out операцией |= с GetConnectedMaterialAttributesBitmask(Attr->MaterialFunction->GetExpressions())
890 Возвращает Out
```

<a id="sym-1334158"></a>

## FMaterialAttributeDefinitionMap::GetCustomOutputNodesBitmask

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 893 · function

```
uint64 FMaterialAttributeDefinitionMap::GetCustomOutputNodesBitmask(TConstArrayView<UMaterialExpressionCustomOutput * > Expressions)
```

AST · строки 893–930

```
895 Объявляет — uint64 Out = 0ull;
896 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
898 Перебор — for (const UMaterialExpressionCustomOutput* Expression : Expressions)
900   Если (Expression)
905     Объявляет — bool bHasConnectedInput = false;
906     Цикл — for (int32 InputIndex = 0, NumInputs = Expression->CountInputs(); InputIndex < NumInputs; ++InputIndex)
908       Объявляет — const FExpressionInput* ExpressionInput = Expression->GetInput(InputIndex);
909       Если (ExpressionInput && ExpressionInput->IsConnected())
911         Записывает в bHasConnectedInput значение true
912         Выходит из ближайшего цикла или switch — break;
915     Если (!bHasConnectedInput)
917       Переходит к следующей итерации — continue;
920     Перебор — for (auto& Attribute : GMaterialPropertyAttributesMap.CustomAttributes)
922       Если (Expression->IsA(Attribute.CustomOutputExpressionStaticClass))
924         Обновляет Out операцией |= с GetBitmaskInLock(Attribute.AttributeID)
929 Возвращает Out
```

<a id="sym-1334159"></a>

## FMaterialAttributeDefinitionMap::GetAttributeNameToIDList

Source/Runtime/Engine/Private/Materials/MaterialAttributeDefinitionMap.cpp, строка 933 · function

```
void FMaterialAttributeDefinitionMap::GetAttributeNameToIDList(TArray<TPair<FString,FGuid>> & NameToIDList)
```

AST · строки 933–943

```
935 Объявляет — FReadScopeLock ReadScopeLock(UE::MaterialAttributeDefinitionMap::GlobalDDCStringLock);
937 Вызывает NameToIDList.Empty(GMaterialPropertyAttributesMap.OrderedVisibleAttributeList.Num())
938 Перебор — for (const FGuid& AttributeID : GMaterialPropertyAttributesMap.OrderedVisibleAttributeList)
940   Объявляет — FMaterialAttributeDefintion* Attribute = GMaterialPropertyAttributesMap.Find(AttributeID);
941   Вызывает NameToIDList.Emplace(Attribute->AttributeName, AttributeID)
```

<a id="sym-1334160"></a>

## FParameterAssetPathsEntry::ToString

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 66 · function

```
FString FParameterAssetPathsEntry::ToString() const
```

AST · строки 66–85

```
68 Объявляет — FString Result;
69 Перебор — for (const auto& Element : AssetPaths)
71   Объявляет — const FString& AssetPath = Element.Key;
72   Объявляет — const int32 PathCounter = Element.Value;
74   Если (PathCounter > 1)
76     Обновляет Result операцией += с FString::Printf(TEXT("\n %dx %s"), PathCounter, *AssetPath)
78   Иначе
80     Обновляет Result операцией += с FString::Printf(TEXT("\n %s"), *AssetPath)
84 Возвращает Result
```

<a id="sym-1334161"></a>

## FMaterialCachedExpressionData::FMaterialCachedExpressionData

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 87 · function

```
FMaterialCachedExpressionData::FMaterialCachedExpressionData()
```

AST · строки 87–109

```
88 Инициализирует — : FunctionInfosStateCRC(0xffffffff) , bHasMaterialLayers(false) , bHasRuntimeVirtualTextureOutput(false) , bHasFirstPersonOutput(false) , bUsesTemporalResponsiveness(false) , bUsesMotionVectorWorldOffset(false) , bSamplesMaterialCache(false) , bHasMaterialCacheOutput(false) , bMaterialCacheHasNonUVDerivedExpression(false) , bHasSceneColor(false) , bHasPerInstanceCustomData(false) , bHasPerInstanceRandom(false) , bHasVertexInterpolator(false) , bHasCustomizedUVs(false) , bHasMeshPaintTexture(false) , bHasWorldPosition(false)
105 Вызывает QualityLevelsUsed.AddDefaulted(EMaterialQualityLevel::Num)
106 Ветка препроцессора — #if WITH_EDITORONLY_DATA
107   Записывает в EditorOnlyData значение MakeShared<FMaterialCachedExpressionEditorOnlyData>()
```

<a id="sym-1334162"></a>

## FMaterialCachedExpressionData::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 111 · function

```
void FMaterialCachedExpressionData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 111–132

```
113 Ветка препроцессора — #if WITH_EDITORONLY_DATA
114   Вызывает Collector.AddStableReferenceArray(&EditorOnlyData->EditorReferencedDefaultTextures)
116 Вызывает Collector.AddStableReferenceArray(&ReferencedTextureCollections)
117 Перебор — for (TPair<FName, TObjectPtr<ULandscapeGrassType>>& ItPair : NamedGrassTypes)
119   Вызывает Collector.AddStableReference(&ItPair.Value)
121 Вызывает Collector.AddStableReferenceArray(&MaterialCacheTags)
122 Вызывает Collector.AddStableReferenceArray(&MaterialLayers.Layers)
123 Вызывает Collector.AddStableReferenceArray(&MaterialLayers.Blends)
124 Перебор — for (FMaterialFunctionInfo& FunctionInfo : FunctionInfos)
126   Вызывает Collector.AddStableReference(&FunctionInfo.Function)
128 Перебор — for (FMaterialParameterCollectionInfo& ParameterCollectionInfo : ParameterCollectionInfos)
130   Вызывает Collector.AddStableReference(&ParameterCollectionInfo.ParameterCollection)
```

<a id="sym-1334163"></a>

## FMaterialCachedExpressionData::AppendReferencedFunctionIdsTo

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 134 · function

```
void FMaterialCachedExpressionData::AppendReferencedFunctionIdsTo(TArray<FGuid> & Ids) const
```

AST · строки 134–141

```
136 Вызывает Ids.Reserve(Ids.Num() + FunctionInfos.Num())
137 Перебор — for (const FMaterialFunctionInfo& FunctionInfo : FunctionInfos)
139   Вызывает Ids.AddUnique(FunctionInfo.StateId)
```

<a id="sym-1334164"></a>

## FMaterialCachedExpressionData::AppendReferencedParameterCollectionIdsTo

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 143 · function

```
void FMaterialCachedExpressionData::AppendReferencedParameterCollectionIdsTo(TArray<FGuid> & Ids) const
```

AST · строки 143–150

```
145 Вызывает Ids.Reserve(Ids.Num() + ParameterCollectionInfos.Num())
146 Перебор — for (const FMaterialParameterCollectionInfo& CollectionInfo : ParameterCollectionInfos)
148   Вызывает Ids.AddUnique(CollectionInfo.StateId)
```

<a id="sym-1334165"></a>

## FMaterialCachedExpressionData::GetExternalCodeReferencesHash

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 152 · function

```
uint64 FMaterialCachedExpressionData::GetExternalCodeReferencesHash() const
```

AST · строки 152–170

```
154 Объявляет — FXxHash64Builder Hasher;
155 Перебор — for (const TObjectPtr<UClass>& ExternalCodeExpressionClass : ReferencedExternalCodeExpressionClasses)
157   Если (const UObject* DefaultExternalCodeExpression = ExternalCodeExpressionClass->GetDefaultObject())
159     Объявляет — const UMaterialExpressionExternalCodeBase* ExternalCodeExpressionBase = CastChecked<UMaterialExpressionExternalCodeBase>(DefaultExternalCodeExpression);
160     Перебор — for (const FName& ExternalCodeIdentifier : ExternalCodeExpressionBase->ExternalCodeIdentifiers)
162       Если (const FMaterialExternalCodeDeclaration* ExternalCodeDeclaration = MaterialExternalCodeRegistry::Get().FindExternalCode(ExternalCodeIdentifier))
164         Вызывает ExternalCodeDeclaration->UpdateHash(Hasher)
169 Возвращает Hasher.Finalize().Hash
```

<a id="sym-1334166"></a>

## TryAddParameter

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 173 · function

```
bool TryAddParameter(FMaterialCachedExpressionData & CachedData,EMaterialParameterType Type,const FMaterialParameterInfo & ParameterInfo,const FMaterialCachedParameterEditorInfo & InEditorInfo,int32 & OutIndex,TOptional<FMaterialCachedParameterEditorInfo> & OutPreviousEditorInfo)
```

AST · строки 173–220

```
180 Вызывает check(CachedData.EditorOnlyData)
181 Объявляет — FMaterialCachedParameterEntry& Entry = CachedData.GetParameterTypeEntry(Type);
182 Объявляет — FMaterialCachedParameterEditorEntry& EditorEntry = CachedData.EditorOnlyData->EditorEntries[(int32)Type];
184 Объявляет — FSetElementId ElementId = Entry.ParameterInfoSet.FindId(ParameterInfo);
185 Записывает в OutIndex значение INDEX_NONE
186 Если (!ElementId.IsValidId())
188   Записывает в ElementId значение Entry.ParameterInfoSet.Add(ParameterInfo)
189   Записывает в OutIndex значение ElementId.AsInteger()
190   Вызывает EditorEntry.EditorInfo.Insert(InEditorInfo, OutIndex)
192   Вызывает check(Entry.ParameterInfoSet.Num() == EditorEntry.EditorInfo.Num())
193   Возвращает true
198 Записывает в OutIndex значение ElementId.AsInteger()
200 Объявляет — FMaterialCachedParameterEditorInfo& EditorInfo = EditorEntry.EditorInfo[OutIndex];
202 Вызывает OutPreviousEditorInfo.Emplace(EditorInfo)
204 Если (!EditorInfo.ExpressionGuid.IsValid())
206   Записывает в EditorInfo.ExpressionGuid значение InEditorInfo.ExpressionGuid
208 Если (EditorInfo.Description.IsEmpty())
210   Записывает в EditorInfo.Description значение InEditorInfo.Description
212 Если (EditorInfo.Group.IsNone())
214   Записывает в EditorInfo.Group значение InEditorInfo.Group
215   Записывает в EditorInfo.SortPriority значение InEditorInfo.SortPriority
219 Возвращает false
```

<a id="sym-1334167"></a>

## FMaterialCachedExpressionData::GetParameterValueAsText

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 222 · function

```
FString FMaterialCachedExpressionData::GetParameterValueAsText(const FMaterialParameterMetadata & ParameterMeta)
```

AST · строки 222–270

```
224 Выбор ветви — switch (ParameterMeta.Value.Type)
226   Ветка EMaterialParameterType::Scalar
227     Возвращает FString::Printf(TEXT("%f"), ParameterMeta.Value.AsScalar())
229   Ветка EMaterialParameterType::Vector
230     Возвращает ParameterMeta.Value.AsLinearColor().ToString()
232   Ветка EMaterialParameterType::DoubleVector
233     Возвращает ParameterMeta.Value.AsVector4d().ToString()
235   Ветка EMaterialParameterType::Texture
236     Возвращает TSoftObjectPtr<UTexture>(ParameterMeta.Value.Texture).ToString()
238   Ветка EMaterialParameterType::TextureCollection
239     Возвращает TSoftObjectPtr<UTextureCollection>(ParameterMeta.Value.TextureCollection).ToString()
241   Ветка EMaterialParameterType::ParameterCollection
242     Возвращает TSoftObjectPtr<UMaterialParameterCollection>(ParameterMeta.Value.ParameterCollection).ToString()
244   Ветка EMaterialParameterType::Font
245     Возвращает FString::Printf(TEXT("%s(%i)"), *TSoftObjectPtr<UFont>(ParameterMeta.Value.Font.Value).ToString(), ParameterMeta.Value.Font.Page)
247   Ветка EMaterialParameterType::RuntimeVirtualTexture
248     Возвращает TSoftObjectPtr<URuntimeVirtualTexture>(ParameterMeta.Value.RuntimeVirtualTexture).ToString()
250   Ветка EMaterialParameterType::SparseVolumeTexture
251     Возвращает TSoftObjectPtr<USparseVolumeTexture>(ParameterMeta.Value.SparseVolumeTexture).ToString()
253   Ветка EMaterialParameterType::StaticSwitch
254     Возвращает FString::Printf(TEXT("%s%s"), ParameterMeta.Value.AsStaticSwitch() ? TEXT("true") : TEXT("false"), ParameterMeta.bDynamicSwitchParameter ? TEXT("(dynamic)") : TEXT(""))
257   Ветка EMaterialParameterType::StaticComponentMask
259     Объявляет — const FStaticComponentMaskValue MaskValue = ParameterMeta.Value.AsStaticComponentMask();
260     Возвращает FString::Printf(TEXT("R=%s,G=%s,B=%s,A=%s") , MaskValue.R ? TEXT("true") : TEXT("false") , MaskValue.G ? TEXT("true") : TEXT("false") , MaskValue.B ? TEXT("true") : TEXT("false") , MaskValue.A ? TEXT("true") : TEXT("false"))
266   Ветка default
267     Возвращает {}
```

<a id="sym-1334168"></a>

## FMaterialCachedExpressionData::CheckDuplicateParameterValuesEqual

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 273 · function

```
bool FMaterialCachedExpressionData::CheckDuplicateParameterValuesEqual(const int32 InExistingParamIdx,const FMaterialParameterMetadata & DuplicateParameterMeta)
```

AST · строки 273–313

```
275 Выбор ветви — switch (DuplicateParameterMeta.Value.Type)
277   Ветка EMaterialParameterType::Scalar
278     Возвращает ScalarValues[InExistingParamIdx] == DuplicateParameterMeta.Value.AsScalar()
280   Ветка EMaterialParameterType::Vector
281     Возвращает VectorValues[InExistingParamIdx] == DuplicateParameterMeta.Value.AsLinearColor()
283   Ветка EMaterialParameterType::DoubleVector
284     Возвращает DoubleVectorValues[InExistingParamIdx] == DuplicateParameterMeta.Value.AsVector4d()
286   Ветка EMaterialParameterType::Texture
287     Возвращает TextureValues[InExistingParamIdx] == DuplicateParameterMeta.Value.Texture
289   Ветка EMaterialParameterType::TextureCollection
290     Возвращает TextureCollectionValues[InExistingParamIdx] == DuplicateParameterMeta.Value.TextureCollection
292   Ветка EMaterialParameterType::ParameterCollection
293     Возвращает ParameterCollectionValues[InExistingParamIdx] == DuplicateParameterMeta.Value.ParameterCollection
295   Ветка EMaterialParameterType::Font
296     Возвращает FontValues[InExistingParamIdx] == DuplicateParameterMeta.Value.Font.Value && FontPageValues[InExistingParamIdx] == DuplicateParameterMeta.Value.Font.Page
298   Ветка EMaterialParameterType::RuntimeVirtualTexture
299     Возвращает RuntimeVirtualTextureValues[InExistingParamIdx] == DuplicateParameterMeta.Value.RuntimeVirtualTexture
301   Ветка EMaterialParameterType::SparseVolumeTexture
302     Возвращает SparseVolumeTextureValues[InExistingParamIdx] == DuplicateParameterMeta.Value.SparseVolumeTexture
304   Ветка EMaterialParameterType::StaticSwitch
305     Возвращает (StaticSwitchValues[InExistingParamIdx] == DuplicateParameterMeta.Value.AsStaticSwitch()) && (DynamicSwitchValues[InExistingParamIdx] == DuplicateParameterMeta.bDynamicSwitchParameter)
307   Ветка EMaterialParameterType::StaticComponentMask
308     Возвращает EditorOnlyData->StaticComponentMaskValues[InExistingParamIdx] == DuplicateParameterMeta.Value.AsStaticComponentMask()
310   Ветка default
311     Возвращает true
```

<a id="sym-1334169"></a>

## FMaterialCachedExpressionData::InsertParameterValue

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 315 · function

```
void FMaterialCachedExpressionData::InsertParameterValue(const FMaterialParameterMetadata & ParameterMeta,const int32 Index,UObject * & OutReferencedTexture,UTextureCollection * & OutReferencedTextureCollection)
```

AST · строки 315–396

```
317 Выбор ветви — switch (ParameterMeta.Value.Type)
319   Ветка EMaterialParameterType::Scalar
320     Вызывает ScalarValues.Insert(ParameterMeta.Value.AsScalar(), Index)
321     Вызывает EditorOnlyData->ScalarMinMaxValues.Insert(FVector2D(ParameterMeta.ScalarMin, ParameterMeta.ScalarMax), Index)
322     Вызывает EditorOnlyData->ScalarEnumerationValues.Insert(ParameterMeta.ScalarEnumeration, Index)
323     Вызывает EditorOnlyData->ScalarEnumerationIndexValues.Insert(ParameterMeta.ScalarEnumerationIndex, Index)
324     Вызывает ScalarPrimitiveDataIndexValues.Insert(ParameterMeta.PrimitiveDataIndex, Index)
325     Если (ParameterMeta.bUsedAsAtlasPosition)
327       Вызывает EditorOnlyData->ScalarCurveValues.Insert(ParameterMeta.ScalarCurve.Get(), Index)
328       Вызывает EditorOnlyData->ScalarCurveAtlasValues.Insert(ParameterMeta.ScalarAtlas.Get(), Index)
329       Записывает в OutReferencedTexture значение ParameterMeta.ScalarAtlas.Get()
331     Иначе
333       Вызывает EditorOnlyData->ScalarCurveValues.Insert(nullptr, Index)
334       Вызывает EditorOnlyData->ScalarCurveAtlasValues.Insert(nullptr, Index)
336     Выходит из ближайшего цикла или switch — break;
338   Ветка EMaterialParameterType::Vector
339     Вызывает VectorValues.Insert(ParameterMeta.Value.AsLinearColor(), Index)
340     Вызывает EditorOnlyData->VectorChannelNameValues.Insert(ParameterMeta.ChannelNames, Index)
341     Вызывает EditorOnlyData->VectorUsedAsChannelMaskValues.Insert(ParameterMeta.bUsedAsChannelMask, Index)
342     Вызывает VectorPrimitiveDataIndexValues.Insert(ParameterMeta.PrimitiveDataIndex, Index)
343     Выходит из ближайшего цикла или switch — break;
345   Ветка EMaterialParameterType::DoubleVector
346     Вызывает DoubleVectorValues.Insert(ParameterMeta.Value.AsVector4d(), Index)
347     Выходит из ближайшего цикла или switch — break;
349   Ветка EMaterialParameterType::Texture
350     Вызывает TextureValues.Insert(ParameterMeta.Value.Texture, Index)
351     Вызывает EditorOnlyData->TextureChannelNameValues.Insert(ParameterMeta.ChannelNames, Index)
352     Записывает в OutReferencedTexture значение ParameterMeta.Value.Texture
353     Выходит из ближайшего цикла или switch — break;
355   Ветка EMaterialParameterType::TextureCollection
356     Вызывает TextureCollectionValues.Insert(ParameterMeta.Value.TextureCollection, Index)
357     Записывает в OutReferencedTextureCollection значение ParameterMeta.Value.TextureCollection
358     Выходит из ближайшего цикла или switch — break;
360   Ветка EMaterialParameterType::ParameterCollection
361     Вызывает ParameterCollectionValues.Insert(ParameterMeta.Value.ParameterCollection, Index)
362     Выходит из ближайшего цикла или switch — break;
364   Ветка EMaterialParameterType::Font
365     Вызывает FontValues.Insert(ParameterMeta.Value.Font.Value, Index)
366     Вызывает FontPageValues.Insert(ParameterMeta.Value.Font.Page, Index)
367     Если (ParameterMeta.Value.Font.Value && ParameterMeta.Value.Font.Value->Textures.IsValidIndex(ParameterMeta.Value.Font.Page))
369       Записывает в OutReferencedTexture значение ParameterMeta.Value.Font.Value->Textures[ParameterMeta.Value.Font.Page]
371     Выходит из ближайшего цикла или switch — break;
373   Ветка EMaterialParameterType::RuntimeVirtualTexture
374     Вызывает RuntimeVirtualTextureValues.Insert(ParameterMeta.Value.RuntimeVirtualTexture, Index)
375     Записывает в OutReferencedTexture значение ParameterMeta.Value.RuntimeVirtualTexture
376     Выходит из ближайшего цикла или switch — break;
378   Ветка EMaterialParameterType::SparseVolumeTexture
379     Вызывает SparseVolumeTextureValues.Insert(ParameterMeta.Value.SparseVolumeTexture, Index)
380     Записывает в OutReferencedTexture значение ParameterMeta.Value.SparseVolumeTexture
381     Выходит из ближайшего цикла или switch — break;
383   Ветка EMaterialParameterType::StaticSwitch
384     Вызывает StaticSwitchValues.Insert(ParameterMeta.Value.AsStaticSwitch(), Index)
385     Вызывает DynamicSwitchValues.Insert(ParameterMeta.bDynamicSwitchParameter, Index)
386     Выходит из ближайшего цикла или switch — break;
388   Ветка EMaterialParameterType::StaticComponentMask
389     Вызывает EditorOnlyData->StaticComponentMaskValues.Insert(ParameterMeta.Value.AsStaticComponentMask(), Index)
390     Выходит из ближайшего цикла или switch — break;
392   Ветка default
393     Вызывает checkNoEntry()
394     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334170"></a>

## FMaterialCachedExpressionData::AddParameter

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 398 · function

```
void FMaterialCachedExpressionData::AddParameter(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & ParameterMeta,const FString & InAssetPath,UObject * & OutReferencedTexture,UTextureCollection * & OutReferencedTextureCollection,UMaterialExpression * InExpression)
```

AST · строки 398–428

```
400 Вызывает check(EditorOnlyData)
402 Если (!InAssetPath.IsEmpty())
404   Объявляет — FParameterAssetPathsEntry& Entry = EditorOnlyData->AssetPathsMap.FindOrAdd(ParameterInfo.Name);
405   Объявляет — TMap<FString, int32>& AssetPaths = Entry.AssetPaths;
407   Объявляет — int32& PathsCounter = AssetPaths.FindOrAdd(InAssetPath);
408   Операция — ++PathsCounter
411 Объявляет — const FMaterialCachedParameterEditorInfo EditorInfo(ParameterMeta.ExpressionGuid, ParameterMeta.Description, ParameterMeta.Group, ParameterMeta.SortPriority);
412 Объявляет — int32 Index = INDEX_NONE;
413 Объявляет — TOptional<FMaterialCachedParameterEditorInfo> PreviousEditorInfo;
415 Объявляет — const bool bNonDuplicate = TryAddParameter(*this, ParameterMeta.Value.Type, ParameterInfo, EditorInfo, Index, PreviousEditorInfo);
416 Если (bNonDuplicate)
418   Вызывает InsertParameterValue(ParameterMeta, Index, OutReferencedTexture, OutReferencedTextureCollection)
421 Объявляет — FParsedExpressionData ExpressionData;
422 Записывает в ExpressionData.ParameterIdx значение Index
423 Записывает в ExpressionData.ParameterMeta значение ParameterMeta
424 Записывает в ExpressionData.Expression значение InExpression
425 Записывает в ExpressionData.ParameterName значение ParameterInfo.Name
427 Вызывает ParsedExpressions.Add(ExpressionData)
```

<a id="sym-1334171"></a>

## FMaterialCachedExpressionData::UpdateForFunction

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 430 · function

```
void FMaterialCachedExpressionData::UpdateForFunction(const FMaterialCachedExpressionContext & Context,UMaterialFunctionInterface * Function,EMaterialParameterAssociation Association,int32 ParameterIndex)
```

AST · строки 430–459

```
432 Если (!Function)
434   Завершает вызов без значения
439 Объявляет — FMaterialCachedExpressionContext LocalContext(Context);
440 Записывает в LocalContext.CurrentFunction значение Function
441 Записывает в LocalContext.bUpdateFunctionExpressions значение false
443 Объявляет — FMaterialCachedExpressionData* Self = this;
444 Объявляет — auto ProcessFunction = [Self, &LocalContext, Association, ParameterIndex](UMaterialFunctionInterface* InFunction) -> bool { Self->UpdateForExpressions(LocalContext, InFunction->GetExpressions(), Association, ParameterIndex); FMaterialFunctionInfo NewFunctionInfo; NewFunctionInfo.Function = InFunction; NewFunctionInfo.StateId = InFunction->StateId; Self->FunctionInfos.Add(NewFunctionInfo); Self->FunctionInfosStateCRC = FCrc::TypeCrc32(InFunction->StateId, Self->FunctionInfosStateCRC); return true; };
456 Вызывает Function->IterateDependentFunctions(ProcessFunction)
458 Вызывает ProcessFunction(Function)
```

<a id="sym-1334172"></a>

## FMaterialCachedExpressionData::UpdateForFunction::__anon8a1c842a0102

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 445 · function

```
bool FMaterialCachedExpressionData::UpdateForFunction::__anon8a1c842a0102(UMaterialFunctionInterface* InFunction)
```

Лямбда AST · строки 445–455

```
444 Захват лямбды — [Self, &LocalContext, Association, ParameterIndex]
446 Вызывает Self->UpdateForExpressions(LocalContext, InFunction->GetExpressions(), Association, ParameterIndex)
448 Объявляет — FMaterialFunctionInfo NewFunctionInfo;
449 Записывает в NewFunctionInfo.Function значение InFunction
450 Записывает в NewFunctionInfo.StateId значение InFunction->StateId
451 Вызывает Self->FunctionInfos.Add(NewFunctionInfo)
452 Записывает в Self->FunctionInfosStateCRC значение FCrc::TypeCrc32(InFunction->StateId, Self->FunctionInfosStateCRC)
454 Возвращает true
```

<a id="sym-1334173"></a>

## FMaterialCachedExpressionData::UpdateForLayerFunctions

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 461 · function

```
void FMaterialCachedExpressionData::UpdateForLayerFunctions(const FMaterialCachedExpressionContext & Context,const FMaterialLayersFunctions & LayerFunctions)
```

AST · строки 461–472

```
463 Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerFunctions.Layers.Num(); ++LayerIndex)
465   Вызывает UpdateForFunction(Context, LayerFunctions.Layers[LayerIndex], LayerParameter, LayerIndex)
468 Цикл — for (int32 BlendIndex = 0; BlendIndex < LayerFunctions.Blends.Num(); ++BlendIndex)
470   Вызывает UpdateForFunction(Context, LayerFunctions.Blends[BlendIndex], BlendParameter, BlendIndex)
```

<a id="sym-1334174"></a>

## FMaterialCachedExpressionData::UpdateForExpressions

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 474 · function

```
void FMaterialCachedExpressionData::UpdateForExpressions(const FMaterialCachedExpressionContext & Context,TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,EMaterialParameterAssociation Association,int32 ParameterIndex)
```

AST · строки 474–834

```
476 Вызывает check(EditorOnlyData)
477 Объявляет — static const FGuid FirstPersonInterpolationAlphaGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("FirstPersonInterpolationAlpha"));
478 Объявляет — static const FGuid TemporalResponsivenessGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("TemporalResponsiveness"));
479 Объявляет — static const FGuid MotionVectorWorldOffsetGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("MotionVectorWorldOffset"));
483 Если (Substrate::IsSubstrateEnabled() && !Substrate::IsSubstrateBlendableGBufferEnabled(GMaxRHIShaderPlatform))
485   Объявляет — uint32 ReferenceClosurePerPixelCount = Substrate::GetClosurePerPixel(GMaxRHIShaderPlatform, Substrate::IgnoreMaterialQualityLevelsForClosurePerPixel);
486   Цикл — for (int32 MaterialQualityLevel = 0; MaterialQualityLevel < EMaterialQualityLevel::Num; MaterialQualityLevel++)
488     Если (ReferenceClosurePerPixelCount != Substrate::GetClosurePerPixel(GMaxRHIShaderPlatform, MaterialQualityLevel))
490       Записывает в QualityLevelsUsed[MaterialQualityLevel] значение true
495 Перебор — for (UMaterialExpression* Expression : Expressions)
497   Если (!Expression)
499     Переходит к следующей итерации — continue;
502   Объявляет — UObject* ReferencedTexture = nullptr;
503   Объявляет — UTextureCollection* ReferencedTextureCollection = nullptr;
506   Объявляет — TArray<FName> ShaderTags;
507   Вызывает Expression->GetShaderTags(ShaderTags)
508   Вызывает EditorOnlyData->ShaderTags.Append(ShaderTags)
510   Объявляет — FMaterialParameterMetadata ParameterMeta;
511   Объявляет — FText ErrorContext;
512   Если (Expression->GetParameterValue(ParameterMeta))
514     Объявляет — const FName ParameterName = Expression->GetParameterName();
517     Если (Context.CurrentFunction)
519       Объявляет — FMaterialParameterMetadata OverrideParameterMeta;
520       Если (Context.CurrentFunction->GetParameterOverrideValue(ParameterMeta.Value.Type, ParameterName, OverrideParameterMeta))
522         Записывает в ParameterMeta.Value значение OverrideParameterMeta.Value
523         Записывает в ParameterMeta.ExpressionGuid значение OverrideParameterMeta.ExpressionGuid
524         Записывает в ParameterMeta.bUsedAsAtlasPosition значение OverrideParameterMeta.bUsedAsAtlasPosition
525         Записывает в ParameterMeta.ScalarAtlas значение OverrideParameterMeta.ScalarAtlas
526         Записывает в ParameterMeta.ScalarCurve значение OverrideParameterMeta.ScalarCurve
530     Объявляет — const FMaterialParameterInfo ParameterInfo(ParameterName, Association, ParameterIndex);
532     Объявляет — const FString AssetPath = Expression->GetAssetPathName();
535     Вызывает AddParameter(ParameterInfo, ParameterMeta, AssetPath, ReferencedTexture, ReferencedTextureCollection, Expression)
537   Иначе
539     Объявляет — FParsedExpressionData ExpressionData;
540     Записывает в ExpressionData.Expression значение Expression
541     Вызывает ParsedExpressions.Add(ExpressionData)
545   Если (ReferencedTexture)
547     Вызывает EditorOnlyData->EditorReferencedDefaultTextures.AddUnique(ReferencedTexture)
549   Иначе
549     Если (ReferencedTextureCollection)
551       Вызывает ReferencedTextureCollections.AddUnique(ReferencedTextureCollection)
553     Иначе
553       Если (UTextureCollection* TextureCollection = Expression->GetReferencedTextureCollection())
555         Вызывает ReferencedTextureCollections.AddUnique(TextureCollection)
557       Иначе
557         Если (Expression->CanReferenceTexture())
560           Объявляет — const UMaterialExpression::ReferencedTextureArray ExpressionReferencedTextures = Expression->GetReferencedTextures();
561           Перебор — for (UObject* ExpressionReferencedTexture : ExpressionReferencedTextures)
563             Вызывает EditorOnlyData->EditorReferencedDefaultTextures.AddUnique(ExpressionReferencedTexture)
567   Вызывает Expression->GetLandscapeLayerNames(EditorOnlyData->LandscapeLayerNames)
569   Вызывает Expression->GetIncludeFilePaths(EditorOnlyData->ExpressionIncludeFilePaths)
571   Если (UMaterialExpressionUserSceneTexture* ExpressionUserSceneTexture = Cast<UMaterialExpressionUserSceneTexture>(Expression))
573     Если (!ExpressionUserSceneTexture->UserSceneTexture.IsNone())
575       Вызывает EditorOnlyData->UserSceneTextureInputs.Add(ExpressionUserSceneTexture->UserSceneTexture)
579   Если (UMaterialExpressionExternalCodeBase* ExternalCodeExpression = Cast<UMaterialExpressionExternalCodeBase>(Expression))
581     Вызывает ReferencedExternalCodeExpressionClasses.AddUnique(Expression->GetClass())
584   Если (UMaterialExpressionCollectionParameter* ExpressionCollectionParameter = Cast<UMaterialExpressionCollectionParameter>(Expression))
586     Объявляет — UMaterialParameterCollection* Collection = ExpressionCollectionParameter->Collection;
587     Если (Collection)
589       Объявляет — FMaterialParameterCollectionInfo NewInfo;
590       Записывает в NewInfo.ParameterCollection значение Collection
591       Записывает в NewInfo.StateId значение Collection->StateId
592       Вызывает ParameterCollectionInfos.AddUnique(NewInfo)
595   Иначе
595     Если (UMaterialExpressionCollectionTransform* ExpressionCollectionTransform = Cast<UMaterialExpressionCollectionTransform>(Expression))
597       Объявляет — UMaterialParameterCollection* Collection = ExpressionCollectionTransform->Collection;
598       Если (Collection)
600         Объявляет — FMaterialParameterCollectionInfo NewInfo;
601         Записывает в NewInfo.ParameterCollection значение Collection
602         Записывает в NewInfo.StateId значение Collection->StateId
603         Вызывает ParameterCollectionInfos.AddUnique(NewInfo)
606     Иначе
606       Если (UMaterialExpressionDynamicParameter* ExpressionDynamicParameter = Cast< UMaterialExpressionDynamicParameter>(Expression))
608         Вызывает DynamicParameterNames.Empty(ExpressionDynamicParameter->ParamNames.Num())
609         Перебор — for (const FString& Name : ExpressionDynamicParameter->ParamNames)
611           Вызывает DynamicParameterNames.Add(*Name)
614       Иначе
614         Если (UMaterialExpressionLandscapeGrassOutput* ExpressionGrassOutput = Cast<UMaterialExpressionLandscapeGrassOutput>(Expression))
616           Перебор — for (const FGrassInput& Input : ExpressionGrassOutput->GrassTypes)
618             Вызывает NamedGrassTypes.Add(Input.Name, Input.GrassType)
621         Иначе
621           Если (UMaterialExpressionQualitySwitch* QualitySwitchNode = Cast<UMaterialExpressionQualitySwitch>(Expression))
623             Объявляет — const FExpressionInput DefaultInput = QualitySwitchNode->Default.GetTracedInput();
625             Цикл — for (int32 InputIndex = 0; InputIndex < EMaterialQualityLevel::Num; InputIndex++)
627               Если (QualitySwitchNode->Inputs[InputIndex].IsConnected())
631                 Объявляет — const FExpressionInput Input = QualitySwitchNode->Inputs[InputIndex].GetTracedInput();
632                 Если (Input.Expression != DefaultInput.Expression || Input.OutputIndex != DefaultInput.OutputIndex)
635                   Записывает в QualityLevelsUsed[InputIndex] значение true
640           Иначе
640             Если (Expression->IsA(UMaterialExpressionRuntimeVirtualTextureOutput::StaticClass()))
642               Записывает в bHasRuntimeVirtualTextureOutput значение true
644             Иначе
644               Если (Expression->IsA(UMaterialExpressionFirstPersonOutput::StaticClass()))
646                 Записывает в bHasFirstPersonOutput значение true
648               Иначе
648                 Если (UMaterialExpressionTemporalResponsivenessOutput* TemporalResponsivenessOutputNode = Cast<UMaterialExpressionTemporalResponsivenessOutput>(Expression))
650                   Если (TemporalResponsivenessOutputNode->Input.IsConnected())
652                     Записывает в bUsesTemporalResponsiveness значение true
655                 Иначе
655                   Если (UMaterialExpressionMotionVectorWorldOffsetOutput* MotionVectorWorldOffsetOutputNode = Cast<UMaterialExpressionMotionVectorWorldOffsetOutput>(Expression))
657                     Если (MotionVectorWorldOffsetOutputNode->Input.IsConnected())
659                       Записывает в bUsesMotionVectorWorldOffset значение true
662                   Иначе
662                     Если (UMaterialExpressionMaterialCache* ExpressionCache = Cast<UMaterialExpressionMaterialCache>(Expression))
664                       Вызывает MaterialCacheTags.Add(ExpressionCache->Tag)
667                       Записывает в bSamplesMaterialCache значение true
670                       Записывает в bHasMaterialCacheOutput значение !ExpressionCache->bIsSample
672                     Иначе
672                       Если (Expression->IsA(UMaterialExpressionSceneColor::StaticClass()))
674                         Записывает в bHasSceneColor значение true
676                       Иначе
676                         Если (Expression->IsA(UMaterialExpressionPerInstanceRandom::StaticClass()))
678                           Записывает в bHasPerInstanceRandom значение true
680                         Иначе
680                           Если (Expression->IsA(UMaterialExpressionPerInstanceCustomData::StaticClass()))
682                             Записывает в bHasPerInstanceCustomData значение true
684                           Иначе
684                             Если (Expression->IsA(UMaterialExpressionPerInstanceCustomData3Vector::StaticClass()))
686                               Записывает в bHasPerInstanceCustomData значение true
688                             Иначе
688                               Если (Expression->IsA(UMaterialExpressionVertexInterpolator::StaticClass()))
690                                 Записывает в bHasVertexInterpolator значение true
692                               Иначе
692                                 Если (Expression->IsA(UMaterialExpressionMeshPaintTextureObject::StaticClass()))
694                                   Записывает в bHasMeshPaintTexture значение true
696                                 Иначе
696                                   Если (Expression->IsA(UMaterialExpressionWorldPosition::StaticClass()))
698                                     Записывает в bHasWorldPosition значение true
700                                   Иначе
700                                     Если (Expression->IsA(UMaterialExpressionActorPositionWS::StaticClass()))
702                                       Записывает в bHasWorldPosition значение true
704                                     Иначе
704                                       Если (UMaterialExpressionMaterialAttributeLayers* LayersExpression = Cast<UMaterialExpressionMaterialAttributeLayers>(Expression))
706                                         Вызывает checkf(Association == GlobalParameter, TEXT("UMaterialExpressionMaterialAttributeLayers can't be nested"))
708                                         Если (!bHasMaterialLayers)
710                                           Объявляет — const FMaterialLayersFunctions& Layers = Context.LayerOverrides ? *Context.LayerOverrides : LayersExpression->DefaultLayers;
711                                           Вызывает UpdateForLayerFunctions(Context, Layers)
712                                           Если (UMaterialExpressionLayerStack* LayerStackExpression = Cast<UMaterialExpressionLayerStack>(LayersExpression))
714                                             Вызывает LayerStackExpression->ResolveLayerInputs()
715                                             Записывает в Layers.LayerStackCache значение LayerStackExpression->GetSharedAvailableFunctionsCache()
719                                           Записывает в bHasMaterialLayers значение true
720                                           Записывает в MaterialLayers значение Layers.GetRuntime()
721                                           Записывает в EditorOnlyData->MaterialLayers значение Layers.EditorOnly
722                                           Вызывает FMaterialLayersFunctions::Validate(MaterialLayers, EditorOnlyData->MaterialLayers)
723                                           Вызывает LayersExpression->RebuildLayerGraph(false)
726                                       Иначе
726                                         Если (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
728                                           Если (Context.bUpdateFunctionExpressions)
730                                             Вызывает UpdateForFunction(Context, FunctionCall->MaterialFunction, GlobalParameter, -1)
734                                             Вызывает FunctionCall->UpdateFromFunctionResource()
737                                         Иначе
737                                           Если (UMaterialExpressionSetMaterialAttributes* SetMatAttributes = Cast<UMaterialExpressionSetMaterialAttributes>(Expression))
739                                             Цикл — for (int32 PinIndex = 0; PinIndex < SetMatAttributes->AttributeSetTypes.Num(); ++PinIndex)
742                                               Объявляет — const FGuid& Guid = SetMatAttributes->AttributeSetTypes[PinIndex];
743                                               Объявляет — const FExpressionInput& AttributeInput = SetMatAttributes->Inputs[PinIndex + 1];
744                                               Объявляет — const EMaterialProperty MaterialProperty = FMaterialAttributeDefinitionMap::GetProperty(Guid);
745                                               Если (AttributeInput.Expression)
747                                                 Вызывает SetPropertyConnected(MaterialProperty)
748                                                 Если (Guid == FirstPersonInterpolationAlphaGuid)
750                                                   Записывает в bHasFirstPersonOutput значение true
752                                                 Иначе
752                                                   Если (Guid == TemporalResponsivenessGuid)
754                                                     Записывает в bUsesTemporalResponsiveness значение true
756                                                   Иначе
756                                                     Если (Guid == MotionVectorWorldOffsetGuid)
758                                                       Записывает в bUsesMotionVectorWorldOffset значение true
763                                           Иначе
763                                             Если (UMaterialExpressionMakeMaterialAttributes* MakeMatAttributes = Cast<UMaterialExpressionMakeMaterialAttributes>(Expression))
765                                               Объявляет — auto SetMatAttributeConditionally = [&](EMaterialProperty InMaterialProperty, bool InIsConnected) { if (InIsConnected) { SetPropertyConnected(InMaterialProperty); } };
773                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_BaseColor, MakeMatAttributes->BaseColor.IsConnected())
774                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Metallic, MakeMatAttributes->Metallic.IsConnected())
775                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Specular, MakeMatAttributes->Specular.IsConnected())
776                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Roughness, MakeMatAttributes->Roughness.IsConnected())
777                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Anisotropy, MakeMatAttributes->Anisotropy.IsConnected())
778                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_EmissiveColor, MakeMatAttributes->EmissiveColor.IsConnected())
779                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Opacity, MakeMatAttributes->Opacity.IsConnected())
780                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_OpacityMask, MakeMatAttributes->OpacityMask.IsConnected())
781                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Normal, MakeMatAttributes->Normal.IsConnected())
782                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Tangent, MakeMatAttributes->Tangent.IsConnected())
783                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_WorldPositionOffset, MakeMatAttributes->WorldPositionOffset.IsConnected())
784                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_SubsurfaceColor, MakeMatAttributes->SubsurfaceColor.IsConnected())
785                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomData0, MakeMatAttributes->ClearCoat.IsConnected())
786                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomData1, MakeMatAttributes->ClearCoatRoughness.IsConnected())
787                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_AmbientOcclusion, MakeMatAttributes->AmbientOcclusion.IsConnected())
788                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Refraction, MakeMatAttributes->Refraction.IsConnected())
789                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs0, MakeMatAttributes->CustomizedUVs[0].IsConnected())
790                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs1, MakeMatAttributes->CustomizedUVs[1].IsConnected())
791                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs2, MakeMatAttributes->CustomizedUVs[2].IsConnected())
792                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs3, MakeMatAttributes->CustomizedUVs[3].IsConnected())
793                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs4, MakeMatAttributes->CustomizedUVs[4].IsConnected())
794                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs5, MakeMatAttributes->CustomizedUVs[5].IsConnected())
795                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs6, MakeMatAttributes->CustomizedUVs[6].IsConnected())
796                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_CustomizedUVs7, MakeMatAttributes->CustomizedUVs[7].IsConnected())
797                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_PixelDepthOffset, MakeMatAttributes->PixelDepthOffset.IsConnected())
798                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_ShadingModel, MakeMatAttributes->ShadingModel.IsConnected())
799                                               Вызывает SetMatAttributeConditionally(EMaterialProperty::MP_Displacement, MakeMatAttributes->Displacement.IsConnected())
801                                             Иначе
801                                               Если (UMaterialExpressionCustom* CustomExpression = Cast<UMaterialExpressionCustom>(Expression))
805                                                 Объявляет — bool bOutputsMaterialAttributes = (CustomExpression->OutputType == CMOT_MaterialAttributes);
806                                                 Цикл — for (int32 Idx = 0; !bOutputsMaterialAttributes && Idx < CustomExpression->AdditionalOutputs.Num(); ++Idx)
808                                                   Объявляет — const FCustomOutput& CustomOutput = CustomExpression->AdditionalOutputs[Idx];
809                                                   Обновляет bOutputsMaterialAttributes операцией |= с (CustomOutput.OutputType == CMOT_MaterialAttributes)
812                                                 Если (bOutputsMaterialAttributes)
814                                                   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < MP_MAX; ++PropertyIndex)
816                                                     Вызывает SetPropertyConnected((EMaterialProperty)PropertyIndex)
823 Если (bHasMaterialCacheOutput)
825   Перебор — for (UMaterialExpression* MaterialExpression : Expressions)
827     Если (MaterialExpression && MaterialCacheIsExpressionNonUVDerived(MaterialExpression, MaterialCacheUVCoordinatesUsedMask))
829       Записывает в bMaterialCacheHasNonUVDerivedExpression значение true
830       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334175"></a>

## FMaterialCachedExpressionData::UpdateForExpressions::__anon8a1c842a0202

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 766 · function

```
FMaterialCachedExpressionData::UpdateForExpressions::__anon8a1c842a0202(EMaterialProperty InMaterialProperty, bool InIsConnected)
```

Лямбда AST · строки 766–771

```
765 Захват лямбды — [&]
767 Если (InIsConnected)
769   Вызывает SetPropertyConnected(InMaterialProperty)
```

<a id="sym-1334176"></a>

## FMaterialCachedExpressionData::UpdatePropertyConnections

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 836 · function

```
void FMaterialCachedExpressionData::UpdatePropertyConnections(UMaterial & Material)
```

AST · строки 836–850

```
838 Если (!Material.bUseMaterialAttributes)
840   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < MP_MAX; ++PropertyIndex)
842     Объявляет — const EMaterialProperty Property = (EMaterialProperty)PropertyIndex;
843     Объявляет — const FExpressionInput* Input = Material.GetExpressionInputForProperty(Property);
844     Если (Input && Input->IsConnected())
846       Вызывает SetPropertyConnected(Property)
```

<a id="sym-1334177"></a>

## FMaterialCachedExpressionData::DoPostAnalyzeChecks

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 853 · function

```
void FMaterialCachedExpressionData::DoPostAnalyzeChecks(const UMaterial & BaseMat)
```

AST · строки 853–919

```
855 Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Material.PedanticErrorChecksEnabled"));
856 Объявляет — const bool bPedanticErrorChecksEnabled = CVar && CVar->GetBool();
858 Перебор — for (const FParsedExpressionData& ParameterData : ParsedExpressions)
866   Объявляет — auto MarkAllPropertiesConnectedForMismatchedMaterialAttributesSwitch = [&](const FExpressionInput& InputA, const FExpressionInput& InputB) { const FExpressionInput TracedA = InputA.GetTracedInput(); const FExpressionInput TracedB = InputB.GetTracedInput(); if (!TracedA.IsConnected() || !TracedB.IsConnected()) { return; } const bool bAIsMaterialAttributes = TracedA.Expression->IsResultMaterialAttributes(TracedA.OutputIndex); const bool bBIsMaterialAttributes = TracedB.Expression->IsResultMaterialAttributes(TracedB.OutputIndex); const bool bAIsSubstrateAttributes = TracedA.Expression->IsResultSubstrateMaterial(TracedA.OutputIndex); const bool bBIsSubstrateAttributes = TracedB.Expression->IsResultSubstrateMaterial(TracedB.OutputIndex); if (bAIsMaterialAttributes != bBIsMaterialAttributes) { for (int32 PropertyIndex = 0; PropertyIndex < MP_MaterialAttributes; ++PropertyIndex) { // Substrate specific property handled separately. if (PropertyIndex != MP_FrontMaterial || bAIsSubstrateAttributes != bBIsSubstrateAttributes) { SetPropertyConnected((EMaterialProperty)PropertyIndex); } } } };
894   Если (UMaterialExpressionStaticSwitch* StaticSwitch = Cast<UMaterialExpressionStaticSwitch>(ParameterData.Expression))
896     Вызывает MarkAllPropertiesConnectedForMismatchedMaterialAttributesSwitch(StaticSwitch->A, StaticSwitch->B)
898   Иначе
898     Если (UMaterialExpressionStaticSwitchParameter* StaticSwitchParam = Cast<UMaterialExpressionStaticSwitchParameter>(ParameterData.Expression))
900       Вызывает MarkAllPropertiesConnectedForMismatchedMaterialAttributesSwitch(StaticSwitchParam->A, StaticSwitchParam->B)
904   Если (bPedanticErrorChecksEnabled)
906     Если (ParameterData.ParameterIdx == INDEX_NONE)
908       Переходит к следующей итерации — continue;
911     Объявляет — const bool bEqualValues = CheckDuplicateParameterValuesEqual(ParameterData.ParameterIdx, ParameterData.ParameterMeta);
912     Объявляет — const FString CurrentParamValueText = GetParameterValueAsText(ParameterData.ParameterMeta);
914     Объявляет — FParamExpressionsValues& ParamExpressionsValues = ParameterExpressionsAndValues.FindOrAdd(ParameterData.ParameterName);
915     Вызывает ParamExpressionsValues.ExpressionsValues.AddUnique({ ParameterData.Expression, CurrentParamValueText })
916     Обновляет ParamExpressionsValues.bHasDuplicatesWithDifferentValues операцией |= с !bEqualValues
```

<a id="sym-1334178"></a>

## FMaterialCachedExpressionData::DoPostAnalyzeChecks::__anon8a1c842a0302

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 867 · function

```
FMaterialCachedExpressionData::DoPostAnalyzeChecks::__anon8a1c842a0302(const FExpressionInput& InputA, const FExpressionInput& InputB)
```

Лямбда AST · строки 867–892

```
866 Захват лямбды — [&]
868 Объявляет — const FExpressionInput TracedA = InputA.GetTracedInput();
869 Объявляет — const FExpressionInput TracedB = InputB.GetTracedInput();
871 Если (!TracedA.IsConnected() || !TracedB.IsConnected())
873   Завершает вызов без значения
876 Объявляет — const bool bAIsMaterialAttributes = TracedA.Expression->IsResultMaterialAttributes(TracedA.OutputIndex);
877 Объявляет — const bool bBIsMaterialAttributes = TracedB.Expression->IsResultMaterialAttributes(TracedB.OutputIndex);
878 Объявляет — const bool bAIsSubstrateAttributes = TracedA.Expression->IsResultSubstrateMaterial(TracedA.OutputIndex);
879 Объявляет — const bool bBIsSubstrateAttributes = TracedB.Expression->IsResultSubstrateMaterial(TracedB.OutputIndex);
881 Если (bAIsMaterialAttributes != bBIsMaterialAttributes)
883   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < MP_MaterialAttributes; ++PropertyIndex)
886     Если (PropertyIndex != MP_FrontMaterial || bAIsSubstrateAttributes != bBIsSubstrateAttributes)
888       Вызывает SetPropertyConnected((EMaterialProperty)PropertyIndex)
```

<a id="sym-1334179"></a>

## FMaterialCachedExpressionData::AnalyzeMaterial

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 922 · function

```
void FMaterialCachedExpressionData::AnalyzeMaterial(UMaterial & Material,const FMaterialLayersFunctions * LayersOverrides)
```

AST · строки 922–936

```
925 Вызывает UpdatePropertyConnections(Material)
927 Объявляет — FMaterialCachedExpressionContext Context;
928 Записывает в Context.LayerOverrides значение LayersOverrides
930 Вызывает UpdateForExpressions(Context, Material.GetExpressions(), EMaterialParameterAssociation::GlobalParameter, INDEX_NONE)
932 Ветка препроцессора — #if WITH_EDITOR
933   Вызывает DoPostAnalyzeChecks(Material)
934   Вызывает ParsedExpressions.Empty()
```

<a id="sym-1334180"></a>

## FMaterialCachedExpressionData::Validate

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 938 · function

```
void FMaterialCachedExpressionData::Validate(const UMaterialInterface & Material)
```

AST · строки 938–987

```
940 Если (EditorOnlyData)
942   Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
944     Объявляет — const FMaterialCachedParameterEditorEntry& EditorEntry = EditorOnlyData->EditorEntries[TypeIndex];
945     Объявляет — const FMaterialCachedParameterEntry& Entry = GetParameterTypeEntry((EMaterialParameterType)TypeIndex);
946     Вызывает check(EditorEntry.EditorInfo.Num() == Entry.ParameterInfoSet.Num())
948   Вызывает FMaterialLayersFunctions::Validate(MaterialLayers, EditorOnlyData->MaterialLayers)
950   Объявляет — TArray<FShaderCompilerError> Errors;
951   Если (!FPlatformProperties::RequiresCookedData() && AllowShaderCompiling())
953     Цикл — for (auto PathIt = EditorOnlyData->ExpressionIncludeFilePaths.CreateIterator(); PathIt; ++PathIt)
955       Объявляет — const FString& IncludeFilePath = *PathIt;
956       Объявляет — bool bValidExpressionIncludePath = false;
958       Если (!IncludeFilePath.IsEmpty())
961         Объявляет — FString ValidatedPath = GetShaderSourceFilePath(IncludeFilePath, &Errors);
964         Вызывает Errors.Reset()
966         Если (!ValidatedPath.IsEmpty())
968           Записывает в ValidatedPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ValidatedPath)
969           Если (FPaths::FileExists(ValidatedPath))
971             Записывает в bValidExpressionIncludePath значение true
976       Если (!bValidExpressionIncludePath)
978         Вызывает UE_LOGF(LogMaterial, Warning, "Expression include file path '%ls' is invalid, removing from cached data for material '%ls'.", *IncludeFilePath, *Material.GetPathName())
979         Вызывает PathIt.RemoveCurrent()
985   Вызывает EditorOnlyData->ExpressionIncludeFilePaths.Sort(TLess<>())
```

<a id="sym-1334181"></a>

## FMaterialCachedExpressionData::FindParameterIndex

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 991 · function

```
int32 FMaterialCachedExpressionData::FindParameterIndex(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo) const
```

AST · строки 991–996

```
993 Объявляет — const FMaterialCachedParameterEntry& Entry = GetParameterTypeEntry(Type);
994 Объявляет — const FSetElementId ElementId = Entry.ParameterInfoSet.FindId(FMaterialParameterInfo(ParameterInfo));
995 Возвращает ElementId.AsInteger()
```

<a id="sym-1334182"></a>

## FMaterialCachedExpressionData::FillParameterMetadataByIndex

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 998 · function

```
void FMaterialCachedExpressionData::FillParameterMetadataByIndex(EMaterialParameterType Type,int32 ParameterIndex,FMaterialParameterMetadata & OutResult) const
```

AST · строки 998–1002

```
1000 Вызывает FillParameterPropertiesByIndex(Type, ParameterIndex, OutResult)
1001 Вызывает FillParameterValueByIndex(Type, ParameterIndex, OutResult)
```

<a id="sym-1334183"></a>

## FMaterialCachedExpressionData::FillParameterPropertiesByIndex

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1004 · function

```
void FMaterialCachedExpressionData::FillParameterPropertiesByIndex(EMaterialParameterType Type,int32 ParameterIndex,FMaterialParameterMetadata & OutResult) const
```

AST · строки 1004–1071

```
1006 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1007   Объявляет — bool bIsEditorOnlyDataStripped = true;
1008   Если (EditorOnlyData)
1010     Объявляет — const FMaterialCachedParameterEditorEntry& EditorEntry = EditorOnlyData->EditorEntries[(int32)Type];
1011     Записывает в bIsEditorOnlyDataStripped значение EditorEntry.EditorInfo.Num() == 0
1012     Если (!bIsEditorOnlyDataStripped)
1014       Объявляет — const FMaterialCachedParameterEditorInfo& EditorInfo = EditorEntry.EditorInfo[ParameterIndex];
1015       Записывает в OutResult.ExpressionGuid значение EditorInfo.ExpressionGuid
1016       Записывает в OutResult.Description значение EditorInfo.Description
1017       Записывает в OutResult.Group значение EditorInfo.Group
1018       Записывает в OutResult.SortPriority значение EditorInfo.SortPriority
1023 Выбор ветви — switch (Type)
1025   Ветка EMaterialParameterType::Scalar
1026     Записывает в OutResult.PrimitiveDataIndex значение ScalarPrimitiveDataIndexValues[ParameterIndex]
1027   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1028     Если (EditorOnlyData && !bIsEditorOnlyDataStripped)
1030       Записывает в OutResult.ScalarMin значение EditorOnlyData->ScalarMinMaxValues[ParameterIndex].X
1031       Записывает в OutResult.ScalarMax значение EditorOnlyData->ScalarMinMaxValues[ParameterIndex].Y
1032       Записывает в OutResult.ScalarEnumeration значение EditorOnlyData->ScalarEnumerationValues[ParameterIndex]
1033       Записывает в OutResult.ScalarEnumerationIndex значение EditorOnlyData->ScalarEnumerationIndexValues[ParameterIndex]
1035       Объявляет — const TSoftObjectPtr<UCurveLinearColor>& Curve = EditorOnlyData->ScalarCurveValues[ParameterIndex];
1036       Объявляет — const TSoftObjectPtr<UCurveLinearColorAtlas>& Atlas = EditorOnlyData->ScalarCurveAtlasValues[ParameterIndex];
1037       Если (!Curve.IsNull() && !Atlas.IsNull())
1039         Записывает в OutResult.ScalarCurve значение Curve
1040         Записывает в OutResult.ScalarAtlas значение Atlas
1041         Записывает в OutResult.bUsedAsAtlasPosition значение true
1046   Выходит из ближайшего цикла или switch — break;
1047   Ветка EMaterialParameterType::Vector
1048     Записывает в OutResult.PrimitiveDataIndex значение VectorPrimitiveDataIndexValues[ParameterIndex]
1049   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1050     Если (EditorOnlyData && !bIsEditorOnlyDataStripped)
1052       Записывает в OutResult.ChannelNames значение EditorOnlyData->VectorChannelNameValues[ParameterIndex]
1053       Записывает в OutResult.bUsedAsChannelMask значение EditorOnlyData->VectorUsedAsChannelMaskValues[ParameterIndex]
1056   Выходит из ближайшего цикла или switch — break;
1057   Ветка EMaterialParameterType::Texture
1058   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1059     Если (EditorOnlyData && !bIsEditorOnlyDataStripped)
1061       Записывает в OutResult.ChannelNames значение EditorOnlyData->TextureChannelNameValues[ParameterIndex]
1064   Выходит из ближайшего цикла или switch — break;
1065   Ветка EMaterialParameterType::StaticSwitch
1066     Записывает в OutResult.bDynamicSwitchParameter значение DynamicSwitchValues[ParameterIndex]
1067     Выходит из ближайшего цикла или switch — break;
1068   Ветка default
1069     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334184"></a>

## FMaterialCachedExpressionData::FillParameterValueByIndex

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1073 · function

```
void FMaterialCachedExpressionData::FillParameterValueByIndex(EMaterialParameterType Type,int32 ParameterIndex,FMaterialParameterMetadata & OutResult) const
```

AST · строки 1073–1126

```
1075 Выбор ветви — switch (Type)
1077   Ветка EMaterialParameterType::Scalar
1078     Записывает в OutResult.Value значение ScalarValues[ParameterIndex]
1079     Выходит из ближайшего цикла или switch — break;
1080   Ветка EMaterialParameterType::Vector
1081     Записывает в OutResult.Value значение VectorValues[ParameterIndex]
1082     Выходит из ближайшего цикла или switch — break;
1083   Ветка EMaterialParameterType::DoubleVector
1084     Записывает в OutResult.Value значение DoubleVectorValues[ParameterIndex]
1085     Выходит из ближайшего цикла или switch — break;
1086   Ветка EMaterialParameterType::Texture
1087     Записывает в OutResult.Value значение TextureValues[ParameterIndex].LoadSynchronous()
1088     Выходит из ближайшего цикла или switch — break;
1089   Ветка EMaterialParameterType::TextureCollection
1090     Записывает в OutResult.Value значение TextureCollectionValues[ParameterIndex].LoadSynchronous()
1091     Выходит из ближайшего цикла или switch — break;
1092   Ветка EMaterialParameterType::ParameterCollection
1093     Записывает в OutResult.Value значение ParameterCollectionValues[ParameterIndex].LoadSynchronous()
1094     Выходит из ближайшего цикла или switch — break;
1095   Ветка EMaterialParameterType::RuntimeVirtualTexture
1096     Записывает в OutResult.Value значение RuntimeVirtualTextureValues[ParameterIndex].LoadSynchronous()
1097     Выходит из ближайшего цикла или switch — break;
1098   Ветка EMaterialParameterType::SparseVolumeTexture
1099     Записывает в OutResult.Value значение SparseVolumeTextureValues[ParameterIndex].LoadSynchronous()
1100     Выходит из ближайшего цикла или switch — break;
1101   Ветка EMaterialParameterType::Font
1102     Записывает в OutResult.Value значение FMaterialParameterValue(FontValues[ParameterIndex].LoadSynchronous(), FontPageValues[ParameterIndex])
1103     Выходит из ближайшего цикла или switch — break;
1104   Ветка EMaterialParameterType::StaticSwitch
1105     Записывает в OutResult.Value значение StaticSwitchValues[ParameterIndex]
1106     Выходит из ближайшего цикла или switch — break;
1107   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1108     Ветка EMaterialParameterType::StaticComponentMask
1110       Если (EditorOnlyData)
1112         Объявляет — const FMaterialCachedParameterEditorEntry& EditorEntry = EditorOnlyData->EditorEntries[(int32)Type];
1113         Объявляет — const bool bIsEditorOnlyDataStripped = EditorEntry.EditorInfo.Num() == 0;
1114         Если (!bIsEditorOnlyDataStripped)
1116           Записывает в OutResult.Value значение EditorOnlyData->StaticComponentMaskValues[ParameterIndex]
1119       Выходит из ближайшего цикла или switch — break;
1122   Ветка default
1123     Вызывает checkNoEntry()
1124     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334185"></a>

## FMaterialCachedExpressionData::Serialize

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1128 · function

```
bool FMaterialCachedExpressionData::Serialize(FArchive & Ar)
```

AST · строки 1128–1132

```
1130 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
1131 Возвращает false
```

<a id="sym-1334186"></a>

## FMaterialCachedExpressionData::PostSerialize

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1134 · function

```
void FMaterialCachedExpressionData::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 1134–1183

```
1136 Если (Ar.IsLoading())
1138   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::IncreaseMaterialAttributesInputMask)
1140     Записывает в PropertyConnectedMask значение uint64(PropertyConnectedBitmask_DEPRECATED)
1143   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1144     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Handle loading cached expression data where grass types were still serialized as an array. This could happen when loading a material with bIsCookedForEditor, // in which case we wouldn't have access to the grass name associated with the ULandscapeGrassType asset, since it's part of UMaterialExpressionLandscapeGrassOutput and is only // updated when UpdateCachedExpressionData is called (which is not the case for bIsCookedForEditor stuff) if (!GrassTypes_DEPRECATED.IsEmpty())
1150     Вызывает check(NamedGrassTypes.IsEmpty())
1151     Перебор — for (TObjectPtr<ULandscapeGrassType> GrassType : GrassTypes_DEPRECATED)
1153       Если (GrassType != nullptr)
1156         Вызывает NamedGrassTypes.Add(GrassType->GetGrassNameFallback(), GrassType)
1159     Вызывает GrassTypes_DEPRECATED.Empty()
1161     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1165 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1166   Если (Ar.IsLoading())
1168     Объявляет — bool bIsEditorOnlyDataStripped = true;
1169     Если (EditorOnlyData)
1171       Объявляет — const FMaterialCachedParameterEditorEntry& EditorEntry = EditorOnlyData->EditorEntries[(int32)EMaterialParameterType::StaticSwitch];
1172       Записывает в bIsEditorOnlyDataStripped значение EditorEntry.EditorInfo.Num() == 0
1175     Если (EditorOnlyData && !bIsEditorOnlyDataStripped)
1177       Записывает в StaticSwitchValues значение EditorOnlyData->StaticSwitchValues_DEPRECATED
1178       Вызывает check(DynamicSwitchValues.Num() == 0)
1179       Вызывает DynamicSwitchValues.AddDefaulted(StaticSwitchValues.Num())
```

<a id="sym-1334187"></a>

## FMaterialCachedExpressionData::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1185 · function

```
bool FMaterialCachedExpressionData::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutResult) const
```

AST · строки 1185–1195

```
1187 Объявляет — const int32 Index = FindParameterIndex(Type, ParameterInfo);
1188 Если (Index != INDEX_NONE)
1190   Вызывает FillParameterMetadataByIndex(Type, Index, OutResult)
1191   Возвращает true
1194 Возвращает false
```

<a id="sym-1334188"></a>

## FMaterialCachedExpressionData::GetExpressionGuid

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1197 · function

```
const FGuid & FMaterialCachedExpressionData::GetExpressionGuid(EMaterialParameterType Type,int32 Index) const
```

Границы Ctags · строки 1197–1211

```
1199 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1200   Если (EditorOnlyData)
1203     Если (EditorOnlyData->EditorEntries[(int32)Type].EditorInfo.Num() != 0)
1205       Возвращает EditorOnlyData->EditorEntries[(int32)Type].EditorInfo[Index].ExpressionGuid
1209 Объявляет — static const FGuid EmptyGuid;
1210 Возвращает EmptyGuid
```

<a id="sym-1334189"></a>

## FMaterialCachedExpressionData::GetAllParametersOfType

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1213 · function

```
void FMaterialCachedExpressionData::GetAllParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

AST · строки 1213–1225

```
1215 Объявляет — const FMaterialCachedParameterEntry& Entry = GetParameterTypeEntry(Type);
1216 Объявляет — const int32 NumParameters = Entry.ParameterInfoSet.Num();
1217 Вызывает OutParameters.Reserve(OutParameters.Num() + NumParameters)
1219 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
1221   Объявляет — const FMaterialParameterInfo& ParameterInfo = Entry.ParameterInfoSet[FSetElementId::FromInteger(ParameterIndex)];
1222   Объявляет — FMaterialParameterMetadata& Result = OutParameters.Emplace(ParameterInfo);
1223   Вызывает FillParameterMetadataByIndex(Type, ParameterIndex, Result)
```

<a id="sym-1334190"></a>

## FMaterialCachedExpressionData::GetAllParameterInfoOfType

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1227 · function

```
void FMaterialCachedExpressionData::GetAllParameterInfoOfType(EMaterialParameterType Type,TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

AST · строки 1227–1240

```
1229 Объявляет — const FMaterialCachedParameterEntry& Entry = GetParameterTypeEntry(Type);
1230 Объявляет — const int32 NumParameters = Entry.ParameterInfoSet.Num();
1231 Вызывает OutParameterInfo.Reserve(OutParameterInfo.Num() + NumParameters)
1232 Вызывает OutParameterIds.Reserve(OutParameterIds.Num() + NumParameters)
1234 Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
1236   Объявляет — const int32 ParameterIndex = It.GetId().AsInteger();
1237   Вызывает OutParameterInfo.Add(*It)
1238   Вызывает OutParameterIds.Add(GetExpressionGuid(Type, ParameterIndex))
```

<a id="sym-1334191"></a>

## FMaterialCachedExpressionData::GetAllGlobalParametersOfType

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1242 · function

```
void FMaterialCachedExpressionData::GetAllGlobalParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

AST · строки 1242–1260

```
1244 Объявляет — const FMaterialCachedParameterEntry& Entry = GetParameterTypeEntry(Type);
1245 Объявляет — const int32 NumParameters = Entry.ParameterInfoSet.Num();
1246 Вызывает OutParameters.Reserve(OutParameters.Num() + NumParameters)
1248 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
1250   Объявляет — const FMaterialParameterInfo& ParameterInfo = Entry.ParameterInfoSet[FSetElementId::FromInteger(ParameterIndex)];
1251   Если (ParameterInfo.Association == GlobalParameter)
1253     Объявляет — FMaterialParameterMetadata& Meta = OutParameters.FindOrAdd(ParameterInfo);
1254     Если (Meta.Value.Type == EMaterialParameterType::None)
1256       Вызывает FillParameterMetadataByIndex(Type, ParameterIndex, Meta)
```

<a id="sym-1334192"></a>

## FMaterialCachedExpressionData::GetAllGlobalParameterInfoOfType

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1262 · function

```
void FMaterialCachedExpressionData::GetAllGlobalParameterInfoOfType(EMaterialParameterType Type,TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

AST · строки 1262–1279

```
1264 Объявляет — const FMaterialCachedParameterEntry& Entry = GetParameterTypeEntry(Type);
1265 Объявляет — const int32 NumParameters = Entry.ParameterInfoSet.Num();
1266 Вызывает OutParameterInfo.Reserve(OutParameterInfo.Num() + NumParameters)
1267 Вызывает OutParameterIds.Reserve(OutParameterIds.Num() + NumParameters)
1269 Цикл — for (TSet<FMaterialParameterInfo>::TConstIterator It(Entry.ParameterInfoSet); It; ++It)
1271   Объявляет — const FMaterialParameterInfo& ParameterInfo = *It;
1272   Если (ParameterInfo.Association == GlobalParameter)
1274     Объявляет — const int32 ParameterIndex = It.GetId().AsInteger();
1275     Вызывает OutParameterInfo.Add(*It)
1276     Вызывает OutParameterIds.Add(GetExpressionGuid(Type, ParameterIndex))
```

<a id="sym-1334193"></a>

## FMaterialCachedExpressionData::GetDefaultTextureIdx

Source/Runtime/Engine/Private/Materials/MaterialCachedData.cpp, строка 1282 · function

```
int32 FMaterialCachedExpressionData::GetDefaultTextureIdx(UObject * InTexture) const
```

AST · строки 1282–1285

```
1284 Возвращает EditorOnlyData->EditorReferencedDefaultTextures.Find(TObjectPtr<UObject>(InTexture))
```

<a id="sym-1334194"></a>

## WalkMaterialDependencyGraphInternal

Source/Runtime/Engine/Private/Materials/MaterialDependencyWalker.cpp, строка 13 · function

```
bool WalkMaterialDependencyGraphInternal(const UMaterialExpression * Expression,int32 CurrentDepth,int32 MaxDepth,int32 & OutDepth,uint32 SearchFlags,FMaterialDependencySearchMetadata & OutMetaData)
```

AST с фрагментами · строки 13–44

```
16 Объявляет — const int32 NextDepth = CurrentDepth + 1;
17 Если (Expression == nullptr || NextDepth > MaxDepth)
19   Записывает в OutDepth значение INDEX_NONE
20   Возвращает false
22 Записывает в OutDepth значение FMath::Max(OutDepth, NextDepth)
25 Если (const auto* TextureExpression = Cast<UMaterialExpressionTextureBase>(Expression))
27   Записывает в OutMetaData.bHasTextureInput значение true
28   Если ((SearchFlags & MDSF_TextureDependencyOnly) != 0)
30     Возвращает false
35 Фрагмент с неоднозначным синтаксисом — for (int32 InputIndex = 0; const FExpressionInput* Input = Expression->GetInput(InputIndex); ++InputIndex) { if (!WalkMaterialDependencyGraphInternal(Input->Expression, NextDepth, MaxDepth, OutDepth, SearchFlags, OutMetaData))
39 Возвращает false
```

<a id="sym-1334195"></a>

## WalkMaterialDependencyGraph

Source/Runtime/Engine/Private/Materials/MaterialDependencyWalker.cpp, строка 46 · function

```
int32 WalkMaterialDependencyGraph(const UMaterialExpression * Expression,int32 MaxDepth,uint32 SearchFlags,FMaterialDependencySearchMetadata & OutMetaData)
```

AST · строки 46–51

```
48 Объявляет — int32 MaxTraversalDepth = INDEX_NONE;
49 Операция — (void)WalkMaterialDependencyGraphInternal(Expression, 0, MaxDepth, MaxTraversalDepth, SearchFlags, OutMetaData)
50 Возвращает MaxTraversalDepth
```

<a id="sym-1334196"></a>

## IMaterialEnumerationProvider::GetValueOrDefault

Source/Runtime/Engine/Private/Materials/MaterialEnumeration.cpp, строка 7 · function

```
int32 IMaterialEnumerationProvider::GetValueOrDefault(FName EntryName,int32 DefaultValue) const
```

AST · строки 7–12

```
9 Объявляет — int32 Value;
10 Вызывает ResolveValue(EntryName, Value, DefaultValue)
11 Возвращает Value
```

<a id="sym-1334197"></a>

## FMaterialLayerInput::FMaterialLayerInput

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 23 · function

```
FMaterialLayerInput::FMaterialLayerInput(FName NewInputName,EFunctionInputType NewInputType)
```

AST · строки 23–27

```
25 Записывает в InputName значение NewInputName
26 Записывает в InputType значение NewInputType
```

<a id="sym-1334198"></a>

## FMaterialLayerInput::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 29 · function

```
FString FMaterialLayerInput::GetInputName() const
```

AST · строки 29–46

```
31 Объявляет — FString OutName;
33 Если (InputType == FunctionInput_StaticBool || InputType == FunctionInput_MAX)
36   Возвращает OutName
39 Объявляет — const FString TypeString = UMaterialExpressionFunctionInput::GetInputTypeDisplayName(InputType);
40 Если (InputName.IsValid() && !TypeString.IsEmpty())
42   Объявляет — FString NameString = InputName.ToString();
43   Записывает в OutName значение NameString.Appendf(TEXT(" (%s)"), *TypeString)
45 Возвращает OutName
```

<a id="sym-1334199"></a>

## UMaterialExpressionLayerStack::UMaterialExpressionLayerStack

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 51 · function

```
UMaterialExpressionLayerStack::UMaterialExpressionLayerStack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–57

```
52 Инициализирует — : Super(ObjectInitializer)
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает CachedInputs.Empty()
```

<a id="sym-1334200"></a>

## UMaterialExpressionLayerStack::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 59 · function

```
void UMaterialExpressionLayerStack::PostLoad()
```

AST · строки 59–67

```
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в bAreAvailableLayersValid значение false
63   Вызывает ResolveLayerInputs()
64   Вызывает GetSharedAvailableFunctionsCache()
66 Вызывает Super::PostLoad()
```

<a id="sym-1334201"></a>

## UMaterialExpressionLayerStack::PreSave

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 69 · function

```
void UMaterialExpressionLayerStack::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 69–75

```
71 Вызывает Super::PreSave(ObjectSaveContext)
72 Ветка препроцессора — #if WITH_EDITOR
73   Вызывает GetSharedAvailableFunctionsCache()
```

<a id="sym-1334202"></a>

## UMaterialExpressionLayerStack::GetPathsFromAvailableFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 77 · function

```
TArray<FSoftObjectPath> UMaterialExpressionLayerStack::GetPathsFromAvailableFunctions(TSet<TObjectPtr<UMaterialFunctionInterface>> & InFunctions)
```

AST · строки 77–99

```
80 Объявляет — TArray<FSoftObjectPath> OutPaths;
81 Перебор — for (TObjectPtr<UMaterialFunctionInterface> Function : InFunctions)
83   Если (!Function)
85     Переходит к следующей итерации — continue;
93   Если (UMaterialFunctionInterface* BaseFunction = Function->GetBaseFunction())
95     Вызывает OutPaths.AddUnique(FSoftObjectPath(BaseFunction).ToString())
98 Возвращает MoveTemp(OutPaths)
```

<a id="sym-1334203"></a>

## UMaterialExpressionLayerStack::GetSharedAvailableFunctionsCache

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 102 · function

```
TSharedPtr<FMaterialLayerStackFunctionsCache> UMaterialExpressionLayerStack::GetSharedAvailableFunctionsCache()
```

AST · строки 102–117

```
109 Если (!SharedCache)
111   Записывает в SharedCache значение MakeShared<FMaterialLayerStackFunctionsCache>()
114 Записывает в SharedCache->AvailableLayerPaths значение GetAvailableLayerPaths()
115 Записывает в SharedCache->AvailableBlendPaths значение GetAvailableBlendPaths()
116 Возвращает SharedCache
```

<a id="sym-1334204"></a>

## UMaterialExpressionLayerStack::ResolveLayerInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 119 · function

```
void UMaterialExpressionLayerStack::ResolveLayerInputs()
```

AST · строки 119–272

```
121 Объявляет — bool bHasChanged = false;
122 Объявляет — bool bClearAllInputs = false;
123 Если (AvailableLayers.IsEmpty() && AvailableBlends.IsEmpty())
125   Записывает в bClearAllInputs значение !LayerInputs.IsEmpty()
127 Иначе
130   Объявляет — auto GetLayerInputs = [](UMaterialFunctionInterface* CurrentFunction, TMap<FString, FMaterialLayerInput>& CollectedInputs) -> void { //If null or if the expression has already been recursed, skip. if (!CurrentFunction) { return; } TArray<FFunctionExpressionInput> FunctionInputs; TArray<FFunctionExpressionOutput> FunctionOutputs; CurrentFunction->GetInputsAndOutputs(FunctionInputs, FunctionOutputs); for (FFunctionExpressionInput& CurrentInput : FunctionInputs) { //For now we have to only process blend input types that are not marked top/bottom. if (!CurrentInput.ExpressionInput || CurrentInput.ExpressionInput->BlendInputRelevance != EBlendInputRelevance::General) { continue; } /** * We create a map of the existing name which contains the Name and the Type to ensure we allow the maximum number of unique entries * even if 2 inputs have the same name but different types, this should be allowed. */ FMaterialLayerInput NewInput(CurrentInput.Input.InputName, CurrentInput.ExpressionInput->InputType); FString CurrentName = NewInput.GetInputName(); if (!CurrentName.IsEmpty() && !CollectedInputs.Contains(CurrentName)) { CollectedInputs.Add(CurrentName, NewInput); } } };
163   Объявляет — TMap<FString, FMaterialLayerInput> AllInputs;
164   Перебор — for (UMaterialFunctionInterface* Layer : AvailableLayers)
166     Вызывает GetLayerInputs(Layer, AllInputs)
169   Перебор — for (UMaterialFunctionInterface* Blend : AvailableBlends)
171     Вызывает GetLayerInputs(Blend, AllInputs)
174   Если (AllInputs.IsEmpty())
176     Записывает в bClearAllInputs значение !LayerInputs.IsEmpty()
178   Иначе
184     Объявляет — TArray<FString> RemoveList;
185     Перебор — for (FMaterialLayerInput& ExistingInput : LayerInputs)
187       Объявляет — FString ExistingInputName = ExistingInput.GetInputName();
188       Объявляет — FMaterialLayerInput* NewInput = AllInputs.Find(ExistingInputName);
189       Если (NewInput)
191         Вызывает AllInputs.Remove(ExistingInputName)
193       Иначе
195         Если (GraphNode)
197           Объявляет — UEdGraphPin* ThisPin = GraphNode->FindPin(*ExistingInputName, EGPD_Input);
198           Вызывает GraphNode->RemovePin(ThisPin)
200         Вызывает RemoveList.Add(ExistingInputName)
204     Объявляет — bool bRemovingInputs = !RemoveList.IsEmpty();
205     Записывает в bHasChanged значение !AllInputs.IsEmpty() || bRemovingInputs
206     Если (bHasChanged)
208       Вызывает Modify()
209       Если (bRemovingInputs)
212         Вызывает LayerInputs.RemoveAll([&RemoveList](FMaterialLayerInput& LayerInput) { return RemoveList.Contains(LayerInput.GetInputName()); } )
220       Перебор — for (TPair<FString, FMaterialLayerInput>& InputPair : AllInputs)
222         Вызывает LayerInputs.Add(InputPair.Value)
228 Если (bClearAllInputs)
230   Вызывает Modify()
231   Если (GraphNode)
233     Объявляет — TArrayView<UEdGraphPin*> ExistingPins = GraphNode->Pins;
234     Перебор — for (UEdGraphPin* InputPin : ExistingPins)
236       Если (InputPin->Direction == EGPD_Input)
238         Вызывает GraphNode->RemovePin(InputPin)
242   Вызывает LayerInputs.Empty()
243   Записывает в bHasChanged значение true
246 Если (bHasChanged)
248   Если (LayerInputs.Num() > 1)
251     Вызывает LayerInputs.Sort([](const FMaterialLayerInput& A, const FMaterialLayerInput& B) { if (A.InputType < B.InputType) { return true; } else if (A.InputType == B.InputType) { return A.InputName.ToString() < B.InputName.ToString(); } return false; })
264   Вызывает CacheLayerInputs()
266   Если (GraphNode)
268     Вызывает GraphNode->ReconstructNode()
270   Записывает в bAreAvailableLayersValid значение false
```

<a id="sym-1334205"></a>

## UMaterialExpressionLayerStack::ResolveLayerInputs::__anone396f97b0102

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 131 · function

```
void UMaterialExpressionLayerStack::ResolveLayerInputs::__anone396f97b0102(UMaterialFunctionInterface* CurrentFunction, TMap<FString, FMaterialLayerInput>& CollectedInputs)
```

Лямбда AST · строки 131–161

```
130 Захват лямбды — []
133 Если (!CurrentFunction)
135   Завершает вызов без значения
138 Объявляет — TArray<FFunctionExpressionInput> FunctionInputs;
139 Объявляет — TArray<FFunctionExpressionOutput> FunctionOutputs;
140 Вызывает CurrentFunction->GetInputsAndOutputs(FunctionInputs, FunctionOutputs)
142 Перебор — for (FFunctionExpressionInput& CurrentInput : FunctionInputs)
145   Если (!CurrentInput.ExpressionInput || CurrentInput.ExpressionInput->BlendInputRelevance != EBlendInputRelevance::General)
147     Переходит к следующей итерации — continue;
154   Объявляет — FMaterialLayerInput NewInput(CurrentInput.Input.InputName, CurrentInput.ExpressionInput->InputType);
155   Объявляет — FString CurrentName = NewInput.GetInputName();
156   Если (!CurrentName.IsEmpty() && !CollectedInputs.Contains(CurrentName))
158     Вызывает CollectedInputs.Add(CurrentName, NewInput)
```

<a id="sym-1334206"></a>

## UMaterialExpressionLayerStack::ResolveLayerInputs::__anone396f97b0202

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 213 · function

```
UMaterialExpressionLayerStack::ResolveLayerInputs::__anone396f97b0202(FMaterialLayerInput& LayerInput)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [&RemoveList]
214 Возвращает RemoveList.Contains(LayerInput.GetInputName())
```

<a id="sym-1334207"></a>

## UMaterialExpressionLayerStack::ResolveLayerInputs::__anone396f97b0302

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 251 · function

```
UMaterialExpressionLayerStack::ResolveLayerInputs::__anone396f97b0302(const FMaterialLayerInput& A, const FMaterialLayerInput& B)
```

Лямбда AST · строки 251–261

```
251 Захват лямбды — []
252 Если (A.InputType < B.InputType)
254   Возвращает true
256 Иначе
256   Если (A.InputType == B.InputType)
258     Возвращает A.InputName.ToString() < B.InputName.ToString()
260 Возвращает false
```

<a id="sym-1334208"></a>

## UMaterialExpressionLayerStack::ExtractParentFunctionFromInstance

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 274 · function

```
UMaterialFunctionInterface * UMaterialExpressionLayerStack::ExtractParentFunctionFromInstance(FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction)
```

AST · строки 274–292

```
279 Если (UMaterialFunctionInstance* Instance = Cast<UMaterialFunctionInstance>(CurrentFunction))
281   Если (UMaterialFunctionInterface* Parent = Instance->GetBaseFunction())
283     Записывает в CurrentFunction значение Parent
285   Иначе
287     Вызывает LogError(Compiler, TEXT("Function %s: instance has no parent set."), *CurrentFunction->GetName())
288     Записывает в CurrentFunction значение nullptr
291 Возвращает CurrentFunction
```

<a id="sym-1334209"></a>

## UMaterialExpressionLayerStack::PollFunctionExpressionsForLayerUsage

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 294 · function

```
bool UMaterialExpressionLayerStack::PollFunctionExpressionsForLayerUsage(FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction,FValidLayerUsageTracker & Tracker,bool bCheckStatics)
```

AST · строки 294–342

```
296 Записывает в CurrentFunction значение ExtractParentFunctionFromInstance(Compiler, CurrentFunction)
297 Если (!CurrentFunction || !CurrentFunction->IsA<UMaterialFunction>())
299   Вызывает LogError(Compiler, TEXT("Function %s: Invalid base material function being validated. Instances cannot be validated, only their base functions."), *CurrentFunction->GetName())
300   Возвращает false
303 Объявляет — TConstArrayView<TObjectPtr<UMaterialExpression>> AllExpressions = CurrentFunction->GetExpressions();
304 Перебор — for (TObjectPtr<UMaterialExpression> Expression : AllExpressions)
306   Если (UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(Expression))
308     Если (InputExpression->GetInputValueType(0) == MCT_MaterialAttributes)
310       Операция — Tracker.MAInputCount++
314   Если (bCheckStatics && !Tracker.bContainsStatics && Expression->IsStaticExpression())
316     Записывает в Tracker.bContainsStatics значение true
319   Если (UMaterialExpressionFunctionOutput* OutputExpression = Cast<UMaterialExpressionFunctionOutput>(Expression))
321     Если (OutputExpression->GetOutputValueType(0) == MCT_MaterialAttributes)
323       Операция — Tracker.MAOutputCount++
328 Объявляет — bool bResult = true;
329 Если (bCheckStatics && Tracker.bContainsStatics)
331   Вызывает LogError(Compiler, TEXT("Function %s: cannot contain any static nodes as these are incompatible with the layering."), *CurrentFunction->GetName())
332   Записывает в bResult значение false
335 Если (Tracker.MAOutputCount != AcceptableNumLayerBlendMAOutputs)
337   Вызывает LogError(Compiler, TEXT("Function %s, must have exactly %d Material Attributes type output node. It has %d"), *CurrentFunction->GetName(), AcceptableNumLayerBlendMAOutputs, Tracker.MAOutputCount)
338   Записывает в bResult значение false
341 Возвращает bResult
```

<a id="sym-1334210"></a>

## UMaterialExpressionLayerStack::ValidateFunctionForLayerUsage

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 344 · function

```
bool UMaterialExpressionLayerStack::ValidateFunctionForLayerUsage(FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction,bool bCheckStatics)
```

AST · строки 344–363

```
346 Объявляет — EMaterialFunctionUsage Usage = CurrentFunction->GetMaterialFunctionUsage();
347 Если (!(Usage == EMaterialFunctionUsage::Default || Usage == EMaterialFunctionUsage::MaterialLayer))
349   Вызывает LogError(Compiler, TEXT("Function %s: function usage is not set for use as a layer."), *CurrentFunction->GetName())
350   Возвращает false
353 Объявляет — FValidLayerUsageTracker Tracker;
354 Объявляет — bool bResult = PollFunctionExpressionsForLayerUsage(Compiler, CurrentFunction, Tracker, bCheckStatics);
356 Если (Tracker.MAInputCount > AcceptableNumLayerMAInputs)
358   Вызывает LogError(Compiler, TEXT("Layer %s: can only have up to %d Material Attributes type output node. It has %d"), *CurrentFunction->GetName(), AcceptableNumLayerMAInputs, Tracker.MAInputCount)
359   Записывает в bResult значение false
362 Возвращает bResult
```

<a id="sym-1334211"></a>

## UMaterialExpressionLayerStack::ValidateFunctionForBlendUsage

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 365 · function

```
bool UMaterialExpressionLayerStack::ValidateFunctionForBlendUsage(FMaterialCompiler * Compiler,UMaterialFunctionInterface * CurrentFunction,bool bCheckStatics)
```

AST · строки 365–383

```
367 Объявляет — EMaterialFunctionUsage Usage = CurrentFunction->GetMaterialFunctionUsage();
368 Если (Usage != EMaterialFunctionUsage::MaterialLayerBlend)
370   Вызывает LogError(Compiler, TEXT("Function %s: function usage is not set for use as a blend."), *CurrentFunction->GetName())
371   Возвращает false
374 Объявляет — FValidLayerUsageTracker Tracker;
375 Объявляет — bool bResult = PollFunctionExpressionsForLayerUsage(Compiler, CurrentFunction, Tracker, bCheckStatics);
376 Если (Tracker.MAInputCount != AcceptableNumBlendMAInputs)
378   Вызывает LogError(Compiler, TEXT("Blend %s: must have exactly %d Material Attributes type input node. It has %d"), *CurrentFunction->GetName(), AcceptableNumBlendMAInputs, Tracker.MAInputCount)
379   Записывает в bResult значение false
382 Возвращает true
```

<a id="sym-1334212"></a>

## UMaterialExpressionLayerStack::ValidateLayerConfiguration

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 385 · function

```
bool UMaterialExpressionLayerStack::ValidateLayerConfiguration(FMaterialCompiler * Compiler,bool bReportErrors)
```

AST · строки 385–518

```
387 Объявляет — bool bIsValid = true;
389 Если (!bAreAvailableLayersValid)
392   Объявляет — auto ValidateAvailableFunctions = [Compiler](TSet<TObjectPtr<UMaterialFunctionInterface>>& AvailableFunctions, bool& bIsValid, const bool bIsBlendArray) -> void { for (TObjectPtr<UMaterialFunctionInterface>& Function : AvailableFunctions) { if (Function) { UMaterialFunctionInterface* BaseFunction = ExtractParentFunctionFromInstance(Compiler, Function); bool bRequiresValidation = false; if (BaseFunction == Function) { bRequiresValidation = true; } else { /** * The validation process involves resolving the parent to ensure any function instance can be used * so to save having to check each entry in the available list constantly, we only want parents in the available layers. * This way once we have the parent of an actually used layer, we can speed up the comparison. * * Additionally, we need to ensure we aren't duplicating existing entries. */ const FString FunctionType = bIsBlendArray ? "blends" : "layers"; if (AvailableFunctions.Contains(BaseFunction)) { UE_LOGF(LogMaterial, Warning, "%ls not appended because available %ls already contain the base (%ls).", *Function->GetName(), *FunctionType, *BaseFunction->GetName()); Function = nullptr; } else { UE_LOGF(LogMaterial, Warning, "Resolving base (%ls) of %ls for the available %ls list.", *BaseFunction->GetName(), *Function->GetName(), *FunctionType); Function = BaseFunction; bRequiresValidation = true; } } if (bRequiresValidation) { bIsValid = bIsBlendArray ? ValidateFunctionForBlendUsage(Compiler, BaseFunction, true) : ValidateFunctionForLayerUsage(Compiler, BaseFunction, true); } } } };
434   Вызывает ValidateAvailableFunctions(AvailableLayers, bIsValid, false)
435   Вызывает ValidateAvailableFunctions(AvailableBlends, bIsValid, true)
436   Записывает в bAreAvailableLayersValid значение bIsValid
438   Если (!bIsValid)
440     Вызывает LogError(Compiler, TEXT("LayerStack Available Layers/Blends contain invalid functions."))
441     Возвращает false
445 Перебор — for (FMaterialLayerInput& LayerInput : LayerInputs)
447   Если (!LayerInput.IsConnected())
449     Вызывает LogError(Compiler, TEXT("LayerStack \"%s\" input pin must be connected."), *LayerInput.GetInputName())
450     Записывает в bIsValid значение false
455 Если (!bIsValid)
457   Возвращает false
464 Объявляет — const TArray<UMaterialFunctionInterface*>& Layers = GetLayers();
465 Объявляет — int32 NumActiveLayers = 0;
466 Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
468   Объявляет — UMaterialFunctionInterface* Layer = Layers[LayerIndex];
469   Если (Layer)
471     Записывает в Layer значение ExtractParentFunctionFromInstance(Compiler, Layer)
472     Если (AvailableLayers.Contains(Layer))
474       Операция — NumActiveLayers++
476     Иначе
478       Вызывает LogError(Compiler, TEXT("Layer %i, %s, is not set as an allowed layer in the base layer stack node."), LayerIndex, *Layer->GetName())
479       Записывает в bIsValid значение false
484 Объявляет — const TArray<UMaterialFunctionInterface*>& Blends = GetBlends();
485 Объявляет — int32 NumActiveBlends = 0;
486 Цикл — for (int32 BlendIndex = 0; BlendIndex < Blends.Num(); ++BlendIndex)
488   Объявляет — UMaterialFunctionInterface* Blend = Blends[BlendIndex];
489   Если (Blend)
491     Записывает в Blend значение ExtractParentFunctionFromInstance(Compiler, Blend)
492     Если (AvailableBlends.Contains(Blend))
494       Операция — NumActiveBlends++
496     Иначе
498       Вызывает LogError(Compiler, TEXT("Blend %i, %s, is not set as an allowed blend in the base layer stack node."), BlendIndex, *Blend->GetName())
499       Записывает в bIsValid значение false
504 Если (!bIsValid)
506   Возвращает false
510 Объявляет — bool bValidConfiguration = (NumActiveLayers >= 0 && NumActiveBlends == 0) // Default behaviour if both 0, otherwise layers only configuration || (NumActiveLayers >= 2 && NumActiveBlends == NumActiveLayers - 1);
513 Если (!bValidConfiguration)
515   Вызывает LogError(Compiler, TEXT("Invalid number of layers (%i) or blends (%i) assigned. Number of blends must be equal to 0, or 1 less than the number of active layers."), NumActiveLayers, NumActiveBlends)
517 Возвращает bValidConfiguration
```

<a id="sym-1334213"></a>

## UMaterialExpressionLayerStack::ValidateLayerConfiguration::__anone396f97b0402

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 393 · function

```
void UMaterialExpressionLayerStack::ValidateLayerConfiguration::__anone396f97b0402(TSet<TObjectPtr<UMaterialFunctionInterface>>& AvailableFunctions, bool& bIsValid, const bool bIsBlendArray)
```

Лямбда AST · строки 393–433

```
392 Захват лямбды — [Compiler]
394 Перебор — for (TObjectPtr<UMaterialFunctionInterface>& Function : AvailableFunctions)
396   Если (Function)
398     Объявляет — UMaterialFunctionInterface* BaseFunction = ExtractParentFunctionFromInstance(Compiler, Function);
399     Объявляет — bool bRequiresValidation = false;
400     Если (BaseFunction == Function)
402       Записывает в bRequiresValidation значение true
404     Иначе
413       Объявляет — const FString FunctionType = bIsBlendArray ? "blends" : "layers";
414       Если (AvailableFunctions.Contains(BaseFunction))
416         Вызывает UE_LOGF(LogMaterial, Warning, "%ls not appended because available %ls already contain the base (%ls).", *Function->GetName(), *FunctionType, *BaseFunction->GetName())
417         Записывает в Function значение nullptr
419       Иначе
421         Вызывает UE_LOGF(LogMaterial, Warning, "Resolving base (%ls) of %ls for the available %ls list.", *BaseFunction->GetName(), *Function->GetName(), *FunctionType)
422         Записывает в Function значение BaseFunction
423         Записывает в bRequiresValidation значение true
427     Если (bRequiresValidation)
429       Записывает в bIsValid значение bIsBlendArray ? ValidateFunctionForBlendUsage(Compiler, BaseFunction, true) : ValidateFunctionForLayerUsage(Compiler, BaseFunction, true)
```

<a id="sym-1334214"></a>

## UMaterialExpressionLayerStack::CacheLayerInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 520 · function

```
void UMaterialExpressionLayerStack::CacheLayerInputs()
```

AST · строки 520–531

```
522 Вызывает CachedInputs.Empty()
523 Если (!LayerInputs.IsEmpty())
525   Вызывает CachedInputs.Reserve(LayerInputs.Num())
526   Перебор — for (FExpressionInput& CurrentInput : LayerInputs)
528     Вызывает CachedInputs.Push(&CurrentInput)
```

<a id="sym-1334215"></a>

## UMaterialExpressionLayerStack::RebuildLayerGraph

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 533 · function

```
void UMaterialExpressionLayerStack::RebuildLayerGraph(bool bReportErrors)
```

AST · строки 533–720

```
535 Если (ValidateLayerConfiguration(nullptr, bReportErrors))
538   Записывает в bIsLayerGraphBuilt значение false
541   Объявляет — auto ProcessFunctionCallers = [this](const TArray<UMaterialFunctionInterface*>& Functions, TArray<TObjectPtr<UMaterialExpressionMaterialFunctionCall>>& CallerArray, int32& CallerCount, EMaterialParameterAssociation InAssociation) -> void { CallerCount = 0; if (Functions.IsEmpty()) { CallerArray.Empty(); return; } int32 NumFunctions = Functions.Num(); int32 NumCallers = CallerArray.Num(); if (NumFunctions > NumCallers) { while (CallerArray.Num() < NumFunctions) { CallerArray.Push(NewObject<UMaterialExpressionMaterialFunctionCall>(GetTransientPackage())); } } else if (NumFunctions < NumCallers) { CallerArray.SetNum(NumFunctions, EAllowShrinking::Yes); } for (int32 LayerIndex = 0; LayerIndex < Functions.Num(); LayerIndex++) { //Create the new function call TObjectPtr<UMaterialExpressionMaterialFunctionCall>& FunctionCaller = CallerArray[LayerIndex]; UMaterialFunctionInterface* CurrentFunction = Functions[LayerIndex]; FunctionCaller->FunctionParameterInfo.Index = LayerIndex; if (FunctionCaller->MaterialFunction != CurrentFunction) { FunctionCaller->SetMaterialFunction(CurrentFunction); FunctionCaller->FunctionParameterInfo.Association = InAssociation; FunctionCaller->UpdateFromFunctionResource(); } if (!this->LayerInputs.IsEmpty() && !FunctionCaller->FunctionInputs.IsEmpty()) { for (FMaterialLayerInput& LayerInput : this->LayerInputs) { if (!LayerInput.Expression) { continue; } for (int32 CallInputIndex = 0; CallInputIndex < FunctionCaller->FunctionInputs.Num(); CallInputIndex++) { FFunctionExpressionInput& ThisInput = FunctionCaller->FunctionInputs[CallInputIndex]; if (!ThisInput.ExpressionInput) { continue; } //If an exposed layer input at the parent material is exposed and connected, map the overrides if (ThisInput.Input.InputName == LayerInput.InputName && ThisInput.ExpressionInput->InputType == LayerInput.InputType) { //Sets the read only inputs, but will be overridden through the stack if any sublayers have matching outputs ThisInput.Input.Connect(LayerInput.OutputIndex, LayerInput.Expression); } } } } if (FunctionCaller->MaterialFunction) { CallerCount++; } } };
614   Вызывает ProcessFunctionCallers(GetLayers(), LayerCallers, NumActiveLayerCallers, EMaterialParameterAssociation::LayerParameter)
617   Вызывает ProcessFunctionCallers(GetBlends(), BlendCallers, NumActiveBlendCallers, EMaterialParameterAssociation::BlendParameter)
620   Если (NumActiveLayerCallers >= 2 && NumActiveBlendCallers == NumActiveLayerCallers - 1)
622     Объявляет — int32 CurrentLayerIndex = 0;
623     Объявляет — TObjectPtr<UMaterialExpressionMaterialFunctionCall> Bottom = LayerCallers[CurrentLayerIndex];
624     Объявляет — TObjectPtr<UMaterialExpressionMaterialFunctionCall> Top = LayerCallers[++CurrentLayerIndex];
625     Цикл — for (int32 BlendIndex = 0; BlendIndex < NumActiveBlendCallers; BlendIndex++)
627       Объявляет — TObjectPtr<UMaterialExpressionMaterialFunctionCall> Blend = BlendCallers[BlendIndex];
628       Объявляет — bool bBottomSet = false;
629       Объявляет — bool bTopSet = false;
630       Перебор — for (FFunctionExpressionInput& ThisInput : Blend->FunctionInputs)
637         Если (ThisInput.ExpressionInput && ThisInput.ExpressionInput->InputType == FunctionInput_MaterialAttributes)
639           Если (!bBottomSet && ThisInput.ExpressionInput->BlendInputRelevance == EBlendInputRelevance::Bottom)
641             Вызывает ThisInput.Input.Connect(0, Bottom)
642             Записывает в bBottomSet значение true
645           Если (!bTopSet && ThisInput.ExpressionInput->BlendInputRelevance == EBlendInputRelevance::Top)
647             Вызывает ThisInput.Input.Connect(0, Top)
648             Записывает в bTopSet значение true
652         Если (bBottomSet && bTopSet)
654           Выходит из ближайшего цикла или switch — break;
658       Если (++CurrentLayerIndex < NumActiveLayerCallers)
660         Записывает в Bottom значение Blend
661         Записывает в Top значение LayerCallers[CurrentLayerIndex]
663       Иначе
665         Выходит из ближайшего цикла или switch — break;
668     Записывает в bIsLayerGraphBuilt значение true
670   Иначе
670     Если (NumActiveBlendCallers == 0)
673       Если (NumActiveLayerCallers > 1)
675         Объявляет — TObjectPtr<UMaterialExpressionMaterialFunctionCall> CurrentLayer = LayerCallers[NumActiveLayerCallers - 1];
676         Цикл — for (int32 LayerIndex = NumActiveLayerCallers - 2; LayerIndex >= 0; LayerIndex--)
678           Объявляет — TObjectPtr<UMaterialExpressionMaterialFunctionCall> PreviousLayer = LayerCallers[LayerIndex];
679           Цикл — for (int32 CallInputIndex = 0; CallInputIndex < CurrentLayer->FunctionInputs.Num(); CallInputIndex++)
681             Объявляет — FFunctionExpressionInput& CurrentInput = CurrentLayer->FunctionInputs[CallInputIndex];
682             Объявляет — EMaterialValueType CurrentInputType = CurrentInput.ExpressionInput->GetInputValueType(0);
683             Если (!CurrentInput.ExpressionInput || CurrentInputType != MCT_MaterialAttributes)
686               Если (CallInputIndex < CurrentLayer->FunctionInputs.Num() - 1)
688                 Вызывает UE_LOGF(LogMaterial, Warning, "LayerStack's layer-only graph chain in \"%ls\" is cut short due to missing MaterialAttributes input in %ls.", Material ? *(Material->GetName()) : TEXT("Unknown"), *CurrentLayer->GetName())
691               Выходит из ближайшего цикла или switch — break;
696             Цикл — for (int32 CallOutputIndex = 0; CallOutputIndex < PreviousLayer->FunctionOutputs.Num(); CallOutputIndex++)
698               Объявляет — FFunctionExpressionOutput& PreviousOutput = PreviousLayer->FunctionOutputs[CallOutputIndex];
699               Если (PreviousOutput.ExpressionOutput && CurrentInput.Input.InputName == PreviousOutput.ExpressionOutput->OutputName && CanConnectMaterialValueTypes(CurrentInputType, PreviousOutput.ExpressionOutput->GetOutputValueType(0)))
703                 Вызывает CurrentInput.Input.Connect(0, PreviousOutput.ExpressionOutput)
704                 Выходит из ближайшего цикла или switch — break;
708           Записывает в CurrentLayer значение PreviousLayer
712       Записывает в bIsLayerGraphBuilt значение true
716 Если (!bIsLayerGraphBuilt && bReportErrors)
718   Вызывает UE_LOGF(LogMaterial, Warning, "Failed to build LayerStack graph for %ls.", Material ? *(Material->GetName()) : TEXT("Unknown"))
```

<a id="sym-1334216"></a>

## UMaterialExpressionLayerStack::RebuildLayerGraph::__anone396f97b0502

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 542 · function

```
void UMaterialExpressionLayerStack::RebuildLayerGraph::__anone396f97b0502(const TArray<UMaterialFunctionInterface*>& Functions, TArray<TObjectPtr<UMaterialExpressionMaterialFunctionCall>>& CallerArray, int32& CallerCount, EMaterialParameterAssociation InAssociation)
```

Лямбда AST · строки 542–611

```
541 Захват лямбды — [this]
543 Записывает в CallerCount значение 0
544 Если (Functions.IsEmpty())
546   Вызывает CallerArray.Empty()
547   Завершает вызов без значения
550 Объявляет — int32 NumFunctions = Functions.Num();
551 Объявляет — int32 NumCallers = CallerArray.Num();
553 Если (NumFunctions > NumCallers)
555   Цикл с условием — while (CallerArray.Num() < NumFunctions)
557     Вызывает CallerArray.Push(NewObject<UMaterialExpressionMaterialFunctionCall>(GetTransientPackage()))
560 Иначе
560   Если (NumFunctions < NumCallers)
562     Вызывает CallerArray.SetNum(NumFunctions, EAllowShrinking::Yes)
565 Цикл — for (int32 LayerIndex = 0; LayerIndex < Functions.Num(); LayerIndex++)
568   Объявляет — TObjectPtr<UMaterialExpressionMaterialFunctionCall>& FunctionCaller = CallerArray[LayerIndex];
569   Объявляет — UMaterialFunctionInterface* CurrentFunction = Functions[LayerIndex];
570   Записывает в FunctionCaller->FunctionParameterInfo.Index значение LayerIndex
571   Если (FunctionCaller->MaterialFunction != CurrentFunction)
573     Вызывает FunctionCaller->SetMaterialFunction(CurrentFunction)
574     Записывает в FunctionCaller->FunctionParameterInfo.Association значение InAssociation
575     Вызывает FunctionCaller->UpdateFromFunctionResource()
578   Если (!this->LayerInputs.IsEmpty() && !FunctionCaller->FunctionInputs.IsEmpty())
580     Перебор — for (FMaterialLayerInput& LayerInput : this->LayerInputs)
582       Если (!LayerInput.Expression)
584         Переходит к следующей итерации — continue;
587       Цикл — for (int32 CallInputIndex = 0; CallInputIndex < FunctionCaller->FunctionInputs.Num(); CallInputIndex++)
589         Объявляет — FFunctionExpressionInput& ThisInput = FunctionCaller->FunctionInputs[CallInputIndex];
590         Если (!ThisInput.ExpressionInput)
592           Переходит к следующей итерации — continue;
596         Если (ThisInput.Input.InputName == LayerInput.InputName && ThisInput.ExpressionInput->InputType == LayerInput.InputType)
600           Вызывает ThisInput.Input.Connect(LayerInput.OutputIndex, LayerInput.Expression)
606   Если (FunctionCaller->MaterialFunction)
608     Операция — CallerCount++
```

<a id="sym-1334217"></a>

## UMaterialExpressionLayerStack::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 722 · function

```
void UMaterialExpressionLayerStack::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 722–736

```
724 Если (PropertyChangedEvent.Property)
726   Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
727   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionLayerStack, AvailableLayers) || PropertyName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionLayerStack, AvailableBlends))
731     Записывает в bAreAvailableLayersValid значение false
732     Вызывает ResolveLayerInputs()
735 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334218"></a>

## UMaterialExpressionLayerStack::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 738 · function

```
void UMaterialExpressionLayerStack::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 738–741

```
740 Вызывает OutCaptions.Add(TEXT("Layer Stack"))
```

<a id="sym-1334219"></a>

## UMaterialExpressionLayerStack::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 743 · function

```
void UMaterialExpressionLayerStack::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 743–746

```
745 Вызывает ConvertToMultilineToolTip(TEXT("Evaluates the material layer stack against it's available layer functions, and outputs the merged attributes via the specified blends."), 40, OutToolTip)
```

<a id="sym-1334220"></a>

## UMaterialExpressionLayerStack::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 748 · function

```
FName UMaterialExpressionLayerStack::GetInputName(int32 InputIndex) const
```

AST · строки 748–751

```
750 Возвращает LayerInputs.IsValidIndex(InputIndex) ? FName(LayerInputs[InputIndex].GetInputName()) : NAME_None
```

<a id="sym-1334221"></a>

## UMaterialExpressionLayerStack::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 753 · function

```
FExpressionInput * UMaterialExpressionLayerStack::GetInput(int32 InputIndex)
```

AST · строки 753–756

```
755 Возвращает LayerInputs.IsValidIndex(InputIndex) ? &LayerInputs[InputIndex] : nullptr
```

<a id="sym-1334222"></a>

## UMaterialExpressionLayerStack::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 758 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionLayerStack::GetInputsView()
```

AST · строки 758–761

```
760 Возвращает CachedInputs
```

<a id="sym-1334223"></a>

## UMaterialExpressionLayerStack::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionLayerStack.cpp, строка 763 · function

```
EMaterialValueType UMaterialExpressionLayerStack::GetInputValueType(int32 InputIndex)
```

AST · строки 763–766

```
765 Возвращает LayerInputs.IsValidIndex(InputIndex) ? UMaterialExpressionFunctionInput::GetMaterialTypeFromInputType(LayerInputs[InputIndex].InputType) : MCT_Unknown
```

<a id="sym-1334224"></a>

## UMaterialExpressionNoise::UMaterialExpressionNoise

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 23 · function

```
UMaterialExpressionNoise::UMaterialExpressionNoise(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–52

```
24 Инициализирует — : Super(ObjectInitializer)
27 Операция — struct FConstructorStatics { FText NAME_Utility; FConstructorStatics() : NAME_Utility(LOCTEXT("Utility", "Utility")) { } }
35 Объявляет — static FConstructorStatics ConstructorStatics;
37 Записывает в Scale значение 1.0f
38 Записывает в Levels значение 6
39 Записывает в Quality значение 1
40 Записывает в OutputMin значение -1.0f
41 Записывает в OutputMax значение 1.0f
42 Записывает в LevelScale значение 2.0f
43 Записывает в NoiseFunction значение NOISEFUNCTION_SimplexTex
44 Записывает в bTurbulence значение true
45 Записывает в bTiling значение false
46 Записывает в RepeatSize значение 512
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Utility)
```

<a id="sym-1334225"></a>

## UMaterialExpressionNoise::UMaterialExpressionNoise::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 30 · function

```
UMaterialExpressionNoise::UMaterialExpressionNoise::FConstructorStatics::FConstructorStatics()
```

AST · строки 30–33

```
31 Инициализирует — : NAME_Utility(LOCTEXT("Utility", "Utility"))
32 Пустое тело функции.
```

<a id="sym-1334226"></a>

## UMaterialExpressionNoise::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 55 · function

```
bool UMaterialExpressionNoise::CanEditChange(const FProperty * InProperty) const
```

AST · строки 55–83

```
57 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
58 Если (bIsEditable && InProperty != nullptr)
60   Объявляет — FName PropertyFName = InProperty->GetFName();
62   Объявляет — bool bTilableNoiseType = NoiseFunction == NOISEFUNCTION_GradientALU || NoiseFunction == NOISEFUNCTION_ValueALU || NoiseFunction == NOISEFUNCTION_GradientTex || NoiseFunction == NOISEFUNCTION_VoronoiALU;
65   Объявляет — bool bSupportsQuality = (NoiseFunction == NOISEFUNCTION_VoronoiALU);
67   Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionNoise, bTiling))
69     Записывает в bIsEditable значение bTilableNoiseType
71   Иначе
71     Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionNoise, RepeatSize))
73       Записывает в bIsEditable значение bTilableNoiseType && bTiling
76   Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionNoise, Quality))
78     Записывает в bIsEditable значение bSupportsQuality
82 Возвращает bIsEditable
```

<a id="sym-1334227"></a>

## UMaterialExpressionNoise::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 85 · function

```
FName UMaterialExpressionNoise::GetInputName(int32 InputIndex) const
```

AST · строки 85–93

```
87 Если (GetInput(InputIndex) == &Position)
89   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
92 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1334228"></a>

## UMaterialExpressionNoise::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 95 · function

```
void UMaterialExpressionNoise::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 95–107

```
97 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
98 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
100   Если (GraphNode)
102     Вызывает GraphNode->ReconstructNode()
106 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334229"></a>

## UMaterialExpressionNoise::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 109 · function

```
int32 UMaterialExpressionNoise::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 109–134

```
111 Объявляет — int32 PositionInput;
113 Если (Position.GetTracedInput().Expression)
115   Записывает в PositionInput значение Position.Compile(Compiler)
117 Иначе
119   Записывает в PositionInput значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType, true))
122 Объявляет — int32 FilterWidthInput;
124 Если (FilterWidth.GetTracedInput().Expression)
126   Записывает в FilterWidthInput значение FilterWidth.Compile(Compiler)
128 Иначе
130   Записывает в FilterWidthInput значение Compiler->Constant(0)
133 Возвращает Compiler->Noise(PositionInput, WorldPositionOriginType, Scale, Quality, NoiseFunction, bTurbulence, Levels, OutputMin, OutputMax, LevelScale, FilterWidthInput, bTiling, RepeatSize)
```

<a id="sym-1334230"></a>

## UMaterialExpressionNoise::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 136 · function

```
void UMaterialExpressionNoise::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 136–142

```
138 Объявляет — const UEnum* NFEnum = StaticEnum<ENoiseFunction>();
139 Вызывает check(NFEnum)
140 Вызывает OutCaptions.Add(NFEnum->GetDisplayNameTextByValue(NoiseFunction).ToString())
141 Вызывает OutCaptions.Add(TEXT("Noise"))
```

<a id="sym-1334231"></a>

## UMaterialExpressionVectorNoise::UMaterialExpressionVectorNoise

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 150 · function

```
UMaterialExpressionVectorNoise::UMaterialExpressionVectorNoise(const FObjectInitializer & ObjectInitializer)
```

AST · строки 150–172

```
151 Инициализирует — : Super(ObjectInitializer)
154 Операция — struct FConstructorStatics { FText NAME_Utility; FConstructorStatics() : NAME_Utility(LOCTEXT("Utility", "Utility")) { } }
162 Объявляет — static FConstructorStatics ConstructorStatics;
164 Записывает в Quality значение 1
165 Записывает в NoiseFunction значение VNF_CellnoiseALU
166 Записывает в bTiling значение false
167 Записывает в TileSize значение 300
169 Ветка препроцессора — #if WITH_EDITORONLY_DATA
170   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Utility)
```

<a id="sym-1334232"></a>

## UMaterialExpressionVectorNoise::UMaterialExpressionVectorNoise::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 157 · function

```
UMaterialExpressionVectorNoise::UMaterialExpressionVectorNoise::FConstructorStatics::FConstructorStatics()
```

AST · строки 157–160

```
158 Инициализирует — : NAME_Utility(LOCTEXT("Utility", "Utility"))
159 Пустое тело функции.
```

<a id="sym-1334233"></a>

## UMaterialExpressionVectorNoise::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 175 · function

```
bool UMaterialExpressionVectorNoise::CanEditChange(const FProperty * InProperty) const
```

AST · строки 175–196

```
177 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
178 Если (bIsEditable && InProperty != nullptr)
180   Объявляет — FName PropertyFName = InProperty->GetFName();
182   Объявляет — bool bSupportsQuality = (NoiseFunction == VNF_VoronoiALU);
184   Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionVectorNoise, TileSize))
186     Записывает в bIsEditable значение bTiling
189   Иначе
189     Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionVectorNoise, Quality))
191       Записывает в bIsEditable значение bSupportsQuality
195 Возвращает bIsEditable
```

<a id="sym-1334234"></a>

## UMaterialExpressionVectorNoise::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 198 · function

```
FName UMaterialExpressionVectorNoise::GetInputName(int32 InputIndex) const
```

AST · строки 198–206

```
200 Если (GetInput(InputIndex) == &Position)
202   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
205 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1334235"></a>

## UMaterialExpressionVectorNoise::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 208 · function

```
void UMaterialExpressionVectorNoise::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 208–220

```
210 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
211 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
213   Если (GraphNode)
215     Вызывает GraphNode->ReconstructNode()
219 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334236"></a>

## UMaterialExpressionVectorNoise::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 222 · function

```
int32 UMaterialExpressionVectorNoise::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 222–236

```
224 Объявляет — int32 PositionInput;
226 Если (Position.GetTracedInput().Expression)
228   Записывает в PositionInput значение Position.Compile(Compiler)
230 Иначе
232   Записывает в PositionInput значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType, true))
235 Возвращает Compiler->VectorNoise(PositionInput, WorldPositionOriginType, Quality, NoiseFunction, bTiling, TileSize)
```

<a id="sym-1334237"></a>

## UMaterialExpressionVectorNoise::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 238 · function

```
void UMaterialExpressionVectorNoise::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 238–244

```
240 Объявляет — const UEnum* VNFEnum = StaticEnum<EVectorNoiseFunction>();
241 Вызывает check(VNFEnum)
242 Вызывает OutCaptions.Add(VNFEnum->GetDisplayNameTextByValue(NoiseFunction).ToString())
243 Вызывает OutCaptions.Add(TEXT("Vector Noise"))
```

<a id="sym-1334238"></a>

## UMaterialExpressionScalarBlueNoise::UMaterialExpressionScalarBlueNoise

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 252 · function

```
UMaterialExpressionScalarBlueNoise::UMaterialExpressionScalarBlueNoise(const FObjectInitializer & ObjectInitializer)
```

AST · строки 252–269

```
253 Инициализирует — : Super(ObjectInitializer)
256 Операция — struct FConstructorStatics { FText NAME_Utility; FConstructorStatics() : NAME_Utility(LOCTEXT("Noise", "Noise")) { } }
264 Объявляет — static FConstructorStatics ConstructorStatics;
266 Ветка препроцессора — #if WITH_EDITORONLY_DATA
267   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Utility)
```

<a id="sym-1334239"></a>

## UMaterialExpressionScalarBlueNoise::UMaterialExpressionScalarBlueNoise::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 259 · function

```
UMaterialExpressionScalarBlueNoise::UMaterialExpressionScalarBlueNoise::FConstructorStatics::FConstructorStatics()
```

AST · строки 259–262

```
260 Инициализирует — : NAME_Utility(LOCTEXT("Noise", "Noise"))
261 Пустое тело функции.
```

<a id="sym-1334240"></a>

## UMaterialExpressionScalarBlueNoise::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 273 · function

```
EMaterialValueType UMaterialExpressionScalarBlueNoise::GetOutputValueType(int32 OutputIndex)
```

AST · строки 273–276

```
275 Возвращает MCT_Float1
```

<a id="sym-1334241"></a>

## UMaterialExpressionScalarBlueNoise::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 278 · function

```
int32 UMaterialExpressionScalarBlueNoise::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ScalarBlueNoise без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает Compiler->ScalarBlueNoise()
```

<a id="sym-1334242"></a>

## UMaterialExpressionScalarBlueNoise::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 283 · function

```
void UMaterialExpressionScalarBlueNoise::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 283–286

```
285 Вызывает OutCaptions.Add(TEXT("Scalar Blue Noise"))
```

<a id="sym-1334243"></a>

## UMaterialExpressionScalarBlueNoise::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 288 · function

```
void UMaterialExpressionScalarBlueNoise::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 288–293

```
290 Вызывает OutToolTip.Add(TEXT("Return a blue noise value in [0.1] for each pixel on screen."))
291 Вызывает OutToolTip.Add(TEXT("Be aware that this node might not play well when seen in ray traced reflections or path tracing,"))
292 Вызывает OutToolTip.Add(TEXT("when secondary rays cannot use pixel position."))
```

<a id="sym-1334244"></a>

## UMaterialExpressionScalarBlueNoise::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionNoise.cpp, строка 295 · function

```
void UMaterialExpressionScalarBlueNoise::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

Передаёт управление GetExpressionToolTip с аргументами OutToolTip. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает GetExpressionToolTip(OutToolTip)
```

<a id="sym-1334245"></a>

## FMaterialExpressionSettings::Get

Source/Runtime/Engine/Private/Materials/MaterialExpressionSettings.cpp, строка 8 · function

```
FMaterialExpressionSettings * FMaterialExpressionSettings::Get()
```

AST · строки 8–12

```
10 Объявляет — static FMaterialExpressionSettings Inst;
11 Возвращает &Inst
```

<a id="sym-1334246"></a>

## FMaterialExpressionSettings::RegisterIsClassPathAllowedDelegate

Source/Runtime/Engine/Private/Materials/MaterialExpressionSettings.cpp, строка 14 · function

```
void FMaterialExpressionSettings::RegisterIsClassPathAllowedDelegate(const FName OwnerName,FOnIsClassPathAllowed Delegate)
```

Передаёт управление IsClassPathAllowedDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает IsClassPathAllowedDelegates.Add(OwnerName, Delegate)
```

<a id="sym-1334247"></a>

## FMaterialExpressionSettings::UnregisterIsClassPathAllowedDelegate

Source/Runtime/Engine/Private/Materials/MaterialExpressionSettings.cpp, строка 19 · function

```
void FMaterialExpressionSettings::UnregisterIsClassPathAllowedDelegate(const FName OwnerName)
```

Передаёт управление IsClassPathAllowedDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает IsClassPathAllowedDelegates.Remove(OwnerName)
```

<a id="sym-1334248"></a>

## FMaterialExpressionSettings::IsClassPathAllowed

Source/Runtime/Engine/Private/Materials/MaterialExpressionSettings.cpp, строка 24 · function

```
bool FMaterialExpressionSettings::IsClassPathAllowed(const FTopLevelAssetPath & InClassPath) const
```

AST · строки 24–34

```
26 Перебор — for (const TPair<FName, FOnIsClassPathAllowed>& DelegatePair : IsClassPathAllowedDelegates)
28   Если (!DelegatePair.Value.Execute(InClassPath))
30     Возвращает false
33 Возвращает true
```

<a id="sym-1334249"></a>

## FMaterialExpressionSettings::HasClassPathFiltering

Source/Runtime/Engine/Private/Materials/MaterialExpressionSettings.cpp, строка 36 · function

```
bool FMaterialExpressionSettings::HasClassPathFiltering() const
```

AST · строки 36–39

```
38 Возвращает IsClassPathAllowedDelegates.Num() > 0
```

<a id="sym-1334250"></a>

## IsExpressionClassPermitted

Source/Runtime/Engine/Private/Materials/MaterialExpressionSettings.cpp, строка 43 · function

```
bool IsExpressionClassPermitted(const UClass * const Class)
```

AST · строки 43–63

```
45 Если (Class)
48   Если (Class->bCooked)
50     Возвращает true
53   Ветка препроцессора — #if WITH_EDITOR
55     Объявляет — const bool bIsClassPathAllowed = FMaterialExpressionSettings::Get()->IsClassPathAllowed(FTopLevelAssetPath(Class->GetPathName()));
56     Если (!bIsClassPathAllowed)
58       Возвращает false
62 Возвращает true
```

<a id="sym-1334251"></a>

## SubstrateMergeSubSurfaceType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 30 · function

```
EMaterialSubSurfaceType SubstrateMergeSubSurfaceType(EMaterialSubSurfaceType A,EMaterialSubSurfaceType B)
```

AST · строки 30–35

```
34 Возвращает EMaterialSubSurfaceType(FMath::Max(uint32(A), uint32(B)))
```

<a id="sym-1334252"></a>

## SubstrateBlendNormal

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 38 · function

```
int32 SubstrateBlendNormal(class FMaterialCompiler * Compiler,int32 NormalCodeChunk0,int32 NormalCodeChunk1,int32 MixCodeChunk)
```

AST · строки 38–44

```
40 Объявляет — int32 SafeMixCodeChunk = Compiler->Saturate(MixCodeChunk);
41 Объявляет — int32 LerpedNormal = Compiler->Lerp(NormalCodeChunk0, NormalCodeChunk1, SafeMixCodeChunk);
42 Объявляет — int32 BlendedNormalCodeChunk = Compiler->Div(LerpedNormal, Compiler->SquareRoot(Compiler->Dot(LerpedNormal, LerpedNormal)));
43 Возвращает BlendedNormalCodeChunk
```

<a id="sym-1334253"></a>

## AssignOperatorIndexIfNotNull

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 46 · function

```
void AssignOperatorIndexIfNotNull(int32 & NextOperatorPin,FSubstrateOperator * Operator)
```

AST · строки 46–49

```
48 Записывает в NextOperatorPin значение Operator ? Operator->Index : INDEX_NONE
```

<a id="sym-1334254"></a>

## CombineFlagForParameterBlending

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 51 · function

```
void CombineFlagForParameterBlending(FSubstrateOperator & DstOp,FSubstrateOperator * OpA,FSubstrateOperator * OpB)
```

AST · строки 51–65

```
53 Если (OpA && OpB)
55   Вызывает DstOp.CombineFlagsForParameterBlending(*OpA, *OpB)
57 Иначе
57   Если (OpA)
59     Вызывает DstOp.CopyFlagsForParameterBlending(*OpA)
61   Иначе
61     Если (OpB)
63       Вызывает DstOp.CopyFlagsForParameterBlending(*OpB)
```

<a id="sym-1334255"></a>

## CastToNonLWCType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 73 · function

```
int32 CastToNonLWCType(class FMaterialCompiler * Compiler,int32 CodeChunk)
```

AST · строки 73–82

```
75 Объявляет — EMaterialValueType Type = Compiler->GetType(CodeChunk);
76 Если (IsLWCType(Type))
78   Записывает в Type значение MakeNonLWCType(Type)
79   Записывает в CodeChunk значение Compiler->ValidCast(CodeChunk, Type)
81 Возвращает CodeChunk
```

<a id="sym-1334256"></a>

## CompileWithDefaultFloat1

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 88 · function

```
int32 CompileWithDefaultFloat1(class FMaterialCompiler * Compiler,FExpressionInput & Input,float X,const FScalarMaterialInput * RootNodeInput=nullptr)
```

AST · строки 88–98

```
90 Объявляет — int32 DefaultCodeChunk = Compiler->Constant(X);
91 Если (RootNodeInput && RootNodeInput->UseConstant)
93   Записывает в DefaultCodeChunk значение Compiler->Constant(RootNodeInput->Constant)
95 Объявляет — int32 CodeChunk = Input.GetTracedInput().Expression ? Input.Compile(Compiler) : DefaultCodeChunk;
96 Записывает в CodeChunk значение CastToNonLWCType(Compiler, CodeChunk)
97 Возвращает CodeChunk == INDEX_NONE ? DefaultCodeChunk : CodeChunk
```

<a id="sym-1334257"></a>

## CompileWithDefaultFloat2

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 99 · function

```
int32 CompileWithDefaultFloat2(class FMaterialCompiler * Compiler,FExpressionInput & Input,float X,float Y,const FVector2MaterialInput * RootNodeInput=nullptr)
```

AST · строки 99–109

```
101 Объявляет — int32 DefaultCodeChunk = Compiler->Constant2(X, Y);
102 Если (RootNodeInput && RootNodeInput->UseConstant)
104   Записывает в DefaultCodeChunk значение Compiler->Constant2(RootNodeInput->Constant.X, RootNodeInput->Constant.Y)
106 Объявляет — int32 CodeChunk = Input.GetTracedInput().Expression ? Input.Compile(Compiler) : DefaultCodeChunk;
107 Записывает в CodeChunk значение CastToNonLWCType(Compiler, CodeChunk)
108 Возвращает CodeChunk == INDEX_NONE ? DefaultCodeChunk : CodeChunk
```

<a id="sym-1334258"></a>

## CompileWithDefaultFloat3

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 110 · function

```
int32 CompileWithDefaultFloat3(class FMaterialCompiler * Compiler,FExpressionInput & Input,float X,float Y,float Z,const FColorMaterialInput * RootNodeInput=nullptr)
```

AST · строки 110–120

```
112 Объявляет — int32 DefaultCodeChunk = Compiler->Constant3(X, Y, Z);
113 Если (RootNodeInput && RootNodeInput->UseConstant)
115   Записывает в DefaultCodeChunk значение Compiler->Constant3(RootNodeInput->Constant.R, RootNodeInput->Constant.G, RootNodeInput->Constant.B)
117 Объявляет — int32 CodeChunk = Input.GetTracedInput().Expression ? Input.Compile(Compiler) : DefaultCodeChunk;
118 Записывает в CodeChunk значение CastToNonLWCType(Compiler, CodeChunk)
119 Возвращает CodeChunk == INDEX_NONE ? DefaultCodeChunk : CodeChunk
```

<a id="sym-1334259"></a>

## CompileWithDefaultNormalWS

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 121 · function

```
int32 CompileWithDefaultNormalWS(class FMaterialCompiler * Compiler,FExpressionInput & Input,bool bConvertToRequestedSpace=true)
```

AST · строки 121–143

```
123 Если (Input.GetTracedInput().Expression != nullptr)
125   Объявляет — int32 NormalCodeChunk = Input.Compile(Compiler);
127   Если (NormalCodeChunk == INDEX_NONE)
130     Возвращает Compiler->VertexNormal()
134   Записывает в NormalCodeChunk значение Compiler->ForceCast(NormalCodeChunk, MCT_Float3, MFCF_ExactMatch | MFCF_ReplicateValue)
135   Записывает в NormalCodeChunk значение CastToNonLWCType(Compiler, NormalCodeChunk)
136   Записывает в NormalCodeChunk значение NormalCodeChunk == INDEX_NONE ? Compiler->VertexNormal() : NormalCodeChunk
139   Возвращает bConvertToRequestedSpace ? Compiler->TransformNormalFromRequestedBasisToWorld(NormalCodeChunk) : NormalCodeChunk
142 Возвращает Compiler->VertexNormal()
```

<a id="sym-1334260"></a>

## CompileWithDefaultTangentWS

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 144 · function

```
int32 CompileWithDefaultTangentWS(class FMaterialCompiler * Compiler,FExpressionInput & Input,bool bConvertToRequestedSpace=true)
```

AST · строки 144–164

```
146 Если (Input.GetTracedInput().Expression != nullptr)
148   Объявляет — int32 TangentCodeChunk = Input.Compile(Compiler);
150   Если (TangentCodeChunk == INDEX_NONE)
153     Возвращает Compiler->VertexTangent()
157   Записывает в TangentCodeChunk значение Compiler->ForceCast(TangentCodeChunk, MCT_Float3, MFCF_ExactMatch | MFCF_ReplicateValue)
160   Возвращает bConvertToRequestedSpace ? Compiler->TransformNormalFromRequestedBasisToWorld(TangentCodeChunk) : TangentCodeChunk
163 Возвращает Compiler->VertexTangent()
```

<a id="sym-1334261"></a>

## CreateSubsurfaceProfileParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 166 · function

```
int32 CreateSubsurfaceProfileParameter(class FMaterialCompiler * Compiler,USubsurfaceProfile * InProfile)
```

AST · строки 166–172

```
168 Вызывает check(InProfile)
169 Объявляет — const FName SubsurfaceProfileParameterName = SubsurfaceProfile::CreateSubsurfaceProfileParameterName(InProfile);
170 Объявляет — const int32 SSSProfileCodeChunk = Compiler->ForceCast(Compiler->ScalarParameter(SubsurfaceProfileParameterName, 1.0f), MCT_Float1);
171 Возвращает SSSProfileCodeChunk
```

<a id="sym-1334262"></a>

## CreateDefaultSubsurfaceProfileParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 174 · function

```
int32 CreateDefaultSubsurfaceProfileParameter(class FMaterialCompiler * Compiler)
```

AST · строки 174–178

```
176 Объявляет — const int32 SSSProfileCodeChunk = Compiler->ForceCast(Compiler->ScalarParameter(SubsurfaceProfile::GetSubsurfaceProfileParameterName(), 1.0f), MCT_Float1);
177 Возвращает SSSProfileCodeChunk
```

<a id="sym-1334263"></a>

## UMaterialExpressionSubstrateShadingModels::UMaterialExpressionSubstrateShadingModels

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 183 · function

```
UMaterialExpressionSubstrateShadingModels::UMaterialExpressionSubstrateShadingModels(const FObjectInitializer & ObjectInitializer)
```

AST · строки 183–195

```
184 Инициализирует — : Super(ObjectInitializer)
186 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Conversion", "Substrate Conversion")) { } }
191 Объявляет — static FConstructorStatics ConstructorStatics;
192 Ветка препроцессора — #if WITH_EDITORONLY_DATA
193   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334264"></a>

## UMaterialExpressionSubstrateShadingModels::UMaterialExpressionSubstrateShadingModels::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 189 · function

```
UMaterialExpressionSubstrateShadingModels::UMaterialExpressionSubstrateShadingModels::FConstructorStatics::FConstructorStatics()
```

AST · строки 189–189

```
189 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Conversion", "Substrate Conversion"))
189 Пустое тело функции.
```

<a id="sym-1334265"></a>

## UMaterialExpressionSubstrateShadingModels::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 198 · function

```
FExpressionInput * UMaterialExpressionSubstrateShadingModels::GetInput(int32 InputIndex)
```

AST · строки 198–225

```
200 Выбор ветви — switch (InputIndex)
202   Ветка 0
202     Возвращает &BaseColor
203   Ветка 1
203     Возвращает &Metallic
204   Ветка 2
204     Возвращает &Specular
205   Ветка 3
205     Возвращает &Roughness
206   Ветка 4
206     Возвращает &Anisotropy
207   Ветка 5
207     Возвращает &EmissiveColor
208   Ветка 6
208     Возвращает &Normal
209   Ветка 7
209     Возвращает &Tangent
210   Ветка 8
210     Возвращает &SubSurfaceColor
211   Ветка 9
211     Возвращает &ClearCoat
212   Ветка 10
212     Возвращает &ClearCoatRoughness
213   Ветка 11
213     Возвращает &Opacity
214   Ветка 12
214     Возвращает &TransmittanceColor
215   Ветка 13
215     Возвращает &WaterScatteringCoefficients
216   Ветка 14
216     Возвращает &WaterAbsorptionCoefficients
217   Ветка 15
217     Возвращает &WaterPhaseG
218   Ветка 16
218     Возвращает &ColorScaleBehindWater
219   Ветка 17
219     Возвращает &ClearCoatNormal
220   Ветка 18
220     Возвращает &CustomTangent
221   Ветка 19
221     Возвращает &ThinTranslucentSurfaceCoverage
222   Ветка 20
222     Возвращает &ShadingModel
223   Ветка default
223     Возвращает nullptr
```

<a id="sym-1334266"></a>

## UMaterialExpressionSubstrateShadingModels::CompileCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 232 · function

```
int32 UMaterialExpressionSubstrateShadingModels::CompileCommon(class FMaterialCompiler * Compiler,FExpressionInput & BaseColor,FExpressionInput & Specular,FExpressionInput & Metallic,FExpressionInput & Roughness,FExpressionInput & EmissiveColor,FExpressionInput & Opacity,FExpressionInput & SubSurfaceColor,FExpressionInput & ClearCoat,FExpressionInput & ClearCoatRoughness,FExpressionInput & ShadingModel,TEnumAsByte<enum EMaterialShadingModel> ShadingModelOverride,FExpressionInput & TransmittanceColor,FExpressionInput & ThinTranslucentSurfaceCoverage,FExpressionInput & WaterScatteringCoefficients,FExpressionInput & WaterAbsorptionCoefficients,FExpressionInput & WaterPhaseG,FExpressionInput & ColorScaleBehindWater,const bool bHasAnisotropy,FExpressionInput & Anisotropy,FExpressionInput & Normal,FExpressionInput & Tangent,FExpressionInput & ClearCoatNormal,FExpressionInput & CustomTangent,const bool bHasSSS,USubsurfaceProfile * SSSProfile,const UMaterialEditorOnlyData * EditorOnlyData)
```

AST · строки 232–377

```
244 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(RoughnessCodeChunk, MP_Roughness, CompileWithDefaultFloat1(Compiler, Roughness, 0.5f, EditorOnlyData ? &EditorOnlyData->Roughness : nullptr))
245 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(AnisotropyCodeChunk, MP_Anisotropy, CompileWithDefaultFloat1(Compiler, Anisotropy, 0.0f, EditorOnlyData ? &EditorOnlyData->Anisotropy : nullptr))
248 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(NormalCodeChunk, MP_Normal, CompileWithDefaultNormalWS(Compiler, Normal))
254 Если (NormalCodeChunk == INDEX_NONE)
254   Записывает в NormalCodeChunk значение Compiler->VertexNormal()
256 Объявляет — int32 TangentCodeChunk = INDEX_NONE;
257 Если (bHasAnisotropy)
259   Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(TangentCodeChunkTmp, MP_Tangent, CompileWithDefaultTangentWS(Compiler, Tangent))
260   Записывает в TangentCodeChunk значение TangentCodeChunkTmp
262 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk, TangentCodeChunk);
263 Объявляет — const FString BasisIndexMacro = Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis);
265 Объявляет — const bool bHasCoatNormal = ClearCoatNormal.IsConnected();
267 Объявляет — int32 ClearCoat_NormalCodeChunk = INDEX_NONE;
268 Объявляет — int32 ClearCoat_TangentCodeChunk = INDEX_NONE;
269 Объявляет — FString ClearCoat_BasisIndexMacro;
270 Объявляет — FSubstrateRegisteredSharedLocalBasis ClearCoat_NewRegisteredSharedLocalBasis;
271 Если (bHasCoatNormal)
273   Записывает в ClearCoat_NormalCodeChunk значение CompileWithDefaultNormalWS(Compiler, ClearCoatNormal)
274   Записывает в ClearCoat_TangentCodeChunk значение TangentCodeChunk
275   Записывает в ClearCoat_NewRegisteredSharedLocalBasis значение SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, ClearCoat_NormalCodeChunk, ClearCoat_TangentCodeChunk)
276   Записывает в ClearCoat_BasisIndexMacro значение Compiler->GetSubstrateSharedLocalBasisIndexMacro(ClearCoat_NewRegisteredSharedLocalBasis)
278 Иначе
280   Записывает в ClearCoat_NormalCodeChunk значение NormalCodeChunk
281   Записывает в ClearCoat_TangentCodeChunk значение TangentCodeChunk
282   Записывает в ClearCoat_NewRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
283   Записывает в ClearCoat_BasisIndexMacro значение BasisIndexMacro
287 Объявляет — int32 CustomTangent_TangentCodeChunk = INDEX_NONE;
288 Объявляет — const bool bHasCustomTangent = CustomTangent.IsConnected();
289 Если (bHasCustomTangent)
292   Записывает в CustomTangent_TangentCodeChunk значение CompileWithDefaultNormalWS(Compiler, CustomTangent, false /*bConvertToRequestedSpace*/)
294 Иначе
296   Записывает в CustomTangent_TangentCodeChunk значение NormalCodeChunk
299 Объявляет — int32 SSSProfileCodeChunk = INDEX_NONE;
300 Если (bHasSSS && SSSProfile)
302   Записывает в SSSProfileCodeChunk значение CreateSubsurfaceProfileParameter(Compiler, SSSProfile)
304 Иначе
306   Записывает в SSSProfileCodeChunk значение CreateDefaultSubsurfaceProfileParameter(Compiler)
309 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
310 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
312 Объявляет — int32 OpacityCodeChunk = INDEX_NONE;
313 Объявляет — const float DefaultOpacity = 1.0f;
314 Если (!Compiler->SubstrateSkipsOpacityEvaluation())
318   Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(OpacityCodeChunkTmp, MP_Opacity, CompileWithDefaultFloat1(Compiler, Opacity, DefaultOpacity, EditorOnlyData ? &EditorOnlyData->Opacity : nullptr))
319   Записывает в OpacityCodeChunk значение OpacityCodeChunkTmp
321 Если (OpacityCodeChunk == INDEX_NONE)
323   Записывает в OpacityCodeChunk значение Compiler->Constant(DefaultOpacity)
326 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(EmissiveCodeChunk, MP_EmissiveColor, CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->EmissiveColor : nullptr))
328 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(BaseColorCodeChunk, MP_BaseColor, CompileWithDefaultFloat3(Compiler, BaseColor, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->BaseColor : nullptr))
329 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(SpecularChunk, MP_Specular, CompileWithDefaultFloat1(Compiler, Specular, 0.5f, EditorOnlyData ? &EditorOnlyData->Specular: nullptr))
330 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(MetallicCodeChunk, MP_Metallic, CompileWithDefaultFloat1(Compiler, Metallic, 0.0f, EditorOnlyData ? &EditorOnlyData->Metallic : nullptr))
332 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(SubSurfaceColorCodeChunk, MP_SubsurfaceColor, CompileWithDefaultFloat3(Compiler, SubSurfaceColor, 1.0f, 1.0f, 1.0f, EditorOnlyData ? &EditorOnlyData->SubsurfaceColor : nullptr))
334 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(ClearCoatCodeChunk, MP_CustomData0, CompileWithDefaultFloat1(Compiler, ClearCoat, 1.0f, EditorOnlyData ? &EditorOnlyData->ClearCoat : nullptr))
335 Вызывает LEGACY_DIRECT_ATTRIBUTE_MAPPING(ClearCoatRoughnessCodeChunk, MP_CustomData1, CompileWithDefaultFloat1(Compiler, ClearCoatRoughness, 0.1f, EditorOnlyData ? &EditorOnlyData->ClearCoatRoughness: nullptr))
337 Объявляет — int32 ShadingModelCodeChunk = ShadingModel.IsConnected() ? CompileWithDefaultFloat1(Compiler, ShadingModel, float(MSM_DefaultLit)) : Compiler->Constant(float(ShadingModelOverride));
338 Объявляет — int32 ShadingModelCount = Compiler->GetMaterialShadingModels().CountShadingModels();
339 Объявляет — const bool bHasDynamicShadingModels = ShadingModelCount > 1;
340 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateConversionFromLegacy( bHasDynamicShadingModels, // Metalness workflow BaseColorCodeChunk, SpecularChunk, MetallicCodeChunk, // Roughness RoughnessCodeChunk, AnisotropyCodeChunk, // SSS SubSurfaceColorCodeChunk, SSSProfileCodeChunk != INDEX_NONE ? SSSProfileCodeChunk : Compiler->Constant(0.0f), // Clear Coat / Custom ClearCoatCodeChunk, ClearCoatRoughnessCodeChunk, // Misc EmissiveCodeChunk, OpacityCodeChunk, CompileWithDefaultFloat3(Compiler, TransmittanceColor, 0.5f, 0.5f, 0.5f), CompileWithDefaultFloat1(Compiler, ThinTranslucentSurfaceCoverage, 1.0f), // Water CompileWithDefaultFloat3(Compiler, WaterScatteringCoefficients, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat3(Compiler, WaterAbsorptionCoefficients, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, WaterPhaseG, 0.0f), CompileWithDefaultFloat3(Compiler, ColorScaleBehindWater, 1.0f, 1.0f, 1.0f), // Shading model ShadingModelCodeChunk, NormalCodeChunk, TangentCodeChunk, BasisIndexMacro, ClearCoat_NormalCodeChunk, ClearCoat_TangentCodeChunk, ClearCoat_BasisIndexMacro, CustomTangent_TangentCodeChunk, !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
376 Возвращает OutputCodeChunk
```

<a id="sym-1334267"></a>

## UMaterialExpressionSubstrateShadingModels::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 379 · function

```
int32 UMaterialExpressionSubstrateShadingModels::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 379–391

```
381 Возвращает UMaterialExpressionSubstrateShadingModels::CompileCommon(Compiler, BaseColor, Specular, Metallic, Roughness, EmissiveColor, Opacity, SubSurfaceColor, ClearCoat, ClearCoatRoughness, ShadingModel, ShadingModelOverride, TransmittanceColor, ThinTranslucentSurfaceCoverage, WaterScatteringCoefficients, WaterAbsorptionCoefficients, WaterPhaseG, ColorScaleBehindWater, HasAnisotropy(), Anisotropy, Normal, Tangent, ClearCoatNormal, CustomTangent, HasSSS(), SubsurfaceProfile)
```

<a id="sym-1334268"></a>

## UMaterialExpressionSubstrateShadingModels::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 394 · function

```
void UMaterialExpressionSubstrateShadingModels::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 394–401

```
396 Если (GraphNode && PropertyChangedEvent.Property != nullptr)
398   Вызывает GraphNode->ReconstructNode()
400 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334269"></a>

## UMaterialExpressionSubstrateShadingModels::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 403 · function

```
void UMaterialExpressionSubstrateShadingModels::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 403–406

```
405 Вызывает OutCaptions.Add(TEXT("Substrate Shading Models"))
```

<a id="sym-1334270"></a>

## UMaterialExpressionSubstrateShadingModels::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 408 · function

```
EMaterialValueType UMaterialExpressionSubstrateShadingModels::GetOutputValueType(int32 OutputIndex)
```

AST · строки 408–411

```
410 Возвращает MCT_Substrate
```

<a id="sym-1334271"></a>

## UMaterialExpressionSubstrateShadingModels::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 413 · function

```
EMaterialValueType UMaterialExpressionSubstrateShadingModels::GetInputValueType(int32 InputIndex)
```

AST · строки 413–440

```
415 Если (InputIndex == 0)
415   Возвращает MCT_Float3
416 Иначе
416   Если (InputIndex == 1)
416     Возвращает MCT_Float1
417   Иначе
417     Если (InputIndex == 2)
417       Возвращает MCT_Float1
418     Иначе
418       Если (InputIndex == 3)
418         Возвращает MCT_Float1
419       Иначе
419         Если (InputIndex == 4)
419           Возвращает MCT_Float1
420         Иначе
420           Если (InputIndex == 5)
420             Возвращает MCT_Float3
421           Иначе
421             Если (InputIndex == 6)
421               Возвращает MCT_Float3
422             Иначе
422               Если (InputIndex == 7)
422                 Возвращает MCT_Float3
423               Иначе
423                 Если (InputIndex == 8)
423                   Возвращает MCT_Float3
424                 Иначе
424                   Если (InputIndex == 9)
424                     Возвращает MCT_Float1
425                   Иначе
425                     Если (InputIndex == 10)
425                       Возвращает MCT_Float1
426                     Иначе
426                       Если (InputIndex == 11)
426                         Возвращает MCT_Float1
427                       Иначе
427                         Если (InputIndex == 12)
427                           Возвращает MCT_Float3
428                         Иначе
428                           Если (InputIndex == 13)
428                             Возвращает MCT_Float3
429                           Иначе
429                             Если (InputIndex == 14)
429                               Возвращает MCT_Float3
430                             Иначе
430                               Если (InputIndex == 15)
430                                 Возвращает MCT_Float1
431                               Иначе
431                                 Если (InputIndex == 16)
431                                   Возвращает MCT_Float3
432                                 Иначе
432                                   Если (InputIndex == 17)
432                                     Возвращает MCT_Float3
433                                   Иначе
433                                     Если (InputIndex == 18)
433                                       Возвращает MCT_Float3
434                                     Иначе
434                                       Если (InputIndex == 19)
434                                         Возвращает MCT_Float1
435                                       Иначе
435                                         Если (InputIndex == 20)
435                                           Возвращает MCT_ShadingModel
436                                         Иначе
436                                           Если (InputIndex == 21)
436                                             Возвращает MCT_ShadingModel
438 Вызывает check(false)
439 Возвращает MCT_Float1
```

<a id="sym-1334272"></a>

## UMaterialExpressionSubstrateShadingModels::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 442 · function

```
FName UMaterialExpressionSubstrateShadingModels::GetInputName(int32 InputIndex) const
```

AST · строки 442–532

```
444 Объявляет — const bool bShadingModelFromExpression = ShadingModel.IsConnected();
446 Если (InputIndex == 0)
446   Возвращает TEXT("BaseColor")
447 Иначе
447   Если (InputIndex == 1)
447     Возвращает TEXT("Metallic")
448   Иначе
448     Если (InputIndex == 2)
448       Возвращает TEXT("Specular")
449     Иначе
449       Если (InputIndex == 3)
449         Возвращает TEXT("Roughness")
450       Иначе
450         Если (InputIndex == 4)
450           Возвращает TEXT("Anisotropy")
451         Иначе
451           Если (InputIndex == 5)
451             Возвращает TEXT("Emissive Color")
452           Иначе
452             Если (InputIndex == 6)
452               Возвращает TEXT("Normal")
453             Иначе
453               Если (InputIndex == 7)
453                 Возвращает TEXT("Tangent")
454               Иначе
454                 Если (InputIndex == 8)
456                   Если (!bShadingModelFromExpression && ShadingModelOverride == MSM_Cloth)
458                     Возвращает TEXT("Fuzz Color")
460                   Возвращает TEXT("Subsurface Color")
462                 Иначе
462                   Если (InputIndex == 9)
464                     Если (!bShadingModelFromExpression)
466                       Если (ShadingModelOverride == MSM_Cloth)
468                         Возвращает TEXT("Fuzz Amount")
470                       Иначе
470                         Если (ShadingModelOverride == MSM_Eye)
472                           Возвращает TEXT("Iris Mask")
474                         Иначе
474                           Если (ShadingModelOverride == MSM_Hair)
476                             Возвращает TEXT("Backlit")
478                           Иначе
478                             Если (ShadingModelOverride == MSM_ClearCoat)
480                               Возвращает TEXT("Clear Coat")
482                       Возвращает TEXT("Unused")
484                     Возвращает TEXT("Custom0")
486                   Иначе
486                     Если (InputIndex == 10)
488                       Если (!bShadingModelFromExpression)
490                         Если (ShadingModelOverride == MSM_Eye)
492                           Возвращает TEXT("Iris Distance")
494                         Иначе
494                           Если (ShadingModelOverride == MSM_ClearCoat)
496                             Возвращает TEXT("Clear Coat Roughness")
498                         Возвращает TEXT("Unused")
500                       Возвращает TEXT("Custom1")
502                     Иначе
502                       Если (InputIndex == 11)
502                         Возвращает TEXT("Opacity")
503                       Иначе
503                         Если (InputIndex == 12)
503                           Возвращает TEXT("Thin Translucent Transmittance Color")
504                         Иначе
504                           Если (InputIndex == 13)
504                             Возвращает TEXT("Water Scattering Coefficients")
505                           Иначе
505                             Если (InputIndex == 14)
505                               Возвращает TEXT("Water Absorption Coefficients")
506                             Иначе
506                               Если (InputIndex == 15)
506                                 Возвращает TEXT("Water Phase G")
507                               Иначе
507                                 Если (InputIndex == 16)
507                                   Возвращает TEXT("Color Scale BehindWater")
508                                 Иначе
508                                   Если (InputIndex == 17)
510                                     Если (!bShadingModelFromExpression && ShadingModelOverride == MSM_ClearCoat)
512                                       Возвращает TEXT("Clear Coat Bottom Normal")
514                                     Иначе
514                                       Если (!bShadingModelFromExpression && ShadingModelOverride == MSM_Eye)
516                                         Возвращает TEXT("Iris Normal")
518                                     Возвращает TEXT("Unused")
520                                   Иначе
520                                     Если (InputIndex == 18)
522                                       Если (!bShadingModelFromExpression && ShadingModelOverride == MSM_Eye)
524                                         Возвращает TEXT("Iris Tangent")
526                                       Возвращает TEXT("Custom Tangent")
528                                     Иначе
528                                       Если (InputIndex == 19)
528                                         Возвращает TEXT("Thin Translucent Surface Coverage")
529                                       Иначе
529                                         Если (InputIndex == 20)
529                                           Возвращает TEXT("Single Shading Model")
530                                         Иначе
530                                           Если (InputIndex == 21)
530                                             Возвращает TEXT("Shading Model From Expression")
531 Возвращает TEXT("Unknown")
```

<a id="sym-1334273"></a>

## UMaterialExpressionSubstrateShadingModels::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 534 · function

```
void UMaterialExpressionSubstrateShadingModels::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 534–542

```
536 Если (OutputIndex == 0)
538   Вызывает OutToolTip.Add(TEXT("TT Ouput"))
539   Завершает вызов без значения
541 Вызывает Super::GetConnectorToolTip(InputIndex, INDEX_NONE, OutToolTip)
```

<a id="sym-1334274"></a>

## UMaterialExpressionSubstrateShadingModels::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 544 · function

```
bool UMaterialExpressionSubstrateShadingModels::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 544–547

```
546 Возвращает true
```

<a id="sym-1334275"></a>

## UMaterialExpressionSubstrateShadingModels::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 549 · function

```
void UMaterialExpressionSubstrateShadingModels::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 549–593

```
552 Если (BaseColor.IsConnected())
552   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_BaseColor)
553 Если (Metallic.IsConnected())
553   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Metallic)
554 Если (Specular.IsConnected())
554   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Specular)
555 Если (Roughness.IsConnected())
555   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
556 Если (Anisotropy.IsConnected())
556   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Anisotropy)
557 Если (EmissiveColor.IsConnected())
557   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
558 Если (Normal.IsConnected())
558   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Normal)
559 Если (Tangent.IsConnected())
559   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Tangent)
560 Если (SubSurfaceColor.IsConnected())
560   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_SubsurfaceColor)
561 Если (ClearCoat.IsConnected())
561   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_CustomData0)
562 Если (ClearCoatRoughness.IsConnected())
562   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_CustomData1)
563 Если (Opacity.IsConnected())
563   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Opacity)
565 Если (ShadingModel.IsConnected())
567   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_ShadingModel)
570   Вызывает SubstrateMaterialInfo.SetShadingModelFromExpression(true)
572 Иначе
575   Если (ShadingModelOverride == MSM_Unlit)
575     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Unlit)
576   Если (ShadingModelOverride == MSM_DefaultLit)
576     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_DefaultLit)
577   Если (ShadingModelOverride == MSM_Subsurface)
577     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceWrap)
578   Если (ShadingModelOverride == MSM_PreintegratedSkin)
578     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceWrap)
579   Если (ShadingModelOverride == MSM_ClearCoat)
579     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_ClearCoat)
580   Если (ShadingModelOverride == MSM_SubsurfaceProfile)
580     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceProfile)
581   Если (ShadingModelOverride == MSM_TwoSidedFoliage)
581     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceThinTwoSided)
582   Если (ShadingModelOverride == MSM_Hair)
582     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Hair)
583   Если (ShadingModelOverride == MSM_Cloth)
583     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Cloth)
584   Если (ShadingModelOverride == MSM_Eye)
584     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Eye)
585   Если (ShadingModelOverride == MSM_SingleLayerWater)
585     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SingleLayerWater)
586   Если (ShadingModelOverride == MSM_ThinTranslucent)
586     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_ThinTranslucent)
589 Если (SubsurfaceProfile)
591   Вызывает SubstrateMaterialInfo.AddSubsurfaceProfile(SubsurfaceProfile)
```

<a id="sym-1334276"></a>

## AppendLegacyShadingModelToBSDFFeature

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 595 · function

```
void AppendLegacyShadingModelToBSDFFeature(const FMaterialShadingModelField & ShadingModels,const bool bAnisotropyEnabled,ESubstrateBsdfFeature & BsdfFeatures)
```

AST · строки 595–613

```
597 Если (ShadingModels.HasShadingModel(MSM_Eye))
597   Обновляет BsdfFeatures операцией |= с ESubstrateBsdfFeature::Eye
598 Если (ShadingModels.HasShadingModel(MSM_Hair))
598   Обновляет BsdfFeatures операцией |= с ESubstrateBsdfFeature::Hair
599 Если (ShadingModels.HasShadingModel(MSM_Cloth))
599   Обновляет BsdfFeatures операцией |= с ESubstrateBsdfFeature::Fuzz
600 Если (ShadingModels.HasShadingModel(MSM_ClearCoat))
600   Обновляет BsdfFeatures операцией |= с ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat
602 Если (ShadingModels.HasShadingModel(MSM_Subsurface) || ShadingModels.HasShadingModel(MSM_SubsurfaceProfile) || ShadingModels.HasShadingModel(MSM_TwoSidedFoliage) || ShadingModels.HasShadingModel(MSM_Eye) || ShadingModels.HasShadingModel(MSM_PreintegratedSkin))
606   Обновляет BsdfFeatures операцией |= с ESubstrateBsdfFeature::SSS
609 Если (bAnisotropyEnabled && (ShadingModels.HasShadingModel(MSM_DefaultLit) || ShadingModels.HasShadingModel(MSM_ClearCoat)))
611   Обновляет BsdfFeatures операцией |= с ESubstrateBsdfFeature::Anisotropy
```

<a id="sym-1334277"></a>

## UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 615 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon(class FMaterialCompiler * Compiler,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex,const FExpressionInput & EmissiveColor,const FExpressionInput & Anisotropy,const FExpressionInput & ClearCoatNormal,const FExpressionInput & CustomTangent,const FExpressionInput & ShadingModel)
```

AST · строки 615–630

```
623 Возвращает SubstrateGenerateMaterialTopologyTreeCommon( Compiler->GetSubstrateTranslatorData(), ThisExpressionGuid, Parent, OutputIndex, EmissiveColor, Anisotropy, ClearCoatNormal, CustomTangent, ShadingModel)
```

<a id="sym-1334278"></a>

## UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 632 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex,const FExpressionInput & EmissiveColor,const FExpressionInput & Anisotropy,const FExpressionInput & ClearCoatNormal,const FExpressionInput & CustomTangent,const FExpressionInput & ShadingModel)
```

AST · строки 632–773

```
641 Объявляет — int32 ThicknessIndex = SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex();
643 Объявляет — auto AddDefaultWorstCase = [&](ESubstrateBsdfFeature In) { FSubstrateOperator& SlabOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId()); SlabOperator.BSDFType = SUBSTRATE_BSDF_TYPE_SLAB; SlabOperator.BSDFFeatures = In | (Anisotropy.IsConnected() ? ESubstrateBsdfFeature::Anisotropy : ESubstrateBsdfFeature::None); SlabOperator.SubSurfaceType = uint8(EMaterialSubSurfaceType::MSS_None); SlabOperator.bBSDFWritesEmissive = EmissiveColor.IsConnected(); SlabOperator.ThicknessIndex = ThicknessIndex; return &SlabOperator; };
656 Объявляет — FMaterialShadingModelField ShadingModels = SubstrateTranslatorData.GetMaterialShadingModels();
658 Объявляет — bool bEyeIrisNormalPluggedIn = ClearCoatNormal.IsConnected();
659 Объявляет — bool bEyeIrisTangentPluggedIn = CustomTangent.IsConnected();
660 Объявляет — auto ApplyEyeIrisUsedFeatures = [&](FSubstrateOperator* Operator) { if (bEyeIrisNormalPluggedIn) Operator->BSDFFeatures |= ESubstrateBsdfFeature::EyeIrisNormalPluggedIn; if (bEyeIrisTangentPluggedIn) Operator->BSDFFeatures |= ESubstrateBsdfFeature::EyeIrisTangentPluggedIn; };
667 Объявляет — const bool bHasShadingModelFromExpression = ShadingModel.IsConnected();
668 Если ((ShadingModels.CountShadingModels() > 1) || bHasShadingModelFromExpression)
671   Если (ShadingModels.HasOnlyShadingModel(MSM_Unlit))
673     Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
674     Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
675     Записывает в Operator.ThicknessIndex значение ThicknessIndex
676     Возвращает &Operator
681   Объявляет — ESubstrateBsdfFeature BsdfFeatures = ESubstrateBsdfFeature::None;
682   Вызывает AppendLegacyShadingModelToBSDFFeature(ShadingModels, Anisotropy.IsConnected(), BsdfFeatures)
684   Объявляет — FSubstrateOperator* Operator = AddDefaultWorstCase(BsdfFeatures);
685   Если (ShadingModels.HasShadingModel(MSM_Eye) || bHasShadingModelFromExpression)
687     Вызывает ApplyEyeIrisUsedFeatures(Operator)
689   Возвращает Operator
693 Вызывает check(ShadingModels.CountShadingModels() == 1)
695 Если (ShadingModels.HasShadingModel(MSM_Unlit))
697   Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
698   Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
699   Записывает в Operator.ThicknessIndex значение ThicknessIndex
700   Записывает в Operator.bBSDFWritesEmissive значение true
701   Возвращает &Operator
703 Иначе
703   Если (ShadingModels.HasShadingModel(MSM_DefaultLit))
705     Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::None)
707   Иначе
707     Если (ShadingModels.HasShadingModel(MSM_ThinTranslucent))
709       Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::MFPPluggedIn)
711     Иначе
711       Если (ShadingModels.HasShadingModel(MSM_SubsurfaceProfile))
713         Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
715       Иначе
715         Если (ShadingModels.HasShadingModel(MSM_Subsurface))
717           Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
719         Иначе
719           Если (ShadingModels.HasShadingModel(MSM_TwoSidedFoliage))
721             Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
723           Иначе
723             Если (ShadingModels.HasShadingModel(MSM_PreintegratedSkin))
725               Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
727             Иначе
727               Если (ShadingModels.HasShadingModel(MSM_Cloth))
729                 Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::Fuzz)
731               Иначе
731                 Если (ShadingModels.HasShadingModel(MSM_ClearCoat))
733                   Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
734                   Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
735                   Записывает в Operator.ThicknessIndex значение ThicknessIndex
736                   Записывает в Operator.BSDFFeatures значение ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat | (Anisotropy.IsConnected() ? ESubstrateBsdfFeature::Anisotropy : ESubstrateBsdfFeature::None)
737                   Записывает в Operator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
738                   Возвращает &Operator
740                 Иначе
740                   Если (ShadingModels.HasShadingModel(MSM_Hair))
742                     Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
743                     Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_HAIR
744                     Записывает в Operator.BSDFFeatures значение ESubstrateBsdfFeature::Hair
745                     Записывает в Operator.ThicknessIndex значение ThicknessIndex
746                     Записывает в Operator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
747                     Возвращает &Operator
749                   Иначе
749                     Если (ShadingModels.HasShadingModel(MSM_Eye))
751                       Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
752                       Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_EYE
753                       Записывает в Operator.BSDFFeatures значение ESubstrateBsdfFeature::Eye
754                       Вызывает ApplyEyeIrisUsedFeatures(&Operator)
756                       Записывает в Operator.ThicknessIndex значение ThicknessIndex
757                       Записывает в Operator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
758                       Возвращает &Operator
760                     Иначе
760                       Если (ShadingModels.HasShadingModel(MSM_SingleLayerWater))
762                         Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
763                         Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
764                         Записывает в Operator.ThicknessIndex значение ThicknessIndex
765                         Записывает в Operator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
766                         Возвращает &Operator
769 Вызывает check(false)
770 Объявляет — static FSubstrateOperator DefaultOperatorOnError;
771 Возвращает &DefaultOperatorOnError
```

<a id="sym-1334279"></a>

## UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon::__anonc15784a50102

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 644 · function

```
UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon::__anonc15784a50102(ESubstrateBsdfFeature In)
```

Лямбда AST · строки 644–653

```
643 Захват лямбды — [&]
645 Объявляет — FSubstrateOperator& SlabOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
646 Записывает в SlabOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
647 Записывает в SlabOperator.BSDFFeatures значение In | (Anisotropy.IsConnected() ? ESubstrateBsdfFeature::Anisotropy : ESubstrateBsdfFeature::None)
648 Записывает в SlabOperator.SubSurfaceType значение uint8(EMaterialSubSurfaceType::MSS_None)
649 Записывает в SlabOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
650 Записывает в SlabOperator.ThicknessIndex значение ThicknessIndex
652 Возвращает &SlabOperator
```

<a id="sym-1334280"></a>

## UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon::__anonc15784a50202

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 661 · function

```
UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon::__anonc15784a50202(FSubstrateOperator* Operator)
```

Лямбда AST · строки 661–664

```
660 Захват лямбды — [&]
662 Если (bEyeIrisNormalPluggedIn)
662   Обновляет Operator->BSDFFeatures операцией |= с ESubstrateBsdfFeature::EyeIrisNormalPluggedIn
663 Если (bEyeIrisTangentPluggedIn)
663   Обновляет Operator->BSDFFeatures операцией |= с ESubstrateBsdfFeature::EyeIrisTangentPluggedIn
```

<a id="sym-1334281"></a>

## UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 775 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

Возвращает результат SubstrateGenerateMaterialTopologyTreeCommon с аргументами  SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex, EmissiveColor, Anisotropy, ClearCoatNormal, CustomTangent, ShadingModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–784

```
777 Возвращает SubstrateGenerateMaterialTopologyTreeCommon( SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex, EmissiveColor, Anisotropy, ClearCoatNormal, CustomTangent, ShadingModel)
```

<a id="sym-1334282"></a>

## UMaterialExpressionSubstrateShadingModels::HasSSS

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 786 · function

```
bool UMaterialExpressionSubstrateShadingModels::HasSSS() const
```

Результат определяет оператор != для левого операнда SubsurfaceProfile и правого операнда nullptr.

AST · строки 786–789

```
788 Возвращает SubsurfaceProfile != nullptr
```

<a id="sym-1334283"></a>

## UMaterialExpressionSubstrateShadingModels::HasAnisotropy

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 791 · function

```
bool UMaterialExpressionSubstrateShadingModels::HasAnisotropy() const
```

Возвращает результат Anisotropy.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает Anisotropy.IsConnected()
```

<a id="sym-1334284"></a>

## UMaterialExpressionSubstrateBSDF::UMaterialExpressionSubstrateBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 799 · function

```
UMaterialExpressionSubstrateBSDF::UMaterialExpressionSubstrateBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 799–802

```
800 Инициализирует — : Super(ObjectInitializer)
801 Пустое тело функции.
```

<a id="sym-1334285"></a>

## UMaterialExpressionSubstrateBSDF::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 805 · function

```
int32 UMaterialExpressionSubstrateBSDF::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 805–812

```
808 Объявляет — int32 SubstrateDataCodeChunk = Compile(Compiler, OutputIndex);
810 Объявляет — int32 PreviewCodeChunk = Compiler->SubstrateCompilePreview(SubstrateDataCodeChunk);
811 Возвращает PreviewCodeChunk
```

<a id="sym-1334286"></a>

## UMaterialExpressionSubstrateSlabBSDF::UMaterialExpressionSubstrateSlabBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 815 · function

```
UMaterialExpressionSubstrateSlabBSDF::UMaterialExpressionSubstrateSlabBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 815–832

```
816 Инициализирует — : Super(ObjectInitializer) , bUseSSSDiffusion(true) , SubSurfaceType(EMaterialSubSurfaceType::MSS_Diffusion)
820 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
825 Объявляет — static FConstructorStatics ConstructorStatics;
826 Ветка препроцессора — #if WITH_EDITORONLY_DATA
827   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
831 Операция — static_assert(MSS_MAX == SSS_TYPE_COUNT);
```

<a id="sym-1334287"></a>

## UMaterialExpressionSubstrateSlabBSDF::UMaterialExpressionSubstrateSlabBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 823 · function

```
UMaterialExpressionSubstrateSlabBSDF::UMaterialExpressionSubstrateSlabBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 823–823

```
823 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
823 Пустое тело функции.
```

<a id="sym-1334288"></a>

## UMaterialExpressionSubstrateSlabBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 835 · function

```
int32 UMaterialExpressionSubstrateSlabBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 835–958

```
837 Объявляет — FGuid PathUniqueId = Compiler->SubstrateTreeStackGetPathUniqueId();
838 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(PathUniqueId);
842 Объявляет — const bool bHasAnisotropy = SubstrateOperator.Has(ESubstrateBsdfFeature::Anisotropy);
844 Объявляет — int32 SSSProfileCodeChunk = INDEX_NONE;
845 Если (SubstrateOperator.Has(ESubstrateBsdfFeature::SSS) && SubsurfaceProfile)
847   Записывает в SSSProfileCodeChunk значение CreateSubsurfaceProfileParameter(Compiler, SubsurfaceProfile)
849 Иначе
851   Записывает в SSSProfileCodeChunk значение CreateDefaultSubsurfaceProfileParameter(Compiler)
854 Объявляет — int32 SpecularProfileCodeChunk = INDEX_NONE;
855 Если (SubstrateOperator.Has(ESubstrateBsdfFeature::SpecularProfile))
857   Объявляет — const FName SpecularProfileParameterName = SpecularProfile::CreateSpecularProfileParameterName(SpecularProfile);
858   Записывает в SpecularProfileCodeChunk значение Compiler->ForceCast(Compiler->ScalarParameter(SpecularProfileParameterName, 1.0f), MCT_Float1)
861 Объявляет — const float DefaultSpecular = 0.5f;
862 Объявляет — const float DefaultF0 = DielectricSpecularToF0(DefaultSpecular);
864 Объявляет — int32 NormalCodeChunk = CompileWithDefaultNormalWS(Compiler, Normal);
865 Объявляет — int32 TangentCodeChunk = bHasAnisotropy ? CompileWithDefaultTangentWS(Compiler, Tangent) : INDEX_NONE;
866 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk, TangentCodeChunk);
868 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
870 Объявляет — int32 ThicknesCodeChunk = INDEX_NONE;
871 Если (SubstrateOperator.ThicknessIndex != INDEX_NONE)
873   Записывает в ThicknesCodeChunk значение Compiler->SubstrateThicknessStackGetThicknessCode(SubstrateOperator.ThicknessIndex)
875 Иначе
878   Записывает в ThicknesCodeChunk значение Compiler->Constant(SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM)
880 Вызывает check(ThicknesCodeChunk != INDEX_NONE)
882 Объявляет — int32 DiffuseAlbedoCodeChunk = CompileWithDefaultFloat3(Compiler, DiffuseAlbedo, 0.18f, 0.18f, 0.18f);
883 Объявляет — int32 F0CodeChunk = CompileWithDefaultFloat3(Compiler, F0, DefaultF0, DefaultF0, DefaultF0);
884 Объявляет — int32 RoughnessCodeChunk = CompileWithDefaultFloat1(Compiler, Roughness, 0.5f);
885 Объявляет — int32 AnisotropyCodeChunk = CompileWithDefaultFloat1(Compiler, Anisotropy, 0.0f);
886 Объявляет — int32 F90CodeChunk = CompileWithDefaultFloat3(Compiler, F90, 1.0f, 1.0f, 1.0f);
887 Объявляет — int32 SSSMFPCodeChunk = CompileWithDefaultFloat3(Compiler, SSSMFP, 0.0f, 0.0f, 0.0f);
888 Объявляет — int32 SSSMFPScaleCodeChunk = CompileWithDefaultFloat1(Compiler, SSSMFPScale, 1.0f);
889 Объявляет — int32 SSSPhaseAnisotropyCodeChunk = CompileWithDefaultFloat1(Compiler, SSSPhaseAnisotropy, 0.0f);
890 Объявляет — int32 SecondRoughnessCodeChunk = CompileWithDefaultFloat1(Compiler, SecondRoughness, 0.0f);
891 Объявляет — int32 SecondRoughnessWeightCodeChunk = CompileWithDefaultFloat1(Compiler, SecondRoughnessWeight, 0.0f);
892 Объявляет — int32 FuzzAmountCodeChunk = CompileWithDefaultFloat1(Compiler, FuzzAmount, 0.0f);
893 Объявляет — int32 FuzzColorCodeChunk = CompileWithDefaultFloat3(Compiler, FuzzColor, 0.0f, 0.0f, 0.0f);
894 Объявляет — int32 FuzzRoughnessCodeChunk = HasFuzzRoughness() ? CompileWithDefaultFloat1(Compiler, FuzzRoughness, 0.5f) : RoughnessCodeChunk;
895 Объявляет — int32 GlintValueCodeChunk = CompileWithDefaultFloat1(Compiler, GlintValue, 1.0f);
896 Объявляет — int32 GlintUVCodeChunk = CompileWithDefaultFloat2(Compiler, GlintUV, 0.0f, 0.0f);
899 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::MFPPluggedIn) || SubSurfaceType == EMaterialSubSurfaceType::MSS_None)
901   Записывает в SSSMFPCodeChunk значение Compiler->Constant3(0.0f, 0.0f, 0.0f)
903 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::EdgeColor))
905   Записывает в F90CodeChunk значение Compiler->Constant3(1.0f, 1.0f, 1.0f)
907 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::Fuzz))
909   Записывает в FuzzAmountCodeChunk значение Compiler->Constant(0.0f)
911 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat))
913   Записывает в SecondRoughnessWeightCodeChunk значение Compiler->Constant(0.0f)
915 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::Anisotropy))
917   Записывает в AnisotropyCodeChunk значение Compiler->Constant(0.0f)
919 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::Glint))
921   Записывает в GlintValueCodeChunk значение Compiler->Constant(1.0f)
923 Если (!SubstrateOperator.Has(ESubstrateBsdfFeature::SpecularProfile))
925   Записывает в SpecularProfileCodeChunk значение INDEX_NONE
928 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateSlabBSDF( DiffuseAlbedoCodeChunk, F0CodeChunk, F90CodeChunk, RoughnessCodeChunk, AnisotropyCodeChunk, SSSProfileCodeChunk != INDEX_NONE ? SSSProfileCodeChunk : Compiler->Constant(0.0f), SSSMFPCodeChunk, SSSMFPScaleCodeChunk, SSSPhaseAnisotropyCodeChunk, Compiler->Constant(SubSurfaceType), CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f), SecondRoughnessCodeChunk, SecondRoughnessWeightCodeChunk, Compiler->Constant(0.0f), // SecondRoughnessAsSimpleClearCoat NormalCodeChunk, FuzzAmountCodeChunk, FuzzColorCodeChunk, FuzzRoughnessCodeChunk, ThicknesCodeChunk, GlintValueCodeChunk, GlintUVCodeChunk, SpecularProfileCodeChunk != INDEX_NONE ? SpecularProfileCodeChunk : Compiler->Constant(0.0f), SubstrateOperator.bIsBottom > 0 ? true : false, // bIsAtTheBottomOfTopology NormalCodeChunk, TangentCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
957 Возвращает OutputCodeChunk
```

<a id="sym-1334289"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetHighestComplexity

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 960 · function

```
FSubstrateMaterialComplexity UMaterialExpressionSubstrateSlabBSDF::GetHighestComplexity() const
```

AST · строки 960–995

```
965 Объявляет — ESubstrateBsdfFeature FeatureMask = ESubstrateBsdfFeature::None;
966 Если (HasGlint())
966   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::Glint
967 Если (HasAnisotropy())
967   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::Anisotropy
968 Если (HasSpecularProfile())
968   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::SpecularProfile
969 Если (HasEdgeColor())
969   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::EdgeColor
970 Если (HasFuzz())
970   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::Fuzz
971 Если (HasSecondRoughness())
971   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat
972 Если (HasMFPPluggedIn())
972   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::MFPPluggedIn
973 Если (HasSSS())
973   Обновляет FeatureMask операцией |= с ESubstrateBsdfFeature::SSS
975 Объявляет — FSubstrateMaterialComplexity Out;
976 Вызывает Out.Reset()
977 Если (EnumHasAnyFlags(FeatureMask,ESubstrateBsdfFeature::ComplexSpecialMask))
979   Записывает в Out.bIsComplexSpecial значение true
981 Иначе
981   Если (EnumHasAnyFlags(FeatureMask,ESubstrateBsdfFeature::ComplexMask))
985   Иначе
985     Если (EnumHasAnyFlags(FeatureMask,ESubstrateBsdfFeature::SingleMask))
987       Записывает в Out.bIsSingle значение true
989     Иначе
991       Записывает в Out.bIsSimple значение true
994 Возвращает Out
```

<a id="sym-1334290"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 997 · function

```
void UMaterialExpressionSubstrateSlabBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 997–1001

```
1000 Вызывает OutCaptions.Add(TEXT("Substrate Slab BSDF - ") + FSubstrateMaterialComplexity::ToString(GetHighestComplexity().SubstrateMaterialType()))
```

<a id="sym-1334291"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1003 · function

```
void UMaterialExpressionSubstrateSlabBSDF::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 1003–1012

```
1005 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT0", "Substrate Slab BSDF")).ToString())
1006 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT1", "Complexity = ")).ToString() + FSubstrateMaterialComplexity::ToString(GetHighestComplexity().SubstrateMaterialType()))
1007 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT2", "The complexity represents the cost of the shading path (Lighting, Lumen, SSS) the material will follow:")).ToString())
1008 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT3", " - Simple means the Slab only relies on Diffuse, F0 and Roughness. It will follow a fast shading path.")).ToString())
1009 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT4", " - Single means the Slab uses more features such as F90, Fuzz, Second Roughness, MFP or SSS. It will follow a more expenssive shading path.")).ToString())
1010 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT5", " - Complex means a Slab uses anisotropic lighting, with any of the previous features.")).ToString())
1011 Вызывает OutToolTip.Add(FText(LOCTEXT("SlabNodeTT6", " - Complex Special means the Slab is using more advanced features such as glints or specular LUT. This is the most expenssive shading path.")).ToString())
```

<a id="sym-1334292"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1014 · function

```
EMaterialValueType UMaterialExpressionSubstrateSlabBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1014–1017

```
1016 Возвращает MCT_Substrate
```

<a id="sym-1334293"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1019 · function

```
EMaterialValueType UMaterialExpressionSubstrateSlabBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 1019–1096

```
1021 Если (InputIndex == 0)
1023   Возвращает MCT_Float3
1025 Иначе
1025   Если (InputIndex == 1)
1027     Возвращает MCT_Float3
1029   Иначе
1029     Если (InputIndex == 2)
1031       Возвращает MCT_Float3
1033     Иначе
1033       Если (InputIndex == 3)
1035         Возвращает MCT_Float1
1037       Иначе
1037         Если (InputIndex == 4)
1039           Возвращает MCT_Float1
1041         Иначе
1041           Если (InputIndex == 5)
1043             Возвращает MCT_Float3
1045           Иначе
1045             Если (InputIndex == 6)
1047               Возвращает MCT_Float3
1049             Иначе
1049               Если (InputIndex == 7)
1051                 Возвращает MCT_Float3
1053               Иначе
1053                 Если (InputIndex == 8)
1055                   Возвращает MCT_Float1
1057                 Иначе
1057                   Если (InputIndex == 9)
1059                     Возвращает MCT_Float1
1061                   Иначе
1061                     Если (InputIndex == 10)
1063                       Возвращает MCT_Float3
1065                     Иначе
1065                       Если (InputIndex == 11)
1067                         Возвращает MCT_Float1
1069                       Иначе
1069                         Если (InputIndex == 12)
1071                           Возвращает MCT_Float1
1073                         Иначе
1073                           Если (InputIndex == 13)
1075                             Возвращает MCT_Float1
1077                           Иначе
1077                             Если (InputIndex == 14)
1079                               Возвращает MCT_Float1
1081                             Иначе
1081                               Если (InputIndex == 15)
1083                                 Возвращает MCT_Float3
1085                               Иначе
1085                                 Если (InputIndex == 16)
1087                                   Возвращает MCT_Float
1089                                 Иначе
1089                                   Если (InputIndex == 17)
1091                                     Возвращает MCT_Float2
1094 Вызывает check(false)
1095 Возвращает MCT_Float1
```

<a id="sym-1334294"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1098 · function

```
FName UMaterialExpressionSubstrateSlabBSDF::GetInputName(int32 InputIndex) const
```

AST · строки 1098–1174

```
1100 Если (InputIndex == 0)
1102   Возвращает TEXT("Diffuse Albedo")
1104 Иначе
1104   Если (InputIndex == 1)
1106     Возвращает TEXT("F0")
1108   Иначе
1108     Если (InputIndex == 2)
1110       Возвращает TEXT("F90")
1112     Иначе
1112       Если (InputIndex == 3)
1114         Возвращает TEXT("Roughness")
1116       Иначе
1116         Если (InputIndex == 4)
1118           Возвращает TEXT("Anisotropy")
1120         Иначе
1120           Если (InputIndex == 5)
1122             Возвращает TEXT("Normal")
1124           Иначе
1124             Если (InputIndex == 6)
1126               Возвращает TEXT("Tangent")
1128             Иначе
1128               Если (InputIndex == 7)
1130                 Возвращает TEXT("SSS MFP")
1132               Иначе
1132                 Если (InputIndex == 8)
1134                   Возвращает TEXT("SSS MFP Scale")
1136                 Иначе
1136                   Если (InputIndex == 9)
1138                     Возвращает TEXT("SSS Phase Anisotropy")
1140                   Иначе
1140                     Если (InputIndex == 10)
1142                       Возвращает TEXT("Emissive Color")
1144                     Иначе
1144                       Если (InputIndex == 11)
1146                         Возвращает TEXT("Second Roughness")
1148                       Иначе
1148                         Если (InputIndex == 12)
1150                           Возвращает TEXT("Second Roughness Weight")
1152                         Иначе
1152                           Если (InputIndex == 13)
1154                             Возвращает TEXT("Fuzz Roughness")
1156                           Иначе
1156                             Если (InputIndex == 14)
1158                               Возвращает TEXT("Fuzz Amount")
1160                             Иначе
1160                               Если (InputIndex == 15)
1162                                 Возвращает TEXT("Fuzz Color")
1164                               Иначе
1164                                 Если (InputIndex == 16)
1166                                   Возвращает Substrate::IsGlintEnabled(GMaxRHIShaderPlatform) ? TEXT("Glint Density") : TEXT("Glint Density (Disabled)")
1168                                 Иначе
1168                                   Если (InputIndex == 17)
1170                                     Возвращает Substrate::IsGlintEnabled(GMaxRHIShaderPlatform) ? TEXT("Glint UVs") : TEXT("Glint UVs (Disabled)")
1173 Возвращает TEXT("Unknown")
```

<a id="sym-1334295"></a>

## UMaterialExpressionSubstrateSlabBSDF::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1176 · function

```
void UMaterialExpressionSubstrateSlabBSDF::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 1176–1185

```
1178 Если (OutputIndex == 0)
1180   Вызывает OutToolTip.Add(TEXT("TT Ouput"))
1181   Завершает вызов без значения
1184 Вызывает Super::GetConnectorToolTip(InputIndex, INDEX_NONE, OutToolTip)
```

<a id="sym-1334296"></a>

## UMaterialExpressionSubstrateSlabBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1187 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1187–1190

```
1189 Возвращает true
```

<a id="sym-1334297"></a>

## UMaterialExpressionSubstrateSlabBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1192 · function

```
void UMaterialExpressionSubstrateSlabBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1192–1228

```
1195 Если (DiffuseAlbedo.IsConnected())
1195   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_DiffuseColor)
1196 Если (F0.IsConnected())
1196   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_SpecularColor)
1197 Если (Roughness.IsConnected())
1197   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
1198 Если (Anisotropy.IsConnected())
1198   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Anisotropy)
1199 Если (EmissiveColor.IsConnected())
1199   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
1200 Если (Normal.IsConnected())
1200   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Normal)
1201 Если (Tangent.IsConnected())
1201   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Tangent)
1202 Если (SSSMFP.IsConnected())
1202   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_SubsurfaceColor)
1204 Если (HasSSS())
1207   Если (SubsurfaceProfile)
1209     Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_SubsurfaceProfile)
1210     Вызывает SubstrateMaterialInfo.AddSubsurfaceProfile(SubsurfaceProfile)
1212   Иначе
1214     Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_SubsurfaceMFP)
1217 Иначе
1219   Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_DefaultLit)
1222 Если (HasSpecularProfile())
1224   Вызывает SubstrateMaterialInfo.AddSpecularProfile(SpecularProfile)
1227 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334298"></a>

## UMaterialExpressionSubstrateSlabBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1230 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateSlabBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1230–1250

```
1233 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
1234 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
1236 Если (HasEdgeColor())
1236   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::EdgeColor
1237 Если (HasFuzz())
1237   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::Fuzz
1238 Если (HasSecondRoughness())
1238   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat
1239 Если (HasSSS())
1239   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::SSS
1240 Если (HasMFPPluggedIn())
1240   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::MFPPluggedIn
1241 Если (HasAnisotropy())
1241   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::Anisotropy
1242 Если (HasGlint())
1242   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::Glint
1243 Если (HasSpecularProfile())
1243   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::SpecularProfile
1244 Если (HasSSSProfile())
1244   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat
1246 Записывает в SubstrateOperator.SubSurfaceType значение SubSurfaceType
1247 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
1248 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
1249 Возвращает &SubstrateOperator
```

<a id="sym-1334299"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasSSS

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1252 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasSSS() const
```

AST · строки 1252–1255

```
1254 Возвращает SubsurfaceProfile != nullptr || SSSMFP.IsConnected()
```

<a id="sym-1334300"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasSSSProfile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1257 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasSSSProfile() const
```

Результат определяет оператор != для левого операнда SubsurfaceProfile и правого операнда nullptr.

AST · строки 1257–1260

```
1259 Возвращает SubsurfaceProfile != nullptr
```

<a id="sym-1334301"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasMFPPluggedIn

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1262 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasMFPPluggedIn() const
```

Возвращает результат SSSMFP.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1265

```
1264 Возвращает SSSMFP.IsConnected()
```

<a id="sym-1334302"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasEdgeColor

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1267 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasEdgeColor() const
```

Возвращает результат F90.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1267–1270

```
1269 Возвращает F90.IsConnected()
```

<a id="sym-1334303"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasFuzz

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1272 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasFuzz() const
```

Возвращает результат FuzzAmount.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1272–1275

```
1274 Возвращает FuzzAmount.IsConnected()
```

<a id="sym-1334304"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasFuzzRoughness

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1277 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasFuzzRoughness() const
```

Возвращает результат FuzzRoughness.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1280

```
1279 Возвращает FuzzRoughness.IsConnected()
```

<a id="sym-1334305"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasSecondRoughness

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1282 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasSecondRoughness() const
```

Возвращает результат SecondRoughnessWeight.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1282–1285

```
1284 Возвращает SecondRoughnessWeight.IsConnected()
```

<a id="sym-1334306"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasAnisotropy

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1287 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasAnisotropy() const
```

Возвращает результат Anisotropy.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1287–1290

```
1289 Возвращает Anisotropy.IsConnected()
```

<a id="sym-1334307"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasGlint

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1292 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasGlint() const
```

Возвращает результат GlintValue.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1297

```
1296 Возвращает GlintValue.IsConnected()
```

<a id="sym-1334308"></a>

## UMaterialExpressionSubstrateSlabBSDF::HasSpecularProfile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1299 · function

```
bool UMaterialExpressionSubstrateSlabBSDF::HasSpecularProfile() const
```

Результат определяет оператор != для левого операнда SpecularProfile и правого операнда nullptr.

AST · строки 1299–1302

```
1301 Возвращает SpecularProfile != nullptr
```

<a id="sym-1334309"></a>

## UMaterialExpressionSubstrateSlabBSDF::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1304 · function

```
void UMaterialExpressionSubstrateSlabBSDF::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1304–1312

```
1306 Если (GraphNode && PropertyChangedEvent.Property != nullptr)
1308   Вызывает GraphNode->ReconstructNode()
1309   Вызывает GraphNode->Modify()
1311 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334310"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::UMaterialExpressionSubstrateSimpleClearCoatBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1318 · function

```
UMaterialExpressionSubstrateSimpleClearCoatBSDF::UMaterialExpressionSubstrateSimpleClearCoatBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1318–1330

```
1319 Инициализирует — : Super(ObjectInitializer)
1321 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
1326 Объявляет — static FConstructorStatics ConstructorStatics;
1327 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1328   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334311"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::UMaterialExpressionSubstrateSimpleClearCoatBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1324 · function

```
UMaterialExpressionSubstrateSimpleClearCoatBSDF::UMaterialExpressionSubstrateSimpleClearCoatBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 1324–1324

```
1324 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
1324 Пустое тело функции.
```

<a id="sym-1334312"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1333 · function

```
int32 UMaterialExpressionSubstrateSimpleClearCoatBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 1333–1387

```
1335 Объявляет — const float DefaultSpecular = 0.5f;
1336 Объявляет — const float DefaultF0 = DielectricSpecularToF0(DefaultSpecular);
1338 Объявляет — int32 NormalCodeChunk = CompileWithDefaultNormalWS(Compiler, Normal);
1339 Объявляет — const int32 NullTangentCodeChunk = INDEX_NONE;
1340 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk, NullTangentCodeChunk);
1342 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
1343 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
1345 Объявляет — int32 ThicknessCodeChunk = Compiler->SubstrateThicknessStackGetThicknessCode(SubstrateOperator.ThicknessIndex);
1346 Вызывает check(ThicknessCodeChunk != INDEX_NONE)
1348 Объявляет — int32 RoughnessCodeChunk = CompileWithDefaultFloat1(Compiler, Roughness, 0.5f);
1350 Объявляет — int32 BottomNormalCodeChunk = NormalCodeChunk;
1351 Объявляет — const bool bHasCoatBottomNormal = BottomNormal.IsConnected();
1352 Если (bHasCoatBottomNormal)
1354   Записывает в BottomNormalCodeChunk значение Compiler->ForceCast(CompileWithDefaultNormalWS(Compiler, BottomNormal), MCT_Float3, MFCF_ExactMatch | MFCF_ReplicateValue)
1357 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateSlabBSDF( CompileWithDefaultFloat3(Compiler, DiffuseAlbedo, 0.18f, 0.18f, 0.18f), // DiffuseAlbedo CompileWithDefaultFloat3(Compiler, F0, DefaultF0, DefaultF0, DefaultF0), // F0 Compiler->Constant3(1.0f, 1.0f, 1.0f), // F90 RoughnessCodeChunk, // Roughness Compiler->Constant(0.0f), // Anisotropy Compiler->Constant(0.0f), // SSSProfile Compiler->Constant3(0.0f, 0.0f, 0.0f), // SSSMFP Compiler->Constant(0.0f), // SSSMFPScale Compiler->Constant(0.0f), // SSSPhaseAnisotropy Compiler->Constant(EMaterialSubSurfaceType::MSS_None), // SSSType CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, ClearCoatRoughness, 0.1f), CompileWithDefaultFloat1(Compiler, ClearCoatCoverage, 1.0f), Compiler->Constant(1.0f), // SecondRoughnessAsSimpleClearCoat == true for UMaterialExpressionSubstrateSimpleClearCoatBSDF BottomNormalCodeChunk, // ClearCoatBottomNormal Compiler->Constant(0.0f), // FuzzAmount Compiler->Constant3(0.0f, 0.0f, 0.0f), // FuzzColor RoughnessCodeChunk, // FuzzRoughness ThicknessCodeChunk, // Thickness Compiler->Constant(1.0f), // GlintValue Compiler->Constant2(0.0f, 0.0f), // GlintUV Compiler->Constant(0.0f), // SpecularProfile true, // bIsAtTheBottomOfTopology NormalCodeChunk, NullTangentCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
1386 Возвращает OutputCodeChunk
```

<a id="sym-1334313"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1389 · function

```
void UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1389–1392

```
1391 Вызывает OutCaptions.Add(TEXT("Substrate Simple Clear Coat"))
```

<a id="sym-1334314"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1394 · function

```
void UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 1394–1400

```
1396 Вызывает OutToolTip.Add(FText(LOCTEXT("SCCNodeTT0", "Substrate Simple Clear Coat BSDF")).ToString())
1397 Вызывает OutToolTip.Add(FText(LOCTEXT("SCCNodeTT1", "It corresponds to the legacy \"Clear Coat\" shading model (also available using the \"Substrate Shading Models\" node).")).ToString())
1398 Вызывает OutToolTip.Add(FText(LOCTEXT("SCCNodeTT2", "It has the complexity \"Single\".")).ToString())
1399 Вызывает OutToolTip.Add(FText(LOCTEXT("SCCNodeTT3", "Clear coat top layer controls are limited to coverage and roughness. It always has a fixed grey scale transmittance and F0=0.04.")).ToString())
```

<a id="sym-1334315"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1402 · function

```
EMaterialValueType UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1402–1405

```
1404 Возвращает MCT_Substrate
```

<a id="sym-1334316"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1407 · function

```
EMaterialValueType UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 1407–1444

```
1409 Если (InputIndex == 0)
1411   Возвращает MCT_Float3
1413 Иначе
1413   Если (InputIndex == 1)
1415     Возвращает MCT_Float3
1417   Иначе
1417     Если (InputIndex == 2)
1419       Возвращает MCT_Float1
1421     Иначе
1421       Если (InputIndex == 3)
1423         Возвращает MCT_Float1
1425       Иначе
1425         Если (InputIndex == 4)
1427           Возвращает MCT_Float1
1429         Иначе
1429           Если (InputIndex == 5)
1431             Возвращает MCT_Float3
1433           Иначе
1433             Если (InputIndex == 6)
1435               Возвращает MCT_Float3
1437             Иначе
1437               Если (InputIndex == 7)
1439                 Возвращает MCT_Float3
1442 Вызывает check(false)
1443 Возвращает MCT_Float1
```

<a id="sym-1334317"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1446 · function

```
FName UMaterialExpressionSubstrateSimpleClearCoatBSDF::GetInputName(int32 InputIndex) const
```

AST · строки 1446–1482

```
1448 Если (InputIndex == 0)
1450   Возвращает TEXT("Diffuse Albedo")
1452 Иначе
1452   Если (InputIndex == 1)
1454     Возвращает TEXT("F0")
1456   Иначе
1456     Если (InputIndex == 2)
1458       Возвращает TEXT("Roughness")
1460     Иначе
1460       Если (InputIndex == 3)
1462         Возвращает TEXT("Clear Coat Coverage")
1464       Иначе
1464         Если (InputIndex == 4)
1466           Возвращает TEXT("Clear Coat Roughness")
1468         Иначе
1468           Если (InputIndex == 5)
1470             Возвращает TEXT("Normal")
1472           Иначе
1472             Если (InputIndex == 6)
1474               Возвращает TEXT("Emissive Color")
1476             Иначе
1476               Если (InputIndex == 7)
1478                 Возвращает TEXT("Bottom Normal")
1481 Возвращает TEXT("Unknown")
```

<a id="sym-1334318"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1484 · function

```
bool UMaterialExpressionSubstrateSimpleClearCoatBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1484–1487

```
1486 Возвращает true
```

<a id="sym-1334319"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1489 · function

```
void UMaterialExpressionSubstrateSimpleClearCoatBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1489–1501

```
1492 Если (DiffuseAlbedo.IsConnected())
1492   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_BaseColor)
1493 Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Metallic)
1494 Если (F0.IsConnected())
1494   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Specular)
1495 Если (Roughness.IsConnected())
1495   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
1496 Если (Normal.IsConnected())
1496   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Normal)
1497 Если (EmissiveColor.IsConnected())
1497   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
1499 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_ClearCoat)
1500 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334320"></a>

## UMaterialExpressionSubstrateSimpleClearCoatBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1503 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateSimpleClearCoatBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1503–1512

```
1506 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
1507 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
1508 Записывает в SubstrateOperator.BSDFFeatures значение ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat
1509 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
1510 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
1511 Возвращает &SubstrateOperator
```

<a id="sym-1334321"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::UMaterialExpressionSubstrateVolumetricFogCloudBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1517 · function

```
UMaterialExpressionSubstrateVolumetricFogCloudBSDF::UMaterialExpressionSubstrateVolumetricFogCloudBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1517–1529

```
1518 Инициализирует — : Super(ObjectInitializer)
1520 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
1525 Объявляет — static FConstructorStatics ConstructorStatics;
1526 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1527   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334322"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::UMaterialExpressionSubstrateVolumetricFogCloudBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1523 · function

```
UMaterialExpressionSubstrateVolumetricFogCloudBSDF::UMaterialExpressionSubstrateVolumetricFogCloudBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 1523–1523

```
1523 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
1523 Пустое тело функции.
```

<a id="sym-1334323"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::CompileCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1533 · function

```
int32 UMaterialExpressionSubstrateVolumetricFogCloudBSDF::CompileCommon(class FMaterialCompiler * Compiler,FExpressionInput & Albedo,FExpressionInput & Extinction,FExpressionInput & EmissiveColor,FExpressionInput & AmbientOcclusion,bool bEmissiveOnly,const UMaterialEditorOnlyData * EditorOnlyData)
```

AST · строки 1533–1546

```
1538 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateVolumetricFogCloudBSDF( CompileWithDefaultFloat3(Compiler, Albedo, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->BaseColor : nullptr), CompileWithDefaultFloat3(Compiler, Extinction, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->SubsurfaceColor : nullptr), CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->EmissiveColor : nullptr), CompileWithDefaultFloat1(Compiler, AmbientOcclusion, 1.0f, EditorOnlyData ? &EditorOnlyData->AmbientOcclusion : nullptr), bEmissiveOnly);
1545 Возвращает OutputCodeChunk
```

<a id="sym-1334324"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1548 · function

```
int32 UMaterialExpressionSubstrateVolumetricFogCloudBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат CompileCommon с аргументами Compiler, Albedo, Extinction, EmissiveColor, AmbientOcclusion, bEmissiveOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1548–1553

```
1550 Возвращает CompileCommon(Compiler, Albedo, Extinction, EmissiveColor, AmbientOcclusion, bEmissiveOnly)
```

<a id="sym-1334325"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1555 · function

```
void UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1555–1563

```
1557 Объявляет — FString Caption = "Substrate Volumetric-Fog-Cloud BSDF";
1558 Если (bEmissiveOnly)
1560   Обновляет Caption операцией += с TEXT("(Emissive Only)")
1562 Вызывает OutCaptions.Add(Caption)
```

<a id="sym-1334326"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1565 · function

```
EMaterialValueType UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1565–1568

```
1567 Возвращает MCT_Substrate
```

<a id="sym-1334327"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1570 · function

```
EMaterialValueType UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 1570–1586

```
1572 Выбор ветви — switch (InputIndex)
1574   Ветка 0
1575     Возвращает MCT_Float3
1576   Ветка 1
1577     Возвращает MCT_Float3
1578   Ветка 2
1579     Возвращает MCT_Float3
1580   Ветка 3
1581     Возвращает MCT_Float1
1584 Вызывает check(false)
1585 Возвращает MCT_Float1
```

<a id="sym-1334328"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1588 · function

```
bool UMaterialExpressionSubstrateVolumetricFogCloudBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1588–1591

```
1590 Возвращает true
```

<a id="sym-1334329"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1593 · function

```
void UMaterialExpressionSubstrateVolumetricFogCloudBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1593–1597

```
1595 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_VolumetricFogCloud)
1596 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334330"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1599 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTreeCommon(class FMaterialCompiler * Compiler,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex,const FExpressionInput & EmissiveColor,const FExpressionInput & AmbientOcclusion)
```

AST · строки 1599–1608

```
1604 Возвращает SubstrateGenerateMaterialTopologyTreeCommon( Compiler->GetSubstrateTranslatorData(), ThisExpressionGuid, Parent, OutputIndex, EmissiveColor, AmbientOcclusion)
```

<a id="sym-1334331"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1610 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTreeCommon(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex,const FExpressionInput & EmissiveColor,const FExpressionInput & AmbientOcclusion)
```

AST · строки 1610–1621

```
1615 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
1616 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_VOLUMETRICFOGCLOUD
1617 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
1618 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
1619 Записывает в SubstrateOperator.bBSDFWritesAmbientOcclusion значение AmbientOcclusion.IsConnected()
1620 Возвращает &SubstrateOperator
```

<a id="sym-1334332"></a>

## UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1623 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

Возвращает результат SubstrateGenerateMaterialTopologyTreeCommon с аргументами  SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex, EmissiveColor, AmbientOcclusion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1623–1629

```
1625 Возвращает SubstrateGenerateMaterialTopologyTreeCommon( SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex, EmissiveColor, AmbientOcclusion)
```

<a id="sym-1334333"></a>

## UMaterialExpressionSubstrateLightFunction::UMaterialExpressionSubstrateLightFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1635 · function

```
UMaterialExpressionSubstrateLightFunction::UMaterialExpressionSubstrateLightFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1635–1647

```
1636 Инициализирует — : Super(ObjectInitializer)
1638 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras")) { } }
1643 Объявляет — static FConstructorStatics ConstructorStatics;
1644 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1645   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334334"></a>

## UMaterialExpressionSubstrateLightFunction::UMaterialExpressionSubstrateLightFunction::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1641 · function

```
UMaterialExpressionSubstrateLightFunction::UMaterialExpressionSubstrateLightFunction::FConstructorStatics::FConstructorStatics()
```

AST · строки 1641–1641

```
1641 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras"))
1641 Пустое тело функции.
```

<a id="sym-1334335"></a>

## UMaterialExpressionSubstrateLightFunction::CompileCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1650 · function

```
int32 UMaterialExpressionSubstrateLightFunction::CompileCommon(class FMaterialCompiler * Compiler,FExpressionInput & Color,const UMaterialEditorOnlyData * EditorOnlyData)
```

AST · строки 1650–1661

```
1654 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
1655 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateUnlitBSDF( CompileWithDefaultFloat3(Compiler, Color, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->EmissiveColor : nullptr), Compiler->Constant3(1.0f, 1.0f, 1.0f), // Opacity / Transmittance is ignored by light functions. Compiler->Constant3(0.0f, 0.0f, 1.0f), // place holder normal &SubstrateOperator);
1660 Возвращает OutputCodeChunk
```

<a id="sym-1334336"></a>

## UMaterialExpressionSubstrateLightFunction::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1663 · function

```
int32 UMaterialExpressionSubstrateLightFunction::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат CompileCommon с аргументами Compiler, Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1663–1666

```
1665 Возвращает CompileCommon(Compiler, Color)
```

<a id="sym-1334337"></a>

## UMaterialExpressionSubstrateLightFunction::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1668 · function

```
void UMaterialExpressionSubstrateLightFunction::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1668–1671

```
1670 Вызывает OutCaptions.Add(TEXT("Substrate Light Function"))
```

<a id="sym-1334338"></a>

## UMaterialExpressionSubstrateLightFunction::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1673 · function

```
EMaterialValueType UMaterialExpressionSubstrateLightFunction::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1673–1676

```
1675 Возвращает MCT_Substrate
```

<a id="sym-1334339"></a>

## UMaterialExpressionSubstrateLightFunction::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1678 · function

```
EMaterialValueType UMaterialExpressionSubstrateLightFunction::GetInputValueType(int32 InputIndex)
```

AST · строки 1678–1688

```
1680 Выбор ветви — switch (InputIndex)
1682   Ветка 0
1683     Возвращает MCT_Float3
1686 Вызывает check(false)
1687 Возвращает MCT_Float1
```

<a id="sym-1334340"></a>

## UMaterialExpressionSubstrateLightFunction::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1690 · function

```
bool UMaterialExpressionSubstrateLightFunction::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1690–1693

```
1692 Возвращает true
```

<a id="sym-1334341"></a>

## UMaterialExpressionSubstrateLightFunction::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1695 · function

```
void UMaterialExpressionSubstrateLightFunction::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1695–1699

```
1697 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_LightFunction)
1698 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334342"></a>

## UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1701 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTreeCommon(class FMaterialCompiler * Compiler,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1701–1705

```
1704 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(Compiler->GetSubstrateTranslatorData(), ThisExpressionGuid, Parent, OutputIndex)
```

<a id="sym-1334343"></a>

## UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1707 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTreeCommon(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1707–1715

```
1710 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
1711 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
1712 Записывает в SubstrateOperator.SubUsage значение SUBSTRATE_OPERATOR_SUBUSAGE_LIGHTFUNCTION
1713 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
1714 Возвращает &SubstrateOperator
```

<a id="sym-1334344"></a>

## UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1717 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

Возвращает результат SubstrateGenerateMaterialTopologyTreeCommon с аргументами SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1717–1720

```
1719 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex)
```

<a id="sym-1334345"></a>

## UMaterialExpressionSubstratePostProcess::UMaterialExpressionSubstratePostProcess

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1726 · function

```
UMaterialExpressionSubstratePostProcess::UMaterialExpressionSubstratePostProcess(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1726–1738

```
1727 Инициализирует — : Super(ObjectInitializer)
1729 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras")) { } }
1734 Объявляет — static FConstructorStatics ConstructorStatics;
1735 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1736   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334346"></a>

## UMaterialExpressionSubstratePostProcess::UMaterialExpressionSubstratePostProcess::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1732 · function

```
UMaterialExpressionSubstratePostProcess::UMaterialExpressionSubstratePostProcess::FConstructorStatics::FConstructorStatics()
```

AST · строки 1732–1732

```
1732 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras"))
1732 Пустое тело функции.
```

<a id="sym-1334347"></a>

## UMaterialExpressionSubstratePostProcess::CompileCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1741 · function

```
int32 UMaterialExpressionSubstratePostProcess::CompileCommon(class FMaterialCompiler * Compiler,FExpressionInput & Color,FExpressionInput & Opacity,const UMaterialEditorOnlyData * EditorOnlyData)
```

AST · строки 1741–1755

```
1745 Объявляет — int OpacityCodeChunk = CompileWithDefaultFloat1(Compiler, Opacity, 1.0f, EditorOnlyData ? &EditorOnlyData->Opacity : nullptr);
1746 Объявляет — int TransmittanceCodeChunk = Compiler->Saturate(Compiler->Sub(Compiler->Constant(1.0f), OpacityCodeChunk));
1748 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
1749 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateUnlitBSDF( CompileWithDefaultFloat3(Compiler, Color, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->EmissiveColor : nullptr), TransmittanceCodeChunk, Compiler->Constant3(0.0f, 0.0f, 1.0f), // place holder normal &SubstrateOperator);
1754 Возвращает OutputCodeChunk
```

<a id="sym-1334348"></a>

## UMaterialExpressionSubstratePostProcess::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1757 · function

```
int32 UMaterialExpressionSubstratePostProcess::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат CompileCommon с аргументами Compiler, Color, Opacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1757–1760

```
1759 Возвращает CompileCommon(Compiler, Color, Opacity)
```

<a id="sym-1334349"></a>

## UMaterialExpressionSubstratePostProcess::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1762 · function

```
void UMaterialExpressionSubstratePostProcess::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1762–1765

```
1764 Вызывает OutCaptions.Add(TEXT("Substrate Post Process"))
```

<a id="sym-1334350"></a>

## UMaterialExpressionSubstratePostProcess::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1767 · function

```
EMaterialValueType UMaterialExpressionSubstratePostProcess::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1767–1770

```
1769 Возвращает MCT_Substrate
```

<a id="sym-1334351"></a>

## UMaterialExpressionSubstratePostProcess::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1772 · function

```
EMaterialValueType UMaterialExpressionSubstratePostProcess::GetInputValueType(int32 InputIndex)
```

AST · строки 1772–1784

```
1774 Выбор ветви — switch (InputIndex)
1776   Ветка 0
1777     Возвращает MCT_Float3
1778   Ветка 1
1779     Возвращает MCT_Float1
1782 Вызывает check(false)
1783 Возвращает MCT_Float1
```

<a id="sym-1334352"></a>

## UMaterialExpressionSubstratePostProcess::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1786 · function

```
bool UMaterialExpressionSubstratePostProcess::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1786–1789

```
1788 Возвращает true
```

<a id="sym-1334353"></a>

## UMaterialExpressionSubstratePostProcess::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1791 · function

```
void UMaterialExpressionSubstratePostProcess::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1791–1795

```
1793 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_PostProcess)
1794 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334354"></a>

## UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1797 · function

```
FSubstrateOperator * UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTreeCommon(class FMaterialCompiler * Compiler,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1797–1801

```
1800 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(Compiler->GetSubstrateTranslatorData(), ThisExpressionGuid, Parent, OutputIndex)
```

<a id="sym-1334355"></a>

## UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1803 · function

```
FSubstrateOperator * UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTreeCommon(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1803–1811

```
1806 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
1807 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
1808 Записывает в SubstrateOperator.SubUsage значение SUBSTRATE_OPERATOR_SUBUSAGE_POSTPROCESS
1809 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
1810 Возвращает &SubstrateOperator
```

<a id="sym-1334356"></a>

## UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1813 · function

```
FSubstrateOperator * UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

Возвращает результат SubstrateGenerateMaterialTopologyTreeCommon с аргументами SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1813–1816

```
1815 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex)
```

<a id="sym-1334357"></a>

## UMaterialExpressionSubstrateUI::UMaterialExpressionSubstrateUI

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1821 · function

```
UMaterialExpressionSubstrateUI::UMaterialExpressionSubstrateUI(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1821–1833

```
1822 Инициализирует — : Super(ObjectInitializer)
1824 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras")) { } }
1829 Объявляет — static FConstructorStatics ConstructorStatics;
1830 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1831   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334358"></a>

## UMaterialExpressionSubstrateUI::UMaterialExpressionSubstrateUI::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1827 · function

```
UMaterialExpressionSubstrateUI::UMaterialExpressionSubstrateUI::FConstructorStatics::FConstructorStatics()
```

AST · строки 1827–1827

```
1827 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras"))
1827 Пустое тело функции.
```

<a id="sym-1334359"></a>

## UMaterialExpressionSubstrateUI::CompileCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1836 · function

```
int32 UMaterialExpressionSubstrateUI::CompileCommon(class FMaterialCompiler * Compiler,FExpressionInput & Color,FExpressionInput & Opacity,const UMaterialEditorOnlyData * EditorOnlyData)
```

AST · строки 1836–1848

```
1840 Объявляет — int OpacityCodeChunk = CompileWithDefaultFloat1(Compiler, Opacity, 1.0f, EditorOnlyData ? &EditorOnlyData->Opacity : nullptr);
1842 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
1843 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateUIBSDF( CompileWithDefaultFloat3(Compiler, Color, 0.0f, 0.0f, 0.0f, EditorOnlyData ? &EditorOnlyData->EmissiveColor : nullptr), OpacityCodeChunk, &SubstrateOperator);
1847 Возвращает OutputCodeChunk
```

<a id="sym-1334360"></a>

## UMaterialExpressionSubstrateUI::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1850 · function

```
int32 UMaterialExpressionSubstrateUI::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат CompileCommon с аргументами Compiler, Color, Opacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1850–1853

```
1852 Возвращает CompileCommon(Compiler, Color, Opacity)
```

<a id="sym-1334361"></a>

## UMaterialExpressionSubstrateUI::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1855 · function

```
void UMaterialExpressionSubstrateUI::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1855–1858

```
1857 Вызывает OutCaptions.Add(TEXT("Substrate UI"))
```

<a id="sym-1334362"></a>

## UMaterialExpressionSubstrateUI::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1860 · function

```
EMaterialValueType UMaterialExpressionSubstrateUI::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1860–1863

```
1862 Возвращает MCT_Substrate
```

<a id="sym-1334363"></a>

## UMaterialExpressionSubstrateUI::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1865 · function

```
EMaterialValueType UMaterialExpressionSubstrateUI::GetInputValueType(int32 InputIndex)
```

AST · строки 1865–1877

```
1867 Выбор ветви — switch (InputIndex)
1869   Ветка 0
1870     Возвращает MCT_Float3
1871   Ветка 1
1872     Возвращает MCT_Float
1875 Вызывает check(false)
1876 Возвращает MCT_Float1
```

<a id="sym-1334364"></a>

## UMaterialExpressionSubstrateUI::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1879 · function

```
bool UMaterialExpressionSubstrateUI::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1879–1882

```
1881 Возвращает true
```

<a id="sym-1334365"></a>

## UMaterialExpressionSubstrateUI::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1884 · function

```
void UMaterialExpressionSubstrateUI::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1884–1888

```
1886 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_UI)
1887 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334366"></a>

## UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1890 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTreeCommon(class FMaterialCompiler * Compiler,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1890–1894

```
1893 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(Compiler->GetSubstrateTranslatorData(), ThisExpressionGuid, Parent, OutputIndex)
```

<a id="sym-1334367"></a>

## UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1896 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTreeCommon(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 1896–1904

```
1899 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
1900 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
1901 Записывает в SubstrateOperator.SubUsage значение SUBSTRATE_OPERATOR_SUBUSAGE_UI
1902 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
1903 Возвращает &SubstrateOperator
```

<a id="sym-1334368"></a>

## UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1906 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

Возвращает результат SubstrateGenerateMaterialTopologyTreeCommon с аргументами SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1906–1909

```
1908 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(SubstrateTranslatorData, this->MaterialExpressionGuid, Parent, OutputIndex)
```

<a id="sym-1334369"></a>

## UMaterialExpressionSubstrateConvertToDecal::UMaterialExpressionSubstrateConvertToDecal

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1914 · function

```
UMaterialExpressionSubstrateConvertToDecal::UMaterialExpressionSubstrateConvertToDecal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1914–1926

```
1915 Инициализирует — : Super(ObjectInitializer)
1917 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras")) { } }
1922 Объявляет — static FConstructorStatics ConstructorStatics;
1923 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1924   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334370"></a>

## UMaterialExpressionSubstrateConvertToDecal::UMaterialExpressionSubstrateConvertToDecal::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1920 · function

```
UMaterialExpressionSubstrateConvertToDecal::UMaterialExpressionSubstrateConvertToDecal::FConstructorStatics::FConstructorStatics()
```

AST · строки 1920–1920

```
1920 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Extras", "Substrate Extras"))
1920 Пустое тело функции.
```

<a id="sym-1334371"></a>

## UMaterialExpressionSubstrateConvertToDecal::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1929 · function

```
int32 UMaterialExpressionSubstrateConvertToDecal::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 1929–1961

```
1931 Если (!DecalMaterial.GetTracedInput().Expression)
1933   Возвращает Compiler->Errorf(TEXT("Missing DecalMaterial input"))
1936 Объявляет — int32 CoverageCodeChunk = Coverage.GetTracedInput().Expression ? Coverage.Compile(Compiler) : Compiler->Constant(1.0f);
1937 Вызывает Compiler->SubstrateTreeStackPush(this, 0)
1938 Объявляет — int32 DecalMaterialCodeChunk = DecalMaterial.Compile(Compiler);
1939 Вызывает Compiler->SubstrateTreeStackPop()
1941 Объявляет — int32 OutputCodeChunk = INDEX_NONE;
1942 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
1943 Если (!SubstrateOperator.bUseParameterBlending)
1945   Возвращает Compiler->Errorf(TEXT("Substrate Convert To Decal node must receive SubstrateData a parameter blended Substrate material sub tree."))
1947 Если (!SubstrateOperator.bRootOfParameterBlendingSubTree)
1949   Возвращает Compiler->Errorf(TEXT("Substrate Convert To Decal node must be the root of a parameter blending sub tree: no more Substrate operations can be applied a over its output."))
1953 Объявляет — FSubstrateOperator* Operator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.LeftIndex);
1954 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение Operator->BSDFRegisteredSharedLocalBasis
1956 Записывает в OutputCodeChunk значение Compiler->SubstrateWeightParameterBlending( DecalMaterialCodeChunk, CoverageCodeChunk, SubstrateOperator.bRootOfParameterBlendingSubTree ? &SubstrateOperator : nullptr)
1960 Возвращает OutputCodeChunk
```

<a id="sym-1334372"></a>

## UMaterialExpressionSubstrateConvertToDecal::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1963 · function

```
void UMaterialExpressionSubstrateConvertToDecal::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1963–1966

```
1965 Вызывает OutCaptions.Add(TEXT("Substrate Convert To Decal"))
```

<a id="sym-1334373"></a>

## UMaterialExpressionSubstrateConvertToDecal::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1968 · function

```
EMaterialValueType UMaterialExpressionSubstrateConvertToDecal::GetOutputValueType(int32 OutputIndex)
```

AST · строки 1968–1971

```
1970 Возвращает MCT_Substrate
```

<a id="sym-1334374"></a>

## UMaterialExpressionSubstrateConvertToDecal::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1973 · function

```
EMaterialValueType UMaterialExpressionSubstrateConvertToDecal::GetInputValueType(int32 InputIndex)
```

AST · строки 1973–1985

```
1975 Выбор ветви — switch (InputIndex)
1977   Ветка 0
1978     Возвращает MCT_Substrate
1979   Ветка 1
1980     Возвращает MCT_Float1
1983 Вызывает check(false)
1984 Возвращает MCT_Float1
```

<a id="sym-1334375"></a>

## UMaterialExpressionSubstrateConvertToDecal::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1987 · function

```
bool UMaterialExpressionSubstrateConvertToDecal::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1987–1990

```
1989 Возвращает true
```

<a id="sym-1334376"></a>

## UMaterialExpressionSubstrateConvertToDecal::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 1992 · function

```
void UMaterialExpressionSubstrateConvertToDecal::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 1992–2008

```
1994 Если (!SubstrateMaterialInfo.PushSubstrateTreeStack())
1996   Завершает вызов без значения
1999 Объявляет — FExpressionInput TracedInput = DecalMaterial.GetTracedInput();
2000 Если (TracedInput.Expression)
2002   Вызывает TracedInput.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInput.OutputIndex)
2004 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Decal)
2005 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
2007 Вызывает SubstrateMaterialInfo.PopSubstrateTreeStack()
```

<a id="sym-1334377"></a>

## UMaterialExpressionSubstrateConvertToDecal::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2010 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateConvertToDecal::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2010–2034

```
2013 Объявляет — const bool bUseParameterBlending = true;
2014 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_WEIGHT, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId(), bUseParameterBlending);
2015 Записывает в SubstrateOperator.SubUsage значение SUBSTRATE_OPERATOR_SUBUSAGE_DECAL
2016 Если (SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred())
2018   Возвращает &SubstrateOperator
2021 Объявляет — FExpressionInput TracedInput = DecalMaterial.GetTracedInput();
2022 Объявляет — UMaterialExpression* ChildDecalMaterialExpression = TracedInput.Expression;
2023 Объявляет — FSubstrateOperator* OpA = nullptr;
2024 Если (ChildDecalMaterialExpression)
2026   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 0)
2027   Записывает в OpA значение ChildDecalMaterialExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInput.OutputIndex)
2028   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
2029   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.LeftIndex, OpA)
2031 Вызывает CombineFlagForParameterBlending(SubstrateOperator, OpA)
2033 Возвращает &SubstrateOperator
```

<a id="sym-1334378"></a>

## UMaterialExpressionSubstrateUnlitBSDF::UMaterialExpressionSubstrateUnlitBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2039 · function

```
UMaterialExpressionSubstrateUnlitBSDF::UMaterialExpressionSubstrateUnlitBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2039–2051

```
2040 Инициализирует — : Super(ObjectInitializer)
2042 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
2047 Объявляет — static FConstructorStatics ConstructorStatics;
2048 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2049   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334379"></a>

## UMaterialExpressionSubstrateUnlitBSDF::UMaterialExpressionSubstrateUnlitBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2045 · function

```
UMaterialExpressionSubstrateUnlitBSDF::UMaterialExpressionSubstrateUnlitBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 2045–2045

```
2045 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
2045 Пустое тело функции.
```

<a id="sym-1334380"></a>

## UMaterialExpressionSubstrateUnlitBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2054 · function

```
int32 UMaterialExpressionSubstrateUnlitBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2054–2067

```
2056 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2057 Объявляет — const int32 EmissiveColorIdx = CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f);
2058 Объявляет — const int32 TransmittanceColorIdx = CompileWithDefaultFloat3(Compiler, TransmittanceColor, 1.0f, 1.0f, 1.0f);
2059 Объявляет — const int32 NormalIdx = CompileWithDefaultNormalWS(Compiler, Normal);
2061 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateUnlitBSDF( EmissiveColorIdx, TransmittanceColorIdx, NormalIdx, &SubstrateOperator);
2066 Возвращает OutputCodeChunk
```

<a id="sym-1334381"></a>

## UMaterialExpressionSubstrateUnlitBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2069 · function

```
void UMaterialExpressionSubstrateUnlitBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2069–2072

```
2071 Вызывает OutCaptions.Add(TEXT("Substrate Unlit BSDF"))
```

<a id="sym-1334382"></a>

## UMaterialExpressionSubstrateUnlitBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2074 · function

```
EMaterialValueType UMaterialExpressionSubstrateUnlitBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2074–2077

```
2076 Возвращает MCT_Substrate
```

<a id="sym-1334383"></a>

## UMaterialExpressionSubstrateUnlitBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2079 · function

```
EMaterialValueType UMaterialExpressionSubstrateUnlitBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 2079–2093

```
2081 Выбор ветви — switch (InputIndex)
2083   Ветка 0
2084     Возвращает MCT_Float3
2085   Ветка 1
2086     Возвращает MCT_Float3
2087   Ветка 2
2088     Возвращает MCT_Float3
2091 Вызывает check(false)
2092 Возвращает MCT_Float1
```

<a id="sym-1334384"></a>

## UMaterialExpressionSubstrateUnlitBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2095 · function

```
bool UMaterialExpressionSubstrateUnlitBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2095–2098

```
2097 Возвращает true
```

<a id="sym-1334385"></a>

## UMaterialExpressionSubstrateUnlitBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2100 · function

```
void UMaterialExpressionSubstrateUnlitBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2100–2105

```
2102 Если (EmissiveColor.IsConnected())
2102   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
2103 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Unlit)
2104 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334386"></a>

## UMaterialExpressionSubstrateUnlitBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2107 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateUnlitBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2107–2115

```
2110 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
2111 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
2112 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
2113 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
2114 Возвращает &SubstrateOperator
```

<a id="sym-1334387"></a>

## UMaterialExpressionSubstrateHairBSDF::UMaterialExpressionSubstrateHairBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2120 · function

```
UMaterialExpressionSubstrateHairBSDF::UMaterialExpressionSubstrateHairBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2120–2132

```
2121 Инициализирует — : Super(ObjectInitializer)
2123 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
2128 Объявляет — static FConstructorStatics ConstructorStatics;
2129 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2130   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334388"></a>

## UMaterialExpressionSubstrateHairBSDF::UMaterialExpressionSubstrateHairBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2126 · function

```
UMaterialExpressionSubstrateHairBSDF::UMaterialExpressionSubstrateHairBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 2126–2126

```
2126 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
2126 Пустое тело функции.
```

<a id="sym-1334389"></a>

## UMaterialExpressionSubstrateHairBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2135 · function

```
int32 UMaterialExpressionSubstrateHairBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2135–2156

```
2138 Объявляет — int32 TangentCodeChunk = CompileWithDefaultTangentWS(Compiler, Tangent);
2139 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, TangentCodeChunk);
2141 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2142 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2144 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateHairBSDF( CompileWithDefaultFloat3(Compiler, BaseColor, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, Scatter, 0.0f), CompileWithDefaultFloat1(Compiler, Specular, 0.5f), CompileWithDefaultFloat1(Compiler, Roughness, 0.5f), CompileWithDefaultFloat1(Compiler, Backlit, 0.0f), CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f), TangentCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
2155 Возвращает OutputCodeChunk
```

<a id="sym-1334390"></a>

## UMaterialExpressionSubstrateHairBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2158 · function

```
void UMaterialExpressionSubstrateHairBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2158–2161

```
2160 Вызывает OutCaptions.Add(TEXT("Substrate Hair BSDF"))
```

<a id="sym-1334391"></a>

## UMaterialExpressionSubstrateHairBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2163 · function

```
EMaterialValueType UMaterialExpressionSubstrateHairBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2163–2166

```
2165 Возвращает MCT_Substrate
```

<a id="sym-1334392"></a>

## UMaterialExpressionSubstrateHairBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2168 · function

```
EMaterialValueType UMaterialExpressionSubstrateHairBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 2168–2190

```
2170 Выбор ветви — switch (InputIndex)
2172   Ветка 0
2173     Возвращает MCT_Float3
2174   Ветка 1
2175     Возвращает MCT_Float1
2176   Ветка 2
2177     Возвращает MCT_Float1
2178   Ветка 3
2179     Возвращает MCT_Float1
2180   Ветка 4
2181     Возвращает MCT_Float1
2182   Ветка 5
2183     Возвращает MCT_Float3
2184   Ветка 6
2185     Возвращает MCT_Float3
2188 Вызывает check(false)
2189 Возвращает MCT_Float1
```

<a id="sym-1334393"></a>

## UMaterialExpressionSubstrateHairBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2192 · function

```
bool UMaterialExpressionSubstrateHairBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2192–2195

```
2194 Возвращает true
```

<a id="sym-1334394"></a>

## UMaterialExpressionSubstrateHairBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2197 · function

```
void UMaterialExpressionSubstrateHairBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2197–2208

```
2200 Если (BaseColor.IsConnected())
2200   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_BaseColor)
2201 Если (Specular.IsConnected())
2201   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Specular)
2202 Если (Roughness.IsConnected())
2202   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
2203 Если (EmissiveColor.IsConnected())
2203   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
2204 Если (Tangent.IsConnected())
2204   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Tangent)
2206 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Hair)
2207 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334395"></a>

## UMaterialExpressionSubstrateHairBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2210 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateHairBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2210–2219

```
2213 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
2214 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_HAIR
2215 Записывает в SubstrateOperator.BSDFFeatures значение ESubstrateBsdfFeature::Hair
2216 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
2217 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
2218 Возвращает &SubstrateOperator
```

<a id="sym-1334396"></a>

## UMaterialExpressionSubstrateEyeBSDF::UMaterialExpressionSubstrateEyeBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2222 · function

```
UMaterialExpressionSubstrateEyeBSDF::UMaterialExpressionSubstrateEyeBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2222–2234

```
2223 Инициализирует — : Super(ObjectInitializer)
2225 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
2230 Объявляет — static FConstructorStatics ConstructorStatics;
2231 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2232   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334397"></a>

## UMaterialExpressionSubstrateEyeBSDF::UMaterialExpressionSubstrateEyeBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2228 · function

```
UMaterialExpressionSubstrateEyeBSDF::UMaterialExpressionSubstrateEyeBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 2228–2228

```
2228 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
2228 Пустое тело функции.
```

<a id="sym-1334398"></a>

## UMaterialExpressionSubstrateEyeBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2237 · function

```
int32 UMaterialExpressionSubstrateEyeBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2237–2269

```
2239 Объявляет — int32 CorneaNormalCodeChunk = CompileWithDefaultTangentWS(Compiler, CorneaNormal);
2240 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, CorneaNormalCodeChunk);
2242 Объявляет — int32 SSSProfileCodeChunk = INDEX_NONE;
2243 Если (SubsurfaceProfile != nullptr)
2245   Записывает в SSSProfileCodeChunk значение CreateSubsurfaceProfileParameter(Compiler, SubsurfaceProfile)
2247 Иначе
2249   Записывает в SSSProfileCodeChunk значение CreateDefaultSubsurfaceProfileParameter(Compiler)
2252 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2253 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2255 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateEyeBSDF( CompileWithDefaultFloat3(Compiler, DiffuseColor, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, Roughness, 0.5f), CompileWithDefaultFloat1(Compiler, IrisMask, 0.0f), CompileWithDefaultFloat1(Compiler, IrisDistance, 0.0f), CompileWithDefaultNormalWS(Compiler, IrisNormal), CompileWithDefaultNormalWS(Compiler, IrisPlaneNormal), SSSProfileCodeChunk != INDEX_NONE ? SSSProfileCodeChunk : Compiler->Constant(0.0f), CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f), CorneaNormalCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
2268 Возвращает OutputCodeChunk
```

<a id="sym-1334399"></a>

## UMaterialExpressionSubstrateEyeBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2271 · function

```
void UMaterialExpressionSubstrateEyeBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2271–2274

```
2273 Вызывает OutCaptions.Add(TEXT("Substrate Eye BSDF"))
```

<a id="sym-1334400"></a>

## UMaterialExpressionSubstrateEyeBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2276 · function

```
EMaterialValueType UMaterialExpressionSubstrateEyeBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2276–2279

```
2278 Возвращает MCT_Substrate
```

<a id="sym-1334401"></a>

## UMaterialExpressionSubstrateEyeBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2281 · function

```
EMaterialValueType UMaterialExpressionSubstrateEyeBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 2281–2297

```
2283 Выбор ветви — switch (InputIndex)
2285   Ветка 0
2285     Возвращает MCT_Float3
2286   Ветка 1
2286     Возвращает MCT_Float1
2287   Ветка 2
2287     Возвращает MCT_Float3
2288   Ветка 3
2288     Возвращает MCT_Float3
2289   Ветка 4
2289     Возвращает MCT_Float3
2290   Ветка 5
2290     Возвращает MCT_Float1
2291   Ветка 6
2291     Возвращает MCT_Float1
2292   Ветка 7
2292     Возвращает MCT_Float3
2295 Вызывает check(false)
2296 Возвращает MCT_Float1
```

<a id="sym-1334402"></a>

## UMaterialExpressionSubstrateEyeBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2299 · function

```
bool UMaterialExpressionSubstrateEyeBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2299–2302

```
2301 Возвращает true
```

<a id="sym-1334403"></a>

## UMaterialExpressionSubstrateEyeBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2304 · function

```
void UMaterialExpressionSubstrateEyeBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2304–2321

```
2307 Если (DiffuseColor.IsConnected())
2307   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_BaseColor)
2308 Если (Roughness.IsConnected())
2308   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
2309 Если (CorneaNormal.IsConnected())
2309   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Normal)
2310 Если (IrisNormal.IsConnected())
2310   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Tangent)
2311 Если (IrisPlaneNormal.IsConnected())
2311   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Tangent)
2312 Если (IrisMask.IsConnected())
2312   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_CustomData0)
2313 Если (IrisDistance.IsConnected())
2313   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_CustomData1)
2314 Если (EmissiveColor.IsConnected())
2314   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
2315 Если (SubsurfaceProfile)
2317   Вызывает SubstrateMaterialInfo.AddSubsurfaceProfile(SubsurfaceProfile)
2319 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Eye)
2320 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334404"></a>

## UMaterialExpressionSubstrateEyeBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2323 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateEyeBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2323–2341

```
2326 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
2327 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_EYE
2328 Записывает в SubstrateOperator.BSDFFeatures значение ESubstrateBsdfFeature::Eye
2329 Если (IrisNormal.IsConnected())
2331   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::EyeIrisNormalPluggedIn
2333 Если (IrisPlaneNormal.IsConnected())
2335   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::EyeIrisTangentPluggedIn
2338 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
2339 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
2340 Возвращает &SubstrateOperator
```

<a id="sym-1334405"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::UMaterialExpressionSubstrateSingleLayerWaterBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2345 · function

```
UMaterialExpressionSubstrateSingleLayerWaterBSDF::UMaterialExpressionSubstrateSingleLayerWaterBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2345–2357

```
2346 Инициализирует — : Super(ObjectInitializer)
2348 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) { } }
2353 Объявляет — static FConstructorStatics ConstructorStatics;
2354 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2355   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334406"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::UMaterialExpressionSubstrateSingleLayerWaterBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2351 · function

```
UMaterialExpressionSubstrateSingleLayerWaterBSDF::UMaterialExpressionSubstrateSingleLayerWaterBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 2351–2351

```
2351 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
2351 Пустое тело функции.
```

<a id="sym-1334407"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2360 · function

```
int32 UMaterialExpressionSubstrateSingleLayerWaterBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2360–2393

```
2362 Объявляет — int32 NormalCodeChunk = CompileWithDefaultNormalWS(Compiler, Normal);
2363 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk);
2365 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2366 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2368 Если (SubstrateOperator.bUseParameterBlending)
2370   Возвращает Compiler->Errorf(TEXT("Substrate SingleLayerWater BSDF node cannot be used with parameter blending."))
2372 Иначе
2372   Если (SubstrateOperator.bRootOfParameterBlendingSubTree)
2374     Возвращает Compiler->Errorf(TEXT("Substrate SingleLayerWater BSDF node cannot be the root of a parameter blending sub tree."))
2377 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateSingleLayerWaterBSDF( CompileWithDefaultFloat3(Compiler, BaseColor, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, Metallic, 0.0f), CompileWithDefaultFloat1(Compiler, Specular, 0.5f), CompileWithDefaultFloat1(Compiler, Roughness, 0.5f), CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, TopMaterialOpacity, 0.0f), CompileWithDefaultFloat3(Compiler, WaterAlbedo, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat3(Compiler, WaterExtinction, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, WaterPhaseG, 0.0f), CompileWithDefaultFloat3(Compiler, ColorScaleBehindWater, 1.0f, 1.0f, 1.0f), NormalCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), &SubstrateOperator);
2392 Возвращает OutputCodeChunk
```

<a id="sym-1334408"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2395 · function

```
void UMaterialExpressionSubstrateSingleLayerWaterBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2395–2398

```
2397 Вызывает OutCaptions.Add(TEXT("Substrate Single Layer Water BSDF"))
```

<a id="sym-1334409"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2400 · function

```
EMaterialValueType UMaterialExpressionSubstrateSingleLayerWaterBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2400–2403

```
2402 Возвращает MCT_Substrate
```

<a id="sym-1334410"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2405 · function

```
EMaterialValueType UMaterialExpressionSubstrateSingleLayerWaterBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 2405–2435

```
2407 Выбор ветви — switch (InputIndex)
2409   Ветка 0
2410     Возвращает MCT_Float3
2411   Ветка 1
2412     Возвращает MCT_Float1
2413   Ветка 2
2414     Возвращает MCT_Float1
2415   Ветка 3
2416     Возвращает MCT_Float1
2417   Ветка 4
2418     Возвращает MCT_Float3
2419   Ветка 5
2420     Возвращает MCT_Float3
2421   Ветка 6
2422     Возвращает MCT_Float1
2423   Ветка 7
2424     Возвращает MCT_Float3
2425   Ветка 8
2426     Возвращает MCT_Float3
2427   Ветка 9
2428     Возвращает MCT_Float1
2429   Ветка 10
2430     Возвращает MCT_Float3
2433 Вызывает check(false)
2434 Возвращает MCT_Float1
```

<a id="sym-1334411"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2437 · function

```
bool UMaterialExpressionSubstrateSingleLayerWaterBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2437–2440

```
2439 Возвращает true
```

<a id="sym-1334412"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2442 · function

```
void UMaterialExpressionSubstrateSingleLayerWaterBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2442–2454

```
2445 Если (BaseColor.IsConnected())
2445   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_BaseColor)
2446 Если (Metallic.IsConnected())
2446   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Metallic)
2447 Если (Specular.IsConnected())
2447   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Specular)
2448 Если (Roughness.IsConnected())
2448   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
2449 Если (EmissiveColor.IsConnected())
2449   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
2450 Если (Normal.IsConnected())
2450   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Normal)
2452 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_SingleLayerWater)
2453 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334413"></a>

## UMaterialExpressionSubstrateSingleLayerWaterBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2456 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateSingleLayerWaterBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2456–2464

```
2459 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
2460 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
2461 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
2462 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
2463 Возвращает &SubstrateOperator
```

<a id="sym-1334414"></a>

## UMaterialExpressionSubstrateToonBSDF::UMaterialExpressionSubstrateToonBSDF

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2474 · function

```
UMaterialExpressionSubstrateToonBSDF::UMaterialExpressionSubstrateToonBSDF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2474–2486

```
2475 Инициализирует — : Super(ObjectInitializer)
2477 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs")) {} }
2482 Объявляет — static FConstructorStatics ConstructorStatics;
2483 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2484   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334415"></a>

## UMaterialExpressionSubstrateToonBSDF::UMaterialExpressionSubstrateToonBSDF::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2480 · function

```
UMaterialExpressionSubstrateToonBSDF::UMaterialExpressionSubstrateToonBSDF::FConstructorStatics::FConstructorStatics()
```

AST · строки 2480–2480

```
2480 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate BSDFs", "Substrate BSDFs"))
2480 Пустое тело функции.
```

<a id="sym-1334416"></a>

## UMaterialExpressionSubstrateToonBSDF::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2489 · function

```
int32 UMaterialExpressionSubstrateToonBSDF::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2489–2526

```
2491 Объявляет — int32 NormalCodeChunk = CompileWithDefaultNormalWS(Compiler, Normal);
2492 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk);
2494 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2495 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2497 Объявляет — int32 ToonProfileIdCodeChunk = INDEX_NONE;
2498 Если (ToonProfile != nullptr)
2500   Объявляет — const FName ToonProfileParameterName = ToonProfile::CreateToonProfileParameterName(ToonProfile);
2501   Записывает в ToonProfileIdCodeChunk значение Compiler->ForceCast(Compiler->ScalarParameter(ToonProfileParameterName, 1.0f), MCT_Float1)
2503 Если (ToonProfileIdCodeChunk == INDEX_NONE)
2505   Записывает в ToonProfileIdCodeChunk значение Compiler->Constant(0.0f)
2509 Объявляет — int32 PatternUVsCodeChunk = PatternUVs.GetTracedInput().Expression ? PatternUVs.Compile(Compiler) : Compiler->Mul(Compiler->TextureCoordinate(0, false, false), Compiler->Constant(10.0f));
2511 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateToonBSDF( ToonProfileIdCodeChunk, CompileWithDefaultFloat3(Compiler, BaseColor, 0.18f, 0.18f, 0.18f), CompileWithDefaultFloat1(Compiler, Metallic, 0.0f), CompileWithDefaultFloat1(Compiler, Specular, 0.5f), CompileWithDefaultFloat1(Compiler, Roughness, 0.5f), CompileWithDefaultFloat3(Compiler, EmissiveColor, 0.0f, 0.0f, 0.0f), NormalCodeChunk, PatternUVsCodeChunk, CompileWithDefaultFloat1(Compiler, Anisotropy, 0.0f), CompileWithDefaultTangentWS(Compiler, Tangent), Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
2525 Возвращает OutputCodeChunk
```

<a id="sym-1334417"></a>

## UMaterialExpressionSubstrateToonBSDF::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2528 · function

```
void UMaterialExpressionSubstrateToonBSDF::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2528–2531

```
2530 Вызывает OutCaptions.Add(TEXT("Substrate Toon BSDF - EXPERIMENTAL"))
```

<a id="sym-1334418"></a>

## UMaterialExpressionSubstrateToonBSDF::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2533 · function

```
EMaterialValueType UMaterialExpressionSubstrateToonBSDF::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2533–2536

```
2535 Возвращает MCT_Substrate
```

<a id="sym-1334419"></a>

## UMaterialExpressionSubstrateToonBSDF::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2538 · function

```
EMaterialValueType UMaterialExpressionSubstrateToonBSDF::GetInputValueType(int32 InputIndex)
```

AST · строки 2538–2564

```
2540 Выбор ветви — switch (InputIndex)
2542   Ветка 0
2543     Возвращает MCT_Float3
2544   Ветка 1
2545     Возвращает MCT_Float1
2546   Ветка 2
2547     Возвращает MCT_Float1
2548   Ветка 3
2549     Возвращает MCT_Float1
2550   Ветка 4
2551     Возвращает MCT_Float3
2552   Ветка 5
2553     Возвращает MCT_Float3
2554   Ветка 6
2555     Возвращает MCT_Float2
2556   Ветка 7
2557     Возвращает MCT_Float1
2558   Ветка 8
2559     Возвращает MCT_Float3
2562 Вызывает check(false)
2563 Возвращает MCT_Float1
```

<a id="sym-1334420"></a>

## UMaterialExpressionSubstrateToonBSDF::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2566 · function

```
bool UMaterialExpressionSubstrateToonBSDF::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2566–2569

```
2568 Возвращает true
```

<a id="sym-1334421"></a>

## UMaterialExpressionSubstrateToonBSDF::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2571 · function

```
void UMaterialExpressionSubstrateToonBSDF::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2571–2585

```
2573 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_Toon)
2574 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
2576 Если (ToonProfile != nullptr)
2578   Вызывает SubstrateMaterialInfo.AddToonProfile(ToonProfile)
2581 Если (Anisotropy.IsConnected())
2583   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Anisotropy)
```

<a id="sym-1334422"></a>

## UMaterialExpressionSubstrateToonBSDF::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2587 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateToonBSDF::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2587–2602

```
2590 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
2591 Записывает в SubstrateOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_TOON
2592 Записывает в SubstrateOperator.ThicknessIndex значение SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex()
2593 Записывает в SubstrateOperator.bBSDFWritesEmissive значение EmissiveColor.IsConnected()
2594 Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::Toon
2596 Если (Anisotropy.IsConnected())
2598   Обновляет SubstrateOperator.BSDFFeatures операцией |= с ESubstrateBsdfFeature::Anisotropy
2601 Возвращает &SubstrateOperator
```

<a id="sym-1334423"></a>

## UMaterialExpressionSubstrateHorizontalMixing::UMaterialExpressionSubstrateHorizontalMixing

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2609 · function

```
UMaterialExpressionSubstrateHorizontalMixing::UMaterialExpressionSubstrateHorizontalMixing(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2609–2622

```
2610 Инициализирует — : Super(ObjectInitializer) , bUseParameterBlending(false)
2613 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators")) { } }
2618 Объявляет — static FConstructorStatics ConstructorStatics;
2619 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2620   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334424"></a>

## UMaterialExpressionSubstrateHorizontalMixing::UMaterialExpressionSubstrateHorizontalMixing::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2616 · function

```
UMaterialExpressionSubstrateHorizontalMixing::UMaterialExpressionSubstrateHorizontalMixing::FConstructorStatics::FConstructorStatics()
```

AST · строки 2616–2616

```
2616 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators"))
2616 Пустое тело функции.
```

<a id="sym-1334425"></a>

## UMaterialExpressionSubstrateHorizontalMixing::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2625 · function

```
int32 UMaterialExpressionSubstrateHorizontalMixing::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2625–2703

```
2627 Если (!Foreground.GetTracedInput().Expression)
2629   Возвращает Compiler->Errorf(TEXT("Missing Foreground input"))
2631 Если (!Background.GetTracedInput().Expression)
2633   Возвращает Compiler->Errorf(TEXT("Missing Background input"))
2636 Вызывает Compiler->SubstrateTreeStackPush(this, 0)
2637 Объявляет — int32 BackgroundCodeChunk = Background.Compile(Compiler);
2638 Вызывает Compiler->SubstrateTreeStackPop()
2639 Вызывает Compiler->SubstrateTreeStackPush(this, 1)
2640 Объявляет — int32 ForegroundCodeChunk = Foreground.Compile(Compiler);
2641 Вызывает Compiler->SubstrateTreeStackPop()
2643 Объявляет — const int32 HorizontalMixCodeChunk = CompileWithDefaultFloat1(Compiler, Mix, 0.5f);
2645 Объявляет — int32 OutputCodeChunk = INDEX_NONE;
2646 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2647 Если (SubstrateOperator.bUseParameterBlending)
2649   Если (ForegroundCodeChunk == INDEX_NONE)
2651     Возвращает Compiler->Errorf(TEXT("Foreground input graphs could not be evaluated for parameter blending."))
2653   Если (BackgroundCodeChunk == INDEX_NONE)
2655     Возвращает Compiler->Errorf(TEXT("Background input graphs could not be evaluated for parameter blending."))
2657   Объявляет — const int32 NormalMixCodeChunk = Compiler->SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk(BackgroundCodeChunk, ForegroundCodeChunk, HorizontalMixCodeChunk);
2659   Объявляет — FSubstrateOperator* BackgroundBSDFOperator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.LeftIndex);
2660   Объявляет — FSubstrateOperator* ForegroundBSDFOperator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.RightIndex);
2661   Если (!BackgroundBSDFOperator || !ForegroundBSDFOperator)
2663     Возвращает Compiler->Errorf(TEXT("Missing input on horizontal blending node."))
2667   Объявляет — const int32 NewNormalCodeChunk = SubstrateBlendNormal(Compiler, BackgroundBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, ForegroundBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, NormalMixCodeChunk);
2669   Объявляет — int32 NewTangentCodeChunk = INDEX_NONE;
2670   Если (ForegroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE && BackgroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
2672     Записывает в NewTangentCodeChunk значение SubstrateBlendNormal(Compiler, BackgroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, ForegroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, NormalMixCodeChunk)
2674   Иначе
2674     Если (ForegroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
2676       Записывает в NewTangentCodeChunk значение ForegroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
2678     Иначе
2678       Если (BackgroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
2680         Записывает в NewTangentCodeChunk значение BackgroundBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
2682   Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NewNormalCodeChunk, NewTangentCodeChunk);
2684   Записывает в OutputCodeChunk значение Compiler->SubstrateHorizontalMixingParameterBlending( BackgroundCodeChunk, ForegroundCodeChunk, HorizontalMixCodeChunk, NormalMixCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), BackgroundBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, ForegroundBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, SubstrateOperator.bRootOfParameterBlendingSubTree ? &SubstrateOperator : nullptr)
2690   Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2692 Иначе
2694   Записывает в OutputCodeChunk значение Compiler->SubstrateHorizontalMixing( BackgroundCodeChunk, ForegroundCodeChunk, HorizontalMixCodeChunk, SubstrateOperator.Index, SubstrateOperator.MaxDistanceFromLeaves)
2702 Возвращает OutputCodeChunk
```

<a id="sym-1334426"></a>

## UMaterialExpressionSubstrateHorizontalMixing::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2705 · function

```
void UMaterialExpressionSubstrateHorizontalMixing::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2705–2715

```
2707 Если (bUseParameterBlending)
2709   Вызывает OutCaptions.Add(TEXT("Substrate Horizontal Blend (Parameter Blend)"))
2711 Иначе
2713   Вызывает OutCaptions.Add(TEXT("Substrate Horizontal Blend"))
```

<a id="sym-1334427"></a>

## UMaterialExpressionSubstrateHorizontalMixing::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2717 · function

```
EMaterialValueType UMaterialExpressionSubstrateHorizontalMixing::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2717–2720

```
2719 Возвращает MCT_Substrate
```

<a id="sym-1334428"></a>

## UMaterialExpressionSubstrateHorizontalMixing::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2722 · function

```
EMaterialValueType UMaterialExpressionSubstrateHorizontalMixing::GetInputValueType(int32 InputIndex)
```

AST · строки 2722–2725

```
2724 Возвращает InputIndex == 2 ? MCT_Float1 : MCT_Substrate
```

<a id="sym-1334429"></a>

## UMaterialExpressionSubstrateHorizontalMixing::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2727 · function

```
bool UMaterialExpressionSubstrateHorizontalMixing::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2727–2730

```
2729 Возвращает true
```

<a id="sym-1334430"></a>

## UMaterialExpressionSubstrateHorizontalMixing::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2732 · function

```
void UMaterialExpressionSubstrateHorizontalMixing::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2732–2752

```
2734 Если (!SubstrateMaterialInfo.PushSubstrateTreeStack())
2736   Завершает вызов без значения
2739 Объявляет — FExpressionInput TracedInputA = Foreground.GetTracedInput();
2740 Объявляет — FExpressionInput TracedInputB = Background.GetTracedInput();
2741 Если (TracedInputA.Expression)
2743   Вызывает TracedInputA.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputA.OutputIndex)
2745 Если (TracedInputB.Expression)
2747   Вызывает TracedInputB.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputB.OutputIndex)
2749 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
2751 Вызывает SubstrateMaterialInfo.PopSubstrateTreeStack()
```

<a id="sym-1334431"></a>

## UMaterialExpressionSubstrateHorizontalMixing::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2754 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateHorizontalMixing::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2754–2786

```
2757 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_HORIZONTAL, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId(), bUseParameterBlending);
2758 Если (SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred())
2760   Возвращает &SubstrateOperator
2763 Объявляет — FExpressionInput TracedInputA = Background.GetTracedInput();
2764 Объявляет — FExpressionInput TracedInputB = Foreground.GetTracedInput();
2765 Объявляет — UMaterialExpression* ChildAExpression = TracedInputA.Expression;
2766 Объявляет — UMaterialExpression* ChildBExpression = TracedInputB.Expression;
2767 Объявляет — FSubstrateOperator* OpA = nullptr;
2768 Объявляет — FSubstrateOperator* OpB = nullptr;
2769 Если (ChildAExpression)
2771   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 0)
2772   Записывает в OpA значение ChildAExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputA.OutputIndex)
2773   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
2774   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.LeftIndex, OpA)
2776 Если (ChildBExpression)
2778   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 1)
2779   Записывает в OpB значение ChildBExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputB.OutputIndex)
2780   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
2781   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.RightIndex, OpB)
2783 Вызывает CombineFlagForParameterBlending(SubstrateOperator, OpA, OpB)
2785 Возвращает &SubstrateOperator
```

<a id="sym-1334432"></a>

## UMaterialExpressionSubstrateVerticalLayering::UMaterialExpressionSubstrateVerticalLayering

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2791 · function

```
UMaterialExpressionSubstrateVerticalLayering::UMaterialExpressionSubstrateVerticalLayering(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2791–2804

```
2792 Инициализирует — : Super(ObjectInitializer) , bUseParameterBlending(false)
2795 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators")) { } }
2800 Объявляет — static FConstructorStatics ConstructorStatics;
2801 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2802   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334433"></a>

## UMaterialExpressionSubstrateVerticalLayering::UMaterialExpressionSubstrateVerticalLayering::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2798 · function

```
UMaterialExpressionSubstrateVerticalLayering::UMaterialExpressionSubstrateVerticalLayering::FConstructorStatics::FConstructorStatics()
```

AST · строки 2798–2798

```
2798 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators"))
2798 Пустое тело функции.
```

<a id="sym-1334434"></a>

## UMaterialExpressionSubstrateVerticalLayering::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2807 · function

```
int32 UMaterialExpressionSubstrateVerticalLayering::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2807–2882

```
2809 Если (!Top.GetTracedInput().Expression)
2811   Возвращает Compiler->Errorf(TEXT("Missing Top input"))
2813 Если (!Base.GetTracedInput().Expression)
2815   Возвращает Compiler->Errorf(TEXT("Missing Base input"))
2818 Вызывает Compiler->SubstrateTreeStackPush(this, 0)
2819 Объявляет — int32 TopCodeChunk = Top.Compile(Compiler);
2820 Вызывает Compiler->SubstrateTreeStackPop()
2821 Вызывает Compiler->SubstrateTreeStackPush(this, 1)
2822 Объявляет — int32 BaseCodeChunk = Base.Compile(Compiler);
2823 Вызывает Compiler->SubstrateTreeStackPop()
2824 Вызывает Compiler->SubstrateTreeStackPush(this, 2)
2825 Объявляет — int32 ThicknessCodeChunk = Thickness.Compile(Compiler);
2826 Вызывает Compiler->SubstrateTreeStackPop()
2828 Объявляет — int32 OutputCodeChunk = INDEX_NONE;
2829 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
2830 Если (SubstrateOperator.bUseParameterBlending)
2832   Объявляет — FSubstrateOperator* TopBSDFOperator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.LeftIndex);
2833   Объявляет — FSubstrateOperator* BaseBSDFOperator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.RightIndex);
2834   Если (!TopBSDFOperator || !BaseBSDFOperator)
2836     Возвращает Compiler->Errorf(TEXT("Missing input on vertical layering node."))
2838   Если (TopCodeChunk == INDEX_NONE)
2840     Возвращает Compiler->Errorf(TEXT("Top input graph could not be evaluated for parameter blending."))
2842   Если (BaseCodeChunk == INDEX_NONE)
2844     Возвращает Compiler->Errorf(TEXT("Base input graph could not be evaluated for parameter blending."))
2847   Объявляет — const int32 TopNormalMixCodeChunk = Compiler->SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk(TopCodeChunk);
2850   Объявляет — const int32 NewNormalCodeChunk = SubstrateBlendNormal(Compiler, BaseBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, TopBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, TopNormalMixCodeChunk);
2852   Объявляет — int32 NewTangentCodeChunk = INDEX_NONE;
2853   Если (TopBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE && BaseBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
2855     Записывает в NewTangentCodeChunk значение SubstrateBlendNormal(Compiler, BaseBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, TopBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, TopNormalMixCodeChunk)
2857   Иначе
2857     Если (TopBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
2859       Записывает в NewTangentCodeChunk значение TopBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
2861     Иначе
2861       Если (BaseBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
2863         Записывает в NewTangentCodeChunk значение BaseBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
2865   Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NewNormalCodeChunk, NewTangentCodeChunk);
2867   Записывает в OutputCodeChunk значение Compiler->SubstrateVerticalLayeringParameterBlending( TopCodeChunk, BaseCodeChunk, ThicknessCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), TopBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, BaseBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, SubstrateOperator.bRootOfParameterBlendingSubTree ? &SubstrateOperator : nullptr)
2873   Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2875 Иначе
2877   Записывает в OutputCodeChunk значение Compiler->SubstrateVerticalLayering(TopCodeChunk, BaseCodeChunk, ThicknessCodeChunk, SubstrateOperator.Index, SubstrateOperator.MaxDistanceFromLeaves)
2881 Возвращает OutputCodeChunk
```

<a id="sym-1334435"></a>

## UMaterialExpressionSubstrateVerticalLayering::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2884 · function

```
void UMaterialExpressionSubstrateVerticalLayering::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2884–2894

```
2886 Если (bUseParameterBlending)
2888   Вызывает OutCaptions.Add(TEXT("Substrate Vertical Layer (Parameter Blend)"))
2890 Иначе
2892   Вызывает OutCaptions.Add(TEXT("Substrate Vertical Layer"))
```

<a id="sym-1334436"></a>

## UMaterialExpressionSubstrateVerticalLayering::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2896 · function

```
FName UMaterialExpressionSubstrateVerticalLayering::GetInputName(int32 InputIndex) const
```

AST · строки 2896–2912

```
2898 Если (InputIndex == 0)
2900   Возвращает TEXT("Top")
2902 Иначе
2902   Если (InputIndex == 1)
2904     Возвращает TEXT("Bottom")
2906   Иначе
2906     Если (InputIndex == 2)
2908       Возвращает TEXT("Top Thickness")
2911 Возвращает TEXT("Unknown")
```

<a id="sym-1334437"></a>

## UMaterialExpressionSubstrateVerticalLayering::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2914 · function

```
EMaterialValueType UMaterialExpressionSubstrateVerticalLayering::GetOutputValueType(int32 OutputIndex)
```

AST · строки 2914–2917

```
2916 Возвращает MCT_Substrate
```

<a id="sym-1334438"></a>

## UMaterialExpressionSubstrateVerticalLayering::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2919 · function

```
EMaterialValueType UMaterialExpressionSubstrateVerticalLayering::GetInputValueType(int32 InputIndex)
```

AST · строки 2919–2926

```
2921 Если (InputIndex == 2)
2923   Возвращает MCT_Float
2925 Возвращает MCT_Substrate
```

<a id="sym-1334439"></a>

## UMaterialExpressionSubstrateVerticalLayering::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2928 · function

```
bool UMaterialExpressionSubstrateVerticalLayering::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2928–2931

```
2930 Возвращает true
```

<a id="sym-1334440"></a>

## UMaterialExpressionSubstrateVerticalLayering::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2933 · function

```
void UMaterialExpressionSubstrateVerticalLayering::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 2933–2953

```
2935 Если (!SubstrateMaterialInfo.PushSubstrateTreeStack())
2937   Завершает вызов без значения
2940 Объявляет — FExpressionInput TracedInputTop = Top.GetTracedInput();
2941 Объявляет — FExpressionInput TracedInputBase = Base.GetTracedInput();
2942 Если (TracedInputTop.Expression)
2944   Вызывает TracedInputTop.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputTop.OutputIndex)
2946 Если (TracedInputBase.Expression)
2948   Вызывает TracedInputBase.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputBase.OutputIndex)
2950 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
2952 Вызывает SubstrateMaterialInfo.PopSubstrateTreeStack()
```

<a id="sym-1334441"></a>

## UMaterialExpressionSubstrateVerticalLayering::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2955 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateVerticalLayering::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2955–2992

```
2958 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_VERTICAL, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId(), bUseParameterBlending);
2959 Если (SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred())
2961   Возвращает &SubstrateOperator
2964 Объявляет — FExpressionInput TracedInputTop = Top.GetTracedInput();
2965 Объявляет — FExpressionInput TracedInputBase = Base.GetTracedInput();
2966 Объявляет — UMaterialExpression* ChildAExpression = TracedInputTop.Expression;
2967 Объявляет — UMaterialExpression* ChildBExpression = TracedInputBase.Expression;
2968 Объявляет — FSubstrateOperator* OpA = nullptr;
2969 Объявляет — FSubstrateOperator* OpB = nullptr;
2972 Если (ChildAExpression)
2974   Вызывает SubstrateTranslatorData.SubstrateThicknessStackPush(this, &Thickness)
2975   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 0)
2976   Записывает в OpA значение ChildAExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputTop.OutputIndex)
2977   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
2978   Вызывает SubstrateTranslatorData.SubstrateThicknessStackPop()
2979   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.LeftIndex, OpA)
2982 Если (ChildBExpression)
2984   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 1)
2985   Записывает в OpB значение ChildBExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputBase.OutputIndex)
2986   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
2987   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.RightIndex, OpB)
2989 Вызывает CombineFlagForParameterBlending(SubstrateOperator, OpA, OpB)
2991 Возвращает &SubstrateOperator
```

<a id="sym-1334442"></a>

## UMaterialExpressionSubstrateAdd::UMaterialExpressionSubstrateAdd

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 2997 · function

```
UMaterialExpressionSubstrateAdd::UMaterialExpressionSubstrateAdd(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2997–3010

```
2998 Инициализирует — : Super(ObjectInitializer) , bUseParameterBlending(false)
3001 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators")) { } }
3006 Объявляет — static FConstructorStatics ConstructorStatics;
3007 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3008   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334443"></a>

## UMaterialExpressionSubstrateAdd::UMaterialExpressionSubstrateAdd::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3004 · function

```
UMaterialExpressionSubstrateAdd::UMaterialExpressionSubstrateAdd::FConstructorStatics::FConstructorStatics()
```

AST · строки 3004–3004

```
3004 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators"))
3004 Пустое тело функции.
```

<a id="sym-1334444"></a>

## UMaterialExpressionSubstrateAdd::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3013 · function

```
int32 UMaterialExpressionSubstrateAdd::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3013–3084

```
3015 Если (!A.GetTracedInput().Expression)
3017   Возвращает Compiler->Errorf(TEXT("Missing A input"))
3019 Если (!B.GetTracedInput().Expression)
3021   Возвращает Compiler->Errorf(TEXT("Missing B input"))
3024 Вызывает Compiler->SubstrateTreeStackPush(this, 0)
3025 Объявляет — int32 ACodeChunk = A.Compile(Compiler);
3026 Вызывает Compiler->SubstrateTreeStackPop()
3027 Вызывает Compiler->SubstrateTreeStackPush(this, 1)
3028 Объявляет — int32 BCodeChunk = B.Compile(Compiler);
3029 Вызывает Compiler->SubstrateTreeStackPop()
3031 Объявляет — int32 OutputCodeChunk = INDEX_NONE;
3032 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
3033 Если (SubstrateOperator.bUseParameterBlending)
3035   Объявляет — FSubstrateOperator* ABSDFOperator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.LeftIndex);
3036   Объявляет — FSubstrateOperator* BBSDFOperator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.RightIndex);
3037   Если (!ABSDFOperator || !BBSDFOperator)
3039     Возвращает Compiler->Errorf(TEXT("Missing input on add node."))
3041   Если (ACodeChunk == INDEX_NONE)
3043     Возвращает Compiler->Errorf(TEXT("A input graph could not be evaluated for parameter blending."))
3045   Если (BCodeChunk == INDEX_NONE)
3047     Возвращает Compiler->Errorf(TEXT("B input graph could not be evaluated for parameter blending."))
3050   Объявляет — const int32 ANormalMixCodeChunk = Compiler->SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk(ACodeChunk, BCodeChunk);
3053   Объявляет — const int32 NewNormalCodeChunk = SubstrateBlendNormal(Compiler, BBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, ABSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, ANormalMixCodeChunk);
3055   Объявляет — int32 NewTangentCodeChunk = INDEX_NONE;
3056   Если (ABSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE && BBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
3058     Записывает в NewTangentCodeChunk значение SubstrateBlendNormal(Compiler, BBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, ABSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, ANormalMixCodeChunk)
3060   Иначе
3060     Если (ABSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
3062       Записывает в NewTangentCodeChunk значение ABSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
3064     Иначе
3064       Если (BBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
3066         Записывает в NewTangentCodeChunk значение BBSDFOperator->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
3068   Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NewNormalCodeChunk, NewTangentCodeChunk);
3070   Записывает в OutputCodeChunk значение Compiler->SubstrateAddParameterBlending( ACodeChunk, BCodeChunk, ANormalMixCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), ABSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, BBSDFOperator->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, SubstrateOperator.bRootOfParameterBlendingSubTree ? &SubstrateOperator : nullptr)
3076   Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
3078 Иначе
3080   Записывает в OutputCodeChunk значение Compiler->SubstrateAdd(ACodeChunk, BCodeChunk, SubstrateOperator.Index, SubstrateOperator.MaxDistanceFromLeaves)
3083 Возвращает OutputCodeChunk
```

<a id="sym-1334445"></a>

## UMaterialExpressionSubstrateAdd::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3086 · function

```
void UMaterialExpressionSubstrateAdd::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3086–3096

```
3088 Если (bUseParameterBlending)
3090   Вызывает OutCaptions.Add(TEXT("Substrate Add (Parameter Blend)"))
3092 Иначе
3094   Вызывает OutCaptions.Add(TEXT("Substrate Add"))
```

<a id="sym-1334446"></a>

## UMaterialExpressionSubstrateAdd::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3098 · function

```
EMaterialValueType UMaterialExpressionSubstrateAdd::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3098–3101

```
3100 Возвращает MCT_Substrate
```

<a id="sym-1334447"></a>

## UMaterialExpressionSubstrateAdd::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3103 · function

```
EMaterialValueType UMaterialExpressionSubstrateAdd::GetInputValueType(int32 InputIndex)
```

AST · строки 3103–3106

```
3105 Возвращает MCT_Substrate
```

<a id="sym-1334448"></a>

## UMaterialExpressionSubstrateAdd::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3108 · function

```
bool UMaterialExpressionSubstrateAdd::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3108–3111

```
3110 Возвращает true
```

<a id="sym-1334449"></a>

## UMaterialExpressionSubstrateAdd::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3113 · function

```
void UMaterialExpressionSubstrateAdd::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 3113–3133

```
3115 Если (!SubstrateMaterialInfo.PushSubstrateTreeStack())
3117   Завершает вызов без значения
3120 Объявляет — FExpressionInput TracedInputA = A.GetTracedInput();
3121 Объявляет — FExpressionInput TracedInputB = B.GetTracedInput();
3122 Если (TracedInputA.Expression)
3124   Вызывает TracedInputA.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputA.OutputIndex)
3126 Если (TracedInputB.Expression)
3128   Вызывает TracedInputB.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputB.OutputIndex)
3130 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
3132 Вызывает SubstrateMaterialInfo.PopSubstrateTreeStack()
```

<a id="sym-1334450"></a>

## UMaterialExpressionSubstrateAdd::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3135 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateAdd::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 3135–3167

```
3138 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_ADD, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId(), bUseParameterBlending);
3139 Если (SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred())
3141   Возвращает &SubstrateOperator
3144 Объявляет — FExpressionInput TracedInputA = A.GetTracedInput();
3145 Объявляет — FExpressionInput TracedInputB = B.GetTracedInput();
3146 Объявляет — UMaterialExpression* ChildAExpression = TracedInputA.Expression;
3147 Объявляет — UMaterialExpression* ChildBExpression = TracedInputB.Expression;
3148 Объявляет — FSubstrateOperator* OpA = nullptr;
3149 Объявляет — FSubstrateOperator* OpB = nullptr;
3150 Если (ChildAExpression)
3152   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 0)
3153   Записывает в OpA значение ChildAExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputA.OutputIndex)
3154   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
3155   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.LeftIndex, OpA)
3157 Если (ChildBExpression)
3159   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 1)
3160   Записывает в OpB значение ChildBExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputB.OutputIndex)
3161   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
3162   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.RightIndex, OpB)
3164 Вызывает CombineFlagForParameterBlending(SubstrateOperator, OpA, OpB)
3166 Возвращает &SubstrateOperator
```

<a id="sym-1334451"></a>

## UMaterialExpressionSubstrateWeight::UMaterialExpressionSubstrateWeight

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3172 · function

```
UMaterialExpressionSubstrateWeight::UMaterialExpressionSubstrateWeight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3172–3184

```
3173 Инициализирует — : Super(ObjectInitializer)
3175 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators")) { } }
3180 Объявляет — static FConstructorStatics ConstructorStatics;
3181 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3182   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334452"></a>

## UMaterialExpressionSubstrateWeight::UMaterialExpressionSubstrateWeight::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3178 · function

```
UMaterialExpressionSubstrateWeight::UMaterialExpressionSubstrateWeight::FConstructorStatics::FConstructorStatics()
```

AST · строки 3178–3178

```
3178 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators"))
3178 Пустое тело функции.
```

<a id="sym-1334453"></a>

## UMaterialExpressionSubstrateWeight::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3187 · function

```
int32 UMaterialExpressionSubstrateWeight::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3187–3231

```
3189 Если (!A.GetTracedInput().Expression)
3191   Возвращает Compiler->Errorf(TEXT("Missing A input"))
3194 Вызывает Compiler->SubstrateTreeStackPush(this, 0)
3195 Объявляет — int32 ACodeChunk = A.Compile(Compiler);
3196 Вызывает Compiler->SubstrateTreeStackPop()
3197 Объявляет — int32 WeightCodeChunk = Weight.GetTracedInput().Expression ? Weight.Compile(Compiler) : Compiler->Constant(1.0f);
3199 Объявляет — int32 OutputCodeChunk = INDEX_NONE;
3200 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
3201 Если (SubstrateOperator.bUseParameterBlending)
3204   Объявляет — FSubstrateOperator* Operator = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.LeftIndex);
3205   Если (!Operator)
3207     Возвращает Compiler->Errorf(TEXT("Missing input on weight node."))
3209   Если (ACodeChunk == INDEX_NONE)
3211     Возвращает Compiler->Errorf(TEXT("A input graph could not be evaluated for parameter blending."))
3213   Если (WeightCodeChunk == INDEX_NONE)
3215     Возвращает Compiler->Errorf(TEXT("Weight input graph could not be evaluated for parameter blending."))
3218   Записывает в OutputCodeChunk значение Compiler->SubstrateWeightParameterBlending( ACodeChunk, WeightCodeChunk, SubstrateOperator.bRootOfParameterBlendingSubTree ? &SubstrateOperator : nullptr)
3223   Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение Operator->BSDFRegisteredSharedLocalBasis
3225 Иначе
3227   Записывает в OutputCodeChunk значение Compiler->SubstrateWeight(ACodeChunk, WeightCodeChunk, SubstrateOperator.Index, SubstrateOperator.MaxDistanceFromLeaves)
3230 Возвращает OutputCodeChunk
```

<a id="sym-1334454"></a>

## UMaterialExpressionSubstrateWeight::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3233 · function

```
void UMaterialExpressionSubstrateWeight::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3233–3236

```
3235 Вызывает OutCaptions.Add(TEXT("Substrate Coverage Weight"))
```

<a id="sym-1334455"></a>

## UMaterialExpressionSubstrateWeight::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3238 · function

```
EMaterialValueType UMaterialExpressionSubstrateWeight::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3238–3241

```
3240 Возвращает MCT_Substrate
```

<a id="sym-1334456"></a>

## UMaterialExpressionSubstrateWeight::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3243 · function

```
EMaterialValueType UMaterialExpressionSubstrateWeight::GetInputValueType(int32 InputIndex)
```

AST · строки 3243–3250

```
3245 Если (InputIndex == 0)
3247   Возвращает MCT_Substrate
3249 Возвращает MCT_Float1
```

<a id="sym-1334457"></a>

## UMaterialExpressionSubstrateWeight::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3252 · function

```
bool UMaterialExpressionSubstrateWeight::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3252–3255

```
3254 Возвращает true
```

<a id="sym-1334458"></a>

## UMaterialExpressionSubstrateWeight::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3257 · function

```
void UMaterialExpressionSubstrateWeight::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 3257–3272

```
3259 Если (!SubstrateMaterialInfo.PushSubstrateTreeStack())
3261   Завершает вызов без значения
3264 Объявляет — FExpressionInput TracedInputA = A.GetTracedInput();
3265 Если (TracedInputA.Expression)
3267   Вызывает TracedInputA.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputA.OutputIndex)
3269 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
3271 Вызывает SubstrateMaterialInfo.PopSubstrateTreeStack()
```

<a id="sym-1334459"></a>

## UMaterialExpressionSubstrateWeight::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3274 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateWeight::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 3274–3296

```
3277 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_WEIGHT, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
3278 Если (SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred())
3280   Возвращает &SubstrateOperator
3283 Объявляет — FExpressionInput TracedInputA = A.GetTracedInput();
3284 Объявляет — UMaterialExpression* ChildAExpression = TracedInputA.Expression;
3285 Объявляет — FSubstrateOperator* OpA = nullptr;
3286 Если (ChildAExpression)
3288   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 0)
3289   Записывает в OpA значение ChildAExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputA.OutputIndex)
3290   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
3291   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.LeftIndex, OpA)
3293 Вызывает CombineFlagForParameterBlending(SubstrateOperator, OpA)
3295 Возвращает &SubstrateOperator
```

<a id="sym-1334460"></a>

## UMaterialExpressionSubstrateSelect::UMaterialExpressionSubstrateSelect

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3301 · function

```
UMaterialExpressionSubstrateSelect::UMaterialExpressionSubstrateSelect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3301–3314

```
3302 Инициализирует — : Super(ObjectInitializer) , Threshold(0.5f)
3305 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators")) { } }
3310 Объявляет — static FConstructorStatics ConstructorStatics;
3311 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3312   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
```

<a id="sym-1334461"></a>

## UMaterialExpressionSubstrateSelect::UMaterialExpressionSubstrateSelect::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3308 · function

```
UMaterialExpressionSubstrateSelect::UMaterialExpressionSubstrateSelect::FConstructorStatics::FConstructorStatics()
```

AST · строки 3308–3308

```
3308 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Ops", "Substrate Operators"))
3308 Пустое тело функции.
```

<a id="sym-1334462"></a>

## UMaterialExpressionSubstrateSelect::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3317 · function

```
int32 UMaterialExpressionSubstrateSelect::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3317–3398

```
3319 Если (!A.GetTracedInput().Expression)
3321   Возвращает Compiler->Errorf(TEXT("Missing A input"))
3323 Если (!B.GetTracedInput().Expression)
3325   Возвращает Compiler->Errorf(TEXT("Missing B input"))
3328 Вызывает Compiler->SubstrateTreeStackPush(this, 0)
3329 Объявляет — int32 ACodeChunk = A.Compile(Compiler);
3330 Вызывает Compiler->SubstrateTreeStackPop()
3331 Вызывает Compiler->SubstrateTreeStackPush(this, 1)
3332 Объявляет — int32 BCodeChunk = B.Compile(Compiler);
3333 Вызывает Compiler->SubstrateTreeStackPop()
3336 Объявляет — int32 SelectValueCodeChunk = CompileWithDefaultFloat1(Compiler, SelectValue, 0.0f);
3337 Записывает в SelectValueCodeChunk значение Compiler->ValidCast(SelectValueCodeChunk, MCT_Float1)
3339 Объявляет — int32 ZeroCodeChunk = Compiler->Constant(0.0f);
3340 Объявляет — int32 OneCodeChunk = Compiler->Constant(1.0f);
3341 Объявляет — int32 ThresholdCodeChunk = Compiler->Constant(Threshold);
3342 Записывает в SelectValueCodeChunk значение Compiler->If(SelectValueCodeChunk, ThresholdCodeChunk, OneCodeChunk, ZeroCodeChunk, ZeroCodeChunk, ZeroCodeChunk)
3345 Объявляет — auto SubstrateSelectNormal = [&](int32 NormalA, int32 NormalB) { return Compiler->If(SelectValueCodeChunk, ZeroCodeChunk, NormalB, NormalA, NormalA, ZeroCodeChunk); };
3351 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
3352 Объявляет — FSubstrateOperator* OperatorA = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.LeftIndex);
3353 Объявляет — FSubstrateOperator* OperatorB = Compiler->SubstrateCompilationGetOperatorFromIndex(SubstrateOperator.RightIndex);
3355 Если (!OperatorA || !OperatorB)
3357   Объявляет — const FString ErroneousInput = (!OperatorA && !OperatorB) ? TEXT("A and B") : (!OperatorA ? TEXT("A") : TEXT("B"));
3358   Возвращает Compiler->Errorf(TEXT("Substrate Select node has invalid input %s."), *ErroneousInput)
3360 Если (OperatorA->BSDFRegisteredSharedLocalBasis.NormalCodeChunk == INDEX_NONE || OperatorB->BSDFRegisteredSharedLocalBasis.NormalCodeChunk == INDEX_NONE)
3362   Возвращает Compiler->Errorf(TEXT("Substrate Select node requires both inputs to have a valid local basis. Unlit BSDF does not register a local basis, so it cannot be used with the Select node."))
3365 Объявляет — const int32 NewNormalCodeChunk = SubstrateSelectNormal( OperatorA->BSDFRegisteredSharedLocalBasis.NormalCodeChunk, OperatorB->BSDFRegisteredSharedLocalBasis.NormalCodeChunk);
3367 Объявляет — int32 NewTangentCodeChunk = INDEX_NONE;
3368 Если (OperatorA->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE && OperatorB->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
3370   Записывает в NewTangentCodeChunk значение SubstrateSelectNormal(OperatorB->BSDFRegisteredSharedLocalBasis.TangentCodeChunk, OperatorA->BSDFRegisteredSharedLocalBasis.TangentCodeChunk)
3372 Иначе
3372   Если (OperatorA->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
3374     Записывает в NewTangentCodeChunk значение OperatorA->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
3376   Иначе
3376     Если (OperatorB->BSDFRegisteredSharedLocalBasis.TangentCodeChunk != INDEX_NONE)
3378       Записывает в NewTangentCodeChunk значение OperatorB->BSDFRegisteredSharedLocalBasis.TangentCodeChunk
3380 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NewNormalCodeChunk, NewTangentCodeChunk);
3382 Объявляет — int32 OutputCodeChunk = INDEX_NONE;
3383 Если (SubstrateOperator.bUseParameterBlending)
3385   Записывает в OutputCodeChunk значение Compiler->SubstrateSelectParameterBlending(ACodeChunk, BCodeChunk, SelectValueCodeChunk, Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis), SubstrateOperator.bRootOfParameterBlendingSubTree ? &SubstrateOperator : nullptr)
3389 Иначе
3391   Вызывает Compiler->Errorf(TEXT("The Select node can only use parameter blending to only select between one of two BSDF."))
3395 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
3397 Возвращает OutputCodeChunk
```

<a id="sym-1334463"></a>

## UMaterialExpressionSubstrateSelect::Compile::__anonc15784a50302

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3346 · function

```
UMaterialExpressionSubstrateSelect::Compile::__anonc15784a50302(int32 NormalA, int32 NormalB)
```

Лямбда AST · строки 3346–3348

```
3345 Захват лямбды — [&]
3347 Возвращает Compiler->If(SelectValueCodeChunk, ZeroCodeChunk, NormalB, NormalA, NormalA, ZeroCodeChunk)
```

<a id="sym-1334464"></a>

## UMaterialExpressionSubstrateSelect::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3400 · function

```
void UMaterialExpressionSubstrateSelect::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3400–3410

```
3402 Если (bUseParameterBlending)
3404   Вызывает OutCaptions.Add(TEXT("Substrate Select (Parameter Blend)"))
3406 Иначе
3408   Вызывает OutCaptions.Add(TEXT("Substrate Select"))
```

<a id="sym-1334465"></a>

## UMaterialExpressionSubstrateSelect::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3412 · function

```
EMaterialValueType UMaterialExpressionSubstrateSelect::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3412–3415

```
3414 Возвращает MCT_Substrate
```

<a id="sym-1334466"></a>

## UMaterialExpressionSubstrateSelect::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3417 · function

```
EMaterialValueType UMaterialExpressionSubstrateSelect::GetInputValueType(int32 InputIndex)
```

AST · строки 3417–3424

```
3419 Если (InputIndex == 2)
3421   Возвращает MCT_Float1
3423 Возвращает MCT_Substrate
```

<a id="sym-1334467"></a>

## UMaterialExpressionSubstrateSelect::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3426 · function

```
bool UMaterialExpressionSubstrateSelect::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3426–3429

```
3428 Возвращает true
```

<a id="sym-1334468"></a>

## UMaterialExpressionSubstrateSelect::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3431 · function

```
void UMaterialExpressionSubstrateSelect::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 3431–3451

```
3433 Если (!SubstrateMaterialInfo.PushSubstrateTreeStack())
3435   Завершает вызов без значения
3438 Объявляет — FExpressionInput TracedInputA = A.GetTracedInput();
3439 Объявляет — FExpressionInput TracedInputB = B.GetTracedInput();
3440 Если (TracedInputA.Expression)
3442   Вызывает TracedInputA.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputA.OutputIndex)
3444 Если (TracedInputB.Expression)
3446   Вызывает TracedInputB.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, TracedInputB.OutputIndex)
3448 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
3450 Вызывает SubstrateMaterialInfo.PopSubstrateTreeStack()
```

<a id="sym-1334469"></a>

## UMaterialExpressionSubstrateSelect::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3453 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateSelect::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 3453–3487

```
3456 Объявляет — FSubstrateOperator& SubstrateOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_SELECT, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), this->MaterialExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId(), bUseParameterBlending);
3457 Если (SubstrateTranslatorData.GetSubstrateTreeOutOfStackDepthOccurred())
3459   Возвращает &SubstrateOperator
3462 Объявляет — FExpressionInput TracedInputA = A.GetTracedInput();
3463 Объявляет — FExpressionInput TracedInputB = B.GetTracedInput();
3464 Объявляет — UMaterialExpression* ChildAExpression = TracedInputA.Expression;
3465 Объявляет — UMaterialExpression* ChildBExpression = TracedInputB.Expression;
3466 Объявляет — FSubstrateOperator* OpA = nullptr;
3467 Объявляет — FSubstrateOperator* OpB = nullptr;
3468 Если (ChildAExpression)
3470   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 0)
3471   Записывает в OpA значение ChildAExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputA.OutputIndex)
3472   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
3473   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.LeftIndex, OpA)
3475 Если (ChildBExpression)
3477   Вызывает SubstrateTranslatorData.SubstrateTreeStackPush(this, 1)
3478   Записывает в OpB значение ChildBExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, this, TracedInputB.OutputIndex)
3479   Вызывает SubstrateTranslatorData.SubstrateTreeStackPop()
3480   Вызывает AssignOperatorIndexIfNotNull(SubstrateOperator.RightIndex, OpB)
3484 Вызывает CombineFlagForParameterBlending(SubstrateOperator, OpA, OpB)
3486 Возвращает &SubstrateOperator
```

<a id="sym-1334470"></a>

## UMaterialExpressionSubstrateUtilityBase::UMaterialExpressionSubstrateUtilityBase

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3492 · function

```
UMaterialExpressionSubstrateUtilityBase::UMaterialExpressionSubstrateUtilityBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3492–3495

```
3493 Инициализирует — : Super(ObjectInitializer)
3494 Пустое тело функции.
```

<a id="sym-1334471"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::UMaterialExpressionSubstrateTransmittanceToMFP

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3497 · function

```
UMaterialExpressionSubstrateTransmittanceToMFP::UMaterialExpressionSubstrateTransmittanceToMFP(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3497–3515

```
3498 Инициализирует — : Super(ObjectInitializer)
3500 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers")) { } }
3505 Объявляет — static FConstructorStatics ConstructorStatics;
3506 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3507   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
3509   Записывает в bShowOutputNameOnPin значение true
3511   Вызывает Outputs.Reset()
3512   Вызывает Outputs.Add(FExpressionOutput(TEXT("MFP")))
3513   Вызывает Outputs.Add(FExpressionOutput(TEXT("Thickness")))
```

<a id="sym-1334472"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::UMaterialExpressionSubstrateTransmittanceToMFP::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3503 · function

```
UMaterialExpressionSubstrateTransmittanceToMFP::UMaterialExpressionSubstrateTransmittanceToMFP::FConstructorStatics::FConstructorStatics()
```

AST · строки 3503–3503

```
3503 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers"))
3503 Пустое тело функции.
```

<a id="sym-1334473"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3518 · function

```
int32 UMaterialExpressionSubstrateTransmittanceToMFP::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3518–3534

```
3520 Объявляет — int32 TransmittanceColorCodeChunk = TransmittanceColor.GetTracedInput().Expression ? TransmittanceColor.Compile(Compiler) : Compiler->Constant(0.5f);
3521 Объявляет — int32 ThicknessCodeChunk = Thickness.GetTracedInput().Expression ? Thickness.Compile(Compiler) : Compiler->Constant(SUBSTRATE_LAYER_DEFAULT_THICKNESS_CM);
3522 Если (TransmittanceColorCodeChunk == INDEX_NONE)
3524   Возвращает Compiler->Errorf(TEXT("TransmittanceColor input graph could not be evaluated for TransmittanceToMFP."))
3526 Если (ThicknessCodeChunk == INDEX_NONE)
3528   Возвращает Compiler->Errorf(TEXT("ThicknessCodeChunk input graph could not be evaluated for TransmittanceToMFP."))
3530 Возвращает Compiler->SubstrateTransmittanceToMFP( TransmittanceColorCodeChunk, ThicknessCodeChunk, OutputIndex)
```

<a id="sym-1334474"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3536 · function

```
void UMaterialExpressionSubstrateTransmittanceToMFP::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3536–3539

```
3538 Вызывает OutCaptions.Add(TEXT("Substrate Transmittance-To-MeanFreePath"))
```

<a id="sym-1334475"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3541 · function

```
EMaterialValueType UMaterialExpressionSubstrateTransmittanceToMFP::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3541–3553

```
3543 Выбор ветви — switch (OutputIndex)
3545   Ветка 0
3546     Возвращает MCT_Float3
3547   Ветка 1
3548     Возвращает MCT_Float1
3551 Вызывает check(false)
3552 Возвращает MCT_Float1
```

<a id="sym-1334476"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3555 · function

```
EMaterialValueType UMaterialExpressionSubstrateTransmittanceToMFP::GetInputValueType(int32 InputIndex)
```

AST · строки 3555–3567

```
3557 Выбор ветви — switch (InputIndex)
3559   Ветка 0
3560     Возвращает MCT_Float3
3561   Ветка 1
3562     Возвращает MCT_Float1
3565 Вызывает check(false)
3566 Возвращает MCT_Float1
```

<a id="sym-1334477"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3568 · function

```
void UMaterialExpressionSubstrateTransmittanceToMFP::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 3568–3594

```
3570 Если (InputIndex != INDEX_NONE)
3572   Выбор ветви — switch (InputIndex)
3574     Ветка 0
3575       Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("TransMFPNodeI0", "The colored transmittance for a view perpendicular to the surface. The transmittance for other view orientations will automatically be deduced according to surface thickness.")).ToString(), 80, OutToolTip)
3576       Выходит из ближайшего цикла или switch — break;
3577     Ветка 1
3578       Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("TransMFPNodeI1", "The thickness (in centimeter) at which the desired colored transmittance is reached. Default thickness: 0.01cm. Another use case example: this node output called thickness can be modulated before it is plugged in a slab node.this can be used to achieve simple scattering/transmittance variation of the same material.")).ToString(), 80, OutToolTip)
3579       Выходит из ближайшего цикла или switch — break;
3582 Иначе
3582   Если (OutputIndex != INDEX_NONE)
3584     Выбор ветви — switch (OutputIndex)
3586       Ветка 0
3587         Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("TransMFPNodeO0", "The Mean Free Path defining the participating media constituting the slab of material (unit = centimeters).")).ToString(), 80, OutToolTip)
3588         Выходит из ближайшего цикла или switch — break;
3589       Ветка 1
3590         Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("TransMFPNodeO1", "The thickness of the slab of material (unit = centimeters).")).ToString(), 80, OutToolTip)
3591         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334478"></a>

## UMaterialExpressionSubstrateTransmittanceToMFP::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3596 · function

```
void UMaterialExpressionSubstrateTransmittanceToMFP::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3596–3601

```
3598 Вызывает OutToolTip.Add(FText(LOCTEXT("TransMFPNodeTT0", "Convert a transmittance color corresponding to a slab of participating media viewed perpendicularly to its surface.")).ToString())
3599 Вызывает OutToolTip.Add(FText(LOCTEXT("TransMFPNodeTT1", "This node directly maps to the Slab MFP input. It is recommended to use it when specifying the colored transmittance of a top layer slab.")).ToString())
3600 Вызывает OutToolTip.Add(FText(LOCTEXT("TransMFPNodeTT2", "For Subsurface scattering, you might prefer to specify the MFP(light mean free path) as world space centimeter directly.")).ToString())
```

<a id="sym-1334479"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3604 · function

```
UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3604–3622

```
3605 Инициализирует — : Super(ObjectInitializer)
3607 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers")) { } }
3612 Объявляет — static FConstructorStatics ConstructorStatics;
3613 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3614   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
3616   Записывает в bShowOutputNameOnPin значение true
3618   Вызывает Outputs.Reset()
3619   Вызывает Outputs.Add(FExpressionOutput(TEXT("DiffuseAlbedo")))
3620   Вызывает Outputs.Add(FExpressionOutput(TEXT("F0")))
```

<a id="sym-1334480"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3610 · function

```
UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::FConstructorStatics::FConstructorStatics()
```

AST · строки 3610–3610

```
3610 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers"))
3610 Пустое тело функции.
```

<a id="sym-1334481"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3625 · function

```
int32 UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3625–3647

```
3627 Объявляет — int32 BaseColorCodeChunk = BaseColor.GetTracedInput().Expression ? BaseColor.Compile(Compiler) : Compiler->Constant(0.18f);
3628 Объявляет — int32 SpecularCodeChunk = Specular.GetTracedInput().Expression ? Specular.Compile(Compiler) : Compiler->Constant(0.5f);
3629 Объявляет — int32 MetallicCodeChunk = Metallic.GetTracedInput().Expression ? Metallic.Compile(Compiler) : Compiler->Constant(0.0f);
3630 Если (BaseColorCodeChunk == INDEX_NONE)
3632   Возвращает Compiler->Errorf(TEXT("BaseColor input graph could not be evaluated for MetalnessToDiffuseAlbedoF0."))
3634 Если (SpecularCodeChunk == INDEX_NONE)
3636   Возвращает Compiler->Errorf(TEXT("Specular input graph could not be evaluated for MetalnessToDiffuseAlbedoF0."))
3638 Если (MetallicCodeChunk == INDEX_NONE)
3640   Возвращает Compiler->Errorf(TEXT("Metallic input graph could not be evaluated for MetalnessToDiffuseAlbedoF0."))
3642 Возвращает Compiler->SubstrateMetalnessToDiffuseAlbedoF0( BaseColorCodeChunk, SpecularCodeChunk, MetallicCodeChunk, OutputIndex)
```

<a id="sym-1334482"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3649 · function

```
void UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3649–3652

```
3651 Вызывает OutCaptions.Add(TEXT("Substrate Metalness-To-DiffuseAlbedo-F0"))
```

<a id="sym-1334483"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3654 · function

```
EMaterialValueType UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3654–3666

```
3656 Выбор ветви — switch (OutputIndex)
3658   Ветка 0
3659     Возвращает MCT_Float3
3660   Ветка 1
3661     Возвращает MCT_Float3
3664 Вызывает check(false)
3665 Возвращает MCT_Float1
```

<a id="sym-1334484"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3668 · function

```
EMaterialValueType UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetInputValueType(int32 InputIndex)
```

AST · строки 3668–3674

```
3670 Если (InputIndex == 0)
3670   Возвращает MCT_Float3
3671 Если (InputIndex == 1)
3671   Возвращает MCT_Float1
3672 Если (InputIndex == 2)
3672   Возвращает MCT_Float1
3673 Возвращает MCT_Float1
```

<a id="sym-1334485"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3676 · function

```
void UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 3676–3684

```
3678 Выбор ветви — switch (OutputIndex)
3680   Ветка 1
3680     Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("MetalnessNodeO0", "Defines the overall color of the Material. (type = float3, unit = unitless, defaults to 0.18)")).ToString(), 80, OutToolTip)
3680     Выходит из ближайшего цикла или switch — break;
3681   Ветка 2
3681     Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("MetalnessNodeO1", "Controls how \"metal-like\" your surface looks like. 0 means dielectric, 1 means conductor (type = float, unit = unitless, defaults to 0)")).ToString(), 80, OutToolTip)
3681     Выходит из ближайшего цикла или switch — break;
3682   Ветка 3
3682     Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("MetalnessNodeO2", "Used to scale the current amount of specularity on non-metallic surfaces and is a value between 0 and 1 (type = float, unit = unitless, defaults to plastic 0.5)")).ToString(), 80, OutToolTip)
3682     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334486"></a>

## UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3686 · function

```
void UMaterialExpressionSubstrateMetalnessToDiffuseAlbedoF0::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3686–3690

```
3688 Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("MetalnessNodeTT0", "Convert a metalness parameterization (BaseColor/Specular/Metallic) into DiffuseAlbedo/F0 parameterization.")).ToString(), 80, OutToolTip)
```

<a id="sym-1334487"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::UMaterialExpressionSubstrateHazinessToSecondaryRoughness

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3695 · function

```
UMaterialExpressionSubstrateHazinessToSecondaryRoughness::UMaterialExpressionSubstrateHazinessToSecondaryRoughness(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3695–3713

```
3696 Инициализирует — : Super(ObjectInitializer)
3698 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers")) { } }
3703 Объявляет — static FConstructorStatics ConstructorStatics;
3704 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3705   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
3707   Записывает в bShowOutputNameOnPin значение true
3709   Вызывает Outputs.Reset()
3710   Вызывает Outputs.Add(FExpressionOutput(TEXT("Second Roughness")))
3711   Вызывает Outputs.Add(FExpressionOutput(TEXT("Second Roughness Weight")))
```

<a id="sym-1334488"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::UMaterialExpressionSubstrateHazinessToSecondaryRoughness::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3701 · function

```
UMaterialExpressionSubstrateHazinessToSecondaryRoughness::UMaterialExpressionSubstrateHazinessToSecondaryRoughness::FConstructorStatics::FConstructorStatics()
```

AST · строки 3701–3701

```
3701 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers"))
3701 Пустое тело функции.
```

<a id="sym-1334489"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3716 · function

```
int32 UMaterialExpressionSubstrateHazinessToSecondaryRoughness::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3716–3732

```
3718 Объявляет — int32 BaseRoughnessCodeChunk = BaseRoughness.GetTracedInput().Expression ? BaseRoughness.Compile(Compiler) : Compiler->Constant(0.1f);
3719 Объявляет — int32 HazinessCodeChunk = Haziness.GetTracedInput().Expression ? Haziness.Compile(Compiler) : Compiler->Constant(0.5f);
3720 Если (BaseRoughnessCodeChunk == INDEX_NONE)
3722   Возвращает Compiler->Errorf(TEXT("BaseRoughness input graph could not be evaluated for HazinessToSecondaryRoughness."))
3724 Если (HazinessCodeChunk == INDEX_NONE)
3726   Возвращает Compiler->Errorf(TEXT("Haziness input graph could not be evaluated for HazinessToSecondaryRoughness."))
3728 Возвращает Compiler->SubstrateHazinessToSecondaryRoughness( BaseRoughnessCodeChunk, HazinessCodeChunk, OutputIndex)
```

<a id="sym-1334490"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3734 · function

```
void UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3734–3737

```
3736 Вызывает OutCaptions.Add(TEXT("Substrate Haziness-To-Secondary-Roughness"))
```

<a id="sym-1334491"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3739 · function

```
EMaterialValueType UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3739–3751

```
3741 Выбор ветви — switch (OutputIndex)
3743   Ветка 0
3744     Возвращает MCT_Float1
3745   Ветка 1
3746     Возвращает MCT_Float1
3749 Вызывает check(false)
3750 Возвращает MCT_Float1
```

<a id="sym-1334492"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3753 · function

```
EMaterialValueType UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetInputValueType(int32 InputIndex)
```

AST · строки 3753–3765

```
3755 Выбор ветви — switch (InputIndex)
3757   Ветка 0
3758     Возвращает MCT_Float1
3759   Ветка 1
3760     Возвращает MCT_Float1
3763 Вызывает check(false)
3764 Возвращает MCT_Float1
```

<a id="sym-1334493"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3766 · function

```
void UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 3766–3792

```
3768 Если (InputIndex != INDEX_NONE)
3770   Выбор ветви — switch (InputIndex)
3772     Ветка 0
3773       Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("HazinessNodeI0", "The base roughness of the surface. It represented the smoothest part of the reflection.")).ToString(), 80, OutToolTip)
3774       Выходит из ближайшего цикла или switch — break;
3775     Ветка 1
3776       Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("HazinessNodeI1", "Haziness represent the amount of irregularity of the surface. A high value will lead to a second rough specular lobe causing the surface too look `milky`.")).ToString(), 80, OutToolTip)
3777       Выходит из ближайшего цикла или switch — break;
3780 Иначе
3780   Если (OutputIndex != INDEX_NONE)
3782     Выбор ветви — switch (OutputIndex)
3784       Ветка 0
3785         Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("HazinessNodeO0", "The roughness of the second lobe.")).ToString(), 80, OutToolTip)
3786         Выходит из ближайшего цикла или switch — break;
3787       Ветка 1
3788         Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("HazinessNodeO1", "The weight of the secondary specular lobe, while the primary specular lobe will have a weight of (1 - SecondRoughnessWeight).")).ToString(), 80, OutToolTip)
3789         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1334494"></a>

## UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3794 · function

```
void UMaterialExpressionSubstrateHazinessToSecondaryRoughness::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3794–3798

```
3796 Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("HazinessNodeTT0", "Compute a second specular lobe roughness from a base surface roughness and haziness. This parameterisation ensure that the haziness makes physically and is perceptually easy to author.")).ToString(), 80, OutToolTip)
```

<a id="sym-1334495"></a>

## UMaterialExpressionSubstrateThinFilm::UMaterialExpressionSubstrateThinFilm

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3803 · function

```
UMaterialExpressionSubstrateThinFilm::UMaterialExpressionSubstrateThinFilm(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3803–3821

```
3804 Инициализирует — : Super(ObjectInitializer)
3806 Операция — struct FConstructorStatics { FText NAME_Substrate; FConstructorStatics() : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers")) { } }
3811 Объявляет — static FConstructorStatics ConstructorStatics;
3812 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3813   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Substrate)
3816 Записывает в bShowOutputNameOnPin значение true
3818 Вызывает Outputs.Reset()
3819 Вызывает Outputs.Add(FExpressionOutput(TEXT("Specular Color")))
3820 Вызывает Outputs.Add(FExpressionOutput(TEXT("Edge Specular Color")))
```

<a id="sym-1334496"></a>

## UMaterialExpressionSubstrateThinFilm::UMaterialExpressionSubstrateThinFilm::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3809 · function

```
UMaterialExpressionSubstrateThinFilm::UMaterialExpressionSubstrateThinFilm::FConstructorStatics::FConstructorStatics()
```

AST · строки 3809–3809

```
3809 Инициализирует — : NAME_Substrate(LOCTEXT("Substrate Helpers", "Substrate Helpers"))
3809 Пустое тело функции.
```

<a id="sym-1334497"></a>

## UMaterialExpressionSubstrateThinFilm::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3824 · function

```
int32 UMaterialExpressionSubstrateThinFilm::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3824–3856

```
3826 Объявляет — int32 NormalCodeChunk = CompileWithDefaultNormalWS(Compiler, Normal);
3828 Объявляет — int32 F0CodeChunk = F0.GetTracedInput().Expression ? F0.Compile(Compiler) : Compiler->Constant3(0.04f, 0.04f, 0.04f);
3829 Объявляет — int32 F90CodeChunk = F90.GetTracedInput().Expression ? F90.Compile(Compiler) : Compiler->Constant3(1.0f, 1.0f, 1.0f);
3831 Объявляет — int32 ThicknessCodeChunk = Thickness.GetTracedInput().Expression ? Thickness.Compile(Compiler) : Compiler->Constant(1.0f);
3832 Объявляет — int32 IORCodeChunk = IOR.GetTracedInput().Expression ? IOR.Compile(Compiler) : Compiler->Constant(1.44f);
3834 Если (NormalCodeChunk == INDEX_NONE)
3836   Возвращает Compiler->Errorf(TEXT("NormalCode input graph could not be evaluated for ThinFilm."))
3838 Если (F0CodeChunk == INDEX_NONE)
3840   Возвращает Compiler->Errorf(TEXT("F0 input graph could not be evaluated for ThinFilm."))
3842 Если (F90CodeChunk == INDEX_NONE)
3844   Возвращает Compiler->Errorf(TEXT("F90 input graph could not be evaluated for ThinFilm."))
3846 Если (ThicknessCodeChunk == INDEX_NONE)
3848   Возвращает Compiler->Errorf(TEXT("Thickness input graph could not be evaluated for ThinFilm."))
3850 Если (IORCodeChunk == INDEX_NONE)
3852   Возвращает Compiler->Errorf(TEXT("IOR input graph could not be evaluated for ThinFilm."))
3855 Возвращает Compiler->SubstrateThinFilm(NormalCodeChunk, F0CodeChunk, F90CodeChunk, ThicknessCodeChunk, IORCodeChunk, OutputIndex)
```

<a id="sym-1334498"></a>

## UMaterialExpressionSubstrateThinFilm::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3858 · function

```
void UMaterialExpressionSubstrateThinFilm::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3858–3861

```
3860 Вызывает OutCaptions.Add(TEXT("Substrate Thin-Film"))
```

<a id="sym-1334499"></a>

## UMaterialExpressionSubstrateThinFilm::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3863 · function

```
EMaterialValueType UMaterialExpressionSubstrateThinFilm::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3863–3875

```
3865 Выбор ветви — switch (OutputIndex)
3867   Ветка 0
3868     Возвращает MCT_Float3
3869   Ветка 1
3870     Возвращает MCT_Float3
3873 Вызывает check(false)
3874 Возвращает MCT_Float1
```

<a id="sym-1334500"></a>

## UMaterialExpressionSubstrateThinFilm::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3877 · function

```
EMaterialValueType UMaterialExpressionSubstrateThinFilm::GetInputValueType(int32 InputIndex)
```

AST · строки 3877–3887

```
3879 Если (InputIndex == 0)
3879   Возвращает MCT_Float3
3880 Если (InputIndex == 1)
3880   Возвращает MCT_Float3
3881 Если (InputIndex == 2)
3881   Возвращает MCT_Float3
3882 Если (InputIndex == 3)
3882   Возвращает MCT_Float1
3883 Если (InputIndex == 4)
3883   Возвращает MCT_Float1
3885 Вызывает check(false)
3886 Возвращает MCT_Float1
```

<a id="sym-1334501"></a>

## UMaterialExpressionSubstrateThinFilm::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3888 · function

```
void UMaterialExpressionSubstrateThinFilm::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 3888–3906

```
3890 Если (OutputIndex != INDEX_NONE)
3892   Выбор ветви — switch (OutputIndex)
3894     Ветка 0
3895       Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("ThinFilmNodeO0", "F0 accounting for thin film interferences. This is percentage of light reflected as specular from a surface when the view is perpendicular to the surface. (type = float3, unit = unitless, defaults to plastic 0.04)")).ToString(), 80, OutToolTip)
3896       Выходит из ближайшего цикла или switch — break;
3897     Ветка 1
3898       Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("ThinFilmNodeO1", "F90 accounting for thin film interferences. the percentage of light reflected as specular from a surface when the view is tangent to the surface. (type = float3, unit = unitless, defaults to 1.0f).")).ToString(), 80, OutToolTip)
3899       Выходит из ближайшего цикла или switch — break;
3901   Завершает вызов без значения
3905 Вызывает Super::GetConnectorToolTip(InputIndex, OutputIndex, OutToolTip)
```

<a id="sym-1334502"></a>

## UMaterialExpressionSubstrateThinFilm::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3908 · function

```
void UMaterialExpressionSubstrateThinFilm::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3908–3911

```
3910 Вызывает ConvertToMultilineToolTip(FText(LOCTEXT("ThinFilmNodeTT0", "Compute the resulting material specular parameter F0 and F90 according to input surface properties as well as the thin film parameters.")).ToString(), 80, OutToolTip)
```

<a id="sym-1334503"></a>

## GetConnectedMaterialAttributesInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3916 · function

```
uint64 GetConnectedMaterialAttributesInputs(const UMaterial * InMaterial)
```

AST · строки 3916–3920

```
3918 Если (!InMaterial)
3918   Возвращает 0
3919 Возвращает FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask(InMaterial->GetExpressions())
```

<a id="sym-1334504"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::UMaterialExpressionSubstrateConvertMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3923 · function

```
UMaterialExpressionSubstrateConvertMaterialAttributes::UMaterialExpressionSubstrateConvertMaterialAttributes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3923–3941

```
3924 Инициализирует — : Super(ObjectInitializer)
3926 Операция — struct FConstructorStatics { FText NAME_Strata; FConstructorStatics() : NAME_Strata(LOCTEXT("Substrate Conversion", "Substrate Conversion")) { } }
3931 Объявляет — static FConstructorStatics ConstructorStatics;
3932 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3933   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Strata)
3936 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3937   Вызывает Outputs.Reset()
3938   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
3939   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1334505"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::UMaterialExpressionSubstrateConvertMaterialAttributes::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3929 · function

```
UMaterialExpressionSubstrateConvertMaterialAttributes::UMaterialExpressionSubstrateConvertMaterialAttributes::FConstructorStatics::FConstructorStatics()
```

AST · строки 3929–3929

```
3929 Инициализирует — : NAME_Strata(LOCTEXT("Substrate Conversion", "Substrate Conversion"))
3929 Пустое тело функции.
```

<a id="sym-1334506"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3944 · function

```
FExpressionInput * UMaterialExpressionSubstrateConvertMaterialAttributes::GetInput(int32 InputIndex)
```

AST · строки 3944–3955

```
3946 Выбор ветви — switch (InputIndex)
3948   Ветка 0
3948     Возвращает &MaterialAttributes
3949   Ветка 1
3949     Возвращает &WaterScatteringCoefficients
3950   Ветка 2
3950     Возвращает &WaterAbsorptionCoefficients
3951   Ветка 3
3951     Возвращает &WaterPhaseG
3952   Ветка 4
3952     Возвращает &ColorScaleBehindWater
3953   Ветка default
3953     Возвращает nullptr
```

<a id="sym-1334507"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::CompileCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 3957 · function

```
int32 UMaterialExpressionSubstrateConvertMaterialAttributes::CompileCommon(class FMaterialCompiler * Compiler,int32 OutputIndex,const uint64 CachedConnectedMaterialAttributesInputs,FMaterialAttributesInput & MaterialAttributes,enum EMaterialShadingModel ShadingModelOverride,FExpressionInput & WaterScatteringCoefficients,FExpressionInput & WaterAbsorptionCoefficients,FExpressionInput & WaterPhaseG,FExpressionInput & ColorScaleBehindWater,const bool bHasSSS,USubsurfaceProfile * SSSProfile,FExpressionInput & ClearCoatNormal,FExpressionInput & CustomTangent)
```

AST · строки 3957–4156

```
3963 Объявляет — static const FGuid ClearCoatBottomNormalGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("ClearCoatBottomNormal"));
3964 Объявляет — static const FGuid CustomEyeTangentGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("CustomEyeTangent"));
3965 Объявляет — static const FGuid TransmittanceColorGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("TransmittanceColor"));
3966 Объявляет — static const FGuid ThinTranslucentSurfaceCoverageGuid = FMaterialAttributeDefinitionMap::GetCustomAttributeID(TEXT("ThinTranslucentSurfaceCoverage"));
3968 Если (OutputIndex != 0)
3970   Возвращает Compiler->Error(TEXT("Output pin index error"))
3976 Объявляет — const bool bHasAnisotropy = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, MP_Anisotropy);
3979 Объявляет — int32 NormalCodeChunk = MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Normal));
3980 Записывает в NormalCodeChunk значение Compiler->ForceCast(NormalCodeChunk, MCT_Float3, MFCF_ExactMatch | MFCF_ReplicateValue)
3987 Если (NormalCodeChunk == INDEX_NONE)
3989   Записывает в NormalCodeChunk значение Compiler->VertexNormal()
3991 Записывает в NormalCodeChunk значение Compiler->TransformNormalFromRequestedBasisToWorld(NormalCodeChunk)
3993 Объявляет — int32 TangentCodeChunk = INDEX_NONE;
3994 Если (bHasAnisotropy)
3996   Записывает в TangentCodeChunk значение MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Tangent))
3997   Записывает в TangentCodeChunk значение Compiler->ForceCast(TangentCodeChunk, MCT_Float3, MFCF_ExactMatch | MFCF_ReplicateValue)
3998   Если (TangentCodeChunk == INDEX_NONE)
4000     Записывает в TangentCodeChunk значение Compiler->VertexTangent()
4002   Записывает в TangentCodeChunk значение Compiler->TransformNormalFromRequestedBasisToWorld(TangentCodeChunk)
4004 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk, TangentCodeChunk);
4005 Объявляет — const FString BasisIndexMacro = Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis);
4007 Объявляет — const bool bHasCoatNormal = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, ClearCoatBottomNormalGuid);
4009 Объявляет — int32 ClearCoat_NormalCodeChunk = INDEX_NONE;
4010 Объявляет — int32 ClearCoat_TangentCodeChunk = INDEX_NONE;
4011 Объявляет — FString ClearCoat_BasisIndexMacro;
4012 Объявляет — FSubstrateRegisteredSharedLocalBasis ClearCoat_NewRegisteredSharedLocalBasis;
4013 Если (bHasCoatNormal)
4015   Записывает в ClearCoat_NormalCodeChunk значение MaterialAttributes.CompileWithDefault(Compiler, ClearCoatBottomNormalGuid)
4016   Записывает в ClearCoat_TangentCodeChunk значение TangentCodeChunk
4017   Записывает в ClearCoat_NewRegisteredSharedLocalBasis значение SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, ClearCoat_NormalCodeChunk, ClearCoat_TangentCodeChunk)
4018   Записывает в ClearCoat_BasisIndexMacro значение Compiler->GetSubstrateSharedLocalBasisIndexMacro(ClearCoat_NewRegisteredSharedLocalBasis)
4020 Иначе
4020   Если (ClearCoatNormal.IsConnected())
4022     Записывает в ClearCoat_NormalCodeChunk значение CompileWithDefaultNormalWS(Compiler, ClearCoatNormal)
4023     Записывает в ClearCoat_TangentCodeChunk значение TangentCodeChunk
4024     Записывает в ClearCoat_NewRegisteredSharedLocalBasis значение SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, ClearCoat_NormalCodeChunk, ClearCoat_TangentCodeChunk)
4025     Записывает в ClearCoat_BasisIndexMacro значение Compiler->GetSubstrateSharedLocalBasisIndexMacro(ClearCoat_NewRegisteredSharedLocalBasis)
4027   Иначе
4029     Записывает в ClearCoat_NormalCodeChunk значение NormalCodeChunk
4030     Записывает в ClearCoat_TangentCodeChunk значение TangentCodeChunk
4031     Записывает в ClearCoat_NewRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
4032     Записывает в ClearCoat_BasisIndexMacro значение BasisIndexMacro
4036 Объявляет — int32 CustomTangent_TangentCodeChunk = INDEX_NONE;
4037 Объявляет — const bool bHasCustomTangent = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, CustomEyeTangentGuid);
4038 Если (bHasCustomTangent)
4041   Записывает в CustomTangent_TangentCodeChunk значение MaterialAttributes.CompileWithDefault(Compiler, CustomEyeTangentGuid)
4042   Если (CustomTangent_TangentCodeChunk == INDEX_NONE)
4045     Записывает в CustomTangent_TangentCodeChunk значение Compiler->VertexNormal()
4048 Иначе
4048   Если (CustomTangent.IsConnected())
4051     Записывает в CustomTangent_TangentCodeChunk значение CompileWithDefaultNormalWS(Compiler, CustomTangent, false /*bConvertToRequestedSpace*/)
4053   Иначе
4055     Записывает в CustomTangent_TangentCodeChunk значение NormalCodeChunk
4060 Объявляет — int32 SSSProfileCodeChunk = INDEX_NONE;
4061 Если (bHasSSS && SSSProfile)
4063   Записывает в SSSProfileCodeChunk значение CreateSubsurfaceProfileParameter(Compiler, SSSProfile)
4065 Иначе
4067   Записывает в SSSProfileCodeChunk значение CreateDefaultSubsurfaceProfileParameter(Compiler)
4069 Записывает в SSSProfileCodeChunk значение SSSProfileCodeChunk != INDEX_NONE ? SSSProfileCodeChunk : Compiler->Constant(0.0f)
4071 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(Compiler->SubstrateTreeStackGetPathUniqueId());
4072 Записывает в SubstrateOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
4075 Объявляет — int32 OpacityCodeChunk = INDEX_NONE;
4076 Если (!Compiler->SubstrateSkipsOpacityEvaluation())
4080   Записывает в OpacityCodeChunk значение MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Opacity))
4082 Иначе
4084   Записывает в OpacityCodeChunk значение Compiler->Constant(1.0f)
4088 Объявляет — const bool bHasTransmittanceColor = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, TransmittanceColorGuid);
4089 Объявляет — int32 TransmittanceColorChunk = INDEX_NONE;
4090 Если (bHasTransmittanceColor)
4092   Записывает в TransmittanceColorChunk значение MaterialAttributes.CompileWithDefault(Compiler, TransmittanceColorGuid)
4094 Иначе
4096   Записывает в TransmittanceColorChunk значение Compiler->Constant3(0.5f, 0.5f, 0.5f)
4099 Объявляет — const bool bHasThinTranslucentSurfaceCoverage = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, ThinTranslucentSurfaceCoverageGuid);
4100 Объявляет — int32 ThinTranslucentSurfaceCoverageChunk = INDEX_NONE;
4101 Если (bHasThinTranslucentSurfaceCoverage)
4103   Записывает в ThinTranslucentSurfaceCoverageChunk значение MaterialAttributes.CompileWithDefault(Compiler, ThinTranslucentSurfaceCoverageGuid)
4105 Иначе
4107   Записывает в ThinTranslucentSurfaceCoverageChunk значение Compiler->Constant(1.0f)
4110 Объявляет — int32 ShadingModelCodeChunk = MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_ShadingModel));
4111 Объявляет — const bool bHasShadingModelExpression = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, MP_ShadingModel) || ShadingModelOverride == MSM_FromMaterialExpression;
4113 Если (!bHasShadingModelExpression)
4115   Записывает в ShadingModelCodeChunk значение Compiler->Constant(float(ShadingModelOverride))
4117 Объявляет — int32 ShadingModelCount = Compiler->GetMaterialShadingModels().CountShadingModels();
4118 Объявляет — const bool bHasDynamicShadingModels = ShadingModelCount > 1;
4119 Объявляет — int32 OutputCodeChunk = Compiler->SubstrateConversionFromLegacy( bHasDynamicShadingModels, // Metalness workflow MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_BaseColor)), MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Specular)), MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Metallic)), // Roughness MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Roughness)), MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_Anisotropy)), // SSS MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_SubsurfaceColor)), SSSProfileCodeChunk, // Clear Coat / Custom MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_CustomData0)),// Clear coat MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_CustomData1)),// Clear coat roughness // Misc MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(MP_EmissiveColor)), OpacityCodeChunk, TransmittanceColorChunk, ThinTranslucentSurfaceCoverageChunk, // Water CompileWithDefaultFloat3(Compiler, WaterScatteringCoefficients, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat3(Compiler, WaterAbsorptionCoefficients, 0.0f, 0.0f, 0.0f), CompileWithDefaultFloat1(Compiler, WaterPhaseG, 0.0f), CompileWithDefaultFloat3(Compiler, ColorScaleBehindWater, 1.0f, 1.0f, 1.0f), // Shading model ShadingModelCodeChunk, NormalCodeChunk, TangentCodeChunk, BasisIndexMacro, ClearCoat_NormalCodeChunk, ClearCoat_TangentCodeChunk, ClearCoat_BasisIndexMacro, CustomTangent_TangentCodeChunk, !SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree) ? &SubstrateOperator : nullptr);
4155 Возвращает OutputCodeChunk
```

<a id="sym-1334508"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4158 · function

```
int32 UMaterialExpressionSubstrateConvertMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4158–4165

```
4160 Объявляет — FExpressionInput DummyInput;
4161 Возвращает CompileCommon(Compiler, OutputIndex, GetConnectedMaterialAttributesInputs(Material), MaterialAttributes, ShadingModelOverride, WaterScatteringCoefficients, WaterAbsorptionCoefficients, WaterPhaseG, ColorScaleBehindWater, HasSSS(), SubsurfaceProfile, DummyInput, DummyInput)
```

<a id="sym-1334509"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::CompileDefaultSlab

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4167 · function

```
int32 UMaterialExpressionSubstrateConvertMaterialAttributes::CompileDefaultSlab(FMaterialCompiler * Compiler,int32 EmissiveOverride)
```

AST · строки 4167–4217

```
4169 Если (!Substrate::IsSubstrateEnabled())
4171   Возвращает Compiler->SubstrateCreateAndRegisterNullMaterial()
4174 Объявляет — FGuid PathUniqueId = Compiler->SubstrateTreeStackGetPathUniqueId();
4175 Объявляет — FSubstrateOperator& SubstrateOperator = Compiler->SubstrateCompilationGetOperator(PathUniqueId);
4177 Объявляет — int32 NormalCodeChunk = FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_Normal);
4179 Объявляет — const FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis = SubstrateCompilationInfoCreateSharedLocalBasis(Compiler, NormalCodeChunk, INDEX_NONE);
4180 Объявляет — const FString BasisIndexMacro = Compiler->GetSubstrateSharedLocalBasisIndexMacro(NewRegisteredSharedLocalBasis);
4182 Возвращает Compiler->SubstrateConversionFromLegacy( false, // Metalness workflow FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_BaseColor), FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_Specular), FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_Metallic), // Roughness FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_Roughness), FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_Anisotropy), // SSS FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_SubsurfaceColor), CreateDefaultSubsurfaceProfileParameter(Compiler), // Clear Coat / Custom FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_CustomData0),// Clear coat FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_CustomData1),// Clear coat roughness // Misc EmissiveOverride != INDEX_NONE ? EmissiveOverride : FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_EmissiveColor), FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_Opacity), Compiler->Constant3(0.5f, 0.5f, 0.5f), Compiler->Constant(1.0f), // Water Compiler->Constant3(0.0f, 0.0f, 0.0f), Compiler->Constant3(0.0f, 0.0f, 0.0f), Compiler->Constant(0.0f), Compiler->Constant3(1.0f, 1.0f, 1.0f), // Shading model FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, MP_ShadingModel), NormalCodeChunk, INDEX_NONE, BasisIndexMacro, NormalCodeChunk, INDEX_NONE, BasisIndexMacro, NormalCodeChunk, (SubstrateOperator.Index != INDEX_NONE && SubstrateOperator.BSDFIndex != INDEX_NONE) && (!SubstrateOperator.bUseParameterBlending || (SubstrateOperator.bUseParameterBlending && SubstrateOperator.bRootOfParameterBlendingSubTree)) ? &SubstrateOperator : nullptr)
```

<a id="sym-1334510"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::CompileDefaultSlab

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4219 · function

```
int32 UMaterialExpressionSubstrateConvertMaterialAttributes::CompileDefaultSlab(FMaterialCompiler * Compiler,FVector3f EmissiveOverride)
```

AST · строки 4219–4222

```
4221 Возвращает CompileDefaultSlab(Compiler, Compiler->Constant3(EmissiveOverride.X, EmissiveOverride.Y, EmissiveOverride.Z))
```

<a id="sym-1334511"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4224 · function

```
void UMaterialExpressionSubstrateConvertMaterialAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4224–4231

```
4226 Если (GraphNode && PropertyChangedEvent.Property != nullptr)
4228   Вызывает GraphNode->ReconstructNode()
4230 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334512"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4233 · function

```
void UMaterialExpressionSubstrateConvertMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4233–4236

```
4235 Вызывает OutCaptions.Add(TEXT("Substrate Convert Material Attributes"))
```

<a id="sym-1334513"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4238 · function

```
EMaterialValueType UMaterialExpressionSubstrateConvertMaterialAttributes::GetOutputValueType(int32 OutputIndex)
```

AST · строки 4238–4246

```
4240 Выбор ветви — switch (OutputIndex)
4242   Ветка 0
4242     Возвращает MCT_Substrate
4244 Вызывает check(false)
4245 Возвращает MCT_Float1
```

<a id="sym-1334514"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4248 · function

```
EMaterialValueType UMaterialExpressionSubstrateConvertMaterialAttributes::GetInputValueType(int32 InputIndex)
```

AST · строки 4248–4259

```
4250 Если (InputIndex == 0)
4250   Возвращает MCT_MaterialAttributes
4251 Иначе
4251   Если (InputIndex == 1)
4251     Возвращает MCT_Float3
4252   Иначе
4252     Если (InputIndex == 2)
4252       Возвращает MCT_Float3
4253     Иначе
4253       Если (InputIndex == 3)
4253         Возвращает MCT_Float1
4254       Иначе
4254         Если (InputIndex == 4)
4254           Возвращает MCT_Float3
4255         Иначе
4255           Если (InputIndex == 5)
4255             Возвращает MCT_ShadingModel
4257 Вызывает check(false)
4258 Возвращает MCT_Float1
```

<a id="sym-1334515"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4261 · function

```
FName UMaterialExpressionSubstrateConvertMaterialAttributes::GetInputName(int32 InputIndex) const
```

AST · строки 4261–4270

```
4263 Если (InputIndex == 0)
4263   Возвращает TEXT("Attributes")
4264 Иначе
4264   Если (InputIndex == 1)
4264     Возвращает TEXT("Water Scattering Coefficients (Water)")
4265   Иначе
4265     Если (InputIndex == 2)
4265       Возвращает TEXT("Water Absorption Coefficients (Water)")
4266     Иначе
4266       Если (InputIndex == 3)
4266         Возвращает TEXT("Water Phase G (Water)")
4267       Иначе
4267         Если (InputIndex == 4)
4267           Возвращает TEXT("Color Scale BehindWater (Water)")
4268         Иначе
4268           Если (InputIndex == 5)
4268             Возвращает TEXT("Shading Model From Expression")
4269 Возвращает NAME_None
```

<a id="sym-1334516"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4272 · function

```
void UMaterialExpressionSubstrateConvertMaterialAttributes::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 4272–4279

```
4274 Выбор ветви — switch (OutputIndex)
4276   Ветка 0
4276     Вызывает OutToolTip.Add(TEXT("TT Out Substrate Data"))
4276     Выходит из ближайшего цикла или switch — break;
4278 Вызывает Super::GetConnectorToolTip(InputIndex, INDEX_NONE, OutToolTip)
```

<a id="sym-1334517"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4281 · function

```
bool UMaterialExpressionSubstrateConvertMaterialAttributes::IsResultSubstrateMaterial(int32 OutputIndex)
```

Результат определяет оператор == для левого операнда OutputIndex и правого операнда 0.

AST · строки 4281–4284

```
4283 Возвращает OutputIndex == 0
```

<a id="sym-1334518"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4286 · function

```
bool UMaterialExpressionSubstrateConvertMaterialAttributes::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4286–4289

```
4288 Возвращает false
```

<a id="sym-1334519"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4291 · function

```
void UMaterialExpressionSubstrateConvertMaterialAttributes::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 4291–4337

```
4293 Объявляет — const uint64 Cached = GetConnectedMaterialAttributesInputs(Material);
4295 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_BaseColor))
4295   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_BaseColor)
4296 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Metallic))
4296   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Metallic)
4297 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Specular))
4297   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Specular)
4298 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Roughness))
4298   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Roughness)
4299 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Anisotropy))
4299   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Anisotropy)
4300 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_EmissiveColor))
4300   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_EmissiveColor)
4301 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Normal))
4301   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Normal)
4302 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Tangent))
4302   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Tangent)
4303 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_SubsurfaceColor))
4303   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_SubsurfaceColor)
4304 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_CustomData0))
4304   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_CustomData0)
4305 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_CustomData1))
4305   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_CustomData1)
4306 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_Opacity))
4306   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_Opacity)
4308 Если (FMaterialAttributeDefinitionMap::IsAttributeInBitmask(Cached, MP_ShadingModel) || ShadingModelOverride == MSM_FromMaterialExpression)
4310   Вызывает SubstrateMaterialInfo.AddPropertyConnected(MP_ShadingModel)
4313   Вызывает SubstrateMaterialInfo.SetShadingModelFromExpression(true)
4315 Иначе
4318   Если (ShadingModelOverride == MSM_Unlit)
4318     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Unlit)
4319   Если (ShadingModelOverride == MSM_DefaultLit)
4319     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_DefaultLit)
4320   Если (ShadingModelOverride == MSM_Subsurface)
4320     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceWrap)
4321   Если (ShadingModelOverride == MSM_PreintegratedSkin)
4321     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceWrap)
4322   Если (ShadingModelOverride == MSM_ClearCoat)
4322     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_ClearCoat)
4323   Если (ShadingModelOverride == MSM_SubsurfaceProfile)
4323     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceProfile)
4324   Если (ShadingModelOverride == MSM_TwoSidedFoliage)
4324     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SubsurfaceThinTwoSided)
4325   Если (ShadingModelOverride == MSM_Hair)
4325     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Hair)
4326   Если (ShadingModelOverride == MSM_Cloth)
4326     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Cloth)
4327   Если (ShadingModelOverride == MSM_Eye)
4327     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_Eye)
4328   Если (ShadingModelOverride == MSM_SingleLayerWater)
4328     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_SingleLayerWater)
4329   Если (ShadingModelOverride == MSM_ThinTranslucent)
4329     Вызывает SubstrateMaterialInfo.AddShadingModel(ESubstrateShadingModel::SSM_ThinTranslucent)
4332 Если (SubsurfaceProfile)
4334   Вызывает SubstrateMaterialInfo.AddSubsurfaceProfile(SubsurfaceProfile)
4336 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1334520"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4339 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon(class FMaterialCompiler * Compiler,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex,const uint64 CachedConnectedMaterialAttributesInputs,const bool bShadingModelFromMaterialExpression,const bool bIsEmissiveConnected)
```

AST · строки 4339–4345

```
4343 Возвращает SubstrateGenerateMaterialTopologyTreeCommon(Compiler->GetSubstrateTranslatorData(), ThisExpressionGuid, Parent, OutputIndex, CachedConnectedMaterialAttributesInputs, bShadingModelFromMaterialExpression, bIsEmissiveConnected)
```

<a id="sym-1334521"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4347 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,struct FGuid ThisExpressionGuid,class UMaterialExpression * Parent,int32 OutputIndex,const uint64 CachedConnectedMaterialAttributesInputs,const bool bShadingModelFromMaterialExpression,const bool bIsEmissiveConnected)
```

AST · строки 4347–4453

```
4352 Объявляет — int32 ThicknessIndex = SubstrateTranslatorData.SubstrateThicknessStackGetThicknessIndex();
4354 Объявляет — const bool bHasAnisotropy = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, MP_Anisotropy);
4356 Объявляет — auto AddDefaultWorstCase = [&](ESubstrateBsdfFeature In) { FSubstrateOperator& SlabOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId()); SlabOperator.BSDFType = SUBSTRATE_BSDF_TYPE_SLAB; SlabOperator.BSDFFeatures = In | (bHasAnisotropy ? ESubstrateBsdfFeature::Anisotropy : ESubstrateBsdfFeature::None); SlabOperator.ThicknessIndex = ThicknessIndex; return &SlabOperator; };
4367 Объявляет — FMaterialShadingModelField ShadingModels = SubstrateTranslatorData.GetMaterialShadingModels();
4370 Объявляет — const bool bHasShadingModelFromExpression = FMaterialAttributeDefinitionMap::IsAttributeInBitmask(CachedConnectedMaterialAttributesInputs, MP_ShadingModel) || bShadingModelFromMaterialExpression;
4371 Если ((ShadingModels.CountShadingModels() > 1) || bHasShadingModelFromExpression)
4373   Объявляет — ESubstrateBsdfFeature Features = ESubstrateBsdfFeature::None;
4374   Вызывает AppendLegacyShadingModelToBSDFFeature(ShadingModels, bHasAnisotropy, Features)
4375   Возвращает AddDefaultWorstCase(Features)
4377 Иначе
4379   Вызывает check(ShadingModels.CountShadingModels() == 1)
4381   Если (ShadingModels.HasShadingModel(MSM_Unlit))
4383     Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
4384     Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_UNLIT
4385     Записывает в Operator.ThicknessIndex значение ThicknessIndex
4386     Возвращает &Operator
4388   Иначе
4388     Если (ShadingModels.HasShadingModel(MSM_DefaultLit))
4390       Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::None)
4392     Иначе
4392       Если (ShadingModels.HasShadingModel(MSM_ThinTranslucent))
4394         Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::None)
4396       Иначе
4396         Если (ShadingModels.HasShadingModel(MSM_SubsurfaceProfile))
4398           Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
4400         Иначе
4400           Если (ShadingModels.HasShadingModel(MSM_Subsurface))
4402             Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
4404           Иначе
4404             Если (ShadingModels.HasShadingModel(MSM_TwoSidedFoliage))
4406               Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
4408             Иначе
4408               Если (ShadingModels.HasShadingModel(MSM_PreintegratedSkin))
4410                 Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::SSS)
4412               Иначе
4412                 Если (ShadingModels.HasShadingModel(MSM_Cloth))
4414                   Возвращает AddDefaultWorstCase(ESubstrateBsdfFeature::Fuzz)
4416                 Иначе
4416                   Если (ShadingModels.HasShadingModel(MSM_ClearCoat))
4418                     Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
4419                     Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
4420                     Записывает в Operator.ThicknessIndex значение ThicknessIndex
4421                     Записывает в Operator.BSDFFeatures значение ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat | (bHasAnisotropy ? ESubstrateBsdfFeature::Anisotropy : ESubstrateBsdfFeature::None)
4422                     Возвращает &Operator
4424                   Иначе
4424                     Если (ShadingModels.HasShadingModel(MSM_Hair))
4426                       Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
4427                       Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_HAIR
4428                       Записывает в Operator.BSDFFeatures значение ESubstrateBsdfFeature::Hair
4429                       Записывает в Operator.ThicknessIndex значение ThicknessIndex
4430                       Возвращает &Operator
4432                     Иначе
4432                       Если (ShadingModels.HasShadingModel(MSM_Eye))
4434                         Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
4435                         Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_EYE
4436                         Записывает в Operator.BSDFFeatures значение ESubstrateBsdfFeature::Eye
4437                         Записывает в Operator.ThicknessIndex значение ThicknessIndex
4438                         Возвращает &Operator
4440                       Иначе
4440                         Если (ShadingModels.HasShadingModel(MSM_SingleLayerWater))
4442                           Объявляет — FSubstrateOperator& Operator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
4443                           Записывает в Operator.BSDFType значение SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
4444                           Записывает в Operator.ThicknessIndex значение ThicknessIndex
4445                           Записывает в Operator.bBSDFWritesEmissive значение bIsEmissiveConnected
4446                           Возвращает &Operator
4449   Вызывает check(false)
4450   Объявляет — static FSubstrateOperator DefaultOperatorOnError;
4451   Возвращает &DefaultOperatorOnError
```

<a id="sym-1334522"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon::__anonc15784a50402

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4357 · function

```
UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon::__anonc15784a50402(ESubstrateBsdfFeature In)
```

Лямбда AST · строки 4357–4364

```
4356 Захват лямбды — [&]
4358 Объявляет — FSubstrateOperator& SlabOperator = SubstrateTranslatorData.SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF_LEGACY, SubstrateTranslatorData.SubstrateTreeStackGetPathUniqueId(), ThisExpressionGuid, Parent, SubstrateTranslatorData.SubstrateTreeStackGetParentPathUniqueId());
4359 Записывает в SlabOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
4360 Записывает в SlabOperator.BSDFFeatures значение In | (bHasAnisotropy ? ESubstrateBsdfFeature::Anisotropy : ESubstrateBsdfFeature::None)
4361 Записывает в SlabOperator.ThicknessIndex значение ThicknessIndex
4363 Возвращает &SlabOperator
```

<a id="sym-1334523"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4455 · function

```
FSubstrateOperator * UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 4455–4462

```
4457 Объявляет — const uint64 Cached = GetConnectedMaterialAttributesInputs(Material);
4459 Возвращает SubstrateGenerateMaterialTopologyTreeCommon( SubstrateTranslatorData, MaterialExpressionGuid, Parent, OutputIndex, Cached, ShadingModelOverride == MSM_FromMaterialExpression, MaterialAttributes.IsConnected(MP_EmissiveColor))
```

<a id="sym-1334524"></a>

## UMaterialExpressionSubstrateConvertMaterialAttributes::HasSSS

Source/Runtime/Engine/Private/Materials/MaterialExpressionSubstrate.cpp, строка 4464 · function

```
bool UMaterialExpressionSubstrateConvertMaterialAttributes::HasSSS() const
```

Результат определяет оператор != для левого операнда SubsurfaceProfile и правого операнда nullptr.

AST · строки 4464–4467

```
4466 Возвращает SubsurfaceProfile != nullptr
```

<a id="sym-1334525"></a>

## ThrowSubstrateUnsupportedSwitchNodeError

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 367 · function

```
void ThrowSubstrateUnsupportedSwitchNodeError(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,const FString & NodeClassName)
```

AST · строки 367–370

```
369 Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("%s nodes do not support flowing Substrate data.\nThis is because the Substrate tree representing material topology must be known at translation time.\nBut this node uses branching with usage known at compilation time using #define or at runtime using dynamic branching."), *NodeClassName))
```

<a id="sym-1334526"></a>

## CookDeterminism::MakeRandomColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 392 · function

```
FLinearColor CookDeterminism::MakeRandomColor(FStringView Str,ESeed Seed)
```

AST · строки 392–401

```
394 Если (IsRunningCookCommandlet())
396   Объявляет — uint32 Hue = 157 * (GetTypeHash(Str) + static_cast<uint32>(Seed));
397   Возвращает FLinearColor::MakeFromHSV8((uint8)Hue, 255, 255)
400 Возвращает FLinearColor::MakeRandomColor()
```

<a id="sym-1334527"></a>

## CookDeterminism::NewGuid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 403 · function

```
FGuid CookDeterminism::NewGuid(FStringView Str,ESeed Seed)
```

AST · строки 403–411

```
405 Если (IsRunningCookCommandlet())
407   Возвращает FGuid::NewDeterministicGuid(Str, static_cast<uint64>(Seed))
410 Возвращает FGuid::NewGuid()
```

<a id="sym-1334528"></a>

## CookDeterminism::LogWarningIfCooking

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 413 · function

```
void CookDeterminism::LogWarningIfCooking(FStringView Message)
```

AST · строки 413–419

```
415 Если (IsRunningCookCommandlet())
417   Вызывает UE_LOGFMT(LogMaterial, Warning, "Non-determinism in material cooking: {Str}", Message)
```

<a id="sym-1334529"></a>

## IsAllowedExpressionType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 423 · function

```
bool IsAllowedExpressionType(const UClass * Class,const bool bMaterialFunction)
```

AST · строки 423–428

```
425 Объявляет — UMaterialExpression* DefaultExpression = CastChecked<UMaterialExpression>(Class->GetDefaultObject());
426 Объявляет — UObject* MaterialOrFunction = bMaterialFunction ? UMaterialFunction::StaticClass()->GetDefaultObject() : UMaterial::StaticClass()->GetDefaultObject() ;
427 Возвращает DefaultExpression->IsAllowedIn(MaterialOrFunction)
```

<a id="sym-1334530"></a>

## ConvertToMultilineToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 431 · function

```
void ConvertToMultilineToolTip(const FString & InToolTip,const int32 TargetLineLength,TArray<FString> & OutToolTip)
```

AST · строки 431–466

```
433 Объявляет — int32 CurrentPosition = 0;
434 Объявляет — int32 LastPosition = 0;
435 Вызывает OutToolTip.Empty(1)
437 Цикл с условием — while (CurrentPosition < InToolTip.Len())
440   Обновляет CurrentPosition операцией += с TargetLineLength
442   Если (CurrentPosition < InToolTip.Len())
445     Цикл с условием — while (CurrentPosition < InToolTip.Len() && InToolTip[CurrentPosition] != TCHAR(' '))
447       Операция — CurrentPosition++
451     Если (CurrentPosition < InToolTip.Len() && InToolTip[CurrentPosition] == TCHAR(' '))
453       Операция — CurrentPosition++
457     Вызывает OutToolTip.Add(InToolTip.Mid(LastPosition, CurrentPosition - LastPosition))
458     Записывает в LastPosition значение CurrentPosition
460   Иначе
463     Вызывает OutToolTip.Add(InToolTip.Mid(LastPosition, InToolTip.Len() - LastPosition))
```

<a id="sym-1334531"></a>

## GetMaterialValueTypeDescriptions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 468 · function

```
void GetMaterialValueTypeDescriptions(const uint32 MaterialValueType,TArray<FText> & OutDescriptions)
```

AST · строки 468–471

```
470 Возвращает GetMaterialValueTypeDescriptions(static_cast<EMaterialValueType>(MaterialValueType), OutDescriptions)
```

<a id="sym-1334532"></a>

## GetMaterialValueTypeDescriptions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 473 · function

```
void GetMaterialValueTypeDescriptions(const EMaterialValueType MaterialValueType,TArray<FText> & OutDescriptions)
```

AST · строки 473–547

```
476 Объявляет — EMaterialValueType MaskedFloatType = static_cast<EMaterialValueType>(MaterialValueType & MCT_Float);
477 Если (MaskedFloatType)
479   Выбор ветви — switch (MaskedFloatType)
481     Ветка MCT_Float
482     Ветка MCT_Float1
482       Вызывает OutDescriptions.Add(LOCTEXT("Float", "Float"))
482       Выходит из ближайшего цикла или switch — break;
483     Ветка MCT_Float2
483       Вызывает OutDescriptions.Add(LOCTEXT("Float2", "Float 2"))
483       Выходит из ближайшего цикла или switch — break;
484     Ветка MCT_Float3
484       Вызывает OutDescriptions.Add(LOCTEXT("Float3", "Float 3"))
484       Выходит из ближайшего цикла или switch — break;
485     Ветка MCT_Float4
485       Вызывает OutDescriptions.Add(LOCTEXT("Float4", "Float 4"))
485       Выходит из ближайшего цикла или switch — break;
486     Ветка default
486       Выходит из ближайшего цикла или switch — break;
491 Объявляет — EMaterialValueType MaskedUIntType = static_cast<EMaterialValueType>(MaterialValueType & MCT_UInt);
492 Если (MaskedUIntType)
494   Выбор ветви — switch (MaskedUIntType)
496     Ветка MCT_UInt
497     Ветка MCT_UInt1
497       Вызывает OutDescriptions.Add(LOCTEXT("UInt", "UInt"))
497       Выходит из ближайшего цикла или switch — break;
498     Ветка MCT_UInt2
498       Вызывает OutDescriptions.Add(LOCTEXT("UInt2", "UInt 2"))
498       Выходит из ближайшего цикла или switch — break;
499     Ветка MCT_UInt3
499       Вызывает OutDescriptions.Add(LOCTEXT("UInt3", "UInt 3"))
499       Выходит из ближайшего цикла или switch — break;
500     Ветка MCT_UInt4
500       Вызывает OutDescriptions.Add(LOCTEXT("UInt4", "UInt 4"))
500       Выходит из ближайшего цикла или switch — break;
501     Ветка default
501       Выходит из ближайшего цикла или switch — break;
505 Объявляет — EMaterialValueType MaskedTextureType = static_cast<EMaterialValueType>(MaterialValueType & MCT_Texture);
506 Если (MaskedTextureType)
508   Выбор ветви — switch (MaskedTextureType)
510     Ветка MCT_Texture2D
511       Вызывает OutDescriptions.Add(LOCTEXT("Texture2D", "Texture 2D"))
512       Выходит из ближайшего цикла или switch — break;
513     Ветка MCT_TextureCube
514       Вызывает OutDescriptions.Add(LOCTEXT("TextureCube", "Texture Cube"))
515       Выходит из ближайшего цикла или switch — break;
516     Ветка MCT_Texture2DArray
517       Вызывает OutDescriptions.Add(LOCTEXT("Texture2DArray", "Texture 2D Array"))
518       Выходит из ближайшего цикла или switch — break;
519     Ветка MCT_TextureCubeArray
520       Вызывает OutDescriptions.Add(LOCTEXT("TextureCubeArray", "Texture Cube Array"))
521       Выходит из ближайшего цикла или switch — break;
522     Ветка MCT_VolumeTexture
523       Вызывает OutDescriptions.Add(LOCTEXT("VolumeTexture", "Volume Texture"))
524       Выходит из ближайшего цикла или switch — break;
525     Ветка MCT_Texture
526       Вызывает OutDescriptions.Add(LOCTEXT("Texture", "Texture"))
527       Выходит из ближайшего цикла или switch — break;
528     Ветка default
529       Выходит из ближайшего цикла или switch — break;
533 Если (MaterialValueType & MCT_StaticBool)
534   Вызывает OutDescriptions.Add(LOCTEXT("StaticBool", "Bool"))
535 Если (MaterialValueType & MCT_Bool)
536   Вызывает OutDescriptions.Add(LOCTEXT("Bool", "Bool"))
537 Если (MaterialValueType & MCT_MaterialAttributes)
538   Вызывает OutDescriptions.Add(LOCTEXT("MaterialAttributes", "Material Attributes"))
539 Если (MaterialValueType & MCT_ShadingModel)
540   Вызывает OutDescriptions.Add(LOCTEXT("ShadingModel", "Shading Model"))
541 Если (MaterialValueType & MCT_Substrate)
542   Вызывает OutDescriptions.Add(LOCTEXT("Substrate", "Substrate Material"))
543 Если (MaterialValueType & MCT_TextureCollection)
544   Вызывает OutDescriptions.Add(LOCTEXT("TextureCollection", "Texture Collection"))
545 Если (MaterialValueType & MCT_Unknown)
546   Вызывает OutDescriptions.Add(LOCTEXT("Unknown", "Unknown"))
```

<a id="sym-1334533"></a>

## CanConnectMaterialValueTypes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 549 · function

```
bool CanConnectMaterialValueTypes(const uint32 InputType,const uint32 OutputType)
```

AST · строки 549–552

```
551 Возвращает CanConnectMaterialValueTypes(static_cast<EMaterialValueType>(InputType), static_cast<EMaterialValueType>(OutputType))
```

<a id="sym-1334534"></a>

## CanConnectMaterialValueTypes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 554 · function

```
bool CanConnectMaterialValueTypes(const EMaterialValueType InputType,const EMaterialValueType OutputType)
```

AST · строки 554–589

```
556 Если ((InputType & MCT_Execution) || (OutputType & MCT_Execution))
559   Возвращает InputType == OutputType
562 Если (InputType & MCT_Unknown)
565   Возвращает true
567 Если (OutputType & MCT_Unknown)
571   Возвращает true
573 Если (InputType & OutputType)
575   Возвращает true
579 Если ((InputType & MCT_Numeric) && (OutputType & MCT_Numeric))
581   Возвращает true
583 Если (InputType == MCT_Bool && OutputType == MCT_StaticBool)
586   Возвращает true
588 Возвращает false
```

<a id="sym-1334535"></a>

## ValidateParameterNameInternal

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 594 · function

```
void ValidateParameterNameInternal(class UMaterialExpression * ExpressionToValidate,class UMaterial * OwningMaterial,const bool bAllowDuplicateName)
```

AST · строки 594–669

```
596 Если (OwningMaterial != nullptr)
598   Объявляет — int32 NameIndex = 1;
599   Объявляет — bool bFoundValidName = false;
600   Объявляет — FName PotentialName;
603   Цикл с условием — while (!bFoundValidName)
605     Записывает в PotentialName значение ExpressionToValidate->GetParameterName()
608     Если (PotentialName == NAME_None)
610       Записывает в PotentialName значение UMaterialExpressionParameter::ParameterDefaultName
613     Если (!bAllowDuplicateName)
615       Если (NameIndex != 1)
617         Вызывает PotentialName.SetNumber(NameIndex)
620       Записывает в bFoundValidName значение true
622       Перебор — for (const UMaterialExpression* Expression : OwningMaterial->GetExpressions())
624         Если (Expression != nullptr && Expression->HasAParameterName())
627           Если (Expression != ExpressionToValidate && Expression->GetParameterName() == PotentialName && Expression->HasClassAndNameCollision(ExpressionToValidate))
629             Записывает в bFoundValidName значение false
630             Выходит из ближайшего цикла или switch — break;
635       Операция — ++NameIndex
637     Иначе
639       Записывает в bFoundValidName значение true
643   Если (bAllowDuplicateName)
646     Перебор — for (UMaterialExpression* Expression : OwningMaterial->GetExpressions())
648       Если (Expression != nullptr && Expression->HasAParameterName())
651         Если (Expression != ExpressionToValidate && Expression->GetParameterName() == PotentialName && Expression->GetClass() == ExpressionToValidate->GetClass())
653           Объявляет — FMaterialParameterMetadata Meta;
654           Если (OwningMaterial->GetParameterValue(Expression->GetParameterType(), PotentialName, Meta))
656             Объявляет — const EMaterialExpressionSetParameterValueFlags Flags = EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty | EMaterialExpressionSetParameterValueFlags::NoUpdateExpressionGuid;
659             Вызывает verify(ExpressionToValidate->SetParameterValue(PotentialName, Meta, Flags))
661           Выходит из ближайшего цикла или switch — break;
667   Вызывает ExpressionToValidate->SetParameterName(PotentialName)
```

<a id="sym-1334536"></a>

## CompileExternalTextureCoordinates

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 680 · function

```
int32 CompileExternalTextureCoordinates(FMaterialCompiler * Compiler,const int32 TexCoordCodeIndex,const int32 TextureReferenceIndex,const TOptional<FName> ParameterName=TOptional<FName> ())
```

AST · строки 680–691

```
682 Если (TexCoordCodeIndex == INDEX_NONE)
684   Возвращает INDEX_NONE
687 Объявляет — const int32 ScaleRotationCode = Compiler->ExternalTextureCoordinateScaleRotation(TextureReferenceIndex, ParameterName);
688 Объявляет — const int32 OffsetCode = Compiler->ExternalTextureCoordinateOffset(TextureReferenceIndex, ParameterName);
690 Возвращает Compiler->RotateScaleOffsetTexCoords(TexCoordCodeIndex, ScaleRotationCode, OffsetCode)
```

<a id="sym-1334537"></a>

## CompileTextureSample

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 707 · function

```
int32 CompileTextureSample(FMaterialCompiler * Compiler,UTexture * Texture,int32 TexCoordCodeIndex,const EMaterialSamplerType SamplerType,const TOptional<FName> ParameterName=TOptional<FName> (),const int32 MipValue0Index=INDEX_NONE,const int32 MipValue1Index=INDEX_NONE,const ETextureMipValueMode MipValueMode=TMVM_None,const ESamplerSourceMode SamplerSource=SSM_FromTextureAsset,const bool AutomaticViewMipBias=false,const ETextureGatherMode GatherMode=TGM_None)
```

AST · строки 707–747

```
721 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
722 Объявляет — int32 TextureCodeIndex = INDEX_NONE;
723 Если (SamplerType == SAMPLERTYPE_External)
726   Записывает в TextureCodeIndex значение ParameterName.IsSet() ? Compiler->ExternalTextureParameter(ParameterName.GetValue(), Texture, TextureReferenceIndex) : Compiler->ExternalTexture(Texture, TextureReferenceIndex)
729   Записывает в TexCoordCodeIndex значение CompileExternalTextureCoordinates(Compiler, TexCoordCodeIndex, TextureReferenceIndex, ParameterName)
731 Иначе
733   Записывает в TextureCodeIndex значение ParameterName.IsSet() ? Compiler->TextureParameter(ParameterName.GetValue(), Texture, TextureReferenceIndex, SamplerType, SamplerSource) : Compiler->Texture(Texture, TextureReferenceIndex, SamplerType, SamplerSource, MipValueMode)
736 Возвращает Compiler->TextureSample( TextureCodeIndex, TexCoordCodeIndex, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, SamplerSource, GatherMode, TextureReferenceIndex, AutomaticViewMipBias)
```

<a id="sym-1334538"></a>

## CompileShadingModelBlendFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 759 · function

```
int32 CompileShadingModelBlendFunction(FMaterialCompiler * Compiler,const int32 A,const int32 B,const int32 Alpha)
```

AST · строки 759–769

```
761 Если (A == INDEX_NONE || B == INDEX_NONE || Alpha == INDEX_NONE)
763   Возвращает INDEX_NONE
766 Объявляет — const int32 MidPoint = Compiler->Constant(0.5f);
768 Возвращает Compiler->If(Alpha, MidPoint, B, INDEX_NONE, A, INDEX_NONE)
```

<a id="sym-1334539"></a>

## CompileSubstrateBlendFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 771 · function

```
int32 CompileSubstrateBlendFunction(FMaterialCompiler * Compiler,const int32 A,const int32 B,const int32 Alpha)
```

AST · строки 771–774

```
773 Возвращает INDEX_NONE
```

<a id="sym-1334540"></a>

## FMaterialExpressionCollection::AddExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 776 · function

```
void FMaterialExpressionCollection::AddExpression(UMaterialExpression * InExpression)
```

Передаёт управление Expressions.AddUnique с аргументами InExpression. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает Expressions.AddUnique(InExpression)
```

<a id="sym-1334541"></a>

## FMaterialExpressionCollection::RemoveExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 781 · function

```
void FMaterialExpressionCollection::RemoveExpression(UMaterialExpression * InExpression)
```

Передаёт управление Expressions.Remove с аргументами InExpression. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает Expressions.Remove(InExpression)
```

<a id="sym-1334542"></a>

## FMaterialExpressionCollection::AddComment

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 786 · function

```
void FMaterialExpressionCollection::AddComment(UMaterialExpressionComment * InExpression)
```

Передаёт управление EditorComments.AddUnique с аргументами InExpression. Сам вызов записан как отдельная инструкция.

AST · строки 786–789

```
788 Вызывает EditorComments.AddUnique(InExpression)
```

<a id="sym-1334543"></a>

## FMaterialExpressionCollection::RemoveComment

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 791 · function

```
void FMaterialExpressionCollection::RemoveComment(UMaterialExpressionComment * InExpression)
```

Передаёт управление EditorComments.Remove с аргументами InExpression. Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает EditorComments.Remove(InExpression)
```

<a id="sym-1334544"></a>

## FMaterialExpressionCollection::Empty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 796 · function

```
void FMaterialExpressionCollection::Empty()
```

AST · строки 796–800

```
798 Вызывает Expressions.Empty()
799 Вызывает EditorComments.Empty()
```

<a id="sym-1334545"></a>

## UMaterialExpression::UMaterialExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 802 · function

```
UMaterialExpression::UMaterialExpression(const FObjectInitializer & ObjectInitializer)
```

AST · строки 802–840

```
803 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , GraphNode(nullptr) , SubgraphExpression(nullptr)
809 Ветка препроцессора — #if WITH_EDITORONLY_DATA
810   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
812   Записывает в bShowInputs значение true
813   Записывает в bShowOutputs значение true
814   Записывает в bCollapsed значение true
815   Записывает в bShowMaskColorsOnPin значение true
818 Ветка препроцессора — #if WITH_EDITOR
820   Цикл — for (TFieldIterator<FStructProperty> InputIt(GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
822     Объявляет — FStructProperty* StructProp = *InputIt;
823     Если (StructProp->Struct->GetFName() == NAME_ExpressionInput)
825       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StructProp->ArrayDim; ArrayIndex++)
827         Вызывает CachedInputs.Add(StructProp->ContainerPtrToValuePtr<FExpressionInput>(this, ArrayIndex))
831   Вызывает CachedInputs.Shrink()
834   Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
836     Записывает в It.Input->InputName значение GetInputName(It.Index)
```

<a id="sym-1334546"></a>

## UMaterialExpression::GetAssetOwner

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 842 · function

```
UObject * UMaterialExpression::GetAssetOwner() const
```

AST · строки 842–845

```
844 Возвращает Function ? (UObject*)Function : (UObject*)Material
```

<a id="sym-1334547"></a>

## UMaterialExpression::GetAssetPathName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 847 · function

```
FString UMaterialExpression::GetAssetPathName() const
```

AST · строки 847–851

```
849 Объявляет — UObject* Asset = GetAssetOwner();
850 Возвращает Asset ? Asset->GetPathName() : FString()
```

<a id="sym-1334548"></a>

## UMaterialExpression::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 855 · function

```
int32 UMaterialExpression::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 855–862

```
857 Если (GetClass()->HasMetaData("NewMaterialTranslator"))
859   Вызывает Compiler->Errorf(TEXT("Unsupported expression '%s'."), *GetName())
861 Возвращает INDEX_NONE
```

<a id="sym-1334549"></a>

## UMaterialExpression::CopyMaterialExpressions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 864 · function

```
void UMaterialExpression::CopyMaterialExpressions(const TArray<UMaterialExpression * > & SrcExpressions,const TArray<UMaterialExpressionComment * > & SrcExpressionComments,UMaterial * Material,UMaterialFunction * EditFunction,TArray<UMaterialExpression * > & OutNewExpressions,TArray<UMaterialExpression * > & OutNewComments)
```

AST · строки 864–970

```
867 Вызывает OutNewExpressions.Empty()
868 Вызывает OutNewComments.Empty()
870 Объявляет — UObject* ExpressionOuter = Material;
871 Если (EditFunction)
873   Записывает в ExpressionOuter значение EditFunction
876 Объявляет — TMap<UMaterialExpression*,UMaterialExpression*> SrcToDestMap;
879 Цикл — for( int32 SrcExpressionIndex = 0 ; SrcExpressionIndex < SrcExpressions.Num() ; ++SrcExpressionIndex )
881   Объявляет — UMaterialExpression* SrcExpression = SrcExpressions[SrcExpressionIndex];
882   Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionExpression = Cast<UMaterialExpressionMaterialFunctionCall>(SrcExpression);
883   Объявляет — bool bIsValidFunctionExpression = true;
885   Если (EditFunction && FunctionExpression && FunctionExpression->MaterialFunction && FunctionExpression->MaterialFunction->IsDependent(EditFunction))
890     Записывает в bIsValidFunctionExpression значение false
893   Если (bIsValidFunctionExpression && SrcExpression->IsAllowedIn(ExpressionOuter))
895     Объявляет — UMaterialExpression* NewExpression = Cast<UMaterialExpression>(StaticDuplicateObject( SrcExpression, ExpressionOuter, NAME_None, RF_Transactional ));
896     Записывает в NewExpression->Material значение Material
898     Записывает в NewExpression->Function значение nullptr
900     Вызывает SrcToDestMap.Add( SrcExpression, NewExpression )
903     Вызывает Material->GetExpressionCollection().AddExpression( NewExpression )
906     Объявляет — UMaterialExpressionTextureBase* TextureSample = Cast<UMaterialExpressionTextureBase>( NewExpression );
907     Если ( TextureSample )
909       Записывает в TextureSample->IsDefaultMeshpaintTexture значение false
912     Вызывает NewExpression->UpdateParameterGuid(true, true)
913     Вызывает NewExpression->UpdateMaterialExpressionGuid(true, true)
915     Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Cast<UMaterialExpressionFunctionInput>( NewExpression );
916     Если ( FunctionInput )
918       Вызывает FunctionInput->ConditionallyGenerateId(true)
919       Вызывает FunctionInput->ValidateName()
922     Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>( NewExpression );
923     Если ( FunctionOutput )
925       Вызывает FunctionOutput->ConditionallyGenerateId(true)
926       Вызывает FunctionOutput->ValidateName()
930     Вызывает OutNewExpressions.Add( NewExpression )
936 Цикл — for( int32 NewExpressionIndex = 0 ; NewExpressionIndex < OutNewExpressions.Num() ; ++NewExpressionIndex )
938   Объявляет — UMaterialExpression* NewExpression = OutNewExpressions[NewExpressionIndex];
939   Цикл — for (FExpressionInputIterator It{ NewExpression }; It; ++It)
941     Если (UMaterialExpression* InputExpression = It->Expression)
943       Объявляет — UMaterialExpression** NewInputExpression = SrcToDestMap.Find( InputExpression );
944       Если ( NewInputExpression )
946         Вызывает check( *NewInputExpression )
947         Записывает в It->Expression значение *NewInputExpression
949       Иначе
951         Записывает в It->Expression значение nullptr
958 Цикл — for( int32 CommentIndex=0; CommentIndex<SrcExpressionComments.Num(); CommentIndex++)
960   Объявляет — UMaterialExpressionComment* ExpressionComment = SrcExpressionComments[CommentIndex];
961   Объявляет — UMaterialExpressionComment* NewComment = Cast<UMaterialExpressionComment>(StaticDuplicateObject(ExpressionComment, ExpressionOuter));
962   Записывает в NewComment->Material значение Material
965   Вызывает Material->GetExpressionCollection().AddComment(NewComment)
968   Вызывает OutNewComments.Add(NewComment)
```

<a id="sym-1334550"></a>

## UMaterialExpression::GetCompositeOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 972 · function

```
EMaterialValueType UMaterialExpression::GetCompositeOutput(int32 OutputIndex)
```

AST · строки 972–986

```
975 Если (IsResultMaterialAttributes(OutputIndex))
977   Возвращает MCT_MaterialAttributes
980 Если (IsResultSubstrateMaterial(OutputIndex))
982   Возвращает MCT_Substrate
985 Возвращает MCT_Unknown
```

<a id="sym-1334551"></a>

## UMaterialExpression::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 989 · function

```
void UMaterialExpression::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 989–1009

```
991 Вызывает SCOPED_LOADTIMER(UMaterialExpression_Serialize)
992 Вызывает Super::Serialize(Record)
994 Объявляет — FArchive& Archive = Record.GetUnderlyingArchive();
996 Вызывает Archive.UsingCustomVersion(FRenderingObjectVersion::GUID)
997 Вызывает Archive.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
999 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1000   Объявляет — const FPackageFileVersion UEVer = Archive.UEVer();
1001   Объявляет — const int32 RenderVer = Archive.CustomVer(FRenderingObjectVersion::GUID);
1002   Объявляет — const int32 UE5Ver = Archive.CustomVer(FUE5MainStreamObjectVersion::GUID);
1004   Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
1006     Вызывает DoMaterialAttributeReorder(It.Input, UEVer, RenderVer, UE5Ver)
```

<a id="sym-1334552"></a>

## UMaterialExpression::PostInitProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1011 · function

```
void UMaterialExpression::PostInitProperties()
```

AST · строки 1011–1021

```
1013 Вызывает Super::PostInitProperties()
1015 Если (!IsTemplate())
1017   Вызывает UpdateParameterGuid(false, false)
1019   Вызывает UpdateMaterialExpressionGuid(false, false)
```

<a id="sym-1334553"></a>

## UMaterialExpression::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1023 · function

```
void UMaterialExpression::PostLoad()
```

AST · строки 1023–1041

```
1025 Вызывает SCOPED_LOADTIMER(UMaterialExpression_PostLoad)
1026 Вызывает Super::PostLoad()
1028 Если (!Material && GetOuter()->IsA(UMaterial::StaticClass()))
1030   Записывает в Material значение CastChecked<UMaterial>(GetOuter())
1033 Если (!Function && GetOuter()->IsA(UMaterialFunction::StaticClass()))
1035   Записывает в Function значение CastChecked<UMaterialFunction>(GetOuter())
1038 Вызывает UpdateParameterGuid(false, false)
1040 Вызывает UpdateMaterialExpressionGuid(false, false)
```

<a id="sym-1334554"></a>

## UMaterialExpression::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1043 · function

```
void UMaterialExpression::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1043–1051

```
1045 Вызывает Super::PostDuplicate(bDuplicateForPIE)
1049 Вызывает UpdateParameterGuid(false, true)
1050 Вызывает UpdateMaterialExpressionGuid(false, true)
```

<a id="sym-1334555"></a>

## UMaterialExpression::GetInputPinProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1055 · function

```
TArray<FProperty * > UMaterialExpression::GetInputPinProperty(int32 PinIndex)
```

AST · строки 1055–1103

```
1058 Объявляет — TArray<FProperty*> Properties;
1061 Объявляет — TArray<FProperty*> PropertyInputs = GetPropertyInputs();
1064 Если (FExpressionInput* Input = GetInput(PinIndex))
1068   Объявляет — static FName OverridingInputPropertyMetaData("OverridingInputProperty");
1069   Цикл — for (TFieldIterator<FProperty> InputIt(GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
1071     Объявляет — FProperty* Property = *InputIt;
1072     Если (Property->HasMetaData(OverridingInputPropertyMetaData))
1074       Объявляет — const FString& OverridingPropertyName = Property->GetMetaData(OverridingInputPropertyMetaData);
1075       Объявляет — FStructProperty* StructProp = FindFProperty<FStructProperty>(GetClass(), *OverridingPropertyName);
1076       Если (ensure(StructProp != nullptr))
1078         Если (Input == StructProp->ContainerPtrToValuePtr<FExpressionInput>(this))
1080           Вызывает Properties.Add(Property)
1086 Иначе
1088   Объявляет — int32 NumInputs = CountInputs();
1089   Если (PinIndex < NumInputs + PropertyInputs.Num())
1091     Объявляет — FName PropertyName = PropertyInputs[PinIndex - NumInputs]->GetFName();
1092     Цикл — for (TFieldIterator<FProperty> InputIt(GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
1094       Объявляет — FProperty* Property = *InputIt;
1095       Если (PropertyName == Property->GetFName())
1097         Вызывает Properties.Add(Property)
1102 Возвращает Properties
```

<a id="sym-1334556"></a>

## UMaterialExpression::GetInputPinSubCategory

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1105 · function

```
FName UMaterialExpression::GetInputPinSubCategory(int32 PinIndex)
```

AST · строки 1105–1176

```
1107 Объявляет — FName PinSubCategory;
1110 Объявляет — TArray<FProperty*> Properties = GetInputPinProperty(PinIndex);
1111 Если (Properties.Num() == 1)
1114   Объявляет — FProperty* Property = Properties[0];
1115   Объявляет — FFieldClass* PropertyClass = Property->GetClass();
1116   Если (PropertyClass == FFloatProperty::StaticClass())
1118     Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Red
1120   Иначе
1120     Если (PropertyClass == FDoubleProperty::StaticClass())
1122       Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Red
1124     Иначе
1124       Если (PropertyClass == FIntProperty::StaticClass())
1126         Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Int
1128       Иначе
1128         Если (PropertyClass == FUInt32Property::StaticClass())
1130           Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Int
1132         Иначе
1132           Если (PropertyClass == FByteProperty::StaticClass())
1134             Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Byte
1136           Иначе
1136             Если (PropertyClass == FBoolProperty::StaticClass())
1138               Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Bool
1140             Иначе
1140               Если (PropertyClass == FStructProperty::StaticClass())
1142                 Объявляет — UScriptStruct* Struct = CastField<FStructProperty>(Property)->Struct;
1143                 Если (Struct == TBaseStructure<FLinearColor>::Get())
1145                   Записывает в PinSubCategory значение Property->HasMetaData(TEXT("HideAlphaChannel")) ? UMaterialGraphSchema::PSC_RGB : UMaterialGraphSchema::PSC_RGBA
1147                 Иначе
1147                   Если (Struct == TBaseStructure<FVector4>::Get() || Struct == TVariantStructure<FVector4d>::Get())
1149                     Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Vector4
1151                   Иначе
1151                     Если (Struct == TBaseStructure<FVector>::Get() || Struct == TVariantStructure<FVector3f>::Get())
1153                       Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_RGB
1155                     Иначе
1155                       Если (Struct == TBaseStructure<FVector2D>::Get())
1157                         Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_RG
1162 Иначе
1162   Если (Properties.Num() == 2)
1164     Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_RG
1166   Иначе
1166     Если (Properties.Num() == 3)
1168       Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_RGB
1170     Иначе
1170       Если (Properties.Num() == 4)
1172         Записывает в PinSubCategory значение UMaterialGraphSchema::PSC_Vector4
1175 Возвращает PinSubCategory
```

<a id="sym-1334557"></a>

## UMaterialExpression::GetInputPinSubCategoryObject

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1178 · function

```
UObject * UMaterialExpression::GetInputPinSubCategoryObject(int32 PinIndex)
```

AST · строки 1178–1190

```
1180 Объявляет — UObject* PinSubCategoryObject = nullptr;
1181 Объявляет — TArray<FProperty*> Properties = GetInputPinProperty(PinIndex);
1182 Если (Properties.Num() > 0)
1184   Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Properties[0]))
1186     Записывает в PinSubCategoryObject значение ByteProperty->GetIntPropertyEnum()
1189 Возвращает PinSubCategoryObject
```

<a id="sym-1334558"></a>

## UMaterialExpression::PinDefaultValueChanged

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1192 · function

```
void UMaterialExpression::PinDefaultValueChanged(int32 PinIndex,const FString & DefaultValue)
```

AST · строки 1192–1367

```
1196 Объявляет — TArray<FProperty*> Properties = GetInputPinProperty(PinIndex);
1197 Если (Properties.IsEmpty())
1199   Завершает вызов без значения
1202 Вызывает Modify()
1204 Объявляет — TArray<FString> PropertyValues;
1205 Если (Properties.Num() == 1)
1207   Вызывает PropertyValues.Add(DefaultValue)
1209 Иначе
1209   Если (Properties.Num() == 2)
1212     Объявляет — FVector2D Value;
1213     Вызывает Value.InitFromString(DefaultValue)
1214     Вызывает PropertyValues.Add(FString::SanitizeFloat(Value.X))
1215     Вызывает PropertyValues.Add(FString::SanitizeFloat(Value.Y))
1217   Иначе
1220     Вызывает DefaultValue.ParseIntoArray(PropertyValues, TEXT(","), true)
1221     Вызывает check(PropertyValues.Num() == Properties.Num())
1224 Цикл — for (int32 i = 0; i < Properties.Num(); ++i)
1226   Объявляет — FProperty* Property = Properties[i];
1227   Объявляет — const FString& ClampMin = Property->GetMetaData(TEXT("ClampMin"));
1228   Объявляет — const FString& ClampMax = Property->GetMetaData(TEXT("ClampMax"));
1230   Объявляет — FString PropertyValue = PropertyValues[i];
1231   Объявляет — FFieldClass* PropertyClass = Property->GetClass();
1232   Если (PropertyClass == FFloatProperty::StaticClass())
1234     Объявляет — float Value = FCString::Atof(*PropertyValue);
1235     Записывает в Value значение ClampMin.Len() ? (FMath::Max<float>(FCString::Atof(*ClampMin), Value)) : Value
1236     Записывает в Value значение ClampMax.Len() ? (FMath::Min<float>(FCString::Atof(*ClampMax), Value)) : Value
1237     Объявляет — FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property);
1238     Вызывает FloatProperty->SetPropertyValue_InContainer(this, Value)
1240   Иначе
1240     Если (PropertyClass == FDoubleProperty::StaticClass())
1242       Объявляет — double Value = FCString::Atod(*PropertyValue);
1243       Записывает в Value значение ClampMin.Len() ? (FMath::Max<double>(FCString::Atod(*ClampMin), Value)) : Value
1244       Записывает в Value значение ClampMax.Len() ? (FMath::Min<double>(FCString::Atod(*ClampMax), Value)) : Value
1245       Объявляет — FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property);
1246       Вызывает DoubleProperty->SetPropertyValue_InContainer(this, Value)
1248     Иначе
1248       Если (PropertyClass == FIntProperty::StaticClass())
1250         Объявляет — int32 Value = FCString::Atoi(*PropertyValue);
1251         Записывает в Value значение ClampMin.Len() ? (FMath::Max<int32>(FCString::Atoi(*ClampMin), Value)) : Value
1252         Записывает в Value значение ClampMax.Len() ? (FMath::Min<int32>(FCString::Atoi(*ClampMax), Value)) : Value
1253         Объявляет — FIntProperty* IntProperty = CastField<FIntProperty>(Property);
1254         Вызывает IntProperty->SetPropertyValue_InContainer(this, Value)
1256       Иначе
1256         Если (PropertyClass == FUInt32Property::StaticClass())
1258           Объявляет — int32 IntValue = FCString::Atoi(*PropertyValue);
1259           Записывает в IntValue значение ClampMin.Len() ? (FMath::Max<int32>(FCString::Atoi(*ClampMin), IntValue)) : IntValue
1260           Записывает в IntValue значение ClampMax.Len() ? (FMath::Min<int32>(FCString::Atoi(*ClampMax), IntValue)) : IntValue
1262           Объявляет — uint32 Value = (uint32)FMath::Max(IntValue, 0);
1263           Объявляет — FUInt32Property* UInt32Property = CastField<FUInt32Property>(Property);
1264           Вызывает UInt32Property->SetPropertyValue_InContainer(this, Value)
1266         Иначе
1266           Если (PropertyClass == FByteProperty::StaticClass())
1268             Объявляет — FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
1269             Объявляет — uint8 Value;
1270             Объявляет — UEnum* Enum = ByteProperty->GetIntPropertyEnum();
1271             Если (Enum)
1273               Записывает в Value значение (uint8)Enum->GetValueByName(FName(PropertyValue))
1275             Иначе
1277               Объявляет — int32 IntValue = FCString::Atoi(*PropertyValue);
1278               Записывает в IntValue значение ClampMin.Len() ? (FMath::Max<int32>(FCString::Atoi(*ClampMin), IntValue)) : IntValue
1279               Записывает в IntValue значение ClampMax.Len() ? (FMath::Min<int32>(FCString::Atoi(*ClampMax), IntValue)) : IntValue
1281               Записывает в Value значение (uint8)FMath::Max(FMath::Min(IntValue, 255), 0)
1283             Вызывает ByteProperty->SetPropertyValue_InContainer(this, Value)
1285           Иначе
1285             Если (PropertyClass == FBoolProperty::StaticClass())
1287               Объявляет — bool Value = FCString::ToBool(*PropertyValue);
1288               Объявляет — FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
1289               Вызывает BoolProperty->SetPropertyValue_InContainer(this, Value)
1291             Иначе
1291               Если (PropertyClass == FStructProperty::StaticClass())
1293                 Объявляет — UScriptStruct* Struct = ((FStructProperty*)Property)->Struct;
1294                 Если (Struct == TBaseStructure<FLinearColor>::Get())
1296                   Объявляет — FLinearColor* ColorProperty = Property->ContainerPtrToValuePtr<FLinearColor>(this);
1297                   Если (Property->HasMetaData(TEXT("HideAlphaChannel")))
1300                     Объявляет — TArray<FString> Elements;
1301                     Вызывает PropertyValue.ParseIntoArray(Elements, TEXT(","), true)
1302                     Вызывает check(Elements.Num() == 3)
1303                     Записывает в ColorProperty->R значение FCString::Atof(*Elements[0])
1304                     Записывает в ColorProperty->G значение FCString::Atof(*Elements[1])
1305                     Записывает в ColorProperty->B значение FCString::Atof(*Elements[2])
1307                   Иначе
1310                     Вызывает ColorProperty->InitFromString(PropertyValue)
1313                 Иначе
1313                   Если (Struct == TBaseStructure<FVector4>::Get())
1315                     Объявляет — TArray<FString> Elements;
1316                     Вызывает PropertyValue.ParseIntoArray(Elements, TEXT(","), true)
1317                     Вызывает check(Elements.Num() == 4)
1318                     Объявляет — FVector4* Value = Property->ContainerPtrToValuePtr<FVector4>(this);
1319                     Записывает в Value->X значение FCString::Atod(*Elements[0])
1320                     Записывает в Value->Y значение FCString::Atod(*Elements[1])
1321                     Записывает в Value->Z значение FCString::Atod(*Elements[2])
1322                     Записывает в Value->W значение FCString::Atod(*Elements[3])
1324                   Иначе
1324                     Если (Struct == TVariantStructure<FVector4d>::Get())
1326                       Объявляет — TArray<FString> Elements;
1327                       Вызывает PropertyValue.ParseIntoArray(Elements, TEXT(","), true)
1328                       Вызывает check(Elements.Num() == 4)
1329                       Объявляет — FVector4d* Value = Property->ContainerPtrToValuePtr<FVector4d>(this);
1330                       Записывает в Value->X значение FCString::Atod(*Elements[0])
1331                       Записывает в Value->Y значение FCString::Atod(*Elements[1])
1332                       Записывает в Value->Z значение FCString::Atod(*Elements[2])
1333                       Записывает в Value->W значение FCString::Atod(*Elements[3])
1335                     Иначе
1335                       Если (Struct == TBaseStructure<FVector>::Get())
1337                         Объявляет — TArray<FString> Elements;
1338                         Вызывает PropertyValue.ParseIntoArray(Elements, TEXT(","), true)
1339                         Вызывает check(Elements.Num() == 3)
1340                         Объявляет — FVector* Value = Property->ContainerPtrToValuePtr<FVector>(this);
1341                         Записывает в Value->X значение FCString::Atod(*Elements[0])
1342                         Записывает в Value->Y значение FCString::Atod(*Elements[1])
1343                         Записывает в Value->Z значение FCString::Atod(*Elements[2])
1345                       Иначе
1345                         Если (Struct == TVariantStructure<FVector3f>::Get())
1347                           Объявляет — TArray<FString> Elements;
1348                           Вызывает PropertyValue.ParseIntoArray(Elements, TEXT(","), true)
1349                           Вызывает check(Elements.Num() == 3)
1350                           Объявляет — FVector3f* Value = Property->ContainerPtrToValuePtr<FVector3f>(this);
1351                           Записывает в Value->X значение FCString::Atof(*Elements[0])
1352                           Записывает в Value->Y значение FCString::Atof(*Elements[1])
1353                           Записывает в Value->Z значение FCString::Atof(*Elements[2])
1355                         Иначе
1355                           Если (Struct == TBaseStructure<FVector2D>::Get())
1357                             Объявляет — FVector2D* Value = Property->ContainerPtrToValuePtr<FVector2D>(this);
1358                             Вызывает Value->InitFromString(PropertyValue)
1362   Объявляет — FPropertyChangedEvent Event(Property);
1363   Вызывает PostEditChangeProperty(Event)
1366 Вызывает RefreshNode()
```

<a id="sym-1334559"></a>

## UMaterialExpression::ForcePropertyValueChanged

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1369 · function

```
void UMaterialExpression::ForcePropertyValueChanged(FProperty * Property,bool bUpdatePreview)
```

AST · строки 1369–1377

```
1371 Вызывает Modify()
1373 Объявляет — FPropertyChangedEvent Event(Property);
1374 Вызывает PostEditChangeProperty(Event)
1376 Вызывает RefreshNode(bUpdatePreview)
```

<a id="sym-1334560"></a>

## UMaterialExpression::RefreshNode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1379 · function

```
void UMaterialExpression::RefreshNode(bool bUpdatePreview)
```

AST · строки 1379–1403

```
1381 Объявляет — const UMaterialGraphSchema* Schema = CastChecked<const UMaterialGraphSchema>(GraphNode->GetSchema());
1383 Если (bUpdatePreview)
1386   Объявляет — UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(GraphNode);
1387   Если (Node)
1389     Вызывает Node->PropagatePropertyChange()
1393   Вызывает GetDefault<UMaterialGraphSchema>()->ForceVisualizationCacheClear()
1395   Вызывает Schema->UpdateMaterialOnDefaultValueChanged(GraphNode->GetGraph())
1397   Вызывает Schema->UpdateDetailView(GraphNode->GetGraph())
1399 Иначе
1401   Вызывает Schema->MarkMaterialDirty(GraphNode->GetGraph())
```

<a id="sym-1334561"></a>

## UMaterialExpression::GetInputPinDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1405 · function

```
FString UMaterialExpression::GetInputPinDefaultValue(int32 PinIndex)
```

AST · строки 1405–1524

```
1407 Объявляет — TArray<FString> PropertyValues;
1410 Объявляет — TArray<FProperty*> Properties = GetInputPinProperty(PinIndex);
1411 Цикл — for (int32 i = 0; i < Properties.Num(); ++i)
1414   Объявляет — FProperty* Property = Properties[i];
1415   Объявляет — FString PropertyValue;
1416   Объявляет — FFieldClass* PropertyClass = Property->GetClass();
1417   Если (PropertyClass == FFloatProperty::StaticClass())
1419     Объявляет — FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property);
1420     Объявляет — float Value = FloatProperty->GetPropertyValue_InContainer(this);
1421     Записывает в PropertyValue значение FString::SanitizeFloat(Value)
1423   Иначе
1423     Если (PropertyClass == FDoubleProperty::StaticClass())
1425       Объявляет — FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property);
1426       Объявляет — double Value = DoubleProperty->GetPropertyValue_InContainer(this);
1427       Записывает в PropertyValue значение LexToString(Value)
1429     Иначе
1429       Если (PropertyClass == FIntProperty::StaticClass())
1431         Объявляет — FIntProperty* IntProperty = CastField<FIntProperty>(Property);
1432         Объявляет — int32 Value = IntProperty->GetPropertyValue_InContainer(this);
1433         Записывает в PropertyValue значение FString::FromInt(Value)
1435       Иначе
1435         Если (PropertyClass == FUInt32Property::StaticClass())
1437           Объявляет — FUInt32Property* UInt32Property = CastField<FUInt32Property>(Property);
1438           Объявляет — uint32 Value = UInt32Property->GetPropertyValue_InContainer(this);
1439           Записывает в PropertyValue значение FString::FromInt((int32)Value)
1441         Иначе
1441           Если (PropertyClass == FByteProperty::StaticClass())
1443             Объявляет — FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
1444             Объявляет — uint8 Value = ByteProperty->GetPropertyValue_InContainer(this);
1445             Записывает в PropertyValue значение (ByteProperty->Enum ? ByteProperty->Enum->GetDisplayNameTextByValue(Value).ToString() : FString::FromInt(Value))
1447           Иначе
1447             Если (PropertyClass == FBoolProperty::StaticClass())
1449               Объявляет — FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
1450               Объявляет — bool Value = BoolProperty->GetPropertyValue_InContainer(this);
1451               Записывает в PropertyValue значение (Value ? TEXT("true") : TEXT("false"))
1453             Иначе
1453               Если (PropertyClass == FStructProperty::StaticClass())
1455                 Объявляет — UScriptStruct* Struct = ((FStructProperty*)Property)->Struct;
1456                 Если (Struct == TBaseStructure<FLinearColor>::Get())
1458                   Объявляет — FLinearColor Value = *Property->ContainerPtrToValuePtr<FLinearColor>(this);
1459                   Если (Property->HasMetaData(TEXT("HideAlphaChannel")))
1462                     Записывает в PropertyValue значение FString::SanitizeFloat(Value.R) + FString(",") + FString::SanitizeFloat(Value.G) + FString(",") + FString::SanitizeFloat(Value.B)
1464                   Иначе
1467                     Записывает в PropertyValue значение Value.ToString()
1470                 Иначе
1470                   Если (Struct == TBaseStructure<FVector4>::Get())
1472                     Объявляет — FVector4 Value = *Property->ContainerPtrToValuePtr<FVector4>(this);
1473                     Записывает в PropertyValue значение FString::SanitizeFloat(Value.X) + FString(",") + FString::SanitizeFloat(Value.Y) + FString(",") + FString::SanitizeFloat(Value.Z) + FString(",") + FString::SanitizeFloat(Value.W)
1475                   Иначе
1475                     Если (Struct == TVariantStructure<FVector4d>::Get())
1477                       Объявляет — FVector4d Value = *Property->ContainerPtrToValuePtr<FVector4d>(this);
1478                       Записывает в PropertyValue значение FString::SanitizeFloat(Value.X) + FString(",") + FString::SanitizeFloat(Value.Y) + FString(",") + FString::SanitizeFloat(Value.Z) + FString(",") + FString::SanitizeFloat(Value.W)
1480                     Иначе
1480                       Если (Struct == TBaseStructure<FVector>::Get())
1482                         Объявляет — FVector Value = *Property->ContainerPtrToValuePtr<FVector>(this);
1483                         Записывает в PropertyValue значение FString::SanitizeFloat(Value.X) + FString(",") + FString::SanitizeFloat(Value.Y) + FString(",") + FString::SanitizeFloat(Value.Z)
1485                       Иначе
1485                         Если (Struct == TVariantStructure<FVector3f>::Get())
1487                           Объявляет — FVector3f Value = *Property->ContainerPtrToValuePtr<FVector3f>(this);
1488                           Записывает в PropertyValue значение FString::SanitizeFloat(Value.X) + FString(",") + FString::SanitizeFloat(Value.Y) + FString(",") + FString::SanitizeFloat(Value.Z)
1490                         Иначе
1490                           Если (Struct == TBaseStructure<FVector2D>::Get())
1492                             Объявляет — FVector2D* Value = Property->ContainerPtrToValuePtr<FVector2D>(this);
1493                             Записывает в PropertyValue значение Value->ToString()
1497   Вызывает PropertyValues.Add(PropertyValue)
1500 Вызывает check(PropertyValues.Num() == Properties.Num())
1501 Если (Properties.Num() == 1)
1503   Возвращает PropertyValues[0]
1505 Иначе
1505   Если (Properties.Num() == 2)
1508     Объявляет — float X = FCString::Atof(*PropertyValues[0]);
1509     Объявляет — float Y = FCString::Atof(*PropertyValues[1]);
1510     Объявляет — FVector2D Value(X, Y);
1511     Возвращает Value.ToString()
1514   Иначе
1514     Если (Properties.Num() == 3)
1516       Возвращает PropertyValues[0] + TEXT(",") + PropertyValues[1] + TEXT(",") + PropertyValues[2]
1518     Иначе
1518       Если (Properties.Num() == 4)
1520         Возвращает PropertyValues[0] + TEXT(",") + PropertyValues[1] + TEXT(",") + PropertyValues[2] + TEXT(",") + PropertyValues[3]
1523 Возвращает TEXT("")
```

<a id="sym-1334562"></a>

## UMaterialExpression::GetPropertyInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1526 · function

```
TArray<FProperty * > UMaterialExpression::GetPropertyInputs() const
```

AST · строки 1526–1581

```
1528 Объявляет — TArray<FProperty*> PropertyInputs;
1530 Объявляет — static FName OverridingInputPropertyMetaData("OverridingInputProperty");
1531 Объявляет — static FName ShowAsInputPinMetaData("ShowAsInputPin");
1532 Цикл — for (TFieldIterator<FProperty> InputIt(GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
1534   Объявляет — bool bCreateInput = false;
1535   Объявляет — FProperty* Property = *InputIt;
1537   Объявляет — bool bOverridingInputProperty = Property->HasMetaData(OverridingInputPropertyMetaData);
1539   Объявляет — const bool bEditAnywhere = Property->HasAnyPropertyFlags(CPF_Edit);
1541   Объявляет — const FString ShowAsInputPin = Property->GetMetaData(ShowAsInputPinMetaData);
1542   Объявляет — const bool bShowAsInputPin = ShowAsInputPin == TEXT("Primary") || ShowAsInputPin == TEXT("Advanced");
1544   Если (!bOverridingInputProperty && bEditAnywhere && bShowAsInputPin)
1547     Объявляет — FFieldClass* PropertyClass = Property->GetClass();
1548     Если (PropertyClass == FFloatProperty::StaticClass() || PropertyClass == FDoubleProperty::StaticClass() || PropertyClass == FIntProperty::StaticClass() || PropertyClass == FUInt32Property::StaticClass() || PropertyClass == FByteProperty::StaticClass() || PropertyClass == FBoolProperty::StaticClass() )
1556       Записывает в bCreateInput значение true
1558     Иначе
1558       Если (PropertyClass == FStructProperty::StaticClass())
1560         Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
1561         Объявляет — UScriptStruct* Struct = StructProperty->Struct;
1562         Если (Struct == TBaseStructure<FLinearColor>::Get() || Struct == TBaseStructure<FVector4>::Get() || Struct == TVariantStructure<FVector4d>::Get() || Struct == TBaseStructure<FVector>::Get() || Struct == TVariantStructure<FVector3f>::Get() || Struct == TBaseStructure<FVector2D>::Get() )
1570           Записывает в bCreateInput значение true
1574   Если (bCreateInput)
1576     Вызывает PropertyInputs.Add(Property)
1580 Возвращает PropertyInputs
```

<a id="sym-1334563"></a>

## UMaterialExpression::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1583 · function

```
void UMaterialExpression::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1583–1723

```
1585 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1587 Если (!GIsImportingT3D && !GIsTransacting && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive )
1589   Объявляет — FPropertyChangedEvent SubPropertyChangedEvent(nullptr, PropertyChangedEvent.ChangeType);
1593   Если (Material && !(Material->bIsPreviewMaterial || Material->bIsFunctionPreviewMaterial))
1595     Вызывает Material->PreEditChange(nullptr)
1596     Вызывает Material->PostEditChangeProperty(SubPropertyChangedEvent)
1598   Иначе
1598     Если (Function)
1600       Вызывает Function->PreEditChange(nullptr)
1601       Вызывает Function->PostEditChangeProperty(SubPropertyChangedEvent)
1606 Объявляет — FProperty* MemberPropertyThatChanged = PropertyChangedEvent.MemberProperty;
1607 Если (MemberPropertyThatChanged != nullptr && GraphNode)
1609   Объявляет — int32 PinIndex = -1;
1612   Объявляет — static FName OverridingInputPropertyMetaData("OverridingInputProperty");
1613   Если (MemberPropertyThatChanged->HasMetaData(OverridingInputPropertyMetaData))
1615     Объявляет — const FString& OverridingPropertyName = MemberPropertyThatChanged->GetMetaData(OverridingInputPropertyMetaData);
1616     Объявляет — FStructProperty* StructProp = FindFProperty<FStructProperty>(GetClass(), *OverridingPropertyName);
1617     Если (StructProp)
1619       Объявляет — const FExpressionInput* TargetInput = StructProp->ContainerPtrToValuePtr<FExpressionInput>(this);
1620       Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
1622         Если (TargetInput == It.Input)
1624           Записывает в PinIndex значение It.Index
1625           Выходит из ближайшего цикла или switch — break;
1630   Иначе
1633     Объявляет — const int32 NumInputs = CountInputs();
1634     Объявляет — TArray<FProperty*> PropertyInputs = GetPropertyInputs();
1635     Цикл — for (int32 i = 0; i < PropertyInputs.Num(); ++i)
1637       Если (MemberPropertyThatChanged->GetFName() == PropertyInputs[i]->GetFName())
1639         Записывает в PinIndex значение NumInputs + i
1644   Если (PinIndex > -1)
1646     Объявляет — const FString& NewDefaultValue = GetInputPinDefaultValue(PinIndex);
1649     Если (UEdGraphPin* Pin = GraphNode->GetPinAt(PinIndex))
1651       Вызывает Pin->Modify()
1652       Записывает в Pin->DefaultValue значение NewDefaultValue
1655       Если (IsA<UMaterialExpressionParameter>())
1658         Объявляет — const FName& ParameterName = static_cast<UMaterialExpressionParameter*>(this)->ParameterName;
1661         Объявляет — TArray<UMaterialExpressionParameter*> ParameterExpressions;
1662         Вызывает Material->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionParameter>(ParameterExpressions)
1664         Перебор — for (UMaterialExpressionParameter* ExpressionParameter : ParameterExpressions)
1667           Если (ExpressionParameter->GraphNode && ExpressionParameter->GetArchetype() == GetArchetype() && ExpressionParameter->ParameterName == ParameterName)
1670             Объявляет — UEdGraphPin* OtherPin = ExpressionParameter->GraphNode->GetPinAt(PinIndex);
1671             Если (ensure(OtherPin && Pin && OtherPin->GetName() == Pin->GetName()))
1673               Вызывает OtherPin->Modify()
1674               Записывает в OtherPin->DefaultValue значение NewDefaultValue
1681         Если (!GIsTransacting)
1683           Вызывает Material->PropagateExpressionParameterChanges(this)
1689     Объявляет — bool bInlineEditConditionToggle = MemberPropertyThatChanged->HasMetaData(TEXT("InlineEditConditionToggle"));
1690     Объявляет — bool bEditCondition = MemberPropertyThatChanged->HasMetaData(TEXT("EditCondition"));
1691     Если (bInlineEditConditionToggle || bEditCondition)
1693       Вызывает CastChecked<UMaterialGraphNode>(GraphNode)->RecreateAndLinkNode()
1698 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1699 Если ( PropertyThatChanged != nullptr )
1702   Записывает в bNeedToUpdatePreview значение true
1704   Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
1706   Объявляет — const FName ParameterName = "ParameterName";
1707   Если (PropertyName == ParameterName)
1709     Вызывает ValidateParameterName()
1712   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterialExpression, Desc) && !IsA(UMaterialExpressionComment::StaticClass()))
1714     Если (GraphNode)
1716       Вызывает GraphNode->Modify()
1717       Записывает в GraphNode->NodeComment значение Desc
1720     Записывает в bNeedToUpdatePreview значение false
```

<a id="sym-1334564"></a>

## UMaterialExpression::PostEditImport

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1725 · function

```
void UMaterialExpression::PostEditImport()
```

AST · строки 1725–1730

```
1727 Вызывает Super::PostEditImport()
1729 Вызывает UpdateParameterGuid(true, true)
```

<a id="sym-1334565"></a>

## UMaterialExpression::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1732 · function

```
bool UMaterialExpression::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1732–1794

```
1734 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
1735 Если (bIsEditable && InProperty != nullptr)
1751   Объявляет — static FName OverridingInputPropertyMetaData("OverridingInputProperty");
1753   Если (InProperty->HasMetaData(OverridingInputPropertyMetaData))
1755     Объявляет — const FString& OverridingPropertyName = InProperty->GetMetaData(OverridingInputPropertyMetaData);
1757     Объявляет — FStructProperty* StructProp = FindFProperty<FStructProperty>(GetClass(), *OverridingPropertyName);
1758     Если (ensure(StructProp != nullptr))
1760       Объявляет — static FName RequiredInputMetaData("RequiredInput");
1763       Если (ensure( StructProp->Struct->GetFName() == NAME_ExpressionInput && StructProp->ArrayDim == 1 && StructProp->HasMetaData(RequiredInputMetaData) && !StructProp->GetBoolMetaData(RequiredInputMetaData)))
1768         Объявляет — const FExpressionInput* Input = StructProp->ContainerPtrToValuePtr<FExpressionInput>(this);
1770         Если (Input->Expression != nullptr && Input->GetTracedInput().Expression != nullptr)
1772           Записывает в bIsEditable значение false
1778   Если (bIsEditable)
1781     Объявляет — const FString EditConditionPropertyName = InProperty->GetMetaData(TEXT("EditCondition"));
1782     Если (!EditConditionPropertyName.IsEmpty())
1784       Объявляет — FBoolProperty* EditConditionProperty = FindFProperty<FBoolProperty>(GetClass(), *EditConditionPropertyName);
1785       Если (EditConditionProperty)
1787         Записывает в bIsEditable значение *EditConditionProperty->ContainerPtrToValuePtr<bool>(this)
1793 Возвращает bIsEditable
```

<a id="sym-1334566"></a>

## UMaterialExpression::GetOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1796 · function

```
TArray<FExpressionOutput> & UMaterialExpression::GetOutputs()
```

Границы Ctags · строки 1796–1799

```
1798 Возвращает Outputs
```

<a id="sym-1334567"></a>

## UMaterialExpression::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1801 · function

```
TArrayView<FExpressionInput * > UMaterialExpression::GetInputsView()
```

AST · строки 1801–1804

```
1803 Возвращает CachedInputs
```

<a id="sym-1334568"></a>

## UMaterialExpression::CountInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1806 · function

```
int32 UMaterialExpression::CountInputs() const
```

AST · строки 1806–1814

```
1808 Объявляет — int32 Index = 0;
1809 Цикл с условием — while (const FExpressionInput* Input = GetInput(Index))
1811   Обновляет Index операцией += с 1
1813 Возвращает Index
```

<a id="sym-1334569"></a>

## UMaterialExpression::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1816 · function

```
FExpressionInput * UMaterialExpression::GetInput(int32 InputIndex)
```

AST · строки 1816–1819

```
1818 Возвращает InputIndex < CachedInputs.Num() ? CachedInputs[InputIndex] : nullptr
```

<a id="sym-1334570"></a>

## UMaterialExpression::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1821 · function

```
FName UMaterialExpression::GetInputName(int32 InputIndex) const
```

AST · строки 1821–1856

```
1823 Объявляет — int32 Index = 0;
1824 Цикл — for (TFieldIterator<FStructProperty> InputIt(GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
1826   Объявляет — FStructProperty* StructProp = *InputIt;
1827   Если (StructProp->Struct->GetFName() == NAME_ExpressionInput)
1829     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StructProp->ArrayDim; ArrayIndex++)
1831       Если (Index == InputIndex)
1833         Объявляет — FExpressionInput const* Input = StructProp->ContainerPtrToValuePtr<FExpressionInput>(this, ArrayIndex);
1835         Если (!Input->InputName.IsNone())
1837           Возвращает Input->InputName
1839         Иначе
1841           Объявляет — FName StructName = StructProp->GetFName();
1843           Если (StructProp->ArrayDim > 1)
1845             Записывает в StructName значение *FString::Printf(TEXT("%s_%d"), *StructName.ToString(), ArrayIndex)
1848           Возвращает StructName
1851       Операция — Index++
1855 Возвращает NAME_None
```

<a id="sym-1334571"></a>

## UMaterialExpression::GetCreationDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1858 · function

```
FText UMaterialExpression::GetCreationDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1858–1861

```
1860 Возвращает FText::GetEmpty()
```

<a id="sym-1334572"></a>

## UMaterialExpression::GetCreationName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1863 · function

```
FText UMaterialExpression::GetCreationName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1863–1866

```
1865 Возвращает FText::GetEmpty()
```

<a id="sym-1334573"></a>

## UMaterialExpression::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1868 · function

```
void UMaterialExpression::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 1868–1894

```
1870 Если (Desc.Len() > 0)
1872   Если (GraphNode)
1874     Вызывает GraphNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString().ParseIntoArrayLines(OutToolTip, false)
1877   Объявляет — TArray<FString> Multiline = TArray<FString>();
1878   Вызывает Desc.ParseIntoArrayLines(Multiline, false)
1880   Объявляет — TArray<FString> CurrentLines = TArray<FString>();
1881   Перебор — for (FString Line : Multiline)
1883     Если (Line.IsEmpty())
1885       Вызывает OutToolTip.Add(Line)
1887     Иначе
1889       Вызывает ConvertToMultilineToolTip(Line, 40, CurrentLines)
1890       Вызывает OutToolTip.Append(CurrentLines)
```

<a id="sym-1334574"></a>

## UMaterialExpression::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1896 · function

```
bool UMaterialExpression::IsInputConnectionRequired(int32 InputIndex) const
```

AST · строки 1896–1921

```
1898 Объявляет — int32 Index = 0;
1899 Цикл — for( TFieldIterator<FStructProperty> InputIt(GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated) ; InputIt ; ++InputIt )
1901   Объявляет — FStructProperty* StructProp = *InputIt;
1902   Если ( StructProp->Struct->GetFName() == NAME_ExpressionInput)
1904     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StructProp->ArrayDim; ArrayIndex++)
1906       Если ( Index == InputIndex )
1908         Объявляет — FExpressionInput const* Input = StructProp->ContainerPtrToValuePtr<FExpressionInput>(this, ArrayIndex);
1909         Объявляет — const TCHAR* MetaKey = TEXT("RequiredInput");
1911         Если ( StructProp->HasMetaData(MetaKey) )
1913           Возвращает StructProp->GetBoolMetaData(MetaKey)
1916       Операция — Index++
1920 Возвращает true
```

<a id="sym-1334575"></a>

## UMaterialExpression::GetInputType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1923 · function

```
uint32 UMaterialExpression::GetInputType(int32 InputIndex)
```

AST · строки 1923–1927

```
1926 Возвращает MCT_Float
```

<a id="sym-1334576"></a>

## UMaterialExpression::GetOutputType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1929 · function

```
uint32 UMaterialExpression::GetOutputType(int32 OutputIndex)
```

AST · строки 1929–1970

```
1933 Объявляет — EMaterialValueType CompositeResultOutput = GetCompositeOutput(OutputIndex);
1934 Если (CompositeResultOutput != MCT_Unknown)
1936   Возвращает CompositeResultOutput
1939 Объявляет — TArray<FExpressionOutput>& CurrentOutputs = GetOutputs();
1940 Если (!CurrentOutputs.IsValidIndex(OutputIndex))
1942   Возвращает MCT_Unknown
1945 Объявляет — FExpressionOutput& Output = CurrentOutputs[OutputIndex];
1946 Если (Output.Mask)
1948   Объявляет — int32 MaskChannelCount = (Output.MaskR ? 1 : 0) + (Output.MaskG ? 1 : 0) + (Output.MaskB ? 1 : 0) + (Output.MaskA ? 1 : 0);
1952   Выбор ветви — switch (MaskChannelCount)
1954     Ветка 1
1955       Возвращает MCT_Float
1956     Ветка 2
1957       Возвращает MCT_Float2
1958     Ветка 3
1959       Возвращает MCT_Float3
1960     Ветка 4
1961       Возвращает MCT_Float4
1962     Ветка default
1963       Возвращает MCT_Unknown
1966 Иначе
1968   Возвращает MCT_Float
```

<a id="sym-1334577"></a>

## UMaterialExpression::GetWidth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1972 · function

```
int32 UMaterialExpression::GetWidth() const
```

AST · строки 1972–1975

```
1974 Возвращает ME_STD_THUMBNAIL_SZ+(ME_STD_BORDER*2)
```

<a id="sym-1334578"></a>

## UMaterialExpression::GetHeight

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1977 · function

```
int32 UMaterialExpression::GetHeight() const
```

AST · строки 1977–1980

```
1979 Возвращает FMath::Max(ME_CAPTION_HEIGHT + (Outputs.Num() * ME_STD_TAB_HEIGHT),ME_CAPTION_HEIGHT+ME_STD_THUMBNAIL_SZ+(ME_STD_BORDER*2))
```

<a id="sym-1334579"></a>

## UMaterialExpression::UsesLeftGutter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1983 · function

```
bool UMaterialExpression::UsesLeftGutter() const
```

AST · строки 1983–1986

```
1985 Возвращает 0
```

<a id="sym-1334580"></a>

## UMaterialExpression::UsesRightGutter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1990 · function

```
bool UMaterialExpression::UsesRightGutter() const
```

AST · строки 1990–1993

```
1992 Возвращает 0
```

<a id="sym-1334581"></a>

## UMaterialExpression::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 1995 · function

```
void UMaterialExpression::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 1995–1998

```
1997 Вызывает OutCaptions.Add(TEXT("Expression"))
```

<a id="sym-1334582"></a>

## UMaterialExpression::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2000 · function

```
FString UMaterialExpression::GetDescription() const
```

AST · строки 2000–2028

```
2003 Объявляет — TArray<FString> Captions;
2004 Вызывает GetCaption(Captions)
2007 Если (Captions.IsEmpty())
2009   Вызывает UMaterialExpression::GetCaption(Captions)
2010   Вызывает check(!Captions.IsEmpty())
2013 Если (Captions.Num() > 1)
2015   Объявляет — FString Result = Captions[0];
2016   Цикл — for (int32 Index = 1; Index < Captions.Num(); ++Index)
2018     Обновляет Result операцией += с TEXT(" ")
2019     Обновляет Result операцией += с Captions[Index]
2022   Возвращает Result
2024 Иначе
2026   Возвращает Captions[0]
```

<a id="sym-1334583"></a>

## UMaterialExpression::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2030 · function

```
void UMaterialExpression::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 2030–2055

```
2032 Если (InputIndex != INDEX_NONE)
2034   Цикл — for( TFieldIterator<FStructProperty> InputIt(GetClass()) ; InputIt ; ++InputIt )
2036     Объявляет — FStructProperty* StructProp = *InputIt;
2037     Если ( StructProp->Struct->GetFName() == NAME_ExpressionInput )
2039       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StructProp->ArrayDim; ArrayIndex++)
2041         Если (!InputIndex)
2043           Если (StructProp->HasMetaData(TEXT("tooltip")))
2046             Вызывает ConvertToMultilineToolTip(StructProp->GetToolTipText().ToString(), 40, OutToolTip)
2048           Завершает вызов без значения
2050         Операция — InputIndex--
```

<a id="sym-1334584"></a>

## UMaterialExpression::CompilerError

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2057 · function

```
int32 UMaterialExpression::CompilerError(FMaterialCompiler * Compiler,const TCHAR * pcMessage)
```

AST · строки 2057–2062

```
2059 Объявляет — TArray<FString> Captions;
2060 Вызывает GetCaption(Captions)
2061 Возвращает Compiler->Errorf(TEXT("%s> %s"), Desc.Len() > 0 ? *Desc : *Captions[0], pcMessage)
```

<a id="sym-1334585"></a>

## UMaterialExpression::Modify

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2064 · function

```
bool UMaterialExpression::Modify(bool bAlwaysMarkDirty)
```

AST · строки 2064–2069

```
2066 Записывает в bNeedToUpdatePreview значение true
2068 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1334586"></a>

## UMaterialExpression::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2071 · function

```
bool UMaterialExpression::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 2071–2080

```
2073 Если (FCString::Stristr(SearchQuery, TEXT("NAME=")) != nullptr)
2075   Объявляет — FString SearchString(SearchQuery);
2076   Вызывает SearchString.RightInline(SearchString.Len() - 5, EAllowShrinking::No)
2077   Возвращает (GetName().Contains(SearchString) )
2079 Возвращает Desc.Contains(SearchQuery)
```

<a id="sym-1334587"></a>

## UMaterialExpression::DeepSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2082 · function

```
bool UMaterialExpression::DeepSearchQuery(const TCHAR * SearchQuery,TSharedPtr<FFindInMaterialResult> SearchResult)
```

AST · строки 2082–2086

```
2085 Возвращает GetName().Contains(SearchQuery) || MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334588"></a>

## UMaterialExpression::IsExpressionConnected

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2088 · function

```
bool UMaterialExpression::IsExpressionConnected(FExpressionInput * Input,int32 OutputIndex)
```

AST · строки 2088–2091

```
2090 Возвращает Input->OutputIndex == OutputIndex && Input->Expression == this
```

<a id="sym-1334589"></a>

## UMaterialExpression::ConnectExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2093 · function

```
void UMaterialExpression::ConnectExpression(FExpressionInput * Input,int32 OutputIndex)
```

AST · строки 2093–2106

```
2095 Если ( Input && OutputIndex >= 0 && OutputIndex < Outputs.Num() )
2097   Объявляет — FExpressionOutput& Output = Outputs[OutputIndex];
2098   Записывает в Input->Expression значение this
2099   Записывает в Input->OutputIndex значение OutputIndex
2100   Записывает в Input->Mask значение Output.Mask
2101   Записывает в Input->MaskR значение Output.MaskR
2102   Записывает в Input->MaskG значение Output.MaskG
2103   Записывает в Input->MaskB значение Output.MaskB
2104   Записывает в Input->MaskA значение Output.MaskA
```

<a id="sym-1334590"></a>

## UMaterialExpression::UpdateMaterialExpressionGuid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2109 · function

```
void UMaterialExpression::UpdateMaterialExpressionGuid(bool bForceGeneration,bool bAllowMarkingPackageDirty)
```

AST · строки 2109–2126

```
2112 Если (GIsEditor && !IsRunningGame() && !GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
2114   Объявляет — FGuid& Guid = GetMaterialExpressionId();
2116   Если (bForceGeneration || !Guid.IsValid())
2118     Записывает в Guid значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::Expression)
2120     Если (bAllowMarkingPackageDirty)
2122       Вызывает MarkPackageDirty()
```

<a id="sym-1334591"></a>

## UMaterialExpression::UpdateParameterGuid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2129 · function

```
void UMaterialExpression::UpdateParameterGuid(bool bForceGeneration,bool bAllowMarkingPackageDirty)
```

AST · строки 2129–2154

```
2131 Если (bIsParameterExpression)
2134   Если (GIsEditor && !IsRunningGame())
2136     Если (GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
2138       Завершает вызов без значения
2141     Объявляет — FGuid& Guid = GetParameterExpressionId();
2143     Если (bForceGeneration || !Guid.IsValid())
2145       Записывает в Guid значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::Parameter)
2147       Если (bAllowMarkingPackageDirty)
2149         Вызывает MarkPackageDirty()
```

<a id="sym-1334592"></a>

## IsPreviewUnlitMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2162 · function

```
bool IsPreviewUnlitMaterial(const UMaterial * InMaterial)
```

AST · строки 2162–2165

```
2164 Возвращает InMaterial && InMaterial->MaterialDomain != MD_Surface && InMaterial->bIsPreviewMaterial && InMaterial->IsA(UPreviewMaterial::StaticClass())
```

<a id="sym-1334593"></a>

## UMaterialExpression::ConnectToPreviewMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2167 · function

```
void UMaterialExpression::ConnectToPreviewMaterial(UMaterial * InMaterial,int32 OutputIndex)
```

AST · строки 2167–2255

```
2170 Если (InMaterial && OutputIndex >= 0 && OutputIndex < Outputs.Num())
2172   Если (Substrate::IsSubstrateEnabled())
2174     Если (IsResultSubstrateMaterial(0))
2176       Если (IsPreviewUnlitMaterial(InMaterial))
2178         Вызывает InMaterial->SetShadingModel(MSM_Unlit)
2180       Иначе
2182         Вызывает InMaterial->SetShadingModel(MSM_DefaultLit)
2184       Записывает в InMaterial->bUseMaterialAttributes значение false
2185       Объявляет — FExpressionInput* MaterialInput = InMaterial->GetExpressionInputForProperty(MP_FrontMaterial);
2186       Вызывает check(MaterialInput)
2187       Вызывает ConnectExpression(MaterialInput, OutputIndex)
2189     Иначе
2189       Если (IsResultMaterialAttributes(0))
2192         Если (!InMaterial->IsShadingModelFromMaterialExpression())
2195           Вызывает InMaterial->SetShadingModel(MSM_DefaultLit)
2196           Записывает в InMaterial->bUseMaterialAttributes значение false
2198         Иначе
2200           Записывает в InMaterial->bUseMaterialAttributes значение true
2202         Объявляет — FExpressionInput* MaterialInput = InMaterial->GetExpressionInputForProperty(MP_MaterialAttributes);
2203         Вызывает check(MaterialInput)
2204         Вызывает ConnectExpression( MaterialInput, OutputIndex )
2207         Объявляет — UMaterialExpressionSubstrateConvertMaterialAttributes* ConvertAttributeNode = NewObject<UMaterialExpressionSubstrateConvertMaterialAttributes>(this);
2208         Записывает в ConvertAttributeNode->Material значение InMaterial
2209         Вызывает ConvertAttributeNode->MaterialAttributes.Connect(OutputIndex, this)
2210         Если (IsPreviewUnlitMaterial(InMaterial))
2212           Записывает в ConvertAttributeNode->ShadingModelOverride значение MSM_Unlit
2214         Иначе
2216           Записывает в ConvertAttributeNode->ShadingModelOverride значение MSM_DefaultLit
2220         Если (UMaterialEditorOnlyData* MaterialEditorOnlyData = InMaterial->GetEditorOnlyData())
2222           Вызывает MaterialEditorOnlyData->FrontMaterial.Connect(0, ConvertAttributeNode)
2225       Иначе
2227         Вызывает InMaterial->SetShadingModel(MSM_Unlit)
2228         Объявляет — UMaterialExpressionSubstrateUnlitBSDF* UnlitBSDF = NewObject<UMaterialExpressionSubstrateUnlitBSDF>(this);
2229         Вызывает UnlitBSDF->EmissiveColor.Connect(OutputIndex, this)
2231         Объявляет — FExpressionInput* MaterialInput = InMaterial->GetExpressionInputForProperty(MP_FrontMaterial);
2232         Вызывает check(MaterialInput)
2233         Вызывает MaterialInput->Connect(0, UnlitBSDF)
2236   Иначе
2236     Если (IsResultMaterialAttributes(0))
2238       Вызывает InMaterial->SetShadingModel(MSM_DefaultLit)
2239       Записывает в InMaterial->bUseMaterialAttributes значение true
2240       Объявляет — FExpressionInput* MaterialInput = InMaterial->GetExpressionInputForProperty(MP_MaterialAttributes);
2241       Вызывает check(MaterialInput)
2242       Вызывает ConnectExpression( MaterialInput, OutputIndex )
2244     Иначе
2246       Вызывает InMaterial->SetShadingModel(MSM_Unlit)
2247       Записывает в InMaterial->bUseMaterialAttributes значение false
2250       Объявляет — FExpressionInput* MaterialInput = InMaterial->GetExpressionInputForProperty(MP_EmissiveColor);
2251       Вызывает check(MaterialInput)
2252       Вызывает ConnectExpression( MaterialInput, OutputIndex )
```

<a id="sym-1334594"></a>

## UMaterialExpression::ValidateState

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2258 · function

```
void UMaterialExpression::ValidateState()
```

AST · строки 2258–2260

```
2259 Пустое тело функции.
```

<a id="sym-1334595"></a>

## UMaterialExpression::ShouldShowPreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2264 · function

```
bool UMaterialExpression::ShouldShowPreview() const
```

AST · строки 2264–2267

```
2266 Возвращает !bHidePreviewWindow && !bCollapsed
```

<a id="sym-1334596"></a>

## UMaterialExpression::GetAllInputExpressions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2269 · function

```
bool UMaterialExpression::GetAllInputExpressions(TArray<UMaterialExpression * > & InputExpressions)
```

AST · строки 2269–2291

```
2272 Если (!InputExpressions.Contains(this))
2274   Объявляет — bool bFoundRepeat = false;
2275   Вызывает InputExpressions.Add(this)
2277   Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
2279     Если (It->Expression && It->Expression->GetAllInputExpressions(InputExpressions))
2281       Записывает в bFoundRepeat значение true
2285   Возвращает bFoundRepeat
2287 Иначе
2289   Возвращает true
```

<a id="sym-1334597"></a>

## UMaterialExpression::CanRenameNode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2293 · function

```
bool UMaterialExpression::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2293–2296

```
2295 Возвращает false
```

<a id="sym-1334598"></a>

## UMaterialExpression::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2298 · function

```
FString UMaterialExpression::GetEditableName() const
```

AST · строки 2298–2303

```
2301 Вызывает check(false)
2302 Возвращает TEXT("")
```

<a id="sym-1334599"></a>

## UMaterialExpression::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2305 · function

```
void UMaterialExpression::SetEditableName(const FString & NewName)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2305–2309

```
2308 Вызывает check(false)
```

<a id="sym-1334600"></a>

## UMaterialExpression::GetParameterType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2311 · function

```
EMaterialParameterType UMaterialExpression::GetParameterType() const
```

AST · строки 2311–2319

```
2313 Объявляет — FMaterialParameterMetadata Meta;
2314 Если (GetParameterValue(Meta))
2316   Возвращает Meta.Value.Type
2318 Возвращает EMaterialParameterType::None
```

<a id="sym-1334601"></a>

## UMaterialExpression::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2321 · function

```
void UMaterialExpression::ValidateParameterName(const bool bAllowDuplicateName)
```

AST · строки 2321–2324

```
2322 Пустое тело функции.
```

<a id="sym-1334602"></a>

## UMaterialExpression::HasClassAndNameCollision

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2326 · function

```
bool UMaterialExpression::HasClassAndNameCollision(UMaterialExpression * OtherExpression) const
```

AST · строки 2326–2329

```
2328 Возвращает GetClass() == OtherExpression->GetClass()
```

<a id="sym-1334603"></a>

## UMaterialExpression::HasConnectedOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2332 · function

```
bool UMaterialExpression::HasConnectedOutputs() const
```

AST · строки 2332–2352

```
2334 Объявляет — bool bIsConnected = !GraphNode;
2335 Если (GraphNode)
2337   Объявляет — UMaterialGraphNode* MatGraphNode = Cast<UMaterialGraphNode>(GraphNode);
2338   Если (MatGraphNode)
2340     Перебор — for (UEdGraphPin* Pin : MatGraphNode->Pins)
2342       Если (Pin->Direction == EGPD_Output && Pin->LinkedTo.Num() > 0)
2345         Записывает в bIsConnected значение true
2346         Выходит из ближайшего цикла или switch — break;
2351 Возвращает bIsConnected
```

<a id="sym-1334604"></a>

## UMaterialExpression::FContainsInputLoopInternalExpressionStack::FContainsInputLoopInternalExpressionStack

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2359 · function

```
UMaterialExpression::FContainsInputLoopInternalExpressionStack::FContainsInputLoopInternalExpressionStack(const UMaterialExpression * Expression,const FContainsInputLoopInternalExpressionStack * Previous)
```

AST · строки 2359–2362

```
2360 Инициализирует — : Expression{ Expression } , Previous{ Previous }
2362 Пустое тело функции.
```

<a id="sym-1334605"></a>

## UMaterialExpression::FContainsInputLoopInternalExpressionStack::Contains

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2364 · function

```
bool UMaterialExpression::FContainsInputLoopInternalExpressionStack::Contains(const UMaterialExpression * OtherExpression) const
```

AST · строки 2364–2376

```
2366 Объявляет — const FContainsInputLoopInternalExpressionStack* Node = this;
2367 Цикл с условием — while (Node->Expression)
2369   Если (Node->Expression == OtherExpression)
2371     Возвращает true
2373   Записывает в Node значение Node->Previous
2375 Возвращает false
```

<a id="sym-1334606"></a>

## UMaterialExpression::ContainsInputLoop

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2379 · function

```
bool UMaterialExpression::ContainsInputLoop(const bool bStopOnFunctionCall)
```

AST · строки 2379–2384

```
2381 Объявляет — FContainsInputLoopInternalExpressionStack ExpressionStack{ nullptr, nullptr };
2382 Объявляет — TSet<UMaterialExpression*> VisitedExpressions;
2383 Возвращает ContainsInputLoopInternal(ExpressionStack, VisitedExpressions, bStopOnFunctionCall)
```

<a id="sym-1334607"></a>

## UMaterialExpression::ContainsInputLoop

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2386 · function

```
bool UMaterialExpression::ContainsInputLoop(TSet<UMaterialExpression * > & VisitedExpressions,const bool bStopOnFunctionCall)
```

AST · строки 2386–2394

```
2388 Если (VisitedExpressions.Contains(this))
2390   Возвращает false
2392 Объявляет — FContainsInputLoopInternalExpressionStack ExpressionStack{ nullptr, nullptr };
2393 Возвращает ContainsInputLoopInternal(ExpressionStack, VisitedExpressions, bStopOnFunctionCall)
```

<a id="sym-1334608"></a>

## UMaterialExpression::ContainsInputLoopInternal

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2396 · function

```
bool UMaterialExpression::ContainsInputLoopInternal(const FContainsInputLoopInternalExpressionStack & ExpressionStack,TSet<UMaterialExpression * > & VisitedExpressions,const bool bStopOnFunctionCall)
```

AST · строки 2396–2438

```
2398 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
2400   Объявляет — UMaterialExpression* InputExpression = It->Expression;
2401   Если (!InputExpression)
2403     Переходит к следующей итерации — continue;
2408   Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(InputExpression);
2409   Объявляет — UMaterialExpressionMaterialAttributeLayers* Layers = Cast<UMaterialExpressionMaterialAttributeLayers>(InputExpression);
2410   Если (bStopOnFunctionCall && (FunctionCall || Layers))
2412     Переходит к следующей итерации — continue;
2416   Если (ExpressionStack.Contains(InputExpression))
2418     Возвращает true
2422   Объявляет — bool bAlreadyVisited = false;
2423   Вызывает VisitedExpressions.Add(InputExpression, &bAlreadyVisited)
2424   Если (bAlreadyVisited)
2426     Переходит к следующей итерации — continue;
2430   Объявляет — FContainsInputLoopInternalExpressionStack ExpressionStackWithThisInput{ InputExpression, &ExpressionStack };
2431   Если (InputExpression->ContainsInputLoopInternal(ExpressionStackWithThisInput, VisitedExpressions, bStopOnFunctionCall))
2433     Возвращает true
2437 Возвращает false
```

<a id="sym-1334609"></a>

## UMaterialExpression::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2440 · function

```
bool UMaterialExpression::IsUsingNewHLSLGenerator() const
```

AST · строки 2440–2451

```
2442 Если (Material)
2444   Возвращает Material->IsUsingNewHLSLGenerator()
2446 Если (Function)
2448   Возвращает Function->IsUsingNewHLSLGenerator()
2450 Возвращает false
```

<a id="sym-1334610"></a>

## UMaterialExpression::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2453 · function

```
FSubstrateOperator * UMaterialExpression::SubstrateGenerateMaterialTopologyTree(class FMaterialCompiler * Compiler,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2453–2457

```
2456 Возвращает SubstrateGenerateMaterialTopologyTree(Compiler->GetSubstrateTranslatorData(), Parent, OutputIndex)
```

<a id="sym-1334611"></a>

## UMaterialExpression::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2459 · function

```
FSubstrateOperator * UMaterialExpression::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 2459–2463

```
2461 Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("%s nodes type does not support generating/processing/flowing Substrate data.\nPlease reach out to your development team for implementation, if it is supported and can be implemented."), *GetClass()->GetName()))
2462 Возвращает nullptr
```

<a id="sym-1334612"></a>

## UMaterialExpression::IsAllowedIn

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2467 · function

```
bool UMaterialExpression::IsAllowedIn(const UObject * MaterialOrFunction) const
```

AST · строки 2467–2471

```
2470 Возвращает IsExpressionClassPermitted(GetClass())
```

<a id="sym-1334613"></a>

## UMaterialExpressionTextureBase::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2474 · function

```
void UMaterialExpressionTextureBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2474–2516

```
2476 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
2478 Если (IsDefaultMeshpaintTexture && PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, IsDefaultMeshpaintTexture))
2482   Если (!Material)
2484     Завершает вызов без значения
2488   Перебор — for (UMaterialExpression* Expression : this->Material->GetMaterial()->GetExpressions())
2490     Объявляет — UMaterialExpressionTextureBase* TextureSample = Cast<UMaterialExpressionTextureBase>(Expression);
2491     Если (TextureSample != nullptr && TextureSample != this)
2493       Если (TextureSample->IsDefaultMeshpaintTexture)
2495         Объявляет — FText ErrorMessage = LOCTEXT("MeshPaintDefaultTextureErrorDefault","Only one texture can be set as the Mesh Paint Default Texture, disabling previous default");
2496         Если (TextureSample->Texture != nullptr)
2498           Объявляет — FFormatNamedArguments Args;
2499           Вызывает Args.Add( TEXT("TextureName"), FText::FromString( TextureSample->Texture->GetName() ) )
2500           Записывает в ErrorMessage значение FText::Format(LOCTEXT("MeshPaintDefaultTextureErrorTextureKnown","Only one texture can be set as the Mesh Paint Default Texture, disabling {TextureName}"), Args )
2504         Объявляет — FNotificationInfo Info( ErrorMessage );
2505         Записывает в Info.ExpireDuration значение 5.0f
2506         Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
2508         Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2511         Записывает в TextureSample->IsDefaultMeshpaintTexture значение false
```

<a id="sym-1334614"></a>

## UMaterialExpressionTextureBase::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2518 · function

```
FString UMaterialExpressionTextureBase::GetDescription() const
```

AST · строки 2518–2526

```
2520 Объявляет — FString Result = Super::GetDescription();
2521 Обновляет Result операцией += с TEXT(" (")
2522 Обновляет Result операцией += с Texture ? Texture->GetName() : TEXT("None")
2523 Обновляет Result операцией += с TEXT(")")
2525 Возвращает Result
```

<a id="sym-1334615"></a>

## UMaterialExpressionTextureBase::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2528 · function

```
bool UMaterialExpressionTextureBase::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 2528–2536

```
2530 Если (Texture != nullptr && Texture->GetName().Contains(SearchQuery))
2532   Возвращает true
2535 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334616"></a>

## UMaterialExpressionTextureBase::GetPreviewOverlayText

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2538 · function

```
FText UMaterialExpressionTextureBase::GetPreviewOverlayText() const
```

AST · строки 2538–2548

```
2540 Если (IsVirtualSamplerType(SamplerType))
2542   Возвращает LOCTEXT("VT", "VT")
2544 Иначе
2546   Возвращает FText()
```

<a id="sym-1334617"></a>

## UMaterialExpressionTextureBase::AutoSetSampleType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2550 · function

```
void UMaterialExpressionTextureBase::AutoSetSampleType()
```

AST · строки 2550–2556

```
2552 Если (Texture)
2554   Записывает в SamplerType значение MaterialExpressionUtils::GetSamplerTypeForTexture(Texture)
```

<a id="sym-1334618"></a>

## UMaterialExpressionTextureBase::GetSamplerTypeForTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2558 · function

```
EMaterialSamplerType UMaterialExpressionTextureBase::GetSamplerTypeForTexture(const UTexture * Texture,bool ForceNoVT)
```

Возвращает результат MaterialExpressionUtils::GetSamplerTypeForTexture с аргументами Texture, ForceNoVT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2558–2561

```
2560 Возвращает MaterialExpressionUtils::GetSamplerTypeForTexture(Texture, ForceNoVT)
```

<a id="sym-1334619"></a>

## UMaterialExpressionTextureBase::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2565 · function

```
UObject * UMaterialExpressionTextureBase::GetReferencedTexture() const
```

AST · строки 2565–2568

```
2567 Возвращает Texture
```

<a id="sym-1334620"></a>

## UMaterialExpressionTextureSample::UMaterialExpressionTextureSample

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2570 · function

```
UMaterialExpressionTextureSample::UMaterialExpressionTextureSample(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2570–2593

```
2571 Инициализирует — : Super(ObjectInitializer)
2573 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2574   Вызывает Outputs.Reset()
2575   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
2576   Вызывает Outputs.Add(FExpressionOutput(TEXT("R"), 1, 1, 0, 0, 0))
2577   Вызывает Outputs.Add(FExpressionOutput(TEXT("G"), 1, 0, 1, 0, 0))
2578   Вызывает Outputs.Add(FExpressionOutput(TEXT("B"), 1, 0, 0, 1, 0))
2579   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
2580   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
2582   Записывает в bShowOutputNameOnPin значение true
2583   Записывает в bShowTextureInputPin значение true
2584   Записывает в bCollapsed значение false
2586   Записывает в MipValueMode значение TMVM_None
2587   Записывает в ConstCoordinate значение 0
2588   Записывает в ConstMipValue значение INDEX_NONE
2589   Записывает в AutomaticViewMipBias значение true
2591   Вызывает ApplyChannelNames()
```

<a id="sym-1334621"></a>

## UMaterialExpressionTextureSample::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2596 · function

```
bool UMaterialExpressionTextureSample::CanEditChange(const FProperty * InProperty) const
```

AST · строки 2596–2623

```
2598 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
2599 Если (bIsEditable && InProperty != nullptr)
2601   Объявляет — FName PropertyFName = InProperty->GetFName();
2603   Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureSample, ConstMipValue))
2605     Записывает в bIsEditable значение MipValueMode == TMVM_MipLevel || MipValueMode == TMVM_MipBias
2607   Иначе
2607     Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureSample, ConstCoordinate))
2609       Записывает в bIsEditable значение !Coordinates.GetTracedInput().Expression
2611     Иначе
2611       Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureSample, Texture))
2614         Записывает в bIsEditable значение TextureObject.GetTracedInput().Expression == nullptr
2616       Иначе
2616         Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureSample, AutomaticViewMipBias))
2618           Записывает в bIsEditable значение AutomaticViewMipBiasValue.GetTracedInput().Expression == nullptr
2622 Возвращает bIsEditable
```

<a id="sym-1334622"></a>

## UMaterialExpressionTextureSample::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2625 · function

```
void UMaterialExpressionTextureSample::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2625–2656

```
2627 Если ( PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Texture) )
2629   Если ( Texture )
2631     Вызывает AutoSetSampleType()
2632     Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
2636 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, MipValueMode))
2638   Если (GraphNode)
2640     Вызывает GraphNode->ReconstructNode()
2644 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, ChannelNames))
2646   Вызывает ApplyChannelNames()
2648   Если (GraphNode)
2650     Вызывает GraphNode->ReconstructNode()
2655 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
```

<a id="sym-1334623"></a>

## UMaterialExpressionTextureSample::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2658 · function

```
void UMaterialExpressionTextureSample::PostLoad()
```

AST · строки 2658–2667

```
2660 Вызывает Super::PostLoad()
2663 Если (!bShowTextureInputPin && TextureObject.Expression)
2665   Записывает в TextureObject.Expression значение nullptr
```

<a id="sym-1334624"></a>

## UMaterialExpressionTextureSample::ApplyChannelNames

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2669 · function

```
void UMaterialExpressionTextureSample::ApplyChannelNames()
```

AST · строки 2669–2682

```
2671 Объявляет — static const FName Red("R");
2672 Объявляет — static const FName Green("G");
2673 Объявляет — static const FName Blue("B");
2674 Объявляет — static const FName Alpha("A");
2675 Если (GetOutputValueType(0) != MCT_Texture)
2677   Записывает в Outputs[1].OutputName значение !ChannelNames.R.IsEmpty() ? FName(*ChannelNames.R.ToString()) : Red
2678   Записывает в Outputs[2].OutputName значение !ChannelNames.G.IsEmpty() ? FName(*ChannelNames.G.ToString()) : Green
2679   Записывает в Outputs[3].OutputName значение !ChannelNames.B.IsEmpty() ? FName(*ChannelNames.B.ToString()) : Blue
2680   Записывает в Outputs[4].OutputName значение !ChannelNames.A.IsEmpty() ? FName(*ChannelNames.A.ToString()) : Alpha
```

<a id="sym-1334625"></a>

## UMaterialExpressionTextureSample::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2684 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionTextureSample::GetInputsView()
```

AST · строки 2684–2693

```
2686 Вызывает CachedInputs.Empty()
2687 Объявляет — uint32 InputIndex = 0;
2688 Цикл с условием — while (FExpressionInput* Ptr = GetInput(InputIndex++))
2690   Вызывает CachedInputs.Add(Ptr)
2692 Возвращает CachedInputs
```

<a id="sym-1334626"></a>

## UMaterialExpressionTextureSample::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2697 · function

```
FExpressionInput * UMaterialExpressionTextureSample::GetInput(int32 InputIndex)
```

AST · строки 2697–2719

```
2699 Вызывает IF_INPUT_RETURN(Coordinates)
2701 Если (bShowTextureInputPin)
2703   Вызывает IF_INPUT_RETURN(TextureObject)
2706 Если (MipValueMode == TMVM_Derivative)
2708   Вызывает IF_INPUT_RETURN(CoordinatesDX)
2709   Вызывает IF_INPUT_RETURN(CoordinatesDY)
2711 Иначе
2711   Если (MipValueMode != TMVM_None)
2713     Вызывает IF_INPUT_RETURN(MipValue)
2716 Вызывает IF_INPUT_RETURN(AutomaticViewMipBiasValue)
2718 Возвращает nullptr
```

<a id="sym-1334627"></a>

## UMaterialExpressionTextureSample::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2724 · function

```
FName UMaterialExpressionTextureSample::GetInputName(int32 InputIndex) const
```

AST · строки 2724–2757

```
2727 Вызывает IF_INPUT_RETURN(TEXT("Coordinates"))
2729 Если (bShowTextureInputPin)
2732   Вызывает IF_INPUT_RETURN(TEXT("TextureObject"))
2735 Если (MipValueMode == TMVM_MipLevel)
2738   Вызывает IF_INPUT_RETURN(TEXT("MipLevel"))
2740 Иначе
2740   Если (MipValueMode == TMVM_MipBias)
2743     Вызывает IF_INPUT_RETURN(TEXT("MipBias"))
2745   Иначе
2745     Если (MipValueMode == TMVM_Derivative)
2748       Вызывает IF_INPUT_RETURN(TEXT("DDX(UVs)"))
2750       Вызывает IF_INPUT_RETURN(TEXT("DDY(UVs)"))
2754 Вызывает IF_INPUT_RETURN(TEXT("Apply View MipBias"))
2756 Возвращает TEXT("")
```

<a id="sym-1334628"></a>

## UMaterialExpressionTextureBase::VerifySamplerType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2760 · function

```
bool UMaterialExpressionTextureBase::VerifySamplerType(const FString & TexturePathName,EMaterialSamplerType CorrectSamplerType,bool bSRGB,EMaterialSamplerType SamplerType,FString & OutErrorMessage)
```

Возвращает результат MaterialExpressionUtils::VerifySamplerType с аргументами TexturePathName, CorrectSamplerType, bSRGB, SamplerType, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2760–2763

```
2762 Возвращает MaterialExpressionUtils::VerifySamplerType(TexturePathName, CorrectSamplerType, bSRGB, SamplerType, OutErrorMessage)
```

<a id="sym-1334629"></a>

## UMaterialExpressionTextureBase::VerifySamplerType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2765 · function

```
bool UMaterialExpressionTextureBase::VerifySamplerType(EShaderPlatform ShaderPlatform,const ITargetPlatform * TargetPlatform,const UTexture * Texture,EMaterialSamplerType SamplerType,FString & OutErrorMessage)
```

Возвращает результат MaterialExpressionUtils::VerifySamplerType с аргументами ShaderPlatform, TargetPlatform, Texture, SamplerType, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2765–2768

```
2767 Возвращает MaterialExpressionUtils::VerifySamplerType(ShaderPlatform, TargetPlatform, Texture, SamplerType, OutErrorMessage)
```

<a id="sym-1334630"></a>

## UMaterialExpressionTextureSample::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2770 · function

```
int32 UMaterialExpressionTextureSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 2770–2928

```
2772 Объявляет — UMaterialExpression* InputExpression = TextureObject.GetTracedInput().Expression;
2774 Если (Texture || InputExpression)
2776   Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
2777   Объявляет — int32 TextureCodeIndex = INDEX_NONE;
2779   Объявляет — bool bDoAutomaticViewMipBias = AutomaticViewMipBias;
2780   Если (AutomaticViewMipBiasValue.GetTracedInput().Expression)
2782     Объявляет — bool bSucceeded;
2783     Объявляет — bool bValue = Compiler->GetStaticBoolValue(AutomaticViewMipBiasValue.Compile(Compiler), bSucceeded);
2785     Если (bSucceeded)
2787       Записывает в bDoAutomaticViewMipBias значение bValue
2791   Если (InputExpression)
2793     Записывает в TextureCodeIndex значение TextureObject.Compile(Compiler)
2795   Иначе
2795     Если (SamplerType == SAMPLERTYPE_External)
2797       Записывает в TextureCodeIndex значение Compiler->ExternalTexture(Texture, TextureReferenceIndex)
2799     Иначе
2801       Записывает в TextureCodeIndex значение Compiler->Texture(Texture, TextureReferenceIndex, SamplerType, SamplerSource, MipValueMode)
2804   Если (TextureCodeIndex == INDEX_NONE)
2807     Возвращает INDEX_NONE
2810   Объявляет — EMaterialValueType TextureType = Compiler->GetParameterType(TextureCodeIndex);
2812   Объявляет — auto CheckForMissingUVWInput = [this, Compiler, TextureType](int32 ExpressionInput) -> TOptional<int32> { const EMaterialValueType TypesToCheck = EMaterialValueType(MCT_TextureCube | MCT_VolumeTexture | MCT_Texture2DArray | MCT_TextureCubeArray); if (ExpressionInput != INDEX_NONE && (TextureType & TypesToCheck) != 0 && !Coordinates.GetTracedInput().Expression) { if (TextureType == MCT_TextureCube) { return CompilerError(Compiler, TEXT("UVW input required for cubemap sample")); } else if (TextureType == MCT_VolumeTexture) { return CompilerError(Compiler, TEXT("UVW input required for volume sample")); } else if (TextureType == MCT_Texture2DArray) { return CompilerError(Compiler, TEXT("UVW input required for texturearray sample")); } else if (TextureType == MCT_TextureCubeArray) { return CompilerError(Compiler, TEXT("UVWX input required for texturecubearray sample")); } } return TOptional<int32>(); };
2838   Объявляет — auto GetCoordinateIndex = [this, Compiler](int32 ExpressionInput, EMaterialSamplerType EffectiveSamplerType, const TOptional<FName>& EffectiveParameterName) { int32 CoordinateIndex = Coordinates.GetTracedInput().Expression ? Coordinates.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false); // If the sampler type is an external texture, we have might have a scale/bias to apply to the UV coordinates. // Generate that code for the TextureReferenceIndex here so we compile it using the correct texture based on possible reroute textures above if (EffectiveSamplerType == SAMPLERTYPE_External) { CoordinateIndex = CompileExternalTextureCoordinates(Compiler, CoordinateIndex, ExpressionInput, EffectiveParameterName); } return CoordinateIndex; };
2852   Если ((TextureType & MCT_TextureCollection) != 0 && SamplerSource == SSM_FromTextureAsset)
2854     Возвращает CompilerError(Compiler, TEXT("Texture Collections do not provide a sampler, please choose something other than 'From texture asset'"))
2857   Если (TextureType & (MCT_TextureCollection | MCT_TextureMeshPaint))
2861     Если (TOptional<int32> MissingError = CheckForMissingUVWInput(TextureCodeIndex))
2863       Возвращает *MissingError
2866     Объявляет — const int32 CoordinateIndex = GetCoordinateIndex(TextureReferenceIndex, SamplerType, {});
2868     Возвращает Compiler->TextureSample( TextureCodeIndex, CoordinateIndex, SamplerType, CompileMipValue0(Compiler), CompileMipValue1(Compiler), MipValueMode, SamplerSource, GatherMode, TextureReferenceIndex, bDoAutomaticViewMipBias)
2881   Объявляет — UTexture* EffectiveTexture = Texture;
2882   Объявляет — EMaterialSamplerType EffectiveSamplerType = SamplerType;
2883   Объявляет — TOptional<FName> EffectiveParameterName;
2884   Если (InputExpression)
2886     Если (!Compiler->GetTextureForExpression(TextureCodeIndex, TextureReferenceIndex, EffectiveSamplerType, EffectiveParameterName))
2888       Возвращает CompilerError(Compiler, TEXT("Tex input requires a texture value"))
2890     Если (TextureReferenceIndex != INDEX_NONE)
2892       Записывает в EffectiveTexture значение Cast<UTexture>(Compiler->GetReferencedTexture(TextureReferenceIndex))
2896   Объявляет — FString SamplerTypeError;
2897   Если (EffectiveTexture && MaterialExpressionUtils::VerifySamplerType(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform(), EffectiveTexture, EffectiveSamplerType, SamplerTypeError))
2899     Если (TOptional<int32> MissingError = CheckForMissingUVWInput(TextureCodeIndex))
2901       Возвращает *MissingError
2904     Объявляет — const int32 CoordinateIndex = GetCoordinateIndex(TextureReferenceIndex, EffectiveSamplerType, EffectiveParameterName);
2906     Возвращает Compiler->TextureSample( TextureCodeIndex, CoordinateIndex, EffectiveSamplerType, CompileMipValue0(Compiler), CompileMipValue1(Compiler), MipValueMode, SamplerSource, GatherMode, TextureReferenceIndex, bDoAutomaticViewMipBias)
2918   Иначе
2921     Возвращает Compiler->Errorf(TEXT("%s"), *SamplerTypeError)
2924 Иначе
2926   Возвращает CompilerError(Compiler, TEXT("Missing input texture"))
```

<a id="sym-1334631"></a>

## UMaterialExpressionTextureSample::Compile::__anonfc0f4f1b0102

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2813 · function

```
TOptional<int32> UMaterialExpressionTextureSample::Compile::__anonfc0f4f1b0102(int32 ExpressionInput)
```

Лямбда AST · строки 2813–2836

```
2812 Захват лямбды — [this, Compiler, TextureType]
2814 Объявляет — const EMaterialValueType TypesToCheck = EMaterialValueType(MCT_TextureCube | MCT_VolumeTexture | MCT_Texture2DArray | MCT_TextureCubeArray);
2815 Если (ExpressionInput != INDEX_NONE && (TextureType & TypesToCheck) != 0 && !Coordinates.GetTracedInput().Expression)
2817   Если (TextureType == MCT_TextureCube)
2819     Возвращает CompilerError(Compiler, TEXT("UVW input required for cubemap sample"))
2821   Иначе
2821     Если (TextureType == MCT_VolumeTexture)
2823       Возвращает CompilerError(Compiler, TEXT("UVW input required for volume sample"))
2825     Иначе
2825       Если (TextureType == MCT_Texture2DArray)
2827         Возвращает CompilerError(Compiler, TEXT("UVW input required for texturearray sample"))
2829       Иначе
2829         Если (TextureType == MCT_TextureCubeArray)
2831           Возвращает CompilerError(Compiler, TEXT("UVWX input required for texturecubearray sample"))
2835 Возвращает TOptional<int32>()
```

<a id="sym-1334632"></a>

## UMaterialExpressionTextureSample::Compile::__anonfc0f4f1b0202

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2839 · function

```
UMaterialExpressionTextureSample::Compile::__anonfc0f4f1b0202(int32 ExpressionInput, EMaterialSamplerType EffectiveSamplerType, const TOptional<FName>& EffectiveParameterName)
```

Лямбда AST · строки 2839–2850

```
2838 Захват лямбды — [this, Compiler]
2840 Объявляет — int32 CoordinateIndex = Coordinates.GetTracedInput().Expression ? Coordinates.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false);
2844 Если (EffectiveSamplerType == SAMPLERTYPE_External)
2846   Записывает в CoordinateIndex значение CompileExternalTextureCoordinates(Compiler, CoordinateIndex, ExpressionInput, EffectiveParameterName)
2849 Возвращает CoordinateIndex
```

<a id="sym-1334633"></a>

## UMaterialExpressionTextureSample::GetWidth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2930 · function

```
int32 UMaterialExpressionTextureSample::GetWidth() const
```

AST · строки 2930–2933

```
2932 Возвращает ME_STD_THUMBNAIL_SZ+(ME_STD_BORDER*2)
```

<a id="sym-1334634"></a>

## GetAbsoluteIndex

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2937 · function

```
int32 GetAbsoluteIndex(int32 InputIndex,const bool bShowTextureInputPin,const TEnumAsByte<enum ETextureMipValueMode> & MipValueMode)
```

AST · строки 2937–2962

```
2940 Вызывает IF_INPUT_RETURN(0)
2941 Если (bShowTextureInputPin)
2944   Вызывает IF_INPUT_RETURN(1)
2946 Если (MipValueMode == TMVM_Derivative)
2949   Вызывает IF_INPUT_RETURN(3)
2951   Вызывает IF_INPUT_RETURN(4)
2953 Иначе
2953   Если (MipValueMode != TMVM_None)
2956     Вызывает IF_INPUT_RETURN(2)
2959 Вызывает IF_INPUT_RETURN(5)
2961 Возвращает INDEX_NONE
```

<a id="sym-1334635"></a>

## UMaterialExpressionTextureSample::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2965 · function

```
void UMaterialExpressionTextureSample::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 2965–2969

```
2967 Объявляет — const int32 AbsoluteIndex = GetAbsoluteIndex(InputIndex, bShowTextureInputPin, MipValueMode);
2968 Вызывает Super::GetConnectorToolTip(AbsoluteIndex, OutputIndex, OutToolTip)
```

<a id="sym-1334636"></a>

## UMaterialExpressionTextureSample::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2972 · function

```
void UMaterialExpressionTextureSample::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 2972–2975

```
2974 Вызывает OutCaptions.Add(TEXT("Texture Sample"))
```

<a id="sym-1334637"></a>

## UMaterialExpressionTextureSample::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 2980 · function

```
EMaterialValueType UMaterialExpressionTextureSample::GetInputValueType(int32 InputIndex)
```

AST · строки 2980–3009

```
2983 Вызывает IF_INPUT_RETURN(MCT_Float)
2985 Если (bShowTextureInputPin)
2989   Вызывает IF_INPUT_RETURN(MCT_Texture)
2992 Если (MipValueMode == TMVM_MipLevel || MipValueMode == TMVM_MipBias)
2995   Вызывает IF_INPUT_RETURN(MCT_Float)
2997 Иначе
2997   Если (MipValueMode == TMVM_Derivative)
3000     Вызывает IF_INPUT_RETURN(MCT_Float)
3002     Вызывает IF_INPUT_RETURN(MCT_Float)
3006 Вызывает IF_INPUT_RETURN(MCT_StaticBool)
3008 Возвращает MCT_Unknown
```

<a id="sym-1334638"></a>

## UMaterialExpressionTextureSample::CompileMipValue0

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3012 · function

```
int32 UMaterialExpressionTextureSample::CompileMipValue0(class FMaterialCompiler * Compiler)
```

AST · строки 3012–3031

```
3014 Если (MipValueMode == TMVM_Derivative)
3016   Если (CoordinatesDX.GetTracedInput().IsConnected())
3018     Возвращает CoordinatesDX.Compile(Compiler)
3021 Иначе
3021   Если (MipValue.GetTracedInput().IsConnected())
3023     Возвращает MipValue.Compile(Compiler)
3025   Иначе
3027     Возвращает Compiler->Constant(ConstMipValue)
3030 Возвращает INDEX_NONE
```

<a id="sym-1334639"></a>

## UMaterialExpressionTextureSample::CompileMipValue1

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3033 · function

```
int32 UMaterialExpressionTextureSample::CompileMipValue1(class FMaterialCompiler * Compiler)
```

AST · строки 3033–3041

```
3035 Если (MipValueMode == TMVM_Derivative && CoordinatesDY.GetTracedInput().IsConnected())
3037   Возвращает CoordinatesDY.Compile(Compiler)
3040 Возвращает INDEX_NONE
```

<a id="sym-1334640"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::UMaterialExpressionRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3044 · function

```
UMaterialExpressionRuntimeVirtualTextureOutput::UMaterialExpressionRuntimeVirtualTextureOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3044–3050

```
3045 Инициализирует — : Super(ObjectInitializer)
3047 Ветка препроцессора — #if WITH_EDITOR
3048   Вызывает Outputs.Reset()
```

<a id="sym-1334641"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3054 · function

```
int32 UMaterialExpressionRuntimeVirtualTextureOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3054–3115

```
3056 Объявляет — int32 Result = INDEX_NONE;
3057 Объявляет — uint8 OutputAttributeMask = 0;
3059 Вызывает Compiler->PushRuntimeVirtualTextureOutput()
3061 Объявляет — int32 CodeInput = INDEX_NONE;
3065 Если (OutputIndex == 0)
3067   Записывает в CodeInput значение BaseColor.IsConnected() ? BaseColor.Compile(Compiler) : Compiler->Constant3(0.f, 0.f, 0.f)
3068   Обновляет OutputAttributeMask операцией |= с BaseColor.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::BaseColor) : 0
3070 Иначе
3070   Если (OutputIndex == 1)
3072     Записывает в CodeInput значение Specular.IsConnected() ? Specular.Compile(Compiler) : Compiler->Constant(0.5f)
3073     Обновляет OutputAttributeMask операцией |= с Specular.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::Specular) : 0
3075   Иначе
3075     Если (OutputIndex == 2)
3077       Записывает в CodeInput значение Roughness.IsConnected() ? Roughness.Compile(Compiler) : Compiler->Constant(0.5f)
3078       Обновляет OutputAttributeMask операцией |= с Roughness.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::Roughness) : 0
3080     Иначе
3080       Если (OutputIndex == 3)
3082         Записывает в CodeInput значение Normal.IsConnected() ? Normal.Compile(Compiler) : Compiler->Constant3(0.f, 0.f, 1.f)
3083         Обновляет OutputAttributeMask операцией |= с Normal.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::Normal) : 0
3085       Иначе
3085         Если (OutputIndex == 4)
3087           Записывает в CodeInput значение WorldHeight.IsConnected() ? WorldHeight.Compile(Compiler) : Compiler->Constant(0.f)
3088           Обновляет OutputAttributeMask операцией |= с WorldHeight.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::WorldHeight) : 0
3090         Иначе
3090           Если (OutputIndex == 5)
3092             Записывает в CodeInput значение Opacity.IsConnected() ? Opacity.Compile(Compiler) : Compiler->Constant(1.f)
3094           Иначе
3094             Если (OutputIndex == 6)
3096               Записывает в CodeInput значение Mask.IsConnected() ? Mask.Compile(Compiler) : Compiler->Constant(1.f)
3097               Обновляет OutputAttributeMask операцией |= с Mask.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::Mask) : 0
3099             Иначе
3099               Если (OutputIndex == 7)
3101                 Записывает в CodeInput значение Displacement.IsConnected() ? Displacement.Compile(Compiler) : Compiler->Constant(0.f)
3102                 Обновляет OutputAttributeMask операцией |= с Displacement.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::Displacement) : 0
3104               Иначе
3104                 Если (OutputIndex == 8)
3106                   Записывает в CodeInput значение Mask4.IsConnected() ? Mask4.Compile(Compiler) : Compiler->Constant4(0.f, 0.f, 0.f, 0.f)
3107                   Обновляет OutputAttributeMask операцией |= с Mask4.IsConnected() ? (1 << (uint8)ERuntimeVirtualTextureAttributeType::Mask4) : 0
3110 Записывает в Result значение Compiler->CustomOutput(this, OutputIndex, CodeInput)
3112 Вызывает Compiler->PopRuntimeVirtualTextureOutput(OutputAttributeMask)
3114 Возвращает Result
```

<a id="sym-1334642"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3117 · function

```
void UMaterialExpressionRuntimeVirtualTextureOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3117–3120

```
3119 Вызывает OutCaptions.Add(FString("Runtime Virtual Texture Output"))
```

<a id="sym-1334643"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3124 · function

```
int32 UMaterialExpressionRuntimeVirtualTextureOutput::GetNumOutputs() const
```

AST · строки 3124–3127

```
3126 Возвращает 9
```

<a id="sym-1334644"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3129 · function

```
FString UMaterialExpressionRuntimeVirtualTextureOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetVirtualTextureOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3129–3132

```
3131 Возвращает TEXT("GetVirtualTextureOutput")
```

<a id="sym-1334645"></a>

## UMaterialExpressionRuntimeVirtualTextureOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3134 · function

```
FString UMaterialExpressionRuntimeVirtualTextureOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Runtime Virtual Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3134–3137

```
3136 Возвращает TEXT("Runtime Virtual Texture")
```

<a id="sym-1334646"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::UMaterialExpressionRuntimeVirtualTextureSample

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3139 · function

```
UMaterialExpressionRuntimeVirtualTextureSample::UMaterialExpressionRuntimeVirtualTextureSample(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3139–3147

```
3140 Инициализирует — : Super(ObjectInitializer)
3142 Ветка препроцессора — #if WITH_EDITOR
3143   Вызывает InitOutputs()
3144   Записывает в bShowOutputNameOnPin значение true
3145   Записывает в bShowMaskColorsOnPin значение false
```

<a id="sym-1334647"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::InitVirtualTextureDependentSettings

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3149 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSample::InitVirtualTextureDependentSettings()
```

AST · строки 3149–3162

```
3151 Объявляет — bool bChanged = false;
3152 Если (VirtualTexture != nullptr)
3154   Обновляет bChanged операцией |= с MaterialType != VirtualTexture->GetMaterialType()
3155   Записывает в MaterialType значение VirtualTexture->GetMaterialType()
3156   Обновляет bChanged операцией |= с bSinglePhysicalSpace != VirtualTexture->GetSinglePhysicalSpace()
3157   Записывает в bSinglePhysicalSpace значение VirtualTexture->GetSinglePhysicalSpace()
3158   Обновляет bChanged операцией |= с bAdaptive != VirtualTexture->GetAdaptivePageTable()
3159   Записывает в bAdaptive значение VirtualTexture->GetAdaptivePageTable()
3161 Возвращает bChanged
```

<a id="sym-1334648"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetSamplerSourceMode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3164 · function

```
ESamplerSourceMode UMaterialExpressionRuntimeVirtualTextureSample::GetSamplerSourceMode() const
```

AST · строки 3164–3178

```
3168 Выбор ветви — switch (TextureAddressMode)
3170   Ветка RVTTA_Clamp
3171     Возвращает SSM_Clamp_WorldGroupSettings
3172   Ветка RVTTA_Wrap
3173     Возвращает SSM_Wrap_WorldGroupSettings
3174   Ветка RVTTA_MAX
3175     Выходит из ближайшего цикла или switch — break;
3177 Возвращает SSM_Clamp_WorldGroupSettings
```

<a id="sym-1334649"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::InitOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3180 · function

```
void UMaterialExpressionRuntimeVirtualTextureSample::InitOutputs()
```

AST · строки 3180–3194

```
3182 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3183   Вызывает Outputs.Reset()
3185   Вызывает Outputs.Add(FExpressionOutput(TEXT("BaseColor"), 1, 1, 1, 1, 0))
3186   Вызывает Outputs.Add(FExpressionOutput(TEXT("Specular")))
3187   Вызывает Outputs.Add(FExpressionOutput(TEXT("Roughness")))
3188   Вызывает Outputs.Add(FExpressionOutput(TEXT("Normal")))
3189   Вызывает Outputs.Add(FExpressionOutput(TEXT("WorldHeight")))
3190   Вызывает Outputs.Add(FExpressionOutput(TEXT("Mask")))
3191   Вызывает Outputs.Add(FExpressionOutput(TEXT("Displacement")))
3192   Вызывает Outputs.Add(FExpressionOutput(TEXT("Mask4")))
```

<a id="sym-1334650"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3196 · function

```
UObject * UMaterialExpressionRuntimeVirtualTextureSample::GetReferencedTexture() const
```

AST · строки 3196–3199

```
3198 Возвращает VirtualTexture
```

<a id="sym-1334651"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3203 · function

```
FExpressionInput * UMaterialExpressionRuntimeVirtualTextureSample::GetInput(int32 InputIndex)
```

AST · строки 3203–3230

```
3205 Выбор ветви — switch (InputIndex)
3207   Ветка 0
3208     Возвращает &Coordinates
3209   Ветка 1
3210     Возвращает &WorldPosition
3211   Ветка 2
3212     Если (MipValueMode == RVTMVM_MipLevel || MipValueMode == RVTMVM_MipBias)
3214       Возвращает &MipValue
3216     Иначе
3216       Если (MipValueMode == RVTMVM_DerivativeUV || MipValueMode == RVTMVM_DerivativeWorld)
3218         Возвращает &DDX
3220     Выходит из ближайшего цикла или switch — break;
3221   Ветка 3
3222     Если (MipValueMode == RVTMVM_DerivativeUV || MipValueMode == RVTMVM_DerivativeWorld)
3224       Возвращает &DDY
3226     Выходит из ближайшего цикла или switch — break;
3229 Возвращает nullptr
```

<a id="sym-1334652"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3232 · function

```
FName UMaterialExpressionRuntimeVirtualTextureSample::GetInputName(int32 InputIndex) const
```

AST · строки 3232–3269

```
3234 Выбор ветви — switch (InputIndex)
3236   Ветка 1
3237     Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
3238   Ветка 2
3239     Если (MipValueMode == RVTMVM_MipLevel)
3241       Возвращает TEXT("Mip Level")
3243     Если (MipValueMode == RVTMVM_MipBias)
3245       Возвращает TEXT("Mip Bias")
3247     Иначе
3247       Если (MipValueMode == RVTMVM_DerivativeUV)
3249         Возвращает TEXT("DDX (UV)")
3251       Иначе
3251         Если (MipValueMode == RVTMVM_DerivativeWorld)
3253           Возвращает TEXT("DDX (World)")
3255     Выходит из ближайшего цикла или switch — break;
3256   Ветка 3
3257     Если (MipValueMode == RVTMVM_DerivativeUV)
3259       Возвращает TEXT("DDY (UV)")
3261     Иначе
3261       Если (MipValueMode == RVTMVM_DerivativeWorld)
3263         Возвращает TEXT("DDY (World)")
3265     Выходит из ближайшего цикла или switch — break;
3268 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1334653"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3271 · function

```
void UMaterialExpressionRuntimeVirtualTextureSample::PostLoad()
```

AST · строки 3271–3276

```
3273 Вызывает Super::PostLoad()
3275 Вызывает InitOutputs()
```

<a id="sym-1334654"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3278 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSample::CanEditChange(const FProperty * InProperty) const
```

AST · строки 3278–3294

```
3280 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
3281 Если (bIsEditable && InProperty != nullptr)
3283   Объявляет — const FString PropertyName = InProperty->GetName();
3285   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UMaterialExpressionRuntimeVirtualTextureSample, bEnableFeedback))
3290     Обновляет bIsEditable операцией &= с MipValueMode == RVTMVM_MipLevel
3293 Возвращает bIsEditable
```

<a id="sym-1334655"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3296 · function

```
void UMaterialExpressionRuntimeVirtualTextureSample::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3296–3317

```
3299 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
3300 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, VirtualTexture))
3302   Если (VirtualTexture != nullptr)
3304     Вызывает InitVirtualTextureDependentSettings()
3305     Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
3308 Иначе
3308   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MipValueMode))
3310     Если (GraphNode)
3312       Вызывает GraphNode->ReconstructNode()
3316 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334656"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::IsParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3319 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSample::IsParameter() const
```

AST · строки 3319–3322

```
3321 Возвращает HasAParameterName() && GetParameterName().IsValid() && !GetParameterName().IsNone()
```

<a id="sym-1334657"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::ValidateVirtualTextureParameters

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3324 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSample::ValidateVirtualTextureParameters(FString & OutError,bool & bOutIsVirtualTextureValid) const
```

AST · строки 3324–3368

```
3326 Записывает в bOutIsVirtualTextureValid значение VirtualTexture != nullptr
3327 Если (!bOutIsVirtualTextureValid)
3329   Если (IsParameter())
3331     Записывает в OutError значение TEXT("Missing input Virtual Texture")
3332     Возвращает false
3335 Иначе
3335   Если (VirtualTexture->GetMaterialType() != MaterialType)
3337     Объявляет — UEnum const* Enum = StaticEnum<ERuntimeVirtualTextureMaterialType>();
3338     Объявляет — FString MaterialTypeDisplayName = Enum->GetDisplayNameTextByValue((int64)MaterialType).ToString();
3339     Объявляет — FString TextureTypeDisplayName = Enum->GetDisplayNameTextByValue((int64)VirtualTexture->GetMaterialType()).ToString();
3341     Записывает в OutError значение FString::Printf(TEXT("Material type is '%s', should be '%s' to match %s"), *MaterialTypeDisplayName, *TextureTypeDisplayName, *VirtualTexture->GetName())
3346     Записывает в bOutIsVirtualTextureValid значение false
3348   Иначе
3348     Если (VirtualTexture->GetSinglePhysicalSpace() != bSinglePhysicalSpace)
3350       Записывает в OutError значение FString::Printf(TEXT("Page table packing is '%d', should be '%d' to match %s"), bSinglePhysicalSpace ? 1 : 0, VirtualTexture->GetSinglePhysicalSpace() ? 1 : 0, *VirtualTexture->GetName())
3355       Записывает в bOutIsVirtualTextureValid значение false
3357     Иначе
3357       Если ((VirtualTexture->GetAdaptivePageTable()) != bAdaptive)
3359         Записывает в OutError значение FString::Printf(TEXT("Adaptive page table is '%d', should be '%d' to match %s"), bAdaptive ? 1 : 0, VirtualTexture->GetAdaptivePageTable() ? 1 : 0, *VirtualTexture->GetName())
3364         Записывает в bOutIsVirtualTextureValid значение false
3367 Возвращает true
```

<a id="sym-1334658"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetRVTUnpackProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3370 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSample::GetRVTUnpackProperties(int32 OutputIndex,bool bIsVirtualTextureValid,FRuntimeVirtualTextureUnpackProperties & Output) const
```

AST · строки 3370–3495

```
3372 Записывает в Output значение FRuntimeVirtualTextureUnpackProperties{}
3374 Выбор ветви — switch (MaterialType)
3376   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
3376     Записывает в Output.bIsBaseColorValid значение true
3376     Выходит из ближайшего цикла или switch — break;
3377   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
3377     Записывает в Output.bIsBaseColorValid значение Output.bIsNormalValid = Output.bIsRoughnessValid = true
3377     Выходит из ближайшего цикла или switch — break;
3378   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
3378     Записывает в Output.bIsRoughnessValid значение Output.bIsBaseColorValid = Output.bIsNormalValid = Output.bIsSpecularValid = true
3378     Выходит из ближайшего цикла или switch — break;
3379   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
3379     Записывает в Output.bIsRoughnessValid значение Output.bIsBaseColorValid = Output.bIsNormalValid = Output.bIsSpecularValid = true
3379     Выходит из ближайшего цикла или switch — break;
3380   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
3380     Записывает в Output.bIsRoughnessValid значение Output.bIsBaseColorValid = Output.bIsNormalValid = Output.bIsSpecularValid = Output.bIsMaskValid = true
3380     Выходит из ближайшего цикла или switch — break;
3381   Ветка ERuntimeVirtualTextureMaterialType::Mask4
3381     Записывает в Output.bIsMask4Valid значение true
3381     Выходит из ближайшего цикла или switch — break;
3382   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
3382     Записывает в Output.bIsWorldHeightValid значение true
3382     Выходит из ближайшего цикла или switch — break;
3383   Ветка ERuntimeVirtualTextureMaterialType::Displacement
3383     Записывает в Output.bIsDisplacementValid значение true
3383     Выходит из ближайшего цикла или switch — break;
3386 Выбор ветви — switch (OutputIndex)
3388   Ветка 0
3389     Если (bIsVirtualTextureValid && Output.bIsBaseColorValid)
3391       Выбор ветви — switch (MaterialType)
3393         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
3393           Операция — [[fallthrough]];
3394         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
3394           Записывает в Output.UnpackType значение EVirtualTextureUnpackType::BaseColorYCoCg
3394           Выходит из ближайшего цикла или switch — break;
3395         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
3395           Записывает в Output.UnpackType значение EVirtualTextureUnpackType::BaseColorSRGB
3395           Выходит из ближайшего цикла или switch — break;
3396         Ветка default
3396           Записывает в Output.UnpackTarget значение 0
3396           Записывает в Output.UnpackMask значение 0x7
3396           Выходит из ближайшего цикла или switch — break;
3399     Иначе
3401       Записывает в Output.ConstantVector значение { 0.f, 0.f, 0.f }
3403     Выходит из ближайшего цикла или switch — break;
3404   Ветка 1
3405     Если (bIsVirtualTextureValid && Output.bIsSpecularValid)
3407       Выбор ветви — switch (MaterialType)
3409         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
3409           Записывает в Output.UnpackTarget значение 1
3409           Записывает в Output.UnpackMask значение 0x1
3409           Выходит из ближайшего цикла или switch — break;
3410         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
3410           Операция — [[fallthrough]];
3411         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
3411           Записывает в Output.UnpackTarget значение 2
3411           Записывает в Output.UnpackMask значение 0x1
3411           Выходит из ближайшего цикла или switch — break;
3414     Иначе
3416       Записывает в Output.ConstantVector значение { 0.5f }
3418     Выходит из ближайшего цикла или switch — break;
3419   Ветка 2
3420     Если (bIsVirtualTextureValid && Output.bIsRoughnessValid)
3422       Выбор ветви — switch (MaterialType)
3424         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
3424           Записывает в Output.UnpackTarget значение 1
3424           Записывает в Output.UnpackMask значение 0x2
3424           Выходит из ближайшего цикла или switch — break;
3425         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
3425           Записывает в Output.UnpackTarget значение 1
3425           Записывает в Output.UnpackMask значение 0x2
3425           Выходит из ближайшего цикла или switch — break;
3426         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
3426           Операция — [[fallthrough]];
3427         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
3427           Записывает в Output.UnpackTarget значение 2
3427           Записывает в Output.UnpackMask значение 0x2
3427           Выходит из ближайшего цикла или switch — break;
3430     Иначе
3432       Записывает в Output.ConstantVector значение { 0.5f }
3434     Выходит из ближайшего цикла или switch — break;
3435   Ветка 3
3436     Если (bIsVirtualTextureValid && Output.bIsNormalValid)
3438       Выбор ветви — switch (MaterialType)
3440         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
3440           Записывает в Output.UnpackType значение EVirtualTextureUnpackType::NormalBGR565
3440           Выходит из ближайшего цикла или switch — break;
3441         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
3441           Записывает в Output.UnpackType значение EVirtualTextureUnpackType::NormalBC3BC3
3441           Выходит из ближайшего цикла или switch — break;
3442         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
3442           Операция — [[fallthrough]];
3443         Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
3443           Записывает в Output.UnpackType значение EVirtualTextureUnpackType::NormalBC5BC1
3443           Выходит из ближайшего цикла или switch — break;
3446     Иначе
3448       Записывает в Output.ConstantVector значение { 0.f, 0.f, 1.f }
3450     Выходит из ближайшего цикла или switch — break;
3451   Ветка 4
3452     Если (bIsVirtualTextureValid && Output.bIsWorldHeightValid)
3454       Записывает в Output.UnpackType значение EVirtualTextureUnpackType::HeightR16
3456     Иначе
3458       Записывает в Output.ConstantVector значение { 0.f }
3460     Выходит из ближайшего цикла или switch — break;
3461   Ветка 5
3462     Если (bIsVirtualTextureValid && Output.bIsMaskValid)
3464       Записывает в Output.UnpackTarget значение 2
3464       Записывает в Output.UnpackMask значение 0x8
3466     Иначе
3468       Записывает в Output.ConstantVector значение { 1.f }
3470     Выходит из ближайшего цикла или switch — break;
3471   Ветка 6
3472     Если (bIsVirtualTextureValid && Output.bIsDisplacementValid)
3474       Записывает в Output.UnpackType значение EVirtualTextureUnpackType::DisplacementR16
3476     Иначе
3478       Записывает в Output.ConstantVector значение { 0.f }
3480     Выходит из ближайшего цикла или switch — break;
3481   Ветка 7
3482     Если (bIsVirtualTextureValid && Output.bIsMask4Valid)
3484       Записывает в Output.UnpackTarget значение 0
3484       Записывает в Output.UnpackMask значение 0xf
3486     Иначе
3488       Записывает в Output.ConstantVector значение { 0.f, 0.f, 0.f, 0.f }
3490     Выходит из ближайшего цикла или switch — break;
3491   Ветка default
3492     Возвращает false
3494 Возвращает true
```

<a id="sym-1334659"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3497 · function

```
int32 UMaterialExpressionRuntimeVirtualTextureSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3497–3718

```
3500 Объявляет — const bool bIsParameter = IsParameter();
3503 Объявляет — FString TextureValidityError;
3504 Объявляет — bool bIsVirtualTextureValid = false;
3505 Если (!ValidateVirtualTextureParameters(TextureValidityError, bIsVirtualTextureValid))
3507   Вызывает Compiler->Error(*TextureValidityError)
3508   Возвращает INDEX_NONE
3510 Иначе
3510   Если (!TextureValidityError.IsEmpty())
3512     Вызывает Compiler->Error(*TextureValidityError)
3517 Объявляет — FRuntimeVirtualTextureUnpackProperties UnpackProperties;
3518 Если (!GetRVTUnpackProperties(OutputIndex, bIsVirtualTextureValid, UnpackProperties))
3520   Возвращает INDEX_NONE
3523 Если (!UnpackProperties.ConstantVector.IsEmpty())
3525   Выбор ветви — switch (UnpackProperties.ConstantVector.Num())
3527     Ветка 1
3528       Возвращает Compiler->Constant(UnpackProperties.ConstantVector[0])
3529     Ветка 3
3530       Возвращает Compiler->Constant3(UnpackProperties.ConstantVector[0], UnpackProperties.ConstantVector[1], UnpackProperties.ConstantVector[2])
3531     Ветка 4
3532       Возвращает Compiler->Constant4(UnpackProperties.ConstantVector[0], UnpackProperties.ConstantVector[1], UnpackProperties.ConstantVector[2], UnpackProperties.ConstantVector[3])
3533     Ветка default
3534       Вызывает checkNoEntry()
3538 Объявляет — const uint32 UnpackTarget = UnpackProperties.UnpackTarget;
3539 Объявляет — const uint32 UnpackMask = UnpackProperties.UnpackMask;
3540 Объявляет — const EVirtualTextureUnpackType UnpackType = UnpackProperties.UnpackType;
3543 Объявляет — const int32 TextureLayerCount = URuntimeVirtualTexture::GetLayerCount(MaterialType);
3544 Вызывает check(TextureLayerCount <= RuntimeVirtualTexture::MaxTextureLayers)
3546 Объявляет — int32 TextureCodeIndex[RuntimeVirtualTexture::MaxTextureLayers] = { INDEX_NONE };
3547 Объявляет — int32 TextureReferenceIndex[RuntimeVirtualTexture::MaxTextureLayers] = { INDEX_NONE };
3548 Цикл — for (int32 TexureLayerIndex = 0; TexureLayerIndex < TextureLayerCount; TexureLayerIndex++)
3550   Объявляет — const int32 PageTableLayerIndex = bSinglePhysicalSpace ? 0 : TexureLayerIndex;
3552   Если (bIsParameter)
3554     Записывает в TextureCodeIndex[TexureLayerIndex] значение Compiler->VirtualTextureParameter(GetParameterName(), VirtualTexture, TexureLayerIndex, PageTableLayerIndex, TextureReferenceIndex[TexureLayerIndex], SAMPLERTYPE_VirtualMasks)
3556   Иначе
3558     Записывает в TextureCodeIndex[TexureLayerIndex] значение Compiler->VirtualTexture(VirtualTexture, TexureLayerIndex, PageTableLayerIndex, TextureReferenceIndex[TexureLayerIndex], SAMPLERTYPE_VirtualMasks)
3563 Объявляет — int32 Uniforms[ERuntimeVirtualTextureShaderUniform_Count];
3564 Цикл — for (int32 UniformIndex = 0; UniformIndex < ERuntimeVirtualTextureShaderUniform_Count; ++UniformIndex)
3566   Объявляет — const UE::Shader::EValueType Type = URuntimeVirtualTexture::GetUniformParameterType(UniformIndex);
3567   Если (bIsParameter)
3569     Записывает в Uniforms[UniformIndex] значение Compiler->VirtualTextureUniform(GetParameterName(), TextureReferenceIndex[0], UniformIndex, Type)
3571   Иначе
3573     Записывает в Uniforms[UniformIndex] значение Compiler->VirtualTextureUniform(TextureReferenceIndex[0], UniformIndex, Type)
3579 Объявляет — int32 CoordinateIndex = INDEX_NONE;
3581 Если (Coordinates.GetTracedInput().Expression != nullptr && WorldPosition.GetTracedInput().Expression != nullptr)
3583   Вызывает Compiler->Errorf(TEXT("Only one of 'Coordinates' and 'WorldPosition' can be used"))
3586 Если (Coordinates.GetTracedInput().Expression != nullptr)
3588   Записывает в CoordinateIndex значение Coordinates.Compile(Compiler)
3590 Иначе
3592   Объявляет — int32 WorldPositionIndex = INDEX_NONE;
3593   Если (WorldPosition.GetTracedInput().Expression != nullptr)
3595     Записывает в WorldPositionIndex значение WorldPosition.Compile(Compiler)
3597   Иначе
3599     Записывает в WorldPositionIndex значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
3600     Вызывает ensure(WorldPositionIndex != INDEX_NONE)
3603   Если (WorldPositionIndex != INDEX_NONE)
3605     Если (WorldPositionOriginType == EPositionOrigin::Absolute)
3607       Объявляет — const int32 P0 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform0];
3608       Объявляет — const int32 P1 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1];
3609       Объявляет — const int32 P2 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2];
3610       Записывает в CoordinateIndex значение Compiler->VirtualTextureWorldToUV(WorldPositionIndex, P0, P1, P2, EPositionOrigin::Absolute)
3612     Иначе
3612       Если (WorldPositionOriginType == EPositionOrigin::CameraRelative)
3616         Объявляет — const int32 AbsWorldPosIndex = Compiler->TransformPosition(EMaterialCommonBasis::MCB_TranslatedWorld, EMaterialCommonBasis::MCB_World, WorldPositionIndex);
3618         Объявляет — const int32 P0 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform0];
3619         Объявляет — const int32 P1 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1];
3620         Объявляет — const int32 P2 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2];
3621         Записывает в CoordinateIndex значение Compiler->VirtualTextureWorldToUV(AbsWorldPosIndex, P0, P1, P2, EPositionOrigin::Absolute)
3623       Иначе
3625         Вызывает checkNoEntry()
3631 Объявляет — ETextureMipValueMode TextureMipLevelMode = TMVM_None;
3632 Объявляет — int32 MipValue0Index = INDEX_NONE;
3633 Объявляет — int32 MipValue1Index = INDEX_NONE;
3634 Объявляет — const bool bMipValueExpressionValid = MipValue.GetTracedInput().Expression != nullptr;
3635 Если (MipValueMode == RVTMVM_MipLevel)
3637   Записывает в TextureMipLevelMode значение TMVM_MipLevel
3638   Записывает в MipValue0Index значение bMipValueExpressionValid ? MipValue.Compile(Compiler) : Compiler->Constant(0)
3640 Иначе
3640   Если (MipValueMode == RVTMVM_MipBias)
3642     Записывает в TextureMipLevelMode значение TMVM_MipBias
3643     Записывает в MipValue0Index значение bMipValueExpressionValid ? MipValue.Compile(Compiler) : Compiler->Constant(0)
3645   Иначе
3645     Если (MipValueMode == RVTMVM_DerivativeUV || MipValueMode == RVTMVM_DerivativeWorld)
3647       Если (DDX.GetTracedInput().Expression == nullptr || DDY.GetTracedInput().Expression == nullptr)
3649         Вызывает Compiler->Errorf(TEXT("Derivative MipValueMode requires connected DDX and DDY pins."))
3652       Записывает в TextureMipLevelMode значение TMVM_Derivative
3653       Объявляет — const int32 Ddx = DDX.Compile(Compiler);
3654       Объявляет — const int32 Ddy = DDY.Compile(Compiler);
3656       Если (MipValueMode == RVTMVM_DerivativeUV)
3658         Записывает в MipValue0Index значение Ddx
3659         Записывает в MipValue1Index значение Ddy
3661       Иначе
3661         Если (MipValueMode == RVTMVM_DerivativeWorld)
3663           Объявляет — const int32 UDdx = Compiler->Dot(Ddx, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1]);
3664           Объявляет — const int32 VDdx = Compiler->Dot(Ddx, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2]);
3665           Записывает в MipValue0Index значение Compiler->AppendVector(UDdx, VDdx)
3667           Объявляет — const int32 UDdy = Compiler->Dot(Ddy, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1]);
3668           Объявляет — const int32 VDdy = Compiler->Dot(Ddy, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2]);
3669           Записывает в MipValue1Index значение Compiler->AppendVector(UDdy, VDdy)
3672     Иначе
3672       Если (MipValueMode == RVTMVM_RecalculateDerivatives)
3676         Записывает в TextureMipLevelMode значение TMVM_Derivative
3677         Объявляет — const int32 WorldPos = Compiler->WorldPosition(WPT_CameraRelative);
3678         Объявляет — const int32 WorldPositionDdx = Compiler->DDX(WorldPos);
3679         Объявляет — const int32 UDdx = Compiler->Dot(WorldPositionDdx, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1]);
3680         Объявляет — const int32 VDdx = Compiler->Dot(WorldPositionDdx, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2]);
3681         Записывает в MipValue0Index значение Compiler->AppendVector(UDdx, VDdx)
3682         Объявляет — const int32 WorldPositionDdy = Compiler->DDY(WorldPos);
3683         Объявляет — const int32 UDdy = Compiler->Dot(WorldPositionDdy, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1]);
3684         Объявляет — const int32 VDdy = Compiler->Dot(WorldPositionDdy, Uniforms[ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2]);
3685         Записывает в MipValue1Index значение Compiler->AppendVector(UDdy, VDdy)
3689 Объявляет — const bool bForceEnableFeedback = TextureMipLevelMode != TMVM_MipLevel;
3692 Объявляет — const ESamplerSourceMode SamplerSourceMode = GetSamplerSourceMode();
3693 Объявляет — const bool bAutomaticMipViewBias = true;
3694 Объявляет — int32 SampleCodeIndex[RuntimeVirtualTexture::MaxTextureLayers] = { INDEX_NONE };
3695 Цикл — for (int32 TexureLayerIndex = 0; TexureLayerIndex < TextureLayerCount; TexureLayerIndex++)
3697   Записывает в SampleCodeIndex[TexureLayerIndex] значение Compiler->TextureSample( TextureCodeIndex[TexureLayerIndex], CoordinateIndex, SAMPLERTYPE_VirtualMasks, MipValue0Index, MipValue1Index, TextureMipLevelMode, SamplerSourceMode, TGM_None, TextureReferenceIndex[TexureLayerIndex], bAutomaticMipViewBias, bAdaptive, (bEnableFeedback || bForceEnableFeedback))
3707 Объявляет — int32 UnpackCodeIndex = INDEX_NONE;
3708 Если (UnpackType != EVirtualTextureUnpackType::None)
3710   Объявляет — int32 P0 = Uniforms[ERuntimeVirtualTextureShaderUniform_WorldHeightUnpack];
3711   Записывает в UnpackCodeIndex значение Compiler->VirtualTextureUnpack(SampleCodeIndex[0], SampleCodeIndex[1], SampleCodeIndex[2], P0, UnpackType)
3713 Иначе
3715   Записывает в UnpackCodeIndex значение SampleCodeIndex[UnpackTarget] == INDEX_NONE ? INDEX_NONE : Compiler->ComponentMask(SampleCodeIndex[UnpackTarget], UnpackMask & 1, (UnpackMask >> 1) & 1, (UnpackMask >> 2) & 1, (UnpackMask >> 3) & 1)
3717 Возвращает UnpackCodeIndex
```

<a id="sym-1334660"></a>

## UMaterialExpressionRuntimeVirtualTextureSample::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3720 · function

```
void UMaterialExpressionRuntimeVirtualTextureSample::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3720–3723

```
3722 Вызывает OutCaptions.Add(FString("Runtime Virtual Texture Sample"))
```

<a id="sym-1334661"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::UMaterialExpressionRuntimeVirtualTextureSampleParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3727 · function

```
UMaterialExpressionRuntimeVirtualTextureSampleParameter::UMaterialExpressionRuntimeVirtualTextureSampleParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3727–3731

```
3728 Инициализирует — : Super(ObjectInitializer)
3730 Записывает в bIsParameterExpression значение true
```

<a id="sym-1334662"></a>

## SendPostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3736 · function

```
void SendPostEditChangeProperty(T * Object,const FName & Name)
```

AST · строки 3736–3741

```
3738 Объявляет — FProperty* Property = FindFProperty<FProperty>(T::StaticClass(), Name);
3739 Объявляет — FPropertyChangedEvent Event(Property);
3740 Вызывает Object->PostEditChangeProperty(Event)
```

<a id="sym-1334663"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3743 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetParameterValue(FName InParameterName,URuntimeVirtualTexture * InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 3743–3759

```
3745 Если (InParameterName == ParameterName)
3747   Если (VirtualTexture != InValue)
3749     Записывает в VirtualTexture значение InValue
3750     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
3752       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, VirtualTexture))
3755   Возвращает true
3758 Возвращает false
```

<a id="sym-1334664"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3761 · function

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::SetEditableName(const FString & NewName)
```

AST · строки 3761–3764

```
3763 Записывает в ParameterName значение *NewName
```

<a id="sym-1334665"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3766 · function

```
FString UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3766–3769

```
3768 Возвращает ParameterName.ToString()
```

<a id="sym-1334666"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3771 · function

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Передаёт управление ValidateParameterNameInternal с аргументами this, Material, bAllowDuplicateName. Сам вызов записан как отдельная инструкция.

AST · строки 3771–3774

```
3773 Вызывает ValidateParameterNameInternal(this, Material, bAllowDuplicateName)
```

<a id="sym-1334667"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3776 · function

```
void UMaterialExpressionRuntimeVirtualTextureSampleParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3776–3780

```
3778 Вызывает OutCaptions.Add(FString("Runtime Virtual Texture Sample Param "))
3779 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334668"></a>

## UMaterialExpressionRuntimeVirtualTextureSampleParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3782 · function

```
bool UMaterialExpressionRuntimeVirtualTextureSampleParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 3782–3790

```
3784 Если (ParameterName.ToString().Contains(SearchQuery))
3786   Возвращает true
3789 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334669"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3795 · function

```
int32 UMaterialExpressionRuntimeVirtualTextureReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3795–3807

```
3797 Если (!Default.GetTracedInput().Expression)
3799   Возвращает Compiler->Errorf(TEXT("Missing RuntimeVirtualTextureReplace input 'Default'"))
3802 Если (!VirtualTextureOutput.GetTracedInput().Expression)
3804   Возвращает Compiler->Errorf(TEXT("Missing RuntimeVirtualTextureReplace input 'VirtualTextureOutput'"))
3807 Возвращает Compiler->IsInRuntimeVirtualTextureOutput() ? VirtualTextureOutput.Compile(Compiler) : Default.Compile(Compiler)
```

<a id="sym-1334670"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3809 · function

```
bool UMaterialExpressionRuntimeVirtualTextureReplace::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 3809–3819

```
3811 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
3813   Если (It->GetTracedInput().Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
3815     Возвращает true
3818 Возвращает false
```

<a id="sym-1334671"></a>

## UMaterialExpressionRuntimeVirtualTextureReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3821 · function

```
void UMaterialExpressionRuntimeVirtualTextureReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3821–3824

```
3823 Вызывает OutCaptions.Add(TEXT("RuntimeVirtualTextureReplace"))
```

<a id="sym-1334672"></a>

## UMaterialExpressionRuntimeVirtualTextureCustomData::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3830 · function

```
int32 UMaterialExpressionRuntimeVirtualTextureCustomData::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->VirtualTextureCustomData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3830–3833

```
3832 Возвращает Compiler->VirtualTextureCustomData()
```

<a id="sym-1334673"></a>

## UMaterialExpressionRuntimeVirtualTextureCustomData::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3835 · function

```
void UMaterialExpressionRuntimeVirtualTextureCustomData::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3835–3838

```
3837 Вызывает OutCaptions.Add(TEXT("RuntimeVirtualTextureCustomData"))
```

<a id="sym-1334674"></a>

## UMaterialExpressionVirtualTextureFeatureSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3844 · function

```
int32 UMaterialExpressionVirtualTextureFeatureSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3844–3862

```
3846 Если (!Yes.GetTracedInput().Expression)
3848   Возвращает Compiler->Errorf(TEXT("Missing VirtualTextureFeatureSwitch input 'Yes'"))
3851 Если (!No.GetTracedInput().Expression)
3853   Возвращает Compiler->Errorf(TEXT("Missing VirtualTextureFeatureSwitch input 'No'"))
3856 Если (UseVirtualTexturing(Compiler->GetShaderPlatform()))
3858   Возвращает Yes.Compile(Compiler)
3861 Возвращает No.Compile(Compiler)
```

<a id="sym-1334675"></a>

## UMaterialExpressionVirtualTextureFeatureSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3864 · function

```
bool UMaterialExpressionVirtualTextureFeatureSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 3864–3874

```
3866 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
3868   Если (It->GetTracedInput().Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
3870     Возвращает true
3873 Возвращает false
```

<a id="sym-1334676"></a>

## UMaterialExpressionVirtualTextureFeatureSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3876 · function

```
void UMaterialExpressionVirtualTextureFeatureSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3876–3879

```
3878 Вызывает OutCaptions.Add(TEXT("VirtualTextureFeatureSwitch"))
```

<a id="sym-1334677"></a>

## UMaterialExpressionMeshPaintTextureCoordinateIndex::UMaterialExpressionMeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3883 · function

```
UMaterialExpressionMeshPaintTextureCoordinateIndex::UMaterialExpressionMeshPaintTextureCoordinateIndex(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3883–3888

```
3884 Инициализирует — : Super(ObjectInitializer)
3886 Вызывает Outputs.Reset()
3887 Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1334678"></a>

## UMaterialExpressionMeshPaintTextureCoordinateIndex::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3892 · function

```
void UMaterialExpressionMeshPaintTextureCoordinateIndex::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3892–3895

```
3894 Вызывает OutCaptions.Add(TEXT("Mesh Paint Texture Coordinate Index"))
```

<a id="sym-1334679"></a>

## UMaterialExpressionMeshPaintTextureCoordinateIndex::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3897 · function

```
void UMaterialExpressionMeshPaintTextureCoordinateIndex::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3897–3900

```
3899 Вызывает ConvertToMultilineToolTip(TEXT("Get the Mesh Paint Texture UV coordinate index."), 40, OutToolTip)
```

<a id="sym-1334680"></a>

## UMaterialExpressionMeshPaintTextureObject::UMaterialExpressionMeshPaintTextureObject

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3904 · function

```
UMaterialExpressionMeshPaintTextureObject::UMaterialExpressionMeshPaintTextureObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3904–3909

```
3905 Инициализирует — : Super(ObjectInitializer)
3907 Вызывает Outputs.Reset()
3908 Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1334681"></a>

## UMaterialExpressionExternalCodeBase::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3913 · function

```
int32 UMaterialExpressionExternalCodeBase::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3913–3933

```
3916 Если (ExternalCodeIdentifiers.Num() == 1)
3918   Записывает в OutputIndex значение 0
3920 Иначе
3920   Если (OutputIndex < 0 || OutputIndex >= ExternalCodeIdentifiers.Num())
3922     Возвращает Compiler->Errorf(TEXT("OutputIndex (%d) out of range, material expression has only %d external code entry/entries"), OutputIndex, ExternalCodeIdentifiers.Num())
3926 Объявляет — const FMaterialExternalCodeDeclaration* ExternalCode = MaterialExternalCodeRegistry::Get().FindExternalCode(ExternalCodeIdentifiers[OutputIndex]);
3927 Если (!ExternalCode)
3929   Возвращает Compiler->Errorf(TEXT("Missing external code declaration for '%s'"), *ExternalCodeIdentifiers[OutputIndex].ToString())
3932 Возвращает Compiler->ExternalCode(*ExternalCode)
```

<a id="sym-1334682"></a>

## UMaterialExpressionMeshPaintTextureObject::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3939 · function

```
void UMaterialExpressionMeshPaintTextureObject::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3939–3942

```
3941 Вызывает OutCaptions.Add(TEXT("Mesh Paint Texture Object"))
```

<a id="sym-1334683"></a>

## UMaterialExpressionMeshPaintTextureObject::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3944 · function

```
void UMaterialExpressionMeshPaintTextureObject::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3944–3947

```
3946 Вызывает ConvertToMultilineToolTip(TEXT("Get the Mesh Paint Texture object for feeding to a Texture Sample node."), 40, OutToolTip)
```

<a id="sym-1334684"></a>

## UMaterialExpressionMeshPaintTextureObject::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3949 · function

```
EMaterialValueType UMaterialExpressionMeshPaintTextureObject::GetOutputValueType(int32 OutputIndex)
```

AST · строки 3949–3952

```
3951 Возвращает MCT_Texture2D
```

<a id="sym-1334685"></a>

## UMaterialExpressionMeshPaintTextureReplace::UMaterialExpressionMeshPaintTextureReplace

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3956 · function

```
UMaterialExpressionMeshPaintTextureReplace::UMaterialExpressionMeshPaintTextureReplace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3956–3961

```
3957 Инициализирует — : Super(ObjectInitializer)
3959 Вызывает Outputs.Reset()
3960 Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1334686"></a>

## UMaterialExpressionMeshPaintTextureReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3965 · function

```
void UMaterialExpressionMeshPaintTextureReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 3965–3968

```
3967 Вызывает OutCaptions.Add(TEXT("Mesh Paint Texture Replace"))
```

<a id="sym-1334687"></a>

## UMaterialExpressionMeshPaintTextureReplace::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3970 · function

```
void UMaterialExpressionMeshPaintTextureReplace::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 3970–3973

```
3972 Вызывает ConvertToMultilineToolTip(TEXT("Switch between inputs according to whether there is a valid Mesh Paint Texture available to sample."), 40, OutToolTip)
```

<a id="sym-1334688"></a>

## UMaterialExpressionMeshPaintTextureReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3975 · function

```
int32 UMaterialExpressionMeshPaintTextureReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 3975–3991

```
3977 Если (!Default.GetTracedInput().Expression)
3979   Возвращает Compiler->Errorf(TEXT("Missing input Default"))
3981 Иначе
3981   Если (!MeshPaintTexture.GetTracedInput().Expression)
3983     Возвращает Compiler->Errorf(TEXT("Missing input MeshPaintTexture"))
3985   Иначе
3987     Объявляет — const int32 Arg1 = Default.Compile(Compiler);
3988     Объявляет — const int32 Arg2 = MeshPaintTexture.Compile(Compiler);
3989     Возвращает Compiler->MeshPaintTextureReplace(Arg1, Arg2)
```

<a id="sym-1334689"></a>

## UMaterialExpressionTextureSampleParameter::UMaterialExpressionTextureSampleParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 3998 · function

```
UMaterialExpressionTextureSampleParameter::UMaterialExpressionTextureSampleParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3998–4005

```
3999 Инициализирует — : Super(ObjectInitializer)
4001 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4002   Записывает в bIsParameterExpression значение true
4003   Записывает в bShowTextureInputPin значение false
```

<a id="sym-1334690"></a>

## UMaterialExpressionTextureSampleParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4008 · function

```
int32 UMaterialExpressionTextureSampleParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4008–4043

```
4010 Объявляет — FString ErrorMessage;
4011 Если (!TextureIsValid(Texture, ErrorMessage))
4013   Возвращает CompilerError(Compiler, *ErrorMessage)
4016 Объявляет — FString SamplerTypeError;
4017 Если (!MaterialExpressionUtils::VerifySamplerType(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform(), Texture, SamplerType, SamplerTypeError))
4019   Возвращает Compiler->Errorf(TEXT("%s"), *SamplerTypeError)
4022 Если (!ParameterName.IsValid() || ParameterName.IsNone())
4024   Возвращает UMaterialExpressionTextureSample::Compile(Compiler, OutputIndex)
4027 Если (Coordinates.GetTracedInput().Expression)
4029   Вызывает Compiler->SetPotentiallyManipulateTexCoords()
4032 Возвращает CompileTextureSample( Compiler, Texture, Coordinates.GetTracedInput().Expression ? Coordinates.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false), SamplerType, ParameterName, CompileMipValue0(Compiler), CompileMipValue1(Compiler), MipValueMode, SamplerSource, AutomaticViewMipBias)
```

<a id="sym-1334691"></a>

## UMaterialExpressionTextureSampleParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4045 · function

```
void UMaterialExpressionTextureSampleParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4045–4049

```
4047 Вызывает OutCaptions.Add(TEXT("Texture Param"))
4048 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334692"></a>

## UMaterialExpressionTextureSampleParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4051 · function

```
void UMaterialExpressionTextureSampleParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Передаёт управление ValidateParameterNameInternal с аргументами this, Material, bAllowDuplicateName. Сам вызов записан как отдельная инструкция.

AST · строки 4051–4054

```
4053 Вызывает ValidateParameterNameInternal(this, Material, bAllowDuplicateName)
```

<a id="sym-1334693"></a>

## UMaterialExpressionTextureSampleParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4056 · function

```
bool UMaterialExpressionTextureSampleParameter::SetParameterValue(FName InParameterName,UTexture * InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 4056–4071

```
4058 Если (InParameterName == ParameterName)
4060   Если (Texture != InValue)
4062     Записывает в Texture значение InValue
4063     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
4065       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Texture))
4068   Возвращает true
4070 Возвращает false
```

<a id="sym-1334694"></a>

## UMaterialExpressionTextureSampleParameter::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4073 · function

```
bool UMaterialExpressionTextureSampleParameter::TextureIsValid(UTexture *,FString & OutMessage)
```

AST · строки 4073–4077

```
4075 Записывает в OutMessage значение TEXT("Invalid texture type")
4076 Возвращает false
```

<a id="sym-1334695"></a>

## UMaterialExpressionTextureSampleParameter::SetDefaultTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4079 · function

```
void UMaterialExpressionTextureSampleParameter::SetDefaultTexture()
```

AST · строки 4079–4082

```
4080 Пустое тело функции.
```

<a id="sym-1334696"></a>

## UMaterialExpressionTextureObjectParameter::UMaterialExpressionTextureObjectParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4088 · function

```
UMaterialExpressionTextureObjectParameter::UMaterialExpressionTextureObjectParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4088–4114

```
4089 Инициализирует — : Super(ObjectInitializer)
4091 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4093   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> DefaultTexture2D; FConstructorStatics() : DefaultTexture2D(TEXT("/Engine/EngineResources/DefaultTexture")) { } }
4101   Объявляет — static FConstructorStatics ConstructorStatics;
4103   Записывает в Texture значение ConstructorStatics.DefaultTexture2D.Object
4105   Вызывает Outputs.Empty()
4106   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
4110 Ветка препроцессора — #if WITH_EDITOR
4112   Вызывает CachedInputs.Empty()
```

<a id="sym-1334697"></a>

## UMaterialExpressionTextureObjectParameter::UMaterialExpressionTextureObjectParameter::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4096 · function

```
UMaterialExpressionTextureObjectParameter::UMaterialExpressionTextureObjectParameter::FConstructorStatics::FConstructorStatics()
```

AST · строки 4096–4099

```
4097 Инициализирует — : DefaultTexture2D(TEXT("/Engine/EngineResources/DefaultTexture"))
4098 Пустое тело функции.
```

<a id="sym-1334698"></a>

## UMaterialExpressionTextureObjectParameter::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4117 · function

```
bool UMaterialExpressionTextureObjectParameter::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 4117–4126

```
4119 Если (!InTexture)
4121   Записывает в OutMessage значение TEXT("Requires valid texture")
4122   Возвращает false
4125 Возвращает true
```

<a id="sym-1334699"></a>

## UMaterialExpressionTextureObjectParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4128 · function

```
void UMaterialExpressionTextureObjectParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4128–4132

```
4130 Вызывает OutCaptions.Add(TEXT("Param Tex Object"))
4131 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334700"></a>

## UMaterialExpressionTextureObjectParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4134 · function

```
int32 UMaterialExpressionTextureObjectParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4134–4149

```
4136 Объявляет — FString ErrorMessage;
4137 Если (!TextureIsValid(Texture, ErrorMessage))
4139   Возвращает CompilerError(Compiler, *ErrorMessage)
4148 Возвращает SamplerType == SAMPLERTYPE_External ? Compiler->ExternalTextureParameter(ParameterName, Texture) : Compiler->TextureParameter(ParameterName, Texture, SamplerType)
```

<a id="sym-1334701"></a>

## UMaterialExpressionTextureObjectParameter::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4151 · function

```
int32 UMaterialExpressionTextureObjectParameter::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4151–4161

```
4153 Объявляет — FString ErrorMessage;
4154 Если (!TextureIsValid(Texture, ErrorMessage))
4156   Возвращает CompilerError(Compiler, *ErrorMessage)
4160 Возвращает CompileTextureSample(Compiler, Texture, Compiler->TextureCoordinate(0, false, false), SamplerType, ParameterName)
```

<a id="sym-1334702"></a>

## UMaterialExpressionTextureObject::UMaterialExpressionTextureObject

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4167 · function

```
UMaterialExpressionTextureObject::UMaterialExpressionTextureObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4167–4189

```
4168 Инициализирует — : Super(ObjectInitializer)
4170 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4172   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> Object0; FConstructorStatics() : Object0(TEXT("/Engine/EngineResources/DefaultTexture")) { } }
4180   Объявляет — static FConstructorStatics ConstructorStatics;
4182   Записывает в Texture значение ConstructorStatics.Object0.Object
4184   Вызывает Outputs.Empty()
4185   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
4187   Записывает в bCollapsed значение false
```

<a id="sym-1334703"></a>

## UMaterialExpressionTextureObject::UMaterialExpressionTextureObject::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4175 · function

```
UMaterialExpressionTextureObject::UMaterialExpressionTextureObject::FConstructorStatics::FConstructorStatics()
```

AST · строки 4175–4178

```
4176 Инициализирует — : Object0(TEXT("/Engine/EngineResources/DefaultTexture"))
4177 Пустое тело функции.
```

<a id="sym-1334704"></a>

## UMaterialExpressionTextureObject::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4192 · function

```
void UMaterialExpressionTextureObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4192–4204

```
4194 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
4196 Если ( PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Texture) )
4198   Если ( Texture )
4200     Вызывает AutoSetSampleType()
4201     Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
```

<a id="sym-1334705"></a>

## UMaterialExpressionTextureObject::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4206 · function

```
void UMaterialExpressionTextureObject::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4206–4209

```
4208 Вызывает OutCaptions.Add(TEXT("Texture Object"))
```

<a id="sym-1334706"></a>

## UMaterialExpressionTextureObject::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4211 · function

```
int32 UMaterialExpressionTextureObject::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4211–4225

```
4213 Если (!Texture)
4215   Возвращает CompilerError(Compiler, TEXT("Requires valid texture"))
4224 Возвращает SamplerType == SAMPLERTYPE_External ? Compiler->ExternalTexture(Texture) : Compiler->Texture(Texture, SamplerType)
```

<a id="sym-1334707"></a>

## UMaterialExpressionTextureObject::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4227 · function

```
int32 UMaterialExpressionTextureObject::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4227–4235

```
4229 Если (!Texture)
4231   Возвращает CompilerError(Compiler, TEXT("Requires valid texture"))
4234 Возвращает CompileTextureSample(Compiler, Texture, Compiler->TextureCoordinate(0, false, false), MaterialExpressionUtils::GetSamplerTypeForTexture( Texture ))
```

<a id="sym-1334708"></a>

## UMaterialExpressionTextureObject::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4237 · function

```
EMaterialValueType UMaterialExpressionTextureObject::GetOutputValueType(int32 OutputIndex)
```

AST · строки 4237–4259

```
4239 Если (Cast<UTextureCube>(Texture) != nullptr)
4241   Возвращает MCT_TextureCube
4243 Иначе
4243   Если (Cast<UTexture2DArray>(Texture) != nullptr)
4245     Возвращает MCT_Texture2DArray
4247   Иначе
4247     Если (Cast<UTextureCubeArray>(Texture) != nullptr)
4249       Возвращает MCT_TextureCubeArray
4251     Иначе
4251       Если (Cast<UVolumeTexture>(Texture) != nullptr)
4253         Возвращает MCT_VolumeTexture
4255       Иначе
4257         Возвращает MCT_Texture2D
```

<a id="sym-1334709"></a>

## UMaterialExpressionTextureProperty::UMaterialExpressionTextureProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4265 · function

```
UMaterialExpressionTextureProperty::UMaterialExpressionTextureProperty(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4265–4274

```
4266 Инициализирует — : Super(ObjectInitializer)
4268 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4269   Записывает в bShowOutputNameOnPin значение false
4271   Вызывает Outputs.Reset()
4272   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1334710"></a>

## UMaterialExpressionTextureProperty::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4277 · function

```
int32 UMaterialExpressionTextureProperty::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4277–4291

```
4279 Если (!TextureObject.GetTracedInput().Expression)
4281   Возвращает Compiler->Errorf(TEXT("TextureSample> Missing input texture"))
4284 Объявляет — const int32 TextureCodeIndex = TextureObject.Compile(Compiler);
4285 Если (TextureCodeIndex == INDEX_NONE)
4287   Возвращает INDEX_NONE
4290 Возвращает Compiler->TextureProperty(TextureCodeIndex, Property)
```

<a id="sym-1334711"></a>

## UMaterialExpressionTextureProperty::GetTexturesForceMaterialRecompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4293 · function

```
void UMaterialExpressionTextureProperty::GetTexturesForceMaterialRecompile(TArray<UTexture * > & Textures) const
```

AST · строки 4293–4305

```
4295 Объявляет — UMaterialExpression *TextureObjectExpression = TextureObject.GetTracedInput().Expression;
4297 Если (TextureObjectExpression && TextureObjectExpression->IsA(UMaterialExpressionTextureBase::StaticClass()))
4299   Объявляет — UMaterialExpressionTextureBase *TextureExpressionBase = Cast<UMaterialExpressionTextureBase>(TextureObjectExpression);
4300   Если (TextureExpressionBase->Texture)
4302     Вызывает Textures.Add(TextureExpressionBase->Texture)
```

<a id="sym-1334712"></a>

## UMaterialExpressionTextureProperty::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4307 · function

```
void UMaterialExpressionTextureProperty::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4307–4319

```
4309 Ветка препроцессора — #if WITH_EDITOR
4310   Объявляет — const UEnum* TexturePropertyEnum = StaticEnum<EMaterialExposedTextureProperty>();
4311   Вызывает check(TexturePropertyEnum)
4313   Объявляет — const FString PropertyDisplayName = TexturePropertyEnum->GetDisplayNameTextByValue(Property).ToString();
4314   Ветка препроцессора — #else
4315     Объявляет — const FString PropertyDisplayName;
4318 Вызывает OutCaptions.Add(PropertyDisplayName)
```

<a id="sym-1334713"></a>

## UMaterialExpressionTextureProperty::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4324 · function

```
EMaterialValueType UMaterialExpressionTextureProperty::GetInputValueType(int32 InputIndex)
```

AST · строки 4324–4329

```
4327 Вызывает IF_INPUT_RETURN(static_cast<EMaterialValueType>(MCT_Texture | MCT_SparseVolumeTexture))
4328 Возвращает MCT_Unknown
```

<a id="sym-1334714"></a>

## UMaterialExpressionTextureProperty::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4333 · function

```
bool UMaterialExpressionTextureProperty::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 4333–4346

```
4335 Объявляет — TArray<FString> Captions;
4336 Вызывает GetCaption(Captions)
4337 Перебор — for (const FString& Caption : Captions)
4339   Если (Caption.Contains(SearchQuery))
4341     Возвращает true
4345 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334715"></a>

## UMaterialExpressionTextureSampleParameter2D::UMaterialExpressionTextureSampleParameter2D

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4353 · function

```
UMaterialExpressionTextureSampleParameter2D::UMaterialExpressionTextureSampleParameter2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4353–4370

```
4354 Инициализирует — : Super(ObjectInitializer)
4356 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4358   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> DefaultTexture; FConstructorStatics() : DefaultTexture(TEXT("/Engine/EngineResources/DefaultTexture")) { } }
4366   Объявляет — static FConstructorStatics ConstructorStatics;
4368   Записывает в Texture значение ConstructorStatics.DefaultTexture.Object
```

<a id="sym-1334716"></a>

## UMaterialExpressionTextureSampleParameter2D::UMaterialExpressionTextureSampleParameter2D::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4361 · function

```
UMaterialExpressionTextureSampleParameter2D::UMaterialExpressionTextureSampleParameter2D::FConstructorStatics::FConstructorStatics()
```

AST · строки 4361–4364

```
4362 Инициализирует — : DefaultTexture(TEXT("/Engine/EngineResources/DefaultTexture"))
4363 Пустое тело функции.
```

<a id="sym-1334717"></a>

## UMaterialExpressionTextureSampleParameter2D::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4373 · function

```
void UMaterialExpressionTextureSampleParameter2D::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4373–4377

```
4375 Вызывает OutCaptions.Add(TEXT("Param2D"))
4376 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334718"></a>

## UMaterialExpressionTextureSampleParameter2D::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4379 · function

```
bool UMaterialExpressionTextureSampleParameter2D::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 4379–4404

```
4381 Объявляет — const bool bRequiresVirtualTexture = IsVirtualSamplerType(SamplerType);
4382 Если (!InTexture)
4384   Записывает в OutMessage значение TEXT("Found NULL, requires Texture2D")
4385   Возвращает false
4387 Иначе
4387   Если (!(InTexture->GetMaterialType() & (MCT_Texture2D | MCT_TextureExternal | MCT_TextureVirtual)))
4389     Записывает в OutMessage значение FString::Printf(TEXT("Found %s, requires Texture2D"), *InTexture->GetClass()->GetName())
4390     Возвращает false
4392   Иначе
4392     Если (bRequiresVirtualTexture && !InTexture->VirtualTextureStreaming)
4394       Записывает в OutMessage значение TEXT("Sampler requires VirtualTexture")
4395       Возвращает false
4397     Иначе
4397       Если (!bRequiresVirtualTexture && InTexture->VirtualTextureStreaming)
4399         Записывает в OutMessage значение TEXT("Sampler requires non-VirtualTexture")
4400         Возвращает false
4403 Возвращает true
```

<a id="sym-1334719"></a>

## UMaterialExpressionTextureSampleParameter2D::SetDefaultTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4406 · function

```
void UMaterialExpressionTextureSampleParameter2D::SetDefaultTexture()
```

AST · строки 4406–4409

```
4408 Записывает в Texture значение LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EngineResources/DefaultTexture.DefaultTexture"), nullptr, LOAD_None, nullptr)
```

<a id="sym-1334720"></a>

## UMaterialExpressionTextureSampleParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4411 · function

```
bool UMaterialExpressionTextureSampleParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 4411–4419

```
4413 Если ( ParameterName.ToString().Contains(SearchQuery) )
4415   Возвращает true
4418 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334721"></a>

## UMaterialExpressionTextureSampleParameter::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4421 · function

```
FString UMaterialExpressionTextureSampleParameter::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4421–4424

```
4423 Возвращает ParameterName.ToString()
```

<a id="sym-1334722"></a>

## UMaterialExpressionTextureSampleParameter::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4426 · function

```
void UMaterialExpressionTextureSampleParameter::SetEditableName(const FString & NewName)
```

AST · строки 4426–4429

```
4428 Записывает в ParameterName значение *NewName
```

<a id="sym-1334723"></a>

## UMaterialExpressionTextureSampleParameterCube::UMaterialExpressionTextureSampleParameterCube

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4436 · function

```
UMaterialExpressionTextureSampleParameterCube::UMaterialExpressionTextureSampleParameterCube(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4436–4453

```
4437 Инициализирует — : Super(ObjectInitializer)
4439 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4441   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTextureCube> DefaultTextureCube; FConstructorStatics() : DefaultTextureCube(TEXT("/Engine/EngineResources/DefaultTextureCube")) { } }
4449   Объявляет — static FConstructorStatics ConstructorStatics;
4451   Записывает в Texture значение ConstructorStatics.DefaultTextureCube.Object
```

<a id="sym-1334724"></a>

## UMaterialExpressionTextureSampleParameterCube::UMaterialExpressionTextureSampleParameterCube::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4444 · function

```
UMaterialExpressionTextureSampleParameterCube::UMaterialExpressionTextureSampleParameterCube::FConstructorStatics::FConstructorStatics()
```

AST · строки 4444–4447

```
4445 Инициализирует — : DefaultTextureCube(TEXT("/Engine/EngineResources/DefaultTextureCube"))
4446 Пустое тело функции.
```

<a id="sym-1334725"></a>

## UMaterialExpressionTextureSampleParameterCube::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4456 · function

```
int32 UMaterialExpressionTextureSampleParameterCube::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4456–4464

```
4458 Если (!Coordinates.GetTracedInput().Expression)
4460   Возвращает CompilerError(Compiler, TEXT("Cube sample needs UV input"))
4463 Возвращает UMaterialExpressionTextureSampleParameter::Compile(Compiler, OutputIndex)
```

<a id="sym-1334726"></a>

## UMaterialExpressionTextureSampleParameterCube::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4466 · function

```
void UMaterialExpressionTextureSampleParameterCube::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4466–4470

```
4468 Вызывает OutCaptions.Add(TEXT("ParamCube"))
4469 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334727"></a>

## UMaterialExpressionTextureSampleParameterCube::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4472 · function

```
bool UMaterialExpressionTextureSampleParameterCube::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 4472–4486

```
4474 Если (!InTexture)
4476   Записывает в OutMessage значение TEXT("Found NULL, requires TextureCube")
4477   Возвращает false
4479 Иначе
4479   Если (!(InTexture->GetMaterialType() & MCT_TextureCube))
4481     Записывает в OutMessage значение FString::Printf(TEXT("Found %s, requires TextureCube"), *InTexture->GetClass()->GetName())
4482     Возвращает false
4485 Возвращает true
```

<a id="sym-1334728"></a>

## UMaterialExpressionTextureSampleParameterCube::SetDefaultTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4488 · function

```
void UMaterialExpressionTextureSampleParameterCube::SetDefaultTexture()
```

AST · строки 4488–4491

```
4490 Записывает в Texture значение LoadObject<UTextureCube>(nullptr, TEXT("/Engine/EngineResources/DefaultTextureCube.DefaultTextureCube"), nullptr, LOAD_None, nullptr)
```

<a id="sym-1334729"></a>

## UMaterialExpressionTextureSampleParameter2DArray::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4498 · function

```
int32 UMaterialExpressionTextureSampleParameter2DArray::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4498–4510

```
4500 Ветка препроцессора — #if PLATFORM_ANDROID
4501   Возвращает CompilerError(Compiler, TEXT("Texture2DArrays not supported on selected platform."))
4504 Если (!Coordinates.GetTracedInput().Expression)
4506   Возвращает CompilerError(Compiler, TEXT("2D array sample needs UVW input"))
4509 Возвращает UMaterialExpressionTextureSampleParameter::Compile(Compiler, OutputIndex)
```

<a id="sym-1334730"></a>

## UMaterialExpressionTextureSampleParameter2DArray::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4512 · function

```
void UMaterialExpressionTextureSampleParameter2DArray::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4512–4516

```
4514 Вызывает OutCaptions.Add(TEXT("Param2DArray"))
4515 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334731"></a>

## UMaterialExpressionTextureSampleParameter2DArray::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4518 · function

```
bool UMaterialExpressionTextureSampleParameter2DArray::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 4518–4532

```
4520 Если (!InTexture)
4522   Записывает в OutMessage значение TEXT("Found NULL, requires Texture2DArray")
4523   Возвращает false
4525 Иначе
4525   Если (!(InTexture->GetMaterialType() & MCT_Texture2DArray))
4527     Записывает в OutMessage значение FString::Printf(TEXT("Found %s, requires Texture2DArray"), *InTexture->GetClass()->GetName())
4528     Возвращает false
4531 Возвращает true
```

<a id="sym-1334732"></a>

## UMaterialExpressionTextureSampleParameter2DArray::IsAllowedIn

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4535 · function

```
bool UMaterialExpressionTextureSampleParameter2DArray::IsAllowedIn(const UObject * MaterialOrFunction) const
```

AST · строки 4535–4544

```
4537 Объявляет — static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation"));
4538 Если (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() == 0)
4540   Возвращает false
4543 Возвращает Super::IsAllowedIn(MaterialOrFunction)
```

<a id="sym-1334733"></a>

## UMaterialExpressionTextureSampleParameter2DArray::GetRequirements

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4546 · function

```
const TCHAR * UMaterialExpressionTextureSampleParameter2DArray::GetRequirements()
```

Возвращает результат TEXT с аргументами "Requires Texture2DArray". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4546–4549

```
4548 Возвращает TEXT("Requires Texture2DArray")
```

<a id="sym-1334734"></a>

## UMaterialExpressionTextureSampleParameterCubeArray::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4555 · function

```
int32 UMaterialExpressionTextureSampleParameterCubeArray::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4555–4563

```
4557 Если (!Coordinates.GetTracedInput().Expression)
4559   Возвращает CompilerError(Compiler, TEXT("Cube Array sample needs UV input"))
4562 Возвращает UMaterialExpressionTextureSampleParameter::Compile(Compiler, OutputIndex)
```

<a id="sym-1334735"></a>

## UMaterialExpressionTextureSampleParameterCubeArray::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4565 · function

```
void UMaterialExpressionTextureSampleParameterCubeArray::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4565–4569

```
4567 Вызывает OutCaptions.Add(TEXT("ParamCubeArray"))
4568 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334736"></a>

## UMaterialExpressionTextureSampleParameterCubeArray::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4571 · function

```
bool UMaterialExpressionTextureSampleParameterCubeArray::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 4571–4585

```
4573 Если (!InTexture)
4575   Записывает в OutMessage значение TEXT("Found NULL, requires TextureCubeArray")
4576   Возвращает false
4578 Иначе
4578   Если (!(InTexture->GetMaterialType() & MCT_TextureCubeArray))
4580     Записывает в OutMessage значение FString::Printf(TEXT("Found %s, requires TextureCubeArray"), *InTexture->GetClass()->GetName())
4581     Возвращает false
4584 Возвращает true
```

<a id="sym-1334737"></a>

## UMaterialExpressionTextureSampleParameterCubeArray::GetRequirements

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4588 · function

```
const TCHAR * UMaterialExpressionTextureSampleParameterCubeArray::GetRequirements()
```

Возвращает результат TEXT с аргументами "Requires TextureCubeArray". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4588–4591

```
4590 Возвращает TEXT("Requires TextureCubeArray")
```

<a id="sym-1334738"></a>

## UMaterialExpressionTextureSampleParameterVolume::UMaterialExpressionTextureSampleParameterVolume

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4596 · function

```
UMaterialExpressionTextureSampleParameterVolume::UMaterialExpressionTextureSampleParameterVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4596–4613

```
4597 Инициализирует — : Super(ObjectInitializer)
4599 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4601   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UVolumeTexture> DefaultVolumeTexture; FConstructorStatics() : DefaultVolumeTexture(TEXT("/Engine/EngineResources/DefaultVolumeTexture")) { } }
4609   Объявляет — static FConstructorStatics ConstructorStatics;
4611   Записывает в Texture значение ConstructorStatics.DefaultVolumeTexture.Object
```

<a id="sym-1334739"></a>

## UMaterialExpressionTextureSampleParameterVolume::UMaterialExpressionTextureSampleParameterVolume::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4604 · function

```
UMaterialExpressionTextureSampleParameterVolume::UMaterialExpressionTextureSampleParameterVolume::FConstructorStatics::FConstructorStatics()
```

AST · строки 4604–4607

```
4605 Инициализирует — : DefaultVolumeTexture(TEXT("/Engine/EngineResources/DefaultVolumeTexture"))
4606 Пустое тело функции.
```

<a id="sym-1334740"></a>

## UMaterialExpressionTextureSampleParameterVolume::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4616 · function

```
int32 UMaterialExpressionTextureSampleParameterVolume::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4616–4624

```
4618 Если (!Coordinates.GetTracedInput().Expression)
4620   Возвращает CompilerError(Compiler, TEXT("Volume sample needs UVW input"))
4623 Возвращает UMaterialExpressionTextureSampleParameter::Compile(Compiler, OutputIndex)
```

<a id="sym-1334741"></a>

## UMaterialExpressionTextureSampleParameterVolume::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4626 · function

```
void UMaterialExpressionTextureSampleParameterVolume::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4626–4630

```
4628 Вызывает OutCaptions.Add(TEXT("ParamVolume"))
4629 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334742"></a>

## UMaterialExpressionTextureSampleParameterVolume::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4632 · function

```
bool UMaterialExpressionTextureSampleParameterVolume::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 4632–4646

```
4634 Если (!InTexture)
4636   Записывает в OutMessage значение TEXT("Found NULL, requires VolumeTexture")
4637   Возвращает false
4639 Иначе
4639   Если (!(InTexture->GetMaterialType() & MCT_VolumeTexture))
4641     Записывает в OutMessage значение FString::Printf(TEXT("Found %s, requires VolumeTexture"), *InTexture->GetClass()->GetName())
4642     Возвращает false
4645 Возвращает true
```

<a id="sym-1334743"></a>

## UMaterialExpressionTextureSampleParameterVolume::SetDefaultTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4648 · function

```
void UMaterialExpressionTextureSampleParameterVolume::SetDefaultTexture()
```

AST · строки 4648–4651

```
4650 Записывает в Texture значение LoadObject<UVolumeTexture>(nullptr, TEXT("/Engine/EngineResources/DefaultVolumeTexture.DefaultVolumeTexture"), nullptr, LOAD_None, nullptr)
```

<a id="sym-1334744"></a>

## ParticleSubUV

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4658 · function

```
int32 ParticleSubUV(FMaterialCompiler * Compiler,int32 TextureIndex,EMaterialSamplerType SamplerType,int32 MipValue0Index,int32 MipValue1Index,ETextureMipValueMode MipValueMode,bool bBlend)
```

Возвращает результат Compiler->ParticleSubUV с аргументами TextureIndex, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, bBlend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4658–4668

```
4667 Возвращает Compiler->ParticleSubUV(TextureIndex, SamplerType, MipValue0Index, MipValue1Index, MipValueMode, bBlend)
```

<a id="sym-1334745"></a>

## UMaterialExpressionTextureSampleParameterSubUV::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4674 · function

```
int32 UMaterialExpressionTextureSampleParameterSubUV::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4674–4695

```
4676 Объявляет — FString ErrorMessage;
4677 Если (!TextureIsValid(Texture, ErrorMessage))
4679   Возвращает CompilerError(Compiler, *ErrorMessage)
4682 Объявляет — FString SamplerTypeError;
4683 Если (! MaterialExpressionUtils::VerifySamplerType(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform(), Texture, SamplerType, SamplerTypeError))
4685   Возвращает Compiler->Errorf(TEXT("%s"), *SamplerTypeError)
4691 Вызывает Compiler->TextureCoordinate(0 /*Explit dependency on the 1st uv channel*/, false, false)
4693 Объявляет — int32 TextureCodeIndex = Compiler->TextureParameter(ParameterName, Texture, SamplerType);
4694 Возвращает ParticleSubUV(Compiler, TextureCodeIndex, SamplerType, CompileMipValue0(Compiler), CompileMipValue1(Compiler), MipValueMode, bBlend)
```

<a id="sym-1334746"></a>

## UMaterialExpressionTextureSampleParameterSubUV::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4697 · function

```
void UMaterialExpressionTextureSampleParameterSubUV::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4697–4700

```
4699 Вызывает OutCaptions.Add(TEXT("Parameter SubUV"))
```

<a id="sym-1334747"></a>

## UMaterialExpressionTextureSampleParameterSubUV::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4702 · function

```
bool UMaterialExpressionTextureSampleParameterSubUV::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

Возвращает результат UMaterialExpressionTextureSampleParameter2D::TextureIsValid с аргументами InTexture, OutMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4702–4705

```
4704 Возвращает UMaterialExpressionTextureSampleParameter2D::TextureIsValid(InTexture, OutMessage)
```

<a id="sym-1334748"></a>

## UMaterialExpressionAdd::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4707 · function

```
int32 UMaterialExpressionAdd::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4707–4715

```
4710 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
4712 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
4714 Возвращает Compiler->Add(Arg1, Arg2)
```

<a id="sym-1334749"></a>

## UMaterialExpressionAdd::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4717 · function

```
void UMaterialExpressionAdd::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4717–4720

```
4719 Вызывает OutCaptions.Add(TEXT("Add"))
```

<a id="sym-1334750"></a>

## UMaterialExpressionMultiply::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4727 · function

```
int32 UMaterialExpressionMultiply::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4727–4735

```
4730 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
4732 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
4734 Возвращает Compiler->Mul(Arg1, Arg2)
```

<a id="sym-1334751"></a>

## UMaterialExpressionMultiply::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4737 · function

```
void UMaterialExpressionMultiply::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4737–4740

```
4739 Вызывает OutCaptions.Add(TEXT("Multiply"))
```

<a id="sym-1334752"></a>

## UMaterialExpressionDivide::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4744 · function

```
int32 UMaterialExpressionDivide::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4744–4752

```
4747 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
4749 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
4751 Возвращает Compiler->Div(Arg1, Arg2)
```

<a id="sym-1334753"></a>

## UMaterialExpressionDivide::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4754 · function

```
void UMaterialExpressionDivide::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4754–4757

```
4756 Вызывает OutCaptions.Add(TEXT("Divide"))
```

<a id="sym-1334754"></a>

## UMaterialExpressionSubtract::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4759 · function

```
int32 UMaterialExpressionSubtract::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4759–4767

```
4762 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
4764 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
4766 Возвращает Compiler->Sub(Arg1, Arg2)
```

<a id="sym-1334755"></a>

## UMaterialExpressionSubtract::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4769 · function

```
void UMaterialExpressionSubtract::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4769–4772

```
4771 Вызывает OutCaptions.Add(TEXT("Subtract"))
```

<a id="sym-1334756"></a>

## UMaterialExpressionSmoothStep::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4774 · function

```
int32 UMaterialExpressionSmoothStep::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4774–4784

```
4777 Объявляет — int32 Arg1 = Min.GetTracedInput().Expression ? Min.Compile(Compiler) : Compiler->Constant(ConstMin);
4779 Объявляет — int32 Arg2 = Max.GetTracedInput().Expression ? Max.Compile(Compiler) : Compiler->Constant(ConstMax);
4781 Объявляет — int32 Arg3 = Value.GetTracedInput().Expression ? Value.Compile(Compiler) : Compiler->Constant(ConstValue);
4783 Возвращает Compiler->SmoothStep(Arg1, Arg2, Arg3)
```

<a id="sym-1334757"></a>

## UMaterialExpressionSmoothStep::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4786 · function

```
void UMaterialExpressionSmoothStep::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4786–4789

```
4788 Вызывает OutCaptions.Add(TEXT("SmoothStep"))
```

<a id="sym-1334758"></a>

## UMaterialExpressionStep::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4796 · function

```
int32 UMaterialExpressionStep::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4796–4804

```
4799 Объявляет — int32 Arg1 = Y.GetTracedInput().Expression ? Y.Compile(Compiler) : Compiler->Constant(ConstY);
4801 Объявляет — int32 Arg2 = X.GetTracedInput().Expression ? X.Compile(Compiler) : Compiler->Constant(ConstX);
4803 Возвращает Compiler->Step(Arg1, Arg2)
```

<a id="sym-1334759"></a>

## UMaterialExpressionStep::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4806 · function

```
void UMaterialExpressionStep::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4806–4809

```
4808 Вызывает OutCaptions.Add(TEXT("Step"))
```

<a id="sym-1334760"></a>

## UMaterialExpressionInverseLinearInterpolate::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4816 · function

```
int32 UMaterialExpressionInverseLinearInterpolate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4816–4827

```
4819 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
4821 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
4823 Объявляет — int32 Arg3 = Value.GetTracedInput().Expression ? Value.Compile(Compiler) : Compiler->Constant(ConstValue);
4825 Объявляет — int32 Result = Compiler->InvLerp(Arg1, Arg2, Arg3);
4826 Возвращает bClampResult ? Compiler->Clamp(Result, Compiler->Constant(0.0f), Compiler->Constant(1.0f)) : Result
```

<a id="sym-1334761"></a>

## UMaterialExpressionInverseLinearInterpolate::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4829 · function

```
void UMaterialExpressionInverseLinearInterpolate::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4829–4832

```
4831 Вызывает OutCaptions.Add(TEXT("InvLerp"))
```

<a id="sym-1334762"></a>

## UMaterialExpressionLinearInterpolate::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4839 · function

```
int32 UMaterialExpressionLinearInterpolate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4839–4849

```
4842 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
4844 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
4846 Объявляет — int32 Arg3 = Alpha.GetTracedInput().Expression ? Alpha.Compile(Compiler) : Compiler->Constant(ConstAlpha);
4848 Возвращает Compiler->Lerp(Arg1, Arg2, Arg3)
```

<a id="sym-1334763"></a>

## UMaterialExpressionLinearInterpolate::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4851 · function

```
void UMaterialExpressionLinearInterpolate::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 4851–4854

```
4853 Вызывает OutCaptions.Add(TEXT("Lerp"))
```

<a id="sym-1334764"></a>

## UMaterialExpressionColorRamp::UMaterialExpressionColorRamp

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4860 · function

```
UMaterialExpressionColorRamp::UMaterialExpressionColorRamp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4860–4877

```
4861 Инициализирует — : Super(ObjectInitializer)
4863 Ветка препроцессора — #if WITH_EDITOR
4864   Записывает в ColorCurve значение ObjectInitializer.CreateDefaultSubobject<UCurveLinearColor>(this, TEXT("ColorCurve"))
4867   Цикл — for (int i = 0; i < 3; i++)
4869     Если (FRichCurve* Curve = &ColorCurve->FloatCurves[i])
4871       Вызывает Curve->Reset()
4872       Вызывает Curve->AddKey(0.f, 1.f)
4873       Вызывает Curve->AddKey(1.f, 0.f)
```

<a id="sym-1334765"></a>

## UMaterialExpressionColorRamp::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4879 · function

```
void UMaterialExpressionColorRamp::Serialize(FArchive & Ar)
```

AST · строки 4879–4888

```
4881 Объявляет — TOptional<TGuardValue<TObjectPtr<UCurveLinearColor>>> ColorCurveGuard;
4882 Если (Ar.IsSaving() && Ar.IsCooking())
4884   Вызывает ColorCurveGuard.Emplace(ColorCurve, nullptr)
4887 Вызывает Super::Serialize(Ar)
```

<a id="sym-1334766"></a>

## UMaterialExpressionColorRamp::HandleCurvePropertyChanged

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4891 · function

```
void UMaterialExpressionColorRamp::HandleCurvePropertyChanged(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

AST · строки 4891–4897

```
4893 Если (Material)
4895   Вызывает UMaterialExpression::RefreshNode(true)
```

<a id="sym-1334767"></a>

## UMaterialExpressionColorRamp::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4899 · function

```
int32 UMaterialExpressionColorRamp::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 4899–5016

```
4901 Если (!ColorCurve)
4903   Возвращает Compiler->Errorf(TEXT("Missing ColorCurve"))
4907 Если (!Input.GetTracedInput().Expression)
4909   Объявляет — FLinearColor ColorValue = ColorCurve->GetLinearColorValue(ConstInput);
4910   Возвращает Compiler->Constant4(ColorValue.R, ColorValue.G, ColorValue.B, ColorValue.A)
4914 Объявляет — int32 InputCode = Compiler->ComponentMask(Input.Compile(Compiler), true, false, false, false);
4917 Объявляет — auto EvaluateCurve = [Compiler, InputCode](const FRichCurve& Curve) -> int32 { const int32 NumKeys = Curve.Keys.Num(); switch (NumKeys) { case 0: return Compiler->Constant(0.0f); case 1: return Compiler->Constant(Curve.Keys[0].Value); case 2: { const float StartTime = Curve.Keys[0].Time; const float EndTime = Curve.Keys[1].Time; const float StartValue = Curve.Keys[0].Value; const float EndValue = Curve.Keys[1].Value; int32 TimeDelta = Compiler->Constant(EndTime - StartTime); int32 TimeDiff = Compiler->Sub(InputCode, Compiler->Constant(StartTime)); int32 Fraction = Compiler->Div(TimeDiff, TimeDelta); return Compiler->Lerp(Compiler->Constant(StartValue), Compiler->Constant(EndValue), Fraction); } } // Turn input into a vector4 int32 InValueVec = Compiler->AppendVector(Compiler->AppendVector(InputCode, InputCode), Compiler->AppendVector(InputCode, InputCode)); int32 Result = Compiler->Constant(Curve.Keys[0].Value); int32 i = 0; // Use vector operations for segments of 4 for (; i < NumKeys - 4; i += 4) { int32 StartTimeVec = Compiler->Constant4( Curve.Keys[i].Time, Curve.Keys[i + 1].Time, Curve.Keys[i + 2].Time, Curve.Keys[i + 3].Time ); int32 EndTimeVec = Compiler->Constant4( Curve.Keys[i + 1].Time, Curve.Keys[i + 2].Time, Curve.Keys[i + 3].Time, Curve.Keys[i + 4].Time ); int32 StartValueVec = Compiler->Constant4( Curve.Keys[i].Value, Curve.Keys[i + 1].Value, Curve.Keys[i + 2].Value, Curve.Keys[i + 3].Value ); int32 EndValueVec = Compiler->Constant4( Curve.Keys[i + 1].Value, Curve.Keys[i + 2].Value, Curve.Keys[i + 3].Value, Curve.Keys[i + 4].Value ); int32 TimeDeltaVec = Compiler->Sub(EndTimeVec, StartTimeVec); int32 ValueDeltaVec = Compiler->Sub(EndValueVec, StartValueVec); int32 TimeDiffVec = Compiler->Sub(InValueVec, StartTimeVec); int32 FractionVec = Compiler->Div(TimeDiffVec, TimeDeltaVec); int32 SatFractionVec = Compiler->Saturate(FractionVec); int32 ContributionVec = Compiler->Mul(ValueDeltaVec, SatFractionVec); int32 ContributionSum = Compiler->Dot(ContributionVec, Compiler->Constant4(1.0f, 1.0f, 1.0f, 1.0f)); Result = Compiler->Add(Result, ContributionSum); } // Use scalar operations for the remaining keys for (; i < NumKeys - 1; i++) { const float StartTime = Curve.Keys[i].Time; const float EndTime = Curve.Keys[i + 1].Time; const float StartValue = Curve.Keys[i].Value; const float EndValue = Curve.Keys[i + 1].Value; int32 TimeDelta = Compiler->Constant(EndTime - StartTime); int32 ValueDelta = Compiler->Constant(EndValue - StartValue); int32 TimeDiff = Compiler->Sub(InputCode, Compiler->Constant(StartTime)); int32 Fraction = Compiler->Div(TimeDiff, TimeDelta); int32 SatFraction = Compiler->Saturate(Fraction); int32 Contribution = Compiler->Mul(ValueDelta, SatFraction); Result = Compiler->Add(Result, Contribution); } return Result; };
5010 Объявляет — int32 Red = EvaluateCurve(ColorCurve->FloatCurves[0]);
5011 Объявляет — int32 Green = EvaluateCurve(ColorCurve->FloatCurves[1]);
5012 Объявляет — int32 Blue = EvaluateCurve(ColorCurve->FloatCurves[2]);
5013 Объявляет — int32 Alpha = EvaluateCurve(ColorCurve->FloatCurves[3]);
5014 Объявляет — int32 FinalVector = Compiler->AppendVector(Compiler->AppendVector(Red, Green), Compiler->AppendVector(Blue, Alpha));
5015 Возвращает FinalVector
```

<a id="sym-1334768"></a>

## UMaterialExpressionColorRamp::Compile::__anonfc0f4f1b0302

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 4918 · function

```
int32 UMaterialExpressionColorRamp::Compile::__anonfc0f4f1b0302(const FRichCurve& Curve)
```

Лямбда AST · строки 4918–5008

```
4917 Захват лямбды — [Compiler, InputCode]
4919 Объявляет — const int32 NumKeys = Curve.Keys.Num();
4920 Выбор ветви — switch (NumKeys)
4922   Ветка 0
4923     Возвращает Compiler->Constant(0.0f)
4925   Ветка 1
4926     Возвращает Compiler->Constant(Curve.Keys[0].Value)
4928   Ветка 2
4930     Объявляет — const float StartTime = Curve.Keys[0].Time;
4931     Объявляет — const float EndTime = Curve.Keys[1].Time;
4932     Объявляет — const float StartValue = Curve.Keys[0].Value;
4933     Объявляет — const float EndValue = Curve.Keys[1].Value;
4935     Объявляет — int32 TimeDelta = Compiler->Constant(EndTime - StartTime);
4936     Объявляет — int32 TimeDiff = Compiler->Sub(InputCode, Compiler->Constant(StartTime));
4937     Объявляет — int32 Fraction = Compiler->Div(TimeDiff, TimeDelta);
4939     Возвращает Compiler->Lerp(Compiler->Constant(StartValue), Compiler->Constant(EndValue), Fraction)
4944 Объявляет — int32 InValueVec = Compiler->AppendVector(Compiler->AppendVector(InputCode, InputCode), Compiler->AppendVector(InputCode, InputCode));
4946 Объявляет — int32 Result = Compiler->Constant(Curve.Keys[0].Value);
4947 Объявляет — int32 i = 0;
4950 Цикл — for (; i < NumKeys - 4; i += 4)
4952   Объявляет — int32 StartTimeVec = Compiler->Constant4( Curve.Keys[i].Time, Curve.Keys[i + 1].Time, Curve.Keys[i + 2].Time, Curve.Keys[i + 3].Time );
4958   Объявляет — int32 EndTimeVec = Compiler->Constant4( Curve.Keys[i + 1].Time, Curve.Keys[i + 2].Time, Curve.Keys[i + 3].Time, Curve.Keys[i + 4].Time );
4964   Объявляет — int32 StartValueVec = Compiler->Constant4( Curve.Keys[i].Value, Curve.Keys[i + 1].Value, Curve.Keys[i + 2].Value, Curve.Keys[i + 3].Value );
4970   Объявляет — int32 EndValueVec = Compiler->Constant4( Curve.Keys[i + 1].Value, Curve.Keys[i + 2].Value, Curve.Keys[i + 3].Value, Curve.Keys[i + 4].Value );
4977   Объявляет — int32 TimeDeltaVec = Compiler->Sub(EndTimeVec, StartTimeVec);
4978   Объявляет — int32 ValueDeltaVec = Compiler->Sub(EndValueVec, StartValueVec);
4980   Объявляет — int32 TimeDiffVec = Compiler->Sub(InValueVec, StartTimeVec);
4981   Объявляет — int32 FractionVec = Compiler->Div(TimeDiffVec, TimeDeltaVec);
4982   Объявляет — int32 SatFractionVec = Compiler->Saturate(FractionVec);
4984   Объявляет — int32 ContributionVec = Compiler->Mul(ValueDeltaVec, SatFractionVec);
4985   Объявляет — int32 ContributionSum = Compiler->Dot(ContributionVec, Compiler->Constant4(1.0f, 1.0f, 1.0f, 1.0f));
4986   Записывает в Result значение Compiler->Add(Result, ContributionSum)
4990 Цикл — for (; i < NumKeys - 1; i++)
4992   Объявляет — const float StartTime = Curve.Keys[i].Time;
4993   Объявляет — const float EndTime = Curve.Keys[i + 1].Time;
4994   Объявляет — const float StartValue = Curve.Keys[i].Value;
4995   Объявляет — const float EndValue = Curve.Keys[i + 1].Value;
4997   Объявляет — int32 TimeDelta = Compiler->Constant(EndTime - StartTime);
4998   Объявляет — int32 ValueDelta = Compiler->Constant(EndValue - StartValue);
5000   Объявляет — int32 TimeDiff = Compiler->Sub(InputCode, Compiler->Constant(StartTime));
5001   Объявляет — int32 Fraction = Compiler->Div(TimeDiff, TimeDelta);
5002   Объявляет — int32 SatFraction = Compiler->Saturate(Fraction);
5004   Объявляет — int32 Contribution = Compiler->Mul(ValueDelta, SatFraction);
5005   Записывает в Result значение Compiler->Add(Result, Contribution)
5007 Возвращает Result
```

<a id="sym-1334769"></a>

## UMaterialExpressionColorRamp::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5018 · function

```
void UMaterialExpressionColorRamp::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5018–5021

```
5020 Вызывает OutCaptions.Add(TEXT("Color Ramp"))
```

<a id="sym-1334770"></a>

## UMaterialExpressionGenericConstant::UMaterialExpressionGenericConstant

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5024 · function

```
UMaterialExpressionGenericConstant::UMaterialExpressionGenericConstant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5024–5030

```
5025 Инициализирует — : Super(ObjectInitializer)
5027 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5028   Записывает в bCollapsed значение true
```

<a id="sym-1334771"></a>

## UMaterialExpressionConstantDouble::UMaterialExpressionConstantDouble

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5032 · function

```
UMaterialExpressionConstantDouble::UMaterialExpressionConstantDouble(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5032–5032

```
5032 Пустое тело функции.
```

<a id="sym-1334772"></a>

## UMaterialExpressionGenericConstant::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5035 · function

```
int32 UMaterialExpressionGenericConstant::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5035–5038

```
5037 Возвращает Compiler->GenericConstant(GetConstantValue())
```

<a id="sym-1334773"></a>

## UMaterialExpressionGenericConstant::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5040 · function

```
void UMaterialExpressionGenericConstant::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5040–5045

```
5042 Объявляет — TStringBuilder<1024> String;
5043 Вызывает GetConstantValue().ToString(UE::Shader::EValueStringFormat::Description, String)
5044 Вызывает OutCaptions.Add(FString(String.ToView()))
```

<a id="sym-1334774"></a>

## UMaterialExpressionGenericConstant::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5047 · function

```
FString UMaterialExpressionGenericConstant::GetDescription() const
```

AST · строки 5047–5054

```
5049 Объявляет — FString Result = FString(*GetClass()->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")));
5050 Обновляет Result операцией += с TEXT(" (")
5051 Обновляет Result операцией += с Super::GetDescription()
5052 Обновляет Result операцией += с TEXT(")")
5053 Возвращает Result
```

<a id="sym-1334775"></a>

## UMaterialExpressionConstant::UMaterialExpressionConstant

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5057 · function

```
UMaterialExpressionConstant::UMaterialExpressionConstant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5057–5063

```
5058 Инициализирует — : Super(ObjectInitializer)
5060 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5061   Записывает в bCollapsed значение true
```

<a id="sym-1334776"></a>

## UMaterialExpressionConstant::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5066 · function

```
int32 UMaterialExpressionConstant::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->Constant с аргументами R. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5066–5069

```
5068 Возвращает Compiler->Constant(R)
```

<a id="sym-1334777"></a>

## UMaterialExpressionConstant::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5071 · function

```
void UMaterialExpressionConstant::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5071–5074

```
5073 Вызывает OutCaptions.Add(FString::Printf( TEXT("%.4g"), R ))
```

<a id="sym-1334778"></a>

## UMaterialExpressionConstant::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5076 · function

```
FString UMaterialExpressionConstant::GetDescription() const
```

AST · строки 5076–5083

```
5078 Объявляет — FString Result = FString(*GetClass()->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")));
5079 Обновляет Result операцией += с TEXT(" (")
5080 Обновляет Result операцией += с Super::GetDescription()
5081 Обновляет Result операцией += с TEXT(")")
5082 Возвращает Result
```

<a id="sym-1334779"></a>

## UMaterialExpressionConstant2Vector::UMaterialExpressionConstant2Vector

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5086 · function

```
UMaterialExpressionConstant2Vector::UMaterialExpressionConstant2Vector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5086–5097

```
5087 Инициализирует — : Super(ObjectInitializer)
5089 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5090   Записывает в bCollapsed значение true
5092   Вызывает Outputs.Reset()
5093   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 0, 0))
5094   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
5095   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 1, 0, 0))
```

<a id="sym-1334780"></a>

## UMaterialExpressionConstant2Vector::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5100 · function

```
int32 UMaterialExpressionConstant2Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->Constant2 с аргументами R,G. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5100–5103

```
5102 Возвращает Compiler->Constant2(R,G)
```

<a id="sym-1334781"></a>

## UMaterialExpressionConstant2Vector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5105 · function

```
void UMaterialExpressionConstant2Vector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5105–5108

```
5107 Вызывает OutCaptions.Add(FString::Printf( TEXT("%.3g,%.3g"), R, G ))
```

<a id="sym-1334782"></a>

## UMaterialExpressionConstant2Vector::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5110 · function

```
FString UMaterialExpressionConstant2Vector::GetDescription() const
```

AST · строки 5110–5117

```
5112 Объявляет — FString Result = FString(*GetClass()->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")));
5113 Обновляет Result операцией += с TEXT(" (")
5114 Обновляет Result операцией += с Super::GetDescription()
5115 Обновляет Result операцией += с TEXT(")")
5116 Возвращает Result
```

<a id="sym-1334783"></a>

## UMaterialExpressionConstant3Vector::UMaterialExpressionConstant3Vector

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5120 · function

```
UMaterialExpressionConstant3Vector::UMaterialExpressionConstant3Vector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5120–5132

```
5121 Инициализирует — : Super(ObjectInitializer)
5123 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5124   Записывает в bCollapsed значение false
5126   Вызывает Outputs.Reset()
5127   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 1, 0))
5128   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
5129   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 1, 0, 0))
5130   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 1, 0))
```

<a id="sym-1334784"></a>

## UMaterialExpressionConstant3Vector::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5135 · function

```
int32 UMaterialExpressionConstant3Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->Constant3 с аргументами Constant.R,Constant.G,Constant.B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5135–5138

```
5137 Возвращает Compiler->Constant3(Constant.R,Constant.G,Constant.B)
```

<a id="sym-1334785"></a>

## UMaterialExpressionConstant3Vector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5140 · function

```
void UMaterialExpressionConstant3Vector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5140–5143

```
5142 Вызывает OutCaptions.Add(FString::Printf( TEXT("%.3g,%.3g,%.3g"), Constant.R, Constant.G, Constant.B ))
```

<a id="sym-1334786"></a>

## UMaterialExpressionConstant3Vector::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5145 · function

```
FString UMaterialExpressionConstant3Vector::GetDescription() const
```

AST · строки 5145–5152

```
5147 Объявляет — FString Result = FString(*GetClass()->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")));
5148 Обновляет Result операцией += с TEXT(" (")
5149 Обновляет Result операцией += с Super::GetDescription()
5150 Обновляет Result операцией += с TEXT(")")
5151 Возвращает Result
```

<a id="sym-1334787"></a>

## UMaterialExpressionConstant4Vector::UMaterialExpressionConstant4Vector

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5155 · function

```
UMaterialExpressionConstant4Vector::UMaterialExpressionConstant4Vector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5155–5170

```
5156 Инициализирует — : Super(ObjectInitializer)
5158 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5159   Записывает в bCollapsed значение false
5161   Вызывает Outputs.Reset()
5162   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
5163   Вызывает Outputs.Add(FExpressionOutput(TEXT("R"), 1, 1, 0, 0, 0))
5164   Вызывает Outputs.Add(FExpressionOutput(TEXT("G"), 1, 0, 1, 0, 0))
5165   Вызывает Outputs.Add(FExpressionOutput(TEXT("B"), 1, 0, 0, 1, 0))
5166   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
5167   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
5168   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1334788"></a>

## UMaterialExpressionConstant4Vector::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5173 · function

```
int32 UMaterialExpressionConstant4Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->Constant4 с аргументами Constant.R,Constant.G,Constant.B,Constant.A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5173–5176

```
5175 Возвращает Compiler->Constant4(Constant.R,Constant.G,Constant.B,Constant.A)
```

<a id="sym-1334789"></a>

## UMaterialExpressionConstant4Vector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5179 · function

```
void UMaterialExpressionConstant4Vector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5179–5182

```
5181 Вызывает OutCaptions.Add(FString::Printf( TEXT("%.2g,%.2g,%.2g,%.2g"), Constant.R, Constant.G, Constant.B, Constant.A ))
```

<a id="sym-1334790"></a>

## UMaterialExpressionConstant4Vector::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5184 · function

```
FString UMaterialExpressionConstant4Vector::GetDescription() const
```

AST · строки 5184–5191

```
5186 Объявляет — FString Result = FString(*GetClass()->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")));
5187 Обновляет Result операцией += с TEXT(" (")
5188 Обновляет Result операцией += с Super::GetDescription()
5189 Обновляет Result операцией += с TEXT(")")
5190 Возвращает Result
```

<a id="sym-1334791"></a>

## UMaterialExpressionClamp::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5194 · function

```
void UMaterialExpressionClamp::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 5194–5210

```
5196 Вызывает Super::Serialize(Record)
5197 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
5199 Если (UnderlyingArchive.IsLoading() && UnderlyingArchive.UEVer() < VER_UE4_RETROFIT_CLAMP_EXPRESSIONS_SWAP)
5201   Если (ClampMode == CMODE_ClampMin)
5203     Записывает в ClampMode значение CMODE_ClampMax
5205   Иначе
5205     Если (ClampMode == CMODE_ClampMax)
5207       Записывает в ClampMode значение CMODE_ClampMin
```

<a id="sym-1334792"></a>

## UMaterialExpressionClamp::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5213 · function

```
int32 UMaterialExpressionClamp::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5213–5238

```
5215 Если (!Input.GetTracedInput().Expression)
5217   Возвращает Compiler->Errorf(TEXT("Missing Clamp input"))
5219 Иначе
5221   Объявляет — const int32 MinIndex = Min.GetTracedInput().Expression ? Min.Compile(Compiler) : Compiler->Constant(MinDefault);
5222   Объявляет — const int32 MaxIndex = Max.GetTracedInput().Expression ? Max.Compile(Compiler) : Compiler->Constant(MaxDefault);
5224   Если (ClampMode == CMODE_Clamp)
5226     Возвращает Compiler->Clamp(Input.Compile(Compiler), MinIndex, MaxIndex)
5228   Иначе
5228     Если (ClampMode == CMODE_ClampMin)
5230       Возвращает Compiler->Max(Input.Compile(Compiler), MinIndex)
5232     Иначе
5232       Если (ClampMode == CMODE_ClampMax)
5234         Возвращает Compiler->Min(Input.Compile(Compiler), MaxIndex)
5236   Возвращает INDEX_NONE
```

<a id="sym-1334793"></a>

## UMaterialExpressionClamp::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5240 · function

```
void UMaterialExpressionClamp::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5240–5243

```
5242 Вызывает OutCaptions.Add(TEXT("Clamp"))
```

<a id="sym-1334794"></a>

## UMaterialExpressionSaturate::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5250 · function

```
int32 UMaterialExpressionSaturate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5250–5258

```
5252 Если (!Input.GetTracedInput().Expression)
5254   Возвращает Compiler->Errorf(TEXT("Missing Saturate input"))
5257 Возвращает Compiler->Saturate(Input.Compile(Compiler))
```

<a id="sym-1334795"></a>

## UMaterialExpressionSaturate::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5260 · function

```
void UMaterialExpressionSaturate::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5260–5263

```
5262 Вызывает OutCaptions.Add(TEXT("Saturate"))
```

<a id="sym-1334796"></a>

## UMaterialExpressionSaturate::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5265 · function

```
void UMaterialExpressionSaturate::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5265–5268

```
5267 Вызывает ConvertToMultilineToolTip(TEXT("Clamps the value between 0 and 1. Saturate is free on most modern graphics hardware."), 40, OutToolTip)
```

<a id="sym-1334797"></a>

## UMaterialExpressionMin::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5275 · function

```
int32 UMaterialExpressionMin::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5275–5283

```
5278 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
5280 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
5282 Возвращает Compiler->Min(Arg1, Arg2)
```

<a id="sym-1334798"></a>

## UMaterialExpressionMin::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5285 · function

```
void UMaterialExpressionMin::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5285–5288

```
5287 Вызывает OutCaptions.Add(TEXT("Min"))
```

<a id="sym-1334799"></a>

## UMaterialExpressionMax::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5295 · function

```
int32 UMaterialExpressionMax::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5295–5303

```
5298 Объявляет — int32 Arg1 = A.GetTracedInput().Expression ? A.Compile(Compiler) : Compiler->Constant(ConstA);
5300 Объявляет — int32 Arg2 = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
5302 Возвращает Compiler->Max(Arg1, Arg2)
```

<a id="sym-1334800"></a>

## UMaterialExpressionMax::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5305 · function

```
void UMaterialExpressionMax::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5305–5308

```
5307 Вызывает OutCaptions.Add(TEXT("Max"))
```

<a id="sym-1334801"></a>

## UMaterialExpressionTextureCoordinate::UMaterialExpressionTextureCoordinate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5315 · function

```
UMaterialExpressionTextureCoordinate::UMaterialExpressionTextureCoordinate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5315–5321

```
5316 Инициализирует — : Super(ObjectInitializer)
5318 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5319   Записывает в bCollapsed значение true
```

<a id="sym-1334802"></a>

## UMaterialExpressionTextureCoordinate::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5324 · function

```
int32 UMaterialExpressionTextureCoordinate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5324–5345

```
5326 Вызывает Compiler->SetPotentiallyManipulateTexCoords()
5331 Если ( FMath::Abs( UTiling - VTiling ) > UE_SMALL_NUMBER )
5333   Возвращает Compiler->Mul(Compiler->TextureCoordinate(CoordinateIndex, UnMirrorU, UnMirrorV),Compiler->Constant2(UTiling, VTiling))
5335 Иначе
5335   Если (FMath::Abs(1.0f - UTiling) > UE_SMALL_NUMBER)
5337     Возвращает Compiler->Mul(Compiler->TextureCoordinate(CoordinateIndex, UnMirrorU, UnMirrorV),Compiler->Constant(UTiling))
5339   Иначе
5343     Возвращает Compiler->TextureCoordinate(CoordinateIndex, UnMirrorU, UnMirrorV)
```

<a id="sym-1334803"></a>

## UMaterialExpressionTextureCoordinate::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5347 · function

```
void UMaterialExpressionTextureCoordinate::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5347–5350

```
5349 Вызывает OutCaptions.Add(FString::Printf(TEXT("TexCoord[%i]"), CoordinateIndex))
```

<a id="sym-1334804"></a>

## UMaterialExpressionTextureCoordinate::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5353 · function

```
bool UMaterialExpressionTextureCoordinate::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 5353–5366

```
5355 Объявляет — TArray<FString> Captions;
5356 Вызывает GetCaption(Captions)
5357 Перебор — for (const FString& Caption : Captions)
5359   Если (Caption.Contains(SearchQuery))
5361     Возвращает true
5365 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334805"></a>

## UMaterialExpressionDotProduct::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5370 · function

```
int32 UMaterialExpressionDotProduct::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5370–5389

```
5372 Если (!A.GetTracedInput().Expression)
5374   Возвращает Compiler->Errorf(TEXT("Missing DotProduct input A"))
5376 Иначе
5376   Если (!B.GetTracedInput().Expression)
5378     Возвращает Compiler->Errorf(TEXT("Missing DotProduct input B"))
5380   Иначе
5382     Объявляет — int32 Arg1 = A.Compile(Compiler);
5383     Объявляет — int32 Arg2 = B.Compile(Compiler);
5384     Возвращает Compiler->Dot( Arg1, Arg2 )
```

<a id="sym-1334806"></a>

## UMaterialExpressionDotProduct::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5391 · function

```
void UMaterialExpressionDotProduct::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5391–5394

```
5393 Вызывает OutCaptions.Add(TEXT("Dot"))
```

<a id="sym-1334807"></a>

## UMaterialExpressionCrossProduct::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5398 · function

```
int32 UMaterialExpressionCrossProduct::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5398–5417

```
5400 Если (!A.GetTracedInput().Expression)
5402   Возвращает Compiler->Errorf(TEXT("Missing CrossProduct input A"))
5404 Иначе
5404   Если (!B.GetTracedInput().Expression)
5406     Возвращает Compiler->Errorf(TEXT("Missing CrossProduct input B"))
5408   Иначе
5410     Объявляет — int32 Arg1 = A.Compile(Compiler);
5411     Объявляет — int32 Arg2 = B.Compile(Compiler);
5412     Возвращает Compiler->Cross( Arg1, Arg2 )
```

<a id="sym-1334808"></a>

## UMaterialExpressionCrossProduct::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5419 · function

```
void UMaterialExpressionCrossProduct::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5419–5422

```
5421 Вызывает OutCaptions.Add(TEXT("Cross"))
```

<a id="sym-1334809"></a>

## BuildStaticComponentMaskOutputText

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5426 · function

```
FString BuildStaticComponentMaskOutputText(const bool R,const bool G,const bool B,const bool A)
```

AST · строки 5426–5436

```
5428 Объявляет — FString Str("( ");
5429 Если (R)
5429   Обновляет Str операцией += с TEXT("R ")
5430 Если (G)
5430   Обновляет Str операцией += с TEXT("G ")
5431 Если (B)
5431   Обновляет Str операцией += с TEXT("B ")
5432 Если (A)
5432   Обновляет Str операцией += с TEXT("A ")
5433 Обновляет Str операцией += с TEXT(")")
5435 Возвращает Str
```

<a id="sym-1334810"></a>

## UMaterialExpressionComponentMask::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5438 · function

```
int32 UMaterialExpressionComponentMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5438–5452

```
5440 Если (!Input.GetTracedInput().Expression)
5442   Возвращает Compiler->Errorf(TEXT("Missing ComponentMask input"))
5445 Возвращает Compiler->ComponentMask( Input.Compile(Compiler), R, G, B, A )
```

<a id="sym-1334811"></a>

## UMaterialExpressionComponentMask::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5454 · function

```
void UMaterialExpressionComponentMask::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5454–5458

```
5456 Объявляет — const FString Caption = FString("Mask ") + BuildStaticComponentMaskOutputText(R, G, B, A);
5457 Вызывает OutCaptions.Add(Caption)
```

<a id="sym-1334812"></a>

## UMaterialExpressionStaticComponentMaskParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5465 · function

```
int32 UMaterialExpressionStaticComponentMaskParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5465–5482

```
5467 Если (!Input.GetTracedInput().Expression)
5469   Возвращает Compiler->Errorf(TEXT("Missing ComponentMaskParameter input"))
5471 Иначе
5473   Возвращает Compiler->StaticComponentMask( Input.Compile(Compiler), ParameterName, DefaultR, DefaultG, DefaultB, DefaultA )
```

<a id="sym-1334813"></a>

## UMaterialExpressionStaticComponentMaskParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5484 · function

```
void UMaterialExpressionStaticComponentMaskParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5484–5488

```
5486 Объявляет — const FString Caption = FString("Mask ") + BuildStaticComponentMaskOutputText(DefaultR, DefaultG, DefaultB, DefaultA);
5487 Вызывает OutCaptions.Add(Caption)
```

<a id="sym-1334814"></a>

## UMaterialExpressionStaticComponentMaskParameter::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5490 · function

```
void UMaterialExpressionStaticComponentMaskParameter::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5490–5497

```
5492 Объявляет — const FString MaskOutput = BuildStaticComponentMaskOutputText(DefaultR, DefaultG, DefaultB, DefaultA);
5494 Вызывает OutToolTip.Add(TEXT("Outputs the selected channels."))
5495 Вызывает OutToolTip.Add(TEXT("Note: This DOES create new permutations."))
5496 Вызывает OutToolTip.Add(FString::Printf(TEXT("Current output: %s "), *MaskOutput))
```

<a id="sym-1334815"></a>

## UMaterialExpressionStaticComponentMaskParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5499 · function

```
bool UMaterialExpressionStaticComponentMaskParameter::SetParameterValue(FName InParameterName,bool InR,bool InG,bool InB,bool InA,FGuid InExpressionGuid,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 5499–5542

```
5501 Если (InParameterName == ParameterName)
5503   Объявляет — const bool bHasRChanged = (DefaultR != InR);
5504   Объявляет — const bool bHasGChanged = (DefaultG != InG);
5505   Объявляет — const bool bHasBChanged = (DefaultB != InB);
5506   Объявляет — const bool bHasAChanged = (DefaultA != InA);
5508   Если (bHasRChanged || bHasGChanged || bHasBChanged || bHasAChanged)
5510     Записывает в DefaultR значение InR
5511     Записывает в DefaultG значение InG
5512     Записывает в DefaultB значение InB
5513     Записывает в DefaultA значение InA
5514     Если (!EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::NoUpdateExpressionGuid))
5516       Записывает в ExpressionGUID значение InExpressionGuid
5518     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
5520       Если (bHasRChanged)
5522         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultR))
5524       Если (bHasGChanged)
5526         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultG))
5528       Если (bHasBChanged)
5530         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultB))
5532       Если (bHasAChanged)
5534         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultA))
5538   Возвращает true
5541 Возвращает false
```

<a id="sym-1334816"></a>

## UMaterialExpressionTime::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5547 · function

```
int32 UMaterialExpressionTime::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5547–5550

```
5549 Возвращает bIgnorePause ? Compiler->RealTime(bOverride_Period, Period) : Compiler->GameTime(bOverride_Period, Period)
```

<a id="sym-1334817"></a>

## UMaterialExpressionTime::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5552 · function

```
void UMaterialExpressionTime::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5552–5569

```
5554 Если (bOverride_Period)
5556   Если (Period == 0.0f)
5558     Вызывает OutCaptions.Add(TEXT("Time (Stopped)"))
5560   Иначе
5562     Вызывает OutCaptions.Add(FString::Printf(TEXT("Time (Period of %.2f)"), Period))
5565 Иначе
5567   Вызывает OutCaptions.Add(TEXT("Time"))
```

<a id="sym-1334818"></a>

## UMaterialExpressionCameraVectorWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5571 · function

```
int32 UMaterialExpressionCameraVectorWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->CameraVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5571–5574

```
5573 Возвращает Compiler->CameraVector()
```

<a id="sym-1334819"></a>

## UMaterialExpressionCameraVectorWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5576 · function

```
void UMaterialExpressionCameraVectorWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5576–5579

```
5578 Вызывает OutCaptions.Add(TEXT("Camera Vector"))
```

<a id="sym-1334820"></a>

## UMaterialExpressionCameraPositionWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5581 · function

```
int32 UMaterialExpressionCameraPositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ViewProperty с аргументами MEVP_WorldSpaceCameraPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5581–5584

```
5583 Возвращает Compiler->ViewProperty(MEVP_WorldSpaceCameraPosition)
```

<a id="sym-1334821"></a>

## UMaterialExpressionCameraPositionWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5586 · function

```
void UMaterialExpressionCameraPositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5586–5589

```
5588 Вызывает OutCaptions.Add(TEXT("Camera Position"))
```

<a id="sym-1334822"></a>

## UMaterialExpressionReflectionVectorWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5594 · function

```
int32 UMaterialExpressionReflectionVectorWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5594–5606

```
5596 Объявляет — int32 Result = CustomWorldNormal.Compile(Compiler);
5597 Если (CustomWorldNormal.Expression)
5600   Возвращает Compiler->ReflectionAboutCustomWorldNormal(Result, bNormalizeCustomWorldNormal)
5602 Иначе
5604   Возвращает Compiler->ReflectionVector()
```

<a id="sym-1334823"></a>

## UMaterialExpressionReflectionVectorWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5608 · function

```
void UMaterialExpressionReflectionVectorWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5608–5611

```
5610 Вызывает OutCaptions.Add(TEXT("Reflection Vector"))
```

<a id="sym-1334824"></a>

## UMaterialExpressionPanner::UMaterialExpressionPanner

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5617 · function

```
UMaterialExpressionPanner::UMaterialExpressionPanner(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5617–5623

```
5618 Инициализирует — : Super(ObjectInitializer)
5620 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5621   Записывает в bCollapsed значение true
```

<a id="sym-1334825"></a>

## UMaterialExpressionPanner::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5626 · function

```
int32 UMaterialExpressionPanner::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5626–5656

```
5628 Объявляет — int32 TimeArg = Time.GetTracedInput().Expression ? Time.Compile(Compiler) : Compiler->GameTime(false, 0.0f);
5629 Объявляет — bool bIsSpeedExpressionValid = Speed.GetTracedInput().Expression != nullptr;
5630 Объявляет — int32 SpeedVectorArg = bIsSpeedExpressionValid ? Speed.Compile(Compiler) : INDEX_NONE;
5631 Объявляет — int32 SpeedXArg = bIsSpeedExpressionValid ? Compiler->ComponentMask(SpeedVectorArg, true, false, false, false) : Compiler->Constant(SpeedX);
5632 Объявляет — int32 SpeedYArg = bIsSpeedExpressionValid ? Compiler->ComponentMask(SpeedVectorArg, false, true, false, false) : Compiler->Constant(SpeedY);
5633 Объявляет — int32 Arg1;
5634 Объявляет — int32 Arg2;
5635 Если (bFractionalPart)
5639   Записывает в Arg1 значение Compiler->PeriodicHint(Compiler->Frac(Compiler->Mul(TimeArg, SpeedXArg)))
5640   Записывает в Arg2 значение Compiler->PeriodicHint(Compiler->Frac(Compiler->Mul(TimeArg, SpeedYArg)))
5642 Иначе
5644   Записывает в Arg1 значение Compiler->PeriodicHint(Compiler->Mul(TimeArg, SpeedXArg))
5645   Записывает в Arg2 значение Compiler->PeriodicHint(Compiler->Mul(TimeArg, SpeedYArg))
5648 Объявляет — int32 Arg3 = Coordinate.GetTracedInput().Expression ? Coordinate.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false);
5649 Возвращает Compiler->Add( Compiler->AppendVector( Arg1, Arg2 ), Arg3 )
```

<a id="sym-1334826"></a>

## UMaterialExpressionPanner::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5658 · function

```
void UMaterialExpressionPanner::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5658–5661

```
5660 Вызывает OutCaptions.Add(TEXT("Panner"))
```

<a id="sym-1334827"></a>

## UMaterialExpressionRotator::UMaterialExpressionRotator

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5667 · function

```
UMaterialExpressionRotator::UMaterialExpressionRotator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5667–5673

```
5668 Инициализирует — : Super(ObjectInitializer)
5670 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5671   Записывает в bCollapsed значение true
```

<a id="sym-1334828"></a>

## UMaterialExpressionRotator::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5676 · function

```
int32 UMaterialExpressionRotator::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5676–5712

```
5678 Объявляет — int32 Cosine = Compiler->Cosine(Compiler->Mul(Time.GetTracedInput().Expression ? Time.Compile(Compiler) : Compiler->GameTime(false, 0.0f),Compiler->Constant(Speed))), Sine = Compiler->Sine(Compiler->Mul(Time.GetTracedInput().Expression ? Time.Compile(Compiler) : Compiler->GameTime(false, 0.0f),Compiler->Constant(Speed))), RowX = Compiler->AppendVector(Cosine,Compiler->Mul(Compiler->Constant(-1.0f),Sine)), RowY = Compiler->AppendVector(Sine,Cosine), Origin = Compiler->Constant2(CenterX,CenterY), BaseCoordinate = Coordinate.GetTracedInput().Expression ? Coordinate.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false);
5685 Объявляет — const int32 Arg1 = Compiler->Dot(RowX,Compiler->Sub(Compiler->ComponentMask(BaseCoordinate,1,1,0,0),Origin));
5686 Объявляет — const int32 Arg2 = Compiler->Dot(RowY,Compiler->Sub(Compiler->ComponentMask(BaseCoordinate,1,1,0,0),Origin));
5688 Если (Compiler->GetType(BaseCoordinate) == MCT_Float3)
5689   Возвращает Compiler->AppendVector( Compiler->Add( Compiler->AppendVector( Arg1, Arg2 ), Origin ), Compiler->ComponentMask(BaseCoordinate,0,0,1,0) )
5699 Иначе
5701   Объявляет — const int32 ArgOne = Compiler->Dot(RowX,Compiler->Sub(BaseCoordinate,Origin));
5702   Объявляет — const int32 ArgTwo = Compiler->Dot(RowY,Compiler->Sub(BaseCoordinate,Origin));
5704   Возвращает Compiler->Add( Compiler->AppendVector( ArgOne, ArgTwo ), Origin )
```

<a id="sym-1334829"></a>

## UMaterialExpressionRotator::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5714 · function

```
void UMaterialExpressionRotator::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5714–5717

```
5716 Вызывает OutCaptions.Add(TEXT("Rotator"))
```

<a id="sym-1334830"></a>

## UMaterialExpressionSine::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5722 · function

```
int32 UMaterialExpressionSine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5722–5730

```
5724 Если (!Input.GetTracedInput().Expression)
5726   Возвращает Compiler->Errorf(TEXT("Missing Sine input"))
5729 Возвращает Compiler->Sine(Period > 0.0f ? Compiler->Mul(Input.Compile(Compiler),Compiler->Constant(2.0f * (float)UE_PI / Period)) : Input.Compile(Compiler))
```

<a id="sym-1334831"></a>

## UMaterialExpressionSine::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5732 · function

```
void UMaterialExpressionSine::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5732–5735

```
5734 Вызывает OutCaptions.Add(TEXT("Sine"))
```

<a id="sym-1334832"></a>

## UMaterialExpressionCosine::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5740 · function

```
int32 UMaterialExpressionCosine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5740–5748

```
5742 Если (!Input.GetTracedInput().Expression)
5744   Возвращает Compiler->Errorf(TEXT("Missing Cosine input"))
5747 Возвращает Compiler->Cosine(Compiler->Mul(Input.Compile(Compiler),Period > 0.0f ? Compiler->Constant(2.0f * (float)UE_PI / Period) : 0))
```

<a id="sym-1334833"></a>

## UMaterialExpressionCosine::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5750 · function

```
void UMaterialExpressionCosine::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5750–5753

```
5752 Вызывает OutCaptions.Add(TEXT("Cosine"))
```

<a id="sym-1334834"></a>

## UMaterialExpressionTangent::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5758 · function

```
int32 UMaterialExpressionTangent::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5758–5766

```
5760 Если (!Input.GetTracedInput().Expression)
5762   Возвращает Compiler->Errorf(TEXT("Missing Tangent input"))
5765 Возвращает Compiler->Tangent(Compiler->Mul(Input.Compile(Compiler),Period > 0.0f ? Compiler->Constant(2.0f * (float)UE_PI / Period) : 0))
```

<a id="sym-1334835"></a>

## UMaterialExpressionTangent::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5768 · function

```
void UMaterialExpressionTangent::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5768–5771

```
5770 Вызывает OutCaptions.Add(TEXT("Tangent"))
```

<a id="sym-1334836"></a>

## UMaterialExpressionArcsine::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5778 · function

```
int32 UMaterialExpressionArcsine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5778–5786

```
5780 Если (!Input.GetTracedInput().Expression)
5782   Возвращает Compiler->Errorf(TEXT("Missing Arcsine input"))
5785 Возвращает Compiler->Arcsine(Input.Compile(Compiler))
```

<a id="sym-1334837"></a>

## UMaterialExpressionArcsine::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5788 · function

```
void UMaterialExpressionArcsine::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5788–5791

```
5790 Вызывает OutCaptions.Add(TEXT("Arcsine"))
```

<a id="sym-1334838"></a>

## UMaterialExpressionArcsine::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5793 · function

```
void UMaterialExpressionArcsine::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5793–5796

```
5795 Вызывает ConvertToMultilineToolTip(TEXT("Inverse sine function. This is an expensive operation not reflected by instruction count."), 40, OutToolTip)
```

<a id="sym-1334839"></a>

## UMaterialExpressionArcsineFast::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5803 · function

```
int32 UMaterialExpressionArcsineFast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5803–5811

```
5805 Если (!Input.GetTracedInput().Expression)
5807   Возвращает Compiler->Errorf(TEXT("Missing ArcsineFast input"))
5810 Возвращает Compiler->ArcsineFast(Input.Compile(Compiler))
```

<a id="sym-1334840"></a>

## UMaterialExpressionArcsineFast::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5813 · function

```
void UMaterialExpressionArcsineFast::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5813–5816

```
5815 Вызывает OutCaptions.Add(TEXT("ArcsineFast"))
```

<a id="sym-1334841"></a>

## UMaterialExpressionArcsineFast::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5818 · function

```
void UMaterialExpressionArcsineFast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5818–5821

```
5820 Вызывает ConvertToMultilineToolTip(TEXT("Approximate inverse sine function. Input must be between -1 and 1."), 40, OutToolTip)
```

<a id="sym-1334842"></a>

## UMaterialExpressionArccosine::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5828 · function

```
int32 UMaterialExpressionArccosine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5828–5836

```
5830 Если (!Input.GetTracedInput().Expression)
5832   Возвращает Compiler->Errorf(TEXT("Missing Arccosine input"))
5835 Возвращает Compiler->Arccosine(Input.Compile(Compiler))
```

<a id="sym-1334843"></a>

## UMaterialExpressionArccosine::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5838 · function

```
void UMaterialExpressionArccosine::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5838–5841

```
5840 Вызывает OutCaptions.Add(TEXT("Arccosine"))
```

<a id="sym-1334844"></a>

## UMaterialExpressionArccosine::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5843 · function

```
void UMaterialExpressionArccosine::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5843–5846

```
5845 Вызывает ConvertToMultilineToolTip(TEXT("Inverse cosine function. This is an expensive operation not reflected by instruction count."), 40, OutToolTip)
```

<a id="sym-1334845"></a>

## UMaterialExpressionArccosineFast::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5853 · function

```
int32 UMaterialExpressionArccosineFast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5853–5861

```
5855 Если (!Input.GetTracedInput().Expression)
5857   Возвращает Compiler->Errorf(TEXT("Missing ArccosineFast input"))
5860 Возвращает Compiler->ArccosineFast(Input.Compile(Compiler))
```

<a id="sym-1334846"></a>

## UMaterialExpressionArccosineFast::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5863 · function

```
void UMaterialExpressionArccosineFast::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5863–5866

```
5865 Вызывает OutCaptions.Add(TEXT("ArccosineFast"))
```

<a id="sym-1334847"></a>

## UMaterialExpressionArccosineFast::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5868 · function

```
void UMaterialExpressionArccosineFast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5868–5871

```
5870 Вызывает ConvertToMultilineToolTip(TEXT("Approximate inverse cosine function. Input must be between -1 and 1."), 40, OutToolTip)
```

<a id="sym-1334848"></a>

## UMaterialExpressionArctangent::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5878 · function

```
int32 UMaterialExpressionArctangent::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5878–5886

```
5880 Если (!Input.GetTracedInput().Expression)
5882   Возвращает Compiler->Errorf(TEXT("Missing Arctangent input"))
5885 Возвращает Compiler->Arctangent(Input.Compile(Compiler))
```

<a id="sym-1334849"></a>

## UMaterialExpressionArctangent::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5888 · function

```
void UMaterialExpressionArctangent::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5888–5891

```
5890 Вызывает OutCaptions.Add(TEXT("Arctangent"))
```

<a id="sym-1334850"></a>

## UMaterialExpressionArctangent::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5893 · function

```
void UMaterialExpressionArctangent::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5893–5896

```
5895 Вызывает ConvertToMultilineToolTip(TEXT("Inverse tangent function. This is an expensive operation not reflected by instruction count."), 40, OutToolTip)
```

<a id="sym-1334851"></a>

## UMaterialExpressionArctangentFast::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5903 · function

```
int32 UMaterialExpressionArctangentFast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5903–5911

```
5905 Если (!Input.GetTracedInput().Expression)
5907   Возвращает Compiler->Errorf(TEXT("Missing ArctangentFast input"))
5910 Возвращает Compiler->ArctangentFast(Input.Compile(Compiler))
```

<a id="sym-1334852"></a>

## UMaterialExpressionArctangentFast::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5913 · function

```
void UMaterialExpressionArctangentFast::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5913–5916

```
5915 Вызывает OutCaptions.Add(TEXT("ArctangentFast"))
```

<a id="sym-1334853"></a>

## UMaterialExpressionArctangentFast::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5918 · function

```
void UMaterialExpressionArctangentFast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5918–5921

```
5920 Вызывает ConvertToMultilineToolTip(TEXT("Approximate inverse tangent function."), 40, OutToolTip)
```

<a id="sym-1334854"></a>

## UMaterialExpressionArctangent2::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5928 · function

```
int32 UMaterialExpressionArctangent2::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5928–5938

```
5930 Если (!Y.GetTracedInput().Expression || !X.GetTracedInput().Expression)
5932   Возвращает Compiler->Errorf(TEXT("Missing Arctangent2 input"))
5935 Объявляет — int32 YResult = Y.Compile(Compiler);
5936 Объявляет — int32 XResult = X.Compile(Compiler);
5937 Возвращает Compiler->Arctangent2(YResult, XResult)
```

<a id="sym-1334855"></a>

## UMaterialExpressionArctangent2::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5940 · function

```
void UMaterialExpressionArctangent2::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5940–5943

```
5942 Вызывает OutCaptions.Add(TEXT("Arctangent2"))
```

<a id="sym-1334856"></a>

## UMaterialExpressionArctangent2::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5945 · function

```
void UMaterialExpressionArctangent2::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5945–5948

```
5947 Вызывает ConvertToMultilineToolTip(TEXT("Inverse tangent of X / Y where input signs are used to determine quadrant. This is an expensive operation not reflected by instruction count."), 40, OutToolTip)
```

<a id="sym-1334857"></a>

## UMaterialExpressionArctangent2Fast::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5955 · function

```
int32 UMaterialExpressionArctangent2Fast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5955–5965

```
5957 Если (!Y.GetTracedInput().Expression || !X.GetTracedInput().Expression)
5959   Возвращает Compiler->Errorf(TEXT("Missing Arctangent2Fast input"))
5962 Объявляет — int32 YResult = Y.Compile(Compiler);
5963 Объявляет — int32 XResult = X.Compile(Compiler);
5964 Возвращает Compiler->Arctangent2Fast(YResult, XResult)
```

<a id="sym-1334858"></a>

## UMaterialExpressionArctangent2Fast::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5967 · function

```
void UMaterialExpressionArctangent2Fast::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 5967–5970

```
5969 Вызывает OutCaptions.Add(TEXT("Arctangent2Fast"))
```

<a id="sym-1334859"></a>

## UMaterialExpressionArctangent2Fast::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5972 · function

```
void UMaterialExpressionArctangent2Fast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 5972–5975

```
5974 Вызывает ConvertToMultilineToolTip(TEXT("Approximate inverse tangent of X / Y where input signs are used to determine quadrant."), 40, OutToolTip)
```

<a id="sym-1334860"></a>

## UMaterialExpressionBumpOffset::UMaterialExpressionBumpOffset

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5978 · function

```
UMaterialExpressionBumpOffset::UMaterialExpressionBumpOffset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5978–5984

```
5979 Инициализирует — : Super(ObjectInitializer)
5981 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5982   Записывает в bCollapsed значение false
```

<a id="sym-1334861"></a>

## UMaterialExpressionBumpOffset::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 5987 · function

```
int32 UMaterialExpressionBumpOffset::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 5987–6007

```
5989 Если (!Height.GetTracedInput().Expression)
5991   Возвращает Compiler->Errorf(TEXT("Missing Height input"))
5994 Возвращает Compiler->Add( Compiler->Mul( Compiler->ComponentMask(Compiler->TransformVector(MCB_World, MCB_Tangent, Compiler->CameraVector()),1,1,0,0), Compiler->Add( Compiler->Mul( HeightRatioInput.GetTracedInput().Expression ? Compiler->ForceCast(HeightRatioInput.Compile(Compiler),MCT_Float1) : Compiler->Constant(HeightRatio), Compiler->ForceCast(Height.Compile(Compiler),MCT_Float1) ), HeightRatioInput.GetTracedInput().Expression ? Compiler->Mul(Compiler->Constant(-ReferencePlane), Compiler->ForceCast(HeightRatioInput.Compile(Compiler),MCT_Float1)) : Compiler->Constant(-ReferencePlane * HeightRatio) ) ), Coordinate.GetTracedInput().Expression ? Coordinate.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false) )
```

<a id="sym-1334862"></a>

## UMaterialExpressionBumpOffset::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6009 · function

```
void UMaterialExpressionBumpOffset::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 6009–6012

```
6011 Вызывает OutCaptions.Add(TEXT("BumpOffset"))
```

<a id="sym-1334863"></a>

## UMaterialExpressionAppendVector::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6016 · function

```
int32 UMaterialExpressionAppendVector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 6016–6035

```
6018 Если (!A.GetTracedInput().Expression)
6020   Возвращает Compiler->Errorf(TEXT("Missing AppendVector input A"))
6022 Иначе
6022   Если (!B.GetTracedInput().Expression)
6024     Возвращает Compiler->Errorf(TEXT("Missing AppendVector input B"))
6026   Иначе
6028     Объявляет — int32 Arg1 = A.Compile(Compiler);
6029     Объявляет — int32 Arg2 = B.Compile(Compiler);
6030     Возвращает Compiler->AppendVector( Arg1, Arg2 )
```

<a id="sym-1334864"></a>

## UMaterialExpressionAppendVector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6037 · function

```
void UMaterialExpressionAppendVector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 6037–6040

```
6039 Вызывает OutCaptions.Add(TEXT("Append"))
```

<a id="sym-1334865"></a>

## UMaterialExpressionMakeMaterialAttributes::GetExpressionInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6044 · function

```
FExpressionInput * UMaterialExpressionMakeMaterialAttributes::GetExpressionInput(EMaterialProperty InProperty)
```

AST · строки 6044–6079

```
6046 Выбор ветви — switch (InProperty)
6048   Ветка MP_BaseColor
6048     Возвращает &BaseColor
6049   Ветка MP_Specular
6049     Возвращает &Specular
6050   Ветка MP_Normal
6050     Возвращает &Normal
6051   Ветка MP_Tangent
6051     Возвращает &Tangent
6052   Ветка MP_Metallic
6052     Возвращает &Metallic
6053   Ветка MP_Roughness
6053     Возвращает &Roughness
6054   Ветка MP_Anisotropy
6054     Возвращает &Anisotropy
6055   Ветка MP_AmbientOcclusion
6055     Возвращает &AmbientOcclusion
6056   Ветка MP_EmissiveColor
6056     Возвращает &EmissiveColor
6057   Ветка MP_Opacity
6057     Возвращает &Opacity
6058   Ветка MP_OpacityMask
6058     Возвращает &OpacityMask
6059   Ветка MP_SubsurfaceColor
6059     Возвращает &SubsurfaceColor
6060   Ветка MP_WorldPositionOffset
6060     Возвращает &WorldPositionOffset
6061   Ветка MP_Displacement
6061     Возвращает &Displacement
6062   Ветка MP_ShadingModel
6062     Возвращает &ShadingModel
6063   Ветка MP_Refraction
6063     Возвращает &Refraction
6064   Ветка MP_PixelDepthOffset
6064     Возвращает &PixelDepthOffset
6065   Ветка MP_CustomizedUVs0
6065     Возвращает &CustomizedUVs[0]
6066   Ветка MP_CustomizedUVs1
6066     Возвращает &CustomizedUVs[1]
6067   Ветка MP_CustomizedUVs2
6067     Возвращает &CustomizedUVs[2]
6068   Ветка MP_CustomizedUVs3
6068     Возвращает &CustomizedUVs[3]
6069   Ветка MP_CustomizedUVs4
6069     Возвращает &CustomizedUVs[4]
6070   Ветка MP_CustomizedUVs5
6070     Возвращает &CustomizedUVs[5]
6071   Ветка MP_CustomizedUVs6
6071     Возвращает &CustomizedUVs[6]
6072   Ветка MP_CustomizedUVs7
6072     Возвращает &CustomizedUVs[7]
6073   Ветка MP_CustomData0
6073     Возвращает &ClearCoat
6074   Ветка MP_CustomData1
6074     Возвращает &ClearCoatRoughness
6075   Ветка default
6075     Выходит из ближайшего цикла или switch — break;
6078 Возвращает nullptr
```

<a id="sym-1334866"></a>

## UMaterialExpressionMakeMaterialAttributes::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6081 · function

```
void UMaterialExpressionMakeMaterialAttributes::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 6081–6093

```
6083 Вызывает Super::Serialize(Record)
6084 Ветка препроцессора — #if WITH_EDITOR
6085   Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
6086   Вызывает UnderlyingArchive.UsingCustomVersion(FRenderingObjectVersion::GUID)
6087   Если (UnderlyingArchive.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::FixedLegacyMaterialAttributeNodeTypes)
6090     Вызывает Refraction.SetMask(1, 1, 1, 0, 0)
```

<a id="sym-1334867"></a>

## UMaterialExpressionMakeMaterialAttributes::GetConnectedInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6098 · function

```
uint64 UMaterialExpressionMakeMaterialAttributes::GetConnectedInputs() const
```

AST · строки 6098–6121

```
6100 Объявляет — uint64 Out = 0ull;
6101 Если (BaseColor.Expression != nullptr)
6101   Обновляет Out операцией |= с (1ull << uint64(MP_BaseColor))
6102 Если (Metallic.Expression != nullptr)
6102   Обновляет Out операцией |= с (1ull << uint64(MP_Metallic))
6103 Если (Specular.Expression != nullptr)
6103   Обновляет Out операцией |= с (1ull << uint64(MP_Specular))
6104 Если (Roughness.Expression != nullptr)
6104   Обновляет Out операцией |= с (1ull << uint64(MP_Roughness))
6105 Если (Anisotropy.Expression != nullptr)
6105   Обновляет Out операцией |= с (1ull << uint64(MP_Anisotropy))
6106 Если (EmissiveColor.Expression != nullptr)
6106   Обновляет Out операцией |= с (1ull << uint64(MP_EmissiveColor))
6107 Если (Opacity.Expression != nullptr)
6107   Обновляет Out операцией |= с (1ull << uint64(MP_Opacity))
6108 Если (OpacityMask.Expression != nullptr)
6108   Обновляет Out операцией |= с (1ull << uint64(MP_OpacityMask))
6109 Если (Normal.Expression != nullptr)
6109   Обновляет Out операцией |= с (1ull << uint64(MP_Normal))
6110 Если (Tangent.Expression != nullptr)
6110   Обновляет Out операцией |= с (1ull << uint64(MP_Tangent))
6111 Если (WorldPositionOffset.Expression != nullptr)
6111   Обновляет Out операцией |= с (1ull << uint64(MP_WorldPositionOffset))
6112 Если (Displacement.Expression != nullptr)
6112   Обновляет Out операцией |= с (1ull << uint64(MP_Displacement))
6113 Если (SubsurfaceColor.Expression != nullptr)
6113   Обновляет Out операцией |= с (1ull << uint64(MP_SubsurfaceColor))
6114 Если (ClearCoat.Expression != nullptr)
6114   Обновляет Out операцией |= с (1ull << uint64(MP_CustomData0))
6115 Если (ClearCoatRoughness.Expression != nullptr)
6115   Обновляет Out операцией |= с (1ull << uint64(MP_CustomData1))
6116 Если (AmbientOcclusion.Expression != nullptr)
6116   Обновляет Out операцией |= с (1ull << uint64(MP_AmbientOcclusion))
6117 Если (Refraction.Expression != nullptr)
6117   Обновляет Out операцией |= с (1ull << uint64(MP_Refraction))
6118 Если (PixelDepthOffset.Expression != nullptr)
6118   Обновляет Out операцией |= с (1ull << uint64(MP_PixelDepthOffset))
6119 Если (ShadingModel.Expression != nullptr)
6119   Обновляет Out операцией |= с (1ull << uint64(MP_ShadingModel))
6120 Возвращает Out
```

<a id="sym-1334868"></a>

## UMaterialExpressionMakeMaterialAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6123 · function

```
int32 UMaterialExpressionMakeMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST с фрагментами · строки 6123–6171

```
6125 Объявляет — int32 Ret = INDEX_NONE;
6126 Объявляет — UMaterialExpression* Expression = nullptr;
6128 Операция — static_assert(MP_MAX == 35, "New material properties should be added to the end of the inputs for this expression. \
		The order of properties here should match the material results pins, the make material attriubtes node inputs and the mapping of IO indices to properties in GetMaterialPropertyFromInputOutputIndex().\
		Insertions into the middle of the properties or a change in the order of properties will also require that existing data is fixed up in DoMaterialAttributeReorder().\
		");
6134 Объявляет — EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(Compiler->GetMaterialAttribute());
6136 Выбор ветви — switch (Property)
6138   Ветка MP_BaseColor
6138     Записывает в Ret значение BaseColor.Compile(Compiler)
6138     Записывает в Expression значение BaseColor.Expression
6138     Выходит из ближайшего цикла или switch — break;
6139   Ветка MP_Metallic
6139     Записывает в Ret значение Metallic.Compile(Compiler)
6139     Записывает в Expression значение Metallic.Expression
6139     Выходит из ближайшего цикла или switch — break;
6140   Ветка MP_Specular
6140     Записывает в Ret значение Specular.Compile(Compiler)
6140     Записывает в Expression значение Specular.Expression
6140     Выходит из ближайшего цикла или switch — break;
6141   Ветка MP_Roughness
6141     Записывает в Ret значение Roughness.Compile(Compiler)
6141     Записывает в Expression значение Roughness.Expression
6141     Выходит из ближайшего цикла или switch — break;
6142   Ветка MP_Anisotropy
6142     Записывает в Ret значение Anisotropy.Compile(Compiler)
6142     Записывает в Expression значение Anisotropy.Expression
6142     Выходит из ближайшего цикла или switch — break;
6143   Ветка MP_EmissiveColor
6143     Записывает в Ret значение EmissiveColor.Compile(Compiler)
6143     Записывает в Expression значение EmissiveColor.Expression
6143     Выходит из ближайшего цикла или switch — break;
6144   Ветка MP_Opacity
6144     Записывает в Ret значение Opacity.Compile(Compiler)
6144     Записывает в Expression значение Opacity.Expression
6144     Выходит из ближайшего цикла или switch — break;
6145   Ветка MP_OpacityMask
6145     Записывает в Ret значение OpacityMask.Compile(Compiler)
6145     Записывает в Expression значение OpacityMask.Expression
6145     Выходит из ближайшего цикла или switch — break;
6146   Ветка MP_Normal
6146     Записывает в Ret значение Normal.Compile(Compiler)
6146     Записывает в Expression значение Normal.Expression
6146     Выходит из ближайшего цикла или switch — break;
6147   Ветка MP_Tangent
6147     Записывает в Ret значение Tangent.Compile(Compiler)
6147     Записывает в Expression значение Tangent.Expression
6147     Выходит из ближайшего цикла или switch — break;
6148   Ветка MP_WorldPositionOffset
6148     Записывает в Ret значение WorldPositionOffset.Compile(Compiler)
6148     Записывает в Expression значение WorldPositionOffset.Expression
6148     Выходит из ближайшего цикла или switch — break;
6149   Ветка MP_Displacement
6149     Записывает в Ret значение Displacement.Compile(Compiler)
6149     Записывает в Expression значение Displacement.Expression
6149     Выходит из ближайшего цикла или switch — break;
6150   Ветка MP_SubsurfaceColor
6150     Записывает в Ret значение SubsurfaceColor.Compile(Compiler)
6150     Записывает в Expression значение SubsurfaceColor.Expression
6150     Выходит из ближайшего цикла или switch — break;
6151   Ветка MP_CustomData0
6151     Записывает в Ret значение ClearCoat.Compile(Compiler)
6151     Записывает в Expression значение ClearCoat.Expression
6151     Выходит из ближайшего цикла или switch — break;
6152   Ветка MP_CustomData1
6152     Записывает в Ret значение ClearCoatRoughness.Compile(Compiler)
6152     Записывает в Expression значение ClearCoatRoughness.Expression
6152     Выходит из ближайшего цикла или switch — break;
6153   Ветка MP_AmbientOcclusion
6153     Записывает в Ret значение AmbientOcclusion.Compile(Compiler)
6153     Записывает в Expression значение AmbientOcclusion.Expression
6153     Выходит из ближайшего цикла или switch — break;
6154   Ветка MP_Refraction
6154     Записывает в Ret значение Refraction.Compile(Compiler)
6154     Записывает в Expression значение Refraction.Expression
6154     Выходит из ближайшего цикла или switch — break;
6155   Ветка MP_PixelDepthOffset
6155     Записывает в Ret значение PixelDepthOffset.Compile(Compiler)
6155     Записывает в Expression значение PixelDepthOffset.Expression
6155     Выходит из ближайшего цикла или switch — break;
6156   Ветка MP_ShadingModel
6156     Записывает в Ret значение ShadingModel.Compile(Compiler)
6156     Записывает в Expression значение ShadingModel.Expression
6156     Выходит из ближайшего цикла или switch — break;
6157 Операция — ;
6159 Если (Property >= MP_CustomizedUVs0 && Property <= MP_CustomizedUVs7)
6161   Записывает в Ret значение CustomizedUVs[Property - MP_CustomizedUVs0].Compile(Compiler)
6161   Записывает в Expression значение CustomizedUVs[Property - MP_CustomizedUVs0].Expression
6165 Если (Expression && INDEX_NONE == Ret)
6167   Вызывает Compiler->Errorf(TEXT("Error on property %s"), *FMaterialAttributeDefinitionMap::GetAttributeName(Property))
6170 Возвращает Ret
```

<a id="sym-1334869"></a>

## UMaterialExpressionMakeMaterialAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6173 · function

```
void UMaterialExpressionMakeMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 6173–6176

```
6175 Вызывает OutCaptions.Add(TEXT("MakeMaterialAttributes"))
```

<a id="sym-1334870"></a>

## UMaterialExpressionMakeMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6178 · function

```
EMaterialValueType UMaterialExpressionMakeMaterialAttributes::GetInputValueType(int32 InputIndex)
```

AST · строки 6178–6188

```
6180 Если (GetInputName(InputIndex).IsEqual("ShadingModel"))
6182   Возвращает MCT_ShadingModel
6184 Иначе
6186   Возвращает UMaterialExpression::GetInputValueType(InputIndex)
```

<a id="sym-1334871"></a>

## UMaterialExpressionMakeMaterialAttributes::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6190 · function

```
int32 UMaterialExpressionMakeMaterialAttributes::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 6190–6201

```
6194 Объявляет — FExpressionInput BaseColorTraced = BaseColor.GetTracedInput();
6195 Объявляет — UMaterialExpression* BaseColorExpression = BaseColor.Expression;
6196 Если (BaseColorExpression)
6198   Возвращает BaseColor.Compile(Compiler)
6200 Возвращает Compiler->Constant3(0, 0, 0)
```

<a id="sym-1334872"></a>

## UMaterialExpressionBreakMaterialAttributes::UMaterialExpressionBreakMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6206 · function

```
UMaterialExpressionBreakMaterialAttributes::UMaterialExpressionBreakMaterialAttributes(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 6206–6246

```
6207 Инициализирует — : Super(ObjectInitializer)
6209 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6210   Записывает в bShowOutputNameOnPin значение true
6211   Записывает в bShowMaskColorsOnPin значение false
6213   Операция — static_assert(MP_MAX == 35, "New material properties should be added to the end of the outputs for this expression. \
		The order of properties here should match the material results pins, the make material attributes node inputs and the mapping of IO indices to properties in GetMaterialPropertyFromInputOutputIndex().\
		Insertions into the middle of the properties or a change in the order of properties will also require that existing data is fixed up in DoMaterialAttributesReorder().\
		");
6219   Вызывает Outputs.Reset()
6220   Вызывает Outputs.Add(FExpressionOutput(TEXT("BaseColor"), 1, 1, 1, 1, 0))
6221   Вызывает Outputs.Add(FExpressionOutput(TEXT("Metallic"), 1, 1, 0, 0, 0))
6222   Вызывает Outputs.Add(FExpressionOutput(TEXT("Specular"), 1, 1, 0, 0, 0))
6223   Вызывает Outputs.Add(FExpressionOutput(TEXT("Roughness"), 1, 1, 0, 0, 0))
6224   Вызывает Outputs.Add(FExpressionOutput(TEXT("Anisotropy"), 1, 1, 0, 0, 0))
6225   Вызывает Outputs.Add(FExpressionOutput(TEXT("EmissiveColor"), 1, 1, 1, 1, 0))
6226   Вызывает Outputs.Add(FExpressionOutput(TEXT("Opacity"), 1, 1, 0, 0, 0))
6227   Вызывает Outputs.Add(FExpressionOutput(TEXT("OpacityMask"), 1, 1, 0, 0, 0))
6228   Вызывает Outputs.Add(FExpressionOutput(TEXT("Normal"), 1, 1, 1, 1, 0))
6229   Вызывает Outputs.Add(FExpressionOutput(TEXT("Tangent"), 1, 1, 1, 1, 0))
6230   Вызывает Outputs.Add(FExpressionOutput(TEXT("WorldPositionOffset"), 1, 1, 1, 1, 0))
6231   Вызывает Outputs.Add(FExpressionOutput(TEXT("SubsurfaceColor"), 1, 1, 1, 1, 0))
6232   Вызывает Outputs.Add(FExpressionOutput(TEXT("ClearCoat"), 1, 1, 0, 0, 0))
6233   Вызывает Outputs.Add(FExpressionOutput(TEXT("ClearCoatRoughness"), 1, 1, 0, 0, 0))
6234   Вызывает Outputs.Add(FExpressionOutput(TEXT("AmbientOcclusion"), 1, 1, 0, 0, 0))
6235   Вызывает Outputs.Add(FExpressionOutput(TEXT("Refraction"), 1, 1, 1, 0, 0))
6237   Цикл — for (int32 UVIndex = 0; UVIndex <= MP_CustomizedUVs7 - MP_CustomizedUVs0; UVIndex++)
6239     Вызывает Outputs.Add(FExpressionOutput(*FString::Printf(TEXT("CustomizedUV%u"), UVIndex), 1, 1, 1, 0, 0))
6242   Вызывает Outputs.Add(FExpressionOutput(TEXT("PixelDepthOffset"), 1, 1, 0, 0, 0))
6243   Вызывает Outputs.Add(FExpressionOutput(TEXT("ShadingModel"), 0, 0, 0, 0, 0))
6244   Вызывает Outputs.Add(FExpressionOutput(TEXT("Displacement"), 1, 1, 0, 0, 0))
```

<a id="sym-1334873"></a>

## UMaterialExpressionBreakMaterialAttributes::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6248 · function

```
void UMaterialExpressionBreakMaterialAttributes::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 6248–6287

```
6250 Вызывает Super::Serialize(Record)
6251 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
6253 Вызывает UnderlyingArchive.UsingCustomVersion(FRenderingObjectVersion::GUID)
6255 Ветка препроцессора — #if WITH_EDITOR
6256   Если (UnderlyingArchive.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::FixedLegacyMaterialAttributeNodeTypes)
6259     Объявляет — int32 OutputIndex = 0;
6261     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 1, 0)
6261     Операция — ++OutputIndex
6262     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6262     Операция — ++OutputIndex
6263     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6263     Операция — ++OutputIndex
6264     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6264     Операция — ++OutputIndex
6265     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6265     Операция — ++OutputIndex
6266     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 1, 0)
6266     Операция — ++OutputIndex
6267     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6267     Операция — ++OutputIndex
6268     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6268     Операция — ++OutputIndex
6269     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 1, 0)
6269     Операция — ++OutputIndex
6270     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 1, 0)
6270     Операция — ++OutputIndex
6271     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 1, 0)
6271     Операция — ++OutputIndex
6272     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 1, 0)
6272     Операция — ++OutputIndex
6273     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6273     Операция — ++OutputIndex
6274     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6274     Операция — ++OutputIndex
6275     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6275     Операция — ++OutputIndex
6276     Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 0, 0)
6276     Операция — ++OutputIndex
6278     Цикл — for (int32 i = 0; i <= MP_CustomizedUVs7 - MP_CustomizedUVs0; ++i, ++OutputIndex)
6280       Вызывает Outputs[OutputIndex].SetMask(1, 1, 1, 0, 0)
6283     Вызывает Outputs[OutputIndex].SetMask(1, 1, 0, 0, 0)
6283     Операция — ++OutputIndex
6284     Вызывает Outputs[OutputIndex].SetMask(0, 0, 0, 0, 0)
```

<a id="sym-1334874"></a>

## UMaterialExpressionBreakMaterialAttributes::BuildPropertyToIOIndexMap

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6292 · function

```
void UMaterialExpressionBreakMaterialAttributes::BuildPropertyToIOIndexMap()
```

AST · строки 6292–6324

```
6294 Если (PropertyToIOIndexMap.Num() == 0)
6296   Вызывает PropertyToIOIndexMap.Add(MP_BaseColor, 0)
6297   Вызывает PropertyToIOIndexMap.Add(MP_Metallic, 1)
6298   Вызывает PropertyToIOIndexMap.Add(MP_Specular, 2)
6299   Вызывает PropertyToIOIndexMap.Add(MP_Roughness, 3)
6300   Вызывает PropertyToIOIndexMap.Add(MP_Anisotropy, 4)
6301   Вызывает PropertyToIOIndexMap.Add(MP_EmissiveColor, 5)
6302   Вызывает PropertyToIOIndexMap.Add(MP_Opacity, 6)
6303   Вызывает PropertyToIOIndexMap.Add(MP_OpacityMask, 7)
6304   Вызывает PropertyToIOIndexMap.Add(MP_Normal, 8)
6305   Вызывает PropertyToIOIndexMap.Add(MP_Tangent, 9)
6306   Вызывает PropertyToIOIndexMap.Add(MP_WorldPositionOffset, 10)
6307   Вызывает PropertyToIOIndexMap.Add(MP_SubsurfaceColor, 11)
6308   Вызывает PropertyToIOIndexMap.Add(MP_CustomData0, 12)
6309   Вызывает PropertyToIOIndexMap.Add(MP_CustomData1, 13)
6310   Вызывает PropertyToIOIndexMap.Add(MP_AmbientOcclusion, 14)
6311   Вызывает PropertyToIOIndexMap.Add(MP_Refraction, 15)
6312   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs0, 16)
6313   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs1, 17)
6314   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs2, 18)
6315   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs3, 19)
6316   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs4, 20)
6317   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs5, 21)
6318   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs6, 22)
6319   Вызывает PropertyToIOIndexMap.Add(MP_CustomizedUVs7, 23)
6320   Вызывает PropertyToIOIndexMap.Add(MP_PixelDepthOffset, 24)
6321   Вызывает PropertyToIOIndexMap.Add(MP_ShadingModel, 25)
6322   Вызывает PropertyToIOIndexMap.Add(MP_Displacement, 26)
```

<a id="sym-1334875"></a>

## UMaterialExpressionBreakMaterialAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6326 · function

```
int32 UMaterialExpressionBreakMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 6326–6342

```
6328 Вызывает BuildPropertyToIOIndexMap()
6332 Объявляет — const EMaterialProperty* Property = PropertyToIOIndexMap.FindKey(OutputIndex);
6334 Если (!Property)
6336   Возвращает Compiler->Errorf(TEXT("Tried to compile material attributes?"))
6338 Иначе
6340   Возвращает MaterialAttributes.CompileWithDefault(Compiler, FMaterialAttributeDefinitionMap::GetID(*Property))
```

<a id="sym-1334876"></a>

## UMaterialExpressionBreakMaterialAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6344 · function

```
void UMaterialExpressionBreakMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 6344–6347

```
6346 Вызывает OutCaptions.Add(TEXT("BreakMaterialAttributes"))
```

<a id="sym-1334877"></a>

## UMaterialExpressionBreakMaterialAttributes::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6350 · function

```
FName UMaterialExpressionBreakMaterialAttributes::GetInputName(int32 InputIndex) const
```

AST · строки 6350–6357

```
6352 Если ( 0 == InputIndex )
6354   Возвращает *NSLOCTEXT("BreakMaterialAttributes", "InputName", "Attr").ToString()
6356 Возвращает NAME_None
```

<a id="sym-1334878"></a>

## UMaterialExpressionBreakMaterialAttributes::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6359 · function

```
bool UMaterialExpressionBreakMaterialAttributes::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6359–6362

```
6361 Возвращает true
```

<a id="sym-1334879"></a>

## UMaterialExpressionBreakMaterialAttributes::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6364 · function

```
EMaterialValueType UMaterialExpressionBreakMaterialAttributes::GetOutputValueType(int32 OutputIndex)
```

AST · строки 6364–6378

```
6366 Вызывает BuildPropertyToIOIndexMap()
6368 Объявляет — const EMaterialProperty* Property = PropertyToIOIndexMap.FindKey(OutputIndex);
6370 Если (Property && *Property == EMaterialProperty::MP_ShadingModel)
6372   Возвращает MCT_ShadingModel
6374 Иначе
6376   Возвращает UMaterialExpression::GetOutputValueType(OutputIndex)
```

<a id="sym-1334880"></a>

## UMaterialExpressionGetMaterialAttributes::UMaterialExpressionGetMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6384 · function

```
UMaterialExpressionGetMaterialAttributes::UMaterialExpressionGetMaterialAttributes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6384–6399

```
6385 Инициализирует — : Super(ObjectInitializer)
6387 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6388   Записывает в bShowOutputNameOnPin значение true
6391 Ветка препроцессора — #if WITH_EDITOR
6393   Вызывает Outputs.Reset()
6394   Вызывает Outputs.Add(FExpressionOutput(TEXT("MaterialAttributes"), 0, 0, 0, 0, 0))
6396   Вызывает CachedInputs.Empty()
6397   Вызывает CachedInputs.Push(&MaterialAttributes)
```

<a id="sym-1334881"></a>

## UMaterialExpressionGetMaterialAttributes::CreateOrGetOutputAttribute

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6402 · function

```
int32 UMaterialExpressionGetMaterialAttributes::CreateOrGetOutputAttribute(EMaterialProperty Attribute)
```

AST · строки 6402–6432

```
6404 Объявляет — int32 OutputIndex = INDEX_NONE;
6405 Если (Attribute == MP_MaterialAttributes)
6407   Записывает в OutputIndex значение GET_SET_MA_MATERIALATTRIBUTESINDEX
6409 Иначе
6411   Объявляет — FGuid AttributeId = FMaterialAttributeDefinitionMap::GetID(Attribute);
6412   Если (AttributeGetTypes.Find(AttributeId, OutputIndex))
6418     Операция — OutputIndex++
6420   Иначе
6422     Объявляет — int32 GetTypesIndex = AttributeGetTypes.Add(AttributeId);
6423     Если (GetTypesIndex != INDEX_NONE)
6425       Вызывает PreEditChange(nullptr)
6426       Объявляет — FString AttributeName = FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeGetTypes[GetTypesIndex], Material).ToString();
6427       Записывает в OutputIndex значение Outputs.Add(FExpressionOutput(*AttributeName, 0, 0, 0, 0, 0))
6431 Возвращает OutputIndex
```

<a id="sym-1334882"></a>

## UMaterialExpressionGetMaterialAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6434 · function

```
int32 UMaterialExpressionGetMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 6434–6469

```
6437 Объявляет — const int32 NumOutputPins = AttributeGetTypes.Num();
6438 Цикл — for (int32 i = 0; i < NumOutputPins; ++i)
6440   Цикл — for (int j = i + 1; j < NumOutputPins; ++j)
6442     Если (AttributeGetTypes[i] == AttributeGetTypes[j])
6444       Возвращает Compiler->Errorf(TEXT("Duplicate attribute types."))
6448   Если (FMaterialAttributeDefinitionMap::GetProperty(AttributeGetTypes[i]) == MP_MAX)
6450     Возвращает Compiler->Errorf(TEXT("Property type doesn't exist, needs re-mapping?"))
6455 Объявляет — int32 Result = INDEX_NONE;
6457 Если (OutputIndex == GET_SET_MA_MATERIALATTRIBUTESINDEX)
6459   Объявляет — const FGuid AttributeID = Compiler->GetMaterialAttribute();
6460   Записывает в Result значение MaterialAttributes.CompileWithDefault(Compiler, AttributeID)
6462 Иначе
6462   Если (OutputIndex > GET_SET_MA_MATERIALATTRIBUTESINDEX)
6464     Вызывает checkf(OutputIndex <= AttributeGetTypes.Num(), TEXT("Requested non-existent pin."))
6465     Записывает в Result значение MaterialAttributes.CompileWithDefault(Compiler, AttributeGetTypes[OutputIndex-1])
6468 Возвращает Result
```

<a id="sym-1334883"></a>

## UMaterialExpressionGetMaterialAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6471 · function

```
void UMaterialExpressionGetMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 6471–6474

```
6473 Вызывает OutCaptions.Add(TEXT("GetMaterialAttributes"))
```

<a id="sym-1334884"></a>

## UMaterialExpressionGetMaterialAttributes::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6476 · function

```
FName UMaterialExpressionGetMaterialAttributes::GetInputName(int32 InputIndex) const
```

AST · строки 6476–6479

```
6478 Возвращает NAME_None
```

<a id="sym-1334885"></a>

## UMaterialExpressionGetMaterialAttributes::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6481 · function

```
EMaterialValueType UMaterialExpressionGetMaterialAttributes::GetOutputValueType(int32 OutputIndex)
```

AST · строки 6481–6502

```
6484 Объявляет — EMaterialValueType OutputType = Super::GetOutputValueType(OutputIndex);
6487 Если (OutputIndex > GET_SET_MA_MATERIALATTRIBUTESINDEX)
6489   Вызывает ensure(OutputIndex < AttributeGetTypes.Num() + 1)
6490   Объявляет — EMaterialValueType PinType = FMaterialAttributeDefinitionMap::GetValueType(AttributeGetTypes[OutputIndex - 1]);
6491   Если (PinType == MCT_ShadingModel)
6493     Записывает в OutputType значение PinType
6495   Иначе
6495     Если (PinType == MCT_Substrate)
6497       Записывает в OutputType значение PinType
6501 Возвращает OutputType
```

<a id="sym-1334886"></a>

## UMaterialExpressionGetMaterialAttributes::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6504 · function

```
bool UMaterialExpressionGetMaterialAttributes::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 6504–6520

```
6506 Если (MaterialAttributes.Expression)
6508   Объявляет — EMaterialValueType OutputType = IsResultMaterialAttributes(OutputIndex) ? MCT_MaterialAttributes : FMaterialAttributeDefinitionMap::GetValueType(AttributeGetTypes[OutputIndex - 1]);
6509   Выбор ветви — switch (OutputType)
6511     Ветка MCT_Substrate
6511       Возвращает true
6512     Ветка MCT_MaterialAttributes
6514       Возвращает MaterialAttributes.Expression->IsResultSubstrateMaterial(MaterialAttributes.OutputIndex)
6516     Ветка default
6516       Выходит из ближайшего цикла или switch — break;
6519 Возвращает false
```

<a id="sym-1334887"></a>

## UMaterialExpressionGetMaterialAttributes::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6522 · function

```
void UMaterialExpressionGetMaterialAttributes::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 6522–6528

```
6524 Если (IsResultSubstrateMaterial(OutputIndex))
6526   Вызывает MaterialAttributes.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, MaterialAttributes.OutputIndex)
```

<a id="sym-1334888"></a>

## UMaterialExpressionGetMaterialAttributes::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6530 · function

```
FSubstrateOperator * UMaterialExpressionGetMaterialAttributes::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 6530–6537

```
6532 Если (IsResultSubstrateMaterial(OutputIndex))
6534   Возвращает MaterialAttributes.Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, MaterialAttributes.OutputIndex)
6536 Возвращает nullptr
```

<a id="sym-1334889"></a>

## UMaterialExpressionGetMaterialAttributes::PreEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6539 · function

```
void UMaterialExpressionGetMaterialAttributes::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 6539–6549

```
6542 Вызывает PreEditAttributeGetTypes.Empty()
6543 Перебор — for (const FGuid& AttributeID : AttributeGetTypes)
6545   Вызывает PreEditAttributeGetTypes.Add(AttributeID)
6546 Операция — ;
6548 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1334890"></a>

## UMaterialExpressionGetMaterialAttributes::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6551 · function

```
void UMaterialExpressionGetMaterialAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 6551–6626

```
6553 Если (PropertyChangedEvent.MemberProperty && GraphNode)
6555   Если (PreEditAttributeGetTypes.Num() < AttributeGetTypes.Num())
6558     Записывает в AttributeGetTypes.Last() значение FMaterialAttributeDefinitionMap::GetDefaultID()
6561     Объявляет — const TArray<FGuid>& OrderedVisibleAttributes = FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList();
6562     Перебор — for (const FGuid& AttributeID : OrderedVisibleAttributes)
6564       Если (PreEditAttributeGetTypes.Find(AttributeID) == INDEX_NONE)
6566         Записывает в AttributeGetTypes.Last() значение AttributeID
6567         Выходит из ближайшего цикла или switch — break;
6572     Объявляет — FString AttributeName = FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeGetTypes.Last(), Material).ToString();
6573     Вызывает Outputs.Add(FExpressionOutput(*AttributeName, 0, 0, 0, 0, 0))
6575     Вызывает GraphNode->ReconstructNode()
6577   Иначе
6577     Если (PreEditAttributeGetTypes.Num() > AttributeGetTypes.Num())
6579       Если (AttributeGetTypes.Num() == 0)
6582         Цикл с условием — while (Outputs.Num() > 1)
6584           Вызывает Outputs.Pop()
6585           Вызывает GraphNode->RemovePinAt(Outputs.Num(), EGPD_Output)
6588       Иначе
6591         Объявляет — int32 RemovedInputIndex = INDEX_NONE;
6593         Цикл — for (int32 Attribute = 0; Attribute < AttributeGetTypes.Num(); ++Attribute)
6596           Если (AttributeGetTypes[Attribute] != PreEditAttributeGetTypes[Attribute])
6598             Записывает в RemovedInputIndex значение Attribute + 1
6599             Вызывает Outputs.RemoveAt(RemovedInputIndex)
6600             Выходит из ближайшего цикла или switch — break;
6602         Операция — ;
6604         Если (RemovedInputIndex == INDEX_NONE)
6606           Вызывает Outputs.Pop()
6607           Записывает в RemovedInputIndex значение Outputs.Num()
6610         Вызывает GraphNode->RemovePinAt(RemovedInputIndex, EGPD_Output)
6613     Иначе
6616       Цикл — for (int i = 1; i < Outputs.Num(); ++i)
6618         Записывает в Outputs[i].OutputName значение *FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeGetTypes[i-1], Material).ToString()
6621       Вызывает GraphNode->ReconstructNode()
6625 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
```

<a id="sym-1334891"></a>

## UMaterialExpressionGetMaterialAttributes::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6628 · function

```
void UMaterialExpressionGetMaterialAttributes::PostLoad()
```

AST · строки 6628–6641

```
6630 Вызывает Super::PostLoad()
6633 Вызывает check(Outputs.Num() == AttributeGetTypes.Num() + 1)
6636 Цикл — for (int i = 1; i < Outputs.Num(); ++i)
6638   Объявляет — const FString DisplayName = FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeGetTypes[i - 1], Material).ToString();
6639   Записывает в Outputs[i].OutputName значение *DisplayName
```

<a id="sym-1334892"></a>

## UMaterialExpressionSetMaterialAttributes::UMaterialExpressionSetMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6646 · function

```
UMaterialExpressionSetMaterialAttributes::UMaterialExpressionSetMaterialAttributes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6646–6654

```
6647 Инициализирует — : Super(ObjectInitializer)
6649 Ветка препроцессора — #if WITH_EDITOR
6651   Вызывает Inputs.Reset()
6652   Вызывает Inputs.Add(FMaterialAttributesInput())
```

<a id="sym-1334893"></a>

## UMaterialExpressionSetMaterialAttributes::GetConnectedInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6657 · function

```
uint64 UMaterialExpressionSetMaterialAttributes::GetConnectedInputs() const
```

AST · строки 6657–6676

```
6659 Объявляет — uint64 Out = 0ull;
6660 Объявляет — const int32 NumInputPins = AttributeSetTypes.Num();
6661 Цикл — for (int32 PinIndex = 0; PinIndex < NumInputPins; ++PinIndex)
6663   Объявляет — const uint64 Bitmask = FMaterialAttributeDefinitionMap::GetBitmask(AttributeSetTypes[PinIndex]);
6664   Объявляет — const EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(AttributeSetTypes[PinIndex]);
6665   Объявляет — const FExpressionInput& AttributeInput = Inputs[PinIndex + 1];
6669   Объявляет — const bool bMarkInputAsConnected = Property != EMaterialProperty::MP_Anisotropy || (Property == EMaterialProperty::MP_Anisotropy && AttributeInput.GetTracedInput().Expression);
6670   Если (bMarkInputAsConnected)
6672     Обновляет Out операцией |= с Bitmask
6675 Возвращает Out
```

<a id="sym-1334894"></a>

## UMaterialExpressionSetMaterialAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6678 · function

```
int32 UMaterialExpressionSetMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 6678–6755

```
6681 Объявляет — const int32 NumInputPins = AttributeSetTypes.Num();
6682 Цикл — for (int32 i = 0; i < NumInputPins; ++i)
6684   Цикл — for (int j = i + 1; j < NumInputPins; ++j)
6686     Если (AttributeSetTypes[i] == AttributeSetTypes[j])
6688       Возвращает Compiler->Errorf(TEXT("Duplicate attribute types."))
6692   Если (FMaterialAttributeDefinitionMap::GetProperty(AttributeSetTypes[i]) == MP_MAX)
6694     Возвращает Compiler->Errorf(TEXT("Property type doesn't exist, needs re-mapping?"))
6699 Объявляет — const FGuid CompilingAttributeID = Compiler->GetMaterialAttribute();
6700 Если (CompilingAttributeID == FMaterialAttributeDefinitionMap::GetID(MP_MaterialAttributes))
6702   Объявляет — int32 Result = INDEX_NONE;
6703   Если (Inputs[GET_SET_MA_MATERIALATTRIBUTESINDEX].GetTracedInput().Expression)
6705     Записывает в Result значение Inputs[GET_SET_MA_MATERIALATTRIBUTESINDEX].GetTracedInput().Compile(Compiler)
6707   Иначе
6709     Записывает в Result значение Compiler->DefaultMaterialAttributes()
6712   Цикл — for (int32 PinIndex = 0; PinIndex < AttributeSetTypes.Num(); ++PinIndex)
6714     Объявляет — const FExpressionInput& AttributeInput = Inputs[PinIndex + 1];
6715     Если (AttributeInput.GetTracedInput().Expression)
6717       Объявляет — const FGuid& AttributeID = AttributeSetTypes[PinIndex];
6719       Объявляет — const EShaderFrequency AttributeFrequency = FMaterialAttributeDefinitionMap::GetShaderFrequency(AttributeID);
6720       Если (AttributeFrequency == Compiler->GetCurrentShaderFrequency())
6722         Объявляет — const int32 AttributeResult = AttributeInput.GetTracedInput().Compile(Compiler);
6723         Если (AttributeResult != INDEX_NONE)
6725           Записывает в Result значение Compiler->SetMaterialAttribute(Result, AttributeResult, AttributeID)
6730   Возвращает Result
6732 Иначе
6734   Объявляет — FExpressionInput* AttributeInput = nullptr;
6736   Объявляет — int32 PinIndex;
6737   Если (AttributeSetTypes.Find(CompilingAttributeID, PinIndex))
6739     Вызывает checkf(PinIndex + 1 < Inputs.Num(), TEXT("Requested non-existent pin."))
6740     Записывает в AttributeInput значение &Inputs[PinIndex + 1]
6743   Если (AttributeInput && AttributeInput->GetTracedInput().Expression)
6745     Объявляет — EMaterialValueType ValueType = FMaterialAttributeDefinitionMap::GetValueType(CompilingAttributeID);
6746     Возвращает Compiler->ValidCast(AttributeInput->GetTracedInput().Compile(Compiler), ValueType)
6748   Иначе
6748     Если (Inputs[GET_SET_MA_MATERIALATTRIBUTESINDEX].GetTracedInput().Expression)
6750       Возвращает Inputs[GET_SET_MA_MATERIALATTRIBUTESINDEX].GetTracedInput().Compile(Compiler)
6753   Возвращает FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, CompilingAttributeID)
```

<a id="sym-1334895"></a>

## UMaterialExpressionSetMaterialAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6757 · function

```
void UMaterialExpressionSetMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 6757–6760

```
6759 Вызывает OutCaptions.Add(TEXT("SetMaterialAttributes"))
```

<a id="sym-1334896"></a>

## UMaterialExpressionSetMaterialAttributes::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6762 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionSetMaterialAttributes::GetInputsView()
```

AST · строки 6762–6771

```
6764 Вызывает CachedInputs.Empty()
6765 Вызывает CachedInputs.Reserve(Inputs.Num())
6766 Перебор — for (FExpressionInput& Input : Inputs)
6768   Вызывает CachedInputs.Push(&Input)
6770 Возвращает CachedInputs
```

<a id="sym-1334897"></a>

## UMaterialExpressionSetMaterialAttributes::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6773 · function

```
FExpressionInput * UMaterialExpressionSetMaterialAttributes::GetInput(int32 InputIndex)
```

AST · строки 6773–6776

```
6775 Возвращает Inputs.IsValidIndex(InputIndex) ? &Inputs[InputIndex] : nullptr
```

<a id="sym-1334898"></a>

## UMaterialExpressionSetMaterialAttributes::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6778 · function

```
FName UMaterialExpressionSetMaterialAttributes::GetInputName(int32 InputIndex) const
```

AST · строки 6778–6792

```
6780 Объявляет — FName Name;
6782 Если (InputIndex == GET_SET_MA_MATERIALATTRIBUTESINDEX)
6784   Записывает в Name значение *NSLOCTEXT("SetMaterialAttributes", "InputName", "MaterialAttributes").ToString()
6786 Иначе
6786   Если (InputIndex > GET_SET_MA_MATERIALATTRIBUTESINDEX)
6788     Записывает в Name значение *FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeSetTypes[InputIndex-1], Material).ToString()
6791 Возвращает Name
```

<a id="sym-1334899"></a>

## UMaterialExpressionSetMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6794 · function

```
EMaterialValueType UMaterialExpressionSetMaterialAttributes::GetInputValueType(int32 InputIndex)
```

AST · строки 6794–6820

```
6796 Объявляет — EMaterialValueType InputType = MCT_Unknown;
6798 Если (InputIndex == GET_SET_MA_MATERIALATTRIBUTESINDEX)
6800   Записывает в InputType значение MCT_MaterialAttributes
6802 Иначе
6802   Если (InputIndex > GET_SET_MA_MATERIALATTRIBUTESINDEX && InputIndex < AttributeSetTypes.Num() + 1)
6804     Записывает в InputType значение FMaterialAttributeDefinitionMap::GetValueType(AttributeSetTypes[InputIndex - 1])
6805     Если (InputType == MCT_ShadingModel)
6807       Записывает в InputType значение MCT_ShadingModel
6809     Иначе
6809       Если (InputType == MCT_Substrate)
6811         Записывает в InputType значение MCT_Substrate
6813       Иначе
6815         Записывает в InputType значение MCT_Float3
6819 Возвращает InputType
```

<a id="sym-1334900"></a>

## UMaterialExpressionSetMaterialAttributes::CreateOrGetInputAttribute

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6822 · function

```
int32 UMaterialExpressionSetMaterialAttributes::CreateOrGetInputAttribute(EMaterialProperty Attribute)
```

AST · строки 6822–6855

```
6824 Объявляет — int32 InputsIndex = INDEX_NONE;
6825 Если (Attribute == MP_MaterialAttributes)
6827   Записывает в InputsIndex значение GET_SET_MA_MATERIALATTRIBUTESINDEX
6829 Иначе
6831   Объявляет — FGuid AttributeId = FMaterialAttributeDefinitionMap::GetID(Attribute);
6832   Если (AttributeSetTypes.Find(AttributeId, InputsIndex))
6838     Операция — InputsIndex++
6840   Иначе
6842     Объявляет — int32 SetTypesIndex = AttributeSetTypes.Add(AttributeId);
6843     Если (SetTypesIndex != INDEX_NONE)
6845       Вызывает PreEditChange(nullptr)
6846       Записывает в InputsIndex значение Inputs.Add(FExpressionInput())
6847       Если (Inputs.IsValidIndex(InputsIndex))
6849         Записывает в Inputs[InputsIndex].InputName значение FName(*FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeSetTypes[SetTypesIndex], Material).ToString())
6854 Возвращает InputsIndex
```

<a id="sym-1334901"></a>

## UMaterialExpressionSetMaterialAttributes::ConnectInputAttribute

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6857 · function

```
bool UMaterialExpressionSetMaterialAttributes::ConnectInputAttribute(EMaterialProperty Attribute,UMaterialExpression * Expression,int32 OutputIndex)
```

AST · строки 6857–6866

```
6859 Объявляет — int32 Index = CreateOrGetInputAttribute(Attribute);
6860 Если (Expression && OutputIndex != INDEX_NONE && Inputs.IsValidIndex(Index))
6862   Вызывает Inputs[Index].Connect(OutputIndex, Expression)
6863   Возвращает Inputs[Index].IsConnected()
6865 Возвращает false
```

<a id="sym-1334902"></a>

## UMaterialExpressionSetMaterialAttributes::GetSubstrateMaterialInputIndex

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6868 · function

```
bool UMaterialExpressionSetMaterialAttributes::GetSubstrateMaterialInputIndex(int32 OutputIndex,int32 & InputIndex)
```

AST · строки 6868–6886

```
6870 Цикл — for (InputIndex = Inputs.Num() - 1; InputIndex > GET_SET_MA_MATERIALATTRIBUTESINDEX; InputIndex--)
6872   Если (GetInputValueType(InputIndex) == MCT_Substrate && Inputs[InputIndex].IsConnected())
6874     Возвращает true
6879 Записывает в InputIndex значение GET_SET_MA_MATERIALATTRIBUTESINDEX
6880 Если (GetInputValueType(InputIndex) == MCT_MaterialAttributes && Inputs[InputIndex].IsConnected())
6882   Возвращает Inputs[InputIndex].Expression->IsResultSubstrateMaterial(Inputs[InputIndex].OutputIndex)
6885 Возвращает false
```

<a id="sym-1334903"></a>

## UMaterialExpressionSetMaterialAttributes::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6888 · function

```
bool UMaterialExpressionSetMaterialAttributes::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 6888–6892

```
6890 Объявляет — int32 InputIndex = INDEX_NONE;
6891 Возвращает GetSubstrateMaterialInputIndex(OutputIndex, InputIndex)
```

<a id="sym-1334904"></a>

## UMaterialExpressionSetMaterialAttributes::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6894 · function

```
void UMaterialExpressionSetMaterialAttributes::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 6894–6901

```
6896 Объявляет — int32 InputIndex = INDEX_NONE;
6897 Если (GetSubstrateMaterialInputIndex(OutputIndex, InputIndex))
6899   Вызывает Inputs[InputIndex].Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, Inputs[InputIndex].OutputIndex)
```

<a id="sym-1334905"></a>

## UMaterialExpressionSetMaterialAttributes::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6903 · function

```
FSubstrateOperator * UMaterialExpressionSetMaterialAttributes::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 6903–6911

```
6905 Объявляет — int32 InputIndex = INDEX_NONE;
6906 Если (GetSubstrateMaterialInputIndex(OutputIndex, InputIndex))
6908   Возвращает Inputs[InputIndex].Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, Inputs[InputIndex].OutputIndex)
6910 Возвращает nullptr
```

<a id="sym-1334906"></a>

## UMaterialExpressionSetMaterialAttributes::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6913 · function

```
void UMaterialExpressionSetMaterialAttributes::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 6913–6916

```
6915 Вызывает ConvertToMultilineToolTip(TEXT("Allows assigning values to specific inputs on a material attributes pin. Any unconnected inputs will be unchanged."), 40, OutToolTip)
```

<a id="sym-1334907"></a>

## UMaterialExpressionSetMaterialAttributes::PreEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6918 · function

```
void UMaterialExpressionSetMaterialAttributes::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 6918–6928

```
6921 Вызывает PreEditAttributeSetTypes.Empty()
6922 Перебор — for (const FGuid& AttributeID : AttributeSetTypes)
6924   Вызывает PreEditAttributeSetTypes.Add(AttributeID)
6925 Операция — ;
6927 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1334908"></a>

## UMaterialExpressionSetMaterialAttributes::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 6930 · function

```
void UMaterialExpressionSetMaterialAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 6930–7003

```
6932 Если (PropertyChangedEvent.MemberProperty && GraphNode)
6934   Если (PreEditAttributeSetTypes.Num() < AttributeSetTypes.Num())
6937     Записывает в AttributeSetTypes.Last() значение FMaterialAttributeDefinitionMap::GetDefaultID()
6940     Объявляет — const TArray<FGuid>& OrderedVisibleAttributes = FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList();
6941     Перебор — for (const FGuid& AttributeID : OrderedVisibleAttributes)
6943       Если (PreEditAttributeSetTypes.Find(AttributeID) == INDEX_NONE)
6945         Записывает в AttributeSetTypes.Last() значение AttributeID
6946         Выходит из ближайшего цикла или switch — break;
6951     Вызывает Inputs.Add(FExpressionInput())
6952     Записывает в Inputs.Last().InputName значение FName(*FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeSetTypes.Last(), Material).ToString())
6953     Вызывает GraphNode->ReconstructNode()
6955   Иначе
6955     Если (PreEditAttributeSetTypes.Num() > AttributeSetTypes.Num())
6957       Если (AttributeSetTypes.Num() == 0)
6960         Цикл с условием — while (Inputs.Num() > 1)
6962           Вызывает Inputs.Pop()
6963           Вызывает GraphNode->RemovePinAt(Inputs.Num(), EGPD_Input)
6966       Иначе
6969         Объявляет — int32 RemovedInputIndex = INDEX_NONE;
6971         Цикл — for (int32 Attribute = 0; Attribute < AttributeSetTypes.Num(); ++Attribute)
6974           Если (AttributeSetTypes[Attribute] != PreEditAttributeSetTypes[Attribute])
6976             Записывает в RemovedInputIndex значение Attribute + 1
6977             Вызывает Inputs.RemoveAt(RemovedInputIndex)
6978             Выходит из ближайшего цикла или switch — break;
6980         Операция — ;
6982         Если (RemovedInputIndex == INDEX_NONE)
6984           Вызывает Inputs.Pop()
6985           Записывает в RemovedInputIndex значение Inputs.Num()
6988         Вызывает GraphNode->RemovePinAt(RemovedInputIndex, EGPD_Input)
6991     Иначе
6994       Цикл — for (int i = 1; i < Inputs.Num(); ++i)
6996         Записывает в Inputs[i].InputName значение FName(*FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(AttributeSetTypes[i - 1], Material).ToString())
6998       Вызывает GraphNode->ReconstructNode()
7002 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
```

<a id="sym-1334909"></a>

## UMaterialExpressionSetMaterialAttributes::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7005 · function

```
int32 UMaterialExpressionSetMaterialAttributes::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7005–7043

```
7008 Объявляет — int32 InputIndex = 0;
7009 Перебор — for (const FGuid& AttributeType : AttributeSetTypes)
7011   Объявляет — EMaterialProperty MaterialProperty = FMaterialAttributeDefinitionMap::GetProperty(AttributeType);
7012   Если (MaterialProperty == MP_BaseColor && Inputs.Num() > (InputIndex + 1))
7014     Объявляет — FExpressionInput BaseColorInput = Inputs[InputIndex + 1];
7017     Объявляет — FExpressionInput BaseColorTraced = BaseColorInput.GetTracedInput();
7018     Объявляет — UMaterialExpression* BaseColorExpression = BaseColorTraced.Expression;
7019     Если (BaseColorExpression)
7021       Возвращает BaseColorInput.Compile(Compiler)
7024   Операция — InputIndex++
7028 Если (Inputs.Num() > 0)
7030   Объявляет — FExpressionInput MaterialAttributeInput = Inputs[0];
7031   Объявляет — FExpressionInput MaterialAttributeTraced = MaterialAttributeInput.GetTracedInput();
7032   Объявляет — UMaterialExpression* MaterialAttributeExpression = MaterialAttributeTraced.Expression;
7033   Если (MaterialAttributeExpression)
7037     Возвращает MaterialAttributeExpression->CompilePreview(Compiler, MaterialAttributeInput.OutputIndex)
7042 Возвращает Compiler->Constant3(0, 0, 0)
```

<a id="sym-1334910"></a>

## UMaterialExpressionBlendMaterialAttributes::UMaterialExpressionBlendMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7049 · function

```
UMaterialExpressionBlendMaterialAttributes::UMaterialExpressionBlendMaterialAttributes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7049–7056

```
7050 Инициализирует — : Super(ObjectInitializer)
7052 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7053   Вызывает Outputs.Reset()
7054   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 0, 0, 0, 0, 0))
```

<a id="sym-1334911"></a>

## UMaterialExpressionBlendMaterialAttributes::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7059 · function

```
FExpressionInput * UMaterialExpressionBlendMaterialAttributes::GetInput(int32 InputIndex)
```

AST · строки 7059–7068

```
7061 Выбор ветви — switch (InputIndex)
7063   Ветка 0
7063     Возвращает &A
7064   Ветка 1
7064     Возвращает &B
7065   Ветка 2
7065     Возвращает &Alpha
7066   Ветка default
7066     Возвращает nullptr
```

<a id="sym-1334912"></a>

## AllowSkipAlphaComputationForMaterialBlend

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7070 · function

```
bool AllowSkipAlphaComputationForMaterialBlend()
```

AST · строки 7070–7073

```
7072 Возвращает GAllowSkipAlphaComputationForMaterialBlend
```

<a id="sym-1334913"></a>

## UMaterialExpressionBlendMaterialAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7075 · function

```
int32 UMaterialExpressionBlendMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7075–7126

```
7077 Объявляет — const FGuid AttributeID = Compiler->GetMaterialAttribute();
7080 Объявляет — EMaterialAttributeBlend::Type BlendType;
7081 Объявляет — EShaderFrequency AttributeFrequency = FMaterialAttributeDefinitionMap::GetShaderFrequency(AttributeID);
7083 Выбор ветви — switch (AttributeFrequency)
7085   Ветка SF_Vertex
7085     Записывает в BlendType значение VertexAttributeBlendType
7085     Выходит из ближайшего цикла или switch — break;
7086   Ветка SF_Pixel
7086     Записывает в BlendType значение PixelAttributeBlendType
7086     Выходит из ближайшего цикла или switch — break;
7087   Ветка default
7088     Возвращает Compiler->Errorf(TEXT("Attribute blending for shader frequency %i not implemented."), AttributeFrequency)
7091 Выбор ветви — switch (BlendType)
7093   Ветка EMaterialAttributeBlend::UseA
7095     Объявляет — int32 CodeChunk = A.CompileWithDefault(Compiler, AttributeID);
7096     Возвращает CodeChunk
7098   Ветка EMaterialAttributeBlend::UseB
7100     Объявляет — int32 CodeChunk = B.CompileWithDefault(Compiler, AttributeID);
7101     Возвращает CodeChunk
7103   Ветка default
7104     Вызывает check(BlendType == EMaterialAttributeBlend::Blend)
7108 Объявляет — int32 ResultA = A.CompileWithDefault(Compiler, AttributeID);
7109 Объявляет — int32 ResultB = B.CompileWithDefault(Compiler, AttributeID);
7110 Если (AllowSkipAlphaComputationForMaterialBlend() && (ResultA == ResultB))
7112   Возвращает ResultA
7115 Объявляет — int32 ResultAlpha = Alpha.Compile(Compiler);
7117 Объявляет — MaterialAttributeBlendFunction BlendFunction = FMaterialAttributeDefinitionMap::GetBlendFunction(AttributeID);
7118 Если (BlendFunction)
7120   Возвращает BlendFunction(Compiler, ResultA, ResultB, ResultAlpha)
7122 Иначе
7124   Возвращает Compiler->Lerp(ResultA, ResultB, ResultAlpha)
```

<a id="sym-1334914"></a>

## UMaterialExpressionBlendMaterialAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7128 · function

```
void UMaterialExpressionBlendMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7128–7131

```
7130 Вызывает OutCaptions.Add(TEXT("BlendMaterialAttributes"))
```

<a id="sym-1334915"></a>

## UMaterialExpressionBlendMaterialAttributes::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7133 · function

```
FName UMaterialExpressionBlendMaterialAttributes::GetInputName(int32 InputIndex) const
```

AST · строки 7133–7145

```
7135 Объявляет — FName Name;
7137 Выбор ветви — switch (InputIndex)
7139   Ветка 0
7139     Записывает в Name значение TEXT("A")
7139     Выходит из ближайшего цикла или switch — break;
7140   Ветка 1
7140     Записывает в Name значение TEXT("B")
7140     Выходит из ближайшего цикла или switch — break;
7141   Ветка 2
7141     Записывает в Name значение TEXT("Alpha")
7141     Выходит из ближайшего цикла или switch — break;
7142 Операция — ;
7144 Возвращает Name
```

<a id="sym-1334916"></a>

## UMaterialExpressionLegacyBlendMaterialAttributes::UMaterialExpressionLegacyBlendMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7149 · function

```
UMaterialExpressionLegacyBlendMaterialAttributes::UMaterialExpressionLegacyBlendMaterialAttributes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7149–7156

```
7150 Инициализирует — : Super(ObjectInitializer)
7152 Вызывает Outputs.Reset()
7153 Записывает в bShowInputs значение false
7154 Записывает в bShowOutputs значение false
7155 Записывает в bCollapsed значение true
```

<a id="sym-1334917"></a>

## UMaterialExpressionMaterialAttributeLayers::UMaterialExpressionMaterialAttributeLayers

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7161 · function

```
UMaterialExpressionMaterialAttributeLayers::UMaterialExpressionMaterialAttributeLayers(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7161–7170

```
7162 Инициализирует — : Super(ObjectInitializer)
7164 Ветка препроцессора — #if WITH_EDITOR
7165   Вызывает DefaultLayers.AddDefaultBackgroundLayer()
7167   Вызывает CachedInputs.Empty()
7168   Вызывает CachedInputs.Push(&Input)
```

<a id="sym-1334918"></a>

## UMaterialExpressionMaterialAttributeLayers::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7172 · function

```
void UMaterialExpressionMaterialAttributeLayers::PostLoad()
```

AST · строки 7172–7195

```
7174 Вызывает Super::PostLoad()
7176 Перебор — for (UMaterialFunctionInterface* Layer : DefaultLayers.Layers)
7178   Если (Layer)
7180     Вызывает Layer->ConditionalPostLoad()
7184 Перебор — for (UMaterialFunctionInterface* Blend : DefaultLayers.Blends)
7186   Если (Blend)
7188     Вызывает Blend->ConditionalPostLoad()
7192 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7193   Вызывает RebuildLayerGraph(false)
```

<a id="sym-1334919"></a>

## UMaterialExpressionMaterialAttributeLayers::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7198 · function

```
void UMaterialExpressionMaterialAttributeLayers::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 7198–7202

```
7200 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
7201 Вызывает RebuildLayerGraph(false)
```

<a id="sym-1334920"></a>

## UMaterialExpressionMaterialAttributeLayers::RebuildLayerGraph

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7206 · function

```
void UMaterialExpressionMaterialAttributeLayers::RebuildLayerGraph(bool bReportErrors)
```

AST · строки 7206–7334

```
7209 Объявляет — const TArray<UMaterialFunctionInterface*>& Layers = GetLayers();
7210 Объявляет — const TArray<UMaterialFunctionInterface*>& Blends = GetBlends();
7211 Объявляет — const TArray<bool>& LayerStates = GetLayerStates();
7215 Цикл с условием — while (LayerCallers.Num() < Layers.Num())
7217   Вызывает LayerCallers.Add(NewObject<UMaterialExpressionMaterialFunctionCall>(GetTransientPackage()))
7219 Цикл с условием — while (BlendCallers.Num() < Blends.Num())
7221   Вызывает BlendCallers.Add(NewObject<UMaterialExpressionMaterialFunctionCall>(GetTransientPackage()))
7225 Записывает в bIsLayerGraphBuilt значение false
7226 Записывает в NumActiveLayerCallers значение 0
7227 Записывает в NumActiveBlendCallers значение 0
7229 Если (ValidateLayerConfiguration(nullptr, bReportErrors))
7232   Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
7234     Если (Layers[LayerIndex] && LayerStates[LayerIndex])
7236       Объявляет — int32 CallerIndex = NumActiveLayerCallers;
7237       Записывает в LayerCallers[CallerIndex]->MaterialFunction значение Layers[LayerIndex]
7238       Записывает в LayerCallers[CallerIndex]->FunctionParameterInfo.Association значение EMaterialParameterAssociation::LayerParameter
7239       Записывает в LayerCallers[CallerIndex]->FunctionParameterInfo.Index значение LayerIndex
7240       Операция — ++NumActiveLayerCallers
7242       Вызывает Layers[LayerIndex]->GetInputsAndOutputs(LayerCallers[CallerIndex]->FunctionInputs, LayerCallers[CallerIndex]->FunctionOutputs)
7243       Перебор — for (FFunctionExpressionOutput& FunctionOutput : LayerCallers[CallerIndex]->FunctionOutputs)
7245         Вызывает LayerCallers[CallerIndex]->Outputs.Add(FunctionOutput.Output)
7249       Если (LayerCallers[CallerIndex]->FunctionInputs.Num() > 0)
7251         Если (Input.GetTracedInput().Expression)
7253           Записывает в LayerCallers[CallerIndex]->FunctionInputs[0].Input значение Input
7258       Вызывает LayerCallers[CallerIndex]->UpdateFromFunctionResource()
7262   Цикл — for (int32 BlendIndex = 0; BlendIndex < Blends.Num(); ++BlendIndex)
7264     Объявляет — const int32 LayerIndex = BlendIndex + 1;
7265     Если (Layers[LayerIndex] && LayerStates[LayerIndex])
7267       Объявляет — int32 CallerIndex = NumActiveBlendCallers;
7268       Операция — ++NumActiveBlendCallers
7270       Если (Blends[BlendIndex])
7272         Записывает в BlendCallers[CallerIndex]->MaterialFunction значение Blends[BlendIndex]
7273         Записывает в BlendCallers[CallerIndex]->FunctionParameterInfo.Association значение EMaterialParameterAssociation::BlendParameter
7274         Записывает в BlendCallers[CallerIndex]->FunctionParameterInfo.Index значение BlendIndex
7276         Вызывает Blends[BlendIndex]->GetInputsAndOutputs(BlendCallers[CallerIndex]->FunctionInputs, BlendCallers[CallerIndex]->FunctionOutputs)
7277         Перебор — for (FFunctionExpressionOutput& FunctionOutput : BlendCallers[CallerIndex]->FunctionOutputs)
7279           Вызывает BlendCallers[CallerIndex]->Outputs.Add(FunctionOutput.Output)
7283         Вызывает BlendCallers[CallerIndex]->UpdateFromFunctionResource()
7285       Иначе
7288         Записывает в BlendCallers[CallerIndex]->MaterialFunction значение nullptr
7294   Цикл — for (int32 CallerIndex = NumActiveLayerCallers; CallerIndex < LayerCallers.Num(); ++CallerIndex)
7296     Записывает в LayerCallers[CallerIndex]->MaterialFunction значение nullptr
7299   Цикл — for (int32 CallerIndex = NumActiveBlendCallers; CallerIndex < BlendCallers.Num(); ++CallerIndex)
7301     Записывает в BlendCallers[CallerIndex]->MaterialFunction значение nullptr
7305   Если (NumActiveLayerCallers >= 2 && NumActiveBlendCallers >= 1)
7307     Если (BlendCallers[0]->MaterialFunction)
7309       Вызывает BlendCallers[0]->FunctionInputs[0].Input.Connect(0, LayerCallers[0])
7310       Вызывает BlendCallers[0]->FunctionInputs[1].Input.Connect(0, LayerCallers[1])
7313     Цикл — for (int32 LayerIndex = 2; LayerIndex < NumActiveLayerCallers; ++LayerIndex)
7315       Если (BlendCallers[LayerIndex - 1]->MaterialFunction)
7318         Объявляет — UMaterialExpressionMaterialFunctionCall* BlendInput = BlendCallers[LayerIndex - 2];
7319         Записывает в BlendInput значение BlendInput->MaterialFunction ? BlendInput : ToRawPtr(LayerCallers[LayerIndex - 1])
7321         Вызывает BlendCallers[LayerIndex - 1]->FunctionInputs[0].Input.Connect(0, BlendInput)
7322         Вызывает BlendCallers[LayerIndex - 1]->FunctionInputs[1].Input.Connect(0, LayerCallers[LayerIndex])
7326   Записывает в bIsLayerGraphBuilt значение true
7330 Если (!bIsLayerGraphBuilt && bReportErrors)
7332   Вызывает UE_LOGF(LogMaterial, Warning, "Failed to build layer graph for %ls.", Material ? *(Material->GetName()) : TEXT("Unknown"))
```

<a id="sym-1334921"></a>

## UMaterialExpressionMaterialAttributeLayers::OverrideLayerGraph

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7336 · function

```
void UMaterialExpressionMaterialAttributeLayers::OverrideLayerGraph(const FMaterialLayersFunctions * OverrideLayers)
```

AST · строки 7336–7343

```
7338 Если (ParamLayers != OverrideLayers)
7340   Записывает в ParamLayers значение OverrideLayers
7341   Вызывает RebuildLayerGraph(false)
```

<a id="sym-1334922"></a>

## UMaterialExpressionMaterialAttributeLayers::LogError

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7346 · function

```
void UMaterialExpressionMaterialAttributeLayers::LogError(FMaterialCompiler * Compiler,const TCHAR * Format,...)
```

AST · строки 7346–7363

```
7348 Объявляет — TStringBuilder<256> Builder;
7349 Вызывает Builder.Append(TEXT("LayerValidation:"))
7350 Объявляет — va_list Args;
7351 Вызывает va_start(Args, Format)
7352 Объявляет — const TCHAR* ErrorMsg = Builder.AppendV(Format, Args).GetData();
7353 Вызывает va_end(Args)
7355 Если (Compiler)
7357   Вызывает Compiler->Errorf(ErrorMsg)
7359 Иначе
7361   Вызывает UE_LOGF(LogMaterial, Warning, "%ls", ErrorMsg)
```

<a id="sym-1334923"></a>

## UMaterialExpressionMaterialAttributeLayers::ValidateLayerConfiguration

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7365 · function

```
bool UMaterialExpressionMaterialAttributeLayers::ValidateLayerConfiguration(FMaterialCompiler * Compiler,bool bReportErrors)
```

AST · строки 7365–7480

```
7367 Операция — #define COMPILER_OR_LOG_ERROR(Format, ...) \ if (bReportErrors) \ { \ LogError(Compiler, Format, ##__VA_ARGS__); \ }
7373 Объявляет — const TArray<UMaterialFunctionInterface*>& Layers = GetLayers();
7374 Объявляет — const TArray<UMaterialFunctionInterface*>& Blends = GetBlends();
7375 Объявляет — const TArray<bool>& LayerStates = GetLayerStates();
7377 Объявляет — bool bIsValid = true;
7378 Объявляет — const int32 NumLayers = Layers.Num();
7379 Объявляет — const int32 NumBlends = Blends.Num();
7381 Объявляет — int32 NumActiveLayers = 0;
7382 Объявляет — int32 NumActiveBlends = 0;
7384 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
7386   Объявляет — UMaterialFunctionInterface* Layer = Layers[LayerIndex];
7388   Если (Layer)
7390     Если (Layer->GetMaterialFunctionUsage() != EMaterialFunctionUsage::MaterialLayer)
7392       Вызывает COMPILER_OR_LOG_ERROR(TEXT("Layer %i, %s, not set for layer usage."), LayerIndex, *Layer->GetName())
7393       Записывает в bIsValid значение false
7395     Иначе
7395       Если (UMaterialFunctionInstance* InstanceLayer = Cast<UMaterialFunctionInstance>(Layer))
7397         Если (!InstanceLayer->Parent)
7399           Вызывает COMPILER_OR_LOG_ERROR(TEXT("Layer %i, %s, layer instance has no parent set."), LayerIndex, *Layer->GetName())
7400           Записывает в bIsValid значение false
7403       Иначе
7405         Объявляет — TArray<UMaterialExpressionFunctionInput*> InputExpressions;
7406         Вызывает Layer->GetAllExpressionsOfType<UMaterialExpressionFunctionInput>(InputExpressions, false)
7407         Если (InputExpressions.Num() > AcceptableNumLayerMAInputs)
7409           Вызывает COMPILER_OR_LOG_ERROR(TEXT("Layer %i, %s, must have one MaterialAttributes input only."), LayerIndex, *Layer->GetName())
7410           Записывает в bIsValid значение false
7414     Если (LayerStates[LayerIndex])
7416       Операция — ++NumActiveLayers
7421 Цикл — for (int32 BlendIndex = 0; BlendIndex < NumBlends; ++BlendIndex)
7423   Объявляет — UMaterialFunctionInterface* Blend = Blends[BlendIndex];
7425   Если (Blend)
7427     Если (Blend->GetMaterialFunctionUsage() != EMaterialFunctionUsage::MaterialLayerBlend)
7429       Вызывает COMPILER_OR_LOG_ERROR(TEXT("Blend %i, %s, not set for layer blend usage."), BlendIndex, *Blend->GetName())
7430       Записывает в bIsValid значение false
7432     Иначе
7432       Если (UMaterialFunctionInstance* InstanceBlend = Cast<UMaterialFunctionInstance>(Blend))
7434         Если (!InstanceBlend->Parent)
7436           Вызывает COMPILER_OR_LOG_ERROR(TEXT("Blend %i, %s, layer instance has no parent set."), BlendIndex, *Blend->GetName())
7437           Записывает в bIsValid значение false
7440       Иначе
7442         Объявляет — TArray<UMaterialExpressionFunctionInput*> InputExpressions;
7443         Вызывает Blend->GetAllExpressionsOfType<UMaterialExpressionFunctionInput>(InputExpressions, false)
7445         Если (InputExpressions.Num() != AcceptableNumBlendMAInputs)
7447           Вызывает COMPILER_OR_LOG_ERROR(TEXT("Blend %i, %s, must have two MaterialAttributes inputs."), BlendIndex, *Blend->GetName())
7448           Записывает в bIsValid значение false
7454   Если (Layers[BlendIndex+1] && LayerStates[BlendIndex+1])
7456     Операция — ++NumActiveBlends
7460 Объявляет — bool bValidGraphLayout = (NumActiveLayers == 0 && NumActiveBlends == 0) // Pass-through || (NumActiveLayers == 1 && NumActiveBlends == 0) // Single layer || (NumActiveLayers >= 2 && NumActiveBlends == NumActiveLayers - 1);
7465 Если (!bValidGraphLayout)
7467   Вызывает COMPILER_OR_LOG_ERROR(TEXT("Invalid number of layers (%i) or blends (%i) assigned."), NumActiveLayers, NumActiveBlends)
7468   Записывает в bIsValid значение false
7471 Если (Compiler && Compiler->GetCurrentFunctionStackDepth() > 1)
7473   Вызывает COMPILER_OR_LOG_ERROR(TEXT("Layer expressions cannot be used within a material function."))
7474   Записывает в bIsValid значение false
7477 Возвращает bIsValid
7479 Операция — #undef COMPILER_OR_LOG_ERROR
```

<a id="sym-1334924"></a>

## UMaterialExpressionMaterialAttributeLayers::IterateDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7484 · function

```
bool UMaterialExpressionMaterialAttributeLayers::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

AST · строки 7484–7519

```
7486 Объявляет — const TArray<UMaterialFunctionInterface*>& Layers = GetLayers();
7487 Объявляет — const TArray<UMaterialFunctionInterface*>& Blends = GetBlends();
7489 Перебор — for (auto* Layer : Layers)
7491   Если (Layer)
7493     Если (!Layer->IterateDependentFunctions(Predicate))
7495       Возвращает false
7497     Если (!Predicate(Layer))
7499       Возвращает false
7504 Перебор — for (auto* Blend : Blends)
7506   Если (Blend)
7508     Если (!Blend->IterateDependentFunctions(Predicate))
7510       Возвращает false
7512     Если (!Predicate(Blend))
7514       Возвращает false
7518 Возвращает true
```

<a id="sym-1334925"></a>

## UMaterialExpressionMaterialAttributeLayers::GetDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7521 · function

```
void UMaterialExpressionMaterialAttributeLayers::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

AST · строки 7521–7528

```
7523 Вызывает IterateDependentFunctions([&DependentFunctions](UMaterialFunctionInterface* MaterialFunction) -> bool { DependentFunctions.AddUnique(MaterialFunction); return true; })
```

<a id="sym-1334926"></a>

## UMaterialExpressionMaterialAttributeLayers::GetDependentFunctions::__anonfc0f4f1b0402

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7524 · function

```
bool UMaterialExpressionMaterialAttributeLayers::GetDependentFunctions::__anonfc0f4f1b0402(UMaterialFunctionInterface* MaterialFunction)
```

Лямбда AST · строки 7524–7527

```
7523 Захват лямбды — [&DependentFunctions]
7525 Вызывает DependentFunctions.AddUnique(MaterialFunction)
7526 Возвращает true
```

<a id="sym-1334927"></a>

## UMaterialExpressionMaterialAttributeLayers::GetParameterAssociatedFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7531 · function

```
UMaterialFunctionInterface * UMaterialExpressionMaterialAttributeLayers::GetParameterAssociatedFunction(const FHashedMaterialParameterInfo & ParameterInfo) const
```

AST · строки 7531–7556

```
7533 Вызывает check(ParameterInfo.Association != EMaterialParameterAssociation::GlobalParameter)
7536 Объявляет — UMaterialFunctionInterface* LayersFunction = nullptr;
7538 Если (ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
7540   Объявляет — const TArray<UMaterialFunctionInterface*>& Layers = GetLayers();
7541   Если (Layers.IsValidIndex(ParameterInfo.Index))
7543     Записывает в LayersFunction значение Layers[ParameterInfo.Index]
7546 Иначе
7546   Если (ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
7548     Объявляет — const TArray<UMaterialFunctionInterface*>& Blends = GetBlends();
7549     Если (Blends.IsValidIndex(ParameterInfo.Index))
7551       Записывает в LayersFunction значение Blends[ParameterInfo.Index]
7555 Возвращает LayersFunction
```

<a id="sym-1334928"></a>

## UMaterialExpressionMaterialAttributeLayers::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7559 · function

```
int32 UMaterialExpressionMaterialAttributeLayers::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7559–7606

```
7561 Объявляет — int32 Result = INDEX_NONE;
7563 Объявляет — const FMaterialLayersFunctions* OverrideLayers = Compiler->GetMaterialLayers();
7564 Вызывает OverrideLayerGraph(OverrideLayers)
7566 Если (ValidateLayerConfiguration(Compiler, true) && bIsLayerGraphBuilt)
7568   Если (NumActiveBlendCallers > 0 && BlendCallers[NumActiveBlendCallers-1]->MaterialFunction)
7571     Записывает в Result значение BlendCallers[NumActiveBlendCallers-1]->Compile(Compiler, 0)
7573   Иначе
7573     Если (NumActiveLayerCallers > 0 && LayerCallers[NumActiveLayerCallers-1]->MaterialFunction)
7576       Записывает в Result значение LayerCallers[NumActiveLayerCallers-1]->Compile(Compiler, 0)
7578     Иначе
7578       Если (NumActiveLayerCallers == 0)
7581         Объявляет — const FGuid AttributeID = Compiler->GetMaterialAttribute();
7582         Если (Input.GetTracedInput().Expression)
7584           Записывает в Result значение Input.CompileWithDefault(Compiler, AttributeID)
7586         Иначе
7588           Записывает в Result значение FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, AttributeID)
7591       Иначе
7594         Записывает в Result значение Compiler->Errorf(TEXT("Unknown error occured on validated layers."))
7597 Иначе
7600   Записывает в Result значение Compiler->Errorf(TEXT("Failed to validate layer configuration."))
7603 Вызывает OverrideLayerGraph(nullptr)
7605 Возвращает Result
```

<a id="sym-1334929"></a>

## UMaterialExpressionMaterialAttributeLayers::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7608 · function

```
void UMaterialExpressionMaterialAttributeLayers::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7608–7611

```
7610 Вызывает OutCaptions.Add(TEXT("Material Attribute Layers"))
```

<a id="sym-1334930"></a>

## UMaterialExpressionMaterialAttributeLayers::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7613 · function

```
void UMaterialExpressionMaterialAttributeLayers::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 7613–7616

```
7615 Вызывает ConvertToMultilineToolTip(TEXT("Evaluates the active material layer stack and outputs the merged attributes."), 40, OutToolTip)
```

<a id="sym-1334931"></a>

## UMaterialExpressionMaterialAttributeLayers::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7618 · function

```
FName UMaterialExpressionMaterialAttributeLayers::GetInputName(int32 InputIndex) const
```

AST · строки 7618–7621

```
7620 Возвращает NAME_None
```

<a id="sym-1334932"></a>

## UMaterialExpressionMaterialAttributeLayers::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7623 · function

```
EMaterialValueType UMaterialExpressionMaterialAttributeLayers::GetInputValueType(int32 InputIndex)
```

AST · строки 7623–7626

```
7625 Возвращает MCT_MaterialAttributes
```

<a id="sym-1334933"></a>

## UMaterialExpressionFloatToUInt::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7630 · function

```
int32 UMaterialExpressionFloatToUInt::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7630–7656

```
7632 Если (!Input.GetTracedInput().Expression)
7634   Возвращает Compiler->Errorf(TEXT("Missing FloatToUInt input"))
7637 Объявляет — int32 Value = Input.Compile(Compiler);
7638 Выбор ветви — switch (Mode)
7640   Ветка EFloatToIntMode::Truncate
7640     Записывает в Value значение Compiler->Truncate(Value)
7640     Выходит из ближайшего цикла или switch — break;
7641   Ветка EFloatToIntMode::Floor
7641     Записывает в Value значение Compiler->Floor(Value)
7641     Выходит из ближайшего цикла или switch — break;
7642   Ветка EFloatToIntMode::Round
7642     Записывает в Value значение Compiler->Round(Value)
7642     Выходит из ближайшего цикла или switch — break;
7643   Ветка EFloatToIntMode::Ceil
7643     Записывает в Value значение Compiler->Ceil(Value)
7643     Выходит из ближайшего цикла или switch — break;
7644   Ветка default
7644     Вызывает check(false)
7647 Объявляет — EMaterialValueType Type = Compiler->GetParameterType(Value);
7648 Объявляет — int NumComponents = GetNumComponents(Type);
7649 Если (NumComponents <= 0 || NumComponents > 4)
7651   Возвращает Compiler->Errorf(TEXT("Input FloatToUInt is not a scalar or vector"))
7654 Объявляет — static const EMaterialValueType UIntTypes[] = { MCT_UInt1, MCT_UInt2, MCT_UInt3, MCT_UInt4 };
7655 Возвращает Compiler->ForceCast(Value, UIntTypes[NumComponents - 1])
```

<a id="sym-1334934"></a>

## UMaterialExpressionFloatToUInt::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7658 · function

```
void UMaterialExpressionFloatToUInt::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7658–7661

```
7660 Вызывает OutCaptions.Add(TEXT("FloatToUInt"))
```

<a id="sym-1334935"></a>

## UMaterialExpressionFloatToUInt::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7663 · function

```
EMaterialValueType UMaterialExpressionFloatToUInt::GetInputValueType(int32 InputIndex)
```

AST · строки 7663–7666

```
7665 Возвращает MCT_Float
```

<a id="sym-1334936"></a>

## UMaterialExpressionFloatToUInt::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7668 · function

```
EMaterialValueType UMaterialExpressionFloatToUInt::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7668–7671

```
7670 Возвращает MCT_UInt
```

<a id="sym-1334937"></a>

## UMaterialExpressionUIntToFloat::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7679 · function

```
int32 UMaterialExpressionUIntToFloat::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7679–7700

```
7681 Если (!Input.GetTracedInput().Expression)
7683   Возвращает Compiler->Errorf(TEXT("Missing UIntToFloat input"))
7686 Объявляет — int32 Value = Input.Compile(Compiler);
7687 Если (Value == INDEX_NONE)
7689   Возвращает INDEX_NONE
7691 Объявляет — EMaterialValueType Type = Compiler->GetParameterType(Value);
7692 Объявляет — int NumComponents = GetNumComponents(Type);
7693 Если (NumComponents <= 0 || NumComponents > 4)
7695   Возвращает Compiler->Errorf(TEXT("Input FloatToUInt is not a scalar or vector"))
7698 Объявляет — static const EMaterialValueType FloatTypes[] = { MCT_Float1, MCT_Float2, MCT_Float3, MCT_Float4 };
7699 Возвращает Compiler->ForceCast(Value, FloatTypes[NumComponents - 1])
```

<a id="sym-1334938"></a>

## UMaterialExpressionUIntToFloat::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7702 · function

```
void UMaterialExpressionUIntToFloat::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7702–7705

```
7704 Вызывает OutCaptions.Add(TEXT("UIntToFloat"))
```

<a id="sym-1334939"></a>

## UMaterialExpressionUIntToFloat::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7707 · function

```
EMaterialValueType UMaterialExpressionUIntToFloat::GetInputValueType(int32 InputIndex)
```

AST · строки 7707–7710

```
7709 Возвращает MCT_UInt
```

<a id="sym-1334940"></a>

## UMaterialExpressionUIntToFloat::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7712 · function

```
EMaterialValueType UMaterialExpressionUIntToFloat::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7712–7715

```
7714 Возвращает MCT_Float
```

<a id="sym-1334941"></a>

## UMaterialExpressionFloor::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7722 · function

```
int32 UMaterialExpressionFloor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7722–7730

```
7724 Если (!Input.GetTracedInput().Expression)
7726   Возвращает Compiler->Errorf(TEXT("Missing Floor input"))
7729 Возвращает Compiler->Floor(Input.Compile(Compiler))
```

<a id="sym-1334942"></a>

## UMaterialExpressionFloor::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7732 · function

```
EMaterialValueType UMaterialExpressionFloor::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7732–7735

```
7734 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_UInt)
```

<a id="sym-1334943"></a>

## UMaterialExpressionFloor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7737 · function

```
void UMaterialExpressionFloor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7737–7740

```
7739 Вызывает OutCaptions.Add(TEXT("Floor"))
```

<a id="sym-1334944"></a>

## UMaterialExpressionCeil::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7744 · function

```
int32 UMaterialExpressionCeil::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7744–7751

```
7746 Если (!Input.GetTracedInput().Expression)
7748   Возвращает Compiler->Errorf(TEXT("Missing Ceil input"))
7750 Возвращает Compiler->Ceil(Input.Compile(Compiler))
```

<a id="sym-1334945"></a>

## UMaterialExpressionCeil::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7753 · function

```
EMaterialValueType UMaterialExpressionCeil::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7753–7756

```
7755 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_UInt)
```

<a id="sym-1334946"></a>

## UMaterialExpressionCeil::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7758 · function

```
void UMaterialExpressionCeil::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7758–7761

```
7760 Вызывает OutCaptions.Add(TEXT("Ceil"))
```

<a id="sym-1334947"></a>

## UMaterialExpressionRound::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7768 · function

```
int32 UMaterialExpressionRound::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7768–7775

```
7770 Если (!Input.GetTracedInput().Expression)
7772   Возвращает Compiler->Errorf(TEXT("Missing Round input"))
7774 Возвращает Compiler->Round(Input.Compile(Compiler))
```

<a id="sym-1334948"></a>

## UMaterialExpressionRound::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7777 · function

```
EMaterialValueType UMaterialExpressionRound::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7777–7780

```
7779 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_UInt)
```

<a id="sym-1334949"></a>

## UMaterialExpressionRound::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7782 · function

```
void UMaterialExpressionRound::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7782–7785

```
7784 Вызывает OutCaptions.Add(TEXT("Round"))
```

<a id="sym-1334950"></a>

## UMaterialExpressionRound::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7787 · function

```
void UMaterialExpressionRound::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 7787–7790

```
7789 Вызывает ConvertToMultilineToolTip(TEXT("Rounds the value up to the next whole number if the fractional part is greater than or equal to half, else rounds down."), 40, OutToolTip)
```

<a id="sym-1334951"></a>

## UMaterialExpressionTruncate::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7797 · function

```
int32 UMaterialExpressionTruncate::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7797–7804

```
7799 Если (!Input.GetTracedInput().Expression)
7801   Возвращает Compiler->Errorf(TEXT("Missing Truncate input"))
7803 Возвращает Compiler->Truncate(Input.Compile(Compiler))
```

<a id="sym-1334952"></a>

## UMaterialExpressionTruncate::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7806 · function

```
EMaterialValueType UMaterialExpressionTruncate::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7806–7809

```
7808 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_UInt)
```

<a id="sym-1334953"></a>

## UMaterialExpressionTruncate::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7811 · function

```
void UMaterialExpressionTruncate::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7811–7814

```
7813 Вызывает OutCaptions.Add(TEXT("Truncate"))
```

<a id="sym-1334954"></a>

## UMaterialExpressionTruncate::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7816 · function

```
void UMaterialExpressionTruncate::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 7816–7819

```
7818 Вызывает ConvertToMultilineToolTip(TEXT("Truncates a value by discarding the fractional part."), 40, OutToolTip)
```

<a id="sym-1334955"></a>

## UMaterialExpressionSign::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7826 · function

```
int32 UMaterialExpressionSign::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7826–7833

```
7828 Если (!Input.GetTracedInput().Expression)
7830   Возвращает Compiler->Errorf(TEXT("Missing Sign input"))
7832 Возвращает Compiler->Sign(Input.Compile(Compiler))
```

<a id="sym-1334956"></a>

## UMaterialExpressionSign::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7835 · function

```
void UMaterialExpressionSign::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7835–7838

```
7837 Вызывает OutCaptions.Add(TEXT("Sign"))
```

<a id="sym-1334957"></a>

## UMaterialExpressionSign::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7840 · function

```
void UMaterialExpressionSign::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 7840–7843

```
7842 Вызывает ConvertToMultilineToolTip(TEXT("Returns -1 if the input is less than 0, 1 if greater, or 0 if equal."), 40, OutToolTip)
```

<a id="sym-1334958"></a>

## UMaterialExpressionFmod::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7850 · function

```
int32 UMaterialExpressionFmod::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7850–7861

```
7852 Если (!A.GetTracedInput().Expression)
7854   Возвращает Compiler->Errorf(TEXT("Missing Fmod input A"))
7856 Если (!B.GetTracedInput().Expression)
7858   Возвращает Compiler->Errorf(TEXT("Missing Fmod input B"))
7860 Возвращает Compiler->Fmod(A.Compile(Compiler), B.Compile(Compiler))
```

<a id="sym-1334959"></a>

## UMaterialExpressionFmod::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7863 · function

```
void UMaterialExpressionFmod::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7863–7866

```
7865 Вызывает OutCaptions.Add(TEXT("Fmod"))
```

<a id="sym-1334960"></a>

## UMaterialExpressionModulo::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7873 · function

```
int32 UMaterialExpressionModulo::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7873–7884

```
7875 Если (!A.GetTracedInput().Expression)
7877   Возвращает Compiler->Errorf(TEXT("Missing Modulo input A"))
7879 Если (!B.GetTracedInput().Expression)
7881   Возвращает Compiler->Errorf(TEXT("Missing Modulo input B"))
7883 Возвращает Compiler->Modulo(A.Compile(Compiler), B.Compile(Compiler))
```

<a id="sym-1334961"></a>

## UMaterialExpressionModulo::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7886 · function

```
EMaterialValueType UMaterialExpressionModulo::GetInputValueType(int32 InputIndex)
```

AST · строки 7886–7889

```
7888 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_LWCType | MCT_UInt)
```

<a id="sym-1334962"></a>

## UMaterialExpressionModulo::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7891 · function

```
EMaterialValueType UMaterialExpressionModulo::GetOutputValueType(int32 OutputIndex)
```

AST · строки 7891–7894

```
7893 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_LWCType | MCT_UInt)
```

<a id="sym-1334963"></a>

## UMaterialExpressionModulo::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7896 · function

```
void UMaterialExpressionModulo::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7896–7899

```
7898 Вызывает OutCaptions.Add(TEXT("Modulo"))
```

<a id="sym-1334964"></a>

## UMaterialExpressionModulo::GetKeywords

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7901 · function

```
FText UMaterialExpressionModulo::GetKeywords() const
```

AST · строки 7901–7904

```
7903 Возвращает FText::FromString(TEXT("%"))
```

<a id="sym-1334965"></a>

## UMaterialExpressionFrac::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7908 · function

```
int32 UMaterialExpressionFrac::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7908–7916

```
7910 Если (!Input.GetTracedInput().Expression)
7912   Возвращает Compiler->Errorf(TEXT("Missing Frac input"))
7915 Возвращает Compiler->Frac(Input.Compile(Compiler))
```

<a id="sym-1334966"></a>

## UMaterialExpressionFrac::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7918 · function

```
void UMaterialExpressionFrac::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 7918–7921

```
7920 Вызывает OutCaptions.Add(TEXT("Frac"))
```

<a id="sym-1334967"></a>

## UMaterialExpressionDesaturation::UMaterialExpressionDesaturation

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7924 · function

```
UMaterialExpressionDesaturation::UMaterialExpressionDesaturation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7924–7936

```
7925 Инициализирует — : Super(ObjectInitializer)
7927 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LegacyLuminanceFactors"));
7928 Если (CVar && CVar->GetInt() != 0)
7930   Записывает в LuminanceFactors значение FLinearColor(0.3f, 0.59f, 0.11f, 0.0f)
7932 Иначе
7934   Записывает в LuminanceFactors значение UE::Color::FColorSpace::GetWorking().GetLuminanceFactors()
```

<a id="sym-1334968"></a>

## UMaterialExpressionDesaturation::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7939 · function

```
int32 UMaterialExpressionDesaturation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 7939–7951

```
7941 Если (!Input.GetTracedInput().Expression)
7942   Возвращает Compiler->Errorf(TEXT("Missing Desaturation input"))
7944 Объявляет — int32 Color = Compiler->ForceCast(Input.Compile(Compiler), MCT_Float3, MFCF_ExactMatch|MFCF_ReplicateValue), Grey = Compiler->Dot(Color,Compiler->Constant3(LuminanceFactors.R,LuminanceFactors.G,LuminanceFactors.B));
7947 Если (Fraction.GetTracedInput().Expression)
7948   Возвращает Compiler->Lerp(Color,Grey,Fraction.Compile(Compiler))
7949 Иначе
7950   Возвращает Grey
```

<a id="sym-1334969"></a>

## UMaterialExpressionParameter::UMaterialExpressionParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7959 · function

```
UMaterialExpressionParameter::UMaterialExpressionParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7959–7979

```
7960 Инициализирует — : Super(ObjectInitializer)
7963 Операция — struct FConstructorStatics { FName ParameterName; FConstructorStatics() : ParameterName(UMaterialExpressionParameter::ParameterDefaultName) { } }
7971 Объявляет — static FConstructorStatics ConstructorStatics;
7973 Записывает в bIsParameterExpression значение true
7974 Записывает в ParameterName значение ConstructorStatics.ParameterName
7976 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7977   Записывает в bCollapsed значение false
```

<a id="sym-1334970"></a>

## UMaterialExpressionParameter::UMaterialExpressionParameter::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7966 · function

```
UMaterialExpressionParameter::UMaterialExpressionParameter::FConstructorStatics::FConstructorStatics()
```

AST · строки 7966–7969

```
7967 Инициализирует — : ParameterName(UMaterialExpressionParameter::ParameterDefaultName)
7968 Пустое тело функции.
```

<a id="sym-1334971"></a>

## UMaterialExpressionParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7983 · function

```
bool UMaterialExpressionParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 7983–7991

```
7985 Если ( ParameterName.ToString().Contains(SearchQuery) )
7987   Возвращает true
7990 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1334972"></a>

## UMaterialExpressionParameter::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 7995 · function

```
FString UMaterialExpressionParameter::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7995–7998

```
7997 Возвращает ParameterName.ToString()
```

<a id="sym-1334973"></a>

## UMaterialExpressionParameter::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8000 · function

```
void UMaterialExpressionParameter::SetEditableName(const FString & NewName)
```

AST · строки 8000–8003

```
8002 Записывает в ParameterName значение *NewName
```

<a id="sym-1334974"></a>

## UMaterialExpressionParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8005 · function

```
void UMaterialExpressionParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Передаёт управление ValidateParameterNameInternal с аргументами this, Material, bAllowDuplicateName. Сам вызов записан как отдельная инструкция.

AST · строки 8005–8008

```
8007 Вызывает ValidateParameterNameInternal(this, Material, bAllowDuplicateName)
```

<a id="sym-1334975"></a>

## UMaterialExpressionVectorParameter::UMaterialExpressionVectorParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8014 · function

```
UMaterialExpressionVectorParameter::UMaterialExpressionVectorParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8014–8029

```
8015 Инициализирует — : Super(ObjectInitializer)
8017 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8018   Вызывает Outputs.Reset()
8019   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
8020   Вызывает Outputs.Add(FExpressionOutput(TEXT("R"), 1, 1, 0, 0, 0))
8021   Вызывает Outputs.Add(FExpressionOutput(TEXT("G"), 1, 0, 1, 0, 0))
8022   Вызывает Outputs.Add(FExpressionOutput(TEXT("B"), 1, 0, 0, 1, 0))
8023   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
8024   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
8025   Вызывает ApplyChannelNames()
8027   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1334976"></a>

## UMaterialExpressionVectorParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8032 · function

```
int32 UMaterialExpressionVectorParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8032–8047

```
8034 Если (bUseCustomPrimitiveData)
8036   Если (Material && Material->MaterialDomain == MD_UI)
8038     Возвращает CompilerError(Compiler, CPD_UI_ErrorMessage)
8041   Возвращает Compiler->CustomPrimitiveData(PrimitiveDataIndex, MCT_Float4)
8043 Иначе
8045   Возвращает Compiler->VectorParameter(ParameterName,DefaultValue)
```

<a id="sym-1334977"></a>

## UMaterialExpressionVectorParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8049 · function

```
void UMaterialExpressionVectorParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8049–8083

```
8051 Если (bUseCustomPrimitiveData)
8053   Объявляет — FString IndexString = FString::Printf(TEXT("Index %d"), PrimitiveDataIndex);
8056   Цикл — for (int i = 1; i < 4; i++)
8059     Если (PrimitiveDataIndex+i < FCustomPrimitiveData::NumCustomPrimitiveDataFloats)
8061       Вызывает IndexString.Append(FString::Printf(TEXT(", %d"), PrimitiveDataIndex+i))
8063     Иначе
8065       Вызывает IndexString.Append(FString::Printf(TEXT(", N/A")))
8069   Вызывает OutCaptions.Add(IndexString)
8070   Вызывает OutCaptions.Add(FString::Printf(TEXT("Custom Primitive Data")))
8072 Иначе
8074   Вызывает OutCaptions.Add(FString::Printf( TEXT("Param (%.3g,%.3g,%.3g,%.3g)"), DefaultValue.R, DefaultValue.G, DefaultValue.B, DefaultValue.A ))
8082 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334978"></a>

## UMaterialExpressionVectorParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8085 · function

```
bool UMaterialExpressionVectorParameter::SetParameterValue(FName InParameterName,FLinearColor InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 8085–8100

```
8087 Если (InParameterName == ParameterName)
8089   Если (DefaultValue != InValue)
8091     Записывает в DefaultValue значение InValue
8092     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
8094       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8097   Возвращает true
8099 Возвращает false
```

<a id="sym-1334979"></a>

## UMaterialExpressionVectorParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8102 · function

```
void UMaterialExpressionVectorParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8102–8129

```
8104 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
8106 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8109   Вызывает FEditorSupportDelegates::NumericParameterDefaultChanged.Broadcast(this, EMaterialParameterType::Vector, ParameterName, DefaultValue)
8111 Иначе
8111   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, PrimitiveDataIndex))
8114     Объявляет — const int32 PrimDataIndex = PrimitiveDataIndex;
8115     Записывает в PrimitiveDataIndex значение (uint8)FMath::Clamp(PrimDataIndex, 0, FCustomPrimitiveData::NumCustomPrimitiveDataFloats-1)
8117   Иначе
8117     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, ChannelNames) && !IsUsedAsChannelMask())
8120       Вызывает ApplyChannelNames()
8122       Если (GraphNode)
8124         Вызывает GraphNode->ReconstructNode()
8128 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334980"></a>

## UMaterialExpressionVectorParameter::ApplyChannelNames

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8131 · function

```
void UMaterialExpressionVectorParameter::ApplyChannelNames()
```

AST · строки 8131–8137

```
8133 Записывает в Outputs[1].OutputName значение !ChannelNames.R.IsEmpty() ? FName(*ChannelNames.R.ToString()) : TEXT("R")
8134 Записывает в Outputs[2].OutputName значение !ChannelNames.G.IsEmpty() ? FName(*ChannelNames.G.ToString()) : TEXT("G")
8135 Записывает в Outputs[3].OutputName значение !ChannelNames.B.IsEmpty() ? FName(*ChannelNames.B.ToString()) : TEXT("B")
8136 Записывает в Outputs[4].OutputName значение !ChannelNames.A.IsEmpty() ? FName(*ChannelNames.A.ToString()) : TEXT("A")
```

<a id="sym-1334981"></a>

## UMaterialExpressionVectorParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8140 · function

```
void UMaterialExpressionVectorParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

AST · строки 8140–8168

```
8142 Объявляет — bool bOverrideDuplicateBehavior = false;
8143 Объявляет — TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions;
8144 Если (Material)
8146   Записывает в Expressions значение Material->GetExpressions()
8148 Иначе
8148   Если (Function)
8150     Записывает в Expressions значение Function->GetExpressions()
8153 Перебор — for (UMaterialExpression* Expression : Expressions)
8155   Если (Expression != nullptr && Expression->HasAParameterName())
8157     Объявляет — UMaterialExpressionVectorParameter* VectorExpression = Cast<UMaterialExpressionVectorParameter>(Expression);
8158     Если (VectorExpression && GetParameterName() == VectorExpression->GetParameterName() && IsUsedAsChannelMask() != VectorExpression->IsUsedAsChannelMask())
8162       Записывает в bOverrideDuplicateBehavior значение true
8163       Выходит из ближайшего цикла или switch — break;
8167 Вызывает Super::ValidateParameterName(bOverrideDuplicateBehavior ? false : bAllowDuplicateName)
```

<a id="sym-1334982"></a>

## UMaterialExpressionVectorParameter::HasClassAndNameCollision

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8170 · function

```
bool UMaterialExpressionVectorParameter::HasClassAndNameCollision(UMaterialExpression * OtherExpression) const
```

AST · строки 8170–8180

```
8172 Объявляет — UMaterialExpressionVectorParameter* VectorExpression = Cast<UMaterialExpressionVectorParameter>(OtherExpression);
8173 Если (VectorExpression && GetParameterName() == VectorExpression->GetParameterName() && IsUsedAsChannelMask() != VectorExpression->IsUsedAsChannelMask())
8177   Возвращает true
8179 Возвращает Super::HasClassAndNameCollision(OtherExpression)
```

<a id="sym-1334983"></a>

## UMaterialExpressionDoubleVectorParameter::UMaterialExpressionDoubleVectorParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8186 · function

```
UMaterialExpressionDoubleVectorParameter::UMaterialExpressionDoubleVectorParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8186–8197

```
8187 Инициализирует — : Super(ObjectInitializer)
8189 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8190   Вызывает Outputs.Reset()
8191   Вызывает Outputs.Add(FExpressionOutput(TEXT("XYZ"), 1, 1, 1, 1, 0))
8192   Вызывает Outputs.Add(FExpressionOutput(TEXT("X"), 1, 1, 0, 0, 0))
8193   Вызывает Outputs.Add(FExpressionOutput(TEXT("Y"), 1, 0, 1, 0, 0))
8194   Вызывает Outputs.Add(FExpressionOutput(TEXT("Z"), 1, 0, 0, 1, 0))
8195   Вызывает Outputs.Add(FExpressionOutput(TEXT("W"), 1, 0, 0, 0, 1))
```

<a id="sym-1334984"></a>

## UMaterialExpressionDoubleVectorParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8200 · function

```
int32 UMaterialExpressionDoubleVectorParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->NumericParameter с аргументами EMaterialParameterType::DoubleVector, ParameterName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8200–8203

```
8202 Возвращает Compiler->NumericParameter(EMaterialParameterType::DoubleVector, ParameterName, DefaultValue)
```

<a id="sym-1334985"></a>

## UMaterialExpressionDoubleVectorParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8205 · function

```
void UMaterialExpressionDoubleVectorParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8205–8214

```
8207 Вызывает OutCaptions.Add(FString::Printf( TEXT("Param (%.3g,%.3g,%.3g,%.3g)"), DefaultValue.X, DefaultValue.Y, DefaultValue.Z, DefaultValue.W))
8213 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334986"></a>

## UMaterialExpressionDoubleVectorParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8218 · function

```
bool UMaterialExpressionDoubleVectorParameter::SetParameterValue(FName InParameterName,FVector4d InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 8218–8233

```
8220 Если (InParameterName == ParameterName)
8222   Если (DefaultValue != InValue)
8224     Записывает в DefaultValue значение InValue
8225     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
8227       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8230   Возвращает true
8232 Возвращает false
```

<a id="sym-1334987"></a>

## UMaterialExpressionDoubleVectorParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8235 · function

```
void UMaterialExpressionDoubleVectorParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8235–8243

```
8237 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8240   Вызывает FEditorSupportDelegates::NumericParameterDefaultChanged.Broadcast(this, EMaterialParameterType::DoubleVector, ParameterName, DefaultValue)
8242 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334988"></a>

## UMaterialExpressionChannelMaskParameter::UMaterialExpressionChannelMaskParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8249 · function

```
UMaterialExpressionChannelMaskParameter::UMaterialExpressionChannelMaskParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8249–8260

```
8250 Инициализирует — : Super(ObjectInitializer)
8252 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8253   Вызывает Outputs.Reset()
8254   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
8255   Записывает в bShowMaskColorsOnPin значение false
8259 Записывает в DefaultValue значение FLinearColor(1.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-1334989"></a>

## UMaterialExpressionChannelMaskParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8263 · function

```
bool UMaterialExpressionChannelMaskParameter::SetParameterValue(FName InParameterName,FLinearColor InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 8263–8301

```
8265 Если (InParameterName == ParameterName)
8267   Если (DefaultValue != InValue)
8270     Записывает в DefaultValue значение InValue
8273     Если (DefaultValue.R > 0.0f)
8275       Записывает в MaskChannel значение EChannelMaskParameterColor::Red
8277     Иначе
8277       Если (DefaultValue.G > 0.0f)
8279         Записывает в MaskChannel значение EChannelMaskParameterColor::Green
8281       Иначе
8281         Если (DefaultValue.B > 0.0f)
8283           Записывает в MaskChannel значение EChannelMaskParameterColor::Blue
8285         Иначе
8287           Записывает в MaskChannel значение EChannelMaskParameterColor::Alpha
8290     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
8292       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8293       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MaskChannel))
8297   Возвращает true
8300 Возвращает false
```

<a id="sym-1334990"></a>

## UMaterialExpressionChannelMaskParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8303 · function

```
void UMaterialExpressionChannelMaskParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8303–8350

```
8305 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
8307 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MaskChannel))
8310   Выбор ветви — switch (MaskChannel)
8312     Ветка EChannelMaskParameterColor::Red
8313       Записывает в DefaultValue значение FLinearColor(1.0f, 0.0f, 0.0f, 0.0f)
8313       Выходит из ближайшего цикла или switch — break;
8314     Ветка EChannelMaskParameterColor::Green
8315       Записывает в DefaultValue значение FLinearColor(0.0f, 1.0f, 0.0f, 0.0f)
8315       Выходит из ближайшего цикла или switch — break;
8316     Ветка EChannelMaskParameterColor::Blue
8317       Записывает в DefaultValue значение FLinearColor(0.0f, 0.0f, 1.0f, 0.0f)
8317       Выходит из ближайшего цикла или switch — break;
8318     Ветка default
8319       Записывает в DefaultValue значение FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
8319       Выходит из ближайшего цикла или switch — break;
8322   Вызывает FEditorSupportDelegates::NumericParameterDefaultChanged.Broadcast(this, EMaterialParameterType::Vector, ParameterName, DefaultValue)
8324 Иначе
8324   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8327     Если (DefaultValue.R > 0.0f)
8329       Записывает в MaskChannel значение EChannelMaskParameterColor::Red
8330       Записывает в DefaultValue значение FLinearColor(1.0f, 0.0f, 0.0f, 0.0f)
8332     Иначе
8332       Если (DefaultValue.G > 0.0f)
8334         Записывает в MaskChannel значение EChannelMaskParameterColor::Green
8335         Записывает в DefaultValue значение FLinearColor(0.0f, 1.0f, 0.0f, 0.0f)
8337       Иначе
8337         Если (DefaultValue.B > 0.0f)
8339           Записывает в MaskChannel значение EChannelMaskParameterColor::Blue
8340           Записывает в DefaultValue значение FLinearColor(0.0f, 0.0f, 1.0f, 0.0f)
8342         Иначе
8344           Записывает в MaskChannel значение EChannelMaskParameterColor::Alpha
8345           Записывает в DefaultValue значение FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
8349 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1334991"></a>

## UMaterialExpressionChannelMaskParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8352 · function

```
int32 UMaterialExpressionChannelMaskParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8352–8374

```
8354 Если (!Input.GetTracedInput().Expression)
8356   Возвращает Compiler->Errorf(TEXT("Missing mask input"))
8359 Объявляет — int32 Ret = Input.Compile(Compiler);
8360 Записывает в Ret значение Compiler->ForceCast(Ret, MCT_Float4, MFCF_ForceCast)
8362 Если (Ret != INDEX_NONE)
8365   Объявляет — int32 Param = Compiler->VectorParameter(ParameterName, DefaultValue);
8366   Записывает в Ret значение Compiler->Dot(Ret, Param)
8368 Иначе
8370   Записывает в Ret значение Compiler->Errorf(TEXT("Failed to compile mask input"))
8373 Возвращает Ret
```

<a id="sym-1334992"></a>

## GetChannelMaskParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8376 · function

```
const TCHAR * GetChannelMaskParameterName(TEnumAsByte<EChannelMaskParameterColor::Type> InMaskChannel)
```

AST · строки 8376–8394

```
8378 Объявляет — const TCHAR* Output = nullptr;
8379 Выбор ветви — switch (InMaskChannel)
8381   Ветка EChannelMaskParameterColor::Red
8382     Записывает в Output значение TEXT("Red")
8382     Выходит из ближайшего цикла или switch — break;
8383   Ветка EChannelMaskParameterColor::Green
8384     Записывает в Output значение TEXT("Green")
8384     Выходит из ближайшего цикла или switch — break;
8385   Ветка EChannelMaskParameterColor::Blue
8386     Записывает в Output значение TEXT("Blue")
8386     Выходит из ближайшего цикла или switch — break;
8387   Ветка EChannelMaskParameterColor::Alpha
8388     Записывает в Output значение TEXT("Alpha")
8388     Выходит из ближайшего цикла или switch — break;
8389   Ветка default
8390     Вызывает checkf(false, TEXT("Invalid MaskChannel %d"), InMaskChannel)
8390     Выходит из ближайшего цикла или switch — break;
8393 Возвращает Output
```

<a id="sym-1334993"></a>

## UMaterialExpressionChannelMaskParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8396 · function

```
void UMaterialExpressionChannelMaskParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8396–8401

```
8398 Объявляет — const TCHAR* MaskName = GetChannelMaskParameterName(MaskChannel);
8399 Вызывает OutCaptions.Add(MaskName)
8400 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334994"></a>

## UMaterialExpressionChannelMaskParameter::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8403 · function

```
void UMaterialExpressionChannelMaskParameter::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 8403–8409

```
8405 Объявляет — const TCHAR* MaskName = GetChannelMaskParameterName(MaskChannel);
8406 Вызывает OutToolTip.Add(TEXT("Outputs the selected channel."))
8407 Вызывает OutToolTip.Add(TEXT("Note: This does NOT create new permutations."))
8408 Вызывает OutToolTip.Add(FString::Printf(TEXT("Current output: %s "), MaskName))
```

<a id="sym-1334995"></a>

## UMaterialExpressionScalarParameter::UMaterialExpressionScalarParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8416 · function

```
UMaterialExpressionScalarParameter::UMaterialExpressionScalarParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8416–8422

```
8417 Инициализирует — : Super(ObjectInitializer)
8419 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8420   Записывает в bCollapsed значение true
```

<a id="sym-1334996"></a>

## UMaterialExpressionScalarParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8425 · function

```
int32 UMaterialExpressionScalarParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8425–8440

```
8427 Если (bUseCustomPrimitiveData)
8429   Если (Material && Material->MaterialDomain == MD_UI)
8431     Возвращает CompilerError(Compiler, CPD_UI_ErrorMessage)
8434   Возвращает Compiler->CustomPrimitiveData(PrimitiveDataIndex, MCT_Float)
8436 Иначе
8438   Возвращает Compiler->ScalarParameter(ParameterName,DefaultValue)
```

<a id="sym-1334997"></a>

## UMaterialExpressionScalarParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8442 · function

```
void UMaterialExpressionScalarParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8442–8456

```
8444 Если (bUseCustomPrimitiveData)
8446   Вызывает OutCaptions.Add(FString::Printf(TEXT("Index %d"), PrimitiveDataIndex))
8447   Вызывает OutCaptions.Add(FString::Printf(TEXT("Custom Primitive Data")))
8449 Иначе
8451   Вызывает OutCaptions.Add(FString::Printf( TEXT("Param (%.4g)"), DefaultValue ))
8455 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1334998"></a>

## UMaterialExpressionScalarParameter::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8458 · function

```
bool UMaterialExpressionScalarParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 8458–8489

```
8460 Записывает в OutMeta.Value значение DefaultValue
8461 Записывает в OutMeta.PrimitiveDataIndex значение INDEX_NONE
8462 Записывает в OutMeta.ScalarMin значение 0.f
8463 Записывает в OutMeta.ScalarMin значение 0.f
8464 Записывает в OutMeta.ScalarEnumeration значение nullptr
8465 Записывает в OutMeta.ScalarEnumerationIndex значение INDEX_NONE
8467 Если (bUseCustomPrimitiveData)
8469   Записывает в OutMeta.PrimitiveDataIndex значение PrimitiveDataIndex
8471 Иначе
8473   Если (ControlType == EMaterialScalarParameterControlType::Numeric && SliderMax > SliderMin)
8475     Записывает в OutMeta.ScalarMin значение SliderMin
8476     Записывает в OutMeta.ScalarMax значение SliderMax
8478   Иначе
8478     Если (ControlType == EMaterialScalarParameterControlType::Enumeration)
8480       Записывает в OutMeta.ScalarEnumeration значение Enumeration
8482     Иначе
8482       Если (ControlType == EMaterialScalarParameterControlType::EnumerationIndex)
8484         Записывает в OutMeta.ScalarEnumerationIndex значение EnumerationIndex
8488 Возвращает Super::GetParameterValue(OutMeta)
```

<a id="sym-1334999"></a>

## UMaterialExpressionScalarParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8491 · function

```
bool UMaterialExpressionScalarParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 8491–8506

```
8493 Если (Meta.Value.Type == EMaterialParameterType::Scalar)
8495   Если (SetParameterValue(Name, Meta.Value.AsScalar(), Flags))
8497     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
8499       Записывает в Group значение Meta.Group
8500       Записывает в SortPriority значение Meta.SortPriority
8502     Возвращает true
8505 Возвращает false
```

<a id="sym-1335000"></a>

## UMaterialExpressionScalarParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8508 · function

```
bool UMaterialExpressionScalarParameter::SetParameterValue(FName InParameterName,float InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 8508–8523

```
8510 Если (InParameterName == ParameterName)
8512   Если (DefaultValue != InValue)
8514     Записывает в DefaultValue значение InValue
8515     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
8517       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8520   Возвращает true
8522 Возвращает false
```

