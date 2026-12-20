# Записи 1335001–1336000

[По модулям](README.md) · [Предыдущий том](symbols-1335.md) · [Следующий том](symbols-1337.md)

<a id="sym-1335001"></a>

## UMaterialExpressionScalarParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8525 · function

```
void UMaterialExpressionScalarParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8525–8541

```
8527 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
8529 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8532   Вызывает FEditorSupportDelegates::NumericParameterDefaultChanged.Broadcast(this, EMaterialParameterType::Scalar, ParameterName, DefaultValue)
8534 Иначе
8534   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, PrimitiveDataIndex))
8537     Объявляет — const int32 PrimDataIndex = PrimitiveDataIndex;
8538     Записывает в PrimitiveDataIndex значение (uint8)FMath::Clamp(PrimDataIndex, 0, FCustomPrimitiveData::NumCustomPrimitiveDataFloats-1)
8540 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335002"></a>

## UMaterialExpressionScalarParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8543 · function

```
void UMaterialExpressionScalarParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

AST · строки 8543–8571

```
8545 Объявляет — bool bOverrideDuplicateBehavior = false;
8546 Объявляет — TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions;
8547 Если (Material)
8549   Записывает в Expressions значение Material->GetExpressions()
8551 Иначе
8551   Если (Function)
8553     Записывает в Expressions значение Function->GetExpressions()
8556 Перебор — for (UMaterialExpression* Expression : Expressions)
8558   Если (Expression != nullptr && Expression->HasAParameterName())
8560     Объявляет — UMaterialExpressionScalarParameter* ScalarExpression = Cast<UMaterialExpressionScalarParameter>(Expression);
8561     Если (ScalarExpression && GetParameterName() == ScalarExpression->GetParameterName() && IsUsedAsAtlasPosition() != ScalarExpression->IsUsedAsAtlasPosition())
8565       Записывает в bOverrideDuplicateBehavior значение true
8566       Выходит из ближайшего цикла или switch — break;
8570 Вызывает Super::ValidateParameterName(bOverrideDuplicateBehavior ? false : bAllowDuplicateName)
```

<a id="sym-1335003"></a>

## UMaterialExpressionScalarParameter::HasClassAndNameCollision

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8573 · function

```
bool UMaterialExpressionScalarParameter::HasClassAndNameCollision(UMaterialExpression * OtherExpression) const
```

AST · строки 8573–8583

```
8575 Объявляет — UMaterialExpressionScalarParameter* ScalarExpression = Cast<UMaterialExpressionScalarParameter>(OtherExpression);
8576 Если (ScalarExpression && GetParameterName() == ScalarExpression->GetParameterName() && IsUsedAsAtlasPosition() != ScalarExpression->IsUsedAsAtlasPosition())
8580   Возвращает true
8582 Возвращает Super::HasClassAndNameCollision(OtherExpression)
```

<a id="sym-1335004"></a>

## UMaterialExpressionStaticSwitchParameter::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8590 · function

```
bool UMaterialExpressionStaticSwitchParameter::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 8590–8598

```
8592 Вызывает check(OutputIndex == 0)
8594 Объявляет — const bool bAIsMaterialAttributes = (A.GetTracedInput().Expression && A.Expression->IsResultMaterialAttributes(A.OutputIndex));
8595 Объявляет — const bool bBIsMaterialAttributes = (B.GetTracedInput().Expression && B.Expression->IsResultMaterialAttributes(B.OutputIndex));
8597 Возвращает bAIsMaterialAttributes || bBIsMaterialAttributes
```

<a id="sym-1335005"></a>

## GetRealInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8600 · function

```
EMaterialValueType GetRealInputValueType(const FExpressionInput & InExpression)
```

AST · строки 8600–8617

```
8602 Объявляет — const FExpressionInput& ExpressionInputRef = InExpression.GetTracedInput();
8603 Если (ExpressionInputRef.Expression)
8605   Если (ExpressionInputRef.Expression->IsResultMaterialAttributes(ExpressionInputRef.OutputIndex))
8607     Возвращает MCT_MaterialAttributes
8609   Если (ExpressionInputRef.Expression->IsResultSubstrateMaterial(ExpressionInputRef.OutputIndex))
8611     Возвращает MCT_Substrate
8613   Возвращает ExpressionInputRef.Expression->GetOutputValueType(ExpressionInputRef.OutputIndex)
8616 Возвращает MCT_Unknown
```

<a id="sym-1335006"></a>

## UMaterialExpressionStaticSwitchParameter::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8619 · function

```
EMaterialValueType UMaterialExpressionStaticSwitchParameter::GetInputValueType(int32 InputIndex)
```

AST · строки 8619–8637

```
8621 Если (InputIndex == 0)
8623   Если (B.IsConnected())
8625     Возвращает GetRealInputValueType(B)
8628 Иначе
8628   Если (InputIndex == 1)
8630     Если (A.IsConnected())
8632       Возвращает GetRealInputValueType(A)
8636 Возвращает MCT_Unknown
```

<a id="sym-1335007"></a>

## UMaterialExpressionStaticSwitchParameter::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8639 · function

```
EMaterialValueType UMaterialExpressionStaticSwitchParameter::GetOutputValueType(int32 OutputIndex)
```

Возвращает результат GetCompositeOutput с аргументами OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8639–8642

```
8641 Возвращает GetCompositeOutput(OutputIndex)
```

<a id="sym-1335008"></a>

## UMaterialExpressionStaticSwitchParameter::GetEffectiveInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8644 · function

```
FExpressionInput * UMaterialExpressionStaticSwitchParameter::GetEffectiveInput(class FMaterialCompiler * Compiler)
```

AST · строки 8644–8667

```
8646 Объявляет — bool bSucceeded;
8647 Объявляет — const bool bValue = Compiler->GetStaticBoolValue(Compiler->StaticBoolParameter(ParameterName, DefaultValue), bSucceeded);
8650 Если (!A.GetTracedInput().IsConnected())
8652   Вызывает Compiler->Errorf(TEXT("Missing A input"))
8653   Записывает в bSucceeded значение false
8656 Если (!B.GetTracedInput().IsConnected())
8658   Вызывает Compiler->Errorf(TEXT("Missing B input"))
8659   Записывает в bSucceeded значение false
8662 Если (!bSucceeded)
8664   Возвращает nullptr
8666 Возвращает bValue ? &A : &B
```

<a id="sym-1335009"></a>

## UMaterialExpressionStaticSwitchParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8669 · function

```
int32 UMaterialExpressionStaticSwitchParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8669–8697

```
8671 Если (DynamicBranch)
8673   Объявляет — int32 V = Compiler->DynamicBoolParameter(ParameterName, DefaultValue);
8674   Если (V != INDEX_NONE)
8676     Возвращает Compiler->DynamicBranch(V, A.Compile(Compiler), B.Compile(Compiler))
8678   Иначе
8680     Если (DefaultValue)
8682       Возвращает A.Compile(Compiler)
8684     Иначе
8686       Возвращает B.Compile(Compiler)
8691 Объявляет — FExpressionInput* EffectiveInput = GetEffectiveInput(Compiler);
8692 Если (EffectiveInput)
8694   Возвращает EffectiveInput->Compile(Compiler)
8696 Возвращает INDEX_NONE
```

<a id="sym-1335010"></a>

## UMaterialExpressionStaticSwitchParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8699 · function

```
void UMaterialExpressionStaticSwitchParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8699–8703

```
8701 Вызывает OutCaptions.Add(FString::Printf(TEXT("Switch Param (%s)"), (DefaultValue ? TEXT("True") : TEXT("False"))))
8702 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1335011"></a>

## UMaterialExpressionStaticSwitchParameter::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8705 · function

```
FName UMaterialExpressionStaticSwitchParameter::GetInputName(int32 InputIndex) const
```

AST · строки 8705–8715

```
8707 Если (InputIndex == 0)
8709   Возвращает TEXT("True")
8711 Иначе
8713   Возвращает TEXT("False")
```

<a id="sym-1335012"></a>

## UMaterialExpressionStaticSwitchParameter::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8717 · function

```
bool UMaterialExpressionStaticSwitchParameter::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 8717–8724

```
8719 Если (A.GetTracedInput().Expression && B.GetTracedInput().Expression)
8721   Возвращает A.GetTracedInput().Expression->IsResultSubstrateMaterial(A.OutputIndex) && B.GetTracedInput().Expression->IsResultSubstrateMaterial(B.OutputIndex)
8723 Возвращает false
```

<a id="sym-1335013"></a>

## UMaterialExpressionStaticSwitchParameter::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8726 · function

```
void UMaterialExpressionStaticSwitchParameter::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 8726–8737

```
8729 Если (A.GetTracedInput().Expression)
8731   Вызывает A.GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, A.OutputIndex)
8733 Если (B.GetTracedInput().Expression)
8735   Вызывает B.GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, B.OutputIndex)
```

<a id="sym-1335014"></a>

## UMaterialExpressionStaticSwitchParameter::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8739 · function

```
FSubstrateOperator * UMaterialExpressionStaticSwitchParameter::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 8739–8763

```
8741 Если (DynamicBranch)
8743   Вызывает SubstrateTranslatorData.Errorf(TEXT("Static Switch nodes processing Substrate data do not support dynamic branching. The compiler must know the topology when translating HLSL (different branches could have different topologies)."))
8744   Возвращает nullptr
8747 Объявляет — FExpressionInput* EffectiveInput = nullptr;
8748 Если (SubstrateTranslatorData.GetCompilerLegacy())
8750   Записывает в EffectiveInput значение GetEffectiveInput(SubstrateTranslatorData.GetCompilerLegacy())
8752 Иначе
8754   Вызывает check(false)
8755   Записывает в EffectiveInput значение &A
8758 Если (EffectiveInput && EffectiveInput->Expression)
8760   Возвращает EffectiveInput->Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, EffectiveInput->OutputIndex)
8762 Возвращает nullptr
```

<a id="sym-1335015"></a>

## UMaterialExpressionStaticBoolParameter::UMaterialExpressionStaticBoolParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8770 · function

```
UMaterialExpressionStaticBoolParameter::UMaterialExpressionStaticBoolParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8770–8776

```
8771 Инициализирует — : Super(ObjectInitializer)
8773 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8774   Записывает в bHidePreviewWindow значение true
```

<a id="sym-1335016"></a>

## UMaterialExpressionStaticBoolParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8779 · function

```
int32 UMaterialExpressionStaticBoolParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8779–8782

```
8781 Возвращает DynamicBranch ? Compiler->DynamicBoolParameter(ParameterName, DefaultValue) : Compiler->StaticBoolParameter(ParameterName,DefaultValue)
```

<a id="sym-1335017"></a>

## UMaterialExpressionStaticBoolParameter::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8784 · function

```
int32 UMaterialExpressionStaticBoolParameter::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8784–8787

```
8786 Возвращает INDEX_NONE
```

<a id="sym-1335018"></a>

## UMaterialExpressionStaticBoolParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8789 · function

```
void UMaterialExpressionStaticBoolParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8789–8793

```
8791 Вызывает OutCaptions.Add(FString::Printf(TEXT("Static Bool Param (%s)"), (DefaultValue ? TEXT("True") : TEXT("False"))))
8792 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1335019"></a>

## UMaterialExpressionStaticBoolParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8795 · function

```
bool UMaterialExpressionStaticBoolParameter::SetParameterValue(FName InParameterName,bool InValue,FGuid InExpressionGuid,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 8795–8815

```
8797 Если (InParameterName == ParameterName)
8799   Если (DefaultValue != InValue)
8801     Записывает в DefaultValue значение InValue
8802     Если (!EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::NoUpdateExpressionGuid))
8804       Записывает в ExpressionGUID значение InExpressionGuid
8806     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
8808       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
8811   Возвращает true
8814 Возвращает false
```

<a id="sym-1335020"></a>

## UMaterialExpressionStaticBool::UMaterialExpressionStaticBool

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8821 · function

```
UMaterialExpressionStaticBool::UMaterialExpressionStaticBool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8821–8827

```
8822 Инициализирует — : Super(ObjectInitializer)
8824 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8825   Записывает в bHidePreviewWindow значение true
```

<a id="sym-1335021"></a>

## UMaterialExpressionStaticBool::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8830 · function

```
int32 UMaterialExpressionStaticBool::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->StaticBool с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8830–8833

```
8832 Возвращает Compiler->StaticBool(Value)
```

<a id="sym-1335022"></a>

## UMaterialExpressionStaticBool::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8835 · function

```
int32 UMaterialExpressionStaticBool::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8835–8838

```
8837 Возвращает INDEX_NONE
```

<a id="sym-1335023"></a>

## UMaterialExpressionStaticBool::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8840 · function

```
void UMaterialExpressionStaticBool::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8840–8843

```
8842 Вызывает OutCaptions.Add(FString("Static Bool ") + (Value ? TEXT("(True)") : TEXT("(False)")))
```

<a id="sym-1335024"></a>

## UMaterialExpressionStaticSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8850 · function

```
bool UMaterialExpressionStaticSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 8850–8866

```
8856 Вызывает check(OutputIndex == 0)
8857 Если ((A.GetTracedInput().Expression && A.Expression->IsResultMaterialAttributes(A.OutputIndex)) || (B.GetTracedInput().Expression && B.Expression->IsResultMaterialAttributes(B.OutputIndex)))
8860   Возвращает true
8862 Иначе
8864   Возвращает false
```

<a id="sym-1335025"></a>

## UMaterialExpressionStaticSwitch::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8868 · function

```
EMaterialValueType UMaterialExpressionStaticSwitch::GetOutputValueType(int32 OutputIndex)
```

Возвращает результат GetCompositeOutput с аргументами OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8868–8871

```
8870 Возвращает GetCompositeOutput(OutputIndex)
```

<a id="sym-1335026"></a>

## UMaterialExpressionStaticSwitch::GetEffectiveInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8873 · function

```
FExpressionInput * UMaterialExpressionStaticSwitch::GetEffectiveInput(class FMaterialCompiler * Compiler)
```

AST · строки 8873–8887

```
8875 Объявляет — bool bValue = DefaultValue;
8876 Если (Value.GetTracedInput().Expression)
8878   Объявляет — bool bSucceeded;
8879   Записывает в bValue значение Compiler->GetStaticBoolValue(Value.Compile(Compiler), bSucceeded)
8880   Если (!bSucceeded)
8882     Возвращает nullptr
8886 Возвращает bValue ? &A : &B
```

<a id="sym-1335027"></a>

## UMaterialExpressionStaticSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8889 · function

```
int32 UMaterialExpressionStaticSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 8889–8914

```
8891 Объявляет — int32 V = INDEX_NONE;
8892 Если (Value.GetTracedInput().Expression)
8894   Записывает в V значение Value.Compile(Compiler)
8897 Если (V != INDEX_NONE && Compiler->GetParameterType(V) == MCT_Bool)
8899   Возвращает Compiler->DynamicBranch(V, A.Compile(Compiler), B.Compile(Compiler))
8902 Объявляет — bool bValue = DefaultValue;
8903 Если (V != INDEX_NONE)
8905   Объявляет — bool bSucceeded;
8906   Записывает в bValue значение Compiler->GetStaticBoolValue(V, bSucceeded)
8907   Если (!bSucceeded)
8909     Возвращает INDEX_NONE
8913 Возвращает bValue ? A.Compile(Compiler) : B.Compile(Compiler)
```

<a id="sym-1335028"></a>

## UMaterialExpressionStaticSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8916 · function

```
void UMaterialExpressionStaticSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 8916–8919

```
8918 Вызывает OutCaptions.Add(FString("Switch"))
```

<a id="sym-1335029"></a>

## UMaterialExpressionStaticSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8921 · function

```
FName UMaterialExpressionStaticSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 8921–8935

```
8923 Если (InputIndex == 0)
8925   Возвращает TEXT("True")
8927 Иначе
8927   Если (InputIndex == 1)
8929     Возвращает TEXT("False")
8931   Иначе
8933     Возвращает TEXT("Value")
```

<a id="sym-1335030"></a>

## UMaterialExpressionStaticSwitch::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8937 · function

```
EMaterialValueType UMaterialExpressionStaticSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 8937–8962

```
8939 Если (InputIndex == 0 || InputIndex == 1)
8941   Если (InputIndex == 0)
8943     Если (B.IsConnected())
8945       Возвращает GetRealInputValueType(B)
8948   Иначе
8948     Если (InputIndex == 1)
8950       Если (A.IsConnected())
8952         Возвращает GetRealInputValueType(A)
8956   Возвращает MCT_Unknown
8958 Иначе
8960   Возвращает MCT_Bool
```

<a id="sym-1335031"></a>

## UMaterialExpressionStaticSwitch::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8964 · function

```
bool UMaterialExpressionStaticSwitch::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 8964–8971

```
8966 Если (A.GetTracedInput().Expression && B.GetTracedInput().Expression)
8968   Возвращает A.GetTracedInput().Expression->IsResultSubstrateMaterial(A.OutputIndex) && B.GetTracedInput().Expression->IsResultSubstrateMaterial(B.OutputIndex)
8970 Возвращает false
```

<a id="sym-1335032"></a>

## UMaterialExpressionStaticSwitch::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8973 · function

```
void UMaterialExpressionStaticSwitch::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 8973–8984

```
8976 Если (A.GetTracedInput().Expression)
8978   Вызывает A.GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, A.OutputIndex)
8980 Если (B.GetTracedInput().Expression)
8982   Вызывает B.GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, B.OutputIndex)
```

<a id="sym-1335033"></a>

## UMaterialExpressionStaticSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 8986 · function

```
FSubstrateOperator * UMaterialExpressionStaticSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 8986–9004

```
8988 Объявляет — FExpressionInput* EffectiveInput = nullptr;
8989 Если (SubstrateTranslatorData.GetCompilerLegacy())
8991   Записывает в EffectiveInput значение GetEffectiveInput(SubstrateTranslatorData.GetCompilerLegacy())
8993 Иначе
8995   Вызывает check(false)
8996   Записывает в EffectiveInput значение &A
8999 Если (EffectiveInput && EffectiveInput->Expression)
9001   Возвращает EffectiveInput->Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, EffectiveInput->OutputIndex)
9003 Возвращает nullptr
```

<a id="sym-1335034"></a>

## UMaterialExpressionPreviousFrameSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9011 · function

```
bool UMaterialExpressionPreviousFrameSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9011–9024

```
9014 Вызывает check(OutputIndex == 0)
9015 Если ((CurrentFrame.Expression && CurrentFrame.Expression->IsResultMaterialAttributes(CurrentFrame.OutputIndex)) || (PreviousFrame.Expression && PreviousFrame.Expression->IsResultMaterialAttributes(PreviousFrame.OutputIndex)))
9018   Возвращает true
9020 Иначе
9022   Возвращает false
```

<a id="sym-1335035"></a>

## UMaterialExpressionPreviousFrameSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9026 · function

```
int32 UMaterialExpressionPreviousFrameSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9026–9033

```
9028 Если (Compiler->IsCurrentlyCompilingForPreviousFrame())
9030   Возвращает PreviousFrame.Compile(Compiler)
9032 Возвращает CurrentFrame.Compile(Compiler)
```

<a id="sym-1335036"></a>

## UMaterialExpressionPreviousFrameSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9035 · function

```
void UMaterialExpressionPreviousFrameSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9035–9038

```
9037 Вызывает OutCaptions.Add(FString("PreviousFrameSwitch"))
```

<a id="sym-1335037"></a>

## UMaterialExpressionPreviousFrameSwitch::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9040 · function

```
void UMaterialExpressionPreviousFrameSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 9040–9043

```
9042 Вызывает ConvertToMultilineToolTip(TEXT("Used to manually provide expressions for motion vector generation caused by changes in world position offset between frames."), 40, OutToolTip)
```

<a id="sym-1335038"></a>

## UMaterialExpressionPreviousFrameSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9045 · function

```
FName UMaterialExpressionPreviousFrameSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 9045–9055

```
9047 Если (InputIndex == 0)
9049   Возвращает TEXT("Current Frame")
9051 Иначе
9053   Возвращает TEXT("Previous Frame")
```

<a id="sym-1335039"></a>

## UMaterialExpressionPreviousFrameSwitch::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9057 · function

```
EMaterialValueType UMaterialExpressionPreviousFrameSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 9057–9060

```
9059 Возвращает MCT_Unknown
```

<a id="sym-1335040"></a>

## UMaterialExpressionQualitySwitch::GetEffectiveInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9067 · function

```
FExpressionInput * UMaterialExpressionQualitySwitch::GetEffectiveInput(class FMaterialCompiler * Compiler)
```

AST · строки 9067–9080

```
9069 Объявляет — const EMaterialQualityLevel::Type QualityLevelToCompile = Compiler->GetQualityLevel();
9070 Если (QualityLevelToCompile != EMaterialQualityLevel::Num)
9072   Вызывает check(QualityLevelToCompile < UE_ARRAY_COUNT(Inputs))
9073   Объявляет — FExpressionInput QualityInputTraced = Inputs[QualityLevelToCompile].GetTracedInput();
9074   Если (QualityInputTraced.Expression)
9076     Возвращает &Inputs[QualityLevelToCompile]
9079 Возвращает &Default
```

<a id="sym-1335041"></a>

## UMaterialExpressionQualitySwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9082 · function

```
int32 UMaterialExpressionQualitySwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9082–9108

```
9084 Объявляет — FExpressionInput DefaultTraced = Default.GetTracedInput();
9085 Если (!DefaultTraced.Expression)
9087   Возвращает Compiler->Errorf(TEXT("Quality switch missing default input"))
9091 Если (Compiler->IsValidating())
9093   Вызывает Default.Compile(Compiler)
9094   Цикл — for (uint32 QualityLevelToCompile = 0; QualityLevelToCompile < EMaterialQualityLevel::Num; ++QualityLevelToCompile)
9096     Вызывает check(QualityLevelToCompile < UE_ARRAY_COUNT(Inputs))
9097     Объявляет — FExpressionInput QualityInputTraced = Inputs[QualityLevelToCompile].GetTracedInput();
9098     Если (QualityInputTraced.Expression && QualityInputTraced.Expression != DefaultTraced.Expression)
9100       Вызывает Inputs[QualityLevelToCompile].Compile(Compiler)
9105 Объявляет — FExpressionInput* EffectiveInput = GetEffectiveInput(Compiler);
9106 Вызывает check(EffectiveInput)
9107 Возвращает EffectiveInput->Compile(Compiler)
```

<a id="sym-1335042"></a>

## UMaterialExpressionQualitySwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9110 · function

```
void UMaterialExpressionQualitySwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9110–9113

```
9112 Вызывает OutCaptions.Add(FString("Quality Switch"))
```

<a id="sym-1335043"></a>

## UMaterialExpressionQualitySwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9115 · function

```
FName UMaterialExpressionQualitySwitch::GetInputName(int32 InputIndex) const
```

AST · строки 9115–9123

```
9117 Если (InputIndex == 0)
9119   Возвращает TEXT("Default")
9122 Возвращает GetMaterialQualityLevelFName((EMaterialQualityLevel::Type)(InputIndex - 1))
```

<a id="sym-1335044"></a>

## UMaterialExpressionQualitySwitch::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9125 · function

```
bool UMaterialExpressionQualitySwitch::IsInputConnectionRequired(int32 InputIndex) const
```

Результат определяет оператор == для левого операнда InputIndex и правого операнда 0.

AST · строки 9125–9128

```
9127 Возвращает InputIndex == 0
```

<a id="sym-1335045"></a>

## UMaterialExpressionQualitySwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9130 · function

```
bool UMaterialExpressionQualitySwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9130–9143

```
9132 Вызывает check(OutputIndex == 0)
9133 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
9136   Если (It->Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
9138     Возвращает true
9142 Возвращает false
```

<a id="sym-1335046"></a>

## UMaterialExpressionQualitySwitch::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9145 · function

```
bool UMaterialExpressionQualitySwitch::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 9145–9154

```
9148 Объявляет — bool bResultSubstrateMaterial = Default.GetTracedInput().Expression && Default.GetTracedInput().Expression->IsResultSubstrateMaterial(Default.OutputIndex);
9149 Цикл — for (int i = 0; i < EMaterialQualityLevel::Num; ++i)
9151   Записывает в bResultSubstrateMaterial значение bResultSubstrateMaterial && Inputs[i].GetTracedInput().Expression && Inputs[i].GetTracedInput().Expression->IsResultSubstrateMaterial(Inputs[i].OutputIndex)
9153 Возвращает bResultSubstrateMaterial
```

<a id="sym-1335047"></a>

## UMaterialExpressionQualitySwitch::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9156 · function

```
void UMaterialExpressionQualitySwitch::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 9156–9170

```
9159 Если (Default.GetTracedInput().Expression)
9161   Вызывает Default.GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, Default.OutputIndex)
9163 Цикл — for (int i = 0; i < EMaterialQualityLevel::Num; ++i)
9165   Если (Inputs[i].GetTracedInput().Expression)
9167     Вызывает Inputs[i].GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, Inputs[i].OutputIndex)
```

<a id="sym-1335048"></a>

## UMaterialExpressionQualitySwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9172 · function

```
FSubstrateOperator * UMaterialExpressionQualitySwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 9172–9197

```
9174 Объявляет — FExpressionInput DefaultTraced = Default.GetTracedInput();
9175 Если (!DefaultTraced.Expression)
9177   Вызывает SubstrateTranslatorData.Errorf(TEXT("Quality switch missing default input"))
9178   Возвращает nullptr
9181 Объявляет — FExpressionInput* EffectiveInput = nullptr;
9182 Если (SubstrateTranslatorData.GetCompilerLegacy())
9184   Записывает в EffectiveInput значение GetEffectiveInput(SubstrateTranslatorData.GetCompilerLegacy())
9186 Иначе
9188   Вызывает check(false)
9189   Записывает в EffectiveInput значение &Default
9192 Если (EffectiveInput && EffectiveInput->Expression)
9194   Возвращает EffectiveInput->Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, EffectiveInput->OutputIndex)
9196 Возвращает nullptr
```

<a id="sym-1335049"></a>

## UMaterialExpressionFeatureLevelSwitch::GetFeatureLevelToCompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9204 · function

```
ERHIFeatureLevel::Type UMaterialExpressionFeatureLevelSwitch::GetFeatureLevelToCompile(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 9204–9218

```
9206 Объявляет — ERHIFeatureLevel::Type FeatureLevelToCompile = FeatureLevel;
9210 Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(ShaderPlatform))
9212   Объявляет — const EShaderPlatform ParentShaderPlatform = FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(ShaderPlatform);
9213   Записывает в FeatureLevelToCompile значение FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ParentShaderPlatform)
9216 Вызывает check(FeatureLevelToCompile < UE_ARRAY_COUNT(Inputs))
9217 Возвращает FeatureLevelToCompile
```

<a id="sym-1335050"></a>

## UMaterialExpressionFeatureLevelSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9220 · function

```
int32 UMaterialExpressionFeatureLevelSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9220–9243

```
9222 Объявляет — const FStaticShaderPlatform ShaderPlatform = Compiler->GetShaderPlatform();
9223 Объявляет — ERHIFeatureLevel::Type FeatureLevelToCompile = GetFeatureLevelToCompile(ShaderPlatform, Compiler->GetFeatureLevel());
9224 Если (GetMaterialSimulateMobileForLowQuality(ShaderPlatform) && (Compiler->GetQualityLevel() == EMaterialQualityLevel::Low) && (FeatureLevelToCompile > ERHIFeatureLevel::ES3_1))
9228   Записывает в FeatureLevelToCompile значение ERHIFeatureLevel::ES3_1
9230 Объявляет — FExpressionInput& FeatureInput = Inputs[FeatureLevelToCompile];
9232 Если (!Default.GetTracedInput().Expression)
9234   Возвращает Compiler->Errorf(TEXT("Feature Level switch missing default input"))
9237 Если (FeatureInput.GetTracedInput().Expression)
9239   Возвращает FeatureInput.Compile(Compiler)
9242 Возвращает Default.Compile(Compiler)
```

<a id="sym-1335051"></a>

## UMaterialExpressionFeatureLevelSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9245 · function

```
void UMaterialExpressionFeatureLevelSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9245–9248

```
9247 Вызывает OutCaptions.Add(FString("Feature Level Switch"))
```

<a id="sym-1335052"></a>

## UMaterialExpressionFeatureLevelSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9250 · function

```
FName UMaterialExpressionFeatureLevelSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 9250–9260

```
9252 Если (InputIndex == 0)
9254   Возвращает TEXT("Default")
9257 Объявляет — FName FeatureLevelName;
9258 Вызывает GetFeatureLevelName((ERHIFeatureLevel::Type)(InputIndex - 1), FeatureLevelName)
9259 Возвращает FeatureLevelName
```

<a id="sym-1335053"></a>

## UMaterialExpressionFeatureLevelSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9262 · function

```
bool UMaterialExpressionFeatureLevelSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

Результат определяет оператор == для левого операнда InputIndex и правого операнда 0.

AST · строки 9262–9265

```
9264 Возвращает InputIndex == 0
```

<a id="sym-1335054"></a>

## UMaterialExpressionFeatureLevelSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9268 · function

```
bool UMaterialExpressionFeatureLevelSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9268–9281

```
9270 Вызывает check(OutputIndex == 0)
9271 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
9274   Если (It->GetTracedInput().Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
9276     Возвращает true
9280 Возвращает false
```

<a id="sym-1335055"></a>

## UMaterialExpressionFeatureLevelSwitch::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9284 · function

```
void UMaterialExpressionFeatureLevelSwitch::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 9284–9300

```
9286 Вызывает Super::Serialize(Record)
9287 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
9288 Вызывает UnderlyingArchive.UsingCustomVersion(FRenderingObjectVersion::GUID)
9290 Если (UnderlyingArchive.IsLoading() && UnderlyingArchive.UEVer() < VER_UE4_RENAME_SM3_TO_ES3_1)
9293   Записывает в Inputs[ERHIFeatureLevel::ES3_1] значение Inputs[ERHIFeatureLevel::ES2_REMOVED]
9296 Если (UnderlyingArchive.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::RemovedSM4)
9298   Записывает в Inputs[ERHIFeatureLevel::SM4_REMOVED] значение UMaterialExpressionFeatureLevelSwitch::Default
```

<a id="sym-1335056"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::UMaterialExpressionDataDrivenShaderPlatformInfoSwitch

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9306 · function

```
UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::UMaterialExpressionDataDrivenShaderPlatformInfoSwitch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9306–9315

```
9307 Инициализирует — : Super(ObjectInitializer)
9309 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9310   Объявляет — FText NAME_Utility(LOCTEXT("Utility", "Utility"));
9311   Вызывает MenuCategories.Add(NAME_Utility)
9312   Записывает в bCollapsed значение false
9313   Записывает в bContainsInvalidProperty значение false
```

<a id="sym-1335057"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetNameOptions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9317 · function

```
TArray<FString> UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetNameOptions() const
```

AST · строки 9317–9327

```
9319 Объявляет — TArray<FString> Output;
9320 Ветка препроцессора — #if WITH_EDITOR
9321   Перебор — for (const auto& DDSPINames : FGenericDataDrivenShaderPlatformInfo::PropertyToShaderPlatformFunctionMap)
9323     Вызывает Output.Add(DDSPINames.Key)
9326 Возвращает Output
```

<a id="sym-1335058"></a>

## IsDataDrivenShaderPlatformInfoSwitchValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9330 · function

```
bool IsDataDrivenShaderPlatformInfoSwitchValid(TArray<FDataDrivenShaderPlatformInfoInput> & DDSPIPropertyNames,const UMaterial * Material)
```

AST · строки 9330–9347

```
9332 Перебор — for (const FDataDrivenShaderPlatformInfoInput& DDSPIInput : DDSPIPropertyNames)
9334   Если (DDSPIInput.InputName == NAME_None)
9336     Переходит к следующей итерации — continue;
9339   Объявляет — bool PropertyExists = FGenericDataDrivenShaderPlatformInfo::PropertyToShaderPlatformFunctionMap.Find(DDSPIInput.InputName.ToString()) != nullptr;
9340   Если (!PropertyExists)
9342     Возвращает true
9346 Возвращает false
```

<a id="sym-1335059"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9350 · function

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostLoad()
```

AST · строки 9350–9356

```
9352 Вызывает Super::PostLoad()
9353 Ветка препроцессора — #if WITH_EDITOR
9354   Записывает в bContainsInvalidProperty значение IsDataDrivenShaderPlatformInfoSwitchValid(DDSPIPropertyNames, Material)
```

<a id="sym-1335060"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetEffectiveInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9359 · function

```
FExpressionInput * UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetEffectiveInput(EShaderPlatform ShaderPlatform,FString & OutError)
```

AST · строки 9359–9403

```
9361 Если (bContainsInvalidProperty || DDSPIPropertyNames.IsEmpty())
9363   Записывает в OutError значение FString::Printf(TEXT("%s is using a DataDrivenShaderPlatformInfoSwitch whose condition is invalid. Default material will be used until this is fixed"), Material ? *(Material->GetName()) : TEXT("Unknown"))
9364   Возвращает nullptr
9367 Вызывает check(FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform))
9369 Объявляет — bool bAllNamesAreNone = true;
9370 Объявляет — bool bCheck = true;
9371 Перебор — for (const FDataDrivenShaderPlatformInfoInput& DDSPIInput : DDSPIPropertyNames)
9373   Если (DDSPIInput.InputName == NAME_None)
9375     Переходит к следующей итерации — continue;
9378   Записывает в bAllNamesAreNone значение false
9379   Объявляет — bool bCheckProperty = FGenericDataDrivenShaderPlatformInfo::PropertyToShaderPlatformFunctionMap[DDSPIInput.InputName.ToString()](ShaderPlatform);
9380   Если (DDSPIInput.PropertyCondition == EDataDrivenShaderPlatformInfoCondition::COND_True)
9382     Обновляет bCheck операцией &= с bCheckProperty
9384   Иначе
9386     Обновляет bCheck операцией &= с !bCheckProperty
9390 Если (bAllNamesAreNone)
9392   Записывает в OutError значение FString::Printf(TEXT("%s is using a DataDrivenShaderPlatformInfoSwitch whose condition is empty. Default material will be used until this is fixed"), Material ? *(Material->GetName()) : TEXT("Unknown"))
9393   Возвращает nullptr
9395 Иначе
9395   Если (bCheck)
9397     Возвращает &InputTrue
9399   Иначе
9401     Возвращает &InputFalse
```

<a id="sym-1335061"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9405 · function

```
int32 UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9405–9416

```
9407 Объявляет — FString Error;
9408 Объявляет — FExpressionInput* EffectiveInput = GetEffectiveInput(Compiler->GetShaderPlatform(), Error);
9410 Если (!EffectiveInput)
9412   Возвращает Compiler->Error(*Error)
9415 Возвращает EffectiveInput->Compile(Compiler)
```

<a id="sym-1335062"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9418 · function

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9418–9421

```
9420 Вызывает OutCaptions.Add(FString("ShaderPlatformInfo Switch"))
```

<a id="sym-1335063"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9423 · function

```
bool UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9423–9426

```
9425 Возвращает true
```

<a id="sym-1335064"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9428 · function

```
FName UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 9428–9465

```
9430 Объявляет — TStringBuilder<128> Condition;
9431 Объявляет — bool bIsFirst = true;
9432 Перебор — for (const FDataDrivenShaderPlatformInfoInput& DDSPIInput : DDSPIPropertyNames)
9434   Если (DDSPIInput.InputName == NAME_None)
9436     Переходит к следующей итерации — continue;
9439   Если (!bIsFirst)
9441     Вызывает Condition.Append(TEXT(" && "))
9444   Если (DDSPIInput.PropertyCondition == EDataDrivenShaderPlatformInfoCondition::COND_False)
9446     Вызывает Condition.Append(TEXT("!"))
9449   Вызывает Condition.Append(DDSPIInput.InputName.ToString())
9450   Записывает в bIsFirst значение false
9453 Объявляет — const FString ConditionString = Condition.ToString();
9454 Объявляет — FString NegateConditionString = TEXT("!(") + ConditionString + TEXT(")");
9456 Если (InputIndex == 0)
9458   Возвращает *ConditionString
9460 Иначе
9460   Если (InputIndex == 1)
9462     Возвращает *NegateConditionString
9464 Возвращает NAME_None
```

<a id="sym-1335065"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9467 · function

```
bool UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9467–9481

```
9469 Вызывает check(OutputIndex == 0)
9470 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
9473   Объявляет — TObjectPtr<class UMaterialExpression> Expression = It->Expression;
9474   Если (Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
9476     Возвращает true
9480 Возвращает false
```

<a id="sym-1335066"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9483 · function

```
void UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9483–9495

```
9485 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, DDSPIPropertyNames))
9487   Если (GraphNode)
9489     Записывает в bContainsInvalidProperty значение IsDataDrivenShaderPlatformInfoSwitchValid(DDSPIPropertyNames, Material)
9490     Вызывает GraphNode->ReconstructNode()
9494 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335067"></a>

## UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9497 · function

```
FSubstrateOperator * UMaterialExpressionDataDrivenShaderPlatformInfoSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 9497–9501

```
9499 Вызывает ThrowSubstrateUnsupportedSwitchNodeError(SubstrateTranslatorData, *GetClass()->GetName())
9500 Возвращает nullptr
```

<a id="sym-1335068"></a>

## IsBindlessEnabledForCompiler

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9510 · function

```
bool IsBindlessEnabledForCompiler(EShaderPlatform ShaderPlatform,EShaderFrequency ShaderFrequency)
```

AST · строки 9510–9520

```
9512 Объявляет — const ERHIBindlessConfiguration BindlessConfiguration = FShaderPlatformConfig::GetBindlessConfiguration(ShaderPlatform);
9513 Выбор ветви — switch (BindlessConfiguration)
9515   Ветка ERHIBindlessConfiguration::All
9515     Возвращает true
9516   Ветка ERHIBindlessConfiguration::Minimal
9516     Возвращает true
9517   Ветка ERHIBindlessConfiguration::RayTracing
9517     Возвращает IsRayTracingShaderFrequency(ShaderFrequency)
9519 Возвращает false
```

<a id="sym-1335069"></a>

## IsBindlessEnabledForCompiler

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9522 · function

```
bool IsBindlessEnabledForCompiler(FMaterialCompiler * Compiler)
```

AST · строки 9522–9525

```
9524 Возвращает IsBindlessEnabledForCompiler(Compiler->GetShaderPlatform(), Compiler->GetCurrentShaderFrequency())
```

<a id="sym-1335070"></a>

## UMaterialExpressionBindlessSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9527 · function

```
int32 UMaterialExpressionBindlessSwitch::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9527–9535

```
9529 Если (IsBindlessEnabledForCompiler(Compiler))
9531   Возвращает Bindless.Compile(Compiler)
9534 Возвращает Default.Compile(Compiler)
```

<a id="sym-1335071"></a>

## UMaterialExpressionBindlessSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9537 · function

```
void UMaterialExpressionBindlessSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9537–9540

```
9539 Вызывает OutCaptions.Add(TEXT("Bindless Switch"))
```

<a id="sym-1335072"></a>

## UMaterialExpressionBindlessSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9542 · function

```
bool UMaterialExpressionBindlessSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9542–9545

```
9544 Возвращает true
```

<a id="sym-1335073"></a>

## UMaterialExpressionBindlessSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9547 · function

```
bool UMaterialExpressionBindlessSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9547–9560

```
9549 Вызывает check(OutputIndex == 0)
9550 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
9553   Если (It->Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
9555     Возвращает true
9559 Возвращает false
```

<a id="sym-1335074"></a>

## UMaterialExpressionBindlessSwitch::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9562 · function

```
void UMaterialExpressionBindlessSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 9562–9565

```
9564 Вызывает ConvertToMultilineToolTip(TEXT("Allows material to define specialized behavior when being rendered with bindless enabled."), 40, OutToolTip)
```

<a id="sym-1335075"></a>

## UMaterialExpressionTextureCollection::UMaterialExpressionTextureCollection

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9572 · function

```
UMaterialExpressionTextureCollection::UMaterialExpressionTextureCollection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9572–9582

```
9573 Инициализирует — : Super(ObjectInitializer)
9575 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9576   Вызывает Outputs.Reset()
9577   Вызывает Outputs.Emplace(TEXT("TextureCollection"))
9578   Вызывает Outputs.Emplace(TEXT("TextureCount"))
9580   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1335076"></a>

## UMaterialExpressionTextureCollection::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9585 · function

```
int32 UMaterialExpressionTextureCollection::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9585–9595

```
9587 Объявляет — const int32 TextureCollectionCodeIndex = Compiler->TextureCollection(TextureCollection);
9589 Если (OutputIndex == 1)
9591   Возвращает Compiler->TextureCollectionCount(TextureCollectionCodeIndex)
9594 Возвращает TextureCollectionCodeIndex
```

<a id="sym-1335077"></a>

## UMaterialExpressionTextureCollection::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9597 · function

```
void UMaterialExpressionTextureCollection::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9597–9600

```
9599 Вызывает OutCaptions.Emplace(TEXT("Texture Collection"))
```

<a id="sym-1335078"></a>

## UMaterialExpressionTextureCollection::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9602 · function

```
EMaterialValueType UMaterialExpressionTextureCollection::GetOutputValueType(int32 OutputIndex)
```

AST · строки 9602–9610

```
9604 Если (OutputIndex == 1)
9606   Возвращает MCT_UInt1
9609 Возвращает MCT_TextureCollection
```

<a id="sym-1335079"></a>

## UMaterialExpressionTextureCollectionParameter::UMaterialExpressionTextureCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9617 · function

```
UMaterialExpressionTextureCollectionParameter::UMaterialExpressionTextureCollectionParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9617–9623

```
9618 Инициализирует — : Super(ObjectInitializer)
9620 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9621   Записывает в bIsParameterExpression значение true
```

<a id="sym-1335080"></a>

## UMaterialExpressionTextureCollectionParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9626 · function

```
int32 UMaterialExpressionTextureCollectionParameter::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9626–9642

```
9628 Объявляет — FString ErrorMessage;
9629 Если (!TextureCollectionIsValid(TextureCollection, ErrorMessage))
9631   Возвращает CompilerError(Compiler, *ErrorMessage)
9634 Объявляет — const int32 TextureCollectionCodeIndex = Compiler->TextureCollectionParameter(ParameterName, TextureCollection);
9636 Если (OutputIndex == 1)
9638   Возвращает Compiler->TextureCollectionCount(TextureCollectionCodeIndex)
9641 Возвращает TextureCollectionCodeIndex
```

<a id="sym-1335081"></a>

## UMaterialExpressionTextureCollectionParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9644 · function

```
void UMaterialExpressionTextureCollectionParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9644–9647

```
9646 Вызывает OutCaptions.Emplace(TEXT("Texture Collection Parameter"))
```

<a id="sym-1335082"></a>

## UMaterialExpressionTextureCollectionParameter::CanRenameNode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9649 · function

```
bool UMaterialExpressionTextureCollectionParameter::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9649–9652

```
9651 Возвращает true
```

<a id="sym-1335083"></a>

## UMaterialExpressionTextureCollectionParameter::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9654 · function

```
FString UMaterialExpressionTextureCollectionParameter::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9654–9657

```
9656 Возвращает ParameterName.ToString()
```

<a id="sym-1335084"></a>

## UMaterialExpressionTextureCollectionParameter::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9659 · function

```
void UMaterialExpressionTextureCollectionParameter::SetEditableName(const FString & NewName)
```

AST · строки 9659–9662

```
9661 Записывает в ParameterName значение *NewName
```

<a id="sym-1335085"></a>

## UMaterialExpressionTextureCollectionParameter::HasAParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9664 · function

```
bool UMaterialExpressionTextureCollectionParameter::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9664–9667

```
9666 Возвращает true
```

<a id="sym-1335086"></a>

## UMaterialExpressionTextureCollectionParameter::GetParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9669 · function

```
FName UMaterialExpressionTextureCollectionParameter::GetParameterName() const
```

AST · строки 9669–9672

```
9671 Возвращает ParameterName
```

<a id="sym-1335087"></a>

## UMaterialExpressionTextureCollectionParameter::SetParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9674 · function

```
void UMaterialExpressionTextureCollectionParameter::SetParameterName(const FName & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9674–9677

```
9676 Записывает в ParameterName значение Name
```

<a id="sym-1335088"></a>

## UMaterialExpressionTextureCollectionParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9679 · function

```
void UMaterialExpressionTextureCollectionParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Передаёт управление ValidateParameterNameInternal с аргументами this, Material, bAllowDuplicateName. Сам вызов записан как отдельная инструкция.

AST · строки 9679–9682

```
9681 Вызывает ValidateParameterNameInternal(this, Material, bAllowDuplicateName)
```

<a id="sym-1335089"></a>

## UMaterialExpressionTextureCollectionParameter::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9684 · function

```
bool UMaterialExpressionTextureCollectionParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 9684–9692

```
9686 Записывает в OutMeta.Value значение TextureCollection
9687 Записывает в OutMeta.Description значение Desc
9688 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
9689 Записывает в OutMeta.Group значение Group
9690 Записывает в OutMeta.SortPriority значение SortPriority
9691 Возвращает true
```

<a id="sym-1335090"></a>

## UMaterialExpressionTextureCollectionParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9694 · function

```
bool UMaterialExpressionTextureCollectionParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 9694–9709

```
9696 Если (Meta.Value.Type == EMaterialParameterType::TextureCollection)
9698   Если (SetParameterValue(Name, Meta.Value.TextureCollection, Flags))
9700     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
9702       Записывает в Group значение Meta.Group
9703       Записывает в SortPriority значение Meta.SortPriority
9705     Возвращает true
9708 Возвращает false
```

<a id="sym-1335091"></a>

## UMaterialExpressionTextureCollectionParameter::TextureCollectionIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9711 · function

```
bool UMaterialExpressionTextureCollectionParameter::TextureCollectionIsValid(UTextureCollection * InTextureCollection,FString & OutMessage)
```

AST · строки 9711–9720

```
9713 Если (!InTextureCollection)
9715   Записывает в OutMessage значение TEXT("Requires valid texture collection")
9716   Возвращает false
9719 Возвращает true
```

<a id="sym-1335092"></a>

## UMaterialExpressionTextureCollectionParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9722 · function

```
bool UMaterialExpressionTextureCollectionParameter::SetParameterValue(const FName & InParameterName,UTextureCollection * InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 9722–9737

```
9724 Если (InParameterName == ParameterName)
9726   Если (TextureCollection != InValue)
9728     Записывает в TextureCollection значение InValue
9729     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
9731       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, TextureCollection))
9734   Возвращает true
9736 Возвращает false
```

<a id="sym-1335093"></a>

## UMaterialExpressionTextureCollectionParameter::GetParameterExpressionId

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9740 · function

```
FGuid & UMaterialExpressionTextureCollectionParameter::GetParameterExpressionId()
```

Границы Ctags · строки 9740–9743

```
9742 Возвращает ExpressionGUID
```

<a id="sym-1335094"></a>

## UMaterialExpressionTextureObjectFromCollection::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9749 · function

```
int32 UMaterialExpressionTextureObjectFromCollection::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9749–9759

```
9751 Объявляет — int32 TextureCollectionCodeIndex = TextureCollection.GetTracedInput().Expression ? TextureCollection.Compile(Compiler) : Compiler->TextureCollection(TextureCollectionObject);
9752 Объявляет — int32 IndexIntoCollectionCodeIndex = CollectionIndex.GetTracedInput().Expression ? CollectionIndex.Compile(Compiler) : Compiler->Constant(ConstCollectionIndex);
9753 Объявляет — int32 TextureFromCollectionCodeIndex = Compiler->TextureFromCollection( TextureCollectionCodeIndex, IndexIntoCollectionCodeIndex, MaterialValueTypeFromTextureCollectionMemberType(TextureType) );
9758 Возвращает TextureFromCollectionCodeIndex
```

<a id="sym-1335095"></a>

## UMaterialExpressionTextureObjectFromCollection::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9761 · function

```
EMaterialValueType UMaterialExpressionTextureObjectFromCollection::GetInputValueType(int32 InputIndex)
```

AST · строки 9761–9769

```
9763 Если (InputIndex == 0)
9765   Возвращает MCT_TextureCollection
9768 Возвращает MCT_UInt1
```

<a id="sym-1335096"></a>

## UMaterialExpressionTextureObjectFromCollection::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9771 · function

```
EMaterialValueType UMaterialExpressionTextureObjectFromCollection::GetOutputValueType(int32 OutputIndex)
```

Возвращает результат MaterialValueTypeFromTextureCollectionMemberType с аргументами TextureType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9771–9774

```
9773 Возвращает MaterialValueTypeFromTextureCollectionMemberType(TextureType)
```

<a id="sym-1335097"></a>

## UMaterialExpressionTextureObjectFromCollection::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9776 · function

```
void UMaterialExpressionTextureObjectFromCollection::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9776–9779

```
9778 Вызывает OutCaptions.Emplace(TEXT("Texture Object From Collection"))
```

<a id="sym-1335098"></a>

## UMaterialExpressionRequiredSamplersSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9784 · function

```
int32 UMaterialExpressionRequiredSamplersSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9784–9797

```
9786 Объявляет — const EShaderPlatform ShaderPlatform = Compiler->GetShaderPlatform();
9787 Вызывает check(FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform))
9788 Объявляет — const bool bCheck = RequiredSamplers <= FDataDrivenShaderPlatformInfo::GetMaxSamplers(ShaderPlatform);
9789 Если (bCheck)
9791   Возвращает InputTrue.Compile(Compiler)
9793 Иначе
9795   Возвращает InputFalse.Compile(Compiler)
```

<a id="sym-1335099"></a>

## UMaterialExpressionRequiredSamplersSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9799 · function

```
void UMaterialExpressionRequiredSamplersSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9799–9802

```
9801 Вызывает OutCaptions.Add(FString("Required Samplers Switch"))
```

<a id="sym-1335100"></a>

## UMaterialExpressionRequiredSamplersSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9804 · function

```
bool UMaterialExpressionRequiredSamplersSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9804–9807

```
9806 Возвращает true
```

<a id="sym-1335101"></a>

## UMaterialExpressionRequiredSamplersSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9809 · function

```
FName UMaterialExpressionRequiredSamplersSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 9809–9820

```
9811 Если (InputIndex == 0)
9813   Возвращает TEXT("Within platform limit")
9815 Иначе
9815   Если (InputIndex == 1)
9817     Возвращает TEXT("Over platform limit")
9819 Возвращает NAME_None
```

<a id="sym-1335102"></a>

## UMaterialExpressionRequiredSamplersSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9822 · function

```
bool UMaterialExpressionRequiredSamplersSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9822–9835

```
9824 Вызывает check(OutputIndex == 0)
9825 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
9828   Если (It->Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
9830     Возвращает true
9834 Возвращает false
```

<a id="sym-1335103"></a>

## UMaterialExpressionShadingPathSwitch::GetShadingPathToCompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9843 · function

```
ERHIShadingPath::Type UMaterialExpressionShadingPathSwitch::GetShadingPathToCompile(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type MaterialQualityLevel)
```

AST · строки 9843–9874

```
9845 Объявляет — ERHIShadingPath::Type ShadingPathToCompile = ERHIShadingPath::Deferred;
9847 Операция — static_assert(int(ERHIShadingPath::Deferred) == 0);
9849 Объявляет — int32 ShadingPathNodeOverride = GetMaterialShadingPathNodeOverride(ShaderPlatform);
9850 Если (ShadingPathNodeOverride != -1)
9852   Записывает в ShadingPathToCompile значение ERHIShadingPath::Type(ShadingPathNodeOverride)
9854 Иначе
9856   Если (GetMaterialSimulateMobileForLowQuality(ShaderPlatform) && (MaterialQualityLevel == EMaterialQualityLevel::Low) && (FeatureLevel > ERHIFeatureLevel::ES3_1))
9860     Записывает в ShadingPathToCompile значение ERHIShadingPath::Mobile
9862   Иначе
9862     Если (IsForwardShadingEnabled(ShaderPlatform))
9864       Записывает в ShadingPathToCompile значение ERHIShadingPath::Forward
9866     Иначе
9866       Если (FeatureLevel < ERHIFeatureLevel::SM5)
9868         Записывает в ShadingPathToCompile значение ERHIShadingPath::Mobile
9872 Вызывает check(ShadingPathToCompile < UE_ARRAY_COUNT(Inputs))
9873 Возвращает ShadingPathToCompile
```

<a id="sym-1335104"></a>

## UMaterialExpressionShadingPathSwitch::GetEffectiveInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9876 · function

```
FExpressionInput * UMaterialExpressionShadingPathSwitch::GetEffectiveInput(class FMaterialCompiler * Compiler)
```

AST · строки 9876–9885

```
9878 Объявляет — ERHIShadingPath::Type ShadingPathToCompile = GetShadingPathToCompile(Compiler->GetShaderPlatform(), Compiler->GetFeatureLevel(), Compiler->GetQualityLevel());
9879 Объявляет — FExpressionInput ShadingPathInput = Inputs[ShadingPathToCompile].GetTracedInput();
9880 Если (ShadingPathInput.Expression)
9882   Возвращает &Inputs[ShadingPathToCompile]
9884 Возвращает &Default
```

<a id="sym-1335105"></a>

## UMaterialExpressionShadingPathSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9887 · function

```
int32 UMaterialExpressionShadingPathSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9887–9898

```
9889 Объявляет — FExpressionInput DefaultTraced = Default.GetTracedInput();
9890 Если (!DefaultTraced.Expression)
9892   Возвращает Compiler->Errorf(TEXT("Shading path switch missing default input"))
9895 Объявляет — FExpressionInput* EffectiveInput = GetEffectiveInput(Compiler);
9896 Вызывает check(EffectiveInput)
9897 Возвращает EffectiveInput->Compile(Compiler)
```

<a id="sym-1335106"></a>

## UMaterialExpressionShadingPathSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9900 · function

```
void UMaterialExpressionShadingPathSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 9900–9903

```
9902 Вызывает OutCaptions.Add(FString("Shading Path Switch"))
```

<a id="sym-1335107"></a>

## UMaterialExpressionShadingPathSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9905 · function

```
FName UMaterialExpressionShadingPathSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 9905–9915

```
9907 Если (InputIndex == 0)
9909   Возвращает TEXT("Default")
9912 Объявляет — FName ShadingPathName;
9913 Вызывает GetShadingPathName((ERHIShadingPath::Type)(InputIndex - 1), ShadingPathName)
9914 Возвращает ShadingPathName
```

<a id="sym-1335108"></a>

## UMaterialExpressionShadingPathSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9917 · function

```
bool UMaterialExpressionShadingPathSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

Результат определяет оператор == для левого операнда InputIndex и правого операнда 0.

AST · строки 9917–9920

```
9919 Возвращает InputIndex == 0
```

<a id="sym-1335109"></a>

## UMaterialExpressionShadingPathSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9922 · function

```
bool UMaterialExpressionShadingPathSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 9922–9935

```
9924 Вызывает check(OutputIndex == 0)
9925 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
9928   Если (It->Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
9930     Возвращает true
9934 Возвращает false
```

<a id="sym-1335110"></a>

## UMaterialExpressionShadingPathSwitch::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9937 · function

```
bool UMaterialExpressionShadingPathSwitch::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 9937–9946

```
9940 Объявляет — bool bResultSubstrateMaterial = Default.GetTracedInput().Expression && Default.GetTracedInput().Expression->IsResultSubstrateMaterial(Default.OutputIndex);
9941 Цикл — for (int i = 0; i < ERHIShadingPath::Num; ++i)
9943   Записывает в bResultSubstrateMaterial значение bResultSubstrateMaterial && Inputs[i].GetTracedInput().Expression && Inputs[i].GetTracedInput().Expression->IsResultSubstrateMaterial(Inputs[i].OutputIndex)
9945 Возвращает bResultSubstrateMaterial
```

<a id="sym-1335111"></a>

## UMaterialExpressionShadingPathSwitch::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9948 · function

```
void UMaterialExpressionShadingPathSwitch::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 9948–9962

```
9951 Если (Default.GetTracedInput().Expression)
9953   Вызывает Default.GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, Default.OutputIndex)
9955 Цикл — for (int i = 0; i < ERHIShadingPath::Num; ++i)
9957   Если (Inputs[i].GetTracedInput().Expression)
9959     Вызывает Inputs[i].GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, Inputs[i].OutputIndex)
```

<a id="sym-1335112"></a>

## UMaterialExpressionShadingPathSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9964 · function

```
FSubstrateOperator * UMaterialExpressionShadingPathSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 9964–9989

```
9966 Объявляет — FExpressionInput DefaultTraced = Default.GetTracedInput();
9967 Если (!DefaultTraced.Expression)
9969   Вызывает SubstrateTranslatorData.Errorf(TEXT("Shading path switch missing default input"))
9970   Возвращает nullptr
9973 Объявляет — FExpressionInput* EffectiveInput = nullptr;
9974 Если (SubstrateTranslatorData.GetCompilerLegacy())
9976   Записывает в EffectiveInput значение GetEffectiveInput(SubstrateTranslatorData.GetCompilerLegacy())
9978 Иначе
9980   Вызывает check(false)
9981   Записывает в EffectiveInput значение &Default
9984 Если (EffectiveInput && EffectiveInput->Expression)
9986   Возвращает EffectiveInput->Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, EffectiveInput->OutputIndex)
9988 Возвращает nullptr
```

<a id="sym-1335113"></a>

## UMaterialExpressionNormalize::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 9996 · function

```
int32 UMaterialExpressionNormalize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 9996–10003

```
9998 Если (!VectorInput.GetTracedInput().Expression)
9999   Возвращает Compiler->Errorf(TEXT("Missing Normalize input"))
10001 Объявляет — int32 V = VectorInput.Compile(Compiler);
10002 Возвращает Compiler->Normalize(V)
```

<a id="sym-1335114"></a>

## UMaterialExpressionTruncateLWC::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10010 · function

```
int32 UMaterialExpressionTruncateLWC::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10010–10019

```
10012 Если (!Input.GetTracedInput().Expression)
10014   Возвращает Compiler->Errorf(TEXT("Missing input"))
10017 Объявляет — int32 CodeIndex = Input.Compile(Compiler);
10018 Возвращает Compiler->TruncateLWC(CodeIndex)
```

<a id="sym-1335115"></a>

## UMaterialExpressionVertexColor::UMaterialExpressionVertexColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10022 · function

```
UMaterialExpressionVertexColor::UMaterialExpressionVertexColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10022–10033

```
10023 Инициализирует — : Super(ObjectInitializer)
10025 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10026   Вызывает Outputs.Reset()
10027   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 1, 0))
10028   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
10029   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 1, 0, 0))
10030   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 1, 0))
10031   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 0, 1))
```

<a id="sym-1335116"></a>

## UMaterialExpressionVertexColor::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10036 · function

```
int32 UMaterialExpressionVertexColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->VertexColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10036–10039

```
10038 Возвращает Compiler->VertexColor()
```

<a id="sym-1335117"></a>

## UMaterialExpressionVertexColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10041 · function

```
void UMaterialExpressionVertexColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10041–10044

```
10043 Вызывает OutCaptions.Add(TEXT("Vertex Color"))
```

<a id="sym-1335118"></a>

## UMaterialExpressionFontSignedDistance::UMaterialExpressionFontSignedDistance

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10047 · function

```
UMaterialExpressionFontSignedDistance::UMaterialExpressionFontSignedDistance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10047–10060

```
10048 Инициализирует — : Super(ObjectInitializer)
10050 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10051   Вызывает Outputs.Reset()
10052   Вызывает Outputs.Add(FExpressionOutput(TEXT("Signed Distance"), 1, 1, 0, 0, 0))
10053   Вызывает Outputs.Add(FExpressionOutput(TEXT("Smooth Signed Distance"), 1, 0, 1, 0, 0))
10054   Вызывает Outputs.Add(FExpressionOutput(TEXT("Pixel Distance Factor"), 1, 0, 0, 1, 0))
10055   Вызывает Outputs.Add(FExpressionOutput(TEXT("Implicit Opacity"), 1, 0, 0, 0, 1))
10057   Записывает в bShowOutputNameOnPin значение true
10058   Записывает в bShowMaskColorsOnPin значение false
```

<a id="sym-1335119"></a>

## UMaterialExpressionFontSignedDistance::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10063 · function

```
void UMaterialExpressionFontSignedDistance::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10063–10066

```
10065 Вызывает OutCaptions.Add(TEXT("Font Signed Distance"))
```

<a id="sym-1335120"></a>

## UMaterialExpressionParticleColor::UMaterialExpressionParticleColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10069 · function

```
UMaterialExpressionParticleColor::UMaterialExpressionParticleColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10069–10083

```
10070 Инициализирует — : Super(ObjectInitializer)
10072 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10073   Вызывает Outputs.Reset()
10074   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
10075   Вызывает Outputs.Add(FExpressionOutput(TEXT("R"), 1, 1, 0, 0, 0))
10076   Вызывает Outputs.Add(FExpressionOutput(TEXT("G"), 1, 0, 1, 0, 0))
10077   Вызывает Outputs.Add(FExpressionOutput(TEXT("B"), 1, 0, 0, 1, 0))
10078   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
10079   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
10081   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1335121"></a>

## UMaterialExpressionParticleColor::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10086 · function

```
int32 UMaterialExpressionParticleColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10086–10089

```
10088 Возвращает Compiler->ParticleColor()
```

<a id="sym-1335122"></a>

## UMaterialExpressionParticleColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10091 · function

```
void UMaterialExpressionParticleColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10091–10094

```
10093 Вызывает OutCaptions.Add(TEXT("Particle Color"))
```

<a id="sym-1335123"></a>

## UMaterialExpressionParticlePositionWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10098 · function

```
int32 UMaterialExpressionParticlePositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticlePosition с аргументами OriginType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10098–10101

```
10100 Возвращает Compiler->ParticlePosition(OriginType)
```

<a id="sym-1335124"></a>

## UMaterialExpressionParticlePositionWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10103 · function

```
void UMaterialExpressionParticlePositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10103–10125

```
10105 Выбор ветви — switch (OriginType)
10107   Ветка EPositionOrigin::Absolute
10109     Вызывает OutCaptions.Add(TEXT("Particle Position (Absolute)"))
10110     Выходит из ближайшего цикла или switch — break;
10113   Ветка EPositionOrigin::CameraRelative
10115     Вызывает OutCaptions.Add(TEXT("Particle Position (Camera Relative)"))
10116     Выходит из ближайшего цикла или switch — break;
10119   Ветка default
10121     Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown position origin type")
10122     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335125"></a>

## UMaterialExpressionParticleRadius::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10129 · function

```
int32 UMaterialExpressionParticleRadius::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10129–10132

```
10131 Возвращает Compiler->ParticleRadius()
```

<a id="sym-1335126"></a>

## UMaterialExpressionParticleRadius::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10134 · function

```
void UMaterialExpressionParticleRadius::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10134–10137

```
10136 Вызывает OutCaptions.Add(TEXT("Particle Radius"))
```

<a id="sym-1335127"></a>

## UMaterialExpressionDynamicParameter::UMaterialExpressionDynamicParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10140 · function

```
UMaterialExpressionDynamicParameter::UMaterialExpressionDynamicParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10140–10162

```
10141 Инициализирует — : Super(ObjectInitializer)
10143 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10144   Записывает в bShowOutputNameOnPin значение true
10145   Записывает в bHidePreviewWindow значение true
10148 Вызывает ParamNames.Add(TEXT("Param1"))
10149 Вызывает ParamNames.Add(TEXT("Param2"))
10150 Вызывает ParamNames.Add(TEXT("Param3"))
10151 Вызывает ParamNames.Add(TEXT("Param4"))
10153 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10154   Вызывает Outputs.Reset()
10155   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
10156   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 1, 0, 0))
10157   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 1, 0))
10158   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 0, 1))
10159   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
10160   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
```

<a id="sym-1335128"></a>

## UMaterialExpressionDynamicParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10165 · function

```
int32 UMaterialExpressionDynamicParameter::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->DynamicParameter с аргументами DefaultValue, ParameterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10165–10168

```
10167 Возвращает Compiler->DynamicParameter(DefaultValue, ParameterIndex)
```

<a id="sym-1335129"></a>

## UMaterialExpressionDynamicParameter::GetOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10170 · function

```
TArray<FExpressionOutput> & UMaterialExpressionDynamicParameter::GetOutputs()
```

Границы Ctags · строки 10170–10177

```
10172 Записывает в Outputs[0].OutputName значение *(ParamNames[0])
10173 Записывает в Outputs[1].OutputName значение *(ParamNames[1])
10174 Записывает в Outputs[2].OutputName значение *(ParamNames[2])
10175 Записывает в Outputs[3].OutputName значение *(ParamNames[3])
10176 Возвращает Outputs
```

<a id="sym-1335130"></a>

## UMaterialExpressionDynamicParameter::GetWidth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10179 · function

```
int32 UMaterialExpressionDynamicParameter::GetWidth() const
```

AST · строки 10179–10182

```
10181 Возвращает ME_STD_THUMBNAIL_SZ+(ME_STD_BORDER*2)
```

<a id="sym-1335131"></a>

## UMaterialExpressionDynamicParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10184 · function

```
void UMaterialExpressionDynamicParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10184–10187

```
10186 Вызывает OutCaptions.Add(TEXT("Dynamic Parameter"))
```

<a id="sym-1335132"></a>

## UMaterialExpressionDynamicParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10189 · function

```
bool UMaterialExpressionDynamicParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 10189–10200

```
10191 Цикл — for( int32 Index=0;Index<ParamNames.Num();Index++ )
10193   Если ( ParamNames[Index].Contains(SearchQuery) )
10195     Возвращает true
10199 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335133"></a>

## UMaterialExpressionDynamicParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10203 · function

```
void UMaterialExpressionDynamicParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10203–10214

```
10205 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
10207 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, ParamNames))
10209   Если (GraphNode)
10211     Вызывает GraphNode->ReconstructNode()
```

<a id="sym-1335134"></a>

## UMaterialExpressionDynamicParameter::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10218 · function

```
void UMaterialExpressionDynamicParameter::PostLoad()
```

AST · строки 10218–10226

```
10220 Вызывает Super::PostLoad()
10222 Если (GetLinkerUEVersion() < VER_UE4_DYNAMIC_PARAMETER_DEFAULT_VALUE)
10224   Записывает в DefaultValue значение FLinearColor::Black
```

<a id="sym-1335135"></a>

## UMaterialExpressionDynamicParameter::UpdateDynamicParameterProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10229 · function

```
void UMaterialExpressionDynamicParameter::UpdateDynamicParameterProperties()
```

AST · строки 10229–10240

```
10231 Вызывает check(Material)
10232 Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
10234   Объявляет — const UMaterialExpressionDynamicParameter* DynParam = Cast<UMaterialExpressionDynamicParameter>(Expression);
10235   Если (CopyDynamicParameterProperties(DynParam))
10237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335136"></a>

## UMaterialExpressionDynamicParameter::CopyDynamicParameterProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10243 · function

```
bool UMaterialExpressionDynamicParameter::CopyDynamicParameterProperties(const UMaterialExpressionDynamicParameter * FromParam)
```

AST · строки 10243–10255

```
10245 Если (FromParam && (FromParam != this) && ParameterIndex == FromParam->ParameterIndex)
10247   Цикл — for (int32 NameIndex = 0; NameIndex < 4; NameIndex++)
10249     Записывает в ParamNames[NameIndex] значение FromParam->ParamNames[NameIndex]
10251   Записывает в DefaultValue значение FromParam->DefaultValue
10252   Возвращает true
10254 Возвращает false
```

<a id="sym-1335137"></a>

## UMaterialExpressionParticleSubUV::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10261 · function

```
int32 UMaterialExpressionParticleSubUV::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10261–10298

```
10264 Объявляет — TObjectPtr<class UTexture> TextureToCompile = Texture;
10265 Объявляет — TEnumAsByte<enum EMaterialSamplerType> SamplerTypeToUse = SamplerType;
10266 Если (TextureObject.GetTracedInput().Expression != nullptr)
10268   Если (UMaterialExpressionTextureObject* TextureObjectParameter = Cast<UMaterialExpressionTextureObject>(TextureObject.GetTracedInput().Expression))
10270     Записывает в TextureToCompile значение TextureObjectParameter->Texture
10271     Записывает в SamplerTypeToUse значение TextureObjectParameter->SamplerType
10273   Иначе
10273     Если (UMaterialExpressionTextureObjectParameter* TextureSampleParameter = Cast<UMaterialExpressionTextureObjectParameter>(TextureObject.GetTracedInput().Expression))
10275       Записывает в TextureToCompile значение TextureSampleParameter->Texture
10276       Записывает в SamplerTypeToUse значение TextureSampleParameter->SamplerType
10280 Если (TextureToCompile)
10282   Объявляет — FString SamplerTypeError;
10283   Если (!MaterialExpressionUtils::VerifySamplerType(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform(), TextureToCompile, SamplerTypeToUse, SamplerTypeError))
10285     Возвращает Compiler->Errorf(TEXT("%s"), *SamplerTypeError)
10287   Объявляет — int32 TextureCodeIndex = Compiler->Texture(TextureToCompile, SamplerTypeToUse);
10288   Если (TextureObject.GetTracedInput().Expression)
10290     Записывает в TextureCodeIndex значение TextureObject.Compile(Compiler)
10292   Возвращает ParticleSubUV(Compiler, TextureCodeIndex, SamplerTypeToUse, CompileMipValue0(Compiler), CompileMipValue1(Compiler), MipValueMode, bBlend)
10294 Иначе
10296   Возвращает Compiler->Errorf(TEXT("Missing ParticleSubUV input texture"))
```

<a id="sym-1335138"></a>

## UMaterialExpressionParticleSubUV::GetWidth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10300 · function

```
int32 UMaterialExpressionParticleSubUV::GetWidth() const
```

AST · строки 10300–10303

```
10302 Возвращает ME_STD_THUMBNAIL_SZ+(ME_STD_BORDER*2)
```

<a id="sym-1335139"></a>

## UMaterialExpressionParticleSubUV::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10305 · function

```
void UMaterialExpressionParticleSubUV::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10305–10308

```
10307 Вызывает OutCaptions.Add(TEXT("Particle SubUV"))
```

<a id="sym-1335140"></a>

## UMaterialExpressionParticleSubUVProperties::UMaterialExpressionParticleSubUVProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10314 · function

```
UMaterialExpressionParticleSubUVProperties::UMaterialExpressionParticleSubUVProperties(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10314–10325

```
10315 Инициализирует — : Super(ObjectInitializer)
10317 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10318   Записывает в bShowOutputNameOnPin значение true
10320   Вызывает Outputs.Reset()
10321   Вызывает Outputs.Add(FExpressionOutput(TEXT("TextureCoordinate0"), 1, 1, 1, 0, 0))
10322   Вызывает Outputs.Add(FExpressionOutput(TEXT("TextureCoordinate1"), 1, 1, 1, 0, 0))
10323   Вызывает Outputs.Add(FExpressionOutput(TEXT("Blend")))
```

<a id="sym-1335141"></a>

## UMaterialExpressionParticleSubUVProperties::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10328 · function

```
int32 UMaterialExpressionParticleSubUVProperties::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleSubUVProperty с аргументами OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10328–10331

```
10330 Возвращает Compiler->ParticleSubUVProperty(OutputIndex)
```

<a id="sym-1335142"></a>

## UMaterialExpressionParticleSubUVProperties::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10333 · function

```
void UMaterialExpressionParticleSubUVProperties::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 10333–10336

```
10335 Вызывает ConvertToMultilineToolTip(TEXT("Provides direct access to properties used to implement particle UV frame animation."), 40, OutToolTip)
```

<a id="sym-1335143"></a>

## UMaterialExpressionParticleSubUVProperties::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10338 · function

```
void UMaterialExpressionParticleSubUVProperties::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10338–10341

```
10340 Вызывает OutCaptions.Add(TEXT("Particle SubUV Properties"))
```

<a id="sym-1335144"></a>

## UMaterialExpressionParticleMacroUV::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10348 · function

```
void UMaterialExpressionParticleMacroUV::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10348–10351

```
10350 Вызывает OutCaptions.Add(TEXT("Particle MacroUV"))
```

<a id="sym-1335145"></a>

## UMaterialExpressionLightVector::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10355 · function

```
int32 UMaterialExpressionLightVector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->LightVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10355–10358

```
10357 Возвращает Compiler->LightVector()
```

<a id="sym-1335146"></a>

## UMaterialExpressionLightVector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10360 · function

```
void UMaterialExpressionLightVector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10360–10363

```
10362 Вызывает OutCaptions.Add(TEXT("Light Vector"))
```

<a id="sym-1335147"></a>

## UMaterialExpressionScreenPosition::UMaterialExpressionScreenPosition

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10366 · function

```
UMaterialExpressionScreenPosition::UMaterialExpressionScreenPosition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10366–10376

```
10367 Инициализирует — : Super(ObjectInitializer)
10369 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10370   Записывает в bShowOutputNameOnPin значение true
10372   Вызывает Outputs.Reset()
10373   Вызывает Outputs.Add(FExpressionOutput(TEXT("ViewportUV")))
10374   Вызывает Outputs.Add(FExpressionOutput(TEXT("PixelPosition")))
```

<a id="sym-1335148"></a>

## UMaterialExpressionScreenPosition::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10379 · function

```
int32 UMaterialExpressionScreenPosition::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10379–10386

```
10381 Если (OutputIndex == 1)
10383   Возвращает Compiler->GetPixelPosition()
10385 Возвращает Compiler->GetViewportUV()
```

<a id="sym-1335149"></a>

## UMaterialExpressionScreenPosition::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10388 · function

```
void UMaterialExpressionScreenPosition::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10388–10391

```
10390 Вызывает OutCaptions.Add(TEXT("ScreenPosition"))
```

<a id="sym-1335150"></a>

## UMaterialExpressionViewProperty::UMaterialExpressionViewProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10394 · function

```
UMaterialExpressionViewProperty::UMaterialExpressionViewProperty(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10394–10404

```
10395 Инициализирует — : Super(ObjectInitializer)
10397 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10398   Записывает в bShowOutputNameOnPin значение true
10400   Вызывает Outputs.Reset()
10401   Вызывает Outputs.Add(FExpressionOutput(TEXT("Property")))
10402   Вызывает Outputs.Add(FExpressionOutput(TEXT("InvProperty")))
```

<a id="sym-1335151"></a>

## UMaterialExpressionViewProperty::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10407 · function

```
int32 UMaterialExpressionViewProperty::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10407–10424

```
10412 Если (Property == MEVP_BufferSize)
10414   Возвращает Compiler->ViewProperty(MEVP_ViewSize, OutputIndex == 1)
10416 Иначе
10416   Если (Property == MEVP_ViewportOffset)
10420     Возвращает Compiler->Constant2(0.0f, 0.0f)
10423 Возвращает Compiler->ViewProperty(Property, OutputIndex == 1)
```

<a id="sym-1335152"></a>

## UMaterialExpressionViewProperty::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10426 · function

```
void UMaterialExpressionViewProperty::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10426–10432

```
10428 Объявляет — const UEnum* ViewPropertyEnum = StaticEnum<EMaterialExposedViewProperty>();
10429 Вызывает check(ViewPropertyEnum)
10431 Вызывает OutCaptions.Add(ViewPropertyEnum->GetDisplayNameTextByValue(Property).ToString())
```

<a id="sym-1335153"></a>

## UMaterialExpressionViewSize::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10436 · function

```
int32 UMaterialExpressionViewSize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ViewProperty с аргументами MEVP_ViewSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10436–10439

```
10438 Возвращает Compiler->ViewProperty(MEVP_ViewSize)
```

<a id="sym-1335154"></a>

## UMaterialExpressionViewSize::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10441 · function

```
void UMaterialExpressionViewSize::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10441–10444

```
10443 Вызывает OutCaptions.Add(TEXT("ViewSize"))
```

<a id="sym-1335155"></a>

## UMaterialExpressionIsOrthographic::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10448 · function

```
void UMaterialExpressionIsOrthographic::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10448–10451

```
10450 Вызывает OutCaptions.Add(TEXT("IsOrthographic"))
```

<a id="sym-1335156"></a>

## UMaterialExpressionDeltaTime::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10455 · function

```
void UMaterialExpressionDeltaTime::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10455–10458

```
10457 Вызывает OutCaptions.Add(TEXT("DeltaTime"))
```

<a id="sym-1335157"></a>

## UMaterialExpressionSceneTexelSize::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10462 · function

```
int32 UMaterialExpressionSceneTexelSize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ViewProperty с аргументами MEVP_ViewSize, /* InvProperty = */ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10462–10467

```
10466 Возвращает Compiler->ViewProperty(MEVP_ViewSize, /* InvProperty = */ true)
```

<a id="sym-1335158"></a>

## UMaterialExpressionSceneTexelSize::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10469 · function

```
void UMaterialExpressionSceneTexelSize::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10469–10472

```
10471 Вызывает OutCaptions.Add(TEXT("SceneTexelSize"))
```

<a id="sym-1335159"></a>

## UMaterialExpressionSquareRoot::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10476 · function

```
int32 UMaterialExpressionSquareRoot::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10476–10483

```
10478 Если (!Input.GetTracedInput().Expression)
10480   Возвращает Compiler->Errorf(TEXT("Missing square root input"))
10482 Возвращает Compiler->SquareRoot(Input.Compile(Compiler))
```

<a id="sym-1335160"></a>

## UMaterialExpressionSquareRoot::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10485 · function

```
void UMaterialExpressionSquareRoot::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10485–10488

```
10487 Вызывает OutCaptions.Add(TEXT("Sqrt"))
```

<a id="sym-1335161"></a>

## UMaterialExpressionSRGBColorToWorkingColorSpace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10492 · function

```
int32 UMaterialExpressionSRGBColorToWorkingColorSpace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10492–10520

```
10494 Если (!Input.GetTracedInput().Expression)
10496   Возвращает Compiler->Errorf(TEXT("Missing sRGBColorToWorkingColorSpace input"))
10499 Объявляет — int32 Color = Input.Compile(Compiler);
10500 Объявляет — int32 Result = Color;
10502 Если (!UE::Color::FColorSpace::GetWorking().IsSRGB())
10504   Объявляет — const UE::Color::FColorSpaceTransform& Transform = UE::Color::FColorSpaceTransform::GetSRGBToWorkingColorSpace();
10506   Объявляет — const int32 R = Compiler->Dot(Color, Compiler->Constant3((float)Transform.M[0][0], (float)Transform.M[1][0], (float)Transform.M[2][0]));
10507   Объявляет — const int32 G = Compiler->Dot(Color, Compiler->Constant3((float)Transform.M[0][1], (float)Transform.M[1][1], (float)Transform.M[2][1]));
10508   Объявляет — const int32 B = Compiler->Dot(Color, Compiler->Constant3((float)Transform.M[0][2], (float)Transform.M[1][2], (float)Transform.M[2][2]));
10509   Записывает в Result значение Compiler->AppendVector(Compiler->AppendVector(R, G), B)
10511   Объявляет — EMaterialValueType VectorType = Compiler->GetParameterType(Color);
10512   Если (VectorType & MCT_Float4 || VectorType == MCT_LWCVector4)
10515     Записывает в Result значение Compiler->AppendVector(Result, Compiler->ComponentMask(Color, false, false, false, true))
10519 Возвращает Result
```

<a id="sym-1335162"></a>

## UMaterialExpressionSRGBColorToWorkingColorSpace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10522 · function

```
void UMaterialExpressionSRGBColorToWorkingColorSpace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10522–10525

```
10524 Вызывает OutCaptions.Add(TEXT("sRGBColorToWorkingColorSpace"))
```

<a id="sym-1335163"></a>

## UMaterialExpressionPixelDepth::UMaterialExpressionPixelDepth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10531 · function

```
UMaterialExpressionPixelDepth::UMaterialExpressionPixelDepth(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10531–10538

```
10532 Инициализирует — : Super(ObjectInitializer)
10534 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10535   Вызывает Outputs.Reset()
10536   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
```

<a id="sym-1335164"></a>

## UMaterialExpressionPixelDepth::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10541 · function

```
int32 UMaterialExpressionPixelDepth::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10541–10547

```
10545 Объявляет — int32 Result = Compiler->PixelDepth();
10546 Возвращает Result
```

<a id="sym-1335165"></a>

## UMaterialExpressionPixelDepth::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10549 · function

```
void UMaterialExpressionPixelDepth::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10549–10552

```
10551 Вызывает OutCaptions.Add(TEXT("PixelDepth"))
```

<a id="sym-1335166"></a>

## UMaterialExpressionSceneDepth::UMaterialExpressionSceneDepth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10558 · function

```
UMaterialExpressionSceneDepth::UMaterialExpressionSceneDepth(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10558–10565

```
10559 Инициализирует — : Super(ObjectInitializer)
10561 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10562   Вызывает Outputs.Reset()
10563   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
```

<a id="sym-1335167"></a>

## UMaterialExpressionSceneDepth::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10567 · function

```
void UMaterialExpressionSceneDepth::PostLoad()
```

AST · строки 10567–10577

```
10569 Вызывает Super::PostLoad()
10571 Если (GetLinkerUEVersion() < VER_UE4_REFACTOR_MATERIAL_EXPRESSION_SCENECOLOR_AND_SCENEDEPTH_INPUTS)
10574   Записывает в InputMode значение EMaterialSceneAttributeInputMode::Coordinates
10575   Записывает в Input значение Coordinates_DEPRECATED
```

<a id="sym-1335168"></a>

## UMaterialExpressionSceneDepth::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10580 · function

```
int32 UMaterialExpressionSceneDepth::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10580–10608

```
10582 Объявляет — int32 OffsetIndex = INDEX_NONE;
10583 Объявляет — int32 CoordinateIndex = INDEX_NONE;
10584 Объявляет — bool bUseOffset = false;
10586 Если (InputMode == EMaterialSceneAttributeInputMode::OffsetFraction)
10588   Если (Input.GetTracedInput().Expression)
10590     Записывает в OffsetIndex значение Input.Compile(Compiler)
10592   Иначе
10594     Записывает в OffsetIndex значение Compiler->Constant2(ConstInput.X, ConstInput.Y)
10596   Записывает в bUseOffset значение true
10598 Иначе
10598   Если (InputMode == EMaterialSceneAttributeInputMode::Coordinates)
10600     Если (Input.GetTracedInput().Expression)
10602       Записывает в CoordinateIndex значение Input.Compile(Compiler)
10606 Объявляет — int32 Result = Compiler->SceneDepth(OffsetIndex, CoordinateIndex, bUseOffset);
10607 Возвращает Result
```

<a id="sym-1335169"></a>

## UMaterialExpressionSceneDepth::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10610 · function

```
void UMaterialExpressionSceneDepth::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10610–10613

```
10612 Вызывает OutCaptions.Add(TEXT("Scene Depth"))
```

<a id="sym-1335170"></a>

## UMaterialExpressionSceneDepth::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10615 · function

```
FName UMaterialExpressionSceneDepth::GetInputName(int32 InputIndex) const
```

AST · строки 10615–10625

```
10617 Если (InputIndex == 0)
10620   Объявляет — FByteProperty* InputModeProperty = FindFProperty<FByteProperty>( UMaterialExpressionSceneDepth::StaticClass(), "InputMode" );
10622   Возвращает *InputModeProperty->Enum->GetNameStringByValue((int64)InputMode.GetValue())
10624 Возвращает NAME_None
```

<a id="sym-1335171"></a>

## UMaterialExpressionSceneTexture::UMaterialExpressionSceneTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10633 · function

```
UMaterialExpressionSceneTexture::UMaterialExpressionSceneTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10633–10646

```
10634 Инициализирует — : Super(ObjectInitializer)
10636 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10637   Записывает в bShowOutputNameOnPin значение true
10640 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10641   Вызывает Outputs.Reset()
10642   Вызывает Outputs.Add(FExpressionOutput(TEXT("Color"), 1, 1, 1, 1, 1))
10643   Вызывает Outputs.Add(FExpressionOutput(TEXT("Size")))
10644   Вызывает Outputs.Add(FExpressionOutput(TEXT("InvSize")))
```

<a id="sym-1335172"></a>

## UMaterialExpressionSceneTexture::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10649 · function

```
int32 UMaterialExpressionSceneTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10649–10674

```
10651 Объявляет — int32 ViewportUV = INDEX_NONE;
10653 Если (Coordinates.GetTracedInput().Expression)
10655   Записывает в ViewportUV значение Coordinates.Compile(Compiler)
10658 Если (OutputIndex == 0 || OutputIndex == 3)
10666   Возвращает Compiler->SceneTextureLookup(ViewportUV, SceneTextureId, bFiltered, /*bClamped=*/ false, /*bUnused=*/ OutputIndex == 3)
10668 Иначе
10668   Если (OutputIndex == 1 || OutputIndex == 2)
10670     Возвращает Compiler->GetSceneTextureViewSize(SceneTextureId, /* InvProperty = */ OutputIndex == 2)
10673 Возвращает Compiler->Errorf(TEXT("Invalid input parameter"))
```

<a id="sym-1335173"></a>

## UMaterialExpressionSceneTexture::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10676 · function

```
void UMaterialExpressionSceneTexture::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10676–10685

```
10678 Объявляет — UEnum* Enum = StaticEnum<ESceneTextureId>();
10680 Вызывает check(Enum)
10682 Объявляет — FString Name = Enum->GetDisplayNameTextByValue(SceneTextureId).ToString();
10684 Вызывает OutCaptions.Add(FString("SceneTexture:") + Name)
```

<a id="sym-1335174"></a>

## UMaterialExpressionUserSceneTexture::UMaterialExpressionUserSceneTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10691 · function

```
UMaterialExpressionUserSceneTexture::UMaterialExpressionUserSceneTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10691–10704

```
10692 Инициализирует — : Super(ObjectInitializer)
10694 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10695   Записывает в bShowOutputNameOnPin значение true
10698 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10699   Вызывает Outputs.Reset()
10700   Вызывает Outputs.Add(FExpressionOutput(TEXT("Color"), 1, 1, 1, 1, 1))
10701   Вызывает Outputs.Add(FExpressionOutput(TEXT("Size")))
10702   Вызывает Outputs.Add(FExpressionOutput(TEXT("InvSize")))
```

<a id="sym-1335175"></a>

## UMaterialExpressionUserSceneTexture::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10707 · function

```
int32 UMaterialExpressionUserSceneTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10707–10739

```
10709 Если (UserSceneTexture.IsNone())
10711   Возвращает Compiler->Errorf(TEXT("UserSceneTexture missing name -- value must be set to something other than None"))
10714 Объявляет — int32 SceneTextureId = Compiler->FindOrAddUserSceneTexture(UserSceneTexture);
10715 Если (SceneTextureId == INDEX_NONE)
10717   Возвращает Compiler->Errorf(TEXT("Too many unique UserSceneTexture inputs in the post process material -- max allowed is %d"), kPostProcessMaterialInputCountMax)
10720 Объявляет — int32 ViewportUV = INDEX_NONE;
10722 Если (Coordinates.GetTracedInput().Expression)
10724   Записывает в ViewportUV значение Coordinates.Compile(Compiler)
10727 Если (OutputIndex == 0 || OutputIndex == 3)
10731   Возвращает Compiler->SceneTextureLookup(ViewportUV, SceneTextureId, bFiltered, bClamped, /*bUnused=*/ OutputIndex == 3)
10733 Иначе
10733   Если (OutputIndex == 1 || OutputIndex == 2)
10735     Возвращает Compiler->GetSceneTextureViewSize(SceneTextureId, /* InvProperty = */ OutputIndex == 2)
10738 Возвращает Compiler->Errorf(TEXT("Invalid input parameter"))
```

<a id="sym-1335176"></a>

## UMaterialExpressionUserSceneTexture::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10741 · function

```
void UMaterialExpressionUserSceneTexture::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10741–10744

```
10743 Вызывает OutCaptions.Add(FString("UserSceneTexture:") + UserSceneTexture.ToString())
```

<a id="sym-1335177"></a>

## UMaterialExpressionSceneColor::UMaterialExpressionSceneColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10750 · function

```
UMaterialExpressionSceneColor::UMaterialExpressionSceneColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10750–10760

```
10751 Инициализирует — : Super(ObjectInitializer)
10753 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10754   Записывает в bShowOutputNameOnPin значение true
10757 Вызывает Outputs.Reset()
10758 Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
10759 Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
```

<a id="sym-1335178"></a>

## UMaterialExpressionSceneColor::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10762 · function

```
void UMaterialExpressionSceneColor::PostLoad()
```

AST · строки 10762–10772

```
10764 Вызывает Super::PostLoad()
10766 Если (GetLinkerUEVersion() < VER_UE4_REFACTOR_MATERIAL_EXPRESSION_SCENECOLOR_AND_SCENEDEPTH_INPUTS)
10769   Записывает в InputMode значение EMaterialSceneAttributeInputMode::OffsetFraction
10770   Записывает в Input значение OffsetFraction_DEPRECATED
```

<a id="sym-1335179"></a>

## UMaterialExpressionSceneColor::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10775 · function

```
int32 UMaterialExpressionSceneColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10775–10805

```
10777 Объявляет — int32 OffsetIndex = INDEX_NONE;
10778 Объявляет — int32 CoordinateIndex = INDEX_NONE;
10779 Объявляет — bool bUseOffset = false;
10782 Если (InputMode == EMaterialSceneAttributeInputMode::OffsetFraction)
10784   Если (Input.GetTracedInput().Expression)
10786     Записывает в OffsetIndex значение Input.Compile(Compiler)
10788   Иначе
10790     Записывает в OffsetIndex значение Compiler->Constant2(ConstInput.X, ConstInput.Y)
10793   Записывает в bUseOffset значение true
10795 Иначе
10795   Если (InputMode == EMaterialSceneAttributeInputMode::Coordinates)
10797     Если (Input.GetTracedInput().Expression)
10799       Записывает в CoordinateIndex значение Input.Compile(Compiler)
10803 Объявляет — int32 Result = Compiler->SceneColor(OffsetIndex, CoordinateIndex, bUseOffset);
10804 Возвращает Result
```

<a id="sym-1335180"></a>

## UMaterialExpressionSceneColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10807 · function

```
void UMaterialExpressionSceneColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10807–10810

```
10809 Вызывает OutCaptions.Add(TEXT("Scene Color"))
```

<a id="sym-1335181"></a>

## UMaterialExpressionDBufferTexture::UMaterialExpressionDBufferTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10816 · function

```
UMaterialExpressionDBufferTexture::UMaterialExpressionDBufferTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10816–10829

```
10817 Инициализирует — : Super(ObjectInitializer)
10819 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10820   Записывает в bShowOutputNameOnPin значение true
10823 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10824   Вызывает Outputs.Reset()
10825   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
10826   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
10827   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
```

<a id="sym-1335182"></a>

## UMaterialExpressionDBufferTexture::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10832 · function

```
int32 UMaterialExpressionDBufferTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10832–10842

```
10834 Объявляет — int32 ViewportUV = INDEX_NONE;
10836 Если (Coordinates.GetTracedInput().Expression)
10838   Записывает в ViewportUV значение Coordinates.Compile(Compiler)
10841 Возвращает Compiler->DBufferTextureLookup(ViewportUV, DBufferTextureId)
```

<a id="sym-1335183"></a>

## UMaterialExpressionDBufferTexture::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10844 · function

```
void UMaterialExpressionDBufferTexture::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10844–10851

```
10846 Объявляет — UEnum* Enum = StaticEnum<EDBufferTextureId>();
10847 Вызывает check(Enum)
10849 Объявляет — FString Name = Enum->GetDisplayNameTextByValue(DBufferTextureId).ToString();
10850 Вызывает OutCaptions.Add(Name)
```

<a id="sym-1335184"></a>

## UMaterialExpressionPower::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10853 · function

```
int32 UMaterialExpressionPower::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10853–10866

```
10855 Если (!Base.GetTracedInput().Expression)
10857   Возвращает Compiler->Errorf(TEXT("Missing Power Base input"))
10860 Объявляет — int32 Arg1 = Base.Compile(Compiler);
10861 Объявляет — int32 Arg2 = Exponent.GetTracedInput().Expression ? Exponent.Compile(Compiler) : Compiler->Constant(ConstExponent);
10862 Возвращает Compiler->Power( Arg1, Arg2 )
```

<a id="sym-1335185"></a>

## UMaterialExpressionPower::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10868 · function

```
void UMaterialExpressionPower::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10868–10871

```
10870 Вызывает OutCaptions.Add(TEXT("Power"))
```

<a id="sym-1335186"></a>

## UMaterialExpressionPower::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10873 · function

```
void UMaterialExpressionPower::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 10873–10876

```
10875 Вызывает ConvertToMultilineToolTip(TEXT("Returns the Base value raised to the power of Exponent. Base value must be positive, values less than 0 will be clamped."), 40, OutToolTip)
```

<a id="sym-1335187"></a>

## UMaterialExpressionLength::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10880 · function

```
int32 UMaterialExpressionLength::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10880–10895

```
10882 Если (!Input.GetTracedInput().Expression)
10884   Возвращает Compiler->Errorf(TEXT("Missing Length input"))
10887 Объявляет — int32 Index = Input.Compile(Compiler);
10888 Если (Compiler->GetType(Index) == MCT_Float)
10891   Возвращает Compiler->Abs(Index)
10894 Возвращает Compiler->Length(Index)
```

<a id="sym-1335188"></a>

## UMaterialExpressionLength::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10897 · function

```
void UMaterialExpressionLength::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10897–10900

```
10899 Вызывает OutCaptions.Add(TEXT("Length"))
```

<a id="sym-1335189"></a>

## UMaterialExpressionLength::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10902 · function

```
void UMaterialExpressionLength::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 10902–10905

```
10904 Вызывает ConvertToMultilineToolTip(TEXT("Returns the length of input."), 40, OutToolTip)
```

<a id="sym-1335190"></a>

## UMaterialExpressionHsvToRgb::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10909 · function

```
int32 UMaterialExpressionHsvToRgb::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10909–10926

```
10911 Если (!Input.GetTracedInput().Expression)
10913   Возвращает Compiler->Errorf(TEXT("Missing HSVToRGB input"))
10916 Объявляет — int32 InputIndex = Input.Compile(Compiler);
10917 Объявляет — EMaterialValueType InputType = Compiler->GetType(InputIndex);
10918 Если (InputType != EMaterialValueType::MCT_Float3 && InputType != EMaterialValueType::MCT_Float4)
10920   Возвращает InputIndex
10923 Объявляет — int32 Result = Compiler->HsvToRgb(InputIndex);
10925 Возвращает Result
```

<a id="sym-1335191"></a>

## UMaterialExpressionHsvToRgb::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10928 · function

```
void UMaterialExpressionHsvToRgb::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10928–10931

```
10930 Вызывает OutCaptions.Add(TEXT("HSVToRGB"))
```

<a id="sym-1335192"></a>

## UMaterialExpressionHsvToRgb::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10933 · function

```
void UMaterialExpressionHsvToRgb::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 10933–10936

```
10935 Вызывает ConvertToMultilineToolTip(TEXT("Convert an incoming color from HSV to RGB space."), 40, OutToolTip)
```

<a id="sym-1335193"></a>

## UMaterialExpressionRgbToHsv::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10940 · function

```
int32 UMaterialExpressionRgbToHsv::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10940–10957

```
10942 Если (!Input.GetTracedInput().Expression)
10944   Возвращает Compiler->Errorf(TEXT("Missing RGBToHSV input"))
10947 Объявляет — int32 InputIndex = Input.Compile(Compiler);
10948 Объявляет — EMaterialValueType InputType = Compiler->GetType(InputIndex);
10949 Если (InputType != EMaterialValueType::MCT_Float3 && InputType != EMaterialValueType::MCT_Float4)
10951   Возвращает InputIndex
10954 Объявляет — int32 Result = Compiler->RgbToHsv(InputIndex);
10956 Возвращает Result
```

<a id="sym-1335194"></a>

## UMaterialExpressionRgbToHsv::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10959 · function

```
void UMaterialExpressionRgbToHsv::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10959–10962

```
10961 Вызывает OutCaptions.Add(TEXT("RGBToHSV"))
```

<a id="sym-1335195"></a>

## UMaterialExpressionRgbToHsv::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10964 · function

```
void UMaterialExpressionRgbToHsv::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 10964–10967

```
10966 Вызывает ConvertToMultilineToolTip(TEXT("Convert an incoming color from RGB to HSV space."), 40, OutToolTip)
```

<a id="sym-1335196"></a>

## UMaterialExpressionExponential::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10971 · function

```
int32 UMaterialExpressionExponential::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10971–10979

```
10973 Если (!Input.GetTracedInput().Expression)
10975   Возвращает Compiler->Errorf(TEXT("Missing Exp input"))
10978 Возвращает Compiler->Exponential(Input.Compile(Compiler))
```

<a id="sym-1335197"></a>

## UMaterialExpressionExponential::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10981 · function

```
void UMaterialExpressionExponential::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 10981–10984

```
10983 Вызывает OutCaptions.Add(TEXT("Exp"))
```

<a id="sym-1335198"></a>

## UMaterialExpressionExponential::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10986 · function

```
void UMaterialExpressionExponential::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 10986–10989

```
10988 Вызывает ConvertToMultilineToolTip(TEXT("Returns the base-e exponential, or e^x, of the input."), 40, OutToolTip)
```

<a id="sym-1335199"></a>

## UMaterialExpressionExponential2::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 10993 · function

```
int32 UMaterialExpressionExponential2::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 10993–11001

```
10995 Если (!Input.GetTracedInput().Expression)
10997   Возвращает Compiler->Errorf(TEXT("Missing Exp2 input"))
11000 Возвращает Compiler->Exponential2(Input.Compile(Compiler))
```

<a id="sym-1335200"></a>

## UMaterialExpressionExponential2::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11003 · function

```
void UMaterialExpressionExponential2::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11003–11006

```
11005 Вызывает OutCaptions.Add(TEXT("Exp2"))
```

<a id="sym-1335201"></a>

## UMaterialExpressionExponential2::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11008 · function

```
void UMaterialExpressionExponential2::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 11008–11011

```
11010 Вызывает ConvertToMultilineToolTip(TEXT("Returns the base 2 exponential, or 2^x, of the input."), 40, OutToolTip)
```

<a id="sym-1335202"></a>

## UMaterialExpressionLogarithm::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11015 · function

```
int32 UMaterialExpressionLogarithm::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11015–11023

```
11017 Если (!Input.GetTracedInput().Expression)
11019   Возвращает Compiler->Errorf(TEXT("Missing Log input"))
11022 Возвращает Compiler->Logarithm(Input.Compile(Compiler))
```

<a id="sym-1335203"></a>

## UMaterialExpressionLogarithm::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11025 · function

```
void UMaterialExpressionLogarithm::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11025–11028

```
11027 Вызывает OutCaptions.Add(TEXT("Log"))
```

<a id="sym-1335204"></a>

## UMaterialExpressionLogarithm::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11030 · function

```
void UMaterialExpressionLogarithm::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 11030–11033

```
11032 Вызывает ConvertToMultilineToolTip(TEXT("Returns the base-e logarithm, or natural logarithm, of the input. Input should be greater than 0."), 40, OutToolTip)
```

<a id="sym-1335205"></a>

## UMaterialExpressionLogarithm2::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11037 · function

```
int32 UMaterialExpressionLogarithm2::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11037–11045

```
11039 Если (!X.GetTracedInput().Expression)
11041   Возвращает Compiler->Errorf(TEXT("Missing Log2 X input"))
11044 Возвращает Compiler->Logarithm2(X.Compile(Compiler))
```

<a id="sym-1335206"></a>

## UMaterialExpressionLogarithm2::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11047 · function

```
void UMaterialExpressionLogarithm2::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11047–11050

```
11049 Вызывает OutCaptions.Add(TEXT("Log2"))
```

<a id="sym-1335207"></a>

## UMaterialExpressionLogarithm2::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11052 · function

```
void UMaterialExpressionLogarithm2::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 11052–11055

```
11054 Вызывает ConvertToMultilineToolTip(TEXT("Returns the base-2 logarithm of the input. Input should be greater than 0."), 40, OutToolTip)
```

<a id="sym-1335208"></a>

## UMaterialExpressionLogarithm10::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11059 · function

```
int32 UMaterialExpressionLogarithm10::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11059–11067

```
11061 Если (!X.GetTracedInput().Expression)
11063   Возвращает Compiler->Errorf(TEXT("Missing Log10 X input"))
11066 Возвращает Compiler->Logarithm10(X.Compile(Compiler))
```

<a id="sym-1335209"></a>

## UMaterialExpressionLogarithm10::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11069 · function

```
void UMaterialExpressionLogarithm10::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11069–11072

```
11071 Вызывает OutCaptions.Add(TEXT("Log10"))
```

<a id="sym-1335210"></a>

## UMaterialExpressionLogarithm10::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11074 · function

```
void UMaterialExpressionLogarithm10::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 11074–11077

```
11076 Вызывает ConvertToMultilineToolTip(TEXT("Returns the base-10 logarithm of the input. Input should be greater than 0."), 40, OutToolTip)
```

<a id="sym-1335211"></a>

## UMaterialExpressionSceneColor::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11079 · function

```
FName UMaterialExpressionSceneColor::GetInputName(int32 InputIndex) const
```

AST · строки 11079–11089

```
11081 Если (InputIndex == 0)
11084   Объявляет — FByteProperty* InputModeProperty = FindFProperty<FByteProperty>( UMaterialExpressionSceneColor::StaticClass(), "InputMode" );
11086   Возвращает *InputModeProperty->Enum->GetNameStringByValue((int64)InputMode.GetValue())
11088 Возвращает NAME_None
```

<a id="sym-1335212"></a>

## UMaterialExpressionIf::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11091 · function

```
int32 UMaterialExpressionIf::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11091–11135

```
11093 Если (!A.GetTracedInput().Expression)
11095   Возвращает Compiler->Errorf(TEXT("Missing If A input"))
11097 Если (!AGreaterThanB.GetTracedInput().Expression)
11099   Возвращает Compiler->Errorf(TEXT("Missing If AGreaterThanB input"))
11101 Если (!ALessThanB.GetTracedInput().Expression)
11103   Возвращает Compiler->Errorf(TEXT("Missing If ALessThanB input"))
11106 Объявляет — int32 CompiledA = A.Compile(Compiler);
11107 Объявляет — int32 CompiledB = B.GetTracedInput().Expression ? B.Compile(Compiler) : Compiler->Constant(ConstB);
11109 Если (!IsPrimitiveType(Compiler->GetType(CompiledA)))
11111   Возвращает Compiler->Errorf(TEXT("If input A must be a primitive type."))
11114 Если (!IsPrimitiveType(Compiler->GetType(CompiledB)))
11116   Возвращает Compiler->Errorf(TEXT("If input B must be a primitive type."))
11119 Объявляет — int32 Arg3 = AGreaterThanB.Compile(Compiler);
11120 Объявляет — int32 Arg4 = AEqualsB.GetTracedInput().Expression ? AEqualsB.Compile(Compiler) : INDEX_NONE;
11121 Объявляет — int32 Arg5 = ALessThanB.Compile(Compiler);
11122 Объявляет — int32 ThresholdArg = Compiler->Constant(EqualsThreshold);
11124 Если (Arg3 == INDEX_NONE)
11126   Возвращает Compiler->Errorf(TEXT("Failed to compile AGreaterThanB input."))
11129 Если (Arg5 == INDEX_NONE)
11131   Возвращает Compiler->Errorf(TEXT("Failed to compile ALessThanB input."))
11134 Возвращает Compiler->If(CompiledA,CompiledB,Arg3,Arg4,Arg5,ThresholdArg)
```

<a id="sym-1335213"></a>

## UMaterialExpressionIf::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11137 · function

```
void UMaterialExpressionIf::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11137–11140

```
11139 Вызывает OutCaptions.Add(TEXT("If"))
```

<a id="sym-1335214"></a>

## UMaterialExpressionIf::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11142 · function

```
EMaterialValueType UMaterialExpressionIf::GetInputValueType(int32 InputIndex)
```

AST · строки 11142–11151

```
11145 Если (InputIndex == 0 || InputIndex == 1)
11147   Возвращает static_cast<EMaterialValueType>(MCT_MaterialAttributes | MCT_Numeric | MCT_ShadingModel | MCT_StaticBool | MCT_Bool)
11150 Возвращает MCT_Unknown
```

<a id="sym-1335215"></a>

## UMaterialExpressionIf::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11153 · function

```
bool UMaterialExpressionIf::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 11153–11166

```
11155 Если ((AGreaterThanB.GetTracedInput().Expression && AGreaterThanB.Expression->IsResultMaterialAttributes(AGreaterThanB.OutputIndex)) && (!AEqualsB.GetTracedInput().Expression || AEqualsB.Expression->IsResultMaterialAttributes(AEqualsB.OutputIndex)) && (ALessThanB.GetTracedInput().Expression && ALessThanB.Expression->IsResultMaterialAttributes(ALessThanB.OutputIndex)) )
11160   Возвращает true
11162 Иначе
11164   Возвращает false
```

<a id="sym-1335216"></a>

## UMaterialExpressionOneMinus::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11170 · function

```
int32 UMaterialExpressionOneMinus::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11170–11177

```
11172 Если (!Input.GetTracedInput().Expression)
11174   Возвращает Compiler->Errorf(TEXT("Missing 1-x input"))
11176 Возвращает Compiler->Sub(Compiler->Constant(1.0f),Input.Compile(Compiler))
```

<a id="sym-1335217"></a>

## UMaterialExpressionOneMinus::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11179 · function

```
void UMaterialExpressionOneMinus::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11179–11182

```
11181 Вызывает OutCaptions.Add(TEXT("1-x"))
```

<a id="sym-1335218"></a>

## UMaterialExpressionAbs::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11186 · function

```
int32 UMaterialExpressionAbs::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11186–11203

```
11188 Объявляет — int32 Result=INDEX_NONE;
11190 Если ( !Input.GetTracedInput().Expression )
11193   Записывает в Result значение Compiler->Errorf( TEXT("Missing Abs input") )
11195 Иначе
11199   Записывает в Result значение Compiler->Abs( Input.Compile(Compiler) )
11202 Возвращает Result
```

<a id="sym-1335219"></a>

## UMaterialExpressionAbs::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11205 · function

```
void UMaterialExpressionAbs::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11205–11208

```
11207 Вызывает OutCaptions.Add(TEXT("Abs"))
```

<a id="sym-1335220"></a>

## UMaterialExpressionTransform::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11216 · function

```
int32 UMaterialExpressionTransform::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11216–11235

```
11218 Объявляет — using namespace UE::MaterialTranslatorUtils;
11220 Объявляет — int32 Result = INDEX_NONE;
11222 Если (!Input.GetTracedInput().Expression)
11224   Записывает в Result значение Compiler->Errorf(TEXT("Missing Transform input vector"))
11226 Иначе
11228   Объявляет — int32 VecInputIdx = Input.Compile(Compiler);
11229   Объявляет — const auto TransformSourceBasis = GetMaterialCommonBasis(TransformSourceType);
11230   Объявляет — const auto TransformDestBasis = GetMaterialCommonBasis(TransformType);
11231   Записывает в Result значение Compiler->TransformVector(TransformSourceBasis, TransformDestBasis, VecInputIdx)
11234 Возвращает Result
```

<a id="sym-1335221"></a>

## UMaterialExpressionTransform::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11237 · function

```
void UMaterialExpressionTransform::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11237–11255

```
11239 Ветка препроцессора — #if WITH_EDITOR
11240   Объявляет — const UEnum* MVCTSEnum = StaticEnum<EMaterialVectorCoordTransformSource>();
11241   Объявляет — const UEnum* MVCTEnum = StaticEnum<EMaterialVectorCoordTransform>();
11242   Вызывает check(MVCTSEnum)
11243   Вызывает check(MVCTEnum)
11245   Объявляет — FString TransformDesc;
11246   Обновляет TransformDesc операцией += с MVCTSEnum->GetDisplayNameTextByValue(TransformSourceType).ToString()
11247   Обновляет TransformDesc операцией += с TEXT(" to ")
11248   Обновляет TransformDesc операцией += с MVCTEnum->GetDisplayNameTextByValue(TransformType).ToString()
11249   Вызывает OutCaptions.Add(TransformDesc)
11250   Ветка препроцессора — #else
11251     Вызывает OutCaptions.Add(TEXT(""))
11254 Вызывает OutCaptions.Add(TEXT("TransformVector"))
```

<a id="sym-1335222"></a>

## UMaterialExpressionTransformPosition::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11263 · function

```
int32 UMaterialExpressionTransformPosition::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11263–11289

```
11265 Объявляет — using namespace UE::MaterialTranslatorUtils;
11267 Если (!Input.GetTracedInput().Expression)
11269   Возвращает Compiler->Errorf(TEXT("Missing Transform Position input vector"))
11272 Объявляет — int32 VecInputIdx = Input.Compile(Compiler);
11274 Объявляет — FTransformParameters Parameters {};
11276 Если (TransformSourceType == TRANSFORMPOSSOURCE_PeriodicWorld || TransformType == TRANSFORMPOSSOURCE_PeriodicWorld)
11278   Записывает в Parameters.PeriodicWorldTileSizeIndex значение PeriodicWorldTileSize.IsConnected() ? PeriodicWorldTileSize.Compile(Compiler) : Compiler->Constant(ConstPeriodicWorldTileSize)
11280 Если (TransformSourceType == TRANSFORMPOSSOURCE_FirstPersonTranslatedWorld || TransformType == TRANSFORMPOSSOURCE_FirstPersonTranslatedWorld)
11282   Записывает в Parameters.FirstPersonInterpolationAlphaIndex значение FirstPersonInterpolationAlpha.IsConnected() ? FirstPersonInterpolationAlpha.Compile(Compiler) : Compiler->Constant(ConstFirstPersonInterpolationAlpha)
11285 Объявляет — const auto TransformSourceBasis = GetMaterialCommonBasis(TransformSourceType);
11286 Объявляет — const auto TransformDestBasis = GetMaterialCommonBasis(TransformType);
11288 Возвращает Compiler->TransformPosition(TransformSourceBasis, TransformDestBasis, Parameters, VecInputIdx)
```

<a id="sym-1335223"></a>

## UMaterialExpressionTransformPosition::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11291 · function

```
void UMaterialExpressionTransformPosition::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 11291–11294

```
11293 Вызывает Super::GetConnectorToolTip(GetAbsoluteInputIndex(InputIndex), OutputIndex, OutToolTip)
```

<a id="sym-1335224"></a>

## UMaterialExpressionTransformPosition::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11296 · function

```
void UMaterialExpressionTransformPosition::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11296–11312

```
11298 Ветка препроцессора — #if WITH_EDITOR
11299   Объявляет — const UEnum* MPTSEnum = StaticEnum<EMaterialPositionTransformSource>();
11300   Вызывает check(MPTSEnum)
11302   Объявляет — FString TransformDesc;
11303   Обновляет TransformDesc операцией += с MPTSEnum->GetDisplayNameTextByValue(TransformSourceType).ToString()
11304   Обновляет TransformDesc операцией += с TEXT(" to ")
11305   Обновляет TransformDesc операцией += с MPTSEnum->GetDisplayNameTextByValue(TransformType).ToString()
11306   Вызывает OutCaptions.Add(TransformDesc)
11307   Ветка препроцессора — #else
11308     Вызывает OutCaptions.Add(TEXT(""))
11311 Вызывает OutCaptions.Add(TEXT("TransformPosition"))
```

<a id="sym-1335225"></a>

## UMaterialExpressionTransformPosition::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11314 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionTransformPosition::GetInputsView()
```

AST · строки 11314–11323

```
11316 Вызывает CachedInputs.Empty()
11317 Объявляет — uint32 InputIndex = 0;
11318 Цикл с условием — while (FExpressionInput* Ptr = GetInput(InputIndex++))
11320   Вызывает CachedInputs.Add(Ptr)
11322 Возвращает CachedInputs
```

<a id="sym-1335226"></a>

## UMaterialExpressionTransformPosition::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11327 · function

```
FExpressionInput * UMaterialExpressionTransformPosition::GetInput(int32 InputIndex)
```

AST · строки 11327–11341

```
11329 Вызывает IF_INPUT_RETURN(Input)
11331 Если (bUsesPeriodicWorldPosition)
11333   Вызывает IF_INPUT_RETURN(PeriodicWorldTileSize)
11335 Если (bUsesFirstPersonInterpolationAlpha)
11337   Вызывает IF_INPUT_RETURN(FirstPersonInterpolationAlpha)
11340 Возвращает nullptr
```

<a id="sym-1335227"></a>

## UMaterialExpressionTransformPosition::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11344 · function

```
FName UMaterialExpressionTransformPosition::GetInputName(int32 InputIndex) const
```

AST · строки 11344–11358

```
11346 Объявляет — const FExpressionInput* FoundInput = static_cast<const UMaterialExpression*>(this)->GetInput(InputIndex);
11348 Если (FoundInput == &PeriodicWorldTileSize)
11350   Возвращает TEXT("Periodic World Tile Size")
11352 Иначе
11352   Если (FoundInput == &FirstPersonInterpolationAlpha)
11354     Возвращает TEXT("First Person Interpolation Alpha")
11357 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335228"></a>

## UMaterialExpressionTransformPosition::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11360 · function

```
void UMaterialExpressionTransformPosition::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11360–11377

```
11362 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
11364 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, TransformSourceType) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, TransformType))
11367   Записывает в bUsesPeriodicWorldPosition значение TransformSourceType == TRANSFORMPOSSOURCE_PeriodicWorld || TransformType == TRANSFORMPOSSOURCE_PeriodicWorld
11368   Записывает в bUsesFirstPersonInterpolationAlpha значение TransformSourceType == TRANSFORMPOSSOURCE_FirstPersonTranslatedWorld || TransformType == TRANSFORMPOSSOURCE_FirstPersonTranslatedWorld
11369   Если (GraphNode)
11371     Вызывает GraphNode->ReconstructNode()
11376 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335229"></a>

## UMaterialExpressionTransformPosition::GetAbsoluteInputIndex

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11380 · function

```
int32 UMaterialExpressionTransformPosition::GetAbsoluteInputIndex(int32 InputIndex)
```

AST · строки 11380–11392

```
11382 Вызывает IF_INPUT_RETURN(0)
11383 Если (bUsesPeriodicWorldPosition)
11385   Вызывает IF_INPUT_RETURN(1)
11387 Если (bUsesFirstPersonInterpolationAlpha)
11389   Вызывает IF_INPUT_RETURN(2)
11391 Возвращает INDEX_NONE
```

<a id="sym-1335230"></a>

## UMaterialExpressionComment::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11399 · function

```
void UMaterialExpressionComment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11399–11459

```
11401 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
11403 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
11405 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Text))
11407   Если (GraphNode)
11409     Вызывает GraphNode->Modify()
11410     Записывает в GraphNode->NodeComment значение Text
11413 Иначе
11413   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CommentColor))
11415     Если (GraphNode)
11417       Вызывает GraphNode->Modify()
11418       Записывает в CastChecked<UMaterialGraphNode_Comment>(GraphNode)->CommentColor значение CommentColor
11421   Иначе
11421     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, FontSize))
11423       Если (GraphNode)
11425         Вызывает GraphNode->Modify()
11426         Записывает в CastChecked<UMaterialGraphNode_Comment>(GraphNode)->FontSize значение FontSize
11429     Иначе
11429       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bColorCommentBubble))
11431         Если (GraphNode)
11433           Вызывает GraphNode->Modify()
11434           Записывает в CastChecked<UMaterialGraphNode_Comment>(GraphNode)->bColorCommentBubble значение bColorCommentBubble
11437       Иначе
11437         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bCommentBubbleVisible_InDetailsPanel))
11439           Если (GraphNode)
11441             Вызывает GraphNode->Modify()
11442             Объявляет — UMaterialGraphNode_Comment* CommentNode = CastChecked<UMaterialGraphNode_Comment>(GraphNode);
11443             Записывает в CommentNode->bCommentBubbleVisible_InDetailsPanel значение bCommentBubbleVisible_InDetailsPanel
11444             Записывает в CommentNode->bCommentBubbleVisible значение bCommentBubbleVisible_InDetailsPanel
11445             Записывает в CommentNode->bCommentBubblePinned значение bCommentBubbleVisible_InDetailsPanel
11448         Иначе
11448           Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bGroupMode))
11450             Если (GraphNode)
11452               Вызывает GraphNode->Modify()
11453               Записывает в CastChecked<UMaterialGraphNode_Comment>(GraphNode)->MoveMode значение bGroupMode ? ECommentBoxMode::GroupMovement : ECommentBoxMode::NoGroupMovement
11458 Записывает в bNeedToUpdatePreview значение false
```

<a id="sym-1335231"></a>

## UMaterialExpressionComment::Modify

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11461 · function

```
bool UMaterialExpressionComment::Modify(bool bAlwaysMarkDirty)
```

AST · строки 11461–11469

```
11463 Объявляет — bool bResult = Super::Modify(bAlwaysMarkDirty);
11466 Записывает в bNeedToUpdatePreview значение false
11468 Возвращает bResult
```

<a id="sym-1335232"></a>

## UMaterialExpressionComment::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11471 · function

```
void UMaterialExpressionComment::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 11471–11474

```
11473 Вызывает OutCaptions.Add(TEXT("Comment"))
```

<a id="sym-1335233"></a>

## UMaterialExpressionComment::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11476 · function

```
bool UMaterialExpressionComment::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 11476–11484

```
11478 Если ( Text.Contains(SearchQuery) )
11480   Возвращает true
11483 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335234"></a>

## UMaterialExpressionComposite::UMaterialExpressionComposite

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11490 · function

```
UMaterialExpressionComposite::UMaterialExpressionComposite(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11490–11499

```
11491 Инициализирует — : Super(ObjectInitializer)
11493 Записывает в SubgraphName значение "Collapsed Nodes"
11495 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11496   Записывает в bShowOutputNameOnPin значение true
11497   Вызывает Outputs.Reset()
```

<a id="sym-1335235"></a>

## UMaterialExpressionComposite::GetCurrentReroutes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11502 · function

```
TArray<UMaterialExpressionReroute * > UMaterialExpressionComposite::GetCurrentReroutes() const
```

AST · строки 11502–11520

```
11504 Объявляет — TArray<UMaterialExpressionReroute*> RerouteExpressions;
11505 Если (InputExpressions)
11507   Перебор — for (const FCompositeReroute& InputReroute : InputExpressions->ReroutePins)
11509     Вызывает RerouteExpressions.Add(InputReroute.Expression)
11512 Если (OutputExpressions)
11514   Перебор — for (const FCompositeReroute& OutputReroute : OutputExpressions->ReroutePins)
11516     Вызывает RerouteExpressions.Add(OutputReroute.Expression)
11519 Возвращает RerouteExpressions
```

<a id="sym-1335236"></a>

## UMaterialExpressionComposite::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11522 · function

```
void UMaterialExpressionComposite::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11522–11533

```
11524 Если (UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(GraphNode))
11526   Если (CompositeNode->BoundGraph && CompositeNode->BoundGraph->GetName() != SubgraphName)
11528     Вызывает CompositeNode->BoundGraph->Rename(*SubgraphName)
11532 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335237"></a>

## UMaterialExpressionComposite::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11535 · function

```
FString UMaterialExpressionComposite::GetEditableName() const
```

AST · строки 11535–11538

```
11537 Возвращает SubgraphName
```

<a id="sym-1335238"></a>

## UMaterialExpressionComposite::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11540 · function

```
void UMaterialExpressionComposite::SetEditableName(const FString & NewName)
```

AST · строки 11540–11551

```
11542 Записывает в SubgraphName значение NewName
11544 Если (UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(GraphNode))
11546   Если (CompositeNode->BoundGraph && CompositeNode->BoundGraph->GetName() != SubgraphName)
11548     Вызывает CompositeNode->BoundGraph->Rename(*SubgraphName)
```

<a id="sym-1335239"></a>

## UMaterialExpressionComposite::GetOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11553 · function

```
TArray<FExpressionOutput> & UMaterialExpressionComposite::GetOutputs()
```

Границы Ctags · строки 11553–11570

```
11555 Вызывает Outputs.Reset()
11558 Если (OutputExpressions)
11560   Перебор — for (const FCompositeReroute& ReroutePin : OutputExpressions->ReroutePins)
11562     Если (ReroutePin.Expression)
11564       Записывает в ReroutePin.Expression->GetOutputs()[0].OutputName значение ReroutePin.Name
11565       Вызывает Outputs.Add(ReroutePin.Expression->GetOutputs()[0])
11569 Возвращает Outputs
```

<a id="sym-1335240"></a>

## UMaterialExpressionComposite::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11572 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionComposite::GetInputsView()
```

AST · строки 11572–11588

```
11575 Вызывает CachedInputs.Empty()
11576 Если (InputExpressions)
11578   Вызывает CachedInputs.Reserve(InputExpressions->ReroutePins.Num())
11579   Перебор — for (const FCompositeReroute& ReroutePin : InputExpressions->ReroutePins)
11581     Если (ReroutePin.Expression)
11583       Вызывает CachedInputs.Add(ReroutePin.Expression->GetInput(0))
11587 Возвращает CachedInputs
```

<a id="sym-1335241"></a>

## UMaterialExpressionComposite::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11590 · function

```
FExpressionInput * UMaterialExpressionComposite::GetInput(int32 InputIndex)
```

AST · строки 11590–11601

```
11592 Если (InputExpressions && InputExpressions->ReroutePins.IsValidIndex(InputIndex))
11594   Если (InputExpressions->ReroutePins[InputIndex].Expression)
11596     Возвращает InputExpressions->ReroutePins[InputIndex].Expression->GetInput(0)
11600 Возвращает nullptr
```

<a id="sym-1335242"></a>

## UMaterialExpressionComposite::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11603 · function

```
FName UMaterialExpressionComposite::GetInputName(int32 InputIndex) const
```

AST · строки 11603–11611

```
11605 Если (InputExpressions && InputExpressions->ReroutePins.IsValidIndex(InputIndex))
11607   Возвращает InputExpressions->ReroutePins[InputIndex].Name
11610 Возвращает FName()
```

<a id="sym-1335243"></a>

## UMaterialExpressionComposite::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11613 · function

```
EMaterialValueType UMaterialExpressionComposite::GetInputValueType(int32 InputIndex)
```

AST · строки 11613–11622

```
11615 Если (InputExpressions && InputExpressions->ReroutePins.IsValidIndex(InputIndex))
11617   Возвращает InputExpressions->ReroutePins[InputIndex].Expression->GetInputValueType(0)
11620 Вызывает check(false)
11621 Возвращает MCT_Float
```

<a id="sym-1335244"></a>

## UMaterialExpressionComposite::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11624 · function

```
EMaterialValueType UMaterialExpressionComposite::GetOutputValueType(int32 OutputIndex)
```

AST · строки 11624–11633

```
11626 Если (OutputExpressions && OutputExpressions->ReroutePins.IsValidIndex(OutputIndex))
11628   Возвращает OutputExpressions->ReroutePins[OutputIndex].Expression->GetOutputValueType(0)
11631 Вызывает check(false)
11632 Возвращает MCT_Float
```

<a id="sym-1335245"></a>

## UMaterialExpressionComposite::IsExpressionConnected

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11635 · function

```
bool UMaterialExpressionComposite::IsExpressionConnected(FExpressionInput * Input,int32 OutputIndex)
```

AST · строки 11635–11643

```
11637 Если (Input && OutputExpressions && OutputExpressions->ReroutePins.IsValidIndex(OutputIndex))
11639   Возвращает OutputExpressions->ReroutePins[OutputIndex].Expression == Input->Expression
11642 Возвращает false
```

<a id="sym-1335246"></a>

## UMaterialExpressionComposite::ConnectExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11645 · function

```
void UMaterialExpressionComposite::ConnectExpression(FExpressionInput * Input,int32 OutputIndex)
```

AST · строки 11645–11648

```
11647 Вызывает OutputExpressions->ReroutePins[OutputIndex].Expression->ConnectExpression(Input, 0)
```

<a id="sym-1335247"></a>

## UMaterialExpressionComposite::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11650 · function

```
void UMaterialExpressionComposite::GetCaption(TArray<FString> & OutCaptions) const
```

Передаёт управление OutCaptions.Add с аргументами SubgraphName. Сам вызов записан как отдельная инструкция.

AST · строки 11650–11653

```
11652 Вызывает OutCaptions.Add(SubgraphName)
```

<a id="sym-1335248"></a>

## UMaterialExpressionComposite::Modify

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11655 · function

```
bool UMaterialExpressionComposite::Modify(bool bAlwaysMarkDirty)
```

AST · строки 11655–11669

```
11658 Если (InputExpressions)
11660   Вызывает InputExpressions->ModifyAsSubObject(bAlwaysMarkDirty)
11663 Если (OutputExpressions)
11665   Вызывает OutputExpressions->ModifyAsSubObject(bAlwaysMarkDirty)
11668 Возвращает ModifyCompositeOnly(bAlwaysMarkDirty)
```

<a id="sym-1335249"></a>

## UMaterialExpressionComposite::ModifyCompositeOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11671 · function

```
bool UMaterialExpressionComposite::ModifyCompositeOnly(bool bAlwaysMarkDirty)
```

Возвращает результат Super::Modify с аргументами bAlwaysMarkDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11671–11674

```
11673 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1335250"></a>

## UMaterialExpressionPinBase::UMaterialExpressionPinBase

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11681 · function

```
UMaterialExpressionPinBase::UMaterialExpressionPinBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11681–11689

```
11682 Инициализирует — : Super(ObjectInitializer)
11684 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11685   Записывает в bShowOutputNameOnPin значение true
11687   Вызывает Outputs.Reset()
```

<a id="sym-1335251"></a>

## UMaterialExpressionPinBase::DeleteReroutePins

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11693 · function

```
void UMaterialExpressionPinBase::DeleteReroutePins()
```

AST · строки 11693–11710

```
11695 Вызывает Modify()
11696 Перебор — for (FCompositeReroute& Reroute : ReroutePins)
11698   Если (Reroute.Expression)
11700     Вызывает Reroute.Expression->Modify()
11701     Вызывает Material->GetExpressionCollection().RemoveExpression(Reroute.Expression)
11702     Вызывает Reroute.Expression->MarkAsGarbage()
11704   Иначе
11706     Вызывает Material->GetExpressionCollection().RemoveExpression(Reroute.Expression)
11709 Вызывает ReroutePins.Empty()
```

<a id="sym-1335252"></a>

## UMaterialExpressionPinBase::PreEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11712 · function

```
void UMaterialExpressionPinBase::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 11712–11726

```
11714 Вызывает Super::PreEditChange(PropertyAboutToChange)
11716 Если (SubgraphExpression && SubgraphExpression->GraphNode)
11718   Вызывает SubgraphExpression->Modify()
11721 Вызывает PreEditRereouteExpresions.Empty()
11722 Перебор — for (const FCompositeReroute& Reroute : ReroutePins)
11724   Вызывает PreEditRereouteExpresions.Add(Reroute.Expression)
```

<a id="sym-1335253"></a>

## UMaterialExpressionPinBase::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11728 · function

```
void UMaterialExpressionPinBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11728–11801

```
11730 Если (PropertyChangedEvent.MemberProperty && GraphNode && SubgraphExpression && SubgraphExpression->GraphNode)
11732   Вызывает Modify()
11733   Вызывает Material->Modify()
11734   Вызывает Material->GetEditorOnlyData()->Modify()
11736   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd || PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
11738     Объявляет — uint32 AddedRerouteIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
11739     Объявляет — FCompositeReroute& AddedReroute = ReroutePins[AddedRerouteIndex];
11741     Записывает в AddedReroute.Expression значение NewObject<UMaterialExpressionReroute>(GetOuter(), UMaterialExpressionReroute::StaticClass(), NAME_None, RF_Transactional)
11742     Записывает в AddedReroute.Expression->SubgraphExpression значение SubgraphExpression
11743     Записывает в AddedReroute.Expression->Material значение Material
11744     Записывает в AddedReroute.Name значение AddedReroute.Name.IsNone() ? FName(FString::Printf(TEXT("Pin %u"), AddedRerouteIndex + 1)) : AddedReroute.Name
11746     Вызывает Material->GetExpressionCollection().AddExpression(AddedReroute.Expression)
11748   Иначе
11748     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
11750       Объявляет — uint32 RemovedRerouteIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
11751       Объявляет — UMaterialExpression* RemovedReroute = PreEditRereouteExpresions[RemovedRerouteIndex];
11753       Если (RemovedReroute)
11755         Вызывает RemovedReroute->Modify()
11756         Вызывает Material->GetExpressionCollection().RemoveExpression(RemovedReroute)
11757         Вызывает RemovedReroute->MarkAsGarbage()
11759       Иначе
11761         Вызывает Material->GetExpressionCollection().RemoveExpression(RemovedReroute)
11764     Иначе
11764       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
11766         Перебор — for (UMaterialExpressionReroute* RemovedReroute : PreEditRereouteExpresions)
11768           Если (RemovedReroute)
11770             Вызывает RemovedReroute->Modify()
11771             Вызывает Material->GetExpressionCollection().RemoveExpression(RemovedReroute)
11772             Вызывает RemovedReroute->MarkAsGarbage()
11774           Иначе
11776             Вызывает Material->GetExpressionCollection().RemoveExpression(RemovedReroute)
11781   Вызывает GraphNode->Modify()
11782   Вызывает GraphNode->BreakAllNodeLinks()
11783   Вызывает GraphNode->ReconstructNode()
11785   Вызывает SubgraphExpression->GraphNode->Modify()
11786   Вызывает SubgraphExpression->GraphNode->BreakAllNodeLinks()
11787   Вызывает SubgraphExpression->GraphNode->ReconstructNode()
11789   Вызывает Material->MaterialGraph->Modify()
11790   Вызывает Material->MaterialGraph->LinkGraphNodesFromMaterial()
11791   Вызывает Material->MaterialGraph->LinkMaterialExpressionsFromGraph()
11794 Вызывает PreEditRereouteExpresions.Empty()
11795 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
11797 Если (Material && Material->GetExpressionCollection().Expressions.Remove(nullptr))
11799   Вызывает UE_LOGF(LogMaterial, Warning, "Null expressions detected in material expressions list after execution of UMaterialExpressionPinBase::PostEditChangeProperty.")
```

<a id="sym-1335254"></a>

## UMaterialExpressionPinBase::GetOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11803 · function

```
TArray<FExpressionOutput> & UMaterialExpressionPinBase::GetOutputs()
```

Границы Ctags · строки 11803–11819

```
11806 Если (PinDirection == EGPD_Output)
11808   Вызывает Outputs.Reset()
11809   Перебор — for (const FCompositeReroute& ReroutePin : ReroutePins)
11811     Если (ReroutePin.Expression)
11813       Записывает в ReroutePin.Expression->GetOutputs()[0].OutputName значение ReroutePin.Name
11814       Вызывает Outputs.Add(ReroutePin.Expression->GetOutputs()[0])
11818 Возвращает Outputs
```

<a id="sym-1335255"></a>

## UMaterialExpressionPinBase::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11821 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionPinBase::GetInputsView()
```

AST · строки 11821–11836

```
11823 Вызывает CachedInputs.Empty()
11824 Если (PinDirection == EGPD_Input)
11826   Вызывает CachedInputs.Reserve(ReroutePins.Num())
11827   Перебор — for (const FCompositeReroute& ReroutePin : ReroutePins)
11829     Если (ReroutePin.Expression)
11831       Вызывает CachedInputs.Add(ReroutePin.Expression->GetInput(0))
11835 Возвращает CachedInputs
```

<a id="sym-1335256"></a>

## UMaterialExpressionPinBase::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11838 · function

```
FExpressionInput * UMaterialExpressionPinBase::GetInput(int32 InputIndex)
```

AST · строки 11838–11852

```
11840 Если (PinDirection == EGPD_Input)
11842   Если (InputIndex >= 0 && InputIndex < ReroutePins.Num())
11844     Если (ReroutePins[InputIndex].Expression)
11846       Возвращает ReroutePins[InputIndex].Expression->GetInput(0)
11851 Возвращает nullptr
```

<a id="sym-1335257"></a>

## UMaterialExpressionPinBase::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11854 · function

```
FName UMaterialExpressionPinBase::GetInputName(int32 InputIndex) const
```

AST · строки 11854–11865

```
11856 Если (PinDirection == EGPD_Input)
11858   Если (InputIndex >= 0 && InputIndex < ReroutePins.Num())
11860     Возвращает ReroutePins[InputIndex].Name
11864 Возвращает FName()
```

<a id="sym-1335258"></a>

## UMaterialExpressionPinBase::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11867 · function

```
EMaterialValueType UMaterialExpressionPinBase::GetInputValueType(int32 InputIndex)
```

AST · строки 11867–11876

```
11869 Если (InputIndex >= 0 && InputIndex < ReroutePins.Num())
11871   Возвращает PinDirection == EGPD_Input ? ReroutePins[InputIndex].Expression->GetInputValueType(0) : MCT_Float
11874 Вызывает check(false)
11875 Возвращает MCT_Float
```

<a id="sym-1335259"></a>

## UMaterialExpressionPinBase::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11878 · function

```
EMaterialValueType UMaterialExpressionPinBase::GetOutputValueType(int32 OutputIndex)
```

AST · строки 11878–11887

```
11880 Если (OutputIndex >= 0 && OutputIndex < ReroutePins.Num())
11882   Возвращает PinDirection == EGPD_Output ? ReroutePins[OutputIndex].Expression->GetOutputValueType(0) : MCT_Float
11885 Вызывает check(false)
11886 Возвращает MCT_Float
```

<a id="sym-1335260"></a>

## UMaterialExpressionPinBase::IsExpressionConnected

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11889 · function

```
bool UMaterialExpressionPinBase::IsExpressionConnected(FExpressionInput * Input,int32 OutputIndex)
```

AST · строки 11889–11897

```
11891 Если (PinDirection == EGPD_Output && Input && OutputIndex >= 0 && OutputIndex < ReroutePins.Num())
11893   Возвращает ReroutePins[OutputIndex].Expression == Input->Expression
11896 Возвращает false
```

<a id="sym-1335261"></a>

## UMaterialExpressionPinBase::ConnectExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11899 · function

```
void UMaterialExpressionPinBase::ConnectExpression(FExpressionInput * Input,int32 OutputIndex)
```

AST · строки 11899–11905

```
11901 Если (PinDirection == EGPD_Output && Input && OutputIndex >= 0 && OutputIndex < ReroutePins.Num())
11903   Вызывает ReroutePins[OutputIndex].Expression->ConnectExpression(Input, 0)
```

<a id="sym-1335262"></a>

## UMaterialExpressionPinBase::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11907 · function

```
void UMaterialExpressionPinBase::GetCaption(TArray<FString> & OutCaptions) const
```

Передаёт управление OutCaptions.Add с аргументами PinDirection == EGPD_Output ? "Input" : "Output". Сам вызов записан как отдельная инструкция.

AST · строки 11907–11910

```
11909 Вызывает OutCaptions.Add(PinDirection == EGPD_Output ? "Input" : "Output")
```

<a id="sym-1335263"></a>

## UMaterialExpressionPinBase::Modify

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11912 · function

```
bool UMaterialExpressionPinBase::Modify(bool bAlwaysMarkDirty)
```

AST · строки 11912–11919

```
11914 Если (UMaterialExpressionComposite* Composite = Cast<UMaterialExpressionComposite>(SubgraphExpression))
11916   Вызывает Composite->ModifyCompositeOnly(bAlwaysMarkDirty)
11918 Возвращает ModifyAsSubObject(bAlwaysMarkDirty)
```

<a id="sym-1335264"></a>

## UMaterialExpressionPinBase::ModifyAsSubObject

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11921 · function

```
bool UMaterialExpressionPinBase::ModifyAsSubObject(bool bAlwaysMarkDirty)
```

AST · строки 11921–11934

```
11924 Перебор — for (const FCompositeReroute& ReroutePin : ReroutePins)
11927   Если (ReroutePin.Expression)
11929     Вызывает ReroutePin.Expression->Modify(bAlwaysMarkDirty)
11933 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1335265"></a>

## UMaterialExpressionFresnel::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11936 · function

```
int32 UMaterialExpressionFresnel::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11936–11953

```
11940 Объявляет — int32 NormalArg = Normal.GetTracedInput().Expression ? Normal.Compile(Compiler) : Compiler->PixelNormalWS();
11941 Объявляет — int32 DotArg = Compiler->Dot(NormalArg,Compiler->CameraVector());
11942 Объявляет — int32 MaxArg = Compiler->Max(Compiler->Constant(0.f),DotArg);
11943 Объявляет — int32 MinusArg = Compiler->Sub(Compiler->Constant(1.f),MaxArg);
11944 Объявляет — int32 ExponentArg = ExponentIn.GetTracedInput().Expression ? ExponentIn.Compile(Compiler) : Compiler->Constant(Exponent);
11947 Объявляет — int32 AbsBaseArg = Compiler->Max(Compiler->Abs(MinusArg), Compiler->Constant(UE_KINDA_SMALL_NUMBER));
11948 Объявляет — int32 PowArg = Compiler->Power(AbsBaseArg,ExponentArg);
11949 Объявляет — int32 BaseReflectFractionArg = BaseReflectFractionIn.GetTracedInput().Expression ? BaseReflectFractionIn.Compile(Compiler) : Compiler->Constant(BaseReflectFraction);
11950 Объявляет — int32 ScaleArg = Compiler->Mul(PowArg, Compiler->Sub(Compiler->Constant(1.f), BaseReflectFractionArg));
11952 Возвращает Compiler->Add(ScaleArg, BaseReflectFractionArg)
```

<a id="sym-1335266"></a>

## UMaterialExpressionFontSample::UMaterialExpressionFontSample

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11959 · function

```
UMaterialExpressionFontSample::UMaterialExpressionFontSample(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11959–11972

```
11960 Инициализирует — : Super(ObjectInitializer)
11962 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11963   Вызывает Outputs.Reset()
11964   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 1, 0))
11965   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
11966   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 1, 0, 0))
11967   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 1, 0))
11968   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 0, 1))
11970   Записывает в bCollapsed значение false
```

<a id="sym-1335267"></a>

## UMaterialExpressionFontSample::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 11975 · function

```
int32 UMaterialExpressionFontSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 11975–12020

```
11977 Объявляет — int32 Result = -1;
11978 Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
11980   Если ( !Font )
11982     Вызывает UE_LOGF(LogMaterial, Log, "Using default font instead of real font!")
11983     Записывает в Font значение GEngine->GetMediumFont()
11984     Записывает в FontTexturePage значение 0
11986   Иначе
11986     Если ( !Font->Textures.IsValidIndex(FontTexturePage) )
11988       Вызывает UE_LOGF(LogMaterial, Log, "Invalid font page %d. Max allowed is %d",FontTexturePage,Font->Textures.Num())
11989       Записывает в FontTexturePage значение 0
11992 Если ( !Font )
11994   Записывает в Result значение CompilerError(Compiler, TEXT("Missing input Font"))
11996 Иначе
11996   Если ( Font->FontCacheType == EFontCacheType::Runtime )
11998     Записывает в Result значение CompilerError(Compiler, *FString::Printf(TEXT("Font '%s' is runtime cached, but only offline cached fonts can be sampled"), *Font->GetName()))
12000   Иначе
12000     Если ( !Font->Textures.IsValidIndex(FontTexturePage) )
12002       Записывает в Result значение CompilerError(Compiler, *FString::Printf(TEXT("Invalid font page %d. Max allowed is %d"), FontTexturePage, Font->Textures.Num()))
12004     Иначе
12006       Объявляет — auto [bSuccess, Texture, ExpectedSamplerType, ErrorOutput] = ValidateAndGetTextureSampler(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform());
12007       Если (!bSuccess)
12009         Возвращает Compiler->Error(*ErrorOutput)
12012       Объявляет — int32 TextureCodeIndex = Compiler->Texture(Texture, ExpectedSamplerType);
12013       Записывает в Result значение Compiler->TextureSample( TextureCodeIndex, Compiler->TextureCoordinate(0, false, false), ExpectedSamplerType )
12019 Возвращает Result
```

<a id="sym-1335268"></a>

## UMaterialExpressionFontSample::ValidateAndGetTextureSampler

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12022 · function

```
TTuple<bool,UTexture *,EMaterialSamplerType,FString> UMaterialExpressionFontSample::ValidateAndGetTextureSampler(EShaderPlatform ShaderPlatform,const ITargetPlatform * TargetPlatform)
```

AST · строки 12022–12049

```
12024 Объявляет — UTexture* Texture = Font->Textures[FontTexturePage];
12025 Если (!Texture)
12027   Вызывает UE_LOGF(LogMaterial, Log, "Invalid font texture. Using default texture")
12028   Записывает в Texture значение GEngine->DefaultTexture
12030 Вызывает check(Texture)
12032 Объявляет — EMaterialSamplerType ExpectedSamplerType;
12033 Если (Texture->CompressionSettings == TC_DistanceFieldFont)
12035   Записывает в ExpectedSamplerType значение SAMPLERTYPE_DistanceFieldFont
12037 Иначе
12039   Записывает в ExpectedSamplerType значение Texture->SRGB ? SAMPLERTYPE_Color : SAMPLERTYPE_LinearColor
12042 Объявляет — FString SamplerTypeError;
12043 Если (!MaterialExpressionUtils::VerifySamplerType(ShaderPlatform, TargetPlatform, Texture, ExpectedSamplerType, SamplerTypeError))
12045   Возвращает { false, nullptr, SAMPLERTYPE_MAX, SamplerTypeError }
12048 Возвращает { true, Texture, ExpectedSamplerType, FString() }
```

<a id="sym-1335269"></a>

## UMaterialExpressionFontSample::GetWidth

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12051 · function

```
int32 UMaterialExpressionFontSample::GetWidth() const
```

AST · строки 12051–12054

```
12053 Возвращает ME_STD_THUMBNAIL_SZ+(ME_STD_BORDER*2)
```

<a id="sym-1335270"></a>

## UMaterialExpressionFontSample::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12056 · function

```
void UMaterialExpressionFontSample::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12056–12059

```
12058 Вызывает OutCaptions.Add(TEXT("Font Sample"))
```

<a id="sym-1335271"></a>

## UMaterialExpressionFontSample::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12061 · function

```
bool UMaterialExpressionFontSample::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 12061–12069

```
12063 Если ( Font != nullptr && Font->GetName().Contains(SearchQuery) )
12065   Возвращает true
12068 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335272"></a>

## UMaterialExpressionFontSample::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12072 · function

```
UObject * UMaterialExpressionFontSample::GetReferencedTexture() const
```

AST · строки 12072–12081

```
12074 Если (Font && Font->Textures.IsValidIndex(FontTexturePage))
12076   Объявляет — UTexture* Texture = Font->Textures[FontTexturePage];
12077   Возвращает Texture
12080 Возвращает nullptr
```

<a id="sym-1335273"></a>

## UMaterialExpressionFontSampleParameter::UMaterialExpressionFontSampleParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12086 · function

```
UMaterialExpressionFontSampleParameter::UMaterialExpressionFontSampleParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12086–12090

```
12087 Инициализирует — : Super(ObjectInitializer)
12089 Записывает в bIsParameterExpression значение true
```

<a id="sym-1335274"></a>

## UMaterialExpressionFontSampleParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12093 · function

```
int32 UMaterialExpressionFontSampleParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12093–12119

```
12095 Объявляет — int32 Result = -1;
12096 Если ( !ParameterName.IsValid() || ParameterName.IsNone() || !Font || !Font->Textures.IsValidIndex(FontTexturePage) )
12101   Записывает в Result значение UMaterialExpressionFontSample::Compile(Compiler, OutputIndex)
12103 Иначе
12105   Объявляет — auto [bSuccess, Texture, ExpectedSamplerType, ErrorOutput] = ValidateAndGetTextureSampler(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform());
12106   Если (!bSuccess)
12108     Возвращает Compiler->Error(*ErrorOutput)
12111   Объявляет — int32 TextureCodeIndex = Compiler->TextureParameter(ParameterName, Texture, ExpectedSamplerType);
12112   Записывает в Result значение Compiler->TextureSample( TextureCodeIndex, Compiler->TextureCoordinate(0, false, false), ExpectedSamplerType )
12118 Возвращает Result
```

<a id="sym-1335275"></a>

## UMaterialExpressionFontSampleParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12121 · function

```
void UMaterialExpressionFontSampleParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12121–12125

```
12123 Вызывает OutCaptions.Add(TEXT("Font Param"))
12124 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1335276"></a>

## UMaterialExpressionFontSampleParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12127 · function

```
void UMaterialExpressionFontSampleParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Передаёт управление ValidateParameterNameInternal с аргументами this, Material, bAllowDuplicateName. Сам вызов записан как отдельная инструкция.

AST · строки 12127–12130

```
12129 Вызывает ValidateParameterNameInternal(this, Material, bAllowDuplicateName)
```

<a id="sym-1335277"></a>

## UMaterialExpressionFontSampleParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12132 · function

```
bool UMaterialExpressionFontSampleParameter::SetParameterValue(FName InParameterName,UFont * InFontValue,int32 InFontPage,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 12132–12158

```
12134 Если (InParameterName == ParameterName)
12136   Объявляет — const bool bFontValueChanged = (Font != InFontValue);
12137   Объявляет — const bool bFontPageChanged = (FontTexturePage != InFontPage);
12138   Если (bFontValueChanged || bFontPageChanged)
12140     Записывает в Font значение InFontValue
12141     Записывает в FontTexturePage значение InFontPage
12142     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
12144       Если (bFontValueChanged)
12146         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Font))
12148       Если (bFontPageChanged)
12150         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, FontTexturePage))
12154   Возвращает true
12157 Возвращает false
```

<a id="sym-1335278"></a>

## UMaterialExpressionFontSampleParameter::SetDefaultFont

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12161 · function

```
void UMaterialExpressionFontSampleParameter::SetDefaultFont()
```

Передаёт управление GEngine->GetMediumFont без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12161–12164

```
12163 Вызывает GEngine->GetMediumFont()
```

<a id="sym-1335279"></a>

## UMaterialExpressionFontSampleParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12168 · function

```
bool UMaterialExpressionFontSampleParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 12168–12176

```
12170 Если ( ParameterName.ToString().Contains(SearchQuery) )
12172   Возвращает true
12175 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335280"></a>

## UMaterialExpressionFontSampleParameter::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12178 · function

```
FString UMaterialExpressionFontSampleParameter::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12178–12181

```
12180 Возвращает ParameterName.ToString()
```

<a id="sym-1335281"></a>

## UMaterialExpressionFontSampleParameter::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12183 · function

```
void UMaterialExpressionFontSampleParameter::SetEditableName(const FString & NewName)
```

AST · строки 12183–12186

```
12185 Записывает в ParameterName значение *NewName
```

<a id="sym-1335282"></a>

## UMaterialExpressionLocalPosition::UMaterialExpressionLocalPosition

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12193 · function

```
UMaterialExpressionLocalPosition::UMaterialExpressionLocalPosition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12193–12204

```
12194 Инициализирует — : Super(ObjectInitializer)
12196 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12197   Вызывает Outputs.Reset()
12198   Вызывает Outputs.Add(FExpressionOutput(TEXT("XYZ"), 1, 1, 1, 1, 0))
12199   Вызывает Outputs.Add(FExpressionOutput(TEXT("XY"), 1, 1, 1, 0, 0))
12200   Вызывает Outputs.Add(FExpressionOutput(TEXT("Z"), 1, 0, 0, 1, 0))
12202   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1335283"></a>

## UMaterialExpressionLocalPosition::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12207 · function

```
int32 UMaterialExpressionLocalPosition::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->LocalPosition с аргументами IncludedOffsets, LocalOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12207–12210

```
12209 Возвращает Compiler->LocalPosition(IncludedOffsets, LocalOrigin)
```

<a id="sym-1335284"></a>

## UMaterialExpressionLocalPosition::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12212 · function

```
void UMaterialExpressionLocalPosition::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12212–12238

```
12214 Если (LocalOrigin == ELocalPositionOrigin::InstancePreSkinning)
12216   Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "LocalPositionPreSkinnedText", "Pre-Skinned Local Position").ToString())
12218 Иначе
12218   Если (IncludedOffsets == EPositionIncludedOffsets::IncludeOffsets && LocalOrigin == ELocalPositionOrigin::Instance)
12220     Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "LocalPositionInstanceIncludingOffsetsText", "Local Position").ToString())
12222   Иначе
12222     Если (IncludedOffsets == EPositionIncludedOffsets::ExcludeOffsets && LocalOrigin == ELocalPositionOrigin::Instance)
12224       Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "LocalPositionInstanceExcludingOffsetsText", "Local Position (Excluding Material Offsets)").ToString())
12226     Иначе
12226       Если (IncludedOffsets == EPositionIncludedOffsets::IncludeOffsets && LocalOrigin == ELocalPositionOrigin::Primitive)
12228         Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "LocalPositionComponentIncludingOffsetsText", "Component Local Position").ToString())
12230       Иначе
12230         Если (IncludedOffsets == EPositionIncludedOffsets::ExcludeOffsets && LocalOrigin == ELocalPositionOrigin::Primitive)
12232           Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "LocalPositionComponentExcludingOffsetsText", "Component Local Position (Excluding Material Offsets)").ToString())
12234         Иначе
12236           Вызывает checkNoEntry()
```

<a id="sym-1335285"></a>

## UMaterialExpressionLocalPosition::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12240 · function

```
void UMaterialExpressionLocalPosition::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 12240–12243

```
12242 Вызывает ConvertToMultilineToolTip(TEXT("Gets the local position of the mesh, based on the selected Local Origin"), 40, OutToolTip)
```

<a id="sym-1335286"></a>

## UMaterialExpressionWorldPosition::UMaterialExpressionWorldPosition

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12249 · function

```
UMaterialExpressionWorldPosition::UMaterialExpressionWorldPosition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12249–12260

```
12250 Инициализирует — : Super(ObjectInitializer)
12252 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12253   Вызывает Outputs.Reset()
12254   Вызывает Outputs.Add(FExpressionOutput(TEXT("XYZ"), 1, 1, 1, 1, 0))
12255   Вызывает Outputs.Add(FExpressionOutput(TEXT("XY"), 1, 1, 1, 0, 0))
12256   Вызывает Outputs.Add(FExpressionOutput(TEXT("Z"), 1, 0, 0, 1, 0))
12258   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1335287"></a>

## UMaterialExpressionWorldPosition::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12263 · function

```
int32 UMaterialExpressionWorldPosition::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->WorldPosition с аргументами WorldPositionShaderOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12263–12267

```
12266 Возвращает Compiler->WorldPosition(WorldPositionShaderOffset)
```

<a id="sym-1335288"></a>

## UMaterialExpressionWorldPosition::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12269 · function

```
void UMaterialExpressionWorldPosition::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12269–12303

```
12271 Выбор ветви — switch (WorldPositionShaderOffset)
12273   Ветка WPT_Default
12275     Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "WorldPositonText", "Absolute World Position").ToString())
12276     Выходит из ближайшего цикла или switch — break;
12279   Ветка WPT_ExcludeAllShaderOffsets
12281     Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "WorldPositonExcludingOffsetsText", "Absolute World Position (Excluding Material Offsets)").ToString())
12282     Выходит из ближайшего цикла или switch — break;
12285   Ветка WPT_CameraRelative
12287     Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "CamRelativeWorldPositonText", "Camera Relative World Position").ToString())
12288     Выходит из ближайшего цикла или switch — break;
12291   Ветка WPT_CameraRelativeNoOffsets
12293     Вызывает OutCaptions.Add(NSLOCTEXT("MaterialExpressions", "CamRelativeWorldPositonExcludingOffsetsText", "Camera Relative World Position (Excluding Material Offsets)").ToString())
12294     Выходит из ближайшего цикла или switch — break;
12297   Ветка default
12299     Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown world position shader offset type")
12300     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335289"></a>

## UMaterialExpressionObjectPositionWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12310 · function

```
int32 UMaterialExpressionObjectPositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ObjectWorldPosition с аргументами OriginType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12310–12313

```
12312 Возвращает Compiler->ObjectWorldPosition(OriginType)
```

<a id="sym-1335290"></a>

## UMaterialExpressionObjectPositionWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12315 · function

```
void UMaterialExpressionObjectPositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12315–12338

```
12317 Объявляет — FString ObjectType = Material && Material->MaterialDomain == MD_LightFunction ? "Light" : "Object";
12318 Выбор ветви — switch (OriginType)
12320   Ветка EPositionOrigin::Absolute
12322     Вызывает OutCaptions.Add(FString::Printf(TEXT("%s Position  (Absolute)"), *ObjectType))
12323     Выходит из ближайшего цикла или switch — break;
12326   Ветка EPositionOrigin::CameraRelative
12328     Вызывает OutCaptions.Add(FString::Printf(TEXT("%s Position  (Camera Relative)"), *ObjectType))
12329     Выходит из ближайшего цикла или switch — break;
12332   Ветка default
12334     Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown position origin type")
12335     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335291"></a>

## UMaterialExpressionObjectPositionWS::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12340 · function

```
void UMaterialExpressionObjectPositionWS::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 12340–12368

```
12342 Если (!Material)
12344   Завершает вызов без значения
12346 Объявляет — FString ToolTipText;
12347 Выбор ветви — switch (Material->MaterialDomain)
12349   Ветка MD_LightFunction
12351     Обновляет ToolTipText операцией += с "Gets the local position of the light, based on the selected Local Origin.\n"
12352     Обновляет ToolTipText операцией += с "Note: Light Atlas cannot resolve positional data, so will always return 0.0f"
12353     Выходит из ближайшего цикла или switch — break;
12355   Ветка MD_PostProcess
12357     Обновляет ToolTipText операцией += с "PostProcess materials cannot resolve positional data, so will always return 0.0f"
12358     Выходит из ближайшего цикла или switch — break;
12360   Ветка default
12362     Обновляет ToolTipText операцией += с "Gets the local position of the mesh, based on the selected Local Origin.\n"
12363     Обновляет ToolTipText операцией += с "Note: Returns 0 if primitive data is not available to the material."
12364     Выходит из ближайшего цикла или switch — break;
12367 Вызывает ConvertToMultilineToolTip(*ToolTipText, 40, OutToolTip)
```

<a id="sym-1335292"></a>

## UMaterialExpressionObjectRadius::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12375 · function

```
void UMaterialExpressionObjectRadius::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12375–12378

```
12377 Вызывает OutCaptions.Add(TEXT("Object Radius"))
```

<a id="sym-1335293"></a>

## UMaterialExpressionObjectBounds::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12385 · function

```
void UMaterialExpressionObjectBounds::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12385–12388

```
12387 Вызывает OutCaptions.Add(TEXT("Object Bounds"))
```

<a id="sym-1335294"></a>

## UMaterialExpressionObjectLocalBounds::UMaterialExpressionObjectLocalBounds

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12394 · function

```
UMaterialExpressionObjectLocalBounds::UMaterialExpressionObjectLocalBounds(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12394–12410

```
12395 Инициализирует — : Super(ObjectInitializer)
12397 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12398   Записывает в bShowOutputNameOnPin значение true
12400   Вызывает Outputs.Reset()
12401   Вызывает Outputs.Add(FExpressionOutput(TEXT("Half Extents"), 1, 1, 1, 1, 0))
12402   Вызывает OutputToolTips.Add("Half the extent (width, depth and height) of the object bounding box. In local space.")
12403   Вызывает Outputs.Add(FExpressionOutput(TEXT("Extents"), 1, 1, 1, 1, 0))
12404   Вызывает OutputToolTips.Add("Full extent (width, depth and height) of the object bounding box. Same as 2x Half Extents. In local space.")
12405   Вызывает Outputs.Add(FExpressionOutput(TEXT("Min"), 1, 1, 1, 1, 0))
12406   Вызывает OutputToolTips.Add("Minimum 3D point of the object bounding box. In local space.")
12407   Вызывает Outputs.Add(FExpressionOutput(TEXT("Max"), 1, 1, 1, 1, 0))
12408   Вызывает OutputToolTips.Add("Maximum 3D point of the object bounding box. In local space.")
```

<a id="sym-1335295"></a>

## UMaterialExpressionObjectLocalBounds::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12413 · function

```
int32 UMaterialExpressionObjectLocalBounds::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12413–12421

```
12415 Если (Material && Material->MaterialDomain == MD_DeferredDecal)
12417   Возвращает CompilerError(Compiler, TEXT("Expression not available in the deferred decal material domain."))
12420 Возвращает Compiler->ObjectLocalBounds(OutputIndex)
```

<a id="sym-1335296"></a>

## UMaterialExpressionObjectLocalBounds::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12423 · function

```
void UMaterialExpressionObjectLocalBounds::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12423–12426

```
12425 Вызывает OutCaptions.Add(TEXT("Object Local Bounds"))
```

<a id="sym-1335297"></a>

## UMaterialExpressionObjectLocalBounds::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12428 · function

```
void UMaterialExpressionObjectLocalBounds::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 12428–12436

```
12430 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12431   Если (OutputIndex >= 0 && OutputIndex < OutputToolTips.Num())
12433     Вызывает ConvertToMultilineToolTip(OutputToolTips[OutputIndex], 40, OutToolTip)
```

<a id="sym-1335298"></a>

## UMaterialExpressionObjectLocalBounds::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12438 · function

```
void UMaterialExpressionObjectLocalBounds::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 12438–12443

```
12440 Вызывает ConvertToMultilineToolTip(TEXT("Returns various info about the object local bounding box." "Usable in vertex or pixel shader (no need to pipe this through vertex interpolators)." "Hover the output pins for more information."), 40, OutToolTip)
```

<a id="sym-1335299"></a>

## UMaterialExpressionBounds::UMaterialExpressionBounds

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12450 · function

```
UMaterialExpressionBounds::UMaterialExpressionBounds(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12450–12473

```
12451 Инициализирует — : Super(ObjectInitializer)
12453 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12454   Записывает в bShowOutputNameOnPin значение true
12456   Вызывает Outputs.Reset()
12457   Вызывает check(BoundsHalfExtentOutputIndex == Outputs.Num())
12458   Вызывает Outputs.Add(FExpressionOutput(TEXT("Half Extents"), 1, 1, 1, 1, 0))
12459   Вызывает OutputToolTips.Add("Half the extent (width, depth and height) of the bounding box. In local space.")
12461   Вызывает check(BoundsExtentOutputIndex == Outputs.Num())
12462   Вызывает Outputs.Add(FExpressionOutput(TEXT("Extents"), 1, 1, 1, 1, 0))
12463   Вызывает OutputToolTips.Add("Full extent (width, depth and height) of the bounding box. Same as 2x Half Extents. In local space.")
12465   Вызывает check(BoundsMinOutputIndex == Outputs.Num())
12466   Вызывает Outputs.Add(FExpressionOutput(TEXT("Min"), 1, 1, 1, 1, 0))
12467   Вызывает OutputToolTips.Add("Minimum 3D point of the bounding box. In local space.")
12469   Вызывает check(BoundsMaxOutputIndex == Outputs.Num())
12470   Вызывает Outputs.Add(FExpressionOutput(TEXT("Max"), 1, 1, 1, 1, 0))
12471   Вызывает OutputToolTips.Add("Maximum 3D point of the bounding box. In local space.")
```

<a id="sym-1335300"></a>

## UMaterialExpressionBounds::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12476 · function

```
int32 UMaterialExpressionBounds::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12476–12491

```
12478 Если (Material && Material->MaterialDomain == MD_DeferredDecal)
12480   Возвращает CompilerError(Compiler, TEXT("Expression not available in the deferred decal material domain."))
12483 Выбор ветви — switch (Type)
12485   Ветка MEILB_ObjectLocal
12485     Возвращает Compiler->ObjectLocalBounds(OutputIndex)
12486   Ветка MEILB_InstanceLocal
12486     Возвращает Compiler->InstanceLocalBounds(OutputIndex)
12487   Ветка MEILB_PreSkinnedLocal
12487     Возвращает Compiler->PreSkinnedLocalBounds(OutputIndex)
12488   Ветка default
12488     Вызывает checkNoEntry()
12490 Возвращает INDEX_NONE
```

<a id="sym-1335301"></a>

## UMaterialExpressionBounds::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12493 · function

```
void UMaterialExpressionBounds::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12493–12505

```
12495 Объявляет — FString Caption;
12496 Выбор ветви — switch (Type)
12498   Ветка MEILB_ObjectLocal
12498     Записывает в Caption значение TEXT("Bounds (Object Local)")
12498     Выходит из ближайшего цикла или switch — break;
12499   Ветка MEILB_InstanceLocal
12499     Записывает в Caption значение TEXT("Bounds (Instance Local)")
12499     Выходит из ближайшего цикла или switch — break;
12500   Ветка MEILB_PreSkinnedLocal
12500     Записывает в Caption значение TEXT("Bounds (Pre-Skinned Local)")
12500     Выходит из ближайшего цикла или switch — break;
12501   Ветка default
12501     Вызывает checkNoEntry()
12504 Вызывает OutCaptions.Add(MoveTemp(Caption))
```

<a id="sym-1335302"></a>

## UMaterialExpressionBounds::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12507 · function

```
void UMaterialExpressionBounds::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 12507–12515

```
12509 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12510   Если (OutputIndex >= 0 && OutputIndex < OutputToolTips.Num())
12512     Вызывает ConvertToMultilineToolTip(OutputToolTips[OutputIndex], 40, OutToolTip)
```

<a id="sym-1335303"></a>

## UMaterialExpressionBounds::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12517 · function

```
void UMaterialExpressionBounds::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 12517–12522

```
12519 Вызывает ConvertToMultilineToolTip(TEXT("Returns bounding box info of the specified type." "Usable in vertex or pixel shader (no need to pipe this through vertex interpolators)." "Hover the output pins for more information."), 40, OutToolTip)
```

<a id="sym-1335304"></a>

## UMaterialExpressionPreSkinnedLocalBounds::UMaterialExpressionPreSkinnedLocalBounds

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12529 · function

```
UMaterialExpressionPreSkinnedLocalBounds::UMaterialExpressionPreSkinnedLocalBounds(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12529–12545

```
12530 Инициализирует — : Super(ObjectInitializer)
12532 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12533   Записывает в bShowOutputNameOnPin значение true
12535   Вызывает Outputs.Reset()
12536   Вызывает Outputs.Add(FExpressionOutput(TEXT("Half Extents"), 1, 1, 1, 1, 0))
12537   Вызывает OutputToolTips.Add("Half the extent (width, depth and height) of the pre-skinned bounding box. In local space.")
12538   Вызывает Outputs.Add(FExpressionOutput(TEXT("Extents"), 1, 1, 1, 1, 0))
12539   Вызывает OutputToolTips.Add("Full extent (width, depth and height) of the pre-skinned bounding box. Same as 2x Half Extents. In local space.")
12540   Вызывает Outputs.Add(FExpressionOutput(TEXT("Min"), 1, 1, 1, 1, 0))
12541   Вызывает OutputToolTips.Add("Minimum 3D point of the pre-skinned bounding box. In local space.")
12542   Вызывает Outputs.Add(FExpressionOutput(TEXT("Max"), 1, 1, 1, 1, 0))
12543   Вызывает OutputToolTips.Add("Maximum 3D point of the pre-skinned bounding box. In local space.")
```

<a id="sym-1335305"></a>

## UMaterialExpressionPreSkinnedLocalBounds::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12548 · function

```
int32 UMaterialExpressionPreSkinnedLocalBounds::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12548–12556

```
12550 Если (Material && Material->MaterialDomain == MD_DeferredDecal)
12552   Возвращает CompilerError(Compiler, TEXT("Expression not available in the deferred decal material domain."))
12555 Возвращает Compiler->PreSkinnedLocalBounds(OutputIndex)
```

<a id="sym-1335306"></a>

## UMaterialExpressionPreSkinnedLocalBounds::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12558 · function

```
void UMaterialExpressionPreSkinnedLocalBounds::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12558–12561

```
12560 Вызывает OutCaptions.Add(TEXT("Pre-Skinned Local Bounds"))
```

<a id="sym-1335307"></a>

## UMaterialExpressionPreSkinnedLocalBounds::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12563 · function

```
void UMaterialExpressionPreSkinnedLocalBounds::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 12563–12571

```
12565 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12566   Если (OutputIndex >= 0 && OutputIndex < OutputToolTips.Num())
12568     Вызывает ConvertToMultilineToolTip(OutputToolTips[OutputIndex], 40, OutToolTip)
```

<a id="sym-1335308"></a>

## UMaterialExpressionPreSkinnedLocalBounds::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12573 · function

```
void UMaterialExpressionPreSkinnedLocalBounds::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 12573–12579

```
12575 Вызывает ConvertToMultilineToolTip(TEXT("Returns various info about the pre-skinned local bounding box for skeletal meshes." "Will return the regular local space bounding box for static meshes." "Usable in vertex or pixel shader (no need to pipe this through vertex interpolators)." "Hover the output pins for more information."), 40, OutToolTip)
```

<a id="sym-1335309"></a>

## UMaterialExpressionDistanceCullFade::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12586 · function

```
int32 UMaterialExpressionDistanceCullFade::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->DistanceCullFade без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12586–12589

```
12588 Возвращает Compiler->DistanceCullFade()
```

<a id="sym-1335310"></a>

## UMaterialExpressionDistanceCullFade::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12591 · function

```
void UMaterialExpressionDistanceCullFade::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12591–12594

```
12593 Вызывает OutCaptions.Add(TEXT("Distance Cull Fade"))
```

<a id="sym-1335311"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12603 · function

```
int32 UMaterialExpressionDistanceFieldsRenderingSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12603–12626

```
12605 Если (!Yes.GetTracedInput().Expression)
12607   Возвращает Compiler->Errorf(TEXT("Missing DistanceFieldsRenderingSwitch input 'Yes'"))
12610 Если (!No.GetTracedInput().Expression)
12612   Возвращает Compiler->Errorf(TEXT("Missing DistanceFieldsRenderingSwitch input 'No'"))
12615 Если (!IsMobilePlatform(Compiler->GetShaderPlatform()))
12617   Возвращает (IsUsingDistanceFields(Compiler->GetShaderPlatform()))? Yes.Compile(Compiler) : No.Compile(Compiler)
12620 Если (IsMobileDistanceFieldEnabled(Compiler->GetShaderPlatform()))
12622   Возвращает Yes.Compile(Compiler)
12625 Возвращает No.Compile(Compiler)
```

<a id="sym-1335312"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12628 · function

```
bool UMaterialExpressionDistanceFieldsRenderingSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 12628–12638

```
12630 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
12632   Если (It->GetTracedInput().Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
12634     Возвращает true
12637 Возвращает false
```

<a id="sym-1335313"></a>

## UMaterialExpressionDistanceFieldsRenderingSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12640 · function

```
void UMaterialExpressionDistanceFieldsRenderingSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12640–12643

```
12642 Вызывает OutCaptions.Add(TEXT("DistanceFieldsRenderingSwitch"))
```

<a id="sym-1335314"></a>

## UMaterialExpressionActorPositionWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12651 · function

```
int32 UMaterialExpressionActorPositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12651–12659

```
12653 Если (Material != nullptr && (Material->MaterialDomain != MD_Surface) && (Material->MaterialDomain != MD_DeferredDecal) && (Material->MaterialDomain != MD_Volume))
12655   Возвращает CompilerError(Compiler, TEXT("Expression only available in the Surface and Deferred Decal material domains."))
12658 Возвращает Compiler->ActorWorldPosition(OriginType)
```

<a id="sym-1335315"></a>

## UMaterialExpressionActorPositionWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12661 · function

```
void UMaterialExpressionActorPositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12661–12683

```
12663 Выбор ветви — switch (OriginType)
12665   Ветка EPositionOrigin::Absolute
12667     Вызывает OutCaptions.Add(TEXT("Actor Position (Absolute)"))
12668     Выходит из ближайшего цикла или switch — break;
12671   Ветка EPositionOrigin::CameraRelative
12673     Вызывает OutCaptions.Add(TEXT("Actor Position (Camera Relative)"))
12674     Выходит из ближайшего цикла или switch — break;
12677   Ветка default
12679     Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown position origin type")
12680     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335316"></a>

## UMaterialExpressionDeriveNormalZ::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12690 · function

```
int32 UMaterialExpressionDeriveNormalZ::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12690–12706

```
12692 Если (!InXY.GetTracedInput().Expression)
12694   Возвращает Compiler->Errorf(TEXT("Missing input normal xy vector whose z should be derived."))
12698 Объявляет — int32 InputVector = Compiler->ForceCast(InXY.Compile(Compiler), MCT_Float2);
12699 Объявляет — int32 DotResult = Compiler->Dot(InputVector, InputVector);
12700 Объявляет — int32 InnerResult = Compiler->Sub(Compiler->Constant(1), DotResult);
12701 Объявляет — int32 SaturatedInnerResult = Compiler->Saturate(InnerResult);
12702 Объявляет — int32 DerivedZ = Compiler->SquareRoot(SaturatedInnerResult);
12703 Объявляет — int32 AppendedResult = Compiler->ForceCast(Compiler->AppendVector(InputVector, DerivedZ), MCT_Float3);
12705 Возвращает AppendedResult
```

<a id="sym-1335317"></a>

## UMaterialExpressionDeriveNormalZ::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12708 · function

```
void UMaterialExpressionDeriveNormalZ::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12708–12711

```
12710 Вызывает OutCaptions.Add(TEXT("DeriveNormalZ"))
```

<a id="sym-1335318"></a>

## UMaterialExpressionConstantBiasScale::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12717 · function

```
int32 UMaterialExpressionConstantBiasScale::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12717–12725

```
12719 Если (!Input.GetTracedInput().Expression)
12721   Возвращает Compiler->Errorf(TEXT("Missing ConstantBiasScale input"))
12724 Возвращает Compiler->Mul(Compiler->Add(Compiler->Constant(Bias), Input.Compile(Compiler)), Compiler->Constant(Scale))
```

<a id="sym-1335319"></a>

## UMaterialExpressionConstantBiasScale::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12728 · function

```
void UMaterialExpressionConstantBiasScale::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 12728–12731

```
12730 Вызывает OutCaptions.Add(TEXT("ConstantBiasScale"))
```

<a id="sym-1335320"></a>

## UMaterialExpressionCustom::UMaterialExpressionCustom

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12737 · function

```
UMaterialExpressionCustom::UMaterialExpressionCustom(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12737–12753

```
12738 Инициализирует — : Super(ObjectInitializer)
12740 Записывает в Description значение TEXT("Custom")
12741 Записывает в Code значение TEXT("// The below expression will get compiled\n// into the output of this node\nfloat3(1, 1, 1)")
12743 Записывает в ShowCode значение false
12745 Записывает в OutputType значение CMOT_Float3
12747 Вызывает Inputs.Add(FCustomInput())
12748 Записывает в Inputs[0].InputName значение TEXT("")
12750 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12751   Записывает в bCollapsed значение false
```

<a id="sym-1335321"></a>

## UMaterialExpressionCustom::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12757 · function

```
int32 UMaterialExpressionCustom::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12757–12808

```
12759 Объявляет — TArray<int32> CompiledInputs;
12765 Объявляет — TArray<int8> SceneTextureInfo;
12766 Вызывает UE::MaterialTranslatorUtils::CustomExpressionSceneTextureInputFixup(this, *Code, SceneTextureInfo)
12768 Цикл — for( int32 i=0;i<Inputs.Num();i++ )
12771   Если ( Inputs[i].InputName.IsNone() )
12773     Вызывает CompiledInputs.Add(INDEX_NONE)
12775   Иначе
12777     Если (!Inputs[i].Input.GetTracedInput().Expression)
12779       Возвращает Compiler->Errorf(TEXT("Custom material %s missing input %d (%s)"), *Description, i+1, *Inputs[i].InputName.ToString())
12782     Объявляет — int32 InputCode;
12783     Если (SceneTextureInfo.Num() && SceneTextureInfo[i] == -1)
12790       Объявляет — FExpressionInput LocalInput = Inputs[i].Input;
12791       Записывает в LocalInput.OutputIndex значение 3
12792       Записывает в InputCode значение LocalInput.Compile(Compiler)
12794     Иначе
12796       Записывает в InputCode значение Inputs[i].Input.Compile(Compiler)
12799     Если ( InputCode < 0 )
12801       Возвращает InputCode
12803     Вызывает CompiledInputs.Add( InputCode )
12807 Возвращает Compiler->CustomExpression(this, OutputIndex, CompiledInputs)
```

<a id="sym-1335322"></a>

## UMaterialExpressionCustom::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12811 · function

```
void UMaterialExpressionCustom::GetCaption(TArray<FString> & OutCaptions) const
```

Передаёт управление OutCaptions.Add с аргументами Description. Сам вызов записан как отдельная инструкция.

AST · строки 12811–12814

```
12813 Вызывает OutCaptions.Add(Description)
```

<a id="sym-1335323"></a>

## UMaterialExpressionCustom::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12817 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionCustom::GetInputsView()
```

AST · строки 12817–12826

```
12819 Вызывает CachedInputs.Empty()
12820 Вызывает CachedInputs.Reserve(Inputs.Num())
12821 Цикл — for( int32 i = 0; i < Inputs.Num(); i++ )
12823   Вызывает CachedInputs.Add(&Inputs[i].Input)
12825 Возвращает CachedInputs
```

<a id="sym-1335324"></a>

## UMaterialExpressionCustom::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12828 · function

```
FExpressionInput * UMaterialExpressionCustom::GetInput(int32 InputIndex)
```

AST · строки 12828–12831

```
12830 Возвращает Inputs.IsValidIndex(InputIndex) ? &Inputs[InputIndex].Input : nullptr
```

<a id="sym-1335325"></a>

## UMaterialExpressionCustom::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12833 · function

```
FName UMaterialExpressionCustom::GetInputName(int32 InputIndex) const
```

AST · строки 12833–12840

```
12835 Если ( InputIndex < Inputs.Num() )
12837   Возвращает Inputs[InputIndex].InputName
12839 Возвращает NAME_None
```

<a id="sym-1335326"></a>

## UMaterialExpressionCustom::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12842 · function

```
void UMaterialExpressionCustom::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 12842–12871

```
12845 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
12846 Если ( PropertyThatChanged && PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(FCustomInput, InputName))
12848   Перебор — for( FCustomInput& Input : Inputs )
12850     Объявляет — FString InputName = Input.InputName.ToString();
12851     Если (InputName.ReplaceInline(TEXT(" "),TEXT("")) > 0)
12853       Записывает в Input.InputName значение *InputName
12858 Вызывает RebuildOutputs()
12860 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
12861 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Inputs) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, AdditionalOutputs))
12864   Если (GraphNode)
12866     Вызывает GraphNode->ReconstructNode()
12870 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335327"></a>

## UMaterialExpressionCustom::RebuildOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12873 · function

```
void UMaterialExpressionCustom::RebuildOutputs()
```

AST · строки 12873–12893

```
12875 Вызывает Outputs.Reset(AdditionalOutputs.Num() + 1)
12876 Если (AdditionalOutputs.Num() == 0)
12878   Записывает в bShowOutputNameOnPin значение false
12879   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
12881 Иначе
12883   Записывает в bShowOutputNameOnPin значение true
12884   Вызывает Outputs.Add(FExpressionOutput(TEXT("return")))
12885   Перебор — for (const FCustomOutput& CustomOutput : AdditionalOutputs)
12887     Если (!CustomOutput.OutputName.IsNone())
12889       Вызывает Outputs.Add(FExpressionOutput(CustomOutput.OutputName))
```

<a id="sym-1335328"></a>

## UMaterialExpressionCustom::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12895 · function

```
EMaterialValueType UMaterialExpressionCustom::GetOutputValueType(int32 OutputIndex)
```

AST · строки 12895–12922

```
12897 Объявляет — ECustomMaterialOutputType Type = CMOT_MAX;
12898 Если (OutputIndex == 0)
12900   Записывает в Type значение OutputType
12902 Иначе
12902   Если (OutputIndex >= 1 && OutputIndex - 1 < AdditionalOutputs.Num())
12904     Записывает в Type значение AdditionalOutputs[OutputIndex - 1].OutputType
12907 Выбор ветви — switch (Type)
12909   Ветка CMOT_Float1
12910     Возвращает MCT_Float
12911   Ветка CMOT_Float2
12912     Возвращает MCT_Float2
12913   Ветка CMOT_Float3
12914     Возвращает MCT_Float3
12915   Ветка CMOT_Float4
12916     Возвращает MCT_Float4
12917   Ветка CMOT_MaterialAttributes
12918     Возвращает MCT_MaterialAttributes
12919   Ветка default
12920     Возвращает MCT_Unknown
```

<a id="sym-1335329"></a>

## UMaterialExpressionCustom::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12924 · function

```
bool UMaterialExpressionCustom::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 12924–12927

```
12926 Возвращает GetOutputValueType(OutputIndex) == MCT_MaterialAttributes
```

<a id="sym-1335330"></a>

## UMaterialExpressionCustom::GetIncludeFilePaths

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12929 · function

```
void UMaterialExpressionCustom::GetIncludeFilePaths(TSet<FString> & OutIncludeFilePaths) const
```

Передаёт управление OutIncludeFilePaths.Append с аргументами IncludeFilePaths. Сам вызов записан как отдельная инструкция.

AST · строки 12929–12932

```
12931 Вызывает OutIncludeFilePaths.Append(IncludeFilePaths)
```

<a id="sym-1335331"></a>

## UMaterialExpressionCustom::HasPixelDiscard

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12934 · function

```
bool UMaterialExpressionCustom::HasPixelDiscard() const
```

AST · строки 12934–12938

```
12936 Возвращает ContainsClipInstruction == CMCI_Yes || (ContainsClipInstruction == CMCI_Search && (Code.Contains(TEXT("clip("), ESearchCase::CaseSensitive) || Code.Contains(TEXT("discard"), ESearchCase::CaseSensitive)))
```

<a id="sym-1335332"></a>

## UMaterialExpressionCustom::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 12941 · function

```
void UMaterialExpressionCustom::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 12941–13153

```
12943 Вызывает Super::Serialize(Record)
12944 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
12946 Вызывает UnderlyingArchive.UsingCustomVersion(FRenderingObjectVersion::GUID)
12947 Вызывает UnderlyingArchive.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
12948 Вызывает UnderlyingArchive.UsingCustomVersion(FNaniteResearchStreamObjectVersion::GUID)
12951 Объявляет — const FString PreFixUp = Code;
12953 Объявляет — bool bDidUpdate = false;
12955 Если (UnderlyingArchive.UEVer() < VER_UE4_INSTANCED_STEREO_UNIFORM_UPDATE)
12958   Если (Code.ReplaceInline(TEXT("Parameters.WorldPosition"), TEXT("Parameters.AbsoluteWorldPosition"), ESearchCase::CaseSensitive) > 0)
12960     Записывает в bDidUpdate значение true
12964 Иначе
12964   Если (UnderlyingArchive.UEVer() < VER_UE4_INSTANCED_STEREO_UNIFORM_REFACTOR)
12967     Объявляет — static const FString UniformMembers[] = { FString("FieldOfViewWideAngles"), FString("PrevFieldOfViewWideAngles"), FString("ViewRectMin"), FString("ViewSizeAndInvSize"), FString("BufferSizeAndInvSize"), FString("ExposureScale"), FString("DiffuseOverrideParameter"), FString("SpecularOverrideParameter"), FString("NormalOverrideParameter"), FString("RoughnessOverrideParameter"), FString("PrevFrameGameTime"), FString("PrevFrameRealTime"), FString("OutOfBoundsMask"), FString("WorldCameraMovementSinceLastFrame"), FString("CullingSign"), FString("NearPlane"), FString("GameTime"), FString("RealTime"), FString("Random"), FString("FrameNumber"), FString("CameraCut"), FString("UseLightmaps"), FString("UnlitViewmodeMask"), FString("DirectionalLightColor"), FString("DirectionalLightDirection"), FString("DirectionalLightShadowTransition"), FString("DirectionalLightShadowSize"), FString("DirectionalLightScreenToShadow"), FString("DirectionalLightShadowDistances"), FString("UpperSkyColor"), FString("LowerSkyColor"), FString("TranslucencyLightingVolumeMin"), FString("TranslucencyLightingVolumeInvSize"), FString("TemporalAAParams"), FString("CircleDOFParams"), FString("DepthOfFieldFocalDistance"), FString("DepthOfFieldScale"), FString("DepthOfFieldFocalLength"), FString("DepthOfFieldFocalRegion"), FString("DepthOfFieldNearTransitionRegion"), FString("DepthOfFieldFarTransitionRegion"), FString("MotionBlurNormalizedToPixel"), FString("GeneralPurposeTweak"), FString("DemosaicVposOffset"), FString("IndirectLightingColorScale"), FString("HDR32bppEncodingMode"), FString("AtmosphericFogSunDirection"), FString("AtmosphericFogSunPower"), FString("AtmosphericFogPower"), FString("AtmosphericFogDensityScale"), FString("AtmosphericFogDensityOffset"), FString("AtmosphericFogGroundOffset"), FString("AtmosphericFogDistanceScale"), FString("AtmosphericFogAltitudeScale"), FString("AtmosphericFogHeightScaleRayleigh"), FString("AtmosphericFogStartDistance"), FString("AtmosphericFogDistanceOffset"), FString("AtmosphericFogSunDiscScale"), FString("AtmosphericFogRenderMask"), FString("AtmosphericFogInscatterAltitudeSampleNum"), FString("AtmosphericFogSunColor"), FString("AmbientCubemapTint"), FString("AmbientCubemapIntensity"), FString("RenderTargetSize"), FString("SkyLightParameters"), FString("SceneFString(TEXTureMinMax"), FString("SkyLightColor"), FString("SkyIrradianceEnvironmentMap"), FString("MobilePreviewMode"), FString("HMDEyePaddingOffset"), FString("DirectionalLightShadowFString(TEXTure"), FString("SamplerState"), };
13042     Объявляет — const FString ViewUniformName("View.");
13043     Объявляет — const FString FrameUniformName("Frame.");
13044     Перебор — for (const FString& Member : UniformMembers)
13046       Объявляет — const FString SearchString = FrameUniformName + Member;
13047       Объявляет — const FString ReplaceString = ViewUniformName + Member;
13048       Если (Code.ReplaceInline(*SearchString, *ReplaceString, ESearchCase::CaseSensitive) > 0)
13050         Записывает в bDidUpdate значение true
13055 Если (UnderlyingArchive.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::RemovedRenderTargetSize)
13057   Если (Code.ReplaceInline(TEXT("View.RenderTargetSize"), TEXT("View.BufferSizeAndInvSize.xy"), ESearchCase::CaseSensitive) > 0)
13059     Записывает в bDidUpdate значение true
13063 Если (UnderlyingArchive.CustomVer(FNaniteResearchStreamObjectVersion::GUID) < FNaniteResearchStreamObjectVersion::LWCTypesInShaders)
13065   Объявляет — static const TCHAR* UniformMembers[] = { TEXT("WorldToClip"), TEXT("ClipToWorld"), TEXT("ScreenToWorld"), TEXT("PrevClipToWorld"), TEXT("WorldCameraOrigin"), TEXT("WorldViewOrigin"), TEXT("PrevWorldCameraOrigin"), TEXT("PrevWorldViewOrigin"), TEXT("PreViewTranslation"), TEXT("PrevPreViewTranslation"), };
13079   Перебор — for (const TCHAR* Member : UniformMembers)
13081     Объявляет — const FString ViewSearchString = FString("View.") + Member;
13082     Объявляет — const FString ReplaceString = FString("DFDemote(ResolvedView.") + Member + FString(")");
13084     Если (Code.ReplaceInline(*ViewSearchString, *ReplaceString, ESearchCase::CaseSensitive) > 0)
13086       Записывает в bDidUpdate значение true
13094   Если (Code.ReplaceInline(TEXT("ResolvedDFDemote(ResolvedView."), TEXT("DFDemote(ResolvedView."), ESearchCase::CaseSensitive) > 0)
13096     Записывает в bDidUpdate значение true
13099   Объявляет — static const TCHAR* GlobalExpressionsToReplace[] = { TEXT("GetPrimitiveData(Parameters).WorldToLocal"), TEXT("GetPrimitiveData(Parameters).LocalToWorld"), TEXT("GetPrimitiveData(Parameters.PrimitiveId).WorldToLocal"), TEXT("GetPrimitiveData(Parameters.PrimitiveId).LocalToWorld"), TEXT("Parameters.AbsoluteWorldPosition"), };
13107   Объявляет — static const TCHAR* GlobalExpressionsReplacement[] = { TEXT("GetWorldToLocal(Parameters)"), TEXT("GetLocalToWorld(Parameters)"), TEXT("GetWorldToLocal(Parameters)"), TEXT("GetLocalToWorld(Parameters)"), TEXT("GetWorldPosition(Parameters)"), };
13116   Объявляет — int NumGlobalExpressionsToReplace = sizeof(GlobalExpressionsToReplace)/sizeof(GlobalExpressionsToReplace[0]);
13117   Цикл — for (int Index = 0; Index < NumGlobalExpressionsToReplace; Index++)
13119     Если (Code.ReplaceInline(GlobalExpressionsToReplace[Index], GlobalExpressionsReplacement[Index], ESearchCase::CaseSensitive) > 0)
13121       Записывает в bDidUpdate значение true
13125   Объявляет — static const TCHAR* GlobalExpressionsToDemote[] = { TEXT("GetWorldPosition(Parameters)"), TEXT("GetPrevWorldPosition(Parameters)"), TEXT("GetObjectWorldPosition(Parameters)"), TEXT("GetWorldToLocal(Parameters)"), TEXT("GetLocalToWorld(Parameters)") };
13134   Перебор — for (const TCHAR* Expression : GlobalExpressionsToDemote)
13136     Объявляет — const FString ReplaceString = FString::Printf(TEXT("WSDemote(%s)"), Expression);
13137     Если (Code.ReplaceInline(Expression, *ReplaceString, ESearchCase::CaseSensitive) > 0)
13139       Записывает в bDidUpdate значение true
13144 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13146   Если (bDidUpdate)
13148     Обновляет Desc операцией += с TEXT("\n*** Original source before expression upgrade ***\n")
13149     Обновляет Desc операцией += с PreFixUp
13150     Вызывает UE_LOGF(LogMaterial, Log, "Uniform references updated for custom material expression %ls.", *Description)
```

<a id="sym-1335333"></a>

## UMaterialFunctionInterfaceEditorOnlyData::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13158 · function

```
void UMaterialFunctionInterfaceEditorOnlyData::Serialize(FArchive & Ar)
```

AST · строки 13158–13174

```
13160 Вызывает Super::Serialize(Ar)
13162 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13163   Если (!IsTemplate())
13167     Объявляет — UMaterialFunctionInterface* MFInterface = CastChecked<UMaterialFunctionInterface>(GetOuter());
13168     Если (MFInterface->EditorOnlyData != this)
13170       Записывает в MFInterface->EditorOnlyData значение this
```

<a id="sym-1335334"></a>

## UMaterialExpressionSwitch::UMaterialExpressionSwitch

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13179 · function

```
UMaterialExpressionSwitch::UMaterialExpressionSwitch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13179–13188

```
13180 Инициализирует — : Super(ObjectInitializer)
13182 Вызывает Inputs.Add(FSwitchCustomInput())
13183 Записывает в Inputs[0].InputName значение TEXT("")
13185 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13186   Записывает в bCollapsed значение false
```

<a id="sym-1335335"></a>

## UMaterialExpressionSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13191 · function

```
int32 UMaterialExpressionSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 13191–13214

```
13194 Объявляет — int32 CompiledSwitchValue = SwitchValue.GetTracedInput().Expression ? SwitchValue.Compile(Compiler) : Compiler->Constant(ConstSwitchValue);
13195 Объявляет — int32 CompiledDefault = Default.GetTracedInput().Expression ? Default.Compile(Compiler) : Compiler->Constant(ConstDefault);
13197 Объявляет — TArray<int32> CompiledInputs;
13199 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
13201   Если (!Inputs[i].Input.GetTracedInput().Expression)
13203     Возвращает Compiler->Errorf(TEXT("Texture Multiplexer missing input %d (%s)"), i + 1, *Inputs[i].InputName.ToString())
13205   Объявляет — int32 InputCode = Inputs[i].Input.Compile(Compiler);
13206   Если (InputCode < 0)
13208     Возвращает InputCode
13210   Вызывает CompiledInputs.Add(InputCode)
13213 Возвращает Compiler->Switch(CompiledSwitchValue, CompiledDefault, CompiledInputs)
```

<a id="sym-1335336"></a>

## UMaterialExpressionSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13217 · function

```
void UMaterialExpressionSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

Передаёт управление OutCaptions.Add с аргументами Description. Сам вызов записан как отдельная инструкция.

AST · строки 13217–13220

```
13219 Вызывает OutCaptions.Add(Description)
```

<a id="sym-1335337"></a>

## UMaterialExpressionSwitch::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13223 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionSwitch::GetInputsView()
```

AST · строки 13223–13234

```
13225 Вызывает CachedInputs.Empty()
13226 Вызывает CachedInputs.Reserve(2 + Inputs.Num())
13227 Вызывает CachedInputs.Add(&SwitchValue)
13228 Вызывает CachedInputs.Add(&Default)
13229 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
13231   Вызывает CachedInputs.Add(&Inputs[i].Input)
13233 Возвращает CachedInputs
```

<a id="sym-1335338"></a>

## UMaterialExpressionSwitch::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13236 · function

```
FExpressionInput * UMaterialExpressionSwitch::GetInput(int32 InputIndex)
```

AST · строки 13236–13251

```
13238 Если (InputIndex < 0 || InputIndex > Inputs.Num() + 1)
13240   Возвращает nullptr
13242 Выбор ветви — switch (InputIndex)
13244   Ветка 0
13245     Возвращает &SwitchValue
13246   Ветка 1
13247     Возвращает &Default
13248   Ветка default
13249     Возвращает &Inputs[InputIndex - 2].Input
```

<a id="sym-1335339"></a>

## UMaterialExpressionSwitch::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13253 · function

```
FName UMaterialExpressionSwitch::GetInputName(int32 InputIndex) const
```

AST · строки 13253–13268

```
13255 Если (InputIndex < 0 || InputIndex > Inputs.Num() + 1)
13257   Возвращает NAME_None
13259 Выбор ветви — switch (InputIndex)
13261   Ветка 0
13262     Возвращает GET_MEMBER_NAME_STRING_CHECKED(ThisClass, SwitchValue)
13263   Ветка 1
13264     Возвращает GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Default)
13265   Ветка default
13266     Возвращает Inputs[InputIndex - 2].InputName
```

<a id="sym-1335340"></a>

## UMaterialExpressionSwitch::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13270 · function

```
void UMaterialExpressionSwitch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 13270–13297

```
13273 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
13274 Если (PropertyThatChanged && PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(FCustomInput, InputName))
13276   Перебор — for (FSwitchCustomInput& Input : Inputs)
13278     Объявляет — FString InputName = Input.InputName.ToString();
13279     Если (InputName.ReplaceInline(TEXT(" "), TEXT("")) > 0)
13281       Записывает в Input.InputName значение *InputName
13286 Вызывает RebuildOutputs()
13288 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, Inputs))
13290   Если (GraphNode)
13292     Вызывает GraphNode->ReconstructNode()
13296 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335341"></a>

## UMaterialExpressionSwitch::RebuildOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13299 · function

```
void UMaterialExpressionSwitch::RebuildOutputs()
```

AST · строки 13299–13304

```
13301 Вызывает Outputs.Reset(1)
13302 Записывает в bShowOutputNameOnPin значение false
13303 Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1335342"></a>

## UMaterialExpressionSwitch::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13308 · function

```
void UMaterialExpressionSwitch::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 13308–13316

```
13310 Вызывает Super::Serialize(Record)
13311 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
13313 Вызывает UnderlyingArchive.UsingCustomVersion(FRenderingObjectVersion::GUID)
13314 Вызывает UnderlyingArchive.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
13315 Вызывает UnderlyingArchive.UsingCustomVersion(FNaniteResearchStreamObjectVersion::GUID)
```

<a id="sym-1335343"></a>

## MaterialFunctionInterface::GetEditorOnlyDataName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13323 · function

```
FString MaterialFunctionInterface::GetEditorOnlyDataName(const TCHAR * InMaterialName)
```

AST · строки 13323–13326

```
13325 Возвращает FString::Printf(TEXT("%sEditorOnlyData"), InMaterialName)
```

<a id="sym-1335344"></a>

## UMaterialFunctionInterface::PostInitProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13329 · function

```
void UMaterialFunctionInterface::PostInitProperties()
```

AST · строки 13329–13344

```
13331 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13334   Объявляет — UObject* EOData = UE::EditorOptional::CreateEditorOptionalObject(this, GetEditorOnlyDataClass(), *MaterialFunctionInterface::GetEditorOnlyDataName(*GetName()));
13335   Записывает в EditorOnlyData значение CastChecked<UMaterialFunctionInterfaceEditorOnlyData>(EOData)
13337 Вызывает Super::PostInitProperties()
13340 Если (!IsTemplate())
13342   Записывает в StateId значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::InterfaceInit)
```

<a id="sym-1335345"></a>

## UMaterialFunctionInterface::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13346 · function

```
void UMaterialFunctionInterface::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 13346–13357

```
13348 Вызывает Super::PostDuplicate(bDuplicateForPIE)
13350 Объявляет — static const auto CVarDuplicateVerbatim = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.MaterialsDuplicateVerbatim"));
13351 Объявляет — const bool bKeepStateId = StateId.IsValid() && HasAnyFlags(RF_WasLoaded) && CVarDuplicateVerbatim->GetValueOnAnyThread();
13352 Если (!bKeepStateId)
13355   Записывает в StateId значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::InterfaceDuplicate)
```

<a id="sym-1335346"></a>

## UMaterialFunctionInterface::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13359 · function

```
void UMaterialFunctionInterface::PostLoad()
```

AST · строки 13359–13390

```
13361 Вызывает Super::PostLoad()
13363 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13364   Если (EditorOnlyData && !GetPackage()->HasAnyPackageFlags(PKG_Cooked))
13367     Объявляет — const FString EditorOnlyDataName = MaterialFunctionInterface::GetEditorOnlyDataName(*GetName());
13368     Если (EditorOnlyData->GetName() != EditorOnlyDataName)
13370       Объявляет — UMaterialFunctionInterfaceEditorOnlyData* CorrectEditorOnlyDataObj = Cast<UMaterialFunctionInterfaceEditorOnlyData>(StaticFindObject(EditorOnlyData->GetClass(), EditorOnlyData->GetOuter(), *EditorOnlyDataName, EFindObjectFlags::ExactClass));
13371       Если (CorrectEditorOnlyDataObj)
13374         Объявляет — TArray<uint8> Data;
13375         Объявляет — FObjectWriter Ar(EditorOnlyData, Data);
13376         Вызывает FObjectReader(CorrectEditorOnlyDataObj, Data)
13379         Записывает в EditorOnlyData значение CorrectEditorOnlyDataObj
13386 Если (!StateId.IsValid())
13388   Записывает в StateId значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::InterfacePostLoad)
```

<a id="sym-1335347"></a>

## UMaterialFunctionInterface::DeclareConstructClasses

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13393 · function

```
void UMaterialFunctionInterface::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 13393–13397

```
13395 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
13396 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMaterialFunctionInterfaceEditorOnlyData::StaticClass()))
```

<a id="sym-1335348"></a>

## UMaterialFunctionInterface::GetAssetRegistryTags

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13400 · function

```
void UMaterialFunctionInterface::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 13400–13415

```
13402 Вызывает Super::GetAssetRegistryTags(Context)
13404 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13405   Перебор — for (FName TagName : { GET_MEMBER_NAME_CHECKED(UMaterialFunctionInterface, CombinedInputTypes), GET_MEMBER_NAME_CHECKED(UMaterialFunctionInterface, CombinedOutputTypes)})
13409     Если (FAssetRegistryTag* AssetTag = Context.FindTag(TagName); AssetTag)
13411       Записывает в AssetTag->Type значение UObject::FAssetRegistryTag::TT_Hidden
```

<a id="sym-1335349"></a>

## UMaterialFunctionInterface::Rename

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13417 · function

```
bool UMaterialFunctionInterface::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 13417–13429

```
13419 Объявляет — bool bRenamed = Super::Rename(NewName, NewOuter, Flags);
13420 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13422   Если (bRenamed && NewName && EditorOnlyData)
13424     Объявляет — FString EditorOnlyDataName = MaterialFunctionInterface::GetEditorOnlyDataName(NewName);
13425     Записывает в bRenamed значение EditorOnlyData->Rename(*EditorOnlyDataName, nullptr, Flags)
13428 Возвращает bRenamed
```

<a id="sym-1335350"></a>

## UMaterialFunctionInterface::GetBaseFunctionInterface

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13431 · function

```
UMaterialFunctionInterface * UMaterialFunctionInterface::GetBaseFunctionInterface()
```

Возвращает результат GetBaseFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13431–13434

```
13433 Возвращает GetBaseFunction()
```

<a id="sym-1335351"></a>

## UMaterialFunctionInterface::GetBaseFunctionInterface

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13436 · function

```
const UMaterialFunctionInterface * UMaterialFunctionInterface::GetBaseFunctionInterface() const
```

Возвращает результат GetBaseFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13436–13439

```
13438 Возвращает GetBaseFunction()
```

<a id="sym-1335352"></a>

## UMaterialFunctionInterface::GetExpressions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13443 · function

```
TConstArrayView<TObjectPtr<UMaterialExpression>> UMaterialFunctionInterface::GetExpressions() const
```

AST · строки 13443–13451

```
13445 Объявляет — const UMaterialFunction* BaseFunction = GetBaseFunction();
13446 Если (BaseFunction)
13448   Возвращает BaseFunction->GetExpressions()
13450 Возвращает TConstArrayView<TObjectPtr<UMaterialExpression>>()
```

<a id="sym-1335353"></a>

## UMaterialFunctionInterface::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13457 · function

```
const FString & UMaterialFunctionInterface::GetDescription() const
```

Границы Ctags · строки 13457–13466

```
13459 Объявляет — const UMaterialFunction* BaseFunction = GetBaseFunction();
13460 Если (BaseFunction)
13462   Возвращает BaseFunction->Description
13464 Объявляет — static const FString EmptyString;
13465 Возвращает EmptyString
```

<a id="sym-1335354"></a>

## UMaterialFunctionInterface::GetReentrantFlag

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13468 · function

```
bool UMaterialFunctionInterface::GetReentrantFlag() const
```

AST · строки 13468–13476

```
13470 Объявляет — const UMaterialFunction* BaseFunction = GetBaseFunction();
13471 Если (BaseFunction)
13473   Возвращает BaseFunction->GetReentrantFlag()
13475 Возвращает false
```

<a id="sym-1335355"></a>

## UMaterialFunctionInterface::SetReentrantFlag

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13478 · function

```
void UMaterialFunctionInterface::SetReentrantFlag(bool bIsReentrant)
```

AST · строки 13478–13485

```
13480 Объявляет — UMaterialFunction* BaseFunction = GetBaseFunction();
13481 Если (BaseFunction)
13483   Вызывает BaseFunction->SetReentrantFlag(bIsReentrant)
```

<a id="sym-1335356"></a>

## UMaterialFunctionInterface::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13487 · function

```
void UMaterialFunctionInterface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 13487–13496

```
13489 Ветка препроцессора — #if 0 // temporary to unblock people, tracked as UE-109810
13491   Объявляет — FMaterialUpdateContext UpdateContext;
13492   Вызывает ForceRecompileForRendering(UpdateContext, nullptr)
13495 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335357"></a>

## UMaterialFunctionInterface::ForceRecompileForRendering

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13498 · function

```
void UMaterialFunctionInterface::ForceRecompileForRendering(FMaterialUpdateContext & UpdateContext,UMaterial * InPreviewMaterial)
```

AST с фрагментами · строки 13498–13550

```
13500 Обновляет TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialFunctionInterface::ForceRecompileForRendering) операцией //@todo - recreate guid only when needed, not when a comment changes StateId = с CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::Compile)
13506 Цикл — for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
13508   Объявляет — UMaterialInterface* CurrentMaterialInterface = *It;
13509   Если (CurrentMaterialInterface == InPreviewMaterial)
13511     Переходит к следующей итерации — continue;
13514   Объявляет — bool bRecompile = false;
13519   Если (InPreviewMaterial && !InPreviewMaterial->bIsPreviewMaterial)
13521     Объявляет — UMaterial* CurrentMaterial = Cast<UMaterial>(CurrentMaterialInterface);
13522     Если (CurrentMaterial && CurrentMaterial->bIsPreviewMaterial)
13524       Записывает в bRecompile значение true
13528   Если (!bRecompile)
13530     Объявляет — UMaterialFunctionInterface* Self = this;
13531     Вызывает CurrentMaterialInterface->IterateDependentFunctions( [Self, &bRecompile](UMaterialFunctionInterface* InFunction) { if (InFunction == Self) { bRecompile = true; return false; } return true; })
13543   Если (bRecompile)
13546     Вызывает UpdateContext.AddMaterialInterface(CurrentMaterialInterface)
13547     Вызывает CurrentMaterialInterface->ForceRecompileForRendering(EMaterialShaderPrecompileMode::None)
```

<a id="sym-1335358"></a>

## UMaterialFunctionInterface::ForceRecompileForRendering::__anonfc0f4f1b0502

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13533 · function

```
UMaterialFunctionInterface::ForceRecompileForRendering::__anonfc0f4f1b0502(UMaterialFunctionInterface* InFunction)
```

Лямбда AST · строки 13533–13540

```
13532 Захват лямбды — [Self, &bRecompile]
13534 Если (InFunction == Self)
13536   Записывает в bRecompile значение true
13537   Возвращает false
13539 Возвращает true
```

<a id="sym-1335359"></a>

## UMaterialFunctionInterface::GetParameterOverrideValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13552 · function

```
bool UMaterialFunctionInterface::GetParameterOverrideValue(EMaterialParameterType Type,const FName & ParameterName,FMaterialParameterMetadata & OutValue,FMFRecursionGuard RecursionGuard) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13552–13555

```
13554 Возвращает false
```

<a id="sym-1335360"></a>

## UMaterialFunctionInterface::OverrideNamedScalarParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13557 · function

```
bool UMaterialFunctionInterface::OverrideNamedScalarParameter(const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue)
```

AST · строки 13557–13566

```
13559 Объявляет — FMaterialParameterMetadata Meta;
13560 Если (GetParameterOverrideValue(EMaterialParameterType::Scalar, ParameterInfo.GetName(), Meta))
13562   Записывает в OutValue значение Meta.Value.AsScalar()
13563   Возвращает true
13565 Возвращает false
```

<a id="sym-1335361"></a>

## UMaterialFunctionInterface::OverrideNamedVectorParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13568 · function

```
bool UMaterialFunctionInterface::OverrideNamedVectorParameter(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue)
```

AST · строки 13568–13577

```
13570 Объявляет — FMaterialParameterMetadata Meta;
13571 Если (GetParameterOverrideValue(EMaterialParameterType::Vector, ParameterInfo.GetName(), Meta))
13573   Записывает в OutValue значение Meta.Value.AsLinearColor()
13574   Возвращает true
13576 Возвращает false
```

<a id="sym-1335362"></a>

## UMaterialFunctionInterface::OverrideNamedTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13579 · function

```
bool UMaterialFunctionInterface::OverrideNamedTextureParameter(const FHashedMaterialParameterInfo & ParameterInfo,class UTexture * & OutValue)
```

AST · строки 13579–13588

```
13581 Объявляет — FMaterialParameterMetadata Meta;
13582 Если (GetParameterOverrideValue(EMaterialParameterType::Texture, ParameterInfo.GetName(), Meta))
13584   Записывает в OutValue значение Meta.Value.Texture
13585   Возвращает true
13587 Возвращает false
```

<a id="sym-1335363"></a>

## UMaterialFunctionInterface::OverrideNamedTextureCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13590 · function

```
bool UMaterialFunctionInterface::OverrideNamedTextureCollectionParameter(const FHashedMaterialParameterInfo & ParameterInfo,class UTextureCollection * & OutValue)
```

AST · строки 13590–13599

```
13592 Объявляет — FMaterialParameterMetadata Meta;
13593 Если (GetParameterOverrideValue(EMaterialParameterType::TextureCollection, ParameterInfo.GetName(), Meta))
13595   Записывает в OutValue значение Meta.Value.TextureCollection
13596   Возвращает true
13598 Возвращает false
```

<a id="sym-1335364"></a>

## UMaterialFunctionInterface::OverrideNamedRuntimeVirtualTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13601 · function

```
bool UMaterialFunctionInterface::OverrideNamedRuntimeVirtualTextureParameter(const FHashedMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * & OutValue)
```

AST · строки 13601–13610

```
13603 Объявляет — FMaterialParameterMetadata Meta;
13604 Если (GetParameterOverrideValue(EMaterialParameterType::RuntimeVirtualTexture, ParameterInfo.GetName(), Meta))
13606   Записывает в OutValue значение Meta.Value.RuntimeVirtualTexture
13607   Возвращает true
13609 Возвращает false
```

<a id="sym-1335365"></a>

## UMaterialFunctionInterface::OverrideNamedSparseVolumeTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13612 · function

```
bool UMaterialFunctionInterface::OverrideNamedSparseVolumeTextureParameter(const FHashedMaterialParameterInfo & ParameterInfo,class USparseVolumeTexture * & OutValue)
```

AST · строки 13612–13621

```
13614 Объявляет — FMaterialParameterMetadata Meta;
13615 Если (GetParameterOverrideValue(EMaterialParameterType::SparseVolumeTexture, ParameterInfo.GetName(), Meta))
13617   Записывает в OutValue значение Meta.Value.SparseVolumeTexture
13618   Возвращает true
13620 Возвращает false
```

<a id="sym-1335366"></a>

## UMaterialFunctionInterface::OverrideNamedFontParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13623 · function

```
bool UMaterialFunctionInterface::OverrideNamedFontParameter(const FHashedMaterialParameterInfo & ParameterInfo,class UFont * & OutFontValue,int32 & OutFontPage)
```

AST · строки 13623–13633

```
13625 Объявляет — FMaterialParameterMetadata Meta;
13626 Если (GetParameterOverrideValue(EMaterialParameterType::Font, ParameterInfo.GetName(), Meta))
13628   Записывает в OutFontValue значение Meta.Value.Font.Value
13629   Записывает в OutFontPage значение Meta.Value.Font.Page
13630   Возвращает true
13632 Возвращает false
```

<a id="sym-1335367"></a>

## UMaterialFunctionInterface::OverrideNamedStaticSwitchParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13635 · function

```
bool UMaterialFunctionInterface::OverrideNamedStaticSwitchParameter(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,FGuid & OutExpressionGuid)
```

AST · строки 13635–13645

```
13637 Объявляет — FMaterialParameterMetadata Meta;
13638 Если (GetParameterOverrideValue(EMaterialParameterType::StaticSwitch, ParameterInfo.GetName(), Meta))
13640   Записывает в OutExpressionGuid значение Meta.ExpressionGuid
13641   Записывает в OutValue значение Meta.Value.AsStaticSwitch()
13642   Возвращает true
13644 Возвращает false
```

<a id="sym-1335368"></a>

## UMaterialFunctionInterface::OverrideNamedParameterCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13647 · function

```
bool UMaterialFunctionInterface::OverrideNamedParameterCollectionParameter(const FHashedMaterialParameterInfo & ParameterInfo,class UMaterialParameterCollection * & OutValue)
```

AST · строки 13647–13656

```
13649 Объявляет — FMaterialParameterMetadata Meta;
13650 Если (GetParameterOverrideValue(EMaterialParameterType::ParameterCollection, ParameterInfo.GetName(), Meta))
13652   Записывает в OutValue значение Meta.Value.ParameterCollection
13653   Возвращает true
13655 Возвращает false
```

<a id="sym-1335369"></a>

## UMaterialFunctionInterface::OverrideNamedStaticComponentMaskParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13658 · function

```
bool UMaterialFunctionInterface::OverrideNamedStaticComponentMaskParameter(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutR,bool & OutG,bool & OutB,bool & OutA,FGuid & OutExpressionGuid)
```

AST · строки 13658–13671

```
13660 Объявляет — FMaterialParameterMetadata Meta;
13661 Если (GetParameterOverrideValue(EMaterialParameterType::Scalar, ParameterInfo.GetName(), Meta))
13663   Записывает в OutExpressionGuid значение Meta.ExpressionGuid
13664   Записывает в OutR значение Meta.Value.Bool[0]
13665   Записывает в OutG значение Meta.Value.Bool[1]
13666   Записывает в OutB значение Meta.Value.Bool[2]
13667   Записывает в OutA значение Meta.Value.Bool[3]
13668   Возвращает true
13670 Возвращает false
```

<a id="sym-1335370"></a>

## UMaterialFunctionInterface::GetEditorOnlyDataClass

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13675 · function

```
const UClass * UMaterialFunctionInterface::GetEditorOnlyDataClass() const
```

Возвращает результат UMaterialFunctionInterfaceEditorOnlyData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13675–13678

```
13677 Возвращает UMaterialFunctionInterfaceEditorOnlyData::StaticClass()
```

<a id="sym-1335371"></a>

## UMaterialFunctionEditorOnlyData::PreSave

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13685 · function

```
void UMaterialFunctionEditorOnlyData::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 13685–13698

```
13687 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13689   Если (ExpressionCollection.Expressions.Remove(nullptr))
13691     Вызывает UE_LOGF(LogMaterial, Warning, "Material Function %ls editor only data contained null expression and some expressions may be missing. " "Please close and reopen this Material Function and verify it is still valid.", *GetFullName())
13697 Вызывает UMaterialFunctionInterfaceEditorOnlyData::PreSave(ObjectSaveContext)
```

<a id="sym-1335372"></a>

## UMaterialFunction::UMaterialFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13703 · function

```
UMaterialFunction::UMaterialFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13703–13714

```
13704 Инициализирует — : Super(ObjectInitializer)
13706 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13707   Вызывает LibraryCategoriesText.Add(LOCTEXT("Misc", "Misc"))
13709 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13710   Записывает в PreviewMaterial значение nullptr
13711   Записывает в ThumbnailInfo значение nullptr
13712   Записывает в bAllExpressionsLoadedCorrectly значение true
```

<a id="sym-1335373"></a>

## UMaterialFunction::GetPreviewMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13717 · function

```
UMaterialInterface * UMaterialFunction::GetPreviewMaterial()
```

AST · строки 13717–13756

```
13719 Если ( nullptr == PreviewMaterial )
13721   Записывает в PreviewMaterial значение NewObject<UMaterial>(this, NAME_None, RF_Transient | RF_Public)
13722   Записывает в PreviewMaterial->bIsPreviewMaterial значение true
13724   Вызывает PreviewMaterial->AssignExpressionCollection(GetExpressionCollection())
13726   Вызывает PreviewMaterial->UpdateCachedExpressionData()
13729   Объявляет — UMaterialExpressionFunctionOutput* PreviewOutput = nullptr;
13730   Перебор — for (UMaterialExpression* Expression : GetExpressions())
13732     Объявляет — UMaterialExpressionFunctionOutput* Output = Cast<UMaterialExpressionFunctionOutput>(Expression);
13733     Если (Output && (!PreviewOutput || Output->bLastPreviewed))
13735       Записывает в PreviewOutput значение Output
13736       Если (Output->bLastPreviewed)
13738         Выходит из ближайшего цикла или switch — break;
13744   Если (PreviewOutput != nullptr)
13746     Вызывает PreviewOutput->ConnectToPreviewMaterial(PreviewMaterial, 0)
13749   Записывает в PreviewMaterial->MaterialDomain значение PreviewMaterialDomain
13752   Вызывает PreviewMaterial->PreEditChange(nullptr)
13753   Вызывает PreviewMaterial->PostEditChange()
13755 Возвращает PreviewMaterial
```

<a id="sym-1335374"></a>

## UMaterialFunction::UpdateInputOutputTypes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13758 · function

```
void UMaterialFunction::UpdateInputOutputTypes()
```

AST · строки 13758–13777

```
13760 Записывает в CombinedInputTypes значение {}
13761 Записывает в CombinedOutputTypes значение {}
13763 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
13765   Объявляет — UMaterialExpressionFunctionOutput* OutputExpression = Cast<UMaterialExpressionFunctionOutput>(CurrentExpression);
13766   Объявляет — UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(CurrentExpression);
13768   Если (InputExpression)
13770     Обновляет CombinedInputTypes операцией |= с InputExpression->GetInputValueType(0)
13772   Иначе
13772     Если (OutputExpression)
13774       Обновляет CombinedInputTypes операцией |= с OutputExpression->GetOutputValueType(0)
```

<a id="sym-1335375"></a>

## UMaterialFunction::UpdateDependentFunctionCandidates

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13780 · function

```
void UMaterialFunction::UpdateDependentFunctionCandidates()
```

AST · строки 13780–13790

```
13782 Вызывает DependentFunctionExpressionCandidates.Reset()
13783 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
13785   Если (UMaterialExpressionMaterialFunctionCall* MaterialFunctionExpression = Cast<UMaterialExpressionMaterialFunctionCall>(CurrentExpression))
13787     Вызывает DependentFunctionExpressionCandidates.Add(MaterialFunctionExpression)
```

<a id="sym-1335376"></a>

## UMaterialFunction::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13793 · function

```
void UMaterialFunction::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 13793–13811

```
13795 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
13797 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMaterialFunction, bEnableNewHLSLGenerator))
13799   Если (EditorMaterial)
13801     Записывает в EditorMaterial->bEnableNewHLSLGenerator значение bEnableNewHLSLGenerator
13807 Если (PropertyChangedEvent.Property && MaterialGraph)
13809   Вызывает MaterialGraph->NotifyGraphChanged()
```

<a id="sym-1335377"></a>

## UMaterialFunction::ForceRecompileForRendering

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13813 · function

```
void UMaterialFunction::ForceRecompileForRendering(FMaterialUpdateContext & UpdateContext,UMaterial * InPreviewMaterial)
```

AST · строки 13813–13821

```
13815 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13816   Вызывает UpdateInputOutputTypes()
13817   Вызывает UpdateDependentFunctionCandidates()
13820 Вызывает Super::ForceRecompileForRendering(UpdateContext, InPreviewMaterial)
```

<a id="sym-1335378"></a>

## UMaterialFunction::PreSave

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13825 · function

```
void UMaterialFunction::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 13825–13837

```
13827 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13828   Если (DependentFunctionExpressionCandidates.Remove(nullptr))
13830     Вызывает UE_LOGF(LogMaterial, Warning, "Material Function %ls contained some null dependent function expression calls. " "Please close and reopen this Material Function and verify it is still valid.", *GetFullName())
13836 Вызывает UMaterialFunctionInterface::PreSave(ObjectSaveContext)
```

<a id="sym-1335379"></a>

## UMaterialFunction::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13839 · function

```
void UMaterialFunction::Serialize(FArchive & Ar)
```

AST · строки 13839–13877

```
13841 Вызывает Super::Serialize(Ar)
13843 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
13845 Ветка препроцессора — #if WITH_EDITOR
13846   Если (Ar.UEVer() < VER_UE4_FLIP_MATERIAL_COORDS)
13848     Вызывает GMaterialFunctionsThatNeedExpressionsFlipped.Set(this)
13850   Иначе
13850     Если (Ar.UEVer() < VER_UE4_FIX_MATERIAL_COORDS)
13852       Вызывает GMaterialFunctionsThatNeedCoordinateCheck.Set(this)
13854     Иначе
13854       Если (Ar.UEVer() < VER_UE4_FIX_MATERIAL_COMMENTS)
13856         Вызывает GMaterialFunctionsThatNeedCommentFix.Set(this)
13859   Если (Ar.UEVer() < VER_UE4_ADD_LINEAR_COLOR_SAMPLER)
13861     Вызывает GMaterialFunctionsThatNeedSamplerFixup.Set(this)
13864   Если (Ar.UEVer() < VER_UE4_LIBRARY_CATEGORIES_AS_FTEXT)
13866     Перебор — for (FString& Category : LibraryCategories_DEPRECATED)
13868       Вызывает LibraryCategoriesText.Add(FText::FromString(Category))
13872   Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MaterialFeatureLevelNodeFixForSM6)
13874     Вызывает GMaterialFunctionsThatNeedFeatureLevelSM6Fix.Set(this)
```

<a id="sym-1335380"></a>

## UMaterialFunction::GetAllCustomOutputExpressions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13880 · function

```
void UMaterialFunction::GetAllCustomOutputExpressions(TArray<class UMaterialExpressionCustomOutput * > & OutCustomOutputs) const
```

AST · строки 13880–13890

```
13882 Перебор — for (UMaterialExpression* Expression : GetExpressions())
13884   Объявляет — UMaterialExpressionCustomOutput* CustomOutput = Cast<UMaterialExpressionCustomOutput>(Expression);
13885   Если (CustomOutput)
13887     Вызывает OutCustomOutputs.Add(CustomOutput)
```

<a id="sym-1335381"></a>

## UMaterialFunction::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13894 · function

```
void UMaterialFunction::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 13894–13904

```
13896 Вызывает Super::PostDuplicate(bDuplicateForPIE)
13900 Если (!GetOutermost()->HasAnyFlags(RF_Transient))
13902   Записывает в bExposeToLibrary значение false
```

<a id="sym-1335382"></a>

## UMaterialFunction::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 13906 · function

```
void UMaterialFunction::PostLoad()
```

AST · строки 13906–14062

```
13908 Вызывает LLM_SCOPE(ELLMTag::Materials)
13910 Вызывает Super::PostLoad()
13912 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13913   Объявляет — UMaterialFunctionEditorOnlyData* EditorOnly = GetEditorOnlyData();
13915   Если (EditorOnly && FunctionExpressions_DEPRECATED.Num() > 0)
13917     Вызывает ensure(EditorOnly->ExpressionCollection.Expressions.Num() == 0)
13918     Записывает в EditorOnly->ExpressionCollection.Expressions значение MoveTemp(FunctionExpressions_DEPRECATED)
13921   Если (EditorOnly && FunctionEditorComments_DEPRECATED.Num() > 0)
13923     Вызывает ensure(EditorOnly->ExpressionCollection.EditorComments.Num() == 0)
13924     Записывает в EditorOnly->ExpressionCollection.EditorComments значение MoveTemp(FunctionEditorComments_DEPRECATED)
13927   Если (EditorOnly)
13929     Перебор — for (UMaterialExpression* Expression : EditorOnly->ExpressionCollection.Expressions)
13932       Если (Expression)
13934         Вызывает Expression->ConditionalPostLoad()
13939   Если (!EditorOnly || (GetPackage()->HasAnyFlags(EObjectFlags::RF_WasLoaded) && !EditorOnly->HasAnyFlags(EObjectFlags::RF_WasLoaded)))
13941     Вызывает UE_LOGF(LogMaterial, Error, "Material function '%ls' was loaded, but it is missing editor-only data. Materials calling this function will not translate correctly.", *GetFullName())
13945 Ветка препроцессора — #if WITH_EDITOR
13946   Если (CombinedOutputTypes == 0)
13948     Вызывает UpdateInputOutputTypes()
13950   Вызывает UpdateDependentFunctionCandidates()
13952   Записывает в bAllExpressionsLoadedCorrectly значение true
13954   Если (GIsEditor && EditorOnly)
13958     Цикл — for (int i = 0; i < EditorOnly->ExpressionCollection.Expressions.Num();)
13960       Объявляет — UMaterialExpression* Expression = EditorOnly->ExpressionCollection.Expressions[i].Get();
13961       Если (Expression)
13963         Операция — ++i
13964         Переходит к следующей итерации — continue;
13968       Записывает в bAllExpressionsLoadedCorrectly значение false
13970       Вызывает EditorOnly->ExpressionCollection.Expressions.RemoveAt(i)
13973     Если (!bAllExpressionsLoadedCorrectly)
13976       Объявляет — static FGuid NotAllExpressionsLoadedCorrectlyToken(TEXT("6B9D300E-ED9D-4E4A-A141-05DE059B5704"));
13977       Обновляет StateId.A операцией ^= с NotAllExpressionsLoadedCorrectlyToken.A
13978       Обновляет StateId.B операцией ^= с NotAllExpressionsLoadedCorrectlyToken.B
13979       Обновляет StateId.C операцией ^= с NotAllExpressionsLoadedCorrectlyToken.C
13980       Обновляет StateId.D операцией ^= с NotAllExpressionsLoadedCorrectlyToken.D
13982       Вызывает UE_LOGF(LogMaterial, Log, "Some expression in Material Function %ls failed to load correctly. " "This will cause any material using this MF to fail translation. " "Please check open affected Material Function, make sure its expression graph is valid and resave it. " "Material Function's GUID was changed to %ls.", *GetFullName(), *StateId.ToString())
13989   Если (GMaterialFunctionsThatNeedExpressionsFlipped.Get(this))
13991     Вызывает GMaterialFunctionsThatNeedExpressionsFlipped.Clear(this)
13992     Если (EditorOnly)
13994       Вызывает UMaterial::FlipExpressionPositions(EditorOnly->ExpressionCollection.Expressions, EditorOnly->ExpressionCollection.EditorComments, true)
13997   Иначе
13997     Если (GMaterialFunctionsThatNeedCoordinateCheck.Get(this))
13999       Вызывает GMaterialFunctionsThatNeedCoordinateCheck.Clear(this)
14000       Если (EditorOnly)
14002         Если (HasFlippedCoordinates())
14004           Вызывает UMaterial::FlipExpressionPositions(EditorOnly->ExpressionCollection.Expressions, EditorOnly->ExpressionCollection.EditorComments, false)
14006         Вызывает UMaterial::FixCommentPositions(EditorOnly->ExpressionCollection.EditorComments)
14009     Иначе
14009       Если (GMaterialFunctionsThatNeedCommentFix.Get(this))
14011         Вызывает GMaterialFunctionsThatNeedCommentFix.Clear(this)
14012         Если (EditorOnly)
14014           Вызывает UMaterial::FixCommentPositions(EditorOnly->ExpressionCollection.EditorComments)
14018   Если (GMaterialFunctionsThatNeedFeatureLevelSM6Fix.Get(this))
14020     Вызывает GMaterialFunctionsThatNeedFeatureLevelSM6Fix.Clear(this)
14021     Если (EditorOnly)
14023       Вызывает UMaterial::FixFeatureLevelNodesForSM6(EditorOnly->ExpressionCollection.Expressions)
14027   Если (GMaterialFunctionsThatNeedSamplerFixup.Get(this))
14029     Вызывает GMaterialFunctionsThatNeedSamplerFixup.Clear(this)
14030     Если (EditorOnly)
14032       Перебор — for (UMaterialExpression* Expression : EditorOnly->ExpressionCollection.Expressions)
14034         Объявляет — UMaterialExpressionTextureBase* TextureExpression = Cast<UMaterialExpressionTextureBase>(Expression);
14035         Если (TextureExpression && TextureExpression->Texture)
14037           Выбор ветви — switch (TextureExpression->Texture->CompressionSettings)
14039             Ветка TC_Normalmap
14040               Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Normal
14041               Выходит из ближайшего цикла или switch — break;
14042             Ветка TC_Grayscale
14043               Записывает в TextureExpression->SamplerType значение TextureExpression->Texture->SRGB ? SAMPLERTYPE_Grayscale : SAMPLERTYPE_LinearGrayscale
14044               Выходит из ближайшего цикла или switch — break;
14046             Ветка TC_Masks
14047               Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Masks
14048               Выходит из ближайшего цикла или switch — break;
14050             Ветка TC_Alpha
14051               Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Alpha
14052               Выходит из ближайшего цикла или switch — break;
14053             Ветка default
14054               Записывает в TextureExpression->SamplerType значение TextureExpression->Texture->SRGB ? SAMPLERTYPE_Color : SAMPLERTYPE_LinearColor
14055               Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335383"></a>

## UMaterialFunction::DeclareConstructClasses

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14065 · function

```
void UMaterialFunction::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 14065–14069

```
14067 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
14068 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMaterialFunctionEditorOnlyData::StaticClass()))
```

<a id="sym-1335384"></a>

## UMaterialFunction::GetExpressions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14074 · function

```
TConstArrayView<TObjectPtr<UMaterialExpression>> UMaterialFunction::GetExpressions() const
```

AST · строки 14074–14077

```
14076 Возвращает GetEditorOnlyData()->ExpressionCollection.Expressions
```

<a id="sym-1335385"></a>

## UMaterialFunction::GetEditorComments

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14079 · function

```
TConstArrayView<TObjectPtr<UMaterialExpressionComment>> UMaterialFunction::GetEditorComments() const
```

AST · строки 14079–14082

```
14081 Возвращает GetEditorOnlyData()->ExpressionCollection.EditorComments
```

<a id="sym-1335386"></a>

## UMaterialFunction::GetExpressionCollection

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14084 · function

```
const FMaterialExpressionCollection & UMaterialFunction::GetExpressionCollection() const
```

Границы Ctags · строки 14084–14087

```
14086 Возвращает GetEditorOnlyData()->ExpressionCollection
```

<a id="sym-1335387"></a>

## UMaterialFunction::GetExpressionCollection

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14089 · function

```
FMaterialExpressionCollection & UMaterialFunction::GetExpressionCollection()
```

Границы Ctags · строки 14089–14092

```
14091 Возвращает GetEditorOnlyData()->ExpressionCollection
```

<a id="sym-1335388"></a>

## UMaterialFunction::AssignExpressionCollection

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14094 · function

```
void UMaterialFunction::AssignExpressionCollection(const FMaterialExpressionCollection & InCollection)
```

AST · строки 14094–14097

```
14096 Записывает в GetEditorOnlyData()->ExpressionCollection значение InCollection
```

<a id="sym-1335389"></a>

## UMaterialFunction::UpdateFromFunctionResource

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14102 · function

```
void UMaterialFunction::UpdateFromFunctionResource()
```

AST · строки 14102–14112

```
14104 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
14106   Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionExpression = Cast<UMaterialExpressionMaterialFunctionCall>(CurrentExpression);
14107   Если (MaterialFunctionExpression)
14109     Вызывает MaterialFunctionExpression->UpdateFromFunctionResource()
```

<a id="sym-1335390"></a>

## UMaterialFunction::GetInputsAndOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14114 · function

```
void UMaterialFunction::GetInputsAndOutputs(TArray<FFunctionExpressionInput> & OutInputs,TArray<FFunctionExpressionOutput> & OutOutputs) const
```

AST с фрагментами · строки 14114–14160

```
14116 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
14118   Объявляет — UMaterialExpressionFunctionOutput* OutputExpression = Cast<UMaterialExpressionFunctionOutput>(CurrentExpression);
14119   Объявляет — UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(CurrentExpression);
14121   Если (InputExpression)
14124     Объявляет — FFunctionExpressionInput NewInput;
14125     Записывает в NewInput.ExpressionInput значение InputExpression
14126     Записывает в NewInput.ExpressionInputId значение InputExpression->Id
14127     Записывает в NewInput.Input.InputName значение InputExpression->InputName
14128     Записывает в NewInput.Input.OutputIndex значение INDEX_NONE
14129     Вызывает OutInputs.Add(NewInput)
14131   Иначе
14131     Если (OutputExpression)
14134       Объявляет — FFunctionExpressionOutput NewOutput;
14135       Записывает в NewOutput.ExpressionOutput значение OutputExpression
14136       Записывает в NewOutput.ExpressionOutputId значение OutputExpression->Id
14137       Записывает в NewOutput.Output.OutputName значение OutputExpression->OutputName
14138       Вызывает OutOutputs.Add(NewOutput)
14143 Операция — struct FCompareInputSortPriority { FORCEINLINE bool operator()( const FFunctionExpressionInput& A, const FFunctionExpressionInput& B ) const { return A.ExpressionInput->SortPriority < B.ExpressionInput->SortPriority; } }
14150 Вызывает OutInputs.Sort( FCompareInputSortPriority() )
14152 Операция — struct FCompareOutputSortPriority { FORCEINLINE bool operator()( const FFunctionExpressionOutput& A, const FFunctionExpressionOutput& B ) const { return A.ExpressionOutput->SortPriority < B.ExpressionOutput->SortPriority; } }
14159 Вызывает OutOutputs.Sort( FCompareOutputSortPriority() )
```

<a id="sym-1335391"></a>

## UMaterialFunction::GetInputsAndOutputs::FCompareInputSortPriority::operator ()

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14145 · function

```
bool UMaterialFunction::GetInputsAndOutputs::FCompareInputSortPriority::operator ()(const FFunctionExpressionInput & A,const FFunctionExpressionInput & B) const
```

Результат определяет оператор < для левого операнда A.ExpressionInput->SortPriority и правого операнда B.ExpressionInput->SortPriority.

AST · строки 14145–14148

```
14147 Возвращает A.ExpressionInput->SortPriority < B.ExpressionInput->SortPriority
```

<a id="sym-1335392"></a>

## UMaterialFunction::GetInputsAndOutputs::FCompareOutputSortPriority::operator ()

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14154 · function

```
bool UMaterialFunction::GetInputsAndOutputs::FCompareOutputSortPriority::operator ()(const FFunctionExpressionOutput & A,const FFunctionExpressionOutput & B) const
```

Результат определяет оператор < для левого операнда A.ExpressionOutput->SortPriority и правого операнда B.ExpressionOutput->SortPriority.

AST · строки 14154–14157

```
14156 Возвращает A.ExpressionOutput->SortPriority < B.ExpressionOutput->SortPriority
```

<a id="sym-1335393"></a>

## FindInputById

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14163 · function

```
const FFunctionExpressionInput * FindInputById(const FGuid & Id,const TArray<FFunctionExpressionInput> & Inputs)
```

AST · строки 14163–14174

```
14165 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); InputIndex++)
14167   Объявляет — const FFunctionExpressionInput& CurrentInput = Inputs[InputIndex];
14168   Если (CurrentInput.ExpressionInputId == Id)
14170     Возвращает &CurrentInput
14173 Возвращает nullptr
```

<a id="sym-1335394"></a>

## FindInputByName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14177 · function

```
const FFunctionExpressionInput * FindInputByName(const FName & Name,const TArray<FFunctionExpressionInput> & Inputs)
```

AST · строки 14177–14188

```
14179 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); InputIndex++)
14181   Объявляет — const FFunctionExpressionInput& CurrentInput = Inputs[InputIndex];
14182   Если (CurrentInput.ExpressionInput && CurrentInput.ExpressionInput->InputName == Name)
14184     Возвращает &CurrentInput
14187 Возвращает nullptr
```

<a id="sym-1335395"></a>

## FindInputByExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14191 · function

```
const FExpressionInput * FindInputByExpression(UMaterialExpressionFunctionInput * InputExpression,const TArray<FFunctionExpressionInput> & Inputs)
```

AST · строки 14191–14202

```
14193 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); InputIndex++)
14195   Объявляет — const FFunctionExpressionInput& CurrentInput = Inputs[InputIndex];
14196   Если (CurrentInput.ExpressionInput == InputExpression)
14198     Возвращает &CurrentInput.Input
14201 Возвращает nullptr
```

<a id="sym-1335396"></a>

## FindOutputIndexById

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14205 · function

```
int32 FindOutputIndexById(const FGuid & Id,const TArray<FFunctionExpressionOutput> & Outputs)
```

AST · строки 14205–14216

```
14207 Цикл — for (int32 OutputIndex = 0; OutputIndex < Outputs.Num(); OutputIndex++)
14209   Объявляет — const FFunctionExpressionOutput& CurrentOutput = Outputs[OutputIndex];
14210   Если (CurrentOutput.ExpressionOutputId == Id)
14212     Возвращает OutputIndex
14215 Возвращает INDEX_NONE
```

<a id="sym-1335397"></a>

## FindOutputIndexByName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14219 · function

```
int32 FindOutputIndexByName(const FName & Name,const TArray<FFunctionExpressionOutput> & Outputs)
```

AST · строки 14219–14230

```
14221 Цикл — for (int32 OutputIndex = 0; OutputIndex < Outputs.Num(); OutputIndex++)
14223   Объявляет — const FFunctionExpressionOutput& CurrentOutput = Outputs[OutputIndex];
14224   Если (CurrentOutput.ExpressionOutput && CurrentOutput.ExpressionOutput->OutputName == Name)
14226     Возвращает OutputIndex
14229 Возвращает INDEX_NONE
```

<a id="sym-1335398"></a>

## UMaterialFunction::ValidateFunctionUsage

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14233 · function

```
bool UMaterialFunction::ValidateFunctionUsage(FMaterialCompiler * Compiler,const FFunctionExpressionOutput & Output)
```

AST · строки 14233–14251

```
14235 Объявляет — bool bHasValidOutput = true;
14236 Объявляет — int32 NumInputs = 0;
14237 Объявляет — int32 NumOutputs = 0;
14239 Ветка препроцессора — #if WITH_EDITOR
14240   Если (GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayer)
14242     Записывает в bHasValidOutput значение UMaterialExpressionLayerStack::ValidateFunctionForLayerUsage(Compiler, this)
14244   Иначе
14244     Если (GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayerBlend)
14246       Записывает в bHasValidOutput значение UMaterialExpressionLayerStack::ValidateFunctionForBlendUsage(Compiler, this)
14250 Возвращает bHasValidOutput
```

<a id="sym-1335399"></a>

## UMaterialFunction::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14254 · function

```
int32 UMaterialFunction::Compile(FMaterialCompiler * Compiler,const FFunctionExpressionOutput & Output)
```

AST · строки 14254–14272

```
14256 Объявляет — int32 ReturnValue = INDEX_NONE;
14258 Если (ValidateFunctionUsage(Compiler, Output))
14260   Если (Output.ExpressionOutput->A.GetTracedInput().Expression)
14263     Записывает в ReturnValue значение Output.ExpressionOutput->A.Compile(Compiler)
14265   Иначе
14267     Записывает в ReturnValue значение Compiler->Errorf(TEXT("Missing function output connection '%s'"), *Output.ExpressionOutput->OutputName.ToString())
14271 Возвращает ReturnValue
```

<a id="sym-1335400"></a>

## UMaterialFunction::LinkIntoCaller

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14274 · function

```
void UMaterialFunction::LinkIntoCaller(const TArray<FFunctionExpressionInput> & CallerInputs)
```

AST · строки 14274–14303

```
14277 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
14279   Если (UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(CurrentExpression))
14282     Объявляет — FExpressionInput* CurrentPreview = InputExpression->AddNewEffectivePreviewDuringCompile(InputExpression->Preview);
14285     Объявляет — const FExpressionInput* MatchingInput = FindInputByExpression(InputExpression, CallerInputs);
14287     Если (CurrentPreview && MatchingInput // Only change the connection if the input has a valid connection, // Otherwise we will need what's connected to the Preview input && (MatchingInput->Expression || !InputExpression->bUsePreviewValueAsDefault))
14293       Записывает в CurrentPreview->Expression значение MatchingInput->Expression
14294       Записывает в CurrentPreview->OutputIndex значение MatchingInput->OutputIndex
14295       Записывает в CurrentPreview->Mask значение MatchingInput->Mask
14296       Записывает в CurrentPreview->MaskR значение MatchingInput->MaskR
14297       Записывает в CurrentPreview->MaskG значение MatchingInput->MaskG
14298       Записывает в CurrentPreview->MaskB значение MatchingInput->MaskB
14299       Записывает в CurrentPreview->MaskA значение MatchingInput->MaskA
```

<a id="sym-1335401"></a>

## UMaterialFunction::UnlinkFromCaller

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14305 · function

```
void UMaterialFunction::UnlinkFromCaller()
```

AST · строки 14305–14314

```
14307 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
14309   Если (UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(CurrentExpression))
14311     Вызывает InputExpression->RemoveLastEffectivePreviewDuringCompile()
```

<a id="sym-1335402"></a>

## UMaterialFunction::IsDependent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14319 · function

```
bool UMaterialFunction::IsDependent(UMaterialFunctionInterface * OtherFunction)
```

AST · строки 14319–14359

```
14321 Если (!OtherFunction)
14323   Возвращает false
14326 Объявляет — bool bIsChild = false;
14327 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14328   Объявляет — UMaterialFunction* AsFunction = Cast<UMaterialFunction>(OtherFunction);
14329   Записывает в bIsChild значение AsFunction && AsFunction->ParentFunction == this
14332 Если (OtherFunction == this || bIsChild)
14334   Возвращает true
14337 Ветка препроцессора — #if WITH_EDITOR
14338   Вызывает SetReentrantFlag(true)
14341 Объявляет — bool bIsDependent = false;
14342 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
14344   Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionExpression = Cast<UMaterialExpressionMaterialFunctionCall>(CurrentExpression);
14345   Если (MaterialFunctionExpression && MaterialFunctionExpression->MaterialFunction)
14348     Записывает в bIsDependent значение bIsDependent || MaterialFunctionExpression->MaterialFunction->GetReentrantFlag() || MaterialFunctionExpression->MaterialFunction->IsDependent(OtherFunction)
14354 Ветка препроцессора — #if WITH_EDITOR
14355   Вызывает SetReentrantFlag(false)
14358 Возвращает bIsDependent
```

<a id="sym-1335403"></a>

## UMaterialFunction::IterateDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14361 · function

```
bool UMaterialFunction::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

AST · строки 14361–14388

```
14363 Ветка препроцессора — #if WITH_EDITOR
14364   Если (!ensure(!HasAnyFlags(RF_NeedPostLoad)))
14366     Возвращает false
14368   Перебор — for (UMaterialExpressionMaterialFunctionCall* MaterialFunctionExpression : DependentFunctionExpressionCandidates)
14370     Если (!MaterialFunctionExpression->IterateDependentFunctions(Predicate))
14372       Возвращает false
14375   Ветка препроцессора — #else
14376     Перебор — for (UMaterialExpression* CurrentExpression : FunctionExpressions)
14378       Если (UMaterialExpressionMaterialFunctionCall* MaterialFunctionExpression = Cast<UMaterialExpressionMaterialFunctionCall>(CurrentExpression))
14380         Если (!MaterialFunctionExpression->IterateDependentFunctions(Predicate))
14382           Возвращает false
14387 Возвращает true
```

<a id="sym-1335404"></a>

## UMaterialFunction::GetDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14390 · function

```
void UMaterialFunction::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

AST · строки 14390–14397

```
14392 Вызывает IterateDependentFunctions([&DependentFunctions](UMaterialFunctionInterface* MaterialFunction) -> bool { DependentFunctions.AddUnique(MaterialFunction); return true; })
```

<a id="sym-1335405"></a>

## UMaterialFunction::GetDependentFunctions::__anonfc0f4f1b0602

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14393 · function

```
bool UMaterialFunction::GetDependentFunctions::__anonfc0f4f1b0602(UMaterialFunctionInterface* MaterialFunction)
```

Лямбда AST · строки 14393–14396

```
14392 Захват лямбды — [&DependentFunctions]
14394 Вызывает DependentFunctions.AddUnique(MaterialFunction)
14395 Возвращает true
```

<a id="sym-1335406"></a>

## UMaterialFunction::HasFlippedCoordinates

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14401 · function

```
bool UMaterialFunction::HasFlippedCoordinates() const
```

AST · строки 14401–14424

```
14403 Объявляет — uint32 ReversedInputCount = 0;
14404 Объявляет — uint32 StandardInputCount = 0;
14406 Перебор — for (UMaterialExpression* CurrentExpression : GetExpressions())
14408   Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(CurrentExpression);
14409   Если (FunctionOutput && FunctionOutput->A.Expression)
14411     Если (FunctionOutput->A.Expression->MaterialExpressionEditorX > FunctionOutput->MaterialExpressionEditorX)
14413       Операция — ++ReversedInputCount
14415     Иначе
14417       Операция — ++StandardInputCount
14423 Возвращает ReversedInputCount > StandardInputCount
```

<a id="sym-1335407"></a>

## UMaterialFunction::SetParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14426 · function

```
bool UMaterialFunction::SetParameterValueEditorOnly(const FName & ParameterName,const FMaterialParameterMetadata & Meta)
```

AST · строки 14426–14457

```
14428 Объявляет — bool bResult = false;
14429 Перебор — for (UMaterialExpression* Expression : GetExpressions())
14431   Если (Expression->SetParameterValue(ParameterName, Meta))
14433     Записывает в bResult значение true
14435   Иначе
14435     Если (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
14437       Если (FunctionCall->MaterialFunction)
14439         Объявляет — TArray<UMaterialFunctionInterface*> Functions;
14440         Вызывает Functions.Add(FunctionCall->MaterialFunction)
14441         Вызывает FunctionCall->MaterialFunction->GetDependentFunctions(Functions)
14443         Перебор — for (UMaterialFunctionInterface* Function : Functions)
14445           Перебор — for (const TObjectPtr<UMaterialExpression>& FunctionExpression : Function->GetExpressions())
14447             Если (FunctionExpression->SetParameterValue(ParameterName, Meta))
14449               Записывает в bResult значение true
14456 Возвращает bResult
```

<a id="sym-1335408"></a>

## UMaterialFunction::SetVectorParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14459 · function

```
bool UMaterialFunction::SetVectorParameterValueEditorOnly(FName ParameterName,FLinearColor InValue)
```

AST · строки 14459–14464

```
14461 Объявляет — FMaterialParameterMetadata Meta;
14462 Записывает в Meta.Value значение InValue
14463 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335409"></a>

## UMaterialFunction::SetScalarParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14466 · function

```
bool UMaterialFunction::SetScalarParameterValueEditorOnly(FName ParameterName,float InValue)
```

AST · строки 14466–14471

```
14468 Объявляет — FMaterialParameterMetadata Meta;
14469 Записывает в Meta.Value значение InValue
14470 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335410"></a>

## UMaterialFunction::SetTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14473 · function

```
bool UMaterialFunction::SetTextureParameterValueEditorOnly(FName ParameterName,class UTexture * InValue)
```

AST · строки 14473–14478

```
14475 Объявляет — FMaterialParameterMetadata Meta;
14476 Записывает в Meta.Value значение InValue
14477 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335411"></a>

## UMaterialFunction::SetRuntimeVirtualTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14480 · function

```
bool UMaterialFunction::SetRuntimeVirtualTextureParameterValueEditorOnly(FName ParameterName,class URuntimeVirtualTexture * InValue)
```

AST · строки 14480–14485

```
14482 Объявляет — FMaterialParameterMetadata Meta;
14483 Записывает в Meta.Value значение InValue
14484 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335412"></a>

## UMaterialFunction::SetSparseVolumeTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14487 · function

```
bool UMaterialFunction::SetSparseVolumeTextureParameterValueEditorOnly(FName ParameterName,class USparseVolumeTexture * InValue)
```

AST · строки 14487–14492

```
14489 Объявляет — FMaterialParameterMetadata Meta;
14490 Записывает в Meta.Value значение InValue
14491 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335413"></a>

## UMaterialFunction::SetFontParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14494 · function

```
bool UMaterialFunction::SetFontParameterValueEditorOnly(FName ParameterName,class UFont * InFontValue,int32 InFontPage)
```

AST · строки 14494–14499

```
14496 Объявляет — FMaterialParameterMetadata Meta;
14497 Записывает в Meta.Value значение FMaterialParameterValue(InFontValue, InFontPage)
14498 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335414"></a>

## UMaterialFunction::SetStaticSwitchParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14501 · function

```
bool UMaterialFunction::SetStaticSwitchParameterValueEditorOnly(FName ParameterName,bool OutValue,FGuid OutExpressionGuid)
```

AST · строки 14501–14507

```
14503 Объявляет — FMaterialParameterMetadata Meta;
14504 Записывает в Meta.Value значение OutValue
14505 Записывает в Meta.ExpressionGuid значение OutExpressionGuid
14506 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335415"></a>

## UMaterialFunction::SetStaticComponentMaskParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14509 · function

```
bool UMaterialFunction::SetStaticComponentMaskParameterValueEditorOnly(FName ParameterName,bool R,bool G,bool B,bool A,FGuid OutExpressionGuid)
```

AST · строки 14509–14515

```
14511 Объявляет — FMaterialParameterMetadata Meta;
14512 Записывает в Meta.Value значение FMaterialParameterValue(R, G, B, A)
14513 Записывает в Meta.ExpressionGuid значение OutExpressionGuid
14514 Возвращает SetParameterValueEditorOnly(ParameterName, Meta)
```

<a id="sym-1335416"></a>

## UMaterialFunction::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14517 · function

```
bool UMaterialFunction::IsUsingNewHLSLGenerator() const
```

AST · строки 14517–14525

```
14519 Если (bEnableNewHLSLGenerator)
14521   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.Material.Translator.EnableNew"));
14522   Возвращает CVar->GetValueOnAnyThread()
14524 Возвращает false
```

<a id="sym-1335417"></a>

## UMaterialFunctionMaterialLayerBlend::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14532 · function

```
void UMaterialFunctionMaterialLayerBlend::PostLoad()
```

AST · строки 14532–14584

```
14534 Вызывает Super::PostLoad()
14535 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14536   Объявляет — const int32 FortMainVer = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
14537   Если (FortMainVer < FFortniteMainBranchObjectVersion::MaterialFunctionBlendTopBottomInputEnum)
14545     Объявляет — bool TopAssigned = false;
14546     Объявляет — bool BottomAssigned = false;
14548     Объявляет — TArray<TObjectPtr<UMaterialExpression>>& BlendExpressions = GetExpressionCollection().Expressions;
14549     Перебор — for (UMaterialExpression* Expression : BlendExpressions)
14551       Объявляет — UMaterialExpressionFunctionInput* InputNode = Cast<UMaterialExpressionFunctionInput>(Expression);
14552       Если (!InputNode)
14554         Переходит к следующей итерации — continue;
14557       Если (InputNode->InputType == FunctionInput_MaterialAttributes)
14559         Если (!TopAssigned && InputNode->InputName == TopMaterialBlendInputName)
14561           Записывает в InputNode->BlendInputRelevance значение EBlendInputRelevance::Top
14562           Записывает в TopAssigned значение true
14564         Если (!BottomAssigned && InputNode->InputName == BottomMaterialBlendInputName)
14566           Записывает в InputNode->BlendInputRelevance значение EBlendInputRelevance::Bottom
14567           Записывает в BottomAssigned значение true
14571         Если (TopAssigned && BottomAssigned)
14573           Выходит из ближайшего цикла или switch — break;
14578     Если (!TopAssigned || !BottomAssigned)
14580       Вызывает UE_LOGF(LogMaterial, Warning, "Legacy Material Layer Blend Function \"%ls\" has renamed Top and Bottom input nodes. Please manually set BlendInputRelevance on these nodes to their relative type.", *GetFullName())
```

<a id="sym-1335418"></a>

## UMaterialFunctionInstance::UMaterialFunctionInstance

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14590 · function

```
UMaterialFunctionInstance::UMaterialFunctionInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14590–14597

```
14591 Инициализирует — : Super(ObjectInitializer)
14593 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14594   Записывает в PreviewMaterial значение nullptr
14595   Записывает в ThumbnailInfo значение nullptr
```

<a id="sym-1335419"></a>

## UMaterialFunctionInstance::SetParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14599 · function

```
void UMaterialFunctionInstance::SetParent(UMaterialFunctionInterface * NewParent)
```

AST · строки 14599–14604

```
14601 Записывает в Parent значение NewParent
14602 Записывает в MaterialFunctionUsage значение NewParent->GetMaterialFunctionUsage()
14603 Записывает в Base значение GetBaseFunction()
```

<a id="sym-1335420"></a>

## UMaterialFunctionInstance::GetMaterialFunctionUsage

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14606 · function

```
EMaterialFunctionUsage UMaterialFunctionInstance::GetMaterialFunctionUsage()
```

AST · строки 14606–14610

```
14608 Объявляет — UMaterialFunctionInterface* BaseFunction = GetBaseFunction();
14609 Возвращает BaseFunction ? BaseFunction->GetMaterialFunctionUsage() : EMaterialFunctionUsage::Default
```

<a id="sym-1335421"></a>

## UMaterialFunctionInstance::GetBaseFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14612 · function

```
UMaterialFunction * UMaterialFunctionInstance::GetBaseFunction(FMFRecursionGuard RecursionGuard)
```

AST · строки 14612–14621

```
14614 Если (!Parent || RecursionGuard.Contains(this))
14616   Возвращает nullptr
14619 Вызывает RecursionGuard.Set(this)
14620 Возвращает Parent->GetBaseFunction(RecursionGuard)
```

<a id="sym-1335422"></a>

## UMaterialFunctionInstance::GetBaseFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14623 · function

```
const UMaterialFunction * UMaterialFunctionInstance::GetBaseFunction(FMFRecursionGuard RecursionGuard) const
```

AST · строки 14623–14632

```
14625 Если (!Parent || RecursionGuard.Contains(this))
14627   Возвращает nullptr
14630 Вызывает RecursionGuard.Set(this)
14631 Возвращает Parent->GetBaseFunction(RecursionGuard)
```

<a id="sym-1335423"></a>

## UMaterialFunctionInstance::UpdateParameterSet

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14635 · function

```
void UMaterialFunctionInstance::UpdateParameterSet()
```

AST · строки 14635–14761

```
14637 Если (UMaterialFunction* BaseFunction = GetBaseFunction())
14639   Объявляет — TArray<UMaterialFunctionInterface*> Functions;
14640   Вызывает BaseFunction->GetDependentFunctions(Functions)
14641   Вызывает Functions.AddUnique(BaseFunction)
14644   Перебор — for (UMaterialFunctionInterface* Function : Functions)
14646     Перебор — for (UMaterialExpression* FunctionExpression : Function->GetExpressions())
14648       Если (const UMaterialExpressionScalarParameter* ScalarParameter = Cast<const UMaterialExpressionScalarParameter>(FunctionExpression))
14650         Перебор — for (FScalarParameterValue& ScalarParameterValue : ScalarParameterValues)
14652           Если (ScalarParameterValue.ExpressionGUID == ScalarParameter->ExpressionGUID)
14654             Записывает в ScalarParameterValue.ParameterInfo.Name значение ScalarParameter->ParameterName
14655             Выходит из ближайшего цикла или switch — break;
14659       Иначе
14659         Если (const UMaterialExpressionVectorParameter* VectorParameter = Cast<const UMaterialExpressionVectorParameter>(FunctionExpression))
14661           Перебор — for (FVectorParameterValue& VectorParameterValue : VectorParameterValues)
14663             Если (VectorParameterValue.ExpressionGUID == VectorParameter->ExpressionGUID)
14665               Записывает в VectorParameterValue.ParameterInfo.Name значение VectorParameter->ParameterName
14666               Выходит из ближайшего цикла или switch — break;
14670         Иначе
14670           Если (const UMaterialExpressionDoubleVectorParameter* DoubleVectorParameter = Cast<const UMaterialExpressionDoubleVectorParameter>(FunctionExpression))
14672             Перебор — for (FDoubleVectorParameterValue& DoubleVectorParameterValue : DoubleVectorParameterValues)
14674               Если (DoubleVectorParameterValue.ExpressionGUID == DoubleVectorParameter->ExpressionGUID)
14676                 Записывает в DoubleVectorParameterValue.ParameterInfo.Name значение DoubleVectorParameter->ParameterName
14677                 Выходит из ближайшего цикла или switch — break;
14681           Иначе
14681             Если (const UMaterialExpressionTextureSampleParameter* TextureParameter = Cast<const UMaterialExpressionTextureSampleParameter>(FunctionExpression))
14683               Перебор — for (FTextureParameterValue& TextureParameterValue : TextureParameterValues)
14685                 Если (TextureParameterValue.ExpressionGUID == TextureParameter->ExpressionGUID)
14687                   Записывает в TextureParameterValue.ParameterInfo.Name значение TextureParameter->ParameterName
14688                   Выходит из ближайшего цикла или switch — break;
14692             Иначе
14692               Если (const UMaterialExpressionTextureCollectionParameter* TextureCollectionParameter = Cast<const UMaterialExpressionTextureCollectionParameter>(FunctionExpression))
14694                 Перебор — for (FTextureCollectionParameterValue& TextureCollectionParameterValue : TextureCollectionParameterValues)
14696                   Если (TextureCollectionParameterValue.ExpressionGUID == TextureCollectionParameter->ExpressionGUID)
14698                     Записывает в TextureCollectionParameterValue.ParameterInfo.Name значение TextureCollectionParameter->ParameterName
14699                     Выходит из ближайшего цикла или switch — break;
14703               Иначе
14703                 Если (const UMaterialExpressionRuntimeVirtualTextureSampleParameter* RuntimeVirtualTextureParameter = Cast<const UMaterialExpressionRuntimeVirtualTextureSampleParameter>(FunctionExpression))
14705                   Перебор — for (FRuntimeVirtualTextureParameterValue& RuntimeVirtualTextureParameterValue : RuntimeVirtualTextureParameterValues)
14707                     Если (RuntimeVirtualTextureParameterValue.ExpressionGUID == RuntimeVirtualTextureParameter->ExpressionGUID)
14709                       Записывает в RuntimeVirtualTextureParameterValue.ParameterInfo.Name значение RuntimeVirtualTextureParameter->ParameterName
14710                       Выходит из ближайшего цикла или switch — break;
14714                 Иначе
14714                   Если (const UMaterialExpressionSparseVolumeTextureSampleParameter* SparseVolumeTextureParameter = Cast<const UMaterialExpressionSparseVolumeTextureSampleParameter>(FunctionExpression))
14716                     Перебор — for (FSparseVolumeTextureParameterValue& SparseVolumeTextureParameterValue : SparseVolumeTextureParameterValues)
14718                       Если (SparseVolumeTextureParameterValue.ExpressionGUID == SparseVolumeTextureParameter->ExpressionGUID)
14720                         Записывает в SparseVolumeTextureParameterValue.ParameterInfo.Name значение SparseVolumeTextureParameter->ParameterName
14721                         Выходит из ближайшего цикла или switch — break;
14725                   Иначе
14725                     Если (const UMaterialExpressionFontSampleParameter* FontParameter = Cast<const UMaterialExpressionFontSampleParameter>(FunctionExpression))
14727                       Перебор — for (FFontParameterValue& FontParameterValue : FontParameterValues)
14729                         Если (FontParameterValue.ExpressionGUID == FontParameter->ExpressionGUID)
14731                           Записывает в FontParameterValue.ParameterInfo.Name значение FontParameter->ParameterName
14732                           Выходит из ближайшего цикла или switch — break;
14736                     Иначе
14736                       Если (const UMaterialExpressionStaticBoolParameter* StaticSwitchParameter = Cast<const UMaterialExpressionStaticBoolParameter>(FunctionExpression))
14738                         Перебор — for (FStaticSwitchParameter& StaticSwitchParameterValue : StaticSwitchParameterValues)
14740                           Если (StaticSwitchParameterValue.ExpressionGUID == StaticSwitchParameter->ExpressionGUID)
14742                             Записывает в StaticSwitchParameterValue.ParameterInfo.Name значение StaticSwitchParameter->ParameterName
14743                             Выходит из ближайшего цикла или switch — break;
14747                       Иначе
14747                         Если (const UMaterialExpressionStaticComponentMaskParameter* StaticComponentMaskParameter = Cast<const UMaterialExpressionStaticComponentMaskParameter>(FunctionExpression))
14749                           Перебор — for (FStaticComponentMaskParameter& StaticComponentMaskParameterValue : StaticComponentMaskParameterValues)
14751                             Если (StaticComponentMaskParameterValue.ExpressionGUID == StaticComponentMaskParameter->ExpressionGUID)
14753                               Записывает в StaticComponentMaskParameterValue.ParameterInfo.Name значение StaticComponentMaskParameter->ParameterName
14754                               Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335424"></a>

## UMaterialFunctionInstance::OverrideMaterialInstanceParameterValues

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14763 · function

```
void UMaterialFunctionInstance::OverrideMaterialInstanceParameterValues(UMaterialInstance * Instance)
```

AST · строки 14763–14780

```
14766 Записывает в Instance->ScalarParameterValues значение ScalarParameterValues
14767 Записывает в Instance->VectorParameterValues значение VectorParameterValues
14768 Записывает в Instance->DoubleVectorParameterValues значение DoubleVectorParameterValues
14769 Записывает в Instance->TextureParameterValues значение TextureParameterValues
14770 Записывает в Instance->TextureCollectionParameterValues значение TextureCollectionParameterValues
14771 Записывает в Instance->RuntimeVirtualTextureParameterValues значение RuntimeVirtualTextureParameterValues
14772 Записывает в Instance->SparseVolumeTextureParameterValues значение SparseVolumeTextureParameterValues
14773 Записывает в Instance->FontParameterValues значение FontParameterValues
14776 Объявляет — FStaticParameterSet StaticParametersOverride = Instance->GetStaticParameters();
14777 Записывает в StaticParametersOverride.StaticSwitchParameters значение StaticSwitchParameterValues
14778 Записывает в StaticParametersOverride.EditorOnly.StaticComponentMaskParameters значение StaticComponentMaskParameterValues
14779 Вызывает Instance->UpdateStaticPermutation(StaticParametersOverride)
```

<a id="sym-1335425"></a>

## UMaterialFunctionInstance::UpdateFromFunctionResource

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14782 · function

```
void UMaterialFunctionInstance::UpdateFromFunctionResource()
```

AST · строки 14782–14788

```
14784 Если (Parent)
14786   Вызывает Parent->UpdateFromFunctionResource()
```

<a id="sym-1335426"></a>

## UMaterialFunctionInstance::GetInputsAndOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14790 · function

```
void UMaterialFunctionInstance::GetInputsAndOutputs(TArray<struct FFunctionExpressionInput> & OutInputs,TArray<struct FFunctionExpressionOutput> & OutOutputs) const
```

AST · строки 14790–14796

```
14792 Если (Parent)
14794   Вызывает Parent->GetInputsAndOutputs(OutInputs, OutOutputs)
```

<a id="sym-1335427"></a>

## UMaterialFunctionInstance::ValidateFunctionUsage

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14799 · function

```
bool UMaterialFunctionInstance::ValidateFunctionUsage(class FMaterialCompiler * Compiler,const FFunctionExpressionOutput & Output)
```

AST · строки 14799–14802

```
14801 Возвращает Parent ? Parent->ValidateFunctionUsage(Compiler, Output) : false
```

<a id="sym-1335428"></a>

## UMaterialFunctionInstance::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14805 · function

```
void UMaterialFunctionInstance::Serialize(FArchive & Ar)
```

AST · строки 14805–14825

```
14807 Объявляет — FGuid OldStateId;
14809 Если (Ar.IsLoading() && Ar.IsPersistent())
14811   Записывает в OldStateId значение StateId
14812   Вызывает StateId.Invalidate()
14815 Вызывает Super::Serialize(Ar)
14817 Если (Ar.IsLoading() && Ar.IsPersistent())
14819   Если (!StateId.IsValid())
14821     Вызывает UE_LOGF(LogMaterial, Warning, "%ls was saved without a valid StateId (old asset?). This will cause all materials using it to recompile their shaders on each load - please resave to fix.", *GetName())
14822     Записывает в StateId значение OldStateId
```

<a id="sym-1335429"></a>

## UMaterialFunctionInstance::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14828 · function

```
void UMaterialFunctionInstance::PostLoad()
```

AST · строки 14828–14891

```
14830 Вызывает Super::PostLoad()
14832 Если (Parent)
14834   Вызывает Parent->ConditionalPostLoad()
14837 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14838   Перебор — for (const FScalarParameterValue& Param : ScalarParameterValues)
14840     Если (UCurveLinearColor* Curve = Param.AtlasData.Curve.Get())
14842       Вызывает Curve->ConditionalPostLoad()
14845     Если (UCurveLinearColorAtlas* Atlas = Param.AtlasData.Atlas.Get())
14847       Вызывает Atlas->ConditionalPostLoad()
14852 Перебор — for (const FTextureParameterValue& Param : TextureParameterValues)
14854   Если (UTexture* Texture = Param.ParameterValue)
14856     Вызывает Texture->ConditionalPostLoad()
14860 Перебор — for (const FTextureCollectionParameterValue& Param : TextureCollectionParameterValues)
14862   Если (UTextureCollection* TextureCollection = Param.ParameterValue)
14864     Вызывает TextureCollection->ConditionalPostLoad()
14868 Перебор — for (const FFontParameterValue& Param : FontParameterValues)
14870   Если (UFont* Font = Param.FontValue)
14872     Вызывает Font->ConditionalPostLoad()
14876 Перебор — for (const FRuntimeVirtualTextureParameterValue& Param : RuntimeVirtualTextureParameterValues)
14878   Если (URuntimeVirtualTexture* Texture = Param.ParameterValue)
14880     Вызывает Texture->ConditionalPostLoad()
14884 Перебор — for (const FSparseVolumeTextureParameterValue& Param : SparseVolumeTextureParameterValues)
14886   Если (USparseVolumeTexture* Texture = Param.ParameterValue)
14888     Вызывает Texture->ConditionalPostLoad()
```

<a id="sym-1335430"></a>

## UMaterialFunctionInstance::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14894 · function

```
int32 UMaterialFunctionInstance::Compile(class FMaterialCompiler * Compiler,const struct FFunctionExpressionOutput & Output)
```

AST · строки 14894–14897

```
14896 Возвращает Parent ? Parent->Compile(Compiler, Output) : INDEX_NONE
```

<a id="sym-1335431"></a>

## UMaterialFunctionInstance::LinkIntoCaller

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14899 · function

```
void UMaterialFunctionInstance::LinkIntoCaller(const TArray<FFunctionExpressionInput> & CallerInputs)
```

AST · строки 14899–14905

```
14901 Если (Parent)
14903   Вызывает Parent->LinkIntoCaller(CallerInputs)
```

<a id="sym-1335432"></a>

## UMaterialFunctionInstance::UnlinkFromCaller

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14907 · function

```
void UMaterialFunctionInstance::UnlinkFromCaller()
```

AST · строки 14907–14913

```
14909 Если (Parent)
14911   Вызывает Parent->UnlinkFromCaller()
```

<a id="sym-1335433"></a>

## UMaterialFunctionInstance::IsDependent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14917 · function

```
bool UMaterialFunctionInstance::IsDependent(UMaterialFunctionInterface * OtherFunction)
```

AST · строки 14917–14920

```
14919 Возвращает Parent ? Parent->IsDependent(OtherFunction) : false
```

<a id="sym-1335434"></a>

## UMaterialFunctionInstance::IterateDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14922 · function

```
bool UMaterialFunctionInstance::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

AST · строки 14922–14936

```
14924 Если (Parent)
14926   Если (!Parent->IterateDependentFunctions(Predicate))
14928     Возвращает false
14930   Если (!Predicate(Parent))
14932     Возвращает false
14935 Возвращает true
```

<a id="sym-1335435"></a>

## UMaterialFunctionInstance::GetDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14938 · function

```
void UMaterialFunctionInstance::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

AST · строки 14938–14945

```
14940 Если (Parent)
14942   Вызывает Parent->GetDependentFunctions(DependentFunctions)
14943   Вызывает DependentFunctions.AddUnique(Parent)
```

<a id="sym-1335436"></a>

## UMaterialFunctionInstance::GetPreviewMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14949 · function

```
UMaterialInterface * UMaterialFunctionInstance::GetPreviewMaterial()
```

AST · строки 14949–14965

```
14951 Если (nullptr == PreviewMaterial)
14953   Записывает в PreviewMaterial значение NewObject<UMaterialInstanceConstant>((UObject*)GetTransientPackage(), FName("None"), RF_Transient)
14959 Вызывает PreviewMaterial->SetParentEditorOnly(Parent ? Parent->GetPreviewMaterial() : nullptr)
14960 Вызывает OverrideMaterialInstanceParameterValues(PreviewMaterial)
14961 Вызывает PreviewMaterial->PreEditChange(nullptr)
14962 Вызывает PreviewMaterial->PostEditChange()
14964 Возвращает PreviewMaterial
```

<a id="sym-1335437"></a>

## UMaterialFunctionInstance::UpdateInputOutputTypes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14967 · function

```
void UMaterialFunctionInstance::UpdateInputOutputTypes()
```

AST · строки 14967–14973

```
14969 Если (Parent)
14971   Вызывает Parent->UpdateInputOutputTypes()
```

<a id="sym-1335438"></a>

## UMaterialFunctionInstance::HasFlippedCoordinates

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14975 · function

```
bool UMaterialFunctionInstance::HasFlippedCoordinates() const
```

AST · строки 14975–14978

```
14977 Возвращает Parent ? Parent->HasFlippedCoordinates() : false
```

<a id="sym-1335439"></a>

## UMaterialFunctionInstance::GetParameterOverrideValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 14980 · function

```
bool UMaterialFunctionInstance::GetParameterOverrideValue(EMaterialParameterType Type,const FName & ParameterName,FMaterialParameterMetadata & OutResult,FMFRecursionGuard RecursionGuard) const
```

AST · строки 14980–15008

```
14982 Объявляет — const FMemoryImageMaterialParameterInfo ParameterInfo(ParameterName);
14984 Объявляет — bool bResult = false;
14985 Выбор ветви — switch (Type)
14987   Ветка EMaterialParameterType::Scalar
14987     Записывает в bResult значение GameThread_GetParameterValue(ScalarParameterValues, ParameterInfo, OutResult)
14987     Выходит из ближайшего цикла или switch — break;
14988   Ветка EMaterialParameterType::Vector
14988     Записывает в bResult значение GameThread_GetParameterValue(VectorParameterValues, ParameterInfo, OutResult)
14988     Выходит из ближайшего цикла или switch — break;
14989   Ветка EMaterialParameterType::DoubleVector
14989     Записывает в bResult значение GameThread_GetParameterValue(DoubleVectorParameterValues, ParameterInfo, OutResult)
14989     Выходит из ближайшего цикла или switch — break;
14990   Ветка EMaterialParameterType::Texture
14990     Записывает в bResult значение GameThread_GetParameterValue(TextureParameterValues, ParameterInfo, OutResult)
14990     Выходит из ближайшего цикла или switch — break;
14991   Ветка EMaterialParameterType::TextureCollection
14991     Записывает в bResult значение GameThread_GetParameterValue(TextureCollectionParameterValues, ParameterInfo, OutResult)
14991     Выходит из ближайшего цикла или switch — break;
14992   Ветка EMaterialParameterType::RuntimeVirtualTexture
14992     Записывает в bResult значение GameThread_GetParameterValue(RuntimeVirtualTextureParameterValues, ParameterInfo, OutResult)
14992     Выходит из ближайшего цикла или switch — break;
14993   Ветка EMaterialParameterType::SparseVolumeTexture
14993     Записывает в bResult значение GameThread_GetParameterValue(SparseVolumeTextureParameterValues, ParameterInfo, OutResult)
14993     Выходит из ближайшего цикла или switch — break;
14994   Ветка EMaterialParameterType::Font
14994     Записывает в bResult значение GameThread_GetParameterValue(FontParameterValues, ParameterInfo, OutResult)
14994     Выходит из ближайшего цикла или switch — break;
14995   Ветка EMaterialParameterType::StaticSwitch
14995     Записывает в bResult значение GameThread_GetParameterValue(StaticSwitchParameterValues, ParameterInfo, OutResult)
14995     Выходит из ближайшего цикла или switch — break;
14996   Ветка EMaterialParameterType::ParameterCollection
14996     Записывает в bResult значение GameThread_GetParameterValue(ParameterCollectionParameterValues, ParameterInfo, OutResult)
14996     Выходит из ближайшего цикла или switch — break;
14997   Ветка EMaterialParameterType::StaticComponentMask
14997     Записывает в bResult значение GameThread_GetParameterValue(StaticComponentMaskParameterValues, ParameterInfo, OutResult)
14997     Выходит из ближайшего цикла или switch — break;
14998   Ветка default
14998     Вызывает checkNoEntry()
14998     Выходит из ближайшего цикла или switch — break;
15001 Если (!bResult && Parent && !RecursionGuard.Contains(this))
15003   Вызывает RecursionGuard.Set(this)
15004   Записывает в bResult значение Parent->GetParameterOverrideValue(Type, ParameterName, OutResult, RecursionGuard)
15007 Возвращает bResult
```

<a id="sym-1335440"></a>

## FMaterialLayersFunctionsID::operator ==

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15014 · function

```
bool FMaterialLayersFunctionsID::operator ==(const FMaterialLayersFunctionsID & Reference) const
```

AST · строки 15014–15017

```
15016 Возвращает LayerIDs == Reference.LayerIDs && BlendIDs == Reference.BlendIDs && LayerStates == Reference.LayerStates
```

<a id="sym-1335441"></a>

## FMaterialLayersFunctionsID::SerializeForDDC

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15020 · function

```
void FMaterialLayersFunctionsID::SerializeForDDC(FArchive & Ar)
```

AST · строки 15020–15025

```
15022 Операция — Ar << LayerIDs
15023 Операция — Ar << BlendIDs
15024 Операция — Ar << LayerStates
```

<a id="sym-1335442"></a>

## FMaterialLayersFunctionsID::UpdateHash

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15028 · function

```
void FMaterialLayersFunctionsID::UpdateHash(FXxHash64Builder & HashState) const
```

AST · строки 15028–15039

```
15030 Перебор — for (const FGuid &Guid : LayerIDs)
15032   Вызывает HashState.Update((const uint8*)&Guid, sizeof(FGuid))
15034 Перебор — for (const FGuid &Guid : BlendIDs)
15036   Вызывает HashState.Update((const uint8*)&Guid, sizeof(FGuid))
15038 Вызывает HashState.Update((const uint8*)LayerStates.GetData(), LayerStates.Num()*LayerStates.GetTypeSize())
```

<a id="sym-1335443"></a>

## FMaterialLayersFunctionsID::AppendKeyString

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15041 · function

```
void FMaterialLayersFunctionsID::AppendKeyString(FString & KeyString) const
```

AST · строки 15041–15045

```
15043 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
15044 Вызывает Append(KeyGen)
```

<a id="sym-1335444"></a>

## FMaterialLayersFunctionsID::Append

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15047 · function

```
void FMaterialLayersFunctionsID::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 15047–15061

```
15049 Перебор — for (const FGuid &Guid : LayerIDs)
15051   Вызывает KeyGen.Append(Guid)
15053 Перебор — for (const FGuid &Guid : BlendIDs)
15055   Вызывает KeyGen.Append(Guid)
15057 Перебор — for (bool State : LayerStates)
15059   Вызывает KeyGen.AppendBoolInt(State)
```

<a id="sym-1335445"></a>

## FMaterialLayersFunctionsRuntimeData::~FMaterialLayersFunctionsRuntimeData

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15070 · function

```
FMaterialLayersFunctionsRuntimeData::~FMaterialLayersFunctionsRuntimeData()
```

AST · строки 15070–15077

```
15072 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15075   Вызывает checkf(!LegacySerializedEditorOnlyData, TEXT("LegacySerializedEditorOnlyData should have been acquired by FStaticParameterSet"))
```

<a id="sym-1335446"></a>

## FMaterialLayersFunctionsRuntimeData::SerializeFromMismatchedTag

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15079 · function

```
bool FMaterialLayersFunctionsRuntimeData::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 15079–15095

```
15081 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15082   Объявляет — static const FName MaterialLayersFunctionsName("MaterialLayersFunctions");
15083   Объявляет — static const FName MaterialLayersPropertyName("MaterialLayers");
15084   Если (Tag.GetType().IsStruct(MaterialLayersFunctionsName) && Tag.Name == MaterialLayersPropertyName)
15087     Объявляет — FMaterialLayersFunctions LocalMaterialLayers;
15088     Вызывает FMaterialLayersFunctions::StaticStruct()->SerializeItem(Slot, &LocalMaterialLayers, nullptr)
15089     Записывает в *this значение MoveTemp(LocalMaterialLayers.GetRuntime())
15090     Вызывает LegacySerializedEditorOnlyData.Reset(new FMaterialLayersFunctionsEditorOnlyData(MoveTemp(LocalMaterialLayers.EditorOnly)))
15091     Возвращает true
15094 Возвращает false
```

<a id="sym-1335447"></a>

## FMaterialLayersFunctionsRuntimeData::GetID

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15098 · function

```
const FMaterialLayersFunctionsID FMaterialLayersFunctionsRuntimeData::GetID(const FMaterialLayersFunctionsEditorOnlyData & EditorOnly) const
```

AST · строки 15098–15138

```
15100 Объявляет — FMaterialLayersFunctionsID Result;
15103 Вызывает Result.LayerIDs.SetNum(Layers.Num())
15104 Цикл — for (int i=0; i<Layers.Num(); ++i)
15106   Объявляет — const UMaterialFunctionInterface* Layer = Layers[i];
15107   Если (Layer)
15109     Вызывает check(Layer->StateId.IsValid())
15110     Записывает в Result.LayerIDs[i] значение Layer->StateId
15112   Иначе
15114     Записывает в Result.LayerIDs[i] значение FGuid()
15119 Вызывает Result.BlendIDs.SetNum(Blends.Num())
15120 Цикл — for (int i = 0; i < Blends.Num(); ++i)
15122   Объявляет — const UMaterialFunctionInterface* Blend = Blends[i];
15123   Если (Blend)
15125     Вызывает check(Blend->StateId.IsValid())
15126     Записывает в Result.BlendIDs[i] значение Blend->StateId
15128   Иначе
15130     Записывает в Result.BlendIDs[i] значение FGuid()
15135 Записывает в Result.LayerStates значение EditorOnly.LayerStates
15137 Возвращает Result
```

<a id="sym-1335448"></a>

## FMaterialLayersFunctions::GetStaticPermutationString

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15140 · function

```
FString FMaterialLayersFunctions::GetStaticPermutationString() const
```

AST · строки 15140–15146

```
15142 Объявляет — FString StaticKeyString;
15143 Объявляет — FShaderKeyGenerator KeyGen(StaticKeyString);
15144 Вызывает AppendStaticPermutationKey(KeyGen)
15145 Возвращает StaticKeyString
```

<a id="sym-1335449"></a>

## FMaterialLayersFunctions::AppendStaticPermutationKey

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15148 · function

```
void FMaterialLayersFunctions::AppendStaticPermutationKey(FShaderKeyGenerator & KeyGen) const
```

AST · строки 15148–15151

```
15150 Вызывает GetID().Append(KeyGen)
```

<a id="sym-1335450"></a>

## FMaterialLayersFunctions::SerializeLegacy

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15153 · function

```
void FMaterialLayersFunctions::SerializeLegacy(FArchive & Ar)
```

AST · строки 15153–15157

```
15155 Объявляет — FString KeyString_DEPRECATED;
15156 Операция — Ar << KeyString_DEPRECATED
```

<a id="sym-1335451"></a>

## FMaterialLayersFunctions::PostSerialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15161 · function

```
void FMaterialLayersFunctions::PostSerialize(const FArchive & Ar)
```

AST · строки 15161–15222

```
15163 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15164   Если (Ar.IsLoading())
15166     Если (LayerStates_DEPRECATED.Num() > 0)
15168       Записывает в EditorOnly.LayerStates значение MoveTemp(LayerStates_DEPRECATED)
15170     Если (LayerNames_DEPRECATED.Num() > 0)
15172       Записывает в EditorOnly.LayerNames значение MoveTemp(LayerNames_DEPRECATED)
15174     Если (RestrictToLayerRelatives_DEPRECATED.Num() > 0)
15176       Записывает в EditorOnly.RestrictToLayerRelatives значение MoveTemp(RestrictToLayerRelatives_DEPRECATED)
15178     Если (RestrictToBlendRelatives_DEPRECATED.Num() > 0)
15180       Записывает в EditorOnly.RestrictToBlendRelatives значение MoveTemp(RestrictToBlendRelatives_DEPRECATED)
15182     Если (LayerGuids_DEPRECATED.Num() > 0)
15184       Записывает в EditorOnly.LayerGuids значение MoveTemp(LayerGuids_DEPRECATED)
15186     Если (LayerLinkStates_DEPRECATED.Num() > 0)
15188       Записывает в EditorOnly.LayerLinkStates значение MoveTemp(LayerLinkStates_DEPRECATED)
15190     Если (DeletedParentLayerGuids_DEPRECATED.Num() > 0)
15192       Записывает в EditorOnly.DeletedParentLayerGuids значение MoveTemp(DeletedParentLayerGuids_DEPRECATED)
15195     Объявляет — const int32 NumLayers = Layers.Num();
15196     Если (EditorOnly.LayerGuids.Num() != NumLayers || EditorOnly.LayerLinkStates.Num() != NumLayers)
15199       Вызывает EditorOnly.LayerGuids.Empty(NumLayers)
15200       Вызывает EditorOnly.LayerLinkStates.Empty(NumLayers)
15202       Если (NumLayers > 0)
15204         Вызывает EditorOnly.LayerGuids.Add(BackgroundGuid)
15205         Вызывает EditorOnly.LayerLinkStates.Add(EMaterialLayerLinkState::Uninitialized)
15207         Цикл — for (int32 i = 1; i < NumLayers; ++i)
15214           Вызывает EditorOnly.LayerGuids.Add(FGuid(3u, 0u, 0u, i))
15215           Вызывает EditorOnly.LayerLinkStates.Add(EMaterialLayerLinkState::Uninitialized)
```

<a id="sym-1335452"></a>

## FMaterialLayersFunctions::AddDefaultBackgroundLayer

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15227 · function

```
void FMaterialLayersFunctions::AddDefaultBackgroundLayer()
```

AST · строки 15227–15239

```
15230 Вызывает Layers.AddDefaulted()
15231 Вызывает EditorOnly.LayerStates.Add(true)
15232 Объявляет — FText LayerName = FText(LOCTEXT("Background", "Background"));
15233 Вызывает EditorOnly.LayerNames.Add(LayerName)
15234 Вызывает EditorOnly.RestrictToLayerRelatives.Add(false)
15237 Вызывает EditorOnly.LayerGuids.Add(BackgroundGuid)
15238 Вызывает EditorOnly.LayerLinkStates.Add(EMaterialLayerLinkState::NotFromParent)
```

<a id="sym-1335453"></a>

## FMaterialLayersFunctions::AppendBlendedLayer

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15241 · function

```
int32 FMaterialLayersFunctions::AppendBlendedLayer()
```

AST · строки 15241–15256

```
15243 Объявляет — const int32 LayerIndex = Layers.AddDefaulted();
15244 Вызывает Blends.AddDefaulted()
15246 Вызывает EditorOnly.LayerStates.Add(true)
15247 Объявляет — FText LayerName = FText::Format(LOCTEXT("LayerPrefix", "Layer {0}"), Layers.Num() - 1);
15248 Вызывает EditorOnly.LayerNames.Add(LayerName)
15249 Вызывает EditorOnly.RestrictToLayerRelatives.Add(false)
15250 Вызывает EditorOnly.RestrictToBlendRelatives.Add(false)
15251 Вызывает CookDeterminism::LogWarningIfCooking(TEXT("AppendBlendedLayer creating NewGuid"))
15252 Вызывает EditorOnly.LayerGuids.Add(FGuid::NewGuid())
15253 Вызывает EditorOnly.LayerLinkStates.Add(EMaterialLayerLinkState::NotFromParent)
15255 Возвращает LayerIndex
```

<a id="sym-1335454"></a>

## FMaterialLayersFunctions::AddLayerCopy

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15258 · function

```
int32 FMaterialLayersFunctions::AddLayerCopy(const FMaterialLayersFunctionsRuntimeData & Source,const FMaterialLayersFunctionsEditorOnlyData & SourceEditorOnly,int32 SourceLayerIndex,bool bVisible,EMaterialLayerLinkState LinkState)
```

AST · строки 15258–15287

```
15264 Вызывает check(LinkState != EMaterialLayerLinkState::Uninitialized)
15265 Объявляет — const int32 LayerIndex = Layers.Num();
15267 Вызывает Layers.Add(Source.Layers[SourceLayerIndex])
15269 Если (LayerIndex > 0)
15271   Вызывает Blends.Add(Source.Blends[SourceLayerIndex - 1])
15274 Вызывает EditorOnly.LayerStates.Add(bVisible)
15275 Вызывает EditorOnly.LayerNames.Add(SourceEditorOnly.LayerNames[SourceLayerIndex])
15276 Вызывает EditorOnly.RestrictToLayerRelatives.Add(SourceEditorOnly.RestrictToLayerRelatives[SourceLayerIndex])
15278 Если (LayerIndex > 0)
15280   Вызывает EditorOnly.RestrictToBlendRelatives.Add(SourceEditorOnly.RestrictToBlendRelatives[SourceLayerIndex - 1])
15283 Вызывает EditorOnly.LayerGuids.Add(SourceEditorOnly.LayerGuids[SourceLayerIndex])
15284 Вызывает EditorOnly.LayerLinkStates.Add(LinkState)
15286 Возвращает LayerIndex
```

<a id="sym-1335455"></a>

## FMaterialLayersFunctions::InsertLayerCopy

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15289 · function

```
void FMaterialLayersFunctions::InsertLayerCopy(const FMaterialLayersFunctionsRuntimeData & Source,const FMaterialLayersFunctionsEditorOnlyData & SourceEditorOnly,int32 SourceLayerIndex,EMaterialLayerLinkState LinkState,int32 LayerIndex)
```

AST · строки 15289–15305

```
15295 Вызывает check(LinkState != EMaterialLayerLinkState::Uninitialized)
15296 Вызывает check(LayerIndex > 0)
15297 Вызывает Layers.Insert(Source.Layers[SourceLayerIndex], LayerIndex)
15298 Вызывает Blends.Insert(Source.Blends[SourceLayerIndex - 1], LayerIndex - 1)
15299 Вызывает EditorOnly.RestrictToBlendRelatives.Insert(SourceEditorOnly.RestrictToBlendRelatives[SourceLayerIndex - 1], LayerIndex - 1)
15300 Вызывает EditorOnly.LayerStates.Insert(SourceEditorOnly.LayerStates[SourceLayerIndex], LayerIndex)
15301 Вызывает EditorOnly.LayerNames.Insert(SourceEditorOnly.LayerNames[SourceLayerIndex], LayerIndex)
15302 Вызывает EditorOnly.RestrictToLayerRelatives.Insert(SourceEditorOnly.RestrictToLayerRelatives[SourceLayerIndex], LayerIndex)
15303 Вызывает EditorOnly.LayerGuids.Insert(SourceEditorOnly.LayerGuids[SourceLayerIndex], LayerIndex)
15304 Вызывает EditorOnly.LayerLinkStates.Insert(LinkState, LayerIndex)
```

<a id="sym-1335456"></a>

## FMaterialLayersFunctions::RemoveBlendedLayerAt

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15307 · function

```
void FMaterialLayersFunctions::RemoveBlendedLayerAt(int32 Index)
```

AST · строки 15307–15336

```
15309 Если (Layers.IsValidIndex(Index))
15311   Вызывает check(Layers.IsValidIndex(Index) && Blends.IsValidIndex(Index - 1))
15312   Вызывает Layers.RemoveAt(Index)
15313   Вызывает Blends.RemoveAt(Index - 1)
15315   Вызывает check(EditorOnly.LayerStates.IsValidIndex(Index) && EditorOnly.LayerNames.IsValidIndex(Index) && EditorOnly.RestrictToLayerRelatives.IsValidIndex(Index) && EditorOnly.RestrictToBlendRelatives.IsValidIndex(Index - 1))
15320   Вызывает EditorOnly.RestrictToBlendRelatives.RemoveAt(Index - 1)
15322   Если (EditorOnly.LayerLinkStates[Index] != EMaterialLayerLinkState::NotFromParent)
15325     Объявляет — const FGuid& LayerGuid = EditorOnly.LayerGuids[Index];
15326     Вызывает check(!EditorOnly.DeletedParentLayerGuids.Contains(LayerGuid))
15327     Вызывает EditorOnly.DeletedParentLayerGuids.Add(LayerGuid)
15330   Вызывает EditorOnly.LayerStates.RemoveAt(Index)
15331   Вызывает EditorOnly.LayerNames.RemoveAt(Index)
15332   Вызывает EditorOnly.RestrictToLayerRelatives.RemoveAt(Index)
15333   Вызывает EditorOnly.LayerGuids.RemoveAt(Index)
15334   Вызывает EditorOnly.LayerLinkStates.RemoveAt(Index)
```

<a id="sym-1335457"></a>

## FMaterialLayersFunctions::MoveBlendedLayer

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15338 · function

```
void FMaterialLayersFunctions::MoveBlendedLayer(int32 SrcLayerIndex,int32 DstLayerIndex)
```

AST · строки 15338–15353

```
15340 Вызывает check(SrcLayerIndex > 0)
15341 Вызывает check(DstLayerIndex > 0)
15342 Если (SrcLayerIndex != DstLayerIndex)
15344   Вызывает Layers.Swap(SrcLayerIndex, DstLayerIndex)
15345   Вызывает Blends.Swap(SrcLayerIndex - 1, DstLayerIndex - 1)
15346   Вызывает EditorOnly.RestrictToBlendRelatives.Swap(SrcLayerIndex - 1, DstLayerIndex - 1)
15347   Вызывает EditorOnly.LayerStates.Swap(SrcLayerIndex, DstLayerIndex)
15348   Вызывает EditorOnly.LayerNames.Swap(SrcLayerIndex, DstLayerIndex)
15349   Вызывает EditorOnly.RestrictToLayerRelatives.Swap(SrcLayerIndex, DstLayerIndex)
15350   Вызывает EditorOnly.LayerGuids.Swap(SrcLayerIndex, DstLayerIndex)
15351   Вызывает EditorOnly.LayerLinkStates.Swap(SrcLayerIndex, DstLayerIndex)
```

<a id="sym-1335458"></a>

## FMaterialLayersFunctions::UnlinkLayerFromParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15355 · function

```
void FMaterialLayersFunctions::UnlinkLayerFromParent(int32 Index)
```

AST · строки 15355–15361

```
15357 Если (EditorOnly.LayerLinkStates[Index] == EMaterialLayerLinkState::LinkedToParent)
15359   Записывает в EditorOnly.LayerLinkStates[Index] значение EMaterialLayerLinkState::UnlinkedFromParent
```

<a id="sym-1335459"></a>

## FMaterialLayersFunctions::IsLayerLinkedToParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15363 · function

```
bool FMaterialLayersFunctions::IsLayerLinkedToParent(int32 Index) const
```

AST · строки 15363–15370

```
15365 Если (EditorOnly.LayerLinkStates.IsValidIndex(Index))
15367   Возвращает EditorOnly.LayerLinkStates[Index] == EMaterialLayerLinkState::LinkedToParent
15369 Возвращает false
```

<a id="sym-1335460"></a>

## FMaterialLayersFunctions::RelinkLayersToParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15372 · function

```
void FMaterialLayersFunctions::RelinkLayersToParent()
```

AST · строки 15372–15382

```
15374 Цикл — for (int32 Index = 0; Index < EditorOnly.LayerLinkStates.Num(); ++Index)
15376   Если (EditorOnly.LayerLinkStates[Index] == EMaterialLayerLinkState::UnlinkedFromParent)
15378     Записывает в EditorOnly.LayerLinkStates[Index] значение EMaterialLayerLinkState::LinkedToParent
15381 Вызывает EditorOnly.DeletedParentLayerGuids.Empty()
```

<a id="sym-1335461"></a>

## FMaterialLayersFunctions::HasAnyUnlinkedLayers

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15384 · function

```
bool FMaterialLayersFunctions::HasAnyUnlinkedLayers() const
```

AST · строки 15384–15398

```
15386 Если (EditorOnly.DeletedParentLayerGuids.Num() > 0)
15388   Возвращает true
15390 Цикл — for (int32 Index = 0; Index < EditorOnly.LayerLinkStates.Num(); ++Index)
15392   Если (EditorOnly.LayerLinkStates[Index] == EMaterialLayerLinkState::UnlinkedFromParent)
15394     Возвращает true
15397 Возвращает false
```

<a id="sym-1335462"></a>

## FMaterialLayersFunctionsEditorOnlyData::LinkAllLayersToParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15400 · function

```
void FMaterialLayersFunctionsEditorOnlyData::LinkAllLayersToParent()
```

AST · строки 15400–15406

```
15402 Цикл — for (int32 Index = 0; Index < LayerLinkStates.Num(); ++Index)
15404   Записывает в LayerLinkStates[Index] значение EMaterialLayerLinkState::LinkedToParent
```

<a id="sym-1335463"></a>

## FMaterialLayersFunctions::MatchesParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15408 · function

```
bool FMaterialLayersFunctions::MatchesParent(const FMaterialLayersFunctionsRuntimeData & Runtime,const FMaterialLayersFunctionsEditorOnlyData & EditorOnly,const FMaterialLayersFunctionsRuntimeData & ParentRuntime,const FMaterialLayersFunctionsEditorOnlyData & ParentEditorOnly)
```

AST · строки 15408–15453

```
15413 Если (Runtime.Layers.Num() != ParentRuntime.Layers.Num())
15415   Возвращает false
15418 Цикл — for (int32 LayerIndex = 0; LayerIndex < Runtime.Layers.Num(); ++LayerIndex)
15420   Объявляет — const EMaterialLayerLinkState LinkState = EditorOnly.LayerLinkStates[LayerIndex];
15421   Если (LinkState != EMaterialLayerLinkState::LinkedToParent)
15423     Возвращает false
15426   Объявляет — const FGuid& LayerGuid = EditorOnly.LayerGuids[LayerIndex];
15427   Объявляет — const int32 ParentLayerIndex = ParentEditorOnly.LayerGuids.Find(LayerGuid);
15428   Если (ParentLayerIndex != LayerIndex)
15430     Возвращает false
15435   Объявляет — const bool bLayerVisible = (EditorOnly.LayerStates.Num() > 0) ? EditorOnly.LayerStates[LayerIndex] : true;
15436   Объявляет — const bool bParentLayerVisible = (ParentEditorOnly.LayerStates.Num() > 0) ? ParentEditorOnly.LayerStates[ParentLayerIndex] : true;
15437   Если (bLayerVisible != bParentLayerVisible)
15439     Возвращает false
15441   Если (Runtime.Layers[LayerIndex] != ParentRuntime.Layers[ParentLayerIndex])
15443     Возвращает false
15446   Если (LayerIndex > 0 && Runtime.Blends[LayerIndex - 1] == ParentRuntime.Blends[ParentLayerIndex - 1])
15448     Возвращает false
15452 Возвращает true
```

<a id="sym-1335464"></a>

## FMaterialLayersFunctions::ResolveParent

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15455 · function

```
bool FMaterialLayersFunctions::ResolveParent(const FMaterialLayersFunctionsRuntimeData & ParentRuntime,const FMaterialLayersFunctionsEditorOnlyData & ParentEditorOnly,FMaterialLayersFunctionsRuntimeData & Runtime,FMaterialLayersFunctionsEditorOnlyData & EditorOnly,TArray<int32> & OutRemapLayerIndices)
```

AST · строки 15455–15643

```
15461 Вызывает check(EditorOnly.LayerGuids.Num() == Runtime.Layers.Num())
15462 Вызывает check(EditorOnly.LayerLinkStates.Num() == Runtime.Layers.Num())
15464 Объявляет — FMaterialLayersFunctions ResolvedLayers;
15465 Объявляет — TArray<int32> ParentLayerIndices;
15467 Вызывает ResolvedLayers.Empty()
15470 Записывает в ResolvedLayers.LayerStackCache значение ParentRuntime.LayerStackCache
15472 Объявляет — bool bHasUninitializedLinks = false;
15473 Цикл — for (int32 LayerIndex = 0; LayerIndex < Runtime.Layers.Num(); ++LayerIndex)
15475   Объявляет — const FText& LayerName = EditorOnly.LayerNames[LayerIndex];
15476   Объявляет — const FGuid& LayerGuid = EditorOnly.LayerGuids[LayerIndex];
15477   Объявляет — const bool bLayerVisible = EditorOnly.LayerStates[LayerIndex];
15478   Объявляет — const EMaterialLayerLinkState LinkState = EditorOnly.LayerLinkStates[LayerIndex];
15480   Объявляет — int32 ParentLayerIndex = INDEX_NONE;
15481   Если (LinkState == EMaterialLayerLinkState::Uninitialized)
15483     Записывает в bHasUninitializedLinks значение true
15484     Если (LayerIndex == 0)
15487       Если (ParentRuntime.Layers.Num() > 0)
15489         Записывает в ParentLayerIndex значение 0
15492     Иначе
15494       Цикл — for (int32 CheckLayerIndex = 1; CheckLayerIndex < ParentRuntime.Layers.Num(); ++CheckLayerIndex)
15497         Если (LayerName.EqualTo(ParentEditorOnly.LayerNames[CheckLayerIndex]) && !ParentLayerIndices.Contains(CheckLayerIndex))
15500           Записывает в ParentLayerIndex значение CheckLayerIndex
15501           Выходит из ближайшего цикла или switch — break;
15506     Объявляет — int32 ResolvedLayerIndex = INDEX_NONE;
15507     Если (ParentLayerIndex == INDEX_NONE)
15510       Записывает в ResolvedLayerIndex значение ResolvedLayers.AddLayerCopy(Runtime, EditorOnly, LayerIndex, bLayerVisible, EMaterialLayerLinkState::NotFromParent)
15511       Вызывает ParentLayerIndices.Add(INDEX_NONE)
15513     Иначе
15516       Если (Runtime.Layers[LayerIndex] == ParentRuntime.Layers[ParentLayerIndex] && (LayerIndex == 0 || Runtime.Blends[LayerIndex - 1] == ParentRuntime.Blends[ParentLayerIndex - 1]))
15520         Записывает в ResolvedLayerIndex значение ResolvedLayers.AddLayerCopy(ParentRuntime, ParentEditorOnly, ParentLayerIndex, bLayerVisible, EMaterialLayerLinkState::LinkedToParent)
15522       Иначе
15525         Записывает в ResolvedLayerIndex значение ResolvedLayers.AddLayerCopy(Runtime, EditorOnly, LayerIndex, bLayerVisible, EMaterialLayerLinkState::UnlinkedFromParent)
15526         Записывает в ResolvedLayers.EditorOnly.LayerGuids[ResolvedLayerIndex] значение ParentEditorOnly.LayerGuids[ParentLayerIndex]
15530       Вызывает check(!ParentLayerIndices.Contains(ParentLayerIndex))
15531       Вызывает ParentLayerIndices.Add(ParentLayerIndex)
15535     Вызывает check(ResolvedLayerIndex != INDEX_NONE)
15537   Иначе
15537     Если (LinkState == EMaterialLayerLinkState::LinkedToParent)
15539       Вызывает check(LayerGuid.IsValid())
15540       Записывает в ParentLayerIndex значение ParentEditorOnly.LayerGuids.Find(LayerGuid)
15541       Если (ParentLayerIndex != INDEX_NONE)
15544         Вызывает ResolvedLayers.AddLayerCopy(ParentRuntime, ParentEditorOnly, ParentLayerIndex, bLayerVisible, EMaterialLayerLinkState::LinkedToParent)
15545         Вызывает check(!ParentLayerIndices.Contains(ParentLayerIndex))
15546         Вызывает ParentLayerIndices.Add(ParentLayerIndex)
15550     Иначе
15553       Вызывает check(LayerGuid.IsValid())
15554       Вызывает check(LinkState == EMaterialLayerLinkState::UnlinkedFromParent || LinkState == EMaterialLayerLinkState::NotFromParent)
15556       Если (LinkState == EMaterialLayerLinkState::UnlinkedFromParent)
15559         Записывает в ParentLayerIndex значение ParentEditorOnly.LayerGuids.Find(LayerGuid)
15561       Вызывает check(ParentLayerIndex == INDEX_NONE || !ParentLayerIndices.Contains(ParentLayerIndex))
15564       Вызывает ResolvedLayers.AddLayerCopy(Runtime, EditorOnly, LayerIndex, bLayerVisible, (ParentLayerIndex == INDEX_NONE) ? EMaterialLayerLinkState::NotFromParent : EMaterialLayerLinkState::UnlinkedFromParent)
15565       Вызывает ParentLayerIndices.Add(ParentLayerIndex)
15569 Вызывает check(ResolvedLayers.Layers.Num() == ParentLayerIndices.Num())
15572 Цикл — for (int32 ParentLayerIndex = 1; ParentLayerIndex < ParentRuntime.Layers.Num(); ++ParentLayerIndex)
15574   Если (ParentLayerIndices.Contains(ParentLayerIndex))
15577     Переходит к следующей итерации — continue;
15580   Объявляет — const FGuid& ParentLayerGuid = ParentEditorOnly.LayerGuids[ParentLayerIndex];
15581   Если (EditorOnly.DeletedParentLayerGuids.Contains(ParentLayerGuid))
15584     Вызывает ResolvedLayers.EditorOnly.DeletedParentLayerGuids.Add(ParentLayerGuid)
15585     Переходит к следующей итерации — continue;
15588   Если (bHasUninitializedLinks)
15595     Вызывает ResolvedLayers.EditorOnly.DeletedParentLayerGuids.Add(ParentLayerGuid)
15596     Переходит к следующей итерации — continue;
15600   Объявляет — int32 InsertLayerIndex = INDEX_NONE;
15602   Объявляет — int32 CheckLayerIndex = ParentLayerIndex;
15603   Цикл с условием — while (InsertLayerIndex == INDEX_NONE)
15605     Операция — --CheckLayerIndex
15606     Если (CheckLayerIndex == 0)
15608       Записывает в InsertLayerIndex значение 0
15610     Иначе
15612       Записывает в InsertLayerIndex значение ParentLayerIndices.Find(CheckLayerIndex)
15617   Вызывает ParentLayerIndices.Insert(ParentLayerIndex, InsertLayerIndex + 1)
15618   Вызывает ResolvedLayers.InsertLayerCopy(ParentRuntime, ParentEditorOnly, ParentLayerIndex, EMaterialLayerLinkState::LinkedToParent, InsertLayerIndex + 1)
15621 Объявляет — bool bUpdatedLayerIndices = Runtime.Layers.Num() != ResolvedLayers.Layers.Num() || EditorOnly.DeletedParentLayerGuids.Num() != ResolvedLayers.EditorOnly.DeletedParentLayerGuids.Num();
15624 Вызывает OutRemapLayerIndices.SetNumUninitialized(Runtime.Layers.Num())
15625 Цикл — for (int32 PrevLayerIndex = 0; PrevLayerIndex < Runtime.Layers.Num(); ++PrevLayerIndex)
15627   Объявляет — const FGuid& LayerGuid = EditorOnly.LayerGuids[PrevLayerIndex];
15628   Объявляет — const int32 ResolvedLayerIndex = ResolvedLayers.EditorOnly.LayerGuids.Find(LayerGuid);
15629   Записывает в OutRemapLayerIndices[PrevLayerIndex] значение ResolvedLayerIndex
15631   Если (PrevLayerIndex != ResolvedLayerIndex)
15633     Записывает в bUpdatedLayerIndices значение true
15638 Записывает в Runtime значение MoveTemp(static_cast<FMaterialLayersFunctionsRuntimeData&>(ResolvedLayers))
15639 Записывает в EditorOnly значение MoveTemp(ResolvedLayers.EditorOnly)
15642 Возвращает bUpdatedLayerIndices
```

<a id="sym-1335465"></a>

## FMaterialLayersFunctions::Validate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15645 · function

```
void FMaterialLayersFunctions::Validate(const FMaterialLayersFunctionsRuntimeData & Runtime,const FMaterialLayersFunctionsEditorOnlyData & EditorOnly)
```

AST · строки 15645–15655

```
15647 Если (Runtime.Layers.Num() > 0)
15649   Вызывает check(Runtime.Blends.Num() == Runtime.Layers.Num() - 1)
15650   Вызывает check(Runtime.Layers.Num() == EditorOnly.LayerStates.Num())
15651   Вызывает check(Runtime.Layers.Num() == EditorOnly.LayerNames.Num())
15652   Вызывает check(Runtime.Layers.Num() == EditorOnly.LayerGuids.Num())
15653   Вызывает check(Runtime.Layers.Num() == EditorOnly.LayerLinkStates.Num())
```

<a id="sym-1335466"></a>

## UMaterialExpressionMaterialFunctionCall::UMaterialExpressionMaterialFunctionCall

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15663 · function

```
UMaterialExpressionMaterialFunctionCall::UMaterialExpressionMaterialFunctionCall(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15663–15675

```
15664 Инициализирует — : Super(ObjectInitializer)
15666 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15667   Записывает в bShowOutputNameOnPin значение true
15668   Записывает в bHidePreviewWindow значение true
15671   Вызывает FunctionInputs.Empty()
15672   Вызывает FunctionOutputs.Empty()
15673   Вызывает Outputs.Empty()
```

<a id="sym-1335467"></a>

## UMaterialExpressionMaterialFunctionCall::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15677 · function

```
void UMaterialExpressionMaterialFunctionCall::PostLoad()
```

AST · строки 15677–15686

```
15679 Если (MaterialFunction)
15681   Вызывает MaterialFunction->ConditionalPreload()
15682   Вызывает MaterialFunction->ConditionalPostLoad()
15685 Вызывает Super::PostLoad()
```

<a id="sym-1335468"></a>

## UMaterialExpressionMaterialFunctionCall::IterateDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15689 · function

```
bool UMaterialExpressionMaterialFunctionCall::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

AST · строки 15689–15703

```
15691 Если (UMaterialFunctionInterface* MaterialFunctionInterface = MaterialFunction)
15693   Если (!MaterialFunctionInterface->IterateDependentFunctions(Predicate))
15695     Возвращает false
15697   Если (!Predicate(MaterialFunctionInterface))
15699     Возвращает false
15702 Возвращает true
```

<a id="sym-1335469"></a>

## UMaterialExpressionMaterialFunctionCall::GetDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15705 · function

```
void UMaterialExpressionMaterialFunctionCall::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

AST · строки 15705–15712

```
15707 Вызывает IterateDependentFunctions([&DependentFunctions](UMaterialFunctionInterface* InMaterialFunction) -> bool { DependentFunctions.AddUnique(InMaterialFunction); return true; })
```

<a id="sym-1335470"></a>

## UMaterialExpressionMaterialFunctionCall::GetDependentFunctions::__anonfc0f4f1b0702

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15708 · function

```
bool UMaterialExpressionMaterialFunctionCall::GetDependentFunctions::__anonfc0f4f1b0702(UMaterialFunctionInterface* InMaterialFunction)
```

Лямбда AST · строки 15708–15711

```
15707 Захват лямбды — [&DependentFunctions]
15709 Вызывает DependentFunctions.AddUnique(InMaterialFunction)
15710 Возвращает true
```

<a id="sym-1335471"></a>

## UMaterialExpressionMaterialFunctionCall::PreEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15716 · function

```
void UMaterialExpressionMaterialFunctionCall::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 15716–15724

```
15718 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MaterialFunction))
15721   Записывает в SavedMaterialFunction значение MaterialFunction
15723 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1335472"></a>

## UMaterialExpressionMaterialFunctionCall::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15726 · function

```
void UMaterialExpressionMaterialFunctionCall::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 15726–15741

```
15728 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MaterialFunction))
15731   Вызывает SetMaterialFunctionEx(SavedMaterialFunction, MaterialFunction)
15732   Записывает в SavedMaterialFunction значение nullptr
15734 Иначе
15734   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Redirected)
15737     Вызывает UpdateFromFunctionResource()
15740 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335473"></a>

## UMaterialExpressionMaterialFunctionCall::LinkFunctionIntoCaller

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15743 · function

```
void UMaterialExpressionMaterialFunctionCall::LinkFunctionIntoCaller(FMaterialCompiler * Compiler)
```

AST · строки 15743–15747

```
15745 Вызывает MaterialFunction->LinkIntoCaller(FunctionInputs)
15746 Вызывает PushParameterOwner(Compiler)
```

<a id="sym-1335474"></a>

## UMaterialExpressionMaterialFunctionCall::UnlinkFunctionFromCaller

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15749 · function

```
void UMaterialExpressionMaterialFunctionCall::UnlinkFunctionFromCaller(FMaterialCompiler * Compiler)
```

AST · строки 15749–15753

```
15751 Вызывает PopParameterOwner(Compiler)
15752 Вызывает MaterialFunction->UnlinkFromCaller()
```

<a id="sym-1335475"></a>

## UMaterialExpressionMaterialFunctionCall::PushParameterOwner

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15755 · function

```
void UMaterialExpressionMaterialFunctionCall::PushParameterOwner(FMaterialCompiler * Compiler)
```

AST · строки 15755–15763

```
15759 Если (Compiler && FunctionParameterInfo.Association != EMaterialParameterAssociation::GlobalParameter)
15761   Вызывает Compiler->PushParameterOwner(FunctionParameterInfo)
```

<a id="sym-1335476"></a>

## UMaterialExpressionMaterialFunctionCall::PopParameterOwner

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15765 · function

```
void UMaterialExpressionMaterialFunctionCall::PopParameterOwner(FMaterialCompiler * Compiler)
```

AST · строки 15765–15772

```
15767 Если (Compiler && FunctionParameterInfo.Association != EMaterialParameterAssociation::GlobalParameter)
15769   Объявляет — const FMaterialParameterInfo PoppedParameterInfo = Compiler->PopParameterOwner();
15770   Вызывает check(PoppedParameterInfo == FunctionParameterInfo)
```

<a id="sym-1335477"></a>

## UMaterialExpressionMaterialFunctionCall::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15774 · function

```
int32 UMaterialExpressionMaterialFunctionCall::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 15774–15824

```
15776 Если (!MaterialFunction)
15778   Возвращает Compiler->Errorf(TEXT("Missing Material Function"))
15782 Цикл — for (int32 i = 0; i < FunctionInputs.Num(); i++)
15784   Если (!FunctionInputs[i].ExpressionInput)
15786     Возвращает Compiler->Errorf(TEXT("Function (%s) call input with index %d is unset."), *MaterialFunction->GetPathName(), i)
15790 Цикл — for (int32 i = 0; i < FunctionOutputs.Num(); i++)
15792   Если (!FunctionOutputs[i].ExpressionOutput)
15794     Возвращает Compiler->Errorf(TEXT("Function (%s) call output with index %d is unset."), *MaterialFunction->GetPathName(), i)
15798 Если (!FunctionOutputs.IsValidIndex(OutputIndex))
15800   Возвращает Compiler->Errorf(TEXT("Invalid function (%s) output"), *MaterialFunction->GetPathName())
15804 Вызывает LinkFunctionIntoCaller(Compiler)
15807 Объявляет — FMaterialFunctionCompileState LocalState(this);
15810 Объявляет — const int32 ExpressionStackCheckSize = SharedCompileState ? SharedCompileState->ExpressionStack.Num() : 0;
15811 Вызывает Compiler->PushFunction(SharedCompileState ? SharedCompileState : &LocalState)
15814 Объявляет — const int32 ReturnValue = MaterialFunction->Compile(Compiler, FunctionOutputs[OutputIndex]);
15817 Объявляет — FMaterialFunctionCompileState* CompileState = Compiler->PopFunction();
15818 Вызывает check(!SharedCompileState || CompileState->ExpressionStack.Num() == ExpressionStackCheckSize)
15821 Вызывает UnlinkFunctionFromCaller(Compiler)
15823 Возвращает ReturnValue
```

<a id="sym-1335478"></a>

## UMaterialExpressionMaterialFunctionCall::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15826 · function

```
void UMaterialExpressionMaterialFunctionCall::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 15826–15844

```
15828 Если (MaterialFunction)
15830   Объявляет — FString UserExposedCaption = MaterialFunction->GetUserExposedCaption();
15831   Если (!UserExposedCaption.IsEmpty())
15833     Вызывает OutCaptions.Add(UserExposedCaption)
15835   Иначе
15837     Вызывает OutCaptions.Add(MaterialFunction->GetName())
15840 Иначе
15842   Вызывает OutCaptions.Add(TEXT("Unspecified Function"))
```

<a id="sym-1335479"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15846 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionMaterialFunctionCall::GetInputsView()
```

AST · строки 15846–15855

```
15848 Вызывает CachedInputs.Empty()
15849 Вызывает CachedInputs.Reserve(FunctionInputs.Num())
15850 Цикл — for (int32 i = 0; i < FunctionInputs.Num(); i++)
15852   Вызывает CachedInputs.Add(&FunctionInputs[i].Input)
15854 Возвращает CachedInputs
```

<a id="sym-1335480"></a>

## UMaterialExpressionMaterialFunctionCall::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15857 · function

```
FExpressionInput * UMaterialExpressionMaterialFunctionCall::GetInput(int32 InputIndex)
```

AST · строки 15857–15860

```
15859 Возвращает FunctionInputs.IsValidIndex(InputIndex) ? &FunctionInputs[InputIndex].Input : nullptr
```

<a id="sym-1335481"></a>

## GetInputTypeName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15863 · function

```
const TCHAR * GetInputTypeName(uint8 InputType)
```

AST · строки 15863–15884

```
15865 Объявляет — const static TCHAR* TypeNames[FunctionInput_MAX] = { TEXT("S"), TEXT("V2"), TEXT("V3"), TEXT("V4"), TEXT("T2d"), TEXT("TCube"), TEXT("T2dArr"), TEXT("TVol"), TEXT("SB"), TEXT("MA"), TEXT("TExt"), TEXT("B"), TEXT("Stra") };
15882 Вызывает check(InputType < FunctionInput_MAX)
15883 Возвращает TypeNames[InputType]
```

<a id="sym-1335482"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputNameWithType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15886 · function

```
FName UMaterialExpressionMaterialFunctionCall::GetInputNameWithType(int32 InputIndex,bool bWithType) const
```

AST · строки 15886–15900

```
15888 Если (InputIndex < FunctionInputs.Num())
15890   Если (FunctionInputs[InputIndex].ExpressionInput != nullptr && bWithType)
15892     Возвращает *FString::Printf(TEXT("%s (%s)"), *FunctionInputs[InputIndex].Input.InputName.ToString(), GetInputTypeName(FunctionInputs[InputIndex].ExpressionInput->InputType))
15894   Иначе
15896     Возвращает FunctionInputs[InputIndex].Input.InputName
15899 Возвращает NAME_None
```

<a id="sym-1335483"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15902 · function

```
FName UMaterialExpressionMaterialFunctionCall::GetInputName(int32 InputIndex) const
```

Возвращает результат GetInputNameWithType с аргументами InputIndex, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15902–15905

```
15904 Возвращает GetInputNameWithType(InputIndex, true)
```

<a id="sym-1335484"></a>

## UMaterialExpressionMaterialFunctionCall::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15907 · function

```
bool UMaterialExpressionMaterialFunctionCall::IsInputConnectionRequired(int32 InputIndex) const
```

AST · строки 15907–15914

```
15909 Если (InputIndex < FunctionInputs.Num() && FunctionInputs[InputIndex].ExpressionInput != nullptr)
15911   Возвращает !FunctionInputs[InputIndex].ExpressionInput->bUsePreviewValueAsDefault
15913 Возвращает true
```

<a id="sym-1335485"></a>

## GetInputDefaultValueString

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15916 · function

```
FString GetInputDefaultValueString(EFunctionInputType InputType,const FVector4f & PreviewValue)
```

AST · строки 15916–15939

```
15918 Операция — static_assert(FunctionInput_Scalar < FunctionInput_Vector4, "Enum values out of order.");
15919 Вызывает check(InputType <= FunctionInput_Vector4)
15921 Объявляет — FString ValueString = FString::Printf(TEXT("DefaultValue = (%.2f"), PreviewValue.X);
15923 Если (InputType >= FunctionInput_Vector2)
15925   Обновляет ValueString операцией += с FString::Printf(TEXT(", %.2f"), PreviewValue.Y)
15928 Если (InputType >= FunctionInput_Vector3)
15930   Обновляет ValueString операцией += с FString::Printf(TEXT(", %.2f"), PreviewValue.Z)
15933 Если (InputType >= FunctionInput_Vector4)
15935   Обновляет ValueString операцией += с FString::Printf(TEXT(", %.2f"), PreviewValue.W)
15938 Возвращает ValueString + TEXT(")")
```

<a id="sym-1335486"></a>

## UMaterialExpressionMaterialFunctionCall::GetDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15941 · function

```
FString UMaterialExpressionMaterialFunctionCall::GetDescription() const
```

AST · строки 15941–15948

```
15943 Объявляет — FString Result = FString(*GetClass()->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")));
15944 Обновляет Result операцией += с TEXT(" (")
15945 Обновляет Result операцией += с Super::GetDescription()
15946 Обновляет Result операцией += с TEXT(")")
15947 Возвращает Result
```

<a id="sym-1335487"></a>

## UMaterialExpressionMaterialFunctionCall::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15950 · function

```
void UMaterialExpressionMaterialFunctionCall::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 15950–15996

```
15952 Если (MaterialFunction)
15954   Если (InputIndex != INDEX_NONE)
15956     Если (FunctionInputs.IsValidIndex(InputIndex))
15958       Объявляет — UMaterialExpressionFunctionInput* InputExpression = FunctionInputs[InputIndex].ExpressionInput;
15959       Если (InputExpression)
15961         Вызывает ConvertToMultilineToolTip(InputExpression->Description, 40, OutToolTip)
15962         Если (InputExpression->bUsePreviewValueAsDefault)
15965           Если (InputExpression->Preview.Expression)
15967             Вызывает OutToolTip.Insert(FString("DefaultValue = Custom expressions"), 0)
15970             Вызывает OutToolTip.Insert(FString(), 1)
15972           Иначе
15972             Если (InputExpression->InputType <= FunctionInput_Vector4)
15975               Вызывает OutToolTip.Insert(GetInputDefaultValueString((EFunctionInputType)InputExpression->InputType, InputExpression->PreviewValue), 0)
15978               Вызывает OutToolTip.Insert(FString(), 1)
15984   Иначе
15984     Если (OutputIndex != INDEX_NONE)
15986       Если (FunctionOutputs.IsValidIndex(OutputIndex))
15988         Объявляет — UMaterialExpressionFunctionOutput* OutputExpression = FunctionOutputs[OutputIndex].ExpressionOutput;
15989         Если (OutputExpression)
15991           Вызывает ConvertToMultilineToolTip(OutputExpression->Description, 40, OutToolTip)
```

<a id="sym-1335488"></a>

## UMaterialExpressionMaterialFunctionCall::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 15998 · function

```
void UMaterialExpressionMaterialFunctionCall::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 15998–16005

```
16000 Если (MaterialFunction)
16002   Объявляет — const FString& Description = MaterialFunction->GetDescription();
16003   Вызывает ConvertToMultilineToolTip(Description, 40, OutToolTip)
```

<a id="sym-1335489"></a>

## UMaterialExpressionMaterialFunctionCall::SetMaterialFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16007 · function

```
bool UMaterialExpressionMaterialFunctionCall::SetMaterialFunction(UMaterialFunctionInterface * NewMaterialFunction)
```

AST · строки 16007–16013

```
16010 Объявляет — UMaterialFunctionInterface* OldFunction = MaterialFunction;
16012 Возвращает SetMaterialFunctionEx(OldFunction, NewMaterialFunction)
```

<a id="sym-1335490"></a>

## UMaterialExpressionMaterialFunctionCall::SetMaterialFunctionEx

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16016 · function

```
bool UMaterialExpressionMaterialFunctionCall::SetMaterialFunctionEx(UMaterialFunctionInterface * OldFunctionResource,UMaterialFunctionInterface * NewFunctionResource)
```

AST · строки 16016–16100

```
16021 Объявляет — UMaterialFunctionInterface* ThisFunctionResource = Cast<UMaterialFunction>(GetOuter());
16023 Если (NewFunctionResource && ThisFunctionResource && NewFunctionResource->IsDependent(ThisFunctionResource))
16028   Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("MaterialExpressions", "Error_CircularFunctionDependency", "Can't use that material function as it would cause a circular dependency.") )
16029   Записывает в NewFunctionResource значение nullptr
16032 Записывает в MaterialFunction значение NewFunctionResource
16035 Объявляет — TArray<FFunctionExpressionInput> OriginalInputs = FunctionInputs;
16036 Объявляет — TArray<FFunctionExpressionOutput> OriginalOutputs = FunctionOutputs;
16038 Вызывает FunctionInputs.Empty()
16039 Вызывает FunctionOutputs.Empty()
16040 Вызывает Outputs.Empty()
16042 Если (NewFunctionResource)
16045   Вызывает NewFunctionResource->GetInputsAndOutputs(FunctionInputs, FunctionOutputs)
16047   Цикл — for (int32 InputIndex = 0; InputIndex < FunctionInputs.Num(); InputIndex++)
16049     Объявляет — FFunctionExpressionInput& CurrentInput = FunctionInputs[InputIndex];
16050     Вызывает check(CurrentInput.ExpressionInput)
16051     Объявляет — const FFunctionExpressionInput* OriginalInput = FindInputByName(CurrentInput.ExpressionInput->InputName, OriginalInputs);
16053     Если (OriginalInput)
16056       Записывает в CurrentInput.Input значение OriginalInput->Input
16060   Цикл — for (int32 OutputIndex = 0; OutputIndex < FunctionOutputs.Num(); OutputIndex++)
16062     Вызывает Outputs.Add(FunctionOutputs[OutputIndex].Output)
16067 Если (OldFunctionResource && OldFunctionResource != NewFunctionResource)
16069   Объявляет — TArray<FExpressionInput*> MaterialInputs;
16070   Если (Material)
16072     Вызывает MaterialInputs.Empty(MP_MAX)
16073     Цикл — for (int32 InputIndex = 0; InputIndex < MP_MAX; InputIndex++)
16075       Объявляет — auto Input = Material->GetExpressionInputForProperty((EMaterialProperty)InputIndex);
16077       Если (Input)
16079         Вызывает MaterialInputs.Add(Input)
16084     Вызывает FixupReferencingExpressions(FunctionOutputs, OriginalOutputs, Material->GetExpressions(), MaterialInputs, true)
16086   Иначе
16086     Если (Function)
16089       Вызывает FixupReferencingExpressions(FunctionOutputs, OriginalOutputs, Function->GetExpressions(), MaterialInputs, true)
16093 Если (GraphNode)
16096   Вызывает CastChecked<UMaterialGraphNode>(GraphNode)->RecreateAndLinkNode()
16099 Возвращает NewFunctionResource != nullptr
```

<a id="sym-1335491"></a>

## UMaterialExpressionMaterialFunctionCall::UpdateFromFunctionResource

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16102 · function

```
void UMaterialExpressionMaterialFunctionCall::UpdateFromFunctionResource(bool bRecreateAndLinkNode)
```

AST · строки 16102–16194

```
16104 Объявляет — TArray<FFunctionExpressionInput> OriginalInputs = MoveTemp(FunctionInputs);
16105 Объявляет — TArray<FFunctionExpressionOutput> OriginalOutputs = MoveTemp(FunctionOutputs);
16107 Вызывает FunctionInputs.Reserve(OriginalInputs.Num())
16108 Вызывает FunctionOutputs.Reserve(OriginalOutputs.Num())
16109 Вызывает Outputs.Reset()
16111 Если (MaterialFunction)
16114   Вызывает MaterialFunction->UpdateFromFunctionResource()
16117   Вызывает MaterialFunction->GetInputsAndOutputs(FunctionInputs, FunctionOutputs)
16119   Цикл — for (int32 InputIndex = 0; InputIndex < FunctionInputs.Num(); InputIndex++)
16121     Объявляет — FFunctionExpressionInput& CurrentInput = FunctionInputs[InputIndex];
16122     Вызывает check(CurrentInput.ExpressionInput)
16123     Объявляет — const FFunctionExpressionInput* OriginalInput = FindInputById(CurrentInput.ExpressionInputId, OriginalInputs);
16125     Если (OriginalInput)
16129       Объявляет — const FName TempInputName = CurrentInput.Input.InputName;
16130       Записывает в CurrentInput.Input значение OriginalInput->Input
16131       Записывает в CurrentInput.Input.InputName значение TempInputName
16135   Цикл — for (int32 OutputIndex = 0; OutputIndex < FunctionOutputs.Num(); OutputIndex++)
16137     Вызывает Outputs.Add(FunctionOutputs[OutputIndex].Output)
16140   Объявляет — TArray<FExpressionInput*> MaterialInputs;
16141   Если (Material)
16143     Вызывает MaterialInputs.Empty(MP_MAX)
16144     Цикл — for (int32 InputIndex = 0; InputIndex < MP_MAX; InputIndex++)
16146       Объявляет — auto Input = Material->GetExpressionInputForProperty((EMaterialProperty)InputIndex);
16148       Если (Input)
16150         Вызывает MaterialInputs.Add(Input)
16155     Вызывает FixupReferencingExpressions(FunctionOutputs, OriginalOutputs, Material->GetExpressions(), MaterialInputs, false)
16157   Иначе
16157     Если (Function)
16160       Вызывает FixupReferencingExpressions(FunctionOutputs, OriginalOutputs, Function->GetExpressions(), MaterialInputs, false)
16164 Если (GraphNode && bRecreateAndLinkNode)
16167   Объявляет — bool bUpdatedFromFunction = false;
16168   Если (OriginalInputs.Num() != FunctionInputs.Num() || OriginalOutputs.Num() != FunctionOutputs.Num() || OriginalOutputs.Num() != Outputs.Num())
16172     Записывает в bUpdatedFromFunction значение true
16174   Цикл — for (int32 Index = 0; Index < OriginalInputs.Num() && !bUpdatedFromFunction; ++Index)
16176     Если (OriginalInputs[Index].ExpressionInput != FunctionInputs[Index].ExpressionInput)
16178       Записывает в bUpdatedFromFunction значение true
16181   Цикл — for (int32 Index = 0; Index < OriginalOutputs.Num() && !bUpdatedFromFunction; ++Index)
16183     Если (OriginalOutputs[Index].ExpressionOutput != FunctionOutputs[Index].ExpressionOutput)
16185       Записывает в bUpdatedFromFunction значение true
16188   Если (bUpdatedFromFunction)
16191     Вызывает CastChecked<UMaterialGraphNode>(GraphNode)->RecreateAndLinkNode()
```

<a id="sym-1335492"></a>

## FixupReferencingInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16197 · function

```
void FixupReferencingInput(FExpressionInput * CurrentInput,const TArray<FFunctionExpressionOutput> & NewOutputs,const TArray<FFunctionExpressionOutput> & OriginalOutputs,UMaterialExpressionMaterialFunctionCall * FunctionExpression,bool bMatchByName)
```

AST · строки 16197–16234

```
16204 Если (CurrentInput->Expression == FunctionExpression)
16206   Если (OriginalOutputs.IsValidIndex(CurrentInput->OutputIndex))
16208     Если (bMatchByName)
16210       Если (OriginalOutputs[CurrentInput->OutputIndex].ExpressionOutput)
16212         Записывает в CurrentInput->OutputIndex значение FindOutputIndexByName(OriginalOutputs[CurrentInput->OutputIndex].ExpressionOutput->OutputName, NewOutputs)
16215     Иначе
16217       Объявляет — const FGuid OutputId = OriginalOutputs[CurrentInput->OutputIndex].ExpressionOutputId;
16218       Записывает в CurrentInput->OutputIndex значение FindOutputIndexById(OutputId, NewOutputs)
16221     Если (CurrentInput->OutputIndex == INDEX_NONE)
16224       Записывает в CurrentInput->Expression значение nullptr
16227   Иначе
16230     Записывает в CurrentInput->OutputIndex значение INDEX_NONE
16231     Записывает в CurrentInput->Expression значение nullptr
```

<a id="sym-1335493"></a>

## UMaterialExpressionMaterialFunctionCall::FixupReferencingExpressions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16236 · function

```
void UMaterialExpressionMaterialFunctionCall::FixupReferencingExpressions(const TArray<FFunctionExpressionOutput> & NewOutputs,const TArray<FFunctionExpressionOutput> & OriginalOutputs,TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,TArray<FExpressionInput * > & MaterialInputs,bool bMatchByName)
```

AST · строки 16236–16259

```
16243 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < Expressions.Num(); ExpressionIndex++)
16245   Объявляет — UMaterialExpression* CurrentExpression = Expressions[ExpressionIndex];
16246   Если (CurrentExpression)
16248     Цикл — for (FExpressionInputIterator It{ CurrentExpression}; It; ++It)
16250       Вызывает FixupReferencingInput(It.Input, NewOutputs, OriginalOutputs, this, bMatchByName)
16255 Перебор — for (FExpressionInput* CurrentInput : MaterialInputs)
16257   Вызывает FixupReferencingInput(CurrentInput, NewOutputs, OriginalOutputs, this, bMatchByName)
```

<a id="sym-1335494"></a>

## UMaterialExpressionMaterialFunctionCall::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16261 · function

```
bool UMaterialExpressionMaterialFunctionCall::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 16261–16269

```
16263 Если (MaterialFunction && MaterialFunction->GetName().Contains(SearchQuery) )
16265   Возвращает true
16268 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335495"></a>

## UMaterialExpressionMaterialFunctionCall::DeepSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16271 · function

```
bool UMaterialExpressionMaterialFunctionCall::DeepSearchQuery(const TCHAR * SearchQuery,TSharedPtr<FFindInMaterialResult> SearchResult)
```

AST · строки 16271–16290

```
16274 Если (Super::DeepSearchQuery(SearchQuery, SearchResult))
16276   Возвращает true
16278 Иначе
16278   Если (SearchResult.IsValid() && MaterialFunction)
16280     Перебор — for (UMaterialExpression* Expression : MaterialFunction->GetExpressions())
16282       Записывает в SearchResult->bEmbeddedViaNode значение Expression->DeepSearchQuery(SearchQuery, SearchResult)
16283       Если (SearchResult->bEmbeddedViaNode)
16285         Возвращает true
16289 Возвращает false
```

<a id="sym-1335496"></a>

## UMaterialExpressionMaterialFunctionCall::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16293 · function

```
bool UMaterialExpressionMaterialFunctionCall::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 16293–16303

```
16295 Если ( OutputIndex >= 0 && OutputIndex < FunctionOutputs.Num() && FunctionOutputs[OutputIndex].ExpressionOutput)
16297   Возвращает FunctionOutputs[OutputIndex].ExpressionOutput->IsResultMaterialAttributes(0)
16299 Иначе
16301   Возвращает false
```

<a id="sym-1335497"></a>

## UMaterialExpressionMaterialFunctionCall::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16305 · function

```
bool UMaterialExpressionMaterialFunctionCall::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 16305–16315

```
16307 Если ( OutputIndex >= 0 && OutputIndex < FunctionOutputs.Num() && FunctionOutputs[OutputIndex].ExpressionOutput)
16309   Возвращает FunctionOutputs[OutputIndex].ExpressionOutput->IsResultSubstrateMaterial(0)
16311 Иначе
16313   Возвращает false
```

<a id="sym-1335498"></a>

## UMaterialExpressionMaterialFunctionCall::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16317 · function

```
void UMaterialExpressionMaterialFunctionCall::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 16317–16326

```
16319 Если (OutputIndex >= 0 && OutputIndex < FunctionOutputs.Num() && FunctionOutputs[OutputIndex].ExpressionOutput)
16321   Вызывает this->LinkFunctionIntoCaller(nullptr)
16322   Вызывает FunctionOutputs[OutputIndex].ExpressionOutput->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, 0)
16323   Вызывает this->UnlinkFunctionFromCaller(nullptr)
16324   Завершает вызов без значения
```

<a id="sym-1335499"></a>

## UMaterialExpressionMaterialFunctionCall::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16328 · function

```
FSubstrateOperator * UMaterialExpressionMaterialFunctionCall::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 16328–16343

```
16330 Если (OutputIndex >= 0 && OutputIndex < FunctionOutputs.Num() && FunctionOutputs[OutputIndex].ExpressionOutput)
16332   Вызывает this->LinkFunctionIntoCaller(nullptr)
16333   Объявляет — FMaterialFunctionCompileState LocalState(this);
16334   Вызывает SubstrateTranslatorData.PushFunction(SharedCompileState ? SharedCompileState : &LocalState)
16336   Объявляет — FSubstrateOperator* ResultingOperator = FunctionOutputs[OutputIndex].ExpressionOutput->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, 0);
16338   Вызывает SubstrateTranslatorData.PopFunction()
16339   Вызывает this->UnlinkFunctionFromCaller(nullptr)
16340   Возвращает ResultingOperator
16342 Возвращает nullptr
```

<a id="sym-1335500"></a>

## UMaterialExpressionMaterialFunctionCall::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16345 · function

```
EMaterialValueType UMaterialExpressionMaterialFunctionCall::GetInputValueType(int32 InputIndex)
```

AST · строки 16345–16355

```
16347 Если (InputIndex < FunctionInputs.Num())
16349   Если (FunctionInputs[InputIndex].ExpressionInput)
16351     Возвращает FunctionInputs[InputIndex].ExpressionInput->GetInputValueType(0)
16354 Возвращает MCT_Unknown
```

<a id="sym-1335501"></a>

## UMaterialExpressionMaterialFunctionCall::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16357 · function

```
EMaterialValueType UMaterialExpressionMaterialFunctionCall::GetOutputValueType(int32 OutputIndex)
```

AST · строки 16357–16364

```
16359 Если (OutputIndex >= 0 && OutputIndex < FunctionOutputs.Num() && FunctionOutputs[OutputIndex].ExpressionOutput)
16361   Возвращает FunctionOutputs[OutputIndex].ExpressionOutput->GetOutputValueType(0)
16363 Возвращает Super::GetOutputValueType(OutputIndex)
```

<a id="sym-1335502"></a>

## UMaterialExpressionFunctionInput::UMaterialExpressionFunctionInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16371 · function

```
UMaterialExpressionFunctionInput::UMaterialExpressionFunctionInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16371–16380

```
16372 Инициализирует — : Super(ObjectInitializer)
16374 Записывает в InputType значение FunctionInput_Vector3
16375 Записывает в InputName значение TEXT("In")
16377 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16378   Записывает в bCollapsed значение false
```

<a id="sym-1335503"></a>

## UMaterialExpressionFunctionInput::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16382 · function

```
void UMaterialExpressionFunctionInput::PostLoad()
```

AST · строки 16382–16386

```
16384 Вызывает Super::PostLoad()
16385 Вызывает ConditionallyGenerateId(false)
```

<a id="sym-1335504"></a>

## UMaterialExpressionFunctionInput::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16388 · function

```
void UMaterialExpressionFunctionInput::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 16388–16392

```
16390 Вызывает Super::PostDuplicate(bDuplicateForPIE)
16391 Вызывает ConditionallyGenerateId(false)
```

<a id="sym-1335505"></a>

## UMaterialExpressionFunctionInput::AddNewEffectivePreviewDuringCompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16395 · function

```
FExpressionInput * UMaterialExpressionFunctionInput::AddNewEffectivePreviewDuringCompile(FExpressionInput & InEffectivePreview)
```

AST · строки 16395–16399

```
16397 Вызывает PushEffectivePreviewDuringCompile(new FExpressionInput(InEffectivePreview))
16398 Возвращает EffectivePreviewDuringCompile.Last()
```

<a id="sym-1335506"></a>

## UMaterialExpressionFunctionInput::PushEffectivePreviewDuringCompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16401 · function

```
void UMaterialExpressionFunctionInput::PushEffectivePreviewDuringCompile(FExpressionInput * InEffectivePreview)
```

Передаёт управление EffectivePreviewDuringCompile.Push с аргументами InEffectivePreview. Сам вызов записан как отдельная инструкция.

AST · строки 16401–16404

```
16403 Вызывает EffectivePreviewDuringCompile.Push(InEffectivePreview)
```

<a id="sym-1335507"></a>

## UMaterialExpressionFunctionInput::PopEffectivePreviewDuringCompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16406 · function

```
FExpressionInput * UMaterialExpressionFunctionInput::PopEffectivePreviewDuringCompile()
```

AST · строки 16406–16409

```
16408 Возвращает EffectivePreviewDuringCompile.IsEmpty() ? nullptr : EffectivePreviewDuringCompile.Pop()
```

<a id="sym-1335508"></a>

## UMaterialExpressionFunctionInput::RemoveLastEffectivePreviewDuringCompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16411 · function

```
void UMaterialExpressionFunctionInput::RemoveLastEffectivePreviewDuringCompile()
```

AST · строки 16411–16418

```
16413 Объявляет — FExpressionInput* PoppedInput = PopEffectivePreviewDuringCompile();
16414 Если (PoppedInput)
16416   Операция — delete PoppedInput
```

<a id="sym-1335509"></a>

## UMaterialExpressionFunctionInput::PostEditImport

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16420 · function

```
void UMaterialExpressionFunctionInput::PostEditImport()
```

AST · строки 16420–16424

```
16422 Вызывает Super::PostEditImport()
16423 Вызывает ConditionallyGenerateId(true)
```

<a id="sym-1335510"></a>

## UMaterialExpressionFunctionInput::PreEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16426 · function

```
void UMaterialExpressionFunctionInput::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 16426–16433

```
16428 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialExpressionFunctionInput, InputName))
16430   Записывает в InputNameBackup значение InputName
16432 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1335511"></a>

## UMaterialExpressionFunctionInput::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16435 · function

```
void UMaterialExpressionFunctionInput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16435–16455

```
16437 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, InputName))
16439   Если (Material)
16441     Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
16443       Объявляет — UMaterialExpressionFunctionInput* OtherFunctionInput = Cast<UMaterialExpressionFunctionInput>(Expression);
16444       Если (OtherFunctionInput && OtherFunctionInput != this && OtherFunctionInput->InputName == InputName)
16446         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_InputNamesMustBeUnique", "Function input names must be unique"))
16447         Записывает в InputName значение InputNameBackup
16448         Выходит из ближайшего цикла или switch — break;
16453 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
16454 Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
```

<a id="sym-1335512"></a>

## UMaterialExpressionFunctionInput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16457 · function

```
void UMaterialExpressionFunctionInput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 16457–16477

```
16459 Объявляет — const static TCHAR* TypeNames[FunctionInput_MAX] = { TEXT("Scalar"), TEXT("Vector2"), TEXT("Vector3"), TEXT("Vector4"), TEXT("Texture2D"), TEXT("TextureCube"), TEXT("Texture2DArray"), TEXT("VolumeTexture"), TEXT("StaticBool"), TEXT("MaterialAttributes"), TEXT("External"), TEXT("Bool"), TEXT("Substrate") };
16475 Вызывает check(InputType < FunctionInput_MAX)
16476 Вызывает OutCaptions.Add(FString("Input ") + InputName.ToString() + TEXT(" (") + TypeNames[InputType] + TEXT(")"))
```

<a id="sym-1335513"></a>

## UMaterialExpressionFunctionInput::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16479 · function

```
void UMaterialExpressionFunctionInput::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

Передаёт управление ConvertToMultilineToolTip с аргументами Description, 40, OutToolTip. Сам вызов записан как отдельная инструкция.

AST · строки 16479–16482

```
16481 Вызывает ConvertToMultilineToolTip(Description, 40, OutToolTip)
```

<a id="sym-1335514"></a>

## UMaterialExpressionFunctionInput::CompilePreviewValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16484 · function

```
int32 UMaterialExpressionFunctionInput::CompilePreviewValue(FMaterialCompiler * Compiler)
```

AST · строки 16484–16543

```
16486 Если (Preview.GetTracedInput().Expression)
16488   Объявляет — int32 ExpressionResult;
16489   Если (Preview.Expression->GetOuter() == GetOuter())
16491     Записывает в ExpressionResult значение Preview.Compile(Compiler)
16493   Иначе
16495     Объявляет — FMaterialFunctionCompileState* FunctionState = Compiler->PopFunction();
16496     Записывает в ExpressionResult значение Preview.Compile(Compiler)
16497     Вызывает Compiler->PushFunction(FunctionState)
16499   Возвращает ExpressionResult
16501 Иначе
16503   Объявляет — const FGuid AttributeID = Compiler->GetMaterialAttribute();
16506   Выбор ветви — switch (InputType)
16508     Ветка FunctionInput_Scalar
16509       Возвращает Compiler->Constant(PreviewValue.X)
16510     Ветка FunctionInput_Vector2
16511       Возвращает Compiler->Constant2(PreviewValue.X, PreviewValue.Y)
16512     Ветка FunctionInput_Vector3
16513       Возвращает Compiler->Constant3(PreviewValue.X, PreviewValue.Y, PreviewValue.Z)
16514     Ветка FunctionInput_Vector4
16515       Возвращает Compiler->Constant4(PreviewValue.X, PreviewValue.Y, PreviewValue.Z, PreviewValue.W)
16516     Ветка FunctionInput_MaterialAttributes
16518       Если (AttributeID == FMaterialAttributeDefinitionMap::GetID(MP_EmissiveColor))
16520         Возвращает Compiler->Constant3(PreviewValue.X, PreviewValue.Y, PreviewValue.Z)
16523       Если (!Substrate::IsSubstrateEnabled() || AttributeID != FMaterialAttributeDefinitionMap::GetID(MP_FrontMaterial))
16525         Возвращает FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, AttributeID)
16528     Ветка FunctionInput_Substrate
16530       Возвращает UMaterialExpressionSubstrateConvertMaterialAttributes::CompileDefaultSlab(Compiler, FVector3f(PreviewValue.X, PreviewValue.Y, PreviewValue.Z))
16532     Ветка FunctionInput_Texture2D
16533     Ветка FunctionInput_TextureCube
16534     Ветка FunctionInput_Texture2DArray
16535     Ветка FunctionInput_TextureExternal
16536     Ветка FunctionInput_StaticBool
16537     Ветка FunctionInput_Bool
16538       Возвращает Compiler->Errorf(TEXT("Missing Preview connection for function input '%s'"), *InputName.ToString())
16539     Ветка default
16540       Возвращает Compiler->Errorf(TEXT("Unknown input type"))
```

<a id="sym-1335515"></a>

## UMaterialExpressionFunctionInput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16545 · function

```
int32 UMaterialExpressionFunctionInput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 16545–16629

```
16547 Объявляет — const static EMaterialValueType FunctionTypeMapping[FunctionInput_MAX] = { MCT_Float1, MCT_Float2, MCT_Float3, MCT_Float4, MCT_Texture2D, MCT_TextureCube, MCT_Texture2DArray, MCT_VolumeTexture, MCT_StaticBool, MCT_MaterialAttributes, MCT_TextureExternal, MCT_Bool, MCT_Substrate };
16563 Вызывает check(InputType < FunctionInput_MAX)
16566 Объявляет — FExpressionInput* LocalPreviewDuringCompile = PopEffectivePreviewDuringCompile();
16567 Объявляет — int32 ExpressionResult = INDEX_NONE;
16568 Если (LocalPreviewDuringCompile && LocalPreviewDuringCompile->GetTracedInput().Expression)
16570   Объявляет — FExpressionInput EffectivePreviewDuringCompileTracedInput = LocalPreviewDuringCompile->GetTracedInput();
16573   Если (bUsePreviewValueAsDefault && EffectivePreviewDuringCompileTracedInput.Expression->GetOuter() == GetOuter())
16576     Записывает в ExpressionResult значение EffectivePreviewDuringCompileTracedInput.Compile(Compiler)
16578   Иначе
16581     Объявляет — FMaterialFunctionCompileState* FunctionState = Compiler->PopFunction();
16584     Вызывает FunctionState->FunctionCall->PopParameterOwner(Compiler)
16587     Записывает в ExpressionResult значение EffectivePreviewDuringCompileTracedInput.Compile(Compiler)
16590     Вызывает FunctionState->FunctionCall->PushParameterOwner(Compiler)
16593     Вызывает Compiler->PushFunction(FunctionState)
16596 Иначе
16598   Если (!LocalPreviewDuringCompile || bUsePreviewValueAsDefault)
16602     Записывает в ExpressionResult значение CompilePreviewValue(Compiler)
16604   Иначе
16606     Записывает в ExpressionResult значение Compiler->Errorf(TEXT("Missing function input '%s'"), *InputName.ToString())
16610 Если (LocalPreviewDuringCompile)
16612   Вызывает PushEffectivePreviewDuringCompile(LocalPreviewDuringCompile)
16615 Если (ExpressionResult != INDEX_NONE)
16620   Объявляет — EMaterialValueType ResultType = FunctionTypeMapping[InputType];
16621   Если (IsLWCType(Compiler->GetParameterType(ExpressionResult)))
16623     Записывает в ResultType значение MakeLWCType(ResultType)
16626   Записывает в ExpressionResult значение Compiler->ValidCast(ExpressionResult, ResultType)
16628 Возвращает ExpressionResult
```

<a id="sym-1335516"></a>

## UMaterialExpressionFunctionInput::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16631 · function

```
int32 UMaterialExpressionFunctionInput::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 16631–16644

```
16633 Если (InputType == FunctionInput_Substrate)
16636   Объявляет — int32 SubstrateDataCodeChunk = Compile(Compiler, OutputIndex);
16638   Объявляет — int32 PreviewCodeChunk = Compiler->SubstrateCompilePreview(SubstrateDataCodeChunk);
16639   Возвращает PreviewCodeChunk
16643 Возвращает Compiler->ValidCast(CompilePreviewValue(Compiler), MCT_Float3)
```

<a id="sym-1335517"></a>

## UMaterialExpressionFunctionInput::ConditionallyGenerateId

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16647 · function

```
void UMaterialExpressionFunctionInput::ConditionallyGenerateId(bool bForce)
```

AST · строки 16647–16653

```
16649 Если (bForce || !Id.IsValid())
16651   Записывает в Id значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::FunctionInput)
```

<a id="sym-1335518"></a>

## UMaterialExpressionFunctionInput::GetInputTypeDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16655 · function

```
FString UMaterialExpressionFunctionInput::GetInputTypeDisplayName(EFunctionInputType InputType)
```

AST · строки 16655–16659

```
16657 Объявляет — static const UEnum* FunctionInputEnum = StaticEnum<EFunctionInputType>();
16658 Возвращает FunctionInputEnum->GetDisplayNameTextByValue((int64)InputType).ToString()
```

<a id="sym-1335519"></a>

## UMaterialExpressionFunctionInput::GetMaterialTypeFromInputType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16661 · function

```
EMaterialValueType UMaterialExpressionFunctionInput::GetMaterialTypeFromInputType(EFunctionInputType InputType)
```

AST · строки 16661–16695

```
16663 Операция — static_assert(FunctionInput_MAX == EXPECTED_NUM_INPUT_TYPES, "Number of expected Function Input types is incorrect. Need to update");
16664 Выбор ветви — switch (InputType)
16666   Ветка FunctionInput_Scalar
16667     Возвращает MCT_Float
16668   Ветка FunctionInput_Vector2
16669     Возвращает MCT_Float2
16670   Ветка FunctionInput_Vector3
16671     Возвращает MCT_Float3
16672   Ветка FunctionInput_Vector4
16673     Возвращает MCT_Float4
16674   Ветка FunctionInput_Texture2D
16675     Возвращает MCT_Texture2D
16676   Ветка FunctionInput_TextureCube
16677     Возвращает MCT_TextureCube
16678   Ветка FunctionInput_Texture2DArray
16679     Возвращает MCT_Texture2DArray
16680   Ветка FunctionInput_TextureExternal
16681     Возвращает MCT_TextureExternal
16682   Ветка FunctionInput_VolumeTexture
16683     Возвращает MCT_VolumeTexture
16684   Ветка FunctionInput_StaticBool
16685     Возвращает MCT_StaticBool
16686   Ветка FunctionInput_Bool
16687     Возвращает MCT_Bool
16688   Ветка FunctionInput_MaterialAttributes
16689     Возвращает MCT_MaterialAttributes
16690   Ветка FunctionInput_Substrate
16691     Возвращает MCT_Substrate
16692   Ветка default
16693     Возвращает MCT_Unknown
```

<a id="sym-1335520"></a>

## UMaterialExpressionFunctionInput::GetInputTypeFromMaterialType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16697 · function

```
EFunctionInputType UMaterialExpressionFunctionInput::GetInputTypeFromMaterialType(EMaterialValueType MaterialType)
```

AST · строки 16697–16733

```
16699 Операция — static_assert(FunctionInput_MAX == EXPECTED_NUM_INPUT_TYPES, "Number of expected Function Input types is incorrect. Need to update");
16700 Выбор ветви — switch (MaterialType)
16702   Ветка MCT_Float
16703   Ветка MCT_Float1
16704     Возвращает FunctionInput_Scalar
16705   Ветка MCT_Float2
16706     Возвращает FunctionInput_Vector2
16707   Ветка MCT_Float3
16708     Возвращает FunctionInput_Vector3
16709   Ветка MCT_Float4
16710     Возвращает FunctionInput_Vector4
16711   Ветка MCT_Texture
16712   Ветка MCT_Texture2D
16713     Возвращает FunctionInput_Texture2D
16714   Ветка MCT_TextureCube
16715     Возвращает FunctionInput_TextureCube
16716   Ветка MCT_Texture2DArray
16717     Возвращает FunctionInput_Texture2DArray
16718   Ветка MCT_TextureExternal
16719     Возвращает FunctionInput_TextureExternal
16720   Ветка MCT_VolumeTexture
16721     Возвращает FunctionInput_VolumeTexture
16722   Ветка MCT_StaticBool
16723     Возвращает FunctionInput_StaticBool
16724   Ветка MCT_Bool
16725     Возвращает FunctionInput_Bool
16726   Ветка MCT_MaterialAttributes
16727     Возвращает FunctionInput_MaterialAttributes
16728   Ветка MCT_Substrate
16729     Возвращает FunctionInput_Substrate
16730   Ветка default
16731     Возвращает FunctionInput_MAX
```

<a id="sym-1335521"></a>

## UMaterialExpressionFunctionInput::ValidateName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16736 · function

```
void UMaterialExpressionFunctionInput::ValidateName()
```

AST · строки 16736–16770

```
16738 Если (Material)
16740   Объявляет — int32 InputNameIndex = 1;
16741   Объявляет — bool bResultNameIndexValid = true;
16742   Объявляет — FName PotentialInputName;
16745   Тело цикла — do
16747     Записывает в PotentialInputName значение InputName
16748     Если (InputNameIndex != 1)
16750       Вызывает PotentialInputName.SetNumber(InputNameIndex)
16753     Записывает в bResultNameIndexValid значение true
16754     Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
16756       Объявляет — UMaterialExpressionFunctionInput* OtherFunctionInput = Cast<UMaterialExpressionFunctionInput>(Expression);
16757       Если (OtherFunctionInput && OtherFunctionInput != this && OtherFunctionInput->InputName == PotentialInputName)
16759         Записывает в bResultNameIndexValid значение false
16760         Выходит из ближайшего цикла или switch — break;
16764     Операция — InputNameIndex++
16745   Условие продолжения — (!bResultNameIndexValid)
16768   Записывает в InputName значение PotentialInputName
```

<a id="sym-1335522"></a>

## UMaterialExpressionFunctionInput::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16772 · function

```
bool UMaterialExpressionFunctionInput::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 16772–16782

```
16774 Если ( FunctionInput_MaterialAttributes == InputType )
16776   Возвращает true
16778 Иначе
16780   Возвращает false
```

<a id="sym-1335523"></a>

## UMaterialExpressionFunctionInput::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16784 · function

```
bool UMaterialExpressionFunctionInput::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 16784–16817

```
16786 Объявляет — bool bResult = false;
16787 Если (FunctionInput_Substrate == InputType)
16789   Записывает в bResult значение true
16791 Иначе
16791   Если (IsResultMaterialAttributes(OutputIndex))
16793     Объявляет — FExpressionInput* LocalPreviewDuringCompile = PopEffectivePreviewDuringCompile();
16794     Если (LocalPreviewDuringCompile && LocalPreviewDuringCompile->GetTracedInput().Expression)
16796       Записывает в bResult значение LocalPreviewDuringCompile->GetTracedInput().Expression->IsResultSubstrateMaterial(LocalPreviewDuringCompile->OutputIndex)
16798     Иначе
16798       Если (bUsePreviewValueAsDefault)
16800         Если (Preview.Expression)
16802           Записывает в bResult значение Preview.Expression->IsResultSubstrateMaterial(Preview.OutputIndex)
16804         Иначе
16807           Записывает в bResult значение true
16811     Если (LocalPreviewDuringCompile)
16813       Вызывает PushEffectivePreviewDuringCompile(LocalPreviewDuringCompile)
16816 Возвращает bResult
```

<a id="sym-1335524"></a>

## UMaterialExpressionFunctionInput::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16819 · function

```
void UMaterialExpressionFunctionInput::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 16819–16845

```
16821 Если (IsResultSubstrateMaterial(OutputIndex))
16823   Объявляет — FExpressionInput* LocalPreviewDuringCompile = PopEffectivePreviewDuringCompile();
16824   Если (LocalPreviewDuringCompile && LocalPreviewDuringCompile->GetTracedInput().Expression)
16826     Вызывает LocalPreviewDuringCompile->GetTracedInput().Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, LocalPreviewDuringCompile->OutputIndex)
16828   Иначе
16828     Если (Preview.Expression && bUsePreviewValueAsDefault)
16830       Вызывает Preview.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, Preview.OutputIndex)
16833   Если (LocalPreviewDuringCompile)
16835     Вызывает PushEffectivePreviewDuringCompile(LocalPreviewDuringCompile)
16838   Если (SubstrateMaterialInfo.IsValid())
16840     Завершает вызов без значения
16843 Вызывает SubstrateMaterialInfo.AddShadingModel(SSM_DefaultLit)
16844 Вызывает SubstrateMaterialInfo.AddGuid(MaterialExpressionGuid)
```

<a id="sym-1335525"></a>

## UMaterialExpressionFunctionInput::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16847 · function

```
FSubstrateOperator * UMaterialExpressionFunctionInput::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 16847–16878

```
16849 Объявляет — FSubstrateOperator* SlabOperator = nullptr;
16850 Если (IsResultSubstrateMaterial(OutputIndex))
16852   Объявляет — FExpressionInput* LocalPreviewDuringCompile = PopEffectivePreviewDuringCompile();
16853   Если (LocalPreviewDuringCompile && LocalPreviewDuringCompile->GetTracedInput().Expression)
16856     Объявляет — FExpressionInput LocalPreviewTracedInput = LocalPreviewDuringCompile->GetTracedInput();
16857     Записывает в SlabOperator значение LocalPreviewTracedInput.Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, LocalPreviewTracedInput.OutputIndex)
16859   Иначе
16859     Если (Preview.Expression && bUsePreviewValueAsDefault)
16861       Записывает в SlabOperator значение Preview.Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, Preview.OutputIndex)
16864   Если (LocalPreviewDuringCompile)
16866     Вызывает PushEffectivePreviewDuringCompile(LocalPreviewDuringCompile)
16873 Если (!SlabOperator)
16875   Записывает в SlabOperator значение &SubstrateTranslatorData.SubstrateGetDefaultBSDFOperator(this->MaterialExpressionGuid, Parent)
16877 Возвращает SlabOperator
```

<a id="sym-1335526"></a>

## UMaterialExpressionFunctionInput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16880 · function

```
EMaterialValueType UMaterialExpressionFunctionInput::GetInputValueType(int32 InputIndex)
```

Возвращает результат GetMaterialTypeFromInputType с аргументами InputType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16880–16883

```
16882 Возвращает GetMaterialTypeFromInputType(InputType)
```

<a id="sym-1335527"></a>

## UMaterialExpressionFunctionInput::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16885 · function

```
EMaterialValueType UMaterialExpressionFunctionInput::GetOutputValueType(int32 OutputIndex)
```

Возвращает результат GetInputValueType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16885–16888

```
16887 Возвращает GetInputValueType(0)
```

<a id="sym-1335528"></a>

## UMaterialExpressionFunctionInput::IsAllowedIn

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16891 · function

```
bool UMaterialExpressionFunctionInput::IsAllowedIn(const UObject * MaterialOrFunction) const
```

AST · строки 16891–16894

```
16893 Возвращает MaterialOrFunction && MaterialOrFunction->IsA<UMaterialFunction>() && Super::IsAllowedIn(MaterialOrFunction)
```

<a id="sym-1335529"></a>

## UMaterialExpressionFunctionOutput::UMaterialExpressionFunctionOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16899 · function

```
UMaterialExpressionFunctionOutput::UMaterialExpressionFunctionOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16899–16911

```
16900 Инициализирует — : Super(ObjectInitializer)
16902 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16903   Записывает в bShowOutputs значение false
16906 Записывает в OutputName значение TEXT("Result")
16908 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16909   Записывает в bCollapsed значение false
```

<a id="sym-1335530"></a>

## UMaterialExpressionFunctionOutput::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16913 · function

```
void UMaterialExpressionFunctionOutput::PostLoad()
```

AST · строки 16913–16917

```
16915 Вызывает Super::PostLoad()
16916 Вызывает ConditionallyGenerateId(false)
```

<a id="sym-1335531"></a>

## UMaterialExpressionFunctionOutput::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16919 · function

```
void UMaterialExpressionFunctionOutput::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 16919–16926

```
16921 Вызывает Super::PostDuplicate(bDuplicateForPIE)
16925 Вызывает ConditionallyGenerateId(false)
```

<a id="sym-1335532"></a>

## UMaterialExpressionFunctionOutput::PostEditImport

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16929 · function

```
void UMaterialExpressionFunctionOutput::PostEditImport()
```

AST · строки 16929–16933

```
16931 Вызывает Super::PostEditImport()
16932 Вызывает ConditionallyGenerateId(true)
```

<a id="sym-1335533"></a>

## UMaterialExpressionFunctionOutput::PreEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16937 · function

```
void UMaterialExpressionFunctionOutput::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 16937–16944

```
16939 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialExpressionFunctionOutput, OutputName))
16941   Записывает в OutputNameBackup значение OutputName
16943 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1335534"></a>

## UMaterialExpressionFunctionOutput::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16946 · function

```
void UMaterialExpressionFunctionOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16946–16965

```
16948 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMaterialExpressionFunctionOutput, OutputName))
16950   Если (Material)
16952     Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
16954       Объявляет — UMaterialExpressionFunctionOutput* OtherFunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
16955       Если (OtherFunctionOutput && OtherFunctionOutput != this && OtherFunctionOutput->OutputName == OutputName)
16957         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_OutputNamesMustBeUnique", "Function output names must be unique"))
16958         Записывает в OutputName значение OutputNameBackup
16959         Выходит из ближайшего цикла или switch — break;
16964 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335535"></a>

## UMaterialExpressionFunctionOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16967 · function

```
void UMaterialExpressionFunctionOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 16967–16970

```
16969 Вызывает OutCaptions.Add(FString("Output ") + OutputName.ToString())
```

<a id="sym-1335536"></a>

## UMaterialExpressionFunctionOutput::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16972 · function

```
void UMaterialExpressionFunctionOutput::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

Передаёт управление ConvertToMultilineToolTip с аргументами Description, 40, OutToolTip. Сам вызов записан как отдельная инструкция.

AST · строки 16972–16975

```
16974 Вызывает ConvertToMultilineToolTip(Description, 40, OutToolTip)
```

<a id="sym-1335537"></a>

## UMaterialExpressionFunctionOutput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16977 · function

```
EMaterialValueType UMaterialExpressionFunctionOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 16977–16981

```
16980 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_MaterialAttributes | MCT_Substrate)
```

<a id="sym-1335538"></a>

## UMaterialExpressionFunctionOutput::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16983 · function

```
EMaterialValueType UMaterialExpressionFunctionOutput::GetOutputValueType(int32 OutputIndex)
```

AST · строки 16983–16993

```
16985 Объявляет — const EMaterialValueType RealInputValueType = GetRealInputValueType(A);
16987 Если (RealInputValueType != MCT_Unknown)
16989   Возвращает RealInputValueType
16992 Возвращает Super::GetOutputValueType(OutputIndex)
```

<a id="sym-1335539"></a>

## UMaterialExpressionFunctionOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 16995 · function

```
int32 UMaterialExpressionFunctionOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 16995–17002

```
16997 Если (!A.GetTracedInput().Expression)
16999   Возвращает Compiler->Errorf(TEXT("Missing function output '%s'"), *OutputName.ToString())
17001 Возвращает A.Compile(Compiler)
```

<a id="sym-1335540"></a>

## UMaterialExpressionFunctionOutput::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17004 · function

```
int32 UMaterialExpressionFunctionOutput::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17004–17031

```
17006 Объявляет — FExpressionInput ATraced = A.GetTracedInput();
17007 Объявляет — UMaterialExpression* AExpression = ATraced.Expression;
17014 Если (Substrate::IsSubstrateEnabled() && AExpression && AExpression->IsResultSubstrateMaterial(ATraced.OutputIndex))
17017   Объявляет — int32 SubstrateDataCodeChunk = Compile(Compiler, ATraced.OutputIndex);
17019   Возвращает Compiler->SubstrateCompilePreview(SubstrateDataCodeChunk)
17024 Если (AExpression && AExpression->IsResultMaterialAttributes(ATraced.OutputIndex))
17026   Возвращает AExpression->CompilePreview(Compiler, ATraced.OutputIndex)
17030 Возвращает Compile(Compiler, OutputIndex)
```

<a id="sym-1335541"></a>

## UMaterialExpressionFunctionOutput::ConditionallyGenerateId

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17034 · function

```
void UMaterialExpressionFunctionOutput::ConditionallyGenerateId(bool bForce)
```

AST · строки 17034–17040

```
17036 Если (bForce || !Id.IsValid())
17038   Записывает в Id значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::FunctionOutput)
```

<a id="sym-1335542"></a>

## UMaterialExpressionFunctionOutput::ValidateName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17043 · function

```
void UMaterialExpressionFunctionOutput::ValidateName()
```

AST · строки 17043–17077

```
17045 Если (Material)
17047   Объявляет — int32 OutputNameIndex = 1;
17048   Объявляет — bool bResultNameIndexValid = true;
17049   Объявляет — FName PotentialOutputName;
17052   Тело цикла — do
17054     Записывает в PotentialOutputName значение OutputName
17055     Если (OutputNameIndex != 1)
17057       Вызывает PotentialOutputName.SetNumber(OutputNameIndex)
17060     Записывает в bResultNameIndexValid значение true
17061     Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
17063       Объявляет — UMaterialExpressionFunctionOutput* OtherFunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
17064       Если (OtherFunctionOutput && OtherFunctionOutput != this && OtherFunctionOutput->OutputName == PotentialOutputName)
17066         Записывает в bResultNameIndexValid значение false
17067         Выходит из ближайшего цикла или switch — break;
17071     Операция — OutputNameIndex++
17052   Условие продолжения — (!bResultNameIndexValid)
17075   Записывает в OutputName значение PotentialOutputName
```

<a id="sym-1335543"></a>

## UMaterialExpressionFunctionOutput::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17079 · function

```
bool UMaterialExpressionFunctionOutput::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 17079–17090

```
17082 Если ( A.GetTracedInput().Expression )
17084   Возвращает A.Expression->IsResultMaterialAttributes(A.OutputIndex)
17086 Иначе
17088   Возвращает false
```

<a id="sym-1335544"></a>

## UMaterialExpressionFunctionOutput::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17092 · function

```
bool UMaterialExpressionFunctionOutput::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 17092–17103

```
17095 Если ( A.GetTracedInput().Expression )
17097   Возвращает A.Expression->IsResultSubstrateMaterial(A.OutputIndex)
17099 Иначе
17101   Возвращает false
```

<a id="sym-1335545"></a>

## UMaterialExpressionFunctionOutput::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17105 · function

```
void UMaterialExpressionFunctionOutput::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 17105–17112

```
17108 Если ( A.GetTracedInput().Expression )
17110   Вызывает A.Expression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, A.OutputIndex)
```

<a id="sym-1335546"></a>

## UMaterialExpressionFunctionOutput::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17114 · function

```
FSubstrateOperator * UMaterialExpressionFunctionOutput::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 17114–17121

```
17116 Если (A.GetTracedInput().Expression)
17118   Возвращает A.Expression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, A.OutputIndex)
17120 Возвращает nullptr
```

<a id="sym-1335547"></a>

## UMaterialExpressionFunctionOutput::IsAllowedIn

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17124 · function

```
bool UMaterialExpressionFunctionOutput::IsAllowedIn(const UObject * MaterialOrFunction) const
```

AST · строки 17124–17127

```
17126 Возвращает MaterialOrFunction && MaterialOrFunction->IsA<UMaterialFunction>() && Super::IsAllowedIn(MaterialOrFunction)
```

<a id="sym-1335548"></a>

## UMaterialExpressionMaterialLayerOutput::UMaterialExpressionMaterialLayerOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17132 · function

```
UMaterialExpressionMaterialLayerOutput::UMaterialExpressionMaterialLayerOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17132–17136

```
17133 Инициализирует — : Super(ObjectInitializer)
17135 Записывает в OutputName значение TEXT("Material Attributes")
```

<a id="sym-1335549"></a>

## UMaterialExpressionCollectionParameter::UMaterialExpressionCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17142 · function

```
UMaterialExpressionCollectionParameter::UMaterialExpressionCollectionParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17142–17148

```
17143 Инициализирует — : Super(ObjectInitializer)
17145 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17146   Записывает в bCollapsed значение false
```

<a id="sym-1335550"></a>

## UMaterialExpressionCollectionParameter::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17151 · function

```
void UMaterialExpressionCollectionParameter::PostLoad()
```

AST · строки 17151–17160

```
17153 Если (Collection)
17155   Вызывает Collection->ConditionalPostLoad()
17156   Записывает в ParameterName значение Collection->GetParameterName(ParameterId)
17159 Вызывает Super::PostLoad()
```

<a id="sym-1335551"></a>

## UMaterialExpressionCollectionParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17163 · function

```
void UMaterialExpressionCollectionParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17163–17177

```
17165 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
17167 Если (Collection)
17169   Записывает в ParameterId значение Collection->GetParameterId(ParameterName)
17171 Иначе
17173   Записывает в ParameterId значение FGuid()
17176 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335552"></a>

## UMaterialExpressionCollectionParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17179 · function

```
int32 UMaterialExpressionCollectionParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17179–17204

```
17181 Объявляет — int32 ParameterIndex = -1;
17182 Объявляет — int32 ComponentIndex = -1;
17184 Если (Collection)
17186   Вызывает Collection->GetParameterIndex(ParameterId, ParameterIndex, ComponentIndex)
17189 Если (ParameterIndex != -1)
17191   Возвращает Compiler->AccessCollectionParameter(Collection, ParameterIndex, ComponentIndex)
17193 Иначе
17195   Если (!Collection)
17197     Возвращает Compiler->Errorf(TEXT("CollectionParameter has invalid Collection!"))
17199   Иначе
17201     Возвращает Compiler->Errorf(TEXT("CollectionParameter has invalid parameter %s"), *ParameterName.ToString())
```

<a id="sym-1335553"></a>

## UMaterialExpressionCollectionParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17206 · function

```
void UMaterialExpressionCollectionParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17206–17237

```
17208 Объявляет — FString TypePrefix;
17210 Если (Collection)
17212   Объявляет — int32 ParameterIndex = -1;
17213   Объявляет — int32 ComponentIndex = -1;
17214   Вызывает Collection->GetParameterIndex(ParameterId, ParameterIndex, ComponentIndex)
17216   Если (ComponentIndex == -1)
17218     Записывает в TypePrefix значение TEXT("(float4) ")
17220   Иначе
17222     Записывает в TypePrefix значение TEXT("(float1) ")
17226 Вызывает OutCaptions.Add(TypePrefix + TEXT("Collection Param"))
17228 Если (Collection)
17230   Вызывает OutCaptions.Add(Collection->GetName())
17231   Вызывает OutCaptions.Add(FString("'") + ParameterName.ToString() + TEXT("'"))
17233 Иначе
17235   Вызывает OutCaptions.Add(TEXT("Unspecified"))
```

<a id="sym-1335554"></a>

## UMaterialExpressionCollectionParameter::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17239 · function

```
bool UMaterialExpressionCollectionParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 17239–17247

```
17241 Записывает в OutMeta.Value значение FMaterialParameterValue(Collection.Get())
17242 Записывает в OutMeta.Description значение Desc
17243 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
17244 Записывает в OutMeta.Group значение Group
17245 Записывает в OutMeta.SortPriority значение SortPriority
17246 Возвращает true
```

<a id="sym-1335555"></a>

## UMaterialExpressionCollectionParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17249 · function

```
bool UMaterialExpressionCollectionParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 17249–17267

```
17251 Если (Name == ParameterName && Meta.Value.Type == EMaterialParameterType::ParameterCollection)
17253   Если (UMaterialParameterCollection* ParameterCollection = Cast<UMaterialParameterCollection>(Meta.Value.ParameterCollection))
17255     Если (Collection != ParameterCollection)
17257       Записывает в Collection значение ParameterCollection
17258       Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
17260         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Collection))
17263     Возвращает true
17266 Возвращает false
```

<a id="sym-1335556"></a>

## UMaterialExpressionCollectionParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17269 · function

```
bool UMaterialExpressionCollectionParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 17269–17282

```
17271 Если (ParameterName.ToString().Contains(SearchQuery))
17273   Возвращает true
17276 Если (Collection && Collection->GetName().Contains(SearchQuery))
17278   Возвращает true
17281 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335557"></a>

## UMaterialExpressionCollectionTransform::UMaterialExpressionCollectionTransform

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17289 · function

```
UMaterialExpressionCollectionTransform::UMaterialExpressionCollectionTransform(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17289–17296

```
17290 Инициализирует — : Super(ObjectInitializer)
17292 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17293   Записывает в bCollapsed значение false
17294   Записывает в bHidePreviewWindow значение true
```

<a id="sym-1335558"></a>

## UMaterialExpressionCollectionTransform::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17299 · function

```
void UMaterialExpressionCollectionTransform::PostLoad()
```

AST · строки 17299–17308

```
17301 Если (Collection)
17303   Вызывает Collection->ConditionalPostLoad()
17304   Записывает в ParameterName значение Collection->GetParameterName(ParameterId)
17307 Вызывает Super::PostLoad()
```

<a id="sym-1335559"></a>

## UMaterialExpressionCollectionTransform::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17311 · function

```
void UMaterialExpressionCollectionTransform::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17311–17325

```
17313 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
17315 Если (Collection)
17317   Записывает в ParameterId значение Collection->GetParameterId(ParameterName)
17319 Иначе
17321   Записывает в ParameterId значение FGuid()
17324 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335560"></a>

## UMaterialExpressionCollectionTransform::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17327 · function

```
int32 UMaterialExpressionCollectionTransform::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17327–17410

```
17329 Если (!Input.GetTracedInput().Expression)
17331   Возвращает Compiler->Errorf(TEXT("CollectionTransform missing input"))
17334 Объявляет — int32 InputIndex = Input.Compile(Compiler);
17335 Объявляет — EMaterialValueType InputType = Compiler->GetType(InputIndex);
17336 Если (InputType != MCT_Float3 && InputType != MCT_Float4 && InputType != MCT_LWCVector3 && InputType != MCT_LWCVector4)
17338   Возвращает Compiler->Errorf(TEXT("CollectionTransform requires vector input"))
17341 Если (!Collection)
17343   Возвращает Compiler->Errorf(TEXT("CollectionTransform has invalid Collection!"))
17346 Объявляет — int32 ParameterIndex = -1;
17347 Объявляет — int32 ComponentIndex = -1;
17348 Вызывает Collection->GetParameterIndex(ParameterId, ParameterIndex, ComponentIndex)
17350 Если (ParameterIndex == -1)
17352   Возвращает Compiler->Errorf(TEXT("CollectionTransform has invalid parameter %s"), *ParameterName.ToString())
17355 Если (ComponentIndex != -1)
17357   Возвращает Compiler->Errorf(TEXT("CollectionTransform parameter %s is scalar, vectors are required"), *ParameterName.ToString())
17360 Объявляет — TStaticArray<int32, 5> CollectionParameters;
17362 Если (TransformType == EParameterCollectionTransformType::Position || TransformType == EParameterCollectionTransformType::Projection)
17364   Если (ParameterIndex + 4 > Collection->GetTotalVectorStorage())
17366     Возвращает Compiler->Errorf(TEXT("CollectionTransform parameter %s requires 4 vectors for Position or Projection matrix"), *ParameterName.ToString())
17368   Иначе
17370     Цикл — for (int32 ParameterOffset = 0; ParameterOffset < 4; ParameterOffset++)
17372       Записывает в CollectionParameters[ParameterOffset] значение Compiler->AccessCollectionParameter(Collection, ParameterIndex + ParameterOffset, -1)
17374     Записывает в CollectionParameters[4] значение -1
17377 Иначе
17377   Если (TransformType == EParameterCollectionTransformType::Vector)
17379     Если (ParameterIndex + 3 > Collection->GetTotalVectorStorage())
17381       Возвращает Compiler->Errorf(TEXT("CollectionTransform parameter %s requires 3 vectors for Vector matrix"), *ParameterName.ToString())
17383     Иначе
17385       Цикл — for (int32 ParameterOffset = 0; ParameterOffset < 3; ParameterOffset++)
17387         Записывает в CollectionParameters[ParameterOffset] значение Compiler->AccessCollectionParameter(Collection, ParameterIndex + ParameterOffset, -1)
17389       Записывает в CollectionParameters[3] значение -1
17390       Записывает в CollectionParameters[4] значение -1
17393   Иначе
17395     Если (ParameterIndex + 5 > Collection->GetTotalVectorStorage())
17397       Возвращает Compiler->Errorf(TEXT("CollectionTransform parameter %s requires 5 vectors for LWC Matrix"), *ParameterName.ToString())
17399     Иначе
17401       Цикл — for (int32 ParameterOffset = 0; ParameterOffset < 5; ParameterOffset++)
17403         Записывает в CollectionParameters[ParameterOffset] значение Compiler->AccessCollectionParameter(Collection, ParameterIndex + ParameterOffset, -1)
17405       Вызывает check(TransformType == EParameterCollectionTransformType::LocalToWorld || TransformType == EParameterCollectionTransformType::WorldToLocal)
17409 Возвращает Compiler->CollectionTransform(InputIndex, CollectionParameters, TransformType)
```

<a id="sym-1335561"></a>

## UMaterialExpressionCollectionTransform::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17412 · function

```
void UMaterialExpressionCollectionTransform::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17412–17489

```
17414 Объявляет — FString TypePrefix;
17416 Если (Collection)
17418   Объявляет — int32 ParameterIndex = -1;
17419   Объявляет — int32 ComponentIndex = -1;
17420   Вызывает Collection->GetParameterIndex(ParameterId, ParameterIndex, ComponentIndex)
17422   Если (ParameterIndex == -1)
17424     Записывает в TypePrefix значение TEXT("(Needs name)")
17426   Иначе
17426     Если (ComponentIndex != -1)
17428       Записывает в TypePrefix значение TEXT("(Needs vector type)")
17430     Иначе
17430       Если (TransformType == EParameterCollectionTransformType::Position || TransformType == EParameterCollectionTransformType::Projection)
17432         Если (ParameterIndex + 4 > Collection->GetTotalVectorStorage())
17434           Записывает в TypePrefix значение TEXT("(Needs 4 vectors)")
17436         Иначе
17436           Если (TransformType == EParameterCollectionTransformType::Position)
17438             Записывает в TypePrefix значение TEXT("(Position)")
17440           Иначе
17442             Записывает в TypePrefix значение TEXT("(Projection)")
17445       Иначе
17445         Если (TransformType == EParameterCollectionTransformType::Vector)
17447           Если (ParameterIndex + 3 > Collection->GetTotalVectorStorage())
17449             Записывает в TypePrefix значение TEXT("(Needs 3 vectors)")
17451           Иначе
17453             Записывает в TypePrefix значение TEXT("(Vector)")
17456         Иначе
17458           Если (ParameterIndex + 5 > Collection->GetTotalVectorStorage())
17460             Записывает в TypePrefix значение TEXT("(Needs 5 vectors)")
17462           Иначе
17462             Если (TransformType == EParameterCollectionTransformType::LocalToWorld)
17464               Записывает в TypePrefix значение TEXT("(Local to World)")
17466             Иначе
17468               Вызывает check(TransformType == EParameterCollectionTransformType::WorldToLocal)
17469               Записывает в TypePrefix значение TEXT("(World to Local)")
17473 Иначе
17475   Записывает в TypePrefix значение TEXT("(Needs collection)")
17478 Вызывает OutCaptions.Add(TypePrefix + TEXT(" Collection Transform"))
17480 Если (Collection)
17482   Вызывает OutCaptions.Add(Collection->GetName())
17483   Вызывает OutCaptions.Add(FString("'") + ParameterName.ToString() + TEXT("'"))
17485 Иначе
17487   Вызывает OutCaptions.Add(TEXT("Unspecified"))
```

<a id="sym-1335562"></a>

## UMaterialExpressionCollectionTransform::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17492 · function

```
bool UMaterialExpressionCollectionTransform::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 17492–17505

```
17494 Если (ParameterName.ToString().Contains(SearchQuery))
17496   Возвращает true
17499 Если (Collection && Collection->GetName().Contains(SearchQuery))
17501   Возвращает true
17504 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335563"></a>

## UMaterialExpressionLightmapUVs::UMaterialExpressionLightmapUVs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17511 · function

```
UMaterialExpressionLightmapUVs::UMaterialExpressionLightmapUVs(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17511–17521

```
17512 Инициализирует — : Super(ObjectInitializer)
17514 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17515   Записывает в bShowOutputNameOnPin значение true
17516   Записывает в bHidePreviewWindow значение true
17518   Вызывает Outputs.Reset()
17519   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 0, 0))
```

<a id="sym-1335564"></a>

## UMaterialExpressionLightmapUVs::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17524 · function

```
int32 UMaterialExpressionLightmapUVs::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->LightmapUVs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17524–17527

```
17526 Возвращает Compiler->LightmapUVs()
```

<a id="sym-1335565"></a>

## UMaterialExpressionLightmapUVs::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17530 · function

```
void UMaterialExpressionLightmapUVs::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17530–17533

```
17532 Вызывает OutCaptions.Add(TEXT("LightmapUVs"))
```

<a id="sym-1335566"></a>

## UMaterialExpressionPrecomputedAOMask::UMaterialExpressionPrecomputedAOMask

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17539 · function

```
UMaterialExpressionPrecomputedAOMask::UMaterialExpressionPrecomputedAOMask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17539–17549

```
17540 Инициализирует — : Super(ObjectInitializer)
17542 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17543   Записывает в bShowOutputNameOnPin значение true
17544   Записывает в bHidePreviewWindow значение true
17546   Вызывает Outputs.Reset()
17547   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1335567"></a>

## UMaterialExpressionPrecomputedAOMask::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17552 · function

```
int32 UMaterialExpressionPrecomputedAOMask::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->PrecomputedAOMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17552–17555

```
17554 Возвращает Compiler->PrecomputedAOMask()
```

<a id="sym-1335568"></a>

## UMaterialExpressionPrecomputedAOMask::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17558 · function

```
void UMaterialExpressionPrecomputedAOMask::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17558–17561

```
17560 Вызывает OutCaptions.Add(TEXT("PrecomputedAOMask"))
```

<a id="sym-1335569"></a>

## UMaterialExpressionLightmassReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17568 · function

```
int32 UMaterialExpressionLightmassReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17568–17602

```
17570 Если (!Realtime.GetTracedInput().Expression)
17572   Возвращает Compiler->Errorf(TEXT("Missing LightmassReplace input Realtime"))
17574 Иначе
17574   Если (!Lightmass.GetTracedInput().Expression)
17576     Возвращает Compiler->Errorf(TEXT("Missing LightmassReplace input Lightmass"))
17578   Иначе
17580     Объявляет — const int32 Arg2 = Lightmass.Compile(Compiler);
17581     Если (Compiler->IsLightmassCompiler())
17583       Возвращает Arg2
17585     Объявляет — const int32 Arg1 = Realtime.Compile(Compiler);
17588     Если (Arg1 != INDEX_NONE && Arg2 != INDEX_NONE)
17590       Возвращает Compiler->LightmassReplace(Arg1, Arg2)
17592     Иначе
17592       Если (Arg1 != INDEX_NONE)
17594         Возвращает Arg1
17596       Иначе
17596         Если (Arg2 != INDEX_NONE)
17598           Возвращает Arg2
17600     Возвращает INDEX_NONE
```

<a id="sym-1335570"></a>

## UMaterialExpressionLightmassReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17604 · function

```
void UMaterialExpressionLightmassReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17604–17607

```
17606 Вызывает OutCaptions.Add(TEXT("LightmassReplace"))
```

<a id="sym-1335571"></a>

## UMaterialExpressionShadowReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17614 · function

```
int32 UMaterialExpressionShadowReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17614–17630

```
17616 Если (!Default.GetTracedInput().Expression)
17618   Возвращает Compiler->Errorf(TEXT("Missing input Default"))
17620 Иначе
17620   Если (!Shadow.GetTracedInput().Expression)
17622     Возвращает Compiler->Errorf(TEXT("Missing input Shadow"))
17624   Иначе
17626     Объявляет — const int32 Arg1 = Default.Compile(Compiler);
17627     Объявляет — const int32 Arg2 = Shadow.Compile(Compiler);
17628     Возвращает Compiler->ShadowReplace(Arg1, Arg2)
```

<a id="sym-1335572"></a>

## UMaterialExpressionShadowReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17632 · function

```
void UMaterialExpressionShadowReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17632–17635

```
17634 Вызывает OutCaptions.Add(TEXT("Shadow Pass Switch"))
```

<a id="sym-1335573"></a>

## UMaterialExpressionShadowReplace::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17637 · function

```
void UMaterialExpressionShadowReplace::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 17637–17640

```
17639 Вызывает ConvertToMultilineToolTip(TEXT("Allows material to define specialized behavior when being rendered into ShadowMap."), 40, OutToolTip)
```

<a id="sym-1335574"></a>

## UMaterialExpressionShaderStageSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17647 · function

```
int32 UMaterialExpressionShaderStageSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17647–17662

```
17649 Если (!PixelShader.GetTracedInput().Expression)
17651   Возвращает Compiler->Errorf(TEXT("Missing input PixelShader"))
17653 Иначе
17653   Если (!VertexShader.GetTracedInput().Expression)
17655     Возвращает Compiler->Errorf(TEXT("Missing input VertexShader"))
17657   Иначе
17659     Объявляет — const EShaderFrequency ShaderFrequency = Compiler->GetCurrentShaderFrequency();
17660     Возвращает ShouldUsePixelShaderInput(ShaderFrequency) ? PixelShader.Compile(Compiler) : VertexShader.Compile(Compiler)
```

<a id="sym-1335575"></a>

## UMaterialExpressionShaderStageSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17664 · function

```
void UMaterialExpressionShaderStageSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17664–17667

```
17666 Вызывает OutCaptions.Add(TEXT("Shader Stage Switch"))
```

<a id="sym-1335576"></a>

## UMaterialExpressionShaderStageSwitch::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17669 · function

```
void UMaterialExpressionShaderStageSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 17669–17672

```
17671 Вызывает ConvertToMultilineToolTip(TEXT("Allows material to define specialized behavior for certain shader stages."), 40, OutToolTip)
```

<a id="sym-1335577"></a>

## UMaterialExpressionMaterialProxyReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17680 · function

```
int32 UMaterialExpressionMaterialProxyReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17680–17694

```
17682 Если (!Realtime.GetTracedInput().Expression)
17684   Возвращает Compiler->Errorf(TEXT("Missing MaterialProxyReplace input Realtime"))
17686 Иначе
17686   Если (!MaterialProxy.GetTracedInput().Expression)
17688     Возвращает Compiler->Errorf(TEXT("Missing MaterialProxyReplace input MaterialProxy"))
17690   Иначе
17692     Возвращает Compiler->IsMaterialProxyCompiler() ? MaterialProxy.Compile(Compiler) : Realtime.Compile(Compiler)
```

<a id="sym-1335578"></a>

## UMaterialExpressionMaterialProxyReplace::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17696 · function

```
bool UMaterialExpressionMaterialProxyReplace::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 17696–17706

```
17698 Цикл — for (FExpressionInputIterator It{ this }; It; ++It)
17700   Если (It->GetTracedInput().Expression && It->Expression->IsResultMaterialAttributes(It->OutputIndex))
17702     Возвращает true
17705 Возвращает false
```

<a id="sym-1335579"></a>

## UMaterialExpressionMaterialProxyReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17708 · function

```
void UMaterialExpressionMaterialProxyReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17708–17711

```
17710 Вызывает OutCaptions.Add(TEXT("MaterialProxyReplace"))
```

<a id="sym-1335580"></a>

## UMaterialExpressionGIReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17718 · function

```
int32 UMaterialExpressionGIReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17718–17734

```
17720 Объявляет — FExpressionInput& LocalStaticIndirect = StaticIndirect.GetTracedInput().Expression ? StaticIndirect : Default;
17721 Объявляет — FExpressionInput& LocalDynamicIndirect = DynamicIndirect.GetTracedInput().Expression ? DynamicIndirect : Default;
17723 Если (!Default.GetTracedInput().Expression)
17725   Возвращает Compiler->Errorf(TEXT("Missing GIReplace input 'Default'"))
17727 Иначе
17729   Объявляет — int32 Arg1 = Default.Compile(Compiler);
17730   Объявляет — int32 Arg2 = LocalStaticIndirect.Compile(Compiler);
17731   Объявляет — int32 Arg3 = LocalDynamicIndirect.Compile(Compiler);
17732   Возвращает Compiler->GIReplace(Arg1, Arg2, Arg3)
```

<a id="sym-1335581"></a>

## UMaterialExpressionGIReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17736 · function

```
void UMaterialExpressionGIReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17736–17739

```
17738 Вызывает OutCaptions.Add(TEXT("GIReplace"))
```

<a id="sym-1335582"></a>

## UMaterialExpressionRayTracingQualitySwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17745 · function

```
int32 UMaterialExpressionRayTracingQualitySwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17745–17776

```
17747 Если (!Normal.GetTracedInput().Expression)
17749   Возвращает Compiler->Errorf(TEXT("Missing RayTracingQualitySwitch input 'Normal'"))
17751 Иначе
17751   Если (!RayTraced.GetTracedInput().Expression)
17753     Возвращает Compiler->Errorf(TEXT("Missing RayTracingQualitySwitch input 'RayTraced'"))
17755   Иначе
17757     Объявляет — int32 Arg1 = Normal.Compile(Compiler);
17758     Объявляет — int32 Arg2 = FDataDrivenShaderPlatformInfo::GetSupportsRayTracing(Compiler->GetShaderPlatform()) ? RayTraced.Compile(Compiler) : INDEX_NONE;
17762     Если (Arg1 != INDEX_NONE && Arg2 != INDEX_NONE)
17764       Возвращает Compiler->RayTracingQualitySwitchReplace(Arg1, Arg2)
17766     Иначе
17766       Если (Arg1 != INDEX_NONE)
17768         Возвращает Arg1
17770       Иначе
17770         Если (Arg2 != INDEX_NONE)
17772           Возвращает Arg2
17774     Возвращает INDEX_NONE
```

<a id="sym-1335583"></a>

## UMaterialExpressionRayTracingQualitySwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17778 · function

```
bool UMaterialExpressionRayTracingQualitySwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 17778–17785

```
17780 Если (Normal.Expression)
17782   Возвращает Normal.Expression->IsResultMaterialAttributes(OutputIndex)
17784 Возвращает false
```

<a id="sym-1335584"></a>

## UMaterialExpressionRayTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17787 · function

```
FSubstrateOperator * UMaterialExpressionRayTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 17787–17791

```
17789 Вызывает ThrowSubstrateUnsupportedSwitchNodeError(SubstrateTranslatorData, *GetClass()->GetName())
17790 Возвращает nullptr
```

<a id="sym-1335585"></a>

## UMaterialExpressionRayTracingQualitySwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17793 · function

```
void UMaterialExpressionRayTracingQualitySwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17793–17796

```
17795 Вызывает OutCaptions.Add(TEXT("RayTracingQualitySwitchReplace"))
```

<a id="sym-1335586"></a>

## UMaterialExpressionRayTracingQualitySwitch::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17798 · function

```
EMaterialValueType UMaterialExpressionRayTracingQualitySwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 17798–17801

```
17800 Возвращает MCT_Unknown
```

<a id="sym-1335587"></a>

## UMaterialExpressionPathTracingQualitySwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17808 · function

```
int32 UMaterialExpressionPathTracingQualitySwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17808–17839

```
17810 Если (!Normal.GetTracedInput().Expression)
17812   Возвращает Compiler->Errorf(TEXT("Missing PathTracingQualitySwitch input 'Normal'"))
17814 Иначе
17814   Если (!PathTraced.GetTracedInput().Expression)
17816     Возвращает Compiler->Errorf(TEXT("Missing PathTracingQualitySwitch input 'PathTraced'"))
17818   Иначе
17820     Объявляет — int32 Arg1 = Normal.Compile(Compiler);
17821     Объявляет — int32 Arg2 = PathTraced.Compile(Compiler);
17825     Если (Arg1 != INDEX_NONE && Arg2 != INDEX_NONE)
17827       Возвращает Compiler->PathTracingQualitySwitchReplace(Arg1, Arg2)
17829     Иначе
17829       Если (Arg1 != INDEX_NONE)
17831         Возвращает Arg1
17833       Иначе
17833         Если (Arg2 != INDEX_NONE)
17835           Возвращает Arg2
17837     Возвращает INDEX_NONE
```

<a id="sym-1335588"></a>

## UMaterialExpressionPathTracingQualitySwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17841 · function

```
bool UMaterialExpressionPathTracingQualitySwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 17841–17848

```
17843 Если (Normal.Expression)
17845   Возвращает Normal.Expression->IsResultMaterialAttributes(OutputIndex)
17847 Возвращает false
```

<a id="sym-1335589"></a>

## UMaterialExpressionPathTracingQualitySwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17850 · function

```
void UMaterialExpressionPathTracingQualitySwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17850–17853

```
17852 Вызывает OutCaptions.Add(TEXT("PathTracingQualitySwitchReplace"))
```

<a id="sym-1335590"></a>

## UMaterialExpressionPathTracingQualitySwitch::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17855 · function

```
EMaterialValueType UMaterialExpressionPathTracingQualitySwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 17855–17858

```
17857 Возвращает MCT_Unknown
```

<a id="sym-1335591"></a>

## UMaterialExpressionPathTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17860 · function

```
FSubstrateOperator * UMaterialExpressionPathTracingQualitySwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 17860–17864

```
17862 Вызывает ThrowSubstrateUnsupportedSwitchNodeError(SubstrateTranslatorData, *GetClass()->GetName())
17863 Возвращает nullptr
```

<a id="sym-1335592"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17872 · function

```
int32 UMaterialExpressionPathTracingRayTypeSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17872–17889

```
17874 Если (!Main.GetTracedInput().Expression)
17876   Возвращает Compiler->Errorf(TEXT("Missing PathTracingRayTypeSwitch input 'Main'"))
17878 Иначе
17881   Объявляет — int32 ArgMain = Main.Compile(Compiler);
17882   Объявляет — int32 ArgShadow = Shadow.Compile(Compiler);
17883   Объявляет — int32 ArgDiffuse = IndirectDiffuse.Compile(Compiler);
17884   Объявляет — int32 ArgSpecular = IndirectSpecular.Compile(Compiler);
17885   Объявляет — int32 ArgVolume = IndirectVolume.Compile(Compiler);
17887   Возвращает Compiler->PathTracingRayTypeSwitch(ArgMain, ArgShadow, ArgDiffuse, ArgSpecular, ArgVolume)
```

<a id="sym-1335593"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17891 · function

```
bool UMaterialExpressionPathTracingRayTypeSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 17891–17900

```
17895 Если (Main.Expression)
17897   Возвращает Main.Expression->IsResultMaterialAttributes(OutputIndex)
17899 Возвращает false
```

<a id="sym-1335594"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17902 · function

```
void UMaterialExpressionPathTracingRayTypeSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17902–17905

```
17904 Вызывает OutCaptions.Add(TEXT("PathTracingRayTypeSwitch"))
```

<a id="sym-1335595"></a>

## UMaterialExpressionPathTracingRayTypeSwitch::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17907 · function

```
FSubstrateOperator * UMaterialExpressionPathTracingRayTypeSwitch::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 17907–17911

```
17909 Вызывает ThrowSubstrateUnsupportedSwitchNodeError(SubstrateTranslatorData, *GetClass()->GetName())
17910 Возвращает nullptr
```

<a id="sym-1335596"></a>

## UMaterialExpressionPathTracingBufferTexture::UMaterialExpressionPathTracingBufferTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17917 · function

```
UMaterialExpressionPathTracingBufferTexture::UMaterialExpressionPathTracingBufferTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17917–17930

```
17918 Инициализирует — : Super(ObjectInitializer)
17920 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17921   Записывает в bShowOutputNameOnPin значение true
17924 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17925   Вызывает Outputs.Reset()
17926   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
17927   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
17928   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
```

<a id="sym-1335597"></a>

## UMaterialExpressionPathTracingBufferTexture::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17933 · function

```
int32 UMaterialExpressionPathTracingBufferTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 17933–17943

```
17935 Объявляет — int32 ViewportUV = INDEX_NONE;
17937 Если (Coordinates.GetTracedInput().Expression)
17939   Записывает в ViewportUV значение Coordinates.Compile(Compiler)
17942 Возвращает Compiler->PathTracingBufferTextureLookup(ViewportUV, PathTracingBufferTextureId)
```

<a id="sym-1335598"></a>

## UMaterialExpressionPathTracingBufferTexture::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17945 · function

```
void UMaterialExpressionPathTracingBufferTexture::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17945–17952

```
17947 Объявляет — UEnum* Enum = StaticEnum<EPathTracingBufferTextureId>();
17948 Вызывает check(Enum)
17950 Объявляет — FString Name = Enum->GetDisplayNameTextByValue(PathTracingBufferTextureId).ToString();
17951 Вызывает OutCaptions.Add(Name)
```

<a id="sym-1335599"></a>

## UMaterialExpressionObjectOrientation::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17956 · function

```
int32 UMaterialExpressionObjectOrientation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ObjectOrientation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17956–17959

```
17958 Возвращает Compiler->ObjectOrientation()
```

<a id="sym-1335600"></a>

## UMaterialExpressionObjectOrientation::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17961 · function

```
void UMaterialExpressionObjectOrientation::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 17961–17964

```
17963 Вызывает OutCaptions.Add(TEXT("ObjectOrientation"))
```

<a id="sym-1335601"></a>

## UMaterialExpressionRerouteBase::TraceInputsToRealExpression

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17967 · function

```
UMaterialExpression * UMaterialExpressionRerouteBase::TraceInputsToRealExpression(int32 & OutputIndex) const
```

AST · строки 17967–17978

```
17969 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17970   Объявляет — TSet<FMaterialExpressionKey> VisitedExpressions;
17971   Объявляет — FExpressionInput RealInput = TraceInputsToRealExpressionInternal(VisitedExpressions);
17972   Записывает в OutputIndex значение RealInput.OutputIndex
17973   Возвращает RealInput.Expression
17974   Ветка препроцессора — #else
17975     Записывает в OutputIndex значение 0
17976     Возвращает nullptr
```

<a id="sym-1335602"></a>

## UMaterialExpressionRerouteBase::TraceInputsToRealInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17980 · function

```
FExpressionInput UMaterialExpressionRerouteBase::TraceInputsToRealInput() const
```

AST · строки 17980–17985

```
17982 Объявляет — TSet<FMaterialExpressionKey> VisitedExpressions;
17983 Объявляет — FExpressionInput RealInput = TraceInputsToRealExpressionInternal(VisitedExpressions);
17984 Возвращает RealInput
```

<a id="sym-1335603"></a>

## UMaterialExpressionRerouteBase::TraceInputsToRealExpressionInternal

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 17987 · function

```
FExpressionInput UMaterialExpressionRerouteBase::TraceInputsToRealExpressionInternal(TSet<FMaterialExpressionKey> & VisitedExpressions) const
```

AST · строки 17987–18024

```
17989 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17990   Объявляет — FExpressionInput Input;
17991   Если (GetRerouteInput(Input))
17994     Если (Input.Expression != nullptr)
17997       Объявляет — UMaterialExpressionRerouteBase* RerouteInput = Cast<UMaterialExpressionRerouteBase>(Input.Expression);
17998       Если (RerouteInput != nullptr)
18000         Объявляет — FMaterialExpressionKey InputExpressionKey(Input.Expression, Input.OutputIndex);
18002         Если (VisitedExpressions.Contains(InputExpressionKey))
18005           Возвращает FExpressionInput()
18007         Иначе
18009           Вызывает VisitedExpressions.Add(InputExpressionKey)
18010           Объявляет — FExpressionInput OutputExpressionInput = RerouteInput->TraceInputsToRealExpressionInternal(VisitedExpressions);
18011           Возвращает OutputExpressionInput
18014       Иначе
18017         Возвращает Input
18023 Возвращает FExpressionInput()
```

<a id="sym-1335604"></a>

## UMaterialExpressionRerouteBase::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18027 · function

```
EMaterialValueType UMaterialExpressionRerouteBase::GetInputValueType(int32 InputIndex)
```

AST · строки 18027–18046

```
18029 Объявляет — FExpressionInput Input;
18030 Если (GetRerouteInput(Input))
18033   Если (InputIndex == 0 && Input.IsConnected() && Input.Expression != nullptr)
18035     Объявляет — int32 RealExpressionOutputIndex = -1;
18036     Объявляет — UMaterialExpression* RealExpression = TraceInputsToRealExpression(RealExpressionOutputIndex);
18039     Если (RealExpression != nullptr && RealExpressionOutputIndex != -1 && RealExpression->Outputs.Num() > RealExpressionOutputIndex && RealExpressionOutputIndex >= 0)
18041       Возвращает RealExpression->GetOutputValueType(RealExpressionOutputIndex)
18045 Возвращает MCT_Unknown
```

<a id="sym-1335605"></a>

## UMaterialExpressionRerouteBase::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18048 · function

```
EMaterialValueType UMaterialExpressionRerouteBase::GetOutputValueType(int32 OutputIndex)
```

Возвращает результат GetInputValueType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18048–18052

```
18051 Возвращает GetInputValueType(0)
```

<a id="sym-1335606"></a>

## UMaterialExpressionRerouteBase::ResolveRerouteTarget

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18054 · function

```
UMaterialExpression * UMaterialExpressionRerouteBase::ResolveRerouteTarget(int32 OutputIndex,int32 & OutRealOutputIndex)
```

AST · строки 18054–18072

```
18056 Объявляет — FExpressionInput Input;
18057 Если (GetRerouteInput(Input))
18059   Если (Input.IsConnected() && Input.Expression != nullptr && OutputIndex == 0)
18062     Если (ContainsInputLoop())
18064       Возвращает nullptr
18067     Записывает в OutRealOutputIndex значение -1
18068     Возвращает TraceInputsToRealExpression(OutRealOutputIndex)
18071 Возвращает nullptr
```

<a id="sym-1335607"></a>

## UMaterialExpressionRerouteBase::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18074 · function

```
bool UMaterialExpressionRerouteBase::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 18074–18082

```
18076 Объявляет — int32 RealOutputIndex = -1;
18077 Если (UMaterialExpression* RealExpression = ResolveRerouteTarget(OutputIndex, RealOutputIndex))
18079   Возвращает RealExpression->IsResultMaterialAttributes(RealOutputIndex)
18081 Возвращает false
```

<a id="sym-1335608"></a>

## UMaterialExpressionRerouteBase::IsResultSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18084 · function

```
bool UMaterialExpressionRerouteBase::IsResultSubstrateMaterial(int32 OutputIndex)
```

AST · строки 18084–18092

```
18086 Объявляет — int32 RealOutputIndex = -1;
18087 Если (UMaterialExpression* RealExpression = ResolveRerouteTarget(OutputIndex, RealOutputIndex))
18089   Возвращает RealExpression->IsResultSubstrateMaterial(RealOutputIndex)
18091 Возвращает false
```

<a id="sym-1335609"></a>

## UMaterialExpressionRerouteBase::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18094 · function

```
void UMaterialExpressionRerouteBase::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 18094–18101

```
18096 Объявляет — int32 RealOutputIndex = -1;
18097 Если (UMaterialExpression* RealExpression = ResolveRerouteTarget(OutputIndex, RealOutputIndex))
18099   Вызывает RealExpression->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, RealOutputIndex)
```

<a id="sym-1335610"></a>

## UMaterialExpressionRerouteBase::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18103 · function

```
FSubstrateOperator * UMaterialExpressionRerouteBase::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

AST · строки 18103–18111

```
18105 Объявляет — int32 RealOutputIndex = -1;
18106 Если (UMaterialExpression* RealExpression = ResolveRerouteTarget(OutputIndex, RealOutputIndex))
18108   Возвращает RealExpression->SubstrateGenerateMaterialTopologyTree(SubstrateTranslatorData, Parent, RealOutputIndex)
18110 Возвращает nullptr
```

<a id="sym-1335611"></a>

## UMaterialExpressionReroute::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18116 · function

```
int32 UMaterialExpressionReroute::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18116–18122

```
18120 Объявляет — int32 Result = Input.Compile(Compiler);
18121 Возвращает Result
```

<a id="sym-1335612"></a>

## UMaterialExpressionReroute::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18124 · function

```
int32 UMaterialExpressionReroute::CompilePreview(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18124–18133

```
18126 Объявляет — int32 ResultCodeChunk = Compile(Compiler, OutputIndex);
18128 Если (Input.Expression && Input.Expression->IsResultSubstrateMaterial(Input.OutputIndex))
18130   Записывает в ResultCodeChunk значение Compiler->SubstrateCompilePreview(ResultCodeChunk)
18132 Возвращает ResultCodeChunk
```

<a id="sym-1335613"></a>

## UMaterialExpressionReroute::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18135 · function

```
void UMaterialExpressionReroute::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18135–18138

```
18137 Вызывает OutCaptions.Add(TEXT("Reroute Node (reroutes wires)"))
```

<a id="sym-1335614"></a>

## UMaterialExpressionReroute::GetCreationDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18141 · function

```
FText UMaterialExpressionReroute::GetCreationDescription() const
```

Возвращает результат LOCTEXT с аргументами "RerouteNodeCreationDesc", "This node looks like a single pin and can be used to tidy up your graph by adding a movable control point to the connection spline.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18141–18144

```
18143 Возвращает LOCTEXT("RerouteNodeCreationDesc", "This node looks like a single pin and can be used to tidy up your graph by adding a movable control point to the connection spline.")
```

<a id="sym-1335615"></a>

## UMaterialExpressionReroute::GetCreationName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18146 · function

```
FText UMaterialExpressionReroute::GetCreationName() const
```

Возвращает результат LOCTEXT с аргументами "RerouteNodeCreationName", "Add Reroute Node...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18146–18149

```
18148 Возвращает LOCTEXT("RerouteNodeCreationName", "Add Reroute Node...")
```

<a id="sym-1335616"></a>

## UMaterialExpressionReroute::GetRerouteInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18152 · function

```
bool UMaterialExpressionReroute::GetRerouteInput(FExpressionInput & OutInput) const
```

AST · строки 18152–18156

```
18154 Записывает в OutInput значение Input
18155 Возвращает true
```

<a id="sym-1335617"></a>

## UMaterialExpressionNamedRerouteBase::FindDeclarationInMaterial

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18158 · function

```
UMaterialExpressionNamedRerouteDeclaration * UMaterialExpressionNamedRerouteBase::FindDeclarationInMaterial(const FGuid & VariableGuid) const
```

AST · строки 18158–18172

```
18160 Объявляет — UMaterialExpressionNamedRerouteDeclaration* Declaration = nullptr;
18161 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18162   Если (Material)
18164     Записывает в Declaration значение FindDeclarationInArray(VariableGuid, Material->GetExpressions())
18166   Иначе
18166     Если (Function)
18168       Записывает в Declaration значение FindDeclarationInArray(VariableGuid, Function->GetExpressions())
18171 Возвращает Declaration
```

<a id="sym-1335618"></a>

## UMaterialExpressionNamedRerouteDeclaration::UMaterialExpressionNamedRerouteDeclaration

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18174 · function

```
UMaterialExpressionNamedRerouteDeclaration::UMaterialExpressionNamedRerouteDeclaration(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18174–18181

```
18175 Инициализирует — : Super(ObjectInitializer)
18177 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18178   Записывает в NodeColor значение CookDeterminism::MakeRandomColor(GetPathName(), CookDeterminism::ESeed::RerouteColor)
18180 Записывает в Name значение TEXT("Name")
```

<a id="sym-1335619"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostInitProperties

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18183 · function

```
void UMaterialExpressionNamedRerouteDeclaration::PostInitProperties()
```

AST · строки 18183–18188

```
18185 Вызывает Super::PostInitProperties()
18187 Вызывает UpdateVariableGuid(false, false)
```

<a id="sym-1335620"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18190 · function

```
void UMaterialExpressionNamedRerouteDeclaration::PostLoad()
```

AST · строки 18190–18195

```
18192 Вызывает Super::PostLoad()
18194 Вызывает UpdateVariableGuid(false, false)
```

<a id="sym-1335621"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18197 · function

```
void UMaterialExpressionNamedRerouteDeclaration::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 18197–18204

```
18199 Вызывает Super::PostDuplicate(bDuplicateForPIE)
18203 Вызывает UpdateVariableGuid(false, true)
```

<a id="sym-1335622"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18207 · function

```
void UMaterialExpressionNamedRerouteDeclaration::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18207–18215

```
18209 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
18211 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, Name))
18213   Вызывает MakeNameUnique()
```

<a id="sym-1335623"></a>

## UMaterialExpressionNamedRerouteDeclaration::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18217 · function

```
int32 UMaterialExpressionNamedRerouteDeclaration::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Input.Compile с аргументами Compiler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18217–18221

```
18220 Возвращает Input.Compile(Compiler)
```

<a id="sym-1335624"></a>

## UMaterialExpressionNamedRerouteDeclaration::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18223 · function

```
int32 UMaterialExpressionNamedRerouteDeclaration::CompilePreview(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18223–18232

```
18225 Объявляет — int32 ResultCodeChunk = Compile(Compiler, OutputIndex);
18227 Если (Input.Expression && Input.Expression->IsResultSubstrateMaterial(Input.OutputIndex))
18229   Записывает в ResultCodeChunk значение Compiler->SubstrateCompilePreview(ResultCodeChunk)
18231 Возвращает ResultCodeChunk
```

<a id="sym-1335625"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18234 · function

```
void UMaterialExpressionNamedRerouteDeclaration::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18234–18237

```
18236 Вызывает OutCaptions.Add(Name.ToString())
```

<a id="sym-1335626"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetCreationDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18240 · function

```
FText UMaterialExpressionNamedRerouteDeclaration::GetCreationDescription() const
```

Возвращает результат LOCTEXT с аргументами "NamedRerouteDeclCreationDesc", "Captures the value of an input, may be used at multiple other points in the graph without requiring connecting wires, allows tiding up of complex graphs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18240–18243

```
18242 Возвращает LOCTEXT("NamedRerouteDeclCreationDesc", "Captures the value of an input, may be used at multiple other points in the graph without requiring connecting wires, allows tiding up of complex graphs")
```

<a id="sym-1335627"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetCreationName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18245 · function

```
FText UMaterialExpressionNamedRerouteDeclaration::GetCreationName() const
```

Возвращает результат LOCTEXT с аргументами "NamedRerouteDeclCreationName", "Add Named Reroute Declaration Node...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18245–18248

```
18247 Возвращает LOCTEXT("NamedRerouteDeclCreationName", "Add Named Reroute Declaration Node...")
```

<a id="sym-1335628"></a>

## UMaterialExpressionNamedRerouteDeclaration::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18250 · function

```
bool UMaterialExpressionNamedRerouteDeclaration::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 18250–18258

```
18252 Если (Name.ToString().Contains(SearchQuery))
18254   Возвращает true
18257 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335629"></a>

## UMaterialExpressionNamedRerouteDeclaration::CanRenameNode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18260 · function

```
bool UMaterialExpressionNamedRerouteDeclaration::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18260–18263

```
18262 Возвращает true
```

<a id="sym-1335630"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18265 · function

```
FString UMaterialExpressionNamedRerouteDeclaration::GetEditableName() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18265–18268

```
18267 Возвращает Name.ToString()
```

<a id="sym-1335631"></a>

## UMaterialExpressionNamedRerouteDeclaration::SetEditableName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18270 · function

```
void UMaterialExpressionNamedRerouteDeclaration::SetEditableName(const FString & NewName)
```

AST · строки 18270–18288

```
18272 Записывает в Name значение *NewName
18273 Вызывает MakeNameUnique()
18276 Если (Material || Function)
18278   Объявляет — auto Expressions = Material ? Material->GetExpressions() : Function->GetExpressions();
18279   Перебор — for (UMaterialExpression* Expression : Expressions)
18281     Объявляет — auto* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(Expression);
18282     Если (Usage && Usage->Declaration == this && Usage->GraphNode)
18284       Вызывает Usage->GraphNode->ReconstructNode()
```

<a id="sym-1335632"></a>

## UMaterialExpressionNamedRerouteDeclaration::PostCopyNode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18290 · function

```
void UMaterialExpressionNamedRerouteDeclaration::PostCopyNode(const TArray<UMaterialExpression * > & CopiedExpressions)
```

AST · строки 18290–18318

```
18292 Вызывает Super::PostCopyNode(CopiedExpressions)
18295 Если (FindDeclarationInMaterial(VariableGuid))
18298   Объявляет — FGuid OldGuid = VariableGuid;
18299   Вызывает UpdateVariableGuid(true, true)
18300   Перебор — for (UMaterialExpression* Expression : CopiedExpressions)
18302     Объявляет — auto* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(Expression);
18303     Если (Usage && Usage->DeclarationGuid == OldGuid)
18305       Записывает в Usage->Declaration значение this
18306       Записывает в Usage->DeclarationGuid значение VariableGuid
18311   Вызывает MakeNameUnique()
18313 Иначе
18316   Вызывает UpdateVariableGuid(false, true)
```

<a id="sym-1335633"></a>

## UMaterialExpressionNamedRerouteDeclaration::GetRerouteInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18321 · function

```
bool UMaterialExpressionNamedRerouteDeclaration::GetRerouteInput(FExpressionInput & OutInput) const
```

AST · строки 18321–18325

```
18323 Записывает в OutInput значение Input
18324 Возвращает true
```

<a id="sym-1335634"></a>

## UMaterialExpressionNamedRerouteDeclaration::UpdateVariableGuid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18327 · function

```
void UMaterialExpressionNamedRerouteDeclaration::UpdateVariableGuid(bool bForceGeneration,bool bAllowMarkingPackageDirty)
```

AST · строки 18327–18342

```
18330 Если (GIsEditor && !IsRunningGame() && !GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor) && !IsTemplate())
18332   Если (bForceGeneration || !VariableGuid.IsValid())
18334     Записывает в VariableGuid значение CookDeterminism::NewGuid(GetPathName(), CookDeterminism::ESeed::RerouteVariable)
18336     Если (bAllowMarkingPackageDirty)
18338       Вызывает MarkPackageDirty()
```

<a id="sym-1335635"></a>

## UMaterialExpressionNamedRerouteDeclaration::MakeNameUnique

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18344 · function

```
void UMaterialExpressionNamedRerouteDeclaration::MakeNameUnique()
```

AST · строки 18344–18381

```
18346 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18347   Если (Material || Function)
18349     Объявляет — auto Expressions = Material ? Material->GetExpressions() : Function->GetExpressions();
18351     Объявляет — int32 NameIndex = 1;
18352     Объявляет — bool bResultNameIndexValid = true;
18353     Объявляет — FName PotentialName;
18356     Тело цикла — do
18358       Записывает в PotentialName значение Name
18359       Если (NameIndex != 1)
18361         Вызывает PotentialName.SetNumber(NameIndex)
18364       Записывает в bResultNameIndexValid значение true
18365       Перебор — for (UMaterialExpression* Expression : Expressions)
18367         Объявляет — auto* OtherDeclaration = Cast<UMaterialExpressionNamedRerouteDeclaration>(Expression);
18368         Если (OtherDeclaration && OtherDeclaration != this && OtherDeclaration->Name == PotentialName)
18370           Записывает в bResultNameIndexValid значение false
18371           Выходит из ближайшего цикла или switch — break;
18375       Операция — NameIndex++
18356     Условие продолжения — (!bResultNameIndexValid)
18378     Записывает в Name значение PotentialName
```

<a id="sym-1335636"></a>

## UMaterialExpressionNamedRerouteUsage::IsDeclarationValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18383 · function

```
bool UMaterialExpressionNamedRerouteUsage::IsDeclarationValid() const
```

Возвращает результат IsValid с аргументами Declaration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18383–18387

```
18386 Возвращает IsValid(Declaration)
```

<a id="sym-1335637"></a>

## UMaterialExpressionNamedRerouteUsage::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18391 · function

```
int32 UMaterialExpressionNamedRerouteUsage::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18391–18398

```
18393 Если (!IsDeclarationValid())
18395   Возвращает Compiler->Errorf(TEXT("Invalid named reroute variable"))
18397 Возвращает Declaration->Compile(Compiler, OutputIndex)
```

<a id="sym-1335638"></a>

## UMaterialExpressionNamedRerouteUsage::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18399 · function

```
int32 UMaterialExpressionNamedRerouteUsage::CompilePreview(FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18399–18413

```
18401 Объявляет — int32 ResultCodeChunk = Compile(Compiler, OutputIndex);
18403 Если (IsDeclarationValid())
18405   Объявляет — FExpressionInput Input = Declaration->TraceInputsToRealInput();
18406   Если (Input.Expression && Input.Expression->IsResultSubstrateMaterial(Input.OutputIndex))
18408     Записывает в ResultCodeChunk значение Compiler->SubstrateCompilePreview(ResultCodeChunk)
18412 Возвращает ResultCodeChunk
```

<a id="sym-1335639"></a>

## UMaterialExpressionNamedRerouteUsage::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18415 · function

```
void UMaterialExpressionNamedRerouteUsage::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18415–18418

```
18417 Вызывает OutCaptions.Add(IsDeclarationValid() ? Declaration->Name.ToString() : TEXT("Invalid named reroute"))
```

<a id="sym-1335640"></a>

## UMaterialExpressionNamedRerouteUsage::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18420 · function

```
EMaterialValueType UMaterialExpressionNamedRerouteUsage::GetOutputValueType(int32 OutputIndex)
```

AST · строки 18420–18430

```
18422 Если (IsDeclarationValid())
18424   Возвращает Declaration->GetInputValueType(OutputIndex)
18426 Иначе
18428   Возвращает Super::GetOutputValueType(OutputIndex)
```

<a id="sym-1335641"></a>

## UMaterialExpressionNamedRerouteUsage::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18432 · function

```
bool UMaterialExpressionNamedRerouteUsage::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 18432–18439

```
18434 Если (IsDeclarationValid())
18436   Возвращает Declaration->MatchesSearchQuery(SearchQuery)
18438 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335642"></a>

## UMaterialExpressionNamedRerouteUsage::PostCopyNode

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18441 · function

```
void UMaterialExpressionNamedRerouteUsage::PostCopyNode(const TArray<UMaterialExpression * > & CopiedExpressions)
```

AST · строки 18441–18461

```
18443 Вызывает Super::PostCopyNode(CopiedExpressions)
18446 Записывает в Declaration значение FindDeclarationInArray(DeclarationGuid, CopiedExpressions)
18447 Если (!Declaration)
18450   Записывает в Declaration значение FindDeclarationInMaterial(DeclarationGuid)
18454 Если (Declaration)
18456   Записывает в DeclarationGuid значение Declaration->VariableGuid
18460 Вызывает MarkPackageDirty()
```

<a id="sym-1335643"></a>

## UMaterialExpressionNamedRerouteUsage::GetRerouteInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18464 · function

```
bool UMaterialExpressionNamedRerouteUsage::GetRerouteInput(FExpressionInput & OutInput) const
```

AST · строки 18464–18476

```
18466 Если (IsDeclarationValid())
18469   Записывает в OutInput значение Declaration->Input
18470   Возвращает true
18472 Иначе
18474   Возвращает false
```

<a id="sym-1335644"></a>

## UMaterialExpressionRotateAboutAxis::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18479 · function

```
int32 UMaterialExpressionRotateAboutAxis::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18479–18509

```
18481 Если (!NormalizedRotationAxis.GetTracedInput().Expression)
18483   Возвращает Compiler->Errorf(TEXT("Missing RotateAboutAxis input NormalizedRotationAxis"))
18485 Иначе
18485   Если (!RotationAngle.GetTracedInput().Expression)
18487     Возвращает Compiler->Errorf(TEXT("Missing RotateAboutAxis input RotationAngle"))
18489   Иначе
18489     Если (!PivotPoint.GetTracedInput().Expression)
18491       Возвращает Compiler->Errorf(TEXT("Missing RotateAboutAxis input PivotPoint"))
18493     Иначе
18493       Если (!Position.GetTracedInput().Expression)
18495         Возвращает Compiler->Errorf(TEXT("Missing RotateAboutAxis input Position"))
18497       Иначе
18499         Объявляет — const int32 AngleIndex = Compiler->Mul(RotationAngle.Compile(Compiler), Compiler->Constant(2.0f * (float)UE_PI / Period));
18500         Объявляет — const int32 RotationIndex = Compiler->AppendVector( Compiler->ForceCast(NormalizedRotationAxis.Compile(Compiler), MCT_Float3), Compiler->ForceCast(AngleIndex, MCT_Float1));
18504         Возвращает Compiler->RotateAboutAxis( RotationIndex, PivotPoint.Compile(Compiler), Position.Compile(Compiler))
```

<a id="sym-1335645"></a>

## UMaterialExpressionRotateAboutAxis::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18511 · function

```
void UMaterialExpressionRotateAboutAxis::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18511–18514

```
18513 Вызывает OutCaptions.Add(TEXT("RotateAboutAxis"))
```

<a id="sym-1335646"></a>

## CompileHelperLength

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18522 · function

```
int32 CompileHelperLength(FMaterialCompiler * Compiler,int32 A,int32 B)
```

AST · строки 18522–18531

```
18524 Объявляет — int32 Delta = Compiler->Sub(A, B);
18525 Если (Compiler->GetType(A) == MCT_Float && Compiler->GetType(B) == MCT_Float)
18528   Возвращает Compiler->Abs(Delta)
18530 Возвращает Compiler->Length(Delta)
```

<a id="sym-1335647"></a>

## UMaterialExpressionSphereMask::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18538 · function

```
int32 UMaterialExpressionSphereMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18538–18590

```
18540 Если (!A.GetTracedInput().Expression)
18542   Возвращает Compiler->Errorf(TEXT("Missing input A"))
18544 Иначе
18544   Если (!B.GetTracedInput().Expression)
18546     Возвращает Compiler->Errorf(TEXT("Missing input B"))
18548   Иначе
18550     Объявляет — int32 Arg1 = A.Compile(Compiler);
18551     Объявляет — int32 Arg2 = B.Compile(Compiler);
18552     Объявляет — int32 Distance = CompileHelperLength(Compiler, Arg1, Arg2);
18554     Объявляет — int32 ArgInvRadius;
18555     Если (Radius.GetTracedInput().Expression)
18558       Записывает в ArgInvRadius значение Compiler->Div(Compiler->Constant(1.0f), Compiler->Max(Compiler->Constant(0.00001f), Radius.Compile(Compiler)))
18560     Иначе
18563       Записывает в ArgInvRadius значение Compiler->Constant(1.0f / FMath::Max(0.00001f, AttenuationRadius))
18566     Объявляет — int32 NormalizeDistance = Compiler->Mul(Distance, ArgInvRadius);
18568     Объявляет — int32 ArgInvHardness;
18569     Если (Hardness.GetTracedInput().Expression)
18571       Объявляет — int32 Softness = Compiler->Sub(Compiler->Constant(1.0f), Hardness.Compile(Compiler));
18574       Записывает в ArgInvHardness значение Compiler->Div(Compiler->Constant(1.0f), Compiler->Max(Softness, Compiler->Constant(0.00001f)))
18576     Иначе
18580       Объявляет — float InvHardness = 1.0f / FMath::Max(1.0f - HardnessPercent * 0.01f, 0.00001f);
18583       Записывает в ArgInvHardness значение Compiler->Constant(InvHardness)
18586     Объявляет — int32 NegNormalizedDistance = Compiler->Sub(Compiler->Constant(1.0f), NormalizeDistance);
18587     Объявляет — int32 MaskUnclamped = Compiler->Mul(NegNormalizedDistance, ArgInvHardness);
18588     Возвращает Compiler->Saturate(MaskUnclamped)
```

<a id="sym-1335648"></a>

## UMaterialExpressionSphereMask::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18592 · function

```
void UMaterialExpressionSphereMask::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18592–18595

```
18594 Вызывает OutCaptions.Add(TEXT("SphereMask"))
```

<a id="sym-1335649"></a>

## UMaterialExpressionSobol::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18601 · function

```
int32 UMaterialExpressionSobol::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18601–18607

```
18603 Объявляет — int32 CellInput = Cell.GetTracedInput().Expression ? Cell.Compile(Compiler) : Compiler->Constant2(0.f, 0.f);
18604 Объявляет — int32 IndexInput = Index.GetTracedInput().Expression ? Index.Compile(Compiler) : Compiler->Constant(ConstIndex);
18605 Объявляет — int32 SeedInput = Seed.GetTracedInput().Expression ? Seed.Compile(Compiler) : Compiler->Constant2(ConstSeed.X, ConstSeed.Y);
18606 Возвращает Compiler->Sobol(CellInput, IndexInput, SeedInput)
```

<a id="sym-1335650"></a>

## UMaterialExpressionSobol::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18609 · function

```
void UMaterialExpressionSobol::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18609–18612

```
18611 Вызывает OutCaptions.Add(TEXT("Sobol"))
```

<a id="sym-1335651"></a>

## UMaterialExpressionTemporalSobol::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18618 · function

```
int32 UMaterialExpressionTemporalSobol::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18618–18623

```
18620 Объявляет — int32 IndexInput = Index.GetTracedInput().Expression ? Index.Compile(Compiler) : Compiler->Constant(ConstIndex);
18621 Объявляет — int32 SeedInput = Seed.GetTracedInput().Expression ? Seed.Compile(Compiler) : Compiler->Constant2(ConstSeed.X, ConstSeed.Y);
18622 Возвращает Compiler->TemporalSobol(IndexInput, SeedInput)
```

<a id="sym-1335652"></a>

## UMaterialExpressionTemporalSobol::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18625 · function

```
void UMaterialExpressionTemporalSobol::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18625–18628

```
18627 Вызывает OutCaptions.Add(TEXT("Temporal Sobol"))
```

<a id="sym-1335653"></a>

## UMaterialExpressionNaniteReplace::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18635 · function

```
int32 UMaterialExpressionNaniteReplace::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18635–18651

```
18637 Если (!Default.GetTracedInput().Expression)
18639   Возвращает Compiler->Errorf(TEXT("Missing input Default"))
18641 Иначе
18641   Если (!Nanite.GetTracedInput().Expression)
18643     Возвращает Compiler->Errorf(TEXT("Missing input Nanite"))
18645   Иначе
18647     Объявляет — const int32 Arg1 = Default.Compile(Compiler);
18648     Объявляет — const int32 Arg2 = FDataDrivenShaderPlatformInfo::GetSupportsNanite(Compiler->GetShaderPlatform()) ? Nanite.Compile(Compiler) : Arg1;
18649     Возвращает Compiler->NaniteReplace(Arg1, Arg2)
```

<a id="sym-1335654"></a>

## UMaterialExpressionNaniteReplace::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18653 · function

```
void UMaterialExpressionNaniteReplace::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18653–18656

```
18655 Вызывает OutCaptions.Add(TEXT("Nanite Pass Switch"))
```

<a id="sym-1335655"></a>

## UMaterialExpressionNaniteReplace::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18658 · function

```
void UMaterialExpressionNaniteReplace::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 18658–18661

```
18660 Вызывает ConvertToMultilineToolTip(TEXT("Allows material to define specialized behavior when being rendered with Nanite."), 40, OutToolTip)
```

<a id="sym-1335656"></a>

## UMaterialExpressionMaterialCache::UMaterialExpressionMaterialCache

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18667 · function

```
UMaterialExpressionMaterialCache::UMaterialExpressionMaterialCache(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18667–18675

```
18668 Инициализирует — : Super(ObjectInitializer)
18670 Ветка препроцессора — #if WITH_EDITOR
18671   Записывает в bShowOutputNameOnPin значение true
18672   Записывает в bShowMaskColorsOnPin значение false
18673   Вызывает ConstructFromTag()
```

<a id="sym-1335657"></a>

## UMaterialExpressionMaterialCache::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18678 · function

```
int32 UMaterialExpressionMaterialCache::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18678–18754

```
18680 Если (!Outputs.IsValidIndex(OutputIndex))
18682   Возвращает CompilerError(Compiler, TEXT("Invalid Output Index"))
18686 Если (TagLayout.Layers.IsEmpty())
18688   Возвращает CompilerError(Compiler, TEXT("Invalid Tag Definition"))
18692 Если (Compiler->GetTopCustomOutput() == this)
18696   Если (bIsSample || OutputIndex != 0)
18698     Возвращает INDEX_NONE
18701   Объявляет — int32 AttributeSet = Compiler->DefaultMaterialCacheAttribute(TagLayout);
18703   Цикл — for (int32 i = 0; i < Attributes.Num(); i++)
18705     Объявляет — FMaterialExpressionMaterialCacheAttribute& Attribute = Attributes[i];
18708     Если (!Attribute.Input.GetTracedInput().Expression)
18710       Вызывает UE_LOGF(LogMaterial, Warning, "Material Cache expression with unbound inputs in '%ls', consider a minimal tag.", Material ? *(Material->GetName()) : TEXT("Unknown"))
18711       Переходит к следующей итерации — continue;
18714     Объявляет — int32 AttributeIndex = Attribute.Input.Compile(Compiler);
18717     Если (AttributeIndex == INDEX_NONE)
18719       Возвращает Compiler->Errorf(TEXT("Failed to compile attribute '%s"), *Attribute.Decoration)
18722     Записывает в AttributeIndex значение Compiler->ForceCast(AttributeIndex, static_cast<EMaterialValueType>(Attribute.ValueType))
18724     Вызывает Compiler->SetMaterialCacheAttribute(TagLayout, AttributeSet, GetPackedAttributeIndex(TagAttributes[i]), AttributeIndex)
18728   Возвращает Compiler->MaterialCacheOutput(this, TagLayout, AttributeSet)
18732 Объявляет — int32 PrimitiveIDIndex = Primitive.IsConnected() ? Primitive.Compile(Compiler) : INDEX_NONE;
18735 Объявляет — int32 UVIndex = INDEX_NONE;
18736 Если (UV.IsConnected())
18738   Записывает в UVIndex значение UV.Compile(Compiler)
18740 Иначе
18742   Записывает в UVIndex значение Compiler->TextureCoordinate(0, false, false)
18746 Объявляет — int32 AttributeIndex = Compiler->SampleMaterialCache(TagLayout, PrimitiveIDIndex, UVIndex);
18747 Если (AttributeIndex == INDEX_NONE)
18749   Возвращает Compiler->Errorf(TEXT("Failed to sample"))
18753 Возвращает Compiler->GetMaterialCacheAttribute(TagLayout, AttributeIndex, GetPackedAttributeIndex(TagAttributes[OutputIndex]))
```

<a id="sym-1335658"></a>

## UMaterialExpressionMaterialCache::ConstructFromTag

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18756 · function

```
void UMaterialExpressionMaterialCache::ConstructFromTag()
```

AST · строки 18756–18770

```
18758 Вызывает Attributes.Reset()
18759 Вызывает ConstructLayout()
18762 Перебор — for (EMaterialCacheAttribute Attribute : TagAttributes)
18764   Объявляет — FMaterialExpressionMaterialCacheAttribute ExpressionAttribute;
18765   Записывает в ExpressionAttribute.Decoration значение GetMaterialCacheAttributeDecoration(Attribute)
18766   Записывает в ExpressionAttribute.ValueType значение static_cast<uint8>(GetMaterialCacheAttributeValueType(Attribute))
18767   Записывает в ExpressionAttribute.Input.InputName значение *ExpressionAttribute.Decoration
18768   Вызывает Attributes.Add(ExpressionAttribute)
```

<a id="sym-1335659"></a>

## UMaterialExpressionMaterialCache::ConstructLayout

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18772 · function

```
void UMaterialExpressionMaterialCache::ConstructLayout()
```

AST · строки 18772–18788

```
18775 Если (Tag)
18777   Записывает в TagAttributes значение Tag->Attributes
18778   Записывает в TagLayout значение Tag->GetRuntimeLayout()
18780 Иначе
18782   Записывает в TagAttributes значение TArrayView<EMaterialCacheAttribute>(DefaultMaterialCacheAttributes)
18783   Записывает в TagLayout.Guid значение FGuid()
18784   Вызывает TagLayout.Layers.Reset()
18786   Вызывает PackMaterialCacheAttributeLayers(DefaultMaterialCacheAttributes, TagLayout.Layers)
```

<a id="sym-1335660"></a>

## UMaterialExpressionMaterialCache::ConstructOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18790 · function

```
void UMaterialExpressionMaterialCache::ConstructOutputs()
```

AST · строки 18790–18807

```
18792 Вызывает Outputs.Reset()
18794 Перебор — for (EMaterialCacheAttribute Attribute : TagAttributes)
18796   Объявляет — const uint8 ComponentCount = GetMaterialCacheAttributeComponentCount(Attribute, false);
18798   Вызывает Outputs.Add(FExpressionOutput( *GetMaterialCacheAttributeDecoration(Attribute), 1, ComponentCount > 0, //-V547 ComponentCount > 1, ComponentCount > 2, ComponentCount > 3 //-V547 ))
```

<a id="sym-1335661"></a>

## UMaterialExpressionMaterialCache::GetOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18809 · function

```
TArray<FExpressionOutput> & UMaterialExpressionMaterialCache::GetOutputs()
```

Границы Ctags · строки 18809–18813

```
18811 Вызывает ConstructOutputs()
18812 Возвращает Outputs
```

<a id="sym-1335662"></a>

## UMaterialExpressionMaterialCache::AllowMultipleCustomOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18815 · function

```
bool UMaterialExpressionMaterialCache::AllowMultipleCustomOutputs()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18815–18818

```
18817 Возвращает true
```

<a id="sym-1335663"></a>

## UMaterialExpressionMaterialCache::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18820 · function

```
void UMaterialExpressionMaterialCache::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18820–18843

```
18822 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
18824 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Tag))
18826   Вызывает ConstructFromTag()
18828   Если (GraphNode)
18830     Вызывает GraphNode->ReconstructNode()
18834 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, bIsSample))
18836   Если (GraphNode)
18838     Вызывает GraphNode->ReconstructNode()
18842 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335664"></a>

## UMaterialExpressionMaterialCache::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18845 · function

```
void UMaterialExpressionMaterialCache::PostLoad()
```

AST · строки 18845–18849

```
18847 Вызывает Super::PostLoad()
18848 Вызывает ConstructLayout()
```

<a id="sym-1335665"></a>

## UMaterialExpressionMaterialCache::GetPackedAttributeIndex

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18851 · function

```
uint32 UMaterialExpressionMaterialCache::GetPackedAttributeIndex(EMaterialCacheAttribute Attribute)
```

AST · строки 18851–18870

```
18853 Объявляет — uint32_t AttributeIndex = 0;
18855 Перебор — for (const FMaterialCacheLayer& Layer : TagLayout.Layers)
18857   Перебор — for (EMaterialCacheAttribute PackedAttribute : Layer.Attributes)
18859     Если (PackedAttribute == Attribute)
18861       Возвращает AttributeIndex
18864     Операция — AttributeIndex++
18868 Вызывает checkf(false, TEXT("Invalid attribute index"))
18869 Возвращает 0
```

<a id="sym-1335666"></a>

## UMaterialExpressionMaterialCache::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18872 · function

```
void UMaterialExpressionMaterialCache::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 18872–18875

```
18874 Вызывает OutCaptions.Add(TEXT("Material Cache Value"))
```

<a id="sym-1335667"></a>

## UMaterialExpressionMaterialCache::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18877 · function

```
void UMaterialExpressionMaterialCache::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 18877–18880

```
18879 Вызывает ConvertToMultilineToolTip(TEXT("Evaluate an expression in cache-space, subsequent (base pass, shadow, etc.) fetches are a virtual sample"), 40, OutToolTip)
```

<a id="sym-1335668"></a>

## UMaterialExpressionMaterialCache::GetShaderFrequency

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18882 · function

```
EShaderFrequency UMaterialExpressionMaterialCache::GetShaderFrequency(uint32 OutputIndex)
```

AST · строки 18882–18885

```
18884 Возвращает SF_Pixel
```

<a id="sym-1335669"></a>

## UMaterialExpressionMaterialCache::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18887 · function

```
EMaterialValueType UMaterialExpressionMaterialCache::GetInputValueType(int32 InputIndex)
```

AST · строки 18887–18908

```
18889 Если (bIsSample)
18891   Выбор ветви — switch (InputIndex)
18893     Ветка default
18894       Возвращает MCT_Unknown
18895     Ветка 0
18896       Возвращает MCT_UInt
18897     Ветка 1
18898       Возвращает MCT_Float2
18902 Если (Attributes.IsValidIndex(InputIndex))
18904   Возвращает static_cast<EMaterialValueType>(Attributes[InputIndex].ValueType)
18907 Возвращает MCT_Unknown
```

<a id="sym-1335670"></a>

## UMaterialExpressionMaterialCache::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18910 · function

```
EMaterialValueType UMaterialExpressionMaterialCache::GetOutputValueType(int32 OutputIndex)
```

AST · строки 18910–18918

```
18912 Если (!Attributes.IsValidIndex(OutputIndex))
18914   Возвращает MCT_Unknown
18917 Возвращает static_cast<EMaterialValueType>(Attributes[OutputIndex].ValueType)
```

<a id="sym-1335671"></a>

## UMaterialExpressionMaterialCache::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18920 · function

```
FExpressionInput * UMaterialExpressionMaterialCache::GetInput(int32 InputIndex)
```

AST · строки 18920–18941

```
18922 Если (bIsSample)
18924   Выбор ветви — switch (InputIndex)
18926     Ветка default
18927       Возвращает nullptr
18928     Ветка 0
18929       Возвращает &Primitive
18930     Ветка 1
18931       Возвращает &UV
18935 Если (Attributes.IsValidIndex(InputIndex))
18937   Возвращает &Attributes[InputIndex].Input
18940 Возвращает nullptr
```

<a id="sym-1335672"></a>

## UMaterialExpressionMaterialCache::IsInputConnectionRequired

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18943 · function

```
bool UMaterialExpressionMaterialCache::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18943–18946

```
18945 Возвращает false
```

<a id="sym-1335673"></a>

## UMaterialExpressionMaterialCache::IsResultMaterialAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18948 · function

```
bool UMaterialExpressionMaterialCache::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18948–18951

```
18950 Возвращает false
```

<a id="sym-1335674"></a>

## UMaterialExpressionMaterialCache::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18953 · function

```
FName UMaterialExpressionMaterialCache::GetInputName(int32 InputIndex) const
```

AST · строки 18953–18974

```
18955 Если (bIsSample)
18957   Выбор ветви — switch (InputIndex)
18959     Ветка default
18960       Возвращает NAME_None
18961     Ветка 0
18962       Возвращает TEXT("Primitive")
18963     Ветка 1
18964       Возвращает TEXT("UV")
18968 Если (Attributes.IsValidIndex(InputIndex))
18970   Возвращает *Attributes[InputIndex].Decoration
18973 Возвращает NAME_None
```

<a id="sym-1335675"></a>

## UMaterialExpressionMaterialCache::GetMaxOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18976 · function

```
int32 UMaterialExpressionMaterialCache::GetMaxOutputs() const
```

Возвращает результат Outputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18976–18979

```
18978 Возвращает Outputs.Num()
```

<a id="sym-1335676"></a>

## UMaterialExpressionMaterialCache::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18981 · function

```
int32 UMaterialExpressionMaterialCache::GetNumOutputs() const
```

Возвращает результат Outputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18981–18984

```
18983 Возвращает Outputs.Num()
```

<a id="sym-1335677"></a>

## UMaterialExpressionBlackBody::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 18991 · function

```
int32 UMaterialExpressionBlackBody::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 18991–19006

```
18993 Объявляет — int32 TempInput = INDEX_NONE;
18995 Если ( Temp.GetTracedInput().Expression )
18997   Записывает в TempInput значение Temp.Compile(Compiler)
19000 Если ( TempInput == INDEX_NONE )
19002   Возвращает INDEX_NONE
19005 Возвращает Compiler->BlackBody( TempInput )
```

<a id="sym-1335678"></a>

## UMaterialExpressionBlackBody::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19008 · function

```
void UMaterialExpressionBlackBody::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19008–19011

```
19010 Вызывает OutCaptions.Add(TEXT("BlackBody"))
```

<a id="sym-1335679"></a>

## UMaterialExpressionDistanceToNearestSurface::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19018 · function

```
FName UMaterialExpressionDistanceToNearestSurface::GetInputName(int32 InputIndex) const
```

AST · строки 19018–19026

```
19020 Если (GetInput(InputIndex) == &Position)
19022   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
19025 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335680"></a>

## UMaterialExpressionDistanceToNearestSurface::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19028 · function

```
void UMaterialExpressionDistanceToNearestSurface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19028–19040

```
19030 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
19031 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
19033   Если (GraphNode)
19035     Вызывает GraphNode->ReconstructNode()
19039 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335681"></a>

## UMaterialExpressionDistanceToNearestSurface::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19042 · function

```
int32 UMaterialExpressionDistanceToNearestSurface::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19042–19056

```
19044 Объявляет — int32 PositionArg = INDEX_NONE;
19046 Если (Position.GetTracedInput().Expression)
19048   Записывает в PositionArg значение Position.Compile(Compiler)
19050 Иначе
19052   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19055 Возвращает Compiler->DistanceToNearestSurface(PositionArg, WorldPositionOriginType)
```

<a id="sym-1335682"></a>

## UMaterialExpressionDistanceToNearestSurface::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19058 · function

```
void UMaterialExpressionDistanceToNearestSurface::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19058–19061

```
19060 Вызывает OutCaptions.Add(TEXT("DistanceToNearestSurface"))
```

<a id="sym-1335683"></a>

## UMaterialExpressionDistanceFieldGradient::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19068 · function

```
FName UMaterialExpressionDistanceFieldGradient::GetInputName(int32 InputIndex) const
```

AST · строки 19068–19076

```
19070 Если (GetInput(InputIndex) == &Position)
19072   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
19075 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335684"></a>

## UMaterialExpressionDistanceFieldGradient::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19078 · function

```
void UMaterialExpressionDistanceFieldGradient::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19078–19090

```
19080 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
19081 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
19083   Если (GraphNode)
19085     Вызывает GraphNode->ReconstructNode()
19089 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335685"></a>

## UMaterialExpressionDistanceFieldGradient::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19092 · function

```
int32 UMaterialExpressionDistanceFieldGradient::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19092–19106

```
19094 Объявляет — int32 PositionArg = INDEX_NONE;
19096 Если (Position.GetTracedInput().Expression)
19098   Записывает в PositionArg значение Position.Compile(Compiler)
19100 Иначе
19102   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19105 Возвращает Compiler->DistanceFieldGradient(PositionArg, WorldPositionOriginType)
```

<a id="sym-1335686"></a>

## UMaterialExpressionDistanceFieldGradient::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19108 · function

```
void UMaterialExpressionDistanceFieldGradient::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19108–19111

```
19110 Вызывает OutCaptions.Add(TEXT("DistanceFieldGradient"))
```

<a id="sym-1335687"></a>

## UMaterialExpressionDistanceFieldApproxAO::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19117 · function

```
FName UMaterialExpressionDistanceFieldApproxAO::GetInputName(int32 InputIndex) const
```

AST · строки 19117–19125

```
19119 Если (GetInput(InputIndex) == &Position)
19121   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
19124 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335688"></a>

## UMaterialExpressionDistanceFieldApproxAO::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19127 · function

```
void UMaterialExpressionDistanceFieldApproxAO::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19127–19139

```
19129 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
19130 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
19132   Если (GraphNode)
19134     Вызывает GraphNode->ReconstructNode()
19138 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335689"></a>

## UMaterialExpressionDistanceFieldApproxAO::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19141 · function

```
int32 UMaterialExpressionDistanceFieldApproxAO::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19141–19169

```
19143 Объявляет — int32 PositionArg = INDEX_NONE;
19145 Если (Position.GetTracedInput().Expression)
19147   Записывает в PositionArg значение Position.Compile(Compiler)
19149 Иначе
19151   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19154 Объявляет — int32 NormalArg = INDEX_NONE;
19156 Если (Normal.GetTracedInput().Expression)
19158   Записывает в NormalArg значение Normal.Compile(Compiler)
19160 Иначе
19162   Записывает в NormalArg значение Compiler->VertexNormal()
19165 Объявляет — int32 BaseDistanceArg = BaseDistance.GetTracedInput().Expression ? BaseDistance.Compile(Compiler) : Compiler->Constant(BaseDistanceDefault);
19166 Объявляет — int32 RadiusArg = Radius.GetTracedInput().Expression ? Radius.Compile(Compiler) : Compiler->Constant(RadiusDefault);
19168 Возвращает Compiler->DistanceFieldApproxAO(PositionArg, WorldPositionOriginType, NormalArg, BaseDistanceArg, RadiusArg, NumSteps, StepScaleDefault)
```

<a id="sym-1335690"></a>

## UMaterialExpressionDistanceFieldApproxAO::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19171 · function

```
void UMaterialExpressionDistanceFieldApproxAO::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19171–19174

```
19173 Вызывает OutCaptions.Add(TEXT("DistanceFieldApproxAO"))
```

<a id="sym-1335691"></a>

## UMaterialExpressionSamplePhysicsVectorField::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19181 · function

```
FName UMaterialExpressionSamplePhysicsVectorField::GetInputName(int32 InputIndex) const
```

AST · строки 19181–19189

```
19183 Если (GetInput(InputIndex) == &WorldPosition)
19185   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
19188 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335692"></a>

## UMaterialExpressionSamplePhysicsVectorField::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19191 · function

```
void UMaterialExpressionSamplePhysicsVectorField::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19191–19203

```
19193 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
19194 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
19196   Если (GraphNode)
19198     Вызывает GraphNode->ReconstructNode()
19202 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335693"></a>

## UMaterialExpressionSamplePhysicsVectorField::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19205 · function

```
int32 UMaterialExpressionSamplePhysicsVectorField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19205–19219

```
19207 Объявляет — int32 PositionArg = INDEX_NONE;
19209 Если (WorldPosition.GetTracedInput().Expression)
19211   Записывает в PositionArg значение WorldPosition.Compile(Compiler)
19213 Иначе
19215   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19218 Возвращает Compiler->ProcessPhysicsField(PositionArg, WorldPositionOriginType, EFieldOutputType::Field_Output_Vector, static_cast<uint8>(FieldTarget), true)
```

<a id="sym-1335694"></a>

## UMaterialExpressionSamplePhysicsVectorField::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19221 · function

```
void UMaterialExpressionSamplePhysicsVectorField::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19221–19224

```
19223 Вызывает OutCaptions.Add(TEXT("SamplePhysicsVectorField"))
```

<a id="sym-1335695"></a>

## UMaterialExpressionEvalPhysicsVectorField::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19230 · function

```
int32 UMaterialExpressionEvalPhysicsVectorField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19230–19244

```
19232 Объявляет — int32 PositionArg = INDEX_NONE;
19234 Если (WorldPosition.GetTracedInput().Expression)
19236   Записывает в PositionArg значение WorldPosition.Compile(Compiler)
19238 Иначе
19240   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19243 Возвращает Compiler->ProcessPhysicsField(PositionArg, WorldPositionOriginType, EFieldOutputType::Field_Output_Vector, static_cast<uint8>(FieldTarget), false)
```

<a id="sym-1335696"></a>

## UMaterialExpressionEvalPhysicsVectorField::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19246 · function

```
void UMaterialExpressionEvalPhysicsVectorField::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19246–19249

```
19248 Вызывает OutCaptions.Add(TEXT("EvalPhysicsVectorField"))
```

<a id="sym-1335697"></a>

## UMaterialExpressionSamplePhysicsScalarField::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19255 · function

```
FName UMaterialExpressionSamplePhysicsScalarField::GetInputName(int32 InputIndex) const
```

AST · строки 19255–19263

```
19257 Если (GetInput(InputIndex) == &WorldPosition)
19259   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
19262 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335698"></a>

## UMaterialExpressionSamplePhysicsScalarField::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19265 · function

```
void UMaterialExpressionSamplePhysicsScalarField::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19265–19277

```
19267 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
19268 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
19270   Если (GraphNode)
19272     Вызывает GraphNode->ReconstructNode()
19276 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335699"></a>

## UMaterialExpressionSamplePhysicsScalarField::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19279 · function

```
int32 UMaterialExpressionSamplePhysicsScalarField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19279–19293

```
19281 Объявляет — int32 PositionArg = INDEX_NONE;
19283 Если (WorldPosition.GetTracedInput().Expression)
19285   Записывает в PositionArg значение WorldPosition.Compile(Compiler)
19287 Иначе
19289   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19292 Возвращает Compiler->ProcessPhysicsField(PositionArg, WorldPositionOriginType, EFieldOutputType::Field_Output_Scalar, static_cast<uint8>(FieldTarget), true)
```

<a id="sym-1335700"></a>

## UMaterialExpressionSamplePhysicsScalarField::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19295 · function

```
void UMaterialExpressionSamplePhysicsScalarField::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19295–19298

```
19297 Вызывает OutCaptions.Add(TEXT("SamplePhysicsScalarField"))
```

<a id="sym-1335701"></a>

## UMaterialExpressionEvalPhysicsScalarField::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19304 · function

```
int32 UMaterialExpressionEvalPhysicsScalarField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19304–19318

```
19306 Объявляет — int32 PositionArg = INDEX_NONE;
19308 Если (WorldPosition.GetTracedInput().Expression)
19310   Записывает в PositionArg значение WorldPosition.Compile(Compiler)
19312 Иначе
19314   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19317 Возвращает Compiler->ProcessPhysicsField(PositionArg, WorldPositionOriginType, EFieldOutputType::Field_Output_Scalar, static_cast<uint8>(FieldTarget), false)
```

<a id="sym-1335702"></a>

## UMaterialExpressionEvalPhysicsScalarField::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19320 · function

```
void UMaterialExpressionEvalPhysicsScalarField::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19320–19323

```
19322 Вызывает OutCaptions.Add(TEXT("EvalPhysicsScalarField"))
```

<a id="sym-1335703"></a>

## UMaterialExpressionSamplePhysicsIntegerField::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19329 · function

```
FName UMaterialExpressionSamplePhysicsIntegerField::GetInputName(int32 InputIndex) const
```

AST · строки 19329–19337

```
19331 Если (GetInput(InputIndex) == &WorldPosition)
19333   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
19336 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335704"></a>

## UMaterialExpressionSamplePhysicsIntegerField::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19339 · function

```
void UMaterialExpressionSamplePhysicsIntegerField::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19339–19351

```
19341 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
19342 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
19344   Если (GraphNode)
19346     Вызывает GraphNode->ReconstructNode()
19350 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335705"></a>

## UMaterialExpressionSamplePhysicsIntegerField::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19353 · function

```
int32 UMaterialExpressionSamplePhysicsIntegerField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19353–19367

```
19355 Объявляет — int32 PositionArg = INDEX_NONE;
19357 Если (WorldPosition.GetTracedInput().Expression)
19359   Записывает в PositionArg значение WorldPosition.Compile(Compiler)
19361 Иначе
19363   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19366 Возвращает Compiler->ProcessPhysicsField(PositionArg, WorldPositionOriginType, EFieldOutputType::Field_Output_Integer, static_cast<uint8>(FieldTarget), true)
```

<a id="sym-1335706"></a>

## UMaterialExpressionSamplePhysicsIntegerField::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19369 · function

```
void UMaterialExpressionSamplePhysicsIntegerField::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19369–19372

```
19371 Вызывает OutCaptions.Add(TEXT("SamplePhysicsIntegerField"))
```

<a id="sym-1335707"></a>

## UMaterialExpressionEvalPhysicsIntegerField::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19378 · function

```
int32 UMaterialExpressionEvalPhysicsIntegerField::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19378–19392

```
19380 Объявляет — int32 PositionArg = INDEX_NONE;
19382 Если (WorldPosition.GetTracedInput().Expression)
19384   Записывает в PositionArg значение WorldPosition.Compile(Compiler)
19386 Иначе
19388   Записывает в PositionArg значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
19391 Возвращает Compiler->ProcessPhysicsField(PositionArg, WorldPositionOriginType, EFieldOutputType::Field_Output_Integer, static_cast<uint8>(FieldTarget), false)
```

<a id="sym-1335708"></a>

## UMaterialExpressionEvalPhysicsIntegerField::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19394 · function

```
void UMaterialExpressionEvalPhysicsIntegerField::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19394–19397

```
19396 Вызывает OutCaptions.Add(TEXT("EvalPhysicsIntegerField"))
```

<a id="sym-1335709"></a>

## UMaterialExpressionDistance::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19406 · function

```
int32 UMaterialExpressionDistance::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19406–19422

```
19408 Если (!A.GetTracedInput().Expression)
19410   Возвращает Compiler->Errorf(TEXT("Missing input A"))
19412 Иначе
19412   Если (!B.GetTracedInput().Expression)
19414     Возвращает Compiler->Errorf(TEXT("Missing input B"))
19416   Иначе
19418     Объявляет — int32 Arg1 = A.Compile(Compiler);
19419     Объявляет — int32 Arg2 = B.Compile(Compiler);
19420     Возвращает CompileHelperLength(Compiler, Arg1, Arg2)
```

<a id="sym-1335710"></a>

## UMaterialExpressionDistance::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19424 · function

```
void UMaterialExpressionDistance::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19424–19427

```
19426 Вызывает OutCaptions.Add(TEXT("Distance"))
```

<a id="sym-1335711"></a>

## UMaterialExpressionTwoSidedSign::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19431 · function

```
void UMaterialExpressionTwoSidedSign::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19431–19434

```
19433 Вызывает OutCaptions.Add(TEXT("TwoSidedSign"))
```

<a id="sym-1335712"></a>

## UMaterialExpressionVertexNormalWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19438 · function

```
int32 UMaterialExpressionVertexNormalWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->VertexNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19438–19441

```
19440 Возвращает Compiler->VertexNormal()
```

<a id="sym-1335713"></a>

## UMaterialExpressionVertexNormalWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19443 · function

```
void UMaterialExpressionVertexNormalWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19443–19446

```
19445 Вызывает OutCaptions.Add(TEXT("VertexNormalWS"))
```

<a id="sym-1335714"></a>

## UMaterialExpressionVertexTangentWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19450 · function

```
int32 UMaterialExpressionVertexTangentWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->VertexTangent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19450–19453

```
19452 Возвращает Compiler->VertexTangent()
```

<a id="sym-1335715"></a>

## UMaterialExpressionVertexTangentWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19455 · function

```
void UMaterialExpressionVertexTangentWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19455–19458

```
19457 Вызывает OutCaptions.Add(TEXT("VertexTangentWS"))
```

<a id="sym-1335716"></a>

## UMaterialExpressionPixelNormalWS::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19462 · function

```
int32 UMaterialExpressionPixelNormalWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->PixelNormalWS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19462–19465

```
19464 Возвращает Compiler->PixelNormalWS()
```

<a id="sym-1335717"></a>

## UMaterialExpressionPixelNormalWS::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19467 · function

```
void UMaterialExpressionPixelNormalWS::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19467–19470

```
19469 Вызывает OutCaptions.Add(TEXT("PixelNormalWS"))
```

<a id="sym-1335718"></a>

## UMaterialExpressionPerInstanceRandom::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19477 · function

```
int32 UMaterialExpressionPerInstanceRandom::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->PerInstanceRandom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19477–19480

```
19479 Возвращает Compiler->PerInstanceRandom()
```

<a id="sym-1335719"></a>

## UMaterialExpressionPerInstanceRandom::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19482 · function

```
void UMaterialExpressionPerInstanceRandom::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19482–19485

```
19484 Вызывает OutCaptions.Add(TEXT("PerInstanceRandom"))
```

<a id="sym-1335720"></a>

## UMaterialExpressionPerInstanceFadeAmount::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19492 · function

```
int32 UMaterialExpressionPerInstanceFadeAmount::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->PerInstanceFadeAmount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19492–19495

```
19494 Возвращает Compiler->PerInstanceFadeAmount()
```

<a id="sym-1335721"></a>

## UMaterialExpressionPerInstanceFadeAmount::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19497 · function

```
void UMaterialExpressionPerInstanceFadeAmount::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19497–19500

```
19499 Вызывает OutCaptions.Add(TEXT("PerInstanceFadeAmount"))
```

<a id="sym-1335722"></a>

## UMaterialExpressionPerInstanceCustomData::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19507 · function

```
int32 UMaterialExpressionPerInstanceCustomData::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19507–19511

```
19509 Объявляет — int32 DefaultArgument = DefaultValue.GetTracedInput().Expression ? DefaultValue.Compile(Compiler) : Compiler->Constant(ConstDefaultValue);
19510 Возвращает Compiler->PerInstanceCustomData(DataIndex, DefaultArgument)
```

<a id="sym-1335723"></a>

## UMaterialExpressionPerInstanceCustomData::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19513 · function

```
void UMaterialExpressionPerInstanceCustomData::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19513–19516

```
19515 Вызывает OutCaptions.Add(FString::Printf(TEXT("PerInstanceCustomData[%d]"), DataIndex))
```

<a id="sym-1335724"></a>

## UMaterialExpressionPerInstanceCustomData3Vector::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19524 · function

```
int32 UMaterialExpressionPerInstanceCustomData3Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19524–19528

```
19526 Объявляет — int32 DefaultArgument = DefaultValue.GetTracedInput().Expression ? DefaultValue.Compile(Compiler) : Compiler->Constant3(ConstDefaultValue.R, ConstDefaultValue.G, ConstDefaultValue.B);
19527 Возвращает Compiler->PerInstanceCustomData3Vector(DataIndex, DefaultArgument)
```

<a id="sym-1335725"></a>

## UMaterialExpressionPerInstanceCustomData3Vector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19530 · function

```
void UMaterialExpressionPerInstanceCustomData3Vector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19530–19533

```
19532 Вызывает OutCaptions.Add(FString::Printf(TEXT("PerInstanceCustomData[%d, %d, %d]"), DataIndex, DataIndex + 1, DataIndex + 2))
```

<a id="sym-1335726"></a>

## UMaterialExpressionAntialiasedTextureMask::UMaterialExpressionAntialiasedTextureMask

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19541 · function

```
UMaterialExpressionAntialiasedTextureMask::UMaterialExpressionAntialiasedTextureMask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19541–19565

```
19542 Инициализирует — : Super(ObjectInitializer)
19544 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19546   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> DefaultTexture; FConstructorStatics() : DefaultTexture(TEXT("/Engine/EngineResources/DefaultTexture")) { } }
19554   Объявляет — static FConstructorStatics ConstructorStatics;
19556   Записывает в Texture значение ConstructorStatics.DefaultTexture.Object
19559 Записывает в ParameterName значение NAME_None
19561 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19562   Вызывает Outputs.Reset()
19563   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
```

<a id="sym-1335727"></a>

## UMaterialExpressionAntialiasedTextureMask::UMaterialExpressionAntialiasedTextureMask::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19549 · function

```
UMaterialExpressionAntialiasedTextureMask::UMaterialExpressionAntialiasedTextureMask::FConstructorStatics::FConstructorStatics()
```

AST · строки 19549–19552

```
19550 Инициализирует — : DefaultTexture(TEXT("/Engine/EngineResources/DefaultTexture"))
19551 Пустое тело функции.
```

<a id="sym-1335728"></a>

## UMaterialExpressionAntialiasedTextureMask::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19568 · function

```
int32 UMaterialExpressionAntialiasedTextureMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19568–19606

```
19570 Если (!Texture)
19572   Возвращает Compiler->Errorf(TEXT("UMaterialExpressionAntialiasedTextureMask> Missing input texture"))
19575 Если (Texture->GetMaterialType() == MCT_TextureVirtual)
19577   Возвращает Compiler->Errorf(TEXT("UMaterialExpressionAntialiasedTextureMask> Virtual textures are not supported"))
19580 Объявляет — int32 ArgCoord = Coordinates.Expression ? Coordinates.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false);
19582 Объявляет — FString ErrorMessage;
19583 Если (!TextureIsValid(Texture, ErrorMessage))
19585   Возвращает CompilerError(Compiler, *ErrorMessage)
19588 Объявляет — int32 TextureCodeIndex;
19590 Если (!ParameterName.IsValid() || ParameterName.IsNone())
19592   Записывает в TextureCodeIndex значение Compiler->Texture(Texture, SamplerType)
19594 Иначе
19596   Записывает в TextureCodeIndex значение Compiler->TextureParameter(ParameterName, Texture, SamplerType)
19599 Объявляет — FString SamplerTypeError;
19600 Если (! MaterialExpressionUtils::VerifySamplerType(Compiler->GetShaderPlatform(), Compiler->GetTargetPlatform(), Texture, SamplerType, SamplerTypeError))
19602   Возвращает Compiler->Errorf(TEXT("%s"), *SamplerTypeError)
19605 Возвращает Compiler->AntialiasedTextureMask(TextureCodeIndex,ArgCoord,Threshold,Channel)
```

<a id="sym-1335729"></a>

## UMaterialExpressionAntialiasedTextureMask::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19608 · function

```
void UMaterialExpressionAntialiasedTextureMask::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19608–19612

```
19610 Вызывает OutCaptions.Add(TEXT("AAMasked Param2D"))
19611 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1335730"></a>

## UMaterialExpressionAntialiasedTextureMask::TextureIsValid

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19614 · function

```
bool UMaterialExpressionAntialiasedTextureMask::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

AST · строки 19614–19629

```
19616 Если (!InTexture)
19618   Записывает в OutMessage значение TEXT("Found NULL, requires Texture2D")
19619   Возвращает false
19622 Иначе
19622   Если (!(InTexture->GetMaterialType() & MCT_Texture2D))
19624     Записывает в OutMessage значение FString::Printf(TEXT("Found %s, requires Texture2D"), *InTexture->GetClass()->GetName())
19625     Возвращает false
19628 Возвращает true
```

<a id="sym-1335731"></a>

## UMaterialExpressionAntialiasedTextureMask::SetDefaultTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19631 · function

```
void UMaterialExpressionAntialiasedTextureMask::SetDefaultTexture()
```

AST · строки 19631–19634

```
19633 Записывает в Texture значение LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EngineResources/DefaultTexture.DefaultTexture"), nullptr, LOAD_None, nullptr)
```

<a id="sym-1335732"></a>

## UMaterialExpressionDecalDerivative::UMaterialExpressionDecalDerivative

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19640 · function

```
UMaterialExpressionDecalDerivative::UMaterialExpressionDecalDerivative(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19640–19650

```
19641 Инициализирует — : Super(ObjectInitializer)
19643 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19644   Записывает в bShowOutputNameOnPin значение true
19646   Вызывает Outputs.Reset()
19647   Вызывает Outputs.Add(FExpressionOutput(TEXT("DDX")))
19648   Вызывает Outputs.Add(FExpressionOutput(TEXT("DDY")))
```

<a id="sym-1335733"></a>

## UMaterialExpressionDecalDerivative::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19653 · function

```
int32 UMaterialExpressionDecalDerivative::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->TextureDecalDerivative с аргументами OutputIndex == 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19653–19656

```
19655 Возвращает Compiler->TextureDecalDerivative(OutputIndex == 1)
```

<a id="sym-1335734"></a>

## UMaterialExpressionDecalDerivative::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19658 · function

```
void UMaterialExpressionDecalDerivative::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19658–19661

```
19660 Вызывает OutCaptions.Add(TEXT("Decal Derivative"))
```

<a id="sym-1335735"></a>

## UMaterialExpressionDecalColor::UMaterialExpressionDecalColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19667 · function

```
UMaterialExpressionDecalColor::UMaterialExpressionDecalColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19667–19681

```
19668 Инициализирует — : Super(ObjectInitializer)
19670 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19671   Записывает в bShowOutputNameOnPin значение true
19673   Вызывает Outputs.Reset()
19674   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGB"), 1, 1, 1, 1, 0))
19675   Вызывает Outputs.Add(FExpressionOutput(TEXT("R"), 1, 1, 0, 0, 0))
19676   Вызывает Outputs.Add(FExpressionOutput(TEXT("G"), 1, 0, 1, 0, 0))
19677   Вызывает Outputs.Add(FExpressionOutput(TEXT("B"), 1, 0, 0, 1, 0))
19678   Вызывает Outputs.Add(FExpressionOutput(TEXT("A"), 1, 0, 0, 0, 1))
19679   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
```

<a id="sym-1335736"></a>

## UMaterialExpressionDecalColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19684 · function

```
void UMaterialExpressionDecalColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19684–19687

```
19686 Вызывает OutCaptions.Add(TEXT("Decal Color"))
```

<a id="sym-1335737"></a>

## UMaterialExpressionDecalLifetimeOpacity::UMaterialExpressionDecalLifetimeOpacity

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19693 · function

```
UMaterialExpressionDecalLifetimeOpacity::UMaterialExpressionDecalLifetimeOpacity(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19693–19700

```
19694 Инициализирует — : Super(ObjectInitializer)
19696 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19697   Вызывает Outputs.Reset()
19698   Вызывает Outputs.Add(FExpressionOutput(TEXT("Opacity")))
```

<a id="sym-1335738"></a>

## UMaterialExpressionDecalLifetimeOpacity::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19703 · function

```
void UMaterialExpressionDecalLifetimeOpacity::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19703–19706

```
19705 Вызывает OutCaptions.Add(TEXT("Decal Lifetime Opacity"))
```

<a id="sym-1335739"></a>

## UMaterialExpressionDecalMipmapLevel::UMaterialExpressionDecalMipmapLevel

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19712 · function

```
UMaterialExpressionDecalMipmapLevel::UMaterialExpressionDecalMipmapLevel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19712–19720

```
19713 Инициализирует — : Super(ObjectInitializer) , ConstWidth(256.0f) , ConstHeight(ConstWidth)
19717 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19718   Записывает в bCollapsed значение true
```

<a id="sym-1335740"></a>

## UMaterialExpressionDecalMipmapLevel::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19723 · function

```
int32 UMaterialExpressionDecalMipmapLevel::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19723–19747

```
19725 Если (Material && Material->MaterialDomain != MD_DeferredDecal)
19727   Возвращает CompilerError(Compiler, TEXT("Node only works for the deferred decal material domain."))
19730 Объявляет — int32 TextureSizeInput = INDEX_NONE;
19732 Если (TextureSize.GetTracedInput().Expression)
19734   Записывает в TextureSizeInput значение TextureSize.Compile(Compiler)
19736 Иначе
19738   Записывает в TextureSizeInput значение Compiler->Constant2(ConstWidth, ConstHeight)
19741 Если (TextureSizeInput == INDEX_NONE)
19743   Возвращает INDEX_NONE
19746 Возвращает Compiler->TextureDecalMipmapLevel(TextureSizeInput)
```

<a id="sym-1335741"></a>

## UMaterialExpressionDecalMipmapLevel::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19749 · function

```
void UMaterialExpressionDecalMipmapLevel::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19749–19752

```
19751 Вызывает OutCaptions.Add(TEXT("Decal Mipmap Level"))
```

<a id="sym-1335742"></a>

## UMaterialExpressionDepthFade::UMaterialExpressionDepthFade

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19755 · function

```
UMaterialExpressionDepthFade::UMaterialExpressionDepthFade(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19755–19761

```
19756 Инициализирует — : Super(ObjectInitializer)
19758 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19759   Записывает в bCollapsed значение false
```

<a id="sym-1335743"></a>

## UMaterialExpressionDepthFade::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19764 · function

```
int32 UMaterialExpressionDepthFade::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19764–19786

```
19768 Объявляет — const int32 OpacityIndex = InOpacity.GetTracedInput().Expression ? InOpacity.Compile(Compiler) : Compiler->Constant(OpacityDefault);
19769 Объявляет — const int32 FadeDistanceIndex = Compiler->Max(FadeDistance.GetTracedInput().Expression ? FadeDistance.Compile(Compiler) : Compiler->Constant(FadeDistanceDefault), Compiler->Constant(UE_DELTA));
19771 Объявляет — int32 PixelDepthIndex = -1;
19774 Если (Compiler->GetFeatureLevel() <= ERHIFeatureLevel::ES3_1)
19776   Записывает в PixelDepthIndex значение Compiler->Min(Compiler->PixelDepth(), Compiler->Sub(Compiler->Constant(65500.f), FadeDistanceIndex))
19778 Иначе
19780   Записывает в PixelDepthIndex значение Compiler->PixelDepth()
19783 Объявляет — const int32 FadeIndex = Compiler->Saturate(Compiler->Div(Compiler->Sub(Compiler->SceneDepth(INDEX_NONE, INDEX_NONE, false), PixelDepthIndex), FadeDistanceIndex));
19785 Возвращает Compiler->Mul(OpacityIndex, FadeIndex)
```

<a id="sym-1335744"></a>

## UMaterialExpressionSphericalParticleOpacity::UMaterialExpressionSphericalParticleOpacity

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19792 · function

```
UMaterialExpressionSphericalParticleOpacity::UMaterialExpressionSphericalParticleOpacity(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19792–19798

```
19793 Инициализирует — : Super(ObjectInitializer)
19795 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19796   Записывает в bCollapsed значение false
```

<a id="sym-1335745"></a>

## UMaterialExpressionSphericalParticleOpacity::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19801 · function

```
int32 UMaterialExpressionSphericalParticleOpacity::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19801–19805

```
19803 Объявляет — const int32 DensityIndex = Density.GetTracedInput().Expression ? Density.Compile(Compiler) : Compiler->Constant(ConstantDensity);
19804 Возвращает Compiler->SphericalParticleOpacity(DensityIndex)
```

<a id="sym-1335746"></a>

## UMaterialExpressionDepthOfFieldFunction::UMaterialExpressionDepthOfFieldFunction

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19811 · function

```
UMaterialExpressionDepthOfFieldFunction::UMaterialExpressionDepthOfFieldFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19811–19817

```
19812 Инициализирует — : Super(ObjectInitializer)
19814 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19815   Записывает в bCollapsed значение false
```

<a id="sym-1335747"></a>

## UMaterialExpressionDepthOfFieldFunction::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19820 · function

```
int32 UMaterialExpressionDepthOfFieldFunction::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19820–19841

```
19822 Объявляет — int32 DepthInput;
19824 Если (Depth.GetTracedInput().Expression)
19827   Записывает в DepthInput значение Depth.Compile(Compiler)
19829 Иначе
19832   Записывает в DepthInput значение Compiler->PixelDepth()
19835 Если (DepthInput == INDEX_NONE)
19837   Возвращает INDEX_NONE
19840 Возвращает Compiler->DepthOfFieldFunction(DepthInput, FunctionValue)
```

<a id="sym-1335748"></a>

## UMaterialExpressionDepthOfFieldFunction::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19844 · function

```
void UMaterialExpressionDepthOfFieldFunction::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19844–19847

```
19846 Вызывает OutCaptions.Add(FString("DepthOfFieldFunction"))
```

<a id="sym-1335749"></a>

## UMaterialExpressionPostVolumeUserFlagTest::UMaterialExpressionPostVolumeUserFlagTest

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19853 · function

```
UMaterialExpressionPostVolumeUserFlagTest::UMaterialExpressionPostVolumeUserFlagTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19853–19859

```
19854 Инициализирует — : Super(ObjectInitializer)
19856 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19857   Записывает в bCollapsed значение true
```

<a id="sym-1335750"></a>

## UMaterialExpressionPostVolumeUserFlagTest::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19862 · function

```
int32 UMaterialExpressionPostVolumeUserFlagTest::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19862–19881

```
19864 Объявляет — int32 BitIndexCompiled;
19866 Если (BitIndex.GetTracedInput().Expression)
19868   Записывает в BitIndexCompiled значение BitIndex.Compile(Compiler)
19870 Иначе
19872   Записывает в BitIndexCompiled значение Compiler->Constant((float)ConstBitIndex)
19875 Если (BitIndexCompiled == INDEX_NONE)
19877   Возвращает INDEX_NONE
19880 Возвращает Compiler->PostVolumeUserFlagTestFunction(BitIndexCompiled)
```

<a id="sym-1335751"></a>

## UMaterialExpressionDDX::UMaterialExpressionDDX

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19887 · function

```
UMaterialExpressionDDX::UMaterialExpressionDDX(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19887–19893

```
19888 Инициализирует — : Super(ObjectInitializer)
19890 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19891   Записывает в bCollapsed значение true
```

<a id="sym-1335752"></a>

## UMaterialExpressionDDX::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19896 · function

```
int32 UMaterialExpressionDDX::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19896–19911

```
19898 Объявляет — int32 ValueInput = INDEX_NONE;
19900 Если (Value.GetTracedInput().Expression)
19902   Записывает в ValueInput значение Value.Compile(Compiler)
19905 Если (ValueInput == INDEX_NONE)
19907   Возвращает INDEX_NONE
19910 Возвращает Compiler->DDX(ValueInput)
```

<a id="sym-1335753"></a>

## UMaterialExpressionDDX::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19914 · function

```
void UMaterialExpressionDDX::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19914–19917

```
19916 Вызывает OutCaptions.Add(FString("DDX"))
```

<a id="sym-1335754"></a>

## UMaterialExpressionDDY::UMaterialExpressionDDY

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19923 · function

```
UMaterialExpressionDDY::UMaterialExpressionDDY(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19923–19929

```
19924 Инициализирует — : Super(ObjectInitializer)
19926 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19927   Записывает в bCollapsed значение true
```

<a id="sym-1335755"></a>

## UMaterialExpressionDDY::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19932 · function

```
int32 UMaterialExpressionDDY::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 19932–19947

```
19934 Объявляет — int32 ValueInput = INDEX_NONE;
19936 Если (Value.GetTracedInput().Expression)
19938   Записывает в ValueInput значение Value.Compile(Compiler)
19941 Если (ValueInput == INDEX_NONE)
19943   Возвращает INDEX_NONE
19946 Возвращает Compiler->DDY(ValueInput)
```

<a id="sym-1335756"></a>

## UMaterialExpressionDDY::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19950 · function

```
void UMaterialExpressionDDY::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19950–19953

```
19952 Вызывает OutCaptions.Add(FString("DDY"))
```

<a id="sym-1335757"></a>

## UMaterialExpressionParticleRelativeTime::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19960 · function

```
int32 UMaterialExpressionParticleRelativeTime::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleRelativeTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19960–19963

```
19962 Возвращает Compiler->ParticleRelativeTime()
```

<a id="sym-1335758"></a>

## UMaterialExpressionParticleRelativeTime::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19965 · function

```
void UMaterialExpressionParticleRelativeTime::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19965–19968

```
19967 Вызывает OutCaptions.Add(TEXT("Particle Relative Time"))
```

<a id="sym-1335759"></a>

## UMaterialExpressionParticleMotionBlurFade::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19975 · function

```
int32 UMaterialExpressionParticleMotionBlurFade::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleMotionBlurFade без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19975–19978

```
19977 Возвращает Compiler->ParticleMotionBlurFade()
```

<a id="sym-1335760"></a>

## UMaterialExpressionParticleMotionBlurFade::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19980 · function

```
void UMaterialExpressionParticleMotionBlurFade::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19980–19983

```
19982 Вызывает OutCaptions.Add(TEXT("Particle Motion Blur Fade"))
```

<a id="sym-1335761"></a>

## UMaterialExpressionParticleRandom::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19990 · function

```
int32 UMaterialExpressionParticleRandom::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleRandom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19990–19993

```
19992 Возвращает Compiler->ParticleRandom()
```

<a id="sym-1335762"></a>

## UMaterialExpressionParticleRandom::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 19995 · function

```
void UMaterialExpressionParticleRandom::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 19995–19998

```
19997 Вызывает OutCaptions.Add(TEXT("Particle Random Value"))
```

<a id="sym-1335763"></a>

## UMaterialExpressionParticleDirection::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20005 · function

```
int32 UMaterialExpressionParticleDirection::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleDirection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20005–20008

```
20007 Возвращает Compiler->ParticleDirection()
```

<a id="sym-1335764"></a>

## UMaterialExpressionParticleDirection::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20010 · function

```
void UMaterialExpressionParticleDirection::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20010–20013

```
20012 Вызывает OutCaptions.Add(TEXT("Particle Direction"))
```

<a id="sym-1335765"></a>

## UMaterialExpressionParticleSpeed::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20020 · function

```
int32 UMaterialExpressionParticleSpeed::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20020–20023

```
20022 Возвращает Compiler->ParticleSpeed()
```

<a id="sym-1335766"></a>

## UMaterialExpressionParticleSpeed::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20025 · function

```
void UMaterialExpressionParticleSpeed::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20025–20028

```
20027 Вызывает OutCaptions.Add(TEXT("Particle Speed"))
```

<a id="sym-1335767"></a>

## UMaterialExpressionParticleSize::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20035 · function

```
int32 UMaterialExpressionParticleSize::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20035–20038

```
20037 Возвращает Compiler->ParticleSize()
```

<a id="sym-1335768"></a>

## UMaterialExpressionParticleSize::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20040 · function

```
void UMaterialExpressionParticleSize::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20040–20043

```
20042 Вызывает OutCaptions.Add(TEXT("Particle Size"))
```

<a id="sym-1335769"></a>

## UMaterialExpressionParticleSpriteRotation::UMaterialExpressionParticleSpriteRotation

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20049 · function

```
UMaterialExpressionParticleSpriteRotation::UMaterialExpressionParticleSpriteRotation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20049–20059

```
20050 Инициализирует — : Super(ObjectInitializer)
20052 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20053   Вызывает Outputs.Reset()
20054   Вызывает Outputs.Emplace(TEXT("Rad"), 1, 1, 0, 0, 0)
20055   Вызывает Outputs.Emplace(TEXT("Deg"), 1, 0, 1, 0, 0)
20057   Записывает в bShowOutputNameOnPin значение true
```

<a id="sym-1335770"></a>

## UMaterialExpressionParticleSpriteRotation::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20062 · function

```
int32 UMaterialExpressionParticleSpriteRotation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ParticleSpriteRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20062–20065

```
20064 Возвращает Compiler->ParticleSpriteRotation()
```

<a id="sym-1335771"></a>

## UMaterialExpressionParticleSpriteRotation::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20067 · function

```
void UMaterialExpressionParticleSpriteRotation::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20067–20070

```
20069 Вызывает OutCaptions.Add(TEXT("Particle Sprite Rotation"))
```

<a id="sym-1335772"></a>

## UMaterialExpressionAtmosphericFogColor::UMaterialExpressionAtmosphericFogColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20076 · function

```
UMaterialExpressionAtmosphericFogColor::UMaterialExpressionAtmosphericFogColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20076–20082

```
20077 Инициализирует — : Super(ObjectInitializer)
20079 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20080   Записывает в bCollapsed значение false
```

<a id="sym-1335773"></a>

## UMaterialExpressionAtmosphericFogColor::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20085 · function

```
FName UMaterialExpressionAtmosphericFogColor::GetInputName(int32 InputIndex) const
```

AST · строки 20085–20093

```
20087 Если (GetInput(InputIndex) == &WorldPosition)
20089   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
20092 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335774"></a>

## UMaterialExpressionAtmosphericFogColor::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20095 · function

```
void UMaterialExpressionAtmosphericFogColor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20095–20107

```
20097 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
20098 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
20100   Если (GraphNode)
20102     Вызывает GraphNode->ReconstructNode()
20106 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335775"></a>

## UMaterialExpressionAtmosphericFogColor::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20109 · function

```
int32 UMaterialExpressionAtmosphericFogColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20109–20119

```
20111 Объявляет — int32 WorldPositionInput = INDEX_NONE;
20113 Если ( WorldPosition.GetTracedInput().Expression )
20115   Записывает в WorldPositionInput значение WorldPosition.Compile(Compiler)
20118 Возвращает Compiler->AtmosphericFogColor( WorldPositionInput, WorldPositionOriginType )
```

<a id="sym-1335776"></a>

## UMaterialExpressionAtmosphericFogColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20121 · function

```
void UMaterialExpressionAtmosphericFogColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20121–20124

```
20123 Вызывает OutCaptions.Add(TEXT("Atmospheric Fog Color (deprecated)"))
```

<a id="sym-1335777"></a>

## UMaterialExpressionSpeedTree::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20130 · function

```
int32 UMaterialExpressionSpeedTree::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20130–20140

```
20132 Объявляет — int32 GeometryArg = (GeometryInput.GetTracedInput().Expression ? GeometryInput.Compile(Compiler) : Compiler->Constant(GeometryType));
20133 Объявляет — int32 WindArg = (WindInput.GetTracedInput().Expression ? WindInput.Compile(Compiler) : Compiler->Constant(WindType));
20134 Объявляет — int32 LODArg = (LODInput.GetTracedInput().Expression ? LODInput.Compile(Compiler) : Compiler->Constant(LODType));
20136 Объявляет — bool bExtraBend = (ExtraBendWS.GetTracedInput().Expression != nullptr);
20137 Объявляет — int32 ExtraBendArg = (ExtraBendWS.GetTracedInput().Expression ? ExtraBendWS.Compile(Compiler) : Compiler->Constant3(0.0f, 0.0f, 0.0f));
20139 Возвращает Compiler->SpeedTree(GeometryArg, WindArg, LODArg, BillboardThreshold, bAccurateWindVelocities, bExtraBend, ExtraBendArg)
```

<a id="sym-1335778"></a>

## UMaterialExpressionSpeedTree::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20142 · function

```
void UMaterialExpressionSpeedTree::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20142–20145

```
20144 Вызывает OutCaptions.Add(TEXT("SpeedTree"))
```

<a id="sym-1335779"></a>

## UMaterialExpressionSpeedTree::Serialize

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20148 · function

```
void UMaterialExpressionSpeedTree::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 20148–20170

```
20150 Вызывает Super::Serialize(Record)
20152 Если (Record.GetUnderlyingArchive().UEVer() < VER_UE4_SPEEDTREE_WIND_V7)
20155   Выбор ветви — switch (WindType)
20157     Ветка STW_Fastest
20158       Записывает в WindType значение STW_Better
20159       Выходит из ближайшего цикла или switch — break;
20160     Ветка STW_Fast
20161       Записывает в WindType значение STW_Palm
20162       Выходит из ближайшего цикла или switch — break;
20163     Ветка STW_Better
20164       Записывает в WindType значение STW_Best
20165       Выходит из ближайшего цикла или switch — break;
20166     Ветка default
20167       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1335780"></a>

## UMaterialExpressionSpeedTree::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20174 · function

```
bool UMaterialExpressionSpeedTree::CanEditChange(const FProperty * InProperty) const
```

AST · строки 20174–20194

```
20176 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
20178 Если (GeometryType == STG_Billboard)
20180   Если (InProperty->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, LODType))
20182     Записывает в bIsEditable значение false
20185 Иначе
20187   Если (InProperty->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, BillboardThreshold))
20189     Записывает в bIsEditable значение false
20193 Возвращает bIsEditable
```

<a id="sym-1335781"></a>

## UMaterialExpressionEyeAdaptation::UMaterialExpressionEyeAdaptation

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20201 · function

```
UMaterialExpressionEyeAdaptation::UMaterialExpressionEyeAdaptation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20201–20208

```
20202 Инициализирует — : Super(ObjectInitializer)
20204 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20205   Вызывает Outputs.Reset()
20206   Вызывает Outputs.Add(FExpressionOutput(TEXT("EyeAdaptation")))
```

<a id="sym-1335782"></a>

## UMaterialExpressionEyeAdaptation::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20211 · function

```
int32 UMaterialExpressionEyeAdaptation::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->EyeAdaptation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20211–20214

```
20213 Возвращает Compiler->EyeAdaptation()
```

<a id="sym-1335783"></a>

## UMaterialExpressionEyeAdaptation::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20216 · function

```
void UMaterialExpressionEyeAdaptation::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20216–20219

```
20218 Вызывает OutCaptions.Add(FString("EyeAdaptation"))
```

<a id="sym-1335784"></a>

## UMaterialExpressionEyeAdaptationInverse::UMaterialExpressionEyeAdaptationInverse

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20225 · function

```
UMaterialExpressionEyeAdaptationInverse::UMaterialExpressionEyeAdaptationInverse(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20225–20232

```
20226 Инициализирует — : Super(ObjectInitializer)
20228 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20229   Вызывает Outputs.Reset()
20230   Вызывает Outputs.Add(FExpressionOutput(TEXT("EyeAdaptationInverse")))
```

<a id="sym-1335785"></a>

## UMaterialExpressionEyeAdaptationInverse::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20235 · function

```
int32 UMaterialExpressionEyeAdaptationInverse::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20235–20241

```
20237 Объявляет — int32 LightValueArg = (LightValueInput.GetTracedInput().Expression ? LightValueInput.Compile(Compiler) : Compiler->Constant3(1.0f,1.0f,1.0f));
20238 Объявляет — int32 AlphaArg = (AlphaInput.GetTracedInput().Expression ? AlphaInput.Compile(Compiler) : Compiler->Constant(1.0f));
20240 Возвращает Compiler->EyeAdaptationInverse(LightValueArg,AlphaArg)
```

<a id="sym-1335786"></a>

## UMaterialExpressionEyeAdaptationInverse::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20243 · function

```
void UMaterialExpressionEyeAdaptationInverse::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20243–20246

```
20245 Вызывает OutCaptions.Add(FString("EyeAdaptationInverse"))
```

<a id="sym-1335787"></a>

## UMaterialExpressionTangentOutput::UMaterialExpressionTangentOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20252 · function

```
UMaterialExpressionTangentOutput::UMaterialExpressionTangentOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20252–20259

```
20253 Инициализирует — : Super(ObjectInitializer)
20255 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20257   Вызывает Outputs.Reset()
```

<a id="sym-1335788"></a>

## UMaterialExpressionTangentOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20262 · function

```
int32 UMaterialExpressionTangentOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20262–20272

```
20264 Если ( Input.GetTracedInput().Expression )
20266   Возвращает Compiler->CustomOutput(this, OutputIndex, Input.Compile(Compiler))
20268 Иначе
20270   Возвращает CompilerError(Compiler, TEXT("Input missing"))
```

<a id="sym-1335789"></a>

## UMaterialExpressionTangentOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20274 · function

```
void UMaterialExpressionTangentOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20274–20277

```
20276 Вызывает OutCaptions.Add(TEXT("Tangent output"))
```

<a id="sym-1335790"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::UMaterialExpressionClearCoatNormalCustomOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20284 · function

```
UMaterialExpressionClearCoatNormalCustomOutput::UMaterialExpressionClearCoatNormalCustomOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20284–20293

```
20285 Инициализирует — : Super(ObjectInitializer)
20287 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20288   Записывает в bCollapsed значение true
20291   Вызывает Outputs.Reset()
```

<a id="sym-1335791"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20296 · function

```
int32 UMaterialExpressionClearCoatNormalCustomOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20296–20303

```
20298 Если (Input.GetTracedInput().Expression)
20300   Возвращает Compiler->CustomOutput(this, OutputIndex, Input.Compile(Compiler))
20302 Возвращает CompilerError(Compiler, TEXT("Input missing"))
```

<a id="sym-1335792"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20306 · function

```
void UMaterialExpressionClearCoatNormalCustomOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20306–20309

```
20308 Вызывает OutCaptions.Add(FString("ClearCoatBottomNormal"))
```

<a id="sym-1335793"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20311 · function

```
FExpressionInput * UMaterialExpressionClearCoatNormalCustomOutput::GetInput(int32 InputIndex)
```

AST · строки 20311–20314

```
20313 Возвращает InputIndex == 0 ? &Input : nullptr
```

<a id="sym-1335794"></a>

## UMaterialExpressionBentNormalCustomOutput::UMaterialExpressionBentNormalCustomOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20322 · function

```
UMaterialExpressionBentNormalCustomOutput::UMaterialExpressionBentNormalCustomOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20322–20331

```
20323 Инициализирует — : Super(ObjectInitializer)
20325 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20326   Записывает в bCollapsed значение true
20329   Вызывает Outputs.Reset()
```

<a id="sym-1335795"></a>

## UMaterialExpressionBentNormalCustomOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20334 · function

```
int32 UMaterialExpressionBentNormalCustomOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20334–20344

```
20336 Если (Input.GetTracedInput().Expression)
20338   Возвращает Compiler->CustomOutput(this, OutputIndex, Input.Compile(Compiler))
20340 Иначе
20342   Возвращает CompilerError(Compiler, TEXT("Input missing"))
```

<a id="sym-1335796"></a>

## UMaterialExpressionBentNormalCustomOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20346 · function

```
void UMaterialExpressionBentNormalCustomOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20346–20349

```
20348 Вызывает OutCaptions.Add(FString("BentNormal"))
```

<a id="sym-1335797"></a>

## UMaterialExpressionBentNormalCustomOutput::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20351 · function

```
FExpressionInput * UMaterialExpressionBentNormalCustomOutput::GetInput(int32 InputIndex)
```

AST · строки 20351–20354

```
20353 Возвращает InputIndex == 0 ? &Input : nullptr
```

<a id="sym-1335798"></a>

## UMaterialExpressionVertexInterpolator::UMaterialExpressionVertexInterpolator

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20362 · function

```
UMaterialExpressionVertexInterpolator::UMaterialExpressionVertexInterpolator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20362–20374

```
20363 Инициализирует — : Super(ObjectInitializer)
20365 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20366   Вызывает Outputs.Reset()
20367   Вызывает Outputs.Add(FExpressionOutput(TEXT("PS"), 0, 0, 0, 0, 0))
20368   Записывает в bShowOutputNameOnPin значение true
20371 Записывает в InterpolatorIndex значение INDEX_NONE
20372 Записывает в InterpolatedType значение MCT_Unknown
20373 Записывает в InterpolatorOffset значение INDEX_NONE
```

<a id="sym-1335799"></a>

## UMaterialExpressionVertexInterpolator::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20377 · function

```
int32 UMaterialExpressionVertexInterpolator::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20377–20413

```
20379 Если (Input.GetTracedInput().Expression)
20381   Если (Compiler->IsVertexInterpolatorBypass())
20384     Возвращает Input.Compile(Compiler)
20386   Иначе
20386     Если (InterpolatorIndex == INDEX_NONE || CompileErrors.Num() > 0)
20389       Вызывает check(CompileErrors.Num() == CompileErrorExpressions.Num())
20390       Цикл — for (int32 Error = 0; Error < CompileErrors.Num(); ++Error)
20392         Если (CompileErrorExpressions[Error])
20394           Вызывает Compiler->AppendExpressionError(CompileErrorExpressions[Error], *CompileErrors[Error])
20396         Иначе
20398           Вызывает Compiler->Errorf(*CompileErrors[Error])
20402       Возвращает Compiler->Errorf(TEXT("Failed to compile interpolator input."))
20404     Иначе
20406       Возвращает Compiler->VertexInterpolator(InterpolatorIndex)
20409 Иначе
20411   Возвращает CompilerError(Compiler, TEXT("Input missing"))
```

<a id="sym-1335800"></a>

## UMaterialExpressionVertexInterpolator::CompileInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20415 · function

```
int32 UMaterialExpressionVertexInterpolator::CompileInput(class FMaterialCompiler * Compiler,int32 AssignedInterpolatorIndex)
```

AST · строки 20415–20446

```
20417 Объявляет — int32 Ret = INDEX_NONE;
20418 Записывает в InterpolatorIndex значение INDEX_NONE
20419 Записывает в InterpolatedType значение MCT_Unknown
20420 Записывает в InterpolatorOffset значение INDEX_NONE
20422 Вызывает ensure(!Compiler->IsVertexInterpolatorBypass())
20424 Вызывает CompileErrors.Empty()
20425 Вызывает CompileErrorExpressions.Empty()
20427 Если (Input.GetTracedInput().Expression)
20429   Объявляет — int32 InternalCode = Input.Compile(Compiler);
20430   Объявляет — EMaterialValueType Type = Compiler->GetType(InternalCode);
20431   Если (IsLWCType(Type))
20435     Записывает в Type значение MakeNonLWCType(Type)
20436     Записывает в InternalCode значение Compiler->ValidCast(InternalCode, Type)
20439   Вызывает Compiler->CustomOutput(this, AssignedInterpolatorIndex, InternalCode)
20440   Записывает в InterpolatorIndex значение AssignedInterpolatorIndex
20441   Записывает в InterpolatedType значение Type
20442   Записывает в Ret значение InternalCode
20445 Возвращает Ret
```

<a id="sym-1335801"></a>

## UMaterialExpressionVertexInterpolator::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20448 · function

```
void UMaterialExpressionVertexInterpolator::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20448–20451

```
20450 Вызывает OutCaptions.Add(FString("VertexInterpolator"))
```

<a id="sym-1335802"></a>

## UMaterialExpressionVertexInterpolator::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20453 · function

```
FExpressionInput * UMaterialExpressionVertexInterpolator::GetInput(int32 InputIndex)
```

AST · строки 20453–20456

```
20455 Возвращает InputIndex == 0 ? &Input : nullptr
```

<a id="sym-1335803"></a>

## UMaterialExpressionVertexInterpolator::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20458 · function

```
EMaterialValueType UMaterialExpressionVertexInterpolator::GetInputValueType(int32 InputIndex)
```

AST · строки 20458–20462

```
20461 Возвращает IsUsingNewHLSLGenerator() ? MCT_Unknown : MCT_Float4
```

<a id="sym-1335804"></a>

## UMaterialExpressionVertexInterpolator::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20464 · function

```
EMaterialValueType UMaterialExpressionVertexInterpolator::GetOutputValueType(int32 OutputIndex)
```

AST · строки 20464–20467

```
20466 Возвращает IsUsingNewHLSLGenerator() ? MCT_Unknown : UMaterialExpression::GetOutputValueType(OutputIndex)
```

<a id="sym-1335805"></a>

## UMaterialExpressionAtmosphericLightVector::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20475 · function

```
void UMaterialExpressionAtmosphericLightVector::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20475–20478

```
20477 Вызывает OutCaptions.Add(TEXT("Atmosphere Sun Light Vector"))
```

<a id="sym-1335806"></a>

## UMaterialExpressionAtmosphericLightColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20485 · function

```
void UMaterialExpressionAtmosphericLightColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20485–20488

```
20487 Вызывает OutCaptions.Add(TEXT("Atmosphere Sun Light Illuminance On Ground (not per pixel)"))
```

<a id="sym-1335807"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminance::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20495 · function

```
FName UMaterialExpressionSkyAtmosphereLightIlluminance::GetInputName(int32 InputIndex) const
```

AST · строки 20495–20503

```
20497 Если (GetInput(InputIndex) == &WorldPosition)
20499   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
20502 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335808"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminance::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20505 · function

```
void UMaterialExpressionSkyAtmosphereLightIlluminance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20505–20517

```
20507 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
20508 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
20510   Если (GraphNode)
20512     Вызывает GraphNode->ReconstructNode()
20516 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335809"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminance::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20519 · function

```
int32 UMaterialExpressionSkyAtmosphereLightIlluminance::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20519–20531

```
20521 Объявляет — int32 WorldPositionInput;
20522 Если (WorldPosition.GetTracedInput().Expression)
20524   Записывает в WorldPositionInput значение WorldPosition.Compile(Compiler)
20526 Иначе
20528   Записывает в WorldPositionInput значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
20530 Возвращает Compiler->SkyAtmosphereLightIlluminance(WorldPositionInput, WorldPositionOriginType, LightIndex)
```

<a id="sym-1335810"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminance::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20533 · function

```
void UMaterialExpressionSkyAtmosphereLightIlluminance::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20533–20536

```
20535 Вызывает OutCaptions.Add(FString::Printf(TEXT("SkyAtmosphereLightIlluminance[%i]"), LightIndex))
```

<a id="sym-1335811"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminance::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20538 · function

```
void UMaterialExpressionSkyAtmosphereLightIlluminance::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 20538–20542

```
20540 Вызывает ConvertToMultilineToolTip(TEXT("Returns the light illuminance at the specified world position. This node samples the transmitance texture once."), 80, OutToolTip)
```

<a id="sym-1335812"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminanceOnGround::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20549 · function

```
int32 UMaterialExpressionSkyAtmosphereLightIlluminanceOnGround::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->SkyAtmosphereLightIlluminanceOnGround с аргументами LightIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20549–20552

```
20551 Возвращает Compiler->SkyAtmosphereLightIlluminanceOnGround(LightIndex)
```

<a id="sym-1335813"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminanceOnGround::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20554 · function

```
void UMaterialExpressionSkyAtmosphereLightIlluminanceOnGround::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20554–20557

```
20556 Вызывает OutCaptions.Add(FString::Printf(TEXT("SkyAtmosphereLightIlluminanceOnGround[%i]"), LightIndex))
```

<a id="sym-1335814"></a>

## UMaterialExpressionSkyAtmosphereLightIlluminanceOnGround::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20559 · function

```
void UMaterialExpressionSkyAtmosphereLightIlluminanceOnGround::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 20559–20563

```
20561 Вызывает ConvertToMultilineToolTip(TEXT("Returns the light illuminance at level = 0 meter on the ground at the top of the planet. This node is cheap: it does not sample the transmitance texture."), 80, OutToolTip)
```

<a id="sym-1335815"></a>

## UMaterialExpressionSkyAtmosphereLightDirection::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20570 · function

```
int32 UMaterialExpressionSkyAtmosphereLightDirection::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->SkyAtmosphereLightDirection с аргументами LightIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20570–20573

```
20572 Возвращает Compiler->SkyAtmosphereLightDirection(LightIndex)
```

<a id="sym-1335816"></a>

## UMaterialExpressionSkyAtmosphereLightDirection::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20575 · function

```
void UMaterialExpressionSkyAtmosphereLightDirection::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20575–20578

```
20577 Вызывает OutCaptions.Add(FString::Printf(TEXT("SkyAtmosphereLightDirection[%i]"), LightIndex))
```

<a id="sym-1335817"></a>

## UMaterialExpressionSkyAtmosphereLightDiskLuminance::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20585 · function

```
int32 UMaterialExpressionSkyAtmosphereLightDiskLuminance::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20585–20594

```
20587 Объявляет — int32 CosHalfDiskRadiusCodeChunk = INDEX_NONE;
20588 Если (DiskAngularDiameterOverride.GetTracedInput().Expression)
20591   Записывает в CosHalfDiskRadiusCodeChunk значение Compiler->Cosine(Compiler->Mul(Compiler->Constant(0.5f * float(UE_PI) / 180.0f), DiskAngularDiameterOverride.Compile(Compiler)))
20593 Возвращает Compiler->SkyAtmosphereLightDiskLuminance(LightIndex, CosHalfDiskRadiusCodeChunk)
```

<a id="sym-1335818"></a>

## UMaterialExpressionSkyAtmosphereLightDiskLuminance::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20596 · function

```
void UMaterialExpressionSkyAtmosphereLightDiskLuminance::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20596–20599

```
20598 Вызывает OutCaptions.Add(FString::Printf(TEXT("SkyAtmosphereLightDiskLuminance[%i]"), LightIndex))
```

<a id="sym-1335819"></a>

## UMaterialExpressionSkyAtmosphereViewLuminance::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20606 · function

```
int32 UMaterialExpressionSkyAtmosphereViewLuminance::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20606–20614

```
20608 Объявляет — int32 WorldDirectionCodeChunk = INDEX_NONE;
20609 Если (WorldDirection.GetTracedInput().Expression)
20611   Записывает в WorldDirectionCodeChunk значение WorldDirection.Compile(Compiler)
20613 Возвращает Compiler->SkyAtmosphereViewLuminance(WorldDirectionCodeChunk)
```

<a id="sym-1335820"></a>

## UMaterialExpressionSkyAtmosphereViewLuminance::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20616 · function

```
void UMaterialExpressionSkyAtmosphereViewLuminance::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20616–20619

```
20618 Вызывает OutCaptions.Add(TEXT("SkyAtmosphereViewLuminance"))
```

<a id="sym-1335821"></a>

## UMaterialExpressionSkyAtmosphereAerialPerspective::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20626 · function

```
FName UMaterialExpressionSkyAtmosphereAerialPerspective::GetInputName(int32 InputIndex) const
```

AST · строки 20626–20634

```
20628 Если (GetInput(InputIndex) == &WorldPosition)
20630   Возвращает UE::MaterialTranslatorUtils::GetWorldPositionInputName(WorldPositionOriginType)
20633 Возвращает Super::GetInputName(InputIndex)
```

<a id="sym-1335822"></a>

## UMaterialExpressionSkyAtmosphereAerialPerspective::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20636 · function

```
void UMaterialExpressionSkyAtmosphereAerialPerspective::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20636–20648

```
20638 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
20639 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, WorldPositionOriginType))
20641   Если (GraphNode)
20643     Вызывает GraphNode->ReconstructNode()
20647 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335823"></a>

## UMaterialExpressionSkyAtmosphereAerialPerspective::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20650 · function

```
int32 UMaterialExpressionSkyAtmosphereAerialPerspective::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20650–20662

```
20652 Объявляет — int32 WorldPositionInput;
20653 Если (WorldPosition.GetTracedInput().Expression)
20655   Записывает в WorldPositionInput значение WorldPosition.Compile(Compiler)
20657 Иначе
20659   Записывает в WorldPositionInput значение Compiler->WorldPosition(UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(WorldPositionOriginType))
20661 Возвращает Compiler->SkyAtmosphereAerialPerspective(WorldPositionInput, WorldPositionOriginType)
```

<a id="sym-1335824"></a>

## UMaterialExpressionSkyAtmosphereAerialPerspective::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20664 · function

```
void UMaterialExpressionSkyAtmosphereAerialPerspective::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20664–20667

```
20666 Вызывает OutCaptions.Add(TEXT("SkyAtmosphereAerialPerspective"))
```

<a id="sym-1335825"></a>

## UMaterialExpressionSkyAtmosphereDistantLightScatteredLuminance::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20674 · function

```
int32 UMaterialExpressionSkyAtmosphereDistantLightScatteredLuminance::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->SkyAtmosphereDistantLightScatteredLuminance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20674–20677

```
20676 Возвращает Compiler->SkyAtmosphereDistantLightScatteredLuminance()
```

<a id="sym-1335826"></a>

## UMaterialExpressionSkyAtmosphereDistantLightScatteredLuminance::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20679 · function

```
void UMaterialExpressionSkyAtmosphereDistantLightScatteredLuminance::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20679–20682

```
20681 Вызывает OutCaptions.Add(TEXT("SkyAtmosphereDistantLightScatteredLuminance"))
```

<a id="sym-1335827"></a>

## UMaterialExpressionMainDirectionalLight::UMaterialExpressionMainDirectionalLight

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20689 · function

```
UMaterialExpressionMainDirectionalLight::UMaterialExpressionMainDirectionalLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20689–20709

```
20690 Инициализирует — : Super(ObjectInitializer)
20692 Операция — struct FConstructorStatics { FText NAME_MainDirectionalLight; FConstructorStatics() : NAME_MainDirectionalLight(LOCTEXT("Forward Selected Directional Light", "Forward Selected Directional Light")) {} }
20697 Объявляет — static FConstructorStatics ConstructorStatics;
20698 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20699   Вызывает MenuCategories.Add(ConstructorStatics.NAME_MainDirectionalLight)
20702 Записывает в bShowOutputNameOnPin значение true
20704 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20705   Вызывает Outputs.Reset()
20706   Вызывает Outputs.Add(FExpressionOutput(TEXT("Illuminance")))
20707   Вызывает Outputs.Add(FExpressionOutput(TEXT("Direction")))
```

<a id="sym-1335828"></a>

## UMaterialExpressionMainDirectionalLight::UMaterialExpressionMainDirectionalLight::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20695 · function

```
UMaterialExpressionMainDirectionalLight::UMaterialExpressionMainDirectionalLight::FConstructorStatics::FConstructorStatics()
```

AST · строки 20695–20695

```
20695 Инициализирует — : NAME_MainDirectionalLight(LOCTEXT("Forward Selected Directional Light", "Forward Selected Directional Light"))
20695 Пустое тело функции.
```

<a id="sym-1335829"></a>

## UMaterialExpressionMainDirectionalLight::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20713 · function

```
int32 UMaterialExpressionMainDirectionalLight::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20713–20725

```
20715 Если (OutputIndex == 0)
20717   Возвращает Compiler->MainDirectionalLightIlluminance()
20719 Иначе
20719   Если (OutputIndex == 1)
20721     Возвращает Compiler->MainDirectionalLightDirection()
20723 Вызывает check(false)
20724 Возвращает INDEX_NONE
```

<a id="sym-1335830"></a>

## UMaterialExpressionMainDirectionalLight::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20727 · function

```
void UMaterialExpressionMainDirectionalLight::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20727–20730

```
20729 Вызывает OutCaptions.Add(TEXT("Forward Selected Directional Light"))
```

<a id="sym-1335831"></a>

## UMaterialExpressionMainDirectionalLight::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20732 · function

```
EMaterialValueType UMaterialExpressionMainDirectionalLight::GetOutputValueType(int32 OutputIndex)
```

AST · строки 20732–20735

```
20734 Возвращает MCT_Float3
```

<a id="sym-1335832"></a>

## UMaterialExpressionMainDirectionalLight::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20737 · function

```
void UMaterialExpressionMainDirectionalLight::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 20737–20740

```
20739 Вызывает OutToolTip.Add(FText(LOCTEXT("MainDirectionalLightTT", "This node returns attributes from the selected main directional light used for the forward shading and lighting of translucent, fog or single layer water. It accounts for ForwardShadingPriority then intensity.")).ToString())
```

<a id="sym-1335833"></a>

## UMaterialExpressionPreSkinnedPosition::UMaterialExpressionPreSkinnedPosition

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20747 · function

```
UMaterialExpressionPreSkinnedPosition::UMaterialExpressionPreSkinnedPosition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20747–20754

```
20748 Инициализирует — : Super(ObjectInitializer)
20750 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20751   Вызывает Outputs.Reset()
20752   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 1, 0))
```

<a id="sym-1335834"></a>

## UMaterialExpressionPreSkinnedPosition::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20757 · function

```
void UMaterialExpressionPreSkinnedPosition::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20757–20760

```
20759 Вызывает OutCaptions.Add(TEXT("Pre-Skinned Local Position (deprecated)"))
```

<a id="sym-1335835"></a>

## UMaterialExpressionPreSkinnedPosition::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20762 · function

```
void UMaterialExpressionPreSkinnedPosition::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 20762–20767

```
20764 Вызывает ConvertToMultilineToolTip(TEXT("Deprecated, has been merged into 'Local Position'." "Returns pre-skinned local position for skeletal meshes, usable in vertex shader only." "Returns the local position for non-skeletal meshes. Incompatible with GPU skin cache feature."), 40, OutToolTip)
```

<a id="sym-1335836"></a>

## UMaterialExpressionPreSkinnedPosition::GetCreationDescription

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20769 · function

```
FText UMaterialExpressionPreSkinnedPosition::GetCreationDescription() const
```

Возвращает результат LOCTEXT с аргументами "PreSkinnedPositionCreationDesc", "Deprecated, has been merged into 'Local Position' node.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20769–20772

```
20771 Возвращает LOCTEXT("PreSkinnedPositionCreationDesc", "Deprecated, has been merged into 'Local Position' node.")
```

<a id="sym-1335837"></a>

## UMaterialExpressionPreSkinnedPosition::GetCreationName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20774 · function

```
FText UMaterialExpressionPreSkinnedPosition::GetCreationName() const
```

AST · строки 20774–20777

```
20776 Возвращает LOCTEXT("PreSkinnedPositionCreationName", "PreSkinnedPosition (Deprecated)")
```

<a id="sym-1335838"></a>

## UMaterialExpressionPreSkinnedNormal::UMaterialExpressionPreSkinnedNormal

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20784 · function

```
UMaterialExpressionPreSkinnedNormal::UMaterialExpressionPreSkinnedNormal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20784–20791

```
20785 Инициализирует — : Super(ObjectInitializer)
20787 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20788   Вызывает Outputs.Reset()
20789   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 1, 0))
```

<a id="sym-1335839"></a>

## UMaterialExpressionPreSkinnedNormal::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20794 · function

```
void UMaterialExpressionPreSkinnedNormal::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 20794–20797

```
20796 Вызывает OutCaptions.Add(TEXT("Pre-Skinned Local Normal"))
```

<a id="sym-1335840"></a>

## UMaterialExpressionPreSkinnedNormal::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20799 · function

```
void UMaterialExpressionPreSkinnedNormal::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 20799–20803

```
20801 Вызывает ConvertToMultilineToolTip(TEXT("Returns pre-skinned local normal for skeletal meshes, usable in vertex shader only." "Returns the local normal for non-skeletal meshes. Incompatible with GPU skin cache feature."), 40, OutToolTip)
```

<a id="sym-1335841"></a>

## UMaterialExpressionCurveAtlasRowParameter::UMaterialExpressionCurveAtlasRowParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20809 · function

```
UMaterialExpressionCurveAtlasRowParameter::UMaterialExpressionCurveAtlasRowParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20809–20822

```
20810 Инициализирует — : Super(ObjectInitializer)
20812 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20813   Записывает в bCollapsed значение true
20814   Вызывает Outputs.Reset()
20815   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 1, 1, 0))
20816   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
20817   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 1, 0, 0))
20818   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 1, 0))
20819   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 0, 0, 0, 1))
```

<a id="sym-1335842"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20824 · function

```
UObject * UMaterialExpressionCurveAtlasRowParameter::GetReferencedTexture() const
```

AST · строки 20824–20827

```
20826 Возвращает Atlas
```

<a id="sym-1335843"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetTexturesForceMaterialRecompile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20831 · function

```
void UMaterialExpressionCurveAtlasRowParameter::GetTexturesForceMaterialRecompile(TArray<UTexture * > & Textures) const
```

AST · строки 20831–20837

```
20833 Если (Atlas)
20835   Вызывает Textures.AddUnique(Atlas)
```

<a id="sym-1335844"></a>

## UMaterialExpressionCurveAtlasRowParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20839 · function

```
int32 UMaterialExpressionCurveAtlasRowParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20839–20933

```
20842 Если (Atlas == nullptr && Curve == nullptr)
20844   Если (bUseCustomPrimitiveData)
20846     Возвращает CompilerError(Compiler, TEXT("The atlas are not currently set."))
20848   Иначе
20850     Возвращает CompilerError(Compiler, TEXT("The curve and atlas are not currently set."))
20853 Иначе
20853   Если (Curve == nullptr && !bUseCustomPrimitiveData)
20855     Возвращает CompilerError(Compiler, TEXT("The curve is not currently set."))
20857   Иначе
20857     Если (Atlas == nullptr)
20859       Возвращает CompilerError(Compiler, TEXT("The atlas is not currently set."))
20862 Объявляет — int32 CurveIndex = 0;
20863 Объявляет — int32 Slot = INDEX_NONE;
20866 Если (bUseCustomPrimitiveData)
20868   Если (Material && Material->MaterialDomain == MD_UI)
20870     Возвращает CompilerError(Compiler,CPD_UI_ErrorMessage)
20873   Записывает в Slot значение Compiler->CustomPrimitiveData(PrimitiveDataIndex, MCT_Float)
20875   Если (Slot == INDEX_NONE)
20877     Возвращает CompilerError(Compiler, TEXT("Failed to compile the Custom Primitive Data index code."))
20880 Иначе
20880   Если (Curve && Atlas->GetCurveIndex(Curve, CurveIndex))
20883     Записывает в DefaultValue значение (float)CurveIndex
20884     Записывает в Slot значение Compiler->ScalarParameter(ParameterName, DefaultValue)
20886     Если (Slot == INDEX_NONE)
20888       Возвращает CompilerError(Compiler, TEXT("The curve is not contained within the atlas."))
20893 Объявляет — int32 AtlasRef = INDEX_NONE;
20894 Объявляет — int32 AtlasCode = Compiler->Texture(Atlas, AtlasRef, SAMPLERTYPE_LinearColor, SSM_Clamp_WorldGroupSettings, TMVM_None);
20895 Если (AtlasCode != INDEX_NONE)
20897   Объявляет — int32 AtlasSize = Compiler->TextureProperty(AtlasCode, TMTM_TextureSize);
20898   Объявляет — int32 AtlasWidth = Compiler->ComponentMask(AtlasSize, true, false, false, false);
20899   Объявляет — int32 AtlasHeight = Compiler->ComponentMask(AtlasSize, false, true, false, false);
20903   Объявляет — int32 ArgT;
20904   Если ( InputTime.GetTracedInput().Expression )
20906     Записывает в ArgT значение InputTime.Compile(Compiler)
20908   Иначе
20910     Записывает в ArgT значение Compiler->Constant(0)
20917   Объявляет — int32 Arg1 = Compiler->Div(Compiler->Add( Compiler->Mul(ArgT,Compiler->Sub(AtlasWidth,Compiler->Constant(1.0))) , Compiler->Constant(0.5)),AtlasWidth);
20922   Объявляет — int32 Arg2 = Compiler->Div(Compiler->Add(Slot, Compiler->Constant(0.5)), AtlasHeight);
20924   Объявляет — int32 UV = Compiler->AppendVector(Arg1, Arg2);
20927   Возвращает Compiler->TextureSample(AtlasCode, UV, SAMPLERTYPE_LinearColor, INDEX_NONE, INDEX_NONE, TMVM_None, SSM_Clamp_WorldGroupSettings, TGM_None, AtlasRef, false)
20929 Иначе
20931   Возвращает CompilerError(Compiler, TEXT("There was an error when compiling the texture."))
```

<a id="sym-1335845"></a>

## UMaterialExpressionCurveAtlasRowParameter::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20935 · function

```
bool UMaterialExpressionCurveAtlasRowParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 20935–20955

```
20937 Объявляет — float Value = 0.0f;
20938 Если (Atlas && Curve)
20940   Объявляет — const int32 SlotIndex = Atlas->GradientCurves.Find(Curve);
20941   Если (SlotIndex != INDEX_NONE)
20943     Записывает в Value значение (float)SlotIndex
20945   Записывает в OutMeta.bUsedAsAtlasPosition значение true
20946   Записывает в OutMeta.ScalarCurve значение Curve
20947   Записывает в OutMeta.ScalarAtlas значение Atlas
20950 Записывает в OutMeta.Value значение Value
20951 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
20952 Записывает в OutMeta.Group значение Group
20953 Записывает в OutMeta.SortPriority значение SortPriority
20954 Возвращает true
```

<a id="sym-1335846"></a>

## UMaterialExpressionCurveAtlasRowParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20957 · function

```
bool UMaterialExpressionCurveAtlasRowParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 20957–20996

```
20959 Если (Name == ParameterName && Meta.Value.Type == EMaterialParameterType::Scalar && Meta.bUsedAsAtlasPosition)
20963   Объявляет — const bool bHasCurveChanged = (Curve != Meta.ScalarCurve.Get());
20964   Объявляет — const bool bHasAtlasChanged = (Atlas != Meta.ScalarAtlas.Get());
20965   Объявляет — const bool bHasDefaultValueChanged = (DefaultValue != Meta.Value.AsScalar());
20966   Если (bHasCurveChanged || bHasAtlasChanged || bHasDefaultValueChanged)
20968     Записывает в Curve значение Meta.ScalarCurve.Get()
20969     Записывает в Atlas значение Meta.ScalarAtlas.Get()
20970     Записывает в DefaultValue значение Meta.Value.AsScalar()
20971     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
20973       Если (bHasCurveChanged)
20975         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Curve))
20977       Если (bHasAtlasChanged)
20979         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Atlas))
20981       Если (bHasDefaultValueChanged)
20983         Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, DefaultValue))
20988   Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
20990     Записывает в Group значение Meta.Group
20991     Записывает в SortPriority значение Meta.SortPriority
20993   Возвращает true
20995 Возвращает false
```

<a id="sym-1335847"></a>

## UMaterialExpressionCurveAtlasRowParameter::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 20998 · function

```
void UMaterialExpressionCurveAtlasRowParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20998–21020

```
21000 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
21001 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Atlas) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Curve))
21003   Объявляет — int32 SlotIndex = INDEX_NONE;
21004   Если (Atlas && Curve)
21006     Записывает в SlotIndex значение Atlas->GradientCurves.Find(Curve)
21008   Если (SlotIndex != INDEX_NONE)
21010     Записывает в DefaultValue значение (float)SlotIndex
21012   Иначе
21014     Записывает в DefaultValue значение 0.0f
21019 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335848"></a>

## UMaterialExpressionHairAttributes::UMaterialExpressionHairAttributes

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21028 · function

```
UMaterialExpressionHairAttributes::UMaterialExpressionHairAttributes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21028–21052

```
21029 Инициализирует — : Super(ObjectInitializer)
21031 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21032   Записывает в bShowOutputNameOnPin значение true
21034   Вызывает Outputs.Reset()
21035   Вызывает Outputs.Add(FExpressionOutput(TEXT("U"), 1, 1, 0, 0, 0))
21036   Вызывает Outputs.Add(FExpressionOutput(TEXT("V"), 1, 0, 1, 0, 0))
21037   Вызывает Outputs.Add(FExpressionOutput(TEXT("Length"), 1, 1, 0, 0, 0))
21038   Вызывает Outputs.Add(FExpressionOutput(TEXT("Radius"), 1, 0, 1, 0, 0))
21039   Вызывает Outputs.Add(FExpressionOutput(TEXT("Seed"), 1, 1, 0, 0, 0))
21040   Вызывает Outputs.Add(FExpressionOutput(TEXT("Tangent"), 1, 1, 1, 1, 0))
21041   Вызывает Outputs.Add(FExpressionOutput(TEXT("Root UV"), 1, 1, 1, 0, 0))
21042   Вызывает Outputs.Add(FExpressionOutput(TEXT("BaseColor"), 1, 1, 1, 1, 0))
21043   Вызывает Outputs.Add(FExpressionOutput(TEXT("Roughness"), 1, 1, 0, 0, 0))
21044   Вызывает Outputs.Add(FExpressionOutput(TEXT("Depth"), 1, 1, 0, 0, 0))
21045   Вызывает Outputs.Add(FExpressionOutput(TEXT("Coverage"), 1, 1, 0, 0, 0))
21046   Вызывает Outputs.Add(FExpressionOutput(TEXT("AuxilaryData"), 1, 1, 1, 1, 1))
21047   Вызывает Outputs.Add(FExpressionOutput(TEXT("AtlasUVs"), 1, 1, 1, 0, 0))
21048   Вызывает Outputs.Add(FExpressionOutput(TEXT("Group Index"), 1, 1, 0, 0, 0))
21049   Вызывает Outputs.Add(FExpressionOutput(TEXT("AO"), 1, 1, 0, 0, 0))
21050   Вызывает Outputs.Add(FExpressionOutput(TEXT("Clump ID"), 1, 1, 0, 0, 0))
```

<a id="sym-1335849"></a>

## UMaterialExpressionHairAttributes::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21055 · function

```
int32 UMaterialExpressionHairAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21055–21115

```
21057 Если (OutputIndex == 0 || OutputIndex == 1)
21059   Возвращает Compiler->GetHairUV()
21061 Иначе
21061   Если (OutputIndex == 2 || OutputIndex == 3)
21063     Возвращает Compiler->GetHairDimensions()
21065   Иначе
21065     Если (OutputIndex == 4)
21067       Возвращает Compiler->GetHairSeed()
21069     Иначе
21069       Если (OutputIndex == 5)
21071         Возвращает Compiler->GetHairTangent(bUseTangentSpace)
21073       Иначе
21073         Если (OutputIndex == 6)
21075           Возвращает Compiler->GetHairRootUV()
21077         Иначе
21077           Если (OutputIndex == 7)
21079             Возвращает Compiler->GetHairBaseColor()
21081           Иначе
21081             Если (OutputIndex == 8)
21083               Возвращает Compiler->GetHairRoughness()
21085             Иначе
21085               Если (OutputIndex == 9)
21087                 Возвращает Compiler->GetHairDepth()
21089               Иначе
21089                 Если (OutputIndex == 10)
21091                   Возвращает Compiler->GetHairCoverage()
21093                 Иначе
21093                   Если (OutputIndex == 11)
21095                     Возвращает Compiler->GetHairAuxilaryData()
21097                   Иначе
21097                     Если (OutputIndex == 12)
21099                       Возвращает Compiler->GetHairAtlasUVs()
21101                     Иначе
21101                       Если (OutputIndex == 13)
21103                         Возвращает Compiler->GetHairGroupIndex()
21105                       Иначе
21105                         Если (OutputIndex == 14)
21107                           Возвращает Compiler->GetHairAO()
21109                         Иначе
21109                           Если (OutputIndex == 15)
21111                             Возвращает Compiler->GetHairClumpID()
21114 Возвращает Compiler->Errorf(TEXT("Invalid input parameter"))
```

<a id="sym-1335850"></a>

## UMaterialExpressionHairAttributes::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21117 · function

```
void UMaterialExpressionHairAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21117–21120

```
21119 Вызывает OutCaptions.Add(TEXT("Hair Attributes"))
```

<a id="sym-1335851"></a>

## UMaterialExpressionHairAttributes::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21122 · function

```
void UMaterialExpressionHairAttributes::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 21122–21206

```
21124 Если (OutputIndex == 0)
21126   Вызывает OutToolTip.Add(TEXT("The U coordinates of hair. Coordinate along the hair, with 0 being the root and 1 the tip."))
21127   Завершает вызов без значения
21129 Иначе
21129   Если (OutputIndex == 1)
21131     Вызывает OutToolTip.Add(TEXT("The V coordinates of hair. Coordinate across the hair, with 0 being the left and 1 the right."))
21132     Завершает вызов без значения
21134   Иначе
21134     Если (OutputIndex == 2)
21136       Вызывает OutToolTip.Add(TEXT("The length of the current curve. Length from the root to the shading point, in cm."))
21137       Завершает вызов без значения
21139     Иначе
21139       Если (OutputIndex == 3)
21141         Вызывает OutToolTip.Add(TEXT("Radius of the curve at the current position."))
21142         Завершает вызов без значения
21144       Иначе
21144         Если (OutputIndex == 4)
21146           Вызывает OutToolTip.Add(TEXT("Random value in 0 to 1, and uniform along the curve."))
21147           Завершает вызов без значения
21149         Иначе
21149           Если (OutputIndex == 5)
21151             Вызывает OutToolTip.Add(TEXT("Tangent vector aligned in the direction of the curve."))
21152             Завершает вызов без значения
21154           Иначе
21154             Если (OutputIndex == 6)
21156               Вызывает OutToolTip.Add(TEXT("UV of the underlying mesh at the curve's root position."))
21157               Завершает вызов без значения
21159             Иначе
21159               Если (OutputIndex == 7)
21161                 Вызывает OutToolTip.Add(TEXT("Per curve's point color."))
21162                 Завершает вызов без значения
21164               Иначе
21164                 Если (OutputIndex == 8)
21166                   Вызывает OutToolTip.Add(TEXT("Per curve's point roughness."))
21167                   Завершает вызов без значения
21169                 Иначе
21169                   Если (OutputIndex == 9)
21171                     Вызывает OutToolTip.Add(TEXT("Depth offset. Only used for cards and mesh geometry."))
21172                     Завершает вызов без значения
21174                   Иначе
21174                     Если (OutputIndex == 10)
21176                       Вызывает OutToolTip.Add(TEXT("Coverage mask value. Only used for cards and mesh geometry."))
21177                       Завершает вызов без значения
21179                     Иначе
21179                       Если (OutputIndex == 11)
21181                         Вызывает OutToolTip.Add(TEXT("Auxiliary data that is only used for cards and mesh geometry."))
21182                         Завершает вызов без значения
21184                       Иначе
21184                         Если (OutputIndex == 12)
21186                           Вызывает OutToolTip.Add(TEXT("Cards UVs that are only used for cards and mesh geometry."))
21187                           Завершает вызов без значения
21189                         Иначе
21189                           Если (OutputIndex == 13)
21191                             Вызывает OutToolTip.Add(TEXT("The group index of the curve."))
21192                             Завершает вызов без значения
21194                           Иначе
21194                             Если (OutputIndex == 14)
21196                               Вызывает OutToolTip.Add(TEXT("Per curve's ambient occlusion."))
21197                               Завершает вызов без значения
21199                             Иначе
21199                               Если (OutputIndex == 15)
21201                                 Вызывает OutToolTip.Add(TEXT("The clump ID of the curve."))
21202                                 Завершает вызов без значения
21205 Вызывает Super::GetConnectorToolTip(InputIndex, INDEX_NONE, OutToolTip)
```

<a id="sym-1335852"></a>

## UMaterialExpressionHairColor::UMaterialExpressionHairColor

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21213 · function

```
UMaterialExpressionHairColor::UMaterialExpressionHairColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21213–21221

```
21214 Инициализирует — : Super(ObjectInitializer)
21216 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21217   Записывает в bShowOutputNameOnPin значение true
21218   Вызывает Outputs.Reset()
21219   Вызывает Outputs.Add(FExpressionOutput(TEXT("Color"), 1, 1, 1, 1, 0))
```

<a id="sym-1335853"></a>

## UMaterialExpressionHairColor::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21224 · function

```
int32 UMaterialExpressionHairColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21224–21234

```
21226 Объявляет — int32 MelaninInput = Melanin.GetTracedInput().Expression ? Melanin.Compile(Compiler) : Compiler->Constant(0.5f);
21227 Объявляет — int32 RednessInput = Redness.GetTracedInput().Expression ? Redness.Compile(Compiler) : Compiler->Constant(0.0f);
21228 Объявляет — int32 DyeColorInput = DyeColor.GetTracedInput().Expression ? DyeColor.Compile(Compiler) : Compiler->Constant3(1.f,1.f, 1.f);
21230 Возвращает Compiler->GetHairColorFromMelanin( MelaninInput, RednessInput, DyeColorInput)
```

<a id="sym-1335854"></a>

## UMaterialExpressionHairColor::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21236 · function

```
void UMaterialExpressionHairColor::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21236–21239

```
21238 Вызывает OutCaptions.Add(TEXT("Hair Color"))
```

<a id="sym-1335855"></a>

## UMaterialExpressionMapARPassthroughCameraUV::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21246 · function

```
int32 UMaterialExpressionMapARPassthroughCameraUV::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21246–21257

```
21248 Если (!Coordinates.GetTracedInput().Expression)
21250   Возвращает CompilerError(Compiler, TEXT("UV input missing"))
21252 Иначе
21254   Объявляет — int32 Index = Coordinates.Compile(Compiler);
21255   Возвращает Compiler->MapARPassthroughCameraUV(Index)
```

<a id="sym-1335856"></a>

## UMaterialExpressionMapARPassthroughCameraUV::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21259 · function

```
void UMaterialExpressionMapARPassthroughCameraUV::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21259–21262

```
21261 Вызывает OutCaptions.Add(TEXT("Map AR Passthrough Camera UVs"))
```

<a id="sym-1335857"></a>

## UMaterialExpressionShadingModel::UMaterialExpressionShadingModel

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21267 · function

```
UMaterialExpressionShadingModel::UMaterialExpressionShadingModel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21267–21279

```
21268 Инициализирует — : Super(ObjectInitializer)
21270 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21272   Вызывает MenuCategories.Add(LOCTEXT("Shading Model", "Shading Model"))
21274   Записывает в bShowOutputNameOnPin значение true
21276   Вызывает Outputs.Reset()
21277   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
```

<a id="sym-1335858"></a>

## UMaterialExpressionShadingModel::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21282 · function

```
int32 UMaterialExpressionShadingModel::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->ShadingModel с аргументами ShadingModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21282–21286

```
21285 Возвращает Compiler->ShadingModel(ShadingModel)
```

<a id="sym-1335859"></a>

## UMaterialExpressionShadingModel::CompilePreview

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21288 · function

```
int32 UMaterialExpressionShadingModel::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compiler->Constant с аргументами 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21288–21291

```
21290 Возвращает Compiler->Constant(0.f)
```

<a id="sym-1335860"></a>

## UMaterialExpressionShadingModel::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21293 · function

```
void UMaterialExpressionShadingModel::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21293–21303

```
21295 Объявляет — const UEnum* ShadingModelEnum = FindObject<UEnum>(nullptr, TEXT("Engine.EMaterialShadingModel"));
21296 Вызывает check(ShadingModelEnum)
21298 Объявляет — const FString ShadingModelDisplayName = ShadingModelEnum->GetDisplayNameTextByValue(ShadingModel).ToString();
21301 Вызывает OutCaptions.Add(ShadingModelDisplayName)
21302 Вызывает OutCaptions.Add(TEXT("Shading Model"))
```

<a id="sym-1335861"></a>

## UMaterialExpressionShadingModel::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21305 · function

```
EMaterialValueType UMaterialExpressionShadingModel::GetOutputValueType(int32 OutputIndex)
```

AST · строки 21305–21308

```
21307 Возвращает MCT_ShadingModel
```

<a id="sym-1335862"></a>

## UMaterialExpressionSingleLayerWaterMaterialOutput::UMaterialExpressionSingleLayerWaterMaterialOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21311 · function

```
UMaterialExpressionSingleLayerWaterMaterialOutput::UMaterialExpressionSingleLayerWaterMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21311–21317

```
21312 Инициализирует — : Super(ObjectInitializer)
21314 Ветка препроцессора — #if WITH_EDITOR
21315   Вызывает Outputs.Reset()
```

<a id="sym-1335863"></a>

## UMaterialExpressionSingleLayerWaterMaterialOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21321 · function

```
int32 UMaterialExpressionSingleLayerWaterMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21321–21352

```
21323 Объявляет — int32 CodeInput = INDEX_NONE;
21325 Объявляет — const bool bSubstrate = Substrate::IsSubstrateEnabled();
21327 Если (!ScatteringCoefficients.IsConnected() && !AbsorptionCoefficients.IsConnected() && !PhaseG.IsConnected() && !bSubstrate)
21330   Вызывает Compiler->Error(TEXT("No inputs to Single Layer Water Material."))
21334 Если (OutputIndex == 0)
21336   Записывает в CodeInput значение ScatteringCoefficients.IsConnected() ? ScatteringCoefficients.Compile(Compiler) : Compiler->Constant3(0.f, 0.f, 0.f)
21338 Иначе
21338   Если (OutputIndex == 1)
21340     Записывает в CodeInput значение AbsorptionCoefficients.IsConnected() ? AbsorptionCoefficients.Compile(Compiler) : Compiler->Constant3(0.f, 0.f, 0.f)
21342   Иначе
21342     Если (OutputIndex == 2)
21344       Записывает в CodeInput значение PhaseG.IsConnected() ? PhaseG.Compile(Compiler) : Compiler->Constant(0.f)
21346     Иначе
21346       Если (OutputIndex == 3)
21348         Записывает в CodeInput значение ColorScaleBehindWater.IsConnected() ? ColorScaleBehindWater.Compile(Compiler) : Compiler->Constant(1.f)
21351 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335864"></a>

## UMaterialExpressionSingleLayerWaterMaterialOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21354 · function

```
void UMaterialExpressionSingleLayerWaterMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21354–21357

```
21356 Вызывает OutCaptions.Add(FString("Single Layer Water Material"))
```

<a id="sym-1335865"></a>

## UMaterialExpressionSingleLayerWaterMaterialOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21361 · function

```
int32 UMaterialExpressionSingleLayerWaterMaterialOutput::GetNumOutputs() const
```

AST · строки 21361–21364

```
21363 Возвращает 4
```

<a id="sym-1335866"></a>

## UMaterialExpressionSingleLayerWaterMaterialOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21366 · function

```
FString UMaterialExpressionSingleLayerWaterMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetSingleLayerWaterMaterialOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21366–21369

```
21368 Возвращает TEXT("GetSingleLayerWaterMaterialOutput")
```

<a id="sym-1335867"></a>

## UMaterialExpressionSingleLayerWaterMaterialOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21371 · function

```
FString UMaterialExpressionSingleLayerWaterMaterialOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Single Layer Water Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21371–21374

```
21373 Возвращает TEXT("Single Layer Water Material")
```

<a id="sym-1335868"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::UMaterialExpressionVolumetricAdvancedMaterialOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21381 · function

```
UMaterialExpressionVolumetricAdvancedMaterialOutput::UMaterialExpressionVolumetricAdvancedMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21381–21387

```
21382 Инициализирует — : Super(ObjectInitializer)
21384 Ветка препроцессора — #if WITH_EDITOR
21385   Вызывает Outputs.Reset()
```

<a id="sym-1335869"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21391 · function

```
int32 UMaterialExpressionVolumetricAdvancedMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21391–21429

```
21393 Объявляет — int32 CodeInput = INDEX_NONE;
21396 Если (OutputIndex == 0)
21398   Записывает в CodeInput значение PhaseG.IsConnected() ? PhaseG.Compile(Compiler) : Compiler->Constant(ConstPhaseG)
21400 Иначе
21400   Если (OutputIndex == 1)
21402     Записывает в CodeInput значение PhaseG2.IsConnected() ? PhaseG2.Compile(Compiler) : Compiler->Constant(ConstPhaseG2)
21404   Иначе
21404     Если (OutputIndex == 2)
21406       Записывает в CodeInput значение PhaseBlend.IsConnected() ? PhaseBlend.Compile(Compiler) : Compiler->Constant(ConstPhaseBlend)
21408     Иначе
21408       Если (OutputIndex == 3)
21410         Записывает в CodeInput значение MultiScatteringContribution.IsConnected() ? MultiScatteringContribution.Compile(Compiler) : Compiler->Constant(ConstMultiScatteringContribution)
21412       Иначе
21412         Если (OutputIndex == 4)
21414           Записывает в CodeInput значение MultiScatteringOcclusion.IsConnected() ? MultiScatteringOcclusion.Compile(Compiler) : Compiler->Constant(ConstMultiScatteringOcclusion)
21416         Иначе
21416           Если (OutputIndex == 5)
21418             Записывает в CodeInput значение MultiScatteringEccentricity.IsConnected() ? MultiScatteringEccentricity.Compile(Compiler) : Compiler->Constant(ConstMultiScatteringEccentricity)
21420           Иначе
21420             Если (OutputIndex == 6)
21422               Записывает в CodeInput значение ConservativeDensity.IsConnected() ? ConservativeDensity.Compile(Compiler) : Compiler->Constant3(1.0f, 1.0f, 1.0f)
21425               Записывает в CodeInput значение Compiler->ForceCast(CodeInput, MCT_Float4)
21428 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335870"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21431 · function

```
void UMaterialExpressionVolumetricAdvancedMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21431–21434

```
21433 Вызывает OutCaptions.Add(FString("Volumetric Advanced Output"))
```

<a id="sym-1335871"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::GetEvaluatePhaseOncePerSample

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21436 · function

```
bool UMaterialExpressionVolumetricAdvancedMaterialOutput::GetEvaluatePhaseOncePerSample() const
```

AST · строки 21436–21439

```
21438 Возвращает PerSamplePhaseEvaluation && (PhaseG.IsConnected() || PhaseG2.IsConnected() || PhaseBlend.IsConnected())
```

<a id="sym-1335872"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::GetMultiScatteringApproximationOctaveCount

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21441 · function

```
uint32 UMaterialExpressionVolumetricAdvancedMaterialOutput::GetMultiScatteringApproximationOctaveCount() const
```

AST · строки 21441–21444

```
21443 Возвращает MultiScatteringApproximationOctaveCount
```

<a id="sym-1335873"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21448 · function

```
int32 UMaterialExpressionVolumetricAdvancedMaterialOutput::GetNumOutputs() const
```

AST · строки 21448–21451

```
21450 Возвращает 7
```

<a id="sym-1335874"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21453 · function

```
FString UMaterialExpressionVolumetricAdvancedMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetVolumetricAdvancedMaterialOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21453–21456

```
21455 Возвращает TEXT("GetVolumetricAdvancedMaterialOutput")
```

<a id="sym-1335875"></a>

## UMaterialExpressionVolumetricAdvancedMaterialOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21458 · function

```
FString UMaterialExpressionVolumetricAdvancedMaterialOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Volumetric Advanced Ouput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21458–21461

```
21460 Возвращает TEXT("Volumetric Advanced Ouput")
```

<a id="sym-1335876"></a>

## UMaterialExpressionVolumetricAdvancedMaterialInput::UMaterialExpressionVolumetricAdvancedMaterialInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21468 · function

```
UMaterialExpressionVolumetricAdvancedMaterialInput::UMaterialExpressionVolumetricAdvancedMaterialInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21468–21478

```
21469 Инициализирует — : Super(ObjectInitializer)
21471 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21472   Записывает в bShowOutputNameOnPin значение true
21474   Вызывает Outputs.Reset()
21475   Вызывает Outputs.Add(FExpressionOutput(TEXT("ConservativeDensity as Float3")))
21476   Вызывает Outputs.Add(FExpressionOutput(TEXT("ConservativeDensity as Float4")))
```

<a id="sym-1335877"></a>

## UMaterialExpressionVolumetricAdvancedMaterialInput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21481 · function

```
int32 UMaterialExpressionVolumetricAdvancedMaterialInput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21481–21493

```
21483 Если (OutputIndex == 0)
21485   Возвращает Compiler->ForceCast(Compiler->GetVolumeSampleConservativeDensity(), MCT_Float3)
21487 Иначе
21487   Если (OutputIndex == 1)
21489     Возвращает Compiler->GetVolumeSampleConservativeDensity()
21492 Возвращает Compiler->Errorf(TEXT("Invalid input parameter"))
```

<a id="sym-1335878"></a>

## UMaterialExpressionVolumetricAdvancedMaterialInput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21495 · function

```
void UMaterialExpressionVolumetricAdvancedMaterialInput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21495–21498

```
21497 Вызывает OutCaptions.Add(TEXT("Volumetric Advanced Input"))
```

<a id="sym-1335879"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21506 · function

```
UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21506–21512

```
21507 Инициализирует — : Super(ObjectInitializer)
21509 Ветка препроцессора — #if WITH_EDITOR
21510   Вызывает Outputs.Reset()
```

<a id="sym-1335880"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21516 · function

```
int32 UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21516–21526

```
21518 Объявляет — int32 CodeInput = INDEX_NONE;
21520 Если (OutputIndex == 0)
21522   Записывает в CodeInput значение ContainsMatter.IsConnected() ? ContainsMatter.Compile(Compiler) : Compiler->Constant(1.0f)
21525 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335881"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21528 · function

```
void UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21528–21531

```
21530 Вызывает OutCaptions.Add(FString("Volumetric Cloud Empty Space Skipping Output <Experimental>"))
```

<a id="sym-1335882"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21533 · function

```
EMaterialValueType UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetOutputValueType(int32 OutputIndex)
```

AST · строки 21533–21536

```
21535 Возвращает MCT_Float1
```

<a id="sym-1335883"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21540 · function

```
int32 UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetNumOutputs() const
```

AST · строки 21540–21543

```
21542 Возвращает 1
```

<a id="sym-1335884"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21545 · function

```
FString UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetVolumetricCloudEmptySpaceSkippingOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21545–21548

```
21547 Возвращает TEXT("GetVolumetricCloudEmptySpaceSkippingOutput")
```

<a id="sym-1335885"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21550 · function

```
FString UMaterialExpressionVolumetricCloudEmptySpaceSkippingOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Volumetric Cloud Empty Space Skipping Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21550–21553

```
21552 Возвращает TEXT("Volumetric Cloud Empty Space Skipping Output")
```

<a id="sym-1335886"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21560 · function

```
UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21560–21570

```
21561 Инициализирует — : Super(ObjectInitializer)
21563 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21564   Записывает в bShowOutputNameOnPin значение true
21566   Вызывает Outputs.Reset()
21567   Вызывает Outputs.Add(FExpressionOutput(TEXT("Sphere Center")))
21568   Вызывает Outputs.Add(FExpressionOutput(TEXT("Sphere Radius")))
```

<a id="sym-1335887"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21573 · function

```
void UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21573–21576

```
21575 Вызывает OutCaptions.Add(TEXT("Volumetric Cloud Empty Space Skipping Input <Experimental>"))
```

<a id="sym-1335888"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21578 · function

```
void UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 21578–21591

```
21580 Если (OutputIndex == 0)
21582   Вызывает OutToolTip.Add(TEXT("The position of the center of the spherical area considered for empty space skipping. When evaluating cloud for empty space skipping, this output returns the same as the WorldPosition node."))
21583   Завершает вызов без значения
21585 Иначе
21585   Если (OutputIndex == 1)
21587     Вызывает OutToolTip.Add(TEXT("The radius of the spherical area considered for empty space skipping."))
21588     Завершает вызов без значения
21590 Вызывает Super::GetConnectorToolTip(InputIndex, OutputIndex, OutToolTip)
```

<a id="sym-1335889"></a>

## UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21593 · function

```
EMaterialValueType UMaterialExpressionVolumetricCloudEmptySpaceSkippingInput::GetInputValueType(int32 InputIndex)
```

AST · строки 21593–21604

```
21595 Если (InputIndex == 0)
21597   Возвращает MCT_Float3
21599 Иначе
21599   Если (InputIndex == 1)
21601     Возвращает MCT_Float1
21603 Возвращает MCT_Unknown
```

<a id="sym-1335890"></a>

## UMaterialExpressionReflectionCapturePassSwitch::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21612 · function

```
int32 UMaterialExpressionReflectionCapturePassSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21612–21629

```
21614 Если (!Default.GetTracedInput().Expression)
21616   Возвращает Compiler->Errorf(TEXT("Missing input Default"))
21618 Иначе
21618   Если (!Reflection.GetTracedInput().Expression)
21620     Возвращает Compiler->Errorf(TEXT("Missing input Reflection"))
21622   Иначе
21624     Объявляет — const int32 Arg1 = Default.Compile(Compiler);
21625     Объявляет — const int32 Arg2 = Reflection.Compile(Compiler);
21627     Возвращает Compiler->ReflectionCapturePassSwitch(Arg1, Arg2)
```

<a id="sym-1335891"></a>

## UMaterialExpressionReflectionCapturePassSwitch::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21631 · function

```
void UMaterialExpressionReflectionCapturePassSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21631–21634

```
21633 Вызывает OutCaptions.Add(TEXT("Reflection Capture Pass Switch"))
```

<a id="sym-1335892"></a>

## UMaterialExpressionReflectionCapturePassSwitch::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21636 · function

```
void UMaterialExpressionReflectionCapturePassSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 21636–21639

```
21638 Вызывает ConvertToMultilineToolTip(TEXT("Allows material to define specialized behavior when being rendered into reflection capture views."), 40, OutToolTip)
```

<a id="sym-1335893"></a>

## UMaterialExpressionCloudSampleAttribute::UMaterialExpressionCloudSampleAttribute

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21648 · function

```
UMaterialExpressionCloudSampleAttribute::UMaterialExpressionCloudSampleAttribute(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21648–21660

```
21649 Инициализирует — : Super(ObjectInitializer)
21651 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21652   Записывает в bShowOutputNameOnPin значение true
21654   Вызывает Outputs.Reset()
21655   Вызывает Outputs.Add(FExpressionOutput(TEXT("Altitude")))
21656   Вызывает Outputs.Add(FExpressionOutput(TEXT("AltitudeInLayer")))
21657   Вызывает Outputs.Add(FExpressionOutput(TEXT("NormAltitudeInLayer")))
21658   Вызывает Outputs.Add(FExpressionOutput(TEXT("ShadowSampleDistance")))
```

<a id="sym-1335894"></a>

## UMaterialExpressionCloudSampleAttribute::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21663 · function

```
void UMaterialExpressionCloudSampleAttribute::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21663–21666

```
21665 Вызывает OutCaptions.Add(TEXT("Cloud Sample Attributes"))
```

<a id="sym-1335895"></a>

## UMaterialExpressionCloudSampleAttribute::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21668 · function

```
void UMaterialExpressionCloudSampleAttribute::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST · строки 21668–21671

```
21670 Вызывает ConvertToMultilineToolTip(TEXT("Cloud sample attributes.\n- Altitude is the sample atlitude relative to the planet ground (centimeters).\n- AltitudeInLayer is the sample atlitude relative to the cloud layer bottom altitude (centimeters).\n- NormAltitudeInLayer is the normalised sample altitude within the cloud layer (0=bottom, 1=top).\n- ShadowSampleDistance is 0.0 if the sample is used to trace the cloud in view (primary view ray sample). If it is used to trace volumetric shadows, then it is greater than 0.0 and it represents the shadow sample distance in centimeter from the primary view ray sample (during secondary ray marching or Beer shadow map generation): This can help tweaking the shadow strength, skip some code using dynamic branching or sample texture lower mipmaps."), 80, OutToolTip)
```

<a id="sym-1335896"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::UMaterialExpressionThinTranslucentMaterialOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21679 · function

```
UMaterialExpressionThinTranslucentMaterialOutput::UMaterialExpressionThinTranslucentMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21679–21685

```
21680 Инициализирует — : Super(ObjectInitializer)
21682 Ветка препроцессора — #if WITH_EDITOR
21683   Вызывает Outputs.Reset()
```

<a id="sym-1335897"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21689 · function

```
int32 UMaterialExpressionThinTranslucentMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21689–21704

```
21691 Объявляет — int32 CodeInput = INDEX_NONE;
21694 Если (OutputIndex == 0)
21696   Записывает в CodeInput значение TransmittanceColor.IsConnected() ? TransmittanceColor.Compile(Compiler) : Compiler->Constant3(0.5f, 0.5f, 0.5f)
21698 Если (OutputIndex == 1)
21700   Записывает в CodeInput значение SurfaceCoverage.IsConnected() ? SurfaceCoverage.Compile(Compiler) : Compiler->Constant(1.0f)
21703 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335898"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21706 · function

```
void UMaterialExpressionThinTranslucentMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21706–21709

```
21708 Вызывает OutCaptions.Add(FString("Thin Translucent Material"))
```

<a id="sym-1335899"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21711 · function

```
EMaterialValueType UMaterialExpressionThinTranslucentMaterialOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 21711–21723

```
21713 Выбор ветви — switch (InputIndex)
21715   Ветка 0
21716     Возвращает MCT_Float3
21717   Ветка 1
21718     Возвращает MCT_Float1
21721 Вызывает check(false)
21722 Возвращает MCT_Float1
```

<a id="sym-1335900"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21727 · function

```
int32 UMaterialExpressionThinTranslucentMaterialOutput::GetNumOutputs() const
```

AST · строки 21727–21730

```
21729 Возвращает 2
```

<a id="sym-1335901"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21732 · function

```
FString UMaterialExpressionThinTranslucentMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetThinTranslucentMaterialOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21732–21735

```
21734 Возвращает TEXT("GetThinTranslucentMaterialOutput")
```

<a id="sym-1335902"></a>

## UMaterialExpressionThinTranslucentMaterialOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21737 · function

```
FString UMaterialExpressionThinTranslucentMaterialOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Thin Translucent Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21737–21740

```
21739 Возвращает TEXT("Thin Translucent Material")
```

<a id="sym-1335903"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::UMaterialExpressionAbsorptionMediumMaterialOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21745 · function

```
UMaterialExpressionAbsorptionMediumMaterialOutput::UMaterialExpressionAbsorptionMediumMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21745–21751

```
21746 Инициализирует — : Super(ObjectInitializer)
21748 Ветка препроцессора — #if WITH_EDITOR
21749   Вызывает Outputs.Reset()
```

<a id="sym-1335904"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21755 · function

```
int32 UMaterialExpressionAbsorptionMediumMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21755–21765

```
21757 Объявляет — int32 CodeInput = INDEX_NONE;
21759 Если (OutputIndex == 0)
21761   Записывает в CodeInput значение TransmittanceColor.IsConnected() ? TransmittanceColor.Compile(Compiler) : Compiler->Constant3(1.0f, 1.0f, 1.0f)
21764 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335905"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21767 · function

```
void UMaterialExpressionAbsorptionMediumMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21767–21770

```
21769 Вызывает OutCaptions.Add(FString("Absorption Medium (Path Tracer Only)"))
```

<a id="sym-1335906"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21774 · function

```
int32 UMaterialExpressionAbsorptionMediumMaterialOutput::GetNumOutputs() const
```

AST · строки 21774–21777

```
21776 Возвращает 1
```

<a id="sym-1335907"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21779 · function

```
FString UMaterialExpressionAbsorptionMediumMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetAbsorptionMediumMaterialOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21779–21782

```
21781 Возвращает TEXT("GetAbsorptionMediumMaterialOutput")
```

<a id="sym-1335908"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21784 · function

```
FString UMaterialExpressionAbsorptionMediumMaterialOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Absorption Medium". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21784–21787

```
21786 Возвращает TEXT("Absorption Medium")
```

<a id="sym-1335909"></a>

## UMaterialExpressionSceneDepthWithoutWater::UMaterialExpressionSceneDepthWithoutWater

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21792 · function

```
UMaterialExpressionSceneDepthWithoutWater::UMaterialExpressionSceneDepthWithoutWater()
```

AST · строки 21792–21802

```
21794 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21795   Вызывает MenuCategories.Add(LOCTEXT("Water", "Water"))
21797   Вызывает Outputs.Reset()
21798   Вызывает Outputs.Add(FExpressionOutput(TEXT(""), 1, 1, 0, 0, 0))
21801 Записывает в ConstInput значение FVector2D(0.f, 0.f)
```

<a id="sym-1335910"></a>

## UMaterialExpressionSceneDepthWithoutWater::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21805 · function

```
int32 UMaterialExpressionSceneDepthWithoutWater::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21805–21833

```
21807 Объявляет — int32 OffsetIndex = INDEX_NONE;
21808 Объявляет — int32 CoordinateIndex = INDEX_NONE;
21809 Объявляет — bool bUseOffset = false;
21811 Если (InputMode == EMaterialSceneAttributeInputMode::OffsetFraction)
21813   Если (Input.GetTracedInput().Expression)
21815     Записывает в OffsetIndex значение Input.Compile(Compiler)
21817   Иначе
21819     Записывает в OffsetIndex значение Compiler->Constant2(ConstInput.X, ConstInput.Y)
21821   Записывает в bUseOffset значение true
21823 Иначе
21823   Если (InputMode == EMaterialSceneAttributeInputMode::Coordinates)
21825     Если (Input.GetTracedInput().Expression)
21827       Записывает в CoordinateIndex значение Input.Compile(Compiler)
21831 Объявляет — int32 Result = Compiler->SceneDepthWithoutWater(OffsetIndex, CoordinateIndex, bUseOffset, FallbackDepth);
21832 Возвращает Result
```

<a id="sym-1335911"></a>

## UMaterialExpressionSceneDepthWithoutWater::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21835 · function

```
void UMaterialExpressionSceneDepthWithoutWater::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21835–21838

```
21837 Вызывает OutCaptions.Add(TEXT("Scene Depth Without Water"))
```

<a id="sym-1335912"></a>

## UMaterialExpressionSceneDepthWithoutWater::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21840 · function

```
FName UMaterialExpressionSceneDepthWithoutWater::GetInputName(int32 InputIndex) const
```

AST · строки 21840–21850

```
21842 Если (InputIndex == 0)
21845   Объявляет — FByteProperty* InputModeProperty = FindFProperty<FByteProperty>(UMaterialExpressionSceneDepthWithoutWater::StaticClass(), GET_MEMBER_NAME_STRING_CHECKED(ThisClass, InputMode));
21847   Возвращает *InputModeProperty->Enum->GetNameStringByValue((int64)InputMode.GetValue())
21849 Возвращает NAME_None
```

<a id="sym-1335913"></a>

## UMaterialExpressionIfThenElse::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21855 · function

```
int32 UMaterialExpressionIfThenElse::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21855–21880

```
21857 Если (!Condition.GetTracedInput().Expression)
21859   Возвращает Compiler->Errorf(TEXT("Missing IfThenElse Condition input"))
21861 Если (!True.GetTracedInput().Expression)
21863   Возвращает Compiler->Errorf(TEXT("Missing IfThenElse True input"))
21865 Если (!False.GetTracedInput().Expression)
21867   Возвращает Compiler->Errorf(TEXT("Missing IfThenElse False input"))
21870 Объявляет — const int32 ConditionCode = Condition.Compile(Compiler);
21871 Объявляет — const int32 TrueCode = True.Compile(Compiler);
21872 Объявляет — const int32 FalseCode = False.Compile(Compiler);
21874 Если (ConditionCode == INDEX_NONE || TrueCode == INDEX_NONE || FalseCode == INDEX_NONE)
21876   Возвращает INDEX_NONE
21879 Возвращает Compiler->DynamicBranch(ConditionCode, TrueCode, FalseCode)
```

<a id="sym-1335914"></a>

## UMaterialExpressionIfThenElse::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21882 · function

```
void UMaterialExpressionIfThenElse::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21882–21885

```
21884 Вызывает OutCaptions.Add(TEXT("If"))
```

<a id="sym-1335915"></a>

## UMaterialExpressionIfThenElse::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21887 · function

```
EMaterialValueType UMaterialExpressionIfThenElse::GetInputValueType(int32 InputIndex)
```

AST · строки 21887–21896

```
21889 Выбор ветви — switch (InputIndex)
21891   Ветка 0
21891     Возвращает MCT_Bool
21892   Ветка 1
21892     Возвращает MCT_Unknown
21893   Ветка 2
21893     Возвращает MCT_Unknown
21894   Ветка default
21894     Вызывает checkNoEntry()
21894     Возвращает {}
```

<a id="sym-1335916"></a>

## UMaterialExpressionIfThenElse::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21898 · function

```
EMaterialValueType UMaterialExpressionIfThenElse::GetOutputValueType(int32 OutputIndex)
```

AST · строки 21898–21901

```
21900 Возвращает MCT_Unknown
```

<a id="sym-1335917"></a>

## UMaterialExpressionSkyLightEnvMapSample::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21909 · function

```
int32 UMaterialExpressionSkyLightEnvMapSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21909–21924

```
21911 Объявляет — int32 DirectionCodeChunk = Direction.GetTracedInput().Expression ? Direction.Compile(Compiler) : Compiler->Constant3(0.0f, 0.0f, 1.0f);
21912 Объявляет — int32 RoughnessCodeChunk = Roughness.GetTracedInput().Expression ? Roughness.Compile(Compiler) : Compiler->Constant(0.0f);
21914 Если (DirectionCodeChunk == INDEX_NONE)
21916   Возвращает Compiler->Errorf(TEXT("Direction input graph could not be evaluated for SkyLightEnvMapSample."))
21918 Если (RoughnessCodeChunk == INDEX_NONE)
21920   Возвращает Compiler->Errorf(TEXT("Roughness input graph could not be evaluated for SkyLightEnvMapSample."))
21923 Возвращает Compiler->SkyLightEnvMapSample(DirectionCodeChunk, RoughnessCodeChunk)
```

<a id="sym-1335918"></a>

## UMaterialExpressionSkyLightEnvMapSample::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21926 · function

```
void UMaterialExpressionSkyLightEnvMapSample::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21926–21929

```
21928 Вызывает OutCaptions.Add(TEXT("Sky Light Env Map Sample"))
```

<a id="sym-1335919"></a>

## UMaterialExpressionSparseVolumeTextureBase::GetReferencedTexture

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21935 · function

```
UObject * UMaterialExpressionSparseVolumeTextureBase::GetReferencedTexture() const
```

AST · строки 21935–21938

```
21937 Возвращает SparseVolumeTexture
```

<a id="sym-1335920"></a>

## UMaterialExpressionSparseVolumeTextureObject::UMaterialExpressionSparseVolumeTextureObject

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21944 · function

```
UMaterialExpressionSparseVolumeTextureObject::UMaterialExpressionSparseVolumeTextureObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21944–21954

```
21945 Инициализирует — : Super(ObjectInitializer)
21947 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21948   Вызывает Outputs.Empty()
21949   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
21951   Записывает в bCollapsed значение true
21952   Записывает в bHidePreviewWindow значение true
```

<a id="sym-1335921"></a>

## UMaterialExpressionSparseVolumeTextureObject::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21958 · function

```
void UMaterialExpressionSparseVolumeTextureObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21958–21970

```
21961 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, SparseVolumeTexture))
21963   Если (SparseVolumeTexture != nullptr)
21965     Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
21969 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335922"></a>

## UMaterialExpressionSparseVolumeTextureObject::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21972 · function

```
int32 UMaterialExpressionSparseVolumeTextureObject::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 21972–21981

```
21974 Если (!SparseVolumeTexture)
21976   Возвращает CompilerError(Compiler, TEXT("Requires valid SparseVolumeTexture"))
21979 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
21980 Возвращает Compiler->SparseVolumeTexture(SparseVolumeTexture, TextureReferenceIndex, SAMPLERTYPE_LinearColor)
```

<a id="sym-1335923"></a>

## UMaterialExpressionSparseVolumeTextureObject::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21983 · function

```
void UMaterialExpressionSparseVolumeTextureObject::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 21983–21986

```
21985 Вызывает OutCaptions.Add(TEXT("SparseVolumeTexture Object"))
```

<a id="sym-1335924"></a>

## UMaterialExpressionSparseVolumeTextureObject::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21988 · function

```
EMaterialValueType UMaterialExpressionSparseVolumeTextureObject::GetOutputValueType(int32 OutputIndex)
```

AST · строки 21988–21991

```
21990 Возвращает MCT_SparseVolumeTexture
```

<a id="sym-1335925"></a>

## UMaterialExpressionSparseVolumeTextureObjectParameter::UMaterialExpressionSparseVolumeTextureObjectParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 21999 · function

```
UMaterialExpressionSparseVolumeTextureObjectParameter::UMaterialExpressionSparseVolumeTextureObjectParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21999–22011

```
22000 Инициализирует — : Super(ObjectInitializer)
22002 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22003   Вызывает Outputs.Empty()
22004   Вызывает Outputs.Add(FExpressionOutput(TEXT("")))
22007 Ветка препроцессора — #if WITH_EDITOR
22009   Вызывает CachedInputs.Empty()
```

<a id="sym-1335926"></a>

## UMaterialExpressionSparseVolumeTextureObjectParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22015 · function

```
void UMaterialExpressionSparseVolumeTextureObjectParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22015–22019

```
22017 Вызывает OutCaptions.Add(TEXT("Param Tex Object"))
22018 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1335927"></a>

## UMaterialExpressionSparseVolumeTextureObjectParameter::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22021 · function

```
int32 UMaterialExpressionSparseVolumeTextureObjectParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22021–22030

```
22023 Если (!SparseVolumeTexture)
22025   Возвращает CompilerError(Compiler, TEXT("Requires valid SparseVolumeTexture"))
22028 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
22029 Возвращает Compiler->SparseVolumeTextureParameter(ParameterName, SparseVolumeTexture, TextureReferenceIndex, SAMPLERTYPE_LinearColor)
```

<a id="sym-1335928"></a>

## UMaterialExpressionSparseVolumeTextureObjectParameter::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22032 · function

```
EMaterialValueType UMaterialExpressionSparseVolumeTextureObjectParameter::GetOutputValueType(int32 OutputIndex)
```

AST · строки 22032–22035

```
22034 Возвращает MCT_SparseVolumeTexture
```

<a id="sym-1335929"></a>

## UMaterialExpressionSparseVolumeTextureSample::UMaterialExpressionSparseVolumeTextureSample

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22044 · function

```
UMaterialExpressionSparseVolumeTextureSample::UMaterialExpressionSparseVolumeTextureSample(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22044–22054

```
22045 Инициализирует — : Super(ObjectInitializer)
22047 Ветка препроцессора — #if WITH_EDITOR
22048   Вызывает Outputs.Reset()
22049   Вызывает Outputs.Add(FExpressionOutput(TEXT("Attributes A"), 1, 1, 1, 1, 1))
22050   Вызывает Outputs.Add(FExpressionOutput(TEXT("Attributes B"), 1, 1, 1, 1, 1))
22051   Записывает в bShowOutputNameOnPin значение true
22052   Записывает в bShowMaskColorsOnPin значение false
```

<a id="sym-1335930"></a>

## UMaterialExpressionSparseVolumeTextureSample::CanEditChange

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22058 · function

```
bool UMaterialExpressionSparseVolumeTextureSample::CanEditChange(const FProperty * InProperty) const
```

AST · строки 22058–22077

```
22060 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
22061 Если (bIsEditable && InProperty != nullptr)
22063   Объявляет — FName PropertyFName = InProperty->GetFName();
22065   Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionSparseVolumeTextureSample, ConstMipValue))
22067     Записывает в bIsEditable значение MipValueMode == TMVM_MipLevel || MipValueMode == TMVM_MipBias
22069   Иначе
22069     Если (PropertyFName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionSparseVolumeTextureSample, SparseVolumeTexture))
22072       Записывает в bIsEditable значение TextureObject.GetTracedInput().Expression == nullptr
22076 Возвращает bIsEditable
```

<a id="sym-1335931"></a>

## UMaterialExpressionSparseVolumeTextureSample::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22079 · function

```
void UMaterialExpressionSparseVolumeTextureSample::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22079–22082

```
22081 Вызывает Super::PostLoad()
```

<a id="sym-1335932"></a>

## UMaterialExpressionSparseVolumeTextureSample::GetInputsView

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22084 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionSparseVolumeTextureSample::GetInputsView()
```

AST · строки 22084–22093

```
22086 Вызывает CachedInputs.Empty()
22087 Объявляет — uint32 InputIndex = 0;
22088 Цикл с условием — while (FExpressionInput* Ptr = GetInput(InputIndex++))
22090   Вызывает CachedInputs.Add(Ptr)
22092 Возвращает CachedInputs
```

<a id="sym-1335933"></a>

## UMaterialExpressionSparseVolumeTextureSample::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22095 · function

```
void UMaterialExpressionSparseVolumeTextureSample::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22095–22115

```
22098 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(ThisClass, SparseVolumeTexture))
22100   Если (SparseVolumeTexture != nullptr)
22102     Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
22106 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, MipValueMode))
22108   Если (GraphNode)
22110     Вызывает GraphNode->ReconstructNode()
22114 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335934"></a>

## UMaterialExpressionSparseVolumeTextureSample::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22117 · function

```
EMaterialValueType UMaterialExpressionSparseVolumeTextureSample::GetOutputValueType(int32 OutputIndex)
```

AST · строки 22117–22128

```
22119 Выбор ветви — switch (OutputIndex)
22121   Ветка 0
22122   Ветка 1
22123     Возвращает MCT_Float
22126 Вызывает check(false)
22127 Возвращает MCT_Float1
```

<a id="sym-1335935"></a>

## UMaterialExpressionSparseVolumeTextureSample::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22132 · function

```
FExpressionInput * UMaterialExpressionSparseVolumeTextureSample::GetInput(int32 InputIndex)
```

AST · строки 22132–22149

```
22134 Вызывает IF_INPUT_RETURN(Coordinates)
22136 Вызывает IF_INPUT_RETURN(TextureObject)
22138 Если (MipValueMode == TMVM_Derivative)
22140   Вызывает IF_INPUT_RETURN(CoordinatesDX)
22141   Вызывает IF_INPUT_RETURN(CoordinatesDY)
22143 Иначе
22143   Если (MipValueMode != TMVM_None)
22145     Вызывает IF_INPUT_RETURN(MipValue)
22148 Возвращает nullptr
```

<a id="sym-1335936"></a>

## UMaterialExpressionSparseVolumeTextureSample::GetInputName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22154 · function

```
FName UMaterialExpressionSparseVolumeTextureSample::GetInputName(int32 InputIndex) const
```

AST · строки 22154–22181

```
22157 Вызывает IF_INPUT_RETURN(TEXT("Coordinates"))
22160 Вызывает IF_INPUT_RETURN(TEXT("TextureObject"))
22162 Если (MipValueMode == TMVM_MipLevel)
22165   Вызывает IF_INPUT_RETURN(TEXT("MipLevel"))
22167 Иначе
22167   Если (MipValueMode == TMVM_MipBias)
22170     Вызывает IF_INPUT_RETURN(TEXT("MipBias"))
22172   Иначе
22172     Если (MipValueMode == TMVM_Derivative)
22175       Вызывает IF_INPUT_RETURN(TEXT("DDX(UVs)"))
22177       Вызывает IF_INPUT_RETURN(TEXT("DDY(UVs)"))
22180 Возвращает TEXT("")
```

<a id="sym-1335937"></a>

## UMaterialExpressionSparseVolumeTextureSample::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22187 · function

```
EMaterialValueType UMaterialExpressionSparseVolumeTextureSample::GetInputValueType(int32 InputIndex)
```

AST · строки 22187–22209

```
22190 Вызывает IF_INPUT_RETURN(MCT_Float3)
22193 Вызывает IF_INPUT_RETURN(MCT_SparseVolumeTexture)
22195 Если (MipValueMode == TMVM_MipLevel || MipValueMode == TMVM_MipBias)
22198   Вызывает IF_INPUT_RETURN(MCT_Float)
22200 Иначе
22200   Если (MipValueMode == TMVM_Derivative)
22203     Вызывает IF_INPUT_RETURN(MCT_Float)
22205     Вызывает IF_INPUT_RETURN(MCT_Float)
22208 Возвращает MCT_Unknown
```

<a id="sym-1335938"></a>

## UMaterialExpressionSparseVolumeTextureSample::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22212 · function

```
int32 UMaterialExpressionSparseVolumeTextureSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22212–22296

```
22214 Объявляет — UMaterialExpression* InputExpression = TextureObject.GetTracedInput().Expression;
22216 Если (SparseVolumeTexture || InputExpression)
22218   Объявляет — const bool bIsParameter = HasAParameterName() && GetParameterName().IsValid() && !GetParameterName().IsNone();
22220   Объявляет — int32 SparseVolumeTextureIndex = INDEX_NONE;
22221   Если (InputExpression)
22223     Записывает в SparseVolumeTextureIndex значение TextureObject.Compile(Compiler)
22225   Иначе
22227     Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
22228     Если (bIsParameter)
22230       Записывает в SparseVolumeTextureIndex значение Compiler->SparseVolumeTextureParameter(GetParameterName(), SparseVolumeTexture, TextureReferenceIndex, SAMPLERTYPE_LinearColor)
22232     Иначе
22234       Записывает в SparseVolumeTextureIndex значение Compiler->SparseVolumeTexture(SparseVolumeTexture, TextureReferenceIndex, SAMPLERTYPE_LinearColor)
22238   Если (SparseVolumeTextureIndex == INDEX_NONE)
22241     Возвращает INDEX_NONE
22245   Объявляет — int32 CoordinateIndex = INDEX_NONE;
22246   Если (Coordinates.GetTracedInput().Expression)
22248     Записывает в CoordinateIndex значение Coordinates.Compile(Compiler)
22250   Иначе
22252     Объявляет — int32 WorldPositionLWCIndex = Compiler->WorldPosition(WPT_Default);
22253     Объявляет — int32 LocalPositionLWCIndex = Compiler->TransformPosition(MCB_World, MCB_Local, WorldPositionLWCIndex);
22254     Объявляет — int32 LocalPositionIndex = Compiler->ValidCast(LocalPositionLWCIndex, MCT_Float3);
22255     Объявляет — int32 BoundsSizeIndex = Compiler->ObjectLocalBounds(1);
22256     Объявляет — int32 BoundsMinIndex = Compiler->ObjectLocalBounds(2);
22257     Объявляет — int32 RelativeLocalPositionIndex = Compiler->Sub(LocalPositionIndex, BoundsMinIndex);
22258     Записывает в CoordinateIndex значение Compiler->Div(RelativeLocalPositionIndex, BoundsSizeIndex)
22260     Если (CoordinateIndex == INDEX_NONE)
22262       Возвращает CompilerError(Compiler, TEXT("Failed to generate fallback UVW input for sparse volume texture"))
22266   Объявляет — int32 MipValue0Index = INDEX_NONE;
22267   Объявляет — int32 MipValue1Index = INDEX_NONE;
22268   Если (MipValueMode == TMVM_Derivative)
22270     Если (CoordinatesDX.GetTracedInput().IsConnected())
22272       Записывает в MipValue0Index значение CoordinatesDX.Compile(Compiler)
22274     Если (CoordinatesDY.GetTracedInput().IsConnected())
22276       Записывает в MipValue1Index значение CoordinatesDY.Compile(Compiler)
22279   Иначе
22279     Если (MipValue.GetTracedInput().IsConnected())
22281       Записывает в MipValue0Index значение MipValue.Compile(Compiler)
22283     Иначе
22285       Записывает в MipValue0Index значение Compiler->Constant(ConstMipValue)
22288   Объявляет — int32 PhysicalTileDataIdxIndex = Compiler->Constant(OutputIndex);
22290   Возвращает Compiler->SparseVolumeTextureSample(SparseVolumeTextureIndex, CoordinateIndex, MipValue0Index, MipValue1Index, PhysicalTileDataIdxIndex, MipValueMode, SamplerSource)
22292 Иначе
22294   Возвращает CompilerError(Compiler, TEXT("Missing input texture"))
```

<a id="sym-1335939"></a>

## UMaterialExpressionSparseVolumeTextureSample::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22298 · function

```
void UMaterialExpressionSparseVolumeTextureSample::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22298–22301

```
22300 Вызывает OutCaptions.Add(FString("Sparse Volume Texture Sample"))
```

<a id="sym-1335940"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::UMaterialExpressionSparseVolumeTextureSampleParameter

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22309 · function

```
UMaterialExpressionSparseVolumeTextureSampleParameter::UMaterialExpressionSparseVolumeTextureSampleParameter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22309–22313

```
22310 Инициализирует — : Super(ObjectInitializer)
22312 Записывает в bIsParameterExpression значение true
```

<a id="sym-1335941"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22317 · function

```
bool UMaterialExpressionSparseVolumeTextureSampleParameter::SetParameterValue(FName InParameterName,USparseVolumeTexture * InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 22317–22333

```
22319 Если (InParameterName == ParameterName)
22321   Если (SparseVolumeTexture != InValue)
22323     Записывает в SparseVolumeTexture значение InValue
22324     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::SendPostEditChangeProperty))
22326       Вызывает SendPostEditChangeProperty(this, GET_MEMBER_NAME_STRING_CHECKED(ThisClass, SparseVolumeTexture))
22329   Возвращает true
22332 Возвращает false
```

<a id="sym-1335942"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::ValidateParameterName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22335 · function

```
void UMaterialExpressionSparseVolumeTextureSampleParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Передаёт управление ValidateParameterNameInternal с аргументами this, Material, bAllowDuplicateName. Сам вызов записан как отдельная инструкция.

AST · строки 22335–22338

```
22337 Вызывает ValidateParameterNameInternal(this, Material, bAllowDuplicateName)
```

<a id="sym-1335943"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22340 · function

```
void UMaterialExpressionSparseVolumeTextureSampleParameter::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22340–22344

```
22342 Вызывает OutCaptions.Add(FString("Sparse Volume Texture Sample Param "))
22343 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1335944"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::MatchesSearchQuery

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22346 · function

```
bool UMaterialExpressionSparseVolumeTextureSampleParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 22346–22353

```
22348 Если (ParameterName.ToString().Contains(SearchQuery))
22350   Возвращает true
22352 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1335945"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22355 · function

```
bool UMaterialExpressionSparseVolumeTextureSampleParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 22355–22363

```
22357 Записывает в OutMeta.Value значение SparseVolumeTexture
22358 Записывает в OutMeta.Description значение Desc
22359 Записывает в OutMeta.ExpressionGuid значение ExpressionGUID
22360 Записывает в OutMeta.Group значение Group
22361 Записывает в OutMeta.SortPriority значение SortPriority
22362 Возвращает true
```

<a id="sym-1335946"></a>

## UMaterialExpressionSparseVolumeTextureSampleParameter::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22365 · function

```
bool UMaterialExpressionSparseVolumeTextureSampleParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags)
```

AST · строки 22365–22380

```
22367 Если (Meta.Value.Type == EMaterialParameterType::SparseVolumeTexture)
22369   Если (SetParameterValue(Name, Meta.Value.SparseVolumeTexture, Flags))
22371     Если (EnumHasAnyFlags(Flags, EMaterialExpressionSetParameterValueFlags::AssignGroupAndSortPriority))
22373       Записывает в Group значение Meta.Group
22374       Записывает в SortPriority значение Meta.SortPriority
22376     Возвращает true
22379 Возвращает false
```

<a id="sym-1335947"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::UMaterialExpressionSubsurfaceMediumMaterialOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22388 · function

```
UMaterialExpressionSubsurfaceMediumMaterialOutput::UMaterialExpressionSubsurfaceMediumMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22388–22394

```
22389 Инициализирует — : Super(ObjectInitializer)
22391 Ветка препроцессора — #if WITH_EDITOR
22392   Вызывает Outputs.Reset()
```

<a id="sym-1335948"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22398 · function

```
int32 UMaterialExpressionSubsurfaceMediumMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22398–22413

```
22401 Объявляет — int32 CodeInput = INDEX_NONE;
22403 Если (OutputIndex == 0)
22405   Записывает в CodeInput значение MeanFreePath.IsConnected() ? MeanFreePath.Compile(Compiler) : INDEX_NONE
22407 Иначе
22407   Если (OutputIndex == 1)
22409     Записывает в CodeInput значение ScatteringDistribution.IsConnected() ? ScatteringDistribution.Compile(Compiler) : INDEX_NONE
22412 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335949"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22415 · function

```
void UMaterialExpressionSubsurfaceMediumMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22415–22418

```
22417 Вызывает OutCaptions.Add(FString("Subsurface Medium (Path Tracer Only)"))
```

<a id="sym-1335950"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22420 · function

```
EMaterialValueType UMaterialExpressionSubsurfaceMediumMaterialOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 22420–22434

```
22422 Выбор ветви — switch (InputIndex)
22424   Ветка 0
22425     Возвращает MCT_Float3
22426   Ветка 1
22427     Возвращает MCT_Float1
22428   Ветка default
22429     Выходит из ближайшего цикла или switch — break;
22432 Вызывает check(false)
22433 Возвращает MCT_Float1
```

<a id="sym-1335951"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22438 · function

```
int32 UMaterialExpressionSubsurfaceMediumMaterialOutput::GetNumOutputs() const
```

AST · строки 22438–22441

```
22440 Возвращает 2
```

<a id="sym-1335952"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22443 · function

```
FString UMaterialExpressionSubsurfaceMediumMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetSubsurfaceMediumMaterialOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22443–22446

```
22445 Возвращает TEXT("GetSubsurfaceMediumMaterialOutput")
```

<a id="sym-1335953"></a>

## UMaterialExpressionSubsurfaceMediumMaterialOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22448 · function

```
FString UMaterialExpressionSubsurfaceMediumMaterialOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Subsurface Medium". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22448–22451

```
22450 Возвращает TEXT("Subsurface Medium")
```

<a id="sym-1335954"></a>

## UMaterialExpressionNeuralNetworkInput::UMaterialExpressionNeuralNetworkInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22456 · function

```
UMaterialExpressionNeuralNetworkInput::UMaterialExpressionNeuralNetworkInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22456–22462

```
22457 Инициализирует — : Super(ObjectInitializer)
22459 Ветка препроцессора — #if WITH_EDITOR
22460   Вызывает Outputs.Reset()
```

<a id="sym-1335955"></a>

## UMaterialExpressionNeuralNetworkInput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22466 · function

```
int32 UMaterialExpressionNeuralNetworkInput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22466–22500

```
22468 Объявляет — int32 CodeInput = INDEX_NONE;
22469 Объявляет — const bool bUseTextureAsInput = NeuralIndexType == ENeuralIndexType::NIT_TextureIndex;
22471 Если (OutputIndex == 0)
22473   Если (Coordinates.IsConnected())
22475     Записывает в CodeInput значение Coordinates.Compile(Compiler)
22476     Если (bUseTextureAsInput)
22478       Записывает в CodeInput значение Compiler->ComponentMask(CodeInput, false, true, true, true)
22479       Записывает в CodeInput значение Compiler->AppendVector(Compiler->Constant(-1.0f), CodeInput)
22482   Иначе
22484     Объявляет — int32 ViewportUV = Compiler->GetViewportUV();
22485     Объявляет — float BatchIndex = bUseTextureAsInput ? -1.0f : 0.0f;
22487     Записывает в CodeInput значение Compiler->AppendVector(Compiler->Constant2(BatchIndex, 0.0f), ViewportUV)
22490 Иначе
22490   Если (OutputIndex == 1)
22492     Записывает в CodeInput значение Input0.IsConnected() ? Input0.Compile(Compiler) : Compiler->Constant3(0.5f, 0.5f, 0.5f)
22494   Иначе
22494     Если (OutputIndex == 2)
22496       Записывает в CodeInput значение Mask.IsConnected() ? Mask.Compile(Compiler) : Compiler->Constant(1.0f)
22499 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335956"></a>

## UMaterialExpressionNeuralNetworkInput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22502 · function

```
void UMaterialExpressionNeuralNetworkInput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22502–22512

```
22504 Если (NeuralIndexType == ENeuralIndexType::NIT_TextureIndex)
22506   Вызывает OutCaptions.Add(TEXT("Neural Input (Texture)"))
22508 Иначе
22508   Если (NeuralIndexType == ENeuralIndexType::NIT_BufferIndex)
22510     Вызывает OutCaptions.Add(TEXT("Neural Input (Buffer)"))
```

<a id="sym-1335957"></a>

## UMaterialExpressionNeuralNetworkInput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22514 · function

```
EMaterialValueType UMaterialExpressionNeuralNetworkInput::GetInputValueType(int32 InputIndex)
```

AST · строки 22514–22526

```
22517 Выбор ветви — switch (InputIndex)
22519   Ветка 0
22519     Возвращает MCT_Float4
22520   Ветка 1
22520     Возвращает MCT_Float3
22521   Ветка 2
22521     Возвращает MCT_Float1
22522   Ветка default
22522     Вызывает checkNoEntry()
22522     Выходит из ближайшего цикла или switch — break;
22525 Возвращает MCT_Float1
```

<a id="sym-1335958"></a>

## UMaterialExpressionNeuralNetworkInput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22530 · function

```
int32 UMaterialExpressionNeuralNetworkInput::GetNumOutputs() const
```

AST · строки 22530–22533

```
22532 Возвращает 3
```

<a id="sym-1335959"></a>

## UMaterialExpressionNeuralNetworkInput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22535 · function

```
FString UMaterialExpressionNeuralNetworkInput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetNeuralInput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22535–22538

```
22537 Возвращает TEXT("GetNeuralInput")
```

<a id="sym-1335960"></a>

## UMaterialExpressionNeuralNetworkOutput::UMaterialExpressionNeuralNetworkOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22543 · function

```
UMaterialExpressionNeuralNetworkOutput::UMaterialExpressionNeuralNetworkOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22543–22554

```
22544 Инициализирует — : Super(ObjectInitializer)
22546 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22547   Записывает в bShowOutputNameOnPin значение true
22550 Ветка препроцессора — #if WITH_EDITOR
22551   Вызывает Outputs.Reset()
22552   Вызывает Outputs.Add(FExpressionOutput(TEXT("RGBA"), 1, 1, 1, 1, 1))
```

<a id="sym-1335961"></a>

## UMaterialExpressionNeuralNetworkOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22557 · function

```
int32 UMaterialExpressionNeuralNetworkOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22557–22567

```
22559 Объявляет — int32 ViewportUV = INDEX_NONE;
22561 Если (Coordinates.GetTracedInput().Expression)
22563   Записывает в ViewportUV значение Coordinates.Compile(Compiler)
22566 Возвращает Compiler->NeuralOutput(ViewportUV, NeuralIndexType)
```

<a id="sym-1335962"></a>

## UMaterialExpressionNeuralNetworkOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22569 · function

```
void UMaterialExpressionNeuralNetworkOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22569–22579

```
22571 Если (NeuralIndexType == ENeuralIndexType::NIT_TextureIndex)
22573   Вызывает OutCaptions.Add(TEXT("Neural Output (Texture)"))
22575 Иначе
22575   Если (NeuralIndexType == ENeuralIndexType::NIT_BufferIndex)
22577     Вызывает OutCaptions.Add(TEXT("Neural Output (Buffer)"))
```

<a id="sym-1335963"></a>

## UMaterialExpressionNeuralNetworkOutput::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22581 · function

```
EMaterialValueType UMaterialExpressionNeuralNetworkOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 22581–22594

```
22583 Если (NeuralIndexType == ENeuralIndexType::NIT_TextureIndex)
22585   Возвращает MCT_Float2
22587 Иначе
22587   Если (NeuralIndexType == ENeuralIndexType::NIT_BufferIndex)
22589     Возвращает MCT_Float4
22592 Вызывает checkNoEntry()
22593 Возвращает MCT_Float2
```

<a id="sym-1335964"></a>

## UMaterialExpressionFirstPersonOutput::UMaterialExpressionFirstPersonOutput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22601 · function

```
UMaterialExpressionFirstPersonOutput::UMaterialExpressionFirstPersonOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22601–22607

```
22602 Инициализирует — : Super(ObjectInitializer)
22604 Ветка препроцессора — #if WITH_EDITOR
22605   Вызывает Outputs.Reset()
```

<a id="sym-1335965"></a>

## UMaterialExpressionFirstPersonOutput::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22611 · function

```
int32 UMaterialExpressionFirstPersonOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22611–22621

```
22613 Объявляет — int32 CodeInput = INDEX_NONE;
22615 Если (OutputIndex == 0)
22617   Записывает в CodeInput значение FirstPersonInterpolationAlpha.IsConnected() ? FirstPersonInterpolationAlpha.Compile(Compiler) : Compiler->Constant(ConstFirstPersonInterpolationAlpha)
22620 Возвращает Compiler->CustomOutput(this, OutputIndex, CodeInput)
```

<a id="sym-1335966"></a>

## UMaterialExpressionFirstPersonOutput::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22623 · function

```
void UMaterialExpressionFirstPersonOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22623–22626

```
22625 Вызывает OutCaptions.Add(FString("First Person Output"))
```

<a id="sym-1335967"></a>

## UMaterialExpressionFirstPersonOutput::GetNumOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22630 · function

```
int32 UMaterialExpressionFirstPersonOutput::GetNumOutputs() const
```

AST · строки 22630–22633

```
22632 Возвращает 1
```

<a id="sym-1335968"></a>

## UMaterialExpressionFirstPersonOutput::GetFunctionName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22635 · function

```
FString UMaterialExpressionFirstPersonOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetFirstPersonOutput". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22635–22638

```
22637 Возвращает TEXT("GetFirstPersonOutput")
```

<a id="sym-1335969"></a>

## UMaterialExpressionFirstPersonOutput::GetDisplayName

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22640 · function

```
FString UMaterialExpressionFirstPersonOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "First Person Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22640–22643

```
22642 Возвращает TEXT("First Person Output")
```

<a id="sym-1335970"></a>

## UMaterialExpressionIsFirstPerson::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22646 · function

```
void UMaterialExpressionIsFirstPerson::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 22646–22649

```
22648 Вызывает OutCaptions.Add(TEXT("IsFirstPerson"))
```

<a id="sym-1335971"></a>

## UMaterialExpressionConvert::UMaterialExpressionConvert

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22657 · function

```
UMaterialExpressionConvert::UMaterialExpressionConvert(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22657–22664

```
22658 Инициализирует — : Super(ObjectInitializer)
22660 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22661   Записывает в bHidePreviewWindow значение true
22662   Вызывает MenuCategories.Add(LOCTEXT("Convert", "Convert"))
```

<a id="sym-1335972"></a>

## UMaterialExpressionConvert::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22667 · function

```
void UMaterialExpressionConvert::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22667–22685

```
22669 Объявляет — const bool bNeedsNodeUpdate = PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, ConvertInputs) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, ConvertMappings) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, ConvertOutputs) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, NodeName);
22675 Если (bNeedsNodeUpdate)
22677   Вызывает RecreateOutputs()
22678   Если (GraphNode)
22680     Вызывает GraphNode->ReconstructNode()
22684 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1335973"></a>

## UMaterialExpressionConvert::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22687 · function

```
void UMaterialExpressionConvert::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 22687–22711

```
22689 Объявляет — static FProperty* ConvertInputsProperty = UMaterialExpressionConvert::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(ThisClass, ConvertInputs) );
22693 Объявляет — static FProperty* ConvertOutputsProperty = UMaterialExpressionConvert::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(ThisClass, ConvertOutputs) );
22697 Объявляет — const bool bNeedsNodeUpdate = PropertyChangedEvent.PropertyChain.Contains(ConvertInputsProperty) || PropertyChangedEvent.PropertyChain.Contains(ConvertOutputsProperty);
22701 Если (bNeedsNodeUpdate)
22703   Вызывает RecreateOutputs()
22704   Если (GraphNode)
22706     Вызывает GraphNode->ReconstructNode()
22710 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1335974"></a>

## UMaterialExpressionConvert::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22713 · function

```
int32 UMaterialExpressionConvert::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 22713–22802

```
22715 Если (!ConvertOutputs.IsValidIndex(OutputIndex))
22717   Возвращает CompilerError(Compiler, TEXT("Invalid Output Index"))
22720 Объявляет — const FMaterialExpressionConvertOutput& ConvertOutput = ConvertOutputs[OutputIndex];
22721 Объявляет — const EMaterialExpressionConvertType OutputType = ConvertOutput.Type;
22722 Объявляет — const int32 OutputComponentCount = MaterialExpressionConvertType::GetComponentCount(OutputType);
22724 Объявляет — int32 Components[4] = { INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE };
22726 Объявляет — TArray<int32> CachedCompiledInputs;
22727 Вызывает CachedCompiledInputs.Init(INDEX_NONE, ConvertInputs.Num())
22730 Перебор — for (const FMaterialExpressionConvertMapping& ConvertMapping : ConvertMappings)
22732   Объявляет — const int32 CurrentOutputIndex = ConvertMapping.OutputIndex;
22735   Если (CurrentOutputIndex != OutputIndex)
22737     Переходит к следующей итерации — continue;
22740   Объявляет — const int32 OutputComponentIndex = ConvertMapping.OutputComponentIndex;
22741   Если (!IsValidComponentIndex(OutputComponentIndex, OutputType))
22743     Возвращает CompilerError(Compiler, TEXT("Invalid Mapping Output Component Index"))
22746   Объявляет — const int32 InputIndex = ConvertMapping.InputIndex;
22747   Если (!ConvertInputs.IsValidIndex(InputIndex))
22749     Возвращает CompilerError(Compiler, TEXT("Invalid Mapping Input Index"))
22752   Объявляет — FMaterialExpressionConvertInput& ConvertInput = ConvertInputs[InputIndex];
22753   Объявляет — const int32 InputComponentIndex = ConvertMapping.InputComponentIndex;
22754   Если (!IsValidComponentIndex(InputComponentIndex, ConvertInput.Type))
22756     Возвращает CompilerError(Compiler, TEXT("Invalid Mapping Input Component Index"))
22760   Объявляет — int32& CompiledInput = CachedCompiledInputs[InputIndex];
22761   Если (CompiledInput == INDEX_NONE)
22763     Объявляет — const FLinearColor& DefaultValue = ConvertInput.DefaultValue;
22764     Записывает в CompiledInput значение ConvertInput.ExpressionInput.GetTracedInput().Expression ? ConvertInput.ExpressionInput.Compile(Compiler) : Compiler->Constant4(DefaultValue.R, DefaultValue.G, DefaultValue.B, DefaultValue.A)
22770   Объявляет — const int32 MaskedCompiledInput = Compiler->ComponentMask( CompiledInput, InputComponentIndex == 0, // R InputComponentIndex == 1, // G InputComponentIndex == 2, // B InputComponentIndex == 3 // A );
22778   Записывает в Components[OutputComponentIndex] значение MaskedCompiledInput
22782 Цикл — for (int32 OutputComponentIndex = 0; OutputComponentIndex < OutputComponentCount; ++OutputComponentIndex)
22784   Объявляет — int32& ComponentCompileResult = Components[OutputComponentIndex];
22786   Если (ComponentCompileResult == INDEX_NONE)
22788     Записывает в ComponentCompileResult значение Compiler->Constant(ConvertOutput.DefaultValue.Component(OutputComponentIndex))
22793 Объявляет — int32 FinalCompileResult = Components[0];
22794 Цикл — for (int32 AppendIndex = 1; AppendIndex < OutputComponentCount; ++AppendIndex)
22796   Записывает в FinalCompileResult значение Compiler->AppendVector( FinalCompileResult, Components[AppendIndex] )
22801 Возвращает FinalCompileResult
```

<a id="sym-1335975"></a>

## UMaterialExpressionConvert::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22804 · function

```
void UMaterialExpressionConvert::GetCaption(TArray<FString> & OutCaptions) const
```

Передаёт управление OutCaptions.Add с аргументами NodeName. Сам вызов записан как отдельная инструкция.

AST · строки 22804–22807

```
22806 Вызывает OutCaptions.Add(NodeName)
```

<a id="sym-1335976"></a>

## UMaterialExpressionConvert::GetConnectorToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22809 · function

```
void UMaterialExpressionConvert::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

AST · строки 22809–22819

```
22811 Если (ConvertInputs.IsValidIndex(InputIndex))
22813   Вызывает OutToolTip.Add(MaterialExpressionConvertType::ToText(ConvertInputs[InputIndex].Type).ToString())
22815 Иначе
22815   Если (ConvertOutputs.IsValidIndex(OutputIndex))
22817     Вызывает OutToolTip.Add(MaterialExpressionConvertType::ToText(ConvertOutputs[OutputIndex].Type).ToString())
```

<a id="sym-1335977"></a>

## UMaterialExpressionConvert::CountInputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22821 · function

```
int32 UMaterialExpressionConvert::CountInputs() const
```

Возвращает результат ConvertInputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22821–22824

```
22823 Возвращает ConvertInputs.Num()
```

<a id="sym-1335978"></a>

## UMaterialExpressionConvert::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22826 · function

```
EMaterialValueType UMaterialExpressionConvert::GetInputValueType(int32 InputIndex)
```

AST · строки 22826–22835

```
22828 Если (ConvertInputs.IsValidIndex(InputIndex))
22830   Возвращает MaterialExpressionConvertType::ToMaterialValueType(ConvertInputs[InputIndex].Type)
22833 Вызывает checkNoEntry()
22834 Возвращает MCT_Float
```

<a id="sym-1335979"></a>

## UMaterialExpressionConvert::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22837 · function

```
FExpressionInput * UMaterialExpressionConvert::GetInput(int32 InputIndex)
```

AST · строки 22837–22845

```
22839 Если (ConvertInputs.IsValidIndex(InputIndex))
22841   Возвращает &ConvertInputs[InputIndex].ExpressionInput
22844 Возвращает nullptr
```

<a id="sym-1335980"></a>

## UMaterialExpressionConvert::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22847 · function

```
EMaterialValueType UMaterialExpressionConvert::GetOutputValueType(int32 OutputIndex)
```

AST · строки 22847–22856

```
22849 Если (ConvertOutputs.IsValidIndex(OutputIndex))
22851   Возвращает MaterialExpressionConvertType::ToMaterialValueType(ConvertOutputs[OutputIndex].Type)
22854 Вызывает checkNoEntry()
22855 Возвращает MCT_Float
```

<a id="sym-1335981"></a>

## UMaterialExpressionConvert::GetOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22858 · function

```
TArray<FExpressionOutput> & UMaterialExpressionConvert::GetOutputs()
```

Границы Ctags · строки 22858–22862

```
22860 Вызывает RecreateOutputs()
22861 Возвращает Outputs
```

<a id="sym-1335982"></a>

## UMaterialExpressionConvert::CanDeletePin

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22864 · function

```
bool UMaterialExpressionConvert::CanDeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22864–22867

```
22866 Возвращает true
```

<a id="sym-1335983"></a>

## UMaterialExpressionConvert::DeletePin

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22869 · function

```
void UMaterialExpressionConvert::DeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex)
```

AST · строки 22869–22908

```
22871 Выбор ветви — switch (PinDirection)
22873   Ветка EEdGraphPinDirection::EGPD_Input
22875     Если (ConvertInputs.IsValidIndex(PinIndex))
22877       Вызывает ConvertInputs.RemoveAt(PinIndex)
22879     Выходит из ближайшего цикла или switch — break;
22881   Ветка EEdGraphPinDirection::EGPD_Output
22883     Если (ConvertOutputs.IsValidIndex(PinIndex))
22885       Вызывает ConvertOutputs.RemoveAt(PinIndex)
22886       Вызывает RecreateOutputs()
22888     Выходит из ближайшего цикла или switch — break;
22890   Ветка default
22890     Выходит из ближайшего цикла или switch — break;
22894 Цикл — for (auto ConvertMappingIter = ConvertMappings.CreateIterator(); ConvertMappingIter; ++ConvertMappingIter)
22896   Если (!ConvertInputs.IsValidIndex(ConvertMappingIter->InputIndex) || !ConvertOutputs.IsValidIndex(ConvertMappingIter->OutputIndex))
22899     Вызывает ConvertMappingIter.RemoveCurrent()
22900     Переходит к следующей итерации — continue;
22904 Если (GraphNode)
22906   Вызывает GraphNode->ReconstructNode()
```

<a id="sym-1335984"></a>

## UMaterialExpressionConvert::CreateCustomGraphNodeWidget

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22910 · function

```
TSharedPtr<class SGraphNodeMaterialBase> UMaterialExpressionConvert::CreateCustomGraphNodeWidget()
```

AST · строки 22910–22918

```
22912 Если (UMaterialGraphNode* MaterialGraphNode = Cast<UMaterialGraphNode>(GraphNode))
22914   Возвращает SNew(SGraphNodeMaterialConvert, MaterialGraphNode)
22917 Возвращает nullptr
```

<a id="sym-1335985"></a>

## UMaterialExpressionConvert::RegisterAdditionalMenuActions

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22920 · function

```
void UMaterialExpressionConvert::RegisterAdditionalMenuActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FText & CategoryName)
```

AST · строки 22920–23023

```
22923 Объявляет — auto CreateMakeNode = [this, &ActionMenuBuilder, &CategoryName](EMaterialExpressionConvertType ConvertType) { const int32 NumComponents = MaterialExpressionConvertType::GetComponentCount(ConvertType); const FText ActionName = FText::Format(LOCTEXT("Convert_MakeNode_Name", "Make Vector{0}"), NumComponents); const FText ActionTooltip = FText::Format(LOCTEXT("Convert_MakeNode_Tooltip", "Adds a Make Vector{0} Node"), NumComponents); TSharedPtr<FMaterialGraphSchemaAction_NewNode> Action_MakeNode(new FMaterialGraphSchemaAction_NewNode( CategoryName, ActionName, ActionTooltip, 0, GetKeywords() )); Action_MakeNode->MaterialExpressionClass = GetClass(); Action_MakeNode->PostCreationDelegate = TDelegate<void(UMaterialExpression*)>::CreateLambda( [ConvertType, NumComponents, ActionName](UMaterialExpression* NewExpression) { UMaterialExpressionConvert* NewConvertExpression = CastChecked<UMaterialExpressionConvert>(NewExpression); NewConvertExpression->NodeName = ActionName.ToString(); // Initialize NumComponents Float1 Inputs FMaterialExpressionConvertInput Float1Input; Float1Input.Type = EMaterialExpressionConvertType::Scalar; NewConvertExpression->ConvertInputs.Init(Float1Input, NumComponents); // Add a single Output of our desired Convert Type FMaterialExpressionConvertOutput ConvertOutput; ConvertOutput.Type = ConvertType; NewConvertExpression->ConvertOutputs = { ConvertOutput }; // Create the relevant mappings for (int32 MappingIndex = 0; MappingIndex < NumComponents; ++MappingIndex) { FMaterialExpressionConvertMapping NewMapping(MappingIndex, 0, 0, MappingIndex); NewConvertExpression->ConvertMappings.Add(NewMapping); } if (NewExpression->GraphNode) { NewExpression->GraphNode->ReconstructNode(); } } ); ActionMenuBuilder.AddAction(Action_MakeNode); };
22969 Вызывает CreateMakeNode(EMaterialExpressionConvertType::Vector2)
22970 Вызывает CreateMakeNode(EMaterialExpressionConvertType::Vector3)
22971 Вызывает CreateMakeNode(EMaterialExpressionConvertType::Vector4)
22974 Объявляет — auto CreateBreakNode = [this, &ActionMenuBuilder, &CategoryName](EMaterialExpressionConvertType ConvertType) { const int32 NumComponents = MaterialExpressionConvertType::GetComponentCount(ConvertType); const FText ActionName = FText::Format(LOCTEXT("Convert_BreakNode_Name", "Break Float{0}"), NumComponents); const FText ActionTooltip = FText::Format(LOCTEXT("Convert_BreakNode_Tooltip", "Adds a Break Float{0} Node"), NumComponents); TSharedPtr<FMaterialGraphSchemaAction_NewNode> Action_BreakNode(new FMaterialGraphSchemaAction_NewNode( CategoryName, ActionName, ActionTooltip, 0, GetKeywords() )); Action_BreakNode->MaterialExpressionClass = GetClass(); Action_BreakNode->PostCreationDelegate = TDelegate<void(UMaterialExpression*)>::CreateLambda( [ConvertType, NumComponents, ActionName](UMaterialExpression* NewExpression) { UMaterialExpressionConvert* NewConvertExpression = CastChecked<UMaterialExpressionConvert>(NewExpression); NewConvertExpression->NodeName = ActionName.ToString(); // Add a single Input of our desired Convert Type FMaterialExpressionConvertInput ConvertInput; ConvertInput.Type = ConvertType; NewConvertExpression->ConvertInputs = { ConvertInput }; // Initialize NumComponents Float1 Outputs FMaterialExpressionConvertOutput ScalarOutput; ScalarOutput.Type = EMaterialExpressionConvertType::Scalar; NewConvertExpression->ConvertOutputs.Init(ScalarOutput, NumComponents); // Create the relevant mappings for (int32 MappingIndex = 0; MappingIndex < NumComponents; ++MappingIndex) { FMaterialExpressionConvertMapping NewMapping(0, MappingIndex, MappingIndex, 0); NewConvertExpression->ConvertMappings.Add(NewMapping); } if (NewExpression->GraphNode) { NewExpression->GraphNode->ReconstructNode(); } } ); ActionMenuBuilder.AddAction(Action_BreakNode); };
23020 Вызывает CreateBreakNode(EMaterialExpressionConvertType::Vector2)
23021 Вызывает CreateBreakNode(EMaterialExpressionConvertType::Vector3)
23022 Вызывает CreateBreakNode(EMaterialExpressionConvertType::Vector4)
```

<a id="sym-1335986"></a>

## UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0802

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22924 · function

```
UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0802(EMaterialExpressionConvertType ConvertType)
```

Лямбда AST · строки 22924–22967

```
22923 Захват лямбды — [this, &ActionMenuBuilder, &CategoryName]
22925 Объявляет — const int32 NumComponents = MaterialExpressionConvertType::GetComponentCount(ConvertType);
22926 Объявляет — const FText ActionName = FText::Format(LOCTEXT("Convert_MakeNode_Name", "Make Vector{0}"), NumComponents);
22927 Объявляет — const FText ActionTooltip = FText::Format(LOCTEXT("Convert_MakeNode_Tooltip", "Adds a Make Vector{0} Node"), NumComponents);
22929 Объявляет — TSharedPtr<FMaterialGraphSchemaAction_NewNode> Action_MakeNode(new FMaterialGraphSchemaAction_NewNode( CategoryName, ActionName, ActionTooltip, 0, GetKeywords() ));
22936 Записывает в Action_MakeNode->MaterialExpressionClass значение GetClass()
22937 Записывает в Action_MakeNode->PostCreationDelegate значение TDelegate<void(UMaterialExpression*)>::CreateLambda( [ConvertType, NumComponents, ActionName](UMaterialExpression* NewExpression) { UMaterialExpressionConvert* NewConvertExpression = CastChecked<UMaterialExpressionConvert>(NewExpression); NewConvertExpression->NodeName = ActionName.ToString(); // Initialize NumComponents Float1 Inputs FMaterialExpressionConvertInput Float1Input; Float1Input.Type = EMaterialExpressionConvertType::Scalar; NewConvertExpression->ConvertInputs.Init(Float1Input, NumComponents); // Add a single Output of our desired Convert Type FMaterialExpressionConvertOutput ConvertOutput; ConvertOutput.Type = ConvertType; NewConvertExpression->ConvertOutputs = { ConvertOutput }; // Create the relevant mappings for (int32 MappingIndex = 0; MappingIndex < NumComponents; ++MappingIndex) { FMaterialExpressionConvertMapping NewMapping(MappingIndex, 0, 0, MappingIndex); NewConvertExpression->ConvertMappings.Add(NewMapping); } if (NewExpression->GraphNode) { NewExpression->GraphNode->ReconstructNode(); } } )
22966 Вызывает ActionMenuBuilder.AddAction(Action_MakeNode)
```

<a id="sym-1335987"></a>

## UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0802::__anonfc0f4f1b0902

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22939 · function

```
UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0802::__anonfc0f4f1b0902(UMaterialExpression* NewExpression)
```

Лямбда AST · строки 22939–22964

```
22938 Захват лямбды — [ConvertType, NumComponents, ActionName]
22940 Объявляет — UMaterialExpressionConvert* NewConvertExpression = CastChecked<UMaterialExpressionConvert>(NewExpression);
22941 Записывает в NewConvertExpression->NodeName значение ActionName.ToString()
22944 Объявляет — FMaterialExpressionConvertInput Float1Input;
22945 Записывает в Float1Input.Type значение EMaterialExpressionConvertType::Scalar
22946 Вызывает NewConvertExpression->ConvertInputs.Init(Float1Input, NumComponents)
22949 Объявляет — FMaterialExpressionConvertOutput ConvertOutput;
22950 Записывает в ConvertOutput.Type значение ConvertType
22951 Записывает в NewConvertExpression->ConvertOutputs значение { ConvertOutput }
22954 Цикл — for (int32 MappingIndex = 0; MappingIndex < NumComponents; ++MappingIndex)
22956   Объявляет — FMaterialExpressionConvertMapping NewMapping(MappingIndex, 0, 0, MappingIndex);
22957   Вызывает NewConvertExpression->ConvertMappings.Add(NewMapping)
22960 Если (NewExpression->GraphNode)
22962   Вызывает NewExpression->GraphNode->ReconstructNode()
```

<a id="sym-1335988"></a>

## UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0a02

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22975 · function

```
UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0a02(EMaterialExpressionConvertType ConvertType)
```

Лямбда AST · строки 22975–23018

```
22974 Захват лямбды — [this, &ActionMenuBuilder, &CategoryName]
22976 Объявляет — const int32 NumComponents = MaterialExpressionConvertType::GetComponentCount(ConvertType);
22977 Объявляет — const FText ActionName = FText::Format(LOCTEXT("Convert_BreakNode_Name", "Break Float{0}"), NumComponents);
22978 Объявляет — const FText ActionTooltip = FText::Format(LOCTEXT("Convert_BreakNode_Tooltip", "Adds a Break Float{0} Node"), NumComponents);
22980 Объявляет — TSharedPtr<FMaterialGraphSchemaAction_NewNode> Action_BreakNode(new FMaterialGraphSchemaAction_NewNode( CategoryName, ActionName, ActionTooltip, 0, GetKeywords() ));
22987 Записывает в Action_BreakNode->MaterialExpressionClass значение GetClass()
22988 Записывает в Action_BreakNode->PostCreationDelegate значение TDelegate<void(UMaterialExpression*)>::CreateLambda( [ConvertType, NumComponents, ActionName](UMaterialExpression* NewExpression) { UMaterialExpressionConvert* NewConvertExpression = CastChecked<UMaterialExpressionConvert>(NewExpression); NewConvertExpression->NodeName = ActionName.ToString(); // Add a single Input of our desired Convert Type FMaterialExpressionConvertInput ConvertInput; ConvertInput.Type = ConvertType; NewConvertExpression->ConvertInputs = { ConvertInput }; // Initialize NumComponents Float1 Outputs FMaterialExpressionConvertOutput ScalarOutput; ScalarOutput.Type = EMaterialExpressionConvertType::Scalar; NewConvertExpression->ConvertOutputs.Init(ScalarOutput, NumComponents); // Create the relevant mappings for (int32 MappingIndex = 0; MappingIndex < NumComponents; ++MappingIndex) { FMaterialExpressionConvertMapping NewMapping(0, MappingIndex, MappingIndex, 0); NewConvertExpression->ConvertMappings.Add(NewMapping); } if (NewExpression->GraphNode) { NewExpression->GraphNode->ReconstructNode(); } } )
23017 Вызывает ActionMenuBuilder.AddAction(Action_BreakNode)
```

<a id="sym-1335989"></a>

## UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0a02::__anonfc0f4f1b0b02

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 22990 · function

```
UMaterialExpressionConvert::RegisterAdditionalMenuActions::__anonfc0f4f1b0a02::__anonfc0f4f1b0b02(UMaterialExpression* NewExpression)
```

Лямбда AST · строки 22990–23015

```
22989 Захват лямбды — [ConvertType, NumComponents, ActionName]
22991 Объявляет — UMaterialExpressionConvert* NewConvertExpression = CastChecked<UMaterialExpressionConvert>(NewExpression);
22992 Записывает в NewConvertExpression->NodeName значение ActionName.ToString()
22995 Объявляет — FMaterialExpressionConvertInput ConvertInput;
22996 Записывает в ConvertInput.Type значение ConvertType
22997 Записывает в NewConvertExpression->ConvertInputs значение { ConvertInput }
23000 Объявляет — FMaterialExpressionConvertOutput ScalarOutput;
23001 Записывает в ScalarOutput.Type значение EMaterialExpressionConvertType::Scalar
23002 Вызывает NewConvertExpression->ConvertOutputs.Init(ScalarOutput, NumComponents)
23005 Цикл — for (int32 MappingIndex = 0; MappingIndex < NumComponents; ++MappingIndex)
23007   Объявляет — FMaterialExpressionConvertMapping NewMapping(0, MappingIndex, MappingIndex, 0);
23008   Вызывает NewConvertExpression->ConvertMappings.Add(NewMapping)
23011 Если (NewExpression->GraphNode)
23013   Вызывает NewExpression->GraphNode->ReconstructNode()
```

<a id="sym-1335990"></a>

## UMaterialExpressionConvert::RecreateOutputs

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23025 · function

```
void UMaterialExpressionConvert::RecreateOutputs()
```

AST · строки 23025–23029

```
23027 Вызывает Outputs.Reset()
23028 Вызывает Outputs.AddDefaulted(ConvertOutputs.Num())
```

<a id="sym-1335991"></a>

## UMaterialExpressionConvert::IsValidComponentIndex

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23031 · function

```
bool UMaterialExpressionConvert::IsValidComponentIndex(int32 InComponentIndex,EMaterialExpressionConvertType InType) const
```

AST · строки 23031–23034

```
23033 Возвращает InComponentIndex < MaterialExpressionConvertType::GetComponentCount(InType)
```

<a id="sym-1335992"></a>

## UMaterialExpressionRecordTextureStreamingInfo::UMaterialExpressionRecordTextureStreamingInfo

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23038 · function

```
UMaterialExpressionRecordTextureStreamingInfo::UMaterialExpressionRecordTextureStreamingInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23038–23047

```
23039 Инициализирует — : Super(ObjectInitializer)
23041 Ветка препроцессора — #if WITH_EDITOR
23042   Записывает в bShowOutputNameOnPin значение true
23044   Вызывает Outputs.Reset()
23045   Вызывает Outputs.Add(FExpressionOutput(TEXT("Tex")))
```

<a id="sym-1335993"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetInput

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23051 · function

```
FExpressionInput * UMaterialExpressionRecordTextureStreamingInfo::GetInput(int32 InputIndex)
```

AST · строки 23051–23060

```
23053 Выбор ветви — switch (InputIndex)
23055   Ветка 0
23055     Возвращает &TextureObject
23056   Ветка 1
23056     Возвращает &Coordinates
23059 Возвращает nullptr
```

<a id="sym-1335994"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetInputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23062 · function

```
EMaterialValueType UMaterialExpressionRecordTextureStreamingInfo::GetInputValueType(int32 InputIndex)
```

AST · строки 23062–23071

```
23064 Выбор ветви — switch (InputIndex)
23066   Ветка 0
23066     Возвращает MCT_Texture2D
23067   Ветка 1
23067     Возвращает MCT_Float2
23070 Возвращает MCT_Unknown
```

<a id="sym-1335995"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetOutputValueType

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23073 · function

```
EMaterialValueType UMaterialExpressionRecordTextureStreamingInfo::GetOutputValueType(int32 OutputIndex)
```

AST · строки 23073–23080

```
23075 Если (TextureObject.GetTracedInput().Expression)
23077   Возвращает TextureObject.GetTracedInput().Expression->GetOutputValueType(0)
23079 Возвращает MCT_Texture2D
```

<a id="sym-1335996"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetCaption

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23082 · function

```
void UMaterialExpressionRecordTextureStreamingInfo::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 23082–23085

```
23084 Вызывает OutCaptions.Add(TEXT("Record Texture Streaming"))
```

<a id="sym-1335997"></a>

## UMaterialExpressionRecordTextureStreamingInfo::GetExpressionToolTip

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23087 · function

```
void UMaterialExpressionRecordTextureStreamingInfo::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

AST с фрагментами · строки 23087–23093

```
23089 Вызывает ConvertToMultilineToolTip( TEXT("Adds functionality to record the material UV scales for use by the automatic texture streaming system. If this material uses Texture ") TEXT("Sample nodes then this node isn't required. But if any texture sampling is done inside Custom HLSL nodes then this node should be added ") TEXT("so that the texture streaming system can record the UV scales of the texture being sampled."), 40, OutToolTip)
```

<a id="sym-1335998"></a>

## UMaterialExpressionRecordTextureStreamingInfo::Compile

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23095 · function

```
int32 UMaterialExpressionRecordTextureStreamingInfo::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 23095–23131

```
23097 Если (!TextureObject.GetTracedInput().Expression)
23099   Возвращает Compiler->Errorf(TEXT("Missing input TextureObject"))
23101 Объявляет — const int32 TextureCodeIndex = TextureObject.Compile(Compiler);
23102 Если (TextureCodeIndex == INDEX_NONE)
23104   Возвращает INDEX_NONE
23107 Если (!Coordinates.GetTracedInput().Expression)
23109   Возвращает Compiler->Errorf(TEXT("Missing input UV Coordinates"))
23111 Объявляет — const int32 CoordinatesCodeIndex = Coordinates.Compile(Compiler);
23114 Объявляет — EMaterialValueType TextureType = Compiler->GetParameterType(TextureCodeIndex);
23115 Если (TextureType & (MCT_TextureCollection | MCT_TextureMeshPaint))
23117   Возвращает TextureCodeIndex
23120 Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
23121 Объявляет — EMaterialSamplerType EffectiveSamplerType = SAMPLERTYPE_Color;
23122 Объявляет — TOptional<FName> EffectiveParameterName;
23123 Если (!Compiler->GetTextureForExpression(TextureCodeIndex, TextureReferenceIndex, EffectiveSamplerType, EffectiveParameterName))
23125   Возвращает CompilerError(Compiler, TEXT("TextureObject input requires a texture value"))
23128 Вызывает Compiler->TextureStreamingInfo(TextureReferenceIndex, TextureCodeIndex, CoordinatesCodeIndex)
23130 Возвращает TextureCodeIndex
```

<a id="sym-1335999"></a>

## GetMaterialExpressionOperatorArity

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23140 · prototype

```
uint32 GetMaterialExpressionOperatorArity(EMaterialExpressionOperatorKind Operator)
```

Комментарий исходника

```
defined in MaterialExpressionsIR.cpp
```

<a id="sym-1336000"></a>

## UMaterialExpressionOperator::UMaterialExpressionOperator

Source/Runtime/Engine/Private/Materials/MaterialExpressions.cpp, строка 23148 · function

```
UMaterialExpressionOperator::UMaterialExpressionOperator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23148–23156

```
23149 Инициализирует — : Super(ObjectInitializer)
23152 Цикл — for (uint32 i = 0; i < Arity; i++)
23154   Вызывает DynamicInputs.Add(FMaterialExpressionOperatorInput())
```

