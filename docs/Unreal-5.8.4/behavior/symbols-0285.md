# Записи 284001–285000

[По модулям](README.md) · [Предыдущий том](symbols-0284.md) · [Следующий том](symbols-0286.md)

<a id="sym-284001"></a>

## UE::NNEHlslShaders::Internal::TInitCumSumCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersCumSumCS.cpp, строка 10 · function

```
void UE::NNEHlslShaders::Internal::TInitCumSumCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 10–15

```
12 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
13 Вызывает OutEnvironment.SetDefine(TEXT("INIT_THREADGROUP_SIZE"), FCumSumConstants::INIT_THREADGROUP_SIZE)
14 Вызывает OutEnvironment.SetDefine(TEXT("INIT_SHADER"), 1)
```

<a id="sym-284002"></a>

## UE::NNEHlslShaders::Internal::TCumSumCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersCumSumCS.cpp, строка 17 · function

```
void UE::NNEHlslShaders::Internal::TCumSumCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 17–25

```
19 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
21 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), FCumSumConstants::THREADGROUP_SIZE)
22 Вызывает OutEnvironment.SetDefine(TEXT("VALUES_PER_THREAD"), FCumSumConstants::VALUES_PER_THREAD)
24 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284003"></a>

## UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseBinaryCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–19

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FElementWiseBinaryConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
16 Объявляет — const FString OpFunc = GetOpFunc(PermutationVector.Get<FOperatorType>());
18 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTWISE_OP(X,Y)"), *OpFunc)
```

<a id="sym-284004"></a>

## UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::GetOpFunc

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseBinaryCS.cpp, строка 21 · function

```
const FString UE::NNEHlslShaders::Internal::TElementWiseBinaryCS::GetOpFunc(EElementWiseBinaryOperatorType OpType)
```

AST · строки 21–56

```
23 Объявляет — FString OpTable[(int32) EElementWiseBinaryOperatorType::MAX];
25 Цикл — for (int32 Idx = 0; Idx < (int32) EElementWiseBinaryOperatorType::MAX; ++Idx)
27   Записывает в OpTable[Idx] значение FString("")
30 Операция — #define OP(OpName, OpFunc) OpTable[(int32) EElementWiseBinaryOperatorType::OpName] = OpFunc
31 Вызывает OP(Add, TEXT("((X)+(Y))"))
33 Вызывает OP(Div, TEXT("((X)/(Y))"))
39 Вызывает OP(Mod, TEXT("((X)%(Y))"))
40 Вызывает OP(Mul, TEXT("((X)*(Y))"))
42 Вызывает OP(Prelu, TEXT("prelu(X,Y)"))
43 Вызывает OP(Pow, TEXT("safe_pow(X,Y)"))
44 Вызывает OP(Sub, TEXT("((X)-(Y))"))
46 Операция — #undef OP
48 Объявляет — FString OpFunc = OpTable[(int32) OpType];
50 Если (OpFunc == "")
52   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Undefined ElementWise Binary operator name for operator:%d", int(OpType))
55 Возвращает OpFunc
```

<a id="sym-284005"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseUnaryCS.cpp, строка 8 · function

```
bool UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 8–22

```
10 Если (!FHlslShaderBase::ShouldCompilePermutation(Parameters))
12   Возвращает false
15 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
17 Объявляет — EElementWiseUnaryOperatorType OpType = PermutationVector.Get<TElementWiseUnaryCS::FOperatorType>();
18 Объявляет — const bool bAlphaOnGpu = PermutationVector.Get<TElementWiseUnaryCS::FAlphaOnGPU>();
19 Объявляет — const bool bBetaOnGpu = PermutationVector.Get<TElementWiseUnaryCS::FBetaOnGPU>();
21 Возвращает OpType == EElementWiseUnaryOperatorType::Clip || (!bAlphaOnGpu && !bBetaOnGpu)
```

<a id="sym-284006"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseUnaryCS.cpp, строка 24 · function

```
void UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 24–35

```
26 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
28 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FElementWiseUnaryConstants::NUM_GROUP_THREADS)
30 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
32 Объявляет — const FString OpFunc = GetOpFunc(PermutationVector.Get<FOperatorType>());
34 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTWISE_OP(X)"), *OpFunc)
```

<a id="sym-284007"></a>

## UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::GetOpFunc

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseUnaryCS.cpp, строка 37 · function

```
const FString UE::NNEHlslShaders::Internal::TElementWiseUnaryCS::GetOpFunc(EElementWiseUnaryOperatorType OpType)
```

AST · строки 37–95

```
39 Объявляет — FString OpTable[(int32) EElementWiseUnaryOperatorType::MAX];
41 Цикл — for (int32 Idx = 0; Idx < (int32) EElementWiseUnaryOperatorType::MAX; ++Idx)
43   Записывает в OpTable[Idx] значение FString("")
46 Операция — #define OP(OpName, OpFunc) OpTable[(int32) EElementWiseUnaryOperatorType::OpName] = OpFunc
47 Вызывает OP(Abs, TEXT("abs(X)"))
48 Вызывает OP(Acos, TEXT("acos(X)"))
49 Вызывает OP(Acosh, TEXT("acosh(X)"))
50 Вызывает OP(Asin, TEXT("asin(X)"))
51 Вызывает OP(Asinh, TEXT("asinh(X)"))
52 Вызывает OP(Atan, TEXT("atan(X)"))
53 Вызывает OP(Atanh, TEXT("atanh(X)"))
56 Вызывает OP(Ceil, TEXT("ceil(X)"))
57 Вызывает OP(Clip, TEXT("clipOp(X)"))
58 Вызывает OP(Cos, TEXT("cos(X)"))
59 Вызывает OP(Cosh, TEXT("cosh(X)"))
60 Вызывает OP(Elu, TEXT("elu(X)"))
61 Вызывает OP(Erf, TEXT("erf(X)"))
62 Вызывает OP(Exp, TEXT("exp(X)"))
63 Вызывает OP(Floor, TEXT("floor(X)"))
64 Вызывает OP(IsInf, TEXT("isinf(X)"))
65 Вызывает OP(IsNan, TEXT("isnan(X)"))
66 Вызывает OP(HardSigmoid, TEXT("hardSigmoid(X)"))
67 Вызывает OP(HardSwish, TEXT("hardSwish(X)"))
68 Вызывает OP(LeakyRelu, TEXT("leakyRelu(X)"))
69 Вызывает OP(Log, TEXT("log(X)"))
70 Вызывает OP(Neg, TEXT("-(X)"))
72 Вызывает OP(Reciprocal, TEXT("1 / (X)"))
73 Вызывает OP(Relu, TEXT("relu(X)"))
74 Вызывает OP(Round, TEXT("round(X)"))
75 Вызывает OP(Selu, TEXT("selu(X)"))
76 Вызывает OP(Sigmoid, TEXT("sigmoid(X)"))
77 Вызывает OP(Sign, TEXT("sign(X)"))
78 Вызывает OP(Sin, TEXT("sin(X)"))
79 Вызывает OP(Sinh, TEXT("sinh(X)"))
80 Вызывает OP(Softplus, TEXT("softplus(X)"))
81 Вызывает OP(Softsign, TEXT("softsign(X)"))
82 Вызывает OP(Sqrt, TEXT("sqrt(X)"))
83 Вызывает OP(Tan, TEXT("tan(X)"))
84 Вызывает OP(Tanh, TEXT("tanh(X)"))
85 Операция — #undef OP
87 Объявляет — FString OpFunc = OpTable[(int32) OpType];
89 Если (OpFunc == FString(""))
91   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Undefined ElementWise Unary operator name for operator:%d", int(OpType))
94 Возвращает OpFunc
```

<a id="sym-284008"></a>

## UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseVariadicCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–19

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FElementWiseVariadicConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
16 Объявляет — const FString OpFunc = GetOpFunc(PermutationVector.Get<FOperatorType>());
18 Вызывает OutEnvironment.SetDefine(TEXT("ELEMENTWISE_OP(X,Y)"), *OpFunc)
```

<a id="sym-284009"></a>

## UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::GetOpFunc

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersElementWiseVariadicCS.cpp, строка 21 · function

```
const FString UE::NNEHlslShaders::Internal::TElementWiseVariadicCS::GetOpFunc(EElementWiseVariadicOperatorType OpType)
```

AST · строки 21–45

```
23 Объявляет — FString OpTable[(int32) EElementWiseVariadicOperatorType::MAX];
25 Цикл — for (int32 Idx = 0; Idx < (int32) EElementWiseVariadicOperatorType::MAX; ++Idx)
27   Записывает в OpTable[Idx] значение FString("")
30 Операция — #define OP(OpName, OpFunc) OpTable[(int32) EElementWiseVariadicOperatorType::OpName] = OpFunc
31 Вызывает OP(Max, TEXT("max(X,Y)"))
32 Вызывает OP(Min, TEXT("min(X,Y)"))
33 Вызывает OP(Mean, TEXT("((X)+(Y))"))
34 Вызывает OP(Sum, TEXT("((X)+(Y))"))
35 Операция — #undef OP
37 Объявляет — FString OpFunc = OpTable[(int32)OpType];
39 Если (OpFunc == "")
41   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Undefined ElementWise Variadic operator name for operator:%d", int(OpType))
44 Возвращает OpFunc
```

<a id="sym-284010"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGatherCS.cpp, строка 9 · function

```
void UE::NNEHlslShaders::Internal::TGatherCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 9–16

```
11 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("DATA_TYPE"), 0)
13 Вызывает OutEnvironment.SetDefine(TEXT("INDICES_TYPE"), 0)
14 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_DIMENSIONS"), FGatherConstants::MAX_NUM_DIMENSIONS)
15 Вызывает OutEnvironment.SetDefine(TEXT("NUM_GROUP_THREADS"), FGatherConstants::NUM_GROUP_THREADS)
```

<a id="sym-284011"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGatherCS.cpp, строка 19 · function

```
void UE::NNEHlslShaders::Internal::TGatherCS::FillInParameters(int32 Axis,const NNE::FTensorShape & Data,const NNE::FTensorShape & Indices,FParameters & Parameters)
```

AST · строки 19–74

```
21 Записывает в Parameters.Axis значение Axis
23 Объявляет — TArray<int32> OutputShape;
24 Вызывает OutputShape.SetNum(Indices.Rank() + (Data.Rank() - 1))
25 Объявляет — int32 index = 0;
26 Записывает в Parameters.OutputSize значение 1
27 Цикл — for (int32 i = 0; i < Axis; i++, index++)
29   Записывает в OutputShape[index] значение Data.GetData()[i]
30   Обновляет Parameters.OutputSize операцией *= с OutputShape[index]
32 Цикл — for (int32 i = 0; i < Indices.Rank(); i++, index++)
34   Записывает в OutputShape[index] значение Indices.GetData()[i]
35   Обновляет Parameters.OutputSize операцией *= с OutputShape[index]
37 Цикл — for (int32 i = (Axis + 1); i < Data.Rank(); i++, index++)
39   Записывает в OutputShape[index] значение Data.GetData()[i]
40   Обновляет Parameters.OutputSize операцией *= с OutputShape[index]
43 Записывает в Parameters.NumDataDimensions значение Data.Rank()
44 Записывает в Parameters.NumIndicesDimensions значение Indices.Rank()
46 Объявляет — int32 DataStride = 1;
47 Цикл — for (int32 i = Data.Rank() - 1; i >= 0; i--)
49   Записывает в Parameters.DataStride_IndicesStride_OutputStride_DataSizes[i].X значение DataStride
50   Записывает в Parameters.OneDivDataStride_OneDivIndicesStride_OneDivOutputStride[i].X значение 1.0 / (float)DataStride
51   Обновляет DataStride операцией *= с Data.GetData()[i]
54 Объявляет — int32 IndicesStride = 1;
55 Цикл — for (int32 i = Indices.Rank() - 1; i >= 0; i--)
57   Записывает в Parameters.DataStride_IndicesStride_OutputStride_DataSizes[i].Y значение IndicesStride
58   Записывает в Parameters.OneDivDataStride_OneDivIndicesStride_OneDivOutputStride[i].Y значение 1.0 / (float)IndicesStride
59   Обновляет IndicesStride операцией *= с Indices.GetData()[i]
62 Объявляет — int32 OutputStride = 1;
63 Цикл — for (int32 i = OutputShape.Num() - 1; i >= 0; i--)
65   Записывает в Parameters.DataStride_IndicesStride_OutputStride_DataSizes[i].Z значение OutputStride
66   Записывает в Parameters.OneDivDataStride_OneDivIndicesStride_OneDivOutputStride[i].Z значение 1.0 / (float)OutputStride
67   Обновляет OutputStride операцией *= с OutputShape[i]
70 Цикл — for (int32 Idx = 0; Idx < Data.Rank(); ++Idx)
72   Записывает в Parameters.DataStride_IndicesStride_OutputStride_DataSizes[Idx].W значение Data.GetData()[Idx]
```

<a id="sym-284012"></a>

## UE::NNEHlslShaders::Internal::TGatherCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGatherCS.cpp, строка 77 · function

```
FIntVector UE::NNEHlslShaders::Internal::TGatherCS::GetGroupCount(const FParameters & Parameters)
```

AST · строки 77–80

```
79 Возвращает FIntVector(FMath::DivideAndRoundUp(Parameters.OutputSize, FGatherConstants::NUM_GROUP_THREADS), 1, 1)
```

<a id="sym-284013"></a>

## UE::NNEHlslShaders::Internal::GetMatrixParametersMatMul

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGemmCS.cpp, строка 20 · function

```
GemmMatrixParameters UE::NNEHlslShaders::Internal::GetMatrixParametersMatMul(const NNE::FTensorShape & InputA,const NNE::FTensorShape & InputB)
```

AST · строки 20–75

```
22 Вызывает check(InputA.Rank() != 0)
23 Вызывает check(InputB.Rank() != 0)
25 Объявляет — GemmMatrixParameters Result;
26 Объявляет — int32 NumStackDimensionsA = FMath::Max((int32)InputA.Rank() - 2, 0);
27 Объявляет — int32 NumStackDimensionsB = FMath::Max((int32)InputB.Rank() - 2, 0);
28 Объявляет — int32 NumStackDimensions = FMath::Max(NumStackDimensionsA, NumStackDimensionsB);
30 Вызывает check(NumStackDimensions <= FGemmConstants::MAX_NUM_STACK_DIMENSIONS)
33 Если (NumStackDimensionsA > 0 && NumStackDimensionsB > 0)
35   Объявляет — const int32 NumDimToCheck = FMath::Min(NumStackDimensionsA, NumStackDimensionsB);
36   Цикл — for (int32 i = 0; i < NumDimToCheck; i++)
38     Объявляет — const uint32 VolumeA = InputA.GetData()[NumStackDimensionsA - 1 - i];
39     Объявляет — const uint32 VolumeB = InputB.GetData()[NumStackDimensionsB - 1 - i];
41     Вызывает check(VolumeA == 1 || VolumeB == 1 || VolumeA == VolumeB)
45 Объявляет — const bool IsVectorA = InputA.Rank() == 1;
46 Объявляет — const bool IsVectorB = InputB.Rank() == 1;
48 Записывает в Result.M значение IsVectorA ? 1 : InputA.GetData()[InputA.Rank() - 2]
49 Записывает в Result.N значение IsVectorB ? 1 : InputB.GetData()[InputB.Rank() - 1]
50 Записывает в Result.K значение InputA.GetData()[IsVectorA ? 0 : InputA.Rank() - 1]
51 Вызывает check(InputB.GetData()[IsVectorB ? 0 : InputB.Rank() - 2] == Result.K)
53 Вызывает Result.StackShapeA.Init(1, NumStackDimensions)
54 Вызывает Result.StackShapeB.Init(1, NumStackDimensions)
56 Цикл — for (int32 i = 0; i < NumStackDimensions; i++)
58   Объявляет — int32 IdxA = InputA.Rank() - 3 - i;
59   Объявляет — int32 IdxB = InputB.Rank() - 3 - i;
61   Записывает в Result.StackShapeA[Result.StackShapeA.Num() - 1 - i] значение IdxA >= 0 ? InputA.GetData()[IdxA] : 1
62   Записывает в Result.StackShapeB[Result.StackShapeB.Num() - 1 - i] значение IdxB >= 0 ? InputB.GetData()[IdxB] : 1
65 Вызывает Result.StackStrideA.Init(1, NumStackDimensions)
66 Вызывает Result.StackStrideB.Init(1, NumStackDimensions)
68 Цикл — for (int32 i = NumStackDimensions - 2; i >= 0; i--)
70   Записывает в Result.StackStrideA[i] значение Result.StackStrideA[i + 1] * Result.StackShapeA[i + 1]
71   Записывает в Result.StackStrideB[i] значение Result.StackStrideB[i + 1] * Result.StackShapeB[i + 1]
74 Возвращает Result
```

<a id="sym-284014"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGemmCS.cpp, строка 77 · function

```
void UE::NNEHlslShaders::Internal::TGemmCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 77–81

```
79 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
80 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_STACK_DIMENSIONS"), FGemmConstants::MAX_NUM_STACK_DIMENSIONS)
```

<a id="sym-284015"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGemmCS.cpp, строка 83 · function

```
void UE::NNEHlslShaders::Internal::TGemmCS::FillInParameters(float Alpha,float Beta,int32 TransA,int32 TransB,const NNE::FTensorShape & InputA,const NNE::FTensorShape & InputB,const NNE::FTensorShape * InputC,float CScalar,TGemmCS::FParameters & Parameters)
```

AST · строки 83–112

```
85 Вызывает check(InputA.Rank() == 2)
86 Вызывает check(InputB.Rank() == 2)
88 Объявляет — uint32 M = TransA != 0 ? InputA.GetData()[1] : InputA.GetData()[0];
89 Объявляет — uint32 K = TransA != 0 ? InputA.GetData()[0] : InputA.GetData()[1];
90 Объявляет — uint32 N = TransB != 0 ? InputB.GetData()[0] : InputB.GetData()[1];
91 Вызывает check(K == (TransB != 0 ? InputB.GetData()[1] : InputB.GetData()[0]))
93 Записывает в Parameters.Alpha значение Alpha
94 Записывает в Parameters.Beta значение Beta
95 Записывает в Parameters.TransA значение TransA
96 Записывает в Parameters.TransB значение TransB
97 Записывает в Parameters.M значение M
98 Записывает в Parameters.N значение N
99 Записывает в Parameters.K значение K
100 Записывает в Parameters.MxK значение M * K
101 Записывает в Parameters.KxN значение K * N
102 Записывает в Parameters.MxN значение M * N
103 Записывает в Parameters.CWidth значение 0
104 Записывает в Parameters.CHeight значение 0
105 Если (InputC != nullptr)
107   Записывает в Parameters.CWidth значение InputC->Rank() == 0 ? 0 : InputC->GetData()[InputC->Rank() - 1]
107   Операция — ;
108   Записывает в Parameters.CHeight значение InputC->Rank() == 0 ? 0 : InputC->Rank() == 1 ? 1 : InputC->GetData()[InputC->Rank() - 2]
111 Записывает в Parameters.CScalar значение CScalar
```

<a id="sym-284016"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::FillInParametersMatMul

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGemmCS.cpp, строка 114 · function

```
void UE::NNEHlslShaders::Internal::TGemmCS::FillInParametersMatMul(const NNE::FTensorShape & InputA,const NNE::FTensorShape & InputB,TGemmCS::FParameters & Parameters)
```

AST · строки 114–136

```
116 Объявляет — GemmMatrixParameters Params = GetMatrixParametersMatMul(InputA, InputB);
118 Записывает в Parameters.Alpha значение 1.0f
119 Записывает в Parameters.Beta значение 1.0f
120 Записывает в Parameters.TransA значение 0
121 Записывает в Parameters.TransB значение 0
122 Записывает в Parameters.M значение Params.M
123 Записывает в Parameters.N значение Params.N
124 Записывает в Parameters.K значение Params.K
125 Записывает в Parameters.MxK значение Params.M * Params.K
126 Записывает в Parameters.KxN значение Params.K * Params.N
127 Записывает в Parameters.MxN значение Params.M * Params.N
128 Записывает в Parameters.CWidth значение 0
129 Записывает в Parameters.CHeight значение 0
130 Записывает в Parameters.CScalar значение 0.0f
132 Цикл — for (int32 i = 0; i < Params.StackShapeA.Num(); i++)
134   Записывает в Parameters.StackShapeA_StackShapeB_StackStrideA_StackStrideB[i] значение FUint32Vector4(Params.StackShapeA[i], Params.StackShapeB[i], Params.StackStrideA[i], Params.StackStrideB[i])
```

<a id="sym-284017"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::GetGroupCount

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGemmCS.cpp, строка 138 · function

```
FIntVector UE::NNEHlslShaders::Internal::TGemmCS::GetGroupCount(const TGemmCS::FParameters & Parameters,EGemmAlgorithm Algorithm,int32 NumStackDimensions)
```

AST · строки 138–188

```
140 Объявляет — int32 OutputStackSize = 1;
141 Цикл — for (int32 i = 0; i < NumStackDimensions; i++)
143   Обновляет OutputStackSize операцией *= с FMath::Max( Parameters.StackShapeA_StackShapeB_StackStrideA_StackStrideB[i].X, Parameters.StackShapeA_StackShapeB_StackStrideA_StackStrideB[i].Y)
148 Объявляет — int32 ThreadGroupCountValueZ = FMath::DivideAndRoundUp(OutputStackSize, 1);
149 Объявляет — int32 ThreadGroupCountValueY = FMath::DivideAndRoundUp((int32)Parameters.M, 8);
150 Объявляет — int32 ThreadGroupCountValueX = FMath::DivideAndRoundUp((int32)Parameters.N, 8);
151 Выбор ветви — switch (Algorithm)
153   Ветка EGemmAlgorithm::Simple8x8
154   Ветка EGemmAlgorithm::SharedMemory8x8
155     Записывает в ThreadGroupCountValueX значение FMath::DivideAndRoundUp((int32)Parameters.N, 8)
156     Записывает в ThreadGroupCountValueY значение FMath::DivideAndRoundUp((int32)Parameters.M, 8)
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EGemmAlgorithm::Simple16x16
159   Ветка EGemmAlgorithm::SharedMemory16x16
160   Ветка EGemmAlgorithm::MultiWrite1x16
161   Ветка EGemmAlgorithm::MultiWrite2x16
162     Записывает в ThreadGroupCountValueX значение FMath::DivideAndRoundUp((int32)Parameters.N, 16)
163     Записывает в ThreadGroupCountValueY значение FMath::DivideAndRoundUp((int32)Parameters.M, 16)
164     Выходит из ближайшего цикла или switch — break;
165   Ветка EGemmAlgorithm::Simple32x32
166   Ветка EGemmAlgorithm::SharedMemory32x32
167   Ветка EGemmAlgorithm::MultiWrite1x32
168   Ветка EGemmAlgorithm::MultiWrite2x32
169   Ветка EGemmAlgorithm::MultiWrite4x32
170     Записывает в ThreadGroupCountValueX значение FMath::DivideAndRoundUp((int32)Parameters.N, 32)
171     Записывает в ThreadGroupCountValueY значение FMath::DivideAndRoundUp((int32)Parameters.M, 32)
172     Выходит из ближайшего цикла или switch — break;
173   Ветка EGemmAlgorithm::Simple256x1
174     Записывает в ThreadGroupCountValueX значение FMath::DivideAndRoundUp((int32)Parameters.N, 256)
175     Записывает в ThreadGroupCountValueY значение Parameters.M
176     Выходит из ближайшего цикла или switch — break;
177   Ветка EGemmAlgorithm::MultiWrite2x64
178   Ветка EGemmAlgorithm::MultiWrite4x64
179   Ветка EGemmAlgorithm::MultiWrite8x64
180     Записывает в ThreadGroupCountValueX значение FMath::DivideAndRoundUp((int32)Parameters.N, 64)
181     Записывает в ThreadGroupCountValueY значение FMath::DivideAndRoundUp((int32)Parameters.M, 64)
182     Выходит из ближайшего цикла или switch — break;
183   Ветка default
184     Выходит из ближайшего цикла или switch — break;
187 Возвращает FIntVector(ThreadGroupCountValueX, ThreadGroupCountValueY, ThreadGroupCountValueZ)
```

<a id="sym-284018"></a>

## UE::NNEHlslShaders::Internal::TGemmCS::GetAlgorithm

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersGemmCS.cpp, строка 190 · function

```
EGemmAlgorithm UE::NNEHlslShaders::Internal::TGemmCS::GetAlgorithm(const TGemmCS::FParameters & Parameters)
```

AST · строки 190–193

```
192 Возвращает EGemmAlgorithm::MultiWrite1x32
```

<a id="sym-284019"></a>

## UE::NNEHlslShaders::Internal::TInstanceNormalizationCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersInstanceNormalizationCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::TInstanceNormalizationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–12

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
11 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FInstanceNormalizationConstants::NUM_GROUP_THREADS)
```

<a id="sym-284020"></a>

## UE::NNEHlslShaders::Internal::TLayerNormalizationCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersLayerNormalizationCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::TLayerNormalizationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–14

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
11 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), FLayerNormalizationConstants::NUM_GROUP_THREADS)
13 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284021"></a>

## UE::NNEHlslShaders::Internal::TLayerNormalizationCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersLayerNormalizationCS.cpp, строка 16 · function

```
void UE::NNEHlslShaders::Internal::TLayerNormalizationCS::FillInParameters(TConstArrayView<uint32> Shape,int32 Axis,float Epsilon,TLayerNormalizationCS::FParameters * Parameters)
```

AST · строки 16–30

```
18 Вызывает check(Axis >= 0 && Axis < Shape.Num())
19 Вызывает check(Parameters)
21 Объявляет — uint32 LayerSize = 1;
22 Цикл — for(int DimIdx = Axis; DimIdx < Shape.Num(); ++DimIdx)
24   Обновляет LayerSize операцией *= с Shape[DimIdx]
27 Записывает в Parameters->LayerSize значение LayerSize
28 Записывает в Parameters->Axis значение Axis
29 Записывает в Parameters->Epsilon значение Epsilon
```

<a id="sym-284022"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeRDGHlsl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-284023"></a>

## FNNEHlslShadersModule::StartupModule

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersModule.cpp, строка 14 · function

```
void FNNEHlslShadersModule::StartupModule()
```

AST · строки 14–27

```
16 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("NNERuntimeRDG"));
17 Если (Plugin.IsValid())
19   Объявляет — const FString ShadersDir = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders/Private/NNEHlslShaders"));
20   Вызывает AddShaderSourceDirectoryMapping(TEXT("/NNEHlslShaders"), ShadersDir)
22 Иначе
24   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Shaders directory not added. Failed to find NNERuntimeRDG plugin")
```

<a id="sym-284024"></a>

## FNNEHlslShadersModule::ShutdownModule

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersModule.cpp, строка 29 · function

```
void FNNEHlslShadersModule::ShutdownModule()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-284025"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FNNEHlslShadersModule,NNEHlslShaders)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-284026"></a>

## UE::NNEHlslShaders::Internal::FPadCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersPadCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FPadCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–15

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FPadConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284027"></a>

## UE::NNEHlslShaders::Internal::FPadCS::LexFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersPadCS.cpp, строка 17 · function

```
void UE::NNEHlslShaders::Internal::FPadCS::LexFromString(EPadMode & OutValue,const TCHAR * StringVal)
```

AST · строки 17–23

```
19 Записывает в OutValue значение EPadMode::CONSTANT
20 Если (FCString::Stricmp(StringVal, TEXT("CONSTANT")) == 0)
20   Записывает в OutValue значение EPadMode::CONSTANT
21 Иначе
21   Если (FCString::Stricmp(StringVal, TEXT("REFLECT")) == 0)
21     Записывает в OutValue значение EPadMode::REFLECT
22   Иначе
22     Если (FCString::Stricmp(StringVal, TEXT("EDGE")) == 0)
22       Записывает в OutValue значение EPadMode::EDGE
```

<a id="sym-284028"></a>

## UE::NNEHlslShaders::Internal::FPoolCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersPoolCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FPoolCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–15

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FPoolConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284029"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersReduceCS.cpp, строка 9 · function

```
void UE::NNEHlslShaders::Internal::TReduceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 9–14

```
11 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
13 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), FReduceConstants::THREADGROUP_SIZE)
```

<a id="sym-284030"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::FillInParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersReduceCS.cpp, строка 16 · function

```
void UE::NNEHlslShaders::Internal::TReduceCS::FillInParameters(TConstArrayView<uint32> Shape,int32 Axis,TReduceCS::FParameters * Parameters)
```

AST · строки 16–36

```
18 Вызывает check(Axis >= 0 && Axis <= Shape.Num())
19 Вызывает check(Parameters)
21 Объявляет — int32 NumElemBeforeAxis = 1;
22 Объявляет — int32 NumElemAfterAxis = 1;
23 Цикл — for (int32 d = 0; d < Axis; ++d)
25   Обновляет NumElemBeforeAxis операцией *= с Shape[d]
27 Цикл — for (int32 d = Axis + 1; d < Shape.Num(); ++d)
29   Обновляет NumElemAfterAxis операцией *= с Shape[d]
32 Записывает в Parameters->NumElemBeforeAxis значение NumElemBeforeAxis
33 Записывает в Parameters->AxisSize значение Shape[Axis]
34 Записывает в Parameters->NumElemAfterAxis значение NumElemAfterAxis
35 Записывает в Parameters->Epsilon значение 0
```

<a id="sym-284031"></a>

## UE::NNEHlslShaders::Internal::TReduceCS::EnqueueRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersReduceCS.cpp, строка 38 · function

```
void UE::NNEHlslShaders::Internal::TReduceCS::EnqueueRDG(FRDGBuilder & GraphBuilder,TReduceCS::FParameters * InParameters,FRDGBufferRef Input,FRDGBufferRef Output,EReduceOperatorType OperatorType,FRDGBufferRef Output2)
```

AST · строки 38–86

```
40 Вызывает check(InParameters)
42 Записывает в InParameters->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input, PF_R32_FLOAT))
43 Записывает в InParameters->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output, PF_R32_FLOAT))
44 Если (Output2 != nullptr)
45   Записывает в InParameters->Output2 значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output2, PF_R32_FLOAT))
48 Объявляет — TReduceCS::FPermutationDomain PermutationVector;
49 Вызывает PermutationVector.Set<TReduceCS::FReduceType>(OperatorType)
51 Объявляет — TShaderMapRef<TReduceCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
53 Объявляет — FIntVector3 NumDispatches ( 1, (int32)InParameters->NumElemAfterAxis / GRHIMaxDispatchThreadGroupsPerDimension.Y + 1, (int32)InParameters->NumElemBeforeAxis / GRHIMaxDispatchThreadGroupsPerDimension.Z + 1 );
59 Цикл — for(int32 DispatchIdxY = 0; DispatchIdxY < NumDispatches.Y; ++DispatchIdxY)
61   Цикл — for(int32 DispatchIdxZ = 0; DispatchIdxZ < NumDispatches.Z; ++DispatchIdxZ)
63     Объявляет — FIntVector ThreadGroupCount { 1, DispatchIdxY == NumDispatches.Y - 1 ? (int32)InParameters->NumElemAfterAxis % GRHIMaxDispatchThreadGroupsPerDimension.Y : GRHIMaxDispatchThreadGroupsPerDimension.Y, DispatchIdxZ == NumDispatches.Z - 1 ? (int32)InParameters->NumElemBeforeAxis % GRHIMaxDispatchThreadGroupsPerDimension.Z : GRHIMaxDispatchThreadGroupsPerDimension.Z };
70     Объявляет — TReduceCS::FParameters* CurParameters = GraphBuilder.AllocParameters(InParameters);
71     Записывает в CurParameters->DispatchIdxAndStride.X значение (uint32) DispatchIdxY
72     Записывает в CurParameters->DispatchIdxAndStride.Y значение (uint32) DispatchIdxZ
73     Записывает в CurParameters->DispatchIdxAndStride.Z значение (uint32) GRHIMaxDispatchThreadGroupsPerDimension.Y
74     Записывает в CurParameters->DispatchIdxAndStride.W значение (uint32) GRHIMaxDispatchThreadGroupsPerDimension.Z
76     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Reduce.OneAxis.Dispatch.%d.%d", DispatchIdxY, DispatchIdxZ), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, CurParameters, ThreadGroupCount)
```

<a id="sym-284032"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersResizeCS.cpp, строка 8 · function

```
bool UE::NNEHlslShaders::Internal::FResizeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 8–26

```
10 Если (!FHlslShaderBase::ShouldCompilePermutation(Parameters))
12   Возвращает false
15 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
17 Объявляет — EMode Mode = PermutationVector.Get<FResizeCS::FMode>();
20 Если (Mode == EMode::Cubic)
22   Возвращает false
25 Возвращает true
```

<a id="sym-284033"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersResizeCS.cpp, строка 28 · function

```
void UE::NNEHlslShaders::Internal::FResizeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 28–35

```
30 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
32 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FResizeConstants::NUM_GROUP_THREADS)
34 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284034"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::CoordTransModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersResizeCS.cpp, строка 37 · function

```
ECoordTransMode UE::NNEHlslShaders::Internal::FResizeCS::CoordTransModeFromString(const TCHAR * StringVal)
```

AST · строки 37–49

```
39 Объявляет — ECoordTransMode OutValue = ECoordTransMode::HalfPixel;
40 Если (FCString::Stricmp(StringVal, TEXT("half_pixel")) == 0)
40   Записывает в OutValue значение ECoordTransMode::HalfPixel
41 Иначе
41   Если (FCString::Stricmp(StringVal, TEXT("half_pixel_symmetric")) == 0)
41     Записывает в OutValue значение ECoordTransMode::HalfPixelSymmetric
42   Иначе
42     Если (FCString::Stricmp(StringVal, TEXT("pytorch_half_pixel")) == 0)
42       Записывает в OutValue значение ECoordTransMode::PytorchHalfPixel
43     Иначе
43       Если (FCString::Stricmp(StringVal, TEXT("align_corners")) == 0)
43         Записывает в OutValue значение ECoordTransMode::AlignCorners
44       Иначе
44         Если (FCString::Stricmp(StringVal, TEXT("asymmetric")) == 0)
44           Записывает в OutValue значение ECoordTransMode::Asymmetric
45         Иначе
45           Если (FCString::Stricmp(StringVal, TEXT("tf_half_pixel_for_nn")) == 0)
45             Записывает в OutValue значение ECoordTransMode::TfHalfPixelForNn
46           Иначе
46             Если (FCString::Stricmp(StringVal, TEXT("tf_crop_and_resize")) == 0)
46               Записывает в OutValue значение ECoordTransMode::TfCropAndResize
48 Возвращает OutValue
```

<a id="sym-284035"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::ModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersResizeCS.cpp, строка 51 · function

```
EMode UE::NNEHlslShaders::Internal::FResizeCS::ModeFromString(const TCHAR * StringVal)
```

AST · строки 51–59

```
53 Объявляет — EMode OutValue = EMode::Nearest;
54 Если (FCString::Stricmp(StringVal, TEXT("nearest")) == 0)
54   Записывает в OutValue значение EMode::Nearest
55 Иначе
55   Если (FCString::Stricmp(StringVal, TEXT("linear")) == 0)
55     Записывает в OutValue значение EMode::Linear
56   Иначе
56     Если (FCString::Stricmp(StringVal, TEXT("cubic")) == 0)
56       Записывает в OutValue значение EMode::Cubic
58 Возвращает OutValue
```

<a id="sym-284036"></a>

## UE::NNEHlslShaders::Internal::FResizeCS::NearestModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersResizeCS.cpp, строка 61 · function

```
ENearestMode UE::NNEHlslShaders::Internal::FResizeCS::NearestModeFromString(const TCHAR * StringVal)
```

AST · строки 61–70

```
63 Объявляет — ENearestMode OutValue = ENearestMode::RoundPreferFloor;
64 Если (FCString::Stricmp(StringVal, TEXT("round_prefer_floor")) == 0)
64   Записывает в OutValue значение ENearestMode::RoundPreferFloor
65 Иначе
65   Если (FCString::Stricmp(StringVal, TEXT("round_prefer_ceil")) == 0)
65     Записывает в OutValue значение ENearestMode::RoundPreferCeil
66   Иначе
66     Если (FCString::Stricmp(StringVal, TEXT("floor")) == 0)
66       Записывает в OutValue значение ENearestMode::Floor
67     Иначе
67       Если (FCString::Stricmp(StringVal, TEXT("ceil")) == 0)
67         Записывает в OutValue значение ENearestMode::Ceil
69 Возвращает OutValue
```

<a id="sym-284037"></a>

## UE::NNEHlslShaders::Internal::FScatterNDCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersScatterNDCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FScatterNDCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–14

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), FScatterNDConstants::NUM_GROUP_THREADS)
```

<a id="sym-284038"></a>

## UE::NNEHlslShaders::Internal::FScatterNDCS::ReductionFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersScatterNDCS.cpp, строка 16 · function

```
EScatterNDReductionType UE::NNEHlslShaders::Internal::FScatterNDCS::ReductionFromString(const TCHAR * StringVal)
```

AST · строки 16–26

```
18 Объявляет — EScatterNDReductionType OutValue = EScatterNDReductionType::None;
19 Если (FCString::Stricmp(StringVal, TEXT("none")) == 0)
19   Записывает в OutValue значение EScatterNDReductionType::None
20 Иначе
20   Если (FCString::Stricmp(StringVal, TEXT("add")) == 0)
20     Записывает в OutValue значение EScatterNDReductionType::Add
21   Иначе
21     Если (FCString::Stricmp(StringVal, TEXT("mul")) == 0)
21       Записывает в OutValue значение EScatterNDReductionType::Mul
22     Иначе
22       Если (FCString::Stricmp(StringVal, TEXT("max")) == 0)
22         Записывает в OutValue значение EScatterNDReductionType::Max
23       Иначе
23         Если (FCString::Stricmp(StringVal, TEXT("min")) == 0)
23           Записывает в OutValue значение EScatterNDReductionType::Min
25 Возвращает OutValue
```

<a id="sym-284039"></a>

## UE::NNEHlslShaders::Internal::FSliceCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersSliceCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FSliceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–15

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FSliceConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284040"></a>

## UE::NNEHlslShaders::Internal::TSoftmaxCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersSoftmaxCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::TSoftmaxCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–15

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FSoftmaxConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284041"></a>

## UE::NNEHlslShaders::Internal::FSplitCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersSplitCS.cpp, строка 8 · function

```
bool UE::NNEHlslShaders::Internal::FSplitCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

AST · строки 8–18

```
10 Если (!FHlslShaderBase::ShouldCompilePermutation(InParameters))
12   Возвращает false
15 Объявляет — const FPermutationDomain PermutationVector(InParameters.PermutationId);
17 Возвращает PermutationVector.Get<FSplitCS::FSplitAxis>() < PermutationVector.Get<FSplitCS::FSplitRank>()
```

<a id="sym-284042"></a>

## UE::NNEHlslShaders::Internal::FSplitCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersSplitCS.cpp, строка 20 · function

```
void UE::NNEHlslShaders::Internal::FSplitCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 20–29

```
22 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
24 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FSplitConstants::NUM_GROUP_THREADS)
25 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_SPLITS"), FSplitConstants::MAX_NUM_SPLITS)
26 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_DIMENSIONS"), FSplitConstants::MAX_NUM_DIMENSIONS)
28 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284043"></a>

## UE::NNEHlslShaders::Internal::FTransposeCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersTransposeCS.cpp, строка 8 · function

```
void UE::NNEHlslShaders::Internal::FTransposeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–15

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FTransposeConstants::NUM_GROUP_THREADS)
14 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284044"></a>

## UE::NNEHlslShaders::Internal::ShaderDataTypeToName

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersTypeHelper.cpp, строка 7 · function

```
const TCHAR * UE::NNEHlslShaders::Internal::ShaderDataTypeToName(ENNEShaderDataType ShaderType)
```

AST · строки 7–24

```
9 Выбор ветви — switch (ShaderType)
11   Ветка ENNEShaderDataType::BOOL
11     Возвращает TEXT("bool")
12   Ветка ENNEShaderDataType::FLOAT16
12     Возвращает TEXT("float16_t")
13   Ветка ENNEShaderDataType::FLOAT32
13     Возвращает TEXT("float")
14   Ветка ENNEShaderDataType::INT8
14     Возвращает TEXT("int8_t")
15   Ветка ENNEShaderDataType::INT16
15     Возвращает TEXT("int16_t")
16   Ветка ENNEShaderDataType::INT32
16     Возвращает TEXT("int32_t")
17   Ветка ENNEShaderDataType::UINT8
17     Возвращает TEXT("uint8_t")
18   Ветка ENNEShaderDataType::UINT16
18     Возвращает TEXT("uint16_t")
19   Ветка ENNEShaderDataType::UINT32
19     Возвращает TEXT("uint32_t")
20   Ветка default
21     Вызывает check(false)
22     Возвращает nullptr
```

<a id="sym-284045"></a>

## UE::NNEHlslShaders::Internal::TensorToShaderDataType

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersTypeHelper.cpp, строка 26 · function

```
ENNEShaderDataType UE::NNEHlslShaders::Internal::TensorToShaderDataType(ENNETensorDataType TensorType)
```

AST · строки 26–43

```
28 Выбор ветви — switch (TensorType)
30   Ветка ENNETensorDataType::Boolean
30     Возвращает ENNEShaderDataType::BOOL
31   Ветка ENNETensorDataType::Half
31     Возвращает ENNEShaderDataType::FLOAT16
32   Ветка ENNETensorDataType::Float
32     Возвращает ENNEShaderDataType::FLOAT32
33   Ветка ENNETensorDataType::Int8
33     Возвращает ENNEShaderDataType::INT8
34   Ветка ENNETensorDataType::Int16
34     Возвращает ENNEShaderDataType::INT16
35   Ветка ENNETensorDataType::Int32
35     Возвращает ENNEShaderDataType::INT32
36   Ветка ENNETensorDataType::UInt8
36     Возвращает ENNEShaderDataType::UINT8
37   Ветка ENNETensorDataType::UInt16
37     Возвращает ENNEShaderDataType::UINT16
38   Ветка ENNETensorDataType::UInt32
38     Возвращает ENNEShaderDataType::UINT32
39   Ветка default
40     Вызывает check(false)
41     Возвращает (ENNEShaderDataType)0
```

<a id="sym-284046"></a>

## UE::NNEHlslShaders::Internal::TensorDataTypeToPixelFormat

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersTypeHelper.cpp, строка 45 · function

```
EPixelFormat UE::NNEHlslShaders::Internal::TensorDataTypeToPixelFormat(ENNETensorDataType TensorType)
```

AST · строки 45–62

```
47 Выбор ветви — switch (TensorType)
49   Ветка ENNETensorDataType::Boolean
49     Возвращает EPixelFormat::PF_R8
50   Ветка ENNETensorDataType::Half
50     Возвращает EPixelFormat::PF_R16F
51   Ветка ENNETensorDataType::Float
51     Возвращает EPixelFormat::PF_R32_FLOAT
52   Ветка ENNETensorDataType::Int8
52     Возвращает EPixelFormat::PF_R8_SINT
53   Ветка ENNETensorDataType::Int16
53     Возвращает EPixelFormat::PF_R16_SINT
54   Ветка ENNETensorDataType::Int32
54     Возвращает EPixelFormat::PF_R32_SINT
55   Ветка ENNETensorDataType::UInt8
55     Возвращает EPixelFormat::PF_R8_UINT
56   Ветка ENNETensorDataType::UInt16
56     Возвращает EPixelFormat::PF_R16_UINT
57   Ветка ENNETensorDataType::UInt32
57     Возвращает EPixelFormat::PF_R32_UINT
58   Ветка default
59     Вызывает check(false)
60     Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-284047"></a>

## UE::NNEHlslShaders::Internal::FUpsampleCS::ShouldCompilePermutation

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersUpsampleCS.cpp, строка 8 · function

```
bool UE::NNEHlslShaders::Internal::FUpsampleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 8–23

```
10 Если (!FHlslShaderBase::ShouldCompilePermutation(Parameters))
12   Возвращает false
15 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
17 Объявляет — EUpsampleMode Mode = PermutationVector.Get<FUpsampleCS::FUpsampleMode>();
18 Объявляет — const int32 NumDimensions = PermutationVector.Get<FUpsampleCS::FUpsampleNumDimensions>();
20 Возвращает Mode == EUpsampleMode::Nearest || (Mode == EUpsampleMode::Bilinear && NumDimensions > 1) || (Mode == EUpsampleMode::Trilinear && NumDimensions > 2)
```

<a id="sym-284048"></a>

## UE::NNEHlslShaders::Internal::FUpsampleCS::ModifyCompilationEnvironment

Plugins/Experimental/NNERuntimeRDG/Source/NNEHlslShaders/Private/NNEHlslShadersUpsampleCS.cpp, строка 25 · function

```
void UE::NNEHlslShaders::Internal::FUpsampleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 25–32

```
27 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
29 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), FUpsampleConstants::NUM_GROUP_THREADS)
31 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
```

<a id="sym-284049"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Cast::ApplyWithResolvedTypes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperCast.cpp, строка 8 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Cast::ApplyWithResolvedTypes(TConstArrayView<TIn> InArray,TArray<TOut> & OutArray)
```

AST · строки 8–17

```
10 Вызывает check(OutArray.IsEmpty())
11 Вызывает OutArray.Reset(InArray.Num())
13 Перебор — for (TIn e : InArray)
15   Вызывает OutArray.Add((TOut)e)
```

<a id="sym-284050"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Cast::ApplyWithResolvedOutputType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperCast.cpp, строка 19 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Cast::ApplyWithResolvedOutputType(const FTensor & Tensor,FTensor & OutputTensor)
```

AST · строки 19–49

```
21 Объявляет — ENNETensorDataType SourceType = Tensor.GetDataType();
22 Объявляет — TArray<TOutput> OutputData;
24 Выбор ветви — switch (SourceType)
26   Ветка ENNETensorDataType::Float
28     Вызывает ApplyWithResolvedTypes(Tensor.GetPreparedData<float>(), OutputData)
29     Выходит из ближайшего цикла или switch — break;
31   Ветка ENNETensorDataType::Half
33     Вызывает ApplyWithResolvedTypes(Tensor.GetPreparedData<FFloat16>(), OutputData)
34     Выходит из ближайшего цикла или switch — break;
36   Ветка ENNETensorDataType::Int32
38     Вызывает ApplyWithResolvedTypes(Tensor.GetPreparedData<int32>(), OutputData)
39     Выходит из ближайшего цикла или switch — break;
41   Ветка ENNETensorDataType::Int64
43     Вызывает ApplyWithResolvedTypes(Tensor.GetPreparedData<int64>(), OutputData)
44     Выходит из ближайшего цикла или switch — break;
48 Вызывает OutputTensor.SetPreparedData<TOutput>(OutputData)
```

<a id="sym-284051"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Cast::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperCast.cpp, строка 51 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Cast::Apply(const FTensor & Tensor,FTensor & OutputTensor)
```

AST · строки 51–84

```
54 Объявляет — static constexpr int32 MaxItemInInputTensors = NNE::FTensorShape::MaxRank * 2;
56 Если (Tensor.HasPreparedData() && (Tensor.GetVolume() <= MaxItemInInputTensors))
59   Объявляет — ENNETensorDataType DestinationType = OutputTensor.GetDataType();
60   Выбор ветви — switch (DestinationType)
62     Ветка ENNETensorDataType::Float
64       Вызывает ApplyWithResolvedOutputType<float>(Tensor, OutputTensor)
65       Выходит из ближайшего цикла или switch — break;
67     Ветка ENNETensorDataType::Half
69       Вызывает ApplyWithResolvedOutputType<FFloat16>(Tensor, OutputTensor)
70       Выходит из ближайшего цикла или switch — break;
72     Ветка ENNETensorDataType::Int32
74       Вызывает ApplyWithResolvedOutputType<int32>(Tensor, OutputTensor)
75       Выходит из ближайшего цикла или switch — break;
77     Ветка ENNETensorDataType::Int64
79       Вызывает ApplyWithResolvedOutputType<int64>(Tensor, OutputTensor)
80       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284052"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Cast::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperCast.h, строка 11 · prototype

```
void UE::NNERuntimeRDG::Private::CPUHelper::Cast::Apply(const FTensor & Tensor,FTensor & OutputTensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284051)

<a id="sym-284053"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Concat::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperConcat.cpp, строка 10 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Concat::Apply(TConstArrayView<FTensorRef> InputTensors,FTensor & OutputTensor,int32 Axis)
```

AST · строки 10–60

```
12 Объявляет — static constexpr int32 MaxItemInOutputTensor = NNE::FTensorShape::MaxRank * 2;
14 Если (OutputTensor.GetVolume() >= MaxItemInOutputTensor)
16   Завершает вызов без значения
19 Если (OutputTensor.GetDataType() != ENNETensorDataType::Float)
21   Завершает вызов без значения
24 Перебор — for (FTensorRef InputTensor : InputTensors)
26   Вызывает check(InputTensor != nullptr)
27   Если (!InputTensor->HasPreparedData())
29     Завершает вызов без значения
33 Вызывает check(Axis >= 0 && Axis < OutputTensor.GetShape().Rank())
35 Объявляет — TArray<float> OutputData;
36 Объявляет — const Private::TensorIdxIterator itOutput(OutputTensor.GetShape());
37 Объявляет — int32 ConcatAxisOffset = 0;
39 Вызывает OutputData.SetNumUninitialized(OutputTensor.GetVolume())
41 Перебор — for (FTensorRef InputTensor : InputTensors)
43   Объявляет — TConstArrayView<float> InputData = InputTensor->GetPreparedData<float>();
44   Объявляет — Private::TensorIdxIterator itInput(InputTensor->GetShape());
46   Тело цикла — do
48     Объявляет — TArray<uint32> CurOutputPosition(itInput.GetPositions());
49     Обновляет CurOutputPosition[Axis] операцией += с ConcatAxisOffset
51     Объявляет — float Value = InputData[itInput.GetIndex()];
52     Записывает в OutputData[itOutput.GetIndexFromPosition(CurOutputPosition)] значение Value
46   Условие продолжения — (itInput.Advance())
56   Обновляет ConcatAxisOffset операцией += с InputTensor->GetShape().GetData()[Axis]
59 Вызывает OutputTensor.SetPreparedData<float>(OutputData)
```

<a id="sym-284054"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Concat::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperConcat.h, строка 10 · prototype

```
void UE::NNERuntimeRDG::Private::CPUHelper::Concat::Apply(TConstArrayView<FTensorRef> InputTensors,FTensor & OutputTensor,int32 Axis)
```

[Разбор связанной реализации](symbols-0285.md#sym-284053)

<a id="sym-284055"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 14 · prototype

```
TData UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(TData X,TData Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-284056"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 16 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

AST · строки 16–16

```
16 Возвращает X + Y
```

<a id="sym-284057"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 17 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

AST · строки 17–17

```
17 Возвращает X / Y
```

<a id="sym-284058"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 18 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

Возвращает результат FMath::Fmod с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает FMath::Fmod(X, Y)
```

<a id="sym-284059"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 19 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

AST · строки 19–19

```
19 Возвращает X * Y
```

<a id="sym-284060"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 20 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

AST · строки 20–20

```
20 Возвращает (X < 0.0f) ? (Y * X) : X
```

<a id="sym-284061"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 21 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

Возвращает результат FMath::Pow с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FMath::Pow(X, Y)
```

<a id="sym-284062"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 22 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(float X,float Y)
```

AST · строки 22–22

```
22 Возвращает X - Y
```

<a id="sym-284063"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 24 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 24–24

```
24 Возвращает X + Y
```

<a id="sym-284064"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 25 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 25–25

```
25 Возвращает X / Y
```

<a id="sym-284065"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 26 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 26–26

```
26 Возвращает X % Y
```

<a id="sym-284066"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 27 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 27–27

```
27 Возвращает X * Y
```

<a id="sym-284067"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 28 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 28–28

```
28 Возвращает (X < 0.0f) ? (Y * X) : X
```

<a id="sym-284068"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 29 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 29–29

```
29 Возвращает (int32)FMath::Pow((float)X, (float)Y)
```

<a id="sym-284069"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 30 · function

```
int32 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int32 X,int32 Y)
```

AST · строки 30–30

```
30 Возвращает X - Y
```

<a id="sym-284070"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 32 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 32–32

```
32 Возвращает X + Y
```

<a id="sym-284071"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 33 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 33–33

```
33 Возвращает X / Y
```

<a id="sym-284072"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 34 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 34–34

```
34 Возвращает X % Y
```

<a id="sym-284073"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 35 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 35–35

```
35 Возвращает X * Y
```

<a id="sym-284074"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 36 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 36–36

```
36 Возвращает (X < 0.0f) ? (Y * X) : X
```

<a id="sym-284075"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 37 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 37–37

```
37 Возвращает (int64)FMath::Pow((float)X, (float)Y)
```

<a id="sym-284076"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 38 · function

```
int64 UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(int64 X,int64 Y)
```

AST · строки 38–38

```
38 Возвращает X - Y
```

<a id="sym-284077"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 40 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(const FTensor & LHSTensor,const FTensor & RHSTensor,FTensor & OutputTensor)
```

AST · строки 40–68

```
43 Объявляет — static constexpr int32 MaxItemInInputTensors = NNE::FTensorShape::MaxRank * 2;
45 Если (LHSTensor.HasPreparedData() && RHSTensor.HasPreparedData() && (LHSTensor.GetVolume() <= MaxItemInInputTensors) && (RHSTensor.GetVolume() <= MaxItemInInputTensors))
50   Объявляет — TConstArrayView<TData> LHSData = LHSTensor.GetPreparedData<TData>();
51   Объявляет — TConstArrayView<TData> RHSData = RHSTensor.GetPreparedData<TData>();
52   Объявляет — TArray<TData> OutputData;
53   Вызывает OutputData.Reserve(OutputTensor.GetVolume())
55   Объявляет — Private::TensorIdxIterator it(OutputTensor.GetShape());
56   Тело цикла — do
58     Объявляет — int32 LHSIdx = it.GetIndexToBroadcastedShape(LHSTensor.GetShape());
59     Объявляет — int32 RHSIdx = it.GetIndexToBroadcastedShape(RHSTensor.GetShape());
60     Объявляет — TData LHSValue = LHSData.GetData()[LHSIdx];
61     Объявляет — TData RHSValue = RHSData.GetData()[RHSIdx];
62     Вызывает OutputData.Add(Apply<OpType, TData>(LHSValue, RHSValue))
56   Условие продолжения — (it.Advance())
65   Вызывает check(OutputData.Num() == OutputTensor.GetVolume())
66   Вызывает OutputTensor.SetPreparedData<TData>(OutputData)
```

<a id="sym-284078"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::ApplyResolvedDataType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 70 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::ApplyResolvedDataType(EElementWiseBinaryOperatorType OpType,const FTensor & LHSTensor,const FTensor & RHSTensor,FTensor & OutputTensor)
```

AST · строки 70–98

```
72 Выбор ветви — switch (OpType)
74   Ветка EElementWiseBinaryOperatorType::Add
75     Вызывает Apply<EElementWiseBinaryOperatorType::Add, TData>(LHSTensor, RHSTensor, OutputTensor)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EElementWiseBinaryOperatorType::Div
78     Вызывает Apply<EElementWiseBinaryOperatorType::Div, TData>(LHSTensor, RHSTensor, OutputTensor)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EElementWiseBinaryOperatorType::Mod
81     Вызывает Apply<EElementWiseBinaryOperatorType::Mod, TData>(LHSTensor, RHSTensor, OutputTensor)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EElementWiseBinaryOperatorType::Mul
84     Вызывает Apply<EElementWiseBinaryOperatorType::Mul, TData>(LHSTensor, RHSTensor, OutputTensor)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EElementWiseBinaryOperatorType::Prelu
87     Вызывает Apply<EElementWiseBinaryOperatorType::Prelu, TData>(LHSTensor, RHSTensor, OutputTensor)
88     Выходит из ближайшего цикла или switch — break;
89   Ветка EElementWiseBinaryOperatorType::Pow
90     Вызывает Apply<EElementWiseBinaryOperatorType::Pow, TData>(LHSTensor, RHSTensor, OutputTensor)
91     Выходит из ближайшего цикла или switch — break;
92   Ветка EElementWiseBinaryOperatorType::Sub
93     Вызывает Apply<EElementWiseBinaryOperatorType::Sub, TData>(LHSTensor, RHSTensor, OutputTensor)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка default
96     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284079"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.cpp, строка 100 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType OpType,const FTensor & LHSTensor,const FTensor & RHSTensor,FTensor & OutputTensor)
```

AST · строки 100–116

```
102 Выбор ветви — switch (OutputTensor.GetDataType())
104   Ветка ENNETensorDataType::Float
105     Вызывает ApplyResolvedDataType<float>(OpType, LHSTensor, RHSTensor, OutputTensor)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка ENNETensorDataType::Int32
108     Вызывает ApplyResolvedDataType<int32>(OpType, LHSTensor, RHSTensor, OutputTensor)
109     Выходит из ближайшего цикла или switch — break;
110   Ветка ENNETensorDataType::Int64
111     Вызывает ApplyResolvedDataType<int64>(OpType, LHSTensor, RHSTensor, OutputTensor)
112     Выходит из ближайшего цикла или switch — break;
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284080"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseBinary.h, строка 12 · prototype

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseBinary::Apply(UE::NNEHlslShaders::Internal::EElementWiseBinaryOperatorType OpType,const FTensor & LHSTensor,const FTensor & RHSTensor,FTensor & OutputTensor)
```

Реализация для этой записи пока не установлена.

<a id="sym-284081"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 13 · prototype

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0285.md#sym-284082) · [вариант 2](symbols-0285.md#sym-284083) · [вариант 3](symbols-0285.md#sym-284084) · [вариант 4](symbols-0285.md#sym-284085) · [вариант 5](symbols-0285.md#sym-284086) · [вариант 6](symbols-0285.md#sym-284087) · [вариант 7](symbols-0285.md#sym-284088) · [вариант 8](symbols-0285.md#sym-284089) · [вариант 9](symbols-0285.md#sym-284090) · [вариант 10](symbols-0285.md#sym-284091) · [вариант 11](symbols-0285.md#sym-284092) · [вариант 12](symbols-0285.md#sym-284093) · [вариант 13](symbols-0285.md#sym-284094) · [вариант 14](symbols-0285.md#sym-284095) · [вариант 15](symbols-0285.md#sym-284096) · [вариант 16](symbols-0285.md#sym-284097) · [вариант 17](symbols-0285.md#sym-284098) · [вариант 18](symbols-0285.md#sym-284099) · [вариант 19](symbols-0285.md#sym-284100) · [вариант 20](symbols-0285.md#sym-284101) · [вариант 21](symbols-0285.md#sym-284102) · [вариант 22](symbols-0285.md#sym-284103) · [вариант 23](symbols-0285.md#sym-284104) · [вариант 24](symbols-0285.md#sym-284105) · [вариант 25](symbols-0285.md#sym-284106) · [вариант 26](symbols-0285.md#sym-284107) · [вариант 27](symbols-0285.md#sym-284108) · [вариант 28](symbols-0285.md#sym-284109) · [вариант 29](symbols-0285.md#sym-284110) · [вариант 30](symbols-0285.md#sym-284111) · [вариант 31](symbols-0285.md#sym-284112) · [вариант 32](symbols-0285.md#sym-284113) · [вариант 33](symbols-0285.md#sym-284114) · [вариант 34](symbols-0285.md#sym-284115) · [вариант 35](symbols-0285.md#sym-284116)

<a id="sym-284082"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 15 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Abs с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FMath::Abs(X)
```

<a id="sym-284083"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 17 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Acos с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает FMath::Acos(X)
```

<a id="sym-284084"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 19 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 19–31

```
21 Объявляет — float FloatNan = FMath::Sqrt(-1.0f);
22 Объявляет — float yAboveOne = FMath::Loge(X + FMath::Sqrt(X + 1.0f) * FMath::Sqrt(X - 1.0f));
23 Если (X == 1.0f)
25   Возвращает 0.0f
27 Иначе
29   Возвращает (X >= 1.0f) ? yAboveOne : FloatNan
```

<a id="sym-284085"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 33 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Asin с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FMath::Asin(X)
```

<a id="sym-284086"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 35 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 35–38

```
37 Возвращает FMath::Loge(X + FMath::Sqrt(1 + (X * X)))
```

<a id="sym-284087"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 40 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Atan с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FMath::Atan(X)
```

<a id="sym-284088"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 42 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 42–45

```
44 Возвращает 0.5f * (FMath::Loge(1 + X) - FMath::Loge(1 - X))
```

<a id="sym-284089"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 47 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::CeilToFloat с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FMath::CeilToFloat(X)
```

<a id="sym-284090"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 49 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Clamp с аргументами X, Alpha, Beta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FMath::Clamp(X, Alpha, Beta)
```

<a id="sym-284091"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 51 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Cos с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FMath::Cos(X)
```

<a id="sym-284092"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 53 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 53–56

```
55 Возвращает 0.5f * (FMath::Exp(X) + FMath::Exp(-X))
```

<a id="sym-284093"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 58 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 58–63

```
60 Объявляет — float yNeg = Alpha * (FMath::Exp(X) - 1.0f);
61 Объявляет — float yPosOrZero = X;
62 Возвращает (X >= 0.0f) ? yPosOrZero : yNeg
```

<a id="sym-284094"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 65 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Exp с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает FMath::Exp(X)
```

<a id="sym-284095"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 67 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Floor с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FMath::Floor(X)
```

<a id="sym-284096"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 69 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 69–69

```
69 Возвращает !FMath::IsFinite(X)
```

<a id="sym-284097"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 71 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::IsNaN с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FMath::IsNaN(X)
```

<a id="sym-284098"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 73 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 73–76

```
75 Возвращает FMath::Max(0.0f, FMath::Min(1.0f, Alpha * X + Beta))
```

<a id="sym-284099"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 78 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 78–81

```
80 Возвращает Apply<EElementWiseUnaryOperatorType::HardSigmoid>(X, 1.0f / 6.0f, 0.5f, Gamma)
```

<a id="sym-284100"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 83 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 83–83

```
83 Возвращает (X >= 0.0f) ? X : Alpha * X
```

<a id="sym-284101"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 85 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Loge с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FMath::Loge(X)
```

<a id="sym-284102"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 87 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 87–87

```
87 Возвращает -X
```

<a id="sym-284103"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 89 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 89–89

```
89 Возвращает 1.0f/X
```

<a id="sym-284104"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 91 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Max с аргументами X, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает FMath::Max(X, 0.0f)
```

<a id="sym-284105"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 93 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::RoundToFloat с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает FMath::RoundToFloat(X)
```

<a id="sym-284106"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 95 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 95–100

```
97 Объявляет — float yNegOrZero = Gamma * (Alpha * FMath::Exp(X) - Alpha);
98 Объявляет — float yPos = Gamma * X;
99 Возвращает (X > 0.0f) ? yPos : yNegOrZero
```

<a id="sym-284107"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 102 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 102–102

```
102 Возвращает 1.0f / (1.0f + FMath::Exp(-X))
```

<a id="sym-284108"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 104 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Sign с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FMath::Sign(X)
```

<a id="sym-284109"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 106 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Sin с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FMath::Sin(X)
```

<a id="sym-284110"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 108 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Sinh с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает FMath::Sinh(X)
```

<a id="sym-284111"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 110 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 110–110

```
110 Возвращает FMath::Loge(FMath::Exp(X) + 1.0f)
```

<a id="sym-284112"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 112 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 112–112

```
112 Возвращает X / (1.0f + FMath::Abs(X))
```

<a id="sym-284113"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 114 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Sqrt с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает FMath::Sqrt(X)
```

<a id="sym-284114"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 116 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

Возвращает результат FMath::Tan с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает FMath::Tan(X)
```

<a id="sym-284115"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 118 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 118–123

```
120 Объявляет — float SinhValue = Apply<EElementWiseUnaryOperatorType::Sinh>(X, Alpha, Beta, Gamma);
121 Объявляет — float CoshValue = Apply<EElementWiseUnaryOperatorType::Cosh>(X, Alpha, Beta, Gamma);
122 Возвращает SinhValue / CoshValue
```

<a id="sym-284116"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 125 · function

```
float UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(float X,float Alpha,float Beta,float Gamma)
```

AST · строки 125–131

```
127 Объявляет — float a = 167.0f / 148.0f;
128 Объявляет — float b = 11.0f / 109.0f;
129 Объявляет — float x3 = X * X * X;
130 Возвращает Apply<EElementWiseUnaryOperatorType::Tanh>(a * X + b * x3, Alpha, Beta, Gamma)
```

<a id="sym-284117"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 133 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(const FTensor & Tensor,float Alpha,float Beta,float Gamma,FTensor & OutputTensor)
```

AST · строки 133–168

```
136 Объявляет — static constexpr int32 MaxItemInInputTensors = NNE::FTensorShape::MaxRank * 2;
138 Если (Tensor.HasPreparedData() && (Tensor.GetVolume() <= MaxItemInInputTensors))
140   Выбор ветви — switch (Tensor.GetDataType())
142     Ветка ENNETensorDataType::Float
144       Объявляет — TConstArrayView<float> TensorData = Tensor.GetPreparedData<float>();
145       Объявляет — TArray<float> OutputData;
146       Вызывает OutputData.Reserve(TensorData.Num())
147       Перебор — for (float elem : TensorData)
149         Вызывает OutputData.Add(Apply<OpType>(elem, Alpha, Beta, Gamma))
151       Вызывает OutputTensor.SetPreparedData<float>(OutputData)
152       Выходит из ближайшего цикла или switch — break;
153     Ветка ENNETensorDataType::Half
155       Объявляет — TConstArrayView<FFloat16> TensorData = Tensor.GetPreparedData<FFloat16>();
156       Объявляет — TArray<FFloat16> OutputData;
157       Вызывает OutputData.Reserve(TensorData.Num())
158       Перебор — for (FFloat16 elem : TensorData)
160         Вызывает OutputData.Add(Apply<OpType>(elem, Alpha, Beta, Gamma))
162       Вызывает OutputTensor.SetPreparedData<FFloat16>(OutputData)
163       Выходит из ближайшего цикла или switch — break;
164     Ветка default
165       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284118"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.cpp, строка 170 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType OpType,const FTensor & Tensor,float Alpha,float Beta,float Gamma,FTensor & OutputTensor)
```

AST · строки 170–282

```
172 Выбор ветви — switch (OpType)
174   Ветка EElementWiseUnaryOperatorType::Abs
175     Вызывает Apply<EElementWiseUnaryOperatorType::Abs>(Tensor, Alpha, Beta, Gamma, OutputTensor)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка EElementWiseUnaryOperatorType::Acos
178     Вызывает Apply<EElementWiseUnaryOperatorType::Acos>(Tensor, Alpha, Beta, Gamma, OutputTensor)
179     Выходит из ближайшего цикла или switch — break;
180   Ветка EElementWiseUnaryOperatorType::Acosh
181     Вызывает Apply<EElementWiseUnaryOperatorType::Acosh>(Tensor, Alpha, Beta, Gamma, OutputTensor)
182     Выходит из ближайшего цикла или switch — break;
183   Ветка EElementWiseUnaryOperatorType::Asin
184     Вызывает Apply<EElementWiseUnaryOperatorType::Asin>(Tensor, Alpha, Beta, Gamma, OutputTensor)
185     Выходит из ближайшего цикла или switch — break;
186   Ветка EElementWiseUnaryOperatorType::Asinh
187     Вызывает Apply<EElementWiseUnaryOperatorType::Asinh>(Tensor, Alpha, Beta, Gamma, OutputTensor)
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EElementWiseUnaryOperatorType::Atan
190     Вызывает Apply<EElementWiseUnaryOperatorType::Atan>(Tensor, Alpha, Beta, Gamma, OutputTensor)
191     Выходит из ближайшего цикла или switch — break;
192   Ветка EElementWiseUnaryOperatorType::Atanh
193     Вызывает Apply<EElementWiseUnaryOperatorType::Atanh>(Tensor, Alpha, Beta, Gamma, OutputTensor)
194     Выходит из ближайшего цикла или switch — break;
195   Ветка EElementWiseUnaryOperatorType::Ceil
196     Вызывает Apply<EElementWiseUnaryOperatorType::Ceil>(Tensor, Alpha, Beta, Gamma, OutputTensor)
197     Выходит из ближайшего цикла или switch — break;
198   Ветка EElementWiseUnaryOperatorType::Clip
199     Вызывает Apply<EElementWiseUnaryOperatorType::Clip>(Tensor, Alpha, Beta, Gamma, OutputTensor)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка EElementWiseUnaryOperatorType::Cos
202     Вызывает Apply<EElementWiseUnaryOperatorType::Cos>(Tensor, Alpha, Beta, Gamma, OutputTensor)
203     Выходит из ближайшего цикла или switch — break;
204   Ветка EElementWiseUnaryOperatorType::Cosh
205     Вызывает Apply<EElementWiseUnaryOperatorType::Cosh>(Tensor, Alpha, Beta, Gamma, OutputTensor)
206     Выходит из ближайшего цикла или switch — break;
207   Ветка EElementWiseUnaryOperatorType::Elu
208     Вызывает Apply<EElementWiseUnaryOperatorType::Elu>(Tensor, Alpha, Beta, Gamma, OutputTensor)
209     Выходит из ближайшего цикла или switch — break;
210   Ветка EElementWiseUnaryOperatorType::Erf
211     Вызывает Apply<EElementWiseUnaryOperatorType::Erf>(Tensor, Alpha, Beta, Gamma, OutputTensor)
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EElementWiseUnaryOperatorType::Exp
214     Вызывает Apply<EElementWiseUnaryOperatorType::Exp>(Tensor, Alpha, Beta, Gamma, OutputTensor)
215     Выходит из ближайшего цикла или switch — break;
216   Ветка EElementWiseUnaryOperatorType::Floor
217     Вызывает Apply<EElementWiseUnaryOperatorType::Floor>(Tensor, Alpha, Beta, Gamma, OutputTensor)
218     Выходит из ближайшего цикла или switch — break;
219   Ветка EElementWiseUnaryOperatorType::IsInf
220     Вызывает Apply<EElementWiseUnaryOperatorType::IsInf>(Tensor, Alpha, Beta, Gamma, OutputTensor)
221     Выходит из ближайшего цикла или switch — break;
222   Ветка EElementWiseUnaryOperatorType::IsNan
223     Вызывает Apply<EElementWiseUnaryOperatorType::IsNan>(Tensor, Alpha, Beta, Gamma, OutputTensor)
224     Выходит из ближайшего цикла или switch — break;
225   Ветка EElementWiseUnaryOperatorType::HardSigmoid
226     Вызывает Apply<EElementWiseUnaryOperatorType::HardSigmoid>(Tensor, Alpha, Beta, Gamma, OutputTensor)
227     Выходит из ближайшего цикла или switch — break;
228   Ветка EElementWiseUnaryOperatorType::HardSwish
229     Вызывает Apply<EElementWiseUnaryOperatorType::HardSwish>(Tensor, Alpha, Beta, Gamma, OutputTensor)
230     Выходит из ближайшего цикла или switch — break;
231   Ветка EElementWiseUnaryOperatorType::LeakyRelu
232     Вызывает Apply<EElementWiseUnaryOperatorType::LeakyRelu>(Tensor, Alpha, Beta, Gamma, OutputTensor)
233     Выходит из ближайшего цикла или switch — break;
234   Ветка EElementWiseUnaryOperatorType::Log
235     Вызывает Apply<EElementWiseUnaryOperatorType::Log>(Tensor, Alpha, Beta, Gamma, OutputTensor)
236     Выходит из ближайшего цикла или switch — break;
237   Ветка EElementWiseUnaryOperatorType::Neg
238     Вызывает Apply<EElementWiseUnaryOperatorType::Neg>(Tensor, Alpha, Beta, Gamma, OutputTensor)
239     Выходит из ближайшего цикла или switch — break;
240   Ветка EElementWiseUnaryOperatorType::Reciprocal
241     Вызывает Apply<EElementWiseUnaryOperatorType::Reciprocal>(Tensor, Alpha, Beta, Gamma, OutputTensor)
242     Выходит из ближайшего цикла или switch — break;
243   Ветка EElementWiseUnaryOperatorType::Relu
244     Вызывает Apply<EElementWiseUnaryOperatorType::Relu>(Tensor, Alpha, Beta, Gamma, OutputTensor)
245     Выходит из ближайшего цикла или switch — break;
246   Ветка EElementWiseUnaryOperatorType::Round
247     Вызывает Apply<EElementWiseUnaryOperatorType::Round>(Tensor, Alpha, Beta, Gamma, OutputTensor)
248     Выходит из ближайшего цикла или switch — break;
249   Ветка EElementWiseUnaryOperatorType::Selu
250     Вызывает Apply<EElementWiseUnaryOperatorType::Selu>(Tensor, Alpha, Beta, Gamma, OutputTensor)
251     Выходит из ближайшего цикла или switch — break;
252   Ветка EElementWiseUnaryOperatorType::Sigmoid
253     Вызывает Apply<EElementWiseUnaryOperatorType::Sigmoid>(Tensor, Alpha, Beta, Gamma, OutputTensor)
254     Выходит из ближайшего цикла или switch — break;
255   Ветка EElementWiseUnaryOperatorType::Sign
256     Вызывает Apply<EElementWiseUnaryOperatorType::Sign>(Tensor, Alpha, Beta, Gamma, OutputTensor)
257     Выходит из ближайшего цикла или switch — break;
258   Ветка EElementWiseUnaryOperatorType::Sin
259     Вызывает Apply<EElementWiseUnaryOperatorType::Sin>(Tensor, Alpha, Beta, Gamma, OutputTensor)
260     Выходит из ближайшего цикла или switch — break;
261   Ветка EElementWiseUnaryOperatorType::Sinh
262     Вызывает Apply<EElementWiseUnaryOperatorType::Sinh>(Tensor, Alpha, Beta, Gamma, OutputTensor)
263     Выходит из ближайшего цикла или switch — break;
264   Ветка EElementWiseUnaryOperatorType::Softplus
265     Вызывает Apply<EElementWiseUnaryOperatorType::Softplus>(Tensor, Alpha, Beta, Gamma, OutputTensor)
266     Выходит из ближайшего цикла или switch — break;
267   Ветка EElementWiseUnaryOperatorType::Softsign
268     Вызывает Apply<EElementWiseUnaryOperatorType::Softsign>(Tensor, Alpha, Beta, Gamma, OutputTensor)
269     Выходит из ближайшего цикла или switch — break;
270   Ветка EElementWiseUnaryOperatorType::Sqrt
271     Вызывает Apply<EElementWiseUnaryOperatorType::Sqrt>(Tensor, Alpha, Beta, Gamma, OutputTensor)
272     Выходит из ближайшего цикла или switch — break;
273   Ветка EElementWiseUnaryOperatorType::Tan
274     Вызывает Apply<EElementWiseUnaryOperatorType::Tan>(Tensor, Alpha, Beta, Gamma, OutputTensor)
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EElementWiseUnaryOperatorType::Tanh
277     Вызывает Apply<EElementWiseUnaryOperatorType::Tanh>(Tensor, Alpha, Beta, Gamma, OutputTensor)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284119"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperElementWiseUnary.h, строка 12 · prototype

```
void UE::NNERuntimeRDG::Private::CPUHelper::ElementWiseUnary::Apply(UE::NNEHlslShaders::Internal::EElementWiseUnaryOperatorType OpType,const FTensor & Tensor,float Alpha,float Beta,float Gamma,FTensor & OutputTensor)
```

Реализация для этой записи пока не установлена.

<a id="sym-284120"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Gather::Gather1DResolvedTypes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperGather.cpp, строка 9 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Gather::Gather1DResolvedTypes(const FTensor & DataTensor,const FTensor & IndicesTensor,FTensor & OutputTensor)
```

AST · строки 9–24

```
11 Объявляет — TConstArrayView<TData> DataData = DataTensor.GetPreparedData<TData>();
12 Объявляет — TConstArrayView<TInd> IndicesData = IndicesTensor.GetPreparedData<TInd>();
13 Объявляет — TArray<TData> OutputData;
15 Вызывает check(IndicesData.Num() == OutputTensor.GetVolume())
16 Вызывает OutputData.Reserve(IndicesData.Num())
18 Перебор — for (TInd indices : IndicesData)
20   Вызывает OutputData.Add(DataData[indices])
23 Вызывает OutputTensor.SetPreparedData<TData>(OutputData)
```

<a id="sym-284121"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Gather::Gather1DResolvedIndices

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperGather.cpp, строка 26 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Gather::Gather1DResolvedIndices(const FTensor & DataTensor,const FTensor & IndicesTensor,FTensor & OutputTensor)
```

AST · строки 26–40

```
28 Выбор ветви — switch (DataTensor.GetDataType())
30   Ветка ENNETensorDataType::Float
31     Вызывает Gather1DResolvedTypes<float, TInd>(DataTensor, IndicesTensor, OutputTensor)
32     Выходит из ближайшего цикла или switch — break;
33   Ветка ENNETensorDataType::Int32
34     Вызывает Gather1DResolvedTypes<int32, TInd>(DataTensor, IndicesTensor, OutputTensor)
35     Выходит из ближайшего цикла или switch — break;
36   Ветка ENNETensorDataType::Int64
37     Вызывает Gather1DResolvedTypes<int64, TInd>(DataTensor, IndicesTensor, OutputTensor)
38     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284122"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Gather::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperGather.cpp, строка 42 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Gather::Apply(const FTensor & DataTensor,const FTensor & IndicesTensor,int32 Axis,FTensor & OutputTensor)
```

AST · строки 42–86

```
44 Объявляет — static constexpr int32 MaxItemInOutputTensor = NNE::FTensorShape::MaxRank * 2;
46 Если (OutputTensor.GetVolume() >= MaxItemInOutputTensor)
48   Завершает вызов без значения
51 Если ((DataTensor.GetDataType() != ENNETensorDataType::Float) && (DataTensor.GetDataType() != ENNETensorDataType::Int64) && (DataTensor.GetDataType() != ENNETensorDataType::Int32))
55   Завершает вызов без значения
57 Вызывает check(OutputTensor.GetDataType() == DataTensor.GetDataType())
59 Если ((IndicesTensor.GetDataType() != ENNETensorDataType::Int32) && (IndicesTensor.GetDataType() != ENNETensorDataType::Int64))
62   Завершает вызов без значения
65 Если (!DataTensor.HasPreparedData() || !IndicesTensor.HasPreparedData())
67   Завершает вызов без значения
70 Если (DataTensor.GetShape().Rank() > 1 || IndicesTensor.GetShape().Rank() > 1)
72   Завершает вызов без значения
75 Вызывает check(Axis == 0)
77 Если (IndicesTensor.GetDataType() == ENNETensorDataType::Int64)
79   Вызывает Gather1DResolvedIndices<int64>(DataTensor, IndicesTensor, OutputTensor)
81 Иначе
83   Вызывает Gather1DResolvedIndices<int32>(DataTensor, IndicesTensor, OutputTensor)
```

<a id="sym-284123"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Gather::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperGather.h, строка 11 · prototype

```
void UE::NNERuntimeRDG::Private::CPUHelper::Gather::Apply(const FTensor & DataTensor,const FTensor & IndicesTensor,int32 Axis,FTensor & OutputTensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284122)

<a id="sym-284124"></a>

## UE::NNERuntimeRDG::Private::ShapeHelper::Reshape::ReshapeTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperReshape.h, строка 16 · function

```
bool UE::NNERuntimeRDG::Private::ShapeHelper::Reshape::ReshapeTensor(const NNE::FTensorShape & InputTensorShape,const FTensor & ShapeTensor,bool bAllowZero,OutputShapeType & OutShape)
```

AST · строки 16–79

```
23 Объявляет — TArray<DataType, TInlineAllocator<NNE::FTensorShape::MaxRank>> ReshapedShape(ShapeTensor.GetPreparedData<DataType>());
25 Если (!bAllowZero)
28   Если (Algo::Count(ReshapedShape, -1) > 1)
30     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Reshape: Shape tensor can't contain more than one '-1'.")
31     Возвращает false
33   Перебор — for (TEnumerateRef<DataType> Elem : EnumerateRange(ReshapedShape))
35     Если (!(*Elem != 0 || InputTensorShape.Rank() > Elem.GetIndex()))
37       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Reshape: Shape tensor contains '0' in an invalid place.")
38       Возвращает false
40     Записывает в *Elem значение *Elem == 0 ? InputTensorShape.GetData()[Elem.GetIndex()] : *Elem
47 Иначе
50   Если (Algo::Count(ReshapedShape, 0) != 0 && Algo::Count(ReshapedShape, -1) != 0)
52     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Reshape: Shape tensor contains both '0' and '-1'. This is not allowed.")
53     Возвращает false
57 Объявляет — auto PartialVolume = [](TConstArrayView<DataType> Shape) -> uint32 { uint32 Volume = 1; for (DataType Dim : Shape) { Volume *= Dim != -1 ? (DataType)Dim : 1; } return Volume; };
67 Вызывает OutShape.SetNumUninitialized(ReshapedShape.Num())
69 Перебор — for (TConstEnumerateRef<DataType> Elem : EnumerateRange(ReshapedShape))
71   Записывает в OutShape[Elem.GetIndex()] значение *Elem == -1 ? (uint32)InputTensorShape.Volume() / PartialVolume(ReshapedShape) : (uint32)*Elem
78 Возвращает true
```

<a id="sym-284125"></a>

## UE::NNERuntimeRDG::Private::ShapeHelper::Reshape::ReshapeTensor::__anonb647080e0102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperReshape.h, строка 58 · function

```
uint32 UE::NNERuntimeRDG::Private::ShapeHelper::Reshape::ReshapeTensor::__anonb647080e0102(TConstArrayView<DataType> Shape)
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — []
59 Объявляет — uint32 Volume = 1;
60 Перебор — for (DataType Dim : Shape)
62   Обновляет Volume операцией *= с Dim != -1 ? (DataType)Dim : 1
64 Возвращает Volume
```

<a id="sym-284126"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Slice::ApplyResolvedInputType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperSlice.cpp, строка 9 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Slice::ApplyResolvedInputType(const FTensor & InputTensor,FTensor & OutputTensor,TConstArrayView<int32> Starts,TConstArrayView<int32> Steps)
```

AST · строки 9–36

```
11 Вызывает check(InputTensor.HasPreparedData())
12 Вызывает check(InputTensor.GetShape().Rank() == Starts.Num())
13 Вызывает check(OutputTensor.GetShape().Rank() == Starts.Num())
14 Вызывает check(InputTensor.GetShape().Rank() == Steps.Num())
16 Объявляет — TArray<TData> OutputData;
17 Объявляет — TConstArrayView<TData> InputData = InputTensor.GetPreparedData<TData>();
18 Объявляет — Private::TensorIdxIterator ItOutput(OutputTensor.GetShape());
19 Объявляет — const Private::TensorIdxIterator ItInput(InputTensor.GetShape());
21 Вызывает OutputData.SetNumUninitialized(OutputTensor.GetVolume())
22 Тело цикла — do
24   Объявляет — TArray<uint32> CurInputPosition(ItOutput.GetPositions());
25   Цикл — for (int DimIdx = 0; DimIdx < CurInputPosition.Num(); ++DimIdx)
27     Записывает в CurInputPosition[DimIdx] значение Starts[DimIdx] + (int32) CurInputPosition[DimIdx] * Steps[DimIdx]
30   Объявляет — TData Value = InputData[ItInput.GetIndexFromPosition(CurInputPosition)];
31   Записывает в OutputData[ItOutput.GetIndex()] значение Value
22 Условие продолжения — (ItOutput.Advance())
35 Вызывает OutputTensor.SetPreparedData<TData>(OutputData)
```

<a id="sym-284127"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Slice::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperSlice.cpp, строка 38 · function

```
void UE::NNERuntimeRDG::Private::CPUHelper::Slice::Apply(const FTensor & InputTensor,FTensor & OutputTensor,TConstArrayView<int32> Starts,TConstArrayView<int32> Steps)
```

AST · строки 38–66

```
40 Объявляет — static constexpr int32 MaxItemInOutputTensor = NNE::FTensorShape::MaxRank * 2;
42 Если (OutputTensor.GetVolume() >= MaxItemInOutputTensor)
44   Завершает вызов без значения
47 Если (!InputTensor.HasPreparedData())
49   Завершает вызов без значения
52 Выбор ветви — switch (InputTensor.GetDataType())
54   Ветка ENNETensorDataType::Int32
55     Вызывает ApplyResolvedInputType<int32>(InputTensor, OutputTensor, Starts, Steps)
56     Выходит из ближайшего цикла или switch — break;
58   Ветка ENNETensorDataType::Int64
59     Вызывает ApplyResolvedInputType<int64>(InputTensor, OutputTensor, Starts, Steps)
60     Выходит из ближайшего цикла или switch — break;
62   Ветка ENNETensorDataType::Float
63     Вызывает ApplyResolvedInputType<float>(InputTensor, OutputTensor, Starts, Steps)
64     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-284128"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Slice::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperSlice.h, строка 11 · prototype

```
void UE::NNERuntimeRDG::Private::CPUHelper::Slice::Apply(const FTensor & InputTensor,FTensor & OutputTensor,TConstArrayView<int32> Starts,TConstArrayView<int32> Steps)
```

[Разбор связанной реализации](symbols-0285.md#sym-284127)

<a id="sym-284129"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Transpose::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperTranspose.cpp, строка 9 · function

```
bool UE::NNERuntimeRDG::Private::CPUHelper::Transpose::Apply(const FTensor & Tensor,TConstArrayView<int32> Perms,FTensor & OutputTensor)
```

AST · строки 9–57

```
11 Если (!Tensor.HasPreparedData())
13   Возвращает false
15 Если (Tensor.GetDataType() != ENNETensorDataType::Float)
17   Возвращает false
20 Объявляет — TConstArrayView<uint32> TensorShape = Tensor.GetShape().GetData();
21 Объявляет — TConstArrayView<float> InputData = Tensor.GetPreparedData<float>();
23 Вызывает check(Perms.Num() == TensorShape.Num())
25 Объявляет — TArray<uint32> TransposedShape;
26 Вызывает TransposedShape.SetNumUninitialized(TensorShape.Num())
27 Цикл — for (int32 i = 0; i < TensorShape.Num(); ++i)
29   Записывает в TransposedShape[i] значение TensorShape[Perms[i]]
32 Объявляет — TArray<float> TransposedData;
33 Вызывает TransposedData.SetNumUninitialized(InputData.Num())
34 Объявляет — TArray<uint32> TransposedPosition;
35 Вызывает TransposedPosition.SetNumUninitialized(TransposedShape.Num())
37 Объявляет — Private::TensorIdxIterator it(Tensor.GetShape());
38 Объявляет — const Private::TensorIdxIterator itTransposed(NNE::FTensorShape::Make(TransposedShape));
40 Тело цикла — do
42   Объявляет — TConstArrayView<uint32> Position = it.GetPositions();
43   Цикл — for (int32 i = 0; i < TensorShape.Num(); ++i)
45     Записывает в TransposedPosition[i] значение Position[Perms[i]]
48   Объявляет — float Value = InputData[it.GetIndex()];
49   Объявляет — int TransposedIndex = itTransposed.GetIndexFromPosition(TransposedPosition);
50   Записывает в TransposedData[TransposedIndex] значение Value
40 Условие продолжения — (it.Advance())
54 Вызывает OutputTensor.SetPreparedData<float>(TransposedData)
56 Возвращает true
```

<a id="sym-284130"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Transpose::TransposePreparedData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperTranspose.cpp, строка 59 · function

```
bool UE::NNERuntimeRDG::Private::CPUHelper::Transpose::TransposePreparedData(FTensor & Tensor,TConstArrayView<int32> Perms)
```

Возвращает результат Apply с аргументами Tensor, Perms, Tensor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–63

```
62 Возвращает Apply(Tensor, Perms, Tensor)
```

<a id="sym-284131"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Transpose::Apply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperTranspose.h, строка 11 · prototype

```
bool UE::NNERuntimeRDG::Private::CPUHelper::Transpose::Apply(const FTensor & DataTensor,TConstArrayView<int32> Perms,FTensor & OutputTensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284129)

<a id="sym-284132"></a>

## UE::NNERuntimeRDG::Private::CPUHelper::Transpose::TransposePreparedData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGHelperTranspose.h, строка 12 · prototype

```
bool UE::NNERuntimeRDG::Private::CPUHelper::Transpose::TransposePreparedData(FTensor & Tensor,TConstArrayView<int32> Perms)
```

[Разбор связанной реализации](symbols-0285.md#sym-284130)

<a id="sym-284133"></a>

## UE::NNERuntimeRDG::Private::LogHelper::GetTensorDataTypeName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGLogHelper.cpp, строка 8 · function

```
FString UE::NNERuntimeRDG::Private::LogHelper::GetTensorDataTypeName(ENNETensorDataType DataType)
```

AST · строки 8–31

```
10 Выбор ветви — switch (DataType)
12   Ветка ENNETensorDataType::None
12     Возвращает TEXT("None")
13   Ветка ENNETensorDataType::Char
13     Возвращает TEXT("Char")
14   Ветка ENNETensorDataType::Boolean
14     Возвращает TEXT("Boolean")
15   Ветка ENNETensorDataType::Half
15     Возвращает TEXT("Half")
16   Ветка ENNETensorDataType::Float
16     Возвращает TEXT("Float")
17   Ветка ENNETensorDataType::Double
17     Возвращает TEXT("Double")
18   Ветка ENNETensorDataType::Int8
18     Возвращает TEXT("Int8")
19   Ветка ENNETensorDataType::Int16
19     Возвращает TEXT("Int16")
20   Ветка ENNETensorDataType::Int32
20     Возвращает TEXT("Int32")
21   Ветка ENNETensorDataType::Int64
21     Возвращает TEXT("Int64")
22   Ветка ENNETensorDataType::UInt8
22     Возвращает TEXT("UInt8")
23   Ветка ENNETensorDataType::UInt16
23     Возвращает TEXT("UInt16")
24   Ветка ENNETensorDataType::UInt32
24     Возвращает TEXT("UInt32")
25   Ветка ENNETensorDataType::UInt64
25     Возвращает TEXT("UInt64")
26   Ветка ENNETensorDataType::Complex64
26     Возвращает TEXT("Complex64")
27   Ветка ENNETensorDataType::Complex128
27     Возвращает TEXT("Complex128")
28   Ветка ENNETensorDataType::BFloat16
28     Возвращает TEXT("BFloat16")
29   Ветка default
29     Возвращает TEXT("Unknown!")
```

<a id="sym-284134"></a>

## UE::NNERuntimeRDG::Private::LogHelper::GetTensorDataTypeName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGLogHelper.h, строка 10 · prototype

```
FString UE::NNERuntimeRDG::Private::LogHelper::GetTensorDataTypeName(ENNETensorDataType DataType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284133)

<a id="sym-284135"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.cpp, строка 8 · function

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensorImpl(TArray<int32,Allocator> & Attr,const FTensorRef Tensor)
```

AST · строки 8–35

```
10 Вызывает check(Tensor != nullptr)
11 Вызывает Attr.Reset()
13 Если (!Tensor->IsConstant())
15   Возвращает false
18 Если (Tensor->GetDataType() == ENNETensorDataType::Int64)
20   Перебор — for (int64 Value64 : Tensor->GetPreparedData<int64>())
22     Объявляет — int64 ValueClamped = FMath::Clamp<int64>(Value64, MIN_int32, MAX_int32);
23     Вызывает Attr.Add((int32)ValueClamped)
26   Возвращает true
28 Иначе
28   Если (Tensor->GetDataType() == ENNETensorDataType::Int32)
30     Вызывает Attr.Append(Tensor->GetPreparedData<int32>())
31     Возвращает true
34 Возвращает false
```

<a id="sym-284136"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.cpp, строка 37 · function

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor(TArray<int32,TInlineAllocator<NNE::FTensorShape::MaxRank>> & Attr,const FTensorRef Tensor)
```

Возвращает результат GetInt32ArrayFromConstTensorImpl с аргументами Attr, Tensor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GetInt32ArrayFromConstTensorImpl(Attr, Tensor)
```

<a id="sym-284137"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.cpp, строка 42 · function

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor(TArray<int32,TInlineAllocator<2* NNE::FTensorShape::MaxRank>> & Attr,const FTensorRef Tensor)
```

Возвращает результат GetInt32ArrayFromConstTensorImpl с аргументами Attr, Tensor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetInt32ArrayFromConstTensorImpl(Attr, Tensor)
```

<a id="sym-284138"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.cpp, строка 47 · function

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor(TArray<int32> & Attr,const FTensorRef Tensor)
```

Возвращает результат GetInt32ArrayFromConstTensorImpl с аргументами Attr, Tensor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetInt32ArrayFromConstTensorImpl(Attr, Tensor)
```

<a id="sym-284139"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.h, строка 11 · prototype

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor(TArray<int32,TInlineAllocator<NNE::FTensorShape::MaxRank>> & Attr,const FTensorRef Tensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284136)

<a id="sym-284140"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.h, строка 12 · prototype

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor(TArray<int32,TInlineAllocator<2* NNE::FTensorShape::MaxRank>> & Attr,const FTensorRef Tensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284137)

<a id="sym-284141"></a>

## UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGOperatorHelper.h, строка 13 · prototype

```
bool UE::NNERuntimeRDG::Private::OperatorHelper::GetInt32ArrayFromConstTensor(TArray<int32> & Attr,const FTensorRef Tensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284138)

<a id="sym-284142"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::TensorIdxIterator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.cpp, строка 7 · function

```
UE::NNERuntimeRDG::Private::TensorIdxIterator::TensorIdxIterator(const NNE::FTensorShape & InTensorShape)
```

AST · строки 7–10

```
7 Инициализирует — : TensorShape(InTensorShape)
9 Вызывает CurrentPosition.Init(0, InTensorShape.Rank())
```

<a id="sym-284143"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::Advance

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.cpp, строка 12 · function

```
bool UE::NNERuntimeRDG::Private::TensorIdxIterator::Advance()
```

AST · строки 12–24

```
14 Цикл — for (int32 i = TensorShape.Rank() - 1; i >= 0; --i)
16   Операция — ++CurrentPosition[i]
17   Если (CurrentPosition[i] < TensorShape.GetData()[i])
19     Возвращает true
21   Записывает в CurrentPosition[i] значение 0
23 Возвращает false
```

<a id="sym-284144"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetPositions

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.cpp, строка 26 · function

```
TConstArrayView<uint32> UE::NNERuntimeRDG::Private::TensorIdxIterator::GetPositions() const
```

AST · строки 26–29

```
28 Возвращает CurrentPosition
```

<a id="sym-284145"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexToBroadcastedShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.cpp, строка 31 · function

```
int32 UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexToBroadcastedShape(const NNE::FTensorShape & InTensorShape) const
```

AST · строки 31–45

```
33 Объявляет — int32 Index = 0;
34 Объявляет — int32 DimBaseOffset = 1;
35 Цикл — for (int32 r = TensorShape.Rank() - 1; r >= 0; --r)
37   Если (r >= InTensorShape.Rank())
39     Выходит из ближайшего цикла или switch — break;
41   Обновляет Index операцией += с FMath::Min(CurrentPosition[r], InTensorShape.GetData()[r]-1) * DimBaseOffset
42   Обновляет DimBaseOffset операцией *= с FMath::Min(TensorShape.GetData()[r], InTensorShape.GetData()[r])
44 Возвращает Index
```

<a id="sym-284146"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndex

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.cpp, строка 47 · function

```
int32 UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndex() const
```

AST · строки 47–57

```
49 Объявляет — int32 Index = 0;
50 Объявляет — int32 DimBaseOffset = 1;
51 Цикл — for (int32 r = TensorShape.Rank() - 1; r >= 0; --r)
53   Обновляет Index операцией += с CurrentPosition[r] * DimBaseOffset
54   Обновляет DimBaseOffset операцией *= с TensorShape.GetData()[r]
56 Возвращает Index
```

<a id="sym-284147"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexFromPosition

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.cpp, строка 59 · function

```
int32 UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexFromPosition(TConstArrayView<uint32> Position) const
```

AST · строки 59–70

```
61 Объявляет — int32 Index = 0;
62 Объявляет — int32 DimBaseOffset = 1;
63 Цикл — for (int32 r = TensorShape.Rank() - 1; r >= 0; --r)
65   Вызывает check(Position[r] < TensorShape.GetData()[r])
66   Обновляет Index операцией += с Position[r] * DimBaseOffset
67   Обновляет DimBaseOffset операцией *= с TensorShape.GetData()[r]
69 Возвращает Index
```

<a id="sym-284148"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::TensorIdxIterator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.h, строка 16 · prototype

```
UE::NNERuntimeRDG::Private::TensorIdxIterator::TensorIdxIterator(const NNE::FTensorShape & InTensorShape)
```

[Разбор связанной реализации](symbols-0285.md#sym-284142)

<a id="sym-284149"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::Advance

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.h, строка 17 · prototype

```
bool UE::NNERuntimeRDG::Private::TensorIdxIterator::Advance()
```

[Разбор связанной реализации](symbols-0285.md#sym-284143)

<a id="sym-284150"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexToBroadcastedShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.h, строка 18 · prototype

```
int32 UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexToBroadcastedShape(const NNE::FTensorShape & InTensorShape) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284145)

<a id="sym-284151"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndex

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.h, строка 19 · prototype

```
int32 UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndex() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284146)

<a id="sym-284152"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetPositions

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.h, строка 20 · prototype

```
TConstArrayView<uint32> UE::NNERuntimeRDG::Private::TensorIdxIterator::GetPositions() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284144)

<a id="sym-284153"></a>

## UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexFromPosition

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Helper/NNERuntimeRDGTensorIdxIterator.h, строка 21 · prototype

```
int32 UE::NNERuntimeRDG::Private::TensorIdxIterator::GetIndexFromPosition(TConstArrayView<uint32> Position) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284147)

<a id="sym-284154"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::FBatchNormalization

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 23 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::FBatchNormalization()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-284155"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::~FBatchNormalization

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 24 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::~FBatchNormalization()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284156"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 30 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 30–40

```
32 Вызывает check(InputTensors.Num() == 5)
33 Вызывает check(OutputTensors.Num() == 1)
35 Объявляет — const FTensor& X = *InputTensors[0];
37 Вызывает OutputTensors[0]->SetShape(X.GetShape())
39 Возвращает 0
```

<a id="sym-284157"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 42 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 42–56

```
44 Вызывает check(InputTensorDescs.Num() == 5)
45 Вызывает check(OutputTensorDescs.Num() >= 1)
47 Записывает в Epsilon значение Attributes.GetValueOrDefault<float>(TEXT("epsilon"), 1e-5f)
49 Если (OutputTensorDescs.Num() > 1)
51   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "BatchNormalization: Only supported in inference mode at the moment, supporting no more than one output.")
52   Возвращает false
55 Возвращает true
```

<a id="sym-284158"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 58 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FBatchNormalization::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 58–123

```
60 Объявляет — using namespace UE::NNEHlslShaders::Internal;
62 Вызывает check(InputTensors.Num() == 5)
63 Вызывает check(OutputTensors.Num() == 1)
64 Вызывает check(InputTensors[0] != nullptr)
65 Вызывает check(InputTensors[1] != nullptr)
66 Вызывает check(InputTensors[2] != nullptr)
67 Вызывает check(InputTensors[3] != nullptr)
68 Вызывает check(InputTensors[4] != nullptr)
69 Вызывает check(OutputTensors[0] != nullptr)
71 Объявляет — const FTensorRDG& X = *InputTensors[0];
72 Объявляет — const FTensorRDG& Scales = *InputTensors[1];
73 Объявляет — const FTensorRDG& Bias = *InputTensors[2];
74 Объявляет — const FTensorRDG& Mean = *InputTensors[3];
75 Объявляет — const FTensorRDG& Var = *InputTensors[4];
76 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
78 Объявляет — FRDGBufferSRVRef XSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(X.GetBuffer(), PF_R32_FLOAT));
79 Объявляет — FRDGBufferSRVRef ScalesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Scales.GetBuffer(), PF_R32_FLOAT));
80 Объявляет — FRDGBufferSRVRef BiasSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Bias.GetBuffer(), PF_R32_FLOAT));
81 Объявляет — FRDGBufferSRVRef MeanSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Mean.GetBuffer(), PF_R32_FLOAT));
82 Объявляет — FRDGBufferSRVRef VarSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Var.GetBuffer(), PF_R32_FLOAT));
83 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
85 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FBatchNormalizationConstants::NUM_GROUP_THREADS);
86 Объявляет — int32 DimC = 1;
87 Объявляет — int32 SpatialVolume = 1;
88 Если (X.GetShape().Rank() >= 2)
90   Записывает в DimC значение X.GetShape().GetData()[1]
92 Цикл — for (int32 i = X.GetShape().Rank() - 1; i > 1; --i)
94   Обновляет SpatialVolume операцией *= с X.GetShape().GetData()[i]
98 Объявляет — TBatchNormalizationCS::FParameters* Params = GraphBuilder.AllocParameters<TBatchNormalizationCS::FParameters>();
99 Записывает в Params->X значение XSRV
100 Записывает в Params->Scales значение ScalesSRV
101 Записывает в Params->Bias значение BiasSRV
102 Записывает в Params->Mean значение MeanSRV
103 Записывает в Params->Var значение VarSRV
104 Записывает в Params->Output значение OutputUAV
105 Записывает в Params->Num значение Output.GetVolume()
106 Записывает в Params->DimC значение DimC
107 Записывает в Params->SpatialVolume значение SpatialVolume
108 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FBatchNormalizationConstants::NUM_GROUP_THREADS
109 Записывает в Params->Epsilon значение Epsilon
111 Объявляет — TBatchNormalizationCS::FPermutationDomain PermutationVector;
112 Объявляет — TShaderMapRef<TBatchNormalizationCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
114 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorBatchNormalization, "NNE.Operator.Hlsl.BatchNormalization")
116 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.BatchNormalization.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284159"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateBatchNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 126 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateBatchNormalizationOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputBatchNormalizations)
```

AST · строки 126–147

```
128 Объявляет — bool bIsValid = true;
130 Объявляет — FAttributeValidator AttributeValidator;
131 Вызывает AttributeValidator.AddOptional(TEXT("epsilon"), ENNERuntimeRDGDataAttributeDataType::Float)
132 Вызывает AttributeValidator.AddOptional(TEXT("momentum"), ENNERuntimeRDGDataAttributeDataType::Float)
133 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
135 Объявляет — FInputValidator InputValidator;
136 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
137 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
138 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
139 Вызывает InputValidator.AddRequired()
140 Вызывает InputValidator.AddRequired()
141 Вызывает InputValidator.AddRequired()
142 Вызывает InputValidator.AddRequired()
143 Вызывает InputValidator.AddRequired()
144 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
146 Возвращает bIsValid
```

<a id="sym-284160"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateBatchNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 149 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateBatchNormalizationOperator()
```

AST · строки 149–152

```
151 Возвращает new FBatchNormalization()
```

<a id="sym-284161"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterBatchNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.cpp, строка 154 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterBatchNormalizationOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 154–160

```
157 Вызывает Registry.OpAdd({{TEXT("BatchNormalization"), TEXT("Onnx")}, 9}, CreateBatchNormalizationOperator, ValidateBatchNormalizationOperator)
159 Возвращает true
```

<a id="sym-284162"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterBatchNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGBatchNormalization.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterBatchNormalizationOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284161)

<a id="sym-284163"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCast::FCast

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 25 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FCast::FCast()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-284164"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCast::~FCast

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 26 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FCast::~FCast()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284165"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCast::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 28 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FCast::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 28–48

```
30 Вызывает check(InputTensors.Num() == 1)
31 Вызывает check(OutputTensors.Num() == 1)
32 Вызывает OutputTensors[0]->SetShape(InputTensors[0]->GetShape())
34 Объявляет — const FTensor& Input = *InputTensors[0];
35 Объявляет — FTensor& Output = *OutputTensors[0];
37 Вызывает CPUHelper::Cast::Apply(Input, Output)
39 Объявляет — bool Has64BitDataType = Input.GetDataType() == ENNETensorDataType::Int64 || Output.GetDataType() == ENNETensorDataType::UInt64;
41 Если (!Output.HasPreparedData() && Has64BitDataType)
43   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Cast: Output could not be computed as a constant tensor, however Cast doesn't support dynamic 64 bit tensor types.")
44   Возвращает -1
47 Возвращает 0
```

<a id="sym-284166"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCast::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 50 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FCast::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 50–65

```
52 Вызывает check(InputTensorDescs.Num() == 1)
53 Вызывает check(OutputTensorDescs.Num() == 1)
55 Объявляет — ENNETensorDataType ToFromAttribute = (ENNETensorDataType)Attributes.GetValue<int32>(TEXT("to"));
56 Объявляет — ENNETensorDataType ToFromTensor = OutputTensorDescs[0].GetDataType();
58 Если (ToFromAttribute != ToFromTensor)
60   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Cast: Should output a tensor of type %d but was of type %d.", int(ToFromAttribute), int(ToFromTensor))
61   Возвращает false
64 Возвращает true
```

<a id="sym-284167"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCast::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 67 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FCast::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 67–106

```
69 Объявляет — using namespace UE::NNEHlslShaders::Internal;
71 Вызывает check(InputTensors.Num() == 1)
72 Вызывает check(OutputTensors.Num() == 1)
73 Вызывает check(InputTensors[0] != nullptr)
75 Вызывает check(OutputTensors[0] != nullptr)
76 Объявляет — const FTensorRDG& Input = *InputTensors[0];
77 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
79 Объявляет — FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), TensorDataTypeToPixelFormat(Input.GetDataType())));
80 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), TensorDataTypeToPixelFormat(Output.GetDataType())));
82 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FCastConstants::NUM_GROUP_THREADS);
85 Объявляет — TCastCS::FParameters* Params = GraphBuilder.AllocParameters<TCastCS::FParameters>();
86 Записывает в Params->Input значение InputSRV
87 Записывает в Params->Output значение OutputUAV
88 Записывает в Params->Num значение Output.GetVolume()
89 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FCastConstants::NUM_GROUP_THREADS
91 Объявляет — TCastCS::FPermutationDomain PermutationVector;
92 Вызывает PermutationVector.Set<TCastCS::FInputType>(TensorToShaderDataType(Input.GetDataType()))
93 Вызывает PermutationVector.Set<TCastCS::FOutputType>(TensorToShaderDataType(Output.GetDataType()))
95 Объявляет — TShaderMapRef<TCastCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
97 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorCast, "NNE.Operator.Hlsl.Cast")
99 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Cast.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284168"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateCastOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 109 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateCastOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 109–143

```
111 Объявляет — bool bIsValid = true;
113 Объявляет — FAttributeValidator AttributeValidator;
114 Вызывает AttributeValidator.AddRequired(TEXT("to"), ENNERuntimeRDGDataAttributeDataType::Int32)
115 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
117 Если (bIsValid)
119   Объявляет — ENNETensorDataType To = (ENNETensorDataType)AttributeMap.GetValue<int32>(TEXT("to"));
120   Выбор ветви — switch (To)
122     Ветка ENNETensorDataType::Half
123     Ветка ENNETensorDataType::Float
124     Ветка ENNETensorDataType::Int32
125     Ветка ENNETensorDataType::Int64
126       Выходит из ближайшего цикла или switch — break;
127     Ветка default
128       Объявляет — FString TargetType = LogHelper::GetTensorDataTypeName(To);
129       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Cast: Target tensor data type %ls not supported.", *TargetType)
130       Записывает в bIsValid значение false
134 Объявляет — FInputValidator InputValidator;
135 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
136 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
137 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
138 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
139 Вызывает InputValidator.AddRequired()
140 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
142 Возвращает bIsValid
```

<a id="sym-284169"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateCastOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 145 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateCastOperator()
```

AST · строки 145–148

```
147 Возвращает new FCast()
```

<a id="sym-284170"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterCastOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.cpp, строка 150 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterCastOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 150–158

```
153 Вызывает Registry.OpAdd({{TEXT("Cast"), TEXT("Onnx")}, 6}, CreateCastOperator, ValidateCastOperator)
154 Вызывает Registry.OpAdd({{TEXT("Cast"), TEXT("Onnx")}, 9}, CreateCastOperator, ValidateCastOperator)
155 Вызывает Registry.OpAdd({{TEXT("Cast"), TEXT("Onnx")}, 13}, CreateCastOperator, ValidateCastOperator)
157 Возвращает true
```

<a id="sym-284171"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterCastOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCast.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterCastOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284170)

<a id="sym-284172"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ConcatHelper::GetNumElemLeftOfAxisForShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 15 · function

```
uint64 UE::NNERuntimeRDG::Private::Hlsl::ConcatHelper::GetNumElemLeftOfAxisForShape(const NNE::FTensorShape & Shape,int32 Axis)
```

AST · строки 15–29

```
17 Объявляет — TConstArrayView<uint32> Data = Shape.GetData();
19 Вызывает check(Axis >= 0)
20 Вызывает check(Axis < Data.Num())
22 Объявляет — uint64 Result = 1;
24 Цикл — for (int32 Idx = 0; Idx < Axis; ++Idx)
26   Обновляет Result операцией *= с Data[Idx]
28 Возвращает Result
```

<a id="sym-284173"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ConcatHelper::GetNumElemRightOfAxisIncludedForShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 31 · function

```
uint64 UE::NNERuntimeRDG::Private::Hlsl::ConcatHelper::GetNumElemRightOfAxisIncludedForShape(const NNE::FTensorShape & Shape,int32 Axis)
```

AST · строки 31–37

```
33 Объявляет — const uint64 NumElemLeftOfAxis = GetNumElemLeftOfAxisForShape(Shape, Axis);
35 Вызывает check(NumElemLeftOfAxis != 0)
36 Возвращает Shape.Volume() / NumElemLeftOfAxis
```

<a id="sym-284174"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConcat::FConcat

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 49 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FConcat::FConcat()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-284175"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConcat::~FConcat

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 50 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FConcat::~FConcat()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284176"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConcat::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 56 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FConcat::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 56–84

```
58 Вызывает check(InputTensors.Num() >= 1)
59 Вызывает check(OutputTensors.Num() == 1)
61 Объявляет — TArray<uint32> OutputShapeData(InputTensors[0]->GetShape().GetData());
63 Цикл — for (int32 i = 1; i < InputTensors.Num(); ++i)
65   Обновляет OutputShapeData[Axis] операцией += с InputTensors[i]->GetShape().GetData()[Axis]
67   Цикл — for (int32 r = 0; r < OutputShapeData.Num(); ++r)
69     Если (r != Axis && (OutputShapeData[r] != InputTensors[i]->GetShape().GetData()[r]))
71       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Concat: All input tensors should have the same shape except on the concatenation axis")
72       Возвращает false
77 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
79 Вызывает OutputTensors[0]->SetShape(OutputShape)
81 Вызывает CPUHelper::Concat::Apply(InputTensors, *OutputTensors[0], Axis)
83 Возвращает 0
```

<a id="sym-284177"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConcat::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 86 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FConcat::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 86–112

```
88 Вызывает check(InputTensorDescs.Num() >= 1)
89 Вызывает check(OutputTensorDescs.Num() == 1)
91 Записывает в Axis значение Attributes.GetValue<int32>(TEXT("axis"))
92 Записывает в Axis значение Axis >= 0 ? Axis : InputTensorDescs[0].GetShape().Rank() + Axis
94 Объявляет — int32 InputsRank = InputTensorDescs[0].GetShape().Rank();
96 Цикл — for (int32 i = 1; i < InputTensorDescs.Num(); ++i)
98   Если (InputsRank != InputTensorDescs[i].GetShape().Rank())
100     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Concat: All input tensors should have the same rank")
101     Возвращает false
105 Если (Axis < -InputsRank || Axis >(InputsRank - 1))
107   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Concat: Axis should be in range [-r,r-1] however it is %d while inputs have rank %d.", Axis, InputsRank)
108   Возвращает false
111 Возвращает true
```

<a id="sym-284178"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConcat::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 114 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FConcat::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 114–145

```
116 Вызывает check(InputTensors.Num() >= 1)
117 Вызывает check(OutputTensors.Num() == 1)
118 Вызывает check(OutputTensors[0] != nullptr)
120 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
121 Объявляет — const uint64 NumElemLeftOfAxis = ConcatHelper::GetNumElemLeftOfAxisForShape(Output.GetShape(), Axis);
122 Объявляет — uint64 OutputOffset = 0;
124 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConcat, "NNE.Operator.Hlsl.Concat")
126 Цикл — for (uint64 IndexShapeLeftOfAxis = 0; IndexShapeLeftOfAxis < NumElemLeftOfAxis; ++IndexShapeLeftOfAxis)
128   Перебор — for (FTensorRDGRef InputTensorRef : InputTensors)
130     Вызывает check(InputTensorRef != nullptr)
132     Объявляет — const FTensorRDG& InputTensor = *InputTensorRef;
133     Объявляет — const uint64 NumElemToCopy = ConcatHelper::GetNumElemRightOfAxisIncludedForShape(InputTensor.GetShape(), Axis);
134     Объявляет — const uint64 FirstElementToCopy = IndexShapeLeftOfAxis * NumElemToCopy;
135     Объявляет — const uint64 NumBytesToCopy = NumElemToCopy * InputTensor.GetElementByteSize();
136     Объявляет — const uint64 FirstByteToCopy = FirstElementToCopy * InputTensor.GetElementByteSize();
138     Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), OutputOffset, InputTensor.GetBuffer(), FirstByteToCopy, NumBytesToCopy)
140     Обновляет OutputOffset операцией += с NumBytesToCopy
144 Вызывает ensureAlwaysMsgf(OutputOffset == Output.GetDataSize(), TEXT("NNE.Operator.Hlsl.Concat: All of the output buffer should have been written down"))
```

<a id="sym-284179"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateConcatOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 148 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateConcatOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputConcats)
```

AST · строки 148–176

```
150 Объявляет — bool bIsValid = true;
152 Объявляет — FAttributeValidator AttributeValidator;
153 Вызывает AttributeValidator.AddRequired(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
154 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
156 Если (InputTypes.Num() == 0)
158   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Concat: Operator requires at least 1 input")
159   Записывает в bIsValid значение false
161 Цикл — for (int32 i = 0; i < InputTypes.Num(); ++i)
163   Если (InputTypes[i] != ENNETensorDataType::Float && InputTypes[i] != ENNETensorDataType::Half)
165     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Concat: Operator input '%d' of type '%d' is not supported, should be float or half at the moment.", i, int(InputTypes[i]))
166     Записывает в bIsValid значение false
168   Если (InputTypes[i] != InputTypes[0])
170     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Concat: Operator input '%d' of type '%d' does not match type '%d' of the first input.", i, int(InputTypes[i]), int(InputTypes[0]))
171     Записывает в bIsValid значение false
175 Возвращает bIsValid
```

<a id="sym-284180"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateConcatOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 178 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateConcatOperator()
```

AST · строки 178–181

```
180 Возвращает new FConcat()
```

<a id="sym-284181"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConcatOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.cpp, строка 183 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConcatOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 183–190

```
186 Вызывает Registry.OpAdd({{TEXT("Concat"), TEXT("Onnx")}, 4}, CreateConcatOperator, ValidateConcatOperator)
187 Вызывает Registry.OpAdd({{TEXT("Concat"), TEXT("Onnx")}, 11}, CreateConcatOperator, ValidateConcatOperator)
188 Вызывает Registry.OpAdd({{TEXT("Concat"), TEXT("Onnx")}, 13}, CreateConcatOperator, ValidateConcatOperator)
189 Возвращает true
```

<a id="sym-284182"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConcatOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConcat.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConcatOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284181)

<a id="sym-284183"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConstant::FConstant

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 22 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FConstant::FConstant()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-284184"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConstant::~FConstant

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 23 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FConstant::~FConstant()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284185"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConstant::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 32 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FConstant::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 32–91

```
34 Объявляет — using NNE::FTensorShape;
35 Объявляет — using NNERuntimeRDGData::Internal::FAttributeTensor;
37 Вызывает check(InputTensors.Num() == 0)
38 Вызывает check(OutputTensors.Num() == 1)
40 Объявляет — FTensor& Output = *OutputTensors[0];
42 Выбор ветви — switch (Attribute.GetType())
44   Ветка ENNERuntimeRDGDataAttributeDataType::Float
46     Если (Output.GetDataType() != ENNETensorDataType::Float)
48       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Constant: Output data type %ls does not match constant type of float", *LogHelper::GetTensorDataTypeName(Output.GetDataType()))
50       Возвращает -1
52     Объявляет — const float Value = Attribute.GetValue<float>();
53     Объявляет — const TArray<uint32, TInlineAllocator<FTensorShape::MaxRank>> Shape;
54     Объявляет — const TConstArrayView<float> Data = MakeArrayView(&Value, 1);
55     Вызывает Output.SetShape(FTensorShape::Make(Shape))
56     Вызывает Output.SetPreparedData(Data)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка ENNERuntimeRDGDataAttributeDataType::FloatArray
60     Если (Output.GetDataType() != ENNETensorDataType::Float)
62       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Constant: Output data type %ls does not match constant type of float", *LogHelper::GetTensorDataTypeName(Output.GetDataType()))
64       Возвращает -1
66     Объявляет — const TArray<float> Values = Attribute.GetValue<TArray<float>>();
67     Объявляет — TArray<uint32, TInlineAllocator<FTensorShape::MaxRank>> Shape;
68     Вызывает Shape.Add(Values.Num())
69     Вызывает Output.SetShape(FTensorShape::Make(Shape))
70     Вызывает Output.SetPreparedData(MakeArrayView(Values))
71     Выходит из ближайшего цикла или switch — break;
72   Ветка ENNERuntimeRDGDataAttributeDataType::Tensor
74     Объявляет — const FAttributeTensor AttributeTensor = Attribute.GetValue<FAttributeTensor>();
75     Если (Output.GetDataType() != AttributeTensor.GetDataType())
77       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Constant: Output data type %ls does not match constant tensor data type %ls", *LogHelper::GetTensorDataTypeName(Output.GetDataType()), *LogHelper::GetTensorDataTypeName(AttributeTensor.GetDataType()))
80       Возвращает -1
82     Вызывает Output.SetShape(AttributeTensor.GetShape())
83     Вызывает Output.SetPreparedData(AttributeTensor.GetData())
84     Выходит из ближайшего цикла или switch — break;
85   Ветка default
86     Вызывает check(false)
87     Выходит из ближайшего цикла или switch — break;
89 Вызывает check(OutputTensors[0]->IsConstant())
90 Возвращает 0
```

<a id="sym-284186"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConstant::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 93 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FConstant::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 93–102

```
95 Вызывает check(InputTensorDescs.Num() == 0)
96 Вызывает check(OutputTensorDescs.Num() == 1)
97 Вызывает check(Attributes.Num() == 1)
99 Записывает в Attribute значение Attributes.GetAttributeValue(0)
101 Возвращает true
```

<a id="sym-284187"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConstant::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 104 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FConstant::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 104–107

```
106 Вызывает checkf(false, TEXT("Dispatch should never be called, since we have a constant output"))
```

<a id="sym-284188"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateConstantOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 110 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateConstantOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 110–133

```
112 Объявляет — bool bIsValid = true;
114 Объявляет — FAttributeValidator AttributeValidator;
115 Вызывает AttributeValidator.AddOptional(TEXT("value"), ENNERuntimeRDGDataAttributeDataType::Tensor)
116 Вызывает AttributeValidator.AddOptional(TEXT("value_float"), ENNERuntimeRDGDataAttributeDataType::Float)
117 Вызывает AttributeValidator.AddOptional(TEXT("value_floats"), ENNERuntimeRDGDataAttributeDataType::FloatArray)
118 Если (!AttributeValidator.Validate(AttributeMap))
120   Возвращает false
123 Если (AttributeMap.Num() != 1)
125   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Constant: Operator requires exacly one attribute, but '%d' attributes found.", AttributeMap.Num())
126   Возвращает false
129 Объявляет — FInputValidator InputValidator;
130 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
132 Возвращает bIsValid
```

<a id="sym-284189"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateConstantOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 135 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateConstantOperator()
```

AST · строки 135–138

```
137 Возвращает new FConstant()
```

<a id="sym-284190"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConstantOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.cpp, строка 140 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConstantOperator(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 140–155

```
143 Операция — #define OP(Version) \ Registry.OpAdd({{TEXT("Constant"), TEXT("Onnx")}, Version}, CreateConstantOperator, ValidateConstantOperator);
146 Вызывает OP(9)
147 Вызывает OP(11)
148 Вызывает OP(12)
149 Вызывает OP(13)
150 Вызывает OP(19)
151 Вызывает OP(21)
153 Операция — #undef OP
154 Возвращает true
```

<a id="sym-284191"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConstantOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConstant.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConstantOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284190)

<a id="sym-284192"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::Create

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 63 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::FConv::Create()
```

AST · строки 63–66

```
65 Возвращает new FConv()
```

<a id="sym-284193"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::~FConv

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 68 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FConv::~FConv()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284194"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::FConv

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 72 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FConv::FConv()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-284195"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 89 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FConv::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 89–116

```
91 Объявляет — using namespace UE::NNEHlslShaders::Internal;
93 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
94 Вызывает check(OutputTensors.Num() == 1)
96 Объявляет — const NNE::FTensorShape& Input = InputTensors[0]->GetShape();
97 Объявляет — const NNE::FTensorShape& Weights = InputTensors[1]->GetShape();
99 Записывает в GroupSize значение FConvCS::GetBiggestCompatibleGroupSize(Weights.GetData(), Dilations, Strides)
100 Если (GroupSize == EConvGroupSize::MAX)
102   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Conv: Kernel size, strides, dilations combination is not supported. Kernel tensor: %ls.", *InputTensors[1]->GetName())
103   Возвращает -1
106 Объявляет — const TArray<int32> OutputShapeData = NNEHlslShaders::Internal::FConvCS::GetOutputShape(Input.GetData(), Weights.GetData(), AutoPad, Dilations, Strides, Pads);
107 Объявляет — const NNE::FSymbolicTensorShape OutputShape = NNE::FSymbolicTensorShape::Make(OutputShapeData);
109 Если (!OutputShape.IsConcrete())
111   Возвращает -1
113 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::MakeFromSymbolic(OutputShape))
115 Возвращает 0
```

<a id="sym-284196"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 118 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FConv::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 118–174

```
120 Объявляет — using namespace UE::NNEHlslShaders::Internal;
122 Вызывает check(InputTensorDescs.Num() >= 2 && InputTensorDescs.Num() <= 3)
123 Вызывает check(OutputTensorDescs.Num() == 1)
125 Объявляет — const NNE::FTensorDesc& Input = InputTensorDescs[0];
126 Объявляет — const NNE::FTensorDesc& Weights = InputTensorDescs[1];
127 Объявляет — const NNE::FTensorDesc& Output = OutputTensorDescs[0];
129 Если (Input.GetShape().Rank() < 2)
131   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Conv: First input should be at least of rank 2")
132   Возвращает false
134 Если (Weights.GetShape().Rank() != Input.GetShape().Rank())
136   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Conv: First and second inputs should be of same ranks")
137   Возвращает false
139 Если (Output.GetShape().Rank() != Input.GetShape().Rank())
141   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Conv: First and output should be of same ranks")
142   Возвращает false
145 Записывает в NumDimensions значение Input.GetShape().Rank() - 2
147 Объявляет — TArray<int32> DilationsOrStridesDefault;
148 Вызывает DilationsOrStridesDefault.Init(1, NumDimensions)
150 Вызывает FConvCS::LexFromString(AutoPad, *Attributes.GetValueOrDefault<FString>(TEXT("auto_pad"), TEXT("NOTSET")))
151 Записывает в Dilations значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("dilations"), DilationsOrStridesDefault)
152 Записывает в bHasDilation значение Algo::AnyOf(Dilations, [](auto Dim) {return Dim != 1u; })
153 Записывает в Group значение Attributes.GetValueOrDefault<int32>(TEXT("group"), 1)
154 Если (AutoPad == EConvAutoPad::NOTSET)
156   Объявляет — TArray<int32> PadsDefault;
157   Вызывает PadsDefault.Init(0, 2 * NumDimensions)
159   Записывает в Pads значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("pads"), PadsDefault)
161 Записывает в Strides значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("strides"), DilationsOrStridesDefault)
162 Если (Strides.Num() != NumDimensions)
164   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Conv: Strides count doesn't match the number of spatial dimensions")
165   Возвращает false
167 Записывает в BufferPixelFormat значение TensorDataTypeToPixelFormat(Input.GetDataType())
169 Объявляет — int32 WinogradTestPrecisionValue = Attributes.GetValueOrDefault<int32>(TEXT("__UE__WinogradPrecision"), static_cast<int32>(EWinogradPrecision::UNDEFINED));
170 Записывает в WinogradTestPrecisionValue значение FMath::Clamp(WinogradTestPrecisionValue, 0, static_cast<int32>(EWinogradPrecision::MAX) - 1)
171 Записывает в WinogradTestPrecision значение static_cast<EWinogradPrecision>(WinogradTestPrecisionValue)
173 Возвращает true
```

<a id="sym-284197"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::Initialize::__anon76bcf0aa0102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 152 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FConv::Initialize::__anon76bcf0aa0102(auto Dim)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает Dim != 1u
```

<a id="sym-284198"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::DispatchConvDefault

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 176 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FConv::DispatchConvDefault(FRDGBuilder & GraphBuilder,const FTensorRDG & Input,const FTensorRDG & Weights,const FTensorRDG * Bias,const FTensorRDG & Output) const
```

AST · строки 176–214

```
178 Объявляет — using namespace UE::NNEHlslShaders::Internal;
180 Объявляет — constexpr EConvAlgorithm Algorithm = EConvAlgorithm::SharedMemory;
182 Объявляет — bool HasBias = Bias != nullptr;
183 Объявляет — TArray<int32> OutputShape = FConvCS::GetOutputShape(Input.GetShape().GetData(), Weights.GetShape().GetData(), AutoPad, Dilations, Strides, Pads);
186 Объявляет — FConvCS::FParameters* Params = GraphBuilder.AllocParameters<FConvCS::FParameters>();
187 Вызывает FConvCS::FillInParameters(GroupSize, Input.GetShape().GetData(), Weights.GetShape().GetData(), HasBias, AutoPad, Group, Dilations,Strides, Pads, *Params)
188 Записывает в Params->X значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), BufferPixelFormat))
189 Записывает в Params->W значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Weights.GetBuffer(), BufferPixelFormat))
190 Если (HasBias)
191   Записывает в Params->B значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Bias->GetBuffer(), BufferPixelFormat))
193 Записывает в Params->Y значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), BufferPixelFormat))
195 Объявляет — FConvCS::FPermutationDomain PermutationVector;
197 Вызывает PermutationVector.Set<FConvCS::FConvAlgorithm>(Algorithm)
198 Вызывает PermutationVector.Set<FConvCS::FConvAreWeightsTransposed>(bAreWeightsTransposed)
199 Вызывает PermutationVector.Set<FConvCS::FConvGroupSize>(GroupSize)
200 Вызывает PermutationVector.Set<FConvCS::FConvNumDimensions>(NumDimensions)
201 Вызывает PermutationVector.Set<FConvCS::FConvNumReadsPerThread>(FConvCS::GetNumReadsPerThread(GroupSize, Weights.GetShape().GetData(), Dilations, Strides))
202 Вызывает PermutationVector.Set<FConvCS::FConvHasB>(HasBias)
203 Объявляет — TShaderMapRef<FConvCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
205 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvDefault, "NNE.Operator.Hlsl.Conv.Default")
207 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Conv.Default.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FConvCS::GetGroupCount(OutputShape, FConvCS::GetGroupShape(GroupSize, NumDimensions)))
```

<a id="sym-284199"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::DispatchConvMatmul

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 216 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FConv::DispatchConvMatmul(FRDGBuilder & GraphBuilder,const FTensorRDG & Input,const FTensorRDG & Weights,const FTensorRDG * Bias,const FTensorRDG & Output) const
```

AST · строки 216–289

```
218 Объявляет — using namespace UE::NNEHlslShaders::Internal;
220 Если (Group != 1)
221   Возвращает false
222 Если (Input.GetShape().Rank() != 4)
223   Возвращает false
224 Если (Output.GetShape().Rank() != 4)
225   Возвращает false
226 Если (Weights.GetShape().Rank() != 4)
227   Возвращает false
228 Если (bHasDilation)
229   Возвращает false
231 Объявляет — int Ni = Input.GetShape().GetData()[0];
232 Объявляет — int Ci = Input.GetShape().GetData()[1];
233 Объявляет — int Hi = Input.GetShape().GetData()[2];
234 Объявляет — int Wi = Input.GetShape().GetData()[3];
236 Вызывает check(Ni == Output.GetShape().GetData()[0])
237 Объявляет — int Cw = Output.GetShape().GetData()[1];
238 Объявляет — int Ho = Output.GetShape().GetData()[2];
239 Объявляет — int Wo = Output.GetShape().GetData()[3];
241 Вызывает check(Cw == Weights.GetShape().GetData()[0])
242 Вызывает check(Ci == Weights.GetShape().GetData()[1])
243 Объявляет — int Hw = Weights.GetShape().GetData()[2];
244 Объявляет — int Ww = Weights.GetShape().GetData()[3];
246 Если (Wo % 32 != 0)
247   Возвращает false
249 Объявляет — TArray<int32> Padding = FConvCS::GetPadding(Input.GetShape().GetData(), Weights.GetShape().GetData(), AutoPad, Dilations, Strides, Pads);
250 Объявляет — bool bHasBias = Bias != nullptr;
253 Объявляет — FConvMatmulCS::FParameters* Params = GraphBuilder.AllocParameters<FConvMatmulCS::FParameters>();
254 Записывает в Params->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), BufferPixelFormat))
255 Записывает в Params->Weight значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Weights.GetBuffer(), BufferPixelFormat))
256 Если (bHasBias)
257   Записывает в Params->Bias значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Bias->GetBuffer(), BufferPixelFormat))
259 Записывает в Params->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), BufferPixelFormat))
260 Записывает в Params->Ci значение Ci
261 Записывает в Params->Hi значение Hi
262 Записывает в Params->Wi значение Wi
263 Записывает в Params->Cw значение Cw
264 Записывает в Params->Hw значение Hw
265 Записывает в Params->Ww значение Ww
266 Записывает в Params->Ho значение Ho
267 Записывает в Params->Wo значение Wo
268 Записывает в Params->StrideH значение Strides[0]
269 Записывает в Params->StrideW значение Strides[1]
270 Записывает в Params->PadTop значение Padding[0]
271 Записывает в Params->PadLeft значение Padding[1]
273 Объявляет — FConvMatmulCS::FPermutationDomain PermutationVector;
274 Вызывает PermutationVector.Set<FConvMatmulCS::FConvMatmulAreWeightsTransposed>(bAreWeightsTransposed)
275 Вызывает PermutationVector.Set<FConvMatmulCS::FConvMatmulHasBias>(bHasBias)
276 Объявляет — TShaderMapRef<FConvMatmulCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
278 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvMatmul, "NNE.Operator.Hlsl.Conv.Matmul")
280 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Conv.Matmul.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FConvMatmulCS::GetGroupCount(Output.GetShape().GetData()))
288 Возвращает true
```

<a id="sym-284200"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::DispatchConvWinograd

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 292 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FConv::DispatchConvWinograd(FRDGBuilder & GraphBuilder,const FTensorRDG & Input,const FTensorRDG & Weights,const FTensorRDG * Bias,const FTensorRDG & Output) const
```

AST · строки 292–506

```
294 Объявляет — using namespace UE::NNEHlslShaders::Internal;
296 Если (Group != 1)
297   Возвращает false
298 Если (Input.GetShape().Rank() != 4)
299   Возвращает false
300 Если (Output.GetShape().Rank() != 4)
301   Возвращает false
302 Если (Weights.GetShape().Rank() != 4)
303   Возвращает false
305 Вызывает check(Strides.Num() == 2)
306 Если (Strides[0] != 1 || Strides[1] != 1)
307   Возвращает false
309 Если (bHasDilation)
310   Возвращает false
312 Объявляет — TArray<int32> Padding = FConvCS::GetPadding(Input.GetShape().GetData(), Weights.GetShape().GetData(), AutoPad, Dilations, Strides, Pads);
314 Вызывает check(Padding.Num() == 4)
315 Если (Padding[0] != 1 || Padding[1] != 1 || Padding[2] != 1 || Padding[3] != 1)
316   Возвращает false
318 Объявляет — const int Hw = Weights.GetShape().GetData()[2];
319 Объявляет — const int Ww = Weights.GetShape().GetData()[3];
320 Если (Hw != 3 || Ww != 3)
321   Возвращает false
323 Вызывает check(!bAreWeightsTransposed)
325 Объявляет — const int Ni = Input.GetShape().GetData()[0];
326 Объявляет — const int Ci = Input.GetShape().GetData()[1];
327 Объявляет — const int Hi = Input.GetShape().GetData()[2];
328 Объявляет — const int Wi = Input.GetShape().GetData()[3];
330 Вызывает check(Ni == Output.GetShape().GetData()[0])
331 Объявляет — const int Cw = Output.GetShape().GetData()[1];
332 Вызывает check(Hi == Output.GetShape().GetData()[2])
333 Вызывает check(Wi == Output.GetShape().GetData()[3])
335 Вызывает check(Cw == Weights.GetShape().GetData()[0])
336 Вызывает check(Ci == Weights.GetShape().GetData()[1])
338 Объявляет — EWinogradPrecision Precision = WinogradTestPrecision;
339 Если (Precision == EWinogradPrecision::UNDEFINED)
341   Объявляет — int32 CVarValue = CVarWinogradPrecision.GetValueOnRenderThread();
342   Записывает в CVarValue значение FMath::Clamp(CVarValue, 0, static_cast<int32>(EWinogradPrecision::UNDEFINED) - 1)
343   Записывает в Precision значение static_cast<EWinogradPrecision>(CVarValue)
346 Если (Precision == EWinogradPrecision::DISABLED)
347   Возвращает false
349 Вызывает check(Input.GetDataType() == ENNETensorDataType::Float || Input.GetDataType() == ENNETensorDataType::Half)
350 Объявляет — const ENNETensorDataType TensorDataType = Precision == EWinogradPrecision::FP16 ? Input.GetDataType() : ENNETensorDataType::Float;
353 Объявляет — const int BlockCountH = FMath::DivideAndRoundUp(Hi, 4);
354 Объявляет — const int BlockCountW = FMath::DivideAndRoundUp(Wi, 4);
357 Объявляет — const int BlockCountWExtended = ((BlockCountH * BlockCountW) % 2) != 0 ? RoundUp<2>(BlockCountW) : BlockCountW;
358 Объявляет — const int CwExtended = RoundUp<2>(Cw);
360 Объявляет — const int TransformedWeightSize = 36 * CwExtended * Ci;
361 Объявляет — const int TransformedInputSize = Ni * 36 * (BlockCountH * BlockCountWExtended) * Ci;
362 Объявляет — const int TransformedOutputSize = Ni * 36 * (BlockCountH * BlockCountWExtended) * CwExtended;
364 Объявляет — const ENNEShaderDataType ShaderDataType = TensorToShaderDataType(TensorDataType);
365 Объявляет — const EPixelFormat IntermediateBufferPixelFormat = TensorDataTypeToPixelFormat(TensorDataType);
366 Объявляет — const EPixelFormat IntermediateBufferPixelFormat2 = TensorDataType == ENNETensorDataType::Float ? PF_G32R32F : PF_G16R16F;
367 Объявляет — const uint32 IntermediateElementByteSize = UE::NNE::GetTensorDataTypeSizeInBytes(TensorDataType);
369 Объявляет — const FRDGBufferDesc TransformedWeightsBufferDesc = FRDGBufferDesc::CreateBufferDesc(IntermediateElementByteSize, TransformedWeightSize);
370 Объявляет — const FRDGBufferDesc TransformedInputBufferDesc = FRDGBufferDesc::CreateBufferDesc(IntermediateElementByteSize, TransformedInputSize);
371 Объявляет — const FRDGBufferDesc TransformedOutputBufferDesc = FRDGBufferDesc::CreateBufferDesc(IntermediateElementByteSize, TransformedOutputSize);
373 Объявляет — const FRDGBufferRef TransformedWeights = GraphBuilder.CreateBuffer(TransformedWeightsBufferDesc, TEXT("NNE.Tensor.ConvWinograd.TransformedWeights"), ERDGBufferFlags::None);
374 Объявляет — const FRDGBufferRef TransformedInput = GraphBuilder.CreateBuffer(TransformedInputBufferDesc, TEXT("NNE.Tensor.ConvWinograd.TransformedInput"), ERDGBufferFlags::None);
375 Объявляет — const FRDGBufferRef TransformedOutput = GraphBuilder.CreateBuffer(TransformedOutputBufferDesc, TEXT("NNE.Tensor.ConvWinograd.TransformedOutput"), ERDGBufferFlags::None);
380 Объявляет — FConvWinogradWeightsCS::FParameters* Params = GraphBuilder.AllocParameters<FConvWinogradWeightsCS::FParameters>();
381 Записывает в Params->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Weights.GetBuffer(), BufferPixelFormat))
382 Записывает в Params->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(TransformedWeights, IntermediateBufferPixelFormat))
383 Записывает в Params->Ci значение Ci
384 Записывает в Params->Cw значение Cw
385 Записывает в Params->CwInputStride значение Ci
386 Записывает в Params->MatrixOutputStride значение Ci * CwExtended
387 Записывает в Params->CiOutputStride значение CwExtended
389 Объявляет — TShaderMapRef<FConvWinogradWeightsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
391 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvWinogradWeights, "NNE.Operator.Hlsl.Conv.Winograd.Weights")
393 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Conv.Winograd.Weights.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FIntVector(FMath::DivideAndRoundUp(Ci, FConvWinogradWeightsConstants::THREADGROUP_SIZE_X), CwExtended, 1))
403 Объявляет — FConvWinogradInputCS::FParameters* Params = GraphBuilder.AllocParameters<FConvWinogradInputCS::FParameters>();
404 Записывает в Params->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), BufferPixelFormat))
405 Записывает в Params->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(TransformedInput, IntermediateBufferPixelFormat))
406 Записывает в Params->C значение Ci
407 Записывает в Params->H значение Hi
408 Записывает в Params->W значение Wi
409 Записывает в Params->WBlockCount значение BlockCountW
410 Записывает в Params->CInputStride значение Hi * Wi
411 Записывает в Params->HInputStride значение Wi
412 Записывает в Params->NiOutputStride значение 36 * Ci * BlockCountH * BlockCountWExtended
413 Записывает в Params->MatrixOutputStride значение Ci * BlockCountH * BlockCountWExtended
414 Записывает в Params->COutputStride значение BlockCountH * BlockCountWExtended
415 Записывает в Params->HOutputStride значение BlockCountWExtended
417 Объявляет — TShaderMapRef<FConvWinogradInputCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
419 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvWinogradInput, "NNE.Operator.Hlsl.Conv.Winograd.Input")
421 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Conv.Winograd.Input.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FIntVector(FMath::DivideAndRoundUp(BlockCountWExtended, FConvWinogradInputConstants::THREADGROUP_SIZE_X), BlockCountH, Ci * Ni))
431 Объявляет — const int VectorSize = 2;
432 Объявляет — const int M = (BlockCountH * BlockCountWExtended);
433 Объявляет — const int N = CwExtended;
434 Объявляет — const int K = Ci;
435 Объявляет — FConvWinogradMMMCS::FParameters* Params = GraphBuilder.AllocParameters<FConvWinogradMMMCS::FParameters>();
436 Записывает в Params->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(TransformedInput, IntermediateBufferPixelFormat2))
437 Записывает в Params->Weight значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(TransformedWeights, IntermediateBufferPixelFormat2))
438 Записывает в Params->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(TransformedOutput, IntermediateBufferPixelFormat2))
439 Записывает в Params->M значение M / VectorSize
440 Записывает в Params->N значение N / VectorSize
441 Записывает в Params->K значение K
442 Записывает в Params->MatrixInputStride значение K * M / VectorSize
443 Записывает в Params->KInputStride значение M / VectorSize
444 Записывает в Params->MatrixWeightStride значение K * N / VectorSize
445 Записывает в Params->KWeightStride значение N / VectorSize
446 Записывает в Params->MatrixOutputStride значение N * M / VectorSize
447 Записывает в Params->NOutputStride значение M / VectorSize
449 Объявляет — const int BlockSizeN = FConvWinogradMMMCS::GetOptimalBlockSizeN(M, K, N);
450 Объявляет — FConvWinogradMMMCS::FPermutationDomain PermutationVector;
451 Вызывает PermutationVector.Set<FConvWinogradMMMCS::FDataType>(ShaderDataType)
452 Вызывает PermutationVector.Set<FConvWinogradMMMCS::FBlockSizeN>(BlockSizeN)
453 Объявляет — TShaderMapRef<FConvWinogradMMMCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
455 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvWinogradMMM, "NNE.Operator.Hlsl.Conv.Winograd.MMM")
457 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Conv.Winograd.MMM.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FIntVector(FMath::DivideAndRoundUp(M, 64), FMath::DivideAndRoundUp(N, BlockSizeN), 36 * Ni))
467 Объявляет — const int C = Cw;
468 Объявляет — const int H = Hi;
469 Объявляет — const int W = Wi;
470 Объявляет — const bool bHasBias = Bias != nullptr;
471 Объявляет — FConvWinogradOutputCS::FParameters* Params = GraphBuilder.AllocParameters<FConvWinogradOutputCS::FParameters>();
472 Записывает в Params->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(TransformedOutput, IntermediateBufferPixelFormat))
473 Если (bHasBias)
475   Записывает в Params->Bias значение GraphBuilder.CreateSRV(Bias->GetBuffer(), BufferPixelFormat)
477 Записывает в Params->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), BufferPixelFormat))
478 Записывает в Params->C значение C
479 Записывает в Params->H значение H
480 Записывает в Params->W значение W
481 Записывает в Params->WBlockCount значение BlockCountW
482 Записывает в Params->NiInputStride значение 36 * CwExtended * BlockCountH * BlockCountWExtended
483 Записывает в Params->MatrixInputStride значение CwExtended * BlockCountH * BlockCountWExtended
484 Записывает в Params->CInputStride значение BlockCountH * BlockCountWExtended
485 Записывает в Params->HInputStride значение BlockCountWExtended
486 Записывает в Params->COutputStride значение H * W
487 Записывает в Params->HOutputStride значение W
489 Объявляет — FConvWinogradOutputCS::FPermutationDomain PermutationVector;
490 Вызывает PermutationVector.Set<FConvWinogradOutputCS::FHasBias>(bHasBias)
491 Вызывает PermutationVector.Set<FConvWinogradOutputCS::FDataType>(ShaderDataType)
492 Объявляет — TShaderMapRef<FConvWinogradOutputCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
494 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvWinogradOutput, "NNE.Operator.Hlsl.Conv.Winograd.Output")
496 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Conv.Winograd.Output.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FIntVector(FMath::DivideAndRoundUp(BlockCountW, FConvWinogradOutputConstants::THREADGROUP_SIZE_X), BlockCountH, Cw * Ni))
505 Возвращает true
```

<a id="sym-284201"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 508 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FConv::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 508–542

```
510 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
511 Вызывает check(OutputTensors.Num() == 1)
512 Вызывает check(InputTensors[0] != nullptr)
513 Вызывает check(InputTensors[1] != nullptr)
514 Вызывает check(OutputTensors[0] != nullptr)
516 Объявляет — const FTensorRDG& Input = *InputTensors[0];
517 Объявляет — const FTensorRDG& Weights = *InputTensors[1];
518 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
519 Объявляет — const FTensorRDG* Bias = nullptr;
521 Если (InputTensors.Num() == 3)
522   Вызывает check(InputTensors[2] != nullptr)
523   Записывает в Bias значение InputTensors[2]
526 Вызывает check(Input.GetShape().Rank() > 2)
527 Вызывает check(Weights.GetShape().Rank() == Input.GetShape().Rank())
528 Вызывает check(Output.GetShape().Rank() == Input.GetShape().Rank())
529 Вызывает check(NumDimensions == (Input.GetShape().Rank() - 2))
531 Ветка препроцессора — #if !PLATFORM_MAC
532   Если (DispatchConvWinograd(GraphBuilder, Input, Weights, Bias, Output))
534     Завершает вызов без значения
537 Если (DispatchConvMatmul(GraphBuilder, Input, Weights, Bias, Output))
539   Завершает вызов без значения
541 Вызывает DispatchConvDefault(GraphBuilder, Input, Weights, Bias, Output)
```

<a id="sym-284202"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::OptimizeInputsWeights

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 544 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FConv::OptimizeInputsWeights(TArrayView<FTensorRDGRef> InputWeights)
```

AST · строки 544–574

```
546 Объявляет — using namespace UE::NNEHlslShaders::Internal;
548 Вызывает check(InputWeights.Num() >= 2)
549 Объявляет — FTensorRDGRef Weights = InputWeights[1];
550 Если (Weights == nullptr)
551   Завершает вызов без значения
554 Если (Weights->GetShape().Rank() != 4)
555   Завершает вызов без значения
556 Если (Group != 1)
557   Завершает вызов без значения
558 Если (bHasDilation)
559   Завершает вызов без значения
562 Объявляет — TArrayView<const uint32> WeightsShape = Weights->GetShape().GetData();
563 Объявляет — bool IsKernel3x3 = WeightsShape[2] == 3 && WeightsShape[3] == 3;
564 Вызывает check(Strides.Num() == 2)
565 Объявляет — bool AreStrides1 = Strides[0] == 1 && Strides[1] == 1;
566 Если (IsKernel3x3 && AreStrides1)
567   Завершает вызов без значения
570 Если (CPUHelper::Transpose::TransposePreparedData(*Weights, {2,3,1,0} ))
572   Записывает в bAreWeightsTransposed значение true
```

<a id="sym-284203"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConv::RoundUp

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 578 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FConv::RoundUp(int value)
```

AST · строки 578–581

```
580 Возвращает FMath::DivideAndRoundUp(value, divider) * divider
```

<a id="sym-284204"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateConvOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 584 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateConvOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 584–616

```
586 Объявляет — bool bIsValid = true;
588 Объявляет — FAttributeValidator AttributeValidator;
589 Вызывает AttributeValidator.AddOptional(TEXT("auto_pad"), ENNERuntimeRDGDataAttributeDataType::String)
590 Вызывает AttributeValidator.AddOptional(TEXT("dilations"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
591 Вызывает AttributeValidator.AddOptional(TEXT("group"), ENNERuntimeRDGDataAttributeDataType::Int32)
592 Вызывает AttributeValidator.AddOptional(TEXT("kernel_shape"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
593 Вызывает AttributeValidator.AddOptional(TEXT("pads"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
594 Вызывает AttributeValidator.AddOptional(TEXT("strides"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
595 Вызывает AttributeValidator.AddOptional(TEXT("__UE__WinogradPrecision"), ENNERuntimeRDGDataAttributeDataType::Int32)
597 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
599 Объявляет — FInputValidator InputValidator;
600 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
601 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
602 Вызывает InputValidator.AddRequired()
603 Вызывает InputValidator.AddRequired()
604 Вызывает InputValidator.AddOptional()
605 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
607 Перебор — for (ENNETensorDataType InputType : InputTypes)
609   Если (InputType != ENNETensorDataType::None && InputType != InputTypes[0])
611     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Conv: All input tensor data types have to match each other")
612     Возвращает false
615 Возвращает bIsValid
```

<a id="sym-284205"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConvOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.cpp, строка 618 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConvOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 618–624

```
621 Вызывает Registry.OpAdd({{TEXT("Conv"), TEXT("Onnx")}, 1}, FConv::Create, ValidateConvOperator)
622 Вызывает Registry.OpAdd({{TEXT("Conv"), TEXT("Onnx")}, 11}, FConv::Create, ValidateConvOperator)
623 Возвращает true
```

<a id="sym-284206"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConvOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConv.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConvOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284205)

<a id="sym-284207"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::Create

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 24 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::Create()
```

AST · строки 24–27

```
26 Возвращает new FConvTranspose()
```

<a id="sym-284208"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::~FConvTranspose

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 29 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::~FConvTranspose()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284209"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::FConvTranspose

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 33 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::FConvTranspose()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-284210"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 46 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 46–64

```
48 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
49 Вызывает check(OutputTensors.Num() == 1)
51 Объявляет — const NNE::FTensorShape& Input = InputTensors[0]->GetShape();
52 Объявляет — const NNE::FTensorShape& Weights = InputTensors[1]->GetShape();
55 Объявляет — const TArray<int32> OutputShapeData = NNEHlslShaders::Internal::FConvTransposeCS::GetOutputShape(Input.GetData(), Weights.GetData(), AutoPad, Dilations, Strides, Pads, OutputPadding, Group);
56 Объявляет — const NNE::FSymbolicTensorShape OutputShape = NNE::FSymbolicTensorShape::Make(OutputShapeData);
57 Если (!OutputShape.IsConcrete())
59   Возвращает -1
61 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::MakeFromSymbolic(OutputShape))
63 Возвращает 0
```

<a id="sym-284211"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 66 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 66–116

```
68 Объявляет — using namespace UE::NNEHlslShaders::Internal;
70 Вызывает check(InputTensorDescs.Num() >= 2 && InputTensorDescs.Num() <= 3)
71 Вызывает check(OutputTensorDescs.Num() == 1)
73 Объявляет — const NNE::FTensorDesc& Input = InputTensorDescs[0];
74 Объявляет — const NNE::FTensorDesc& Weights = InputTensorDescs[1];
75 Объявляет — const NNE::FTensorDesc& Output = OutputTensorDescs[0];
77 Если (Input.GetShape().Rank() < 2)
79   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ConvTranspose: First input should be at least of rank 2")
80   Возвращает false
82 Если (Weights.GetShape().Rank() != Input.GetShape().Rank())
84   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ConvTranspose: First and second inputs should be of same ranks")
85   Возвращает false
87 Если (Output.GetShape().Rank() != Input.GetShape().Rank())
89   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ConvTranspose: First input and output should be of same ranks")
90   Возвращает false
93 Записывает в NumDimensions значение Input.GetShape().Rank() - 2
95 Объявляет — TArray<int32> DilationsOrStridesDefault;
96 Вызывает DilationsOrStridesDefault.Init(1, NumDimensions)
98 Вызывает FConvTransposeCS::LexFromString(AutoPad, *Attributes.GetValue<FString>(TEXT("auto_pad")))
99 Записывает в Dilations значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("dilations"), DilationsOrStridesDefault)
100 Записывает в Group значение Attributes.GetValueOrDefault<int32>(TEXT("group"), 1)
102 Объявляет — TArray<int32> OutputPaddingDefault;
103 Вызывает OutputPaddingDefault.Init(0, NumDimensions)
104 Записывает в OutputPadding значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("output_padding"), OutputPaddingDefault)
106 Если (AutoPad == EConvTransposeAutoPad::NOTSET)
108   Объявляет — TArray<int32> PadsDefault;
109   Вызывает PadsDefault.Init(1, 2 * NumDimensions)
111   Записывает в Pads значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("pads"), PadsDefault)
113 Записывает в Strides значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("strides"), DilationsOrStridesDefault)
115 Возвращает true
```

<a id="sym-284212"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 118 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FConvTranspose::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 118–178

```
120 Объявляет — using namespace UE::NNEHlslShaders::Internal;
122 Объявляет — constexpr EConvTransposeAlgorithm Algorithm = EConvTransposeAlgorithm::SharedMemory;
123 Объявляет — constexpr EConvTransposeGroupSize GroupSize = EConvTransposeGroupSize::Size256;
125 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
126 Вызывает check(OutputTensors.Num() == 1)
127 Вызывает check(InputTensors[0] != nullptr)
128 Вызывает check(InputTensors[1] != nullptr)
129 Вызывает check(OutputTensors[0] != nullptr)
131 Объявляет — const FTensorRDG& Input = *InputTensors[0];
132 Объявляет — const FTensorRDG& Weights = *InputTensors[1];
133 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
134 Объявляет — const FTensorRDG* Bias = nullptr;
135 Объявляет — bool HasBias = false;
137 Если (InputTensors.Num() == 3)
138   Записывает в HasBias значение true
139   Вызывает check(InputTensors[2] != nullptr)
140   Записывает в Bias значение InputTensors[2]
143 Вызывает check(Input.GetShape().Rank() > 2)
144 Вызывает check(Weights.GetShape().Rank() == Input.GetShape().Rank())
145 Вызывает check(Output.GetShape().Rank() == Input.GetShape().Rank())
146 Вызывает check(NumDimensions == (Input.GetShape().Rank() - 2))
148 Объявляет — TArray<int32> OutputShape = FConvTransposeCS::GetOutputShape(Input.GetShape().GetData(), Weights.GetShape().GetData(), AutoPad, Dilations, Strides, Pads, OutputPadding, Group);
151 Объявляет — FConvTransposeCS::FParameters* Params = GraphBuilder.AllocParameters<FConvTransposeCS::FParameters>();
152 Вызывает FConvTransposeCS::FillInParameters(GroupSize, Input.GetShape().GetData(), Weights.GetShape().GetData(), HasBias, AutoPad, Group, Dilations,Strides, Pads, OutputPadding, *Params)
153 Записывает в Params->X значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT))
154 Записывает в Params->W значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Weights.GetBuffer(), PF_R32_FLOAT))
155 Если (HasBias)
156   Записывает в Params->B значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Bias->GetBuffer(), PF_R32_FLOAT))
158 Записывает в Params->Y значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
160 Объявляет — FConvTransposeCS::FPermutationDomain PermutationVector;
162 Вызывает PermutationVector.Set<FConvTransposeCS::FConvTransposeAlgorithm>(Algorithm)
163 Вызывает PermutationVector.Set<FConvTransposeCS::FConvTransposeGroupSize>(GroupSize)
164 Вызывает PermutationVector.Set<FConvTransposeCS::FConvTransposeNumStackDimensions>(NumDimensions)
165 Вызывает PermutationVector.Set<FConvTransposeCS::FConvTransposeNumReadsPerThread>(FConvTransposeCS::GetNumReadsPerThread(GroupSize, Weights.GetShape().GetData(), Dilations, Strides))
166 Вызывает PermutationVector.Set<FConvTransposeCS::FConvTransposeHasB>(HasBias)
167 Объявляет — TShaderMapRef<FConvTransposeCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
169 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorConvTranspose, "NNE.Operator.Hlsl.ConvTranspose")
171 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.ConvTranspose.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, FConvTransposeCS::GetGroupCount(OutputShape, FConvTransposeCS::GetGroupShape(GroupSize, NumDimensions)))
```

<a id="sym-284213"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateConvTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 181 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateConvTransposeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 181–205

```
183 Объявляет — bool bIsValid = true;
185 Объявляет — FAttributeValidator AttributeValidator;
186 Вызывает AttributeValidator.AddOptional(TEXT("auto_pad"), ENNERuntimeRDGDataAttributeDataType::String)
187 Вызывает AttributeValidator.AddOptional(TEXT("dilations"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
188 Вызывает AttributeValidator.AddOptional(TEXT("group"), ENNERuntimeRDGDataAttributeDataType::Int32)
190 Вызывает AttributeValidator.AddOptional(TEXT("output_padding"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
192 Вызывает AttributeValidator.AddOptional(TEXT("pads"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
193 Вызывает AttributeValidator.AddOptional(TEXT("strides"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
195 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
197 Объявляет — FInputValidator InputValidator;
198 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
199 Вызывает InputValidator.AddRequired()
200 Вызывает InputValidator.AddRequired()
201 Вызывает InputValidator.AddOptional()
202 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
204 Возвращает bIsValid
```

<a id="sym-284214"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConvTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.cpp, строка 207 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConvTransposeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 207–213

```
210 Вызывает Registry.OpAdd({{TEXT("ConvTranspose"), TEXT("Onnx")}, 1}, FConvTranspose::Create, ValidateConvTransposeOperator)
211 Вызывает Registry.OpAdd({{TEXT("ConvTranspose"), TEXT("Onnx")}, 11}, FConvTranspose::Create, ValidateConvTransposeOperator)
212 Возвращает true
```

<a id="sym-284215"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterConvTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGConvTranspose.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterConvTransposeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284214)

<a id="sym-284216"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::FCumSumOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 27 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::FCumSumOperator()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284217"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::~FCumSumOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 28 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::~FCumSumOperator()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284218"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 37 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 37–129

```
39 Вызывает check(InputTensors.Num() == 2)
40 Вызывает check(OutputTensors.Num() == 1)
42 Объявляет — const FTensorRef AxisTensor = InputTensors[1];
43 Если (!AxisTensor->HasPreparedData())
45   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Tensor `axis` (name: %ls) must be CPU constant.", *InputTensors[1]->GetName())
46   Возвращает -1
49 Если (AxisTensor->GetVolume() != 1)
51   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Tensor `axis` (name: %ls) must be 0-D.", *InputTensors[1]->GetName())
52   Возвращает -1
55 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> TempAxisArray;
56 Вызывает OperatorHelper::GetInt32ArrayFromConstTensor(TempAxisArray, AxisTensor)
57 Вызывает check(TempAxisArray.Num() == 1)
58 Записывает в Axis значение TempAxisArray[0]
60 Объявляет — const NNE::FTensorShape& InputShape = InputTensors[0]->GetShape();
62 Объявляет — const int32 InputRank = InputShape.Rank();
64 Если (Axis > InputRank || Axis < -InputRank)
66   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Tensor 'axis' should contain a value in the range [-r,r] with r being the rank of the input (name: %ls) however got %d while rank is %d.", *InputTensors[0]->GetName(), Axis, InputRank)
67   Возвращает -1
70 Если (Axis < 0)
72   Обновляет Axis операцией += с InputRank
75 Объявляет — auto ComputeThreadGroupCount = [Axis=Axis](const FTensor& InputTensor) -> FIntVector { FIntVector OutThreadGroupCount; TConstArrayView<uint32> InputShape = InputTensor.GetShape().GetData(); const uint32 PrefixSumPartitionSize = (uint32) (NNEHlslShaders::Internal::FCumSumConstants::THREADGROUP_SIZE * NNEHlslShaders::Internal::FCumSumConstants::VALUES_PER_THREAD); OutThreadGroupCount.X = FMath::DivideAndRoundUp(InputShape[Axis], PrefixSumPartitionSize); if(OutThreadGroupCount.X > GRHIMaxDispatchThreadGroupsPerDimension.X) { UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Input tensor (name: %ls) has axis dimension greater than %d. This is not supported.", *InputTensor.GetName(), GRHIMaxDispatchThreadGroupsPerDimension.X); return FIntVector{}; } int32 NumElemBeforeAxis = 1; int32 NumElemAfterAxis = 1; for (int32 DimIdx = 0; DimIdx < Axis; ++DimIdx) { NumElemBeforeAxis *= InputShape[DimIdx]; } for (int32 DimIdx = Axis + 1; DimIdx < InputShape.Num(); ++DimIdx) { NumElemAfterAxis *= InputShape[DimIdx]; } OutThreadGroupCount.Y = NumElemBeforeAxis; if(OutThreadGroupCount.Y > GRHIMaxDispatchThreadGroupsPerDimension.Y) { UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Input tensor (name: %ls) has number of elements before axis greater than %d. This is not supported.", *InputTensor.GetName(), GRHIMaxDispatchThreadGroupsPerDimension.X); return FIntVector{}; } OutThreadGroupCount.Z = NumElemAfterAxis; if(OutThreadGroupCount.Z > GRHIMaxDispatchThreadGroupsPerDimension.Z) { UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Input tensor (name: %ls) has number of elements after axis greater than %d. This is not supported.", *InputTensor.GetName(), GRHIMaxDispatchThreadGroupsPerDimension.Z); return FIntVector{}; } return OutThreadGroupCount; };
120 Записывает в ThreadGroupCount значение ComputeThreadGroupCount(*InputTensors[0])
121 Если (ThreadGroupCount == FIntVector{})
123   Возвращает -1
126 Вызывает OutputTensors[0]->SetShape(InputShape)
128 Возвращает 0
```

<a id="sym-284219"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::PrepareOutputs::__anon085d262e0102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 76 · function

```
FIntVector UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::PrepareOutputs::__anon085d262e0102(const FTensor& InputTensor)
```

Лямбда AST · строки 76–118

```
75 Захват лямбды — [Axis=Axis]
77 Объявляет — FIntVector OutThreadGroupCount;
78 Объявляет — TConstArrayView<uint32> InputShape = InputTensor.GetShape().GetData();
80 Объявляет — const uint32 PrefixSumPartitionSize = (uint32) (NNEHlslShaders::Internal::FCumSumConstants::THREADGROUP_SIZE * NNEHlslShaders::Internal::FCumSumConstants::VALUES_PER_THREAD);
82 Записывает в OutThreadGroupCount.X значение FMath::DivideAndRoundUp(InputShape[Axis], PrefixSumPartitionSize)
84 Если (OutThreadGroupCount.X > GRHIMaxDispatchThreadGroupsPerDimension.X)
86   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Input tensor (name: %ls) has axis dimension greater than %d. This is not supported.", *InputTensor.GetName(), GRHIMaxDispatchThreadGroupsPerDimension.X)
88   Возвращает FIntVector{}
91 Объявляет — int32 NumElemBeforeAxis = 1;
92 Объявляет — int32 NumElemAfterAxis = 1;
93 Цикл — for (int32 DimIdx = 0; DimIdx < Axis; ++DimIdx)
95   Обновляет NumElemBeforeAxis операцией *= с InputShape[DimIdx]
97 Цикл — for (int32 DimIdx = Axis + 1; DimIdx < InputShape.Num(); ++DimIdx)
99   Обновляет NumElemAfterAxis операцией *= с InputShape[DimIdx]
102 Записывает в OutThreadGroupCount.Y значение NumElemBeforeAxis
103 Если (OutThreadGroupCount.Y > GRHIMaxDispatchThreadGroupsPerDimension.Y)
105   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Input tensor (name: %ls) has number of elements before axis greater than %d. This is not supported.", *InputTensor.GetName(), GRHIMaxDispatchThreadGroupsPerDimension.X)
107   Возвращает FIntVector{}
109 Записывает в OutThreadGroupCount.Z значение NumElemAfterAxis
110 Если (OutThreadGroupCount.Z > GRHIMaxDispatchThreadGroupsPerDimension.Z)
112   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Input tensor (name: %ls) has number of elements after axis greater than %d. This is not supported.", *InputTensor.GetName(), GRHIMaxDispatchThreadGroupsPerDimension.Z)
114   Возвращает FIntVector{}
117 Возвращает OutThreadGroupCount
```

<a id="sym-284220"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 131 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 131–153

```
133 Вызывает check(InputTensorDescs.Num() == 2)
134 Вызывает check(OutputTensorDescs.Num() == 1)
136 Объявляет — const int32 InputRank = InputTensorDescs[0].GetShape().Rank();
138 Объявляет — int32 Exclusive = Attributes.GetValueOrDefault<int32>(TEXT("exclusive"), 0);
139 Если (Exclusive == 1)
141   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Attribute `exclusive` not yet supported.")
142   Возвращает false
145 Объявляет — int32 Reverse = Attributes.GetValueOrDefault<int32>(TEXT("reverse"), 0);
146 Если (Reverse == 1)
148   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "CumSum: Attribute `reverse` not yet supported.")
149   Возвращает false
152 Возвращает true
```

<a id="sym-284221"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 155 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FCumSumOperator::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 155–244

```
157 Объявляет — using namespace UE::NNEHlslShaders::Internal;
159 Вызывает check(InputTensors.Num() == 2)
160 Вызывает check(OutputTensors.Num() == 1)
161 Вызывает check(InputTensors[0] != FTensorRDGRef{})
162 Вызывает check(OutputTensors[0] != FTensorRDGRef{})
163 Вызывает check(ThreadGroupCount != FIntVector{})
165 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorCumSum, "NNE.Operator.Hlsl.CumSum")
167 Объявляет — const FTensorRDG& Input = *InputTensors[0];
168 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
170 Объявляет — const uint32 ThreadGroupCountTotal = ThreadGroupCount.X * ThreadGroupCount.Y * ThreadGroupCount.Z;
171 Объявляет — const uint32 NumParallelScans = ThreadGroupCount.Y * ThreadGroupCount.Z;
173 Объявляет — const FRDGBufferDesc GPIBufferDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), NumParallelScans);
174 Объявляет — FRDGBufferRef GPIBuffer = GraphBuilder.CreateBuffer(GPIBufferDesc, TEXT("NNE.Operator.Hlsl.CumSum.GPIBuffer"));
176 Объявляет — const FRDGBufferDesc PartitionDescriptorBufferDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(FPartitionDescriptor), ThreadGroupCountTotal);
177 Объявляет — FRDGBufferRef PartitionDescriptorBuffer = GraphBuilder.CreateBuffer(PartitionDescriptorBufferDesc, TEXT("NNE.Operator.Hlsl.CumSum.PartitionDescriptorBuffer"));
180 Объявляет — TInitCumSumCS::FParameters* Params = GraphBuilder.AllocParameters<TInitCumSumCS::FParameters>();
181 Записывает в Params->GlobalPartitionIndex значение GraphBuilder.CreateUAV(GPIBuffer)
182 Записывает в Params->PartitionDescriptor значение GraphBuilder.CreateUAV(PartitionDescriptorBuffer)
183 Записывает в Params->NumThreadGroupsPerScan значение ThreadGroupCount.X
184 Записывает в Params->NumThreadGroupsY значение ThreadGroupCount.Y
185 Записывает в Params->NumThreadGroupsZ значение ThreadGroupCount.Z
187 Объявляет — const FIntVector InitThreadGroupCount = ComputeElementWiseThreadGroups(ThreadGroupCountTotal, FCumSumConstants::INIT_THREADGROUP_SIZE);
188 Записывает в Params->NumInitThreadGroups значение InitThreadGroupCount.X
190 Объявляет — TInitCumSumCS::FPermutationDomain PermutationVector;
192 Объявляет — TShaderMapRef<TInitCumSumCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
194 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.InitCumSum.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, InitThreadGroupCount)
205 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
206 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
209 Объявляет — TCumSumCS::FParameters* Params = GraphBuilder.AllocParameters<TCumSumCS::FParameters>();
210 Записывает в Params->Input значение InputSRV
211 Записывает в Params->Output значение OutputUAV
212 Записывает в Params->GlobalPartitionIndex значение GraphBuilder.CreateUAV(GPIBuffer)
213 Записывает в Params->PartitionDescriptor значение GraphBuilder.CreateUAV(PartitionDescriptorBuffer)
215 Записывает в Params->NumThreadGroupsPerScan значение ThreadGroupCount.X
216 Записывает в Params->NumThreadGroupsY значение ThreadGroupCount.Y
217 Записывает в Params->NumThreadGroupsZ значение ThreadGroupCount.Z
218 Записывает в Params->NumScanValues значение Input.GetShape().GetData()[Axis]
219 Записывает в Params->Axis значение (uint32) Axis
222 Объявляет — uint32 Stride = 1;
223 Цикл — for (int32 Idx = Input.GetShape().Rank() - 1; Idx > Axis; --Idx)
225   Обновляет Stride операцией *= с Input.GetShape().GetData()[Idx]
227 Записывает в Params->AxisStride значение Stride
230 Объявляет — TCumSumCS::FPermutationDomain PermutationVector;
232 Объявляет — TShaderMapRef<TCumSumCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
234 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.CumSum.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284222"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateCumSumOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 248 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateCumSumOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 248–274

```
250 Объявляет — bool bIsValid = true;
257 Объявляет — FAttributeValidator AttributeValidator;
258 Вызывает AttributeValidator.AddOptional(TEXT("exclusive"), ENNERuntimeRDGDataAttributeDataType::Int32)
259 Вызывает AttributeValidator.AddOptional(TEXT("reverse"), ENNERuntimeRDGDataAttributeDataType::Int32)
261 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
263 Объявляет — FInputValidator InputValidator;
264 Вызывает InputValidator.SetTemplateCount(2)
265 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
266 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /*TemplateIdx*/ 1)
267 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, /*TemplateIdx*/ 1)
268 Вызывает InputValidator.AddRequired()
269 Вызывает InputValidator.AddRequired(/*TemplateIdx*/ 1)
271 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
273 Возвращает bIsValid
```

<a id="sym-284223"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateCumSumOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 277 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateCumSumOperator()
```

AST · строки 277–280

```
279 Возвращает new FCumSumOperator<Version>()
```

<a id="sym-284224"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterCumSumOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.cpp, строка 282 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterCumSumOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 282–293

```
284 Объявляет — using namespace UE::NNEHlslShaders::Internal;
287 Ветка препроцессора — #if !PLATFORM_MAC
288   Вызывает Registry.OpAdd({ {TEXT("CumSum"), TEXT("Onnx")}, 11}, CreateCumSumOperator<11>, ValidateCumSumOperator<11>)
289   Вызывает Registry.OpAdd({ {TEXT("CumSum"), TEXT("Onnx")}, 14}, CreateCumSumOperator<14>, ValidateCumSumOperator<14>)
292 Возвращает true
```

<a id="sym-284225"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterCumSumOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGCumSum.h, строка 9 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterCumSumOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284224)

<a id="sym-284226"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::FDepthToSpace

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 23 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::FDepthToSpace()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-284227"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::~FDepthToSpace

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 24 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::~FDepthToSpace()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284228"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::ModeFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 35 · function

```
EMode UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::ModeFromString(const TCHAR * StringVal)
```

AST · строки 35–42

```
37 Объявляет — EMode OutValue = EMode::MAX;
38 Если (FCString::Stricmp(StringVal, TEXT("DCR")) == 0)
38   Записывает в OutValue значение EMode::DCR
39 Иначе
39   Если (FCString::Stricmp(StringVal, TEXT("CRD")) == 0)
39     Записывает в OutValue значение EMode::CRD
41 Возвращает OutValue
```

<a id="sym-284229"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 54 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 54–90

```
56 Вызывает check(InputTensors.Num() == 1)
57 Вызывает check(OutputTensors.Num() == 1)
59 Объявляет — const FTensor& X = *InputTensors[0];
60 Объявляет — TConstArrayView<uint32> InputShape = X.GetShape().GetData();
62 Если (InputShape.Num() != 4)
64   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "DepthToSpace: input tensor (name: %ls) doesn't have [N,C,H,W] format.", *X.GetName())
65   Возвращает false
68 Объявляет — const uint32 NumBatches = InputShape[0];
69 Объявляет — const uint32 NumDepths = InputShape[1];
70 Объявляет — const uint32 Height = InputShape[2];
71 Объявляет — const uint32 Width = InputShape[3];
72 Объявляет — const uint32 NewNumDepths = NumDepths / (BlockSize*BlockSize);
74 Записывает в PreTransposeShape значение Mode == EMode::DCR ? TShapeArray{NumBatches, BlockSize, BlockSize, NewNumDepths, Height, Width} : TShapeArray{NumBatches, NewNumDepths, BlockSize, BlockSize, Height, Width}
80 Вызывает PostTransposeShape.SetNumUninitialized(6)
81 Цикл — for (int32 i = 0; i < 6; ++i)
83   Записывает в PostTransposeShape[i] значение PreTransposeShape[TransposePerm[i]]
86 Объявляет — TShapeArray OutputShape = {NumBatches, NewNumDepths, Height * BlockSize, Width * BlockSize};
87 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::Make(OutputShape))
89 Возвращает 0
```

<a id="sym-284230"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 92 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 92–122

```
94 Вызывает check(InputTensorDescs.Num() == 1)
95 Вызывает check(OutputTensorDescs.Num() == 1)
97 Объявляет — const NNE::FTensorDesc& InputDesc = InputTensorDescs[0];
98 Объявляет — const int32 InputRank = InputDesc.GetShape().Rank();
100 Объявляет — const FNNERuntimeRDGDataAttributeValue* BlockSizeAttr = Attributes.GetAttributeValue(TEXT("blocksize"));
101 Если (BlockSizeAttr == nullptr)
103   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "DepthToSpace: blocksize attribute is required.")
104   Возвращает false
107 Записывает в BlockSize значение BlockSizeAttr->GetValue<int32>()
108 Записывает в Mode значение ModeFromString(*Attributes.GetValueOrDefault<FString>(TEXT("mode"), TEXT("DCR")))
109 Если (Mode == EMode::MAX)
111   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "DepthToSpace: invalid mode.")
112   Возвращает false
115 Записывает в TransposePerm значение Mode == EMode::DCR ? TShapeArray{0, 3, 4, 1, 5, 2} : TShapeArray{0, 1, 4, 2, 5, 3}
121 Возвращает true
```

<a id="sym-284231"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 124 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 124–176

```
126 Объявляет — using namespace UE::NNEHlslShaders::Internal;
128 Вызывает check(InputTensors.Num() == 1)
129 Вызывает check(OutputTensors.Num() == 1)
130 Вызывает check(InputTensors[0] != nullptr)
131 Вызывает check(OutputTensors[0] != nullptr)
133 Объявляет — const FTensorRDG& Input = *InputTensors[0];
134 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
135 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
136 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
137 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FTransposeConstants::NUM_GROUP_THREADS);
140 Объявляет — FTransposeCS::FParameters* Params = GraphBuilder.AllocParameters<FTransposeCS::FParameters>();
141 Записывает в Params->Input значение InputSRV
142 Записывает в Params->Output значение OutputUAV
143 Записывает в Params->Num значение Output.GetVolume()
144 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FTransposeConstants::NUM_GROUP_THREADS
146 Объявляет — auto FillTensorInfoStrideFromShape = [](const TShapeArray& Shape, FTensorInfoParam& OutTensorInfo, const int32 Idx) { OutTensorInfo[Shape.Num() - 1][Idx] = 1; for (int32 i = Shape.Num() - 2; i >= 0; --i) { OutTensorInfo[i][Idx] = OutTensorInfo[i + 1][Idx] * Shape[i + 1]; } };
155 Вызывает FillTensorInfoStrideFromShape(PostTransposeShape, Params->TensorInfo, 0)
156 Вызывает FillTensorInfoStrideFromShape(PreTransposeShape, Params->TensorInfo, 1)
157 Цикл — for (int32 i = 0; i < TransposePerm.Num(); ++i)
159   Записывает в Params->TensorInfo[i][2] значение Params->TensorInfo[TransposePerm[i]][1]
162 Объявляет — FTransposeCS::FPermutationDomain PermutationVector;
163 Вызывает PermutationVector.Set<FTransposeCS::FTransposeNumDimensions>(PostTransposeShape.Num())
165 Объявляет — TShaderMapRef<FTransposeCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
167 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorDepthToSpace, "NNE.Operator.Hlsl.DepthToSpace")
169 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Transpose.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284232"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::Dispatch::__anon80d9d8580102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 147 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FDepthToSpace::Dispatch::__anon80d9d8580102(const TShapeArray& Shape, FTensorInfoParam& OutTensorInfo, const int32 Idx)
```

Лямбда AST · строки 147–153

```
146 Захват лямбды — []
148 Записывает в OutTensorInfo[Shape.Num() - 1][Idx] значение 1
149 Цикл — for (int32 i = Shape.Num() - 2; i >= 0; --i)
151   Записывает в OutTensorInfo[i][Idx] значение OutTensorInfo[i + 1][Idx] * Shape[i + 1]
```

<a id="sym-284233"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateDepthToSpaceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 179 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateDepthToSpaceOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 179–194

```
181 Объявляет — bool bIsValid = true;
183 Объявляет — FAttributeValidator AttributeValidator;
184 Вызывает AttributeValidator.AddRequired(TEXT("blocksize"), ENNERuntimeRDGDataAttributeDataType::Int32)
185 Вызывает AttributeValidator.AddOptional(TEXT("mode"), ENNERuntimeRDGDataAttributeDataType::String)
186 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
188 Объявляет — FInputValidator InputValidator;
189 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
190 Вызывает InputValidator.AddRequired()
191 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
193 Возвращает bIsValid
```

<a id="sym-284234"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateDepthToSpaceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 196 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateDepthToSpaceOperator()
```

AST · строки 196–199

```
198 Возвращает new FDepthToSpace()
```

<a id="sym-284235"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterDepthToSpaceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.cpp, строка 201 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterDepthToSpaceOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 201–208

```
204 Вызывает Registry.OpAdd({{TEXT("DepthToSpace"), TEXT("Onnx")}, 1}, CreateDepthToSpaceOperator, ValidateDepthToSpaceOperator)
205 Вызывает Registry.OpAdd({{TEXT("DepthToSpace"), TEXT("Onnx")}, 11}, CreateDepthToSpaceOperator, ValidateDepthToSpaceOperator)
206 Вызывает Registry.OpAdd({{TEXT("DepthToSpace"), TEXT("Onnx")}, 13}, CreateDepthToSpaceOperator, ValidateDepthToSpaceOperator)
207 Возвращает true
```

<a id="sym-284236"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterDepthToSpaceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDepthToSpace.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterDepthToSpaceOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284235)

<a id="sym-284237"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDropout::FDropout

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 21 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FDropout::FDropout()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-284238"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDropout::~FDropout

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 22 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FDropout::~FDropout()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284239"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDropout::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 26 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FDropout::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 26–40

```
28 Вызывает check(InputTensors.Num() == 1)
29 Вызывает check(OutputTensors.Num() == 1)
31 Объявляет — const FTensor& X = *InputTensors[0];
33 Вызывает OutputTensors[0]->SetShape(X.GetShape())
34 Если (X.HasPreparedData())
36   Вызывает OutputTensors[0]->SetPreparedData<uint8>(X.GetPreparedData<uint8>())
39 Возвращает 0
```

<a id="sym-284240"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDropout::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 42 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FDropout::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 42–54

```
44 Вызывает check(InputTensorDescs.Num() == 1)
45 Вызывает check(OutputTensorDescs.Num() == 1 || OutputTensorDescs.Num() == 2)
47 Если (OutputTensorDescs.Num() == 2)
49   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Dropout: Is only supported in inference mode at the moment, without the ability to output a 'mask'.")
50   Возвращает false
53 Возвращает true
```

<a id="sym-284241"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FDropout::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 56 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FDropout::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 56–69

```
58 Вызывает check(InputTensors.Num() == 1)
59 Вызывает check(OutputTensors.Num() == 1 || OutputTensors.Num() == 2)
60 Вызывает check(InputTensors[0] != nullptr)
61 Вызывает check(OutputTensors[0] != nullptr)
63 Объявляет — const FTensorRDG& Data = *InputTensors[0];
64 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
66 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorDropout, "NNE.Operator.Hlsl.Dropout")
68 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Data.GetBuffer())
```

<a id="sym-284242"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateDropoutOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 73 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateDropoutOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputDropouts)
```

AST · строки 73–103

```
75 Объявляет — bool bIsValid = true;
77 Объявляет — FAttributeValidator AttributeValidator;
78 Если (Version >= 12)
80   Вызывает AttributeValidator.AddOptional(TEXT("seed"), ENNERuntimeRDGDataAttributeDataType::Int32)
82 Иначе
84   Операция — static_assert(Version >= 7, "Minimum supported version for operator Dropout is 7!");
85   Вызывает AttributeValidator.AddOptional(TEXT("ratio"), ENNERuntimeRDGDataAttributeDataType::Float)
87 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
89 Объявляет — FInputValidator InputValidator;
90 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
91 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
92 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
93 Вызывает InputValidator.AddRequired()
95 Если (InputTypes.Num() > 1)
97   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Dropout: Is only supported in inference mode at the moment, 'ratio' and 'training_mode' will be ignored.")
100 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
102 Возвращает bIsValid
```

<a id="sym-284243"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateDropoutOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 105 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateDropoutOperator()
```

AST · строки 105–108

```
107 Возвращает new FDropout()
```

<a id="sym-284244"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterDropoutOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.cpp, строка 110 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterDropoutOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 110–118

```
113 Вызывает Registry.OpAdd({{TEXT("Dropout"), TEXT("Onnx")}, 7}, CreateDropoutOperator, ValidateDropoutOperator<7>)
114 Вызывает Registry.OpAdd({{TEXT("Dropout"), TEXT("Onnx")}, 10}, CreateDropoutOperator, ValidateDropoutOperator<10>)
115 Вызывает Registry.OpAdd({{TEXT("Dropout"), TEXT("Onnx")}, 12}, CreateDropoutOperator, ValidateDropoutOperator<12>)
116 Вызывает Registry.OpAdd({{TEXT("Dropout"), TEXT("Onnx")}, 13}, CreateDropoutOperator, ValidateDropoutOperator<13>)
117 Возвращает true
```

<a id="sym-284245"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterDropoutOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGDropout.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterDropoutOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284244)

<a id="sym-284246"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::TElementWiseBinary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 28 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::TElementWiseBinary()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-284247"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::~TElementWiseBinary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 29 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::~TElementWiseBinary()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284248"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 33 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 33–73

```
35 Вызывает check(InputTensors.Num() == 2)
36 Вызывает check(OutputTensors.Num() == 1)
38 Объявляет — const NNE::FTensorShape& LHSInput = InputTensors[0]->GetShape();
39 Объявляет — const NNE::FTensorShape& RHSInput = InputTensors[1]->GetShape();
40 Объявляет — const int32 OutputRank = FMath::Max(LHSInput.Rank(), RHSInput.Rank());
41 Объявляет — TArray<uint32> OutputShapeData;
43 Вызывает OutputShapeData.SetNumUninitialized(OutputRank)
45 Цикл — for (int32 i = 0; i < OutputRank; ++i)
47   Объявляет — int32 LHSIndex = LHSInput.Rank() - 1 - i;
48   Объявляет — int32 RHSIndex = RHSInput.Rank() - 1 - i;
49   Объявляет — int32 LHSValue = LHSIndex >= 0 ? LHSInput.GetData()[LHSIndex] : 1;
50   Объявляет — int32 RHSValue = RHSIndex >= 0 ? RHSInput.GetData()[RHSIndex] : 1;
51   Если (LHSValue != RHSValue && LHSValue != 1 && RHSValue != 1)
53     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ElementWiseBinary: Could not compute the shape, input shapes are not compatible")
54     Возвращает -1
56   Объявляет — int32 OutputValue = FMath::Max(LHSValue, RHSValue);
57   Записывает в OutputShapeData[OutputRank - 1 - i] значение OutputValue
60 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
62 Вызывает OutputTensors[0]->SetShape(OutputShape)
64 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, *InputTensors[0], *InputTensors[1], *OutputTensors[0])
66 Если (OutputTensors[0]->GetDataType() != ENNETensorDataType::Float && !OutputTensors[0]->HasPreparedData())
68   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ElementWiseBinary: Output tensor could not be made constant nor it was of float type. Only floats are supported at the moment.")
69   Возвращает -1
72 Возвращает 0
```

<a id="sym-284249"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 75 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 75–83

```
77 Вызывает check(InputTensorDescs.Num() == 2)
78 Вызывает check(OutputTensorDescs.Num() == 1)
79 Вызывает check(InputTensorDescs[0].GetDataType() == InputTensorDescs[1].GetDataType())
80 Вызывает check(InputTensorDescs[0].GetDataType() == OutputTensorDescs[0].GetDataType())
82 Возвращает true
```

<a id="sym-284250"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 85 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TElementWiseBinary::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 85–129

```
87 Вызывает check(InputTensors.Num() == 2)
88 Вызывает check(OutputTensors.Num() == 1)
89 Вызывает check(InputTensors[0] != nullptr)
90 Вызывает check(InputTensors[1] != nullptr)
91 Вызывает check(OutputTensors[0] != nullptr)
92 Объявляет — const FTensorRDG& LHSInput = *InputTensors[0];
93 Объявляет — const FTensorRDG& RHSInput = *InputTensors[1];
94 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
96 Объявляет — FRDGBufferSRVRef LHSInputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(LHSInput.GetBuffer(), PF_R32_FLOAT));
97 Объявляет — FRDGBufferSRVRef RHSInputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(RHSInput.GetBuffer(), PF_R32_FLOAT));
98 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
100 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FElementWiseBinaryConstants::NUM_GROUP_THREADS);
103 Объявляет — TElementWiseBinaryCS::FParameters* Params = GraphBuilder.AllocParameters<TElementWiseBinaryCS::FParameters>();
104 Записывает в Params->LHSInput значение LHSInputSRV
105 Записывает в Params->RHSInput значение RHSInputSRV
106 Записывает в Params->Output значение OutputUAV
107 Вызывает FillTensorStrideForBroadcastShaderParameters(LHSInput, Output.GetShape().Rank(), Params->TensorInfo, 0)
108 Вызывает FillTensorStrideForBroadcastShaderParameters(RHSInput, Output.GetShape().Rank(), Params->TensorInfo, 1)
109 Вызывает FillTensorStrideShaderParameters(Output, Params->TensorInfo, 2)
110 Записывает в Params->Num значение Output.GetVolume()
111 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FElementWiseBinaryConstants::NUM_GROUP_THREADS
113 Объявляет — TElementWiseBinaryCS::FPermutationDomain PermutationVector;
115 Вызывает PermutationVector.Set<TElementWiseBinaryCS::FOperatorType>(OpType)
116 Вызывает PermutationVector.Set<TElementWiseBinaryCS::FBinaryNumDimensions>(Output.GetShape().Rank())
118 Объявляет — TShaderMapRef<TElementWiseBinaryCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
120 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorElementWiseBinary, "NNE.Operator.Hlsl.ElementWise.Binary")
122 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.ElementWise.Binary.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284251"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseBinaryOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 132 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseBinaryOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 132–148

```
134 Объявляет — bool bIsValid = true;
136 Объявляет — FAttributeValidator AttributeValidator;
137 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
139 Объявляет — FInputValidator InputValidator;
140 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
141 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
142 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
143 Вызывает InputValidator.AddRequired()
144 Вызывает InputValidator.AddRequired()
145 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
147 Возвращает bIsValid
```

<a id="sym-284252"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateElementWiseBinaryOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 151 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateElementWiseBinaryOperator()
```

AST · строки 151–154

```
153 Возвращает new TElementWiseBinary<OpType>()
```

<a id="sym-284253"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseBinaryOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.cpp, строка 156 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseBinaryOperators(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 156–207

```
159 Операция — #define OP(Name, Version) Registry.OpAdd({{TEXT(#Name), TEXT("Onnx")}, Version}, CreateElementWiseBinaryOperator<EElementWiseBinaryOperatorType::Name>, ValidateElementWiseBinaryOperator);
160 Операция — #define OP_ALL_VERSIONS(Name) \ OP(Name, 6) \ OP(Name, 7) \ OP(Name, 13) \ OP(Name, 14)
166 Вызывает OP_ALL_VERSIONS(Add)
169 Вызывает OP_ALL_VERSIONS(Div)
187 Вызывает OP(Mod, 10)
188 Вызывает OP(Mod, 13)
189 Вызывает OP_ALL_VERSIONS(Mul)
192 Вызывает OP(Prelu, 6)
193 Вызывает OP(Prelu, 7)
194 Вызывает OP(Prelu, 9)
195 Вызывает OP(Prelu, 16)
196 Вызывает OP(Pow, 7)
197 Вызывает OP(Pow, 12)
198 Вызывает OP(Pow, 13)
199 Вызывает OP(Pow, 15)
200 Вызывает OP_ALL_VERSIONS(Sub)
203 Операция — #undef OP_ALL_VERSIONS
204 Операция — #undef OP
206 Возвращает true
```

<a id="sym-284254"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseBinaryOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseBinary.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseBinaryOperators(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284253)

<a id="sym-284255"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::TElementWiseUnary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 29 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::TElementWiseUnary(int InVersion)
```

AST · строки 29–29

```
29 Инициализирует — : Version(InVersion)
29 Пустое тело функции.
```

<a id="sym-284256"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::~TElementWiseUnary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 30 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::~TElementWiseUnary()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284257"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 42 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 42–74

```
44 Вызывает check((OpType == EElementWiseUnaryOperatorType::Clip && Version >= 11) ? (InputTensors.Num() >= 1 && InputTensors.Num() <= 3) : InputTensors.Num() == 1)
45 Вызывает check(OutputTensors.Num() == 1)
47 Вызывает OutputTensors[0]->SetShape(InputTensors[0]->GetShape())
49 Объявляет — const FTensor& X = *InputTensors[0];
51 Если (OpType == EElementWiseUnaryOperatorType::Clip && Version >= 11 && InputTensors.Num() >= 2)
54   Объявляет — const FTensor& MinTensor = *InputTensors[1];
55   Если (MinTensor.HasPreparedData())
57     Записывает в Alpha значение MinTensor.GetPreparedData<float>()[0]
61   Если (InputTensors.Num() == 3)
63     Объявляет — const FTensor& MaxTensor = *InputTensors[2];
64     Если (MaxTensor.HasPreparedData())
66       Записывает в Beta значение MaxTensor.GetPreparedData<float>()[0]
71 Вызывает CPUHelper::ElementWiseUnary::Apply(OpType, X, Alpha, Beta, Gamma, *OutputTensors[0])
73 Возвращает 0
```

<a id="sym-284258"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 76 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 76–85

```
78 Вызывает check(InputTensorDescs.Num() == 1)
79 Вызывает check(OutputTensorDescs.Num() == 1)
81 Записывает в Alpha значение Attributes.GetValueOrDefault(TEXT("alpha"), Alpha)
82 Записывает в Beta значение Attributes.GetValueOrDefault(TEXT("beta"), Beta)
83 Записывает в Gamma значение Attributes.GetValueOrDefault(TEXT("gamma"), Gamma)
84 Возвращает true
```

<a id="sym-284259"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 87 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 87–150

```
89 Объявляет — using namespace UE::NNEHlslShaders::Internal;
91 Вызывает check(InputTensors[0] != nullptr)
92 Вызывает check(OutputTensors[0] != nullptr)
93 Объявляет — FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputTensors[0]->GetBuffer(), TensorDataTypeToPixelFormat(InputTensors[0]->GetDataType())));
94 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OutputTensors[0]->GetBuffer(), TensorDataTypeToPixelFormat(OutputTensors[0]->GetDataType())));
96 Объявляет — int32 NumElements = OutputTensors[0]->GetVolume();
97 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(NumElements, FElementWiseUnaryConstants::NUM_GROUP_THREADS);
100 Объявляет — TElementWiseUnaryCS::FParameters* Params = GraphBuilder.AllocParameters<TElementWiseUnaryCS::FParameters>();
101 Записывает в Params->Input значение InputSRV
102 Записывает в Params->Output значение OutputUAV
103 Записывает в Params->Alpha значение Alpha
104 Записывает в Params->Beta значение Beta
105 Записывает в Params->Gamma значение Gamma
106 Записывает в Params->Num значение NumElements
107 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FElementWiseUnaryConstants::NUM_GROUP_THREADS
109 Объявляет — TElementWiseUnaryCS::FPermutationDomain PermutationVector;
111 Вызывает PermutationVector.Set<TElementWiseUnaryCS::FOperatorType>(OpType)
112 Вызывает PermutationVector.Set<TElementWiseUnaryCS::FAlphaOnGPU>(false)
113 Вызывает PermutationVector.Set<TElementWiseUnaryCS::FBetaOnGPU>(false)
115 Если (OpType == EElementWiseUnaryOperatorType::Clip && Version >= 11 && InputTensors.Num() >= 2)
118   Объявляет — const FTensor& MinTensor = *InputTensors[1];
119   Если (!MinTensor.HasPreparedData())
121     Вызывает PermutationVector.Set<TElementWiseUnaryCS::FAlphaOnGPU>(true)
122     Объявляет — FRDGBufferSRVRef AlphaSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputTensors[1]->GetBuffer(), PF_R32_FLOAT));
123     Записывает в Params->AlphaTensor значение AlphaSRV
127   Если (InputTensors.Num() == 3)
129     Объявляет — const FTensor& MaxTensor = *InputTensors[2];
130     Если (!MaxTensor.HasPreparedData())
132       Вызывает PermutationVector.Set<TElementWiseUnaryCS::FBetaOnGPU>(true)
133       Объявляет — FRDGBufferSRVRef BetaSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputTensors[2]->GetBuffer(), PF_R32_FLOAT));
134       Записывает в Params->BetaTensor значение BetaSRV
139 Объявляет — TShaderMapRef<TElementWiseUnaryCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
141 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorElementWiseUnary, "NNE.Operator.Hlsl.ElementWise.Unary")
143 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.ElementWise.Unary.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284260"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Selu::TElementWiseUnary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 153 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Selu::TElementWiseUnary(int InVersion)
```

AST · строки 153–156

```
154 Инициализирует — : Alpha(1.67326319217681884765625f), Beta(0.0f), Gamma(1.05070102214813232421875f), Version(InVersion)
155 Пустое тело функции.
```

<a id="sym-284261"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Elu::TElementWiseUnary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 158 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Elu::TElementWiseUnary(int InVersion)
```

AST · строки 158–161

```
159 Инициализирует — : Alpha(1.0f), Beta(0.0f), Gamma(0.0f), Version(InVersion)
160 Пустое тело функции.
```

<a id="sym-284262"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::HardSigmoid::TElementWiseUnary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 163 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::HardSigmoid::TElementWiseUnary(int InVersion)
```

AST · строки 163–166

```
164 Инициализирует — : Alpha(0.2f), Beta(0.5f), Gamma(0.0f), Version(InVersion)
165 Пустое тело функции.
```

<a id="sym-284263"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::LeakyRelu::TElementWiseUnary

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 168 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::LeakyRelu::TElementWiseUnary(int InVersion)
```

AST · строки 168–171

```
169 Инициализирует — : Alpha(0.01f), Beta(0.0f), Gamma(0.0f), Version(InVersion)
170 Пустое тело функции.
```

<a id="sym-284264"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Clip::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 173 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TElementWiseUnary::Clip::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 173–181

```
175 Вызывает check(Version >= 11 ? (InputTensorDescs.Num() >= 1 && InputTensorDescs.Num() <= 3) : InputTensorDescs.Num() == 1)
176 Вызывает check(OutputTensorDescs.Num() == 1)
178 Записывает в Alpha значение Attributes.GetValueOrDefault(TEXT("min"), -3.402823e+38f)
179 Записывает в Beta значение Attributes.GetValueOrDefault(TEXT("max"), 3.402823e+38f)
180 Возвращает true
```

<a id="sym-284265"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateElementWiseUnaryOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 184 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateElementWiseUnaryOperator()
```

AST · строки 184–187

```
186 Возвращает new TElementWiseUnary<OpType>(Version)
```

<a id="sym-284266"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 190 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl(int Version,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 190–204

```
192 Объявляет — bool bIsValid = true;
194 Объявляет — FAttributeValidator AttributeValidator;
195 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
197 Объявляет — FInputValidator InputValidator;
198 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
199 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
200 Вызывает InputValidator.AddRequired()
201 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
203 Возвращает bIsValid
```

<a id="sym-284267"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 207 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl(int Version,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 207–223

```
209 Объявляет — bool bIsValid = true;
211 Объявляет — FAttributeValidator AttributeValidator;
212 Вызывает AttributeValidator.AddOptional(TEXT("alpha"), ENNERuntimeRDGDataAttributeDataType::Float)
213 Вызывает AttributeValidator.AddOptional(TEXT("gamma"), ENNERuntimeRDGDataAttributeDataType::Float)
214 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
216 Объявляет — FInputValidator InputValidator;
217 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
218 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
219 Вызывает InputValidator.AddRequired()
220 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
222 Возвращает bIsValid
```

<a id="sym-284268"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 226 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl(int Version,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 226–241

```
228 Объявляет — bool bIsValid = true;
230 Объявляет — FAttributeValidator AttributeValidator;
231 Вызывает AttributeValidator.AddOptional(TEXT("alpha"), ENNERuntimeRDGDataAttributeDataType::Float)
232 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
234 Объявляет — FInputValidator InputValidator;
235 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
236 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
237 Вызывает InputValidator.AddRequired()
238 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
240 Возвращает bIsValid
```

<a id="sym-284269"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 244 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl(int Version,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 244–260

```
246 Объявляет — bool bIsValid = true;
248 Объявляет — FAttributeValidator AttributeValidator;
249 Вызывает AttributeValidator.AddOptional(TEXT("alpha"), ENNERuntimeRDGDataAttributeDataType::Float)
250 Вызывает AttributeValidator.AddOptional(TEXT("beta"), ENNERuntimeRDGDataAttributeDataType::Float)
251 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
253 Объявляет — FInputValidator InputValidator;
254 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
255 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
256 Вызывает InputValidator.AddRequired()
257 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
259 Возвращает bIsValid
```

<a id="sym-284270"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 263 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl(int Version,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 263–278

```
265 Объявляет — bool bIsValid = true;
267 Объявляет — FAttributeValidator AttributeValidator;
268 Вызывает AttributeValidator.AddOptional(TEXT("alpha"), ENNERuntimeRDGDataAttributeDataType::Float)
269 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
271 Объявляет — FInputValidator InputValidator;
272 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
273 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
274 Вызывает InputValidator.AddRequired()
275 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
277 Возвращает bIsValid
```

<a id="sym-284271"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 281 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperatorImpl(int Version,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 281–305

```
283 Объявляет — bool bIsValid = true;
285 Объявляет — FAttributeValidator AttributeValidator;
286 Если (Version < 11)
288   Вызывает AttributeValidator.AddOptional(TEXT("min"), ENNERuntimeRDGDataAttributeDataType::Float)
289   Вызывает AttributeValidator.AddOptional(TEXT("max"), ENNERuntimeRDGDataAttributeDataType::Float)
291 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
293 Объявляет — FInputValidator InputValidator;
294 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
295 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
296 Вызывает InputValidator.AddRequired()
297 Если (Version >= 11)
299   Вызывает InputValidator.AddOptional()
300   Вызывает InputValidator.AddOptional()
302 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
304 Возвращает bIsValid
```

<a id="sym-284272"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 308 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseUnaryOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 308–311

```
310 Возвращает ValidateElementWiseUnaryOperatorImpl<OpType>(Version, AttributeMap, InputTypes, InputShapes)
```

<a id="sym-284273"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseUnaryOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.cpp, строка 313 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseUnaryOperators(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 313–378

```
316 Операция — #define OP(Name, Version) Registry.OpAdd({{TEXT(#Name), TEXT("Onnx")}, Version}, CreateElementWiseUnaryOperator<EElementWiseUnaryOperatorType::Name, Version>, ValidateElementWiseUnaryOperator<EElementWiseUnaryOperatorType::Name, Version>);
317 Вызывает OP(Abs, 6)
318 Вызывает OP(Abs, 13)
319 Вызывает OP(Acos, 7)
320 Вызывает OP(Acosh, 9)
321 Вызывает OP(Asin, 7)
322 Вызывает OP(Asinh, 9)
323 Вызывает OP(Atan, 7)
324 Вызывает OP(Atanh, 9)
326 Вызывает OP(Ceil, 6)
327 Вызывает OP(Ceil, 13)
328 Вызывает OP(Clip, 6)
329 Вызывает OP(Clip, 11)
330 Вызывает OP(Clip, 12)
331 Вызывает OP(Clip, 13)
332 Вызывает OP(Cos, 7)
333 Вызывает OP(Cosh, 9)
334 Вызывает OP(Elu, 6)
335 Вызывает OP(Erf, 9)
336 Вызывает OP(Erf, 13)
337 Вызывает OP(Exp, 6)
338 Вызывает OP(Exp, 13)
339 Вызывает OP(Floor, 6)
340 Вызывает OP(Floor, 13)
341 Вызывает OP(IsInf, 10)
342 Вызывает OP(IsInf, 20)
343 Вызывает OP(IsNan, 9)
344 Вызывает OP(IsNan, 13)
345 Вызывает OP(IsNan, 20)
346 Вызывает OP(HardSigmoid, 6)
347 Вызывает OP(HardSwish, 14)
348 Вызывает OP(LeakyRelu, 6)
349 Вызывает OP(LeakyRelu, 16)
350 Вызывает OP(Log, 6)
351 Вызывает OP(Log, 13)
352 Вызывает OP(Neg, 6)
353 Вызывает OP(Neg, 13)
355 Вызывает OP(Reciprocal, 6)
356 Вызывает OP(Reciprocal, 13)
357 Вызывает OP(Relu, 6)
358 Вызывает OP(Relu, 13)
359 Вызывает OP(Relu, 14)
360 Вызывает OP(Round, 11)
361 Вызывает OP(Selu, 6)
362 Вызывает OP(Sigmoid, 6)
363 Вызывает OP(Sigmoid, 13)
364 Вызывает OP(Sign, 9)
365 Вызывает OP(Sign, 13)
366 Вызывает OP(Sin, 7)
367 Вызывает OP(Sinh, 9)
368 Вызывает OP(Softplus, 1)
369 Вызывает OP(Softsign, 1)
370 Вызывает OP(Sqrt, 6)
371 Вызывает OP(Sqrt, 13)
372 Вызывает OP(Tan, 7)
373 Вызывает OP(Tanh, 6)
374 Вызывает OP(Tanh, 13)
375 Операция — #undef OP
377 Возвращает true
```

<a id="sym-284274"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseUnaryOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseUnary.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseUnaryOperators(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284273)

<a id="sym-284275"></a>

## UE::NNERuntimeRDG::Private::Hlsl::AddOneVariadicOpPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 19 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::AddOneVariadicOpPass(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,const FTensorRDG & OutputTensor,bool OutputAsInput,EElementWiseVariadicOperatorType OpType,float Scale)
```

AST · строки 19–85

```
26 Операция — static_assert(FElementWiseVariadicConstants::MAX_NUM_INPUT == 4, "This algorithm need to be adapted to math the shader.");
27 Вызывает check(InputTensors.Num() <= FElementWiseVariadicConstants::MAX_NUM_INPUT)
28 Вызывает check(InputTensors.Num() > 0)
31 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OutputTensor.GetBuffer(), PF_R32_FLOAT));
32 Объявляет — FRDGBufferSRVRef InputsSRV[FElementWiseVariadicConstants::MAX_NUM_INPUT] = { nullptr, nullptr, nullptr, nullptr };
34 Цикл — for (int32 i = 0; i < InputTensors.Num(); ++i)
36   Вызывает check(InputTensors[i] != nullptr)
37   Записывает в InputsSRV[i] значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputTensors[i]->GetBuffer(), PF_R32_FLOAT))
41 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(OutputTensor.GetVolume(), FElementWiseVariadicConstants::NUM_GROUP_THREADS);
42 Объявляет — TElementWiseVariadicCS::FParameters* Params = GraphBuilder.AllocParameters<TElementWiseVariadicCS::FParameters>();
44 Записывает в Params->Input0 значение InputsSRV[0]
45 Записывает в Params->Input1 значение InputsSRV[1]
46 Записывает в Params->Input2 значение InputsSRV[2]
47 Записывает в Params->Input3 значение InputsSRV[3]
48 Записывает в Params->Output значение OutputUAV
49 Вызывает FillTensorStrideForBroadcastShaderParameters(*InputTensors[0], OutputTensor.GetShape().Rank(), Params->InputTensorInfo, 0)
50 Если (InputTensors.Num() >= 2)
52   Вызывает FillTensorStrideForBroadcastShaderParameters(*InputTensors[1], OutputTensor.GetShape().Rank(), Params->InputTensorInfo, 1)
54 Если (InputTensors.Num() >= 3)
56   Вызывает FillTensorStrideForBroadcastShaderParameters(*InputTensors[2], OutputTensor.GetShape().Rank(), Params->InputTensorInfo, 2)
58 Если (InputTensors.Num() >= 4)
60   Вызывает FillTensorStrideForBroadcastShaderParameters(*InputTensors[3], OutputTensor.GetShape().Rank(), Params->InputTensorInfo, 3)
62 Вызывает FillTensorStrideShaderParameters(OutputTensor, Params->OutputTensorInfo, 0)
63 Записывает в Params->Num значение OutputTensor.GetVolume()
64 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FElementWiseVariadicConstants::NUM_GROUP_THREADS
65 Записывает в Params->Scale значение Scale
68 Объявляет — TElementWiseVariadicCS::FPermutationDomain PermutationVector;
70 Вызывает PermutationVector.Set<TElementWiseVariadicCS::FOperatorType>(OpType)
71 Вызывает PermutationVector.Set<TElementWiseVariadicCS::FApplyScale>(Scale != 1.0f)
72 Вызывает PermutationVector.Set<TElementWiseVariadicCS::FOutputAsInput>(OutputAsInput)
73 Вызывает PermutationVector.Set<TElementWiseVariadicCS::FNumInput>(InputTensors.Num())
74 Вызывает PermutationVector.Set<TElementWiseVariadicCS::FVariadicNumDimensions>(OutputTensor.GetShape().Rank())
77 Объявляет — TShaderMapRef<TElementWiseVariadicCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
78 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.ElementWise.Variadic.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284276"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::TElementWiseVariadic

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 95 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::TElementWiseVariadic()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-284277"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::~TElementWiseVariadic

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 96 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::~TElementWiseVariadic()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284278"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 100 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 100–138

```
102 Вызывает check(InputTensors.Num() > 0)
103 Вызывает check(OutputTensors.Num() == 1)
105 Объявляет — const int32 NumInput = InputTensors.Num();
106 Объявляет — int32 OutputRank = 0;
107 Цикл — for (int32 i = 0; i < NumInput; ++i)
109   Записывает в OutputRank значение FMath::Max(OutputRank, InputTensors[i]->GetShape().Rank())
112 Объявляет — TArray<uint32> OutputShapeData;
114 Вызывает OutputShapeData.SetNumUninitialized(OutputRank)
116 Цикл — for (int32 i = 0; i < OutputRank; ++i)
118   Объявляет — int32 OutputValue = 1;
119   Цикл — for (int32 InputIdx = 0; InputIdx < NumInput; ++InputIdx)
121     Объявляет — int32 InputIndex = InputTensors[InputIdx]->GetShape().Rank() - 1 - i;
122     Объявляет — int32 InputValue = InputIndex >= 0 ? InputTensors[InputIdx]->GetShape().GetData()[InputIndex] : 1;
123     Если (InputValue != OutputValue && InputValue != 1 && OutputValue != 1)
125       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ElementWiseVariadic: Could not compute shape for element wise variadic op, input shapes are not compatible")
126       Возвращает -1
128     Записывает в OutputValue значение FMath::Max(InputValue, OutputValue)
130   Записывает в OutputShapeData[OutputRank - 1 - i] значение OutputValue
133 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
135 Вызывает OutputTensors[0]->SetShape(OutputShape)
137 Возвращает 0
```

<a id="sym-284279"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 140 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 140–145

```
142 Вызывает check(InputTensorDescs.Num() > 0)
143 Вызывает check(OutputTensorDescs.Num() == 1)
144 Возвращает true
```

<a id="sym-284280"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 147 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TElementWiseVariadic::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InInputTensors,TConstArrayView<FTensorRDGRef> InOutputTensors)
```

AST · строки 147–181

```
149 Вызывает check(InInputTensors.Num() > 0)
150 Вызывает check(InOutputTensors.Num() == 1)
151 Вызывает check(InOutputTensors[0] != nullptr)
153 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorElementWiseVariadic, "NNE.Operator.Hlsl.ElementWise.Variadic")
155 Объявляет — FTensorRDGRef PassInputTensors[FElementWiseVariadicConstants::MAX_NUM_INPUT];
156 Цикл — for (int32 InputOffset = 0; InputOffset < InInputTensors.Num(); InputOffset += FElementWiseVariadicConstants::MAX_NUM_INPUT)
158   Объявляет — uint32 NumInputLeftToHandle = InInputTensors.Num() - InputOffset;
159   Объявляет — uint32 NumInputForPass = FMath::Min(FElementWiseVariadicConstants::MAX_NUM_INPUT, NumInputLeftToHandle);
160   Объявляет — bool bIsFirstPass = (InputOffset == 0);
161   Объявляет — bool bIsLastPass = (NumInputLeftToHandle <= FElementWiseVariadicConstants::MAX_NUM_INPUT);
162   Объявляет — float Scale = 1.0f;
164   Цикл — for (uint32 i = 0; i < NumInputForPass; ++i)
166     Вызывает check(InInputTensors[InputOffset + i] != nullptr)
167     Записывает в PassInputTensors[i] значение InInputTensors[InputOffset + i]
170   Если (OpType == EElementWiseVariadicOperatorType::Mean && bIsLastPass)
172     Записывает в Scale значение 1.0f / InInputTensors.Num()
175   Вызывает AddOneVariadicOpPass(GraphBuilder, MakeArrayView(PassInputTensors, NumInputForPass), *InOutputTensors[0], !bIsFirstPass, OpType, Scale)
```

<a id="sym-284281"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseVariadicOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 184 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateElementWiseVariadicOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 184–206

```
186 Объявляет — bool bIsValid = true;
188 Объявляет — FAttributeValidator AttributeValidator;
189 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
191 Если (InputTypes.Num() == 0)
193   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "ElementWiseVariadic: Operator requires at least 1 input")
194   Записывает в bIsValid значение false
196 Цикл — for (int32 i = 0; i < InputTypes.Num(); ++i)
198   Если (InputTypes[i] != ENNETensorDataType::Float)
200     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ElementWiseVariadic: Operator input '%d' of type '%d' is not supported, should be float at the moment.", i, int(InputTypes[i]))
201     Записывает в bIsValid значение false
205 Возвращает bIsValid
```

<a id="sym-284282"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateElementWiseVariadicOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 209 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateElementWiseVariadicOperator()
```

AST · строки 209–212

```
211 Возвращает new TElementWiseVariadic<OpType>()
```

<a id="sym-284283"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseVariadicOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.cpp, строка 214 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseVariadicOperators(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 214–234

```
217 Операция — #define OP(Name, Version) Registry.OpAdd({{TEXT(#Name), TEXT("Onnx")}, Version}, CreateElementWiseVariadicOperator<EElementWiseVariadicOperatorType::Name>);
218 Операция — #define OP_ALL_VERSIONS(Name) \ OP(Name, 6) \ OP(Name, 8) \ OP(Name, 12) \ OP(Name, 13)
223 Вызывает OP_ALL_VERSIONS(Max)
224 Вызывает OP_ALL_VERSIONS(Min)
225 Вызывает OP(Mean, 6)
226 Вызывает OP(Mean, 8)
227 Вызывает OP(Mean, 13)
228 Вызывает OP(Sum, 6)
229 Вызывает OP(Sum, 8)
230 Вызывает OP(Sum, 13)
231 Операция — #undef OP
233 Возвращает true
```

<a id="sym-284284"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseVariadicOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGElementWiseVariadic.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterElementWiseVariadicOperators(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284283)

<a id="sym-284285"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FFlatten::FFlatten

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 21 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FFlatten::FFlatten()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-284286"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FFlatten::~FFlatten

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 22 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FFlatten::~FFlatten()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284287"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FFlatten::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 28 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FFlatten::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 28–53

```
30 Вызывает check(InputTensors.Num() == 1)
31 Вызывает check(OutputTensors.Num() == 1)
33 Объявляет — const FTensor& X = *InputTensors[0];
34 Объявляет — TArray<uint32> OutputShapeData;
35 Объявляет — uint32 InnerDimSize = 1;
37 Цикл — for (int32 i = 0; i < Axis; ++i)
39   Обновляет InnerDimSize операцией *= с X.GetShape().GetData()[i]
41 Вызывает OutputShapeData.Add(InnerDimSize)
42 Вызывает OutputShapeData.Add(X.GetShape().Volume() / InnerDimSize)
44 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
46 Вызывает OutputTensors[0]->SetShape(OutputShape)
47 Если (X.HasPreparedData())
49   Вызывает OutputTensors[0]->SetPreparedData<uint8>(X.GetPreparedData<uint8>())
52 Возвращает 0
```

<a id="sym-284288"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FFlatten::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 55 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FFlatten::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 55–74

```
57 Вызывает check(InputTensorDescs.Num() == 1)
58 Вызывает check(OutputTensorDescs.Num() == 1)
60 Объявляет — int32 InputRank = InputTensorDescs[0].GetShape().Rank();
61 Записывает в Axis значение Attributes.GetValueOrDefault<int32>(TEXT("axis"), 1)
63 Если (Axis > InputRank || Axis < -InputRank)
65   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Flatten: 'Axis' attribute should be in the range [-r,r] with r being the rank of the input (name: %ls) however axis is %d while rank is %d.", *InputTensorDescs[0].GetName(), Axis, InputRank)
66   Возвращает false
68 Если (Axis < 0)
70   Записывает в Axis значение InputRank + Axis
73 Возвращает true
```

<a id="sym-284289"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FFlatten::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 76 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FFlatten::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 76–89

```
78 Вызывает check(InputTensors.Num() == 1)
79 Вызывает check(OutputTensors.Num() == 1)
80 Вызывает check(InputTensors[0] != nullptr)
81 Вызывает check(OutputTensors[0] != nullptr)
83 Объявляет — const FTensorRDG& Data = *InputTensors[0];
84 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
86 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorFlatten, "NNE.Operator.Hlsl.Flatten")
88 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Data.GetBuffer())
```

<a id="sym-284290"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateFlattenOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 92 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateFlattenOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputFlattens)
```

AST · строки 92–117

```
94 Объявляет — bool bIsValid = true;
96 Объявляет — FAttributeValidator AttributeValidator;
97 Вызывает AttributeValidator.AddOptional(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
98 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
100 Объявляет — FInputValidator InputValidator;
101 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
102 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
103 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
104 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
105 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
106 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
107 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
108 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
109 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
110 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
111 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
112 Вызывает InputValidator.AddRequired()
114 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
116 Возвращает bIsValid
```

<a id="sym-284291"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateFlattenOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 119 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateFlattenOperator()
```

AST · строки 119–122

```
121 Возвращает new FFlatten()
```

<a id="sym-284292"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterFlattenOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.cpp, строка 124 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterFlattenOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 124–132

```
127 Вызывает Registry.OpAdd({{TEXT("Flatten"), TEXT("Onnx")}, 1}, CreateFlattenOperator, ValidateFlattenOperator)
128 Вызывает Registry.OpAdd({{TEXT("Flatten"), TEXT("Onnx")}, 9}, CreateFlattenOperator, ValidateFlattenOperator)
129 Вызывает Registry.OpAdd({{TEXT("Flatten"), TEXT("Onnx")}, 11}, CreateFlattenOperator, ValidateFlattenOperator)
130 Вызывает Registry.OpAdd({{TEXT("Flatten"), TEXT("Onnx")}, 13}, CreateFlattenOperator, ValidateFlattenOperator)
131 Возвращает true
```

<a id="sym-284293"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterFlattenOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGFlatten.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterFlattenOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284292)

<a id="sym-284294"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGather::FGather

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 25 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FGather::FGather()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284295"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGather::~FGather

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 26 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FGather::~FGather()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284296"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGather::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 34 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FGather::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST с фрагментами · строки 34–71

```
36 Вызывает check(InputTensors.Num() == 2)
37 Вызывает check(OutputTensors.Num() == 1)
39 Объявляет — const FTensor& DataTensor = *InputTensors[0];
40 Объявляет — const FTensor& IndicesTensor = *InputTensors[1];
41 Объявляет — const NNE::FTensorShape& DataShape = DataTensor.GetShape();
42 Объявляет — const NNE::FTensorShape& IndicesShape = IndicesTensor.GetShape();
44 Объявляет — const int32 OutputRank = IndicesShape.Rank() + DataShape.Rank() - 1;
46 Объявляет — TArray<uint32> OutputShapeData;
47 Вызывает OutputShapeData.Reserve(OutputRank)
49 Объявляет — int32 DataRankIdx = 0;
50 Цикл с условием — while (DataRankIdx < Axis)
52   Вызывает OutputShapeData.Add(DataShape.GetData()[DataRankIdx++])
55 Вызывает OutputShapeData.Append(IndicesShape.GetData())
56 Операция — DataRankIdx++
58 Цикл с условием — while (DataRankIdx < DataShape.Rank())
60   Вызывает OutputShapeData.Add(DataShape.GetData()[DataRankIdx++])
63 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
64 Вызывает check(OutputShape.Rank() == OutputRank)
66 Вызывает OutputTensors[0]->SetShape(OutputShape)
68 Вызывает CPUHelper::Gather::Apply(DataTensor, IndicesTensor, Axis, *OutputTensors[0])
70 Возвращает 0
```

<a id="sym-284297"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGather::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 73 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FGather::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST с фрагментами · строки 73–96

```
75 Вызывает check(InputTensorDescs.Num() == 2)
76 Вызывает check(OutputTensorDescs.Num() == 1)
78 Объявляет — const NNE::FTensorDesc& Data = InputTensorDescs[0];
79 Объявляет — const NNE::FTensorDesc& Indices = InputTensorDescs[1];
80 Объявляет — const NNE::FTensorDesc& Output = OutputTensorDescs[0];
82 Записывает в Axis значение Attributes.GetValueOrDefault(TEXT("axis"), Axis)
83 Если (Axis >= Data.GetShape().Rank())
85   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gather: Axis attribute should be inferior to first input rank")
86   Возвращает false
88 Если (Axis < -Data.GetShape().Rank())
90   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gather: Axis attribute should be superior or equal to minus the first input rank")
91   Возвращает false
93 Записывает в Axis значение Axis >= 0 ? Axis : Data.GetShape().Rank() + Axis
95 Возвращает true
```

<a id="sym-284298"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGather::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 98 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FGather::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST с фрагментами · строки 98–140

```
100 Объявляет — using namespace UE::NNEHlslShaders::Internal;
102 Вызывает check(InputTensors.Num() == 2)
103 Вызывает check(OutputTensors.Num() == 1)
104 Вызывает check(InputTensors[0] != nullptr)
105 Вызывает check(InputTensors[1] != nullptr)
106 Вызывает check(OutputTensors[0] != nullptr)
107 Вызывает check(OutputTensors[0]->GetShape().Rank() <= FGatherConstants::MAX_NUM_DIMENSIONS)
108 Вызывает check(InputTensors[0]->GetShape().Rank() > 0)
109 Вызывает check(InputTensors[1]->GetShape().Rank() + (InputTensors[0]->GetShape().Rank() - 1) <= FGatherConstants::MAX_NUM_DIMENSIONS)
111 Объявляет — const FTensorRDG& Data = *InputTensors[0];
112 Объявляет — const FTensorRDG& Indices = *InputTensors[1];
113 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
116 Объявляет — TGatherCS::FParameters* Parameters = GraphBuilder.AllocParameters<TGatherCS::FParameters>();
117 Вызывает TGatherCS::FillInParameters(Axis, Data.GetShape(), Indices.GetShape(), *Parameters)
118 Записывает в Parameters->Data значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Data.GetBuffer(), PF_R32_FLOAT))
121 Записывает в Parameters->Indices значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Indices.GetBuffer(), PF_R32_FLOAT))
122 Записывает в Parameters->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
124 Объявляет — TGatherCS::FPermutationDomain PermutationVector;
125 Вызывает PermutationVector.Set<TGatherCS::FGatherNumOutputDimensions>(Output.GetShape().Rank())
126 Вызывает PermutationVector.Set<TGatherCS::FGather64BitIndices>(Indices.GetDataType() == ENNETensorDataType::Int64)
127 Объявляет — TShaderMapRef<TGatherCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
129 Объявляет — FIntVector ThreadGroupCount = TGatherCS::GetGroupCount(*Parameters);
131 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorGather, "NNE.Operator.Hlsl.Gather")
133 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Gather.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Parameters, ThreadGroupCount)
```

<a id="sym-284299"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateGatherOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 143 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateGatherOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 143–183

```
145 Объявляет — bool bIsValid = true;
147 Объявляет — FAttributeValidator AttributeValidator;
148 Вызывает AttributeValidator.AddOptional(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
149 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
151 Объявляет — FInputValidator InputValidator;
152 Вызывает InputValidator.SetTemplateCount(2)
154 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float, 0)
155 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, 0)
156 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, 0)
157 Вызывает InputValidator.AddRequired(0)
159 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, 1)
160 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, 1)
161 Вызывает InputValidator.AddRequired(1)
162 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
164 Если (!bIsValid)
166   Возвращает false
169 Если (InputShapes[0].Rank() < 1)
171   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gather: input tensor must have rank >= 1.")
172   Возвращает false
175 Объявляет — const int32 OutputRank = InputShapes[1].Rank() + (InputShapes[0].Rank() - 1);
176 Если (OutputRank > NNEHlslShaders::Internal::FGatherConstants::MAX_NUM_DIMENSIONS)
178   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gather: output tensor has rank %d higher than maximum supported: %d.", OutputRank, NNEHlslShaders::Internal::FGatherConstants::MAX_NUM_DIMENSIONS)
179   Возвращает false
182 Возвращает true
```

<a id="sym-284300"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateGatherOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 185 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateGatherOperator()
```

AST · строки 185–188

```
187 Возвращает new FGather<float, int32>()
```

<a id="sym-284301"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.cpp, строка 190 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 190–197

```
193 Вызывает Registry.OpAdd({{TEXT("Gather"), TEXT("Onnx")}, 1}, CreateGatherOperator, ValidateGatherOperator)
194 Вызывает Registry.OpAdd({{TEXT("Gather"), TEXT("Onnx")}, 11}, CreateGatherOperator, ValidateGatherOperator)
195 Вызывает Registry.OpAdd({{TEXT("Gather"), TEXT("Onnx")}, 13}, CreateGatherOperator, ValidateGatherOperator)
196 Возвращает true
```

<a id="sym-284302"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGather.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284301)

<a id="sym-284303"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::FGatherElements

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 24 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::FGatherElements()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-284304"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::~FGatherElements

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 25 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::~FGatherElements()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284305"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 31 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 31–39

```
33 Вызывает check(InputTensors.Num() == 2)
34 Вызывает check(OutputTensors.Num() == 1)
36 Вызывает OutputTensors[0]->SetShape(InputTensors[1]->GetShape())
38 Возвращает 0
```

<a id="sym-284306"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 41 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 41–61

```
43 Объявляет — using namespace UE::NNEHlslShaders::Internal;
45 Вызывает check(InputTensorDescs.Num() == 2)
46 Вызывает check(OutputTensorDescs.Num() == 1)
48 Записывает в Rank значение InputTensorDescs[0].GetShape().Rank()
49 Записывает в Axis значение Attributes.GetValueOrDefault<int32>(TEXT("axis"), 0)
50 Если (Axis < -Rank || Axis >= Rank)
52   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "GatherElement: 'axis' attribute needs to be in the range [-Rank, Rank - 1], but it is %i with a rank of %i.", Axis, Rank)
53   Возвращает false
55 Если (Axis < 0)
57   Обновляет Axis операцией += с Rank
60 Возвращает true
```

<a id="sym-284307"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 63 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FGatherElements::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 63–122

```
65 Объявляет — using namespace UE::NNEHlslShaders::Internal;
67 Вызывает check(InputTensors.Num() == 2)
68 Вызывает check(OutputTensors.Num() == 1)
69 Вызывает check(InputTensors[0] != nullptr)
70 Вызывает check(InputTensors[1] != nullptr)
71 Вызывает check(OutputTensors[0] != nullptr)
72 Объявляет — const FTensorRDG& Input = *InputTensors[0];
73 Объявляет — const FTensorRDG& Indices = *InputTensors[1];
74 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
76 Объявляет — FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
79 Объявляет — FRDGBufferSRVRef IndicesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Indices.GetBuffer(), PF_R32_SINT));
80 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
82 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FGatherElementsConstants::NUM_GROUP_THREADS);
85 Объявляет — FGatherElementsCS::FParameters* Params = GraphBuilder.AllocParameters<FGatherElementsCS::FParameters>();
86 Записывает в Params->Input значение InputSRV
87 Записывает в Params->Indices значение IndicesSRV
88 Записывает в Params->Output значение OutputUAV
89 Записывает в Params->Axis значение Axis
90 Записывает в Params->OutputSize значение Output.GetVolume()
91 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FGatherElementsConstants::NUM_GROUP_THREADS
93 Объявляет — TConstArrayView<uint32> InputShape = Input.GetShape().GetData();
94 Объявляет — TConstArrayView<uint32> OutputShape = Output.GetShape().GetData();
95 Объявляет — int32 InputStride = 1;
96 Объявляет — int32 OutputStride = 1;
97 Цикл — for (int i = Rank - 1; i >= 0; --i)
99   Записывает в Params->OneDivOutputStrides[i].X значение 1.0 / (float)OutputStride
100   Записывает в Params->Input_OutputStrides[i].X значение InputStride
101   Записывает в Params->Input_OutputStrides[i].Y значение OutputStride
102   Обновляет OutputStride операцией *= с OutputShape[i]
103   Обновляет InputStride операцией *= с InputShape[i]
105 Записывает в Params->AxisSize значение InputShape[Axis]
107 Объявляет — FGatherElementsCS::FPermutationDomain PermutationVector;
108 Вызывает PermutationVector.Set<FGatherElementsCS::FGatherElementsDimensions>(Rank)
109 Вызывает PermutationVector.Set<FGatherElementsCS::FGatherElements64BitIndices>(Indices.GetDataType() == ENNETensorDataType::Int64)
111 Объявляет — TShaderMapRef<FGatherElementsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
113 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorGatherElements, "NNE.Operator.Hlsl.GatherElements")
115 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.GatherElements.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284308"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateGatherElementsOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 126 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateGatherElementsOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 126–144

```
128 Объявляет — bool bIsValid = true;
130 Объявляет — FAttributeValidator AttributeValidator;
131 Вызывает AttributeValidator.AddOptional(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
132 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
134 Объявляет — FInputValidator InputValidator;
135 Вызывает InputValidator.SetTemplateCount(2)
136 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
137 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /*TemplateIdx*/ 1)
138 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, /*TemplateIdx*/ 1)
139 Вызывает InputValidator.AddRequired()
140 Вызывает InputValidator.AddRequired(1)
141 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
143 Возвращает bIsValid
```

<a id="sym-284309"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateGatherElementsOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 147 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateGatherElementsOperator()
```

AST · строки 147–150

```
149 Возвращает new FGatherElements<Version>()
```

<a id="sym-284310"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherElementsOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.cpp, строка 152 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherElementsOperator(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 152–163

```
155 Операция — #define OP(Version) \ Registry.OpAdd({{TEXT("GatherElements"), TEXT("Onnx")}, Version}, CreateGatherElementsOperator<Version>, ValidateGatherElementsOperator<Version>);
158 Вызывает OP(11)
159 Вызывает OP(13)
161 Операция — #undef OP
162 Возвращает true
```

<a id="sym-284311"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherElementsOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGatherElements.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGatherElementsOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284310)

<a id="sym-284312"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TGemm::TGemm

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 23 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TGemm::TGemm()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-284313"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TGemm::~TGemm

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 24 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TGemm::~TGemm()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284314"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TGemm::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 35 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TGemm::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 35–58

```
37 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
38 Вызывает check(OutputTensors.Num() == 1)
40 Объявляет — const NNE::FTensorShape& InputA = InputTensors[0]->GetShape();
41 Объявляет — const NNE::FTensorShape& InputB = InputTensors[1]->GetShape();
42 Если (InputA.Rank() != 2 || InputB.Rank() != 2)
44   Возвращает -1
47 Объявляет — uint32 M = InputTransA != 0 ? InputA.GetData()[1] : InputA.GetData()[0];
48 Объявляет — uint32 N = InputTransB != 0 ? InputB.GetData()[0] : InputB.GetData()[1];
49 Объявляет — TArray<uint32> OutputShapeData;
51 Вызывает OutputShapeData.Emplace(M)
52 Вызывает OutputShapeData.Emplace(N)
54 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
56 Вызывает OutputTensors[0]->SetShape(OutputShape)
57 Возвращает 0
```

<a id="sym-284315"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TGemm::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 60 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TGemm::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 60–94

```
62 Вызывает check(InputTensorDescs.Num() >= 2 && InputTensorDescs.Num() <= 3)
63 Вызывает check(OutputTensorDescs.Num() == 1)
65 Объявляет — const NNE::FTensorDesc& InputA = InputTensorDescs[0];
66 Объявляет — const NNE::FTensorDesc& InputB = InputTensorDescs[1];
68 Если (InputA.GetShape().Rank() != 2)
70   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gemm: First input should be of rank 2")
71   Возвращает false
73 Если (InputB.GetShape().Rank() != 2)
75   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gemm: Second input should be of rank 2")
76   Возвращает false
78 Если (InputTensorDescs.Num() == 3)
80   Объявляет — const NNE::FTensorDesc& InputC = InputTensorDescs[2];
81   Если (InputC.GetShape().Rank() > 2)
83     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Gemm: Third input should be of rank 2 or less")
84     Возвращает false
88 Записывает в InputAlpha значение Attributes.GetValueOrDefault(TEXT("alpha"), InputAlpha)
89 Записывает в InputBeta значение Attributes.GetValueOrDefault(TEXT("beta"), InputBeta)
90 Записывает в InputTransA значение Attributes.GetValueOrDefault(TEXT("transA"), InputTransA)
91 Записывает в InputTransB значение Attributes.GetValueOrDefault(TEXT("transB"), InputTransB)
93 Возвращает true
```

<a id="sym-284316"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TGemm::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 96 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TGemm::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 96–162

```
98 Объявляет — using namespace UE::NNEHlslShaders::Internal;
100 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
101 Вызывает check(OutputTensors.Num() == 1)
102 Вызывает check(InputTensors[0] != nullptr)
103 Вызывает check(InputTensors[1] != nullptr)
104 Вызывает check(OutputTensors[0] != nullptr)
106 Объявляет — const EGemmAlgorithm Algorithm = EGemmAlgorithm::Simple32x32;
107 Объявляет — const FTensorRDG& InputA = *InputTensors[0];
108 Объявляет — const FTensorRDG& InputB = *InputTensors[1];
109 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
110 Объявляет — const FTensorRDG* InputC = nullptr;
111 Объявляет — float CConstantScalar = 0.0f;
112 Объявляет — EGemmCScalar CScalarMode = EGemmCScalar::MAX;
114 Если (InputTensors.Num() == 3)
116   Вызывает check(InputTensors[2] != nullptr)
117   Если (InputTensors[2]->HasPreparedData() && InputTensors[2]->GetVolume() == 1)
119     Записывает в CConstantScalar значение InputTensors[2]->GetPreparedData<float>()[0]
120     Записывает в CScalarMode значение EGemmCScalar::Yes
122   Иначе
124     Записывает в InputC значение InputTensors[2]
125     Записывает в CScalarMode значение EGemmCScalar::No
128 Иначе
130   Записывает в CScalarMode значение EGemmCScalar::NoBias
132 Вызывает check(CScalarMode != EGemmCScalar::MAX)
135 Объявляет — const NNE::FTensorShape* InputCShape = InputC != nullptr ? &InputC->GetShape() : nullptr;
136 Объявляет — TGemmCS::FParameters* Parameters = GraphBuilder.AllocParameters<TGemmCS::FParameters>();
137 Вызывает TGemmCS::FillInParameters(InputAlpha, InputBeta, InputTransA, InputTransB, InputA.GetShape(), InputB.GetShape(), InputCShape, CConstantScalar, *Parameters)
138 Записывает в Parameters->A значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputA.GetBuffer(), PF_R32_FLOAT))
139 Записывает в Parameters->B значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputB.GetBuffer(), PF_R32_FLOAT))
140 Если (InputC != nullptr)
141   Записывает в Parameters->C значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputC->GetBuffer(), PF_R32_FLOAT))
143 Записывает в Parameters->Y значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
145 Объявляет — TGemmCS::FPermutationDomain PermutationVector;
146 Вызывает PermutationVector.Set<TGemmCS::FGemmCScalar>(CScalarMode)
147 Вызывает PermutationVector.Set<TGemmCS::FGemmAlgorithm>(Algorithm)
148 Вызывает PermutationVector.Set<TGemmCS::FGemmNumStackDimensions>(0)
149 Объявляет — TShaderMapRef<TGemmCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
151 Объявляет — FIntVector ThreadGroupCount = TGemmCS::GetGroupCount(*Parameters, Algorithm, 0);
153 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorGemm, "NNE.Operator.Hlsl.Gemm")
155 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Parameters, ThreadGroupCount)
```

<a id="sym-284317"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateGemmOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 165 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateGemmOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 165–186

```
167 Объявляет — bool bIsValid = true;
171 Объявляет — FAttributeValidator AttributeValidator;
172 Вызывает AttributeValidator.AddOptional(TEXT("alpha"), ENNERuntimeRDGDataAttributeDataType::Float)
173 Вызывает AttributeValidator.AddOptional(TEXT("beta"), ENNERuntimeRDGDataAttributeDataType::Float)
174 Вызывает AttributeValidator.AddOptional(TEXT("transA"), ENNERuntimeRDGDataAttributeDataType::Int32)
175 Вызывает AttributeValidator.AddOptional(TEXT("transB"), ENNERuntimeRDGDataAttributeDataType::Int32)
176 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
178 Объявляет — FInputValidator InputValidator;
179 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
180 Вызывает InputValidator.AddRequired()
181 Вызывает InputValidator.AddRequired()
182 Вызывает InputValidator.AddOptional()
183 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
185 Возвращает bIsValid
```

<a id="sym-284318"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateGemmOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 188 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateGemmOperator()
```

AST · строки 188–191

```
190 Возвращает new TGemm()
```

<a id="sym-284319"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGemmOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.cpp, строка 193 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGemmOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 193–201

```
196 Вызывает Registry.OpAdd({{TEXT("Gemm"), TEXT("Onnx")}, 7}, CreateGemmOperator, ValidateGemmOperator)
197 Вызывает Registry.OpAdd({{TEXT("Gemm"), TEXT("Onnx")}, 9}, CreateGemmOperator, ValidateGemmOperator)
198 Вызывает Registry.OpAdd({{TEXT("Gemm"), TEXT("Onnx")}, 11}, CreateGemmOperator, ValidateGemmOperator)
199 Вызывает Registry.OpAdd({{TEXT("Gemm"), TEXT("Onnx")}, 13}, CreateGemmOperator, ValidateGemmOperator)
200 Возвращает true
```

<a id="sym-284320"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGemmOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGemm.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGemmOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284319)

<a id="sym-284321"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::FGlobalPool

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 24 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::FGlobalPool(UE::NNEHlslShaders::Internal::EReduceOperatorType InReduceOperatorType)
```

AST · строки 24–24

```
24 Инициализирует — :ReduceOperatorType(InReduceOperatorType)
24 Пустое тело функции.
```

<a id="sym-284322"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::~FGlobalPool

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 25 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::~FGlobalPool()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284323"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 34 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 34–53

```
36 Вызывает check(InputTensors.Num() == 1)
37 Вызывает check(OutputTensors.Num() == 1)
39 Объявляет — const NNE::FTensorShape& InputShape = InputTensors[0]->GetShape();
40 Объявляет — const int32 InputRank = InputShape.Rank();
42 Вызывает check(InputRank > FirstReducedDimension)
44 Объявляет — TArray<uint32, TInlineAllocator<NNE::FTensorShape::MaxRank>> OutputShape(InputShape.GetData());
46 Цикл — for (int32 Axis = FirstReducedDimension; Axis < InputRank; ++Axis)
48   Записывает в OutputShape[Axis] значение 1
50 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::Make(OutputShape))
52 Возвращает 0
```

<a id="sym-284324"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 55 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 55–75

```
57 Вызывает check(InputTensorDescs.Num() == 1)
58 Вызывает check(OutputTensorDescs.Num() == 1)
60 Если (InputTensorDescs[0].GetShape().Rank() != OutputTensorDescs[0].GetShape().Rank())
62   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "GlobalPool: Operators requires the output to have the same rank as the input.")
63   Возвращает false
66 Объявляет — const int32 InputRank = InputTensorDescs[0].GetShape().Rank();
68 Если (InputRank <= FirstReducedDimension)
70   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "GlobalPool: Operators requires input tensor to be at least 3-D (but got rank %d)", InputRank)
71   Возвращает false
74 Возвращает true
```

<a id="sym-284325"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 77 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FGlobalPool::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 77–97

```
79 Объявляет — using namespace UE::NNEHlslShaders::Internal;
81 Вызывает check(InputTensors.Num() == 1)
82 Вызывает check(OutputTensors.Num() == 1)
83 Вызывает check(InputTensors[0] != FTensorRDGRef{})
84 Вызывает check(OutputTensors[0] != FTensorRDGRef{})
86 Объявляет — const FTensorRDG& Input = *InputTensors[0];
87 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
89 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorGlobalPool, "NNE.Operator.Hlsl.GlobalPool")
91 Объявляет — TReduceCS::FParameters* Parameters = GraphBuilder.AllocParameters<TReduceCS::FParameters>();
92 Вызывает TReduceCS::FillInParameters(Input.GetShape().GetData(), FirstReducedDimension, Parameters)
93 Обновляет Parameters->AxisSize операцией *= с Parameters->NumElemAfterAxis
94 Записывает в Parameters->NumElemAfterAxis значение 1
96 Вызывает TReduceCS::EnqueueRDG(GraphBuilder, Parameters, Input.GetBuffer(), Output.GetBuffer(), ReduceOperatorType)
```

<a id="sym-284326"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateGlobalPoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 100 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateGlobalPoolOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 100–115

```
102 Объявляет — bool bIsValid = true;
106 Объявляет — FAttributeValidator AttributeValidator;
107 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
109 Объявляет — FInputValidator InputValidator;
110 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
111 Вызывает InputValidator.AddRequired()
112 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
114 Возвращает bIsValid
```

<a id="sym-284327"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateGlobalPoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 118 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateGlobalPoolOperator()
```

AST · строки 118–121

```
120 Возвращает new FGlobalPool(ReduceOperatorType)
```

<a id="sym-284328"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGlobalPoolOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.cpp, строка 123 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGlobalPoolOperators(FOperatorRegistryHlsl & Registry)
```

AST · строки 123–128

```
125 Вызывает Registry.OpAdd({{TEXT("GlobalAveragePool"), TEXT("Onnx")}, 1}, CreateGlobalPoolOperator<UE::NNEHlslShaders::Internal::EReduceOperatorType::Average>, ValidateGlobalPoolOperator)
126 Вызывает Registry.OpAdd({{TEXT("GlobalMaxPool"), TEXT("Onnx")}, 1}, CreateGlobalPoolOperator<UE::NNEHlslShaders::Internal::EReduceOperatorType::Max>, ValidateGlobalPoolOperator)
127 Возвращает true
```

<a id="sym-284329"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterGlobalPoolOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGGlobalPool.h, строка 9 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterGlobalPoolOperators(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284328)

<a id="sym-284330"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FIdentity::FIdentity

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 19 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FIdentity::FIdentity()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-284331"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FIdentity::~FIdentity

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 20 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FIdentity::~FIdentity()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284332"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FIdentity::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 24 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FIdentity::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 24–38

```
26 Вызывает check(InputTensors.Num() == 1)
27 Вызывает check(OutputTensors.Num() == 1)
29 Объявляет — const FTensor& X = *InputTensors[0];
31 Вызывает OutputTensors[0]->SetShape(X.GetShape())
32 Если (X.HasPreparedData())
34   Вызывает OutputTensors[0]->SetPreparedData<uint8>(X.GetPreparedData<uint8>())
37 Возвращает 0
```

<a id="sym-284333"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FIdentity::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 40 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FIdentity::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 40–46

```
42 Вызывает check(InputTensorDescs.Num() == 1)
43 Вызывает check(OutputTensorDescs.Num() == 1)
45 Возвращает true
```

<a id="sym-284334"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FIdentity::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 48 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FIdentity::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 48–61

```
50 Вызывает check(InputTensors.Num() == 1)
51 Вызывает check(OutputTensors.Num() == 1)
52 Вызывает check(InputTensors[0] != nullptr)
53 Вызывает check(OutputTensors[0] != nullptr)
55 Объявляет — const FTensorRDG& Data = *InputTensors[0];
56 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
58 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorIdentity, "NNE.Operator.Hlsl.Identity")
60 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Data.GetBuffer())
```

<a id="sym-284335"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateIdentityOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 64 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateIdentityOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputIdentitys)
```

AST · строки 64–88

```
66 Объявляет — bool bIsValid = true;
68 Объявляет — FAttributeValidator AttributeValidator;
69 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
71 Объявляет — FInputValidator InputValidator;
72 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
73 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
74 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
75 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
76 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
77 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
78 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
79 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
80 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
81 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
82 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
83 Вызывает InputValidator.AddRequired()
85 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
87 Возвращает bIsValid
```

<a id="sym-284336"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateIdentityOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 90 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateIdentityOperator()
```

AST · строки 90–93

```
92 Возвращает new FIdentity()
```

<a id="sym-284337"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterIdentityOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.cpp, строка 95 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterIdentityOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 95–104

```
98 Вызывает Registry.OpAdd({{TEXT("Identity"), TEXT("Onnx")}, 1}, CreateIdentityOperator, ValidateIdentityOperator)
99 Вызывает Registry.OpAdd({{TEXT("Identity"), TEXT("Onnx")}, 13}, CreateIdentityOperator, ValidateIdentityOperator)
100 Вызывает Registry.OpAdd({{TEXT("Identity"), TEXT("Onnx")}, 14}, CreateIdentityOperator, ValidateIdentityOperator)
101 Вызывает Registry.OpAdd({{TEXT("Identity"), TEXT("Onnx")}, 16}, CreateIdentityOperator, ValidateIdentityOperator)
102 Вызывает Registry.OpAdd({{TEXT("Identity"), TEXT("Onnx")}, 19}, CreateIdentityOperator, ValidateIdentityOperator)
103 Возвращает true
```

<a id="sym-284338"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterIdentityOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGIdentity.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterIdentityOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284337)

<a id="sym-284339"></a>

## __anon35434e700111::ValidateInput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 15 · function

```
int __anon35434e700111::ValidateInput(const UE::NNE::FTensorShape & Input,const UE::NNE::FTensorShape & Scale,const UE::NNE::FTensorShape & Bias)
```

AST · строки 15–40

```
17 Если (Scale.Rank() != 1)
19   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "InstanceNormalization: Input scale should be of rank 1: %d", Scale.Rank())
20   Возвращает -1
22 Если (Scale.GetData()[0] != Input.GetData()[1])
24   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "InstanceNormalization: Input scale size should be equal to channel count: %d vs %d", Scale.GetData()[0], Input.GetData()[1])
25   Возвращает -1
28 Если (Bias.Rank() != 1)
30   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "InstanceNormalization: Input B should be of rank 1: %d", Bias.Rank())
31   Возвращает -1
33 Если (Bias.GetData()[0] != Input.GetData()[1])
35   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "InstanceNormalization: Input B size should be equal to channel count: : %d vs %d", Bias.GetData()[0], Input.GetData()[1])
36   Возвращает -1
39 Возвращает 0
```

<a id="sym-284340"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::TInstanceNormalization

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 55 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::TInstanceNormalization()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-284341"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::~TInstanceNormalization

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 56 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::~TInstanceNormalization()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284342"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 64 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 64–78

```
66 Вызывает check(InputTensors.Num() == 3)
67 Вызывает check(OutputTensors.Num() == 1)
68 Вызывает check(InputTensors[0]->GetShape().Rank() > 2)
70 Если (const int Res = ValidateInput(InputTensors[0]->GetShape(), InputTensors[1]->GetShape(), InputTensors[2]->GetShape()); Res < 0)
72   Возвращает Res
75 Вызывает OutputTensors[0]->SetShape(InputTensors[0]->GetShape())
77 Возвращает 0
```

<a id="sym-284343"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 80 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 80–104

```
82 Объявляет — using namespace UE::NNEHlslShaders::Internal;
84 Вызывает check(InputTensorDescs.Num() == 3)
85 Вызывает check(OutputTensorDescs.Num() == 1)
87 Записывает в Epsilon значение Attributes.GetValueOrDefault<float>(TEXT("epsilon"), 1e-5f)
89 Объявляет — const int32 InputRank = InputTensorDescs[0].GetShape().Rank();
91 Если (InputRank < 3)
93   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "InstanceNormalization input data should be at least of rank 3 but got: %d", InputRank)
94   Возвращает false
97 Если (InputRank != OutputTensorDescs[0].GetShape().Rank())
99   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "InstanceNormalization requires the output to have the same rank as the input.")
100   Возвращает false
103 Возвращает true
```

<a id="sym-284344"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 106 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TInstanceNormalization::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 106–165

```
108 Объявляет — using namespace UE::NNEHlslShaders::Internal;
110 Вызывает check(InputTensors.Num() == 3)
111 Вызывает check(OutputTensors.Num() == 1)
112 Вызывает check(InputTensors[0] != nullptr)
113 Вызывает check(InputTensors[1] != nullptr)
114 Вызывает check(InputTensors[2] != nullptr)
115 Вызывает check(OutputTensors[0] != nullptr)
117 Объявляет — const FTensorRDG& Input = *InputTensors[0];
118 Объявляет — const FTensorRDG& Scale = *InputTensors[1];
119 Объявляет — const FTensorRDG& Bias = *InputTensors[2];
120 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
121 Объявляет — const NNE::FTensorShape& InputShape = Input.GetShape();
122 Объявляет — constexpr int32 ReductionAxis = 2;
123 Вызывает check(InputShape.Rank() >= ReductionAxis)
125 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorInstanceNormalization, "NNE.Operator.Hlsl.InstanceNormalization")
128 Объявляет — TReduceCS::FParameters* ReduceParameters = GraphBuilder.AllocParameters<TReduceCS::FParameters>();
129 Вызывает TReduceCS::FillInParameters(InputShape.GetData(), ReductionAxis, ReduceParameters)
130 Обновляет ReduceParameters->AxisSize операцией *= с ReduceParameters->NumElemAfterAxis
131 Записывает в ReduceParameters->NumElemAfterAxis значение 1
132 Записывает в ReduceParameters->Epsilon значение Epsilon
133 Объявляет — const FRDGBufferDesc InstNormTempBufferDesc = FRDGBufferDesc::CreateBufferDesc(Output.GetElementByteSize(), ReduceParameters->NumElemBeforeAxis);
135 Объявляет — FRDGBufferRef MeanBuffer = GraphBuilder.CreateBuffer(InstNormTempBufferDesc, TEXT("NNE.Operator.Hlsl.InstanceNormalization.TempMeanBuffer"), ERDGBufferFlags::None);
136 Объявляет — FRDGBufferRef InvStdDevBuffer = GraphBuilder.CreateBuffer(InstNormTempBufferDesc, TEXT("NNE.Operator.Hlsl.InstanceNormalization.TempInvStdDevBuffer"), ERDGBufferFlags::None);
138 Вызывает TReduceCS::EnqueueRDG(GraphBuilder, ReduceParameters, Input.GetBuffer(), MeanBuffer, EReduceOperatorType::AverageInvStdDev, InvStdDevBuffer)
141 Объявляет — const int32 NumElements = Input.GetVolume();
142 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(NumElements, FInstanceNormalizationConstants::NUM_GROUP_THREADS);
144 Объявляет — TInstanceNormalizationCS::FParameters* InstNormParameters = GraphBuilder.AllocParameters<TInstanceNormalizationCS::FParameters>();
145 Записывает в InstNormParameters->InstanceSize значение ReduceParameters->AxisSize
146 Записывает в InstNormParameters->ChannelSize значение InputShape.GetData()[1]
147 Записывает в InstNormParameters->Num значение NumElements
148 Записывает в InstNormParameters->ThreadCountX значение ThreadGroupCount.X * FInstanceNormalizationConstants::NUM_GROUP_THREADS
149 Записывает в InstNormParameters->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT))
150 Записывает в InstNormParameters->InputScale значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Scale.GetBuffer(), PF_R32_FLOAT))
151 Записывает в InstNormParameters->InputBias значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Bias.GetBuffer(), PF_R32_FLOAT))
152 Записывает в InstNormParameters->InputMean значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(MeanBuffer, PF_R32_FLOAT))
153 Записывает в InstNormParameters->InputInvStdDev значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InvStdDevBuffer, PF_R32_FLOAT))
154 Записывает в InstNormParameters->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
156 Объявляет — TShaderMapRef<TInstanceNormalizationCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
158 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.InstanceNormalization.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, InstNormParameters, ThreadGroupCount)
```

<a id="sym-284345"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateInstanceNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 168 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateInstanceNormalizationOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 168–184

```
170 Объявляет — bool bIsValid = true;
172 Объявляет — FAttributeValidator AttributeValidator;
173 Вызывает AttributeValidator.AddOptional(TEXT("epsilon"), ENNERuntimeRDGDataAttributeDataType::Float)
174 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
176 Объявляет — FInputValidator InputValidator;
177 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
178 Вызывает InputValidator.AddRequired()
179 Вызывает InputValidator.AddRequired()
180 Вызывает InputValidator.AddRequired()
181 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
183 Возвращает bIsValid
```

<a id="sym-284346"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateInstanceNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 186 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateInstanceNormalizationOperator()
```

AST · строки 186–189

```
188 Возвращает new TInstanceNormalization()
```

<a id="sym-284347"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterInstanceNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.cpp, строка 191 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterInstanceNormalizationOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 191–196

```
194 Вызывает Registry.OpAdd({{TEXT("InstanceNormalization"), TEXT("Onnx")}, 6}, CreateInstanceNormalizationOperator, ValidateInstanceNormalizationOperator)
195 Возвращает true
```

<a id="sym-284348"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterInstanceNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGInstanceNormalization.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterInstanceNormalizationOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284347)

<a id="sym-284349"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::TLayerNormalization

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 23 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::TLayerNormalization()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-284350"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::~TLayerNormalization

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 24 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::~TLayerNormalization()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284351"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 34 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 34–99

```
36 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
37 Вызывает check(OutputTensors.Num() >= 1 && OutputTensors.Num() <= 3)
39 Объявляет — auto ValidateScaleOrBias = [Axis = Axis] (const UE::NNE::FTensorShape& Input, const UE::NNE::FTensorShape& ScaleOrBias) -> int { if (ScaleOrBias.Rank() > (Input.Rank() - Axis)) { UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "LayerNormalization: Scale/bias tensor rank is invalid: %d", ScaleOrBias.Rank()); return -1; } for(int DimIdx = 0; DimIdx < ScaleOrBias.Rank(); ++DimIdx) { if(Input.GetData()[DimIdx + Axis] != ScaleOrBias.GetData()[DimIdx] && ScaleOrBias.GetData()[DimIdx] != 1) { UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "LayerNormalization: Scale/bias tensor shape not equal nor broadcastable to input's"); return -1; } } return 0; };
58 Если (const int Res = ValidateScaleOrBias(InputTensors[0]->GetShape(), InputTensors[1]->GetShape()); Res < 0)
60   Возвращает Res
62 Если (InputTensors.Num() == 3)
64   Если (const int Res = ValidateScaleOrBias(InputTensors[0]->GetShape(), InputTensors[2]->GetShape()); Res < 0)
66     Возвращает Res
70 Вызывает OutputTensors[0]->SetShape(InputTensors[0]->GetShape())
72 Объявляет — auto GetMeanOrInvStdDevShape = [Axis = Axis] (const UE::NNE::FTensorShape& Input) -> UE::NNE::FTensorShape { TArray<uint32> OutShape; OutShape.SetNumUninitialized(Input.Rank()); for(int DimIdx = 0; DimIdx < Axis; ++DimIdx) { OutShape[DimIdx] = Input.GetData()[DimIdx]; } for(int DimIdx = Axis; DimIdx < Input.Rank(); ++DimIdx) { OutShape[DimIdx] = 1; } return UE::NNE::FTensorShape::Make(OutShape); };
89 Если (OutputTensors.Num() >= 2)
91   Вызывает OutputTensors[1]->SetShape(GetMeanOrInvStdDevShape(InputTensors[0]->GetShape()))
93 Если (OutputTensors.Num() >= 3)
95   Вызывает OutputTensors[2]->SetShape(GetMeanOrInvStdDevShape(InputTensors[0]->GetShape()))
98 Возвращает 0
```

<a id="sym-284352"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::PrepareOutputs::__anon63747dd80102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 40 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::PrepareOutputs::__anon63747dd80102(const UE::NNE::FTensorShape& Input, const UE::NNE::FTensorShape& ScaleOrBias)
```

Лямбда AST · строки 40–56

```
39 Захват лямбды — [Axis = Axis]
41 Если (ScaleOrBias.Rank() > (Input.Rank() - Axis))
43   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "LayerNormalization: Scale/bias tensor rank is invalid: %d", ScaleOrBias.Rank())
44   Возвращает -1
46 Цикл — for(int DimIdx = 0; DimIdx < ScaleOrBias.Rank(); ++DimIdx)
48   Если (Input.GetData()[DimIdx + Axis] != ScaleOrBias.GetData()[DimIdx] && ScaleOrBias.GetData()[DimIdx] != 1)
50     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "LayerNormalization: Scale/bias tensor shape not equal nor broadcastable to input's")
51     Возвращает -1
55 Возвращает 0
```

<a id="sym-284353"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::PrepareOutputs::__anon63747dd80202

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 73 · function

```
UE::NNE::FTensorShape UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::PrepareOutputs::__anon63747dd80202(const UE::NNE::FTensorShape& Input)
```

Лямбда AST · строки 73–87

```
72 Захват лямбды — [Axis = Axis]
74 Объявляет — TArray<uint32> OutShape;
75 Вызывает OutShape.SetNumUninitialized(Input.Rank())
77 Цикл — for(int DimIdx = 0; DimIdx < Axis; ++DimIdx)
79   Записывает в OutShape[DimIdx] значение Input.GetData()[DimIdx]
81 Цикл — for(int DimIdx = Axis; DimIdx < Input.Rank(); ++DimIdx)
83   Записывает в OutShape[DimIdx] значение 1
86 Возвращает UE::NNE::FTensorShape::Make(OutShape)
```

<a id="sym-284354"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 101 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 101–123

```
103 Вызывает check(InputTensorDescs.Num() >= 2 && InputTensorDescs.Num() <= 3)
104 Вызывает check(OutputTensorDescs.Num() >= 1 && OutputTensorDescs.Num() <= 3)
106 Объявляет — const int32 InputRank = InputTensorDescs[0].GetShape().Rank();
108 Записывает в Epsilon значение Attributes.GetValueOrDefault<float>(TEXT("epsilon"), Epsilon)
109 Записывает в Axis значение Attributes.GetValueOrDefault<int32>(TEXT("axis"), Axis)
110 Если (Axis < 0)
112   Обновляет Axis операцией += с InputRank
114 Записывает в StashType значение Attributes.GetValueOrDefault<int32>(TEXT("stash_type"), StashType)
116 Если (InputRank != OutputTensorDescs[0].GetShape().Rank())
118   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "LayerNormalization: Output should have the same rank as the input.")
119   Возвращает false
122 Возвращает true
```

<a id="sym-284355"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 125 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TLayerNormalization::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 125–247

```
127 Объявляет — using namespace UE::NNEHlslShaders::Internal;
129 Вызывает check(InputTensors.Num() >= 2 && InputTensors.Num() <= 3)
130 Вызывает check(OutputTensors.Num() >= 1 && OutputTensors.Num() <= 3)
132 Вызывает check(InputTensors[0] != nullptr)
133 Вызывает check(InputTensors[1] != nullptr)
134 Если (InputTensors.Num() == 3)
136   Вызывает check(InputTensors[2] != nullptr)
139 Вызывает check(OutputTensors[0] != nullptr)
140 Если (OutputTensors.Num() >= 2)
142   Вызывает check(OutputTensors[1] != nullptr)
144 Если (OutputTensors.Num() >= 3)
146   Вызывает check(OutputTensors[2] != nullptr)
149 Объявляет — bool bHasBias = InputTensors.Num() == 3;
150 Объявляет — bool bWriteMean = OutputTensors.Num() >= 2;
151 Объявляет — bool bWriteInvStdDev = OutputTensors.Num() >= 3;
153 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorLayerNormalization, "NNE.Operator.Hlsl.LayerNormalization")
155 Объявляет — const FTensorRDG& Input = *InputTensors[0];
156 Объявляет — const NNE::FTensorShape& InputShape = Input.GetShape();
159 Объявляет — TReduceCS::FParameters* ReduceParameters = GraphBuilder.AllocParameters<TReduceCS::FParameters>();
161 Объявляет — TArray<uint32> ReductionShape;
162 Вызывает ReductionShape.Init(1, Axis + 1)
163 Цикл — for(int Idx = 0; Idx < InputShape.Rank(); ++Idx)
165   Если (Idx < Axis)
167     Записывает в ReductionShape[Idx] значение InputShape.GetData()[Idx]
169   Иначе
171     Обновляет ReductionShape[Axis] операцией *= с InputShape.GetData()[Idx]
175 Вызывает TReduceCS::FillInParameters(ReductionShape, Axis, ReduceParameters)
176 Записывает в ReduceParameters->Epsilon значение Epsilon
178 Объявляет — uint32 BytesPerElementTemp = Input.GetElementByteSize();
179 Объявляет — const FRDGBufferDesc LayerNormTempBufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElementTemp, ReduceParameters->NumElemBeforeAxis);
181 Объявляет — FRDGBufferRef MeanBuffer;
182 Если (bWriteMean)
184   Объявляет — const FTensorRDG& OutputMean = *OutputTensors[1];
185   Записывает в MeanBuffer значение OutputMean.GetBuffer()
187 Иначе
189   Записывает в MeanBuffer значение GraphBuilder.CreateBuffer(LayerNormTempBufferDesc, TEXT("NNE.Operator.Hlsl.LayerNormalization.TempMeanBuffer"), ERDGBufferFlags::None)
192 Объявляет — FRDGBufferRef InvStdDevBuffer;
193 Если (bWriteInvStdDev)
195   Объявляет — const FTensorRDG& OutputInvStdDev = *OutputTensors[2];
196   Записывает в InvStdDevBuffer значение OutputInvStdDev.GetBuffer()
198 Иначе
200   Записывает в InvStdDevBuffer значение GraphBuilder.CreateBuffer(LayerNormTempBufferDesc, TEXT("NNE.Operator.Hlsl.LayerNormalization.TempInvStdDevBuffer"), ERDGBufferFlags::None)
203 Вызывает TReduceCS::EnqueueRDG(GraphBuilder, ReduceParameters, Input.GetBuffer(), MeanBuffer, EReduceOperatorType::AverageInvStdDev, InvStdDevBuffer)
206 Объявляет — TLayerNormalizationCS::FParameters* LayerNormParameters = GraphBuilder.AllocParameters<TLayerNormalizationCS::FParameters>();
207 Вызывает TLayerNormalizationCS::FillInParameters(InputShape.GetData(), Axis, Epsilon, LayerNormParameters)
209 Объявляет — const uint32 NumElements = Input.GetVolume();
210 Записывает в LayerNormParameters->Num значение NumElements
211 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(NumElements, FLayerNormalizationConstants::NUM_GROUP_THREADS);
211 Операция — ;
212 Записывает в LayerNormParameters->ThreadCountX значение ThreadGroupCount.X * FLayerNormalizationConstants::NUM_GROUP_THREADS
214 Вызывает FillTensorStrideShaderParameters(Input, LayerNormParameters->InputTensorInfo, /*Idx*/ 0)
215 Записывает в LayerNormParameters->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT))
217 Объявляет — const FTensorRDG& Scale = *InputTensors[1];
218 Вызывает FillTensorStrideShaderParameters(Scale, LayerNormParameters->ScaleTensorInfo, /*Idx*/ 0, /*TargetNumDimsForBroadcast*/ InputShape.Rank() - Axis)
219 Записывает в LayerNormParameters->InputScale значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Scale.GetBuffer(), PF_R32_FLOAT))
221 Если (bHasBias)
223   Объявляет — const FTensorRDG& Bias = *InputTensors[2];
224   Вызывает FillTensorStrideShaderParameters(Bias, LayerNormParameters->BiasTensorInfo, /*Idx*/ 0, /*TargetNumDimsForBroadcast*/ InputShape.Rank() - Axis)
225   Записывает в LayerNormParameters->InputBias значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Bias.GetBuffer(), PF_R32_FLOAT))
228 Записывает в LayerNormParameters->InputMean значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(MeanBuffer, PF_R32_FLOAT))
229 Записывает в LayerNormParameters->InputInvStdDev значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InvStdDevBuffer, PF_R32_FLOAT))
231 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
232 Записывает в LayerNormParameters->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
234 Объявляет — TLayerNormalizationCS::FPermutationDomain PermutationVector;
235 Вызывает PermutationVector.Set<TLayerNormalizationCS::FLayerNormalizationNumDimensions>(InputShape.Rank())
236 Вызывает PermutationVector.Set<TLayerNormalizationCS::FLayerNormalizationHasB>(bHasBias)
238 Объявляет — TShaderMapRef<TLayerNormalizationCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
240 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.LayerNormalization.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, LayerNormParameters, ThreadGroupCount)
```

<a id="sym-284356"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateLayerNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 250 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateLayerNormalizationOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 250–268

```
252 Объявляет — bool bIsValid = true;
254 Объявляет — FAttributeValidator AttributeValidator;
255 Вызывает AttributeValidator.AddOptional(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
256 Вызывает AttributeValidator.AddOptional(TEXT("epsilon"), ENNERuntimeRDGDataAttributeDataType::Float)
257 Вызывает AttributeValidator.AddOptional(TEXT("stash_type"), ENNERuntimeRDGDataAttributeDataType::Int32)
258 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
260 Объявляет — FInputValidator InputValidator;
261 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
262 Вызывает InputValidator.AddRequired()
263 Вызывает InputValidator.AddRequired()
264 Вызывает InputValidator.AddOptional()
265 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
267 Возвращает bIsValid
```

<a id="sym-284357"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateLayerNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 270 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateLayerNormalizationOperator()
```

AST · строки 270–273

```
272 Возвращает new TLayerNormalization()
```

<a id="sym-284358"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterLayerNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.cpp, строка 275 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterLayerNormalizationOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 275–280

```
278 Вызывает Registry.OpAdd({{TEXT("LayerNormalization"), TEXT("Onnx")}, 17}, CreateLayerNormalizationOperator, ValidateLayerNormalizationOperator)
279 Возвращает true
```

<a id="sym-284359"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterLayerNormalizationOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGLayerNormalization.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterLayerNormalizationOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284358)

<a id="sym-284360"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TMatMul::TMatMul

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 22 · function

```
UE::NNERuntimeRDG::Private::Hlsl::TMatMul::TMatMul()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-284361"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TMatMul::~TMatMul

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 23 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::TMatMul::~TMatMul()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284362"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TMatMul::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 27 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::TMatMul::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 27–75

```
29 Вызывает check(InputTensors.Num() == 2)
30 Вызывает check(OutputTensors.Num() == 1)
32 Объявляет — const NNE::FTensorShape& InputA = InputTensors[0]->GetShape();
33 Объявляет — const NNE::FTensorShape& InputB = InputTensors[1]->GetShape();
35 Если (InputA.Rank() < 2)
37   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Matmul: First input should be at least of rank 2")
38   Возвращает -1
40 Если (InputB.Rank() < 2)
42   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Matmul: Second input should be at least of rank 2")
43   Возвращает -1
45 Если (InputA.GetData()[InputA.Rank() - 1] != InputB.GetData()[InputB.Rank() - 2])
47   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Matmul: First input last dimension should be equal to second input last dimension")
48   Возвращает -1
51 Объявляет — const int32 OutputRank = FMath::Max(InputA.Rank(), InputB.Rank());
52 Объявляет — TArray<uint32> OutputShapeData;
53 Вызывает OutputShapeData.SetNumUninitialized(OutputRank)
56 Цикл — for (int32 i = 0; i < OutputRank; ++i)
58   Объявляет — int32 AIndex = InputA.Rank() - 1 - i;
59   Объявляет — int32 BIndex = InputB.Rank() - 1 - i;
60   Объявляет — int32 AValue = AIndex >= 0 ? InputA.GetData()[AIndex] : 1;
61   Объявляет — int32 BValue = BIndex >= 0 ? InputB.GetData()[BIndex] : 1;
62   Объявляет — int32 OutputValue = FMath::Max(AValue, BValue);
63   Записывает в OutputShapeData[OutputRank - 1 - i] значение OutputValue
67 Записывает в OutputShapeData[OutputRank - 2] значение InputA.GetData()[InputA.Rank() - 2]
68 Записывает в OutputShapeData[OutputRank - 1] значение InputB.GetData()[InputB.Rank() - 1]
70 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
72 Вызывает OutputTensors[0]->SetShape(OutputShape)
74 Возвращает 0
```

<a id="sym-284363"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TMatMul::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 77 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::TMatMul::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 77–97

```
79 Вызывает check(InputTensorDescs.Num() == 2)
80 Вызывает check(OutputTensorDescs.Num() == 1)
82 Объявляет — const NNE::FTensorDesc& InputA = InputTensorDescs[0];
83 Объявляет — const NNE::FTensorDesc& InputB = InputTensorDescs[1];
85 Если (InputA.GetShape().Rank() < 2)
87   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Matmul: First input should be at least of rank 2")
88   Возвращает false
90 Если (InputB.GetShape().Rank() < 2)
92   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Matmul: Second input should be at least of rank 2")
93   Возвращает false
96 Возвращает true
```

<a id="sym-284364"></a>

## UE::NNERuntimeRDG::Private::Hlsl::TMatMul::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 99 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::TMatMul::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 99–140

```
101 Объявляет — using namespace UE::NNEHlslShaders::Internal;
103 Вызывает check(InputTensors.Num() == 2)
104 Вызывает check(OutputTensors.Num() == 1)
105 Вызывает check(InputTensors[0] != nullptr)
106 Вызывает check(InputTensors[1] != nullptr)
107 Вызывает check(OutputTensors[0] != nullptr)
108 Объявляет — const FTensorRDG& InputA = *InputTensors[0];
109 Объявляет — const FTensorRDG& InputB = *InputTensors[1];
110 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
112 Объявляет — const EGemmAlgorithm Algorithm = EGemmAlgorithm::Simple32x32;
114 Объявляет — const int32 NumStackDimensions = FMath::Max(FMath::Max(InputA.GetShape().Rank(), InputB.GetShape().Rank()) - 2, 0);
117 Объявляет — TGemmCS::FParameters* Parameters = GraphBuilder.AllocParameters<TGemmCS::FParameters>();
118 Вызывает TGemmCS::FillInParametersMatMul(InputA.GetShape(), InputB.GetShape(), *Parameters)
119 Записывает в Parameters->A значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputA.GetBuffer(), PF_R32_FLOAT))
120 Записывает в Parameters->B значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InputB.GetBuffer(), PF_R32_FLOAT))
121 Записывает в Parameters->Y значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
123 Объявляет — TGemmCS::FPermutationDomain PermutationVector;
124 Вызывает PermutationVector.Set<TGemmCS::FGemmCScalar>(EGemmCScalar::NoBias)
125 Вызывает PermutationVector.Set<TGemmCS::FGemmAlgorithm>(Algorithm)
126 Вызывает PermutationVector.Set<TGemmCS::FGemmNumStackDimensions>(NumStackDimensions)
127 Объявляет — TShaderMapRef<TGemmCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
129 Объявляет — FIntVector ThreadGroupCount = TGemmCS::GetGroupCount(*Parameters, Algorithm, NumStackDimensions);
131 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorMatMul, "NNE.Operator.Hlsl.MatMul")
133 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.MatMul.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Parameters, ThreadGroupCount)
```

<a id="sym-284365"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateMatMulOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 143 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateMatMulOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 143–157

```
145 Объявляет — bool bIsValid = true;
147 Объявляет — FAttributeValidator AttributeValidator;
148 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
150 Объявляет — FInputValidator InputValidator;
151 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
152 Вызывает InputValidator.AddRequired()
153 Вызывает InputValidator.AddRequired()
154 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
156 Возвращает bIsValid
```

<a id="sym-284366"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateMatMulOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 159 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateMatMulOperator()
```

AST · строки 159–162

```
161 Возвращает new TMatMul()
```

<a id="sym-284367"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterMatMulOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.cpp, строка 164 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterMatMulOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 164–171

```
167 Вызывает Registry.OpAdd({{TEXT("MatMul"), TEXT("Onnx")}, 1}, CreateMatMulOperator, ValidateMatMulOperator)
168 Вызывает Registry.OpAdd({{TEXT("MatMul"), TEXT("Onnx")}, 9}, CreateMatMulOperator, ValidateMatMulOperator)
169 Вызывает Registry.OpAdd({{TEXT("MatMul"), TEXT("Onnx")}, 13}, CreateMatMulOperator, ValidateMatMulOperator)
170 Возвращает true
```

<a id="sym-284368"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterMatMulOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGMatMul.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterMatMulOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284367)

<a id="sym-284369"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPad::FPad

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 26 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FPad::FPad()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-284370"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPad::~FPad

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 27 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FPad::~FPad()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284371"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPad::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 35 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FPad::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST с фрагментами · строки 35–155

```
37 Вызывает CheckInputTensorCount(InputTensors.Num())
38 Вызывает check(OutputTensors.Num() == 1)
40 Объявляет — const FTensor& X = *InputTensors[0];
41 Объявляет — const int32 Rank = X.GetShape().Rank();
43 Если (Version >= 11)
45   Объявляет — const FTensorRef PadsTensor = InputTensors[1];
46   Если (!PadsTensor->IsConstant())
48     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: Input 'pads' (name: %ls) should be constant.", *PadsTensor->GetName())
49     Возвращает -1
52   Если (InputTensors.Num() >= 3 && !InputTensors[2]->IsEmpty())
54     Объявляет — const FTensor& ValueTensor = *InputTensors[2];
56     Если (!ValueTensor.HasPreparedData())
58       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: Input 'constant_value' (name: %ls) should be constant.", *ValueTensor.GetName())
59       Возвращает -1
62     Если (ValueTensor.GetPreparedData<float>().Num() != 1)
64       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: Input 'constant_value' (name: %ls) should be scalar, however it is not.", *ValueTensor.GetName())
65       Возвращает -1
68     Записывает в Value значение ValueTensor.GetPreparedData<float>()[0]
71   Если (InputTensors.Num() >= 4 && !InputTensors[3]->IsEmpty())
73     Объявляет — const FTensorRef AxesTensor = InputTensors[3];
75     Если (!AxesTensor->IsConstant())
77       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: Input 'axes' (name: %ls) should be constant.", *AxesTensor->GetName())
78       Возвращает -1
81     Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> Axes;
82     Объявляет — TArray<int32, TInlineAllocator<2 * NNE::FTensorShape::MaxRank>> RelativePads;
83     Если (AxesTensor->HasPreparedData())
85       Вызывает OperatorHelper::GetInt32ArrayFromConstTensor(Axes, AxesTensor)
88     Если (PadsTensor->HasPreparedData())
90       Вызывает OperatorHelper::GetInt32ArrayFromConstTensor(RelativePads, PadsTensor)
93     Если (RelativePads.Num() != Axes.Num() * 2)
95       Вызывает UE_LOG(LogNNERuntimeRDGHlsl, Warning, TEXT("Pad: Input 'axes' (name: %s) has to have a size that is twice the size \
													  of pad input 'pads' (name: %s), but they have size %i and %i respectively."), *AxesTensor->GetName(), *PadsTensor->GetName(), Axes.Num(), RelativePads.Num())
98       Возвращает -1
101     Вызывает Pads.Init(0, 2 * Rank)
102     Цикл — for (int AxesIndex = 0; AxesIndex < Axes.Num(); ++AxesIndex)
104       Объявляет — int32 Axis = Axes[AxesIndex];
105       Если (Axis < -Rank || Axis >= Rank)
107         Вызывает UE_LOG(LogNNERuntimeRDGHlsl, Warning, TEXT("Pad: Input value at index %i of the 'axes' (name: %s) tensor \
														  needs to be in the range [-Rank, Rank - 1], but value is %i with a rank of %i."), AxesIndex, *AxesTensor->GetName(), Axis, Rank)
110         Возвращает -1
112       Если (Axis < 0)
114         Записывает в Axis значение Rank + Axis
116       Записывает в Pads[Axis] значение RelativePads[AxesIndex]
117       Записывает в Pads[Axis + Rank] значение RelativePads[AxesIndex + Axes.Num()]
120   Иначе
122     Если (!PadsTensor->HasPreparedData())
124       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: 'pads' attribute length (%d) should be twice the rank of input X (%d).", 0, X.GetShape().Rank())
125       Возвращает -1
127     Вызывает OperatorHelper::GetInt32ArrayFromConstTensor(Pads, PadsTensor)
131 Если ((2*X.GetShape().Rank()) != Pads.Num())
133   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: 'pads' attribute length (%d) should be twice the rank of input X (%d).", Pads.Num(), X.GetShape().Rank())
134   Возвращает false
137 Объявляет — TArray<uint32> OutputShapeData;
138 Цикл — for (int32 i = 0; i < X.GetShape().Rank(); ++i)
140   Объявляет — int32 PrePad = Pads[i];
141   Объявляет — int32 PostPad = Pads[i + X.GetShape().Rank()];
142   Объявляет — int32 OutputDim = PrePad + X.GetShape().GetData()[i] + PostPad;
143   Если (OutputDim < 1)
145     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Pad: Cannot reduce dimension below 1, but would for tensor (name:%ls) at rank %d of size %d with prepad %d and postpad %d.", *X.GetName(), i, X.GetShape().GetData()[i], PrePad, PostPad)
146     Возвращает -1
148   Вызывает OutputShapeData.Emplace(OutputDim)
151 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
152 Вызывает OutputTensors[0]->SetShape(OutputShape)
154 Возвращает 0
```

<a id="sym-284372"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPad::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 157 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FPad::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 157–172

```
159 Объявляет — using namespace UE::NNEHlslShaders::Internal;
161 Вызывает CheckInputTensorCount(InputTensorDescs.Num())
162 Вызывает check(OutputTensorDescs.Num() == 1)
164 Если (Version < 11)
166   Записывает в Pads значение Attributes.GetValue<TArray<int32>>(TEXT("pads"))
167   Записывает в Value значение Attributes.GetValueOrDefault<float>(TEXT("value"), 0.0f)
169 Вызывает FPadCS::LexFromString(Mode, *Attributes.GetValueOrDefault<FString>(TEXT("mode"), TEXT("constant")))
171 Возвращает true
```

<a id="sym-284373"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPad::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 174 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FPad::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 174–220

```
176 Объявляет — using namespace UE::NNEHlslShaders::Internal;
178 Вызывает CheckInputTensorCount(InputTensors.Num())
179 Вызывает check(OutputTensors.Num() == 1)
180 Вызывает check(InputTensors[0] != nullptr)
181 Вызывает check(OutputTensors[0] != nullptr)
182 Объявляет — const FTensorRDG& Input = *InputTensors[0];
183 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
185 Объявляет — FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
186 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
188 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FPadConstants::NUM_GROUP_THREADS);
191 Объявляет — FPadCS::FParameters* Params = GraphBuilder.AllocParameters<FPadCS::FParameters>();
192 Записывает в Params->Input значение InputSRV
193 Записывает в Params->Output значение OutputUAV
194 Вызывает FillTensorStrideShaderParameters(Input, Params->TensorInfo, 0)
195 Вызывает FillTensorStrideShaderParameters(Output, Params->TensorInfo, 1)
196 Вызывает FillTensorSizeShaderParameters(Input, Params->TensorInfo, 2)
197 Цикл — for (int32 i = 0; i < Input.GetShape().Rank(); ++i)
199   Записывает в Params->TensorInfo[i][3] значение BitCast<uint32>(Pads[i])
201 Записывает в Params->Value значение Value
202 Записывает в Params->Num значение Output.GetVolume()
203 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FPadConstants::NUM_GROUP_THREADS
205 Объявляет — FPadCS::FPermutationDomain PermutationVector;
206 Вызывает PermutationVector.Set<FPadCS::FPadMode>(Mode)
207 Вызывает PermutationVector.Set<FPadCS::FPadNumDimensions>(Output.GetShape().Rank())
209 Объявляет — TShaderMapRef<FPadCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
211 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorPad, "NNE.Operator.Hlsl.Pad")
213 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Pad.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284374"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPad::CheckInputTensorCount

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 223 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FPad::CheckInputTensorCount(const int32 count)
```

AST · строки 223–237

```
225 Если (Version < 11)
227   Вызывает check(count == 1)
229 Иначе
229   Если (Version < 18)
231     Вызывает check(count >= 2 && count <= 3)
233   Иначе
235     Вызывает check(count >= 2 && count <= 4)
```

<a id="sym-284375"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidatePadOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 242 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidatePadOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 242–275

```
244 Объявляет — bool bIsValid = true;
246 Объявляет — FAttributeValidator AttributeValidator;
247 Вызывает AttributeValidator.AddOptional(TEXT("mode"), ENNERuntimeRDGDataAttributeDataType::String)
248 Если (Version < 11)
250   Вызывает AttributeValidator.AddRequired(TEXT("pads"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
251   Вызывает AttributeValidator.AddOptional(TEXT("value"), ENNERuntimeRDGDataAttributeDataType::Float)
253 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
255 Объявляет — FInputValidator InputValidator;
256 Вызывает InputValidator.SetTemplateCount(3)
257 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
258 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /*TemplateIdx*/ 1)
259 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, /*TemplateIdx*/ 2)
260 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /*TemplateIdx*/ 2)
261 Вызывает InputValidator.AddRequired()
262 Если (Version >= 11)
264   Вызывает InputValidator.AddRequired(/*TemplateIdx*/ 1)
265   Вызывает InputValidator.AddOptional()
267 Если (Version >= 18)
269   Вызывает InputValidator.AddOptional(/*TemplateIdx*/ 2)
272 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
274 Возвращает bIsValid
```

<a id="sym-284376"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreatePadOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 278 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreatePadOperator()
```

AST · строки 278–281

```
280 Возвращает new FPad<Version>()
```

<a id="sym-284377"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterPadOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.cpp, строка 283 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterPadOperator(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 283–296

```
286 Операция — #define OP(Version) \ Registry.OpAdd({{TEXT("Pad"), TEXT("Onnx")}, Version}, CreatePadOperator<Version>, ValidatePadOperator<Version>);
289 Вызывает OP(2)
290 Вызывает OP(11)
291 Вызывает OP(13)
292 Вызывает OP(18)
294 Операция — #undef OP
295 Возвращает true
```

<a id="sym-284378"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterPadOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPad.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterPadOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284377)

<a id="sym-284379"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::FPoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 32 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::FPoolOperator()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-284380"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::~FPoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 33 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::~FPoolOperator()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284381"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 47 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 47–97

```
49 Вызывает check(InputTensors.Num() == 1)
50 Вызывает check(OutputTensors.Num() == 1)
52 Объявляет — const FTensor& X = *InputTensors[0];
53 Объявляет — TConstArrayView<uint32> InputShape = X.GetShape().GetData();
54 Объявляет — TArray<uint32, TInlineAllocator<NNE::FTensorShape::MaxRank>> OutputShape;
56 Вызывает check(Pads.Num() == 2*NumSpatialDimensions)
57 Вызывает check(Strides.Num() == NumSpatialDimensions)
58 Вызывает check(Dilations.Num() == NumSpatialDimensions)
59 Вызывает check(KernelShape.Num() == NumSpatialDimensions)
61 Вызывает OutputShape.SetNumUninitialized(InputShape.Num())
62 Записывает в OutputShape[0] значение InputShape[0]
63 Записывает в OutputShape[1] значение InputShape[1]
64 Цикл — for (int32 i = 0; i < NumSpatialDimensions; ++i)
67   Выбор ветви — switch (AutoPad)
69     Ветка NNEHlslShaders::Internal::EConvAutoPad::NOTSET
71       Объявляет — uint32 PadShape = Pads[i] + Pads[i+NumSpatialDimensions];
72       Объявляет — float(*const RoundingFunction)(float) = CeilMode == 0 ? (float(*)(float)) &FMath::FloorToFloat : (float(*)(float)) &FMath::CeilToFloat ;
78       Записывает в OutputShape[i + 2] значение (uint32)RoundingFunction((float)(InputShape[i + 2] + PadShape - ((KernelShape[i] - 1) * Dilations[i] + 1)) / (float)Strides[i] + 1.0f)
79       Выходит из ближайшего цикла или switch — break;
81     Ветка NNEHlslShaders::Internal::EConvAutoPad::VALID
83       Записывает в OutputShape[i + 2] значение (uint32)FMath::CeilToFloat((float)(InputShape[i + 2] - ((KernelShape[i] - 1) * Dilations[i] + 1) + 1) / (float)Strides[i])
84       Выходит из ближайшего цикла или switch — break;
86     Ветка NNEHlslShaders::Internal::EConvAutoPad::SAME_UPPER
87     Ветка NNEHlslShaders::Internal::EConvAutoPad::SAME_LOWER
89       Записывает в OutputShape[i + 2] значение (uint32)FMath::CeilToFloat((float)InputShape[i + 2] / (float)Strides[i])
90       Выходит из ближайшего цикла или switch — break;
94 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::Make(OutputShape))
96 Возвращает 0
```

<a id="sym-284382"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 99 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 99–179

```
101 Вызывает check(InputTensorDescs.Num() == 1)
103 Если (PoolOperatorType == UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL)
105   Вызывает check(OutputTensorDescs.Num() >= 1)
106   Если (OutputTensorDescs.Num() > 1)
108     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "MaxPool: 2nd optional output 'Indices' is not supported.")
109     Возвращает false
112 Иначе
114   Вызывает check(OutputTensorDescs.Num() == 1)
117 Объявляет — const NNE::FTensorDesc& Input = InputTensorDescs[0];
118 Объявляет — const NNE::FTensorDesc& Output = OutputTensorDescs[0];
120 Если (Input.GetShape().Rank() < 3)
122   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls : Input should be at least of rank 3, to have 1+ spatial dimension(s) but is of rank %d", GetOperatorName(), Input.GetShape().Rank())
123   Возвращает false
125 Записывает в NumSpatialDimensions значение Input.GetShape().Rank() - 2
127 Объявляет — TArray<int32> StridesDefault;
128 Объявляет — TArray<int32> PadsDefault;
129 Объявляет — TArray<int32> DilationsDefault;
130 Вызывает StridesDefault.Init(1, NumSpatialDimensions)
131 Вызывает PadsDefault.Init(0, 2 * NumSpatialDimensions)
132 Вызывает DilationsDefault.Init(1, NumSpatialDimensions)
134 Вызывает NNEHlslShaders::Internal::FConvCS::LexFromString(AutoPad, *Attributes.GetValueOrDefault<FString>(TEXT("auto_pad"), TEXT("NOTSET")))
135 Записывает в Pads значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("pads"), PadsDefault)
136 Записывает в Strides значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("strides"), StridesDefault)
137 Записывает в Dilations значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("dilations"), DilationsDefault)
138 Записывает в KernelShape значение Attributes.GetValue<TArray<int32>>(TEXT("kernel_shape"))
140 Записывает в CeilMode значение Attributes.GetValueOrDefault<int32>(TEXT("ceil_mode"), CeilMode)
142 Если (KernelShape.Num() != NumSpatialDimensions)
144   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls: KernelShape should have as many elements as the spatial dimensions of the input, got %d while input have %d.", GetOperatorName(), KernelShape.Num(), NumSpatialDimensions)
145   Возвращает false
147 Если (Strides.Num() != NumSpatialDimensions)
149   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls: Strides should have as many elements as the spatial dimensions of the input, got %d while input have %d.", GetOperatorName(), Strides.Num(), NumSpatialDimensions)
150   Возвращает false
152 Если (Dilations.Num() != NumSpatialDimensions)
154   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls: Dilations should have as many elements as the spatial dimensions of the input, got %d while input have %d.", GetOperatorName(), Dilations.Num(), NumSpatialDimensions)
155   Возвращает false
157 Если (Pads.Num() != 2*NumSpatialDimensions)
159   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls: Pads should have twice as many elements as the spatial dimensions of the input, got %d while input have %d.", GetOperatorName(), Pads.Num(), NumSpatialDimensions)
160   Возвращает false
163 Записывает в KernelVolume значение 0
164 Если (PoolOperatorType == UE::NNEHlslShaders::Internal::EPoolOperatorType::AVERAGE_POOL)
166   Объявляет — int32 CountIncludePad = Attributes.GetValueOrDefault<int32>(TEXT("count_include_pad"), 0);
167   Если (CountIncludePad != 0)
169     Записывает в KernelVolume значение 1
170     Перебор — for (int32 dim : KernelShape)
172       Обновляет KernelVolume операцией *= с dim
176 Записывает в BufferPixelFormat значение UE::NNEHlslShaders::Internal::TensorDataTypeToPixelFormat(Input.GetDataType())
178 Возвращает true
```

<a id="sym-284383"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 181 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 181–253

```
183 Объявляет — using namespace UE::NNEHlslShaders::Internal;
185 Вызывает check(InputTensors.Num() == 1)
186 Вызывает check(OutputTensors.Num() == 1)
187 Вызывает check(InputTensors[0] != nullptr)
188 Вызывает check(OutputTensors[0] != nullptr)
190 Объявляет — const FTensorRDG& Input = *InputTensors[0];
191 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
192 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), BufferPixelFormat));
193 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), BufferPixelFormat));
194 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FPoolConstants::NUM_GROUP_THREADS);
197 Объявляет — FPoolCS::FParameters* Params = GraphBuilder.AllocParameters<FPoolCS::FParameters>();
198 Записывает в Params->Input значение InputSRV
199 Записывает в Params->Output значение OutputUAV
200 Записывает в Params->Num значение Output.GetVolume()
201 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FPoolConstants::NUM_GROUP_THREADS
202 Записывает в Params->KernelVolume значение KernelVolume
203 Вызывает FillTensorStrideShaderParameters(Output, Params->TensorInfo, 0)
204 Вызывает FillTensorStrideShaderParameters(Input, Params->TensorInfo, 1)
205 Вызывает FillTensorSizeShaderParameters(Input, Params->TensorInfo, 2)
206 Цикл — for (int32 i = 0; i < NumSpatialDimensions; ++i)
208   Записывает в Params->SpatialInfo[i][SpatialInfoStrideIndex] значение Strides[i]
209   Записывает в Params->SpatialInfo[i][SpatialInfoKernelIndex] значение KernelShape[i]
210   Если (AutoPad == NNEHlslShaders::Internal::EConvAutoPad::SAME_LOWER)
214     Записывает в Params->SpatialInfo[i][SpatialInfoPadStartIndex] значение (Output.GetShape().GetData()[i + 2] - 1) * Strides[i] + ((KernelShape[i] - 1) * Dilations[i] + 1) - Input.GetShape().GetData()[i + 2]
216   Иначе
218     Записывает в Params->SpatialInfo[i][SpatialInfoPadStartIndex] значение Pads[i]
220   Записывает в Params->SpatialInfo[i][SpatialInfoDilationIndex] значение Dilations[i]
223 Объявляет — FPoolCS::FPermutationDomain PermutationVector;
224 Вызывает PermutationVector.Set<FPoolCS::FPoolNumSpatialDimensions>(NumSpatialDimensions)
225 Вызывает PermutationVector.Set<FPoolCS::FPoolType>(PoolOperatorType)
227 Объявляет — TShaderMapRef<FPoolCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
229 Если (PoolOperatorType == EPoolOperatorType::MAX_POOL)
231   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorMaxPool, "NNE.Operator.Hlsl.MaxPool")
233   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.MaxPool.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
241 Иначе
243   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorAveragePool, "NNE.Operator.Hlsl.AveragePool")
245   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.AveragePool.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284384"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::GetOperatorName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 255 · function

```
auto UE::NNERuntimeRDG::Private::Hlsl::FPoolOperator::GetOperatorName()
```

AST · строки 255–265

```
257 Если (PoolOperatorType == UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL)
259   Возвращает TEXT("MaxPool")
261 Иначе
263   Возвращает TEXT("AveragePool")
```

<a id="sym-284385"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidatePoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 269 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidatePoolOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputPools)
```

AST · строки 269–298

```
271 Объявляет — bool bIsValid = true;
273 Объявляет — FAttributeValidator AttributeValidator;
274 Вызывает AttributeValidator.AddOptional(TEXT("auto_pad"), ENNERuntimeRDGDataAttributeDataType::String)
275 Вызывает AttributeValidator.AddRequired(TEXT("kernel_shape"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
276 Вызывает AttributeValidator.AddOptional(TEXT("pads"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
277 Вызывает AttributeValidator.AddOptional(TEXT("ceil_mode"), ENNERuntimeRDGDataAttributeDataType::Int32)
278 Если (PoolOperatorType == UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL)
280   Вызывает AttributeValidator.AddOptional(TEXT("dilations"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
281   Вызывает AttributeValidator.AddOptional(TEXT("storage_order"), ENNERuntimeRDGDataAttributeDataType::Int32)
283 Иначе
285   Вызывает AttributeValidator.AddOptional(TEXT("count_include_pad"), ENNERuntimeRDGDataAttributeDataType::Int32)
288 Вызывает AttributeValidator.AddOptional(TEXT("strides"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
289 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
291 Объявляет — FInputValidator InputValidator;
292 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
293 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
294 Вызывает InputValidator.AddRequired()
295 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
297 Возвращает bIsValid
```

<a id="sym-284386"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateMaxPoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 300 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateMaxPoolOperator()
```

AST · строки 300–303

```
302 Возвращает new FPoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL>()
```

<a id="sym-284387"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateAveragePoolOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 305 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateAveragePoolOperator()
```

AST · строки 305–308

```
307 Возвращает new FPoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::AVERAGE_POOL>()
```

<a id="sym-284388"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterPoolOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.cpp, строка 310 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterPoolOperators(FOperatorRegistryHlsl & Registry)
```

AST · строки 310–322

```
313 Вызывает Registry.OpAdd({{TEXT("MaxPool"), TEXT("Onnx")}, 8}, CreateMaxPoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL>)
314 Вызывает Registry.OpAdd({{TEXT("MaxPool"), TEXT("Onnx")}, 10}, CreateMaxPoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL>)
315 Вызывает Registry.OpAdd({{TEXT("MaxPool"), TEXT("Onnx")}, 11}, CreateMaxPoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL>)
316 Вызывает Registry.OpAdd({{TEXT("MaxPool"), TEXT("Onnx")}, 12}, CreateMaxPoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::MAX_POOL>)
317 Вызывает Registry.OpAdd({ {TEXT("AveragePool"), TEXT("Onnx")}, 7}, CreateAveragePoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::AVERAGE_POOL>)
318 Вызывает Registry.OpAdd({ {TEXT("AveragePool"), TEXT("Onnx")}, 10}, CreateAveragePoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::AVERAGE_POOL>)
319 Вызывает Registry.OpAdd({ {TEXT("AveragePool"), TEXT("Onnx")}, 11}, CreateAveragePoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::AVERAGE_POOL>)
320 Вызывает Registry.OpAdd({ {TEXT("AveragePool"), TEXT("Onnx")}, 19}, CreateAveragePoolOperator, ValidatePoolOperator<UE::NNEHlslShaders::Internal::EPoolOperatorType::AVERAGE_POOL>)
321 Возвращает true
```

<a id="sym-284389"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterPoolOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGPool.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterPoolOperators(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284388)

<a id="sym-284390"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::FReduceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 29 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::FReduceOperator()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284391"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::~FReduceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 30 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::~FReduceOperator()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284392"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 44 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 44–110

```
46 Вызывает check(bAxesAsInput ? (InputTensors.Num() >= 1 && InputTensors.Num() <= 2) : InputTensors.Num() == 1)
47 Вызывает check(OutputTensors.Num() == 1)
49 Если (bAxesAsInput)
51   Если (InputTensors.Num() == 2)
53     Объявляет — const FTensorRef AxesTensor = InputTensors[1];
54     Если (!AxesTensor->HasPreparedData())
56       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Reduce: Tensor `axes` (name: %ls) must be CPU constant.", *InputTensors[1]->GetName())
57       Возвращает false
59     Если (AxesTensor->GetVolume() != 0)
61       Вызывает OperatorHelper::GetInt32ArrayFromConstTensor(Axes, AxesTensor)
66 Объявляет — const NNE::FTensorShape& InputShape = InputTensors[0]->GetShape();
67 Объявляет — const int32 InputRank = InputShape.Rank();
69 Перебор — for (int32& Axis : Axes)
71   Если (Axis > InputRank || Axis < -InputRank)
73     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Reduce: 'Axes' attribute should contain value be in the range [-r,r] with r being the rank of the input (name: %ls) however got %d while rank is %d.", *InputTensors[0]->GetName(), Axis, InputRank)
74     Возвращает false
77   Если (Axis < 0)
79     Обновляет Axis операцией += с InputRank
83 Вызывает Algo::Sort(Axes, TGreater<>())
85 Объявляет — TArray<uint32> OutputShape;
87 Вызывает OutputShape.Reserve(InputRank)
88 Если (bAxesAsInput && Axes.IsEmpty())
90   Записывает в OutputShape значение InputShape.GetData()
92 Иначе
94   Цикл — for (int i = 0; i < InputRank; ++i)
96     Если (!Axes.Contains(i))
98       Вызывает OutputShape.Add(InputShape.GetData()[i])
100     Иначе
100       Если (KeepDims)
102         Вызывает OutputShape.Add(1)
107 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::Make(OutputShape))
109 Возвращает 0
```

<a id="sym-284393"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 112 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 112–141

```
114 Вызывает check(bAxesAsInput ? (InputTensorDescs.Num() >= 1 && InputTensorDescs.Num() <= 2) : InputTensorDescs.Num() == 1)
115 Вызывает check(OutputTensorDescs.Num() == 1)
117 Объявляет — const int32 InputRank = InputTensorDescs[0].GetShape().Rank();
119 Объявляет — TArray<int32> AxesDefault;
120 Вызывает AxesDefault.Reserve(NNE::FTensorShape::MaxRank)
122 Если (!bAxesAsInput || Attributes.GetValueOrDefault<int>(TEXT("noop_with_empty_axes"), 0) != 1)
124   Цикл — for (int i = 0; i < InputRank; ++i)
126     Вызывает AxesDefault.Add(i)
130 Записывает в Axes значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("axes"), AxesDefault)
132 Если (!bAxesAsInput && Axes.Num() == 0)
134   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Reduce: Attribute `axes` cannot be empty.")
135   Возвращает false
138 Записывает в KeepDims значение Attributes.GetValueOrDefault<int32>(TEXT("keepdims"), 1)
140 Возвращает true
```

<a id="sym-284394"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 143 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FReduceOperator::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 143–192

```
145 Объявляет — using namespace UE::NNEHlslShaders::Internal;
147 Вызывает check(bAxesAsInput ? (InputTensors.Num() >= 1 && InputTensors.Num() <= 2) : InputTensors.Num() == 1)
148 Вызывает check(OutputTensors.Num() == 1)
149 Вызывает check(InputTensors[0] != FTensorRDGRef{})
150 Вызывает check(OutputTensors[0] != FTensorRDGRef{})
152 Объявляет — const FTensorRDG& Input = *InputTensors[0];
153 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
154 Объявляет — const int32 InputRank = Input.GetShape().Rank();
156 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorReduce, "NNE.Operator.Hlsl.Reduce")
158 Если (Axes.IsEmpty())
160   Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Input.GetBuffer())
162 Иначе
164   Объявляет — FRDGBufferRef CurrInput = Input.GetBuffer();
165   Объявляет — TArray<uint32, TInlineAllocator<NNE::FTensorShape::MaxRank>> CurrInputShape(Input.GetShape().GetData());
168   Перебор — for (TConstEnumerateRef<int32> AxisRef : EnumerateRange(Axes))
170     Объявляет — const int32 Axis = *AxisRef;
172     Объявляет — TReduceCS::FParameters* Parameters = GraphBuilder.AllocParameters<TReduceCS::FParameters>();
173     Вызывает TReduceCS::FillInParameters(CurrInputShape, Axis, Parameters)
175     Объявляет — FRDGBufferRef CurrOutput = nullptr;
176     Если (AxisRef.GetIndex() < Axes.Num() - 1)
178       Объявляет — const FRDGBufferDesc TempBufferDesc = FRDGBufferDesc::CreateBufferDesc(Output.GetElementByteSize(), Parameters->NumElemBeforeAxis * Parameters->NumElemAfterAxis);
179       Записывает в CurrOutput значение GraphBuilder.CreateBuffer(TempBufferDesc, TEXT("NNE.Operator.Hlsl.Reduce.TempBuffer"), ERDGBufferFlags::None)
181     Иначе
183       Записывает в CurrOutput значение Output.GetBuffer()
185     Вызывает check(CurrOutput)
187     Вызывает TReduceCS::EnqueueRDG(GraphBuilder, Parameters, CurrInput, CurrOutput, ReduceOperatorType)
188     Записывает в CurrInput значение CurrOutput
189     Записывает в CurrInputShape[Axis] значение 1
```

<a id="sym-284395"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateReduceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 196 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateReduceOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 196–228

```
198 Объявляет — bool bIsValid = true;
204 Объявляет — FAttributeValidator AttributeValidator;
205 Вызывает AttributeValidator.AddOptional(TEXT("keepdims"), ENNERuntimeRDGDataAttributeDataType::Int32)
206 Если (!FReduceOperator<ReduceOperatorType, Version>::bAxesAsInput)
208   Вызывает AttributeValidator.AddOptional(TEXT("axes"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
210 Иначе
212   Вызывает AttributeValidator.AddOptional(TEXT("noop_with_empty_axes"), ENNERuntimeRDGDataAttributeDataType::Int32)
214 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
216 Объявляет — FInputValidator InputValidator;
217 Вызывает InputValidator.SetTemplateCount(2)
218 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
219 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /*TemplateIdx*/ 1)
220 Вызывает InputValidator.AddRequired()
221 Если (FReduceOperator<ReduceOperatorType, Version>::bAxesAsInput)
223   Вызывает InputValidator.AddOptional(/*TemplateIdx*/ 1)
225 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
227 Возвращает bIsValid
```

<a id="sym-284396"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateReduceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 231 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateReduceOperator()
```

AST · строки 231–234

```
233 Возвращает new FReduceOperator<ReduceOperatorType, Version>()
```

<a id="sym-284397"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterReduceOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.cpp, строка 236 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterReduceOperators(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 236–262

```
238 Объявляет — using namespace UE::NNEHlslShaders::Internal;
241 Операция — #define OPS(Version) \ Registry.OpAdd({ {TEXT("ReduceL1"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::L1,Version>, ValidateReduceOperator<EReduceOperatorType::L1,Version>); \ Registry.OpAdd({ {TEXT("ReduceL2"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::L2,Version>, ValidateReduceOperator<EReduceOperatorType::L2,Version>); \ Registry.OpAdd({ {TEXT("ReduceLogSumExp"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::LogSumExp,Version>, ValidateReduceOperator<EReduceOperatorType::LogSumExp,Version>); \ Registry.OpAdd({ {TEXT("ReduceMax"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::Max,Version>, ValidateReduceOperator<EReduceOperatorType::Max,Version>); \ Registry.OpAdd({ {TEXT("ReduceMean"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::Average,Version>, ValidateReduceOperator<EReduceOperatorType::Average,Version>); \ Registry.OpAdd({ {TEXT("ReduceMin"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::Min,Version>, ValidateReduceOperator<EReduceOperatorType::Min,Version>); \ Registry.OpAdd({ {TEXT("ReduceProd"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::Prod,Version>, ValidateReduceOperator<EReduceOperatorType::Prod,Version>); \ Registry.OpAdd({ {TEXT("ReduceSum"), TEXT("Onnx")}, Version}, CreateReduceOperator<EReduceOperatorType::Sum,Version>, ValidateReduceOperator<EReduceOperatorType::Sum,Version>);
251 Вызывает OPS(1)
252 Вызывает OPS(11) Registry.OpAdd({ {TEXT("ReduceSum"), TEXT("Onnx")}, 13 }, CreateReduceOperator<EReduceOperatorType::Sum, 13>, ValidateReduceOperator<EReduceOperatorType::Sum, 13>)
255 Вызывает Registry.OpAdd({ {TEXT("ReduceMean"), TEXT("Onnx")}, 13 }, CreateReduceOperator<EReduceOperatorType::Average, 18>, ValidateReduceOperator<EReduceOperatorType::Average, 13>)
257 Вызывает Registry.OpAdd({ {TEXT("ReduceMean"), TEXT("Onnx")}, 18 }, CreateReduceOperator<EReduceOperatorType::Average, 18>, ValidateReduceOperator<EReduceOperatorType::Average, 18>)
259 Операция — #undef OPS
261 Возвращает true
```

<a id="sym-284398"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterReduceOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReduce.h, строка 9 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterReduceOperators(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284397)

<a id="sym-284399"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReshape::FReshape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 22 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FReshape::FReshape()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-284400"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReshape::~FReshape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 23 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FReshape::~FReshape()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284401"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReshape::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 29 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FReshape::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 29–60

```
31 Вызывает check(InputTensors.Num() == 2)
32 Вызывает check(OutputTensors.Num() == 1)
34 Объявляет — const FTensor& X = *InputTensors[0];
35 Объявляет — const FTensor& ShapeTensor = *InputTensors[1];
36 Объявляет — TArray<uint32> OutputShapeData;
38 Вызывает check(ShapeTensor.GetDataType() == ENNETensorDataType::Int64)
40 Если (!ShapeTensor.HasPreparedData())
42   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Reshape: Input 'Shape' (name: %ls) should be constant for shape inference to succeed, however it is not.", *ShapeTensor.GetName())
43   Возвращает -1
46 Если (!ShapeHelper::Reshape::ReshapeTensor<int64>(X.GetShape(), ShapeTensor, bAllowZero, OutputShapeData))
48   Возвращает -1
51 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
53 Вызывает OutputTensors[0]->SetShape(OutputShape)
54 Если (X.HasPreparedData())
56   Вызывает OutputTensors[0]->SetPreparedData<uint8>(X.GetPreparedData<uint8>())
59 Возвращает 0
```

<a id="sym-284402"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReshape::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 62 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FReshape::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 62–70

```
64 Вызывает check(InputTensorDescs.Num() == 2)
65 Вызывает check(OutputTensorDescs.Num() == 1)
67 Записывает в bAllowZero значение (bool) (Attributes.GetValueOrDefault<int32>(TEXT("allowzero"), 0))
69 Возвращает true
```

<a id="sym-284403"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FReshape::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 72 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FReshape::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 72–85

```
74 Вызывает check(InputTensors.Num() == 2)
75 Вызывает check(OutputTensors.Num() == 1)
76 Вызывает check(InputTensors[0] != nullptr)
77 Вызывает check(OutputTensors[0] != nullptr)
79 Объявляет — const FTensorRDG& Data = *InputTensors[0];
80 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
82 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorReshape, "NNE.Operator.Hlsl.Reshape")
84 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Data.GetBuffer())
```

<a id="sym-284404"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateReshapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 88 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateReshapeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputReshapes)
```

AST · строки 88–117

```
90 Объявляет — bool bIsValid = true;
92 Объявляет — FAttributeValidator AttributeValidator;
93 Вызывает AttributeValidator.AddOptional(TEXT("allowzero"), ENNERuntimeRDGDataAttributeDataType::Int32)
94 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
96 Объявляет — FInputValidator InputValidator;
97 Вызывает InputValidator.SetTemplateCount(2)
98 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
99 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
100 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
101 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
102 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
103 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
104 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
105 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
106 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
107 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
108 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
109 Вызывает InputValidator.AddRequired()
111 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, 1)
112 Вызывает InputValidator.AddRequired(1)
114 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
116 Возвращает bIsValid
```

<a id="sym-284405"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateReshapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 119 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateReshapeOperator()
```

AST · строки 119–122

```
121 Возвращает new FReshape()
```

<a id="sym-284406"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterReshapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.cpp, строка 124 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterReshapeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 124–132

```
127 Вызывает Registry.OpAdd({{TEXT("Reshape"), TEXT("Onnx")}, 5}, CreateReshapeOperator, ValidateReshapeOperator)
128 Вызывает Registry.OpAdd({{TEXT("Reshape"), TEXT("Onnx")}, 13}, CreateReshapeOperator, ValidateReshapeOperator)
129 Вызывает Registry.OpAdd({{TEXT("Reshape"), TEXT("Onnx")}, 14}, CreateReshapeOperator, ValidateReshapeOperator)
130 Вызывает Registry.OpAdd({{TEXT("Reshape"), TEXT("Onnx")}, 19}, CreateReshapeOperator, ValidateReshapeOperator)
131 Возвращает true
```

<a id="sym-284407"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterReshapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGReshape.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterReshapeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284406)

<a id="sym-284408"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FResize::FResize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 27 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FResize::FResize()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-284409"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FResize::~FResize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 28 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FResize::~FResize()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284410"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FResize::KeepAspectRatioPolicyFromString

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 39 · function

```
EKeepAspectRatioPolicy UE::NNERuntimeRDG::Private::Hlsl::FResize::KeepAspectRatioPolicyFromString(const TCHAR * StringVal)
```

AST · строки 39–47

```
41 Объявляет — EKeepAspectRatioPolicy OutValue = EKeepAspectRatioPolicy::Stretch;
42 Если (FCString::Stricmp(StringVal, TEXT("stretch")) == 0)
42   Записывает в OutValue значение EKeepAspectRatioPolicy::Stretch
43 Иначе
43   Если (FCString::Stricmp(StringVal, TEXT("not_larger")) == 0)
43     Записывает в OutValue значение EKeepAspectRatioPolicy::NotLarger
44   Иначе
44     Если (FCString::Stricmp(StringVal, TEXT("not_smaller")) == 0)
44       Записывает в OutValue значение EKeepAspectRatioPolicy::NotSmaller
46 Возвращает OutValue
```

<a id="sym-284411"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FResize::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 65 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FResize::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 65–171

```
67 Вызывает check(InputTensors.Num() >= 3 && InputTensors.Num() <= 4)
68 Вызывает check(OutputTensors.Num() == 1)
70 Объявляет — const FTensor& Input = *InputTensors[0];
71 Объявляет — const FTensor& Roi = *InputTensors[1];
73 Если (CoordTransMode == UE::NNEHlslShaders::Internal::ECoordTransMode::TfCropAndResize)
75   Если (!Roi.HasPreparedData())
77     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: `roi` tensor could not be made constant. (name %ls).", *Roi.GetName())
78     Возвращает -1
81   Записывает в RegionOfInterest значение Roi.GetPreparedData<float>()
83   Если (RegionOfInterest.Num() != 2 * Input.GetShape().Rank())
85     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: `roi` tensor (name %ls) must have 2 * N length.", *Roi.GetName())
86     Возвращает -1
90 Объявляет — TArray<uint32> OutputShapeData;
91 Вызывает OutputShapeData.SetNumUninitialized(Input.GetShape().Rank())
93 Вызывает ScalesData.SetNumUninitialized(Input.GetShape().Rank())
95 Если (InputTensors.Num() == 3)
97   Объявляет — const FTensor& Scales = *InputTensors[2];
98   Если (!Scales.HasPreparedData())
100     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: `scales` tensor could not be made constant. (name %ls).", *Scales.GetName())
101     Возвращает -1
104   Если (CoordTransMode == UE::NNEHlslShaders::Internal::ECoordTransMode::HalfPixelSymmetric)
106     Вызывает Adjustments.SetNumUninitialized(Input.GetShape().Rank())
109   Цикл — for (int32 Idx = 0; Idx < Input.GetShape().Rank(); ++Idx)
111     Записывает в OutputShapeData[Idx] значение (uint32) FMath::FloorToInt32( //NOTE: documentation erroneously says that for coordinate_transform_mode = tf_crop_and_resize the output shape should be computed as: // (float) Input.GetShape().GetData()[Idx] * (Roi.GetShape().GetData()[Idx + Input.GetShape().Rank()] - Roi.GetShape().GetData()[Idx]) * Scales.GetPreparedData<float>()[Idx] // however it should be computed like for any other coordinate_transform_mode: (float) Input.GetShape().GetData()[Idx] * Scales.GetPreparedData<float>()[Idx] )
118     Записывает в ScalesData[Idx] значение Scales.GetPreparedData<float>()[Idx]
120     Если (CoordTransMode == UE::NNEHlslShaders::Internal::ECoordTransMode::HalfPixelSymmetric)
122       Записывает в Adjustments[Idx] значение (float) OutputShapeData[Idx] / ((float) Input.GetShape().GetData()[Idx] * Scales.GetPreparedData<float>()[Idx])
127 Если (InputTensors.Num() == 4)
129   Объявляет — const FTensor& Sizes = *InputTensors[3];
130   Если (!Sizes.HasPreparedData())
132     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: `sizes` tensor could not be made constant. (name %ls).", *Sizes.GetName())
133     Возвращает -1
136   Объявляет — TArray<float> Ratios;
138   Вызывает Ratios.SetNumUninitialized(Input.GetShape().Rank())
139   Цикл — for (int32 Idx = 0; Idx < Input.GetShape().Rank(); ++Idx)
141     Записывает в Ratios[Idx] значение (float) Sizes.GetPreparedData<int64>()[Idx] / (float) Input.GetShape().GetData()[Idx]
144   Объявляет — float MinRatio = *Algo::MinElement(Ratios);
145   Объявляет — float MaxRatio = *Algo::MaxElement(Ratios);
147   Цикл — for (int32 Idx = 0; Idx < Input.GetShape().Rank(); ++Idx)
149     Выбор ветви — switch(KeepAspectRatioPolicy)
151       Ветка EKeepAspectRatioPolicy::Stretch
152         Записывает в OutputShapeData[Idx] значение Sizes.GetPreparedData<int64>()[Idx]
153         Выходит из ближайшего цикла или switch — break;
154       Ветка EKeepAspectRatioPolicy::NotLarger
155         Записывает в OutputShapeData[Idx] значение (uint32) FMath::RoundToInt32(MinRatio * Input.GetShape().GetData()[Idx])
156         Выходит из ближайшего цикла или switch — break;
157       Ветка EKeepAspectRatioPolicy::NotSmaller
158         Записывает в OutputShapeData[Idx] значение (uint32) FMath::RoundToInt32(MaxRatio * Input.GetShape().GetData()[Idx])
159         Выходит из ближайшего цикла или switch — break;
160     Операция — ;
162     Записывает в ScalesData[Idx] значение (float) OutputShapeData[Idx] / (float) Input.GetShape().GetData()[Idx]
167 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
168 Вызывает OutputTensors[0]->SetShape(OutputShape)
170 Возвращает 0
```

<a id="sym-284412"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FResize::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 173 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FResize::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 173–232

```
175 Вызывает check(InputTensorDescs.Num() >= 1 && InputTensorDescs.Num() <= 4)
176 Вызывает check(OutputTensorDescs.Num() == 1)
179 Если (Attributes.GetValueOrDefault<int32>(TEXT("antialias"), 0) == 1)
181   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: antialias not yet supported.")
182   Возвращает false
185 Записывает в Axes значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("axes"), TArray<int32>{})
187 Перебор — for (int32& Axis : Axes)
189   Если (Axis > InputTensorDescs[0].GetShape().Rank() || Axis < -InputTensorDescs[0].GetShape().Rank())
191     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: 'Axes' attribute should contain value be in the range [-r,r] with r being the rank of the input (name: %ls) however got %d while rank is %d.", *InputTensorDescs[0].GetName(), Axis, InputTensorDescs[0].GetShape().Rank())
192     Возвращает false
195   Если (Axis < 0)
197     Обновляет Axis операцией += с InputTensorDescs[0].GetShape().Rank()
202 Если (Axes.Num() != 0)
204   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: `axes` attribute not yet supported.")
205   Возвращает false
208 Записывает в CoordTransMode значение UE::NNEHlslShaders::Internal::FResizeCS::CoordTransModeFromString(*Attributes.GetValueOrDefault<FString>(TEXT("coordinate_transformation_mode"), TEXT("half_pixel")))
209 Записывает в CubicCoeffA значение Attributes.GetValueOrDefault<float>(TEXT("cubic_coeff_a"), -0.75f)
210 Записывает в ExcludeOutside значение Attributes.GetValueOrDefault<int32>(TEXT("exclude_outside"), 0)
212 Если (ExcludeOutside == 1)
214   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: `exclude_outside` attribute not yet supported.")
215   Возвращает false
218 Записывает в ExtrapolationValue значение Attributes.GetValueOrDefault<float>(TEXT("extrapolation_value"), 0.0f)
219 Записывает в KeepAspectRatioPolicy значение KeepAspectRatioPolicyFromString(*Attributes.GetValueOrDefault<FString>(TEXT("keep_aspect_ratio_policy"), TEXT("stretch")))
220 Записывает в Mode значение UE::NNEHlslShaders::Internal::FResizeCS::ModeFromString(*Attributes.GetValueOrDefault<FString>(TEXT("mode"), TEXT("nearest")))
222 Если (Mode == UE::NNEHlslShaders::Internal::EMode::Cubic)
224   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Cubic interpolation not yet supported.")
225   Возвращает false
228 Записывает в NearestMode значение UE::NNEHlslShaders::Internal::FResizeCS::NearestModeFromString(*Attributes.GetValueOrDefault<FString>(TEXT("nearest_mode"), TEXT("round_prefer_floor")))
229 Записывает в BufferPixelFormat значение UE::NNEHlslShaders::Internal::TensorDataTypeToPixelFormat(InputTensorDescs[0].GetDataType())
231 Возвращает true
```

<a id="sym-284413"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FResize::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 234 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FResize::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 234–306

```
236 Объявляет — using namespace UE::NNEHlslShaders::Internal;
238 Вызывает check(InputTensors.Num() >= 1 && InputTensors.Num() <= 4)
239 Вызывает check(OutputTensors.Num() == 1)
240 Цикл — for(int Idx = 0; Idx < InputTensors.Num(); ++Idx)
242   Вызывает check(InputTensors[Idx] != nullptr)
244 Вызывает check(OutputTensors[0] != nullptr)
246 Объявляет — const FTensorRDG& Input = *InputTensors[0];
247 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
249 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorResize, "NNE.Operator.Hlsl.Resize")
251 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), BufferPixelFormat));
252 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), BufferPixelFormat));
254 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FResizeConstants::NUM_GROUP_THREADS);
257 Объявляет — FResizeCS::FParameters* Params = GraphBuilder.AllocParameters<FResizeCS::FParameters>();
259 Записывает в Params->Input значение InputSRV
260 Записывает в Params->Output значение OutputUAV
261 Записывает в Params->Num значение Output.GetVolume()
262 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FResizeConstants::NUM_GROUP_THREADS
264 Вызывает FillTensorStrideShaderParameters(Input, Params->InputTensorInfo, /*Idx*/0)
265 Вызывает FillTensorSizeShaderParameters(Input, Params->InputTensorInfo, /*Idx*/1)
266 Вызывает FillTensorStrideShaderParameters(Output, Params->OutputTensorInfo, /*Idx*/0)
267 Вызывает FillTensorSizeShaderParameters(Output, Params->OutputTensorInfo, /*Idx*/1)
269 Цикл — for(int DimIdx = 0; DimIdx < Input.GetShape().Rank(); ++DimIdx)
273   Если (CoordTransMode == UE::NNEHlslShaders::Internal::ECoordTransMode::HalfPixelSymmetric)
276     Записывает в Params->OutputTensorInfo[DimIdx][/*Idx*/ 2] значение BitCast<uint32>(Adjustments[DimIdx])
278   Записывает в Params->ScalesData[DimIdx][/*Idx*/ 0] значение ScalesData[DimIdx]
280   Если (CoordTransMode == UE::NNEHlslShaders::Internal::ECoordTransMode::TfCropAndResize)
283     Записывает в Params->InputTensorInfo[DimIdx][/*Idx*/ 2] значение BitCast<uint32>(RegionOfInterest[DimIdx])
285     Записывает в Params->InputTensorInfo[DimIdx][/*Idx*/ 3] значение BitCast<uint32>(RegionOfInterest[Input.GetShape().Rank() + DimIdx])
289 Объявляет — FResizeCS::FPermutationDomain PermutationVector;
290 Вызывает PermutationVector.Set<FResizeCS::FResizeNumDimensions>(Output.GetShape().Rank())
291 Вызывает PermutationVector.Set<FResizeCS::FMode>(Mode)
292 Вызывает PermutationVector.Set<FResizeCS::FNearestMode>(NearestMode)
293 Вызывает PermutationVector.Set<FResizeCS::FCoordTransMode>(CoordTransMode)
295 Объявляет — TShaderMapRef<FResizeCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
297 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorResize, "NNE.Operator.Hlsl.Resize")
299 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Resize.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284414"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateResizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 309 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateResizeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 309–405

```
311 Объявляет — using namespace UE::NNEHlslShaders::Internal;
313 Объявляет — bool bIsValid = true;
315 Объявляет — FAttributeValidator AttributeValidator;
316 Вызывает AttributeValidator.AddOptional(TEXT("antialias"), ENNERuntimeRDGDataAttributeDataType::Int32)
317 Вызывает AttributeValidator.AddOptional(TEXT("axes"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
318 Вызывает AttributeValidator.AddOptional(TEXT("coordinate_transformation_mode"), ENNERuntimeRDGDataAttributeDataType::String)
319 Вызывает AttributeValidator.AddOptional(TEXT("cubic_coeff_a"), ENNERuntimeRDGDataAttributeDataType::Float)
320 Вызывает AttributeValidator.AddOptional(TEXT("exclude_outside"), ENNERuntimeRDGDataAttributeDataType::Int32)
321 Вызывает AttributeValidator.AddOptional(TEXT("extrapolation_value"), ENNERuntimeRDGDataAttributeDataType::Float)
322 Вызывает AttributeValidator.AddOptional(TEXT("keep_aspect_ratio_policy"), ENNERuntimeRDGDataAttributeDataType::String)
323 Вызывает AttributeValidator.AddOptional(TEXT("mode"), ENNERuntimeRDGDataAttributeDataType::String)
324 Вызывает AttributeValidator.AddOptional(TEXT("nearest_mode"), ENNERuntimeRDGDataAttributeDataType::String)
325 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
327 Объявляет — FInputValidator InputValidator;
328 Вызывает InputValidator.SetTemplateCount(3)
329 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
330 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
331 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float, 1/*TemplateIdx*/)
332 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, 2/*TemplateIdx*/)
334 Вызывает InputValidator.AddRequired()
335 Вызывает InputValidator.AddOptional(1/*TemplateIdx*/)
336 Вызывает InputValidator.AddOptional(1/*TemplateIdx*/)
337 Вызывает InputValidator.AddOptional(2/*TemplateIdx*/)
339 Если (!InputValidator.Validate(InputTypes))
341   Возвращает false
344 Если (InputTypes.Num() < 3 || InputTypes.Num() > 4)
346   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Got a total of '%d' inputs but should be between 3 and 4.", InputTypes.Num())
347   Возвращает false
350 Если (InputShapes[0].Rank() < 1)
352   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Input tensor must have rank >= 1.")
353   Возвращает false
356 Если (InputTypes[1] != ENNETensorDataType::None)
358   Если (InputShapes[1].Rank() != 1)
360     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Roi tensor must be a 1-D tensor.")
361     Возвращает false
363   Объявляет — FString TransMode = AttributeMap.GetValueOrDefault<FString>(TEXT("coordinate_transformation_mode"), TEXT("half_pixel"));
364   Объявляет — bool IsCropAndResizeMode = FResizeCS::CoordTransModeFromString(*TransMode) == ECoordTransMode::TfCropAndResize;
365   Если (IsCropAndResizeMode && InputShapes[1].GetData()[0] != 2 * InputShapes[0].Rank())
367     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Roi tensor must have dimension 2*N (where N is the input rank) when `coordinate_transformation_mode` is `tf_crop_and_resize`.")
368     Возвращает false
372 Если (InputTypes.Num() == 3)
374   Если (InputShapes[2].Rank() != 1)
376     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Scales tensor must be a 1-D tensor.")
377     Возвращает false
379   Если (InputShapes[2].GetData()[0] != InputShapes[0].Rank())
381     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Scales tensor must have dimension N (where N is the input rank).")
382     Возвращает false
385 Иначе
387   Если (InputTypes[2] != ENNETensorDataType::None)
389     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Scales tensor must be empty (i.e. empty name and data type 'None') when Sizes is specified.")
390     Возвращает false
392   Если (InputShapes[3].Rank() != 1)
394     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Sizes tensor must be a 1-D tensor.")
395     Возвращает false
397   Если (InputShapes[3].GetData()[0] != InputShapes[0].Rank())
399     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Resize: Sizes tensor must have dimension N (where N is the input rank).")
400     Возвращает false
404 Возвращает bIsValid
```

<a id="sym-284415"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateResizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 407 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateResizeOperator()
```

AST · строки 407–410

```
409 Возвращает new FResize()
```

<a id="sym-284416"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterResizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.cpp, строка 412 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterResizeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 412–425

```
417 Ветка препроцессора — #if !PLATFORM_MAC
418   Вызывает Registry.OpAdd({{TEXT("Resize"), TEXT("Onnx")}, 10}, CreateResizeOperator, ValidateResizeOperator)
419   Вызывает Registry.OpAdd({{TEXT("Resize"), TEXT("Onnx")}, 11}, CreateResizeOperator, ValidateResizeOperator)
420   Вызывает Registry.OpAdd({{TEXT("Resize"), TEXT("Onnx")}, 13}, CreateResizeOperator, ValidateResizeOperator)
421   Вызывает Registry.OpAdd({{TEXT("Resize"), TEXT("Onnx")}, 18}, CreateResizeOperator, ValidateResizeOperator)
422   Вызывает Registry.OpAdd({{TEXT("Resize"), TEXT("Onnx")}, 19}, CreateResizeOperator, ValidateResizeOperator)
424 Возвращает true
```

<a id="sym-284417"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterResizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGResize.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterResizeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284416)

<a id="sym-284418"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FScatterND::FScatterND

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 24 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FScatterND::FScatterND()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-284419"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FScatterND::~FScatterND

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 25 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FScatterND::~FScatterND()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284420"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FScatterND::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 32 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FScatterND::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 32–74

```
34 Вызывает check(InputTensors.Num() == 3)
35 Вызывает check(OutputTensors.Num() == 1)
37 Объявляет — const FTensor& Input = *InputTensors[0];
38 Объявляет — TConstArrayView<uint32> InputShape = Input.GetShape().GetData();
39 Объявляет — const FTensor& Indices = *InputTensors[1];
40 Объявляет — TConstArrayView<uint32> IndicesShape = Indices.GetShape().GetData();
41 Объявляет — const FTensor& Updates = *InputTensors[2];
42 Объявляет — TConstArrayView<uint32> UpdatesShape = Updates.GetShape().GetData();
44 Если (IndicesShape.Last() > (uint32) InputShape.Num())
46   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ScatterND: Last dimension in the shape of `indices` (%d) must be less than input rank (%d).", IndicesShape.Last(), InputShape.Num())
47   Возвращает -1
49 Если (UpdatesShape.Num() != (IndicesShape.Num() - 1) + (InputShape.Num() - IndicesShape.Last()))
51   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ScatterND: Rank of `updates` should equal (q - 1) + (r - k), with q rank of `indices`, r rank of `data` and `k` last dimension of `indices`' shape.")
52   Возвращает -1
54 Если (!Algo::Compare( UpdatesShape.Slice(0, IndicesShape.Num() - 1), IndicesShape.Slice(0, IndicesShape.Num() - 1) ))
56   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ScatterND: Updates.shape[0:q-1] should match indices.shape[0:q-1].")
57   Возвращает -1
59 Если (!Algo::Compare( UpdatesShape.RightChop(IndicesShape.Num() - 1), InputShape.RightChop(IndicesShape.Last()) ))
61   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ScatterND: Updates.shape[q-1:] should match data.shape[k:].")
62   Возвращает -1
65 Если (Input.GetShape().Volume() > (uint64) MAX_int32)
67   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ScatterND: Only supports input tensors up to a volume of %u.", MAX_int32)
68   Возвращает -1
71 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::Make(InputShape))
73 Возвращает 0
```

<a id="sym-284421"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FScatterND::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 76 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FScatterND::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 76–88

```
78 Объявляет — using namespace UE::NNEHlslShaders::Internal;
79 Вызывает check(InputTensorDescs.Num() == 3)
80 Вызывает check(OutputTensorDescs.Num() == 1)
82 Объявляет — const NNE::FTensorDesc& InputDesc = InputTensorDescs[0];
83 Объявляет — const int32 InputRank = InputDesc.GetShape().Rank();
85 Записывает в ReductionType значение FScatterNDCS::ReductionFromString(*Attributes.GetValueOrDefault<FString>(TEXT("reduction"), TEXT("none")))
87 Возвращает true
```

<a id="sym-284422"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FScatterND::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 90 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FScatterND::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 90–158

```
92 Объявляет — using namespace UE::NNEHlslShaders::Internal;
94 Вызывает check(InputTensors.Num() == 3)
95 Вызывает check(OutputTensors.Num() == 1)
96 Вызывает check(InputTensors[0] != nullptr)
97 Вызывает check(InputTensors[1] != nullptr)
98 Вызывает check(InputTensors[2] != nullptr)
99 Вызывает check(OutputTensors[0] != nullptr)
101 Объявляет — const FTensorRDG& Input = *InputTensors[0];
102 Объявляет — const FTensorRDG& Indices = *InputTensors[1];
103 Объявляет — const FTensorRDG& Updates = *InputTensors[2];
104 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
107 Объявляет — const FRDGBufferSRVRef InputIndicesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Indices.GetBuffer(), PF_R32_SINT));
108 Объявляет — const FRDGBufferSRVRef InputUpdatesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Updates.GetBuffer(), PF_R32_FLOAT));
109 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
111 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Updates.GetVolume(), FScatterNDConstants::NUM_GROUP_THREADS);
114 Объявляет — FScatterNDCS::FParameters* Params = GraphBuilder.AllocParameters<FScatterNDCS::FParameters>();
116 Записывает в Params->InputIndices значение InputIndicesSRV
117 Записывает в Params->InputUpdates значение InputUpdatesSRV
118 Записывает в Params->Output значение OutputUAV
119 Записывает в Params->Num значение Updates.GetVolume()
120 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FScatterNDConstants::NUM_GROUP_THREADS
122 Вызывает FillTensorStrideShaderParameters(Input, Params->DataTensorInfo, /*Idx*/0)
123 Вызывает FillTensorSizeShaderParameters(Input, Params->DataTensorInfo, /*Idx*/1)
124 Операция — static_assert(NNE::FTensorShape::MaxRank <= NXRT_TENSORSTRIDEINFO_MAX_NUM_DIMENSIONS);
125 Объявляет — uint32 PartialIndexRank = Indices.GetShape().GetData().Last();
126 Вызывает check(PartialIndexRank <= (uint32) Input.GetShape().Rank())
127 Записывает в Params->PartialIndexRank значение PartialIndexRank
130 Объявляет — auto ComputeSliceSize = [] (TConstArrayView<uint32> DataShape, uint32 SliceStartIdx) -> uint32 { uint32 Res = 1; for(uint32 DimIdx = SliceStartIdx; DimIdx < (uint32) DataShape.Num(); ++DimIdx) { Res *= DataShape[DimIdx]; } return Res; };
139 Записывает в Params->SliceSize значение ComputeSliceSize(Input.GetShape().GetData(), PartialIndexRank)
141 Объявляет — FScatterNDCS::FPermutationDomain PermutationVector;
142 Вызывает PermutationVector.Set<FScatterNDCS::FScatterNDNumDimensions>(Output.GetShape().Rank())
143 Вызывает PermutationVector.Set<FScatterNDCS::FReduceType>(ReductionType)
145 Объявляет — TShaderMapRef<FScatterNDCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
147 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorScatterND, "NNE.Operator.Hlsl.ScatterND")
149 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Input.GetBuffer())
151 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.ScatterND.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284423"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FScatterND::Dispatch::__anon4db6dfbc0102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 131 · function

```
uint32 UE::NNERuntimeRDG::Private::Hlsl::FScatterND::Dispatch::__anon4db6dfbc0102(TConstArrayView<uint32> DataShape, uint32 SliceStartIdx)
```

Лямбда AST · строки 131–138

```
130 Захват лямбды — []
132 Объявляет — uint32 Res = 1;
133 Цикл — for(uint32 DimIdx = SliceStartIdx; DimIdx < (uint32) DataShape.Num(); ++DimIdx)
135   Обновляет Res операцией *= с DataShape[DimIdx]
137 Возвращает Res
```

<a id="sym-284424"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateScatterNDOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 161 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateScatterNDOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputScatterNDs)
```

AST · строки 161–179

```
163 Объявляет — bool bIsValid = true;
165 Объявляет — FAttributeValidator AttributeValidator;
166 Вызывает AttributeValidator.AddOptional(TEXT("reduction"), ENNERuntimeRDGDataAttributeDataType::String)
167 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
169 Объявляет — FInputValidator InputValidator;
170 Вызывает InputValidator.SetTemplateCount(2)
171 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
172 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /*TemplateIdx*/ 1)
173 Вызывает InputValidator.AddRequired()
174 Вызывает InputValidator.AddRequired(/*TemplateIdx*/ 1)
175 Вызывает InputValidator.AddRequired()
176 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
178 Возвращает bIsValid
```

<a id="sym-284425"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateScatterNDOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 181 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateScatterNDOperator()
```

AST · строки 181–184

```
183 Возвращает new FScatterND()
```

<a id="sym-284426"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterScatterNDOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.cpp, строка 186 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterScatterNDOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 186–194

```
189 Вызывает Registry.OpAdd({{TEXT("ScatterND"), TEXT("Onnx")}, 11}, CreateScatterNDOperator, ValidateScatterNDOperator)
190 Вызывает Registry.OpAdd({{TEXT("ScatterND"), TEXT("Onnx")}, 13}, CreateScatterNDOperator, ValidateScatterNDOperator)
191 Вызывает Registry.OpAdd({{TEXT("ScatterND"), TEXT("Onnx")}, 16}, CreateScatterNDOperator, ValidateScatterNDOperator)
192 Вызывает Registry.OpAdd({{TEXT("ScatterND"), TEXT("Onnx")}, 18}, CreateScatterNDOperator, ValidateScatterNDOperator)
193 Возвращает true
```

<a id="sym-284427"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterScatterNDOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGScatterND.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterScatterNDOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284426)

<a id="sym-284428"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FShape::FShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 18 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FShape::FShape()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-284429"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FShape::~FShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 19 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FShape::~FShape()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284430"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FShape::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 23 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FShape::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 23–46

```
25 Вызывает check(InputTensors.Num() == 1)
26 Вызывает check(OutputTensors.Num() == 1)
27 Вызывает check(OutputTensors[0]->GetDataType() == ENNETensorDataType::Int64)
29 Объявляет — const FTensor& X = *InputTensors[0];
31 Объявляет — TArray<uint32> OutputShapeData;
33 Вызывает OutputShapeData.Emplace(X.GetShape().Rank())
35 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
36 Объявляет — TArray<int64> OutputData;
38 Вызывает OutputTensors[0]->SetShape(OutputShape)
39 Цикл — for (int32 i = 0; i < X.GetShape().Rank(); ++i)
41   Вызывает OutputData.Emplace(X.GetShape().GetData()[i])
43 Вызывает OutputTensors[0]->SetPreparedData<int64>(OutputData)
45 Возвращает 0
```

<a id="sym-284431"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FShape::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 48 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FShape::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 48–60

```
50 Вызывает check(InputTensorDescs.Num() == 1)
51 Вызывает check(OutputTensorDescs.Num() == 1)
53 Если (OutputTensorDescs[0].GetDataType() != ENNETensorDataType::Int64)
55   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Shape: Should output a tensor of type Int64")
56   Возвращает false
59 Возвращает true
```

<a id="sym-284432"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FShape::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 62 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FShape::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

Передаёт управление UE_LOGF с аргументами LogNNERuntimeRDGHlsl, Warning, "Shape: Output should be constant and already uploaded to GPU memory. Dispatch should not need to be called.". Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Shape: Output should be constant and already uploaded to GPU memory. Dispatch should not need to be called.")
```

<a id="sym-284433"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateShapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 68 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateShapeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 68–91

```
70 Объявляет — bool bIsValid = true;
72 Объявляет — FAttributeValidator AttributeValidator;
73 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
75 Объявляет — FInputValidator InputValidator;
76 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
77 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
78 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
79 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
80 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
81 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
82 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
83 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
84 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
85 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
86 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
87 Вызывает InputValidator.AddRequired()
88 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
90 Возвращает bIsValid
```

<a id="sym-284434"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateShapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 93 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateShapeOperator()
```

AST · строки 93–96

```
95 Возвращает new FShape()
```

<a id="sym-284435"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterShapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.cpp, строка 98 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterShapeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 98–104

```
101 Вызывает Registry.OpAdd({{TEXT("Shape"), TEXT("Onnx")}, 1}, CreateShapeOperator, ValidateShapeOperator)
102 Вызывает Registry.OpAdd({{TEXT("Shape"), TEXT("Onnx")}, 13}, CreateShapeOperator, ValidateShapeOperator)
103 Возвращает true
```

<a id="sym-284436"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterShapeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGShape.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterShapeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284435)

<a id="sym-284437"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSize::FSize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 18 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FSize::FSize()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-284438"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSize::~FSize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 19 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FSize::~FSize()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284439"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSize::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 25 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FSize::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 25–39

```
27 Вызывает check(InputTensors.Num() == 1)
28 Вызывает check(OutputTensors.Num() == 1)
30 Объявляет — const FTensor& X = *InputTensors[0];
31 Объявляет — NNE::FTensorShape ScalarShape = NNE::FTensorShape::Make({});
32 Объявляет — TArray<int64> OutputData;
34 Вызывает OutputTensors[0]->SetShape(ScalarShape)
35 Вызывает OutputData.Add(X.GetShape().Volume())
36 Вызывает OutputTensors[0]->SetPreparedData<int64>(OutputData)
38 Возвращает 0
```

<a id="sym-284440"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSize::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 41 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSize::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 41–48

```
43 Вызывает check(InputTensorDescs.Num() == 1)
44 Вызывает check(OutputTensorDescs.Num() == 1)
45 Вызывает check(OutputTensorDescs[0].GetDataType() == ENNETensorDataType::Int64)
47 Возвращает true
```

<a id="sym-284441"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSize::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 50 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FSize::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

Передаёт управление UE_LOGF с аргументами LogNNERuntimeRDGHlsl, Warning, "Size: Output should be constant and already uploaded to GPU memory. Dispatch should not need to be called.". Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Size: Output should be constant and already uploaded to GPU memory. Dispatch should not need to be called.")
```

<a id="sym-284442"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateSizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 56 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateSizeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputSizes)
```

AST · строки 56–80

```
58 Объявляет — bool bIsValid = true;
60 Объявляет — FAttributeValidator AttributeValidator;
61 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
63 Объявляет — FInputValidator InputValidator;
64 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
65 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
66 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
67 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
68 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
69 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
70 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
71 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
72 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
73 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
74 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
75 Вызывает InputValidator.AddRequired()
77 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
79 Возвращает bIsValid
```

<a id="sym-284443"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateSizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 82 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateSizeOperator()
```

AST · строки 82–85

```
84 Возвращает new FSize()
```

<a id="sym-284444"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.cpp, строка 87 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSizeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 87–94

```
90 Вызывает Registry.OpAdd({{TEXT("Size"), TEXT("Onnx")}, 1}, CreateSizeOperator, ValidateSizeOperator)
91 Вызывает Registry.OpAdd({{TEXT("Size"), TEXT("Onnx")}, 13}, CreateSizeOperator, ValidateSizeOperator)
92 Вызывает Registry.OpAdd({{TEXT("Size"), TEXT("Onnx")}, 19}, CreateSizeOperator, ValidateSizeOperator)
93 Возвращает true
```

<a id="sym-284445"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSizeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSize.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSizeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284444)

<a id="sym-284446"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::FSlice

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 26 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FSlice::FSlice()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-284447"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::~FSlice

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 27 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FSlice::~FSlice()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284448"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::TryGetAttributesFromConstantTensors

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 40 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSlice::TryGetAttributesFromConstantTensors(TConstArrayView<FTensorRef> InputTensors)
```

AST · строки 40–118

```
42 Вызывает check(InputTensors.Num() >= 3 && InputTensors.Num() <= 5)
44 Если (InputTensors.Num() >= 4)
46   Если (!OperatorHelper::GetInt32ArrayFromConstTensor(AxesAttr, InputTensors[3]))
48     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Axes' input tensor (%ls) is only supported as a constant integer tensor but it is not.", *InputTensors[3]->GetName())
49     Возвращает false
51   Если (AxesAttr.Num() > InputTensors[0]->GetShape().Rank() || AxesAttr.Num() < 1)
53     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Axes' input tensor (%ls) contains %d elements but input rank is %d.", *InputTensors[3]->GetName(), AxesAttr.Num(), InputTensors[0]->GetShape().Rank())
54     Возвращает false
57 Иначе
59   Цикл — for (int32 Idx = 0; Idx < InputTensors[0]->GetShape().Rank(); ++Idx)
61     Вызывает AxesAttr.Add(Idx)
65 Объявляет — const int32 NumAxes = AxesAttr.Num();
67 Если (!OperatorHelper::GetInt32ArrayFromConstTensor(StartsAttr, InputTensors[1]))
69   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Starts' input tensor (%ls) is only supported as a constant integer tensor but it is not.", *InputTensors[1]->GetName())
70   Возвращает false
72 Если (StartsAttr.Num() != NumAxes)
74   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Starts' input tensor (%ls) contains %d elements but number of axes is %d.", *InputTensors[1]->GetName(), StartsAttr.Num(), NumAxes)
75   Возвращает false
78 Если (!OperatorHelper::GetInt32ArrayFromConstTensor(EndsAttr, InputTensors[2]))
80   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Ends' input tensor (%ls) is only supported as a constant integer tensor but it is not.", *InputTensors[2]->GetName())
81   Возвращает false
83 Если (EndsAttr.Num() != NumAxes)
85   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Ends' input tensor (%ls) contains %d elements but number of axes is %d.", *InputTensors[2]->GetName(), EndsAttr.Num(), NumAxes)
86   Возвращает false
91 Если (InputTensors.Num() == 5)
93   Если (!OperatorHelper::GetInt32ArrayFromConstTensor(StepsAttr, InputTensors[4]))
95     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Steps' input tensor (%ls) is only supported as a constant integer tensor but it is not.", *InputTensors[4]->GetName())
96     Возвращает false
98   Если (StepsAttr.Num() != NumAxes)
100     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Steps' input tensor (%ls) contains %d elements but number of axes is %d.", *InputTensors[4]->GetName(), StepsAttr.Num(), NumAxes)
101     Возвращает false
103   Перебор — for(const int32 Value : StepsAttr)
105     Если (Value == 0)
107       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: 'Steps' tensor (%ls) can only contain non-0 integers.", *InputTensors[4]->GetName())
108       Возвращает false
112 Иначе
114   Вызывает StepsAttr.Init(1, AxesAttr.Num())
117 Возвращает true
```

<a id="sym-284449"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::ComputeStartAndEndFromInputShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 120 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FSlice::ComputeStartAndEndFromInputShape(TConstArrayView<uint32> InputShapeData)
```

AST · строки 120–179

```
122 Объявляет — const int32 InputRank = InputShapeData.Num();
124 Вызывает check(AxesAttr.Num() <= InputRank)
125 Вызывает check(AxesAttr.Num() == StartsAttr.Num())
126 Вызывает check(AxesAttr.Num() == EndsAttr.Num())
127 Вызывает check(AxesAttr.Num() == StepsAttr.Num())
129 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>>& Axes(AxesAttr);
130 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>>& Starts(StartsAttr);
131 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>>& Ends(EndsAttr);
132 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>>& Steps(StepsAttr);
135 Вызывает Start.SetNum(InputRank)
136 Вызывает End.SetNum(InputRank)
137 Вызывает Step.SetNum(InputRank)
138 Цикл — for (int32 i = 0; i < InputRank; ++i)
140   Записывает в Start[i] значение 0
141   Записывает в End[i] значение InputShapeData[i]
142   Записывает в Step[i] значение 1
144 Цикл — for (int32 i = 0; i < Axes.Num(); ++i)
146   Если (Axes[i] < 0)
148     Обновляет Axes[i] операцией += с InputRank
151 Цикл — for (int32 i = 0; i < Starts.Num(); ++i)
153   Если (Starts[i] < 0)
155     Обновляет Starts[i] операцией += с InputShapeData[Axes[i]]
158 Цикл — for (int32 i = 0; i < Ends.Num(); ++i)
160   Если (Ends[i] < 0)
162     Обновляет Ends[i] операцией += с InputShapeData[Axes[i]]
165 Цикл — for (int32 i = 0; i < Axes.Num(); ++i)
167   Если (Steps[i] > 0)
169     Записывает в Start[Axes[i]] значение FMath::Clamp(Starts[i], 0, InputShapeData[Axes[i]])
170     Записывает в End[Axes[i]] значение FMath::Clamp(Ends[i], 0, InputShapeData[Axes[i]])
172   Иначе
174     Записывает в Start[Axes[i]] значение FMath::Clamp(Starts[i], 0, InputShapeData[Axes[i]] - 1)
175     Записывает в End[Axes[i]] значение FMath::Clamp(Ends[i], -1, InputShapeData[Axes[i]] - 1)
177   Записывает в Step[Axes[i]] значение Steps[i]
```

<a id="sym-284450"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 183 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FSlice::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 183–233

```
185 Вызывает check(OutputTensors.Num() == 1)
187 Если (OpVersion == 1)
189   Вызывает check(InputTensors.Num() == 1)
191 Иначе
193   Вызывает check(InputTensors.Num() >= 3 && InputTensors.Num() <= 5)
194   Если (!TryGetAttributesFromConstantTensors(InputTensors))
196     Возвращает -1
200 Объявляет — TConstArrayView<uint32> InputShapeData(InputTensors[0]->GetShape().GetData());
201 Объявляет — const int32 InputRank = InputShapeData.Num();
203 Вызывает ComputeStartAndEndFromInputShape(InputShapeData)
205 Объявляет — TArray<uint32> OutputShapeData;
207 Вызывает OutputShapeData.Reserve(InputRank)
208 Цикл — for (int32 Idx = 0; Idx < InputRank; ++Idx)
210   Объявляет — int32 RangeSize = Step[Idx] > 0 ? End[Idx] - Start[Idx] : Start[Idx] - End[Idx];
211   Если (RangeSize < 1)
213     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: Start (tensor: %ls) and end (tensor: %ls) indices are incompatible with step direction for dimension %d.", *InputTensors[1]->GetName(), *InputTensors[2]->GetName(), Idx)
214     Возвращает -1
216   Объявляет — uint32 OutDimSize = FMath::DivideAndRoundUp(RangeSize, FMath::Abs(Step[Idx]));
217   Вызывает OutputShapeData.Add(OutDimSize)
220 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
222 Вызывает OutputTensors[0]->SetShape(OutputShape)
224 Вызывает CPUHelper::Slice::Apply(*InputTensors[0], *OutputTensors[0], Start, Step)
226 Если (InputTensors[0]->HasPreparedData() && !OutputTensors[0]->HasPreparedData())
228   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: Output tensor (%ls) could not be constant-folded from input.", *OutputTensors[0]->GetName())
229   Возвращает -1
232 Возвращает 0
```

<a id="sym-284451"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 235 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSlice::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 235–270

```
237 Вызывает check(OutputTensorDescs.Num() == 1)
239 Если (OpVersion == 1)
241   Вызывает check(InputTensorDescs.Num() == 1)
243   Записывает в EndsAttr значение Attributes.GetValue<TArray<int32>>(TEXT("ends"))
244   Записывает в StartsAttr значение Attributes.GetValue<TArray<int32>>(TEXT("starts"))
246   Объявляет — TArray<int32> AxesDefault;
248   Цикл — for (int32 i = 0; i < StartsAttr.Num(); ++i)
250     Вызывает AxesDefault.Add(i)
253   Записывает в AxesAttr значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("axes"), AxesDefault)
255   Если (EndsAttr.Num() != StartsAttr.Num() || AxesAttr.Num() != StartsAttr.Num())
257     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Slice: Starts, Ends and Axes must be of the same size.")
258     Возвращает false
261   Вызывает StepsAttr.Init(1, AxesAttr.Num())
263 Иначе
265   Вызывает check(InputTensorDescs.Num() >= 3 && InputTensorDescs.Num() <= 5)
269 Возвращает true
```

<a id="sym-284452"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSlice::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 272 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FSlice::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 272–317

```
274 Объявляет — using namespace UE::NNEHlslShaders::Internal;
276 Вызывает check(InputTensors.Num() >= 1)
277 Вызывает check(OutputTensors.Num() == 1)
278 Вызывает check(InputTensors[0] != nullptr)
279 Вызывает check(OutputTensors[0] != nullptr)
281 Объявляет — const FTensorRDG& Input = *InputTensors[0];
282 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
283 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
284 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
285 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FSliceConstants::NUM_GROUP_THREADS);
288 Объявляет — FSliceCS::FParameters* Params = GraphBuilder.AllocParameters<FSliceCS::FParameters>();
289 Записывает в Params->Input значение InputSRV
290 Записывает в Params->Output значение OutputUAV
291 Записывает в Params->Num значение Output.GetVolume()
292 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FSliceConstants::NUM_GROUP_THREADS
293 Вызывает FillTensorStrideShaderParameters(Input, Params->TensorInfo, 0)
294 Вызывает FillTensorStrideShaderParameters(Output, Params->TensorInfo, 1)
295 Операция — static_assert(NNE::FTensorShape::MaxRank <= NXRT_TENSORSTRIDEINFO_MAX_NUM_DIMENSIONS);
296 Вызывает check(Start.Num() == Input.GetShape().Rank())
297 Цикл — for (int32 DimIdx = 0; DimIdx < Input.GetShape().Rank(); ++DimIdx)
299   Записывает в Params->TensorInfo[DimIdx][/*SlotIdx*/ 2] значение static_cast<uint32>(Start[DimIdx])
300   Записывает в Params->TensorInfo[DimIdx][/*SlotIdx*/ 3] значение BitCast<uint32>(Step[DimIdx])
303 Объявляет — FSliceCS::FPermutationDomain PermutationVector;
304 Вызывает PermutationVector.Set<FSliceCS::FSliceNumDimensions>(Output.GetShape().Rank())
306 Объявляет — TShaderMapRef<FSliceCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
308 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorSlice, "NNE.Operator.Hlsl.Slice")
310 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Slice.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284453"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateSliceOperatorOpset1

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 320 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateSliceOperatorOpset1(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputSlices)
```

AST · строки 320–339

```
322 Объявляет — bool bIsValid = true;
324 Объявляет — FAttributeValidator AttributeValidator;
325 Вызывает AttributeValidator.AddOptional(TEXT("axes"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
326 Вызывает AttributeValidator.AddRequired(TEXT("ends"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
327 Вызывает AttributeValidator.AddRequired(TEXT("starts"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
328 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
330 Объявляет — FInputValidator InputValidator;
331 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
332 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
333 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
334 Вызывает InputValidator.AddRequired()
336 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
338 Возвращает bIsValid
```

<a id="sym-284454"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateSliceOperatorOpset10To13

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 341 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateSliceOperatorOpset10To13(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputSlices)
```

AST · строки 341–366

```
343 Объявляет — bool bIsValid = true;
345 Объявляет — FAttributeValidator AttributeValidator;
346 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
348 Объявляет — FInputValidator InputValidator;
349 Вызывает InputValidator.SetTemplateCount(2)
351 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float, 0)
352 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, 0)
353 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, 0)
354 Вызывает InputValidator.AddRequired(0)
356 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32, 1)
357 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, 1)
358 Вызывает InputValidator.AddRequired(1)
359 Вызывает InputValidator.AddRequired(1)
360 Вызывает InputValidator.AddOptional(1)
361 Вызывает InputValidator.AddOptional(1)
363 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
365 Возвращает bIsValid
```

<a id="sym-284455"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateSliceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 369 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateSliceOperator()
```

AST · строки 369–372

```
371 Возвращает new FSlice<OpsetVersion>()
```

<a id="sym-284456"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSliceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.cpp, строка 374 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSliceOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 374–382

```
377 Вызывает Registry.OpAdd({ {TEXT("Slice"), TEXT("Onnx")}, 1 }, CreateSliceOperator<1>, ValidateSliceOperatorOpset1)
378 Вызывает Registry.OpAdd({ {TEXT("Slice"), TEXT("Onnx")}, 10 }, CreateSliceOperator<10>, ValidateSliceOperatorOpset10To13)
379 Вызывает Registry.OpAdd({ {TEXT("Slice"), TEXT("Onnx")}, 11 }, CreateSliceOperator<11>, ValidateSliceOperatorOpset10To13)
380 Вызывает Registry.OpAdd({ {TEXT("Slice"), TEXT("Onnx")}, 13 }, CreateSliceOperator<13>, ValidateSliceOperatorOpset10To13)
381 Возвращает true
```

<a id="sym-284457"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSliceOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSlice.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSliceOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284456)

<a id="sym-284458"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::FSoftmax

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 26 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::FSoftmax()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284459"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::~FSoftmax

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 27 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::~FSoftmax()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284460"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 35 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 35–45

```
37 Вызывает check(InputTensors.Num() == 1)
38 Вызывает check(OutputTensors.Num() == 1)
40 Объявляет — const NNE::FTensorShape& InputShape = InputTensors[0]->GetShape();
42 Вызывает OutputTensors[0]->SetShape(InputShape)
44 Возвращает 0
```

<a id="sym-284461"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 47 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 47–81

```
49 Вызывает check(InputTensorDescs.Num() == 1)
50 Вызывает check(OutputTensorDescs.Num() == 1)
52 Объявляет — const int32 InputDimensions = InputTensorDescs[0].GetShape().Rank();
54 Если (Version <= 11 && InputDimensions < 2)
56   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Softmax: Input tensor should be at least 2-D (but got rank %d)", InputDimensions)
57   Возвращает false
60 Если (InputTensorDescs[0].GetShape().Rank() != OutputTensorDescs[0].GetShape().Rank())
62   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Softwax: Output should have the same rank as the input.")
63   Возвращает false
66 Объявляет — const int32 AxisLow = -InputDimensions;
67 Объявляет — const int32 AxisHigh = InputDimensions - 1;
69 Записывает в Axis значение Attributes.GetValueOrDefault<int32>(TEXT("axis"), Version <= 11 ? 1 : -1)
70 Если (Axis < AxisLow || AxisHigh < Axis)
72   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Softmax: Invalid axis (should in the interval [%d, %d], but got %d)", AxisLow, AxisHigh, Axis)
73   Возвращает false
75 Если (Axis < 0)
77   Обновляет Axis операцией += с InputDimensions
80 Возвращает true
```

<a id="sym-284462"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 83 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FSoftmax::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 83–147

```
85 Объявляет — using namespace UE::NNEHlslShaders::Internal;
87 Вызывает check(InputTensors.Num() == 1)
88 Вызывает check(OutputTensors.Num() == 1)
89 Вызывает check(InputTensors[0] != FTensorRDGRef{})
90 Вызывает check(OutputTensors[0] != FTensorRDGRef{})
92 Объявляет — const FTensorRDG& Input = *InputTensors[0];
93 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
95 Вызывает check(Input.GetVolume() == Output.GetVolume())
97 Объявляет — const NNE::FTensorShape& InputShape = Input.GetShape();
99 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorSoftmax, "NNE.Operator.Hlsl.Softmax")
102 Объявляет — TReduceCS::FParameters* ReduceParameters = GraphBuilder.AllocParameters<TReduceCS::FParameters>();
103 Вызывает TReduceCS::FillInParameters(InputShape.GetData(), Axis, ReduceParameters)
104 Если (Version <= 11)
106   Обновляет ReduceParameters->AxisSize операцией *= с ReduceParameters->NumElemAfterAxis
107   Записывает в ReduceParameters->NumElemAfterAxis значение 1
109 Объявляет — const FRDGBufferDesc SumExpBufferDesc = FRDGBufferDesc::CreateBufferDesc( Output.GetElementByteSize(), Version <= 11 ? ReduceParameters->NumElemBeforeAxis : ReduceParameters->NumElemBeforeAxis * ReduceParameters->NumElemAfterAxis );
117 Объявляет — FRDGBufferRef SumExpBuffer = GraphBuilder.CreateBuffer(SumExpBufferDesc, TEXT("NNE.Operator.Hlsl.Softmax.TempBuffer"), ERDGBufferFlags::None);
119 Вызывает TReduceCS::EnqueueRDG(GraphBuilder, ReduceParameters, Input.GetBuffer(), SumExpBuffer, EReduceOperatorType::SumExp)
122 Объявляет — const int32 NumElements = Input.GetVolume();
123 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(NumElements, FSoftmaxConstants::NUM_GROUP_THREADS);
124 Объявляет — TSoftmaxCS::FParameters* SoftmaxParameters = GraphBuilder.AllocParameters<TSoftmaxCS::FParameters>();
125 Записывает в SoftmaxParameters->AxisSize значение ReduceParameters->AxisSize
126 Если (Version >= 13)
128   Записывает в SoftmaxParameters->AfterAxisSize значение ReduceParameters->NumElemAfterAxis
130 Записывает в SoftmaxParameters->Num значение NumElements
131 Записывает в SoftmaxParameters->ThreadCountX значение ThreadGroupCount.X * FSoftmaxConstants::NUM_GROUP_THREADS
132 Записывает в SoftmaxParameters->Input значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT))
133 Записывает в SoftmaxParameters->InputSumExp значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SumExpBuffer, PF_R32_FLOAT))
134 Записывает в SoftmaxParameters->Output значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT))
135 Объявляет — TSoftmaxCS::FPermutationDomain PermutationVector;
136 Вызывает PermutationVector.Set<TSoftmaxCS::FSoftmaxType>(SoftmaxOperatorType)
137 Вызывает PermutationVector.Set<TSoftmaxCS::FSingleDimension>(Version >= 13)
138 Объявляет — TShaderMapRef<TSoftmaxCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
140 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Softmax.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, SoftmaxParameters, ThreadGroupCount)
```

<a id="sym-284463"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateSoftmaxOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 150 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateSoftmaxOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 150–166

```
152 Объявляет — bool bIsValid = true;
156 Объявляет — FAttributeValidator AttributeValidator;
157 Вызывает AttributeValidator.AddOptional(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
158 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
160 Объявляет — FInputValidator InputValidator;
161 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
162 Вызывает InputValidator.AddRequired()
163 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
165 Возвращает bIsValid
```

<a id="sym-284464"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateSoftmaxOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 169 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateSoftmaxOperator()
```

AST · строки 169–172

```
171 Возвращает new FSoftmax<SoftmaxOperatorType, Version>()
```

<a id="sym-284465"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSoftmaxOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.cpp, строка 174 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSoftmaxOperator(FOperatorRegistryHlsl & Registry)
```

AST с фрагментами · строки 174–188

```
177 Операция — #define OPS(Version) \ Registry.OpAdd({ {TEXT("Softmax"), TEXT("Onnx")}, Version }, CreateSoftmaxOperator<NNEHlslShaders::Internal::ESoftmaxOperatorType::SOFTMAX, Version>, ValidateSoftmaxOperator); \ Registry.OpAdd({ {TEXT("LogSoftmax"), TEXT("Onnx")}, Version }, CreateSoftmaxOperator<NNEHlslShaders::Internal::ESoftmaxOperatorType::LOG_SOFTMAX, Version>, ValidateSoftmaxOperator);
181 Вызывает OPS(1)
182 Вызывает OPS(11)
183 Вызывает OPS(13)
185 Операция — #undef OPS
187 Возвращает true
```

<a id="sym-284466"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSoftmaxOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSoftmax.h, строка 9 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSoftmaxOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284465)

<a id="sym-284467"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::FSplitOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 26 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::FSplitOperator()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-284468"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::~FSplitOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 27 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::~FSplitOperator()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284469"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::CheckSplitsSum

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 32 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::CheckSplitsSum(const NNE::FTensorShape & InputShape)
```

AST · строки 32–36

```
34 Объявляет — int64 SumToCheck = Algo::Accumulate(Splits, /*Init*/ 0);
35 Возвращает InputShape.GetData()[Axis] == (uint32) SumToCheck
```

<a id="sym-284470"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 40 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 40–94

```
42 Объявляет — using namespace UE::NNEHlslShaders::Internal;
44 Вызывает check(InputTensors.Num() >= 1 && InputTensors.Num() <= 2)
45 Вызывает check(OutputTensors.Num() >= 1)
47 Объявляет — const NNE::FTensorShape& InputShape = InputTensors[0]->GetShape();
49 Если (Version >= 13 && InputTensors.Num() == 2)
51   Объявляет — const FTensor& SplitTensor = *InputTensors[1];
52   Если (!SplitTensor.HasPreparedData())
54     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Split: split tensor need to be CPU-constant in order to compute output shapes.")
55     Возвращает -1
58   Записывает в Splits значение SplitTensor.GetPreparedData<int64>()
62 Если (Splits.IsEmpty())
64   Вызывает Splits.Init(InputShape.GetData()[Axis] / OutputTensors.Num(), OutputTensors.Num())
65   Обновляет Splits.Last() операцией += с InputShape.GetData()[Axis] % OutputTensors.Num()
68 Если (!CheckSplitsSum(InputShape))
70   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Split: Sum of split values not equal to split axis' dimension.")
71   Возвращает -1
74 Если (Splits.Num() > FSplitConstants::MAX_NUM_SPLITS)
76   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Split: Number of splits (%d) exceeds maximum allowed (%d).", Splits.Num(), FSplitConstants::MAX_NUM_SPLITS)
77   Возвращает -1
80 Если (OutputTensors.Num() != Splits.Num())
82   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Split: Number of output tensors differs from number of splits provided.")
83   Возвращает -1
86 Цикл — for(int32 Idx = 0; Idx < OutputTensors.Num(); Idx++)
88   Объявляет — TArray<uint32, TInlineAllocator<NNE::FTensorShape::MaxRank>> OutputShape {InputShape.GetData()};
89   Записывает в OutputShape[Axis] значение (uint32) Splits[Idx]
90   Вызывает OutputTensors[Idx]->SetShape(NNE::FTensorShape::Make(OutputShape))
93 Возвращает 0
```

<a id="sym-284471"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 96 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 96–138

```
99 Вызывает check(InputTensorDescs.Num() >= 1 && InputTensorDescs.Num() <= 2)
101 Объявляет — const int32 InputRank = InputTensorDescs[0].GetShape().Rank();
102 Записывает в Axis значение Attributes.GetValueOrDefault<int32>(TEXT("axis"), Axis)
103 Если (Axis > InputRank || Axis < -InputRank)
105   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Split: Attribute 'Axis' should be in the range [-r,r] with r being the rank of the input (name: %ls) however got %d while rank is %d.", *InputTensorDescs[0].GetName(), Axis, InputRank)
106   Возвращает false
109 Если (Axis < 0)
111   Обновляет Axis операцией += с InputRank
114 Если (Version >= 18)
116   Вызывает check( ((bool) Attributes.GetAttributeValue(TEXT("num_outputs"))) != (InputTensorDescs.Num() == 2) )
119 Если (Version >= 18 && Attributes.GetAttributeValue(TEXT("num_outputs")))
121   Объявляет — const int32 NumOutputs = Attributes.GetValue<int32>(TEXT("num_outputs"));
122   Если (OutputTensorDescs.Num() != NumOutputs)
124     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Split: Attribute 'num_outputs' doesn't match number of output tensors. Value: %d. Number of output tensors: %d.", NumOutputs, OutputTensorDescs.Num())
125     Возвращает false
129 Если (Version < 13 && Attributes.GetAttributeValue(TEXT("split")))
131   Перебор — for(const int32& Length : Attributes.GetValue<TArray<int32>>(TEXT("split")))
133     Вызывает Splits.Add((int64) Length)
137 Возвращает true
```

<a id="sym-284472"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 141 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 141–192

```
143 Объявляет — using namespace UE::NNEHlslShaders::Internal;
145 Вызывает check(InputTensors.Num() >= 1 && InputTensors.Num() <= 2)
146 Вызывает check(OutputTensors.Num() == Splits.Num())
149 Объявляет — FSplitCS::FParameters* Params = GraphBuilder.AllocParameters<FSplitCS::FParameters>();
150 Объявляет — const FTensorRDG& Input = *InputTensors[0];
151 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
152 Записывает в Params->Input значение InputSRV
153 Вызывает FillTensorStrideShaderParameters(Input, Params->InputTensorInfo, /*Idx*/ 0)
154 Вызывает FillTensorSizeShaderParameters(Input, Params->InputTensorInfo, /*Idx*/ 1)
155 Цикл — for(int32 TensorIdx = 0; TensorIdx < OutputTensors.Num(); TensorIdx++)
157   Объявляет — const FTensorRDG& Output = *OutputTensors[TensorIdx];
158   Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
159   Записывает в Params->Output[TensorIdx] значение OutputUAV
161   Объявляет — FTensorInfoParamArraySpan TensorInfoParamArraySpan { /*ArrayAtFunction*/ [&Params](uint32 Idx) -> FUintVector4& { return Params->OutputTensorInfo[Idx]; }, /*Offset*/ TensorIdx * FSplitConstants::MAX_NUM_DIMENSIONS };
166   Вызывает FillTensorStrideShaderParameters(Output, TensorInfoParamArraySpan, /*Idx*/ 0)
167   Вызывает FillTensorSizeShaderParameters(Output, TensorInfoParamArraySpan, /*Idx*/ 1)
169 Записывает в Params->Num значение Input.GetVolume()
171 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Input.GetVolume(), FSplitConstants::NUM_GROUP_THREADS);
172 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FSplitConstants::NUM_GROUP_THREADS
174 Объявляет — FSplitCS::FPermutationDomain PermutationVector;
175 Вызывает PermutationVector.Set<FSplitCS::FSplitRank>((int32) InputTensors[0]->GetShape().Rank())
176 Вызывает PermutationVector.Set<FSplitCS::FSplitAxis>(Axis)
177 Вызывает PermutationVector.Set<FSplitCS::FSplitNumSplits>(Splits.Num())
180 Объявляет — TShaderMapRef<FSplitCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
182 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorSplit, "NNE.Operator.Hlsl.Split")
184 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Split.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284473"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::Dispatch::__anoncef1cd800102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 162 · function

```
FUintVector4 & UE::NNERuntimeRDG::Private::Hlsl::FSplitOperator::Dispatch::__anoncef1cd800102()
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [&Params]
162 Возвращает Params->OutputTensorInfo[Idx]
```

<a id="sym-284474"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateSplitOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 196 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateSplitOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 196–229

```
198 Объявляет — bool bIsValid = true;
200 Объявляет — FAttributeValidator AttributeValidator;
201 Вызывает AttributeValidator.AddOptional(TEXT("axis"), ENNERuntimeRDGDataAttributeDataType::Int32)
202 Если (Version < 13)
204   Вызывает AttributeValidator.AddOptional(TEXT("split"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
206 Если (Version >= 18)
208   Вызывает AttributeValidator.AddOptional(TEXT("num_outputs"), ENNERuntimeRDGDataAttributeDataType::Int32)
210 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
212 Объявляет — FInputValidator InputValidator;
213 Вызывает InputValidator.SetTemplateCount(2)
214 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
215 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64, /* TemplateIdx = */ 1 )
216 Вызывает InputValidator.AddRequired()
217 Если (Version >= 13)
219   Вызывает InputValidator.AddOptional(/* TemplateIdx = */ 1)
221 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
223 Если (Version >= 18)
225   Обновляет bIsValid операцией &= с ((bool) AttributeMap.GetAttributeValue(TEXT("num_outputs"))) != (InputTypes.Num() == 2)
228 Возвращает bIsValid
```

<a id="sym-284475"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateSplitOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 232 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateSplitOperator()
```

AST · строки 232–235

```
234 Возвращает new FSplitOperator<Version>()
```

<a id="sym-284476"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSplitOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.cpp, строка 238 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSplitOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 238–249

```
241 Операция — #define REG_SPLIT_VER(Version) \ Registry.OpAdd({{TEXT("Split"), TEXT("Onnx")}, Version}, CreateSplitOperator<Version>, ValidateSplitOperator<Version>);
244 Вызывает REG_SPLIT_VER(2)
245 Вызывает REG_SPLIT_VER(11)
246 Вызывает REG_SPLIT_VER(13)
247 Вызывает REG_SPLIT_VER(18)
248 Возвращает true
```

<a id="sym-284477"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSplitOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSplit.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSplitOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284476)

<a id="sym-284478"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::FSqueeze

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 21 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::FSqueeze()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-284479"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::~FSqueeze

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 22 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::~FSqueeze()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284480"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 28 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 28–58

```
30 Вызывает check(InputTensors.Num() == 1)
31 Вызывает check(OutputTensors.Num() == 1)
33 Объявляет — const FTensor& X = *InputTensors[0];
34 Объявляет — TArray<uint32> OutputShapeData(X.GetShape().GetData());
36 Цикл — for (int32 Idx = Axes.Num() - 1; Idx >= 0; --Idx)
38   Объявляет — const int32 Axe = Axes[Idx];
40   Если (OutputShapeData[Axe] != 1)
42     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Squeeze: Axe %d for 'Data' (name: %ls) should be targeting a dimension of size 1 but it is %d.", Axe, *X.GetName(), OutputShapeData[Axe])
43     Возвращает -1
46   Вызывает OutputShapeData.RemoveAt(Axe)
49 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
51 Вызывает OutputTensors[0]->SetShape(OutputShape)
52 Если (X.HasPreparedData())
54   Вызывает OutputTensors[0]->SetPreparedData<uint8>(X.GetPreparedData<uint8>())
57 Возвращает 0
```

<a id="sym-284481"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 60 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 60–83

```
62 Вызывает check(InputTensorDescs.Num() == 1)
63 Вызывает check(OutputTensorDescs.Num() == 1)
65 Записывает в Axes значение Attributes.GetValue<TArray<int32>>(TEXT("axes"))
66 Перебор — for (int32 Axe : Axes)
68   Если (Axe < 0)
70     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Squeeze: Does not support negative axes")
71     Возвращает false
73   Если (Axe >= InputTensorDescs[0].GetShape().Rank())
75     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Squeeze: Does not support axes greater than the number of dimensions of the input tensor shape")
76     Возвращает false
80 Вызывает Axes.Sort()
82 Возвращает true
```

<a id="sym-284482"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 85 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FSqueeze::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 85–98

```
87 Вызывает check(InputTensors.Num() == 1)
88 Вызывает check(OutputTensors.Num() == 1)
89 Вызывает check(InputTensors[0] != nullptr)
90 Вызывает check(OutputTensors[0] != nullptr)
92 Объявляет — const FTensorRDG& Data = *InputTensors[0];
93 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
95 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorSqueeze, "NNE.Operator.Hlsl.Squeeze")
97 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Data.GetBuffer())
```

<a id="sym-284483"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateSqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 101 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateSqueezeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputSqueezes)
```

AST · строки 101–126

```
103 Объявляет — bool bIsValid = true;
105 Объявляет — FAttributeValidator AttributeValidator;
106 Вызывает AttributeValidator.AddRequired(TEXT("axes"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
107 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
109 Объявляет — FInputValidator InputValidator;
110 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
111 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
112 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
113 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
114 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
115 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
116 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
117 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
118 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
119 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
120 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
121 Вызывает InputValidator.AddRequired()
123 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
125 Возвращает bIsValid
```

<a id="sym-284484"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateSqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 128 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateSqueezeOperator()
```

AST · строки 128–131

```
130 Возвращает new FSqueeze()
```

<a id="sym-284485"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.cpp, строка 133 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSqueezeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 133–138

```
136 Вызывает Registry.OpAdd({{TEXT("Squeeze"), TEXT("Onnx")}, 1}, CreateSqueezeOperator, ValidateSqueezeOperator)
137 Возвращает true
```

<a id="sym-284486"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterSqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGSqueeze.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterSqueezeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284485)

<a id="sym-284487"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FTranspose::FTranspose

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 24 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FTranspose::FTranspose()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-284488"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FTranspose::~FTranspose

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 25 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FTranspose::~FTranspose()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284489"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FTranspose::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 32 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FTranspose::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 32–51

```
34 Вызывает check(InputTensors.Num() == 1)
35 Вызывает check(OutputTensors.Num() == 1)
37 Объявляет — const FTensor& X = *InputTensors[0];
38 Объявляет — TConstArrayView<uint32> InputShape = X.GetShape().GetData();
39 Объявляет — TArray<uint32, TInlineAllocator<NNE::FTensorShape::MaxRank>> OutputShape;
41 Вызывает OutputShape.SetNumUninitialized(InputShape.Num())
42 Цикл — for (int32 i = 0; i < InputShape.Num(); ++i)
44   Записывает в OutputShape[i] значение InputShape[Perm[i]]
46 Вызывает OutputTensors[0]->SetShape(NNE::FTensorShape::Make(OutputShape))
48 Вызывает CPUHelper::Transpose::Apply(*InputTensors[0], Perm, *OutputTensors[0])
50 Возвращает 0
```

<a id="sym-284490"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FTranspose::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 53 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FTranspose::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 53–76

```
55 Вызывает check(InputTensorDescs.Num() == 1)
56 Вызывает check(OutputTensorDescs.Num() == 1)
58 Объявляет — const NNE::FTensorDesc& InputDesc = InputTensorDescs[0];
59 Объявляет — const int32 InputRank = InputDesc.GetShape().Rank();
60 Объявляет — TArray<int32> PermutationDefault;
62 Вызывает PermutationDefault.Reserve(NNE::FTensorShape::MaxRank)
63 Цикл — for (int32 i = 0; i < InputRank; ++i)
65   Вызывает PermutationDefault.Add((InputRank -1) - i)
67 Записывает в Perm значение Attributes.GetValueOrDefault<TArray<int32>>(TEXT("perm"), PermutationDefault)
69 Если (Perm.Num() != InputTensorDescs[0].GetShape().Rank())
71   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Transpose: 'perm' attribute should contain the same amount of element as the rank of the input tensor.")
72   Возвращает false
75 Возвращает true
```

<a id="sym-284491"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FTranspose::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 78 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FTranspose::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 78–129

```
80 Объявляет — using namespace UE::NNEHlslShaders::Internal;
82 Вызывает check(InputTensors.Num() == 1)
83 Вызывает check(OutputTensors.Num() == 1)
84 Вызывает check(InputTensors[0] != nullptr)
85 Вызывает check(OutputTensors[0] != nullptr)
87 Объявляет — const FTensorRDG& Input = *InputTensors[0];
88 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
89 Объявляет — const FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
90 Объявляет — const FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
91 Объявляет — const FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FTransposeConstants::NUM_GROUP_THREADS);
94 Объявляет — FTransposeCS::FParameters* Params = GraphBuilder.AllocParameters<FTransposeCS::FParameters>();
95 Записывает в Params->Input значение InputSRV
96 Записывает в Params->Output значение OutputUAV
97 Записывает в Params->Num значение Output.GetVolume()
98 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FTransposeConstants::NUM_GROUP_THREADS
99 Вызывает FillTensorStrideShaderParameters(Output, Params->TensorInfo, 0)
100 Вызывает FillTensorStrideShaderParameters(Input, Params->TensorInfo, 1)
101 Операция — static_assert(NNE::FTensorShape::MaxRank <= NXRT_TENSORSTRIDEINFO_MAX_NUM_DIMENSIONS);
102 Вызывает check(Perm.Num() == Input.GetShape().Rank())
103 Цикл — for (int32 i = 0; i < NXRT_TENSORSTRIDEINFO_MAX_NUM_DIMENSIONS; ++i)
105   Если (i < Input.GetShape().Rank())
107     Записывает в Params->TensorInfo[i][2] значение Params->TensorInfo[Perm[i]][1]
109   Иначе
111     Записывает в Params->TensorInfo[i][2] значение 0
115 Объявляет — FTransposeCS::FPermutationDomain PermutationVector;
116 Вызывает PermutationVector.Set<FTransposeCS::FTransposeNumDimensions>(Output.GetShape().Rank())
118 Объявляет — TShaderMapRef<FTransposeCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
120 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorTranspose, "NNE.Operator.Hlsl.Transpose")
122 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Transpose.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284492"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 132 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateTransposeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputTransposes)
```

AST · строки 132–146

```
134 Объявляет — bool bIsValid = true;
136 Объявляет — FAttributeValidator AttributeValidator;
137 Вызывает AttributeValidator.AddOptional(TEXT("perm"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
138 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
140 Объявляет — FInputValidator InputValidator;
141 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
142 Вызывает InputValidator.AddRequired()
143 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
145 Возвращает bIsValid
```

<a id="sym-284493"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 148 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateTransposeOperator()
```

AST · строки 148–151

```
150 Возвращает new FTranspose()
```

<a id="sym-284494"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.cpp, строка 153 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterTransposeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 153–159

```
156 Вызывает Registry.OpAdd({{TEXT("Transpose"), TEXT("Onnx")}, 1}, CreateTransposeOperator, ValidateTransposeOperator)
157 Вызывает Registry.OpAdd({{TEXT("Transpose"), TEXT("Onnx")}, 13}, CreateTransposeOperator, ValidateTransposeOperator)
158 Возвращает true
```

<a id="sym-284495"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterTransposeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGTranspose.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterTransposeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284494)

<a id="sym-284496"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::FUnsqueeze

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 21 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::FUnsqueeze()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-284497"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::~FUnsqueeze

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 22 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::~FUnsqueeze()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284498"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 28 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 28–50

```
30 Вызывает check(InputTensors.Num() == 1)
31 Вызывает check(OutputTensors.Num() == 1)
33 Объявляет — const FTensor& X = *InputTensors[0];
34 Объявляет — TArray<uint32> OutputShapeData(X.GetShape().GetData());
36 Перебор — for (int32 Axe : Axes)
38   Вызывает OutputShapeData.Insert(1, Axe)
41 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
43 Вызывает OutputTensors[0]->SetShape(OutputShape)
44 Если (X.HasPreparedData())
46   Вызывает OutputTensors[0]->SetPreparedData<uint8>(X.GetPreparedData<uint8>())
49 Возвращает 0
```

<a id="sym-284499"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 52 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 52–75

```
54 Вызывает check(InputTensorDescs.Num() == 1)
55 Вызывает check(OutputTensorDescs.Num() == 1)
57 Записывает в Axes значение Attributes.GetValue<TArray<int32>>(TEXT("axes"))
58 Перебор — for (int32 Axe : Axes)
60   Если (Axe < 0)
62     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Unsqueeze: Does not support negative axes")
63     Возвращает false
65   Если (Axe >= InputTensorDescs[0].GetShape().Rank() + Axes.Num())
67     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Unsqueeze: Does not support axes greater than the number of dimensions of the resulting tensor shape")
68     Возвращает false
72 Вызывает Axes.Sort()
74 Возвращает true
```

<a id="sym-284500"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 77 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FUnsqueeze::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 77–90

```
79 Вызывает check(InputTensors.Num() == 1)
80 Вызывает check(OutputTensors.Num() == 1)
81 Вызывает check(InputTensors[0] != nullptr)
82 Вызывает check(OutputTensors[0] != nullptr)
84 Объявляет — const FTensorRDG& Data = *InputTensors[0];
85 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
87 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorUnsqueeze, "NNE.Operator.Hlsl.Unsqueeze")
89 Вызывает AddCopyBufferPass(GraphBuilder, Output.GetBuffer(), Data.GetBuffer())
```

<a id="sym-284501"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateUnsqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 93 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateUnsqueezeOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputUnsqueezes)
```

AST · строки 93–118

```
95 Объявляет — bool bIsValid = true;
97 Объявляет — FAttributeValidator AttributeValidator;
98 Вызывает AttributeValidator.AddRequired(TEXT("axes"), ENNERuntimeRDGDataAttributeDataType::Int32Array)
99 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
101 Объявляет — FInputValidator InputValidator;
102 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Half)
103 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
104 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Double)
105 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int8)
106 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int16)
107 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int32)
108 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Int64)
109 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt8)
110 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt16)
111 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt32)
112 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::UInt64)
113 Вызывает InputValidator.AddRequired()
115 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
117 Возвращает bIsValid
```

<a id="sym-284502"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateUnsqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 120 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateUnsqueezeOperator()
```

AST · строки 120–123

```
122 Возвращает new FUnsqueeze()
```

<a id="sym-284503"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterUnsqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.cpp, строка 125 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterUnsqueezeOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 125–130

```
128 Вызывает Registry.OpAdd({{TEXT("Unsqueeze"), TEXT("Onnx")}, 1}, CreateUnsqueezeOperator, ValidateUnsqueezeOperator)
129 Возвращает true
```

<a id="sym-284504"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterUnsqueezeOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUnsqueeze.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterUnsqueezeOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284503)

<a id="sym-284505"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUpsample::FUpsample

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 23 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FUpsample::FUpsample()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-284506"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUpsample::~FUpsample

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 24 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FUpsample::~FUpsample()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284507"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUpsample::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 32 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FUpsample::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

AST · строки 32–80

```
34 Вызывает check(InputTensors.Num() == 2)
35 Вызывает check(OutputTensors.Num() == 1)
37 Объявляет — const FTensor& Input = *InputTensors[0];
38 Объявляет — const FTensor& Scales = *InputTensors[1];
40 Если (!Scales.HasPreparedData())
42   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Upsample: Input 'Scale' (name: %ls) should be constant for shape inference to succeed, however it is not constant.", *Scales.GetName())
43   Возвращает -1
46 Объявляет — TConstArrayView<float> ScalesData = Scales.GetPreparedData<float>();
48 Если (ScalesData.Num() != Input.GetShape().Rank())
50   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Upsample: Input 'Scale' (name: %ls) have %d elements. While it should be the same as the rank of input 'X' (name : %ls) witch is %d", *Scales.GetName(), ScalesData.Num(), *Input.GetName(), Input.GetShape().Rank())
51   Возвращает -1
54 Цикл — for (int32 i = 0; i < ScalesData.Num(); i++)
56   Если (ScalesData[i] < 1.0f)
58     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Upsample: Input 'Scale' takes values greater than or equal to 1.")
59     Возвращает -1
62   Если (Mode.Equals(AttrValue::Linear) && i < ScalesData.Num() - 3 && ScalesData[i] > 1.0f)
64     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Upsample: 'Linear mode' only support up to trilinear interpolation, meaning input 'Scale' values for the outermost dimensions (Rank - 3) are 1.")
65     Возвращает -1
69 Объявляет — TArray<uint32> OutputShapeData;
70 Цикл — for (int32 i = 0; i < Input.GetShape().Rank(); ++i)
73   Вызывает OutputShapeData.Emplace(FMath::FloorToInt32(Input.GetShape().GetData()[i] * ScalesData[i]))
76 Объявляет — NNE::FTensorShape OutputShape = NNE::FTensorShape::Make(OutputShapeData);
77 Вызывает OutputTensors[0]->SetShape(OutputShape)
79 Возвращает 0
```

<a id="sym-284508"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUpsample::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 82 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FUpsample::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

AST · строки 82–90

```
84 Вызывает check(InputTensorDescs.Num() == 2)
85 Вызывает check(OutputTensorDescs.Num() == 1)
87 Записывает в Mode значение Attributes.GetValueOrDefault<FString>(AttrName::Mode, Mode)
89 Возвращает true
```

<a id="sym-284509"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FUpsample::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 92 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FUpsample::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InputTensors,TConstArrayView<FTensorRDGRef> OutputTensors)
```

AST · строки 92–146

```
94 Объявляет — using namespace UE::NNEHlslShaders::Internal;
96 Вызывает check(InputTensors.Num() == 2)
97 Вызывает check(OutputTensors.Num() == 1)
98 Вызывает check(InputTensors[0] != nullptr)
99 Вызывает check(InputTensors[1] != nullptr)
100 Вызывает check(OutputTensors[0] != nullptr)
101 Объявляет — const FTensorRDG& Input = *InputTensors[0];
102 Объявляет — const FTensorRDG& Scales = *InputTensors[1];
103 Объявляет — const FTensorRDG& Output = *OutputTensors[0];
105 Вызывает check(Scales.HasPreparedData())
106 Объявляет — TConstArrayView<float> ScalesData = Scales.GetPreparedData<float>();
108 Объявляет — FRDGBufferSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Input.GetBuffer(), PF_R32_FLOAT));
109 Объявляет — FRDGBufferUAVRef OutputUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Output.GetBuffer(), PF_R32_FLOAT));
111 Объявляет — FIntVector ThreadGroupCount = ComputeElementWiseThreadGroups(Output.GetVolume(), FUpsampleConstants::NUM_GROUP_THREADS);
114 Объявляет — FUpsampleCS::FParameters* Params = GraphBuilder.AllocParameters<FUpsampleCS::FParameters>();
115 Записывает в Params->Input значение InputSRV
116 Записывает в Params->Output значение OutputUAV
117 Вызывает FillTensorStrideShaderParameters(Input, Params->TensorInfo, 0)
118 Вызывает FillTensorStrideShaderParameters(Output, Params->TensorInfo, 1)
119 Вызывает FillTensorSizeShaderParameters(Input, Params->TensorInfo, 2)
120 Цикл — for (int32 i = 0; i < Input.GetShape().Rank(); ++i)
122   Записывает в Params->TensorInfo[i][3] значение FMath::CeilToInt32(ScalesData[i])
124 Записывает в Params->Num значение Output.GetVolume()
125 Записывает в Params->ThreadCountX значение ThreadGroupCount.X * FUpsampleConstants::NUM_GROUP_THREADS
127 Объявляет — const EUpsampleMode UpsampleMode = Mode.Equals(AttrValue::Linear) ? ((ScalesData.Num() < 3 || ScalesData[ScalesData.Num() - 3] == 1.0f) ? EUpsampleMode::Bilinear : EUpsampleMode::Trilinear) : EUpsampleMode::Nearest;
131 Объявляет — FUpsampleCS::FPermutationDomain PermutationVector;
132 Вызывает PermutationVector.Set<FUpsampleCS::FUpsampleNumDimensions>(Output.GetShape().Rank())
133 Вызывает PermutationVector.Set<FUpsampleCS::FUpsampleMode>(UpsampleMode)
135 Объявляет — TShaderMapRef<FUpsampleCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
137 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNEOperatorUpsample, "NNE.Operator.Hlsl.Upsample")
139 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NNE.Operator.Hlsl.Upsample.Dispatch"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, ComputeShader, Params, ThreadGroupCount)
```

<a id="sym-284510"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ValidateUpsampleOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 149 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::ValidateUpsampleOperator(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

AST · строки 149–171

```
151 Объявляет — bool bIsValid = true;
153 Объявляет — FAttributeValidator AttributeValidator;
154 Вызывает AttributeValidator.AddOptional(AttrName::Mode, ENNERuntimeRDGDataAttributeDataType::String)
155 Обновляет bIsValid операцией &= с AttributeValidator.Validate(AttributeMap)
157 Объявляет — FString Mode = AttributeMap.GetValueOrDefault<FString>(AttrName::Mode, AttrValue::Nearest);
158 Если (!Mode.Equals(AttrValue::Nearest) && !Mode.Equals(AttrValue::Linear))
160   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Upsample: Only supports %ls or %ls as value for attribute %ls", AttrValue::Nearest, AttrValue::Linear, AttrName::Mode)
161   Возвращает false
164 Объявляет — FInputValidator InputValidator;
165 Вызывает InputValidator.AddSupportedType(ENNETensorDataType::Float)
166 Вызывает InputValidator.AddRequired()
167 Вызывает InputValidator.AddRequired()
168 Обновляет bIsValid операцией &= с InputValidator.Validate(InputTypes)
170 Возвращает bIsValid
```

<a id="sym-284511"></a>

## UE::NNERuntimeRDG::Private::Hlsl::CreateUpsampleOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 173 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::CreateUpsampleOperator()
```

AST · строки 173–176

```
175 Возвращает new FUpsample()
```

<a id="sym-284512"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterUpsampleOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.cpp, строка 178 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterUpsampleOperator(FOperatorRegistryHlsl & Registry)
```

AST · строки 178–183

```
181 Вызывает Registry.OpAdd({{TEXT("Upsample"), TEXT("Onnx")}, 9}, CreateUpsampleOperator, ValidateUpsampleOperator)
182 Возвращает true
```

<a id="sym-284513"></a>

## UE::NNERuntimeRDG::Private::Hlsl::RegisterUpsampleOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Hlsl/NNERuntimeRDGUpsample.h, строка 10 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::RegisterUpsampleOperator(FOperatorRegistryHlsl & Registry)
```

[Разбор связанной реализации](symbols-0285.md#sym-284512)

<a id="sym-284514"></a>

## UE::NNERuntimeRDG::Private::AlwaysValidValidationFunction

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 17 · function

```
bool UE::NNERuntimeRDG::Private::AlwaysValidValidationFunction(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTensorTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–23

```
22 Возвращает true
```

<a id="sym-284515"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::FInputValidator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 29 · function

```
UE::NNERuntimeRDG::Private::FInputValidator::FInputValidator()
```

AST · строки 29–33

```
29 Инициализирует — : NumRequiredInput(0), NumOptionalInput(0)
32 Вызывает SetTemplateCount(1)
```

<a id="sym-284516"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::Validate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 35 · function

```
bool UE::NNERuntimeRDG::Private::FInputValidator::Validate(TConstArrayView<ENNETensorDataType> InputTypes)
```

AST · строки 35–67

```
37 Вызывает check(InputTemplateIndices.Num() == NumRequiredInput + NumOptionalInput)
39 Объявляет — bool bAreInputValid = true;
40 Объявляет — int32 NumInputsToValidate = FMath::Min(InputTemplateIndices.Num(), InputTypes.Num());
42 Если (InputTypes.Num() < NumRequiredInput)
44   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Required '%d' inputs but found '%d'.", NumRequiredInput, InputTypes.Num())
45   Записывает в bAreInputValid значение false
47 Если (InputTypes.Num() > NumRequiredInput+NumOptionalInput)
49   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Got a total of '%d' inputs but should have '%d' maximum.", InputTypes.Num(), NumRequiredInput + NumOptionalInput)
50   Записывает в bAreInputValid значение false
53 Цикл — for (int32 Idx = 0; Idx < NumInputsToValidate; ++Idx)
55   Объявляет — const int32 TemplateIdx = InputTemplateIndices[Idx];
57   Вызывает check(TemplateIdx < TemplateTypes.Num())
58   Если (!TemplateTypes[TemplateIdx].Contains(InputTypes[Idx]) && !(InputTypes[Idx] == ENNETensorDataType::None && Idx >= NumRequiredInput))
61     Объявляет — FString TargetType = LogHelper::GetTensorDataTypeName(InputTypes[Idx]);
62     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Input at index '%d' (from template T%d) is of type '%ls' witch is not supported for that input.", Idx, TemplateIdx, *TargetType)
63     Записывает в bAreInputValid значение false
66 Возвращает bAreInputValid
```

<a id="sym-284517"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::SetTemplateCount

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 68 · function

```
void UE::NNERuntimeRDG::Private::FInputValidator::SetTemplateCount(int32 TemplateCount)
```

Передаёт управление TemplateTypes.Init с аргументами TSet<ENNETensorDataType>{}, TemplateCount. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает TemplateTypes.Init(TSet<ENNETensorDataType>{}, TemplateCount)
```

<a id="sym-284518"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::AddSupportedType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 72 · function

```
void UE::NNERuntimeRDG::Private::FInputValidator::AddSupportedType(ENNETensorDataType Type,int32 TemplateIdx)
```

AST · строки 72–76

```
74 Вызывает check(TemplateTypes.Num() > TemplateIdx)
75 Вызывает TemplateTypes[TemplateIdx].Add(Type)
```

<a id="sym-284519"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::AddOptional

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 77 · function

```
void UE::NNERuntimeRDG::Private::FInputValidator::AddOptional(int32 TemplateIdx)
```

AST · строки 77–81

```
79 Вызывает InputTemplateIndices.Add(TemplateIdx)
80 Операция — ++NumOptionalInput
```

<a id="sym-284520"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::AddRequired

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 83 · function

```
void UE::NNERuntimeRDG::Private::FInputValidator::AddRequired(int32 TemplateIdx)
```

AST · строки 83–88

```
85 Вызывает checkf(NumOptionalInput==0, TEXT("All required attribute should be declared before the optional ones as they are referenced by indices"))
86 Вызывает InputTemplateIndices.Add(TemplateIdx)
87 Операция — ++NumRequiredInput
```

<a id="sym-284521"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 94 · function

```
void UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional(const FString & Name,ENNERuntimeRDGDataAttributeDataType Type)
```

AST · строки 94–103

```
96 Ветка препроцессора — #if DO_CHECK
97   Объявляет — const bool bIsFoundInOptional = (nullptr != OptionalAttributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; }));
98   Объявляет — const bool bIsFoundInRequired = (nullptr != RequiredAttributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; }));
99   Вызывает checkf(!bIsFoundInOptional, TEXT("Attribute name should be unique"))
100   Вызывает checkf(!bIsFoundInRequired, TEXT("Attribute name should be unique"))
102 Вызывает OptionalAttributes.Emplace(Name, Type)
```

<a id="sym-284522"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional::__anon237d3aad0102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 97 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional::__anon237d3aad0102(const FEntry& Other)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [Name]
97 Возвращает Other.Name == Name
```

<a id="sym-284523"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional::__anon237d3aad0202

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 98 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional::__anon237d3aad0202(const FEntry& Other)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [Name]
98 Возвращает Other.Name == Name
```

<a id="sym-284524"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 105 · function

```
void UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired(const FString & Name,ENNERuntimeRDGDataAttributeDataType Type)
```

AST · строки 105–114

```
107 Ветка препроцессора — #if DO_CHECK
108   Объявляет — const bool bIsFoundInOptional = (nullptr != OptionalAttributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; }));
109   Объявляет — const bool bIsFoundInRequired = (nullptr != RequiredAttributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; }));
110   Вызывает checkf(!bIsFoundInOptional, TEXT("Attribute name should be unique"))
111   Вызывает checkf(!bIsFoundInRequired, TEXT("Attribute name should be unique"))
113 Вызывает RequiredAttributes.Emplace(Name, Type)
```

<a id="sym-284525"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired::__anon237d3aad0302

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 108 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired::__anon237d3aad0302(const FEntry& Other)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [Name]
108 Возвращает Other.Name == Name
```

<a id="sym-284526"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired::__anon237d3aad0402

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 109 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired::__anon237d3aad0402(const FEntry& Other)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [Name]
109 Возвращает Other.Name == Name
```

<a id="sym-284527"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::Validate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 116 · function

```
bool UE::NNERuntimeRDG::Private::FAttributeValidator::Validate(const NNERuntimeRDGData::Internal::FAttributeMap & AttributesToValidate)
```

AST · строки 116–171

```
118 Объявляет — bool bAreAttributesValid = true;
121 Цикл — for (int32 Idx = 0; Idx < RequiredAttributes.Num(); ++Idx)
123   Объявляет — const FNNERuntimeRDGDataAttributeValue* FoundAttribute = AttributesToValidate.GetAttributeValue(RequiredAttributes[Idx].Name);
125   Если (FoundAttribute == nullptr)
127     Записывает в bAreAttributesValid значение false
128     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Required attribute '%ls' not found.", *RequiredAttributes[Idx].Name)
131   Иначе
131     Если (RequiredAttributes[Idx].Type != FoundAttribute->GetType())
133       Записывает в bAreAttributesValid значение false
134       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Required attribute '%ls' type '%d' does not match expected type '%d'.", *RequiredAttributes[Idx].Name, (int)FoundAttribute->GetType(), (int)RequiredAttributes[Idx].Type)
142 Цикл — for (int32 Idx = 0; Idx < OptionalAttributes.Num(); ++Idx)
144   Объявляет — const FNNERuntimeRDGDataAttributeValue* FoundAttribute = AttributesToValidate.GetAttributeValue(OptionalAttributes[Idx].Name);
146   Если ((FoundAttribute != nullptr) && (OptionalAttributes[Idx].Type != FoundAttribute->GetType()))
148     Записывает в bAreAttributesValid значение false
149     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Optional attribute '%ls' type '%d' does not match expected type '%d'.", *OptionalAttributes[Idx].Name, (int)FoundAttribute->GetType(), (int)OptionalAttributes[Idx].Type)
157 Цикл — for (int32 Idx = 0; Idx < AttributesToValidate.Num(); ++Idx)
159   Объявляет — const FString& Name = AttributesToValidate.GetName(Idx);
160   Объявляет — const FEntry* OptionalAttribute = OptionalAttributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; });
161   Объявляет — const FEntry* RequiredAttribute = RequiredAttributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; });
163   Если (OptionalAttribute == nullptr && RequiredAttribute == nullptr)
165     Записывает в bAreAttributesValid значение false
166     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Found unsupported attribute '%ls'.", *Name)
170 Возвращает bAreAttributesValid
```

<a id="sym-284528"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::Validate::__anon237d3aad0502

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 160 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::Validate::__anon237d3aad0502(const FEntry& Other)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [Name]
160 Возвращает Other.Name == Name
```

<a id="sym-284529"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::Validate::__anon237d3aad0602

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.cpp, строка 161 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::Validate::__anon237d3aad0602(const FEntry& Other)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [Name]
161 Возвращает Other.Name == Name
```

<a id="sym-284530"></a>

## UE::NNERuntimeRDG::Private::IPrepareOperator::~IPrepareOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 38 · prototype

```
UE::NNERuntimeRDG::Private::IPrepareOperator::~IPrepareOperator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284531"></a>

## UE::NNERuntimeRDG::Private::IPrepareOperator::PrepareOutputs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 39 · prototype

```
int UE::NNERuntimeRDG::Private::IPrepareOperator::PrepareOutputs(TConstArrayView<FTensorRef> InputTensors,TArrayView<FTensorRef> OutputTensors)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284532"></a>

## UE::NNERuntimeRDG::Private::IOperatorRDG::~IOperatorRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 47 · prototype

```
UE::NNERuntimeRDG::Private::IOperatorRDG::~IOperatorRDG()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284533"></a>

## UE::NNERuntimeRDG::Private::FTensorRDG::Make

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 55 · function

```
FTensorRDG UE::NNERuntimeRDG::Private::FTensorRDG::Make(const NNE::FTensorDesc & TensorDesc,const NNE::FTensorShape & Shape,FRDGBufferRef Buffer)
```

AST · строки 55–68

```
57 Вызывает check(Shape.IsCompatibleWith(TensorDesc.GetShape()))
58 Объявляет — FTensorRDG TensorRDG;
59 Записывает в TensorRDG.Buffer значение nullptr
60 Записывает в TensorRDG.Name значение TensorDesc.GetName()
61 Записывает в TensorRDG.DataType значение TensorDesc.GetDataType()
62 Записывает в TensorRDG.Shape значение Shape
63 Записывает в TensorRDG.Volume значение Shape.Volume()
64 Записывает в TensorRDG.DataSize значение (uint64)NNE::GetTensorDataTypeSizeInBytes(TensorRDG.DataType) * TensorRDG.Volume
65 Записывает в TensorRDG.Buffer значение Buffer
66 Вызывает check(TensorRDG.Volume <= TNumericLimits<uint32>::Max())
67 Возвращает TensorRDG
```

<a id="sym-284534"></a>

## UE::NNERuntimeRDG::Private::FTensorRDG::IsValid

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 70 · function

```
bool UE::NNERuntimeRDG::Private::FTensorRDG::IsValid() const
```

AST · строки 70–70

```
70 Возвращает HasBuffer() || GetVolume() == 0
```

<a id="sym-284535"></a>

## UE::NNERuntimeRDG::Private::FTensorRDG::HasBuffer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 71 · function

```
bool UE::NNERuntimeRDG::Private::FTensorRDG::HasBuffer() const
```

AST · строки 71–71

```
71 Возвращает Buffer != FRDGBufferRef{}
```

<a id="sym-284536"></a>

## UE::NNERuntimeRDG::Private::FTensorRDG::SetBuffer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 72 · function

```
void UE::NNERuntimeRDG::Private::FTensorRDG::SetBuffer(FRDGBufferRef Inbuffer)
```

Выполняет присваивание Buffer из Inbuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в Buffer значение Inbuffer
```

<a id="sym-284537"></a>

## UE::NNERuntimeRDG::Private::FTensorRDG::GetBuffer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 73 · function

```
FRDGBufferRef UE::NNERuntimeRDG::Private::FTensorRDG::GetBuffer() const
```

AST · строки 73–73

```
73 Возвращает Buffer
```

<a id="sym-284538"></a>

## UE::NNERuntimeRDG::Private::AlwaysValidValidationFunction

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 81 · prototype

```
bool UE::NNERuntimeRDG::Private::AlwaysValidValidationFunction(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

[Разбор связанной реализации](symbols-0285.md#sym-284514)

<a id="sym-284539"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::FInputValidator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 86 · prototype

```
UE::NNERuntimeRDG::Private::FInputValidator::FInputValidator()
```

[Разбор связанной реализации](symbols-0285.md#sym-284515)

<a id="sym-284540"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::AddRequired

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 87 · prototype

```
void UE::NNERuntimeRDG::Private::FInputValidator::AddRequired(int32 TemplateIdx=0)
```

[Разбор связанной реализации](symbols-0285.md#sym-284520)

<a id="sym-284541"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::AddOptional

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 88 · prototype

```
void UE::NNERuntimeRDG::Private::FInputValidator::AddOptional(int32 TemplateIdx=0)
```

[Разбор связанной реализации](symbols-0285.md#sym-284519)

<a id="sym-284542"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::SetTemplateCount

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 89 · prototype

```
void UE::NNERuntimeRDG::Private::FInputValidator::SetTemplateCount(int32 TemplateCount)
```

[Разбор связанной реализации](symbols-0285.md#sym-284517)

<a id="sym-284543"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::AddSupportedType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 90 · prototype

```
void UE::NNERuntimeRDG::Private::FInputValidator::AddSupportedType(ENNETensorDataType Type,int32 TemplateIdx=0)
```

[Разбор связанной реализации](symbols-0285.md#sym-284518)

<a id="sym-284544"></a>

## UE::NNERuntimeRDG::Private::FInputValidator::Validate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 91 · prototype

```
bool UE::NNERuntimeRDG::Private::FInputValidator::Validate(TConstArrayView<ENNETensorDataType> InputTypes)
```

[Разбор связанной реализации](symbols-0285.md#sym-284516)

<a id="sym-284545"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 103 · prototype

```
void UE::NNERuntimeRDG::Private::FAttributeValidator::AddOptional(const FString & Name,ENNERuntimeRDGDataAttributeDataType Type)
```

[Разбор связанной реализации](symbols-0285.md#sym-284521)

<a id="sym-284546"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 104 · prototype

```
void UE::NNERuntimeRDG::Private::FAttributeValidator::AddRequired(const FString & Name,ENNERuntimeRDGDataAttributeDataType Type)
```

[Разбор связанной реализации](symbols-0285.md#sym-284524)

<a id="sym-284547"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::Validate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 105 · prototype

```
bool UE::NNERuntimeRDG::Private::FAttributeValidator::Validate(const NNERuntimeRDGData::Internal::FAttributeMap & AttributesToValidate)
```

[Разбор связанной реализации](symbols-0285.md#sym-284527)

<a id="sym-284548"></a>

## UE::NNERuntimeRDG::Private::FAttributeValidator::FEntry::FEntry

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 110 · function

```
UE::NNERuntimeRDG::Private::FAttributeValidator::FEntry::FEntry(const FString & InName,ENNERuntimeRDGDataAttributeDataType InType)
```

AST · строки 110–113

```
111 Инициализирует — : Name(InName), Type(InType)
112 Пустое тело функции.
```

<a id="sym-284549"></a>

## UE::NNERuntimeRDG::Private::FOperatorDescUnversioned::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 134 · function

```
bool UE::NNERuntimeRDG::Private::FOperatorDescUnversioned::operator ==(FOperatorDescUnversioned const & Other) const
```

AST · строки 134–137

```
136 Возвращает OpName == Other.OpName && DomainName == Other.DomainName
```

<a id="sym-284550"></a>

## UE::NNERuntimeRDG::Private::GetTypeHash

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 140 · function

```
uint32 UE::NNERuntimeRDG::Private::GetTypeHash(const FOperatorDescUnversioned & OpDescUnversioned)
```

AST · строки 140–144

```
142 Объявляет — uint32 Hash = GetTypeHash(OpDescUnversioned.OpName) ^ GetTypeHash(OpDescUnversioned.DomainName);
143 Возвращает Hash
```

<a id="sym-284551"></a>

## UE::NNERuntimeRDG::Private::FOperatorDesc::GetFullName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 151 · function

```
FString UE::NNERuntimeRDG::Private::FOperatorDesc::GetFullName() const
```

AST · строки 151–155

```
153 Возвращает FString::Printf(TEXT("%s:%s"), *DomainName, *OpName) + (Version.IsSet() ? *FString::Printf(TEXT(":%d"), *Version) : TEXT(""))
```

<a id="sym-284552"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::Get

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 181 · function

```
TOperatorRegistryRDG * UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::Get()
```

AST · строки 181–186

```
183 Объявляет — static TOperatorRegistryRDG Inst;
185 Возвращает &Inst
```

<a id="sym-284553"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpFindValidation

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 188 · function

```
OperatorValidateFunc UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpFindValidation(const FOperatorDesc & OpDesc)
```

AST · строки 188–198

```
190 Объявляет — const FOperatorFunctions* OperatorFunctions = OpFindFunctions(OpDesc);
191 Если (OperatorFunctions == nullptr)
193   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Operator: %ls is not registered", *OpDesc.GetFullName())
194   Возвращает nullptr
197 Возвращает OperatorFunctions->ValidateFunc
```

<a id="sym-284554"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpFind

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 200 · function

```
OperatorCreateFunc UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpFind(const FOperatorDesc & OpDesc)
```

AST · строки 200–210

```
202 Объявляет — const FOperatorFunctions* OperatorFunctions = OpFindFunctions(OpDesc);
203 Если (OperatorFunctions == nullptr)
205   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Operator: %ls is not registered", *OpDesc.GetFullName())
206   Возвращает nullptr
209 Возвращает OperatorFunctions->CreateFunc
```

<a id="sym-284555"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpAdd

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 212 · function

```
bool UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpAdd(const FOperatorDesc & OpDesc,OperatorCreateFunc CreateFunc,OperatorValidateFunc ValidateFunc=AlwaysValidValidationFunction)
```

AST · строки 212–238

```
214 Объявляет — TOperatorVersionToFunctionsMap* VersionToFunctions = Operators.Find(OpDesc);
215 Если (VersionToFunctions != nullptr)
217   Объявляет — const FOperatorFunctions* OperatorFunctions = VersionToFunctions->Find(OpDesc.Version);
218   Если (OperatorFunctions != nullptr)
220     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Operator is already registered: %ls", *OpDesc.GetFullName())
221     Возвращает false
223   Иначе
223     Если (!OpDesc.Version.IsSet() || VersionToFunctions->Find(TOptional<TOperatorVersionType>()) != nullptr)
225       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Operator %ls is unversioned, can't register a version of it", *FOperatorDesc{{OpDesc}}.GetFullName())
226       Возвращает false
228   Вызывает VersionToFunctions->Add(OpDesc.Version, FOperatorFunctions{CreateFunc, ValidateFunc})
230 Иначе
232   Вызывает Operators.Add(OpDesc, TOperatorVersionToFunctionsMap { { OpDesc.Version, {CreateFunc, ValidateFunc} } })
237 Возвращает true
```

<a id="sym-284556"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 240 · function

```
FString UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators() const
```

AST · строки 240–310

```
242 Операция — class FLoggableOperatorDesc { FString OpDomainAndName; FString SupportedOpsets; public: FLoggableOperatorDesc(const FOperatorDescUnversioned& InOpDesc, TArrayView<TOptional<TOperatorVersionType>> InOpVersions) { OpDomainAndName = FString::Printf(TEXT("%s,%s"), *InOpDesc.DomainName, *InOpDesc.OpName); TArray<TOptional<TOperatorVersionType>, TInlineAllocator<8>> OpVersions(InOpVersions); OpVersions.Sort([](const TOptional<TOperatorVersionType>& lhs, const TOptional<TOperatorVersionType>& rhs) { if (!lhs.IsSet()) { return true; } else if (!rhs.IsSet()) { return false; } else { return *lhs < *rhs; } }); for (const TOptional<TOperatorVersionType>& OpVersion : OpVersions) { SupportedOpsets += (OpVersion.IsSet() ? FString::Printf(TEXT(",%d"), *OpVersion) : TEXT(",Unversioned")); } } const FString& GetDomainAndName() const { return OpDomainAndName; } const FString& GetSupportedOpset() const { return SupportedOpsets; } }
287 Объявляет — TArray<FLoggableOperatorDesc> LoggableOperatorDesc;
288 Объявляет — TArray<TOptional<TOperatorVersionType>> Versions;
290 Перебор — for (const TPair<FOperatorDescUnversioned, TOperatorVersionToFunctionsMap>& Pair : Operators)
292   Вызывает Pair.Value.GenerateKeyArray(Versions)
293   Вызывает LoggableOperatorDesc.Emplace(Pair.Key, Versions)
296 Вызывает LoggableOperatorDesc.Sort([](const FLoggableOperatorDesc& lhs, const FLoggableOperatorDesc& rhs) { return lhs.GetDomainAndName() < rhs.GetDomainAndName(); })
301 Объявляет — FString OpListWithOpset;
302 Перебор — for (const FLoggableOperatorDesc& LoggableOp : LoggableOperatorDesc)
304   Обновляет OpListWithOpset операцией += с LoggableOp.GetDomainAndName()
305   Обновляет OpListWithOpset операцией += с LoggableOp.GetSupportedOpset()
306   Обновляет OpListWithOpset операцией += с TEXT("\n")
309 Возвращает OpListWithOpset
```

<a id="sym-284557"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::FLoggableOperatorDesc

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 249 · function

```
UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::FLoggableOperatorDesc(const FOperatorDescUnversioned & InOpDesc,TArrayView<TOptional<TOperatorVersionType>> InOpVersions)
```

AST · строки 249–275

```
251 Записывает в OpDomainAndName значение FString::Printf(TEXT("%s,%s"), *InOpDesc.DomainName, *InOpDesc.OpName)
253 Объявляет — TArray<TOptional<TOperatorVersionType>, TInlineAllocator<8>> OpVersions(InOpVersions);
255 Вызывает OpVersions.Sort([](const TOptional<TOperatorVersionType>& lhs, const TOptional<TOperatorVersionType>& rhs) { if (!lhs.IsSet()) { return true; } else if (!rhs.IsSet()) { return false; } else { return *lhs < *rhs; } })
271 Перебор — for (const TOptional<TOperatorVersionType>& OpVersion : OpVersions)
273   Обновляет SupportedOpsets операцией += с (OpVersion.IsSet() ? FString::Printf(TEXT(",%d"), *OpVersion) : TEXT(",Unversioned"))
```

<a id="sym-284558"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::FLoggableOperatorDesc::__anon9eb5d4920102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 256 · function

```
UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::FLoggableOperatorDesc::__anon9eb5d4920102(const TOptional<TOperatorVersionType>& lhs, const TOptional<TOperatorVersionType>& rhs)
```

Лямбда AST · строки 256–269

```
255 Захват лямбды — []
257 Если (!lhs.IsSet())
259   Возвращает true
261 Иначе
261   Если (!rhs.IsSet())
263     Возвращает false
265   Иначе
267     Возвращает *lhs < *rhs
```

<a id="sym-284559"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::GetDomainAndName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 277 · function

```
const FString & UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::GetDomainAndName() const
```

Границы Ctags · строки 277–280

```
279 Возвращает OpDomainAndName
```

<a id="sym-284560"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::GetSupportedOpset

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 281 · function

```
const FString & UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::FLoggableOperatorDesc::GetSupportedOpset() const
```

Границы Ctags · строки 281–284

```
283 Возвращает SupportedOpsets
```

<a id="sym-284561"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::__anon9eb5d4920202

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 297 · function

```
UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::ListAllRegisteredOperators::__anon9eb5d4920202(const FLoggableOperatorDesc& lhs, const FLoggableOperatorDesc& rhs)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает lhs.GetDomainAndName() < rhs.GetDomainAndName()
```

<a id="sym-284562"></a>

## UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpFindFunctions

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 320 · function

```
const FOperatorFunctions * UE::NNERuntimeRDG::Private::TOperatorRegistryRDG::OpFindFunctions(const FOperatorDesc & OpDesc) const
```

AST · строки 320–337

```
322 Объявляет — const TOperatorVersionToFunctionsMap* VersionToFunctions = Operators.Find(OpDesc);
323 Если (VersionToFunctions != nullptr)
325   Если (VersionToFunctions->Contains(OpDesc.Version))
327     Возвращает &(*VersionToFunctions)[OpDesc.Version]
329   Если (VersionToFunctions->Contains(TOptional<TOperatorVersionType>()))
331     Возвращает &(*VersionToFunctions)[TOptional<TOperatorVersionType>()]
335 Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Operator: %ls is not registered", *OpDesc.GetFullName())
336 Возвращает nullptr
```

<a id="sym-284563"></a>

## UE::NNERuntimeRDG::Private::TModelValidatorRDG::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 353 · function

```
FString UE::NNERuntimeRDG::Private::TModelValidatorRDG::GetName() const
```

Возвращает результат TEXT с аргументами "RDG Model validator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает TEXT("RDG Model validator")
```

<a id="sym-284564"></a>

## UE::NNERuntimeRDG::Private::TModelValidatorRDG::ValidateModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGBase.h, строка 358 · function

```
bool UE::NNERuntimeRDG::Private::TModelValidatorRDG::ValidateModel(TConstArrayView<uint8> InputModel) const
```

AST · строки 358–403

```
360 Объявляет — FNNERuntimeRDGDataModelFormat Format;
362 Объявляет — FMemoryReaderView Reader(InputModel, /*bIsPersitent =*/ true);
364 Вызывает Format.Serialize(Reader)
366 Объявляет — TOperatorRegistryRDG<TOperatorType>* Registry = TOperatorRegistryRDG<TOperatorType>::Get();
367 Вызывает check(Registry != nullptr)
369 Цикл — for (int32 Idx = 0; Idx < Format.Operators.Num(); ++Idx)
371   Объявляет — TArray<ENNETensorDataType> InputTensorTypes;
372   Объявляет — TArray<NNE::FSymbolicTensorShape> InputTensorShapes;
373   Объявляет — NNERuntimeRDGData::Internal::FAttributeMap AttributeMap;
375   Перебор — for (int32 InputTensorIndex: Format.Operators[Idx].InTensors)
377     Вызывает InputTensorTypes.Add(Format.Tensors[InputTensorIndex].DataType)
378     Вызывает InputTensorShapes.Add(NNE::FSymbolicTensorShape::Make(Format.Tensors[InputTensorIndex].Shape))
380   Перебор — for (const FNNERuntimeRDGDataAttributeDesc& Desc : Format.Operators[Idx].Attributes)
382     Вызывает AttributeMap.SetAttribute(Desc.Name, Desc.Value)
385   Объявляет — const FString& OpType = Format.Operators[Idx].TypeName;
387   Объявляет — typename TOperatorRegistryRDG<TOperatorType>::OperatorValidateFunc ValidationFn = Registry->OpFindValidation({{OpType, Format.Operators[Idx].DomainName}, Format.Operators[Idx].Version});
389   Если (!ValidationFn)
391     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "OperatorRegistry failed to find validation for operator:%ls", *OpType)
392     Возвращает false
395   Если (!ValidationFn(AttributeMap, InputTensorTypes, InputTensorShapes))
397     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "OperatorRegistry failed to validate operator:%ls", *OpType)
398     Возвращает false
402 Возвращает true
```

<a id="sym-284565"></a>

## UNNERuntimeRDGHlslImpl::Init

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 58 · function

```
bool UNNERuntimeRDGHlslImpl::Init()
```

AST · строки 58–101

```
60 Объявляет — FOperatorRegistryHlsl* Registry = FOperatorRegistryHlsl::Get();
61 Вызывает check(Registry != nullptr)
63 Вызывает RegisterBatchNormalizationOperator(*Registry)
64 Вызывает RegisterCastOperator(*Registry)
65 Вызывает RegisterConvOperator(*Registry)
66 Вызывает RegisterConcatOperator(*Registry)
67 Вызывает RegisterConstantOperator(*Registry)
68 Вызывает RegisterConvTransposeOperator(*Registry)
69 Вызывает RegisterCumSumOperator(*Registry)
70 Вызывает RegisterDepthToSpaceOperator(*Registry)
71 Вызывает RegisterDropoutOperator(*Registry)
72 Вызывает RegisterElementWiseBinaryOperators(*Registry)
73 Вызывает RegisterElementWiseUnaryOperators(*Registry)
74 Вызывает RegisterElementWiseVariadicOperators(*Registry)
75 Вызывает RegisterFlattenOperator(*Registry)
76 Вызывает RegisterGatherOperator(*Registry)
77 Вызывает RegisterGemmOperator(*Registry)
78 Вызывает RegisterGlobalPoolOperators(*Registry)
79 Вызывает RegisterIdentityOperator(*Registry)
80 Вызывает RegisterInstanceNormalizationOperator(*Registry)
81 Вызывает RegisterLayerNormalizationOperator(*Registry)
82 Вызывает RegisterGatherElementsOperator(*Registry)
83 Вызывает RegisterPadOperator(*Registry)
84 Вызывает RegisterPoolOperators(*Registry)
85 Вызывает RegisterReduceOperators(*Registry)
86 Вызывает RegisterReshapeOperator(*Registry)
87 Вызывает RegisterResizeOperator(*Registry)
88 Вызывает RegisterScatterNDOperator(*Registry)
89 Вызывает RegisterShapeOperator(*Registry)
90 Вызывает RegisterSizeOperator(*Registry)
91 Вызывает RegisterSliceOperator(*Registry)
92 Вызывает RegisterSplitOperator(*Registry)
93 Вызывает RegisterSoftmaxOperator(*Registry)
94 Вызывает RegisterSqueezeOperator(*Registry)
95 Вызывает RegisterTransposeOperator(*Registry)
96 Вызывает RegisterUnsqueezeOperator(*Registry)
97 Вызывает RegisterUpsampleOperator(*Registry)
98 Вызывает RegisterMatMulOperator(*Registry)
100 Возвращает true
```

<a id="sym-284566"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ConsoleCommands::__anonfc477fc50102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 111 · function

```
UE::NNERuntimeRDG::Private::Hlsl::ConsoleCommands::__anonfc477fc50102(const TArray< FString >& Args)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — []
112 Объявляет — FOperatorRegistryHlsl* Registry = FOperatorRegistryHlsl::Get();
113 Вызывает check(Registry != nullptr)
114 Объявляет — FString SupportMatrix = Registry->ListAllRegisteredOperators();
115 Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Operators support matrix: \n%ls", *SupportMatrix)
```

<a id="sym-284567"></a>

## UE::NNERuntimeRDG::Private::Hlsl::Details::CheckCanCreateModelData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 123 · function

```
UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus UE::NNERuntimeRDG::Private::Hlsl::Details::CheckCanCreateModelData(bool bShouldLog,const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 123–162

```
125 Ветка препроцессора — #ifdef NNE_UTILITIES_AVAILABLE
126   Если (FileType.Compare("onnx", ESearchCase::IgnoreCase) != 0)
128     Если (bShouldLog)
130       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Cannot create the model data with id %ls (Filetype: %ls), Only 'onnx' file type is supported", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
132     Возвращает UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus::Fail
136   Если ((TArray<uint8>::SizeType)FileData.Num() != FileData.Num())
138     Если (bShouldLog)
140       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Cannot create the model data with id %ls (Filetype: %ls), models > 2GBs are not supported", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
142     Возвращает UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus::Fail
145   Если (!AdditionalFileData.IsEmpty())
147     Если (bShouldLog)
149       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Cannot create the model data with id %ls (Filetype: %ls), external data not supported at the moment, please convert the model to internal storage. See https://onnx.ai/onnx/repo-docs/ExternalData.html", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
151     Возвращает UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus::Fail
154   Возвращает UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus::Ok
155   Ветка препроцессора — #else
156     Если (bShouldLog)
158       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Cannot create the model data with id %ls (Filetype: %ls), NNERuntimeRDGUtils is not available on this platform", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
160     Возвращает UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus::Fail
```

<a id="sym-284568"></a>

## UNNERuntimeRDGHlslImpl::CanCreateModelData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 168 · function

```
UNNERuntimeRDGHlslImpl::ECanCreateModelDataStatus UNNERuntimeRDGHlslImpl::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

Возвращает результат Details::CheckCanCreateModelData с аргументами /*bShouldLog*/ false , FileType, FileData, AdditionalFileData, FileId, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает Details::CheckCanCreateModelData(/*bShouldLog*/ false , FileType, FileData, AdditionalFileData, FileId, TargetPlatform)
```

<a id="sym-284569"></a>

## UNNERuntimeRDGHlslImplRDG::CanCreateModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 173 · function

```
UNNERuntimeRDGHlslImplRDG::ECanCreateModelRDGStatus UNNERuntimeRDGHlslImplRDG::CanCreateModelRDG(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 173–194

```
175 Объявляет — int32 GuidSize = sizeof(GUID);
176 Объявляет — int32 VersionSize = sizeof(Version);
177 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
179 Если (!SharedData.IsValid())
181   Возвращает ECanCreateModelRDGStatus::Fail
184 Объявляет — TConstArrayView64<uint8> Data = SharedData->GetView();
186 Если (Data.Num() <= GuidSize + VersionSize)
188   Возвращает ECanCreateModelRDGStatus::Fail
190 Объявляет — bool bResult = FGenericPlatformMemory::Memcmp(&(Data[0]), &(GUID), GuidSize) == 0;
191 Обновляет bResult операцией &= с FGenericPlatformMemory::Memcmp(&(Data[GuidSize]), &(Version), VersionSize) == 0
193 Возвращает bResult ? ECanCreateModelRDGStatus::Ok : ECanCreateModelRDGStatus::Fail
```

<a id="sym-284570"></a>

## UNNERuntimeRDGHlslImpl::CreateModelData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 196 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeRDGHlslImpl::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 196–224

```
198 Если (Details::CheckCanCreateModelData(/*bShouldLog*/ true, FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
200   Возвращает {}
203 Ветка препроцессора — #ifdef NNE_UTILITIES_AVAILABLE
204   Объявляет — TUniquePtr<UE::NNERuntimeRDGUtils::Internal::IModelOptimizer> Optimizer = UE::NNERuntimeRDGUtils::Internal::CreateModelOptimizer();
205   Вызывает Optimizer->AddValidator(MakeShared<UE::NNERuntimeRDG::Private::TModelValidatorRDG<FOperatorHlsl>>())
207   Объявляет — TArray<uint8> OutputModel;
208   Если (!Optimizer->Optimize(FileData, OutputModel))
210     Возвращает {}
213   Объявляет — TArray<uint8> Result;
214   Объявляет — FMemoryWriter Writer(Result);
216   Операция — Writer << GUID
217   Операция — Writer << Version
218   Вызывает Writer.Serialize(OutputModel.GetData(), OutputModel.Num())
220   Возвращает MakeShared<UE::NNE::FSharedModelData>(MakeSharedBufferFromArray(MoveTemp(Result)), 0)
221   Ветка препроцессора — #else //NNE_UTILITIES_AVAILABLE
222     Возвращает {}
```

<a id="sym-284571"></a>

## UNNERuntimeRDGHlslImpl::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 226 · function

```
FString UNNERuntimeRDGHlslImpl::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 226–229

```
228 Возвращает FileId.ToString(EGuidFormats::Digits) + "-" + UNNERuntimeRDGHlslImpl::GUID.ToString(EGuidFormats::Digits) + "-" + FString::FromInt(UNNERuntimeRDGHlslImpl::Version)
```

<a id="sym-284572"></a>

## UNNERuntimeRDGHlslImplRDG::CreateModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.cpp, строка 231 · function

```
TSharedPtr<UE::NNE::IModelRDG> UNNERuntimeRDGHlslImplRDG::CreateModelRDG(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 231–244

```
233 Если (CanCreateModelRDG(ModelData) != ECanCreateModelRDGStatus::Ok)
235   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Cannot create a model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
236   Возвращает TSharedPtr<UE::NNE::IModelRDG>()
239 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> Data = ModelData->GetModelData(GetRuntimeName());
240 Вызывает check(Data.IsValid())
241 Объявляет — UE::NNERuntimeRDG::Private::Hlsl::FModel* Model = new UE::NNERuntimeRDG::Private::Hlsl::FModel(Data);
243 Возвращает TSharedPtr<UE::NNE::IModelRDG>(Model)
```

<a id="sym-284573"></a>

## UNNERuntimeRDGHlslImpl::UNNERuntimeRDGHlslImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 24 · function

```
UNNERuntimeRDGHlslImpl::UNNERuntimeRDGHlslImpl()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-284574"></a>

## UNNERuntimeRDGHlslImpl::~UNNERuntimeRDGHlslImpl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 25 · function

```
UNNERuntimeRDGHlslImpl::~UNNERuntimeRDGHlslImpl()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-284575"></a>

## UNNERuntimeRDGHlslImpl::Init

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 27 · prototype

```
bool UNNERuntimeRDGHlslImpl::Init()
```

[Разбор связанной реализации](symbols-0285.md#sym-284565)

<a id="sym-284576"></a>

## UNNERuntimeRDGHlslImpl::GetRuntimeName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 29 · function

```
FString UNNERuntimeRDGHlslImpl::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeRDGHlsl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("NNERuntimeRDGHlsl")
```

<a id="sym-284577"></a>

## UNNERuntimeRDGHlslImpl::CanCreateModelData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 31 · prototype

```
ECanCreateModelDataStatus UNNERuntimeRDGHlslImpl::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284568)

<a id="sym-284578"></a>

## UNNERuntimeRDGHlslImpl::CreateModelData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 32 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeRDGHlslImpl::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0285.md#sym-284570)

<a id="sym-284579"></a>

## UNNERuntimeRDGHlslImpl::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 33 · prototype

```
FString UNNERuntimeRDGHlslImpl::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284571)

<a id="sym-284580"></a>

## UNNERuntimeRDGHlslImplRDG::~UNNERuntimeRDGHlslImplRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 42 · function

```
UNNERuntimeRDGHlslImplRDG::~UNNERuntimeRDGHlslImplRDG()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-284581"></a>

## UNNERuntimeRDGHlslImplRDG::CanCreateModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 44 · prototype

```
ECanCreateModelRDGStatus UNNERuntimeRDGHlslImplRDG::CanCreateModelRDG(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284569)

<a id="sym-284582"></a>

## UNNERuntimeRDGHlslImplRDG::CreateModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlsl.h, строка 45 · prototype

```
TSharedPtr<UE::NNE::IModelRDG> UNNERuntimeRDGHlslImplRDG::CreateModelRDG(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0285.md#sym-284572)

<a id="sym-284583"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FillTensorSizeShaderParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.cpp, строка 11 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FillTensorSizeShaderParameters(const FTensor & Tensor,TTensorInfoParam & OutTensorInfoParam,int32 Idx)
```

AST · строки 11–18

```
13 Операция — static_assert(NNE::FTensorShape::MaxRank <= NXRT_TENSORSTRIDEINFO_MAX_NUM_DIMENSIONS);
14 Цикл — for (int32 i = 0; i < Tensor.GetShape().Rank(); ++i)
16   Записывает в OutTensorInfoParam[i][Idx] значение Tensor.GetShape().GetData()[i]
```

<a id="sym-284584"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideShaderParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.cpp, строка 23 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideShaderParameters(const FTensor & Tensor,TTensorInfoParam & OutTensorInfoParam,int32 Idx,int32 TargetNumdimensionForBroadcast)
```

AST · строки 23–48

```
25 Если (TargetNumdimensionForBroadcast == -1)
27   Записывает в TargetNumdimensionForBroadcast значение Tensor.GetShape().Rank()
29 Вызывает checkf(TargetNumdimensionForBroadcast >= Tensor.GetShape().Rank(), TEXT("Can't broadcast tensor from rank %d to rank %d, should be inferior or equal."), Tensor.GetShape().Rank(), TargetNumdimensionForBroadcast)
30 Объявляет — int32 Offset = TargetNumdimensionForBroadcast - Tensor.GetShape().Rank();
32 Операция — static_assert(NNE::FTensorShape::MaxRank <= NXRT_TENSORSTRIDEINFO_MAX_NUM_DIMENSIONS);
33 Цикл — for (int32 i = 7; i >= 0; --i)
35   Если (i >= TargetNumdimensionForBroadcast || i < Offset)
37     Записывает в OutTensorInfoParam[i][Idx] значение 0
39   Иначе
39     Если (i == TargetNumdimensionForBroadcast - 1)
41       Записывает в OutTensorInfoParam[i][Idx] значение 1
43     Иначе
45       Записывает в OutTensorInfoParam[i][Idx] значение OutTensorInfoParam[i + 1][Idx] * Tensor.GetShape().GetData()[i + 1 - Offset]
```

<a id="sym-284585"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideForBroadcastShaderParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.cpp, строка 53 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideForBroadcastShaderParameters(const FTensor & Tensor,int32 OutputNumdimension,TTensorInfoParam & OutTensorInfoParam,int32 Idx)
```

AST · строки 53–66

```
55 Вызывает checkf(OutputNumdimension >= Tensor.GetShape().Rank(), TEXT("Can't broadcast tensor from rank %d to rank %d, should be inferior or equal."), Tensor.GetShape().Rank(), OutputNumdimension)
56 Вызывает FillTensorStrideShaderParameters(Tensor, OutTensorInfoParam, Idx, OutputNumdimension)
57 Объявляет — int32 Offset = OutputNumdimension - Tensor.GetShape().Rank();
58 Цикл — for (int32 i = Offset; i < OutputNumdimension; ++i)
61   Если (Tensor.GetShape().GetData()[i - Offset] == 1)
63     Записывает в OutTensorInfoParam[i][Idx] значение 0
```

<a id="sym-284586"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ComputeElementWiseThreadGroups

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.cpp, строка 70 · function

```
FIntVector UE::NNERuntimeRDG::Private::Hlsl::ComputeElementWiseThreadGroups(uint32 ElementCount,uint32 GroupSizeX)
```

AST · строки 70–83

```
72 Объявляет — FIntVector ThreadGroupCount;
73 Записывает в ThreadGroupCount.X значение FMath::DivideAndRoundUp(ElementCount, GroupSizeX)
74 Записывает в ThreadGroupCount.Y значение 1
75 Записывает в ThreadGroupCount.Z значение 1
76 Если (ThreadGroupCount.X > GRHIMaxDispatchThreadGroupsPerDimension.X)
78   Записывает в ThreadGroupCount.Y значение FMath::DivideAndRoundUp(ThreadGroupCount.X, GRHIMaxDispatchThreadGroupsPerDimension.X)
79   Записывает в ThreadGroupCount.X значение FMath::DivideAndRoundUp(ThreadGroupCount.X, ThreadGroupCount.Y)
80   Вызывает ensure(ThreadGroupCount.Y <= GRHIMaxDispatchThreadGroupsPerDimension.Y)
82 Возвращает ThreadGroupCount
```

<a id="sym-284587"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FTensorInfoParamArraySpan::operator []

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.h, строка 22 · function

```
FUintVector4 & UE::NNERuntimeRDG::Private::Hlsl::FTensorInfoParamArraySpan::operator [](uint32 Idx)
```

Границы Ctags · строки 22–27

```
24 Вызывает check(Idx < Length)
25 Вызывает check(ArrayAtFunction)
26 Возвращает ArrayAtFunction(Offset + Idx)
```

<a id="sym-284588"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FillTensorSizeShaderParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.h, строка 31 · prototype

```
void UE::NNERuntimeRDG::Private::Hlsl::FillTensorSizeShaderParameters(const FTensor & Tensor,TTensorInfoParam & OutTensorInfoParam,int32 Idx)
```

[Разбор связанной реализации](symbols-0285.md#sym-284583)

<a id="sym-284589"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideShaderParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.h, строка 33 · prototype

```
void UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideShaderParameters(const FTensor & Tensor,TTensorInfoParam & OutTensorInfoParam,int32 Idx,int32 TargetNumdimensionForBroadcast=-1)
```

[Разбор связанной реализации](symbols-0285.md#sym-284584)

<a id="sym-284590"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideForBroadcastShaderParameters

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.h, строка 35 · prototype

```
void UE::NNERuntimeRDG::Private::Hlsl::FillTensorStrideForBroadcastShaderParameters(const FTensor & Tensor,int32 OutputNumdimension,TTensorInfoParam & OutTensorInfoParam,int32 Idx)
```

[Разбор связанной реализации](symbols-0285.md#sym-284585)

<a id="sym-284591"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ComputeElementWiseThreadGroups

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslHelper.h, строка 36 · prototype

```
FIntVector UE::NNERuntimeRDG::Private::Hlsl::ComputeElementWiseThreadGroups(uint32 ElementCount,uint32 GroupSizeX)
```

[Разбор связанной реализации](symbols-0285.md#sym-284586)

<a id="sym-284592"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::~FOperatorHlsl

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslOp.h, строка 14 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::~FOperatorHlsl()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284593"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::Initialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslOp.h, строка 15 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::Initialize(TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & Attributes)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284594"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::Dispatch

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslOp.h, строка 16 · prototype

```
void UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::Dispatch(FRDGBuilder & GraphBuilder,TConstArrayView<FTensorRDGRef> InInputTensors,TConstArrayView<FTensorRDGRef> InOutputTensors)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284595"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::OptimizeInputsWeights

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGHlslOp.h, строка 17 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FOperatorHlsl::OptimizeInputsWeights(TArrayView<FTensorRDGRef> InputWeights)
```

Границы Ctags · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-284596"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::LoadModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 16 · function

```
bool UE::NNERuntimeRDG::Private::FModelInstanceRDG::LoadModel(TConstArrayView<uint8> ModelData,FNNERuntimeRDGDataModelFormat & Format,int32 GuidAndVersionSize)
```

AST · строки 16–107

```
18 Объявляет — TConstArrayView<uint8> ModelBuffer = { &(ModelData.GetData()[GuidAndVersionSize]), ModelData.Num() - GuidAndVersionSize };
20 Объявляет — FMemoryReaderView Reader(ModelBuffer, /*bIsPersitent =*/ true);
21 Вызывает Reader.SetIsPersistent(true)
23 Вызывает Format.Serialize(Reader)
26 Вызывает InputSymbolicTensors.Empty()
27 Вызывает OutputSymbolicTensors.Empty()
30 Вызывает AllSymbolicTensorDescs.Empty()
31 Вызывает IntermediateTensorIndices.Empty()
32 Вызывает WeightTensorIndices.Empty()
33 Вызывает InputTensorIndices.Empty()
34 Вызывает OutputTensorIndices.Empty()
35 Вызывает EmptyTensorIndices.Empty()
36 Вызывает OperatorInputTensorIndices.Empty()
37 Вызывает OperatorOutputTensorIndices.Empty()
40 Цикл — for (int32 Idx = 0; Idx < Format.Tensors.Num(); ++Idx)
42   Объявляет — const FNNERuntimeRDGDataTensorDesc& FormatTensorDesc = Format.Tensors[Idx];
44   Объявляет — const NNE::FSymbolicTensorShape SymbolicShape = NNE::FSymbolicTensorShape::Make(FormatTensorDesc.Shape);
45   Объявляет — const NNE::FTensorDesc SymbolicTensor = NNE::FTensorDesc::Make(FormatTensorDesc.Name, SymbolicShape, FormatTensorDesc.DataType);
47   Если (FormatTensorDesc.Type != ENNERuntimeRDGDataTensorType::Empty && FormatTensorDesc.DataType == ENNETensorDataType::None)
49     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Tensor %ls has invalid format: Data type None is reserved for empty tensors.", *SymbolicTensor.GetName())
50     Возвращает false
53   Вызывает AllSymbolicTensorDescs.Emplace(Idx, SymbolicTensor)
55   Если (FormatTensorDesc.Type == ENNERuntimeRDGDataTensorType::Empty)
57     Вызывает EmptyTensorIndices.Emplace(Idx)
59   Иначе
59     Если (FormatTensorDesc.Type == ENNERuntimeRDGDataTensorType::Input)
61       Вызывает InputTensorIndices.Emplace(Idx)
62       Вызывает InputSymbolicTensors.Emplace(SymbolicTensor)
64     Иначе
64       Если (FormatTensorDesc.Type == ENNERuntimeRDGDataTensorType::Output)
66         Вызывает OutputTensorIndices.Emplace(Idx)
67         Вызывает OutputSymbolicTensors.Emplace(SymbolicTensor)
69       Иначе
69         Если (FormatTensorDesc.Type == ENNERuntimeRDGDataTensorType::Intermediate)
71           Вызывает IntermediateTensorIndices.Emplace(Idx)
73         Иначе
73           Если (FormatTensorDesc.Type == ENNERuntimeRDGDataTensorType::Initializer)
75             Вызывает WeightTensorIndices.Emplace(Idx)
76             Если (!SymbolicTensor.GetShape().IsConcrete())
78               Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Weight tensor %ls should have a concrete shape", *SymbolicTensor.GetName())
79               Возвращает false
82             Объявляет — const NNE::FTensorShape TensorShape = NNE::FTensorShape::MakeFromSymbolic(SymbolicTensor.GetShape());
83             Объявляет — FTensorRDG& WeightRDG = WeightTensorRDGs.Emplace_GetRef(FTensorRDG::Make(SymbolicTensor, TensorShape, nullptr));
85             Если (WeightRDG.GetDataSize() != FormatTensorDesc.DataSize)
87               Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Weight %ls has incorrect size. Expected %lld bytes, got %lld", *SymbolicTensor.GetName(), FormatTensorDesc.DataSize, WeightRDG.GetDataSize())
88               Возвращает false
91             Объявляет — const uint8* DataPtr = Format.TensorData.GetData() + FormatTensorDesc.DataOffset;
92             Объявляет — TConstArrayView<uint8> DataView = MakeArrayView(DataPtr, FormatTensorDesc.DataSize);
94             Вызывает WeightRDG.SetPreparedData(DataView)
96   Вызывает checkf(FormatTensorDesc.Type != ENNERuntimeRDGDataTensorType::None, TEXT("Unsupported tensor type None"))
100 Цикл — for (int32 Idx = 0; Idx < Format.Operators.Num(); ++Idx)
102   Вызывает OperatorInputTensorIndices.Emplace(Format.Operators[Idx].InTensors)
103   Вызывает OperatorOutputTensorIndices.Emplace(Format.Operators[Idx].OutTensors)
106 Возвращает true
```

<a id="sym-284597"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorDescs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 109 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorDescs() const
```

AST · строки 109–112

```
111 Возвращает InputSymbolicTensors
```

<a id="sym-284598"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 114 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorDescs() const
```

AST · строки 114–117

```
116 Возвращает OutputSymbolicTensors
```

<a id="sym-284599"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorShapes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 119 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorShapes() const
```

AST · строки 119–122

```
121 Возвращает InputTensorShapes
```

<a id="sym-284600"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 124 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorShapes() const
```

AST · строки 124–127

```
126 Возвращает OutputTensorShapes
```

<a id="sym-284601"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetInputTensorShapes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 129 · function

```
FModelInstanceRDG::ESetInputTensorShapesStatus UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

AST с фрагментами · строки 129–235

```
131 Вызывает OutputTensorShapes.Reset(OutputTensorIndices.Num())
134 Вызывает InputTensorShapes.Reset(InInputShapes.Num())
135 Если (InInputShapes.Num() != InputSymbolicTensors.Num())
137   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Number of input shapes does not match number of input tensors")
138   Возвращает ESetInputTensorShapesStatus::Fail
140 Цикл — for (int32 i = 0; i < InInputShapes.Num(); ++i)
142   Объявляет — const NNE::FTensorDesc SymbolicDesc = InputSymbolicTensors[i];
143   Если (!InInputShapes[i].IsCompatibleWith(SymbolicDesc.GetShape()))
145     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Input shape does not match input tensor %ls of index %d", *SymbolicDesc.GetName(), i)
146     Возвращает ESetInputTensorShapesStatus::Fail
149 Записывает в InputTensorShapes значение InInputShapes
152 Вызывает AllTensorRDGRefs.Reserve(AllSymbolicTensorDescs.Num())
154 Вызывает InputTensorRDGs.Reset(InputTensorIndices.Num())
155 Цикл — for (int32 i = 0; i < InputTensorIndices.Num(); ++i)
157   Объявляет — const int32 Idx = InputTensorIndices[i];
158   Объявляет — const NNE::FTensorDesc& TensorDesc = InputSymbolicTensors[i];
159   Объявляет — const NNE::FTensorShape& TensorShape = InputTensorShapes[i];
161   Вызывает InputTensorRDGs.Emplace(FTensorRDG::Make(TensorDesc, TensorShape, nullptr))
162   Вызывает AllTensorRDGRefs.Emplace(Idx, &InputTensorRDGs[i])
165 Цикл — for (int32 i = 0; i < WeightTensorIndices.Num(); ++i)
167   Объявляет — const int32 Idx = WeightTensorIndices[i];
169   Вызывает AllTensorRDGRefs.Emplace(Idx, &WeightTensorRDGs[i])
172 Вызывает IntermediateTensorRDGs.Reset(IntermediateTensorIndices.Num())
173 Цикл — for (int32 i = 0; i < IntermediateTensorIndices.Num(); ++i)
175   Объявляет — const int32 Idx = IntermediateTensorIndices[i];
176   Объявляет — const NNE::FTensorDesc& TensorDesc = AllSymbolicTensorDescs[Idx];
177   Объявляет — const NNE::FTensorShape TensorShape = NNE::FTensorShape::MakeFromSymbolic(TensorDesc.GetShape());
179   Вызывает IntermediateTensorRDGs.Emplace(FTensorRDG::Make(TensorDesc, TensorShape, nullptr))
180   Вызывает AllTensorRDGRefs.Emplace(Idx, &IntermediateTensorRDGs[i])
183 Вызывает OutputTensorRDGs.Reset(OutputTensorIndices.Num())
184 Цикл — for (int32 i = 0; i < OutputTensorIndices.Num(); ++i)
186   Объявляет — const int32 Idx = OutputTensorIndices[i];
187   Объявляет — const NNE::FTensorDesc& TensorDesc = OutputSymbolicTensors[i];
188   Объявляет — const NNE::FTensorShape TensorShape = NNE::FTensorShape::MakeFromSymbolic(TensorDesc.GetShape());
190   Вызывает OutputTensorRDGs.Emplace(FTensorRDG::Make(TensorDesc, TensorShape, nullptr))
191   Вызывает AllTensorRDGRefs.Emplace(Idx, &OutputTensorRDGs[i])
194 Вызывает EmptyTensorRDGs.Reset(EmptyTensorIndices.Num())
195 Цикл — for (int32 i = 0; i < EmptyTensorIndices.Num(); ++i)
197   Объявляет — const int32 Idx = EmptyTensorIndices[i];
198   Объявляет — const NNE::FTensorDesc& TensorDesc = AllSymbolicTensorDescs[Idx];
199   Объявляет — const NNE::FTensorShape TensorShape = NNE::FTensorShape::MakeFromSymbolic(TensorDesc.GetShape());
201   Вызывает EmptyTensorRDGs.Emplace(FTensorRDG::Make(TensorDesc, TensorShape, nullptr))
202   Вызывает AllTensorRDGRefs.Emplace(Idx, &EmptyTensorRDGs[i])
205 Вызывает checkCode( checkf(AllTensorRDGRefs.Num() == AllSymbolicTensorDescs.Num(), TEXT("Some tensor was not allocated for model preparation.")); )
210 Если (PrepareTensorShapesAndData() != 0)
212   Возвращает ESetInputTensorShapesStatus::Fail
215 Вложенное определение — checkCode(
219 Операция — ;
220 Фрагмент с неоднозначным синтаксисом — )
220 Операция — ;
223 Перебор — for (int32 OutputIndices : OutputTensorIndices)
225   Вызывает OutputTensorShapes.Emplace(AllTensorRDGRefs[OutputIndices]->GetShape())
228 Вызывает check(InputTensorIndices.Num() + OutputTensorIndices.Num() + WeightTensorIndices.Num() + IntermediateTensorIndices.Num() + EmptyTensorIndices.Num() == AllTensorRDGRefs.Num())
229 Вызывает check(InputTensorShapes.Num() == InputSymbolicTensors.Num())
230 Вызывает check(OutputTensorShapes.Num() == OutputSymbolicTensors.Num())
231 Вызывает check(WeightTensorIndices.Num() == WeightTensorRDGs.Num())
232 Вызывает check(AllTensorRDGRefs.Num() == AllSymbolicTensorDescs.Num())
234 Возвращает ESetInputTensorShapesStatus::Ok
```

<a id="sym-284602"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::CreateRDGBufferDescForTensorRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 237 · function

```
FRDGBufferDesc UE::NNERuntimeRDG::Private::FModelInstanceRDG::CreateRDGBufferDescForTensorRDG(const FTensorRDG & Tensor)
```

AST · строки 237–247

```
239 Объявляет — const uint32 ElementByteSize = Tensor.GetElementByteSize();
240 Объявляет — const uint32 TotalByteCount = ElementByteSize * Tensor.GetVolume();
243 Объявляет — const uint32 TargetByteCount = FMath::DivideAndRoundUp(TotalByteCount, (uint32)NNERUNTIMERDGHLSL_BUFFER_LENGTH_ALIGNMENT) * NNERUNTIMERDGHLSL_BUFFER_LENGTH_ALIGNMENT;
245 Объявляет — const FRDGBufferDesc Desc = FRDGBufferDesc::CreateBufferDesc(ElementByteSize, TargetByteCount / ElementByteSize);
246 Возвращает Desc
```

<a id="sym-284603"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::EnqueueRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 252 · function

```
FModelInstanceRDG::EEnqueueRDGStatus UE::NNERuntimeRDG::Private::FModelInstanceRDG::EnqueueRDG(FRDGBuilder & RDGBuilder,TConstArrayView<NNE::FTensorBindingRDG> InInputBindings,TConstArrayView<NNE::FTensorBindingRDG> InOutputBindings)
```

AST с фрагментами · строки 252–311

```
254 Вызывает check(IsInRenderingThread())
256 Объявляет — int32 Res;
259 Если (InputTensorShapes.Num() == 0)
261   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Input shapes are not set, please call SetInputTensorShapes.")
262   Возвращает EEnqueueRDGStatus::Fail
265 Записывает в Res значение SetTensors(RDGBuilder, InputTensorRDGs, InInputBindings)
266 Если (Res != -1)
268   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Invalid buffer for input tensor binding at index %d", Res)
269   Возвращает EEnqueueRDGStatus::Fail
272 Записывает в Res значение SetTensors(RDGBuilder, OutputTensorRDGs, InOutputBindings)
273 Если (Res != -1)
275   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Invalid buffer for output tensor binding at index %d", Res)
276   Возвращает EEnqueueRDGStatus::Fail
281 Объявляет — bool bBuffersUploadedAndRegisteredToRDGGraph = PrepareModelRDG(RDGBuilder);
284 Перебор — for (FTensorRDG& TensorRDG : IntermediateTensorRDGs)
286   Если (!TensorRDG.IsConstant())
288     Объявляет — const FRDGBufferDesc BufferDesc = CreateRDGBufferDescForTensorRDG(TensorRDG);
289     Объявляет — const FRDGBufferRef TensorBuffer = RDGBuilder.CreateBuffer(BufferDesc, TEXT("NNE.Tensor.Intermediate"), ERDGBufferFlags::None);
290     Вызывает check(!bBuffersUploadedAndRegisteredToRDGGraph || TensorRDG.GetBuffer() == nullptr)
291     Вызывает TensorRDG.SetBuffer(TensorBuffer)
297 Если (bBuffersUploadedAndRegisteredToRDGGraph)
299   Вложенное определение — checkCode(
304   Фрагмент с неоднозначным синтаксисом — )
304   Операция — ;
308 Вызывает AddDispatchOps_RenderThread(RDGBuilder)
310 Возвращает EEnqueueRDGStatus::Ok
```

<a id="sym-284604"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetTensors

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.cpp, строка 313 · function

```
int32 UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetTensors(FRDGBuilder & GraphBuilder,FTensorRDGArray & InTensorRDGs,TConstArrayView<NNE::FTensorBindingRDG> InBindings)
```

AST · строки 313–335

```
315 Вызывает check(InBindings.Num() == InTensorRDGs.Num())
317 Цикл — for (int32 Idx = 0; Idx < InBindings.Num(); ++Idx)
319   Объявляет — FTensorRDG& TensorRDG = InTensorRDGs[Idx];
320   Объявляет — const NNE::FTensorBindingRDG& Binding = InBindings[Idx];
321   Если (Binding.Buffer == nullptr)
323     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "nullptr buffer encountered.")
324     Возвращает Idx
326   Если (Binding.Buffer->GetSize() % NNERUNTIMERDGHLSL_BUFFER_LENGTH_ALIGNMENT != 0)
328     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Buffer has size %i which is not a multiple of %i", Binding.Buffer->GetSize(), NNERUNTIMERDGHLSL_BUFFER_LENGTH_ALIGNMENT)
329     Возвращает Idx
331   Вызывает TensorRDG.SetBuffer(Binding.Buffer)
334 Возвращает -1
```

<a id="sym-284605"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::FModelInstanceRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 18 · function

```
UE::NNERuntimeRDG::Private::FModelInstanceRDG::FModelInstanceRDG()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-284606"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::~FModelInstanceRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 19 · prototype

```
UE::NNERuntimeRDG::Private::FModelInstanceRDG::~FModelInstanceRDG()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284607"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorDescs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 21 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorDescs() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284597)

<a id="sym-284608"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 22 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorDescs() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284598)

<a id="sym-284609"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorShapes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 23 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetInputTensorShapes() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284599)

<a id="sym-284610"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 24 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeRDG::Private::FModelInstanceRDG::GetOutputTensorShapes() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284600)

<a id="sym-284611"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetInputTensorShapes

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 25 · prototype

```
ESetInputTensorShapesStatus UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0285.md#sym-284601)

<a id="sym-284612"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::EnqueueRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 26 · prototype

```
EEnqueueRDGStatus UE::NNERuntimeRDG::Private::FModelInstanceRDG::EnqueueRDG(FRDGBuilder & RDGBuilder,TConstArrayView<NNE::FTensorBindingRDG> InInputBindings,TConstArrayView<NNE::FTensorBindingRDG> InOutputBindings)
```

[Разбор связанной реализации](symbols-0285.md#sym-284603)

<a id="sym-284613"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::CreateRDGBufferDescForTensorRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 29 · prototype

```
FRDGBufferDesc UE::NNERuntimeRDG::Private::FModelInstanceRDG::CreateRDGBufferDescForTensorRDG(const FTensorRDG & Tensor)
```

[Разбор связанной реализации](symbols-0285.md#sym-284602)

<a id="sym-284614"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::LoadModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 30 · prototype

```
bool UE::NNERuntimeRDG::Private::FModelInstanceRDG::LoadModel(TConstArrayView<uint8> ModelData,FNNERuntimeRDGDataModelFormat & Format,int32 GuidAndVersionSize)
```

[Разбор связанной реализации](symbols-0285.md#sym-284596)

<a id="sym-284615"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetTensors

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 31 · prototype

```
int32 UE::NNERuntimeRDG::Private::FModelInstanceRDG::SetTensors(FRDGBuilder & GraphBuilder,FTensorRDGArray & InTensorRDGs,TConstArrayView<NNE::FTensorBindingRDG> InBindings)
```

[Разбор связанной реализации](symbols-0285.md#sym-284604)

<a id="sym-284616"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::PrepareTensorShapesAndData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 33 · prototype

```
int UE::NNERuntimeRDG::Private::FModelInstanceRDG::PrepareTensorShapesAndData()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284617"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::PrepareModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 34 · function

```
bool UE::NNERuntimeRDG::Private::FModelInstanceRDG::PrepareModelRDG(FRDGBuilder & RDGBuilder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-284618"></a>

## UE::NNERuntimeRDG::Private::FModelInstanceRDG::AddDispatchOps_RenderThread

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModel.h, строка 35 · prototype

```
void UE::NNERuntimeRDG::Private::FModelInstanceRDG::AddDispatchOps_RenderThread(FRDGBuilder & GraphBuilder)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284619"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ModelUtils::OpCreate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 19 · function

```
FOperatorHlsl * UE::NNERuntimeRDG::Private::Hlsl::ModelUtils::OpCreate(const FOperatorDesc & OpDesc,TConstArrayView<NNE::FTensorDesc> InputTensorDescs,TConstArrayView<NNE::FTensorDesc> OutputTensorDescs,const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap)
```

AST · строки 19–39

```
21 Объявляет — FOperatorRegistryHlsl::OperatorCreateFunc CreateFn = FOperatorRegistryHlsl::Get()->OpFind(OpDesc);
23 Если (!CreateFn)
25   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Operator registry failed to find operator: %ls", *OpDesc.GetFullName())
26   Возвращает nullptr
29 Объявляет — FOperatorHlsl* Op = CreateFn();
31 Если (!Op->Initialize(InputTensorDescs, OutputTensorDescs, AttributeMap))
33   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Error initializing operator: %ls", *OpDesc.GetFullName())
34   Операция — delete Op
35   Возвращает nullptr
38 Возвращает Op
```

<a id="sym-284620"></a>

## UE::NNERuntimeRDG::Private::Hlsl::ModelUtils::GetTensorRefIfWeightAndOnlyUsedByOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 41 · function

```
FTensorRDGRef UE::NNERuntimeRDG::Private::Hlsl::ModelUtils::GetTensorRefIfWeightAndOnlyUsedByOperator(int32 TensorIndex,int32 OperatorIdx,TConstArrayView<FNNERuntimeRDGDataOperatorDesc> Operators,TConstArrayView<int32> WeightTensorIndices,FTensorRDGArray & WeightTensorRDGs)
```

AST · строки 41–62

```
44 Цикл — for (int32 Idx = 0; Idx < Operators.Num(); ++Idx)
46   Если (Idx == OperatorIdx)
47     Переходит к следующей итерации — continue;
48   Перебор — for (int32 InputTensorIndex : Operators[Idx].InTensors)
50     Если (InputTensorIndex == TensorIndex)
51       Возвращает nullptr
55 Объявляет — int32 WeightIndex;
56 Если (WeightTensorIndices.Find(TensorIndex, WeightIndex))
58   Возвращает &WeightTensorRDGs[WeightIndex]
61 Возвращает nullptr
```

<a id="sym-284621"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 66 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareModelRDG(FRDGBuilder & RDGBuilder)
```

AST с фрагментами · строки 66–116

```
69 Вызывает check(IntermediateTensorRDGs.Num() == ConstantsExternalRDGResources.Num())
70 Цикл — for (int32 Idx = 0; Idx < ConstantsExternalRDGResources.Num(); ++Idx)
72   Объявляет — FTensorRDG& Tensor = IntermediateTensorRDGs[Idx];
73   Объявляет — TRefCountPtr<FRDGPooledBuffer>& PooledBuffer = ConstantsExternalRDGResources[Idx];
75   Если (Tensor.HasPreparedData())
77     Если (!PooledBuffer.IsValid())
79       Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(Tensor.GetElementByteSize(), Tensor.GetVolume());
80       Объявляет — const FRDGBufferRef TransientRDGBuffer = RDGBuilder.CreateBuffer(BufferDesc, TEXT("NNE.Tensor.Intermediate.Constant"), ERDGBufferFlags::None);
81       Объявляет — const uint8* TensorData = Tensor.GetPreparedData<uint8>().GetData();
82       Записывает в PooledBuffer значение RDGBuilder.ConvertToExternalBuffer(TransientRDGBuffer)
85       Вызывает RDGBuilder.QueueBufferUpload(TransientRDGBuffer, TensorData, Tensor.GetDataSize(), ERDGInitialDataFlags::None)
87     Вызывает check(PooledBuffer.IsValid())
88     Объявляет — FRDGBufferRef Buffer = RDGBuilder.RegisterExternalBuffer(PooledBuffer);
89     Вызывает Tensor.SetBuffer(Buffer)
91   Иначе
93     Вызывает Tensor.SetBuffer(nullptr)
98 Вызывает check(WeightTensorRDGs.Num() == WeightsExternalRDGResources.Num())
99 Цикл — for (int32 Idx = 0; Idx < WeightsExternalRDGResources.Num(); ++Idx)
101   Объявляет — const TRefCountPtr<FRDGPooledBuffer>& PooledBuffer = WeightsExternalRDGResources[Idx];
102   Объявляет — FTensorRDG& Tensor = WeightTensorRDGs[Idx];
104   Если (Tensor.HasPreparedData())
106     Объявляет — FRDGBufferRef Buffer = RDGBuilder.RegisterExternalBuffer(PooledBuffer);
107     Вызывает Tensor.SetBuffer(Buffer)
109   Иначе
111     Вызывает Tensor.SetBuffer(nullptr)
115 Возвращает true
```

<a id="sym-284622"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::~FModelInstance

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 118 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::~FModelInstance()
```

AST · строки 118–125

```
120 Перебор — for (FOperatorHlsl* Operator : Operators)
122   Операция — delete Operator
124 Вызывает Operators.Empty()
```

<a id="sym-284623"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::Init

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 127 · function

```
bool UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::Init(TConstArrayView<uint8> ModelData)
```

AST · строки 127–187

```
129 Вызывает check(ModelData.Num() > 0)
130 Объявляет — FNNERuntimeRDGDataModelFormat Format;
131 Объявляет — int32 GuidSize = sizeof(UNNERuntimeRDGHlslImpl::GUID);
132 Объявляет — int32 VersionSize = sizeof(UNNERuntimeRDGHlslImpl::Version);
134 Если (!LoadModel(ModelData, Format, GuidSize+VersionSize))
136   Возвращает false
139 Объявляет — TArray<NNE::FTensorDesc> Inputs;
140 Объявляет — TArray<NNE::FTensorDesc> Outputs;
141 Объявляет — TArray<FTensorRDGRef> InputsAsWeights;
144 Цикл — for (int32 Idx = 0; Idx < Format.Operators.Num(); ++Idx)
146   Объявляет — const FOperatorDesc OperatorDesc {{Format.Operators[Idx].TypeName, Format.Operators[Idx].DomainName}, Format.Operators[Idx].Version};
147   Вызывает Inputs.Reset()
148   Вызывает Outputs.Reset()
149   Вызывает InputsAsWeights.Reset()
150   Объявляет — UE::NNERuntimeRDGData::Internal::FAttributeMap AttributeMap;
152   Перебор — for (int32 InputTensorIndex : Format.Operators[Idx].InTensors)
154     Объявляет — FTensorRDGRef InputAsWeight = ModelUtils::GetTensorRefIfWeightAndOnlyUsedByOperator(InputTensorIndex, Idx, Format.Operators, WeightTensorIndices, WeightTensorRDGs);
156     Вызывает Inputs.Emplace(AllSymbolicTensorDescs[InputTensorIndex])
157     Вызывает InputsAsWeights.Emplace(InputAsWeight)
159   Перебор — for (int32 OutputTensorIndex : Format.Operators[Idx].OutTensors)
161     Вызывает Outputs.Emplace(AllSymbolicTensorDescs[OutputTensorIndex])
163   Перебор — for (const FNNERuntimeRDGDataAttributeDesc& Desc : Format.Operators[Idx].Attributes)
165     Вызывает AttributeMap.SetAttribute(Desc.Name, Desc.Value)
168   Объявляет — FOperatorHlsl* Op = ModelUtils::OpCreate(OperatorDesc, Inputs, Outputs, AttributeMap);
170   Если (!Op)
172     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to create operator:%ls", *OperatorDesc.GetFullName())
175     Возвращает false
178   Вызывает Op->OptimizeInputsWeights(InputsAsWeights)
180   Вызывает Operators.Add(Op)
184 Вызывает PrepareWeights()
186 Возвращает true
```

<a id="sym-284624"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::AddDispatchOps_RenderThread

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 189 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::AddDispatchOps_RenderThread(FRDGBuilder & GraphBuilder)
```

AST · строки 189–228

```
191 Объявляет — static constexpr int32 MaxExpectedInput = 10;
192 Объявляет — TArray<FTensorRDGRef, TInlineAllocator<MaxExpectedInput>> InputTensors;
194 Объявляет — static constexpr int32 MaxExpectedOutput = 2;
195 Объявляет — TArray<FTensorRDGRef, TInlineAllocator<MaxExpectedOutput>> OutputTensors;
198 Цикл — for (int32 Idx = 0; Idx < Operators.Num(); ++Idx)
200   Вызывает InputTensors.Reset(OperatorInputTensorIndices.Num())
201   Перебор — for (int32 i : OperatorInputTensorIndices[Idx])
203     Вызывает InputTensors.Add(AllTensorRDGRefs[i])
205   Объявляет — bool AllOutputTensorConstant = true;
206   Вызывает OutputTensors.Reset(OperatorOutputTensorIndices.Num())
207   Перебор — for (int32 i : OperatorOutputTensorIndices[Idx])
209     Обновляет AllOutputTensorConstant операцией &= с AllTensorRDGRefs[i]->IsConstant()
210     Вызывает OutputTensors.Add(AllTensorRDGRefs[i])
214   Если (!AllOutputTensorConstant)
216     Вызывает Operators[Idx]->Dispatch(GraphBuilder, InputTensors, OutputTensors)
221 Перебор — for (const FTensorRDG& OutputTensor : OutputTensorRDGs)
223   Если (OutputTensor.HasPreparedData())
225     Вызывает GraphBuilder.QueueBufferUpload(OutputTensor.GetBuffer(), OutputTensor.GetPreparedData<uint8>().GetData(), OutputTensor.GetDataSize(), ERDGInitialDataFlags::None)
```

<a id="sym-284625"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareTensorShapesAndData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 230 · function

```
int UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareTensorShapesAndData()
```

AST с фрагментами · строки 230–308

```
232 Вызывает check(AllTensorRDGRefs.Num() == AllSymbolicTensorDescs.Num())
234 Если (Operators.Num() == 0)
236   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "No operators in model")
237   Возвращает -1
242 Объявляет — static constexpr int32 MaxExpectedInput = 10;
243 Объявляет — TArray<FTensorRef, TInlineAllocator<MaxExpectedInput>> InputTensors;
244 Объявляет — TArray<FTensorRef> OutputTensors;
245 Объявляет — TArray<bool> AllInitializedTensors;
247 Вызывает checkCode( AllInitializedTensors.Init(false, AllSymbolicTensorDescs.Num())
249 Перебор — for (int32 Idx : InputTensorIndices)
251   Записывает в AllInitializedTensors[Idx] значение true
253 Перебор — for (int32 Idx : WeightTensorIndices)
255   Записывает в AllInitializedTensors[Idx] значение true
257 Перебор — for (int32 Idx : EmptyTensorIndices)
259   Записывает в AllInitializedTensors[Idx] значение true
261 Фрагмент с неоднозначным синтаксисом — )
261 Операция — ;
264 Вызывает ConstantsExternalRDGResources.Reset()
265 Вызывает ConstantsExternalRDGResources.SetNum(IntermediateTensorRDGs.Num())
269 Цикл — for (int32 Idx = 0; Idx < Operators.Num(); ++Idx)
271   Вызывает InputTensors.Reset()
272   Вызывает OutputTensors.Reset()
275   Перебор — for (int32 i : OperatorInputTensorIndices[Idx])
277     Вызывает checkf(AllInitializedTensors[i] == true, TEXT("Input tensor %d for operator %d should have been initialized."), i, Idx)
278     Вызывает InputTensors.Emplace(AllTensorRDGRefs[i])
281   Перебор — for (int32 i : OperatorOutputTensorIndices[Idx])
283     Вызывает OutputTensors.Emplace(AllTensorRDGRefs[i])
284     Вызывает checkf(AllInitializedTensors[i] == false, TEXT("Output tensor %d for operator %d should not have been initialized yet."), i, Idx)
285     Вызывает checkCode(AllInitializedTensors[i] = true)
288   Объявляет — FOperatorHlsl* Op = Operators[Idx];
290   Если (Op->PrepareOutputs(InputTensors, OutputTensors) != 0)
294     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Could not deduce tensor shapes for this model during shape inference, HLSL runtime wont support the model as it need to precompute all shapes for performance reasons.")
295     Вызывает AllTensorRDGRefs.Reset()
296     Возвращает -1
300 Объявляет — checkCode( for (int i = 0; i < AllInitializedTensors.Num(); ++i) { checkf(AllInitializedTensors[i], TEXT("Tensor at index %d, was not initialized by model preparation."), i); }; );
307 Возвращает 0
```

<a id="sym-284626"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 310 · function

```
void UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights()
```

AST · строки 310–383

```
312 Вызывает check(WeightsExternalRDGResources.IsEmpty())
314 Объявляет — auto EnqueueTensorUpload = [](TArray<TRefCountPtr<FRDGPooledBuffer>>& OutExternalRDGResources, FTensorRDGArray& TensorToUploadRDGs, ERDGInitialDataFlags CopyDataFlag) { OutExternalRDGResources.Reset(); OutExternalRDGResources.SetNum(TensorToUploadRDGs.Num()); bool AtLeastOneConstantNonEmptyTensor = false; for (const FTensorRDG& TensorRDG : TensorToUploadRDGs) { if (TensorRDG.HasPreparedData()) { AtLeastOneConstantNonEmptyTensor = true; } } if (!AtLeastOneConstantNonEmptyTensor) { return; } FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(false); ENQUEUE_RENDER_COMMAND(FModelInstance_UploadTensors) ( [Signal, &OutExternalRDGResources, &TensorToUploadRDGs, CopyDataFlag](FRHICommandListImmediate& RHICmdList) { TOptional<ERHIPipeline> Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder RDGBuilder(RHICmdList); for (int32 i = 0; i < TensorToUploadRDGs.Num(); ++i) { FTensorRDG& Tensor = TensorToUploadRDGs[i]; check(!Tensor.HasBuffer()); if (Tensor.HasPreparedData()) { FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(Tensor.GetElementByteSize(), Tensor.GetVolume()); const FRDGBufferRef TransientRDGBuffer = RDGBuilder.CreateBuffer(BufferDesc, TEXT("NNE.Tensor.Weights"), ERDGBufferFlags::None); const uint8* TensorData = Tensor.GetPreparedData<uint8>().GetData(); OutExternalRDGResources[i] = RDGBuilder.ConvertToExternalBuffer(TransientRDGBuffer); RDGBuilder.QueueBufferUpload(TransientRDGBuffer, TensorData, Tensor.GetDataSize(), CopyDataFlag); } } RDGBuilder.Execute(); if (CopyDataFlag == ERDGInitialDataFlags::NoCopy) { //To prevent any problem if model is released before upload is done to the GPU. To be improved. RHICmdList.SubmitAndBlockUntilGPUIdle(); } Signal->Trigger(); } ); Signal->Wait(); // Wait for render thread to finish FGenericPlatformProcess::ReturnSynchEventToPool(Signal); };
382 Вызывает EnqueueTensorUpload(WeightsExternalRDGResources, WeightTensorRDGs, ERDGInitialDataFlags::NoCopy)
```

<a id="sym-284627"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights::__anon245989160102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 316 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights::__anon245989160102(TArray<TRefCountPtr<FRDGPooledBuffer>>& OutExternalRDGResources, FTensorRDGArray& TensorToUploadRDGs, ERDGInitialDataFlags CopyDataFlag)
```

Лямбда AST · строки 316–379

```
314 Захват лямбды — []
317 Вызывает OutExternalRDGResources.Reset()
318 Вызывает OutExternalRDGResources.SetNum(TensorToUploadRDGs.Num())
320 Объявляет — bool AtLeastOneConstantNonEmptyTensor = false;
321 Перебор — for (const FTensorRDG& TensorRDG : TensorToUploadRDGs)
323   Если (TensorRDG.HasPreparedData())
325     Записывает в AtLeastOneConstantNonEmptyTensor значение true
328 Если (!AtLeastOneConstantNonEmptyTensor)
330   Завершает вызов без значения
333 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(false);
335 Вызывает ENQUEUE_RENDER_COMMAND(FModelInstance_UploadTensors) ( [Signal, &OutExternalRDGResources, &TensorToUploadRDGs, CopyDataFlag](FRHICommandListImmediate& RHICmdList) { TOptional<ERHIPipeline> Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder RDGBuilder(RHICmdList); for (int32 i = 0; i < TensorToUploadRDGs.Num(); ++i) { FTensorRDG& Tensor = TensorToUploadRDGs[i]; check(!Tensor.HasBuffer()); if (Tensor.HasPreparedData()) { FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(Tensor.GetElementByteSize(), Tensor.GetVolume()); const FRDGBufferRef TransientRDGBuffer = RDGBuilder.CreateBuffer(BufferDesc, TEXT("NNE.Tensor.Weights"), ERDGBufferFlags::None); const uint8* TensorData = Tensor.GetPreparedData<uint8>().GetData(); OutExternalRDGResources[i] = RDGBuilder.ConvertToExternalBuffer(TransientRDGBuffer); RDGBuilder.QueueBufferUpload(TransientRDGBuffer, TensorData, Tensor.GetDataSize(), CopyDataFlag); } } RDGBuilder.Execute(); if (CopyDataFlag == ERDGInitialDataFlags::NoCopy) { //To prevent any problem if model is released before upload is done to the GPU. To be improved. RHICmdList.SubmitAndBlockUntilGPUIdle(); } Signal->Trigger(); } )
376 Вызывает Signal->Wait()
378 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Signal)
```

<a id="sym-284628"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights::__anon245989160102::__anon245989160202

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 338 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights::__anon245989160102::__anon245989160202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 338–373

```
337 Захват лямбды — [Signal, &OutExternalRDGResources, &TensorToUploadRDGs, CopyDataFlag]
339 Объявляет — TOptional<ERHIPipeline> Pipeline = RHICmdList.GetPipeline();
340 Если (Pipeline == ERHIPipeline::None)
342   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
345 Объявляет — FRDGBuilder RDGBuilder(RHICmdList);
347 Цикл — for (int32 i = 0; i < TensorToUploadRDGs.Num(); ++i)
349   Объявляет — FTensorRDG& Tensor = TensorToUploadRDGs[i];
350   Вызывает check(!Tensor.HasBuffer())
351   Если (Tensor.HasPreparedData())
354     Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(Tensor.GetElementByteSize(), Tensor.GetVolume());
355     Объявляет — const FRDGBufferRef TransientRDGBuffer = RDGBuilder.CreateBuffer(BufferDesc, TEXT("NNE.Tensor.Weights"), ERDGBufferFlags::None);
356     Объявляет — const uint8* TensorData = Tensor.GetPreparedData<uint8>().GetData();
358     Записывает в OutExternalRDGResources[i] значение RDGBuilder.ConvertToExternalBuffer(TransientRDGBuffer)
359     Вызывает RDGBuilder.QueueBufferUpload(TransientRDGBuffer, TensorData, Tensor.GetDataSize(), CopyDataFlag)
363 Вызывает RDGBuilder.Execute()
365 Если (CopyDataFlag == ERDGInitialDataFlags::NoCopy)
368   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
372 Вызывает Signal->Trigger()
```

<a id="sym-284629"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModel::CreateModelInstanceRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 385 · function

```
TSharedPtr<NNE::IModelInstanceRDG> UE::NNERuntimeRDG::Private::Hlsl::FModel::CreateModelInstanceRDG()
```

AST · строки 385–398

```
387 Объявляет — FModelInstance* ModelInstance = new FModelInstance();
389 Вызывает check(ModelData.IsValid())
390 Если (!ModelInstance->Init(ModelData->GetView()))
392   Операция — delete ModelInstance
393   Возвращает TSharedPtr<NNE::IModelInstanceRDG>()
396 Объявляет — NNE::IModelInstanceRDG* IModelInstance = static_cast<NNE::IModelInstanceRDG*>(ModelInstance);
397 Возвращает TSharedPtr<NNE::IModelInstanceRDG>(IModelInstance)
```

<a id="sym-284630"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModel::FModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.cpp, строка 400 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FModel::FModel(const TSharedPtr<UE::NNE::FSharedModelData> & InModelData)
```

AST · строки 400–400

```
400 Инициализирует — : ModelData(InModelData)
400 Пустое тело функции.
```

<a id="sym-284631"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::~FModelInstance

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 20 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::~FModelInstance()
```

[Разбор связанной реализации](symbols-0285.md#sym-284622)

<a id="sym-284632"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::Init

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 22 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::Init(TConstArrayView<uint8> ModelData)
```

[Разбор связанной реализации](symbols-0285.md#sym-284623)

<a id="sym-284633"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareTensorShapesAndData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 26 · prototype

```
int UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareTensorShapesAndData()
```

[Разбор связанной реализации](symbols-0285.md#sym-284625)

<a id="sym-284634"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareModelRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 27 · prototype

```
bool UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareModelRDG(FRDGBuilder & RDGBuilder)
```

[Разбор связанной реализации](symbols-0285.md#sym-284621)

<a id="sym-284635"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::AddDispatchOps_RenderThread

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 28 · prototype

```
void UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::AddDispatchOps_RenderThread(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0285.md#sym-284624)

<a id="sym-284636"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 30 · prototype

```
void UE::NNERuntimeRDG::Private::Hlsl::FModelInstance::PrepareWeights()
```

[Разбор связанной реализации](symbols-0285.md#sym-284626)

<a id="sym-284637"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModel::FModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 42 · prototype

```
UE::NNERuntimeRDG::Private::Hlsl::FModel::FModel(const TSharedPtr<UE::NNE::FSharedModelData> & InModelData)
```

[Разбор связанной реализации](symbols-0285.md#sym-284630)

<a id="sym-284638"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModel::~FModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 43 · function

```
UE::NNERuntimeRDG::Private::Hlsl::FModel::~FModel()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-284639"></a>

## UE::NNERuntimeRDG::Private::Hlsl::FModel::CreateModelInstanceRDG

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModelHlsl.h, строка 45 · prototype

```
TSharedPtr<NNE::IModelInstanceRDG> UE::NNERuntimeRDG::Private::Hlsl::FModel::CreateModelInstanceRDG()
```

[Разбор связанной реализации](symbols-0285.md#sym-284629)

<a id="sym-284640"></a>

## UE::NNERuntimeRDG::Private::Details::IsInferenceSupported

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.cpp, строка 26 · function

```
bool UE::NNERuntimeRDG::Private::Details::IsInferenceSupported()
```

AST · строки 26–51

```
28 Объявляет — bool bResult = true;
30 Ветка препроцессора — #ifndef NNE_FORCE_HARDWARE_SUPPORTS_HLSL
31   Если (GMaxRHIFeatureLevel < ERHIFeatureLevel::SM5)
33     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Minimum feature level required is SM5 for current RHI platform.")
34     Записывает в bResult значение false
37   Если (!GRHISupportsWaveOperations)
39     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Current RHI platform doesn't support wave operations.")
40     Записывает в bResult значение false
43   Если (!GRHIGlobals.SupportsNative16BitOps)
45     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Current RHI platform doesn't support native 16-bit operations.")
46     Записывает в bResult значение false
50 Возвращает bResult
```

<a id="sym-284641"></a>

## FNNERuntimeRDGModule::RegisterRuntime

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.cpp, строка 54 · function

```
void FNNERuntimeRDGModule::RegisterRuntime()
```

AST · строки 54–65

```
56 Записывает в NNERuntimeRDGHlsl значение NewObject<UNNERuntimeRDGHlslImpl>()
57 Если (NNERuntimeRDGHlsl.IsValid())
59   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeInterface(NNERuntimeRDGHlsl.Get());
61   Вызывает NNERuntimeRDGHlsl->Init()
62   Вызывает NNERuntimeRDGHlsl->AddToRoot()
63   Вызывает UE::NNE::RegisterRuntime(RuntimeInterface)
```

<a id="sym-284642"></a>

## FNNERuntimeRDGModule::StartupModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.cpp, строка 67 · function

```
void FNNERuntimeRDGModule::StartupModule()
```

AST · строки 67–103

```
69 Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_HLSL
70   Если (FDataDrivenShaderPlatformInfo::GetSupportsNNEShaders(GMaxRHIShaderPlatform))
72     Если (UE::NNERuntimeRDG::Private::Details::IsInferenceSupported())
74       Записывает в NNERuntimeRDGHlsl значение NewObject<UNNERuntimeRDGHlslImplRDG>()
76     Иначе
78       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Not registering inference for runtime because current hardware is incompatible, consider bypassing by setting the define NNE_FORCE_HARDWARE_SUPPORTS_HLSL.")
81   Иначе
83     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Not registering inference for runtime because current RHI shader platform is not enabled, consider setting the flag bSupportsNNEShaders in DataDrivenPlatformInfo.")
86   Ветка препроцессора — #if WITH_EDITOR
87     Если (!NNERuntimeRDGHlsl.IsValid())
90       Записывает в NNERuntimeRDGHlsl значение NewObject<UNNERuntimeRDGHlslImpl>()
94   Если (NNERuntimeRDGHlsl.IsValid())
96     Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeInterface(NNERuntimeRDGHlsl.Get());
98     Вызывает NNERuntimeRDGHlsl->Init()
99     Вызывает NNERuntimeRDGHlsl->AddToRoot()
100     Вызывает UE::NNE::RegisterRuntime(RuntimeInterface)
```

<a id="sym-284643"></a>

## FNNERuntimeRDGModule::ShutdownModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.cpp, строка 105 · function

```
void FNNERuntimeRDGModule::ShutdownModule()
```

AST · строки 105–118

```
109 Если (NNERuntimeRDGHlsl.IsValid())
111   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeInterface(NNERuntimeRDGHlsl.Get());
113   Вызывает UE::NNE::UnregisterRuntime(RuntimeInterface)
114   Вызывает NNERuntimeRDGHlsl->RemoveFromRoot()
115   Вызывает NNERuntimeRDGHlsl.Reset()
```

<a id="sym-284644"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.cpp, строка 120 · prototype

```
IMPLEMENT_MODULE(FNNERuntimeRDGModule,NNERuntimeRDG)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-284645"></a>

## FNNERuntimeRDGModule::RegisterRuntime

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.h, строка 16 · prototype

```
void FNNERuntimeRDGModule::RegisterRuntime()
```

[Разбор связанной реализации](symbols-0285.md#sym-284641)

<a id="sym-284646"></a>

## FNNERuntimeRDGModule::StartupModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.h, строка 22 · prototype

```
void FNNERuntimeRDGModule::StartupModule()
```

[Разбор связанной реализации](symbols-0285.md#sym-284642)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-284647"></a>

## FNNERuntimeRDGModule::ShutdownModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGModule.h, строка 23 · prototype

```
void FNNERuntimeRDGModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0285.md#sym-284643)

<a id="sym-284648"></a>

## UE::NNERuntimeRDG::Private::FTensor::FTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 22 · prototype

```
UE::NNERuntimeRDG::Private::FTensor::FTensor()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284649"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 25 · function

```
const FString & UE::NNERuntimeRDG::Private::FTensor::GetName() const
```

Границы Ctags · строки 25–28

```
27 Возвращает Name
```

<a id="sym-284650"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetDataType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 30 · function

```
ENNETensorDataType UE::NNERuntimeRDG::Private::FTensor::GetDataType() const
```

AST · строки 30–33

```
32 Возвращает DataType
```

<a id="sym-284651"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetElementByteSize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 35 · function

```
uint32 UE::NNERuntimeRDG::Private::FTensor::GetElementByteSize() const
```

Возвращает результат NNE::GetTensorDataTypeSizeInBytes с аргументами DataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает NNE::GetTensorDataTypeSizeInBytes(DataType)
```

<a id="sym-284652"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 40 · function

```
const NNE::FTensorShape & UE::NNERuntimeRDG::Private::FTensor::GetShape() const
```

Границы Ctags · строки 40–43

```
42 Возвращает Shape
```

<a id="sym-284653"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetPreparedData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 45 · function

```
TConstArrayView<T> UE::NNERuntimeRDG::Private::FTensor::GetPreparedData() const
```

AST · строки 45–52

```
47 Объявляет — const T* DataPtr = reinterpret_cast<const T*>(PreparedData.GetData());
48 Объявляет — const int32 ElemSize = sizeof(T);
50 Вызывает check(PreparedData.Num() % ElemSize == 0)
51 Возвращает MakeArrayView(DataPtr, PreparedData.Num() / ElemSize)
```

<a id="sym-284654"></a>

## UE::NNERuntimeRDG::Private::FTensor::SetShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 54 · function

```
void UE::NNERuntimeRDG::Private::FTensor::SetShape(const NNE::FTensorShape & InShape)
```

AST · строки 54–61

```
56 Вызывает checkf(!HasPreparedData(), TEXT("Shape cannot be changed once data as been set."))
57 Вызывает check(InShape.Volume() <= TNumericLimits<uint32>::Max())
58 Записывает в Shape значение InShape
59 Записывает в Volume значение InShape.Volume()
60 Записывает в DataSize значение (uint64)NNE::GetTensorDataTypeSizeInBytes(DataType) * Volume
```

<a id="sym-284655"></a>

## UE::NNERuntimeRDG::Private::FTensor::SetPreparedData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 63 · function

```
void UE::NNERuntimeRDG::Private::FTensor::SetPreparedData(TConstArrayView<T> Data)
```

AST · строки 63–71

```
65 Объявляет — const uint8* DataPtr = reinterpret_cast<const uint8*>(Data.GetData());
66 Объявляет — TConstArrayView<uint8> DataAsByte = MakeArrayView(DataPtr, Data.Num() * sizeof(T));
68 Вызывает checkf(DataAsByte.Num() == DataSize, TEXT("Incorrect data size, it should match tensor shape and data type."))
69 Вызывает PreparedData.Reset()
70 Вызывает PreparedData.Append(DataAsByte)
```

<a id="sym-284656"></a>

## UE::NNERuntimeRDG::Private::FTensor::IsEmpty

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 73 · function

```
bool UE::NNERuntimeRDG::Private::FTensor::IsEmpty() const
```

AST · строки 73–78

```
75 Объявляет — bool IsEmpty = GetDataType() == ENNETensorDataType::None;
76 Вызывает ensureMsgf(!IsEmpty || (Shape.Rank() == 1 && Shape.GetData()[0] == 0), TEXT("Empty tensor should have a shape of [0]."))
77 Возвращает IsEmpty
```

<a id="sym-284657"></a>

## UE::NNERuntimeRDG::Private::FTensor::HasPreparedData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 80 · function

```
bool UE::NNERuntimeRDG::Private::FTensor::HasPreparedData() const
```

AST · строки 80–83

```
82 Возвращает !PreparedData.IsEmpty()
```

<a id="sym-284658"></a>

## UE::NNERuntimeRDG::Private::FTensor::IsConstant

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 85 · function

```
bool UE::NNERuntimeRDG::Private::FTensor::IsConstant() const
```

AST · строки 85–88

```
87 Возвращает Volume == 0 || HasPreparedData()
```

<a id="sym-284659"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetVolume

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 90 · function

```
uint32 UE::NNERuntimeRDG::Private::FTensor::GetVolume() const
```

AST · строки 90–93

```
92 Возвращает Volume
```

<a id="sym-284660"></a>

## UE::NNERuntimeRDG::Private::FTensor::GetDataSize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 95 · function

```
uint64 UE::NNERuntimeRDG::Private::FTensor::GetDataSize() const
```

AST · строки 95–98

```
97 Возвращает DataSize
```

<a id="sym-284661"></a>

## UE::NNERuntimeRDG::Private::FTensor::Make

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 100 · function

```
FTensor UE::NNERuntimeRDG::Private::FTensor::Make(const FString & Name,const NNE::FTensorShape & Shape,ENNETensorDataType DataType)
```

AST · строки 100–107

```
102 Объявляет — FTensor Tensor;
103 Записывает в Tensor.Name значение Name
104 Записывает в Tensor.DataType значение DataType
105 Вызывает Tensor.SetShape(Shape)
106 Возвращает Tensor
```

<a id="sym-284662"></a>

## UE::NNERuntimeRDG::Private::FTensor::Make

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 109 · function

```
FTensor UE::NNERuntimeRDG::Private::FTensor::Make(const NNE::FTensorDesc & TensorDesc,const NNE::FTensorShape & Shape)
```

AST · строки 109–113

```
111 Вызывает check(Shape.IsCompatibleWith(TensorDesc.GetShape()))
112 Возвращает Make(TensorDesc.GetName(), Shape, TensorDesc.GetDataType())
```

<a id="sym-284663"></a>

## UE::NNERuntimeRDG::Private::FTensor::MakeFromSymbolicDesc

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/NNERuntimeRDGTensor.h, строка 115 · function

```
FTensor UE::NNERuntimeRDG::Private::FTensor::MakeFromSymbolicDesc(const NNE::FTensorDesc & TensorDesc)
```

AST · строки 115–118

```
117 Возвращает Make(TensorDesc.GetName(), NNE::FTensorShape::MakeFromSymbolic(TensorDesc.GetShape()), TensorDesc.GetDataType())
```

<a id="sym-284664"></a>

## UE::NNERuntimeRDG::Private::Test::FUnitTestBase::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 16 · function

```
bool UE::NNERuntimeRDG::Private::Test::FUnitTestBase::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-284665"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::FShapeInferenceHelperUnitTestBase

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 18 · function

```
UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::FShapeInferenceHelperUnitTestBase(const FString & InClassName,const FString & InTestName,const FString & InSourceFile,int32 InSourceLine)
```

AST · строки 18–19

```
19 Инициализирует — : FUnitTestBase(InClassName), TestName(InTestName), SourceFile(InSourceFile), SourceLine(InSourceLine)
19 Пустое тело функции.
```

<a id="sym-284666"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 21 · function

```
FString UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileName() const
```

AST · строки 21–21

```
21 Возвращает SourceFile
```

<a id="sym-284667"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileLine

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 23 · function

```
int32 UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileLine() const
```

AST · строки 23–23

```
23 Возвращает SourceLine
```

<a id="sym-284668"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetBeautifiedTestName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 25 · function

```
FString UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetBeautifiedTestName() const
```

AST · строки 25–25

```
25 Возвращает TestName
```

<a id="sym-284669"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTests

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 27 · function

```
void UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 27–31

```
29 Вызывает OutBeautifiedNames.Add(TestName)
30 Вызывает OutTestCommands.Add(FString())
```

<a id="sym-284670"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 33 · function

```
bool UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::RunTest(const FString & Parameter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-284671"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 35 · function

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeTensor(FString Name,TConstArrayView<uint32> Shape,ENNETensorDataType DataType)
```

AST · строки 35–40

```
37 Объявляет — FTensorShape TensorShape = FTensorShape::Make(Shape);
38 Объявляет — FTensor Tensor = FTensor::Make(Name, TensorShape, DataType);
39 Возвращает Tensor
```

<a id="sym-284672"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 42 · function

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensor(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<float> Data)
```

AST · строки 42–48

```
44 Объявляет — FTensor Tensor = MakeTensor(Name, Shape, ENNETensorDataType::Float);
45 Вызывает check(Data.Num() == Tensor.GetVolume())
46 Вызывает Tensor.SetPreparedData(Data)
47 Возвращает Tensor
```

<a id="sym-284673"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorFloat16

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 50 · function

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorFloat16(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<FFloat16> Data)
```

AST · строки 50–56

```
52 Объявляет — FTensor Tensor = MakeTensor(Name, Shape, ENNETensorDataType::Half);
53 Вызывает check(Data.Num() == Tensor.GetVolume())
54 Вызывает Tensor.SetPreparedData(Data)
55 Возвращает Tensor
```

<a id="sym-284674"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt32

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 58 · function

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt32(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<int32> Data)
```

AST · строки 58–64

```
60 Объявляет — FTensor Tensor = MakeTensor(Name, Shape, ENNETensorDataType::Int32);
61 Вызывает check(Data.Num() == Tensor.GetVolume())
62 Вызывает Tensor.SetPreparedData(Data)
63 Возвращает Tensor
```

<a id="sym-284675"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt64

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 66 · function

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt64(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<int64> Data)
```

AST · строки 66–72

```
68 Объявляет — FTensor Tensor = MakeTensor(Name, Shape, ENNETensorDataType::Int64);
69 Вызывает check(Data.Num() == Tensor.GetVolume())
70 Вызывает Tensor.SetPreparedData(Data)
71 Возвращает Tensor
```

<a id="sym-284676"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestBinaryOutputIsOnlyComputedWhenItShould

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 74 · function

```
bool UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestBinaryOutputIsOnlyComputedWhenItShould(NNEHlslShaders::Internal::EElementWiseBinaryOperatorType OpType)
```

AST · строки 74–111

```
76 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
77 Объявляет — FTensor XC20 = MakeConstTensor(TEXT("XC20"), { 20 }, { 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f });
78 Объявляет — FTensor X1 = MakeTensor(TEXT("X"), { 1 });
82 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
83 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, XC1, XC1, Y)
84 Вызывает UTEST_TRUE(TEXT("Y const if both inputs are const"), Y.HasPreparedData())
86 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 })
87 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, X1, XC1, Y)
88 Вызывает UTEST_FALSE(TEXT("Y not const when LHS not const"), Y.HasPreparedData())
90 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 })
91 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, XC1, X1, Y)
92 Вызывает UTEST_FALSE(TEXT("Y not const when RHS not const"), Y.HasPreparedData())
94 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 })
95 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, X1, X1, Y)
96 Вызывает UTEST_FALSE(TEXT("Y not const when LHS and RHS not const"), Y.HasPreparedData())
98 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
99 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, XC20, XC1, Y)
100 Вызывает UTEST_FALSE(TEXT("Y not const when LHS too large"), Y.HasPreparedData())
102 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
103 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, XC1, XC20, Y)
104 Вызывает UTEST_FALSE(TEXT("Y not const when RHS too large"), Y.HasPreparedData())
106 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
107 Вызывает CPUHelper::ElementWiseBinary::Apply(OpType, XC20, XC20, Y)
108 Вызывает UTEST_FALSE(TEXT("Y not const when LHS and RHS too large"), Y.HasPreparedData())
110 Возвращает true
```

<a id="sym-284677"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestUnaryOutputIsOnlyComputedWhenItShould

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.cpp, строка 113 · function

```
bool UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestUnaryOutputIsOnlyComputedWhenItShould(NNEHlslShaders::Internal::EElementWiseUnaryOperatorType OpType)
```

AST · строки 113–134

```
115 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
116 Объявляет — FTensor XC20 = MakeConstTensor(TEXT("XC20"), { 20 }, { 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f });
117 Объявляет — FTensor X1 = MakeTensor(TEXT("X"), { 1 });
121 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
122 Вызывает CPUHelper::ElementWiseUnary::Apply(OpType, XC1, 1.0f, 1.0f, 1.0f, Y)
123 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
125 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 })
126 Вызывает CPUHelper::ElementWiseUnary::Apply(OpType, X1, 1.0f, 1.0f, 1.0f, Y)
127 Вызывает UTEST_FALSE(TEXT("Y not const if input is not const"), Y.HasPreparedData())
129 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
130 Вызывает CPUHelper::ElementWiseUnary::Apply(OpType, XC20, 1.0f, 1.0f, 1.0f, Y)
131 Вызывает UTEST_FALSE(TEXT("Y not const if input is too large "), Y.HasPreparedData())
133 Возвращает true
```

<a id="sym-284678"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::FShapeInferenceHelperUnitTestBase

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 24 · prototype

```
UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::FShapeInferenceHelperUnitTestBase(const FString & InClassName,const FString & InTestName,const FString & InSourceFile,int32 InSourceLine)
```

[Разбор связанной реализации](symbols-0285.md#sym-284665)

<a id="sym-284679"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::~FShapeInferenceHelperUnitTestBase

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 25 · function

```
UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::~FShapeInferenceHelperUnitTestBase()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-284680"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 26 · prototype

```
FString UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileName() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284666)

<a id="sym-284681"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileLine

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 27 · prototype

```
int32 UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTestSourceFileLine() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284667)

<a id="sym-284682"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetBeautifiedTestName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 30 · prototype

```
FString UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetBeautifiedTestName() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284668)

<a id="sym-284683"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTests

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 31 · prototype

```
void UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284669)

<a id="sym-284684"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 32 · prototype

```
bool UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::RunTest(const FString & Parameter)
```

[Разбор связанной реализации](symbols-0285.md#sym-284670)

<a id="sym-284685"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 35 · prototype

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeTensor(FString Name,TConstArrayView<uint32> Shape,ENNETensorDataType DataType=ENNETensorDataType::Float)
```

[Разбор связанной реализации](symbols-0285.md#sym-284671)

Комментарий исходника

```
Shape inference unit test helpers
```

<a id="sym-284686"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 36 · prototype

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensor(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<float> Data)
```

[Разбор связанной реализации](symbols-0285.md#sym-284672)

<a id="sym-284687"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorFloat16

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 37 · prototype

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorFloat16(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<FFloat16> Data)
```

[Разбор связанной реализации](symbols-0285.md#sym-284673)

<a id="sym-284688"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt32

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 38 · prototype

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt32(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<int32> Data)
```

[Разбор связанной реализации](symbols-0285.md#sym-284674)

<a id="sym-284689"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt64

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 39 · prototype

```
FTensor UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::MakeConstTensorInt64(FString Name,TConstArrayView<uint32> Shape,TConstArrayView<int64> Data)
```

[Разбор связанной реализации](symbols-0285.md#sym-284675)

<a id="sym-284690"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestUnaryOutputIsOnlyComputedWhenItShould

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 40 · prototype

```
bool UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestUnaryOutputIsOnlyComputedWhenItShould(NNEHlslShaders::Internal::EElementWiseUnaryOperatorType OpType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284677)

<a id="sym-284691"></a>

## UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestBinaryOutputIsOnlyComputedWhenItShould

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestHelper.h, строка 41 · prototype

```
bool UE::NNERuntimeRDG::Private::Test::FShapeInferenceHelperUnitTestBase::TestBinaryOutputIsOnlyComputedWhenItShould(NNEHlslShaders::Internal::EElementWiseBinaryOperatorType OpType)
```

[Разбор связанной реализации](symbols-0285.md#sym-284676)

<a id="sym-284692"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperAdd::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 24 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperAdd::RunTest(const FString & Parameter)
```

AST · строки 24–58

```
26 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
27 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
28 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
30 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Add))
32   Возвращает false
36 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
37 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Add, XC1, XC1, Y)
38 Вызывает UTEST_EQUAL(TEXT("XC1+XC1"), Y.GetPreparedData<float>()[0], 1.0f + 1.0f)
40 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
41 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Add, XC1x2, XC1, Y)
42 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC1[0]"), Y.GetPreparedData<float>()[0], 1.0f + 1.0f)
43 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC1[1]"), Y.GetPreparedData<float>()[1], 2.0f + 1.0f)
45 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
46 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Add, XC1x2, XC1x2, Y)
47 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC1x2[0]"), Y.GetPreparedData<float>()[0], 1.0f + 1.0f)
48 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC1x2[1]"), Y.GetPreparedData<float>()[1], 2.0f + 2.0f)
50 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
51 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Add, XC1x2, XC2x1, Y)
52 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC2x1[0]"), Y.GetPreparedData<float>()[0], 1.0f + 3.0f)
53 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC2x1[1]"), Y.GetPreparedData<float>()[1], 2.0f + 3.0f)
54 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC2x1[2]"), Y.GetPreparedData<float>()[2], 1.0f + 4.0f)
55 Вызывает UTEST_EQUAL(TEXT("XC1x2+XC2x1[3]"), Y.GetPreparedData<float>()[3], 2.0f + 4.0f)
57 Возвращает true
```

<a id="sym-284693"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperDiv::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 61 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperDiv::RunTest(const FString & Parameter)
```

AST · строки 61–95

```
63 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
64 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
65 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
67 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Div))
69   Возвращает false
73 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
74 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Div, XC1, XC1, Y)
75 Вызывает UTEST_EQUAL(TEXT("XC1/XC1"), Y.GetPreparedData<float>()[0], 1.0f / 1.0f)
77 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
78 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Div, XC1x2, XC1, Y)
79 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC1[0]"), Y.GetPreparedData<float>()[0], 1.0f / 1.0f)
80 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC1[1]"), Y.GetPreparedData<float>()[1], 2.0f / 1.0f)
82 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
83 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Div, XC1x2, XC1x2, Y)
84 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC1x2[0]"), Y.GetPreparedData<float>()[0], 1.0f / 1.0f)
85 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC1x2[1]"), Y.GetPreparedData<float>()[1], 2.0f / 2.0f)
87 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
88 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Div, XC1x2, XC2x1, Y)
89 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC2x1[0]"), Y.GetPreparedData<float>()[0], 1.0f / 3.0f)
90 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC2x1[1]"), Y.GetPreparedData<float>()[1], 2.0f / 3.0f)
91 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC2x1[2]"), Y.GetPreparedData<float>()[2], 1.0f / 4.0f)
92 Вызывает UTEST_EQUAL(TEXT("XC1x2/XC2x1[3]"), Y.GetPreparedData<float>()[3], 2.0f / 4.0f)
94 Возвращает true
```

<a id="sym-284694"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMul::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 98 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMul::RunTest(const FString & Parameter)
```

AST · строки 98–132

```
100 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
101 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
102 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
104 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Mul))
106   Возвращает false
110 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
111 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1, XC1, Y)
112 Вызывает UTEST_EQUAL(TEXT("XC1*XC1"), Y.GetPreparedData<float>()[0], 1.0f * 1.0f)
114 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
115 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC1, Y)
116 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1[0]"), Y.GetPreparedData<float>()[0], 1.0f * 1.0f)
117 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1[1]"), Y.GetPreparedData<float>()[1], 2.0f * 1.0f)
119 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
120 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC1x2, Y)
121 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1x2[0]"), Y.GetPreparedData<float>()[0], 1.0f * 1.0f)
122 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1x2[1]"), Y.GetPreparedData<float>()[1], 2.0f * 2.0f)
124 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
125 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC2x1, Y)
126 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[0]"), Y.GetPreparedData<float>()[0], 1.0f * 3.0f)
127 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[1]"), Y.GetPreparedData<float>()[1], 2.0f * 3.0f)
128 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[2]"), Y.GetPreparedData<float>()[2], 1.0f * 4.0f)
129 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[3]"), Y.GetPreparedData<float>()[3], 2.0f * 4.0f)
131 Возвращает true
```

<a id="sym-284695"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMulInt32::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 135 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMulInt32::RunTest(const FString & Parameter)
```

AST · строки 135–169

```
137 Объявляет — FTensor XC1 = MakeConstTensorInt32(TEXT("XC1"), { 1 }, { 1 });
138 Объявляет — FTensor XC1x2 = MakeConstTensorInt32(TEXT("XC1x2"), { 1,2 }, { 1, 2 });
139 Объявляет — FTensor XC2x1 = MakeConstTensorInt32(TEXT("XC2x1"), { 2,1 }, { 3, 4 });
141 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Mul))
143   Возвращает false
147 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 }, ENNETensorDataType::Int32);
148 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1, XC1, Y)
149 Вызывает UTEST_EQUAL(TEXT("XC1*XC1"), Y.GetPreparedData<int32>()[0], 1 * 1)
151 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 }, ENNETensorDataType::Int32)
152 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC1, Y)
153 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1[0]"), Y.GetPreparedData<int32>()[0], 1 * 1)
154 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1[1]"), Y.GetPreparedData<int32>()[1], 2 * 1)
156 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 }, ENNETensorDataType::Int32)
157 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC1x2, Y)
158 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1x2[0]"), Y.GetPreparedData<int32>()[0], 1 * 1)
159 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1x2[1]"), Y.GetPreparedData<int32>()[1], 2 * 2)
161 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 }, ENNETensorDataType::Int32)
162 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC2x1, Y)
163 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[0]"), Y.GetPreparedData<int32>()[0], 1 * 3)
164 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[1]"), Y.GetPreparedData<int32>()[1], 2 * 3)
165 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[2]"), Y.GetPreparedData<int32>()[2], 1 * 4)
166 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[3]"), Y.GetPreparedData<int32>()[3], 2 * 4)
168 Возвращает true
```

<a id="sym-284696"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMulInt64::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 172 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMulInt64::RunTest(const FString & Parameter)
```

AST · строки 172–206

```
174 Объявляет — FTensor XC1 = MakeConstTensorInt64(TEXT("XC1"), { 1 }, { 1 });
175 Объявляет — FTensor XC1x2 = MakeConstTensorInt64(TEXT("XC1x2"), { 1,2 }, { 1, 2 });
176 Объявляет — FTensor XC2x1 = MakeConstTensorInt64(TEXT("XC2x1"), { 2,1 }, { 3, 4 });
178 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Mul))
180   Возвращает false
184 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 }, ENNETensorDataType::Int64);
185 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1, XC1, Y)
186 Вызывает UTEST_EQUAL(TEXT("XC1*XC1"), Y.GetPreparedData<int64>()[0], (int64)1 * 1)
188 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 }, ENNETensorDataType::Int64)
189 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC1, Y)
190 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1[0]"), Y.GetPreparedData<int64>()[0], (int64)1 * 1)
191 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1[1]"), Y.GetPreparedData<int64>()[1], (int64)2 * 1)
193 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 }, ENNETensorDataType::Int64)
194 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC1x2, Y)
195 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1x2[0]"), Y.GetPreparedData<int64>()[0], (int64)1 * 1)
196 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC1x2[1]"), Y.GetPreparedData<int64>()[1], (int64)2 * 2)
198 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 }, ENNETensorDataType::Int64)
199 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mul, XC1x2, XC2x1, Y)
200 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[0]"), Y.GetPreparedData<int64>()[0], (int64)1 * 3)
201 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[1]"), Y.GetPreparedData<int64>()[1], (int64)2 * 3)
202 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[2]"), Y.GetPreparedData<int64>()[2], (int64)1 * 4)
203 Вызывает UTEST_EQUAL(TEXT("XC1x2*XC2x1[3]"), Y.GetPreparedData<int64>()[3], (int64)2 * 4)
205 Возвращает true
```

<a id="sym-284697"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperSub::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 209 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperSub::RunTest(const FString & Parameter)
```

AST · строки 209–243

```
211 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
212 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
213 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
215 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Sub))
217   Возвращает false
221 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
222 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Sub, XC1, XC1, Y)
223 Вызывает UTEST_EQUAL(TEXT("XC1-XC1"), Y.GetPreparedData<float>()[0], 1.0f - 1.0f)
225 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
226 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Sub, XC1x2, XC1, Y)
227 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC1[0]"), Y.GetPreparedData<float>()[0], 1.0f - 1.0f)
228 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC1[1]"), Y.GetPreparedData<float>()[1], 2.0f - 1.0f)
230 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
231 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Sub, XC1x2, XC1x2, Y)
232 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC1x2[0]"), Y.GetPreparedData<float>()[0], 1.0f - 1.0f)
233 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC1x2[1]"), Y.GetPreparedData<float>()[1], 2.0f - 2.0f)
235 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
236 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Sub, XC1x2, XC2x1, Y)
237 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC2x1[0]"), Y.GetPreparedData<float>()[0], 1.0f - 3.0f)
238 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC2x1[1]"), Y.GetPreparedData<float>()[1], 2.0f - 3.0f)
239 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC2x1[2]"), Y.GetPreparedData<float>()[2], 1.0f - 4.0f)
240 Вызывает UTEST_EQUAL(TEXT("XC1x2-XC2x1[3]"), Y.GetPreparedData<float>()[3], 2.0f - 4.0f)
242 Возвращает true
```

<a id="sym-284698"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMod::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 246 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperMod::RunTest(const FString & Parameter)
```

AST · строки 246–280

```
248 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
249 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
250 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
252 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Mod))
254   Возвращает false
258 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
259 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mod, XC1, XC1, Y)
260 Вызывает UTEST_EQUAL(TEXT("XC1%XC1"), Y.GetPreparedData<float>()[0], FMath::Fmod(1.0f, 1.0f))
262 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
263 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mod, XC1x2, XC1, Y)
264 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC1[0]"), Y.GetPreparedData<float>()[0], FMath::Fmod(1.0f, 1.0f))
265 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC1[1]"), Y.GetPreparedData<float>()[1], FMath::Fmod(2.0f, 1.0f))
267 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
268 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mod, XC1x2, XC1x2, Y)
269 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC1x2[0]"), Y.GetPreparedData<float>()[0], FMath::Fmod(1.0f, 1.0f))
270 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC1x2[1]"), Y.GetPreparedData<float>()[1], FMath::Fmod(2.0f, 2.0f))
272 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
273 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Mod, XC1x2, XC2x1, Y)
274 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC2x1[0]"), Y.GetPreparedData<float>()[0], FMath::Fmod(1.0f, 3.0f))
275 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC2x1[1]"), Y.GetPreparedData<float>()[1], FMath::Fmod(2.0f, 3.0f))
276 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC2x1[2]"), Y.GetPreparedData<float>()[2], FMath::Fmod(1.0f, 4.0f))
277 Вызывает UTEST_EQUAL(TEXT("XC1x2%XC2x1[3]"), Y.GetPreparedData<float>()[3], FMath::Fmod(2.0f, 4.0f))
279 Возвращает true
```

<a id="sym-284699"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperPow::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 283 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperPow::RunTest(const FString & Parameter)
```

AST · строки 283–317

```
285 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
286 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
287 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
289 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Pow))
291   Возвращает false
295 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
296 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Pow, XC1, XC1, Y)
297 Вызывает UTEST_EQUAL(TEXT("XC1^XC1"), Y.GetPreparedData<float>()[0], FMath::Pow(1.0f, 1.0f))
299 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
300 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Pow, XC1x2, XC1, Y)
301 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC1[0]"), Y.GetPreparedData<float>()[0], FMath::Pow(1.0f, 1.0f))
302 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC1[1]"), Y.GetPreparedData<float>()[1], FMath::Pow(2.0f, 1.0f))
304 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
305 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Pow, XC1x2, XC1x2, Y)
306 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC1x2[0]"), Y.GetPreparedData<float>()[0], FMath::Pow(1.0f, 1.0f))
307 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC1x2[1]"), Y.GetPreparedData<float>()[1], FMath::Pow(2.0f, 2.0f))
309 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
310 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Pow, XC1x2, XC2x1, Y)
311 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC2x1[0]"), Y.GetPreparedData<float>()[0], FMath::Pow(1.0f, 3.0f))
312 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC2x1[1]"), Y.GetPreparedData<float>()[1], FMath::Pow(2.0f, 3.0f))
313 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC2x1[2]"), Y.GetPreparedData<float>()[2], FMath::Pow(1.0f, 4.0f))
314 Вызывает UTEST_EQUAL(TEXT("XC1x2^XC2x1[3]"), Y.GetPreparedData<float>()[3], FMath::Pow(2.0f, 4.0f))
316 Возвращает true
```

<a id="sym-284700"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperPrelu::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 320 · function

```
bool UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperPrelu::RunTest(const FString & Parameter)
```

AST · строки 320–356

```
322 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
323 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
324 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 3.0f, 4.0f });
326 Если (!TestBinaryOutputIsOnlyComputedWhenItShould(EElementWiseBinaryOperatorType::Prelu))
328   Возвращает false
331 Объявляет — auto Prelu = [](float X, float Y) { return (X < 0.0f) ? (Y * X) : X; };
334 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
335 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Prelu, XC1, XC1, Y)
336 Вызывает UTEST_EQUAL(TEXT("XC1_XC1"), Y.GetPreparedData<float>()[0], Prelu(1.0f, 1.0f))
338 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
339 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Prelu, XC1x2, XC1, Y)
340 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC1[0]"), Y.GetPreparedData<float>()[0], Prelu(1.0f, 1.0f))
341 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC1[1]"), Y.GetPreparedData<float>()[1], Prelu(2.0f, 1.0f))
343 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2 })
344 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Prelu, XC1x2, XC1x2, Y)
345 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC1x2[0]"), Y.GetPreparedData<float>()[0], Prelu(1.0f, 1.0f))
346 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC1x2[1]"), Y.GetPreparedData<float>()[1], Prelu(2.0f, 2.0f))
348 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2 })
349 Вызывает CPUHelper::ElementWiseBinary::Apply(EElementWiseBinaryOperatorType::Prelu, XC1x2, XC2x1, Y)
350 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC2x1[0]"), Y.GetPreparedData<float>()[0], Prelu(1.0f, 3.0f))
351 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC2x1[1]"), Y.GetPreparedData<float>()[1], Prelu(2.0f, 3.0f))
352 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC2x1[2]"), Y.GetPreparedData<float>()[2], Prelu(1.0f, 4.0f))
353 Вызывает UTEST_EQUAL(TEXT("XC1x2_XC2x1[3]"), Y.GetPreparedData<float>()[3], Prelu(2.0f, 4.0f))
355 Возвращает true
```

<a id="sym-284701"></a>

## UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperPrelu::RunTest::__anon9e8bd7b80102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpBinary.cpp, строка 331 · function

```
UE::NNERuntimeRDG::Private::Test::BinaryOp::FElementWiseBinaryCPUHelperPrelu::RunTest::__anon9e8bd7b80102(float X, float Y)
```

Лямбда AST · строки 331–331

```
331 Захват лямбды — []
331 Возвращает (X < 0.0f) ? (Y * X) : X
```

<a id="sym-284702"></a>

## UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperConstOuput::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpCast.cpp, строка 19 · function

```
bool UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperConstOuput::RunTest(const FString & Parameter)
```

AST · строки 19–38

```
21 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
22 Объявляет — FTensor XC20 = MakeConstTensor(TEXT("XC20"), { 20 }, { 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f });
23 Объявляет — FTensor X1 = MakeTensor(TEXT("X"), { 1 });
25 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
26 Вызывает CPUHelper::Cast::Apply(XC1 , Y)
27 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
29 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 })
30 Вызывает CPUHelper::Cast::Apply(X1, Y)
31 Вызывает UTEST_FALSE(TEXT("Y not const if input not const"), Y.HasPreparedData())
33 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
34 Вызывает CPUHelper::Cast::Apply(XC20, Y)
35 Вызывает UTEST_FALSE(TEXT("Y not const if input is too large "), Y.HasPreparedData())
37 Возвращает true
```

<a id="sym-284703"></a>

## UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromFloat::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpCast.cpp, строка 41 · function

```
bool UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromFloat::RunTest(const FString & Parameter)
```

AST · строки 41–70

```
43 Объявляет — FTensor XC2 = MakeConstTensor(TEXT("XC2"), { 2 }, { -1.0f, 1.5f });
45 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Float);
46 Вызывает CPUHelper::Cast::Apply(XC2, Y)
47 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
48 Вызывает UTEST_EQUAL(TEXT("Cast(float->float)[0]"), Y.GetPreparedData<float>()[0], -1.0f)
49 Вызывает UTEST_EQUAL(TEXT("Cast(float->float)[1]"), Y.GetPreparedData<float>()[1], 1.5f)
51 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Half)
52 Вызывает CPUHelper::Cast::Apply(XC2, Y)
53 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
54 Вызывает UTEST_EQUAL(TEXT("Cast(float->half)[0]"), Y.GetPreparedData<FFloat16>()[0], -1.0f)
55 Вызывает UTEST_EQUAL(TEXT("Cast(float->half)[1]"), Y.GetPreparedData<FFloat16>()[1], 1.5f)
57 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int32)
58 Вызывает CPUHelper::Cast::Apply(XC2, Y)
59 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
60 Вызывает UTEST_EQUAL(TEXT("Cast(float->int32)[0]"), Y.GetPreparedData<int32>()[0], (int32)-1)
61 Вызывает UTEST_EQUAL(TEXT("Cast(float->int32)[1]"), Y.GetPreparedData<int32>()[1], (int32)1)
63 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int64)
64 Вызывает CPUHelper::Cast::Apply(XC2, Y)
65 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
66 Вызывает UTEST_EQUAL(TEXT("Cast(float->int64)[0]"), Y.GetPreparedData<int64>()[0], (int64)-1)
67 Вызывает UTEST_EQUAL(TEXT("Cast(float->int64)[1]"), Y.GetPreparedData<int64>()[1], (int64)1)
69 Возвращает true
```

<a id="sym-284704"></a>

## UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromFloat16::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpCast.cpp, строка 73 · function

```
bool UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromFloat16::RunTest(const FString & Parameter)
```

AST · строки 73–102

```
75 Объявляет — FTensor XC2 = MakeConstTensorFloat16(TEXT("XC2"), { 2 }, { -1.0f, 1.5f });
77 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Float);
78 Вызывает CPUHelper::Cast::Apply(XC2, Y)
79 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
80 Вызывает UTEST_EQUAL(TEXT("Cast(half->float)[0]"), Y.GetPreparedData<float>()[0], -1.0f)
81 Вызывает UTEST_EQUAL(TEXT("Cast(half->float)[1]"), Y.GetPreparedData<float>()[1], 1.5f)
83 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Half)
84 Вызывает CPUHelper::Cast::Apply(XC2, Y)
85 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
86 Вызывает UTEST_EQUAL(TEXT("Cast(half->half)[0]"), Y.GetPreparedData<FFloat16>()[0], -1.0f)
87 Вызывает UTEST_EQUAL(TEXT("Cast(half->half)[1]"), Y.GetPreparedData<FFloat16>()[1], 1.5f)
89 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int32)
90 Вызывает CPUHelper::Cast::Apply(XC2, Y)
91 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
92 Вызывает UTEST_EQUAL(TEXT("Cast(half->int32)[0]"), Y.GetPreparedData<int32>()[0], (int32)-1)
93 Вызывает UTEST_EQUAL(TEXT("Cast(half->int32)[1]"), Y.GetPreparedData<int32>()[1], (int32)1)
95 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int64)
96 Вызывает CPUHelper::Cast::Apply(XC2, Y)
97 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
98 Вызывает UTEST_EQUAL(TEXT("Cast(half->int64)[0]"), Y.GetPreparedData<int64>()[0], (int64)-1)
99 Вызывает UTEST_EQUAL(TEXT("Cast(half->int64)[1]"), Y.GetPreparedData<int64>()[1], (int64)1)
101 Возвращает true
```

<a id="sym-284705"></a>

## UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromInt32::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpCast.cpp, строка 105 · function

```
bool UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromInt32::RunTest(const FString & Parameter)
```

AST · строки 105–134

```
107 Объявляет — FTensor XC2 = MakeConstTensorInt32(TEXT("XC2"), { 2 }, { -2, 0 });
109 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Float);
110 Вызывает CPUHelper::Cast::Apply(XC2, Y)
111 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
112 Вызывает UTEST_EQUAL(TEXT("Cast(int32->float)[0]"), Y.GetPreparedData<float>()[0], -2.0f)
113 Вызывает UTEST_EQUAL(TEXT("Cast(int32->float)[1]"), Y.GetPreparedData<float>()[1], 0.0f)
115 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Half)
116 Вызывает CPUHelper::Cast::Apply(XC2, Y)
117 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
118 Вызывает UTEST_EQUAL(TEXT("Cast(int32->half)[0]"), Y.GetPreparedData<FFloat16>()[0], -2.0f)
119 Вызывает UTEST_EQUAL(TEXT("Cast(int32->half)[1]"), Y.GetPreparedData<FFloat16>()[1], 0.0f)
121 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int32)
122 Вызывает CPUHelper::Cast::Apply(XC2, Y)
123 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
124 Вызывает UTEST_EQUAL(TEXT("Cast(int32->int32)[0]"), Y.GetPreparedData<int32>()[0], (int32)-2)
125 Вызывает UTEST_EQUAL(TEXT("Cast(int32->int32)[1]"), Y.GetPreparedData<int32>()[1], (int32)0)
127 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int64)
128 Вызывает CPUHelper::Cast::Apply(XC2, Y)
129 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
130 Вызывает UTEST_EQUAL(TEXT("Cast(int32->int64)[0]"), Y.GetPreparedData<int64>()[0], (int64)-2)
131 Вызывает UTEST_EQUAL(TEXT("Cast(int32->int64)[1]"), Y.GetPreparedData<int64>()[1], (int64)0)
133 Возвращает true
```

<a id="sym-284706"></a>

## UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromInt64::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpCast.cpp, строка 137 · function

```
bool UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank1FromInt64::RunTest(const FString & Parameter)
```

AST · строки 137–166

```
139 Объявляет — FTensor XC2 = MakeConstTensorInt64(TEXT("XC2"), { 2 }, { (int64)-4, (int64)10});
141 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Float);
142 Вызывает CPUHelper::Cast::Apply(XC2, Y)
143 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
144 Вызывает UTEST_EQUAL(TEXT("Cast(int64->float)[0]"), Y.GetPreparedData<float>()[0], -4.0f)
145 Вызывает UTEST_EQUAL(TEXT("Cast(int64->float)[1]"), Y.GetPreparedData<float>()[1], 10.0f)
147 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Half)
148 Вызывает CPUHelper::Cast::Apply(XC2, Y)
149 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
150 Вызывает UTEST_EQUAL(TEXT("Cast(int64->half)[0]"), Y.GetPreparedData<FFloat16>()[0], -4.0f)
151 Вызывает UTEST_EQUAL(TEXT("Cast(int64->half)[1]"), Y.GetPreparedData<FFloat16>()[1], 10.0f)
153 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int32)
154 Вызывает CPUHelper::Cast::Apply(XC2, Y)
155 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
156 Вызывает UTEST_EQUAL(TEXT("Cast(int64->int32)[0]"), Y.GetPreparedData<int32>()[0], (int32)-4)
157 Вызывает UTEST_EQUAL(TEXT("Cast(int64->int32)[1]"), Y.GetPreparedData<int32>()[1], (int32)10)
159 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int64)
160 Вызывает CPUHelper::Cast::Apply(XC2, Y)
161 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
162 Вызывает UTEST_EQUAL(TEXT("Cast(int64->int64)[0]"), Y.GetPreparedData<int64>()[0], (int64)-4)
163 Вызывает UTEST_EQUAL(TEXT("Cast(int64->int64)[1]"), Y.GetPreparedData<int64>()[1], (int64)10)
165 Возвращает true
```

<a id="sym-284707"></a>

## UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank3::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpCast.cpp, строка 169 · function

```
bool UE::NNERuntimeRDG::Private::Test::CastOp::FCastCPUHelperRank3::RunTest(const FString & Parameter)
```

AST · строки 169–204

```
171 Объявляет — FTensor XC1x2x3 = MakeConstTensor(TEXT("XC1x2x3"), { 1,2,3 }, { -1.0f, -0.5f, 0.0f, 0.1f, 0.6f, 1.5f });
173 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1,2,3 }, ENNETensorDataType::Float);
174 Вызывает CPUHelper::Cast::Apply(XC1x2x3, Y)
175 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
176 Вызывает UTEST_EQUAL(TEXT("Cast(float,float)[0]"), Y.GetPreparedData<float>()[0], -1.0f)
177 Вызывает UTEST_EQUAL(TEXT("Cast(float,float)[1]"), Y.GetPreparedData<float>()[1], -0.5f)
178 Вызывает UTEST_EQUAL(TEXT("Cast(float,float)[2]"), Y.GetPreparedData<float>()[2], 0.0f)
179 Вызывает UTEST_EQUAL(TEXT("Cast(float,float)[3]"), Y.GetPreparedData<float>()[3], 0.1f)
180 Вызывает UTEST_EQUAL(TEXT("Cast(float,float)[4]"), Y.GetPreparedData<float>()[4], 0.6f)
181 Вызывает UTEST_EQUAL(TEXT("Cast(float,float)[5]"), Y.GetPreparedData<float>()[5], 1.5f)
183 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2,3 }, ENNETensorDataType::Int32)
184 Вызывает CPUHelper::Cast::Apply(XC1x2x3, Y)
185 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
186 Вызывает UTEST_EQUAL(TEXT("Cast(float,int32)[0]"), Y.GetPreparedData<int32>()[0], -1)
187 Вызывает UTEST_EQUAL(TEXT("Cast(float,int32)[1]"), Y.GetPreparedData<int32>()[1], 0)
188 Вызывает UTEST_EQUAL(TEXT("Cast(float,int32)[2]"), Y.GetPreparedData<int32>()[2], 0)
189 Вызывает UTEST_EQUAL(TEXT("Cast(float,int32)[3]"), Y.GetPreparedData<int32>()[3], 0)
190 Вызывает UTEST_EQUAL(TEXT("Cast(float,int32)[4]"), Y.GetPreparedData<int32>()[4], 0)
191 Вызывает UTEST_EQUAL(TEXT("Cast(float,int32)[5]"), Y.GetPreparedData<int32>()[5], 1)
193 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2,3 }, ENNETensorDataType::Int64)
194 Вызывает CPUHelper::Cast::Apply(XC1x2x3, Y)
195 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
196 Вызывает UTEST_EQUAL(TEXT("Cast(float,int64)[0]"), Y.GetPreparedData<int64>()[0], (int64)-1)
197 Вызывает UTEST_EQUAL(TEXT("Cast(float,int64)[1]"), Y.GetPreparedData<int64>()[1], (int64)0)
198 Вызывает UTEST_EQUAL(TEXT("Cast(float,int64)[2]"), Y.GetPreparedData<int64>()[2], (int64)0)
199 Вызывает UTEST_EQUAL(TEXT("Cast(float,int64)[3]"), Y.GetPreparedData<int64>()[3], (int64)0)
200 Вызывает UTEST_EQUAL(TEXT("Cast(float,int64)[4]"), Y.GetPreparedData<int64>()[4], (int64)0)
201 Вызывает UTEST_EQUAL(TEXT("Cast(float,int64)[5]"), Y.GetPreparedData<int64>()[5], (int64)1)
203 Возвращает true
```

<a id="sym-284708"></a>

## UE::NNERuntimeRDG::Private::Test::ConcatOp::FConcatCPUHelperConstOuput::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpConcat.cpp, строка 19 · function

```
bool UE::NNERuntimeRDG::Private::Test::ConcatOp::FConcatCPUHelperConstOuput::RunTest(const FString & Parameter)
```

AST · строки 19–42

```
21 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
22 Объявляет — FTensor XC20 = MakeConstTensor(TEXT("XC20"), { 20 }, { 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f });
23 Объявляет — FTensor X1 = MakeTensor(TEXT("X"), { 1 });
25 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
26 Вызывает CPUHelper::Concat::Apply({ &XC1 }, Y, 0)
27 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
29 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 })
30 Вызывает CPUHelper::Concat::Apply({ &XC1, &XC1 }, Y, 0)
31 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
33 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 })
34 Вызывает CPUHelper::Concat::Apply({ &X1, &XC1 }, Y, 0)
35 Вызывает UTEST_FALSE(TEXT("Y not const if at least on input not const"), Y.HasPreparedData())
37 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
38 Вызывает CPUHelper::Concat::Apply({ &XC20 }, Y, 0)
39 Вызывает UTEST_FALSE(TEXT("Y not const if input is too large "), Y.HasPreparedData())
41 Возвращает true
```

<a id="sym-284709"></a>

## UE::NNERuntimeRDG::Private::Test::ConcatOp::FConcatCPUHelperRank1::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpConcat.cpp, строка 45 · function

```
bool UE::NNERuntimeRDG::Private::Test::ConcatOp::FConcatCPUHelperRank1::RunTest(const FString & Parameter)
```

AST · строки 45–69

```
47 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
48 Объявляет — FTensor XC1v2 = MakeConstTensor(TEXT("XC1"), { 1 }, { 2.0f });
50 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
51 Вызывает CPUHelper::Concat::Apply({ &XC1 }, Y, 0)
52 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
53 Вызывает UTEST_EQUAL(TEXT("Concat(XC1,XC1)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
55 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 })
56 Вызывает CPUHelper::Concat::Apply({ &XC1, &XC1v2 }, Y, 0)
57 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
58 Вызывает UTEST_EQUAL(TEXT("Concat(XC1,XC1v2)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
59 Вызывает UTEST_EQUAL(TEXT("Concat(XC1,XC1v2)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
61 Записывает в Y значение MakeTensor(TEXT("Y"), { 3 })
62 Вызывает CPUHelper::Concat::Apply({ &XC1, &XC1v2, &XC1 }, Y, 0)
63 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
64 Вызывает UTEST_EQUAL(TEXT("Concat(XC1,XC1v2,XC1)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
65 Вызывает UTEST_EQUAL(TEXT("Concat(XC1,XC1v2,XC1)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
66 Вызывает UTEST_EQUAL(TEXT("Concat(XC1,XC1v2,XC1)[2]"), Y.GetPreparedData<float>()[2], 1.0f)
68 Возвращает true
```

<a id="sym-284710"></a>

## UE::NNERuntimeRDG::Private::Test::ConcatOp::FConcatCPUHelperRank3::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpConcat.cpp, строка 72 · function

```
bool UE::NNERuntimeRDG::Private::Test::ConcatOp::FConcatCPUHelperRank3::RunTest(const FString & Parameter)
```

AST · строки 72–120

```
74 Объявляет — FTensor XC1x2x3 = MakeConstTensor(TEXT("XC1x2x3"), { 1,2,3 }, { 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f });
75 Объявляет — FTensor XC1x2x1 = MakeConstTensor(TEXT("XC1x2x1"), { 1,2,1 }, { -1.0f, -2.0f });
76 Объявляет — FTensor XC1x1x3 = MakeConstTensor(TEXT("XC1x1x3"), { 1,1,3 }, { 10.0f, 11.0f, 12.0f });
78 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1,2,4 });
79 Вызывает CPUHelper::Concat::Apply({ &XC1x2x3, &XC1x2x1 }, Y, 2)
80 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
81 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
82 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
83 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[2]"), Y.GetPreparedData<float>()[2], 3.0f)
84 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[3]"), Y.GetPreparedData<float>()[3], -1.0f)
85 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[4]"), Y.GetPreparedData<float>()[4], 4.0f)
86 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[5]"), Y.GetPreparedData<float>()[5], 5.0f)
87 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[6]"), Y.GetPreparedData<float>()[6], 6.0f)
88 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x1)[7]"), Y.GetPreparedData<float>()[7], -2.0f)
90 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,3,3 })
91 Вызывает CPUHelper::Concat::Apply({ &XC1x2x3, &XC1x1x3 }, Y, 1)
92 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
93 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
94 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
95 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[2]"), Y.GetPreparedData<float>()[2], 3.0f)
96 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[3]"), Y.GetPreparedData<float>()[3], 4.0f)
97 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[4]"), Y.GetPreparedData<float>()[4], 5.0f)
98 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[5]"), Y.GetPreparedData<float>()[5], 6.0f)
99 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[6]"), Y.GetPreparedData<float>()[6], 10.0f)
100 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[7]"), Y.GetPreparedData<float>()[7], 11.0f)
101 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x1x3)[8]"), Y.GetPreparedData<float>()[8], 12.0f)
103 Записывает в Y значение MakeTensor(TEXT("Y"), { 2,2,3 })
104 Вызывает CPUHelper::Concat::Apply({ &XC1x2x3, &XC1x2x3 }, Y, 0)
105 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
106 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
107 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
108 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[2]"), Y.GetPreparedData<float>()[2], 3.0f)
109 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[3]"), Y.GetPreparedData<float>()[3], 4.0f)
110 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[4]"), Y.GetPreparedData<float>()[4], 5.0f)
111 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[5]"), Y.GetPreparedData<float>()[5], 6.0f)
112 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[6]"), Y.GetPreparedData<float>()[6], 1.0f)
113 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[7]"), Y.GetPreparedData<float>()[7], 2.0f)
114 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[8]"), Y.GetPreparedData<float>()[8], 3.0f)
115 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[9]"), Y.GetPreparedData<float>()[9], 4.0f)
116 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[10]"), Y.GetPreparedData<float>()[10], 5.0f)
117 Вызывает UTEST_EQUAL(TEXT("Concat(XC1x2x3,XC1x2x3)[11]"), Y.GetPreparedData<float>()[11], 6.0f)
119 Возвращает true
```

<a id="sym-284711"></a>

## UE::NNERuntimeRDG::Private::Test::GatherOp::FGatherCPUHelperConstOuput::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpGather.cpp, строка 20 · function

```
bool UE::NNERuntimeRDG::Private::Test::GatherOp::FGatherCPUHelperConstOuput::RunTest(const FString & Parameter)
```

AST · строки 20–43

```
22 Объявляет — FTensor XC1 = MakeConstTensorInt64(TEXT("XC1"), { 1 }, { 0 });
23 Объявляет — FTensor XC20 = MakeConstTensorInt64(TEXT("XC20"), { 20 }, { 0,1,2,3,4,5,6,7,8,9,0,1,2,3,4,5,6,7,8,9 });
24 Объявляет — FTensor X1 = MakeTensor(TEXT("X"), { 0 }, ENNETensorDataType::Int64);
26 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 }, ENNETensorDataType::Int64);
27 Вызывает CPUHelper::Gather::Apply(XC1 , XC1, 0, Y)
28 Вызывает UTEST_TRUE(TEXT("Y const if inputs are const"), Y.HasPreparedData())
30 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 }, ENNETensorDataType::Int64)
31 Вызывает CPUHelper::Gather::Apply(XC1, X1, 0, Y)
32 Вызывает UTEST_FALSE(TEXT("Y not const if data not const"), Y.HasPreparedData())
34 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 }, ENNETensorDataType::Int64)
35 Вызывает CPUHelper::Gather::Apply(X1, XC1, 0, Y)
36 Вызывает UTEST_FALSE(TEXT("Y not const if indices not const"), Y.HasPreparedData())
38 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 }, ENNETensorDataType::Int64)
39 Вызывает CPUHelper::Gather::Apply(XC20, XC1, 0, Y)
40 Вызывает UTEST_FALSE(TEXT("Y not const if input is too large "), Y.HasPreparedData())
42 Возвращает true
```

<a id="sym-284712"></a>

## UE::NNERuntimeRDG::Private::Test::GatherOp::FGatherCPUHelperRank1Int64Indices::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpGather.cpp, строка 46 · function

```
bool UE::NNERuntimeRDG::Private::Test::GatherOp::FGatherCPUHelperRank1Int64Indices::RunTest(const FString & Parameter)
```

AST · строки 46–104

```
48 Объявляет — FTensor XC4i64 = MakeConstTensorInt64(TEXT("XC4"), { 4 }, { 0, 2, -3, 5 });
49 Объявляет — FTensor XC4i32 = MakeConstTensorInt32(TEXT("XC4"), { 4 }, { -1, 3, 13, 8 });
50 Объявляет — FTensor XC4f32 = MakeConstTensor(TEXT("XC4"), { 4 }, { 0.1f, 2.5f, -3.1f, 15.0f });
52 Объявляет — FTensor XC3 = MakeConstTensorInt64(TEXT("XC3"), { 3 }, { 0, 2 ,3 });
53 Объявляет — FTensor XC2 = MakeConstTensorInt64(TEXT("XC2"), { 2 }, { 1, 2 });
57 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3 }, ENNETensorDataType::Int64);
58 Вызывает CPUHelper::Gather::Apply(XC4i64, XC3, 0, Y)
59 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
60 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC3)[0]"), Y.GetPreparedData<int64>()[0], (int64)0)
61 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC3)[1]"), Y.GetPreparedData<int64>()[1], (int64)-3)
62 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC3)[2]"), Y.GetPreparedData<int64>()[2], (int64)5)
64 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int64)
65 Вызывает CPUHelper::Gather::Apply(XC4i64, XC2, 0, Y)
66 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
67 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC2)[0]"), Y.GetPreparedData<int64>()[0], (int64)2)
68 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC2)[1]"), Y.GetPreparedData<int64>()[1], (int64)-3)
73 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3 }, ENNETensorDataType::Int32);
74 Вызывает CPUHelper::Gather::Apply(XC4i32, XC3, 0, Y)
75 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
76 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC3)[0]"), Y.GetPreparedData<int32>()[0], -1)
77 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC3)[1]"), Y.GetPreparedData<int32>()[1], 13)
78 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC3)[2]"), Y.GetPreparedData<int32>()[2], 8)
80 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int32)
81 Вызывает CPUHelper::Gather::Apply(XC4i32, XC2, 0, Y)
82 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
83 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC2)[0]"), Y.GetPreparedData<int32>()[0], 3)
84 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC2)[1]"), Y.GetPreparedData<int32>()[1], 13)
89 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3 }, ENNETensorDataType::Float);
90 Вызывает CPUHelper::Gather::Apply(XC4f32, XC3, 0, Y)
91 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
92 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC3)[0]"), Y.GetPreparedData<float>()[0], 0.1f)
93 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC3)[1]"), Y.GetPreparedData<float>()[1], -3.1f)
94 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC3)[2]"), Y.GetPreparedData<float>()[2], 15.0f)
96 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Float)
97 Вызывает CPUHelper::Gather::Apply(XC4f32, XC2, 0, Y)
98 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
99 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC2)[0]"), Y.GetPreparedData<float>()[0], 2.5f)
100 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC2)[1]"), Y.GetPreparedData<float>()[1], -3.1f)
103 Возвращает true
```

<a id="sym-284713"></a>

## UE::NNERuntimeRDG::Private::Test::GatherOp::FGatherCPUHelperRank1Int32Indices::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpGather.cpp, строка 107 · function

```
bool UE::NNERuntimeRDG::Private::Test::GatherOp::FGatherCPUHelperRank1Int32Indices::RunTest(const FString & Parameter)
```

AST · строки 107–165

```
109 Объявляет — FTensor XC4i64 = MakeConstTensorInt64(TEXT("XC4"), { 4 }, { 0, 2, -3, 5 });
110 Объявляет — FTensor XC4i32 = MakeConstTensorInt32(TEXT("XC4"), { 4 }, { -1, 3, 13, 8 });
111 Объявляет — FTensor XC4f32 = MakeConstTensor(TEXT("XC4"), { 4 }, { 0.1f, 2.5f, -3.1f, 15.0f });
113 Объявляет — FTensor XC3 = MakeConstTensorInt32(TEXT("XC3"), { 3 }, { 0, 2 ,3 });
114 Объявляет — FTensor XC2 = MakeConstTensorInt32(TEXT("XC2"), { 2 }, { 1, 2 });
118 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3 }, ENNETensorDataType::Int64);
119 Вызывает CPUHelper::Gather::Apply(XC4i64, XC3, 0, Y)
120 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
121 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC3)[0]"), Y.GetPreparedData<int64>()[0], (int64)0)
122 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC3)[1]"), Y.GetPreparedData<int64>()[1], (int64)-3)
123 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC3)[2]"), Y.GetPreparedData<int64>()[2], (int64)5)
125 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int64)
126 Вызывает CPUHelper::Gather::Apply(XC4i64, XC2, 0, Y)
127 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
128 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC2)[0]"), Y.GetPreparedData<int64>()[0], (int64)2)
129 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i64,XC2)[1]"), Y.GetPreparedData<int64>()[1], (int64)-3)
134 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3 }, ENNETensorDataType::Int32);
135 Вызывает CPUHelper::Gather::Apply(XC4i32, XC3, 0, Y)
136 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
137 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC3)[0]"), Y.GetPreparedData<int32>()[0], -1)
138 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC3)[1]"), Y.GetPreparedData<int32>()[1], 13)
139 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC3)[2]"), Y.GetPreparedData<int32>()[2], 8)
141 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Int32)
142 Вызывает CPUHelper::Gather::Apply(XC4i32, XC2, 0, Y)
143 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
144 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC2)[0]"), Y.GetPreparedData<int32>()[0], 3)
145 Вызывает UTEST_EQUAL(TEXT("Gather(XC4i32,XC2)[1]"), Y.GetPreparedData<int32>()[1], 13)
150 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3 }, ENNETensorDataType::Float);
151 Вызывает CPUHelper::Gather::Apply(XC4f32, XC3, 0, Y)
152 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
153 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC3)[0]"), Y.GetPreparedData<float>()[0], 0.1f)
154 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC3)[1]"), Y.GetPreparedData<float>()[1], -3.1f)
155 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC3)[2]"), Y.GetPreparedData<float>()[2], 15.0f)
157 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 }, ENNETensorDataType::Float)
158 Вызывает CPUHelper::Gather::Apply(XC4f32, XC2, 0, Y)
159 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
160 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC2)[0]"), Y.GetPreparedData<float>()[0], 2.5f)
161 Вызывает UTEST_EQUAL(TEXT("Gather(XC4f32,XC2)[1]"), Y.GetPreparedData<float>()[1], -3.1f)
164 Возвращает true
```

<a id="sym-284714"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::__anonf906b3a30111::CallSliceApply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 20 · function

```
void UE::NNERuntimeRDG::Private::Test::SliceOp::__anonf906b3a30111::CallSliceApply(const FTensor & InputTensor,FTensor & OutputTensor,TConstArrayView<int32> Starts,TConstArrayView<int32> Steps)
```

Передаёт управление CPUHelper::Slice::Apply с аргументами InputTensor, OutputTensor, Starts, Steps. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает CPUHelper::Slice::Apply(InputTensor, OutputTensor, Starts, Steps)
```

<a id="sym-284715"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::__anonf906b3a30111::CallSliceApply

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 26 · function

```
void UE::NNERuntimeRDG::Private::Test::SliceOp::__anonf906b3a30111::CallSliceApply(const FTensor & InputTensor,FTensor & OutputTensor,TConstArrayView<int32> Starts)
```

AST · строки 26–31

```
28 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> Steps;
29 Вызывает Steps.Init(1, InputTensor.GetShape().Rank())
30 Вызывает CallSliceApply(InputTensor, OutputTensor, Starts, Steps)
```

<a id="sym-284716"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperConstOuput::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 35 · function

```
bool UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperConstOuput::RunTest(const FString & Parameter)
```

AST · строки 35–54

```
37 Объявляет — FTensor XC1 = MakeConstTensor(TEXT("XC1"), { 1 }, { 1.0f });
38 Объявляет — FTensor XC20 = MakeConstTensor(TEXT("XC20"), { 20 }, { 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f, 3.0f, 4.0f, 3.0f, 4.0f, 3.0f });
39 Объявляет — FTensor X1 = MakeTensor(TEXT("X"), { 1 });
41 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1 });
42 Вызывает CallSliceApply(XC1 , Y, { 0 })
43 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
45 Записывает в Y значение MakeTensor(TEXT("Y"), { 1 })
46 Вызывает CallSliceApply(X1, Y, { 0 })
47 Вызывает UTEST_FALSE(TEXT("Y not const if input not const"), Y.HasPreparedData())
49 Записывает в Y значение MakeTensor(TEXT("Y"), { 20 })
50 Вызывает CallSliceApply(XC20, Y, { 0 })
51 Вызывает UTEST_FALSE(TEXT("Y not const if input is too large "), Y.HasPreparedData())
53 Возвращает true
```

<a id="sym-284717"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperRank1::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 57 · function

```
bool UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperRank1::RunTest(const FString & Parameter)
```

AST · строки 57–84

```
59 Объявляет — FTensor XC6 = MakeConstTensor(TEXT("XC6"), { 6 }, { 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f });
61 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 6 });
62 Вызывает CallSliceApply(XC6, Y, { 0 })
63 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
64 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,6,0)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
65 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,6,0)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
66 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,6,0)[2]"), Y.GetPreparedData<float>()[2], 3.0f)
67 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,6,0)[3]"), Y.GetPreparedData<float>()[3], 4.0f)
68 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,6,0)[4]"), Y.GetPreparedData<float>()[4], 5.0f)
69 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,6,0)[5]"), Y.GetPreparedData<float>()[5], 6.0f)
71 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 })
72 Вызывает CallSliceApply(XC6, Y, { 4 })
73 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
74 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,2,4)[0]"), Y.GetPreparedData<float>()[0], 5.0f)
75 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,2,4)[1]"), Y.GetPreparedData<float>()[1], 6.0f)
77 Записывает в Y значение MakeTensor(TEXT("Y"), { 2 })
78 Вызывает CallSliceApply(XC6, Y, { 1 })
79 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
80 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,2,1)[0]"), Y.GetPreparedData<float>()[0], 2.0f)
81 Вызывает UTEST_EQUAL(TEXT("Slice(XC6,2,1)[1]"), Y.GetPreparedData<float>()[1], 3.0f)
83 Возвращает true
```

<a id="sym-284718"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperRank1Int::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 87 · function

```
bool UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperRank1Int::RunTest(const FString & Parameter)
```

AST · строки 87–105

```
89 Объявляет — FTensor XC6Int32 = MakeConstTensorInt32(TEXT("XC6Int32"), { 6 }, { 1, 2, 3, 4, 5, 6 });
90 Объявляет — FTensor XC6Int64 = MakeConstTensorInt64(TEXT("XC6Int64"), { 6 }, { 1, 2, 3, 4, 5, 6 });
91 Объявляет — FTensor YInt32 = MakeTensor(TEXT("YInt32"), { 2 }, ENNETensorDataType::Int32);
92 Объявляет — FTensor YInt64 = MakeTensor(TEXT("YInt64"), { 2 }, ENNETensorDataType::Int64);
94 Вызывает CallSliceApply(XC6Int32, YInt32, { 1 })
95 Вызывает UTEST_TRUE(TEXT("YInt32 const if input is const"), YInt32.HasPreparedData())
96 Вызывает UTEST_EQUAL(TEXT("Slice(XC6Int32,2,4)[0]"), YInt32.GetPreparedData<int32>()[0], 2)
97 Вызывает UTEST_EQUAL(TEXT("Slice(XC6Int32,2,4)[1]"), YInt32.GetPreparedData<int32>()[1], 3)
99 Вызывает CallSliceApply(XC6Int64, YInt64, { 1 })
100 Вызывает UTEST_TRUE(TEXT("YInt64 const if input is const"), YInt64.HasPreparedData())
101 Вызывает UTEST_EQUAL(TEXT("Slice(XC6Int64,2,4)[0]"), YInt64.GetPreparedData<int64>()[0], (int64)2)
102 Вызывает UTEST_EQUAL(TEXT("Slice(XC6Int64,2,4)[1]"), YInt64.GetPreparedData<int64>()[1], (int64)3)
104 Возвращает true
```

<a id="sym-284719"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperRank3::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 108 · function

```
bool UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperRank3::RunTest(const FString & Parameter)
```

AST · строки 108–138

```
110 Объявляет — FTensor XC1x2x3 = MakeConstTensor(TEXT("XC1x2x3"), { 1,2,3 }, { 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f });
112 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1,2,3 });
113 Вызывает CallSliceApply(XC1x2x3, Y, { 0,0,0 })
114 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
115 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0-0-0)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
116 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0-0-0)[1]"), Y.GetPreparedData<float>()[1], 2.0f)
117 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0-0-0)[2]"), Y.GetPreparedData<float>()[2], 3.0f)
118 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0-0-0)[3]"), Y.GetPreparedData<float>()[3], 4.0f)
119 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0-0-0)[4]"), Y.GetPreparedData<float>()[4], 5.0f)
120 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0-0-0)[5]"), Y.GetPreparedData<float>()[5], 6.0f)
122 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,1,3 })
123 Вызывает CallSliceApply(XC1x2x3, Y, { 0,1,0 })
124 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
125 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x1x3,0-1-0)[0]"), Y.GetPreparedData<float>()[0], 4.0f)
126 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x1x3,0-1-0)[1]"), Y.GetPreparedData<float>()[1], 5.0f)
127 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x1x3,0-1-0)[2]"), Y.GetPreparedData<float>()[2], 6.0f)
129 Записывает в Y значение MakeTensor(TEXT("Y"), { 1,2,2 })
130 Вызывает CallSliceApply(XC1x2x3, Y, { 0,0,1 })
131 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
132 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x2,0-0-1)[0]"), Y.GetPreparedData<float>()[0], 2.0f)
133 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x2,0-0-1)[1]"), Y.GetPreparedData<float>()[1], 3.0f)
134 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x2,0-0-1)[2]"), Y.GetPreparedData<float>()[2], 5.0f)
135 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x2,0-0-1)[3]"), Y.GetPreparedData<float>()[3], 6.0f)
137 Возвращает true
```

<a id="sym-284720"></a>

## UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperSteps::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpSlice.cpp, строка 141 · function

```
bool UE::NNERuntimeRDG::Private::Test::SliceOp::FSliceCPUHelperSteps::RunTest(const FString & Parameter)
```

AST · строки 141–154

```
143 Объявляет — FTensor XC1x2x3 = MakeConstTensor(TEXT("XC1x2x3"), { 1,2,3 }, { 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f });
145 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 1,2,2 });
146 Вызывает CallSliceApply(XC1x2x3, Y, { 0, 1, 0 }, { 1, -1, 2 })
147 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
148 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0--1-0,1--1-2)[0]"), Y.GetPreparedData<float>()[0], 4.0f)
149 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0--1-0,1--1-2)[1]"), Y.GetPreparedData<float>()[1], 6.0f)
150 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0--1-0,1--1-2)[2]"), Y.GetPreparedData<float>()[2], 1.0f)
151 Вызывает UTEST_EQUAL(TEXT("Slice(XC1x2x3,1x2x3,0--1-0,1--1-2)[3]"), Y.GetPreparedData<float>()[3], 3.0f)
153 Возвращает true
```

<a id="sym-284721"></a>

## UE::NNERuntimeRDG::Private::Test::TransposeOp::FTransposeCPUHelperIdentity::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpTranspose.cpp, строка 19 · function

```
bool UE::NNERuntimeRDG::Private::Test::TransposeOp::FTransposeCPUHelperIdentity::RunTest(const FString & Parameter)
```

AST · строки 19–37

```
21 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
22 Объявляет — FTensor XC1x2x3 = MakeConstTensor(TEXT("XC1x2x3"), { 1,2,3 }, { 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f });
24 Вызывает CPUHelper::Transpose::TransposePreparedData(XC1x2, { 0,1 })
25 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2,0,1)[0]"), XC1x2.GetPreparedData<float>()[0], 1.0f)
26 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2,0,1)[1]"), XC1x2.GetPreparedData<float>()[1], 2.0f)
28 Вызывает CPUHelper::Transpose::TransposePreparedData(XC1x2x3, { 0,1,2 })
29 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,0,1,2)[0]"), XC1x2x3.GetPreparedData<float>()[0], 1.0f)
30 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,0,1,2)[1]"), XC1x2x3.GetPreparedData<float>()[1], 2.0f)
31 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,0,1,2)[2]"), XC1x2x3.GetPreparedData<float>()[2], 3.0f)
32 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,0,1,2)[3]"), XC1x2x3.GetPreparedData<float>()[3], 4.0f)
33 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,0,1,2)[4]"), XC1x2x3.GetPreparedData<float>()[4], 5.0f)
34 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,0,1,2)[5]"), XC1x2x3.GetPreparedData<float>()[5], 6.0f)
36 Возвращает true
```

<a id="sym-284722"></a>

## UE::NNERuntimeRDG::Private::Test::TransposeOp::FTransposeCPUHelperReverse::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpTranspose.cpp, строка 40 · function

```
bool UE::NNERuntimeRDG::Private::Test::TransposeOp::FTransposeCPUHelperReverse::RunTest(const FString & Parameter)
```

AST · строки 40–58

```
42 Объявляет — FTensor XC1x2 = MakeConstTensor(TEXT("XC1x2"), { 1,2 }, { 1.0f, 2.0f });
43 Объявляет — FTensor XC1x2x3 = MakeConstTensor(TEXT("XC1x2x3"), { 1,2,3 }, { 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f });
45 Вызывает CPUHelper::Transpose::TransposePreparedData(XC1x2, { 1,0 })
46 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2,1,0)[0]"), XC1x2.GetPreparedData<float>()[0], 1.0f)
47 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2,1,0)[1]"), XC1x2.GetPreparedData<float>()[1], 2.0f)
49 Вызывает CPUHelper::Transpose::TransposePreparedData(XC1x2x3, { 2,1,0 })
50 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,2,1,0)[0]"), XC1x2x3.GetPreparedData<float>()[0], 1.0f)
51 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,2,1,0)[1]"), XC1x2x3.GetPreparedData<float>()[1], 4.0f)
52 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,2,1,0)[2]"), XC1x2x3.GetPreparedData<float>()[2], 2.0f)
53 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,2,1,0)[3]"), XC1x2x3.GetPreparedData<float>()[3], 5.0f)
54 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,2,1,0)[4]"), XC1x2x3.GetPreparedData<float>()[4], 3.0f)
55 Вызывает UTEST_EQUAL(TEXT("Transpose(XC1x2x3,2,1,0)[5]"), XC1x2x3.GetPreparedData<float>()[5], 6.0f)
57 Возвращает true
```

<a id="sym-284723"></a>

## UE::NNERuntimeRDG::Private::Test::TransposeOp::FTransposeCPUHelperConvKernel::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpTranspose.cpp, строка 61 · function

```
bool UE::NNERuntimeRDG::Private::Test::TransposeOp::FTransposeCPUHelperConvKernel::RunTest(const FString & Parameter)
```

AST · строки 61–95

```
63 Объявляет — FTensor XC2x3x4x5 = MakeConstTensor(TEXT("XC2x3x4x5"), { 2,3,4,5 }, { 0.0f, 1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f, 11.0f, 12.0f, 13.0f, 14.0f, 15.0f, 16.0f, 17.0f, 18.0f, 19.0f, 20.0f, 21.0f, 22.0f, 23.0f, 24.0f, 25.0f, 26.0f, 27.0f, 28.0f, 29.0f, 30.0f, 31.0f, 32.0f, 33.0f, 34.0f, 35.0f, 36.0f, 37.0f, 38.0f, 39.0f, 40.0f, 41.0f, 42.0f, 43.0f, 44.0f, 45.0f, 46.0f, 47.0f, 48.0f, 49.0f, 50.0f, 51.0f, 52.0f, 53.0f, 54.0f, 55.0f, 56.0f, 57.0f, 58.0f, 59.0f, 60.0f, 61.0f, 62.0f, 63.0f, 64.0f, 65.0f, 66.0f, 67.0f, 68.0f, 69.0f, 70.0f, 71.0f, 72.0f, 73.0f, 74.0f, 75.0f, 76.0f, 77.0f, 78.0f, 79.0f, 80.0f, 81.0f, 82.0f, 83.0f, 84.0f, 85.0f, 86.0f, 87.0f, 88.0f, 89.0f, 90.0f, 91.0f, 92.0f, 93.0f, 94.0f, 95.0f, 96.0f, 97.0f, 98.0f, 99.0f, 100.0f, 101.0f, 102.0f, 103.0f, 104.0f,105.0f, 106.0f, 107.0f, 108.0f, 109.0f, 110.0f, 111.0f, 112.0f, 113.0f, 114.0f, 115.0f, 116.0f, 117.0f,118.0f, 119.0f});
75 Объявляет — TArray<float> ExpectedResult({ 0.0f, 60.0f, 20.0f, 80.0f, 40.0f, 100.0f, 1.0f, 61.0f, 21.0f, 81.0f, 41.0f, 101.0f, 2.0f, 62.0f, 22.0f, 82.0f, 42.0f, 102.0f, 3.0f, 63.0f, 23.0f, 83.0f, 43.0f, 103.0f, 4.0f, 64.0f, 24.0f, 84.0f, 44.0f, 104.0f, 5.0f, 65.0f, 25.0f, 85.0f, 45.0f, 105.0f, 6.0f, 66.0f, 26.0f, 86.0f, 46.0f, 106.0f, 7.0f, 67.0f, 27.0f, 87.0f, 47.0f, 107.0f, 8.0f, 68.0f, 28.0f, 88.0f, 48.0f, 108.0f, 9.0f, 69.0f, 29.0f, 89.0f, 49.0f, 109.0f, 10.0f, 70.0f, 30.0f, 90.0f, 50.0f, 110.0f, 11.0f, 71.0f, 31.0f, 91.0f, 51.0f, 111.0f, 12.0f, 72.0f, 32.0f, 92.0f, 52.0f, 112.0f, 13.0f, 73.0f, 33.0f, 93.0f, 53.0f, 113.0f, 14.0f, 74.0f, 34.0f, 94.0f, 54.0f, 114.0f, 15.0f, 75.0f, 35.0f, 95.0f, 55.0f, 115.0f, 16.0f, 76.0f, 36.0f, 96.0f, 56.0f, 116.0f, 17.0f, 77.0f, 37.0f, 97.0f, 57.0f, 117.0f, 18.0f, 78.0f, 38.0f, 98.0f, 58.0f, 118.0f, 19.0f, 79.0f, 39.0f, 99.0f, 59.0f, 119 });
87 Вызывает CPUHelper::Transpose::TransposePreparedData(XC2x3x4x5, { 2,3,1,0 })
88 Цикл — for (uint32 i = 0; i < XC2x3x4x5.GetVolume(); ++i)
90   Объявляет — FString TestText = FString::Printf(TEXT("Transpose(XC2x3x4x5,2,3,1,0)[ %d]"), i);
91   Вызывает UTEST_EQUAL(*TestText, XC2x3x4x5.GetPreparedData<float>()[i], ExpectedResult[i])
94 Возвращает true
```

<a id="sym-284724"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperConstOuput::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 27 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperConstOuput::RunTest(const FString & Parameter)
```

AST · строки 27–37

```
29 Перебор — for (EElementWiseUnaryOperatorType Op : TEnumRange<EElementWiseUnaryOperatorType>())
31   Если (!TestUnaryOutputIsOnlyComputedWhenItShould(Op))
33     Возвращает false
36 Возвращает true
```

<a id="sym-284725"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAbs::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 40 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAbs::RunTest(const FString & Parameter)
```

AST · строки 40–49

```
42 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -1.0f, 2.0f });
43 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
44 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Abs, XC2x1, 1.0f, 2.0f, 3.0f, Y)
45 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
46 Вызывает UTEST_EQUAL(TEXT("Abs(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Abs(XC2x1.GetPreparedData<float>()[0]))
47 Вызывает UTEST_EQUAL(TEXT("Abs(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Abs(XC2x1.GetPreparedData<float>()[1]))
48 Возвращает true
```

<a id="sym-284726"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAcos::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 52 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAcos::RunTest(const FString & Parameter)
```

AST · строки 52–61

```
54 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
55 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
56 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Acos, XC2x1, 1.0f, 2.0f, 3.0f, Y)
57 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
58 Вызывает UTEST_EQUAL(TEXT("Acos(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Acos(XC2x1.GetPreparedData<float>()[0]))
59 Вызывает UTEST_EQUAL(TEXT("Acos(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Acos(XC2x1.GetPreparedData<float>()[1]))
60 Возвращает true
```

<a id="sym-284727"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAcosh::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 64 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAcosh::RunTest(const FString & Parameter)
```

AST · строки 64–73

```
66 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 1.0f, 1.5f });
67 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
68 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Acosh, XC2x1, 1.0f, 2.0f, 3.0f, Y)
69 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
70 Вызывает UTEST_EQUAL(TEXT("Acosh(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.0f)
71 Вызывает UTEST_EQUAL(TEXT("Acosh(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.9624236501192069f)
72 Возвращает true
```

<a id="sym-284728"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAsin::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 76 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAsin::RunTest(const FString & Parameter)
```

AST · строки 76–85

```
78 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
79 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
80 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Asin, XC2x1, 1.0f, 2.0f, 3.0f, Y)
81 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
82 Вызывает UTEST_EQUAL(TEXT("Asin(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Asin(XC2x1.GetPreparedData<float>()[0]))
83 Вызывает UTEST_EQUAL(TEXT("Asin(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Asin(XC2x1.GetPreparedData<float>()[1]))
84 Возвращает true
```

<a id="sym-284729"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAsinh::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 88 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAsinh::RunTest(const FString & Parameter)
```

AST · строки 88–97

```
90 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 1.0f, 2.0f });
91 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
92 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Asinh, XC2x1, 1.0f, 2.0f, 3.0f, Y)
93 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
94 Вызывает UTEST_EQUAL(TEXT("Asinh(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.881373587019543f)
95 Вызывает UTEST_EQUAL(TEXT("Asinh(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 1.4436354751788103f)
96 Возвращает true
```

<a id="sym-284730"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAtan::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 100 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperAtan::RunTest(const FString & Parameter)
```

AST · строки 100–109

```
102 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
103 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
104 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Atan, XC2x1, 1.0f, 2.0f, 3.0f, Y)
105 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
106 Вызывает UTEST_EQUAL(TEXT("Atan(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Atan(XC2x1.GetPreparedData<float>()[0]))
107 Вызывает UTEST_EQUAL(TEXT("Atan(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Atan(XC2x1.GetPreparedData<float>()[1]))
108 Возвращает true
```

<a id="sym-284731"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperCeil::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 112 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperCeil::RunTest(const FString & Parameter)
```

AST · строки 112–121

```
114 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
115 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
116 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Ceil, XC2x1, 1.0f, 2.0f, 3.0f, Y)
117 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
118 Вызывает UTEST_EQUAL(TEXT("Ceil(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::CeilToFloat(XC2x1.GetPreparedData<float>()[0]))
119 Вызывает UTEST_EQUAL(TEXT("Ceil(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::CeilToFloat(XC2x1.GetPreparedData<float>()[1]))
120 Возвращает true
```

<a id="sym-284732"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperClip::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 124 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperClip::RunTest(const FString & Parameter)
```

AST · строки 124–134

```
126 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC3x1"), { 3,1 }, { 0.5f, 1.8f, 2.1f });
127 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 3,1 });
128 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Clip, XC2x1, 1.0f, 2.0f, 3.0f, Y)
129 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
130 Вызывает UTEST_EQUAL(TEXT("Clip(XC3x1)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
131 Вызывает UTEST_EQUAL(TEXT("Clip(XC3x1)[1]"), Y.GetPreparedData<float>()[1], XC2x1.GetPreparedData<float>()[1])
132 Вызывает UTEST_EQUAL(TEXT("Clip(XC3x1)[2]"), Y.GetPreparedData<float>()[2], 2.0f)
133 Возвращает true
```

<a id="sym-284733"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperCos::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 137 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperCos::RunTest(const FString & Parameter)
```

AST · строки 137–146

```
139 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
140 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
141 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Cos, XC2x1, 1.0f, 2.0f, 3.0f, Y)
142 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
143 Вызывает UTEST_EQUAL(TEXT("Cos(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Cos(XC2x1.GetPreparedData<float>()[0]))
144 Вызывает UTEST_EQUAL(TEXT("Cos(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Cos(XC2x1.GetPreparedData<float>()[1]))
145 Возвращает true
```

<a id="sym-284734"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperCosh::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 149 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperCosh::RunTest(const FString & Parameter)
```

AST · строки 149–158

```
151 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 1.0f, 2.0f });
152 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
153 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Cosh, XC2x1, 1.0f, 2.0f, 3.0f, Y)
154 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
155 Вызывает UTEST_EQUAL(TEXT("Cosh(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 1.5430806348152437f)
156 Вызывает UTEST_EQUAL(TEXT("Cosh(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 3.7621956910836314f)
157 Возвращает true
```

<a id="sym-284735"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperElu::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 160 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperElu::RunTest(const FString & Parameter)
```

AST · строки 160–169

```
162 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
163 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
164 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Elu, XC2x1, 1.0f, 2.0f, 3.0f, Y)
165 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
166 Вызывает UTEST_EQUAL(TEXT("Elu(XC2x1)[0]"), Y.GetPreparedData<float>()[0], -0.3934693402873666f)
167 Вызывает UTEST_EQUAL(TEXT("Elu(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.8f)
168 Возвращает true
```

<a id="sym-284736"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperErf::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 172 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperErf::RunTest(const FString & Parameter)
```

AST · строки 172–181

```
174 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 1.0f, 2.0f });
175 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
176 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Erf, XC2x1, 1.0f, 2.0f, 3.0f, Y)
177 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
178 Вызывает UTEST_EQUAL_TOLERANCE(TEXT("Erf(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.8427007929497149f, 1e-3f)
179 Вызывает UTEST_EQUAL_TOLERANCE(TEXT("Erf(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.9953222650189527f, 1e-3f)
180 Возвращает true
```

<a id="sym-284737"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperExp::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 184 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperExp::RunTest(const FString & Parameter)
```

AST · строки 184–193

```
186 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
187 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
188 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Exp, XC2x1, 1.0f, 2.0f, 3.0f, Y)
189 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
190 Вызывает UTEST_EQUAL(TEXT("Exp(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Exp(XC2x1.GetPreparedData<float>()[0]))
191 Вызывает UTEST_EQUAL(TEXT("Exp(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Exp(XC2x1.GetPreparedData<float>()[1]))
192 Возвращает true
```

<a id="sym-284738"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperFloor::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 196 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperFloor::RunTest(const FString & Parameter)
```

AST · строки 196–205

```
198 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
199 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
200 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Floor, XC2x1, 1.0f, 2.0f, 3.0f, Y)
201 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
202 Вызывает UTEST_EQUAL(TEXT("Floor(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Floor(XC2x1.GetPreparedData<float>()[0]))
203 Вызывает UTEST_EQUAL(TEXT("Floor(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Floor(XC2x1.GetPreparedData<float>()[1]))
204 Возвращает true
```

<a id="sym-284739"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperIsInf::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 208 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperIsInf::RunTest(const FString & Parameter)
```

AST · строки 208–217

```
210 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, std::numeric_limits<float>::infinity() });
211 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
212 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::IsInf, XC2x1, 1.0f, 2.0f, 3.0f, Y)
213 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
214 Вызывает UTEST_EQUAL(TEXT("IsInf(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.0f)
215 Вызывает UTEST_EQUAL(TEXT("IsInf(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 1.0f)
216 Возвращает true
```

<a id="sym-284740"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperIsNan::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 220 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperIsNan::RunTest(const FString & Parameter)
```

AST · строки 220–230

```
222 Объявляет — float FloatNan = FMath::Sqrt(-1.0f);
223 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, FloatNan });
224 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
225 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::IsNan, XC2x1, 1.0f, 2.0f, 3.0f, Y)
226 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
227 Вызывает UTEST_EQUAL(TEXT("IsNan(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.0f)
228 Вызывает UTEST_EQUAL(TEXT("IsNan(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 1.0f)
229 Возвращает true
```

<a id="sym-284741"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperHardSigmoid::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 233 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperHardSigmoid::RunTest(const FString & Parameter)
```

AST · строки 233–242

```
235 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.0f, -1.5f });
236 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
237 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::HardSigmoid, XC2x1, 1.0f, 2.0f, 3.0f, Y)
238 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
239 Вызывает UTEST_EQUAL(TEXT("HardSigmoid(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
240 Вызывает UTEST_EQUAL(TEXT("HardSigmoid(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.5f)
241 Возвращает true
```

<a id="sym-284742"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperHardswitch::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 245 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperHardswitch::RunTest(const FString & Parameter)
```

AST · строки 245–254

```
247 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.0f, 1.0f });
248 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
249 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::HardSwish, XC2x1, 1.0f, 2.0f, 3.0f, Y)
250 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
251 Вызывает UTEST_EQUAL(TEXT("HardSwitch(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.5f)
252 Вызывает UTEST_EQUAL(TEXT("HardSwitch(XC2x1)[1]"), Y.GetPreparedData<float>()[1], (1.0f / 6.0f) + 0.5f)
253 Возвращает true
```

<a id="sym-284743"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperLeakyRelu::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 257 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperLeakyRelu::RunTest(const FString & Parameter)
```

AST · строки 257–266

```
259 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 1.0f, -1.0f });
260 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
261 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::LeakyRelu, XC2x1, -0.5f, 2.0f, 3.0f, Y)
262 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
263 Вызывает UTEST_EQUAL(TEXT("LeakyRelu(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 1.0f)
264 Вызывает UTEST_EQUAL(TEXT("LeakyRelu(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.5f)
265 Возвращает true
```

<a id="sym-284744"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperLog::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 269 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperLog::RunTest(const FString & Parameter)
```

AST · строки 269–278

```
271 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.5f, 0.8f });
272 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
273 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Log, XC2x1, 1.0f, 2.0f, 3.0f, Y)
274 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
275 Вызывает UTEST_EQUAL(TEXT("Log(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Loge(XC2x1.GetPreparedData<float>()[0]))
276 Вызывает UTEST_EQUAL(TEXT("Log(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Loge(XC2x1.GetPreparedData<float>()[1]))
277 Возвращает true
```

<a id="sym-284745"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperNeg::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 281 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperNeg::RunTest(const FString & Parameter)
```

AST · строки 281–290

```
283 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
284 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
285 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Neg, XC2x1, 1.0f, 2.0f, 3.0f, Y)
286 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
287 Вызывает UTEST_EQUAL(TEXT("Neg(XC2x1)[0]"), Y.GetPreparedData<float>()[0], -XC2x1.GetPreparedData<float>()[0])
288 Вызывает UTEST_EQUAL(TEXT("Neg(XC2x1)[1]"), Y.GetPreparedData<float>()[1], -XC2x1.GetPreparedData<float>()[1])
289 Возвращает true
```

<a id="sym-284746"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperReciprocal::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 293 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperReciprocal::RunTest(const FString & Parameter)
```

AST · строки 293–302

```
295 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
296 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
297 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Reciprocal, XC2x1, 1.0f, 2.0f, 3.0f, Y)
298 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
299 Вызывает UTEST_EQUAL(TEXT("Reciprocal(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 1.0f / (XC2x1.GetPreparedData<float>()[0]))
300 Вызывает UTEST_EQUAL(TEXT("Reciprocal(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 1.0f / (XC2x1.GetPreparedData<float>()[1]))
301 Возвращает true
```

<a id="sym-284747"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperRelu::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 305 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperRelu::RunTest(const FString & Parameter)
```

AST · строки 305–314

```
307 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
308 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
309 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Relu, XC2x1, 1.0f, 2.0f, 3.0f, Y)
310 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
311 Вызывает UTEST_EQUAL(TEXT("Relu(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.0f)
312 Вызывает UTEST_EQUAL(TEXT("Relu(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.8f)
313 Возвращает true
```

<a id="sym-284748"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSelu::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 317 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSelu::RunTest(const FString & Parameter)
```

AST · строки 317–326

```
319 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.1f, -1.0f });
320 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
321 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Selu, XC2x1, 1.0f, 2.0f, 3.0f, Y)
322 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
323 Вызывает UTEST_EQUAL(TEXT("Selu(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.3f)
324 Вызывает UTEST_EQUAL(TEXT("Selu(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 3.0f * (0.36787944117144233f - 1.0f))
325 Возвращает true
```

<a id="sym-284749"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSigmoid::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 329 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSigmoid::RunTest(const FString & Parameter)
```

AST · строки 329–338

```
331 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.0f, 1.0f });
332 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
333 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Sigmoid, XC2x1, 1.0f, 2.0f, 3.0f, Y)
334 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
335 Вызывает UTEST_EQUAL(TEXT("Sigmoid(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.5f)
336 Вызывает UTEST_EQUAL(TEXT("Sigmoid(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 1.0f / (1.0f + 0.36787944117144233f))
337 Возвращает true
```

<a id="sym-284750"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSign::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 341 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSign::RunTest(const FString & Parameter)
```

AST · строки 341–350

```
343 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
344 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
345 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Sign, XC2x1, 1.0f, 2.0f, 3.0f, Y)
346 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
347 Вызывает UTEST_EQUAL(TEXT("Sign(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Sign(XC2x1.GetPreparedData<float>()[0]))
348 Вызывает UTEST_EQUAL(TEXT("Sign(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Sign(XC2x1.GetPreparedData<float>()[1]))
349 Возвращает true
```

<a id="sym-284751"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSin::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 353 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSin::RunTest(const FString & Parameter)
```

AST · строки 353–362

```
355 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
356 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
357 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Sin, XC2x1, 1.0f, 2.0f, 3.0f, Y)
358 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
359 Вызывает UTEST_EQUAL(TEXT("Sin(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Sin(XC2x1.GetPreparedData<float>()[0]))
360 Вызывает UTEST_EQUAL(TEXT("Sin(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Sin(XC2x1.GetPreparedData<float>()[1]))
361 Возвращает true
```

<a id="sym-284752"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSinh::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 365 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSinh::RunTest(const FString & Parameter)
```

AST · строки 365–374

```
367 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
368 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
369 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Sinh, XC2x1, 1.0f, 2.0f, 3.0f, Y)
370 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
371 Вызывает UTEST_EQUAL(TEXT("Sinh(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Sinh(XC2x1.GetPreparedData<float>()[0]))
372 Вызывает UTEST_EQUAL(TEXT("Sinh(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Sinh(XC2x1.GetPreparedData<float>()[1]))
373 Возвращает true
```

<a id="sym-284753"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSoftplus::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 377 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSoftplus::RunTest(const FString & Parameter)
```

AST · строки 377–386

```
379 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.0f, 1.0f });
380 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
381 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Softplus, XC2x1, 1.0f, 2.0f, 3.0f, Y)
382 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
383 Вызывает UTEST_EQUAL(TEXT("Softplus(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.6931471805599453f)
384 Вызывает UTEST_EQUAL(TEXT("Softplus(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 1.3132616875182228f)
385 Возвращает true
```

<a id="sym-284754"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSoftsign::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 389 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSoftsign::RunTest(const FString & Parameter)
```

AST · строки 389–398

```
391 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 0.0f, 1.0f });
392 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
393 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Softsign, XC2x1, 1.0f, 2.0f, 3.0f, Y)
394 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
395 Вызывает UTEST_EQUAL(TEXT("Softsign(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.0f)
396 Вызывает UTEST_EQUAL(TEXT("Softsign(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.5f)
397 Возвращает true
```

<a id="sym-284755"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSqrt::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 401 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperSqrt::RunTest(const FString & Parameter)
```

AST · строки 401–410

```
403 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 2.0f, 1.0f });
404 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
405 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Sqrt, XC2x1, 1.0f, 2.0f, 3.0f, Y)
406 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
407 Вызывает UTEST_EQUAL(TEXT("Sqrt(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Sqrt(XC2x1.GetPreparedData<float>()[0]))
408 Вызывает UTEST_EQUAL(TEXT("Sqrt(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Sqrt(XC2x1.GetPreparedData<float>()[1]))
409 Возвращает true
```

<a id="sym-284756"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperTan::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 413 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperTan::RunTest(const FString & Parameter)
```

AST · строки 413–422

```
415 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { -0.5f, 0.8f });
416 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
417 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Tan, XC2x1, 1.0f, 2.0f, 3.0f, Y)
418 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
419 Вызывает UTEST_EQUAL(TEXT("Tan(XC2x1)[0]"), Y.GetPreparedData<float>()[0], FMath::Tan(XC2x1.GetPreparedData<float>()[0]))
420 Вызывает UTEST_EQUAL(TEXT("Tan(XC2x1)[1]"), Y.GetPreparedData<float>()[1], FMath::Tan(XC2x1.GetPreparedData<float>()[1]))
421 Возвращает true
```

<a id="sym-284757"></a>

## UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperTanh::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOpUnary.cpp, строка 425 · function

```
bool UE::NNERuntimeRDG::Private::Test::UnaryOp::FElementWiseUnaryCPUHelperTanh::RunTest(const FString & Parameter)
```

AST · строки 425–434

```
427 Объявляет — FTensor XC2x1 = MakeConstTensor(TEXT("XC2x1"), { 2,1 }, { 1.0f, 2.0f });
428 Объявляет — FTensor Y = MakeTensor(TEXT("Y"), { 2,1 });
429 Вызывает CPUHelper::ElementWiseUnary::Apply(EElementWiseUnaryOperatorType::Tanh, XC2x1, 1.0f, 2.0f, 3.0f, Y)
430 Вызывает UTEST_TRUE(TEXT("Y const if input is const"), Y.HasPreparedData())
431 Вызывает UTEST_EQUAL(TEXT("Tanh(XC2x1)[0]"), Y.GetPreparedData<float>()[0], 0.7615941559557649f)
432 Вызывает UTEST_EQUAL(TEXT("Tanh(XC2x1)[1]"), Y.GetPreparedData<float>()[1], 0.9640275800758169f)
433 Возвращает true
```

<a id="sym-284758"></a>

## UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTest::~FOperatorTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOperatorRegistry.cpp, строка 14 · prototype

```
UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTest::~FOperatorTest()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284759"></a>

## UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestConv::Create

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOperatorRegistry.cpp, строка 21 · function

```
FOperatorTest * UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestConv::Create()
```

AST · строки 21–24

```
23 Возвращает new FOperatorTestConv()
```

<a id="sym-284760"></a>

## UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestConv::Validate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOperatorRegistry.cpp, строка 25 · function

```
bool UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestConv::Validate(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-284761"></a>

## UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestClip::Create

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOperatorRegistry.cpp, строка 36 · function

```
FOperatorTest * UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestClip::Create()
```

AST · строки 36–39

```
38 Возвращает new FOperatorTestClip()
```

<a id="sym-284762"></a>

## UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestClip::Validate

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOperatorRegistry.cpp, строка 40 · function

```
bool UE::NNERuntimeRDG::Private::Test::Registry::FOperatorTestClip::Validate(const NNERuntimeRDGData::Internal::FAttributeMap & AttributeMap,TConstArrayView<ENNETensorDataType> InputTypes,TConstArrayView<NNE::FSymbolicTensorShape> InputShapes)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-284763"></a>

## UE::NNERuntimeRDG::Private::Test::Registry::FOperatorRegistryRDGTest::RunTest

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDG/Private/Tests/NNERuntimeRDGUnitTestOperatorRegistry.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOperatorRegistryRDGTest,"System.Engine.MachineLearning.NNE.RDG.UnitTest.OperatorRegistry",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::NNERuntimeRDG::Private::Test::Registry::FOperatorRegistryRDGTest::RunTest(const FString &)
```

AST с фрагментами · строки 51–126

```
53 Операция — using FRegistryTest = TOperatorRegistryRDG<FOperatorTest>;
55 Операция — struct FOpRegistrationRef { FOperatorDesc OpDesc; FRegistryTest::OperatorCreateFunc CreateFunc; FRegistryTest::OperatorValidateFunc ValidateFunc; }
62 Объявляет — TArray<FOpRegistrationRef> TestOps;
64 Операция — #define OP_TEST_CLASS(OpName) FOperatorTest##OpName
65 Операция — #define OP_TEST_CLASS_TEMPL(OpName,OpVer) OP_TEST_CLASS(OpName) <OpVer>
68 Операция — #define OP_REG(OpName) \ { \ FOperatorDesc OpDesc {{TEXT(#OpName), TEXT("Onnx")}}; \ FRegistryTest::Get()->OpAdd(OpDesc, OP_TEST_CLASS(OpName)::Create, OP_TEST_CLASS(OpName)::Validate); \ TestOps.Add({OpDesc, OP_TEST_CLASS(OpName)::Create, OP_TEST_CLASS(OpName)::Validate}); \ } \ const int Op##OpName##Idx = TestOps.Num() - 1;
76 Операция — #define OP_REG_VER(OpName, OpVer) \ { \ FOperatorDesc OpDesc {{TEXT(#OpName), TEXT("Onnx")}, OpVer}; \ FRegistryTest::Get()->OpAdd(OpDesc, OP_TEST_CLASS_TEMPL(OpName,OpVer)::Create, OP_TEST_CLASS_TEMPL(OpName,OpVer)::Validate); \ TestOps.Add({OpDesc, OP_TEST_CLASS_TEMPL(OpName,OpVer)::Create, OP_TEST_CLASS_TEMPL(OpName,OpVer)::Validate}); \ } \ const int Op##OpName##OpVer##Idx = TestOps.Num() - 1;
84 Объявляет — bool bPrevSuppressLogWarnings = bSuppressLogWarnings;
85 Записывает в bSuppressLogWarnings значение true
87 Вызывает OP_REG(Conv)
88 Вызывает OP_REG_VER(Clip, 9)
89 Вызывает OP_REG_VER(Clip, 11)
90 Вызывает OP_REG_VER(Clip, 19)
93 Цикл — for (int32 Idx = 0; Idx < TestOps.Num(); ++Idx)
95   Объявляет — FRegistryTest::OperatorCreateFunc CreateFunc = FRegistryTest::Get()->OpFind(TestOps[Idx].OpDesc);
96   Вызывает UTEST_NOT_NULL(TEXT("OpFind()"), (void *) CreateFunc)
97   Вызывает UTEST_EQUAL(TEXT("OpFoundMatches"), CreateFunc, TestOps[Idx].CreateFunc)
98   Объявляет — FOperatorTest* Op = CreateFunc();
99   Вызывает UTEST_NOT_NULL(TEXT("OpCreateCall"), Op)
102 Цикл — for (int32 Idx = 0; Idx < TestOps.Num(); ++Idx)
104   Объявляет — FRegistryTest::OperatorValidateFunc ValidateFunc = FRegistryTest::Get()->OpFindValidation(TestOps[Idx].OpDesc);
105   Вызывает UTEST_NOT_NULL(TEXT("OpFindValidation()"), (void *) ValidateFunc)
106   Вызывает UTEST_EQUAL(TEXT("OpFoundMatches"), ValidateFunc, TestOps[Idx].ValidateFunc)
107   Объявляет — UE::NNERuntimeRDGData::Internal::FAttributeMap Attributes;
108   Объявляет — TArray<ENNETensorDataType> InputTypes;
109   Объявляет — TArray<UE::NNE::FSymbolicTensorShape> InputShapes;
110   Вызывает UTEST_TRUE(TEXT("OpValidateCall"), ValidateFunc(Attributes, InputTypes, InputShapes))
113 Вызывает UTEST_EQUAL(TEXT("Find3InConvUnversioned"), FRegistryTest::Get()->OpFind({{TEXT("Conv"), TEXT("Onnx")}, 3}), TestOps[OpConvIdx].CreateFunc )
119 Вызывает UTEST_NULL(TEXT("FindUnversionedInClipVersioned"), (void *) FRegistryTest::Get()->OpFind({{TEXT("Clip"), TEXT("Onnx")}}) )
123 Записывает в bSuppressLogWarnings значение bPrevSuppressLogWarnings
125 Возвращает true
```

<a id="sym-284764"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::SetAttribute

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 14 · function

```
void UE::NNERuntimeRDGData::Internal::FAttributeMap::SetAttribute(const FString & Name,const FNNERuntimeRDGDataAttributeValue & Value)
```

AST · строки 14–21

```
16 Ветка препроцессора — #if DO_CHECK
17   Объявляет — const bool bIsUnique = (nullptr == Attributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; }));
18   Вызывает checkf(bIsUnique, TEXT("Attribute name should be unique"))
20 Вызывает Attributes.Emplace(Name, Value)
```

<a id="sym-284765"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::SetAttribute::__anon26dc799f0102

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 17 · function

```
UE::NNERuntimeRDGData::Internal::FAttributeMap::SetAttribute::__anon26dc799f0102(const FEntry& Other)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [Name]
17 Возвращает Other.Name == Name
```

<a id="sym-284766"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::GetValue

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 24 · function

```
T UE::NNERuntimeRDGData::Internal::FAttributeMap::GetValue(const FString & Name) const
```

AST · строки 24–29

```
26 Объявляет — const FNNERuntimeRDGDataAttributeValue* Value = GetAttributeValue(Name);
27 Вызывает checkf(Value != nullptr, TEXT("Required attribute %s not found"), *Name)
28 Возвращает Value->GetValue<T>()
```

<a id="sym-284767"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::GetValueOrDefault

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 33 · function

```
T UE::NNERuntimeRDGData::Internal::FAttributeMap::GetValueOrDefault(const FString & Name,T Default) const
```

AST · строки 33–37

```
35 Объявляет — const FNNERuntimeRDGDataAttributeValue* Value = GetAttributeValue(Name);
36 Возвращает Value == nullptr ? Default : Value->GetValue<T>()
```

<a id="sym-284768"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::GetAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 39 · function

```
const FNNERuntimeRDGDataAttributeValue * UE::NNERuntimeRDGData::Internal::FAttributeMap::GetAttributeValue(const FString & Name) const
```

AST · строки 39–47

```
41 Объявляет — const FEntry * entry = Attributes.FindByPredicate([Name](const FEntry& Other) { return Other.Name == Name; });
42 Если (entry != nullptr)
44   Возвращает &entry->Value
46 Возвращает nullptr
```

<a id="sym-284769"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::GetAttributeValue::__anon26dc799f0202

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 41 · function

```
UE::NNERuntimeRDGData::Internal::FAttributeMap::GetAttributeValue::__anon26dc799f0202(const FEntry& Other)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [Name]
41 Возвращает Other.Name == Name
```

<a id="sym-284770"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::Num

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 50 · function

```
int32 UE::NNERuntimeRDGData::Internal::FAttributeMap::Num() const
```

Возвращает результат Attributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Attributes.Num()
```

<a id="sym-284771"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 55 · function

```
const FString & UE::NNERuntimeRDGData::Internal::FAttributeMap::GetName(int32 Idx) const
```

Границы Ctags · строки 55–59

```
57 Вызывает check(Idx < Num())
58 Возвращает Attributes[Idx].Name
```

<a id="sym-284772"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::GetAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 61 · function

```
const FNNERuntimeRDGDataAttributeValue & UE::NNERuntimeRDGData::Internal::FAttributeMap::GetAttributeValue(int32 Idx) const
```

Границы Ctags · строки 61–65

```
63 Вызывает check(Idx < Num())
64 Возвращает Attributes[Idx].Value
```

<a id="sym-284773"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeMap::FEntry::FEntry

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeMap.h, строка 71 · function

```
UE::NNERuntimeRDGData::Internal::FAttributeMap::FEntry::FEntry(const FString & InName,const FNNERuntimeRDGDataAttributeValue & InValue)
```

AST · строки 71–74

```
72 Инициализирует — : Name(InName), Value(InValue)
73 Пустое тело функции.
```

<a id="sym-284774"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeTensor::GetDataType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeTensor.h, строка 20 · function

```
ENNETensorDataType UE::NNERuntimeRDGData::Internal::FAttributeTensor::GetDataType() const
```

AST · строки 20–23

```
22 Возвращает DataType
```

<a id="sym-284775"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeTensor::GetData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeTensor.h, строка 25 · function

```
TConstArrayView<uint8> UE::NNERuntimeRDGData::Internal::FAttributeTensor::GetData() const
```

AST · строки 25–28

```
27 Возвращает Data
```

<a id="sym-284776"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeTensor::GetShape

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeTensor.h, строка 30 · function

```
NNE::FTensorShape UE::NNERuntimeRDGData::Internal::FAttributeTensor::GetShape() const
```

Возвращает результат NNE::FTensorShape::Make с аргументами Shape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает NNE::FTensorShape::Make(Shape)
```

<a id="sym-284777"></a>

## UE::NNERuntimeRDGData::Internal::FAttributeTensor::Make

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeTensor.h, строка 35 · function

```
FAttributeTensor UE::NNERuntimeRDGData::Internal::FAttributeTensor::Make(const NNE::FTensorShape & Shape,ENNETensorDataType DataType,TConstArrayView<uint8> Data)
```

AST · строки 35–50

```
39 Объявляет — uint64 Volume = Shape.Volume();
40 Вызывает check(Volume <= TNumericLimits<uint32>::Max())
41 Вызывает check(Data.NumBytes() == NNE::GetTensorDataTypeSizeInBytes(DataType) * Volume)
43 Объявляет — FAttributeTensor Tensor;
44 Записывает в Tensor.DataType значение DataType
45 Вызывает Tensor.Shape.Reset()
46 Вызывает Tensor.Shape.Append(Shape.GetData())
47 Вызывает Tensor.Data.Reset()
48 Вызывает Tensor.Data.Append(Data)
49 Возвращает Tensor
```

<a id="sym-284778"></a>

## UE::NNERuntimeRDGData::Internal::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeTensor.h, строка 52 · function

```
FArchive & UE::NNERuntimeRDGData::Internal::operator <<(FArchive & Ar,FAttributeTensor & Tensor)
```

Границы Ctags · строки 52–58

```
54 Операция — Ar << Tensor.DataType
55 Операция — Ar << Tensor.Shape
56 Операция — Ar << Tensor.Data
57 Возвращает Ar
```

<a id="sym-284779"></a>

## FNNERuntimeRDGDataAttributeValue::FNNERuntimeRDGDataAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValue.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FNNERuntimeRDGDataAttributeValue::FNNERuntimeRDGDataAttributeValue()
```

Выполняет присваивание Type из ENNERuntimeRDGDataAttributeDataType::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Type значение ENNERuntimeRDGDataAttributeDataType::None
```

<a id="sym-284780"></a>

## FNNERuntimeRDGDataAttributeValue::FNNERuntimeRDGDataAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValue.h, строка 23 · function

```
FNNERuntimeRDGDataAttributeValue::FNNERuntimeRDGDataAttributeValue(T InValue)
```

AST · строки 23–29

```
25 Объявляет — FMemoryWriter writer(Value, /*bIsPersitent =*/ true);
26 Операция — writer << InValue
28 Записывает в Type значение TNNERuntimeRDGDataAttributeValueTraits<T>::GetType()
```

<a id="sym-284781"></a>

## FNNERuntimeRDGDataAttributeValue::GetValue

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValue.h, строка 32 · function

```
T FNNERuntimeRDGDataAttributeValue::GetValue() const
```

AST · строки 32–42

```
34 Вызывает check((Type == TNNERuntimeRDGDataAttributeValueTraits<T>::GetType()))
36 Объявляет — T Result;
38 Объявляет — FMemoryReader Reader(Value, /*bIsPersitent =*/ true);
39 Операция — Reader << Result
41 Возвращает Result
```

<a id="sym-284782"></a>

## FNNERuntimeRDGDataAttributeValue::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValue.h, строка 44 · function

```
ENNERuntimeRDGDataAttributeDataType FNNERuntimeRDGDataAttributeValue::GetType() const
```

AST · строки 44–47

```
46 Возвращает Type
```

<a id="sym-284783"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 10 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 10–14

```
12 Операция — static_assert(!sizeof(T), "Attribute value trait must be specialized for this type.");
13 Возвращает ENNERuntimeRDGDataAttributeDataType::None
```

<a id="sym-284784"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 20 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 20–20

```
20 Возвращает ENNERuntimeRDGDataAttributeDataType::Float
```

<a id="sym-284785"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 25 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 25–25

```
25 Возвращает ENNERuntimeRDGDataAttributeDataType::Int32
```

<a id="sym-284786"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 30 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 30–30

```
30 Возвращает ENNERuntimeRDGDataAttributeDataType::String
```

<a id="sym-284787"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 35 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 35–35

```
35 Возвращает ENNERuntimeRDGDataAttributeDataType::Tensor
```

<a id="sym-284788"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 40 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 40–40

```
40 Возвращает ENNERuntimeRDGDataAttributeDataType::Int32Array
```

<a id="sym-284789"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 45 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 45–45

```
45 Возвращает ENNERuntimeRDGDataAttributeDataType::FloatArray
```

<a id="sym-284790"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 50 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 50–50

```
50 Возвращает ENNERuntimeRDGDataAttributeDataType::StringArray
```

<a id="sym-284791"></a>

## TNNERuntimeRDGDataAttributeValueTraits::GetType

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataAttributeValueTraits.h, строка 55 · function

```
ENNERuntimeRDGDataAttributeDataType TNNERuntimeRDGDataAttributeValueTraits::GetType()
```

AST · строки 55–55

```
55 Возвращает ENNERuntimeRDGDataAttributeDataType::TensorArray
```

<a id="sym-284792"></a>

## FNNERuntimeRDGDataAttributeDesc::GENERATED_USTRUCT_BODY

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataFormat.h, строка 27 · prototype

```
FNNERuntimeRDGDataAttributeDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-284793"></a>

## FNNERuntimeRDGDataOperatorDesc::GENERATED_USTRUCT_BODY

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataFormat.h, строка 39 · prototype

```
FNNERuntimeRDGDataOperatorDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-284794"></a>

## FNNERuntimeRDGDataTensorDesc::GENERATED_USTRUCT_BODY

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataFormat.h, строка 63 · prototype

```
FNNERuntimeRDGDataTensorDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-284795"></a>

## FNNERuntimeRDGDataModelFormat::GENERATED_USTRUCT_BODY

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataFormat.h, строка 87 · prototype

```
FNNERuntimeRDGDataModelFormat::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-284796"></a>

## FNNERuntimeRDGDataModelFormat::Serialize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Internal/NNERuntimeRDGDataFormat.h, строка 98 · function

```
bool FNNERuntimeRDGDataModelFormat::Serialize(FArchive & Ar)
```

AST · строки 98–118

```
101 Объявляет — UScriptStruct* Struct = FNNERuntimeRDGDataModelFormat::StaticStruct();
102 Вызывает Struct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), Struct, nullptr)
104 Если (Ar.IsLoading())
106   Операция — Ar << DataSize
107   Вызывает TensorData.SetNumUninitialized(DataSize)
108   Вызывает Ar.Serialize((void*)TensorData.GetData(), DataSize)
110 Иначе
110   Если (Ar.IsSaving())
112     Записывает в DataSize значение TensorData.Num()
113     Операция — Ar << DataSize
114     Вызывает Ar.Serialize((void*)TensorData.GetData(), DataSize)
117 Возвращает true
```

<a id="sym-284797"></a>

## FNNERuntimeRDGDataModule::StartupModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Private/NNERuntimeRDGDataModule.cpp, строка 10 · function

```
void FNNERuntimeRDGDataModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-284798"></a>

## FNNERuntimeRDGDataModule::ShutdownModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGData/Private/NNERuntimeRDGDataModule.cpp, строка 14 · function

```
void FNNERuntimeRDGDataModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-284799"></a>

## UE::NNERuntimeRDGUtils::Internal::CreateModelOptimizer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizer.h, строка 10 · prototype

```
TUniquePtr<IModelOptimizer> UE::NNERuntimeRDGUtils::Internal::CreateModelOptimizer()
```

[Разбор связанной реализации](symbols-0285.md#sym-284846)

<a id="sym-284800"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelValidator::~IModelValidator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 16 · prototype

```
UE::NNERuntimeRDGUtils::Internal::IModelValidator::~IModelValidator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284801"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelValidator::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 17 · prototype

```
FString UE::NNERuntimeRDGUtils::Internal::IModelValidator::GetName() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284802"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelValidator::ValidateModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 18 · prototype

```
bool UE::NNERuntimeRDGUtils::Internal::IModelValidator::ValidateModel(TConstArrayView<uint8> InputModel) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284803"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizerPass::~IModelOptimizerPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 25 · prototype

```
UE::NNERuntimeRDGUtils::Internal::IModelOptimizerPass::~IModelOptimizerPass()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284804"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizerPass::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 26 · prototype

```
FString UE::NNERuntimeRDGUtils::Internal::IModelOptimizerPass::GetName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284805"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizerPass::ApplyPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 29 · prototype

```
bool UE::NNERuntimeRDGUtils::Internal::IModelOptimizerPass::ApplyPass(TArray<uint8> & Model) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284806"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::~IModelOptimizer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 36 · prototype

```
UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::~IModelOptimizer()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284807"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 37 · prototype

```
FString UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::GetName() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284808"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::AddOptimizationPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 40 · prototype

```
void UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::AddOptimizationPass(TSharedPtr<IModelOptimizerPass> ModelOptimizerPass)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284809"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::AddValidator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 43 · prototype

```
void UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::AddValidator(TSharedPtr<IModelValidator>)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284810"></a>

## UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::Optimize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Internal/NNERuntimeRDGUtilsModelOptimizerInterface.h, строка 46 · prototype

```
bool UE::NNERuntimeRDGUtils::Internal::IModelOptimizer::Optimize(TConstArrayView<uint8> InputModel,TArray<uint8> & OutModel)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284811"></a>

## UE::NNERuntimeRDGUtils::Private::GetOpVersionFromOpsetVersion

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsHelpers.cpp, строка 15 · function

```
TOptional<uint32> UE::NNERuntimeRDGUtils::Private::GetOpVersionFromOpsetVersion(const FString & OpType,int OpsetVersion)
```

AST · строки 15–24

```
17 Объявляет — const onnx::OpSchema* OpSchema = onnx::OpSchemaRegistry::Schema(TCHAR_TO_ANSI(*OpType), OpsetVersion);
18 Если (OpSchema == nullptr)
20   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "No OpSchema found for operator %ls and OpSet version %d.", *OpType, OpsetVersion)
21   Возвращает TOptional<uint32>()
23 Возвращает (uint32) OpSchema->SinceVersion()
```

<a id="sym-284812"></a>

## UE::NNERuntimeRDGUtils::Private::GetOpVersionFromOpsetVersion

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsHelpers.h, строка 9 · prototype

```
TOptional<uint32> UE::NNERuntimeRDGUtils::Private::GetOpVersionFromOpsetVersion(const FString & OpType,int OpsetVersion)
```

[Разбор связанной реализации](symbols-0285.md#sym-284811)

<a id="sym-284813"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::MakeHandle

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 37 · function

```
THandle<Tag> UE::NNERuntimeRDGUtils::Private::IModelBuilder::MakeHandle(void * Ptr)
```

AST · строки 37–43

```
39 Объявляет — THandle<Tag> Handle;
40 Записывает в Handle.Ptr значение Ptr
41 Вызывает check(Handle.Type != EHandleType::Invalid)
42 Возвращает Handle
```

<a id="sym-284814"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::~IModelBuilder

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 45 · prototype

```
UE::NNERuntimeRDGUtils::Private::IModelBuilder::~IModelBuilder()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284815"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::Begin

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 48 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::Begin(const FString & GraphName=TEXT ("DefaultGraphName"))
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284816"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::End

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 51 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::End(TArray<uint8> & Data)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284817"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 53 · prototype

```
FHTensor UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddTensor(const FString & Name,ENNETensorDataType DataType,TArrayView<const int32> Shape)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284818"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddConstantTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 54 · prototype

```
FHTensor UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddConstantTensor(const FString & Name,ENNETensorDataType DataType,TArrayView<const int32> Shape,const void * Data,uint64 DataSize)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284819"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddEmptyTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 55 · prototype

```
FHTensor UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddEmptyTensor()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284820"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddInput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 56 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddInput(FHTensor InTensor)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284821"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOutput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 57 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOutput(FHTensor OutTensor)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284822"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 58 · prototype

```
FHOperator UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperator(const FString & Type,const FString & Domain,TOptional<uint32> Version=FNullOpt{0},const FString & Name=TEXT (""))
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284823"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperatorInput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 59 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperatorInput(FHOperator Op,FHTensor Tensor)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284824"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperatorAttribute

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 60 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperatorAttribute(FHOperator Op,const FString & Name,const FNNERuntimeRDGDataAttributeValue & Value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284825"></a>

## UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperatorOutput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilder.h, строка 61 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::IModelBuilder::AddOperatorOutput(FHOperator Op,FHTensor Tensor)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-284826"></a>

## UE::NNERuntimeRDGUtils::Private::ModelBuilderNNEHelper::NNETensorCast

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 16 · function

```
int32 UE::NNERuntimeRDGUtils::Private::ModelBuilderNNEHelper::NNETensorCast(IModelBuilder::FHTensor & Handle)
```

AST · строки 16–24

```
18 Если (Handle.Type == IModelBuilder::EHandleType::Tensor)
20   Возвращает int32(reinterpret_cast<int64>(Handle.Ptr))
23 Возвращает -1
```

<a id="sym-284827"></a>

## UE::NNERuntimeRDGUtils::Private::ModelBuilderNNEHelper::NNEOperatorCast

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 26 · function

```
int32 UE::NNERuntimeRDGUtils::Private::ModelBuilderNNEHelper::NNEOperatorCast(IModelBuilder::FHOperator & Handle)
```

AST · строки 26–34

```
28 Если (Handle.Type == IModelBuilder::EHandleType::Operator)
30   Возвращает int32(reinterpret_cast<int64>(Handle.Ptr))
33 Возвращает -1
```

<a id="sym-284828"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::Begin

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 40 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::Begin(const FString & Name)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-284829"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::End

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 45 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::End(TArray<uint8> & Data)
```

AST · строки 45–52

```
47 Объявляет — FMemoryWriter Writer(Data, /*bIsPersitent =*/ true);
49 Вызывает Format.Serialize(Writer)
51 Возвращает !Data.IsEmpty()
```

<a id="sym-284830"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 54 · function

```
FHTensor UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddTensor(const FString & Name,ENNETensorDataType DataType,TArrayView<const int32> Shape)
```

AST · строки 54–67

```
56 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> NNEShape;
57 Цикл — for (int32 i = 0; i < Shape.Num(); ++i)
61   Вызывает NNEShape.Emplace(Shape[i] == 0 ? -1 : Shape[i])
64 Объявляет — int32 Idx = AddTensor(GetBaseTensorDesc(Name, NNEShape, DataType));
66 Возвращает MakeHandle<EHandleType::Tensor>(reinterpret_cast<void*>((int64)Idx))
```

<a id="sym-284831"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddConstantTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 69 · function

```
FHTensor UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddConstantTensor(const FString & Name,ENNETensorDataType DataType,TArrayView<const int32> Shape,const void * Data,uint64 DataSize)
```

AST · строки 69–76

```
71 Объявляет — FNNERuntimeRDGDataTensorDesc Desc = GetBaseTensorDesc(Name, Shape, DataType);
72 Вызывает AddInitializer(Desc, Data, DataSize)
73 Объявляет — int32 Idx = AddTensor(MoveTemp(Desc));
75 Возвращает MakeHandle<EHandleType::Tensor>(reinterpret_cast<void*>((int64)Idx))
```

<a id="sym-284832"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddEmptyTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 78 · function

```
FHTensor UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddEmptyTensor()
```

AST · строки 78–83

```
80 Объявляет — int32 Idx = AddTensor(GetEmptyTensorDesc());
82 Возвращает MakeHandle<EHandleType::Tensor>(reinterpret_cast<void*>((int64)Idx))
```

<a id="sym-284833"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddInput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 85 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddInput(FHTensor Tensor)
```

AST · строки 85–104

```
87 Объявляет — int32 Idx = ModelBuilderNNEHelper::NNETensorCast(Tensor);
89 Если (Idx < 0 || Idx >= Format.Tensors.Num())
91   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add input tensor, invalid tensor index")
92   Возвращает false
95 Если (Format.Tensors[Idx].Type != ENNERuntimeRDGDataTensorType::None)
97   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add input tensor, tensor usage already set up")
98   Возвращает false
101 Записывает в Format.Tensors[Idx].Type значение ENNERuntimeRDGDataTensorType::Input
103 Возвращает true
```

<a id="sym-284834"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOutput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 106 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOutput(FHTensor Tensor)
```

AST · строки 106–125

```
108 Объявляет — int32 Idx = ModelBuilderNNEHelper::NNETensorCast(Tensor);
110 Если (Idx < 0 || Idx >= Format.Tensors.Num())
112   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add output tensor, invalid tensor index")
113   Возвращает false
116 Если (Format.Tensors[Idx].Type != ENNERuntimeRDGDataTensorType::None)
118   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add output tensor, tensor usage already set up")
119   Возвращает false
122 Записывает в Format.Tensors[Idx].Type значение ENNERuntimeRDGDataTensorType::Output
124 Возвращает true
```

<a id="sym-284835"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 127 · function

```
FHOperator UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperator(const FString & TypeName,const FString & Domain,TOptional<uint32> Version,const FString & Name=TEXT (""))
```

AST · строки 127–139

```
129 Объявляет — int32 Idx = Format.Operators.Num();
131 Объявляет — FNNERuntimeRDGDataOperatorDesc Operator{};
133 Записывает в Operator.TypeName значение TypeName
134 Записывает в Operator.DomainName значение Domain
135 Записывает в Operator.Version значение Version
136 Вызывает Format.Operators.Emplace(Operator)
138 Возвращает MakeHandle<EHandleType::Operator>(reinterpret_cast<void*>((int64)Idx))
```

<a id="sym-284836"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperatorInput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 141 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperatorInput(FHOperator Op,FHTensor Tensor)
```

AST · строки 141–155

```
143 Объявляет — int32 OpIdx = ModelBuilderNNEHelper::NNEOperatorCast(Op);
144 Объявляет — int32 TensorIdx = ModelBuilderNNEHelper::NNETensorCast(Tensor);
146 Если (TensorIdx < 0 || TensorIdx >= Format.Tensors.Num())
148   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add operator input tensor, invalid tensor index")
149   Возвращает false
152 Вызывает Format.Operators[OpIdx].InTensors.Emplace(TensorIdx)
154 Возвращает true
```

<a id="sym-284837"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperatorOutput

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 157 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperatorOutput(FHOperator Op,FHTensor Tensor)
```

AST · строки 157–182

```
159 Объявляет — int32 OpIdx = ModelBuilderNNEHelper::NNEOperatorCast(Op);
160 Объявляет — int32 TensorIdx = ModelBuilderNNEHelper::NNETensorCast(Tensor);
162 Если (TensorIdx < 0 || TensorIdx >= Format.Tensors.Num())
164   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add operator output tensor, invalid tensor index")
165   Возвращает false
168 Если (Format.Tensors[TensorIdx].Type == ENNERuntimeRDGDataTensorType::Input)
170   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Failed to add output tensor, tensor usage already set up to input")
171   Возвращает false
174 Если (Format.Tensors[TensorIdx].Type == ENNERuntimeRDGDataTensorType::None)
176   Записывает в Format.Tensors[TensorIdx].Type значение ENNERuntimeRDGDataTensorType::Intermediate
179 Вызывает Format.Operators[OpIdx].OutTensors.Emplace(TensorIdx)
181 Возвращает true
```

<a id="sym-284838"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperatorAttribute

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 184 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddOperatorAttribute(FHOperator Op,const FString & Name,const FNNERuntimeRDGDataAttributeValue & Value)
```

AST · строки 184–193

```
186 Объявляет — int32 OpIdx = ModelBuilderNNEHelper::NNEOperatorCast(Op);
188 Объявляет — FNNERuntimeRDGDataAttributeDesc& Attribute = Format.Operators[OpIdx].Attributes.Emplace_GetRef();
189 Записывает в Attribute.Name значение Name
190 Записывает в Attribute.Value значение Value
192 Возвращает true
```

<a id="sym-284839"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::GetBaseTensorDesc

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 197 · function

```
FNNERuntimeRDGDataTensorDesc UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::GetBaseTensorDesc(const FString & InName,TArrayView<const int32> InShape,ENNETensorDataType InDataType)
```

AST · строки 197–207

```
199 Объявляет — FNNERuntimeRDGDataTensorDesc&& Desc{};
201 Записывает в Desc.Name значение InName
202 Записывает в Desc.Shape значение InShape
203 Записывает в Desc.Type значение ENNERuntimeRDGDataTensorType::None
204 Записывает в Desc.DataType значение InDataType
206 Возвращает Desc
```

<a id="sym-284840"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddInitializer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 209 · function

```
void UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddInitializer(FNNERuntimeRDGDataTensorDesc & Desc,const void * Data,uint64 DataSize=0u)
```

AST · строки 209–220

```
211 Записывает в Desc.Type значение ENNERuntimeRDGDataTensorType::Initializer
212 Записывает в Desc.DataSize значение DataSize
215 Если (DataSize)
217   Записывает в Desc.DataOffset значение Format.TensorData.AddUninitialized(DataSize)
218   Вызывает FMemory::Memcpy(Format.TensorData.GetData() + Desc.DataOffset, Data, DataSize)
```

<a id="sym-284841"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::GenerateEmptyTensorName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 222 · function

```
FString UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::GenerateEmptyTensorName()
```

AST · строки 222–225

```
224 Возвращает FString::Printf(TEXT("__NNE_EmptyTensor_%u"), EmptyTensorCounter++)
```

<a id="sym-284842"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::GetEmptyTensorDesc

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 227 · function

```
FNNERuntimeRDGDataTensorDesc UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::GetEmptyTensorDesc()
```

AST · строки 227–237

```
229 Объявляет — FNNERuntimeRDGDataTensorDesc&& Desc{};
231 Записывает в Desc.Name значение GenerateEmptyTensorName()
232 Записывает в Desc.Shape значение { 0 }
233 Записывает в Desc.Type значение ENNERuntimeRDGDataTensorType::Empty
234 Записывает в Desc.DataType значение ENNETensorDataType::None
236 Возвращает Desc
```

<a id="sym-284843"></a>

## UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddTensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 239 · function

```
int32 UE::NNERuntimeRDGUtils::Private::FModelBuilderNNE::AddTensor(FNNERuntimeRDGDataTensorDesc && InTensorDesc)
```

AST · строки 239–258

```
241 Объявляет — int32 Idx = -1;
243 Объявляет — int32* Val = TensorMap.Find(InTensorDesc.Name);
245 Если (Val)
247   Записывает в Idx значение *Val
249 Иначе
251   Вызывает Format.Tensors.Add(MoveTemp(InTensorDesc))
252   Записывает в Idx значение Format.Tensors.Num() - 1
254   Вызывает TensorMap.Add(Format.Tensors[Idx].Name, Idx)
257 Возвращает Idx
```

<a id="sym-284844"></a>

## UE::NNERuntimeRDGUtils::Private::CreateNNEModelBuilder

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.cpp, строка 266 · function

```
TUniquePtr<IModelBuilder> UE::NNERuntimeRDGUtils::Private::CreateNNEModelBuilder()
```

AST · строки 266–269

```
268 Возвращает MakeUnique<FModelBuilderNNE>()
```

<a id="sym-284845"></a>

## UE::NNERuntimeRDGUtils::Private::CreateNNEModelBuilder

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelBuilderNNE.h, строка 11 · prototype

```
TUniquePtr<IModelBuilder> UE::NNERuntimeRDGUtils::Private::CreateNNEModelBuilder()
```

[Разбор связанной реализации](symbols-0285.md#sym-284844)

<a id="sym-284846"></a>

## UE::NNERuntimeRDGUtils::Internal::CreateModelOptimizer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizer.cpp, строка 10 · function

```
TUniquePtr<IModelOptimizer> UE::NNERuntimeRDGUtils::Internal::CreateModelOptimizer()
```

AST · строки 10–13

```
12 Возвращает MakeUnique<Private::FModelOptimizerONNXToNNERT>()
```

<a id="sym-284847"></a>

## UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 17 · function

```
FString UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::GetName() const
```

Возвращает результат TEXT с аргументами "ONNX Model validator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("ONNX Model validator")
```

<a id="sym-284848"></a>

## UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::ValidateModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 22 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::ValidateModel(TConstArrayView<uint8> InputModel) const
```

AST · строки 22–42

```
24 Объявляет — onnx::ModelProto Model;
25 Вызывает onnx::ParseProtoFromBytes(&Model, reinterpret_cast<const char*>(InputModel.GetData()), static_cast<size_t>(InputModel.Num()))
27 Ветка препроцессора — #ifdef ONNX_NO_EXCEPTIONS
28   Операция — static_assert(false, "ONNX_NO_EXCEPTIONS is defined meaning onnx check_model would abort the program in case of validation failure.");
29   Ветка препроцессора — #else
30     Защищённый блок — try
32       Вызывает onnx::checker::check_model(Model)
34       Обработчик исключения — catch (onnx::checker::ValidationError& e)
36         Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Input model is invalid : %ls.", ANSI_TO_TCHAR(e.what()))
37         Возвращает false
41 Возвращает true
```

<a id="sym-284849"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::IsModelValid

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 44 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::IsModelValid(TConstArrayView<uint8> ModelToValidate)
```

AST · строки 44–58

```
46 Объявляет — bool bIsModelValid = true;
48 Перебор — for (TSharedPtr<Internal::IModelValidator>& Validator : Validators)
50   Вызывает check(Validator.IsValid())
51   Если (!Validator->ValidateModel(ModelToValidate))
53     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Model validator '%ls' detected an error.", *(Validator->GetName()))
54     Записывает в bIsModelValid значение false
57 Возвращает bIsModelValid
```

<a id="sym-284850"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::ApplyAllPassesAndValidations

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 60 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::ApplyAllPassesAndValidations(TArray<uint8> & OptimizedModel)
```

AST · строки 60–92

```
62 Если (!IsModelValid(OptimizedModel))
64   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Model is not valid.")
65   Возвращает false
68 Перебор — for (TSharedPtr<Internal::IModelOptimizerPass>& Pass : OptimizationPasses)
70   Вызывает check(Pass.IsValid())
75   Если (!Pass->ApplyPass(OptimizedModel))
77     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Error while executing model optimisation pass '%ls'.", *(Pass->GetName()))
78     Возвращает false
84   Если (!IsModelValid(OptimizedModel))
86     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Model validation failed after optimisation pass '%ls'.", *(Pass->GetName()))
87     Возвращает false
91 Возвращает true
```

<a id="sym-284851"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddOptimizationPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 94 · function

```
void UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddOptimizationPass(TSharedPtr<Internal::IModelOptimizerPass> ModelOptimizerPass)
```

AST · строки 94–100

```
96 Если (ModelOptimizerPass.IsValid())
98   Вызывает OptimizationPasses.Add(ModelOptimizerPass)
```

<a id="sym-284852"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddValidator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 102 · function

```
void UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddValidator(TSharedPtr<Internal::IModelValidator> ModelValidator)
```

AST · строки 102–108

```
104 Если (ModelValidator.IsValid())
106   Вызывает Validators.Add(ModelValidator)
```

<a id="sym-284853"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::Optimize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.cpp, строка 110 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::Optimize(TConstArrayView<uint8> InputModel,TArray<uint8> & OutModel)
```

AST · строки 110–114

```
112 Записывает в OutModel значение InputModel
113 Возвращает ApplyAllPassesAndValidations(OutModel)
```

<a id="sym-284854"></a>

## UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 13 · prototype

```
FString UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::GetName() const
```

[Разбор связанной реализации](symbols-0285.md#sym-284847)

<a id="sym-284855"></a>

## UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::ValidateModel

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 14 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::FModelValidatorONNX::ValidateModel(TConstArrayView<uint8> InputModel) const
```

[Разбор связанной реализации](symbols-0285.md#sym-284848)

<a id="sym-284856"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::FModelOptimizerBase

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 20 · function

```
UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::FModelOptimizerBase()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-284857"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::IsModelValid

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 24 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::IsModelValid(TConstArrayView<uint8> ModelToValidate)
```

[Разбор связанной реализации](symbols-0285.md#sym-284849)

<a id="sym-284858"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::ApplyAllPassesAndValidations

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 25 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::ApplyAllPassesAndValidations(TArray<uint8> & OptimizedModel)
```

[Разбор связанной реализации](symbols-0285.md#sym-284850)

<a id="sym-284859"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddOptimizationPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 28 · prototype

```
void UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddOptimizationPass(TSharedPtr<Internal::IModelOptimizerPass> ModelOptimizerPass)
```

[Разбор связанной реализации](symbols-0285.md#sym-284851)

<a id="sym-284860"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddValidator

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 29 · prototype

```
void UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::AddValidator(TSharedPtr<Internal::IModelValidator> ModelValidator)
```

[Разбор связанной реализации](symbols-0285.md#sym-284852)

<a id="sym-284861"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::Optimize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerBase.h, строка 30 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerBase::Optimize(TConstArrayView<uint8> InputModel,TArray<uint8> & OutModel)
```

[Разбор связанной реализации](symbols-0285.md#sym-284853)

<a id="sym-284862"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetNNETensorTypeFromONNX

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 25 · function

```
ENNETensorDataType UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetNNETensorTypeFromONNX(int32 DataType)
```

AST · строки 25–48

```
27 Выбор ветви — switch (DataType)
29   Ветка onnx::TensorProto_DataType_UNDEFINED
29     Возвращает ENNETensorDataType::None
30   Ветка onnx::TensorProto_DataType_FLOAT
30     Возвращает ENNETensorDataType::Float
31   Ветка onnx::TensorProto_DataType_UINT8
31     Возвращает ENNETensorDataType::UInt8
32   Ветка onnx::TensorProto_DataType_INT8
32     Возвращает ENNETensorDataType::Int8
33   Ветка onnx::TensorProto_DataType_UINT16
33     Возвращает ENNETensorDataType::UInt16
34   Ветка onnx::TensorProto_DataType_INT16
34     Возвращает ENNETensorDataType::Int16
35   Ветка onnx::TensorProto_DataType_INT32
35     Возвращает ENNETensorDataType::Int32
36   Ветка onnx::TensorProto_DataType_INT64
36     Возвращает ENNETensorDataType::Int64
38   Ветка onnx::TensorProto_DataType_BOOL
38     Возвращает ENNETensorDataType::Boolean
39   Ветка onnx::TensorProto_DataType_FLOAT16
39     Возвращает ENNETensorDataType::Half
40   Ветка onnx::TensorProto_DataType_DOUBLE
40     Возвращает ENNETensorDataType::Double
41   Ветка onnx::TensorProto_DataType_UINT32
41     Возвращает ENNETensorDataType::UInt32
42   Ветка onnx::TensorProto_DataType_UINT64
42     Возвращает ENNETensorDataType::UInt64
43   Ветка onnx::TensorProto_DataType_COMPLEX64
43     Возвращает ENNETensorDataType::Complex64
44   Ветка onnx::TensorProto_DataType_COMPLEX128
44     Возвращает ENNETensorDataType::Complex128
45   Ветка onnx::TensorProto_DataType_BFLOAT16
45     Возвращает ENNETensorDataType::BFloat16
46   Ветка default
46     Возвращает ENNETensorDataType::None
```

<a id="sym-284863"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::ConvertInt32AttributeValueFromONNX

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 50 · function

```
int32 UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::ConvertInt32AttributeValueFromONNX(int32 ONNXValue,const FString & AttributeName,const FString & OpName)
```

AST · строки 50–59

```
52 Если (OpName == TEXT("Cast") && AttributeName == TEXT("to"))
56   Возвращает (int32)GetNNETensorTypeFromONNX(ONNXValue)
58 Возвращает ONNXValue
```

<a id="sym-284864"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetInitializerFromGraphProto

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 61 · function

```
const onnx::TensorProto * UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetInitializerFromGraphProto(const onnx::GraphProto & Graph,const std::string & Name)
```

AST · строки 61–73

```
63 Перебор — for (const onnx::TensorProto& Initializer : Graph.initializer())
65   Объявляет — const std::string& InitializerName = Initializer.name();
67   Если (InitializerName == Name)
69     Возвращает &Initializer
72 Возвращает nullptr
```

<a id="sym-284865"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetValueInfoProtoFromGraphProto

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 75 · function

```
const onnx::ValueInfoProto * UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetValueInfoProtoFromGraphProto(const onnx::GraphProto & Graph,const std::string & Name)
```

AST · строки 75–108

```
77 Перебор — for (const onnx::ValueInfoProto& Tensor : Graph.input())
79   Объявляет — const std::string& TensorName = Tensor.name();
81   Если (TensorName == Name)
83     Возвращает &Tensor
87 Перебор — for (const onnx::ValueInfoProto& Tensor : Graph.output())
89   Объявляет — const std::string& TensorName = Tensor.name();
91   Если (TensorName == Name)
93     Возвращает &Tensor
97 Перебор — for (const onnx::ValueInfoProto& Tensor : Graph.value_info())
99   Объявляет — const std::string& TensorName = Tensor.name();
101   Если (TensorName == Name)
103     Возвращает &Tensor
107 Возвращает nullptr
```

<a id="sym-284866"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::TensorInfoData::TensorInfoData

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 120 · function

```
UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::TensorInfoData::TensorInfoData()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-284867"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::TensorInfoData::Make

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 122 · function

```
TensorInfoData UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::TensorInfoData::Make(const void * Data,size_t DataSize,uint32 ElementSize,uint32 ElementStride)
```

AST · строки 122–136

```
124 Вызывает check(Data)
125 Вызывает check(ElementStride > 0)
126 Вызывает check(DataSize % ElementStride == 0)
127 Вызывает check(ElementSize <= ElementStride)
129 Объявляет — TensorInfoData Result = TensorInfoData();
130 Записывает в Result.Data значение reinterpret_cast<const uint8 *>(Data)
131 Записывает в Result.DataSize значение DataSize
132 Записывает в Result.ElementSize значение ElementSize
133 Записывает в Result.ElementStride значение ElementStride
135 Возвращает Result
```

<a id="sym-284868"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::TensorInfoData::GetArrayView

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 138 · function

```
TConstArrayView<uint8> UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::TensorInfoData::GetArrayView()
```

AST · строки 138–159

```
140 Если (ElementStride > ElementSize)
142   Если (PackedData.IsEmpty())
144     Вызывает PackedData.Reset(DataSize / ElementStride * ElementSize)
145     Цикл — for (uint64 DataIndex = 0; DataIndex < DataSize; DataIndex += ElementStride)
147       Цикл — for (uint64 Offset = 0; Offset < ElementSize; ++Offset)
149         Вызывает PackedData.Add(Data[DataIndex + Offset])
153   Возвращает MakeArrayView(PackedData)
155 Иначе
157   Возвращает MakeArrayView(Data, DataSize)
```

<a id="sym-284869"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetTensorInfoFromONNXInitializer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 162 · function

```
bool UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetTensorInfoFromONNXInitializer(const onnx::TensorProto & Tensor,TArray<int32> & Shape,ENNETensorDataType & DataType,TensorInfoData & OutData)
```

AST · строки 162–236

```
164 Записывает в DataType значение GetNNETensorTypeFromONNX(Tensor.data_type())
166 Вызывает Shape.Reset(0)
167 Цикл — for (int32 i = 0; i < Tensor.dims_size(); ++i)
169   Вызывает Shape.Add(static_cast<int32>(Tensor.dims(i)))
172 Объявляет — const uint32 ElementSize = UE::NNE::GetTensorDataTypeSizeInBytes(DataType);
173 Объявляет — const void *Data = nullptr;
174 Объявляет — size_t DataSize = 0;
175 Объявляет — uint32 ElementStride;
177 Если (Tensor.has_raw_data())
179   Объявляет — const std::string& RawData = Tensor.raw_data();
180   Записывает в Data значение RawData.c_str()
181   Записывает в DataSize значение RawData.size()
182   Записывает в ElementStride значение ElementSize
184 Иначе
184   Если (Tensor.double_data().size())
187     Записывает в Data значение Tensor.double_data().data()
188     Записывает в DataSize значение Tensor.double_data().size() * sizeof(double)
189     Записывает в ElementStride значение sizeof(double)
191   Иначе
191     Если (Tensor.external_data().size())
193       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "External data not supported.")
194       Возвращает false
196     Иначе
196       Если (Tensor.float_data().size())
199         Записывает в Data значение Tensor.float_data().data()
200         Записывает в DataSize значение Tensor.float_data().size() * sizeof(float)
201         Записывает в ElementStride значение sizeof(float)
203       Иначе
203         Если (Tensor.int32_data().size())
207           Если (DataType != ENNETensorDataType::Int32 && DataType != ENNETensorDataType::Half)
210             Возвращает false
212           Записывает в Data значение Tensor.int32_data().data()
213           Записывает в DataSize значение Tensor.int32_data().size() * sizeof(int32)
214           Записывает в ElementStride значение sizeof(int32)
216         Иначе
216           Если (Tensor.uint64_data().size())
219             Записывает в Data значение Tensor.uint64_data().data()
220             Записывает в DataSize значение Tensor.uint64_data().size() * sizeof(uint64)
221             Записывает в ElementStride значение sizeof(uint64)
223           Иначе
223             Если (Tensor.int64_data().size())
226               Записывает в Data значение Tensor.int64_data().data()
227               Записывает в DataSize значение Tensor.int64_data().size() * sizeof(int64)
228               Записывает в ElementStride значение sizeof(int64)
230             Иначе
232               Возвращает false
234 Записывает в OutData значение TensorInfoData::Make(Data, DataSize, ElementSize, ElementStride)
235 Возвращает true
```

<a id="sym-284870"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetTensorInfoFromONNXValueInfo

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 238 · function

```
void UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetTensorInfoFromONNXValueInfo(const onnx::ValueInfoProto & Tensor,TArray<int32> & Shape,ENNETensorDataType & DataType)
```

AST · строки 238–250

```
240 Объявляет — const onnx::TypeProto& Type = Tensor.type();
241 Объявляет — const onnx::TypeProto_Tensor& TensorType = Type.tensor_type();
242 Объявляет — const onnx::TensorShapeProto& TensorShape = TensorType.shape();
243 Записывает в DataType значение GetNNETensorTypeFromONNX(TensorType.elem_type())
245 Вызывает Shape.Reset(0)
246 Перебор — for (const onnx::TensorShapeProto_Dimension& Dim : TensorShape.dim())
248   Вызывает Shape.Add(static_cast<int32>(Dim.dim_value()))
```

<a id="sym-284871"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetAttributeTensorFromONNXInitializer

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 252 · function

```
bool UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::GetAttributeTensorFromONNXInitializer(const onnx::TensorProto & InTensor,NNERuntimeRDGData::Internal::FAttributeTensor & OutTensor)
```

AST · строки 252–292

```
254 Объявляет — using NNE::FTensorShape;
255 Объявляет — using NNERuntimeRDGData::Internal::FAttributeTensor;
257 Объявляет — ENNETensorDataType DataType = ENNETensorDataType::None;
258 Объявляет — TArray<int32> Shape;
259 Объявляет — TensorInfoData Data;
261 Если (!GetTensorInfoFromONNXInitializer(InTensor, Shape, DataType, Data))
263   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Tensor data could not be loaded")
264   Возвращает false
266 Если (Shape.Num() > FTensorShape::MaxRank)
268   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Tensor shape of rank %i exceeds MaxRank %i", Shape.Num(), FTensorShape::MaxRank)
269   Возвращает false
271 Объявляет — TArray<uint32, TInlineAllocator<FTensorShape::MaxRank>> UIntShape;
272 Перебор — for (int32 value : Shape)
274   Если (value < 0)
276     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Tensor shape has negative value")
277     Возвращает false
279   Вызывает UIntShape.Add(value)
281 Объявляет — const FTensorShape TensorShape = FTensorShape::Make(UIntShape);
282 Объявляет — TConstArrayView<uint8> DataView = Data.GetArrayView();
283 Объявляет — uint32 ExpectedDataSize = TensorShape.Volume() * UE::NNE::GetTensorDataTypeSizeInBytes(DataType);
284 Если (ExpectedDataSize != DataView.NumBytes())
286   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Tensor data size %zu doesn't match expected data size %i", DataView.NumBytes(), ExpectedDataSize)
288   Возвращает false
290 Записывает в OutTensor значение FAttributeTensor::Make(TensorShape, DataType, DataView)
291 Возвращает true
```

<a id="sym-284872"></a>

## UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::BuildNNEFormatFromONNX

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 294 · function

```
bool UE::NNERuntimeRDGUtils::Private::ModelOptimizerNNEHelper::BuildNNEFormatFromONNX(TArray<uint8> & ONNXData,TArray<uint8> & NNEData)
```

AST · строки 294–557

```
296 Объявляет — TUniquePtr<IModelBuilder> Builder = CreateNNEModelBuilder();
298 Объявляет — onnx::ModelProto ModelProto;
299 Объявляет — const bool result = ModelProto.ParseFromArray(ONNXData.GetData(), ONNXData.Num());
300 Если (!result)
302   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Could not parse the input model as a ModelProto.")
303   Возвращает false
306 Если (ModelProto.opset_import_size() < 1)
308   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Could not read opset version from ONNX.")
309   Возвращает false
313 Вызывает onnx::shape_inference::InferShapes(ModelProto)
315 Объявляет — const onnx::GraphProto& Graph = ModelProto.graph();
317 Вызывает Builder->Begin(ANSI_TO_TCHAR(Graph.name().c_str()))
320 Перебор — for (const onnx::ValueInfoProto& Input : Graph.input())
324   Если (GetInitializerFromGraphProto(Graph, Input.name()) != nullptr)
326     Переходит к следующей итерации — continue;
329   Объявляет — ENNETensorDataType DataType;
330   Объявляет — TArray<int32> Shape;
331   Вызывает GetTensorInfoFromONNXValueInfo(Input, Shape, DataType)
332   Объявляет — IModelBuilder::FHTensor Tensor = Builder->AddTensor(ANSI_TO_TCHAR(Input.name().c_str()), DataType, Shape);
334   Вызывает Builder->AddInput(Tensor)
338 Перебор — for (const onnx::ValueInfoProto& Output : Graph.output())
340   Объявляет — ENNETensorDataType DataType;
341   Объявляет — TArray<int32> Shape;
342   Вызывает GetTensorInfoFromONNXValueInfo(Output, Shape, DataType)
343   Объявляет — IModelBuilder::FHTensor Tensor = Builder->AddTensor(ANSI_TO_TCHAR(Output.name().c_str()), DataType, Shape);
345   Вызывает Builder->AddOutput(Tensor)
347   Объявляет — const onnx::TensorProto* Initializer = GetInitializerFromGraphProto(Graph, Output.name());
348   Если (Initializer)
350     Объявляет — ENNETensorDataType InitializerDataType;
351     Объявляет — TArray<int32> InitializerShape;
352     Объявляет — TensorInfoData Data;
354     Если (!GetTensorInfoFromONNXInitializer(*Initializer, InitializerShape, InitializerDataType, Data))
356       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Tensor data could not be loaded for weights of output node '%ls'", ANSI_TO_TCHAR(Output.name().c_str()))
357       Возвращает false
360     Если (DataType != InitializerDataType)
362       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Initializer type does not match output type for output tensor %ls.", ANSI_TO_TCHAR(Output.name().c_str()))
363       Возвращает false
367     Если (Shape != InitializerShape)
369       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Initializer shape does not match output shape for output tensor %ls.", ANSI_TO_TCHAR(Output.name().c_str()))
370       Возвращает false
373     Объявляет — TConstArrayView<uint8> DataView = Data.GetArrayView();
374     Объявляет — IModelBuilder::FHTensor TensorInitializer = Builder->AddConstantTensor(FString(ANSI_TO_TCHAR(Output.name().c_str())) + TEXT("_NNEInitializer"), DataType, Shape, DataView.GetData(), DataView.NumBytes());
377     Объявляет — const FString IdentityOpType = TEXT("Identity");
378     Объявляет — TOptional<uint32> OpVersion = GetOpVersionFromOpsetVersion(IdentityOpType, (int) ModelProto.opset_import(0).version());
379     Если (!OpVersion.IsSet())
381       Возвращает false
383     Объявляет — IModelBuilder::FHOperator Op = Builder->AddOperator(IdentityOpType, OnnxDomainName, *OpVersion);
384     Вызывает Builder->AddOperatorInput(Op, TensorInitializer)
385     Вызывает Builder->AddOperatorOutput(Op, Tensor)
391 Перебор — for (const onnx::NodeProto& Node : Graph.node())
393   Объявляет — const std::string& OnnxOpType = Node.op_type();
394   Объявляет — FString NNEOpType(StringCast<TCHAR>(OnnxOpType.c_str()));
395   Объявляет — const std::string& OnnxOpName = Node.name();
396   Объявляет — FString NNEOpName(StringCast<TCHAR>(OnnxOpName.c_str()));
397   Объявляет — TOptional<uint32> OpVersion = GetOpVersionFromOpsetVersion(NNEOpType, (int) ModelProto.opset_import(0).version());
398   Если (!OpVersion.IsSet())
400     Возвращает false
402   Объявляет — IModelBuilder::FHOperator Op = Builder->AddOperator(NNEOpType, OnnxDomainName, *OpVersion, NNEOpName);
404   Перебор — for (const onnx::AttributeProto& Attribute : Node.attribute())
406     Объявляет — FString AttributeName = ANSI_TO_TCHAR(Attribute.name().c_str());
408     Если (Attribute.type() == onnx::AttributeProto::FLOAT)
410       Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(Attribute.f()))
412     Иначе
412       Если (Attribute.type() == onnx::AttributeProto::INT)
414         Объявляет — int32 NNEAttributeValue = ConvertInt32AttributeValueFromONNX((int32)Attribute.i(), AttributeName, NNEOpType);
415         Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(NNEAttributeValue))
417       Иначе
417         Если (Attribute.type() == onnx::AttributeProto::INTS)
419           Объявляет — TArray<int32> Values;
420           Вызывает Values.Reserve(Attribute.ints_size())
421           Перебор — for (int64 Value64 : Attribute.ints())
423             Объявляет — int64 ValueClamped = FMath::Clamp<int64>(Value64, MIN_int32, MAX_int32);
424             Если (ValueClamped != Value64)
426               Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Display, "Overflow detected when converting to int32 attribute '%ls' in node '%ls'", *AttributeName, *NNEOpType)
429             Вызывает Values.Add((int32)ValueClamped)
432           Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(Values))
434         Иначе
434           Если (Attribute.type() == onnx::AttributeProto::STRING)
436             Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(FString(ANSI_TO_TCHAR(Attribute.s().c_str()))))
438           Иначе
438             Если (Attribute.type() == onnx::AttributeProto::STRINGS)
440               Объявляет — TArray<FString> Values;
441               Вызывает Values.Reserve(Attribute.strings_size())
442               Перебор — for (const std::string& Value : Attribute.strings())
444                 Вызывает Values.Add(FString(UTF8_TO_TCHAR(Value.c_str())))
447               Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(Values))
449             Иначе
449               Если (Attribute.type() == onnx::AttributeProto::FLOATS)
451                 Объявляет — TArray<float> Values;
452                 Вызывает Values.Reserve(Attribute.floats_size())
453                 Перебор — for (float Value : Attribute.floats())
455                   Вызывает Values.Add(Value)
458                 Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(Values))
460               Иначе
460                 Если (Attribute.type() == onnx::AttributeProto::TENSOR)
462                   Объявляет — using NNERuntimeRDGData::Internal::FAttributeTensor;
464                   Объявляет — FAttributeTensor Tensor;
465                   Если (!GetAttributeTensorFromONNXInitializer(Attribute.t(), Tensor))
467                     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Failed to get data from attribute %ls in operator %ls", *AttributeName, *NNEOpName)
468                     Возвращает false
470                   Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(Tensor))
472                 Иначе
472                   Если (Attribute.type() == onnx::AttributeProto::TENSORS)
474                     Объявляет — using NNERuntimeRDGData::Internal::FAttributeTensor;
476                     Объявляет — TArray<FAttributeTensor> Values;
478                     Объявляет — int TensorIndex = 0;
479                     Перебор — for (const onnx::TensorProto& Initializer : Attribute.tensors())
481                       Объявляет — FAttributeTensor Tensor;
482                       Если (!GetAttributeTensorFromONNXInitializer(Initializer, Tensor))
484                         Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Failed to get data from tensor at index %i of attribute %ls in operator %ls", TensorIndex, *AttributeName, *NNEOpName)
485                         Возвращает false
487                       Вызывает Values.Add(Tensor)
488                       Операция — TensorIndex++
490                     Вызывает Builder->AddOperatorAttribute(Op, AttributeName, FNNERuntimeRDGDataAttributeValue(Values))
492                   Иначе
495                     Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Unsupported attribute type for attribute '%ls' in node '%ls' of type '%ls'", *AttributeName, *NNEOpName, *NNEOpType)
499   Перебор — for (const std::string& TensorName : Node.input())
501     Объявляет — ENNETensorDataType DataType = ENNETensorDataType::None;
502     Объявляет — TArray<int32> Shape;
503     Объявляет — TensorInfoData Data;
505     Объявляет — IModelBuilder::FHTensor Tensor;
507     Объявляет — const onnx::TensorProto* Initializer = GetInitializerFromGraphProto(Graph, TensorName);
508     Если (Initializer)
510       Если (!GetTensorInfoFromONNXInitializer(*Initializer, Shape, DataType, Data))
512         Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Tensor data could not be loaded for weight '%ls' in node '%ls' of type '%ls'", ANSI_TO_TCHAR(TensorName.c_str()), *NNEOpName, *NNEOpType)
513         Возвращает false
515       Объявляет — TConstArrayView<uint8> DataView = Data.GetArrayView();
516       Записывает в Tensor значение Builder->AddConstantTensor(ANSI_TO_TCHAR(TensorName.c_str()), DataType, Shape, DataView.GetData(), DataView.NumBytes())
518     Иначе
518       Если (!TensorName.empty())
520         Объявляет — const onnx::ValueInfoProto* ValueInfoProto = GetValueInfoProtoFromGraphProto(Graph, TensorName);
521         Если (!ValueInfoProto)
523           Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Could not find Tensor ValueInfoProto or Initializer in graph for input '%ls' in node '%ls' of type '%ls'", ANSI_TO_TCHAR(TensorName.c_str()), *NNEOpName, *NNEOpType)
524           Возвращает false
527         Вызывает GetTensorInfoFromONNXValueInfo(*ValueInfoProto, Shape, DataType)
528         Записывает в Tensor значение Builder->AddTensor(ANSI_TO_TCHAR(TensorName.c_str()), DataType, Shape)
530       Иначе
532         Записывает в Tensor значение Builder->AddEmptyTensor()
535     Вызывает Builder->AddOperatorInput(Op, Tensor)
538   Перебор — for (const std::string& TensorName : Node.output())
540     Объявляет — const onnx::ValueInfoProto* ValueInfoProto = GetValueInfoProtoFromGraphProto(Graph, TensorName);
541     Если (!ValueInfoProto)
543       Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Error, "Could not find Tensor ValueInfoProto in graph for output '%ls' in node '%ls' of type '%ls'", ANSI_TO_TCHAR(TensorName.c_str()), *NNEOpName, *NNEOpType)
544       Возвращает false
546     Объявляет — ENNETensorDataType DataType;
547     Объявляет — TArray<int32> Shape;
548     Вызывает GetTensorInfoFromONNXValueInfo(*ValueInfoProto, Shape, DataType)
550     Объявляет — IModelBuilder::FHTensor Tensor = Builder->AddTensor(ANSI_TO_TCHAR(TensorName.c_str()), DataType, Shape);
552     Вызывает Builder->AddOperatorOutput(Op, Tensor)
556 Возвращает Builder->End(NNEData)
```

<a id="sym-284873"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToNNERT::Optimize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.cpp, строка 561 · function

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToNNERT::Optimize(TConstArrayView<uint8> InputModel,TArray<uint8> & OptimizedModel)
```

AST · строки 561–581

```
563 Вызывает OptimizedModel.Reset()
565 Объявляет — TArray<uint8> OptimizedONNXModel;
566 Объявляет — FModelOptimizerONNXToONNX ModelOptimizerONNXToONNX;
568 Если (!ModelOptimizerONNXToONNX.Optimize(InputModel, OptimizedONNXModel))
570   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Error while optimizing the ONNX model before convertion to NNERT format.")
571   Возвращает false
574 Если (!ModelOptimizerNNEHelper::BuildNNEFormatFromONNX(OptimizedONNXModel, OptimizedModel))
576   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Error while building NNERT Model from ONNX.")
577   Возвращает false
580 Возвращает ApplyAllPassesAndValidations(OptimizedModel)
```

<a id="sym-284874"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToNNERT::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.h, строка 13 · function

```
FString UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToNNERT::GetName() const
```

Возвращает результат TEXT с аргументами "NNEModelOptimizerFromONNXToNNERuntimeRDGHlsl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TEXT("NNEModelOptimizerFromONNXToNNERuntimeRDGHlsl")
```

<a id="sym-284875"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToNNERT::Optimize

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerNNE.h, строка 18 · prototype

```
bool UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToNNERT::Optimize(TConstArrayView<uint8> InputModel,TArray<uint8> & OutModel)
```

[Разбор связанной реализации](symbols-0285.md#sym-284873)

<a id="sym-284876"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::FOnnxRuntimeModelOptimizerPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 24 · function

```
UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::FOnnxRuntimeModelOptimizerPass()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-284877"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 28 · function

```
FString UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::GetName() const
```

Возвращает результат TEXT с аргументами "Onnx runtime model optimization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TEXT("Onnx runtime model optimization")
```

<a id="sym-284878"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::ApplyPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 33 · function

```
bool UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::ApplyPass(TArray<uint8> & ModelData) const
```

AST · строки 33–91

```
35 Объявляет — onnx::ModelProto ModelProto;
36 Объявляет — const bool result = ModelProto.ParseFromArray(ModelData.GetData(), ModelData.Num());
37 Если (!result)
39   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls could not parse the input model as a ModelProto.", *(GetName()))
40   Возвращает false
43 Объявляет — static const auto CVarHlslModelOptimization = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("nne.hlsl.ModelOptimization"));
44 Если (CVarHlslModelOptimization && CVarHlslModelOptimization->GetValueOnAnyThread() == 0)
46   Возвращает true
52 Если (HasFP16Tensor(ModelProto))
54   Возвращает true
57 Объявляет — FString ProjIntermediateDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
58 Объявляет — FString ModelToOptimizePath = FPaths::CreateTempFilename(*ProjIntermediateDir, TEXT("ORTOptimizerPass_ToOptimize"), TEXT(".onnx"));
59 Объявляет — FString ModelOptimizedPath = FPaths::CreateTempFilename(*ProjIntermediateDir, TEXT("ORTOptimizerPass_Optimized"), TEXT(".onnx"));
63 Объявляет — GraphOptimizationLevel OptimizationLevel = ORT_ENABLE_BASIC;
64 Вызывает FFileHelper::SaveArrayToFile(ModelData, *ModelToOptimizePath)
66 Объявляет — Ort::ThreadingOptions ThreadingOptions;
67 Вызывает ThreadingOptions.SetGlobalIntraOpNumThreads(1)
68 Вызывает ThreadingOptions.SetGlobalInterOpNumThreads(1)
70 Объявляет — Ort::Env Env(ThreadingOptions);
72 Объявляет — Ort::SessionOptions SessionOptions;
73 Вызывает SessionOptions.DisablePerSessionThreads()
74 Вызывает SessionOptions.SetGraphOptimizationLevel(OptimizationLevel)
75 Ветка препроцессора — #if PLATFORM_WINDOWS
76   Вызывает SessionOptions.SetOptimizedModelFilePath(*ModelOptimizedPath)
78   Объявляет — Ort::Session Session(Env, *ModelToOptimizePath, SessionOptions);
79   Ветка препроцессора — #else
80     Вызывает SessionOptions.SetOptimizedModelFilePath(TCHAR_TO_ANSI(*ModelOptimizedPath))
82     Объявляет — Ort::Session Session(Env, TCHAR_TO_ANSI(*ModelToOptimizePath), SessionOptions);
85 Вызывает FFileHelper::LoadFileToArray(ModelData, *ModelOptimizedPath)
87 Вызывает IFileManager::Get().Delete(*ModelToOptimizePath)
88 Вызывает IFileManager::Get().Delete(*ModelOptimizedPath)
90 Возвращает true
```

<a id="sym-284879"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::HasFP16Tensor

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 93 · function

```
bool UE::NNERuntimeRDGUtils::Private::FOnnxRuntimeModelOptimizerPass::HasFP16Tensor(const onnx::ModelProto & Model) const
```

AST · строки 93–130

```
95 Объявляет — const onnx::GraphProto& Graph = Model.graph();
96 Перебор — for (const onnx::TensorProto& Tensor : Graph.initializer())
98   Если (Tensor.data_type() == ONNXTensorElementDataType::ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16)
100     Возвращает true
104 Перебор — for (onnx::ValueInfoList Tensors : {Graph.input(), Graph.output()})
106   Перебор — for (const onnx::ValueInfoProto& Tensor : Tensors)
108     Если (!Tensor.has_type())
110       Переходит к следующей итерации — continue;
112     Объявляет — const onnx::TypeProto Type = Tensor.type();
113     Если (!Type.has_tensor_type())
115       Переходит к следующей итерации — continue;
117     Объявляет — const onnx::TypeProto_Tensor TensorType = Type.tensor_type();
118     Если (!TensorType.has_elem_type())
120       Переходит к следующей итерации — continue;
122     Если (TensorType.elem_type() == ONNXTensorElementDataType::ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16)
124       Возвращает true
129 Возвращает false
```

<a id="sym-284880"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxDomainCleanupModelOptimizerPass::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 137 · function

```
FString UE::NNERuntimeRDGUtils::Private::FOnnxDomainCleanupModelOptimizerPass::GetName() const
```

Возвращает результат TEXT с аргументами "Onnx domain cleanup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает TEXT("Onnx domain cleanup")
```

<a id="sym-284881"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxDomainCleanupModelOptimizerPass::ApplyPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 142 · function

```
bool UE::NNERuntimeRDGUtils::Private::FOnnxDomainCleanupModelOptimizerPass::ApplyPass(TArray<uint8> & ModelData) const
```

AST · строки 142–182

```
144 Объявляет — onnx::ModelProto ModelProto;
145 Объявляет — const bool result = ModelProto.ParseFromArray(ModelData.GetData(), ModelData.Num());
146 Если (!result)
148   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls could not parse the input model as a ModelProto.", *(GetName()))
149   Возвращает false
152 Объявляет — TArray<FString> UsedDomains;
153 Объявляет — const onnx::GraphProto& graph = ModelProto.graph();
154 Перебор — for (const onnx::NodeProto& node : graph.node())
156   Объявляет — const char* DomainPtr = node.domain().c_str();
157   Объявляет — FString Domain = DomainPtr;
158   Вызывает UsedDomains.AddUnique(Domain)
161 Объявляет — google::protobuf::RepeatedPtrField<onnx::OperatorSetIdProto> UsedOperatorSet;
162 Перебор — for (const onnx::OperatorSetIdProto& OpSet : ModelProto.opset_import())
164   Объявляет — const char* DomainPtr = OpSet.domain().c_str();
165   Объявляет — FString Domain = DomainPtr;
166   Объявляет — bool IsUsed = UsedDomains.Contains(Domain);
169   Если (IsUsed || UsedDomains.IsEmpty())
171     Вызывает UsedOperatorSet.Add()->CopyFrom(OpSet)
175 Вызывает ModelProto.mutable_opset_import()->Clear()
176 Вызывает ModelProto.mutable_opset_import()->Add(UsedOperatorSet.cbegin(), UsedOperatorSet.cend())
178 Вызывает ModelData.SetNumUninitialized(ModelProto.ByteSizeLong())
179 Вызывает ModelProto.SerializeToArray(ModelData.GetData(), ModelData.Num())
181 Возвращает true
```

<a id="sym-284882"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxShapeInferenceModelOptimizerPass::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 189 · function

```
FString UE::NNERuntimeRDGUtils::Private::FOnnxShapeInferenceModelOptimizerPass::GetName() const
```

Возвращает результат TEXT с аргументами "Onnx shape inference". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает TEXT("Onnx shape inference")
```

<a id="sym-284883"></a>

## UE::NNERuntimeRDGUtils::Private::FOnnxShapeInferenceModelOptimizerPass::ApplyPass

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 194 · function

```
bool UE::NNERuntimeRDGUtils::Private::FOnnxShapeInferenceModelOptimizerPass::ApplyPass(TArray<uint8> & ModelData) const
```

AST · строки 194–224

```
196 Объявляет — onnx::ModelProto ModelProto;
197 Объявляет — const bool result = ModelProto.ParseFromArray(ModelData.GetData(), ModelData.Num());
198 Если (!result)
200   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "%ls could not parse the input model as a ModelProto.", *(GetName()))
201   Возвращает false
204 Ветка препроцессора — #ifdef ONNX_NO_EXCEPTIONS
205   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "ONNX Shape inference can't be run as exception are disabled.")
206   Возвращает true
207   Ветка препроцессора — #else
209     Объявляет — static onnx::OpSchemaRegistry* OnnxSchemaRegistry = onnx::OpSchemaRegistry::Instance();
211     Защищённый блок — try
213       Вызывает onnx::shape_inference::InferShapes(ModelProto, OnnxSchemaRegistry)
215       Обработчик исключения — catch (onnx::InferenceError& e)
217         Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Warning, "Shape inference failed with : %ls.", ANSI_TO_TCHAR(e.what()))
221 Вызывает ModelProto.SerializeToArray(ModelData.GetData(), ModelData.Num())
223 Возвращает true
```

<a id="sym-284884"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToONNX::FModelOptimizerONNXToONNX

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.cpp, строка 228 · function

```
UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToONNX::FModelOptimizerONNXToONNX()
```

AST · строки 228–234

```
230 Вызывает AddOptimizationPass(MakeShared<FOnnxRuntimeModelOptimizerPass>())
231 Вызывает AddOptimizationPass(MakeShared<FOnnxDomainCleanupModelOptimizerPass>())
232 Вызывает AddOptimizationPass(MakeShared<FOnnxShapeInferenceModelOptimizerPass>())
233 Вызывает AddValidator(MakeShared<FModelValidatorONNX>())
```

<a id="sym-284885"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToONNX::FModelOptimizerONNXToONNX

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.h, строка 13 · prototype

```
UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToONNX::FModelOptimizerONNXToONNX()
```

[Разбор связанной реализации](symbols-0285.md#sym-284884)

<a id="sym-284886"></a>

## UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToONNX::GetName

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModelOptimizerONNX.h, строка 15 · function

```
FString UE::NNERuntimeRDGUtils::Private::FModelOptimizerONNXToONNX::GetName() const
```

Возвращает результат TEXT с аргументами "NNEModelOptimizerFromONNXToONNX". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("NNEModelOptimizerFromONNXToONNX")
```

<a id="sym-284887"></a>

## FNNERuntimeRDGUtilsModule::StartupModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModule.cpp, строка 13 · function

```
void FNNERuntimeRDGUtilsModule::StartupModule()
```

AST · строки 13–33

```
15 Объявляет — const FString PluginDir = IPluginManager::Get().FindPlugin("NNERuntimeRDG")->GetBaseDir();
16 Объявляет — const FString OrtSharedLibPath = FPaths::Combine(PluginDir, TEXT(UE_STRINGIZE(ONNXRUNTIME_SHAREDLIB_PATH)));
18 Записывает в OrtDllHandle значение FPlatformProcess::GetDllHandle(*OrtSharedLibPath)
19 Если (!OrtDllHandle)
21   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Fatal, "Failed to load ONNX Runtime shared library!")
22   Завершает вызов без значения
25 Объявляет — TUniquePtr<UE::NNEOnnxruntime::OrtApiFunctions> OrtApiFunctions = UE::NNEOnnxruntime::LoadApiFunctions(OrtDllHandle);
26 Если (!OrtApiFunctions.IsValid())
28   Вызывает UE_LOGF(LogNNERuntimeRDGHlsl, Fatal, "Failed to load ONNX Runtime shared library functions!")
29   Завершает вызов без значения
32 Вызывает Ort::InitApi(OrtApiFunctions->OrtGetApiBase()->GetApi(ORT_API_VERSION))
```

<a id="sym-284888"></a>

## FNNERuntimeRDGUtilsModule::ShutdownModule

Plugins/Experimental/NNERuntimeRDG/Source/NNERuntimeRDGUtils/Private/NNERuntimeRDGUtilsModule.cpp, строка 35 · function

```
void FNNERuntimeRDGUtilsModule::ShutdownModule()
```

AST · строки 35–41

```
37 Если (OrtDllHandle)
39   Вызывает FPlatformProcess::FreeDllHandle(OrtDllHandle)
```

<a id="sym-284889"></a>

## ONNX_NAMESPACE::checker::ValidationError::what

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 22 · function

```
const char * ONNX_NAMESPACE::checker::ValidationError::what() const
```

AST · строки 22–27

```
23 Если (!expanded_message_.empty())
24   Возвращает expanded_message_.c_str()
26 Возвращает std::runtime_error::what()
```

<a id="sym-284890"></a>

## ONNX_NAMESPACE::checker::ValidationError::AppendContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 28 · function

```
void ONNX_NAMESPACE::checker::ValidationError::AppendContext(const std::string & context)
```

AST · строки 28–30

```
29 Записывает в expanded_message_ значение ONNX_NAMESPACE::MakeString(std::runtime_error::what(), "\n\n==> Context: ", context)
```

<a id="sym-284891"></a>

## ONNX_NAMESPACE::checker::CheckerContext::get_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 41 · function

```
int ONNX_NAMESPACE::checker::CheckerContext::get_ir_version() const
```

AST · строки 41–43

```
42 Возвращает ir_version_
```

<a id="sym-284892"></a>

## ONNX_NAMESPACE::checker::CheckerContext::set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 44 · function

```
void ONNX_NAMESPACE::checker::CheckerContext::set_ir_version(int v)
```

Выполняет присваивание ir_version_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–46

```
45 Записывает в ir_version_ значение v
```

<a id="sym-284893"></a>

## ONNX_NAMESPACE::checker::CheckerContext::get_opset_imports

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 47 · function

```
const std::unordered_map<std::string,int> & ONNX_NAMESPACE::checker::CheckerContext::get_opset_imports() const
```

Границы Ctags · строки 47–49

```
48 Возвращает opset_imports_
```

<a id="sym-284894"></a>

## ONNX_NAMESPACE::checker::CheckerContext::set_opset_imports

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 50 · function

```
void ONNX_NAMESPACE::checker::CheckerContext::set_opset_imports(std::unordered_map<std::string,int> imps)
```

AST · строки 50–52

```
51 Записывает в opset_imports_ значение std::move(imps)
```

<a id="sym-284895"></a>

## ONNX_NAMESPACE::checker::CheckerContext::is_main_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 53 · function

```
bool ONNX_NAMESPACE::checker::CheckerContext::is_main_graph() const
```

AST · строки 53–55

```
54 Возвращает is_main_graph_
```

<a id="sym-284896"></a>

## ONNX_NAMESPACE::checker::CheckerContext::set_is_main_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 56 · function

```
void ONNX_NAMESPACE::checker::CheckerContext::set_is_main_graph(bool is_main_graph)
```

Выполняет присваивание is_main_graph_ из is_main_graph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–58

```
57 Записывает в is_main_graph_ значение is_main_graph
```

<a id="sym-284897"></a>

## ONNX_NAMESPACE::checker::CheckerContext::set_schema_registry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 60 · function

```
void ONNX_NAMESPACE::checker::CheckerContext::set_schema_registry(const ISchemaRegistry * schema_registry)
```

Выполняет присваивание schema_registry_ из schema_registry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–62

```
61 Записывает в schema_registry_ значение schema_registry
```

<a id="sym-284898"></a>

## ONNX_NAMESPACE::checker::CheckerContext::get_schema_registry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 64 · function

```
const ISchemaRegistry * ONNX_NAMESPACE::checker::CheckerContext::get_schema_registry() const
```

AST · строки 64–66

```
65 Возвращает schema_registry_
```

<a id="sym-284899"></a>

## ONNX_NAMESPACE::checker::CheckerContext::set_model_dir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 68 · function

```
void ONNX_NAMESPACE::checker::CheckerContext::set_model_dir(const std::string & model_dir)
```

Выполняет присваивание model_dir_ из model_dir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–70

```
69 Записывает в model_dir_ значение model_dir
```

<a id="sym-284900"></a>

## ONNX_NAMESPACE::checker::CheckerContext::get_model_dir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 72 · function

```
std::string ONNX_NAMESPACE::checker::CheckerContext::get_model_dir() const
```

AST · строки 72–74

```
73 Возвращает model_dir_
```

<a id="sym-284901"></a>

## ONNX_NAMESPACE::checker::CheckerContext::CheckerContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 76 · function

```
ONNX_NAMESPACE::checker::CheckerContext::CheckerContext()
```

AST · строки 76–76

```
76 Инициализирует — : ir_version_(-1)
76 Пустое тело функции.
```

<a id="sym-284902"></a>

## ONNX_NAMESPACE::checker::LexicalScopeContext::LexicalScopeContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 88 · prototype

```
ONNX_NAMESPACE::checker::LexicalScopeContext::LexicalScopeContext()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284903"></a>

## ONNX_NAMESPACE::checker::LexicalScopeContext::LexicalScopeContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 96 · function

```
ONNX_NAMESPACE::checker::LexicalScopeContext::LexicalScopeContext(const LexicalScopeContext & parent_context)
```

AST · строки 96–96

```
96 Инициализирует — : parent_context_{&parent_context}
96 Пустое тело функции.
```

<a id="sym-284904"></a>

## ONNX_NAMESPACE::checker::LexicalScopeContext::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 97 · function

```
LexicalScopeContext & ONNX_NAMESPACE::checker::LexicalScopeContext::operator =(const LexicalScopeContext & parent_context)
```

Границы Ctags · строки 97–100

```
98 Записывает в parent_context_ значение &parent_context
99 Возвращает *this
```

<a id="sym-284905"></a>

## ONNX_NAMESPACE::checker::LexicalScopeContext::add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 102 · function

```
void ONNX_NAMESPACE::checker::LexicalScopeContext::add(const std::string & name)
```

Передаёт управление output_names.insert с аргументами name. Сам вызов записан как отдельная инструкция.

AST · строки 102–104

```
103 Вызывает output_names.insert(name)
```

<a id="sym-284906"></a>

## ONNX_NAMESPACE::checker::LexicalScopeContext::this_graph_has

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 106 · function

```
bool ONNX_NAMESPACE::checker::LexicalScopeContext::this_graph_has(const std::string & name) const
```

AST · строки 106–108

```
107 Возвращает output_names.find(name) != output_names.cend()
```

<a id="sym-284907"></a>

## ONNX_NAMESPACE::checker::LexicalScopeContext::this_or_ancestor_graph_has

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 110 · function

```
bool ONNX_NAMESPACE::checker::LexicalScopeContext::this_or_ancestor_graph_has(const std::string & name) const
```

AST · строки 110–112

```
111 Возвращает this_graph_has(name) || (parent_context_ && parent_context_->this_or_ancestor_graph_has(name))
```

<a id="sym-284908"></a>

## ONNX_NAMESPACE::checker::check_value_info

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 123 · prototype

```
void ONNX_NAMESPACE::checker::check_value_info(const ValueInfoProto & value_info,const CheckerContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284909"></a>

## ONNX_NAMESPACE::checker::check_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 124 · prototype

```
void ONNX_NAMESPACE::checker::check_tensor(const TensorProto & tensor,const CheckerContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284910"></a>

## ONNX_NAMESPACE::checker::check_sparse_tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 125 · prototype

```
void ONNX_NAMESPACE::checker::check_sparse_tensor(const SparseTensorProto & sparse_tensor,const CheckerContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284911"></a>

## ONNX_NAMESPACE::checker::check_sequence

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 126 · prototype

```
void ONNX_NAMESPACE::checker::check_sequence(const SequenceProto & sequence,const CheckerContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284912"></a>

## ONNX_NAMESPACE::checker::check_map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 127 · prototype

```
void ONNX_NAMESPACE::checker::check_map(const MapProto & map,const CheckerContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284913"></a>

## ONNX_NAMESPACE::checker::check_optional

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 128 · prototype

```
void ONNX_NAMESPACE::checker::check_optional(const OptionalProto & opt,const CheckerContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284914"></a>

## ONNX_NAMESPACE::checker::check_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 129 · prototype

```
void ONNX_NAMESPACE::checker::check_attribute(const AttributeProto & attr,const CheckerContext &,const LexicalScopeContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284915"></a>

## ONNX_NAMESPACE::checker::check_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 130 · prototype

```
void ONNX_NAMESPACE::checker::check_node(const NodeProto & node,const CheckerContext &,const LexicalScopeContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284916"></a>

## ONNX_NAMESPACE::checker::check_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 131 · prototype

```
void ONNX_NAMESPACE::checker::check_graph(const GraphProto & graph,const CheckerContext &,const LexicalScopeContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284917"></a>

## ONNX_NAMESPACE::checker::check_function

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 132 · prototype

```
void ONNX_NAMESPACE::checker::check_function(const FunctionProto & function,const CheckerContext &,const LexicalScopeContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284918"></a>

## ONNX_NAMESPACE::checker::check_opset_compatibility

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 137 · prototype

```
void ONNX_NAMESPACE::checker::check_opset_compatibility(const NodeProto & node,const CheckerContext & ctx,const std::unordered_map<std::string,int> & func_opset_imports,const std::unordered_map<std::string,int> & model_opset_imports)
```

Комментарий исходника

```
Check schema compatibility for 2 opset versions for a given node.
Checks whether the schema for 2 versions is same, this is true when the opschema
does not change between versions.
```

<a id="sym-284919"></a>

## ONNX_NAMESPACE::checker::check_model_local_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 144 · prototype

```
void ONNX_NAMESPACE::checker::check_model_local_functions(const ModelProto & model,const CheckerContext & ctx,const LexicalScopeContext & parent_lex)
```

Комментарий исходника

```
Checks all model local functions present in ModelProto
```

<a id="sym-284920"></a>

## ONNX_NAMESPACE::checker::check_model

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 149 · prototype

```
void ONNX_NAMESPACE::checker::check_model(const ModelProto & model,bool full_check=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-284921"></a>

## ONNX_NAMESPACE::checker::check_model

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 150 · prototype

```
void ONNX_NAMESPACE::checker::check_model(const std::string & model_path,bool full_check=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-284922"></a>

## ONNX_NAMESPACE::checker::check_is_experimental_op

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/checker.h, строка 152 · prototype

```
bool ONNX_NAMESPACE::checker::check_is_experimental_op(const NodeProto & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-284923"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 61 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef()
```

AST · строки 61–61

```
61 Инициализирует — : Data(nullptr), Length(0)
61 Пустое тело функции.
```

<a id="sym-284924"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 64 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const T & OneElt)
```

AST · строки 64–64

```
64 Инициализирует — : Data(&OneElt), Length(1)
64 Пустое тело функции.
```

<a id="sym-284925"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 67 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const T * data,size_t length)
```

AST · строки 67–67

```
67 Инициализирует — : Data(data), Length(length)
67 Пустое тело функции.
```

<a id="sym-284926"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 70 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const T * begin,const T * end)
```

AST · строки 70–70

```
70 Инициализирует — : Data(begin), Length(end - begin)
70 Пустое тело функции.
```

<a id="sym-284927"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 74 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const std::vector<T,A> & Vec)
```

AST · строки 74–74

```
74 Инициализирует — : Data(Vec.data()), Length(Vec.size())
74 Пустое тело функции.
```

<a id="sym-284928"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 78 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const std::array<T,N> & Arr)
```

AST · строки 78–78

```
78 Инициализирует — : Data(Arr.data()), Length(N)
78 Пустое тело функции.
```

<a id="sym-284929"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 82 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const T (& Arr)[N])
```

AST · строки 82–82

```
82 Инициализирует — : Data(Arr), Length(N)
82 Пустое тело функции.
```

<a id="sym-284930"></a>

## ONNX_NAMESPACE::ArrayRef::ArrayRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 85 · function

```
ONNX_NAMESPACE::ArrayRef::ArrayRef(const std::initializer_list<T> & Vec)
```

AST · строки 85–86

```
86 Инициализирует — : Data(Vec.begin() == Vec.end() ? (T*)nullptr : Vec.begin()), Length(Vec.size())
86 Пустое тело функции.
```

<a id="sym-284931"></a>

## ONNX_NAMESPACE::ArrayRef::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 92 · function

```
iterator ONNX_NAMESPACE::ArrayRef::begin() const
```

AST · строки 92–94

```
93 Возвращает Data
```

<a id="sym-284932"></a>

## ONNX_NAMESPACE::ArrayRef::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 95 · function

```
iterator ONNX_NAMESPACE::ArrayRef::end() const
```

AST · строки 95–97

```
96 Возвращает Data + Length
```

<a id="sym-284933"></a>

## ONNX_NAMESPACE::ArrayRef::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 99 · function

```
reverse_iterator ONNX_NAMESPACE::ArrayRef::rbegin() const
```

AST · строки 99–101

```
100 Возвращает reverse_iterator(end())
```

<a id="sym-284934"></a>

## ONNX_NAMESPACE::ArrayRef::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 102 · function

```
reverse_iterator ONNX_NAMESPACE::ArrayRef::rend() const
```

AST · строки 102–104

```
103 Возвращает reverse_iterator(begin())
```

<a id="sym-284935"></a>

## ONNX_NAMESPACE::ArrayRef::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 107 · function

```
bool ONNX_NAMESPACE::ArrayRef::empty() const
```

Результат определяет оператор == для левого операнда Length и правого операнда 0.

AST · строки 107–109

```
108 Возвращает Length == 0
```

<a id="sym-284936"></a>

## ONNX_NAMESPACE::ArrayRef::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 111 · function

```
const T * ONNX_NAMESPACE::ArrayRef::data() const
```

AST · строки 111–113

```
112 Возвращает Data
```

<a id="sym-284937"></a>

## ONNX_NAMESPACE::ArrayRef::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 116 · function

```
size_t ONNX_NAMESPACE::ArrayRef::size() const
```

AST · строки 116–118

```
117 Возвращает Length
```

<a id="sym-284938"></a>

## ONNX_NAMESPACE::ArrayRef::front

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 121 · function

```
const T & ONNX_NAMESPACE::ArrayRef::front() const
```

Границы Ctags · строки 121–124

```
122 Вызывает assert(!empty())
123 Возвращает Data[0]
```

<a id="sym-284939"></a>

## ONNX_NAMESPACE::ArrayRef::back

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 127 · function

```
const T & ONNX_NAMESPACE::ArrayRef::back() const
```

Границы Ctags · строки 127–130

```
128 Вызывает assert(!empty())
129 Возвращает Data[Length - 1]
```

<a id="sym-284940"></a>

## ONNX_NAMESPACE::ArrayRef::equals

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 133 · function

```
bool ONNX_NAMESPACE::ArrayRef::equals(ArrayRef RHS) const
```

AST · строки 133–137

```
134 Если (Length != RHS.Length)
135   Возвращает false
136 Возвращает std::equal(begin(), end(), RHS.begin())
```

<a id="sym-284941"></a>

## ONNX_NAMESPACE::ArrayRef::slice

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 141 · function

```
ArrayRef<T> ONNX_NAMESPACE::ArrayRef::slice(size_t N,size_t M) const
```

AST · строки 141–144

```
142 Вызывает assert(N + M <= size() && "Invalid specifier")
143 Возвращает ArrayRef<T>(data() + N, M)
```

<a id="sym-284942"></a>

## ONNX_NAMESPACE::ArrayRef::slice

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 147 · function

```
ArrayRef<T> ONNX_NAMESPACE::ArrayRef::slice(size_t N) const
```

AST · строки 147–149

```
148 Возвращает slice(N, size() - N)
```

<a id="sym-284943"></a>

## ONNX_NAMESPACE::ArrayRef::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 154 · function

```
const T & ONNX_NAMESPACE::ArrayRef::operator [](size_t Index) const
```

Границы Ctags · строки 154–157

```
155 Вызывает assert(Index < Length && "Invalid index!")
156 Возвращает Data[Index]
```

<a id="sym-284944"></a>

## ONNX_NAMESPACE::ArrayRef::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 160 · function

```
const T & ONNX_NAMESPACE::ArrayRef::at(size_t Index) const
```

Границы Ctags · строки 160–163

```
161 Вызывает assert(Index < Length && "Invalid index!")
162 Возвращает Data[Index]
```

<a id="sym-284945"></a>

## ONNX_NAMESPACE::ArrayRef::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 170 · prototype

```
std::enable_if<std::is_same<U,T>::value,ArrayRef<T>>::type & ONNX_NAMESPACE::ArrayRef::operator =(U && Temporary)
```

Явное объявление · строки 170–170

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-284946"></a>

## ONNX_NAMESPACE::ArrayRef::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 177 · prototype

```
std::enable_if<std::is_same<U,T>::value,ArrayRef<T>>::type & ONNX_NAMESPACE::ArrayRef::operator =(std::initializer_list<U>)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-284947"></a>

## ONNX_NAMESPACE::ArrayRef::vec

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 182 · function

```
std::vector<T> ONNX_NAMESPACE::ArrayRef::vec() const
```

AST · строки 182–184

```
183 Возвращает std::vector<T>(Data, Data + Length)
```

<a id="sym-284948"></a>

## ONNX_NAMESPACE::ArrayRef::operator std::vector<T>

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/array_ref.h, строка 189 · function

```
ONNX_NAMESPACE::ArrayRef::operator std::vector<T>() const
```

Границы Ctags · строки 189–191

```
190 Возвращает std::vector<T>(Data, Data + Length)
```

<a id="sym-284949"></a>

## ONNX_NAMESPACE::assert_error::assert_error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/assertions.h, строка 17 · function

```
ONNX_NAMESPACE::assert_error::assert_error(const std::string & msg)
```

AST · строки 17–17

```
17 Инициализирует — : runtime_error(msg)
17 Пустое тело функции.
```

<a id="sym-284950"></a>

## ONNX_NAMESPACE::tensor_error::tensor_error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/assertions.h, строка 22 · function

```
ONNX_NAMESPACE::tensor_error::tensor_error(const std::string & msg)
```

AST · строки 22–22

```
22 Инициализирует — : assert_error(msg)
22 Пустое тело функции.
```

<a id="sym-284951"></a>

## ONNX_NAMESPACE::barf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/assertions.h, строка 25 · prototype

```
std::string ONNX_NAMESPACE::barf(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-284952"></a>

## ONNX_NAMESPACE::throw_assert_error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/assertions.h, строка 27 · prototype

```
void ONNX_NAMESPACE::throw_assert_error(std::string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284953"></a>

## ONNX_NAMESPACE::throw_tensor_error

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/assertions.h, строка 29 · prototype

```
void ONNX_NAMESPACE::throw_tensor_error(std::string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-284954"></a>

## ONNX_NAMESPACE::LoadProtoFromPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/file_utils.h, строка 15 · function

```
void ONNX_NAMESPACE::LoadProtoFromPath(const std::string proto_path,T & proto)
```

AST · строки 15–25

```
16 Объявляет — std::fstream proto_stream(proto_path, std::ios::in | std::ios::binary);
17 Если (!proto_stream.good())
18   Вызывает fail_check("Unable to open proto file: ", proto_path, ". Please check if it is a valid proto. ")
20 Объявляет — std::string data{std::istreambuf_iterator<char>{proto_stream}, std::istreambuf_iterator<char>{}};
21 Если (!ParseProtoFromBytes(&proto, data.c_str(), data.size()))
22   Вызывает fail_check( "Unable to parse proto from file: ", proto_path, ". Please check if it is a valid protobuf file of proto. ")
```

<a id="sym-284955"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::generic_graph_node_list_iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 51 · function

```
ONNX_NAMESPACE::generic_graph_node_list_iterator::generic_graph_node_list_iterator()
```

AST · строки 51–51

```
51 Инициализирует — : cur(nullptr), d(kNextDirection)
51 Пустое тело функции.
```

<a id="sym-284956"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::generic_graph_node_list_iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 52 · function

```
ONNX_NAMESPACE::generic_graph_node_list_iterator::generic_graph_node_list_iterator(T * cur,size_t d)
```

AST · строки 52–52

```
52 Инициализирует — : cur(cur), d(d)
52 Пустое тело функции.
```

<a id="sym-284957"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 53 · function

```
T * ONNX_NAMESPACE::generic_graph_node_list_iterator::operator *() const
```

AST · строки 53–55

```
54 Возвращает cur
```

<a id="sym-284958"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 56 · function

```
T * ONNX_NAMESPACE::generic_graph_node_list_iterator::operator ->() const
```

AST · строки 56–58

```
57 Возвращает cur
```

<a id="sym-284959"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 59 · function

```
generic_graph_node_list_iterator & ONNX_NAMESPACE::generic_graph_node_list_iterator::operator ++()
```

Границы Ctags · строки 59–63

```
60 Вызывает ONNX_ASSERT(cur)
61 Записывает в cur значение cur->next_in_graph[d]
62 Возвращает *this
```

<a id="sym-284960"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 64 · function

```
generic_graph_node_list_iterator ONNX_NAMESPACE::generic_graph_node_list_iterator::operator ++(int)
```

AST · строки 64–68

```
65 Объявляет — generic_graph_node_list_iterator old = *this;
66 Операция — ++(*this)
67 Возвращает old
```

<a id="sym-284961"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 69 · function

```
generic_graph_node_list_iterator & ONNX_NAMESPACE::generic_graph_node_list_iterator::operator --()
```

Границы Ctags · строки 69–73

```
70 Вызывает ONNX_ASSERT(cur)
71 Записывает в cur значение cur->next_in_graph[reverseDir()]
72 Возвращает *this
```

<a id="sym-284962"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 74 · function

```
generic_graph_node_list_iterator ONNX_NAMESPACE::generic_graph_node_list_iterator::operator --(int)
```

AST · строки 74–78

```
75 Объявляет — generic_graph_node_list_iterator old = *this;
76 Операция — --(*this)
77 Возвращает old
```

<a id="sym-284963"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::destroyCurrent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 84 · function

```
void ONNX_NAMESPACE::generic_graph_node_list_iterator::destroyCurrent()
```

AST · строки 84–88

```
85 Объявляет — T* n = cur;
86 Записывает в cur значение cur->next_in_graph[reverseDir()]
87 Вызывает n->destroy()
```

<a id="sym-284964"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::reverse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 89 · function

```
generic_graph_node_list_iterator ONNX_NAMESPACE::generic_graph_node_list_iterator::reverse()
```

AST · строки 89–91

```
90 Возвращает generic_graph_node_list_iterator(cur, reverseDir())
```

<a id="sym-284965"></a>

## ONNX_NAMESPACE::generic_graph_node_list_iterator::reverseDir

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 94 · function

```
size_t ONNX_NAMESPACE::generic_graph_node_list_iterator::reverseDir()
```

AST · строки 94–96

```
95 Возвращает d == kNextDirection ? kPrevDirection : kNextDirection
```

<a id="sym-284966"></a>

## ONNX_NAMESPACE::generic_graph_node_list::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 105 · function

```
generic_graph_node_list_iterator<T> ONNX_NAMESPACE::generic_graph_node_list::begin()
```

AST · строки 105–107

```
106 Возвращает generic_graph_node_list_iterator<T>(head->next_in_graph[d], d)
```

<a id="sym-284967"></a>

## ONNX_NAMESPACE::generic_graph_node_list::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 108 · function

```
generic_graph_node_list_iterator<const T> ONNX_NAMESPACE::generic_graph_node_list::begin() const
```

AST · строки 108–110

```
109 Возвращает generic_graph_node_list_iterator<const T>(head->next_in_graph[d], d)
```

<a id="sym-284968"></a>

## ONNX_NAMESPACE::generic_graph_node_list::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 111 · function

```
generic_graph_node_list_iterator<T> ONNX_NAMESPACE::generic_graph_node_list::end()
```

AST · строки 111–113

```
112 Возвращает generic_graph_node_list_iterator<T>(head, d)
```

<a id="sym-284969"></a>

## ONNX_NAMESPACE::generic_graph_node_list::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 114 · function

```
generic_graph_node_list_iterator<const T> ONNX_NAMESPACE::generic_graph_node_list::end() const
```

AST · строки 114–116

```
115 Возвращает generic_graph_node_list_iterator<const T>(head, d)
```

<a id="sym-284970"></a>

## ONNX_NAMESPACE::generic_graph_node_list::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 117 · function

```
generic_graph_node_list_iterator<T> ONNX_NAMESPACE::generic_graph_node_list::rbegin()
```

AST · строки 117–119

```
118 Возвращает reverse().begin()
```

<a id="sym-284971"></a>

## ONNX_NAMESPACE::generic_graph_node_list::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 120 · function

```
generic_graph_node_list_iterator<const T> ONNX_NAMESPACE::generic_graph_node_list::rbegin() const
```

AST · строки 120–122

```
121 Возвращает reverse().begin()
```

<a id="sym-284972"></a>

## ONNX_NAMESPACE::generic_graph_node_list::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 123 · function

```
generic_graph_node_list_iterator<T> ONNX_NAMESPACE::generic_graph_node_list::rend()
```

AST · строки 123–125

```
124 Возвращает reverse().end()
```

<a id="sym-284973"></a>

## ONNX_NAMESPACE::generic_graph_node_list::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 126 · function

```
generic_graph_node_list_iterator<const T> ONNX_NAMESPACE::generic_graph_node_list::rend() const
```

AST · строки 126–128

```
127 Возвращает reverse().end()
```

<a id="sym-284974"></a>

## ONNX_NAMESPACE::generic_graph_node_list::reverse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 129 · function

```
generic_graph_node_list ONNX_NAMESPACE::generic_graph_node_list::reverse()
```

Возвращает результат generic_graph_node_list с аргументами head, d == kNextDirection ? kPrevDirection : kNextDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает generic_graph_node_list(head, d == kNextDirection ? kPrevDirection : kNextDirection)
```

<a id="sym-284975"></a>

## ONNX_NAMESPACE::generic_graph_node_list::reverse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 132 · function

```
const generic_graph_node_list ONNX_NAMESPACE::generic_graph_node_list::reverse() const
```

Возвращает результат generic_graph_node_list с аргументами head, d == kNextDirection ? kPrevDirection : kNextDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает generic_graph_node_list(head, d == kNextDirection ? kPrevDirection : kNextDirection)
```

<a id="sym-284976"></a>

## ONNX_NAMESPACE::generic_graph_node_list::generic_graph_node_list

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 135 · function

```
ONNX_NAMESPACE::generic_graph_node_list::generic_graph_node_list(T * head,size_t d)
```

AST · строки 135–135

```
135 Инициализирует — : head(head), d(d)
135 Пустое тело функции.
```

<a id="sym-284977"></a>

## ONNX_NAMESPACE::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 143 · function

```
bool ONNX_NAMESPACE::operator ==(generic_graph_node_list_iterator<T> a,generic_graph_node_list_iterator<T> b)
```

AST · строки 143–145

```
144 Возвращает *a == *b
```

<a id="sym-284978"></a>

## ONNX_NAMESPACE::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/graph_node_list.h, строка 148 · function

```
bool ONNX_NAMESPACE::operator !=(generic_graph_node_list_iterator<T> a,generic_graph_node_list_iterator<T> b)
```

AST · строки 148–150

```
149 Возвращает *a != *b
```

<a id="sym-284979"></a>

## ONNX_NAMESPACE::Symbol::Symbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 195 · function

```
ONNX_NAMESPACE::Symbol::Symbol()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-284980"></a>

## ONNX_NAMESPACE::Symbol::Symbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 196 · function

```
ONNX_NAMESPACE::Symbol::Symbol(BuiltinSymbol value)
```

AST · строки 196–196

```
196 Инициализирует — : value(value)
196 Пустое тело функции.
```

<a id="sym-284981"></a>

## ONNX_NAMESPACE::Symbol::Symbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 197 · prototype

```
ONNX_NAMESPACE::Symbol::Symbol(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-284982"></a>

## ONNX_NAMESPACE::Symbol::Symbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 198 · function

```
ONNX_NAMESPACE::Symbol::Symbol(uint32_t value)
```

AST · строки 198–198

```
198 Инициализирует — : value(value)
198 Пустое тело функции.
```

<a id="sym-284983"></a>

## ONNX_NAMESPACE::Symbol::operator uint32_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 200 · function

```
ONNX_NAMESPACE::Symbol::operator uint32_t() const
```

Границы Ctags · строки 200–202

```
201 Возвращает value
```

<a id="sym-284984"></a>

## ONNX_NAMESPACE::Symbol::toString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 203 · prototype

```
const char * ONNX_NAMESPACE::Symbol::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-284985"></a>

## ONNX_NAMESPACE::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 209 · function

```
bool ONNX_NAMESPACE::operator ==(Symbol lhs,Symbol rhs)
```

AST · строки 209–211

```
210 Возвращает static_cast<uint32_t>(lhs) == static_cast<uint32_t>(rhs)
```

<a id="sym-284986"></a>

## ONNX_NAMESPACE::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 213 · function

```
bool ONNX_NAMESPACE::operator ==(BuiltinSymbol lhs,Symbol rhs)
```

AST · строки 213–215

```
214 Возвращает static_cast<uint32_t>(lhs) == static_cast<uint32_t>(rhs)
```

<a id="sym-284987"></a>

## ONNX_NAMESPACE::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 216 · function

```
bool ONNX_NAMESPACE::operator ==(Symbol lhs,BuiltinSymbol rhs)
```

AST · строки 216–218

```
217 Возвращает static_cast<uint32_t>(lhs) == static_cast<uint32_t>(rhs)
```

<a id="sym-284988"></a>

## ONNX_NAMESPACE::operator ""_sym

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 220 · function

```
Symbol ONNX_NAMESPACE::operator ""_sym(const char * s,size_t)
```

Возвращает результат Symbol с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает Symbol(s)
```

<a id="sym-284989"></a>

## std::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/interned_strings.h, строка 230 · function

```
std::size_t std::hash::operator ()(ONNX_NAMESPACE::Symbol s) const
```

AST · строки 230–232

```
231 Возвращает std::hash<uint32_t>()(static_cast<uint32_t>(s))
```

<a id="sym-284990"></a>

## ONNX_NAMESPACE::ResourceGuard::ONNX_DISALLOW_COPY_AND_ASSIGN

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 55 · prototype

```
ONNX_NAMESPACE::ResourceGuard::ONNX_DISALLOW_COPY_AND_ASSIGN(ResourceGuard)
```

[Одноимённые определения макроса](macros.md#macro-1603)

<a id="sym-284991"></a>

## ONNX_NAMESPACE::ResourceGuard::ResourceGuard

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 56 · function

```
ONNX_NAMESPACE::ResourceGuard::ResourceGuard(std::function<void ()> destructor)
```

AST · строки 56–56

```
56 Инициализирует — : destructor_(std::move(destructor)), released_(false)
56 Пустое тело функции.
```

<a id="sym-284992"></a>

## ONNX_NAMESPACE::ResourceGuard::ResourceGuard

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 57 · prototype

```
ONNX_NAMESPACE::ResourceGuard::ResourceGuard(ResourceGuard && other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-284993"></a>

## ONNX_NAMESPACE::ResourceGuard::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 58 · prototype

```
ResourceGuard & ONNX_NAMESPACE::ResourceGuard::operator =(ResourceGuard && other)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-284994"></a>

## ONNX_NAMESPACE::ResourceGuard::~ResourceGuard

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 60 · function

```
ONNX_NAMESPACE::ResourceGuard::~ResourceGuard()
```

AST · строки 60–63

```
61 Если (!released_)
62   Вызывает destructor_()
```

<a id="sym-284995"></a>

## ONNX_NAMESPACE::ResourceGuard::release

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 65 · function

```
void ONNX_NAMESPACE::ResourceGuard::release()
```

Выполняет присваивание released_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–67

```
66 Записывает в released_ значение true
```

<a id="sym-284996"></a>

## ONNX_NAMESPACE::Dimension::Dimension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 71 · function

```
ONNX_NAMESPACE::Dimension::Dimension()
```

AST · строки 71–71

```
71 Инициализирует — : is_unknown(true), is_int(false), dim(-1)
71 Пустое тело функции.
```

<a id="sym-284997"></a>

## ONNX_NAMESPACE::Dimension::Dimension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 72 · function

```
ONNX_NAMESPACE::Dimension::Dimension(std::string param)
```

AST · строки 72–72

```
72 Инициализирует — : is_unknown(false), is_int(false), dim(-1), param(std::move(param))
72 Пустое тело функции.
```

<a id="sym-284998"></a>

## ONNX_NAMESPACE::Dimension::Dimension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 73 · function

```
ONNX_NAMESPACE::Dimension::Dimension(int64_t dim)
```

AST · строки 73–73

```
73 Инициализирует — : is_unknown(false), is_int(true), dim(dim)
73 Пустое тело функции.
```

<a id="sym-284999"></a>

## ONNX_NAMESPACE::toString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 98 · function

```
const char * ONNX_NAMESPACE::toString(AttributeKind kind)
```

AST · строки 98–102

```
99 Объявляет — static constexpr const char* names[] = {"f", "fs", "i", "is", "s", "ss", "t", "ts", "g", "gs", "tp", "tps"};
100 Вызывает ONNX_ASSERT(size_t(kind) < sizeof(names) / sizeof(const char*))
101 Возвращает names[int(kind)]
```

<a id="sym-285000"></a>

## ONNX_NAMESPACE::AttributeValue::AttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 105 · function

```
ONNX_NAMESPACE::AttributeValue::AttributeValue(Symbol name)
```

AST · строки 105–105

```
105 Инициализирует — : name(name)
105 Пустое тело функции.
```

