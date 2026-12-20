# Записи 533001–534000

[По модулям](README.md) · [Предыдущий том](symbols-0533.md) · [Следующий том](symbols-0535.md)

<a id="sym-533001"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGForward

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.cpp, строка 157 · function

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGForward(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture) const
```

AST · строки 157–162

```
159 Вызывает check(InputScaleBuffer)
161 Вызывает Helper::ApplyTransferFunction(GraphBuilder, InputTexture, OutputTexture, InputScaleBuffer, NormScale, InvNormScale, true)
```

<a id="sym-533002"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGInverse

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.cpp, строка 164 · function

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGInverse(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture) const
```

AST · строки 164–169

```
166 Вызывает check(InputScaleBuffer)
168 Вызывает Helper::ApplyTransferFunction(GraphBuilder, InputTexture, OutputTexture, InputScaleBuffer, NormScale, InvNormScale, false)
```

<a id="sym-533003"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::FTransferFunction

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 13 · prototype

```
UE::NNEDenoiser::Private::Oidn::FTransferFunction::FTransferFunction()
```

[Разбор связанной реализации](symbols-0533.md#sym-532993)

<a id="sym-533004"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::~FTransferFunction

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 14 · prototype

```
UE::NNEDenoiser::Private::Oidn::FTransferFunction::~FTransferFunction()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533005"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::Forward

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 16 · prototype

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::Forward(TConstArrayView<FLinearColor> InputImage,float InputScale,TArray<FLinearColor> & OutputImage) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532994)

<a id="sym-533006"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::Inverse

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 17 · prototype

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::Inverse(TConstArrayView<FLinearColor> InputImage,float InvInputScale,TArray<FLinearColor> & OutputImage) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532997)

<a id="sym-533007"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGSetInputScale

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 19 · prototype

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGSetInputScale(FRDGBufferRef InInputScaleBuffer)
```

[Разбор связанной реализации](symbols-0533.md#sym-533000)

<a id="sym-533008"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGForward

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 21 · prototype

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGForward(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533001)

<a id="sym-533009"></a>

## UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGInverse

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserTransferFunctionOidn.h, строка 22 · prototype

```
void UE::NNEDenoiser::Private::Oidn::FTransferFunction::RDGInverse(FRDGBuilder & GraphBuilder,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533002)

<a id="sym-533010"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTestOidn.cpp, строка 20 · function

```
FTransferFunctionTestUploadTextureParameters, UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS(InputTexture,ERHIAccess::CopyDest)
```

Границы Ctags · строки 20–141

```
34 Объявляет — const int32 Width = 1920;
35 Объявляет — const int32 Height = 1088;
36 Объявляет — const int32 Num = Width * Height;
38 Объявляет — const TArray<float> InputScale = {0.5f, 2.0f};
40 Объявляет — TArray<FLinearColor> TestData;
41 Вызывает TestData.SetNumUninitialized(Num)
43 Цикл — for (int i = 0; i < TestData.Num(); i++)
45   Записывает в TestData[i] значение FLinearColor(FMath::FRand(), FMath::FRand(), FMath::FRand(), 1.0)
48 Объявляет — Oidn::FTransferFunction TransferFunction;
50 Объявляет — TArray<FLinearColor> ResultCPU;
51 Вызывает TransferFunction.Forward(TestData, InputScale[0], ResultCPU)
53 Объявляет — TArray<FLinearColor> ResultRDG;
54 Вызывает ResultRDG.SetNumZeroed(Num)
56 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
58 Вызывает ENQUEUE_RENDER_COMMAND(NNETransferFunctionTest) ( [&TestData, &ResultRDG, &InputScale, TransferFunction, Num, Signal](FRHICommandListImmediate& RHICmdList) mutable { ERHIPipeline Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder GraphBuilder(RHICmdList); const FRDGTextureDesc InputTextureDesc = FRDGTextureDesc::Create2D({Width, Height}, EPixelFormat::PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputTextureDesc, TEXT("TransferFunctionInputTexture")); { FTransferFunctionTestUploadTextureParameters* Parameters = GraphBuilder.AllocParameters<FTransferFunctionTestUploadTextureParameters>(); Parameters->InputTexture = InputTexture; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadInput"), Parameters, ERDGPassFlags::Readback, [&TestData, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta); CopyTextureFromCPUToGPU(RHICmdList, TestData, {Width, Height}, Parameters->InputTexture->GetRHI()); }); } FRDGBufferDesc InputScaleBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), 2); FRDGBufferRef InputScaleBuffer = GraphBuilder.CreateBuffer(InputScaleBufferDesc, TEXT("TransferFunctionInputScaleBuffer")); { FTransferFunctionTestUploadBufferParameters* Parameters = GraphBuilder.AllocParameters<FTransferFunctionTestUploadBufferParameters>(); Parameters->InputBuffer = InputScaleBuffer; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadScale"), Parameters, ERDGPassFlags::Readback, [&InputScale, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadScale", FColor::Magenta); CopyBufferFromCPUToGPU(RHICmdList, InputScale, 2, Parameters->InputBuffer->GetRHI()); }); } const FRDGTextureDesc OutputTextureDesc = FRDGTextureDesc::Create2D({Width, Height}, EPixelFormat::PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::UAV); FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputTextureDesc, TEXT("TransferFunctionOutputTexture")); TransferFunction.RDGSetInputScale(InputScaleBuffer); TransferFunction.RDGForward(GraphBuilder, InputTexture, OutputTexture); { FTransferFunctionTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FTransferFunctionTestDownloadParameters>(); Parameters->OutputTexture = OutputTexture; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, Num, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::Download", FColor::Magenta); CopyTextureFromGPUToCPU(RHICmdList, Parameters->OutputTexture->GetRHI(), {Width, Height}, ResultRDG); }); } GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); Signal->Trigger(); } )
130 Вызывает Signal->Wait()
132 Цикл — for (int32 i = 0; i < Num; i++)
134   Вызывает UTEST_EQUAL_TOLERANCE(TEXT("TransferFunction"), ResultRDG[i].R, ResultCPU[i].R, 1e-6f)
135   Вызывает UTEST_EQUAL_TOLERANCE(TEXT("TransferFunction"), ResultRDG[i].G, ResultCPU[i].G, 1e-6f)
136   Вызывает UTEST_EQUAL_TOLERANCE(TEXT("TransferFunction"), ResultRDG[i].B, ResultCPU[i].B, 1e-6f)
137   Вызывает UTEST_EQUAL(TEXT("TransferFunction"), ResultRDG[i].A, ResultCPU[i].A)
140 Возвращает true
```

<a id="sym-533011"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTestOidn.cpp, строка 61 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 61–127

```
60 Захват лямбды — [&TestData, &ResultRDG, &InputScale, TransferFunction, Num, Signal]
62 Объявляет — ERHIPipeline Pipeline = RHICmdList.GetPipeline();
63 Если (Pipeline == ERHIPipeline::None)
65   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
68 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
70 Объявляет — const FRDGTextureDesc InputTextureDesc = FRDGTextureDesc::Create2D({Width, Height}, EPixelFormat::PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
71 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(InputTextureDesc, TEXT("TransferFunctionInputTexture"));
74 Объявляет — FTransferFunctionTestUploadTextureParameters* Parameters = GraphBuilder.AllocParameters<FTransferFunctionTestUploadTextureParameters>();
75 Записывает в Parameters->InputTexture значение InputTexture
77 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadInput"), Parameters, ERDGPassFlags::Readback, [&TestData, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta); CopyTextureFromCPUToGPU(RHICmdList, TestData, {Width, Height}, Parameters->InputTexture->GetRHI()); })
86 Объявляет — FRDGBufferDesc InputScaleBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), 2);
87 Объявляет — FRDGBufferRef InputScaleBuffer = GraphBuilder.CreateBuffer(InputScaleBufferDesc, TEXT("TransferFunctionInputScaleBuffer"));
90 Объявляет — FTransferFunctionTestUploadBufferParameters* Parameters = GraphBuilder.AllocParameters<FTransferFunctionTestUploadBufferParameters>();
91 Записывает в Parameters->InputBuffer значение InputScaleBuffer
93 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadScale"), Parameters, ERDGPassFlags::Readback, [&InputScale, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadScale", FColor::Magenta); CopyBufferFromCPUToGPU(RHICmdList, InputScale, 2, Parameters->InputBuffer->GetRHI()); })
102 Объявляет — const FRDGTextureDesc OutputTextureDesc = FRDGTextureDesc::Create2D({Width, Height}, EPixelFormat::PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::UAV);
103 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputTextureDesc, TEXT("TransferFunctionOutputTexture"));
105 Вызывает TransferFunction.RDGSetInputScale(InputScaleBuffer)
107 Вызывает TransferFunction.RDGForward(GraphBuilder, InputTexture, OutputTexture)
110 Объявляет — FTransferFunctionTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FTransferFunctionTestDownloadParameters>();
111 Записывает в Parameters->OutputTexture значение OutputTexture
113 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, Num, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::Download", FColor::Magenta); CopyTextureFromGPUToCPU(RHICmdList, Parameters->OutputTexture->GetRHI(), {Width, Height}, ResultRDG); })
122 Вызывает GraphBuilder.Execute()
124 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
126 Вызывает Signal->Trigger()
```

<a id="sym-533012"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102::__anonfee566b70202

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTestOidn.cpp, строка 79 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102::__anonfee566b70202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 79–83

```
78 Захват лямбды — [&TestData, Parameters]
80 Вызывает SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta)
82 Вызывает CopyTextureFromCPUToGPU(RHICmdList, TestData, {Width, Height}, Parameters->InputTexture->GetRHI())
```

<a id="sym-533013"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102::__anonfee566b70302

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTestOidn.cpp, строка 95 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102::__anonfee566b70302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 95–99

```
94 Захват лямбды — [&InputScale, Parameters]
96 Вызывает SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadScale", FColor::Magenta)
98 Вызывает CopyBufferFromCPUToGPU(RHICmdList, InputScale, 2, Parameters->InputBuffer->GetRHI())
```

<a id="sym-533014"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102::__anonfee566b70402

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTestOidn.cpp, строка 115 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anonfee566b70102::__anonfee566b70402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 115–119

```
114 Захват лямбды — [&ResultRDG, Num, Parameters]
116 Вызывает SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::Download", FColor::Magenta)
118 Вызывает CopyTextureFromGPUToCPU(RHICmdList, Parameters->OutputTexture->GetRHI(), {Width, Height}, ResultRDG)
```

<a id="sym-533015"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTests.cpp, строка 20 · function

```
FAutoExposureTestUploadParameters, UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS(InputTexture,ERHIAccess::CopyDest)
```

Границы Ctags · строки 20–110

```
30 Объявляет — const int32 Width = 1920;
31 Объявляет — const int32 Height = 1088;
33 Объявляет — TArray<FLinearColor> TestData;
34 Вызывает TestData.SetNumUninitialized(Width * Height)
36 Цикл — for (int i = 0; i < TestData.Num(); i++)
38   Записывает в TestData[i] значение FLinearColor(FMath::FRand(), FMath::FRand(), FMath::FRand(), 1.0)
41 Объявляет — FAutoExposure AutoExposure;
43 Объявляет — float ResultCPU = 0.0f;
44 Вызывает AutoExposure.Run(TestData, {Width, Height}, ResultCPU)
46 Объявляет — TArray<float> ResultRDG;
47 Вызывает ResultRDG.SetNumZeroed(2)
49 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
51 Вызывает ENQUEUE_RENDER_COMMAND(NNEAutoExposureTest) ( [&TestData, &ResultRDG, AutoExposure, Signal](FRHICommandListImmediate& RHICmdList) mutable { ERHIPipeline Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder GraphBuilder(RHICmdList); const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D({Width, Height}, EPixelFormat::PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None); FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(TextureDesc, TEXT("AutoExposureInputTexture")); { FAutoExposureTestUploadParameters* Parameters = GraphBuilder.AllocParameters<FAutoExposureTestUploadParameters>(); Parameters->InputTexture = InputTexture; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.AutoExposureTest.Upload"), Parameters, ERDGPassFlags::Readback, [&TestData, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FAutoExposureTest::Upload", FColor::Magenta); CopyTextureFromCPUToGPU(RHICmdList, TestData, {Width, Height}, Parameters->InputTexture->GetRHI()); }); } FRDGBufferDesc InputBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), 2); FRDGBufferRef OutputBuffer = GraphBuilder.CreateBuffer(InputBufferDesc, TEXT("AutoExposureOutputBuffer")); AutoExposure.EnqueueRDG(GraphBuilder, InputTexture, OutputBuffer); { FAutoExposureTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FAutoExposureTestDownloadParameters>(); Parameters->OutputBuffer = OutputBuffer; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.AutoExposureTest.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FAutoExposureTest::Download", FColor::Magenta); CopyBufferFromGPUToCPU(RHICmdList, Parameters->OutputBuffer->GetRHI(), 2, ResultRDG); }); } GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); Signal->Trigger(); } )
105 Вызывает Signal->Wait()
107 Вызывает UTEST_EQUAL(TEXT("AutoExposure"), ResultRDG[0], ResultCPU)
109 Возвращает true
```

<a id="sym-533016"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anon47e8a3400102

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTests.cpp, строка 54 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anon47e8a3400102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 54–102

```
53 Захват лямбды — [&TestData, &ResultRDG, AutoExposure, Signal]
55 Объявляет — ERHIPipeline Pipeline = RHICmdList.GetPipeline();
56 Если (Pipeline == ERHIPipeline::None)
58   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
61 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
63 Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D({Width, Height}, EPixelFormat::PF_A32B32G32R32F, FClearValueBinding::Black, ETextureCreateFlags::None);
64 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.CreateTexture(TextureDesc, TEXT("AutoExposureInputTexture"));
67 Объявляет — FAutoExposureTestUploadParameters* Parameters = GraphBuilder.AllocParameters<FAutoExposureTestUploadParameters>();
68 Записывает в Parameters->InputTexture значение InputTexture
70 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.AutoExposureTest.Upload"), Parameters, ERDGPassFlags::Readback, [&TestData, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FAutoExposureTest::Upload", FColor::Magenta); CopyTextureFromCPUToGPU(RHICmdList, TestData, {Width, Height}, Parameters->InputTexture->GetRHI()); })
79 Объявляет — FRDGBufferDesc InputBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), 2);
80 Объявляет — FRDGBufferRef OutputBuffer = GraphBuilder.CreateBuffer(InputBufferDesc, TEXT("AutoExposureOutputBuffer"));
82 Вызывает AutoExposure.EnqueueRDG(GraphBuilder, InputTexture, OutputBuffer)
85 Объявляет — FAutoExposureTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FAutoExposureTestDownloadParameters>();
86 Записывает в Parameters->OutputBuffer значение OutputBuffer
88 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.AutoExposureTest.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FAutoExposureTest::Download", FColor::Magenta); CopyBufferFromGPUToCPU(RHICmdList, Parameters->OutputBuffer->GetRHI(), 2, ResultRDG); })
97 Вызывает GraphBuilder.Execute()
99 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
101 Вызывает Signal->Trigger()
```

<a id="sym-533017"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anon47e8a3400102::__anon47e8a3400202

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTests.cpp, строка 72 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anon47e8a3400102::__anon47e8a3400202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [&TestData, Parameters]
73 Вызывает SCOPED_NAMED_EVENT_TEXT("FAutoExposureTest::Upload", FColor::Magenta)
75 Вызывает CopyTextureFromCPUToGPU(RHICmdList, TestData, {Width, Height}, Parameters->InputTexture->GetRHI())
```

<a id="sym-533018"></a>

## UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anon47e8a3400102::__anon47e8a3400302

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUnitTests.cpp, строка 90 · function

```
UE::NNEDenoiser::Private::RDG_TEXTURE_ACCESS::__anon47e8a3400102::__anon47e8a3400302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — [&ResultRDG, Parameters]
91 Вызывает SCOPED_NAMED_EVENT_TEXT("FAutoExposureTest::Download", FColor::Magenta)
93 Вызывает CopyBufferFromGPUToCPU(RHICmdList, Parameters->OutputBuffer->GetRHI(), 2, ResultRDG)
```

<a id="sym-533019"></a>

## UE::NNEDenoiser::Private::CeilDiv

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 18 · function

```
Int UE::NNEDenoiser::Private::CeilDiv(Int a,IntB b)
```

AST · строки 18–21

```
20 Возвращает (a + b - 1) / b
```

<a id="sym-533020"></a>

## UE::NNEDenoiser::Private::RoundUp

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 25 · function

```
Int UE::NNEDenoiser::Private::RoundUp(Int a,IntB b)
```

AST · строки 25–28

```
27 Возвращает CeilDiv(a, b) * b
```

<a id="sym-533021"></a>

## UE::NNEDenoiser::Private::IsTensorShapeValid

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 31 · function

```
bool UE::NNEDenoiser::Private::IsTensorShapeValid(TConstArrayView<IntType> ShapeData,TConstArrayView<int32> RequiredShapeData,const FString & Label)
```

AST с фрагментами · строки 31–51

```
33 Операция — static_assert(std::is_integral_v<IntType>);
35 Если (ShapeData.Num() != RequiredShapeData.Num())
37   Вызывает UE_LOGF(LogNNEDenoiser, Error, "%ls has wrong rank (expected %d, got %d)!", *Label, RequiredShapeData.Num(), ShapeData.Num())
38   Возвращает false
41 Цикл — for (int32 I = 0; I < RequiredShapeData.Num(); I++)
43   Если (RequiredShapeData[I] >= 0 && (int32)ShapeData[I] != RequiredShapeData[I])
45     Вызывает UE_LOGF(LogNNEDenoiser, Error, "%ls does not have required shape (expected %d, got %d)!", *Label, RequiredShapeData[I], ShapeData[I])
46     Возвращает false
50 Возвращает true
```

<a id="sym-533022"></a>

## UE::NNEDenoiser::Private::CopyTextureFromGPUToCPU

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 54 · function

```
void UE::NNEDenoiser::Private::CopyTextureFromGPUToCPU(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FIntPoint Size,TArray<PixelType> & DstArray)
```

AST · строки 54–73

```
56 Вызывает SCOPED_NAMED_EVENT_TEXT("NNEDenoiser.CopyTextureFromGPUToCPU", FColor::Magenta)
58 Объявляет — FRHIGPUTextureReadback Readback(TEXT("NNEDenoiser.CopyTextureFromGPUToCPU"));
59 Вызывает Readback.EnqueueCopy(RHICmdList, SrcTexture, FIntVector::ZeroValue, 0, FIntVector(Size.X, Size.Y, 1))
61 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
63 Объявляет — int32_t SrcStride = 0;
64 Объявляет — const PixelType* SrcBuffer = static_cast<PixelType*>(Readback.Lock(SrcStride, nullptr));
66 Объявляет — PixelType* DstBuffer = DstArray.GetData();
67 Цикл — for (int Y = 0; Y < Size.Y; Y++, DstBuffer += Size.X, SrcBuffer += SrcStride)
69   Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcBuffer, Size.X * sizeof(PixelType))
72 Вызывает Readback.Unlock()
```

<a id="sym-533023"></a>

## UE::NNEDenoiser::Private::CopyTextureFromCPUToGPU

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 76 · function

```
void UE::NNEDenoiser::Private::CopyTextureFromCPUToGPU(FRHICommandListImmediate & RHICmdList,const TArray<PixelType> & SrcArray,FIntPoint Size,FRHITexture * DstTexture)
```

AST · строки 76–89

```
78 Вызывает SCOPED_NAMED_EVENT_TEXT("NNEDenoiser.CopyTextureFromCPUToGPU", FColor::Magenta)
80 Объявляет — uint32 DestStride;
81 Объявляет — PixelType* DstBuffer = static_cast<PixelType*>(RHICmdList.LockTexture2D(DstTexture, 0, RLM_WriteOnly, DestStride, false));
82 Обновляет DestStride операцией /= с sizeof(PixelType)
83 Объявляет — const PixelType* SrcBuffer = SrcArray.GetData();
84 Цикл — for (int32 Y = 0; Y < Size.Y; Y++, SrcBuffer += Size.X, DstBuffer += DestStride)
86   Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcBuffer, Size.X * sizeof(PixelType))
88 Вызывает RHICmdList.UnlockTexture2D(DstTexture, 0, false)
```

<a id="sym-533024"></a>

## UE::NNEDenoiser::Private::CopyBufferFromGPUToCPU

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 92 · function

```
void UE::NNEDenoiser::Private::CopyBufferFromGPUToCPU(FRHICommandListImmediate & RHICmdList,FRHIBuffer * SrcBuffer,int32 Count,TArray<ElementType> & DstArray)
```

AST · строки 92–109

```
94 Вызывает SCOPED_NAMED_EVENT_TEXT("NNEDenoiser.CopyBufferFromGPUToCPU", FColor::Magenta)
96 Объявляет — const int32 NumBytes = Count * sizeof(ElementType);
98 Объявляет — FRHIGPUBufferReadback Readback(TEXT("NNEDenoiser.CopyBufferFromGPUToCPU"));
99 Вызывает Readback.EnqueueCopy(RHICmdList, SrcBuffer, NumBytes)
101 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
103 Объявляет — const ElementType* Src = static_cast<ElementType*>(Readback.Lock(NumBytes));
104 Объявляет — ElementType* Dst = DstArray.GetData();
106 Вызывает FPlatformMemory::Memcpy(Dst, Src, NumBytes)
108 Вызывает Readback.Unlock()
```

<a id="sym-533025"></a>

## UE::NNEDenoiser::Private::CopyBufferFromCPUToGPU

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 112 · function

```
void UE::NNEDenoiser::Private::CopyBufferFromCPUToGPU(FRHICommandListImmediate & RHICmdList,const TArray<ElementType> & SrcArray,int32 Count,FRHIBuffer * DstBuffer)
```

AST · строки 112–122

```
114 Вызывает SCOPED_NAMED_EVENT_TEXT("NNEDenoiser.CopyBufferFromCPUToGPU", FColor::Magenta)
116 Объявляет — ElementType* Dst = static_cast<ElementType*>(RHICmdList.LockBuffer(DstBuffer, 0, Count * sizeof(ElementType), RLM_WriteOnly));
117 Объявляет — const ElementType* Src = SrcArray.GetData();
119 Вызывает FPlatformMemory::Memcpy(Dst, Src, Count * sizeof(ElementType))
121 Вызывает RHICmdList.UnlockBuffer(DstBuffer)
```

<a id="sym-533026"></a>

## UE::NNEDenoiser::Private::GetBufferFormat

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 124 · function

```
EPixelFormat UE::NNEDenoiser::Private::GetBufferFormat(ENNETensorDataType TensorDataType)
```

AST · строки 124–134

```
126 Выбор ветви — switch (TensorDataType)
128   Ветка ENNETensorDataType::Half
128     Возвращает EPixelFormat::PF_R16F
129   Ветка ENNETensorDataType::Float
129     Возвращает EPixelFormat::PF_R32_FLOAT
130   Ветка default
131     Вызывает unimplemented()
133 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-533027"></a>

## UE::NNEDenoiser::Private::GetDenoiserShaderDataType

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 136 · function

```
UE::NNEDenoiserShaders::Internal::EDataType UE::NNEDenoiser::Private::GetDenoiserShaderDataType(ENNETensorDataType TensorDataType)
```

AST · строки 136–148

```
138 Объявляет — using UE::NNEDenoiserShaders::Internal::EDataType;
140 Выбор ветви — switch (TensorDataType)
142   Ветка ENNETensorDataType::Half
142     Возвращает EDataType::Half
143   Ветка ENNETensorDataType::Float
143     Возвращает EDataType::Float
144   Ветка default
145     Вызывает unimplemented()
147 Возвращает EDataType::None
```

<a id="sym-533028"></a>

## UE::NNEDenoiser::Private::GetDenoiserShaderDataType

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserUtils.h, строка 150 · function

```
UE::NNEDenoiserShaders::Internal::EDataType UE::NNEDenoiser::Private::GetDenoiserShaderDataType(EPixelFormat Format)
```

AST · строки 150–166

```
152 Объявляет — using UE::NNEDenoiserShaders::Internal::EDataType;
154 Выбор ветви — switch (Format)
156   Ветка EPixelFormat::PF_R16F
157   Ветка EPixelFormat::PF_FloatRGBA
157     Возвращает EDataType::Half
159   Ветка EPixelFormat::PF_R32_FLOAT
160   Ветка EPixelFormat::PF_A32B32G32R32F
160     Возвращает EDataType::Float
162   Ветка default
163     Вызывает unimplemented()
165 Возвращает EDataType::None
```

<a id="sym-533029"></a>

## UE::NNEDenoiser::Private::GetDenoiserRuntimeTypeFromCVar

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 73 · function

```
EDenoiserRuntimeType UE::NNEDenoiser::Private::GetDenoiserRuntimeTypeFromCVar()
```

AST · строки 73–79

```
75 Объявляет — const int32 Value = CVarNNEDenoiserRuntimeType.GetValueOnGameThread();
76 Объявляет — const int32 Min = (int32)EDenoiserRuntimeType::CPU;
77 Объявляет — const int32 Max = (int32)EDenoiserRuntimeType::RDG;
78 Возвращает static_cast<EDenoiserRuntimeType>(FMath::Clamp(Value, Min, Max))
```

<a id="sym-533030"></a>

## UE::NNEDenoiser::Private::GetDenoiserAssetNameFromCVarAndSettings

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 81 · function

```
FString UE::NNEDenoiser::Private::GetDenoiserAssetNameFromCVarAndSettings(const UNNEDenoiserSettings * Settings)
```

AST · строки 81–99

```
83 Объявляет — const int32 Idx = FMath::Clamp(CVarNNEDenoiserAsset.GetValueOnGameThread(), 0, 6);
84 Выбор ветви — switch(Idx)
86   Ветка 0
86     Возвращает !Settings->DenoiserAsset.IsNull() ? Settings->DenoiserAsset.ToString() : FString()
88   Ветка 1
88     Возвращает TEXT("/NNEDenoiser/NNED_Oidn2-3_Fast.NNED_Oidn2-3_Fast")
89   Ветка 2
89     Возвращает TEXT("/NNEDenoiser/NNED_Oidn2-3_Balanced.NNED_Oidn2-3_Balanced")
90   Ветка 3
90     Возвращает TEXT("/NNEDenoiser/NNED_Oidn2-3_HighQuality.NNED_Oidn2-3_HighQuality")
93   Ветка 4
93     Возвращает TEXT("/NNEDenoiser/NNED_Oidn2-3_Fast_Alpha.NNED_Oidn2-3_Fast_Alpha")
94   Ветка 5
94     Возвращает TEXT("/NNEDenoiser/NNED_Oidn2-3_Balanced_Alpha.NNED_Oidn2-3_Balanced_Alpha")
95   Ветка 6
95     Возвращает TEXT("/NNEDenoiser/NNED_Oidn2-3_HighQuality_Alpha.NNED_Oidn2-3_HighQuality_Alpha")
97 Вызывает check(false)
98 Возвращает FString()
```

<a id="sym-533031"></a>

## UE::NNEDenoiser::Private::GetDenoiserTemporalAssetNameFromCVarAndSettings

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 101 · function

```
FString UE::NNEDenoiser::Private::GetDenoiserTemporalAssetNameFromCVarAndSettings(const UNNEDenoiserSettings * Settings)
```

AST · строки 101–115

```
103 Объявляет — const int32 Idx = FMath::Clamp(CVarNNEDenoiserTemporalAsset.GetValueOnGameThread(), 0, 6);
104 Выбор ветви — switch(Idx)
106   Ветка 0
106     Возвращает !Settings->TemporalDenoiserAsset.IsNull() ? Settings->TemporalDenoiserAsset.ToString() : FString()
108   Ветка 1
108     Возвращает TEXT("/NNEDenoiser/NNEDT_Oidn2-3_Balanced.NNEDT_Oidn2-3_Balanced")
111   Ветка 2
111     Возвращает TEXT("/NNEDenoiser/NNEDT_Oidn2-3_Balanced_Alpha.NNEDT_Oidn2-3_Balanced_Alpha")
113 Вызывает check(false)
114 Возвращает FString()
```

<a id="sym-533032"></a>

## UE::NNEDenoiser::Private::CreateNNEDenoiser

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 117 · function

```
TUniquePtr<FGenericDenoiser> UE::NNEDenoiser::Private::CreateNNEDenoiser(UNNEModelData & ModelData,EDenoiserRuntimeType RuntimeType,const FString & RuntimeNameOverride,TUniquePtr<IInputProcess> InputProcess,TUniquePtr<IOutputProcess> OutputProcess,FParameters Parameters,TUniquePtr<IAutoExposure> AutoExposure,TSharedPtr<ITransferFunction> TransferFunction)
```

AST · строки 117–201

```
127 Объявляет — static TMap<EDenoiserRuntimeType, FString> DefaultRuntimeNames;
128 Вызывает DefaultRuntimeNames.Emplace(EDenoiserRuntimeType::CPU, TEXT("NNERuntimeORTCpu"))
129 Вызывает DefaultRuntimeNames.Emplace(EDenoiserRuntimeType::GPU, TEXT("NNERuntimeORTDml"))
130 Вызывает DefaultRuntimeNames.Emplace(EDenoiserRuntimeType::RDG, TEXT("NNERuntimeORTDml"))
132 Объявляет — const static FString FallbackRuntimeNameRDG = TEXT("NNERuntimeRDGHlsl");
134 Объявляет — TArray<TPair<EDenoiserRuntimeType, FString>> RuntimePriorityQueue;
135 Если (!RuntimeNameOverride.IsEmpty())
137   Вызывает RuntimePriorityQueue.AddUnique({RuntimeType, RuntimeNameOverride})
140 Объявляет — const FString& DefaultRuntimeName = DefaultRuntimeNames.FindChecked(RuntimeType);
141 Если (RuntimeNameOverride != DefaultRuntimeName)
143   Вызывает RuntimePriorityQueue.AddUnique({RuntimeType, DefaultRuntimeName})
146 Если (RuntimeType >= EDenoiserRuntimeType::RDG)
148   Если (RuntimeNameOverride != FallbackRuntimeNameRDG)
150     Вызывает RuntimePriorityQueue.AddUnique({EDenoiserRuntimeType::RDG, FallbackRuntimeNameRDG})
153   Объявляет — const FString& DefaultRuntimeNameGPU = DefaultRuntimeNames.FindChecked(EDenoiserRuntimeType::GPU);
154   Вызывает RuntimePriorityQueue.AddUnique({EDenoiserRuntimeType::GPU, DefaultRuntimeNameGPU})
157 Если (RuntimeType >= EDenoiserRuntimeType::GPU)
159   Объявляет — const FString& DefaultRuntimeNameCPU = DefaultRuntimeNames.FindChecked(EDenoiserRuntimeType::CPU);
160   Вызывает RuntimePriorityQueue.AddUnique({EDenoiserRuntimeType::CPU, DefaultRuntimeNameCPU})
163 Объявляет — TUniquePtr<IModelInstance> ModelInstance;
164 Перебор — for (const auto& Pair : RuntimePriorityQueue)
166   Вызывает UE_LOGF(LogNNEDenoiser, Log, "Try create model instance with runtime %ls on %ls...", *Pair.Value, *UEnum::GetValueAsString(Pair.Key))
168   Если (Pair.Key == EDenoiserRuntimeType::CPU)
170     Записывает в ModelInstance значение FModelInstanceCPU::Make(ModelData, Pair.Value)
172   Иначе
172     Если (Pair.Key == EDenoiserRuntimeType::GPU)
174       Записывает в ModelInstance значение FModelInstanceGPU::Make(ModelData, Pair.Value)
176     Иначе
176       Если (Pair.Key == EDenoiserRuntimeType::RDG)
178         Записывает в ModelInstance значение FModelInstanceRDG::Make(ModelData, Pair.Value)
181   Если (ModelInstance.IsValid())
183     Вызывает UE_LOGF(LogNNEDenoiser, Display, "Created model instance with runtime %ls on %ls", *Pair.Value, *UEnum::GetValueAsString(Pair.Key))
184     Выходит из ближайшего цикла или switch — break;
188 Если (!ModelInstance.IsValid())
190   Вызывает UE_LOGF(LogNNEDenoiser, Error, "Could not create denoiser!")
191   Возвращает {}
194 Возвращает MakeUnique<FGenericDenoiser>( MoveTemp(ModelInstance), MoveTemp(InputProcess), MoveTemp(OutputProcess), MoveTemp(Parameters), MoveTemp(AutoExposure), TransferFunction)
```

<a id="sym-533033"></a>

## UE::NNEDenoiser::Private::GetParametersValidated

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 204 · function

```
FParameters UE::NNEDenoiser::Private::GetParametersValidated(const AssetType & DenoiserAsset)
```

AST · строки 204–253

```
206 Объявляет — FParameters Parameters{ .TilingConfig = { .Alignment = DenoiserAsset.TilingConfig.Alignment, .Overlap = DenoiserAsset.TilingConfig.Overlap, .MaxSize = DenoiserAsset.TilingConfig.MaxSize, .MinSize = DenoiserAsset.TilingConfig.MinSize } };
216 Если (Parameters.TilingConfig.Alignment < 1)
218   Вызывает UE_LOGF(LogNNEDenoiser, Warning, "Tiling alignment should be at least 1!")
219   Записывает в Parameters.TilingConfig.Alignment значение 1
222 Если (Parameters.TilingConfig.Overlap % Parameters.TilingConfig.Alignment != 0)
224   Вызывает UE_LOGF(LogNNEDenoiser, Warning, "Tiling overlap should be aligned by %d!", Parameters.TilingConfig.Alignment)
225   Записывает в Parameters.TilingConfig.Overlap значение RoundUp(Parameters.TilingConfig.Overlap, Parameters.TilingConfig.Alignment)
228 Если (Parameters.TilingConfig.MinSize < Parameters.TilingConfig.Overlap + Parameters.TilingConfig.Alignment)
230   Вызывает UE_LOGF(LogNNEDenoiser, Warning, "Minimum tile size should be at least overlap + alignment = %d!", Parameters.TilingConfig.Overlap + Parameters.TilingConfig.Alignment)
231   Записывает в Parameters.TilingConfig.MinSize значение Parameters.TilingConfig.Overlap + Parameters.TilingConfig.Alignment
234 Если (Parameters.TilingConfig.MinSize % Parameters.TilingConfig.Alignment != 0)
236   Вызывает UE_LOGF(LogNNEDenoiser, Warning, "Minimum tile size should be aligned by %d!", Parameters.TilingConfig.Alignment)
237   Записывает в Parameters.TilingConfig.MinSize значение RoundUp(Parameters.TilingConfig.MinSize, Parameters.TilingConfig.Alignment)
240 Если (Parameters.TilingConfig.MaxSize > 0 && Parameters.TilingConfig.MaxSize < Parameters.TilingConfig.MinSize)
242   Вызывает UE_LOGF(LogNNEDenoiser, Warning, "Maximum tile size should be at least minimum tile size!")
243   Записывает в Parameters.TilingConfig.MaxSize значение Parameters.TilingConfig.MinSize
246 Если (Parameters.TilingConfig.MaxSize % Parameters.TilingConfig.Alignment != 0)
248   Вызывает UE_LOGF(LogNNEDenoiser, Warning, "Maximum tile size should be aligned by %d!", Parameters.TilingConfig.Alignment)
249   Записывает в Parameters.TilingConfig.MaxSize значение RoundUp(Parameters.TilingConfig.MaxSize, Parameters.TilingConfig.Alignment)
252 Возвращает Parameters
```

<a id="sym-533034"></a>

## UE::NNEDenoiser::Private::CreateNNEDenoiserFromAsset

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 256 · function

```
TUniquePtr<FGenericDenoiser> UE::NNEDenoiser::Private::CreateNNEDenoiserFromAsset(const FString & AssetName,EDenoiserRuntimeType RuntimeType,const FString & RuntimeNameOverride,int32 MaximumTileSizeOverride)
```

AST · строки 256–341

```
258 Если (AssetName.IsEmpty())
260   Вызывает UE_LOGF(LogNNEDenoiser, Error, "Asset name not set!")
261   Возвращает {}
264 Объявляет — AssetType *DenoiserAsset = LoadObject<AssetType>(nullptr, *AssetName);
265 Если (!DenoiserAsset)
267   Вызывает UE_LOGF(LogNNEDenoiser, Error, "Could not load denoiser model data asset!")
268   Возвращает {}
271 Объявляет — UNNEModelData* ModelData = DenoiserAsset->ModelData.LoadSynchronous();
272 Если (!ModelData)
274   Вызывает UE_LOGF(LogNNEDenoiser, Error, "Asset does not contain model data!")
275   Возвращает {}
277 Объявляет — UDataTable* InputMappingTable = DenoiserAsset->InputMapping.LoadSynchronous();
278 Если (InputMappingTable)
280   Вызывает UE_LOGF(LogNNEDenoiser, Log, "Loaded input mapping from %ls", *DenoiserAsset->InputMapping.GetAssetName())
282 Объявляет — UDataTable* OutputMappingTable = DenoiserAsset->OutputMapping.LoadSynchronous();
283 Если (OutputMappingTable)
285   Вызывает UE_LOGF(LogNNEDenoiser, Log, "Loaded output mapping from %ls", *DenoiserAsset->OutputMapping.GetAssetName())
288 Объявляет — FResourceMappingList InputLayout;
289 Если (InputMappingTable)
291   Записывает в InputLayout значение MakeTensorLayout<InputMappingType>(InputMappingTable)
294 Объявляет — FResourceMappingList OutputLayout;
295 Если (OutputMappingTable)
297   Записывает в OutputLayout значение MakeTensorLayout<OutputMappingType>(OutputMappingTable)
300 Объявляет — TUniquePtr<FAutoExposure> AutoExposure;
301 Объявляет — TSharedPtr<ITransferFunction> TransferFunction;
302 Если (AssetName.Contains(TEXT("oidn2")))
304   Записывает в AutoExposure значение MakeUnique<FAutoExposure>()
305   Записывает в TransferFunction значение MakeShared<Oidn::FTransferFunction>()
308 Объявляет — TUniquePtr<IInputProcess> InputProcess = MakeUnique<FInputProcessBase>(MoveTemp(InputLayout), TransferFunction);
309 Объявляет — TUniquePtr<IOutputProcess> OutputProcess = MakeUnique<FOutputProcessBase>(MoveTemp(OutputLayout), TransferFunction);
311 Объявляет — FParameters Parameters = GetParametersValidated(*DenoiserAsset);
313 Если (MaximumTileSizeOverride > -1)
315   Если (MaximumTileSizeOverride < Parameters.TilingConfig.MaxSize)
317     Если (MaximumTileSizeOverride < Parameters.TilingConfig.MinSize)
319       Вызывает UE_LOGF(LogNNEDenoiser, Display, "Maximum tile size override %d smaller than minimum tile size %d supported by asset!", MaximumTileSizeOverride, Parameters.TilingConfig.MinSize)
322     Объявляет — int32 NewMaxSize = FMath::Clamp(MaximumTileSizeOverride, Parameters.TilingConfig.MinSize, Parameters.TilingConfig.MaxSize);
323     Если (NewMaxSize < Parameters.TilingConfig.MaxSize)
325       Вызывает UE_LOGF(LogNNEDenoiser, Log, "Applied maximum tile size override %d to assets maximum tile size %d.", NewMaxSize, Parameters.TilingConfig.MaxSize)
327       Записывает в Parameters.TilingConfig.MaxSize значение NewMaxSize
332 Возвращает CreateNNEDenoiser( *ModelData, RuntimeType, RuntimeNameOverride, MoveTemp(InputProcess), MoveTemp(OutputProcess), MoveTemp(Parameters), MoveTemp(AutoExposure), TransferFunction)
```

<a id="sym-533035"></a>

## UE::NNEDenoiser::Private::FViewExtension::FViewExtension

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 343 · function

```
UE::NNEDenoiser::Private::FViewExtension::FViewExtension(const FAutoRegister & AutoRegister)
```

AST · строки 343–346

```
343 Инициализирует — : FSceneViewExtensionBase(AutoRegister)
344 Пустое тело функции.
```

<a id="sym-533036"></a>

## UE::NNEDenoiser::Private::FViewExtension::~FViewExtension

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 348 · function

```
UE::NNEDenoiser::Private::FViewExtension::~FViewExtension()
```

AST · строки 348–358

```
350 Ветка препроцессора — #if WITH_EDITOR
351   Если (UObjectInitialized())
353     Вызывает GetMutableDefault<UNNEDenoiserSettings>()->OnSettingChanged().RemoveAll(this)
357 Вызывает UnregisterDenoiser(TEXT("NNEDenoiser"))
```

<a id="sym-533037"></a>

## UE::NNEDenoiser::Private::FViewExtension::BeginRenderViewFamily

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 360 · function

```
void UE::NNEDenoiser::Private::FViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 360–426

```
362 Записывает в TimeoutCounter значение !!InViewFamily.EngineShowFlags.PathTracing ? NO_SHOW_PATH_TRACING_TIMEOUT : TimeoutCounter > 0 ? TimeoutCounter - 1 : 0
364 Объявляет — const bool bIsActiveBefore = bIsActive;
365 Записывает в bIsActive значение IsRayTracingEnabled() && CVarNNEDenoiser.GetValueOnGameThread() && TimeoutCounter > 0
366 Если (bIsActive != bIsActiveBefore)
368   Если (bIsActive)
370     Вызывает UE_LOGF(LogNNEDenoiser, Log, "Activating...")
372   Иначе
374     Вызывает UE_LOGF(LogNNEDenoiser, Log, "Deactivating and free all resources...")
378 Если (!bIsActive)
380   Завершает вызов без значения
384 Объявляет — const UNNEDenoiserSettings* Settings = GetDefault<UNNEDenoiserSettings>();
385 Объявляет — bool bNeedsUpdate = bIsActive != bIsActiveBefore;
386 Обновляет bNeedsUpdate операцией |= с GetDenoiserRuntimeTypeFromCVar() != RuntimeType
387 Обновляет bNeedsUpdate операцией |= с CVarNNEDenoiserRuntimeName.GetValueOnGameThread() != RuntimeName
388 Обновляет bNeedsUpdate операцией |= с GetDenoiserAssetNameFromCVarAndSettings(Settings) != AssetName
389 Обновляет bNeedsUpdate операцией |= с GetDenoiserTemporalAssetNameFromCVarAndSettings(Settings) != TemporalAssetName
390 Обновляет bNeedsUpdate операцией |= с Settings->MaximumTileSizeOverride != MaximumTileSizeOverride
392 Если (!bNeedsUpdate)
394   Завершает вызов без значения
397 Записывает в RuntimeType значение GetDenoiserRuntimeTypeFromCVar()
398 Записывает в RuntimeName значение CVarNNEDenoiserRuntimeName.GetValueOnGameThread()
399 Записывает в AssetName значение GetDenoiserAssetNameFromCVarAndSettings(Settings)
400 Записывает в TemporalAssetName значение GetDenoiserTemporalAssetNameFromCVarAndSettings(Settings)
401 Записывает в MaximumTileSizeOverride значение Settings->MaximumTileSizeOverride
403 Объявляет — TUniquePtr<FGenericDenoiser> Denoiser = CreateNNEDenoiserFromAsset<UNNEDenoiserAsset, FNNEDenoiserInputMappingData, FNNEDenoiserOutputMappingData>(AssetName, RuntimeType, RuntimeName, MaximumTileSizeOverride);
404 Если (Denoiser.IsValid())
406   Вызывает UE_LOGF(LogNNEDenoiser, Log, "Create denoiser from asset %ls...", *AssetName)
408   Записывает в DenoiserToSwap значение MakeUnique<FPathTracingDenoiser>(MoveTemp(Denoiser))
410 Иначе
412   Вызывает UE_LOGF(LogNNEDenoiser, Error, "Could not create denoiser from asset %ls!", *AssetName)
415 Объявляет — TUniquePtr<FGenericDenoiser> TemporalDenoiser = CreateNNEDenoiserFromAsset<UNNEDenoiserTemporalAsset, FNNEDenoiserTemporalInputMappingData, FNNEDenoiserTemporalOutputMappingData>(TemporalAssetName, RuntimeType, RuntimeName, MaximumTileSizeOverride);
416 Если (TemporalDenoiser.IsValid())
418   Вызывает UE_LOGF(LogNNEDenoiser, Log, "Create temporal denoiser from asset %ls...", *TemporalAssetName)
420   Записывает в SpatialTemporalDenoiserToSwap значение MakeUnique<FPathTracingSpatialTemporalDenoiser>(MoveTemp(TemporalDenoiser))
422 Иначе
424   Вызывает UE_LOGF(LogNNEDenoiser, Error, "Could not create temporal denoiser from asset %ls!", *TemporalAssetName)
```

<a id="sym-533038"></a>

## UE::NNEDenoiser::Private::FViewExtension::PreRenderViewFamily_RenderThread

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.cpp, строка 428 · function

```
void UE::NNEDenoiser::Private::FViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 428–451

```
430 Если (!bIsActive)
432   Вызывает UnregisterDenoiser(TEXT("NNEDenoiser"))
434 Иначе
436   Если (DenoiserToSwap.IsValid() || SpatialTemporalDenoiserToSwap.IsValid())
438     Вызывает UnregisterDenoiser(TEXT("NNEDenoiser"))
441   Если (DenoiserToSwap.IsValid())
443     Вызывает RegisterSpatialDenoiser(MoveTemp(DenoiserToSwap),TEXT("NNEDenoiser"))
446   Если (SpatialTemporalDenoiserToSwap.IsValid())
448     Вызывает RegisterSpatialTemporalDenoiser(MoveTemp(SpatialTemporalDenoiserToSwap), TEXT("NNEDenoiser"))
```

<a id="sym-533039"></a>

## UE::NNEDenoiser::Private::FViewExtension::FViewExtension

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.h, строка 20 · prototype

```
UE::NNEDenoiser::Private::FViewExtension::FViewExtension(const FAutoRegister & AutoRegister)
```

[Разбор связанной реализации](symbols-0534.md#sym-533035)

<a id="sym-533040"></a>

## UE::NNEDenoiser::Private::FViewExtension::~FViewExtension

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.h, строка 21 · prototype

```
UE::NNEDenoiser::Private::FViewExtension::~FViewExtension()
```

[Разбор связанной реализации](symbols-0534.md#sym-533036)

<a id="sym-533041"></a>

## UE::NNEDenoiser::Private::FViewExtension::BeginRenderViewFamily

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.h, строка 23 · prototype

```
void UE::NNEDenoiser::Private::FViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0534.md#sym-533037)

<a id="sym-533042"></a>

## UE::NNEDenoiser::Private::FViewExtension::PreRenderViewFamily_RenderThread

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Private/NNEDenoiserViewExtension.h, строка 25 · prototype

```
void UE::NNEDenoiser::Private::FViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0534.md#sym-533038)

<a id="sym-533043"></a>

## FNNEDenoiserBaseMappingData::GENERATED_USTRUCT_BODY

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 49 · prototype

```
FNNEDenoiserBaseMappingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-533044"></a>

## FNNEDenoiserInputMappingData::GENERATED_USTRUCT_BODY

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 69 · prototype

```
FNNEDenoiserInputMappingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-533045"></a>

## FNNEDenoiserOutputMappingData::GENERATED_USTRUCT_BODY

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 80 · prototype

```
FNNEDenoiserOutputMappingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-533046"></a>

## FNNEDenoiserTemporalInputMappingData::GENERATED_USTRUCT_BODY

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 91 · prototype

```
FNNEDenoiserTemporalInputMappingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-533047"></a>

## FNNEDenoiserTemporalOutputMappingData::GENERATED_USTRUCT_BODY

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 107 · prototype

```
FNNEDenoiserTemporalOutputMappingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-533048"></a>

## UE::NNEDenoiser::ToResourceName

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 117 · prototype

```
EResourceName UE::NNEDenoiser::ToResourceName(EInputResourceName Name)
```

[Разбор связанной реализации](symbols-0533.md#sym-532794)

<a id="sym-533049"></a>

## UE::NNEDenoiser::ToResourceName

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 118 · prototype

```
EResourceName UE::NNEDenoiser::ToResourceName(EOutputResourceName Name)
```

[Разбор связанной реализации](symbols-0533.md#sym-532795)

<a id="sym-533050"></a>

## UE::NNEDenoiser::ToResourceName

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 119 · prototype

```
EResourceName UE::NNEDenoiser::ToResourceName(ETemporalInputResourceName Name)
```

[Разбор связанной реализации](symbols-0533.md#sym-532796)

<a id="sym-533051"></a>

## UE::NNEDenoiser::ToResourceName

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserIOMappingData.h, строка 120 · prototype

```
EResourceName UE::NNEDenoiser::ToResourceName(ETemporalOutputResourceName Name)
```

[Разбор связанной реализации](symbols-0533.md#sym-532797)

<a id="sym-533052"></a>

## UNNEDenoiserSettings::UNNEDenoiserSettings

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserSettings.h, строка 29 · prototype

```
UE_API UNNEDenoiserSettings::UNNEDenoiserSettings()
```

[Разбор связанной реализации](symbols-0533.md#sym-532976)

<a id="sym-533053"></a>

## UNNEDenoiserSettings::PostInitProperties

Plugins/NNE/NNEDenoiser/Source/NNEDenoiser/Public/NNEDenoiserSettings.h, строка 31 · prototype

```
UE_API void UNNEDenoiserSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0533.md#sym-532977)

<a id="sym-533054"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 23 · prototype

```
UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::DECLARE_EXPORTED_GLOBAL_SHADER(FAutoExposureDownsampleCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533055"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 29 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::SHADER_PARAMETER(int32,InputTextureWidth)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533056"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 38 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533078)

<a id="sym-533057"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 51 · prototype

```
UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::DECLARE_EXPORTED_GLOBAL_SHADER(FAutoExposureReduceCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533058"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 57 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::SHADER_PARAMETER(int32,InputSize)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533059"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 65 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533079)

<a id="sym-533060"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 70 · prototype

```
UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::DECLARE_EXPORTED_GLOBAL_SHADER(FAutoExposureReduceFinalCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533061"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 76 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::SHADER_PARAMETER(int32,InputSize)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533062"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersAutoExposureCS.h, строка 83 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533080)

<a id="sym-533063"></a>

## UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersDefaultIOProcessCS.h, строка 32 · prototype

```
UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::DECLARE_EXPORTED_GLOBAL_SHADER(FDefaultIOProcessCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533064"></a>

## UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersDefaultIOProcessCS.h, строка 41 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::SHADER_PARAMETER(int32,Width)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533065"></a>

## UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersDefaultIOProcessCS.h, строка 48 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533082)

<a id="sym-533066"></a>

## UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersMappedCopyCS.h, строка 36 · prototype

```
UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::DECLARE_EXPORTED_GLOBAL_SHADER(FTextureBufferMappedCopyCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533067"></a>

## UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersMappedCopyCS.h, строка 47 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::SHADER_PARAMETER(int32,Width)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533068"></a>

## UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersMappedCopyCS.h, строка 55 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533088)

<a id="sym-533069"></a>

## UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersMappedCopyCS.h, строка 60 · prototype

```
UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::DECLARE_EXPORTED_GLOBAL_SHADER(FBufferTextureMappedCopyCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533070"></a>

## UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersMappedCopyCS.h, строка 71 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::SHADER_PARAMETER(int32,Width)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533071"></a>

## UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersMappedCopyCS.h, строка 79 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533089)

<a id="sym-533072"></a>

## UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersTransferFunctionOidnCS.h, строка 29 · prototype

```
UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::DECLARE_EXPORTED_GLOBAL_SHADER(FTransferFunctionOidnCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-533073"></a>

## UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::SHADER_PARAMETER

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersTransferFunctionOidnCS.h, строка 38 · prototype

```
FParameters, UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::SHADER_PARAMETER(int32,Width)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-533074"></a>

## UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Internal/NNEDenoiserShadersTransferFunctionOidnCS.h, строка 48 · prototype

```
UE_API bool UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0534.md#sym-533095)

<a id="sym-533075"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersAutoExposureCS.cpp, строка 9 · function

```
void UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 9–14

```
11 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
12 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FAutoExposureDownsampleConstants::THREAD_GROUP_SIZE)
13 Вызывает OutEnvironment.SetDefine(TEXT("MAX_FLT"), MAX_FLT)
```

<a id="sym-533076"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersAutoExposureCS.cpp, строка 16 · function

```
void UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 16–21

```
18 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
19 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FAutoExposureReduceConstants::THREAD_GROUP_SIZE)
20 Вызывает OutEnvironment.SetDefine(TEXT("EPS"), FAutoExposureReduceConstants::EPS)
```

<a id="sym-533077"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersAutoExposureCS.cpp, строка 23 · function

```
void UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 23–28

```
25 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
26 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FAutoExposureReduceConstants::THREAD_GROUP_SIZE)
27 Вызывает OutEnvironment.SetDefine(TEXT("KEY"), FAutoExposureReduceConstants::KEY)
```

<a id="sym-533078"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersAutoExposureCS.cpp, строка 30 · function

```
bool UE::NNEDenoiserShaders::Internal::FAutoExposureDownsampleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-533079"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersAutoExposureCS.cpp, строка 35 · function

```
bool UE::NNEDenoiserShaders::Internal::FAutoExposureReduceCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-533080"></a>

## UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersAutoExposureCS.cpp, строка 40 · function

```
bool UE::NNEDenoiserShaders::Internal::FAutoExposureReduceFinalCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-533081"></a>

## UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersDefaultIOProcessCS.cpp, строка 8 · function

```
void UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–13

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
11 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FDefaultIOProcessConstants::THREAD_GROUP_SIZE)
12 Вызывает OutEnvironment.SetDefine(TEXT("MAX_FLT"), MAX_FLT)
```

<a id="sym-533082"></a>

## UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersDefaultIOProcessCS.cpp, строка 15 · function

```
bool UE::NNEDenoiserShaders::Internal::FDefaultIOProcessCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-533083"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNEDenoiserShaders,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-533084"></a>

## UE::NNEDenoiserShaders::Internal::CommonModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersMappedCopyCS.cpp, строка 8 · function

```
void UE::NNEDenoiserShaders::Internal::CommonModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–13

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
11 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FMappedCopyConstants::THREAD_GROUP_SIZE)
12 Вызывает OutEnvironment.SetDefine(TEXT("MAX_NUM_MAPPED_CHANNELS"), FMappedCopyConstants::MAX_NUM_MAPPED_CHANNELS)
```

<a id="sym-533085"></a>

## UE::NNEDenoiserShaders::Internal::CommonShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersMappedCopyCS.cpp, строка 16 · function

```
bool UE::NNEDenoiserShaders::Internal::CommonShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 16–36

```
18 Если (!ShouldCompileRayTracingShadersForProject(Parameters.Platform))
20   Возвращает false
23 Объявляет — typename GlobalShaderType::FPermutationDomain PermutationVector(Parameters.PermutationId);
24 Если (PermutationVector.template Get<typename GlobalShaderType::FInputDataType>() != EDataType::Half && PermutationVector.template Get<typename GlobalShaderType::FInputDataType>() != EDataType::Float)
27   Возвращает false
29 Если (PermutationVector.template Get<typename GlobalShaderType::FOutputDataType>() != EDataType::Half && PermutationVector.template Get<typename GlobalShaderType::FOutputDataType>() != EDataType::Float)
32   Возвращает false
35 Возвращает true
```

<a id="sym-533086"></a>

## UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersMappedCopyCS.cpp, строка 38 · function

```
void UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 38–43

```
40 Вызывает CommonModifyCompilationEnvironment(InParameters, OutEnvironment)
41 Вызывает OutEnvironment.SetDefine(TEXT("INTRINSIC_INPUT_TYPE"), 0)
42 Вызывает OutEnvironment.SetDefine(TEXT("INTRINSIC_OUTPUT_TYPE"), 1)
```

<a id="sym-533087"></a>

## UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersMappedCopyCS.cpp, строка 45 · function

```
void UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 45–50

```
47 Вызывает CommonModifyCompilationEnvironment(InParameters, OutEnvironment)
48 Вызывает OutEnvironment.SetDefine(TEXT("INTRINSIC_INPUT_TYPE"), 1)
49 Вызывает OutEnvironment.SetDefine(TEXT("INTRINSIC_OUTPUT_TYPE"), 0)
```

<a id="sym-533088"></a>

## UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersMappedCopyCS.cpp, строка 52 · function

```
bool UE::NNEDenoiserShaders::Internal::FTextureBufferMappedCopyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 52–55

```
54 Возвращает CommonShouldCompilePermutation<FTextureBufferMappedCopyCS>(Parameters)
```

<a id="sym-533089"></a>

## UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersMappedCopyCS.cpp, строка 57 · function

```
bool UE::NNEDenoiserShaders::Internal::FBufferTextureMappedCopyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 57–60

```
59 Возвращает CommonShouldCompilePermutation<FBufferTextureMappedCopyCS>(Parameters)
```

<a id="sym-533090"></a>

## DEFINE_LOG_CATEGORY

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogNNEDenoiserShaders)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-533091"></a>

## FNNEDenoiserShadersModule::StartupModule

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersModule.cpp, строка 16 · function

```
void FNNEDenoiserShadersModule::StartupModule()
```

AST · строки 16–29

```
18 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("NNEDenoiser"));
19 Если (Plugin.IsValid())
21   Объявляет — const FString ShadersDir = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders"));
23   Вызывает AddShaderSourceDirectoryMapping(TEXT("/NNEDenoiserShaders"), ShadersDir)
25 Иначе
27   Вызывает UE_LOGF(LogNNEDenoiserShaders, Warning, "Shaders directory not added. Failed to find NNEDenoiser plugin")
```

<a id="sym-533092"></a>

## FNNEDenoiserShadersModule::ShutdownModule

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersModule.cpp, строка 31 · function

```
void FNNEDenoiserShadersModule::ShutdownModule()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-533093"></a>

## IMPLEMENT_MODULE

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FNNEDenoiserShadersModule,NNEDenoiserShaders)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-533094"></a>

## UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::ModifyCompilationEnvironment

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersTransferFunctionOidnCS.cpp, строка 8 · function

```
void UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 8–13

```
10 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
11 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), FTransferFunctionOidnConstants::THREAD_GROUP_SIZE)
12 Вызывает OutEnvironment.SetDefine(TEXT("MAX_FLT"), MAX_FLT)
```

<a id="sym-533095"></a>

## UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::ShouldCompilePermutation

Plugins/NNE/NNEDenoiser/Source/NNEDenoiserShaders/Private/NNEDenoiserShadersTransferFunctionOidnCS.cpp, строка 15 · function

```
bool UE::NNEDenoiserShaders::Internal::FTransferFunctionOidnCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-533096"></a>

## DEFINE_LOG_CATEGORY

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeORT)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-533097"></a>

## UE::NNERuntimeORT::Private::Details::MakeOnnxDataDescriptor

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 31 · function

```
FOnnxDataDescriptor UE::NNERuntimeORT::Private::Details::MakeOnnxDataDescriptor(TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData)
```

AST · строки 31–58

```
33 Объявляет — FOnnxDataDescriptor OnnxDataDescriptor = {};
34 Записывает в OnnxDataDescriptor.OnnxModelDataSize значение FileData.Num()
36 Если (AdditionalFileData.Contains(OnnxExternalDataDescriptorKey))
38   Объявляет — TConstArrayView<uint8> OnnxExternalDataDescriptorBuffer = AdditionalFileData[OnnxExternalDataDescriptorKey];
39   Объявляет — FMemoryReaderView OnnxExternalDataDescriptorReader(OnnxExternalDataDescriptorBuffer, /*bIsPersistent = */true);
40   Объявляет — TMap<FString, int64> ExternalDataSizes;
42   Операция — OnnxExternalDataDescriptorReader << ExternalDataSizes
44   Объявляет — int64 CurrentBucketOffset = OnnxDataDescriptor.OnnxModelDataSize;
45   Перебор — for (const auto& Element : ExternalDataSizes)
47     Объявляет — const FString DataFilePath = Element.Key;
48     Объявляет — FOnnxAdditionalDataDescriptor DataDescriptor;
49     Записывает в DataDescriptor.Path значение DataFilePath
50     Записывает в DataDescriptor.Offset значение CurrentBucketOffset
51     Записывает в DataDescriptor.Size значение Element.Value
53     Вызывает OnnxDataDescriptor.AdditionalDataDescriptors.Emplace(DataDescriptor)
54     Обновляет CurrentBucketOffset операцией += с Element.Value
57 Возвращает OnnxDataDescriptor
```

<a id="sym-533098"></a>

## UE::NNERuntimeORT::Private::Details::WriteOnnxModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 60 · function

```
void UE::NNERuntimeORT::Private::Details::WriteOnnxModelData(FMemoryWriter64 Writer,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData)
```

AST · строки 60–75

```
62 Объявляет — FOnnxDataDescriptor Descriptor = MakeOnnxDataDescriptor(FileData, AdditionalFileData);
63 Вызывает check(FileData.Num() == Descriptor.OnnxModelDataSize)
64 Операция — Writer << Descriptor
66 Вызывает Writer.Serialize(const_cast<uint8*>(FileData.GetData()), FileData.Num())
68 Если (!Descriptor.AdditionalDataDescriptors.IsEmpty())
72   Вызывает check(AdditionalFileData.Contains(OnnxExternalDataBytesKey))
73   Вызывает Writer.Serialize(const_cast<uint8*>(AdditionalFileData[OnnxExternalDataBytesKey].GetData()), AdditionalFileData[OnnxExternalDataBytesKey].Num())
```

<a id="sym-533099"></a>

## UE::NNERuntimeORT::Private::Details::IsAvailableGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 77 · function

```
bool UE::NNERuntimeORT::Private::Details::IsAvailableGPU(bool bIsDirectMLAvailable)
```

AST · строки 77–84

```
79 Объявляет — static bool bIsD3D12Available = []() -> bool { return UE::NNERuntimeORT::Private::IsD3D12Available(); }();
83 Возвращает bIsDirectMLAvailable && bIsD3D12Available
```

<a id="sym-533100"></a>

## UE::NNERuntimeORT::Private::Details::IsAvailableGPU::__anon56d8480d0102

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 80 · function

```
bool UE::NNERuntimeORT::Private::Details::IsAvailableGPU::__anon56d8480d0102()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает UE::NNERuntimeORT::Private::IsD3D12Available()
```

<a id="sym-533101"></a>

## UE::NNERuntimeORT::Private::Details::IsAvailableRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 85 · function

```
bool UE::NNERuntimeORT::Private::Details::IsAvailableRDG(bool bIsDirectMLAvailable)
```

AST · строки 85–92

```
87 Объявляет — static bool bIsRHID3D12Available = []() -> bool { return UE::NNERuntimeORT::Private::IsRHID3D12Available(); }();
91 Возвращает bIsDirectMLAvailable && bIsRHID3D12Available
```

<a id="sym-533102"></a>

## UE::NNERuntimeORT::Private::Details::IsAvailableRDG::__anon56d8480d0202

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 88 · function

```
bool UE::NNERuntimeORT::Private::Details::IsAvailableRDG::__anon56d8480d0202()
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — []
89 Возвращает UE::NNERuntimeORT::Private::IsRHID3D12Available()
```

<a id="sym-533103"></a>

## UNNERuntimeORTCpu::CanCreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 95 · function

```
UNNERuntimeORTCpu::ECanCreateModelDataStatus UNNERuntimeORTCpu::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 95–98

```
97 Возвращает (!FileData.IsEmpty() && FileType.Compare("onnx", ESearchCase::IgnoreCase) == 0) ? ECanCreateModelDataStatus::Ok : ECanCreateModelDataStatus::FailFileIdNotSupported
```

<a id="sym-533104"></a>

## UNNERuntimeORTCpu::CreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 100 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeORTCpu::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 100–141

```
102 Объявляет — using namespace UE::NNERuntimeORT::Private;
104 Если (CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
106   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Cannot create the CPU model data with id %ls (Filetype: %ls)", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
107   Возвращает {}
110 Объявляет — TConstArrayView64<uint8> OptimizedModelView = FileData;
111 Объявляет — TArray64<uint8> OptimizedModelBuffer;
114 Если (AdditionalFileData.IsEmpty())
117   Если (GraphOptimizationLevel OptimizationLevel = GetGraphOptimizationLevelForCPU(false, IsRunningCookCommandlet()); OptimizationLevel > GraphOptimizationLevel::ORT_DISABLE_ALL)
119     Объявляет — TUniquePtr<Ort::SessionOptions> SessionOptions = CreateSessionOptionsDefault(Environment.ToSharedRef());
120     Вызывает SessionOptions->SetGraphOptimizationLevel(OptimizationLevel)
121     Вызывает SessionOptions->EnableCpuMemArena()
123     Если (!OptimizeModel(Environment.ToSharedRef(), *SessionOptions, FileData, OptimizedModelBuffer))
125       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to optimize model for CPU with id %ls, model data will not be available", *FileId.ToString(EGuidFormats::Digits).ToLower())
126       Возвращает {}
129     Записывает в OptimizedModelView значение OptimizedModelBuffer
133 Объявляет — TArray64<uint8> Result;
134 Объявляет — FMemoryWriter64 Writer(Result, /*bIsPersitent =*/ true);
135 Операция — Writer << UNNERuntimeORTCpu::GUID
136 Операция — Writer << UNNERuntimeORTCpu::Version
138 Вызывает Details::WriteOnnxModelData(Writer, OptimizedModelView, AdditionalFileData)
140 Возвращает MakeShared<UE::NNE::FSharedModelData>(MakeSharedBufferFromArray(MoveTemp(Result)), 0)
```

<a id="sym-533105"></a>

## UNNERuntimeORTCpu::GetModelDataIdentifier

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 143 · function

```
FString UNNERuntimeORTCpu::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 143–146

```
145 Возвращает FileId.ToString(EGuidFormats::Digits) + "-" + UNNERuntimeORTCpu::GUID.ToString(EGuidFormats::Digits) + "-" + FString::FromInt(UNNERuntimeORTCpu::Version)
```

<a id="sym-533106"></a>

## UNNERuntimeORTCpu::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 148 · function

```
void UNNERuntimeORTCpu::Init(TSharedRef<UE::NNERuntimeORT::Private::FEnvironment> InEnvironment)
```

Выполняет присваивание Environment из InEnvironment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в Environment значение InEnvironment
```

<a id="sym-533107"></a>

## UNNERuntimeORTCpu::GetRuntimeName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 153 · function

```
FString UNNERuntimeORTCpu::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeORTCpu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает TEXT("NNERuntimeORTCpu")
```

<a id="sym-533108"></a>

## UNNERuntimeORTCpu::CanCreateModelCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 158 · function

```
UNNERuntimeORTCpu::ECanCreateModelCPUStatus UNNERuntimeORTCpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 158–182

```
160 Вызывает check(ModelData != nullptr)
162 Объявляет — constexpr int32 GuidSize = sizeof(UNNERuntimeORTCpu::GUID);
163 Объявляет — constexpr int32 VersionSize = sizeof(UNNERuntimeORTCpu::Version);
164 Объявляет — const TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
166 Если (!SharedData.IsValid())
168   Возвращает ECanCreateModelCPUStatus::Fail
171 Объявляет — TConstArrayView64<uint8> Data = SharedData->GetView();
173 Если (Data.Num() <= GuidSize + VersionSize)
175   Возвращает ECanCreateModelCPUStatus::Fail
178 Объявляет — bool bResult = FGenericPlatformMemory::Memcmp(&(Data[0]), &(UNNERuntimeORTCpu::GUID), GuidSize) == 0;
179 Обновляет bResult операцией &= с FGenericPlatformMemory::Memcmp(&(Data[GuidSize]), &(UNNERuntimeORTCpu::Version), VersionSize) == 0
181 Возвращает bResult ? ECanCreateModelCPUStatus::Ok : ECanCreateModelCPUStatus::Fail
```

<a id="sym-533109"></a>

## UNNERuntimeORTCpu::CreateModelCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 184 · function

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeORTCpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 184–197

```
186 Вызывает check(ModelData != nullptr)
188 Если (CanCreateModelCPU(ModelData) != ECanCreateModelCPUStatus::Ok)
190   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Cannot create a CPU model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
191   Возвращает TSharedPtr<UE::NNE::IModelCPU>()
194 Объявляет — const TSharedRef<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName()).ToSharedRef();
196 Возвращает MakeShared<UE::NNERuntimeORT::Private::FModelORTCpu>(Environment.ToSharedRef(), SharedData)
```

<a id="sym-533110"></a>

## FNNERuntimeORTDmlImpl::FNNERuntimeORTDmlImpl

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 214 · prototype

```
FNNERuntimeORTDmlImpl::FNNERuntimeORTDmlImpl()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533111"></a>

## FNNERuntimeORTDmlImpl::~FNNERuntimeORTDmlImpl

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 215 · prototype

```
FNNERuntimeORTDmlImpl::~FNNERuntimeORTDmlImpl()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533112"></a>

## FNNERuntimeORTDmlImpl::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 217 · function

```
void FNNERuntimeORTDmlImpl::Init(TSharedRef<UE::NNERuntimeORT::Private::FEnvironment> InEnvironment,bool bInDirectMLAvailable)
```

AST · строки 217–221

```
219 Записывает в Environment значение InEnvironment
220 Записывает в bIsDirectMLAvailable значение bInDirectMLAvailable
```

<a id="sym-533113"></a>

## FNNERuntimeORTDmlImpl::GetRuntimeName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 223 · function

```
FString FNNERuntimeORTDmlImpl::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeORTDml". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает TEXT("NNERuntimeORTDml")
```

<a id="sym-533114"></a>

## FNNERuntimeORTDmlImpl::CanCreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 228 · function

```
ECanCreateModelDataStatus FNNERuntimeORTDmlImpl::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 228–231

```
230 Возвращает (!FileData.IsEmpty() && FileType.Compare("onnx", ESearchCase::IgnoreCase) == 0) ? ECanCreateModelDataStatus::Ok : ECanCreateModelDataStatus::FailFileIdNotSupported
```

<a id="sym-533115"></a>

## FNNERuntimeORTDmlImpl::CreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 233 · function

```
TSharedPtr<UE::NNE::FSharedModelData> FNNERuntimeORTDmlImpl::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 233–275

```
235 Объявляет — using namespace UE::NNERuntimeORT::Private;
237 Если (CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
239   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Cannot create the Dml model data with id %ls (Filetype: %ls)", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
240   Возвращает {}
243 Объявляет — TConstArrayView64<uint8> OptimizedModelView = FileData;
244 Объявляет — TArray64<uint8> OptimizedModelBuffer;
247 Если (AdditionalFileData.IsEmpty())
249   Если (GraphOptimizationLevel OptimizationLevel = GetGraphOptimizationLevelForDML(false, IsRunningCookCommandlet()); OptimizationLevel > GraphOptimizationLevel::ORT_DISABLE_ALL)
251     Объявляет — TUniquePtr<Ort::SessionOptions> SessionOptions = CreateSessionOptionsDefault(Environment.ToSharedRef());
252     Вызывает SessionOptions->SetGraphOptimizationLevel(OptimizationLevel)
253     Вызывает SessionOptions->SetExecutionMode(ExecutionMode::ORT_SEQUENTIAL)
254     Вызывает SessionOptions->DisableMemPattern()
256     Если (!OptimizeModel(Environment.ToSharedRef(), *SessionOptions, FileData, OptimizedModelBuffer))
258       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to optimize model for DirectML with id %ls, model data will not be available", *FileId.ToString(EGuidFormats::Digits).ToLower())
260       Возвращает {}
263     Записывает в OptimizedModelView значение OptimizedModelBuffer
267 Объявляет — TArray64<uint8> Result;
268 Объявляет — FMemoryWriter64 Writer(Result, /*bIsPersitent =*/ true);
269 Операция — Writer << GUID
270 Операция — Writer << Version
272 Вызывает Details::WriteOnnxModelData(Writer, OptimizedModelView, AdditionalFileData)
274 Возвращает MakeShared<UE::NNE::FSharedModelData>(MakeSharedBufferFromArray(MoveTemp(Result)), 0)
```

<a id="sym-533116"></a>

## FNNERuntimeORTDmlImpl::GetModelDataIdentifier

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 277 · function

```
FString FNNERuntimeORTDmlImpl::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 277–280

```
279 Возвращает FileId.ToString(EGuidFormats::Digits) + "-" + GUID.ToString(EGuidFormats::Digits) + "-" + FString::FromInt(Version)
```

<a id="sym-533117"></a>

## FNNERuntimeORTDmlImpl::CanCreateModelGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 282 · function

```
ECanCreateModelGPUStatus FNNERuntimeORTDmlImpl::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 282–290

```
284 Если (!ensureMsgf(UE::NNERuntimeORT::Private::Details::IsAvailableGPU(bIsDirectMLAvailable), TEXT("GPU interface should not be available!")))
286   Возвращает ECanCreateModelCommonStatus::Fail
289 Возвращает CanCreateModelCommon(ModelData, false) == ECanCreateModelCommonStatus::Ok ? ECanCreateModelGPUStatus::Ok : ECanCreateModelGPUStatus::Fail
```

<a id="sym-533118"></a>

## FNNERuntimeORTDmlImpl::CreateModelGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 292 · function

```
TSharedPtr<UE::NNE::IModelGPU> FNNERuntimeORTDmlImpl::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 292–309

```
294 Ветка препроцессора — #if PLATFORM_WINDOWS
295   Вызывает check(ModelData)
297   Если (CanCreateModelGPU(ModelData) != ECanCreateModelGPUStatus::Ok)
299     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Cannot create a GPU model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
300     Возвращает {}
303   Объявляет — const TSharedRef<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName()).ToSharedRef();
305   Возвращает MakeShared<UE::NNERuntimeORT::Private::FModelORTDmlGPU>(Environment.ToSharedRef(), SharedData)
306   Ветка препроцессора — #else // PLATFORM_WINDOWS
307     Возвращает TSharedPtr<UE::NNE::IModelGPU>()
```

<a id="sym-533119"></a>

## FNNERuntimeORTDmlImpl::CanCreateModelRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 311 · function

```
ECanCreateModelRDGStatus FNNERuntimeORTDmlImpl::CanCreateModelRDG(TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 311–319

```
313 Если (!ensureMsgf(UE::NNERuntimeORT::Private::Details::IsAvailableRDG(bIsDirectMLAvailable), TEXT("RDG interface should not be available!")))
315   Возвращает ECanCreateModelCommonStatus::Fail
318 Возвращает CanCreateModelCommon(ModelData) == ECanCreateModelCommonStatus::Ok ? ECanCreateModelRDGStatus::Ok : ECanCreateModelRDGStatus::Fail
```

<a id="sym-533120"></a>

## FNNERuntimeORTDmlImpl::CreateModelRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 321 · function

```
TSharedPtr<UE::NNE::IModelRDG> FNNERuntimeORTDmlImpl::CreateModelRDG(TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 321–338

```
323 Ветка препроцессора — #if PLATFORM_WINDOWS
324   Вызывает check(ModelData)
326   Если (CanCreateModelRDG(ModelData) != ECanCreateModelRDGStatus::Ok)
328     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Cannot create a RDG model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
329     Возвращает {}
332   Объявляет — const TSharedRef<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName()).ToSharedRef();
334   Возвращает MakeShared<UE::NNERuntimeORT::Private::FModelORTDmlRDG>(Environment.ToSharedRef(), SharedData)
335   Ветка препроцессора — #else // PLATFORM_WINDOWS
336     Возвращает {}
```

<a id="sym-533121"></a>

## FNNERuntimeORTDmlImpl::CanCreateModelCommon

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 341 · function

```
ECanCreateModelCommonStatus FNNERuntimeORTDmlImpl::CanCreateModelCommon(const TObjectPtr<UNNEModelData> ModelData,bool bRHID3D12Required=true) const
```

AST · строки 341–372

```
343 Ветка препроцессора — #if PLATFORM_WINDOWS
344   Вызывает check(ModelData != nullptr)
346   Объявляет — constexpr int32 GuidSize = sizeof(GUID);
347   Объявляет — constexpr int32 VersionSize = sizeof(Version);
348   Объявляет — const TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
350   Если (!SharedData.IsValid())
352     Возвращает ECanCreateModelCommonStatus::Fail
355   Объявляет — TConstArrayView64<uint8> Data = SharedData->GetView();
357   Если (Data.Num() <= GuidSize + VersionSize)
359     Возвращает ECanCreateModelCommonStatus::Fail
362   Объявляет — static const FGuid DeprecatedGUID = FGuid((int32)'O', (int32)'G', (int32)'P', (int32)'U');
364   Объявляет — bool bResult = FGenericPlatformMemory::Memcmp(&(Data[0]), &(GUID), GuidSize) == 0;
365   Обновляет bResult операцией |= с FGenericPlatformMemory::Memcmp(&(Data[0]), &(DeprecatedGUID), GuidSize) == 0
366   Обновляет bResult операцией &= с FGenericPlatformMemory::Memcmp(&(Data[GuidSize]), &(Version), VersionSize) == 0
368   Возвращает bResult ? ECanCreateModelCommonStatus::Ok : ECanCreateModelCommonStatus::Fail
369   Ветка препроцессора — #else // PLATFORM_WINDOWS
370     Возвращает ECanCreateModelCommonStatus::Fail
```

<a id="sym-533122"></a>

## UNNERuntimeORTDmlProxy::UNNERuntimeORTDmlProxy

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 380 · function

```
UNNERuntimeORTDmlProxy::UNNERuntimeORTDmlProxy()
```

AST · строки 380–383

```
382 Записывает в Impl значение MakeUnique<FNNERuntimeORTDmlImpl>()
```

<a id="sym-533123"></a>

## UNNERuntimeORTDmlProxy::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 385 · function

```
void UNNERuntimeORTDmlProxy::Init(TSharedRef<UE::NNERuntimeORT::Private::FEnvironment> InEnvironment,bool bInDirectMLAvailable)
```

Передаёт управление Impl->Init с аргументами InEnvironment, bInDirectMLAvailable. Сам вызов записан как отдельная инструкция.

AST · строки 385–385

```
385 Вызывает Impl->Init(InEnvironment, bInDirectMLAvailable)
```

<a id="sym-533124"></a>

## UNNERuntimeORTDmlProxy::GetRuntimeName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 387 · function

```
FString UNNERuntimeORTDmlProxy::GetRuntimeName() const
```

Возвращает результат Impl->GetRuntimeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает Impl->GetRuntimeName()
```

<a id="sym-533125"></a>

## UNNERuntimeORTDmlProxy::CanCreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 389 · function

```
UNNERuntimeORTDmlProxy::ECanCreateModelDataStatus UNNERuntimeORTDmlProxy::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

Возвращает результат Impl->CanCreateModelData с аргументами FileType, FileData, AdditionalFileData, FileId, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает Impl->CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform)
```

<a id="sym-533126"></a>

## UNNERuntimeORTDmlProxy::CreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 390 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeORTDmlProxy::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

Возвращает результат Impl->CreateModelData с аргументами FileType, FileData, AdditionalFileData, FileId, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает Impl->CreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform)
```

<a id="sym-533127"></a>

## UNNERuntimeORTDmlProxy::GetModelDataIdentifier

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 391 · function

```
FString UNNERuntimeORTDmlProxy::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

Возвращает результат Impl->GetModelDataIdentifier с аргументами FileType, FileData, AdditionalFileData, FileId, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает Impl->GetModelDataIdentifier(FileType, FileData, AdditionalFileData, FileId, TargetPlatform)
```

<a id="sym-533128"></a>

## UE::NNERuntimeORT::Private::MakeRuntimeDml

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.cpp, строка 396 · function

```
TWeakObjectPtr<UNNERuntimeORTDmlProxy> UE::NNERuntimeORT::Private::MakeRuntimeDml(bool bDirectMLAvailable)
```

AST · строки 396–426

```
403 Объявляет — const bool bRHID3D12Available = IsRHID3D12Available();
405 Объявляет — const bool bIsAvailableRDG = bDirectMLAvailable && bRHID3D12Available;
407 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "MakeRuntimeORTDml:")
408 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "  DirectML:  %ls", (bDirectMLAvailable ? TEXT("yes") : TEXT("no")))
409 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "  RHI D3D12: %ls", (bRHID3D12Available ? TEXT("yes") : TEXT("no")))
410 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "  D3D12:     n/a (checked in CanCreateModelGPU)")
412 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "Interface availability:")
413 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "  GPU: n/a (checked in CanCreateModelGPU)")
414 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "  RDG: %ls", (bIsAvailableRDG ? TEXT("yes") : TEXT("no")))
416 Если (bIsAvailableRDG)
416   Возвращает NewObject<UNNERuntimeORTDml_GPU_RDG>()
417 Иначе
417   Если (bDirectMLAvailable)
417     Возвращает NewObject<UNNERuntimeORTDml_GPU>()
419 Ветка препроцессора — #if WITH_EDITOR
420   Вызывает UE_LOGF(LogNNERuntimeORT, Log, "NNERuntimeORTDml can only cook!")
421   Возвращает NewObject<UNNERuntimeORTDmlProxy>()
422   Ветка препроцессора — #else
423     Вызывает UE_LOGF(LogNNERuntimeORT, Log, "NNERuntimeORTDml is not available!")
424     Возвращает {}
```

<a id="sym-533129"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeORT,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-533130"></a>

## UNNERuntimeORTCpu::~UNNERuntimeORTCpu

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 34 · prototype

```
UNNERuntimeORTCpu::~UNNERuntimeORTCpu()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533131"></a>

## UNNERuntimeORTCpu::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 36 · prototype

```
void UNNERuntimeORTCpu::Init(TSharedRef<UE::NNERuntimeORT::Private::FEnvironment> InEnvironment)
```

[Разбор связанной реализации](symbols-0534.md#sym-533106)

<a id="sym-533132"></a>

## UNNERuntimeORTCpu::GetRuntimeName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 38 · prototype

```
FString UNNERuntimeORTCpu::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533107)

<a id="sym-533133"></a>

## UNNERuntimeORTCpu::CanCreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 40 · prototype

```
ECanCreateModelDataStatus UNNERuntimeORTCpu::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533103)

<a id="sym-533134"></a>

## UNNERuntimeORTCpu::CreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 41 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeORTCpu::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0534.md#sym-533104)

<a id="sym-533135"></a>

## UNNERuntimeORTCpu::GetModelDataIdentifier

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 42 · prototype

```
FString UNNERuntimeORTCpu::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533105)

<a id="sym-533136"></a>

## UNNERuntimeORTCpu::CanCreateModelCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 44 · prototype

```
ECanCreateModelCPUStatus UNNERuntimeORTCpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533108)

<a id="sym-533137"></a>

## UNNERuntimeORTCpu::CreateModelCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 45 · prototype

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeORTCpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0534.md#sym-533109)

<a id="sym-533138"></a>

## INNERuntimeORTDmlImpl::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 51 · prototype

```
void INNERuntimeORTDmlImpl::Init(TSharedRef<UE::NNERuntimeORT::Private::FEnvironment> InEnvironment,bool bInDirectMLAvailable)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-533139"></a>

## UNNERuntimeORTDmlProxy::UNNERuntimeORTDmlProxy

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 60 · prototype

```
UNNERuntimeORTDmlProxy::UNNERuntimeORTDmlProxy()
```

[Разбор связанной реализации](symbols-0534.md#sym-533122)

<a id="sym-533140"></a>

## UNNERuntimeORTDmlProxy::~UNNERuntimeORTDmlProxy

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 61 · prototype

```
UNNERuntimeORTDmlProxy::~UNNERuntimeORTDmlProxy()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533141"></a>

## UNNERuntimeORTDmlProxy::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 63 · prototype

```
void UNNERuntimeORTDmlProxy::Init(TSharedRef<UE::NNERuntimeORT::Private::FEnvironment> InEnvironment,bool bInDirectMLAvailable)
```

[Разбор связанной реализации](symbols-0534.md#sym-533123)

<a id="sym-533142"></a>

## UNNERuntimeORTDmlProxy::GetRuntimeName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 65 · prototype

```
FString UNNERuntimeORTDmlProxy::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533124)

<a id="sym-533143"></a>

## UNNERuntimeORTDmlProxy::CanCreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 67 · prototype

```
ECanCreateModelDataStatus UNNERuntimeORTDmlProxy::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533125)

<a id="sym-533144"></a>

## UNNERuntimeORTDmlProxy::CreateModelData

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 68 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeORTDmlProxy::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0534.md#sym-533126)

<a id="sym-533145"></a>

## UNNERuntimeORTDmlProxy::GetModelDataIdentifier

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 69 · prototype

```
FString UNNERuntimeORTDmlProxy::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0534.md#sym-533127)

<a id="sym-533146"></a>

## UNNERuntimeORTDml_GPU_RDG::CanCreateModelGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 81 · function

```
ECanCreateModelGPUStatus UNNERuntimeORTDml_GPU_RDG::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

Возвращает результат Impl->CanCreateModelGPU с аргументами ModelData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Impl->CanCreateModelGPU(ModelData)
```

<a id="sym-533147"></a>

## UNNERuntimeORTDml_GPU_RDG::CreateModelGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 82 · function

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeORTDml_GPU_RDG::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

Возвращает результат Impl->CreateModelGPU с аргументами ModelData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Impl->CreateModelGPU(ModelData)
```

<a id="sym-533148"></a>

## UNNERuntimeORTDml_GPU_RDG::CanCreateModelRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 84 · function

```
ECanCreateModelRDGStatus UNNERuntimeORTDml_GPU_RDG::CanCreateModelRDG(TObjectPtr<UNNEModelData> ModelData) const
```

Возвращает результат Impl->CanCreateModelRDG с аргументами ModelData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает Impl->CanCreateModelRDG(ModelData)
```

<a id="sym-533149"></a>

## UNNERuntimeORTDml_GPU_RDG::CreateModelRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 85 · function

```
TSharedPtr<UE::NNE::IModelRDG> UNNERuntimeORTDml_GPU_RDG::CreateModelRDG(TObjectPtr<UNNEModelData> ModelData)
```

Возвращает результат Impl->CreateModelRDG с аргументами ModelData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает Impl->CreateModelRDG(ModelData)
```

<a id="sym-533150"></a>

## UNNERuntimeORTDml_GPU::CanCreateModelGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 94 · function

```
ECanCreateModelGPUStatus UNNERuntimeORTDml_GPU::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

Возвращает результат Impl->CanCreateModelGPU с аргументами ModelData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Impl->CanCreateModelGPU(ModelData)
```

<a id="sym-533151"></a>

## UNNERuntimeORTDml_GPU::CreateModelGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 95 · function

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeORTDml_GPU::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

Возвращает результат Impl->CreateModelGPU с аргументами ModelData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Impl->CreateModelGPU(ModelData)
```

<a id="sym-533152"></a>

## UE::NNERuntimeORT::Private::MakeRuntimeDml

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORT.h, строка 101 · prototype

```
TWeakObjectPtr<UNNERuntimeORTDmlProxy> UE::NNERuntimeORT::Private::MakeRuntimeDml(bool bDirectMLAvailable)
```

[Разбор связанной реализации](symbols-0534.md#sym-533128)

<a id="sym-533153"></a>

## UE::NNERuntimeORT::Private::FEnvironment::Configure

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.cpp, строка 9 · function

```
void UE::NNERuntimeORT::Private::FEnvironment::Configure(const FConfig & InConfig)
```

AST · строки 9–21

```
11 Объявляет — FScopeLock ScopeLock(&CriticalSection);
13 Ветка препроцессора — #if WITH_EDITOR
15   Записывает в OrtEnvironment значение Ort::Env(nullptr)
18 Вызывает checkf(OrtEnvironment == Ort::Env(nullptr), TEXT("Ort::Env already created!"))
20 Записывает в Config значение InConfig
```

<a id="sym-533154"></a>

## UE::NNERuntimeORT::Private::FEnvironment::GetOrtEnv

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.cpp, строка 23 · function

```
const Ort::Env & UE::NNERuntimeORT::Private::FEnvironment::GetOrtEnv() const
```

Границы Ctags · строки 23–34

```
25 Объявляет — FScopeLock ScopeLock(&CriticalSection);
28 Если (OrtEnvironment == Ort::Env(nullptr))
30   Вызывает CreateOrtEnv()
33 Возвращает OrtEnvironment
```

<a id="sym-533155"></a>

## UE::NNERuntimeORT::Private::FEnvironment::CreateOrtEnv

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.cpp, строка 36 · function

```
void UE::NNERuntimeORT::Private::FEnvironment::CreateOrtEnv() const
```

AST · строки 36–60

```
38 Вызывает checkf(OrtEnvironment == Ort::Env(nullptr), TEXT("Ort::Env already created!"))
40 Если (Config.bUseGlobalThreadPool)
42   Объявляет — Ort::ThreadingOptions ThreadingOptions;
43   Вызывает ThreadingOptions.SetGlobalIntraOpNumThreads(Config.IntraOpNumThreads)
44   Вызывает ThreadingOptions.SetGlobalInterOpNumThreads(Config.InterOpNumThreads)
48   Записывает в OrtEnvironment значение Ort::Env(ThreadingOptions)
50 Иначе
53   Записывает в OrtEnvironment значение Ort::Env()
```

<a id="sym-533156"></a>

## UE::NNERuntimeORT::Private::FEnvironment::FEnvironment

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.h, строка 21 · prototype

```
UE::NNERuntimeORT::Private::FEnvironment::FEnvironment()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533157"></a>

## UE::NNERuntimeORT::Private::FEnvironment::~FEnvironment

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.h, строка 23 · prototype

```
UE::NNERuntimeORT::Private::FEnvironment::~FEnvironment()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533158"></a>

## UE::NNERuntimeORT::Private::FEnvironment::Configure

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.h, строка 25 · prototype

```
void UE::NNERuntimeORT::Private::FEnvironment::Configure(const FConfig & InConfig)
```

[Разбор связанной реализации](symbols-0534.md#sym-533153)

<a id="sym-533159"></a>

## UE::NNERuntimeORT::Private::FEnvironment::GetOrtEnv

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.h, строка 27 · prototype

```
const Ort::Env & UE::NNERuntimeORT::Private::FEnvironment::GetOrtEnv() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533154)

<a id="sym-533160"></a>

## UE::NNERuntimeORT::Private::FEnvironment::GetConfig

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.h, строка 29 · function

```
FConfig UE::NNERuntimeORT::Private::FEnvironment::GetConfig() const
```

AST · строки 29–29

```
29 Возвращает Config
```

<a id="sym-533161"></a>

## UE::NNERuntimeORT::Private::FEnvironment::CreateOrtEnv

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTEnv.h, строка 32 · prototype

```
void UE::NNERuntimeORT::Private::FEnvironment::CreateOrtEnv() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533155)

<a id="sym-533162"></a>

## RDG_BUFFER_ACCESS_ARRAY

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 29 · prototype

```
FORTModelInstanceRDGParameters, RDG_BUFFER_ACCESS_ARRAY(InputBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1712)

<a id="sym-533163"></a>

## UE::NNERuntimeORT::Private::Detail::MakeRuntimeConfigFromSettings

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 41 · function

```
FRuntimeConf UE::NNERuntimeORT::Private::Detail::MakeRuntimeConfigFromSettings(const UNNERuntimeORTSettings * Settings)
```

AST · строки 41–52

```
43 Объявляет — FRuntimeConf Result{};
44 Ветка препроцессора — #if WITH_EDITOR
45   Объявляет — FThreadingOptions ThreadingOptions = Settings->EditorThreadingOptions;
46   Ветка препроцессора — #else
47     Объявляет — FThreadingOptions ThreadingOptions = Settings->GameThreadingOptions;
49 Записывает в Result.ExecutionMode значение ThreadingOptions.ExecutionMode == EExecutionMode::SEQUENTIAL ? ExecutionMode::ORT_SEQUENTIAL : ExecutionMode::ORT_PARALLEL
51 Возвращает Result
```

<a id="sym-533164"></a>

## UE::NNERuntimeORT::Private::Detail::CreateTempDirPath

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 54 · function

```
FString UE::NNERuntimeORT::Private::Detail::CreateTempDirPath(const FString & BasePath)
```

AST · строки 54–63

```
56 Объявляет — FString UniqueDirName;
57 Тело цикла — do
59   Записывает в UniqueDirName значение FPaths::Combine(BasePath, *FString::Printf(TEXT("ORTModel_%s"), *FGuid::NewGuid().ToString()))
57 Условие продолжения — (IFileManager::Get().DirectoryExists(*UniqueDirName))
62 Возвращает UniqueDirName
```

<a id="sym-533165"></a>

## UE::NNERuntimeORT::Private::Detail::CreateSession

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 65 · function

```
bool UE::NNERuntimeORT::Private::Detail::CreateSession(TConstArrayView64<uint8> ModelData,const Ort::SessionOptions & SessionOptions,const FEnvironment & Environment,TUniquePtr<Ort::Session> & Session,FString & TempDirForModelWithExternalData)
```

AST · строки 65–134

```
71 Объявляет — FMemoryReaderView Reader(MakeMemoryView(ModelData), /*bIsPersitent =*/ true);
72 Объявляет — FGuid GUID;
73 Объявляет — int32 Version;
74 Операция — Reader << GUID
75 Операция — Reader << Version
77 Объявляет — FOnnxDataDescriptor Descriptor;
78 Операция — Reader << Descriptor
80 Объявляет — int64 BaseDataOffset = Reader.Tell();
81 Объявляет — TConstArrayView64<uint8> ModelBuffer = TConstArrayView64<uint8>(&(ModelData.GetData()[BaseDataOffset]), Descriptor.OnnxModelDataSize);
83 Если (ModelBuffer.Num() == 0)
85   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Cannot create ORT session: Input model data is empty.")
86   Возвращает false
91 Если (Descriptor.AdditionalDataDescriptors.Num() > 0)
93   Объявляет — FString Filepath;
94   Если (TempDirForModelWithExternalData.IsEmpty())
96     Объявляет — FString ProjIntermediateDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
97     Записывает в TempDirForModelWithExternalData значение Detail::CreateTempDirPath(ProjIntermediateDir)
98     Записывает в Filepath значение FPaths::Combine(TempDirForModelWithExternalData, TEXT("OnnxModel.onnx"))
101     Если (!FFileHelper::SaveArrayToFile(ModelBuffer, *Filepath))
103       Вызывает IFileManager::Get().DeleteDirectory(*TempDirForModelWithExternalData, false, true)
104       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Large models are an experimental feature at the moment. Could not write model to disk at %ls.", *Filepath)
105       Возвращает false
108     Перебор — for (const FOnnxAdditionalDataDescriptor& AdditionalDataDescriptor : Descriptor.AdditionalDataDescriptors)
110       Объявляет — FString AdditionalDataFilename = FPaths::Combine(TempDirForModelWithExternalData, *AdditionalDataDescriptor.Path);
111       Объявляет — TConstArrayView64<uint8> AdditionalDataBuffer = TConstArrayView64<uint8>(&(ModelData.GetData()[BaseDataOffset + AdditionalDataDescriptor.Offset]), AdditionalDataDescriptor.Size);
113       Если (!FFileHelper::SaveArrayToFile(AdditionalDataBuffer, *AdditionalDataFilename))
115         Вызывает IFileManager::Get().DeleteDirectory(*TempDirForModelWithExternalData, false, true)
116         Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Large models are an experimental feature at the moment. Could not write additional data to disk at %ls.", *AdditionalDataFilename)
117         Возвращает false
121   Иначе
123     Записывает в Filepath значение FPaths::Combine(TempDirForModelWithExternalData, TEXT("OnnxModel.onnx"))
126   Записывает в Session значение CreateOrtSession(Environment, Filepath, SessionOptions)
128 Иначе
130   Записывает в Session значение CreateOrtSessionFromArray(Environment, ModelBuffer, SessionOptions)
133 Возвращает Session.IsValid()
```

<a id="sym-533166"></a>

## UE::NNERuntimeORT::Private::Detail::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 136 · function

```
bool UE::NNERuntimeORT::Private::Detail::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes,TConstArrayView<NNE::FTensorDesc> InputSymbolicTensors,TArray<NNE::FTensorShape> & InputTensorShapes)
```

AST · строки 136–161

```
138 Вызывает InputTensorShapes.Reset(InInputShapes.Num())
140 Если (InInputShapes.Num() != InputSymbolicTensors.Num())
142   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Number of input shapes does not match number of input tensors")
143   Возвращает false
146 Цикл — for (int32 i = 0; i < InInputShapes.Num(); ++i)
148   Объявляет — const NNE::FTensorDesc SymbolicDesc = InputSymbolicTensors[i];
149   Если (!InInputShapes[i].IsCompatibleWith(SymbolicDesc.GetShape()))
151     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Input shape does not match input tensor %ls of index %d", *SymbolicDesc.GetName(), i)
152     Возвращает false
156 Записывает в InputTensorShapes значение InInputShapes
160 Возвращает true
```

<a id="sym-533167"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 166 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorDescs() const
```

AST · строки 166–169

```
168 Возвращает InputSymbolicTensors
```

<a id="sym-533168"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 172 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorDescs() const
```

AST · строки 172–175

```
174 Возвращает OutputSymbolicTensors
```

<a id="sym-533169"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 178 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorShapes() const
```

AST · строки 178–181

```
180 Возвращает InputTensorShapes
```

<a id="sym-533170"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 184 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorShapes() const
```

AST · строки 184–187

```
186 Возвращает OutputTensorShapes
```

<a id="sym-533171"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 190 · function

```
T::ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTBase::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

AST · строки 190–198

```
192 Если (Detail::SetInputTensorShapes(InInputShapes, InputSymbolicTensors, InputTensorShapes))
194   Возвращает T::ESetInputTensorShapesStatus::Ok
197 Возвращает T::ESetInputTensorShapesStatus::Fail
```

<a id="sym-533172"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::FModelInstanceORTRunSync

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 201 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::FModelInstanceORTRunSync(const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

AST · строки 201–205

```
202 Инициализирует — : RuntimeConf(InRuntimeConf), Environment(InEnvironment)
203 Пустое тело функции.
```

<a id="sym-533173"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::~FModelInstanceORTRunSync

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 208 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::~FModelInstanceORTRunSync()
```

AST · строки 208–218

```
210 Вызывает Session.Reset()
211 Если (!TempDirForModelWithExternalData.IsEmpty())
213   Если (!IFileManager::Get().DeleteDirectory(*TempDirForModelWithExternalData, false, true))
215     Вызывает UE_LOGF(LogNNERuntimeORT, Warning, "Large models are an experimental feature at the moment. Could not delete temp directy %ls on model instance destruction.", *TempDirForModelWithExternalData)
```

<a id="sym-533174"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 221 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::Init(TConstArrayView64<uint8> ModelData)
```

AST с фрагментами · строки 221–264

```
223 Ветка препроцессора — #if WITH_EDITOR
224   Фрагмент с неоднозначным синтаксисом — try
227 Если (!InitializedAndConfigureMembers())
229   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "InitializedAndConfigureMembers failed.")
230   Возвращает false
233 Если (!Detail::CreateSession(ModelData, *SessionOptions, *Environment, Session, TempDirForModelWithExternalData))
235   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Session creation failed.")
236   Возвращает false
239 Если (!ConfigureTensors(true))
241   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure Inputs tensors.")
242   Возвращает false
244 Если (!ConfigureTensors(false))
246   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure Outputs tensors.")
247   Возвращает false
250 Ветка препроцессора — #if WITH_EDITOR
251   Вложенное определение — catch (const Ort::Exception& Exception)
256   Вложенное определение — catch (...)
263 Возвращает true
```

<a id="sym-533175"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::InitializedAndConfigureMembers

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 267 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::InitializedAndConfigureMembers()
```

AST · строки 267–273

```
269 Записывает в Allocator значение MakeUnique<Ort::AllocatorWithDefaultOptions>()
270 Записывает в MemoryInfo значение MakeUnique<Ort::MemoryInfo>(Ort::MemoryInfo::CreateCpu(OrtDeviceAllocator, OrtMemTypeCPU))
272 Возвращает true
```

<a id="sym-533176"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::ConfigureTensors

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 276 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::ConfigureTensors(bool bAreTensorInputs)
```

AST · строки 276–317

```
278 Объявляет — const uint32 NumberTensors = bAreTensorInputs ? Session->GetInputCount() : Session->GetOutputCount();
279 Объявляет — TArray<NNE::FTensorDesc>& SymbolicTensorDescs = bAreTensorInputs ? FModelInstanceORTBase<ModelInterface>::InputSymbolicTensors : FModelInstanceORTBase<ModelInterface>::OutputSymbolicTensors;
280 Объявляет — TArray<ONNXTensorElementDataType>& TensorsORTType = bAreTensorInputs ? InputTensorsORTType : OutputTensorsORTType;
281 Объявляет — TArray<char*>& TensorNames = bAreTensorInputs ? InputTensorNames : OutputTensorNames;
282 Объявляет — TArray<Ort::AllocatedStringPtr>& TensorNameValues = bAreTensorInputs ? InputTensorNameValues : OutputTensorNameValues;
284 Вызывает SymbolicTensorDescs.Reset()
286 Цикл — for (uint32 TensorIndex = 0; TensorIndex < NumberTensors; ++TensorIndex)
289   Объявляет — Ort::AllocatedStringPtr CurTensorName = bAreTensorInputs ? Session->GetInputNameAllocated(TensorIndex, *Allocator) : Session->GetOutputNameAllocated(TensorIndex, *Allocator);
290   Вызывает TensorNameValues.Emplace(MoveTemp(CurTensorName))
291   Вызывает TensorNames.Emplace(TensorNameValues.Last().get())
294   Объявляет — const Ort::TypeInfo CurrentTypeInfo = bAreTensorInputs ? Session->GetInputTypeInfo(TensorIndex) : Session->GetOutputTypeInfo(TensorIndex);
295   Объявляет — const Ort::ConstTensorTypeAndShapeInfo CurrentTensorInfo = CurrentTypeInfo.GetTensorTypeAndShapeInfo();
296   Объявляет — const ONNXTensorElementDataType ONNXTensorElementDataTypeEnum = CurrentTensorInfo.GetElementType();
297   Объявляет — const TypeInfoORT TypeInfo = TranslateTensorTypeORTToNNE(ONNXTensorElementDataTypeEnum);
299   Вызывает TensorsORTType.Emplace(ONNXTensorElementDataTypeEnum)
302   Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> ShapeData;
303   Вызывает ShapeData.Reserve(CurrentTensorInfo.GetShape().size())
304   Перебор — for (int64 CurrentTensorSize : CurrentTensorInfo.GetShape())
306     Вызывает ShapeData.Add((int32)CurrentTensorSize)
309   Объявляет — const NNE::FSymbolicTensorShape Shape = NNE::FSymbolicTensorShape::Make(ShapeData);
310   Объявляет — const NNE::FTensorDesc SymbolicTensorDesc = NNE::FTensorDesc::Make(FString(TensorNames.Last()), Shape, TypeInfo.DataType);
312   Вызывает check(SymbolicTensorDesc.GetElementByteSize() == TypeInfo.ElementSize)
313   Вызывает SymbolicTensorDescs.Emplace(SymbolicTensorDesc)
316 Возвращает true
```

<a id="sym-533177"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 320 · function

```
ModelInterface::ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

AST · строки 320–358

```
322 Операция — using ModelInstanceBase = FModelInstanceORTBase<ModelInterface>;
324 Вызывает InputTensors.Reset()
325 Вызывает OutputTensors.Reset()
326 Вызывает ModelInstanceBase::OutputTensorShapes.Reset()
329 Если (typename ModelInterface::ESetInputTensorShapesStatus Status = ModelInstanceBase::SetInputTensorShapes(InInputShapes); Status != ModelInterface::ESetInputTensorShapesStatus::Ok)
331   Возвращает Status
335 Цикл — for (int32 i = 0; i < ModelInstanceBase::InputSymbolicTensors.Num(); ++i)
337   Объявляет — FTensor Tensor = FTensor::Make(InInputShapes[i], ModelInstanceBase::InputSymbolicTensors[i].GetDataType());
338   Вызывает InputTensors.Emplace(Tensor)
342 Перебор — for (NNE::FTensorDesc SymbolicTensorDesc : ModelInstanceBase::OutputSymbolicTensors)
344   Если (SymbolicTensorDesc.GetShape().IsConcrete())
346     Объявляет — FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc);
347     Вызывает OutputTensors.Emplace(Tensor)
348     Вызывает ModelInstanceBase::OutputTensorShapes.Emplace(Tensor.GetShape())
351 Если (OutputTensors.Num() != ModelInstanceBase::OutputSymbolicTensors.Num())
353   Вызывает OutputTensors.Reset()
354   Вызывает ModelInstanceBase::OutputTensorShapes.Reset()
357 Возвращает ModelInterface::ESetInputTensorShapesStatus::Ok
```

<a id="sym-533178"></a>

## UE::NNERuntimeORT::Private::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 361 · function

```
Ort::Value UE::NNERuntimeORT::Private::CreateTensor(const Ort::MemoryInfo & MemoryInfo,const TensorBinding & Binding,const FTensor & Tensor,const ONNXTensorElementDataType ElementDataType)
```

AST · строки 361–373

```
363 Объявляет — const uint64 SizeInBytes = Tensor.GetDataSize();
364 Объявляет — const uint32 ShapeLen = (uint32)Tensor.GetShape().Rank();
366 Объявляет — TUniquePtr<int64_t[]> Shape = MakeUnique<int64_t[]>(Tensor.GetShape().Rank());
367 Цикл — for (int32 DimIndex = 0; DimIndex < Tensor.GetShape().Rank(); ++DimIndex)
369   Записывает в Shape.Get()[DimIndex] значение Tensor.GetShape().GetData()[DimIndex]
372 Возвращает Ort::Value::CreateTensor(MemoryInfo, Binding.Data, SizeInBytes, Shape.Get(), ShapeLen, ElementDataType)
```

<a id="sym-533179"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::RunSync

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 376 · function

```
ModelInterface::ERunSyncStatus UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::RunSync(TConstArrayView<TensorBinding> InInputBindings,TConstArrayView<TensorBinding> InOutputBindings)
```

AST с фрагментами · строки 376–494

```
378 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTRunSync::RunSync", FColor::Magenta)
380 Если (!Session.IsValid())
382   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Called without a Session.")
383   Возвращает ModelInterface::ERunSyncStatus::Fail
387 Если (FModelInstanceORTBase<ModelInterface>::InputTensorShapes.IsEmpty())
389   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Input shapes are not set, please call SetInputTensorShapes.")
390   Возвращает ModelInterface::ERunSyncStatus::Fail
393 Вызывает check(FModelInstanceORTBase<ModelInterface>::InputTensorShapes.Num() == InputTensors.Num())
394 Вызывает check(FModelInstanceORTBase<ModelInterface>::InputTensorShapes.Num() == InputTensorNames.Num())
395 Вызывает check(FModelInstanceORTBase<ModelInterface>::InputSymbolicTensors.Num() == InputTensors.Num())
397 Если (InInputBindings.Num() != InputTensors.Num())
399   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Input bindings need to match input tensor descriptor count (got %d, expected %d).", InInputBindings.Num(), InputTensors.Num())
400   Возвращает ModelInterface::ERunSyncStatus::Fail
403 Вызывает check(FModelInstanceORTBase<ModelInterface>::OutputSymbolicTensors.Num() == OutputTensorNames.Num())
405 Если (!InOutputBindings.IsEmpty() && InOutputBindings.Num() != OutputTensorNames.Num())
407   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Output binding can be empty or needs to match output tensor descriptor count (got %d, expected %d).", InOutputBindings.Num(), OutputTensorNames.Num())
408   Возвращает ModelInterface::ERunSyncStatus::Fail
411 Ветка препроцессора — #if WITH_EDITOR
412   Фрагмент с неоднозначным синтаксисом — try
415 Объявляет — TArray<Ort::Value> OrtInputTensors;
416 Цикл — for (int32 i = 0; i < InputTensorNames.Num(); i++)
418   Объявляет — const TensorBinding& Binding = InInputBindings[i];
419   Объявляет — const FTensor& Tensor = InputTensors[i];
421   Если (!Binding.Data && Binding.SizeInBytes != 0)
423     Вызывает UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d is not set but given size is non-zero %" UINT64_FMT "."), i, Binding.SizeInBytes)
424     Возвращает ModelInterface::ERunSyncStatus::Fail
427   Если (Binding.SizeInBytes != Tensor.GetDataSize())
429     Вызывает UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d size does not match size given by tensor descriptor (got %" UINT64_FMT ", expected %" UINT64_FMT ")."), i, Binding.SizeInBytes, Tensor.GetDataSize())
430     Возвращает ModelInterface::ERunSyncStatus::Fail
433   Вызывает OrtInputTensors.Add(CreateTensor(*MemoryInfo, Binding, Tensor, InputTensorsORTType[i]))
436 Объявляет — TArray<Ort::Value> OrtOutputTensors;
437 Цикл — for (int32 i = 0; i < OutputTensorNames.Num(); i++)
439   Если (OutputTensors.IsEmpty() || InOutputBindings.IsEmpty() || !InOutputBindings[i].Data || InOutputBindings[i].SizeInBytes < OutputTensors[i].GetDataSize())
444     Вызывает OrtOutputTensors.Emplace(nullptr)
446   Иначе
448     Вызывает OrtOutputTensors.Add(CreateTensor(*MemoryInfo, InOutputBindings[i], OutputTensors[i], OutputTensorsORTType[i]))
452 Вызывает Session->Run(Ort::RunOptions{nullptr}, InputTensorNames.GetData(), &OrtInputTensors[0], InputTensorNames.Num(), OutputTensorNames.GetData(), &OrtOutputTensors[0], OutputTensorNames.Num())
457 Если (OutputTensors.IsEmpty())
459   Вызывает check(FModelInstanceORTBase<ModelInterface>::OutputTensorShapes.IsEmpty())
461   Цикл — for (int32 i = 0; i < OutputTensorNames.Num(); i++)
463     Объявляет — const NNE::FTensorDesc& TensorDesc = FModelInstanceORTBase<ModelInterface>::OutputSymbolicTensors[i];
464     Объявляет — const NNE::FTensorShape Shape = NNE::FTensorShape::Make(OrtHelper::GetShape(OrtOutputTensors[i]));
465     Объявляет — const FTensor Tensor = FTensor::Make(Shape, TensorDesc.GetDataType());
467     Вызывает OutputTensors.Add(Tensor)
468     Вызывает FModelInstanceORTBase<ModelInterface>::OutputTensorShapes.Add(Shape)
470     Если (!InOutputBindings.IsEmpty() && InOutputBindings[i].Data && Tensor.GetDataSize() > 0 && InOutputBindings[i].SizeInBytes >= Tensor.GetDataSize())
475       Вызывает FMemory::Memcpy(InOutputBindings[i].Data, OrtOutputTensors[i].GetTensorData<void>(), Tensor.GetDataSize())
480 Ветка препроцессора — #if WITH_EDITOR
481   Вложенное определение — catch (const Ort::Exception& Exception)
486   Вложенное определение — catch (...)
493 Возвращает ModelInterface::ERunSyncStatus::Ok
```

<a id="sym-533180"></a>

## UE::NNERuntimeORT::Private::FModelORTCpu::CreateModelInstanceCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 496 · function

```
TSharedPtr<NNE::IModelInstanceCPU> UE::NNERuntimeORT::Private::FModelORTCpu::CreateModelInstanceCPU()
```

AST · строки 496–507

```
498 Объявляет — const FRuntimeConf RuntimeConfig = Detail::MakeRuntimeConfigFromSettings(GetDefault<UNNERuntimeORTSettings>());
500 Объявляет — TSharedPtr<FModelInstanceORTCpu> ModelInstance = MakeShared<FModelInstanceORTCpu>(RuntimeConfig, Environment);
501 Если (!ModelInstance->Init(ModelData->GetView()))
503   Возвращает {}
506 Возвращает ModelInstance
```

<a id="sym-533181"></a>

## UE::NNERuntimeORT::Private::FModelORTCpu::FModelORTCpu

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 509 · function

```
UE::NNERuntimeORT::Private::FModelORTCpu::FModelORTCpu(TSharedRef<FEnvironment> InEnvironment,TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

AST · строки 509–512

```
509 Инициализирует — : Environment(InEnvironment), ModelData(InModelData)
511 Пустое тело функции.
```

<a id="sym-533182"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTCpu::InitializedAndConfigureMembers

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 514 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTCpu::InitializedAndConfigureMembers()
```

AST · строки 514–532

```
516 Если (!FModelInstanceORTRunSync::InitializedAndConfigureMembers())
518   Возвращает false
521 Записывает в SessionOptions значение CreateSessionOptionsDefault(Environment)
522 Если (!SessionOptions.IsValid())
524   Возвращает false
527 Вызывает SessionOptions->SetExecutionMode(RuntimeConf.ExecutionMode)
528 Вызывает SessionOptions->SetGraphOptimizationLevel(GetGraphOptimizationLevelForCPU(true))
529 Вызывает SessionOptions->EnableCpuMemArena()
531 Возвращает true
```

<a id="sym-533183"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlGPU::CreateModelInstanceGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 535 · function

```
TSharedPtr<NNE::IModelInstanceGPU> UE::NNERuntimeORT::Private::FModelORTDmlGPU::CreateModelInstanceGPU()
```

AST · строки 535–546

```
537 Объявляет — const FRuntimeConf RuntimeConfig = Detail::MakeRuntimeConfigFromSettings(GetDefault<UNNERuntimeORTSettings>());
539 Объявляет — TSharedPtr<FModelInstanceORTDmlGPU> ModelInstance = MakeShared<FModelInstanceORTDmlGPU>(RuntimeConfig, Environment);
540 Если (!ModelInstance->Init(ModelData->GetView()))
542   Возвращает {}
545 Возвращает ModelInstance
```

<a id="sym-533184"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlGPU::FModelORTDmlGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 548 · function

```
UE::NNERuntimeORT::Private::FModelORTDmlGPU::FModelORTDmlGPU(TSharedRef<FEnvironment> InEnvironment,TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

AST · строки 548–551

```
548 Инициализирует — : Environment(InEnvironment), ModelData(InModelData)
550 Пустое тело функции.
```

<a id="sym-533185"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::InitializedAndConfigureMembers

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 553 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::InitializedAndConfigureMembers()
```

AST · строки 553–569

```
555 Если (!FModelInstanceORTRunSync::InitializedAndConfigureMembers())
557   Возвращает false
560 Записывает в SessionOptions значение CreateSessionOptionsForDirectML(Environment, false)
561 Если (!SessionOptions.IsValid())
563   Возвращает false
566 Вызывает SessionOptions->SetGraphOptimizationLevel(GetGraphOptimizationLevelForDML(true))
568 Возвращает true
```

<a id="sym-533186"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlRDG::FModelORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 571 · function

```
UE::NNERuntimeORT::Private::FModelORTDmlRDG::FModelORTDmlRDG(TSharedRef<FEnvironment> InEnvironment,TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

AST · строки 571–574

```
571 Инициализирует — : Environment(InEnvironment), ModelData(InModelData)
573 Пустое тело функции.
```

<a id="sym-533187"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlRDG::CreateModelInstanceRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 576 · function

```
TSharedPtr<NNE::IModelInstanceRDG> UE::NNERuntimeORT::Private::FModelORTDmlRDG::CreateModelInstanceRDG()
```

AST · строки 576–587

```
578 Объявляет — const FRuntimeConf RuntimeConfig = Detail::MakeRuntimeConfigFromSettings(GetDefault<UNNERuntimeORTSettings>());
580 Объявляет — TSharedPtr<FModelInstanceORTDmlRDG> ModelInstance = MakeShared<FModelInstanceORTDmlRDG>(ModelData, RuntimeConfig, Environment);
581 Если (!ModelInstance->Init())
583   Возвращает {}
586 Возвращает ModelInstance
```

<a id="sym-533188"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::FProxy

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 592 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::FProxy(TSharedRef<UE::NNE::FSharedModelData> InModelData,const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

AST · строки 592–596

```
593 Инициализирует — : ModelData(InModelData), RuntimeConf(InRuntimeConf), Environment(InEnvironment)
594 Пустое тело функции.
```

<a id="sym-533189"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::~FProxy

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 598 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::~FProxy()
```

AST · строки 598–608

```
600 Вызывает Session.Reset()
601 Если (!TempDirForModelWithExternalData.IsEmpty())
603   Если (!IFileManager::Get().DeleteDirectory(*TempDirForModelWithExternalData, false, true))
605     Вызывает UE_LOGF(LogNNERuntimeORT, Warning, "Large models are an experimental feature at the moment. FModelInstanceORTDmlRDG could not delete temp directy %ls on model instance destruction.", *TempDirForModelWithExternalData)
```

<a id="sym-533190"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::ConfigureTensors

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 610 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::ConfigureTensors(bool bAreTensorInputs)
```

AST · строки 610–670

```
612 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::ConfigureTensors", FColor::Magenta)
614 Объявляет — const uint32 NumberTensors = bAreTensorInputs ? Session->GetInputCount() : Session->GetOutputCount();
615 Объявляет — TArray<NNE::FTensorDesc>& SymbolicTensorDescs = bAreTensorInputs ? InputSymbolicTensors : OutputSymbolicTensors;
616 Объявляет — TArray<ONNXTensorElementDataType>& TensorsORTType = bAreTensorInputs ? InputTensorsORTType : OutputTensorsORTType;
617 Объявляет — TArray<char*>& TensorNames = bAreTensorInputs ? InputTensorNames : OutputTensorNames;
618 Объявляет — TArray<Ort::AllocatedStringPtr>& TensorNameValues = bAreTensorInputs ? InputTensorNameValues : OutputTensorNameValues;
619 Объявляет — TArray<TArray<FString>>& SymbolicDimensionNames = bAreTensorInputs ? InputSymbolicDimensionNames : OutputSymbolicDimensionNames;
621 Вызывает SymbolicTensorDescs.Reset()
622 Вызывает TensorsORTType.Reset()
623 Вызывает TensorNameValues.Reset()
624 Вызывает TensorNames.Reset()
625 Вызывает SymbolicDimensionNames.SetNum(NumberTensors)
627 Цикл — for (uint32 TensorIndex = 0; TensorIndex < NumberTensors; ++TensorIndex)
630   Объявляет — Ort::AllocatedStringPtr CurTensorName = bAreTensorInputs ? Session->GetInputNameAllocated(TensorIndex, *Allocator) : Session->GetOutputNameAllocated(TensorIndex, *Allocator);
631   Вызывает TensorNameValues.Emplace(MoveTemp(CurTensorName))
632   Вызывает TensorNames.Emplace(TensorNameValues.Last().get())
635   Объявляет — const Ort::TypeInfo CurrentTypeInfo = bAreTensorInputs ? Session->GetInputTypeInfo(TensorIndex) : Session->GetOutputTypeInfo(TensorIndex);
636   Объявляет — const Ort::ConstTensorTypeAndShapeInfo CurrentTensorInfo = CurrentTypeInfo.GetTensorTypeAndShapeInfo();
637   Объявляет — const ONNXTensorElementDataType ONNXTensorElementDataTypeEnum = CurrentTensorInfo.GetElementType();
638   Объявляет — const TypeInfoORT TypeInfo = TranslateTensorTypeORTToNNE(ONNXTensorElementDataTypeEnum);
641   Объявляет — TUniquePtr<const char*[]> SymbolidDimensionNames = MakeUnique<const char*[]>(CurrentTensorInfo.GetShape().size());
642   Вызывает CurrentTensorInfo.GetSymbolicDimensions(SymbolidDimensionNames.Get(), CurrentTensorInfo.GetShape().size())
644   Объявляет — TArray<FString>& CurrentSymbolicDimensionNames = SymbolicDimensionNames[TensorIndex];
645   Вызывает CurrentSymbolicDimensionNames.SetNum(CurrentTensorInfo.GetShape().size())
647   Цикл — for (int32 i = 0; i < CurrentTensorInfo.GetShape().size(); i++)
649     Записывает в CurrentSymbolicDimensionNames[i] значение FString((SymbolidDimensionNames.Get())[i])
652   Вызывает TensorsORTType.Emplace(ONNXTensorElementDataTypeEnum)
655   Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> ShapeData;
656   Вызывает ShapeData.Reserve(CurrentTensorInfo.GetShape().size())
657   Перебор — for (int64 CurrentTensorSize : CurrentTensorInfo.GetShape())
659     Вызывает ShapeData.Add((int32)CurrentTensorSize)
662   Объявляет — const NNE::FSymbolicTensorShape Shape = NNE::FSymbolicTensorShape::Make(ShapeData);
663   Объявляет — const NNE::FTensorDesc SymbolicTensorDesc = NNE::FTensorDesc::Make(FString(TensorNames.Last()), Shape, TypeInfo.DataType);
665   Вызывает check(SymbolicTensorDesc.GetElementByteSize() == TypeInfo.ElementSize)
666   Вызывает SymbolicTensorDescs.Emplace(SymbolicTensorDesc)
669 Возвращает true
```

<a id="sym-533191"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::SetOutputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 672 · function

```
void UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::SetOutputTensorShapes(TConstArrayView<NNE::FTensorShape> Shapes)
```

AST · строки 672–677

```
674 Объявляет — FScopeLock Lock(&CriticalSection);
676 Записывает в OutputTensorShapes значение Shapes
```

<a id="sym-533192"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::GetOutputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 679 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FProxy::GetOutputTensorShapes() const
```

AST · строки 679–684

```
681 Объявляет — FScopeLock Lock(&CriticalSection);
683 Возвращает OutputTensorShapes
```

<a id="sym-533193"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FModelInstanceORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 717 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FModelInstanceORTDmlRDG(TSharedRef<UE::NNE::FSharedModelData> InModelData,const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

AST · строки 717–720

```
719 Записывает в Proxy значение MakeShared<FProxy>(InModelData, InRuntimeConf, InEnvironment)
```

<a id="sym-533194"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::~FModelInstanceORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 722 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::~FModelInstanceORTDmlRDG()
```

AST · строки 722–725

```
723 Пустое тело функции.
```

<a id="sym-533195"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 727 · function

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::Init()
```

AST с фрагментами · строки 727–778

```
729 Ветка препроцессора — #if WITH_EDITOR
730   Фрагмент с неоднозначным синтаксисом — try
733 Записывает в Proxy->Allocator значение MakeUnique<Ort::AllocatorWithDefaultOptions>()
735 Записывает в Proxy->SessionOptions значение CreateSessionOptionsForDirectML(Proxy->Environment)
736 Если (!Proxy->SessionOptions.IsValid())
738   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure session options for DirectML Execution Provider.")
739   Возвращает false
742 Вызывает Proxy->SessionOptions->SetGraphOptimizationLevel(GetGraphOptimizationLevelForDML(true))
744 Если (!Detail::CreateSession(Proxy->ModelData->GetView(), *Proxy->SessionOptions, *Proxy->Environment, Proxy->Session, Proxy->TempDirForModelWithExternalData))
746   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Session creation failed.")
747   Возвращает false
750 Если (!Proxy->ConfigureTensors(true))
752   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure Inputs tensors.")
753   Возвращает false
755 Если (!Proxy->ConfigureTensors(false))
757   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure Outputs tensors.")
758   Возвращает false
761 Записывает в InitialInputSymbolicTensors значение Proxy->InputSymbolicTensors
762 Записывает в InitialOutputSymbolicTensors значение Proxy->OutputSymbolicTensors
764 Ветка препроцессора — #if WITH_EDITOR
765   Вложенное определение — catch (const Ort::Exception& Exception)
770   Вложенное определение — catch (...)
777 Возвращает true
```

<a id="sym-533196"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 780 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorDescs() const
```

AST · строки 780–783

```
782 Возвращает InitialInputSymbolicTensors
```

<a id="sym-533197"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 785 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorShapes() const
```

AST · строки 785–788

```
787 Возвращает InputTensorShapes
```

<a id="sym-533198"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 790 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorDescs() const
```

AST · строки 790–793

```
792 Возвращает InitialOutputSymbolicTensors
```

<a id="sym-533199"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 795 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorShapes() const
```

Возвращает результат Proxy->GetOutputTensorShapes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает Proxy->GetOutputTensorShapes()
```

<a id="sym-533200"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 801 · function

```
FModelInstanceORTDmlRDG::ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

AST · строки 801–829

```
803 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::SetInputTensorShapes", FColor::Magenta)
805 Если (IsInRenderingThread())
807   Возвращает SetInputTensorShapes_RenderThread(InInputShapes)
809 Иначе
811   Вызывает check(IsInGameThread())
813   Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool();
815   Вызывает ENQUEUE_RENDER_COMMAND(FModelInstanceORTDmlRDG_SetInputTensorShapes)([this, InInputShapes, Signal](FRHICommandListImmediate& RHICmdList) { SetInputTensorShapes_RenderThread(InInputShapes); // note: Block here, if SetInputTensorShapes does actual GPU work! Signal->Trigger(); })
823   Вызывает Signal->Wait()
825   Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Signal)
828 Возвращает ESetInputTensorShapesStatus::Ok
```

<a id="sym-533201"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes::__anonf019adbe0102

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 816 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes::__anonf019adbe0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 816–821

```
815 Захват лямбды — [this, InInputShapes, Signal]
817 Вызывает SetInputTensorShapes_RenderThread(InInputShapes)
820 Вызывает Signal->Trigger()
```

<a id="sym-533202"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 838 · function

```
FModelInstanceORTDmlRDG::ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

AST · строки 838–983

```
840 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread", FColor::Magenta)
842 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
844 Вызывает Proxy->SetOutputTensorShapes({})
847 Если (!Detail::SetInputTensorShapes(InInputShapes, InitialInputSymbolicTensors, InputTensorShapes))
849   Возвращает ESetInputTensorShapesStatus::Fail
853 Вызывает InputTensors.Reset()
854 Цикл — for (int32 i = 0; i < InitialInputSymbolicTensors.Num(); i++)
856   Объявляет — FTensor Tensor = FTensor::Make(InputTensorShapes[i], InitialInputSymbolicTensors[i].GetDataType());
857   Вызывает InputTensors.Emplace(Tensor)
860 Вызывает RHICmdList.EnqueueLambda([Proxy = Proxy, InputTensorShapes = InputTensorShapes](FRHICommandListImmediate& RHICmdList) { GetID3D12PlatformDynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Graphics, [Proxy = Proxy, InputTensorShapes = InputTensorShapes] (ID3D12CommandQueue* D3D12CommandQueue) { SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::SetInputTensorShapes RHIRunOnQueue", FColor::Magenta); Proxy->OutputTensors.Reset(); TArray<NNE::FTensorShape> ResultOutputTensorShapes; // Check whether all input tensor shapes are concrete bool bHasSymbolicInputShapes = false; for (int32 i = 0; i < Proxy->InputSymbolicTensors.Num(); i++) { if (!Proxy->InputSymbolicTensors[i].GetShape().IsConcrete()) { bHasSymbolicInputShapes = true; break; } } if (!bHasSymbolicInputShapes) { // All output shapes need to be concrete now for (int32 i = 0; i < Proxy->OutputSymbolicTensors.Num(); i++) { const NNE::FTensorDesc SymbolicTensorDesc = Proxy->OutputSymbolicTensors[i]; if (SymbolicTensorDesc.GetShape().IsConcrete()) { FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc); Proxy->OutputTensors.Emplace(Tensor); ResultOutputTensorShapes.Emplace(Tensor.GetShape()); } else { UE_LOGF(LogNNERuntimeORT, Warning, "One or more output tensors contain free dimensions, but input tensors are all concrete!"); return; } } Proxy->SetOutputTensorShapes(ResultOutputTensorShapes); return; } // Recreate session options because potentially we add new free dimension overrides Proxy->SessionOptions = CreateSessionOptionsForDirectML(Proxy->Environment); if (!Proxy->SessionOptions.IsValid()) { UE_LOGF(LogNNERuntimeORT, Error, "Failed to recreate session options!"); return; } Proxy->SessionOptions->SetGraphOptimizationLevel(GetGraphOptimizationLevelForDML(true)); // Setup concrete input tensors for (int32 i = 0; i < Proxy->InputSymbolicTensors.Num(); i++) { const NNE::FSymbolicTensorShape& SymbolicInputShape = Proxy->InputSymbolicTensors[i].GetShape(); // Override free dimensions of input tensors if (!SymbolicInputShape.IsConcrete()) { check(InputTensorShapes[i].IsCompatibleWith(SymbolicInputShape)); TConstArrayView<int32> InputSymbolicShapeData = SymbolicInputShape.GetData(); TConstArrayView<uint32> InputShapeData = InputTensorShapes[i].GetData(); for (int32 j = 0; j < InputShapeData.Num(); j++) { if (InputSymbolicShapeData[j] < 0) { Ort::GetApi().AddFreeDimensionOverrideByName(*Proxy->SessionOptions, TCHAR_TO_ANSI(*Proxy->InputSymbolicDimensionNames[i][j]), InputShapeData[j]); } } } } if (!Detail::CreateSession(Proxy->ModelData->GetView(), *Proxy->SessionOptions, *Proxy->Environment, Proxy->Session, Proxy->TempDirForModelWithExternalData)) { UE_LOGF(LogNNERuntimeORT, Error, "Failed to recreate session!"); return; } // Need to configure output tensors with new session (to apply free dimension overrides) if (!Proxy->ConfigureTensors(false)) { UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure tensors!"); return; } // All output shapes need to be concrete now for (int32 i = 0; i < Proxy->OutputSymbolicTensors.Num(); i++) { const NNE::FTensorDesc SymbolicTensorDesc = Proxy->OutputSymbolicTensors[i]; if (SymbolicTensorDesc.GetShape().IsConcrete()) { FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc); Proxy->OutputTensors.Emplace(Tensor); ResultOutputTensorShapes.Emplace(Tensor.GetShape()); } else { for (int32 j = 0; j < SymbolicTensorDesc.GetShape().Rank(); j++) { if (SymbolicTensorDesc.GetShape().GetData()[j] < 0) { UE_LOGF(LogNNERuntimeORT, Warning, "Tensor '%s' has free dimension '%ls'.", Proxy->OutputTensorNames[i], *Proxy->OutputSymbolicDimensionNames[i][j]); } } UE_LOGF(LogNNERuntimeORT, Error, "One or more output tensors contain free dimensions!"); return; } } Proxy->SetOutputTensorShapes(ResultOutputTensorShapes); }, false); })
982 Возвращает ESetInputTensorShapesStatus::Ok
```

<a id="sym-533203"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread::__anonf019adbe0202

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 861 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread::__anonf019adbe0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 861–980

```
860 Захват лямбды — [Proxy = Proxy, InputTensorShapes = InputTensorShapes]
862 Вызывает GetID3D12PlatformDynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Graphics, [Proxy = Proxy, InputTensorShapes = InputTensorShapes] (ID3D12CommandQueue* D3D12CommandQueue) { SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::SetInputTensorShapes RHIRunOnQueue", FColor::Magenta); Proxy->OutputTensors.Reset(); TArray<NNE::FTensorShape> ResultOutputTensorShapes; // Check whether all input tensor shapes are concrete bool bHasSymbolicInputShapes = false; for (int32 i = 0; i < Proxy->InputSymbolicTensors.Num(); i++) { if (!Proxy->InputSymbolicTensors[i].GetShape().IsConcrete()) { bHasSymbolicInputShapes = true; break; } } if (!bHasSymbolicInputShapes) { // All output shapes need to be concrete now for (int32 i = 0; i < Proxy->OutputSymbolicTensors.Num(); i++) { const NNE::FTensorDesc SymbolicTensorDesc = Proxy->OutputSymbolicTensors[i]; if (SymbolicTensorDesc.GetShape().IsConcrete()) { FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc); Proxy->OutputTensors.Emplace(Tensor); ResultOutputTensorShapes.Emplace(Tensor.GetShape()); } else { UE_LOGF(LogNNERuntimeORT, Warning, "One or more output tensors contain free dimensions, but input tensors are all concrete!"); return; } } Proxy->SetOutputTensorShapes(ResultOutputTensorShapes); return; } // Recreate session options because potentially we add new free dimension overrides Proxy->SessionOptions = CreateSessionOptionsForDirectML(Proxy->Environment); if (!Proxy->SessionOptions.IsValid()) { UE_LOGF(LogNNERuntimeORT, Error, "Failed to recreate session options!"); return; } Proxy->SessionOptions->SetGraphOptimizationLevel(GetGraphOptimizationLevelForDML(true)); // Setup concrete input tensors for (int32 i = 0; i < Proxy->InputSymbolicTensors.Num(); i++) { const NNE::FSymbolicTensorShape& SymbolicInputShape = Proxy->InputSymbolicTensors[i].GetShape(); // Override free dimensions of input tensors if (!SymbolicInputShape.IsConcrete()) { check(InputTensorShapes[i].IsCompatibleWith(SymbolicInputShape)); TConstArrayView<int32> InputSymbolicShapeData = SymbolicInputShape.GetData(); TConstArrayView<uint32> InputShapeData = InputTensorShapes[i].GetData(); for (int32 j = 0; j < InputShapeData.Num(); j++) { if (InputSymbolicShapeData[j] < 0) { Ort::GetApi().AddFreeDimensionOverrideByName(*Proxy->SessionOptions, TCHAR_TO_ANSI(*Proxy->InputSymbolicDimensionNames[i][j]), InputShapeData[j]); } } } } if (!Detail::CreateSession(Proxy->ModelData->GetView(), *Proxy->SessionOptions, *Proxy->Environment, Proxy->Session, Proxy->TempDirForModelWithExternalData)) { UE_LOGF(LogNNERuntimeORT, Error, "Failed to recreate session!"); return; } // Need to configure output tensors with new session (to apply free dimension overrides) if (!Proxy->ConfigureTensors(false)) { UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure tensors!"); return; } // All output shapes need to be concrete now for (int32 i = 0; i < Proxy->OutputSymbolicTensors.Num(); i++) { const NNE::FTensorDesc SymbolicTensorDesc = Proxy->OutputSymbolicTensors[i]; if (SymbolicTensorDesc.GetShape().IsConcrete()) { FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc); Proxy->OutputTensors.Emplace(Tensor); ResultOutputTensorShapes.Emplace(Tensor.GetShape()); } else { for (int32 j = 0; j < SymbolicTensorDesc.GetShape().Rank(); j++) { if (SymbolicTensorDesc.GetShape().GetData()[j] < 0) { UE_LOGF(LogNNERuntimeORT, Warning, "Tensor '%s' has free dimension '%ls'.", Proxy->OutputTensorNames[i], *Proxy->OutputSymbolicDimensionNames[i][j]); } } UE_LOGF(LogNNERuntimeORT, Error, "One or more output tensors contain free dimensions!"); return; } } Proxy->SetOutputTensorShapes(ResultOutputTensorShapes); }, false)
```

<a id="sym-533204"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread::__anonf019adbe0202::__anonf019adbe0302

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 863 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread::__anonf019adbe0202::__anonf019adbe0302(ID3D12CommandQueue* D3D12CommandQueue)
```

Лямбда AST · строки 863–979

```
862 Захват лямбды — [Proxy = Proxy, InputTensorShapes = InputTensorShapes]
864 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::SetInputTensorShapes RHIRunOnQueue", FColor::Magenta)
866 Вызывает Proxy->OutputTensors.Reset()
867 Объявляет — TArray<NNE::FTensorShape> ResultOutputTensorShapes;
870 Объявляет — bool bHasSymbolicInputShapes = false;
871 Цикл — for (int32 i = 0; i < Proxy->InputSymbolicTensors.Num(); i++)
873   Если (!Proxy->InputSymbolicTensors[i].GetShape().IsConcrete())
875     Записывает в bHasSymbolicInputShapes значение true
877     Выходит из ближайшего цикла или switch — break;
881 Если (!bHasSymbolicInputShapes)
884   Цикл — for (int32 i = 0; i < Proxy->OutputSymbolicTensors.Num(); i++)
886     Объявляет — const NNE::FTensorDesc SymbolicTensorDesc = Proxy->OutputSymbolicTensors[i];
888     Если (SymbolicTensorDesc.GetShape().IsConcrete())
890       Объявляет — FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc);
891       Вызывает Proxy->OutputTensors.Emplace(Tensor)
892       Вызывает ResultOutputTensorShapes.Emplace(Tensor.GetShape())
894     Иначе
896       Вызывает UE_LOGF(LogNNERuntimeORT, Warning, "One or more output tensors contain free dimensions, but input tensors are all concrete!")
897       Завершает вызов без значения
901   Вызывает Proxy->SetOutputTensorShapes(ResultOutputTensorShapes)
903   Завершает вызов без значения
907 Записывает в Proxy->SessionOptions значение CreateSessionOptionsForDirectML(Proxy->Environment)
908 Если (!Proxy->SessionOptions.IsValid())
910   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to recreate session options!")
911   Завершает вызов без значения
914 Вызывает Proxy->SessionOptions->SetGraphOptimizationLevel(GetGraphOptimizationLevelForDML(true))
917 Цикл — for (int32 i = 0; i < Proxy->InputSymbolicTensors.Num(); i++)
919   Объявляет — const NNE::FSymbolicTensorShape& SymbolicInputShape = Proxy->InputSymbolicTensors[i].GetShape();
922   Если (!SymbolicInputShape.IsConcrete())
924     Вызывает check(InputTensorShapes[i].IsCompatibleWith(SymbolicInputShape))
926     Объявляет — TConstArrayView<int32> InputSymbolicShapeData = SymbolicInputShape.GetData();
927     Объявляет — TConstArrayView<uint32> InputShapeData = InputTensorShapes[i].GetData();
929     Цикл — for (int32 j = 0; j < InputShapeData.Num(); j++)
931       Если (InputSymbolicShapeData[j] < 0)
933         Вызывает Ort::GetApi().AddFreeDimensionOverrideByName(*Proxy->SessionOptions, TCHAR_TO_ANSI(*Proxy->InputSymbolicDimensionNames[i][j]), InputShapeData[j])
939 Если (!Detail::CreateSession(Proxy->ModelData->GetView(), *Proxy->SessionOptions, *Proxy->Environment, Proxy->Session, Proxy->TempDirForModelWithExternalData))
941   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to recreate session!")
942   Завершает вызов без значения
946 Если (!Proxy->ConfigureTensors(false))
948   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to configure tensors!")
949   Завершает вызов без значения
953 Цикл — for (int32 i = 0; i < Proxy->OutputSymbolicTensors.Num(); i++)
955   Объявляет — const NNE::FTensorDesc SymbolicTensorDesc = Proxy->OutputSymbolicTensors[i];
957   Если (SymbolicTensorDesc.GetShape().IsConcrete())
959     Объявляет — FTensor Tensor = FTensor::MakeFromSymbolicDesc(SymbolicTensorDesc);
960     Вызывает Proxy->OutputTensors.Emplace(Tensor)
961     Вызывает ResultOutputTensorShapes.Emplace(Tensor.GetShape())
963   Иначе
965     Цикл — for (int32 j = 0; j < SymbolicTensorDesc.GetShape().Rank(); j++)
967       Если (SymbolicTensorDesc.GetShape().GetData()[j] < 0)
969         Вызывает UE_LOGF(LogNNERuntimeORT, Warning, "Tensor '%s' has free dimension '%ls'.", Proxy->OutputTensorNames[i], *Proxy->OutputSymbolicDimensionNames[i][j])
973     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "One or more output tensors contain free dimensions!")
974     Завершает вызов без значения
978 Вызывает Proxy->SetOutputTensorShapes(ResultOutputTensorShapes)
```

<a id="sym-533205"></a>

## UE::NNERuntimeORT::Private::CreateTensor

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 985 · function

```
Ort::Value UE::NNERuntimeORT::Private::CreateTensor(const OrtDmlApi & DmlApi,const Ort::MemoryInfo & MemoryInfo,FRHIBuffer * Buffer,const FTensor & Tensor,ONNXTensorElementDataType ElementDataType,TArray<std::unique_ptr<void,void (*)(void *)>> & DmlAllocatorResources)
```

AST · строки 985–1018

```
988 Вызывает checkf(Buffer, TEXT("CreateTensor needs Buffer to be set"))
990 Объявляет — ID3D12Resource* NativeD3D12Resource = GetID3D12DynamicRHI()->RHIGetResource(Buffer);
992 Объявляет — void* DmlAllocatorResourcePtr;
993 Вызывает Ort::ThrowOnError(DmlApi.CreateGPUAllocationFromD3DResource(NativeD3D12Resource, &DmlAllocatorResourcePtr))
995 Объявляет — std::unique_ptr<void, void (*)(void*)> DmlAllocatorResource(DmlAllocatorResourcePtr, [] (void* Ptr) { const OrtDmlApi* DmlApi; Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi))); DmlApi->FreeGPUAllocation(Ptr); });
1004 Объявляет — uint64 SizeInBytes = static_cast<uint64>(NativeD3D12Resource->GetDesc().Width);
1006 Объявляет — TUniquePtr<int64_t[]> Shape = MakeUnique<int64_t[]>(Tensor.GetShape().Rank());
1007 Цикл — for (int32 i = 0; i < Tensor.GetShape().Rank(); ++i)
1009   Записывает в Shape.Get()[i] значение Tensor.GetShape().GetData()[i]
1011 Объявляет — const uint32 ShapeLen{ (uint32)Tensor.GetShape().Rank() };
1013 Объявляет — Ort::Value Result = Ort::Value::CreateTensor(MemoryInfo, DmlAllocatorResource.get(), SizeInBytes, Shape.Get(), ShapeLen, ElementDataType);
1015 Вызывает DmlAllocatorResources.Add(MoveTemp(DmlAllocatorResource))
1017 Возвращает Result
```

<a id="sym-533206"></a>

## UE::NNERuntimeORT::Private::CreateTensor::__anonf019adbe0402

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 997 · function

```
UE::NNERuntimeORT::Private::CreateTensor::__anonf019adbe0402(void* Ptr)
```

Лямбда AST · строки 997–1002

```
996 Захват лямбды — []
998 Объявляет — const OrtDmlApi* DmlApi;
999 Вызывает Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi)))
1001 Вызывает DmlApi->FreeGPUAllocation(Ptr)
```

<a id="sym-533207"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 1024 · function

```
FModelInstanceORTDmlRDG::EEnqueueRDGStatus UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG(FRDGBuilder & GraphBuilder,TConstArrayView<NNE::FTensorBindingRDG> Inputs,TConstArrayView<NNE::FTensorBindingRDG> Outputs)
```

AST с фрагментами · строки 1024–1161

```
1026 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG", FColor::Magenta)
1028 Если (InputTensorShapes.IsEmpty())
1030   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Input shapes are not set, please call SetInputTensorShapes.")
1031   Возвращает EEnqueueRDGStatus::Fail
1034 Если (Inputs.Num() != InitialInputSymbolicTensors.Num())
1036   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Input bindings need to match input tensor descriptor count (got %d, expected %d).", Inputs.Num(), InitialInputSymbolicTensors.Num())
1037   Возвращает EEnqueueRDGStatus::Fail
1040 Если (!Outputs.IsEmpty() && Outputs.Num() != InitialOutputSymbolicTensors.Num())
1042   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Output binding can be empty or needs to match output tensor descriptor count (got %d, expected %d).", Outputs.Num(), InitialOutputSymbolicTensors.Num())
1043   Возвращает EEnqueueRDGStatus::Fail
1046 Объявляет — FORTModelInstanceRDGParameters* PassParameters = GraphBuilder.AllocParameters<FORTModelInstanceRDGParameters>();
1047 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
1049   Объявляет — const NNE::FTensorBindingRDG& Binding = Inputs[i];
1050   Если (!Binding.Buffer && InputTensors[i].GetDataSize() != 0)
1052     Вызывает UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d is not set but given size by tensor descriptor is non-zero %" UINT64_FMT "."), i, InputTensors[i].GetDataSize())
1053     Возвращает EEnqueueRDGStatus::Fail
1056   Вызывает PassParameters->InputBuffers.Emplace(Binding.Buffer, ERHIAccess::CopySrc)
1059 Цикл — for (int32 i = 0; i < Outputs.Num(); i++)
1061   Вызывает PassParameters->OutputBuffers.Emplace(Outputs[i].Buffer, ERHIAccess::CopyDest)
1064 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FNNERuntimeORTDmlRDG, "FModelInstanceORTDmlRDG::EnqueueRDG")
1066 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass"), PassParameters, ERDGPassFlags::Readback, [Proxy = Proxy, InputTensors = InputTensors, PassParameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass", FColor::Magenta); TArray<FRHIBuffer*> InputBuffers; InputBuffers.SetNumUninitialized(PassParameters->InputBuffers.Num()); for (int32 i = 0; i < PassParameters->InputBuffers.Num(); i++) { InputBuffers[i] = PassParameters->InputBuffers[i]->GetRHI(); } TArray<FRHIBuffer*> OutputBuffers; OutputBuffers.SetNumZeroed(Proxy->OutputSymbolicTensors.Num()); for (int32 i = 0; i < PassParameters->OutputBuffers.Num(); i++) { OutputBuffers[i] = PassParameters->OutputBuffers[i]->GetRHI(); } // Submit previous work here to the GPU to avoid ORT Session Run() dispatching its work first RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread); RHICmdList.EnqueueLambda([Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers] (FRHICommandListImmediate& RHICmdList) { GetID3D12PlatformDynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Graphics, [Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers] (ID3D12CommandQueue* D3D12CommandQueue) { SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass RHIRunOnQueue", FColor::Magenta); #if WITH_EDITOR try #endif // WITH_EDITOR { if (!Proxy->Session.IsValid()) { UE_LOGF(LogNNERuntimeORT, Error, "Invalid Session, may be Init() should have been called."); return; } const OrtDmlApi* DmlApi; Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi))); Ort::MemoryInfo MemoryInfo("DML", OrtAllocatorType::OrtDeviceAllocator, 0, OrtMemType::OrtMemTypeDefault); TArray<std::unique_ptr<void, void (*)(void*)>> DmlAllocatorResources; TArray<Ort::Value> OrtInputTensors; TArray<Ort::Value> OrtOutputTensors; for (int32 i = 0; i < InputBuffers.Num(); i++) { const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(InputTensors[i].GetDataSize()); if (InputBuffers[i] && InputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes) { UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, InputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, InputTensors[i].GetDataSize()); return; } OrtInputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, InputBuffers[i], InputTensors[i], Proxy->InputTensorsORTType[i], DmlAllocatorResources)); } for (int32 i = 0; i < OutputBuffers.Num(); i++) { const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(Proxy->OutputTensors[i].GetDataSize()); if (OutputBuffers[i] && OutputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes) { UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding output tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, OutputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, Proxy->OutputTensors[i].GetDataSize()); return; } if (OutputBuffers[i]) { OrtOutputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, OutputBuffers[i], Proxy->OutputTensors[i], Proxy->OutputTensorsORTType[i], DmlAllocatorResources)); } else { OrtOutputTensors.Emplace(nullptr); } } Proxy->Session->Run(Ort::RunOptions{ nullptr }, Proxy->InputTensorNames.GetData(), &OrtInputTensors[0], Proxy->InputTensorNames.Num(), Proxy->OutputTensorNames.GetData(), &OrtOutputTensors[0], Proxy->OutputTensorNames.Num()); } #if WITH_EDITOR catch (const Ort::Exception& Exception) { UE_LOGF(LogNNERuntimeORT, Error, "ORT Exception: %ls", UTF8_TO_TCHAR(Exception.what())); } catch (...) { UE_LOGF(LogNNERuntimeORT, Error, "ORT Exception: Unknown!"); } #endif // WITH_EDITOR }, false); }); })
1160 Возвращает EEnqueueRDGStatus::Ok
```

<a id="sym-533208"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG::__anonf019adbe0502

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 1068 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG::__anonf019adbe0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 1068–1158

```
1067 Захват лямбды — [Proxy = Proxy, InputTensors = InputTensors, PassParameters]
1069 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass", FColor::Magenta)
1071 Объявляет — TArray<FRHIBuffer*> InputBuffers;
1072 Вызывает InputBuffers.SetNumUninitialized(PassParameters->InputBuffers.Num())
1073 Цикл — for (int32 i = 0; i < PassParameters->InputBuffers.Num(); i++)
1075   Записывает в InputBuffers[i] значение PassParameters->InputBuffers[i]->GetRHI()
1078 Объявляет — TArray<FRHIBuffer*> OutputBuffers;
1079 Вызывает OutputBuffers.SetNumZeroed(Proxy->OutputSymbolicTensors.Num())
1080 Цикл — for (int32 i = 0; i < PassParameters->OutputBuffers.Num(); i++)
1082   Записывает в OutputBuffers[i] значение PassParameters->OutputBuffers[i]->GetRHI()
1086 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1088 Вызывает RHICmdList.EnqueueLambda([Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers] (FRHICommandListImmediate& RHICmdList) { GetID3D12PlatformDynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Graphics, [Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers] (ID3D12CommandQueue* D3D12CommandQueue) { SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass RHIRunOnQueue", FColor::Magenta); #if WITH_EDITOR try #endif // WITH_EDITOR { if (!Proxy->Session.IsValid()) { UE_LOGF(LogNNERuntimeORT, Error, "Invalid Session, may be Init() should have been called."); return; } const OrtDmlApi* DmlApi; Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi))); Ort::MemoryInfo MemoryInfo("DML", OrtAllocatorType::OrtDeviceAllocator, 0, OrtMemType::OrtMemTypeDefault); TArray<std::unique_ptr<void, void (*)(void*)>> DmlAllocatorResources; TArray<Ort::Value> OrtInputTensors; TArray<Ort::Value> OrtOutputTensors; for (int32 i = 0; i < InputBuffers.Num(); i++) { const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(InputTensors[i].GetDataSize()); if (InputBuffers[i] && InputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes) { UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, InputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, InputTensors[i].GetDataSize()); return; } OrtInputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, InputBuffers[i], InputTensors[i], Proxy->InputTensorsORTType[i], DmlAllocatorResources)); } for (int32 i = 0; i < OutputBuffers.Num(); i++) { const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(Proxy->OutputTensors[i].GetDataSize()); if (OutputBuffers[i] && OutputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes) { UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding output tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, OutputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, Proxy->OutputTensors[i].GetDataSize()); return; } if (OutputBuffers[i]) { OrtOutputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, OutputBuffers[i], Proxy->OutputTensors[i], Proxy->OutputTensorsORTType[i], DmlAllocatorResources)); } else { OrtOutputTensors.Emplace(nullptr); } } Proxy->Session->Run(Ort::RunOptions{ nullptr }, Proxy->InputTensorNames.GetData(), &OrtInputTensors[0], Proxy->InputTensorNames.Num(), Proxy->OutputTensorNames.GetData(), &OrtOutputTensors[0], Proxy->OutputTensorNames.Num()); } #if WITH_EDITOR catch (const Ort::Exception& Exception) { UE_LOGF(LogNNERuntimeORT, Error, "ORT Exception: %ls", UTF8_TO_TCHAR(Exception.what())); } catch (...) { UE_LOGF(LogNNERuntimeORT, Error, "ORT Exception: Unknown!"); } #endif // WITH_EDITOR }, false); })
```

<a id="sym-533209"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG::__anonf019adbe0502::__anonf019adbe0602

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 1089 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG::__anonf019adbe0502::__anonf019adbe0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 1089–1157

```
1088 Захват лямбды — [Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers]
1090 Вызывает GetID3D12PlatformDynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Graphics, [Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers] (ID3D12CommandQueue* D3D12CommandQueue) { SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass RHIRunOnQueue", FColor::Magenta); #if WITH_EDITOR try #endif // WITH_EDITOR { if (!Proxy->Session.IsValid()) { UE_LOGF(LogNNERuntimeORT, Error, "Invalid Session, may be Init() should have been called."); return; } const OrtDmlApi* DmlApi; Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi))); Ort::MemoryInfo MemoryInfo("DML", OrtAllocatorType::OrtDeviceAllocator, 0, OrtMemType::OrtMemTypeDefault); TArray<std::unique_ptr<void, void (*)(void*)>> DmlAllocatorResources; TArray<Ort::Value> OrtInputTensors; TArray<Ort::Value> OrtOutputTensors; for (int32 i = 0; i < InputBuffers.Num(); i++) { const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(InputTensors[i].GetDataSize()); if (InputBuffers[i] && InputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes) { UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, InputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, InputTensors[i].GetDataSize()); return; } OrtInputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, InputBuffers[i], InputTensors[i], Proxy->InputTensorsORTType[i], DmlAllocatorResources)); } for (int32 i = 0; i < OutputBuffers.Num(); i++) { const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(Proxy->OutputTensors[i].GetDataSize()); if (OutputBuffers[i] && OutputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes) { UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding output tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, OutputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, Proxy->OutputTensors[i].GetDataSize()); return; } if (OutputBuffers[i]) { OrtOutputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, OutputBuffers[i], Proxy->OutputTensors[i], Proxy->OutputTensorsORTType[i], DmlAllocatorResources)); } else { OrtOutputTensors.Emplace(nullptr); } } Proxy->Session->Run(Ort::RunOptions{ nullptr }, Proxy->InputTensorNames.GetData(), &OrtInputTensors[0], Proxy->InputTensorNames.Num(), Proxy->OutputTensorNames.GetData(), &OrtOutputTensors[0], Proxy->OutputTensorNames.Num()); } #if WITH_EDITOR catch (const Ort::Exception& Exception) { UE_LOGF(LogNNERuntimeORT, Error, "ORT Exception: %ls", UTF8_TO_TCHAR(Exception.what())); } catch (...) { UE_LOGF(LogNNERuntimeORT, Error, "ORT Exception: Unknown!"); } #endif // WITH_EDITOR }, false)
```

<a id="sym-533210"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG::__anonf019adbe0502::__anonf019adbe0602::__anonf019adbe0702

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.cpp, строка 1091 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG::__anonf019adbe0502::__anonf019adbe0602::__anonf019adbe0702(ID3D12CommandQueue* D3D12CommandQueue)
```

Лямбда AST с фрагментами · строки 1091–1156

```
1090 Захват лямбды — [Proxy = Proxy, InputTensors = InputTensors, InputBuffers = InputBuffers, OutputBuffers = OutputBuffers]
1092 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceORTDmlRDG::EnqueueRDG.AddPass RHIRunOnQueue", FColor::Magenta)
1093 Ветка препроцессора — #if WITH_EDITOR
1094   Фрагмент с неоднозначным синтаксисом — try
1097 Если (!Proxy->Session.IsValid())
1099   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Invalid Session, may be Init() should have been called.")
1100   Завершает вызов без значения
1103 Объявляет — const OrtDmlApi* DmlApi;
1104 Вызывает Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi)))
1106 Объявляет — Ort::MemoryInfo MemoryInfo("DML", OrtAllocatorType::OrtDeviceAllocator, 0, OrtMemType::OrtMemTypeDefault);
1108 Объявляет — TArray<std::unique_ptr<void, void (*)(void*)>> DmlAllocatorResources;
1109 Объявляет — TArray<Ort::Value> OrtInputTensors;
1110 Объявляет — TArray<Ort::Value> OrtOutputTensors;
1112 Цикл — for (int32 i = 0; i < InputBuffers.Num(); i++)
1114   Объявляет — const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(InputTensors[i].GetDataSize());
1115   Если (InputBuffers[i] && InputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes)
1117     Вызывает UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding input tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, InputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, InputTensors[i].GetDataSize())
1118     Завершает вызов без значения
1121   Вызывает OrtInputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, InputBuffers[i], InputTensors[i], Proxy->InputTensorsORTType[i], DmlAllocatorResources))
1123 Цикл — for (int32 i = 0; i < OutputBuffers.Num(); i++)
1125   Объявляет — const uint64 DmlImpliedSizeBytes = CalcRDGBufferSizeForDirectML(Proxy->OutputTensors[i].GetDataSize());
1126   Если (OutputBuffers[i] && OutputBuffers[i]->GetDesc().Size < DmlImpliedSizeBytes)
1128     Вызывает UE_LOG(LogNNERuntimeORT, Error, TEXT("Binding output tensor %d size does not match tensor buffer size required by DirectML (got %d, expected %" UINT64_FMT ", data size was %" UINT64_FMT ")."), i, OutputBuffers[i]->GetDesc().Size, DmlImpliedSizeBytes, Proxy->OutputTensors[i].GetDataSize())
1129     Завершает вызов без значения
1132   Если (OutputBuffers[i])
1134     Вызывает OrtOutputTensors.Add(CreateTensor(*DmlApi, MemoryInfo, OutputBuffers[i], Proxy->OutputTensors[i], Proxy->OutputTensorsORTType[i], DmlAllocatorResources))
1136   Иначе
1138     Вызывает OrtOutputTensors.Emplace(nullptr)
1142 Вызывает Proxy->Session->Run(Ort::RunOptions{ nullptr }, Proxy->InputTensorNames.GetData(), &OrtInputTensors[0], Proxy->InputTensorNames.Num(), Proxy->OutputTensorNames.GetData(), &OrtOutputTensors[0], Proxy->OutputTensorNames.Num())
1146 Ветка препроцессора — #if WITH_EDITOR
1147   Вложенное определение — catch (const Ort::Exception& Exception)
1151   Вложенное определение — catch (...)
```

<a id="sym-533211"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::~FModelInstanceORTBase

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 28 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTBase::~FModelInstanceORTBase()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533212"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 30 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorDescs() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533167)

<a id="sym-533213"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 31 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorDescs() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533168)

<a id="sym-533214"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 32 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetInputTensorShapes() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533169)

<a id="sym-533215"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 33 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTBase::GetOutputTensorShapes() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533170)

<a id="sym-533216"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 34 · prototype

```
ModelInterface::ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTBase::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

Реализация для этой записи пока не установлена.

<a id="sym-533217"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTBase::FModelInstanceORTBase

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 38 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTBase::FModelInstanceORTBase()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-533218"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::FModelInstanceORTRunSync

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 51 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::FModelInstanceORTRunSync(const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

[Разбор связанной реализации](symbols-0534.md#sym-533172)

<a id="sym-533219"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::~FModelInstanceORTRunSync

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 52 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::~FModelInstanceORTRunSync()
```

[Разбор связанной реализации](symbols-0534.md#sym-533173)

<a id="sym-533220"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 54 · prototype

```
ModelInterface::ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0534.md#sym-533177)

<a id="sym-533221"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 56 · prototype

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::Init(TConstArrayView64<uint8> ModelData)
```

[Разбор связанной реализации](symbols-0534.md#sym-533174)

<a id="sym-533222"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::RunSync

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 58 · prototype

```
ModelInterface::ERunSyncStatus UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::RunSync(TConstArrayView<TensorBinding> InInputBindings,TConstArrayView<TensorBinding> InOutputBindings)
```

[Разбор связанной реализации](symbols-0534.md#sym-533179)

<a id="sym-533223"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::InitializedAndConfigureMembers

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 61 · prototype

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::InitializedAndConfigureMembers()
```

[Разбор связанной реализации](symbols-0534.md#sym-533175)

<a id="sym-533224"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::ConfigureTensors

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 62 · prototype

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTRunSync::ConfigureTensors(const bool InIsInput)
```

[Разбор связанной реализации](symbols-0534.md#sym-533176)

<a id="sym-533225"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTCpu::FModelInstanceORTCpu

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 90 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTCpu::FModelInstanceORTCpu(const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

AST · строки 90–90

```
90 Инициализирует — : FModelInstanceORTRunSync(InRuntimeConf, InEnvironment)
90 Пустое тело функции.
```

<a id="sym-533226"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTCpu::~FModelInstanceORTCpu

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 91 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTCpu::~FModelInstanceORTCpu()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533227"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTCpu::InitializedAndConfigureMembers

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 94 · prototype

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTCpu::InitializedAndConfigureMembers()
```

[Разбор связанной реализации](symbols-0534.md#sym-533182)

<a id="sym-533228"></a>

## UE::NNERuntimeORT::Private::FModelORTCpu::FModelORTCpu

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 100 · prototype

```
UE::NNERuntimeORT::Private::FModelORTCpu::FModelORTCpu(TSharedRef<FEnvironment> InEnvironment,TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

[Разбор связанной реализации](symbols-0534.md#sym-533181)

<a id="sym-533229"></a>

## UE::NNERuntimeORT::Private::FModelORTCpu::~FModelORTCpu

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 101 · prototype

```
UE::NNERuntimeORT::Private::FModelORTCpu::~FModelORTCpu()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533230"></a>

## UE::NNERuntimeORT::Private::FModelORTCpu::CreateModelInstanceCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 103 · prototype

```
TSharedPtr<NNE::IModelInstanceCPU> UE::NNERuntimeORT::Private::FModelORTCpu::CreateModelInstanceCPU()
```

[Разбор связанной реализации](symbols-0534.md#sym-533180)

<a id="sym-533231"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlGPU::FModelORTDmlGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 114 · prototype

```
UE::NNERuntimeORT::Private::FModelORTDmlGPU::FModelORTDmlGPU(TSharedRef<FEnvironment> InEnvironment,TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

[Разбор связанной реализации](symbols-0534.md#sym-533184)

<a id="sym-533232"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlGPU::~FModelORTDmlGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 115 · prototype

```
UE::NNERuntimeORT::Private::FModelORTDmlGPU::~FModelORTDmlGPU()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533233"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlGPU::CreateModelInstanceGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 117 · prototype

```
TSharedPtr<NNE::IModelInstanceGPU> UE::NNERuntimeORT::Private::FModelORTDmlGPU::CreateModelInstanceGPU()
```

[Разбор связанной реализации](symbols-0534.md#sym-533183)

<a id="sym-533234"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::FModelInstanceORTDmlGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 127 · function

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::FModelInstanceORTDmlGPU(const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

AST · строки 127–127

```
127 Инициализирует — : FModelInstanceORTRunSync(InRuntimeConf, InEnvironment)
127 Пустое тело функции.
```

<a id="sym-533235"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::~FModelInstanceORTDmlGPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 128 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::~FModelInstanceORTDmlGPU()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533236"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::InitializedAndConfigureMembers

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 131 · prototype

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTDmlGPU::InitializedAndConfigureMembers()
```

[Разбор связанной реализации](symbols-0534.md#sym-533185)

<a id="sym-533237"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlRDG::FModelORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 137 · prototype

```
UE::NNERuntimeORT::Private::FModelORTDmlRDG::FModelORTDmlRDG(TSharedRef<FEnvironment> InEnvironment,TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

[Разбор связанной реализации](symbols-0534.md#sym-533186)

<a id="sym-533238"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlRDG::~FModelORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 139 · prototype

```
UE::NNERuntimeORT::Private::FModelORTDmlRDG::~FModelORTDmlRDG()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533239"></a>

## UE::NNERuntimeORT::Private::FModelORTDmlRDG::CreateModelInstanceRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 141 · prototype

```
TSharedPtr<NNE::IModelInstanceRDG> UE::NNERuntimeORT::Private::FModelORTDmlRDG::CreateModelInstanceRDG()
```

[Разбор связанной реализации](symbols-0534.md#sym-533187)

<a id="sym-533240"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FModelInstanceORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 155 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::FModelInstanceORTDmlRDG(TSharedRef<UE::NNE::FSharedModelData> InModelData,const FRuntimeConf & InRuntimeConf,TSharedRef<FEnvironment> InEnvironment)
```

[Разбор связанной реализации](symbols-0534.md#sym-533193)

<a id="sym-533241"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::~FModelInstanceORTDmlRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 157 · prototype

```
UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::~FModelInstanceORTDmlRDG()
```

[Разбор связанной реализации](symbols-0534.md#sym-533194)

<a id="sym-533242"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 159 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorDescs() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533196)

<a id="sym-533243"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorDescs

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 160 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorDescs() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533198)

<a id="sym-533244"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 161 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetInputTensorShapes() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533197)

<a id="sym-533245"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 162 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::GetOutputTensorShapes() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533199)

<a id="sym-533246"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 164 · prototype

```
ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0534.md#sym-533200)

<a id="sym-533247"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 165 · prototype

```
ESetInputTensorShapesStatus UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::SetInputTensorShapes_RenderThread(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0534.md#sym-533202)

<a id="sym-533248"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::Init

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 167 · prototype

```
bool UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::Init()
```

[Разбор связанной реализации](symbols-0534.md#sym-533195)

<a id="sym-533249"></a>

## UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModel.h, строка 169 · prototype

```
EEnqueueRDGStatus UE::NNERuntimeORT::Private::FModelInstanceORTDmlRDG::EnqueueRDG(FRDGBuilder & GraphBuilder,TConstArrayView<NNE::FTensorBindingRDG> Inputs,TConstArrayView<NNE::FTensorBindingRDG> Outputs)
```

[Разбор связанной реализации](symbols-0534.md#sym-533207)

<a id="sym-533250"></a>

## UE::NNERuntimeORT::Private::operator <<

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModelFormat.h, строка 17 · function

```
FArchive & UE::NNERuntimeORT::Private::operator <<(FArchive & Ar,FOnnxAdditionalDataDescriptor & AdditionalDataDescriptor)
```

Границы Ctags · строки 17–23

```
19 Операция — Ar << AdditionalDataDescriptor.Path
20 Операция — Ar << AdditionalDataDescriptor.Offset
21 Операция — Ar << AdditionalDataDescriptor.Size
22 Возвращает Ar
```

<a id="sym-533251"></a>

## UE::NNERuntimeORT::Private::operator <<

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModelFormat.h, строка 32 · function

```
FArchive & UE::NNERuntimeORT::Private::operator <<(FArchive & Ar,FOnnxDataDescriptor & OnnxDataDescriptor)
```

Границы Ctags · строки 32–37

```
34 Операция — Ar << OnnxDataDescriptor.OnnxModelDataSize
35 Операция — Ar << OnnxDataDescriptor.AdditionalDataDescriptors
36 Возвращает Ar
```

<a id="sym-533252"></a>

## DEFINE_LOG_CATEGORY

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogNNEOnnxruntime)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-533253"></a>

## UE::NNERuntimeORT::Private::DllHelper::GetDllHandle

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 21 · function

```
bool UE::NNERuntimeORT::Private::DllHelper::GetDllHandle(const FString & DllPath,TArray<void * > & DllHandles)
```

AST · строки 21–41

```
23 Объявляет — void *DllHandle = nullptr;
25 Если (!FPaths::FileExists(DllPath))
27   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to find the third party library %ls.", *DllPath)
28   Возвращает false
31 Записывает в DllHandle значение FPlatformProcess::GetDllHandle(*DllPath)
33 Если (!DllHandle)
35   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to load the third party library %ls.", *DllPath)
36   Возвращает false
39 Вызывает DllHandles.Add(DllHandle)
40 Возвращает true
```

<a id="sym-533254"></a>

## UE::NNERuntimeORT::Private::EnvironmentHelper::CreateOrtEnvFromSettings

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 46 · function

```
void UE::NNERuntimeORT::Private::EnvironmentHelper::CreateOrtEnvFromSettings(const UNNERuntimeORTSettings * Settings,FEnvironment & Environment)
```

AST · строки 46–60

```
48 Ветка препроцессора — #if WITH_EDITOR
49   Объявляет — FThreadingOptions ThreadingOptions = Settings->EditorThreadingOptions;
50   Ветка препроцессора — #else
51     Объявляет — FThreadingOptions ThreadingOptions = Settings->GameThreadingOptions;
54 Объявляет — UE::NNERuntimeORT::Private::FEnvironment::FConfig Config{};
55 Записывает в Config.bUseGlobalThreadPool значение ThreadingOptions.bUseGlobalThreadPool
56 Записывает в Config.IntraOpNumThreads значение ThreadingOptions.IntraOpNumThreads
57 Записывает в Config.InterOpNumThreads значение ThreadingOptions.InterOpNumThreads
59 Вызывает Environment.Configure(Config)
```

<a id="sym-533255"></a>

## FNNERuntimeORTModule::StartupModule

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 64 · function

```
void FNNERuntimeORTModule::StartupModule()
```

AST · строки 64–130

```
66 Объявляет — using namespace UE::NNERuntimeORT::Private;
68 Объявляет — const FString PluginDir = IPluginManager::Get().FindPlugin("NNERuntimeORT")->GetBaseDir();
69 Объявляет — const FString OrtSharedLibPath = FPaths::Combine(PluginDir, TEXT(UE_STRINGIZE(ONNXRUNTIME_SHAREDLIB_PATH)));
71 Если (!DllHelper::GetDllHandle(OrtSharedLibPath, DllHandles))
73   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to load ONNX Runtime shared library. ORT Runtimes won't be available.")
74   Завершает вызов без значения
77 Объявляет — void* OrtDllHandle = DllHandles.Last();
79 Объявляет — bool bDirectMLDllLoaded = false;
81 Ветка препроцессора — #if PLATFORM_WINDOWS
82   Объявляет — const FString ModuleDir = FPlatformProcess::GetModulesDirectory();
83   Объявляет — const FString DirectMLSharedLibPath = FPaths::Combine(ModuleDir, TEXT(UE_STRINGIZE(DIRECTML_PATH)), TEXT("DirectML.dll"));
85   Записывает в bDirectMLDllLoaded значение DllHelper::GetDllHandle(DirectMLSharedLibPath, DllHandles)
86   Если (!bDirectMLDllLoaded)
88     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to load DirectML shared library. ORT Dml Runtime won't be available.")
92 Объявляет — TUniquePtr<UE::NNEOnnxruntime::OrtApiFunctions> OrtApiFunctions = UE::NNEOnnxruntime::LoadApiFunctions(OrtDllHandle);
93 Если (!OrtApiFunctions.IsValid())
95   Вызывает UE_LOGF(LogNNERuntimeORT, Fatal, "Failed to load ONNX Runtime shared library functions!")
96   Завершает вызов без значения
99 Вызывает Ort::InitApi(OrtApiFunctions->OrtGetApiBase()->GetApi(ORT_API_VERSION))
101 Записывает в Environment значение MakeShared<FEnvironment>()
103 Вызывает EnvironmentHelper::CreateOrtEnvFromSettings(GetDefault<UNNERuntimeORTSettings>(), *Environment)
106 Записывает в NNERuntimeORTDml значение MakeRuntimeDml(bDirectMLDllLoaded)
107 Если (NNERuntimeORTDml.IsValid())
109   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeDmlInterface(NNERuntimeORTDml.Get());
111   Вызывает NNERuntimeORTDml->Init(Environment.ToSharedRef(), bDirectMLDllLoaded)
112   Вызывает NNERuntimeORTDml->AddToRoot()
113   Вызывает UE::NNE::RegisterRuntime(RuntimeDmlInterface)
117 Записывает в NNERuntimeORTCpu значение NewObject<UNNERuntimeORTCpu>()
118 Если (NNERuntimeORTCpu.IsValid())
120   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeCPUInterface(NNERuntimeORTCpu.Get());
122   Вызывает NNERuntimeORTCpu->Init(Environment.ToSharedRef())
123   Вызывает NNERuntimeORTCpu->AddToRoot()
124   Вызывает UE::NNE::RegisterRuntime(RuntimeCPUInterface)
127 Ветка препроцессора — #if WITH_EDITOR
128   Вызывает GetMutableDefault<UNNERuntimeORTSettings>()->OnSettingChanged().AddRaw(this, &FNNERuntimeORTModule::OnSettingsChanged)
```

<a id="sym-533256"></a>

## FNNERuntimeORTModule::ShutdownModule

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 132 · function

```
void FNNERuntimeORTModule::ShutdownModule()
```

AST · строки 132–169

```
134 Ветка препроцессора — #if WITH_EDITOR
135   Если (UObjectInitialized())
137     Вызывает GetMutableDefault<UNNERuntimeORTSettings>()->OnSettingChanged().RemoveAll(this)
142 Если (NNERuntimeORTCpu.IsValid())
144   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeCPUInterface(NNERuntimeORTCpu.Get());
146   Вызывает UE::NNE::UnregisterRuntime(RuntimeCPUInterface)
147   Вызывает NNERuntimeORTCpu->RemoveFromRoot()
148   Вызывает NNERuntimeORTCpu.Reset()
152 Если (NNERuntimeORTDml.IsValid())
154   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeDmlInterface(NNERuntimeORTDml.Get());
156   Вызывает UE::NNE::UnregisterRuntime(RuntimeDmlInterface)
157   Вызывает NNERuntimeORTDml->RemoveFromRoot()
158   Вызывает NNERuntimeORTDml.Reset()
161 Вызывает Environment.Reset()
164 Перебор — for(void* DllHandle : DllHandles)
166   Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
168 Вызывает DllHandles.Empty()
```

<a id="sym-533257"></a>

## FNNERuntimeORTModule::OnSettingsChanged

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 172 · function

```
void FNNERuntimeORTModule::OnSettingsChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 172–178

```
174 Вызывает UE_LOGF(LogNNERuntimeORT, Log, "Settings %ls changed: %ls", *InObject->GetName(), *InPropertyChangedEvent.GetPropertyName().ToString())
175 Вызывает UE_LOGF(LogNNERuntimeORT, Warning, "It is recommended to restart the Editor if settings %ls changed! Otherwise they might not be fully applied.", *InObject->GetName())
177 Вызывает UE::NNERuntimeORT::Private::EnvironmentHelper::CreateOrtEnvFromSettings(CastChecked<UNNERuntimeORTSettings>(InObject), *Environment)
```

<a id="sym-533258"></a>

## IMPLEMENT_MODULE

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.cpp, строка 181 · prototype

```
IMPLEMENT_MODULE(FNNERuntimeORTModule,NNERuntimeORT)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-533259"></a>

## FNNERuntimeORTModule::StartupModule

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.h, строка 25 · prototype

```
void FNNERuntimeORTModule::StartupModule()
```

[Разбор связанной реализации](symbols-0534.md#sym-533255)

<a id="sym-533260"></a>

## FNNERuntimeORTModule::ShutdownModule

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.h, строка 26 · prototype

```
void FNNERuntimeORTModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0534.md#sym-533256)

<a id="sym-533261"></a>

## FNNERuntimeORTModule::OnSettingsChanged

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTModule.h, строка 29 · prototype

```
void FNNERuntimeORTModule::OnSettingsChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0534.md#sym-533257)

<a id="sym-533262"></a>

## UNNERuntimeORTSettings::UNNERuntimeORTSettings

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTSettings.cpp, строка 7 · function

```
UNNERuntimeORTSettings::UNNERuntimeORTSettings(const FObjectInitializer & ObjectInitlaizer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitlaizer)
9 Пустое тело функции.
```

<a id="sym-533263"></a>

## UNNERuntimeORTSettings::GetCategoryName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTSettings.cpp, строка 13 · function

```
FName UNNERuntimeORTSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TEXT("Plugins")
```

<a id="sym-533264"></a>

## UNNERuntimeORTSettings::GetSectionText

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTSettings.cpp, строка 19 · function

```
FText UNNERuntimeORTSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "NNERuntimeORTPlugin", "NNERuntimeORTSettingsSection", "NNERuntimeORT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает NSLOCTEXT("NNERuntimeORTPlugin", "NNERuntimeORTSettingsSection", "NNERuntimeORT")
```

<a id="sym-533265"></a>

## UNNERuntimeORTSettings::UNNERuntimeORTSettings

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTSettings.h, строка 54 · prototype

```
UNNERuntimeORTSettings::UNNERuntimeORTSettings(const FObjectInitializer & ObjectInitlaizer)
```

[Разбор связанной реализации](symbols-0534.md#sym-533262)

<a id="sym-533266"></a>

## UNNERuntimeORTSettings::GetCategoryName

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTSettings.h, строка 67 · prototype

```
FName UNNERuntimeORTSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533263)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-533267"></a>

## UNNERuntimeORTSettings::GetSectionText

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTSettings.h, строка 69 · prototype

```
FText UNNERuntimeORTSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0534.md#sym-533264)

<a id="sym-533268"></a>

## UE::NNERuntimeORT::Private::FTensor::FTensor

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTTensor.h, строка 15 · prototype

```
UE::NNERuntimeORT::Private::FTensor::FTensor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533269"></a>

## UE::NNERuntimeORT::Private::FTensor::GetShape

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTTensor.h, строка 18 · function

```
const NNE::FTensorShape & UE::NNERuntimeORT::Private::FTensor::GetShape() const
```

Границы Ctags · строки 18–21

```
20 Возвращает Shape
```

<a id="sym-533270"></a>

## UE::NNERuntimeORT::Private::FTensor::GetDataSize

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTTensor.h, строка 23 · function

```
uint64 UE::NNERuntimeORT::Private::FTensor::GetDataSize() const
```

AST · строки 23–26

```
25 Возвращает DataSize
```

<a id="sym-533271"></a>

## UE::NNERuntimeORT::Private::FTensor::Make

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTTensor.h, строка 28 · function

```
FTensor UE::NNERuntimeORT::Private::FTensor::Make(const NNE::FTensorShape & InShape,ENNETensorDataType DataType)
```

AST · строки 28–36

```
30 Вызывает check(InShape.Volume() <= TNumericLimits<uint32>::Max())
32 Объявляет — FTensor Tensor;
33 Записывает в Tensor.Shape значение InShape
34 Записывает в Tensor.DataSize значение (uint64)NNE::GetTensorDataTypeSizeInBytes(DataType) * InShape.Volume()
35 Возвращает Tensor
```

<a id="sym-533272"></a>

## UE::NNERuntimeORT::Private::FTensor::MakeFromSymbolicDesc

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTTensor.h, строка 38 · function

```
FTensor UE::NNERuntimeORT::Private::FTensor::MakeFromSymbolicDesc(const NNE::FTensorDesc & TensorDesc)
```

AST · строки 38–41

```
40 Возвращает Make(NNE::FTensorShape::MakeFromSymbolic(TensorDesc.GetShape()), TensorDesc.GetDataType())
```

<a id="sym-533273"></a>

## UE::NNERuntimeORT::Private::CreateD3D12Device

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 33 · function

```
Microsoft::WRL::ComPtr<ID3D12Device1> UE::NNERuntimeORT::Private::CreateD3D12Device(IUnknown * AdapterPtr,D3D_FEATURE_LEVEL FeatureLevel)
```

AST · строки 33–60

```
35 Объявляет — using Microsoft::WRL::ComPtr;
37 Объявляет — void* D3D12Module = FPlatformProcess::GetDllHandle(TEXT("d3d12.dll"));
38 Если (!D3D12Module)
40   Вызывает UE_LOGF(LogNNERuntimeORT, Log, "Failed to load module 'd3d12.dll'")
41   Возвращает {}
44 Объявляет — decltype(&D3D12CreateDevice) D3D12CreateDeviceFun = reinterpret_cast<decltype(&D3D12CreateDevice)>(FPlatformProcess::GetDllExport(D3D12Module, TEXT("D3D12CreateDevice")));
45 Если (!D3D12CreateDeviceFun)
47   Вызывает UE_LOGF(LogNNERuntimeORT, Log, "Failed to get export 'D3D12CreateDevice' from module 'd3d12.dll'")
48   Возвращает {}
51 Объявляет — ComPtr<ID3D12Device1> D3D12Device;
52 Объявляет — HRESULT Hr = D3D12CreateDeviceFun(AdapterPtr, FeatureLevel, IID_PPV_ARGS(&D3D12Device));
53 Если (FAILED(Hr))
55   Вызывает UE_LOGF(LogNNERuntimeORT, Log, "Failed to create D3D12 device, D3D12CreateDevice error code :%x", Hr)
56   Возвращает {}
59 Возвращает D3D12Device
```

<a id="sym-533274"></a>

## UE::NNERuntimeORT::Private::IsRHID3D12Available

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 63 · function

```
bool UE::NNERuntimeORT::Private::IsRHID3D12Available()
```

AST · строки 63–70

```
65 Ветка препроцессора — #if PLATFORM_WINDOWS
66   Возвращает IsRHID3D12()
67   Ветка препроцессора — #else
68     Возвращает false
```

<a id="sym-533275"></a>

## UE::NNERuntimeORT::Private::IsD3D12Available

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 74 · function

```
bool UE::NNERuntimeORT::Private::IsD3D12Available()
```

AST с фрагментами · строки 74–135

```
76 Ветка препроцессора — #if PLATFORM_WINDOWS
77   Объявляет — using Microsoft::WRL::ComPtr;
79   Объявляет — const int32 DeviceIndex = 0;
81   Объявляет — void* DxCoreModule = FPlatformProcess::GetDllHandle(TEXT("DXCore.dll"));
82   Если (!DxCoreModule)
84     Возвращает false
87   Операция — using DXCoreCreateAdapterFactoryFunType = HRESULT __stdcall(REFIID, void**);
89   Объявляет — DXCoreCreateAdapterFactoryFunType* DxCoreCreateAdapterFactoryFun = reinterpret_cast<DXCoreCreateAdapterFactoryFunType*>(FPlatformProcess::GetDllExport(DxCoreModule, TEXT("DXCoreCreateAdapterFactory")));
90   Если (!DxCoreCreateAdapterFactoryFun)
92     Возвращает false
95   Объявляет — ComPtr<IDXCoreAdapterFactory> Factory;
96   Объявляет — HRESULT Hr = DxCoreCreateAdapterFactoryFun(IID_PPV_ARGS(&Factory));
97   Если (FAILED(Hr))
99     Возвращает false
102   Объявляет — const GUID DxGUIDs[] = { DXCORE_ADAPTER_ATTRIBUTE_D3D12_CORE_COMPUTE };
104   Объявляет — ComPtr<IDXCoreAdapterList> AdapterList;
105   Записывает в Hr значение Factory->CreateAdapterList(ARRAYSIZE(DxGUIDs), DxGUIDs, IID_PPV_ARGS(&AdapterList))
106   Если (FAILED(Hr))
108     Возвращает false
111   Объявляет — const uint32 AdapterCount = AdapterList->GetAdapterCount();
112   Если (AdapterCount <= DeviceIndex)
114     Вызывает UE_LOGF(LogNNERuntimeORT, Warning, "Invalid device index %d. Number of available devices is %d.", DeviceIndex, AdapterCount)
115     Возвращает false
118   Объявляет — ComPtr<IDXCoreAdapter> Adapter;
119   Записывает в Hr значение AdapterList->GetAdapter(static_cast<uint32_t>(DeviceIndex), IID_PPV_ARGS(&Adapter))
120   Если (FAILED(Hr))
122     Возвращает false
125   Объявляет — ComPtr<ID3D12Device> Device = CreateD3D12Device(Adapter.Get(), D3D_FEATURE_LEVEL_1_0_CORE);
126   Если (!Device)
128     Возвращает false
131   Возвращает true
132   Ветка препроцессора — #else
133     Возвращает false
```

<a id="sym-533276"></a>

## UE::NNERuntimeORT::Private::GetGraphOptimizationLevel

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 170 · function

```
GraphOptimizationLevel UE::NNERuntimeORT::Private::GetGraphOptimizationLevel(const FGraphOptimizationLevels & OptimizationLevels,bool bIsOnline,bool bIsCooking)
```

AST · строки 170–187

```
172 Если (bIsOnline)
174   Возвращает OptimizationLevels.Online
176 Иначе
178   Если (bIsCooking)
180     Возвращает OptimizationLevels.Cooking
182   Иначе
184     Возвращает OptimizationLevels.Offline
```

<a id="sym-533277"></a>

## UE::NNERuntimeORT::Private::OrtHelper::GetShape

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 191 · function

```
TArray<uint32> UE::NNERuntimeORT::Private::OrtHelper::GetShape(const Ort::Value & OrtTensor)
```

AST · строки 191–214

```
193 Объявляет — OrtTensorTypeAndShapeInfo* TypeAndShapeInfoPtr = nullptr;
194 Объявляет — size_t DimensionsCount = 0;
196 Вызывает Ort::ThrowOnError(Ort::GetApi().GetTensorTypeAndShape(OrtTensor, &TypeAndShapeInfoPtr))
197 Вызывает Ort::ThrowOnError(Ort::GetApi().GetDimensionsCount(TypeAndShapeInfoPtr, &DimensionsCount))
199 Объявляет — TArray<int64_t> OrtShape;
201 Вызывает OrtShape.SetNumUninitialized(DimensionsCount)
202 Вызывает Ort::ThrowOnError(Ort::GetApi().GetDimensions(TypeAndShapeInfoPtr, OrtShape.GetData(), OrtShape.Num()))
203 Вызывает Ort::GetApi().ReleaseTensorTypeAndShapeInfo(TypeAndShapeInfoPtr)
205 Объявляет — TArray<uint32> Result;
207 Вызывает Algo::Transform(OrtShape, Result, [](int64_t Value) { check(Value >= 0); return (uint32)Value; })
213 Возвращает Result
```

<a id="sym-533278"></a>

## UE::NNERuntimeORT::Private::OrtHelper::GetShape::__anonc2fc55de0102

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 208 · function

```
UE::NNERuntimeORT::Private::OrtHelper::GetShape::__anonc2fc55de0102(int64_t Value)
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — []
209 Вызывает check(Value >= 0)
210 Возвращает (uint32)Value
```

<a id="sym-533279"></a>

## UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 217 · function

```
GraphOptimizationLevel UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForCPU(bool bIsOnline,bool bIsCooking)
```

Возвращает результат GetGraphOptimizationLevel с аргументами OrtCpuOptimizationLevels, bIsOnline, bIsCooking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает GetGraphOptimizationLevel(OrtCpuOptimizationLevels, bIsOnline, bIsCooking)
```

<a id="sym-533280"></a>

## UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForDML

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 222 · function

```
GraphOptimizationLevel UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForDML(bool bIsOnline,bool bIsCooking)
```

Возвращает результат GetGraphOptimizationLevel с аргументами OrtDmlOptimizationLevels, bIsOnline, bIsCooking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает GetGraphOptimizationLevel(OrtDmlOptimizationLevels, bIsOnline, bIsCooking)
```

<a id="sym-533281"></a>

## UE::NNERuntimeORT::Private::CreateSessionOptionsDefault

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 227 · function

```
TUniquePtr<Ort::SessionOptions> UE::NNERuntimeORT::Private::CreateSessionOptionsDefault(const TSharedRef<FEnvironment> & Environment)
```

AST · строки 227–259

```
229 Объявляет — const FEnvironment::FConfig Config = Environment->GetConfig();
231 Объявляет — TUniquePtr<Ort::SessionOptions> SessionOptions = MakeUnique<Ort::SessionOptions>();
234 Если (Config.bUseGlobalThreadPool)
236   Вызывает SessionOptions->DisablePerSessionThreads()
238 Иначе
240   Вызывает SessionOptions->SetIntraOpNumThreads(Config.IntraOpNumThreads)
241   Вызывает SessionOptions->SetInterOpNumThreads(Config.InterOpNumThreads)
246 Если (CVarNNERuntimeORTEnableProfiling.GetValueOnAnyThread())
248   Объявляет — FString ProfilingFilePrefix("NNERuntimeORTProfile_");
249   Обновляет ProfilingFilePrefix операцией += с FString::FromInt(ORTProfilingSessionNumber)
250   Операция — ++ORTProfilingSessionNumber
251   Ветка препроцессора — #if PLATFORM_WINDOWS
252     Вызывает SessionOptions->EnableProfiling(*ProfilingFilePrefix)
253     Ветка препроцессора — #else
254       Вызывает SessionOptions->EnableProfiling(TCHAR_TO_ANSI(*ProfilingFilePrefix))
258 Возвращает SessionOptions
```

<a id="sym-533282"></a>

## UE::NNERuntimeORT::Private::CreateSessionOptionsForDirectML

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 261 · function

```
TUniquePtr<Ort::SessionOptions> UE::NNERuntimeORT::Private::CreateSessionOptionsForDirectML(const TSharedRef<FEnvironment> & Environment,bool bRHID3D12Required)
```

AST · строки 261–370

```
263 Ветка препроцессора — #if PLATFORM_WINDOWS
264   Объявляет — using Microsoft::WRL::ComPtr;
266   Объявляет — TUniquePtr<Ort::SessionOptions> SessionOptions = CreateSessionOptionsDefault(Environment);
267   Если (!SessionOptions.IsValid())
269     Возвращает {}
273   Вызывает SessionOptions->SetExecutionMode(ExecutionMode::ORT_SEQUENTIAL)
274   Вызывает SessionOptions->DisableMemPattern()
276   Если (!bRHID3D12Required && !IsRHID3D12())
278     Объявляет — const int32 DeviceIndex = 0;
280     Объявляет — const OrtDmlApi* DmlApi = nullptr;
281     Вызывает Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi)))
282     Если (!DmlApi)
284       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Ort DirectML Api not available!")
285       Возвращает {}
288     Объявляет — OrtStatusPtr Status = DmlApi->SessionOptionsAppendExecutionProvider_DML(*SessionOptions.Get(), DeviceIndex);
289     Если (Status)
291       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to add DirectML execution provider to OnnxRuntime session options: %ls", ANSI_TO_TCHAR(Ort::GetApi().GetErrorMessage(Status)))
292       Возвращает {}
295     Возвращает SessionOptions
298   Если (!GDynamicRHI)
300     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "No RHI found, could not initialize")
301     Возвращает {}
305   Объявляет — ID3D12DynamicRHI* RHI = nullptr;
306   Если (IsRHID3D12())
308     Записывает в RHI значение GetID3D12DynamicRHI()
310   Иначе
312     Если (GDynamicRHI)
314       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "%ls RHI is not supported by DirectML, please use D3D12.", GDynamicRHI->GetName())
315       Возвращает {}
317     Иначе
319       Вызывает UE_LOGF(LogNNERuntimeORT, Error, "No RHI found")
320       Возвращает {}
324   Вызывает check(RHI)
326   Объявляет — const int32 DeviceIndex = 0;
328   Объявляет — ID3D12Device* D3D12Device = RHI->RHIGetDevice(DeviceIndex);
329   Если (!D3D12Device)
331     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to get D3D12 Device from RHI for device index %d", DeviceIndex)
332     Возвращает {}
335   Объявляет — DML_CREATE_DEVICE_FLAGS DmlCreateFlags = DML_CREATE_DEVICE_FLAG_NONE;
338   Если (GRHIGlobals.IsDebugLayerEnabled)
340     Обновляет DmlCreateFlags операцией |= с DML_CREATE_DEVICE_FLAG_DEBUG
343   Объявляет — ComPtr<IDMLDevice> DmlDevice;
344   Объявляет — HRESULT Hr = DMLCreateDevice(D3D12Device, DmlCreateFlags, IID_PPV_ARGS(&DmlDevice));
345   Если (FAILED(Hr))
347     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to create DirectML device, DMLCreateDevice error code :%x", Hr)
348     Возвращает {}
351   Объявляет — const OrtDmlApi* DmlApi = nullptr;
352   Вызывает Ort::ThrowOnError(Ort::GetApi().GetExecutionProviderApi("DML", ORT_API_VERSION, reinterpret_cast<const void**>(&DmlApi)))
353   Если (!DmlApi)
355     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Ort DirectML Api not available!")
356     Возвращает {}
359   Объявляет — OrtStatusPtr Status = DmlApi->SessionOptionsAppendExecutionProvider_DML1(*SessionOptions, DmlDevice.Get(), RHI->RHIGetCommandQueue());
360   Если (Status)
362     Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to add DirectML execution provider to OnnxRuntime session options: %ls", ANSI_TO_TCHAR(Ort::GetApi().GetErrorMessage(Status)))
363     Возвращает {}
366   Возвращает SessionOptions
367   Ветка препроцессора — #else
368     Возвращает {}
```

<a id="sym-533283"></a>

## UE::NNERuntimeORT::Private::OptimizeModel

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 372 · function

```
bool UE::NNERuntimeORT::Private::OptimizeModel(const TSharedRef<FEnvironment> & Environment,Ort::SessionOptions & SessionOptions,TConstArrayView64<uint8> & InputModel,TArray64<uint8> & OptimizedModel)
```

AST · строки 372–403

```
375 Вызывает SCOPED_NAMED_EVENT_TEXT("OrtHelper::OptimizeModel", FColor::Magenta)
377 Объявляет — FString ProjIntermediateDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
378 Объявляет — FString ModelOptimizedPath = FPaths::CreateTempFilename(*ProjIntermediateDir, TEXT("ORTOptimizerPass_Optimized"), TEXT(".onnx"));
380 Ветка препроцессора — #if PLATFORM_WINDOWS
381   Вызывает SessionOptions.SetOptimizedModelFilePath(*ModelOptimizedPath)
382   Ветка препроцессора — #else
383     Вызывает SessionOptions.SetOptimizedModelFilePath(StringCast<ANSICHAR>(*ModelOptimizedPath).Get())
387 Объявляет — TUniquePtr<Ort::Session> Session = CreateOrtSessionFromArray(Environment.Get(), InputModel, SessionOptions);
388 Если (!Session)
390   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "Failed to create ONNX Runtime session")
392   Вызывает IFileManager::Get().Delete(*ModelOptimizedPath)
394   Возвращает false
398 Вызывает FFileHelper::LoadFileToArray(OptimizedModel, *ModelOptimizedPath)
400 Вызывает IFileManager::Get().Delete(*ModelOptimizedPath)
402 Возвращает true
```

<a id="sym-533284"></a>

## UE::NNERuntimeORT::Private::TranslateTensorTypeORTToNNE

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 405 · function

```
TypeInfoORT UE::NNERuntimeORT::Private::TranslateTensorTypeORTToNNE(ONNXTensorElementDataType OrtDataType)
```

AST · строки 405–499

```
407 Объявляет — ENNETensorDataType DataType = ENNETensorDataType::None;
408 Объявляет — uint64 ElementSize = 0;
410 Выбор ветви — switch (OrtDataType)
411   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UNDEFINED
412     Записывает в DataType значение ENNETensorDataType::None
413     Записывает в ElementSize значение 0
414     Выходит из ближайшего цикла или switch — break;
416   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT
417     Записывает в DataType значение ENNETensorDataType::Float
418     Записывает в ElementSize значение sizeof(float)
419     Выходит из ближайшего цикла или switch — break;
421   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT8
422     Записывает в DataType значение ENNETensorDataType::UInt8
423     Записывает в ElementSize значение sizeof(uint8)
424     Выходит из ближайшего цикла или switch — break;
425   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT8
426     Записывает в DataType значение ENNETensorDataType::Int8
427     Записывает в ElementSize значение sizeof(int8)
428     Выходит из ближайшего цикла или switch — break;
429   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT16
430     Записывает в DataType значение ENNETensorDataType::UInt16
431     Записывает в ElementSize значение sizeof(uint16)
432     Выходит из ближайшего цикла или switch — break;
433   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT16
434     Записывает в DataType значение ENNETensorDataType::Int16
435     Записывает в ElementSize значение sizeof(int16)
436     Выходит из ближайшего цикла или switch — break;
438   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT32
439     Записывает в DataType значение ENNETensorDataType::Int32
440     Записывает в ElementSize значение sizeof(int32)
441     Выходит из ближайшего цикла или switch — break;
443   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_INT64
444     Записывает в DataType значение ENNETensorDataType::Int64
445     Записывает в ElementSize значение sizeof(int64)
446     Выходит из ближайшего цикла или switch — break;
448   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
449     Записывает в DataType значение ENNETensorDataType::Char
450     Записывает в ElementSize значение sizeof(char)
451     Выходит из ближайшего цикла или switch — break;
453   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_BOOL
454     Записывает в DataType значение ENNETensorDataType::Boolean
455     Записывает в ElementSize значение sizeof(bool)
456     Выходит из ближайшего цикла или switch — break;
458   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16
459     Записывает в DataType значение ENNETensorDataType::Half
460     Записывает в ElementSize значение 2
461     Выходит из ближайшего цикла или switch — break;
463   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_DOUBLE
464     Записывает в DataType значение ENNETensorDataType::Double
465     Записывает в ElementSize значение sizeof(double)
466     Выходит из ближайшего цикла или switch — break;
468   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT32
469     Записывает в DataType значение ENNETensorDataType::UInt32
470     Записывает в ElementSize значение sizeof(uint32)
471     Выходит из ближайшего цикла или switch — break;
473   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_UINT64
474     Записывает в DataType значение ENNETensorDataType::UInt64
475     Записывает в ElementSize значение sizeof(uint64)
476     Выходит из ближайшего цикла или switch — break;
478   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_COMPLEX64
479     Записывает в DataType значение ENNETensorDataType::Complex64
480     Записывает в ElementSize значение 8
481     Выходит из ближайшего цикла или switch — break;
483   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_COMPLEX128
484     Записывает в DataType значение ENNETensorDataType::Complex128
485     Записывает в ElementSize значение 16
486     Выходит из ближайшего цикла или switch — break;
488   Ветка ONNX_TENSOR_ELEMENT_DATA_TYPE_BFLOAT16
489     Записывает в DataType значение ENNETensorDataType::BFloat16
490     Записывает в ElementSize значение 2
491     Выходит из ближайшего цикла или switch — break;
493   Ветка default
494     Записывает в DataType значение ENNETensorDataType::None
495     Выходит из ближайшего цикла или switch — break;
498 Возвращает TypeInfoORT{ DataType, ElementSize }
```

<a id="sym-533285"></a>

## UE::NNERuntimeORT::Private::CalcRDGBufferSizeForDirectML

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 501 · function

```
uint64 UE::NNERuntimeORT::Private::CalcRDGBufferSizeForDirectML(uint64 DataSize)
```

AST · строки 501–509

```
503 Объявляет — uint64 MinimumImpliedSizeInBytes = DataSize;
506 Записывает в MinimumImpliedSizeInBytes значение (MinimumImpliedSizeInBytes + 3) & ~3ull
508 Возвращает MinimumImpliedSizeInBytes
```

<a id="sym-533286"></a>

## UE::NNERuntimeORT::Private::OrtApiCallWithStatus

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 512 · function

```
bool UE::NNERuntimeORT::Private::OrtApiCallWithStatus(FunctionType && Function,ArgTypes &&...Args)
```

AST с фрагментами · строки 512–523

```
514 Объявляет — OrtStatusPtr StatusPtr = Forward<FunctionType>(Function)(Forward<ArgTypes>(Args)...);
515 Если (StatusPtr)
517   Объявляет — OrtErrorCode Code = Ort::GetApi().GetErrorCode(StatusPtr);
518   Объявляет — const char* Message = Ort::GetApi().GetErrorMessage(StatusPtr);
519   Вызывает UE_LOGF(LogNNERuntimeORT, Error, "ONNX Runtime error %d: %s", (int32)Code, Message)
520   Возвращает false
522 Возвращает true
```

<a id="sym-533287"></a>

## UE::NNERuntimeORT::Private::GuardedOrtApiCallWithStatus

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 527 · function

```
bool UE::NNERuntimeORT::Private::GuardedOrtApiCallWithStatus(FunctionType && Function,ArgTypes &&...Args)
```

AST · строки 527–545

```
529 Если (FPlatformMisc::IsDebuggerPresent())
531   Возвращает OrtApiCallWithStatus(Forward<FunctionType>(Function), Forward<ArgTypes>(Args)...)
533 Иначе
535   Операция — __try { return OrtApiCallWithStatus(Forward<FunctionType>(Function), Forward<ArgTypes>(Args)...); } __except(EXCEPTION_EXECUTE_HANDLER) { UE_LOGF(LogNNERuntimeORT, Error, "ONNX Runtime unknown exception (SEH)!"); return false; }
```

<a id="sym-533288"></a>

## UE::NNERuntimeORT::Private::CreateOrtSessionFromArray

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 548 · function

```
TUniquePtr<Ort::Session> UE::NNERuntimeORT::Private::CreateOrtSessionFromArray(const FEnvironment & Environment,TConstArrayView64<uint8> ModelBuffer,const Ort::SessionOptions & SessionOptions)
```

AST · строки 548–567

```
550 Объявляет — OrtSession* SessionPtr = nullptr;
551 Ветка препроцессора — #if PLATFORM_WINDOWS && !PLATFORM_SEH_EXCEPTIONS_DISABLED
552   Объявляет — bool Success = GuardedOrtApiCallWithStatus(Ort::GetApi().CreateSessionFromArray, Environment.GetOrtEnv(), ModelBuffer.GetData(), ModelBuffer.Num(), SessionOptions, &SessionPtr);
553   Ветка препроцессора — #else
554     Объявляет — bool Success = OrtApiCallWithStatus(Ort::GetApi().CreateSessionFromArray, Environment.GetOrtEnv(), ModelBuffer.GetData(), ModelBuffer.Num(), SessionOptions, &SessionPtr);
556 Если (!Success)
558   Возвращает {}
561 Вызывает check(SessionPtr)
563 Объявляет — TUniquePtr<Ort::Session> Session;
564 Вызывает Session.Reset(static_cast<Ort::Session *>(new Ort::Session::Base(SessionPtr)))
566 Возвращает Session
```

<a id="sym-533289"></a>

## UE::NNERuntimeORT::Private::CreateOrtSession

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.cpp, строка 569 · function

```
TUniquePtr<Ort::Session> UE::NNERuntimeORT::Private::CreateOrtSession(const FEnvironment & Environment,const FString & ModelPath,const Ort::SessionOptions & SessionOptions)
```

AST · строки 569–590

```
571 Объявляет — OrtSession* SessionPtr = nullptr;
572 Ветка препроцессора — #if PLATFORM_WINDOWS && !PLATFORM_SEH_EXCEPTIONS_DISABLED
573   Объявляет — bool Success = GuardedOrtApiCallWithStatus(Ort::GetApi().CreateSession, Environment.GetOrtEnv(), *ModelPath, SessionOptions, &SessionPtr);
574   Ветка препроцессора — #elif PLATFORM_WINDOWS
575     Объявляет — bool Success = OrtApiCallWithStatus(Ort::GetApi().CreateSession, Environment.GetOrtEnv(), *ModelPath, SessionOptions, &SessionPtr);
576     Ветка препроцессора — #else
577       Объявляет — bool Success = OrtApiCallWithStatus(Ort::GetApi().CreateSession, Environment.GetOrtEnv(), StringCast<ANSICHAR>(*ModelPath).Get(), SessionOptions, &SessionPtr);
579 Если (!Success)
581   Возвращает {}
584 Вызывает check(SessionPtr)
586 Объявляет — TUniquePtr<Ort::Session> Session;
587 Вызывает Session.Reset(static_cast<Ort::Session *>(new Ort::Session::Base(SessionPtr)))
589 Возвращает Session
```

<a id="sym-533290"></a>

## UE::NNERuntimeORT::Private::IsRHID3D12Available

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 15 · prototype

```
bool UE::NNERuntimeORT::Private::IsRHID3D12Available()
```

[Разбор связанной реализации](symbols-0534.md#sym-533274)

<a id="sym-533291"></a>

## UE::NNERuntimeORT::Private::IsD3D12Available

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 17 · prototype

```
bool UE::NNERuntimeORT::Private::IsD3D12Available()
```

[Разбор связанной реализации](symbols-0534.md#sym-533275)

<a id="sym-533292"></a>

## UE::NNERuntimeORT::Private::OrtHelper::GetShape

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 21 · prototype

```
TArray<uint32> UE::NNERuntimeORT::Private::OrtHelper::GetShape(const Ort::Value & OrtTensor)
```

[Разбор связанной реализации](symbols-0534.md#sym-533277)

<a id="sym-533293"></a>

## UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForCPU

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 24 · prototype

```
GraphOptimizationLevel UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForCPU(bool bIsOnline,bool bIsCooking=false)
```

[Разбор связанной реализации](symbols-0534.md#sym-533279)

<a id="sym-533294"></a>

## UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForDML

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 26 · prototype

```
GraphOptimizationLevel UE::NNERuntimeORT::Private::GetGraphOptimizationLevelForDML(bool bIsOnline,bool bIsCooking=false)
```

[Разбор связанной реализации](symbols-0534.md#sym-533280)

<a id="sym-533295"></a>

## UE::NNERuntimeORT::Private::CreateSessionOptionsDefault

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 28 · prototype

```
TUniquePtr<Ort::SessionOptions> UE::NNERuntimeORT::Private::CreateSessionOptionsDefault(const TSharedRef<FEnvironment> & Environment)
```

[Разбор связанной реализации](symbols-0534.md#sym-533281)

<a id="sym-533296"></a>

## UE::NNERuntimeORT::Private::CreateSessionOptionsForDirectML

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 30 · prototype

```
TUniquePtr<Ort::SessionOptions> UE::NNERuntimeORT::Private::CreateSessionOptionsForDirectML(const TSharedRef<FEnvironment> & Environment,bool bRHID3D12Required=true)
```

[Разбор связанной реализации](symbols-0534.md#sym-533282)

<a id="sym-533297"></a>

## UE::NNERuntimeORT::Private::OptimizeModel

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 32 · prototype

```
bool UE::NNERuntimeORT::Private::OptimizeModel(const TSharedRef<FEnvironment> & Environment,Ort::SessionOptions & SessionOptions,TConstArrayView64<uint8> & InputModel,TArray64<uint8> & OptimizedModel)
```

[Разбор связанной реализации](symbols-0534.md#sym-533283)

<a id="sym-533298"></a>

## UE::NNERuntimeORT::Private::TranslateTensorTypeORTToNNE

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 41 · prototype

```
TypeInfoORT UE::NNERuntimeORT::Private::TranslateTensorTypeORTToNNE(ONNXTensorElementDataType OrtDataType)
```

[Разбор связанной реализации](symbols-0534.md#sym-533284)

<a id="sym-533299"></a>

## UE::NNERuntimeORT::Private::CalcRDGBufferSizeForDirectML

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 43 · prototype

```
uint64 UE::NNERuntimeORT::Private::CalcRDGBufferSizeForDirectML(uint64 DataSize)
```

[Разбор связанной реализации](symbols-0534.md#sym-533285)

<a id="sym-533300"></a>

## UE::NNERuntimeORT::Private::CreateOrtSessionFromArray

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 45 · prototype

```
TUniquePtr<Ort::Session> UE::NNERuntimeORT::Private::CreateOrtSessionFromArray(const FEnvironment & Environment,TConstArrayView64<uint8> ModelBuffer,const Ort::SessionOptions & SessionOptions)
```

[Разбор связанной реализации](symbols-0534.md#sym-533288)

<a id="sym-533301"></a>

## UE::NNERuntimeORT::Private::CreateOrtSession

Plugins/NNE/NNERuntimeORT/Source/NNERuntimeORT/Private/NNERuntimeORTUtils.h, строка 46 · prototype

```
TUniquePtr<Ort::Session> UE::NNERuntimeORT::Private::CreateOrtSession(const FEnvironment & Environment,const FString & ModelPath,const Ort::SessionOptions & SessionOptions)
```

[Разбор связанной реализации](symbols-0534.md#sym-533289)

<a id="sym-533302"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/NNEOnnxruntime.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNEOnnxruntime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category declaration
```

<a id="sym-533303"></a>

## UE::NNEOnnxruntime::LoadApiFunctions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/NNEOnnxruntime.h, строка 110 · function

```
TUniquePtr<OrtApiFunctions> UE::NNEOnnxruntime::LoadApiFunctions(void * DllHandle)
```

AST · строки 110–135

```
112 Объявляет — TUniquePtr<OrtApiFunctions> Result = MakeUnique<OrtApiFunctions>();
114 Объявляет — bool bHasLoadedFunctions = true;
115 Записывает в Result->OrtGetApiBase значение reinterpret_cast<OrtGetApiBaseFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtGetApiBase")))
116 Записывает в Result->OrtSessionOptionsAppendExecutionProvider_CPU значение reinterpret_cast<OrtSessionOptionsAppendExecutionProvider_CPUFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtSessionOptionsAppendExecutionProvider_CPU")))
117 Ветка препроцессора — #if PLATFORM_WINDOWS
118   Записывает в Result->OrtSessionOptionsAppendExecutionProvider_DML значение reinterpret_cast<OrtSessionOptionsAppendExecutionProvider_DMLFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtSessionOptionsAppendExecutionProvider_DML")))
119   Записывает в Result->OrtSessionOptionsAppendExecutionProviderEx_DML значение reinterpret_cast<OrtSessionOptionsAppendExecutionProviderEx_DMLFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtSessionOptionsAppendExecutionProviderEx_DML")))
122 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtGetApiBase
123 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtSessionOptionsAppendExecutionProvider_CPU
124 Ветка препроцессора — #if PLATFORM_WINDOWS
125   Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtSessionOptionsAppendExecutionProvider_DML
126   Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtSessionOptionsAppendExecutionProviderEx_DML
129 Если (!bHasLoadedFunctions)
131   Возвращает {}
134 Возвращает Result
```

<a id="sym-533304"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/cpu_provider_factory.h, строка 14 · prototype

```
ORT_EXPORT ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_CPU,_In_ OrtSessionOptions * options,int use_arena)
```

[Одноимённые определения макроса](macros.md#macro-1613)

<a id="sym-533305"></a>

## operator ~

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 43 · function

```
OrtDmlDeviceFilter operator ~(OrtDmlDeviceFilter a)
```

AST · строки 43–43

```
43 Возвращает (OrtDmlDeviceFilter) ~(int)a
```

<a id="sym-533306"></a>

## operator |

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 44 · function

```
OrtDmlDeviceFilter operator |(OrtDmlDeviceFilter a,OrtDmlDeviceFilter b)
```

AST · строки 44–44

```
44 Возвращает (OrtDmlDeviceFilter)((int)a | (int)b)
```

<a id="sym-533307"></a>

## operator &

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 45 · function

```
OrtDmlDeviceFilter operator &(OrtDmlDeviceFilter a,OrtDmlDeviceFilter b)
```

AST · строки 45–45

```
45 Возвращает (OrtDmlDeviceFilter)((int)a & (int)b)
```

<a id="sym-533308"></a>

## operator ^

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 46 · function

```
OrtDmlDeviceFilter operator ^(OrtDmlDeviceFilter a,OrtDmlDeviceFilter b)
```

AST · строки 46–46

```
46 Возвращает (OrtDmlDeviceFilter)((int)a ^ (int)b)
```

<a id="sym-533309"></a>

## operator |=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 47 · function

```
OrtDmlDeviceFilter & operator |=(OrtDmlDeviceFilter & a,OrtDmlDeviceFilter b)
```

Границы Ctags · строки 47–47

```
47 Возвращает (OrtDmlDeviceFilter&)((int&)a |= (int)b)
```

<a id="sym-533310"></a>

## operator &=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 48 · function

```
OrtDmlDeviceFilter & operator &=(OrtDmlDeviceFilter & a,OrtDmlDeviceFilter b)
```

Границы Ctags · строки 48–48

```
48 Возвращает (OrtDmlDeviceFilter&)((int&)a &= (int)b)
```

<a id="sym-533311"></a>

## operator ^=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 49 · function

```
OrtDmlDeviceFilter & operator ^=(OrtDmlDeviceFilter & a,OrtDmlDeviceFilter b)
```

Границы Ctags · строки 49–49

```
49 Возвращает (OrtDmlDeviceFilter&)((int&)a ^= (int)b)
```

<a id="sym-533312"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 88 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_DML,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
[[deprecated]]
This export is deprecated.
The OrtSessionOptionsAppendExecutionProvider_DML export on the OrtDmlApi should be used instead.

Creates a DirectML Execution Provider which executes on the hardware adapter with the given device_id, also known as
the adapter index. The device ID corresponds to the enumeration order of hardware adapters as given by
IDXGIFactory::EnumAdapters. A device_id of 0 always corresponds to the default adapter, which is typically the
primary display GPU installed on the system. A negative device_id is invalid.
```

<a id="sym-533313"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 103 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProviderEx_DML,_In_ OrtSessionOptions * options,_In_ IDMLDevice * dml_device,_In_ ID3D12CommandQueue * cmd_queue)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
[[deprecated]]
This export is deprecated.
The OrtSessionOptionsAppendExecutionProvider_DML1 export on the OrtDmlApi should be used instead.

Creates a DirectML Execution Provider using the given DirectML device, and which executes work on the supplied D3D12
command queue. The DirectML device and D3D12 command queue must have the same parent ID3D12Device, or an error will
be returned. The D3D12 command queue must be of type DIRECT or COMPUTE (see D3D12_COMMAND_LIST_TYPE). If this
function succeeds, the inference session maintains a strong reference on both the dml_device and the command_queue
objects.
See also: DMLCreateDevice
See also: ID3D12Device::CreateCommandQueue
```

<a id="sym-533314"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 116 · prototype

```
OrtDmlApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_DML,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Creates a DirectML Execution Provider which executes on the hardware adapter with the given device_id, also known as
the adapter index. The device ID corresponds to the enumeration order of hardware adapters as given by
IDXGIFactory::EnumAdapters. A device_id of 0 always corresponds to the default adapter, which is typically the
primary display GPU installed on the system. A negative device_id is invalid.
```

<a id="sym-533315"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 127 · prototype

```
OrtDmlApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_DML1,_In_ OrtSessionOptions * options,_In_ IDMLDevice * dml_device,_In_ ID3D12CommandQueue * cmd_queue)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Creates a DirectML Execution Provider using the given DirectML device, and which executes work on the supplied D3D12
command queue. The DirectML device and D3D12 command queue must have the same parent ID3D12Device, or an error will
be returned. The D3D12 command queue must be of type DIRECT or COMPUTE (see D3D12_COMMAND_LIST_TYPE). If this
function succeeds, the inference session maintains a strong reference on both the dml_device and the command_queue
objects.
See also: DMLCreateDevice
See also: ID3D12Device::CreateCommandQueue
```

<a id="sym-533316"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 134 · prototype

```
OrtDmlApi::ORT_API2_STATUS(CreateGPUAllocationFromD3DResource,_In_ ID3D12Resource * d3d_resource,_Out_ void ** dml_resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
CreateGPUAllocationFromD3DResource
This API creates a DML EP resource based on a user-specified D3D12 resource.
```

<a id="sym-533317"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 140 · prototype

```
OrtDmlApi::ORT_API2_STATUS(FreeGPUAllocation,_In_ void * dml_resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
FreeGPUAllocation
This API frees the DML EP resource created by CreateGPUAllocationFromD3DResource.
```

<a id="sym-533318"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 146 · prototype

```
OrtDmlApi::ORT_API2_STATUS(GetD3D12ResourceFromAllocation,_In_ OrtAllocator * provider,_In_ void * dml_resource,_Out_ ID3D12Resource ** d3d_resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
GetD3D12ResourceFromAllocation
This API gets the D3D12 resource when an OrtValue has been allocated by the DML EP.
```

<a id="sym-533319"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 153 · prototype

```
OrtDmlApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_DML2,_In_ OrtSessionOptions * options,OrtDmlDeviceOptions * device_opts)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
SessionOptionsAppendExecutionProvider_DML2
Creates a DirectML Execution Provider given the supplied device options that contain a performance preference
(high power, low power, or default) and a device filter (None, GPU, or NPU).
```

<a id="sym-533320"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 159 · prototype

```
OrtDmlApi::ORT_API2_STATUS(GetDMLDevice,_In_ OrtSessionOptions * options,_Out_ IDMLDevice ** dmlDevice)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
GetDMLDevice
returns the DML device attched to the DML execution provider
```

<a id="sym-533321"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/dml_provider_factory.h, строка 165 · prototype

```
OrtDmlApi::ORT_API2_STATUS(GetDMLCommandQueue,_In_ OrtSessionOptions * options,_Out_ ID3D12CommandQueue ** dmlCommandQueue)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
GetDMLCommandQueue
returns the command queue used by DML
```

<a id="sym-533322"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 297 · prototype

```
ORT_RUNTIME_CLASS(Env)
```

[Одноимённые определения макроса](macros.md#macro-1618)

Комментарий исходника

```
The actual types defined have an Ort prefix
```

<a id="sym-533323"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 298 · prototype

```
ORT_RUNTIME_CLASS(Status)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533324"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 299 · prototype

```
ORT_RUNTIME_CLASS(MemoryInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533325"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 300 · prototype

```
ORT_RUNTIME_CLASS(IoBinding)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533326"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 301 · prototype

```
ORT_RUNTIME_CLASS(Session)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533327"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 302 · prototype

```
ORT_RUNTIME_CLASS(Value)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533328"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 303 · prototype

```
ORT_RUNTIME_CLASS(RunOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533329"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 304 · prototype

```
ORT_RUNTIME_CLASS(TypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533330"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 305 · prototype

```
ORT_RUNTIME_CLASS(TensorTypeAndShapeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533331"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 306 · prototype

```
ORT_RUNTIME_CLASS(MapTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533332"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 307 · prototype

```
ORT_RUNTIME_CLASS(SequenceTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533333"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 308 · prototype

```
ORT_RUNTIME_CLASS(OptionalTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533334"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 309 · prototype

```
ORT_RUNTIME_CLASS(SessionOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533335"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 310 · prototype

```
ORT_RUNTIME_CLASS(CustomOpDomain)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533336"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 311 · prototype

```
ORT_RUNTIME_CLASS(ModelMetadata)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533337"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 312 · prototype

```
ORT_RUNTIME_CLASS(ThreadPoolParams)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533338"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 313 · prototype

```
ORT_RUNTIME_CLASS(ThreadingOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533339"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 314 · prototype

```
ORT_RUNTIME_CLASS(ArenaCfg)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533340"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 315 · prototype

```
ORT_RUNTIME_CLASS(PrepackedWeightsContainer)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533341"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 316 · prototype

```
ORT_RUNTIME_CLASS(TensorRTProviderOptionsV2)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533342"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 317 · prototype

```
ORT_RUNTIME_CLASS(NvTensorRtRtxProviderOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533343"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 318 · prototype

```
ORT_RUNTIME_CLASS(CUDAProviderOptionsV2)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533344"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 319 · prototype

```
ORT_RUNTIME_CLASS(CANNProviderOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533345"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 320 · prototype

```
ORT_RUNTIME_CLASS(DnnlProviderOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533346"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 321 · prototype

```
ORT_RUNTIME_CLASS(Op)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533347"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 322 · prototype

```
ORT_RUNTIME_CLASS(OpAttr)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533348"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 323 · prototype

```
ORT_RUNTIME_CLASS(Logger)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533349"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 324 · prototype

```
ORT_RUNTIME_CLASS(ShapeInferContext)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533350"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 325 · prototype

```
ORT_RUNTIME_CLASS(LoraAdapter)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533351"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 326 · prototype

```
ORT_RUNTIME_CLASS(ValueInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533352"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 327 · prototype

```
ORT_RUNTIME_CLASS(Node)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533353"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 328 · prototype

```
ORT_RUNTIME_CLASS(Graph)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533354"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 329 · prototype

```
ORT_RUNTIME_CLASS(Model)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533355"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 330 · prototype

```
ORT_RUNTIME_CLASS(ModelCompilationOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533356"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 331 · prototype

```
ORT_RUNTIME_CLASS(HardwareDevice)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533357"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 332 · prototype

```
ORT_RUNTIME_CLASS(EpDevice)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533358"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 333 · prototype

```
ORT_RUNTIME_CLASS(KeyValuePairs)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533359"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 334 · prototype

```
ORT_RUNTIME_CLASS(SyncStream)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533360"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 335 · prototype

```
ORT_RUNTIME_CLASS(ExternalInitializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533361"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 336 · prototype

```
ORT_RUNTIME_CLASS(ExternalResourceImporter)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533362"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 337 · prototype

```
ORT_RUNTIME_CLASS(ExternalMemoryHandle)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533363"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 338 · prototype

```
ORT_RUNTIME_CLASS(ExternalSemaphoreHandle)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533364"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 339 · prototype

```
ORT_RUNTIME_CLASS(DeviceEpIncompatibilityDetails)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533365"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 340 · prototype

```
ORT_RUNTIME_CLASS(EpAssignedSubgraph)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533366"></a>

## ORT_RUNTIME_CLASS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 341 · prototype

```
ORT_RUNTIME_CLASS(EpAssignedNode)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-533367"></a>

## OrtAllocator::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 403 · prototype

```
OrtAllocator::ORT_API2_STATUS(GetStats,_In_ const struct OrtAllocator * this_,_Outptr_ OrtKeyValuePairs ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
@brief Function used to get the statistics of the allocator.

Return a pointer to the OrtKeyValuePairs structure that contains the statistics of the allocator.
The user should call OrtApi::ReleaseKeyValuePairs when done.

Current known keys are:
- Limit: Bytes limit of the allocator. -1 if no limit is set.
- InUse: Number of bytes in use.
- TotalAllocated: The total number of allocated bytes by the allocator.
- MaxInUse: The maximum bytes in use.
- NumAllocs: Number of allocations.
- NumReserves: Number of reserves. (Number of calls to Reserve() in arena-based allocators)
- NumArenaExtensions: Number of arena extensions (Relevant only for arena based allocators)
- NumArenaShrinkages: Number of arena shrinkages (Relevant only for arena based allocators)
- MaxAllocSize: The max single allocation seen.

The allocator is free to add other entries as appropriate.

\note Implementation of this function is optional and GetStats may be set to a nullptr.
      If the OrtAllocator is wrapping an internal ORT allocator that does not implement GetStats
      the returned OrtKeyValuePairs instance will be empty.

\since 1.23
```

<a id="sym-533368"></a>

## OrtCUDAProviderOptions::OrtCUDAProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 622 · function

```
OrtCUDAProviderOptions::OrtCUDAProviderOptions()
```

AST · строки 622–633

```
623 Инициализирует — : device_id{}, cudnn_conv_algo_search{OrtCudnnConvAlgoSearchExhaustive}, gpu_mem_limit{SIZE_MAX}, arena_extend_strategy{}, do_copy_in_default_stream{1}, has_user_compute_stream{}, user_compute_stream{}, default_memory_arena_cfg{}, tunable_op_enable{false}, tunable_op_tuning_enable{false}, tunable_op_max_tuning_duration_ms{}
633 Пустое тело функции.
```

<a id="sym-533369"></a>

## OrtROCMProviderOptions::OrtROCMProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 709 · function

```
OrtROCMProviderOptions::OrtROCMProviderOptions()
```

AST · строки 709–721

```
710 Инициализирует — : device_id{}, miopen_conv_exhaustive_search{0}, gpu_mem_limit{SIZE_MAX}, arena_extend_strategy{}, do_copy_in_default_stream{1}, has_user_compute_stream{}, user_compute_stream{}, default_memory_arena_cfg{}, enable_hip_graph{false}, tunable_op_enable{false}, tunable_op_tuning_enable{false}, tunable_op_max_tuning_duration_ms{}
721 Пустое тело функции.
```

<a id="sym-533370"></a>

## OrtOpenVINOProviderOptions::OrtOpenVINOProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 865 · function

```
OrtOpenVINOProviderOptions::OrtOpenVINOProviderOptions()
```

AST · строки 865–872

```
865 Инициализирует — : device_type{}, enable_npu_fast_compile{}, device_id{}, num_of_threads{}, cache_dir{}, context{}, enable_opencl_throttling{}, enable_dynamic_shapes{}
872 Пустое тело функции.
```

<a id="sym-533371"></a>

## OrtGetApiBase

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 935 · prototype

```
ORT_EXPORT const OrtApiBase * ORT_API_CALL OrtGetApiBase(void)
```

Комментарий исходника

```
\brief The Onnxruntime library's entry point to access the C API

Call this to get the a pointer to an ::OrtApiBase
```

<a id="sym-533372"></a>

## OrtApi::OrtErrorCode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1163 · prototype

```
OrtApi::OrtErrorCode(ORT_API_CALL * GetErrorCode)
```

Комментарий исходника

```
\brief Get OrtErrorCode from OrtStatus

\param[in] status
\return OrtErrorCode that \p status was created with
```

<a id="sym-533373"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1186 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnv,OrtLoggingLevel log_severity_level,_In_ const char * logid,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv

\note Invoking this function will return the same instance of the environment as that returned by a previous call
to another env creation function; all arguments to this function will be ignored.
\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[out] out Returned newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533374"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1202 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithCustomLogger,_In_ OrtLoggingFunction logging_function,_In_opt_ void * logger_param,_In_ OrtLoggingLevel log_severity_level,_In_ const char * logid,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv

\note Invoking this function will return the same instance of the environment as that returned by a previous call
to another env creation function; all arguments to this function will be ignored. If you want to provide your
own logging function, consider setting it using the SetUserLoggingFunction API instead.
\param[in] logging_function A pointer to a logging function.
\param[in] logger_param A pointer to arbitrary data passed as the ::OrtLoggingFunction `param` parameter to
                        `logging_function`. This parameter is optional.
\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[out] out Returned newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533375"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1212 · prototype

```
OrtApi::ORT_API2_STATUS(EnableTelemetryEvents,_In_ const OrtEnv * env)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable Telemetry

\note Telemetry events are on by default since they are lightweight
\param[in] env

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533376"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1220 · prototype

```
OrtApi::ORT_API2_STATUS(DisableTelemetryEvents,_In_ const OrtEnv * env)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable Telemetry

\see OrtApi::EnableTelemetryEvents
\param[in] env

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533377"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1240 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSession,_In_ const OrtEnv * env,_In_ const ORTCHAR_T * model_path,_In_ const OrtSessionOptions * options,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
TODO: document the path separator convention? '/' vs '\'
TODO: should specify the access characteristics of model_path. Is this read only during the
execution of CreateSession, or does the OrtSession retain a handle to the file/directory
and continue to access throughout the OrtSession lifetime?
What sort of access is needed to model_path : read or read/write?
```

<a id="sym-533378"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1253 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionFromArray,_In_ const OrtEnv * env,_In_ const void * model_data,size_t model_data_length,_In_ const OrtSessionOptions * options,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtSession from memory

\param[in] env
\param[in] model_data
\param[in] model_data_length
\param[in] options
\param[out] out Returned newly created OrtSession. Must be freed with OrtApi::ReleaseSession

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533379"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1275 · prototype

```
OrtApi::ORT_API2_STATUS(Run,_Inout_ OrtSession * session,_In_opt_ const OrtRunOptions * run_options,_In_reads_ (input_len)const char * const * input_names,_In_reads_ (input_len)const OrtValue * const * inputs,size_t input_len,_In_reads_ (output_names_len)const char * const * output_names,size_t output_names_len,_Inout_updates_all_ (output_names_len)OrtValue ** outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Run the model in an ::OrtSession

Will not return until the model run has completed. Multiple threads might be used to run the model based on
the options in the ::OrtSession and settings used when creating the ::OrtEnv

\param[in] session
\param[in] run_options If nullptr, will use a default ::OrtRunOptions
\param[in] input_names Array of null terminated UTF8 encoded strings of the input names
\param[in] inputs Array of ::OrtValue%s of the input values
\param[in] input_len Number of elements in the input_names and inputs arrays
\param[in] output_names Array of null terminated UTF8 encoded strings of the output names
\param[in] output_names_len Number of elements in the output_names and outputs array
\param[out] outputs Array of ::OrtValue%s that the outputs are stored in. This can also be
    an array of nullptr values, in this case ::OrtValue objects will be allocated and pointers
    to them will be set into the `outputs` array.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533380"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1300 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionOptions,_Outptr_ OrtSessionOptions ** options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtSessionOptions object

To use additional providers, you must build ORT with the extra providers enabled. Then call one of these
functions to enable them in the session:<br>
  OrtSessionOptionsAppendExecutionProvider_CPU<br>
  OrtSessionOptionsAppendExecutionProvider_CUDA<br>
  OrtSessionOptionsAppendExecutionProvider_(remaining providers...)<br>
The order they are called indicates the preference order as well. In other words call this method
on your most preferred execution provider first followed by the less preferred ones.
If none are called Ort will use its internal CPU execution provider.

\param[out] options The newly created OrtSessionOptions. Must be freed with OrtApi::ReleaseSessionOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533381"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1309 · prototype

```
OrtApi::ORT_API2_STATUS(SetOptimizedModelFilePath,_Inout_ OrtSessionOptions * options,_In_ const ORTCHAR_T * optimized_model_filepath)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set filepath to save optimized model after graph level transformations

\param[in] options
\param[in] optimized_model_filepath

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533382"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1319 · prototype

```
OrtApi::ORT_API2_STATUS(CloneSessionOptions,_In_ const OrtSessionOptions * in_options,_Outptr_ OrtSessionOptions ** out_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a copy of an existing ::OrtSessionOptions

\param[in] in_options OrtSessionOptions to copy
\param[out] out_options Returned newly created ::OrtSessionOptions. Must be freed with OrtApi::ReleaseSessionOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533383"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1333 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionExecutionMode,_Inout_ OrtSessionOptions * options,ExecutionMode execution_mode)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set execution mode

Controls whether you want to execute operators in your graph sequentially or in parallel. Usually when the model
 has many branches, setting this option to ExecutionMode.ORT_PARALLEL will give you better performance.
 See [docs/ONNX_Runtime_Perf_Tuning.md] for more details.

\param[in] options
\param[in] execution_mode

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533384"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1342 · prototype

```
OrtApi::ORT_API2_STATUS(EnableProfiling,_Inout_ OrtSessionOptions * options,_In_ const ORTCHAR_T * profile_file_prefix)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable profiling for a session

\param[in] options
\param[in] profile_file_prefix

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533385"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1350 · prototype

```
OrtApi::ORT_API2_STATUS(DisableProfiling,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable profiling for a session

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533386"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1365 · prototype

```
OrtApi::ORT_API2_STATUS(EnableMemPattern,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable the memory pattern optimization

The idea is if the input shapes are the same, we could trace the internal memory allocation
and generate a memory pattern for future request. So next time we could just do one allocation
with a big chunk for all the internal memory allocation.
\note Memory pattern optimization is only available when Sequential Execution mode is enabled (see OrtApi::SetSessionExecutionMode)

\see OrtApi::DisableMemPattern

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533387"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1375 · prototype

```
OrtApi::ORT_API2_STATUS(DisableMemPattern,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable the memory pattern optimization

\see OrtApi::EnableMemPattern

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533388"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1385 · prototype

```
OrtApi::ORT_API2_STATUS(EnableCpuMemArena,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable the memory arena on CPU

Arena may pre-allocate memory for future usage.

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533389"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1393 · prototype

```
OrtApi::ORT_API2_STATUS(DisableCpuMemArena,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable the memory arena on CPU

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533390"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1402 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionLogId,_Inout_ OrtSessionOptions * options,const char * logid)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set session log id

\param[in] options
\param[in] logid The log identifier.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533391"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1413 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionLogVerbosityLevel,_Inout_ OrtSessionOptions * options,int session_log_verbosity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set session log verbosity level

Applies to session load, initialization, etc

\param[in] options
\param[in] session_log_verbosity_level \snippet{doc} snippets.dox Log Verbosity Level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533392"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1422 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionLogSeverityLevel,_Inout_ OrtSessionOptions * options,int session_log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set session log severity level

\param[in] options
\param[in] session_log_severity_level The log severity level (refer to ::OrtLoggingLevel for possible values).

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533393"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1432 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionGraphOptimizationLevel,_Inout_ OrtSessionOptions * options,GraphOptimizationLevel graph_optimization_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set the optimization level to apply when loading a graph

Please see https://onnxruntime.ai/docs/performance/model-optimizations/graph-optimizations.html for an in-depth explanation
\param[in,out] options The session options object
\param[in] graph_optimization_level The optimization level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533394"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1448 · prototype

```
OrtApi::ORT_API2_STATUS(SetIntraOpNumThreads,_Inout_ OrtSessionOptions * options,int intra_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the number of threads used to parallelize the execution within nodes

When running a single node operation, ex. add, this sets the maximum number of threads to use.

\note If built with OpenMP, this has no effect on the number of threads used. In this case
      use the OpenMP env variables to configure the number of intra op num threads.

\param[in] options
\param[in] intra_op_num_threads Number of threads to use<br>
  A value of 0 will use the default number of threads<br>

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533395"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1462 · prototype

```
OrtApi::ORT_API2_STATUS(SetInterOpNumThreads,_Inout_ OrtSessionOptions * options,int inter_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the number of threads used to parallelize the execution of the graph

If nodes can be run in parallel, this sets the maximum number of threads to use to run them in parallel.

\note If sequential execution is enabled this value is ignored, it acts as if it was set to 1.

\param[in] options
\param[in] inter_op_num_threads Number of threads to use<br>
  A value of 0 will use the default number of threads<br>

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533396"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1475 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCustomOpDomain,_In_ const char * domain,_Outptr_ OrtCustomOpDomain ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a custom op domain

\param[in] domain
\param[out] out Newly created domain. Must be freed with OrtApi::ReleaseCustomOpDomain

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533397"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1486 · prototype

```
OrtApi::ORT_API2_STATUS(CustomOpDomain_Add,_Inout_ OrtCustomOpDomain * custom_op_domain,_In_ const OrtCustomOp * op)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add a custom op to a custom op domain

\note The OrtCustomOp* pointer must remain valid until the ::OrtCustomOpDomain using it is released

\param[in] custom_op_domain
\param[in] op

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533398"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1501 · prototype

```
OrtApi::ORT_API2_STATUS(AddCustomOpDomain,_Inout_ OrtSessionOptions * options,_In_ OrtCustomOpDomain * custom_op_domain)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add custom op domain to a session options

\note The OrtCustomOpDomain* must not be deleted until all sessions using it are released

\param[in] options
\param[in] custom_op_domain

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533399"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1519 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterCustomOpsLibrary,_Inout_ OrtSessionOptions * options,_In_ const char * library_path,_Outptr_ void ** library_handle)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\deprecated Use OrtApi::RegisterCustomOpsLibrary_V2.

Registers custom ops from a shared library.

Loads a shared library (dll on windows, so on linux, etc) named 'library_path' and looks for this entry point:
	OrtStatus* RegisterCustomOps(OrtSessionOptions * options, const OrtApiBase* api);
It then passes in the provided session options to this function along with the api base.
The handle to the loaded library is returned in library_handle. It can be freed by the caller after all sessions using the passed in
session options are destroyed, or if an error occurs and it is non null.

\param[in] options
\param[in] library_path
\param[out] library_handle OS specific handle to the loaded library (Use FreeLibrary on Windows, dlclose on Linux, etc.. to unload)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533400"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1536 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetInputCount,_In_ const OrtSession * session,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get input count for a session

This number must also match the number of inputs passed to OrtApi::Run

\see OrtApi::SessionGetInputTypeInfo, OrtApi::SessionGetInputName, OrtApi::Session

\param[in] session
\param[out] out Number of inputs

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533401"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1549 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOutputCount,_In_ const OrtSession * session,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get output count for a session

This number must also match the number of outputs returned by OrtApi::Run

\see OrtApi::SessionGetOutputTypeInfo, OrtApi::SessionGetOutputName, OrtApi::Session

\param[in] session
\param[out] out Number of outputs

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533402"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1560 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOverridableInitializerCount,_In_ const OrtSession * session,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get overridable initializer count

\see OrtApi::SessionGetOverridableInitializerTypeInfo, OrtApi::SessionGetOverridableInitializerName

\param[in] session
\param[in] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533403"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1570 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetInputTypeInfo,_In_ const OrtSession * session,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get input type information

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetInputCount returns (exclusive)
\param[out] type_info Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533404"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1580 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOutputTypeInfo,_In_ const OrtSession * session,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get output type information

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOutputCount returns (exclusive)
\param[out] type_info Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533405"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1590 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOverridableInitializerTypeInfo,_In_ const OrtSession * session,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get overridable initializer type information

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOverridableInitializerCount returns (exclusive)
\param[out] type_info Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533406"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1601 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetInputName,_In_ const OrtSession * session,size_t index,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get input name

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetInputCount returns (exclusive)
\param[in] allocator
\param[out] value Set to a null terminated UTF-8 encoded string allocated using `allocator`. Must be freed using `allocator`.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533407"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1612 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOutputName,_In_ const OrtSession * session,size_t index,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get output name

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOutputCount returns (exclusive)
\param[in] allocator
\param[out] value Set to a null terminated UTF-8 encoded string allocated using `allocator`. Must be freed using `allocator`.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533408"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1623 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOverridableInitializerName,_In_ const OrtSession * session,size_t index,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get overridable initializer name

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOverridableInitializerCount returns (exclusive)
\param[in] allocator
\param[out] value Set to a null terminated UTF-8 encoded string allocated using `allocator`. Must be freed using `allocator`.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533409"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1636 · prototype

```
OrtApi::ORT_API2_STATUS(CreateRunOptions,_Outptr_ OrtRunOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtRunOptions

\param[out] out Returned newly created ::OrtRunOptions. Must be freed with OrtApi::ReleaseRunOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533410"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1647 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetRunLogVerbosityLevel,_Inout_ OrtRunOptions * options,int log_verbosity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set per-run log verbosity level

\see OrtApi::RunOptionsGetRunLogVerbosityLevel

\param[in] options
\param[in] log_verbosity_level \snippet{doc} snippets.dox Log Verbosity Level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533411"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1656 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetRunLogSeverityLevel,_Inout_ OrtRunOptions * options,int log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set per-run log severity level

\see OrtApi::RunOptionsGetRunLogSeverityLevel

\param[in] options
\param[in] log_severity_level The log severity level (refer to ::OrtLoggingLevel for possible values).
```

<a id="sym-533412"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1667 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetRunTag,_Inout_ OrtRunOptions * options,_In_ const char * run_tag)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set per-run tag

This is used in a per-run log identifier.

\see OrtApi::RunOptionsGetRunTag

\param[in] options
\param[in] run_tag The run tag.
```

<a id="sym-533413"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1678 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsGetRunLogVerbosityLevel,_In_ const OrtRunOptions * options,_Out_ int * log_verbosity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get per-run log verbosity level

\see OrtApi::RunOptionsSetRunLogVerbosityLevel

\param[in] options
\param[out] log_verbosity_level \snippet{doc} snippets.dox Log Verbosity Level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533414"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1688 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsGetRunLogSeverityLevel,_In_ const OrtRunOptions * options,_Out_ int * log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get per-run log severity level

\see OrtApi::RunOptionsSetRunLogSeverityLevel

\param[in] options
\param[out] log_severity_level The log severity level (refer to ::OrtLoggingLevel for possible values).
```

<a id="sym-533415"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1701 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsGetRunTag,_In_ const OrtRunOptions * options,_Out_ const char ** run_tag)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get per-run tag

This is used in a per-run log identifier.

\see OrtApi::RunOptionsSetRunTag

\param[in] options
\param[out] run_tag The run tag.
                    Do not free this value, it is owned by `options`. It will be invalidated if the run tag
                    changes (i.e., with OrtApi::RunOptionsSetRunTag) or `options` is freed.
```

<a id="sym-533416"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1711 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetTerminate,_Inout_ OrtRunOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set terminate flag

If a currently executing session needs to be force terminated, this can be called from another thread to force it to fail with an error.

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533417"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1721 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsUnsetTerminate,_Inout_ OrtRunOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Clears the terminate flag

Used so the OrtRunOptions instance can be used in a new OrtApi::Run call without it instantly terminating

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533418"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1739 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorAsOrtValue,_Inout_ OrtAllocator * allocator,_In_ const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a tensor

Create a tensor using a supplied ::OrtAllocator

\param[in] allocator
\param[in] shape Pointer to the tensor shape dimensions.
\param[in] shape_len The number of tensor shape dimensions.
\param[in] type
\param[out] out Returns newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533419"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1759 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorWithDataAsOrtValue,_In_ const OrtMemoryInfo * info,_Inout_ void * p_data,size_t p_data_len,_In_ const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a tensor backed by a user supplied buffer

Create a tensor with user's buffer. You can fill the buffer either before calling this function or after.
p_data is owned by caller. ReleaseValue won't release p_data.

If you wish to transfer ownership of p_data to ORT use CreateTensorWithDataAndDeleterAsOrtValue.

\param[in] info Memory description of where the p_data buffer resides (CPU vs GPU etc).
\param[in] p_data Pointer to the data buffer.
\param[in] p_data_len The number of bytes in the data buffer.
\param[in] shape Pointer to the tensor shape dimensions.
\param[in] shape_len The number of tensor shape dimensions.
\param[in] type The data type.
\param[out] out Returns newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533420"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1770 · prototype

```
OrtApi::ORT_API2_STATUS(IsTensor,_In_ const OrtValue * value,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Return if an ::OrtValue is a tensor type

\param[in] value A tensor type (string tensors are not supported)
\param[out] out Set to 1 iff ::OrtValue is a tensor, 0 otherwise

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533421"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1782 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorMutableData,_In_ OrtValue * value,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a pointer to the raw data inside a tensor

Used to read/write/modify the internal tensor data directly.
\note The returned pointer is valid until the \p value is destroyed.

\param[in] value A tensor type (string tensors are not supported)
\param[out] out Filled in with a pointer to the internal storage

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533422"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1792 · prototype

```
OrtApi::ORT_API2_STATUS(FillStringTensor,_Inout_ OrtValue * value,_In_ const char * const * s,size_t s_len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set all strings at once in a string tensor

\param[in,out] value A tensor of type ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
\param[in] s An array of strings. Each string in this array must be null terminated.
\param[in] s_len Count of strings in s (Must match the size of \p value's tensor shape)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533423"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1803 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorDataLength,_In_ const OrtValue * value,_Out_ size_t * len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get total byte length for all strings in a string tensor

Typically used with OrtApi::GetStringTensorContent

\param[in] value A tensor of type ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
\param[out] len Total byte length of all strings (does not include trailing nulls)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533424"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1824 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorContent,_In_ const OrtValue * value,_Out_writes_bytes_all_ (s_len)void * s,size_t s_len,_Out_writes_all_ (offsets_len)size_t * offsets,size_t offsets_len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get all strings from a string tensor

An example of the results:<br>
Given \p value is a string tensor with the strings { "This" "is" "a" "test" }<br>
\p s must have a size of 11 bytes<br>
\p offsets must have 4 elements<br>
After the call, these values will be filled in:<br>
\p s will contain "Thisisatest"<br>
\p offsets will contain { 0, 4, 6, 7 }<br>
The length of the last string is just s_len - offsets[last]

\param[in] value A tensor of type ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
\param[in] s Buffer to sequentially write all tensor strings to. Each string is NOT null-terminated.
\param[in] s_len Number of bytes of buffer pointed to by \p s (Get it from OrtApi::GetStringTensorDataLength)
\param[out] offsets Array of start offsets into the strings written to \p s
\param[in] offsets_len Number of elements in offsets

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533425"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1839 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToTensorInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::OrtTensorTypeAndShapeInfo from an ::OrtTypeInfo

\param[in] type_info
\param[out] out Do not free this value, it will be valid until type_info is freed.
            If type_info does not represent tensor, this value will be set to nullptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533426"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1849 · prototype

```
OrtApi::ORT_API2_STATUS(GetOnnxTypeFromTypeInfo,_In_ const OrtTypeInfo * type_info,_Out_ enum ONNXType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::ONNXType from ::OrtTypeInfo

\param[in] type_info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533427"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1861 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorTypeAndShapeInfo,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtTensorTypeAndShapeInfo object

\param[out] out Returns newly created ::OrtTensorTypeAndShapeInfo. Must be freed with OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533428"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1870 · prototype

```
OrtApi::ORT_API2_STATUS(SetTensorElementType,_Inout_ OrtTensorTypeAndShapeInfo * info,enum ONNXTensorElementDataType type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set element type in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[in] type

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533429"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1880 · prototype

```
OrtApi::ORT_API2_STATUS(SetDimensions,OrtTensorTypeAndShapeInfo * info,_In_ const int64_t * dim_values,size_t dim_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set shape information in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[in] dim_values Array with `dim_count` elements. Can contain negative values.
\param[in] dim_count Number of elements in `dim_values`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533430"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1891 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorElementType,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ enum ONNXTensorElementDataType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get element type in ::OrtTensorTypeAndShapeInfo

\see OrtApi::SetTensorElementType

\param[in] info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533431"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1903 · prototype

```
OrtApi::ORT_API2_STATUS(GetDimensionsCount,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get dimension count in ::OrtTensorTypeAndShapeInfo

\see OrtApi::GetDimensions

\param[in] info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533432"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1913 · prototype

```
OrtApi::ORT_API2_STATUS(GetDimensions,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ int64_t * dim_values,size_t dim_values_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get dimensions in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[out] dim_values Array with `dim_values_length` elements. On return, filled with the dimensions stored in the ::OrtTensorTypeAndShapeInfo
\param[in] dim_values_length Number of elements in `dim_values`. Use OrtApi::GetDimensionsCount to get this value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533433"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1924 · prototype

```
OrtApi::ORT_API2_STATUS(GetSymbolicDimensions,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_writes_all_ (dim_params_length)const char * dim_params[],size_t dim_params_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get symbolic dimension names in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[in] dim_params Array with `dim_params_length` elements. On return filled with pointers to null terminated strings of the dimension names
\param[in] dim_params_length Number of elements in `dim_params`. Use OrtApi::GetDimensionsCount to get this value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533434"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1943 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorShapeElementCount,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get total number of elements in a tensor shape from an ::OrtTensorTypeAndShapeInfo

Return the number of elements specified by the tensor shape (all dimensions multiplied by each other).
For 0 dimensions, 1 is returned. If any dimension is less than 0, the result is always -1.

Examples:<br>
[] = 1<br>
[1,3,4] = 12<br>
[2,0,4] = 0<br>
[-1,3,4] = -1<br>

\param[in] info
\param[out] out Number of elements

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533435"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1956 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorTypeAndShape,_In_ const OrtValue * value,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get type and shape information from a tensor ::OrtValue

\param[in] value Must be a tensor (not a map/sequence/etc) or will return failure
\param[out] out Newly created ::OrtTensorTypeAndShapeInfo. Must be freed with OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533436"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1965 · prototype

```
OrtApi::ORT_API2_STATUS(GetTypeInfo,_In_ const OrtValue * value,_Outptr_result_maybenull_ OrtTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get type information of an OrtValue

\param[in] value
\param[out] out Newly created ::OrtTypeInfo. Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533437"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1974 · prototype

```
OrtApi::ORT_API2_STATUS(GetValueType,_In_ const OrtValue * value,_Out_ enum ONNXType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ONNXType of an ::OrtValue

\param[in] value
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533438"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 1990 · prototype

```
OrtApi::ORT_API2_STATUS(CreateMemoryInfo,_In_ const char * name,enum OrtAllocatorType type,int id,enum OrtMemType mem_type,_Outptr_ OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtMemoryInfo

\param[in] name
\param[in] type
\param[in] id
\param[in] mem_type
\param[out] out Newly created ::OrtMemoryInfo. Must be freed with OrtAPi::ReleaseMemoryInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533439"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2003 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCpuMemoryInfo,enum OrtAllocatorType type,enum OrtMemType mem_type,_Outptr_ OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtMemoryInfo for CPU memory

Special case version of OrtApi::CreateMemoryInfo for CPU based memory. Same as using OrtApi::CreateMemoryInfo with name = "Cpu" and id = 0.

\param[in] type
\param[in] mem_type
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533440"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2016 · prototype

```
OrtApi::ORT_API2_STATUS(CompareMemoryInfo,_In_ const OrtMemoryInfo * info1,_In_ const OrtMemoryInfo * info2,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Compare ::OrtMemoryInfo objects for equality

Compares all settings of each ::OrtMemoryInfo for equality

\param[in] info1
\param[in] info2
\param[out] out Set to 0 if equal, -1 if not equal

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533441"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2025 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetName,_In_ const OrtMemoryInfo * ptr,_Out_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get name from ::OrtMemoryInfo

\param[in] ptr
\param[out] out Writes null terminated string to this pointer. Do NOT free the returned pointer. It is valid for the lifetime of the ::OrtMemoryInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533442"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2029 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetId,_In_ const OrtMemoryInfo * ptr,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the device id from ::OrtMemoryInfo
```

<a id="sym-533443"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2033 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetMemType,_In_ const OrtMemoryInfo * ptr,_Out_ OrtMemType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the ::OrtMemType from ::OrtMemoryInfo
```

<a id="sym-533444"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2037 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetType,_In_ const OrtMemoryInfo * ptr,_Out_ OrtAllocatorType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the ::OrtAllocatorType from ::OrtMemoryInfo
```

<a id="sym-533445"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2044 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorAlloc,_Inout_ OrtAllocator * ort_allocator,size_t size,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::Alloc function
```

<a id="sym-533446"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2046 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorFree,_Inout_ OrtAllocator * ort_allocator,void * p)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::Free function
```

<a id="sym-533447"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2048 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorGetInfo,_In_ const OrtAllocator * ort_allocator,_Outptr_ const struct OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::Info function
```

<a id="sym-533448"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2058 · prototype

```
OrtApi::ORT_API2_STATUS(GetAllocatorWithDefaultOptions,_Outptr_ OrtAllocator ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the default allocator

The default allocator is a CPU based, non-arena. Always returns the same pointer to the same default allocator.

\param[out] out Returned value should NOT be freed

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533449"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2075 · prototype

```
OrtApi::ORT_API2_STATUS(AddFreeDimensionOverride,_Inout_ OrtSessionOptions * options,_In_ const char * dim_denotation,_In_ int64_t dim_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Override session symbolic dimensions

Override symbolic dimensions (by specific denotation strings) with actual values if known at session initialization time to enable
optimizations that can take advantage of fixed values (such as memory planning, etc)

\param[in] options
\param[in] dim_denotation
\param[in] dim_value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533450"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2122 · prototype

```
OrtApi::ORT_API2_STATUS(GetValue,_In_ const OrtValue * value,int index,_Inout_ OrtAllocator * allocator,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get non tensor data from an ::OrtValue

If `value` is of type ONNX_TYPE_MAP, you need to retrieve the keys and values
separately. Use index=0 to retrieve keys and index=1 to retrieve values.
If `value` is of type ONNX_TYPE_SEQUENCE, use index to retrieve the index'th element
of the sequence.

\param[in] value
\param[in] index See above for usage based on `value` type
\param[in] allocator Allocator used to allocate ::OrtValue
\param[out] out Created ::OrtValue that holds the element requested. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533451"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2135 · prototype

```
OrtApi::ORT_API2_STATUS(GetValueCount,_In_ const OrtValue * value,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get non tensor value count from an ::OrtValue

If `value` is of type ONNX_TYPE_MAP 2 will always be returned. For ONNX_TYPE_SEQUENCE
the number of elements in the sequence will be returned

\param[in] value
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533452"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2152 · prototype

```
OrtApi::ORT_API2_STATUS(CreateValue,_In_reads_ (num_values)const OrtValue * const * in,size_t num_values,enum ONNXType value_type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a map or sequence ::OrtValue

To construct a map (ONNX_TYPE_MAP), use num_values = 2 and `in` should be an array of 2 ::OrtValue%s
representing keys and values.<br>

To construct a sequence (ONNX_TYPE_SEQUENCE), use num_values = N where N is the number of the elements in the
sequence. 'in' should be an array of N ::OrtValue%s.

\param[in] in See above for details
\param[in] num_values
\param[in] value_type Must be either ONNX_TYPE_MAP or ONNX_TYPE_SEQUENCE
\param[out] out Newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533453"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2177 · prototype

```
OrtApi::ORT_API2_STATUS(CreateOpaqueValue,_In_z_ const char * domain_name,_In_z_ const char * type_name,_In_ const void * data_container,size_t data_container_size,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an opaque (custom user defined type) ::OrtValue

Constructs an ::OrtValue that contains a value of non-standard type created for
experiments or while awaiting standardization. ::OrtValue in this case would contain
an internal representation of the Opaque type. Opaque types are distinguished from
each other by two strings 1) domain and 2) type name. The combination of the two
must be unique, so the type representation is properly identified internally. The combination
must be properly registered from within ORT at both compile/run time or by another API.

To construct the ::OrtValue pass domain and type names, also a pointer to a data container
the type of which must be known to both ORT and the client program. That data container may or may
not match the internal representation of the Opaque type. The sizeof(data_container) is passed for
verification purposes.

\param[in] domain_name Null terminated string of the domain name
\param[in] type_name Null terminated string of the type name
\param[in] data_container User pointer Data to populate ::OrtValue
\param[in] data_container_size Size in bytes of what `data_container` points to
\param[out] out Newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533454"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2194 · prototype

```
OrtApi::ORT_API2_STATUS(GetOpaqueValue,_In_ const char * domain_name,_In_ const char * type_name,_In_ const OrtValue * in,_Out_ void * data_container,size_t data_container_size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get internal data from an opaque (custom user defined type) ::OrtValue

Copies internal data from an opaque value into a user provided buffer

\see OrtApi::CreateOpaqueValue

\param[in] domain_name Null terminated string of the domain name
\param[in] type_name Null terminated string of the type name
\param[in] in The opaque ::OrtValue
\param[out] data_container Buffer to copy data into
\param[out] data_container_size Size in bytes of the buffer pointed to by data_container. Must match the size of the internal buffer.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533455"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2210 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_float,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ float * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a float stored as an attribute in the graph node

\param[in] info ::OrtKernelInfo instance
\param[in] name Null terminated string of the name of the attribute
\param[out] out Pointer to memory where the attribute will be stored

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533456"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2221 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_int64,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ int64_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch a 64-bit int stored as an attribute in the graph node

\param[in] info ::OrtKernelInfo instance
\param[in] name Null terminated string of the name of the attribute
\param[out] out Pointer to memory where the attribute will be stored

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533457"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2244 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_string,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch a string stored as an attribute in the graph node

If `out` is nullptr, the value of `size` is set to the true size of the string
attribute, and a success status is returned.

If the `size` parameter is greater than or equal to the actual string attribute's size,
the value of `size` is set to the true size of the string attribute, the provided memory
is filled with the attribute's contents, and a success status is returned.

If the `size` parameter is less than the actual string attribute's size and `out`
is not nullptr, the value of `size` is set to the true size of the string attribute
and a failure status is returned.)

\param[in] info ::OrtKernelInfo instance
\param[in] name Null terminated string of the name of the attribute
\param[out] out Pointer to memory where the attribute will be stored
\param[in,out] size See above comments for details

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533458"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2256 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetInputCount,_In_ const OrtKernelContext * context,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get the input count of a kernel

\see ::OrtCustomOp
```

<a id="sym-533459"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2262 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetOutputCount,_In_ const OrtKernelContext * context,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get the output count of a kernel

\see ::OrtCustomOp
```

<a id="sym-533460"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2275 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetInput,_In_ const OrtKernelContext * context,_In_ size_t index,_Out_ const OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get an input of a kernel

The function attempts fetches the input of the kernel. If the input is optional
and not present, the function returns success and out is set to nullptr.

\param[in] context ::OrtKernelContext instance
\param[in] index See KernelContext_GetInputCount for boundaries check.
\param[out] out OrtValue if the input is present otherwise is set nullptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533461"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2291 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetOutput,_Inout_ OrtKernelContext * context,_In_ size_t index,_In_ const int64_t * dim_values,size_t dim_count,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get an output of a kernel

The function attempts fetches the output of the kernel. If the output is optional
and not present, the function returns success and out is set to nullptr.

\param[in] context ::OrtKernelContext instance
\param[in] index See KernelContext_GetOutputCount for boundaries check.
\param[in] dim_values output dimensions
\param[in] dim_count number of dimensions
\param[out] out a ptr to OrtValue to output otherwise set to nullptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533462"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2297 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Env)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtEnv
@{
```

<a id="sym-533463"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2301 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Status)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtStatus
@{
```

<a id="sym-533464"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2305 · prototype

```
OrtApi::ORT_CLASS_RELEASE(MemoryInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtMemoryInfo
@{
```

<a id="sym-533465"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2309 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Session)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtSession
@{
```

<a id="sym-533466"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2313 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Value)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtValue
@{
```

<a id="sym-533467"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2317 · prototype

```
OrtApi::ORT_CLASS_RELEASE(RunOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtRunOptions
@{
```

<a id="sym-533468"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2321 · prototype

```
OrtApi::ORT_CLASS_RELEASE(TypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtTypeInfo
@{
```

<a id="sym-533469"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2325 · prototype

```
OrtApi::ORT_CLASS_RELEASE(TensorTypeAndShapeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtTensorTypeAndShapeInfo
@{
```

<a id="sym-533470"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2329 · prototype

```
OrtApi::ORT_CLASS_RELEASE(SessionOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtSessionOptions
@{
```

<a id="sym-533471"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2333 · prototype

```
OrtApi::ORT_CLASS_RELEASE(CustomOpDomain)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtCustomOpDomain
@{
```

<a id="sym-533472"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2351 · prototype

```
OrtApi::ORT_API2_STATUS(GetDenotationFromTypeInfo,_In_ const OrtTypeInfo * type_info,_Out_ const char ** const denotation,_Out_ size_t * len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get denotation from type information

Augments ::OrtTypeInfo to return denotations on the type.

This is used by WinML to determine if an input/output is intended to be an Image or a Tensor.

\param[in] type_info
\param[out] denotation Pointer to the null terminated denotation string is written to this pointer. This pointer is valid until the object is destroyed or the name is changed, do not free.
\param[out] len Length in bytes of the string returned in `denotation`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533473"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2367 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToMapTypeInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtMapTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get detailed map information from an ::OrtTypeInfo

This augments ::OrtTypeInfo to return an ::OrtMapTypeInfo when the type is a map.
The OrtMapTypeInfo has additional information about the map's key type and value type.

This is used by WinML to support model reflection APIs.

\param[out] type_info
\param[out] out A pointer to the ::OrtMapTypeInfo. Do not free this value. If type_info
            does not contain a map, this value will be set to nullptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533474"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2383 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToSequenceTypeInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtSequenceTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Cast ::OrtTypeInfo to an ::OrtSequenceTypeInfo

This api augments ::OrtTypeInfo to return an ::OrtSequenceTypeInfo when the type is a sequence.
The ::OrtSequenceTypeInfo has additional information about the sequence's element type.

This is used by WinML to support model reflection APIs.

\param[in] type_info
\param[out] out A pointer to the OrtSequenceTypeInfo. Do not free this value. If type_info
            doesn not contain a sequence, this value will be set to nullptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533475"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2401 · prototype

```
OrtApi::ORT_API2_STATUS(GetMapKeyType,_In_ const OrtMapTypeInfo * map_type_info,_Out_ enum ONNXTensorElementDataType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get key type from an ::OrtMapTypeInfo

Key types are restricted to being scalar types.

This is used by WinML to support model reflection APIs.

\param[in] map_type_info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533476"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2411 · prototype

```
OrtApi::ORT_API2_STATUS(GetMapValueType,_In_ const OrtMapTypeInfo * map_type_info,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the value type from an ::OrtMapTypeInfo

\param[in] map_type_info
\param[out] type_info A copy of the OrtTypeInfo for the map value type.
                      The user must free this value with ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533477"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2427 · prototype

```
OrtApi::ORT_API2_STATUS(GetSequenceElementType,_In_ const OrtSequenceTypeInfo * sequence_type_info,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get element type from an ::OrtSequenceTypeInfo

This is used by WinML to support model reflection APIs.

\param[in] sequence_type_info
\param[out] type_info A copy of the OrtTypeInfo for the sequence element type.
                      The user must free this value with ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533478"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2433 · prototype

```
OrtApi::ORT_CLASS_RELEASE(MapTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtMapTypeInfo
@{
```

<a id="sym-533479"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2437 · prototype

```
OrtApi::ORT_CLASS_RELEASE(SequenceTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtSequenceTypeInfo
@{
```

<a id="sym-533480"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2453 · prototype

```
OrtApi::ORT_API2_STATUS(SessionEndProfiling,_In_ OrtSession * session,_Inout_ OrtAllocator * allocator,_Outptr_ char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief End profiling and return filename of the profile data

Profiling is turned on through OrtApi::EnableProfiling

\param[in] session
\param[in] allocator
\param[out] out Null terminated string of the filename, allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533481"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2462 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetModelMetadata,_In_ const OrtSession * session,_Outptr_ OrtModelMetadata ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::OrtModelMetadata from an ::OrtSession

\param[in] session
\param[out] out Newly created ::OrtModelMetadata. Must be freed using OrtApi::ReleaseModelMetadata

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533482"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2476 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetProducerName,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `producer name` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533483"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2487 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetGraphName,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `graph name` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533484"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2498 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetDomain,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `domain` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533485"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2509 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetDescription,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `description` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533486"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2522 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataLookupCustomMetadataMap,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_In_ const char * key,_Outptr_result_maybenull_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Return data for a key in the custom metadata map in an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[in] key Null terminated string
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`
`value` will be set to nullptr if the given key is not found in the custom metadata map.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533487"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2532 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetVersion,_In_ const OrtModelMetadata * model_metadata,_Out_ int64_t * value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get version number from an ::OrtModelMetadata

\param[in] model_metadata
\param[out] value Set to the version number

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533488"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2534 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ModelMetadata)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-533489"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2553 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithGlobalThreadPools,OrtLoggingLevel log_severity_level,_In_ const char * logid,_In_ const OrtThreadingOptions * tp_options,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv

Create an environment with global threadpools that will be shared across sessions.
Use this in conjunction with OrtApi::DisablePerSessionThreads or else the session will use
its own thread pools.

\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[in] tp_options
\param[out] out Returned newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533490"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2569 · prototype

```
OrtApi::ORT_API2_STATUS(DisablePerSessionThreads,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Use global thread pool on a session

Disable using per session thread pool and use the shared global threadpool.
This should be used in conjunction with OrtApi::CreateEnvWithGlobalThreadPools.

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533491"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2580 · prototype

```
OrtApi::ORT_API2_STATUS(CreateThreadingOptions,_Outptr_ OrtThreadingOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtThreadingOptions

\param[out] out Newly created ::OrtThreadingOptions. Must be freed with OrtApi::ReleaseThreadingOptions
\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533492"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2582 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ThreadingOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-533493"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2599 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetCustomMetadataMapKeys,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_result_buffer_maybenull_ (* num_keys)char *** keys,_Out_ int64_t * num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\param[in] model_metadata
\param[in] allocator
\param[out] keys Array of null terminated strings (array count = num_keys) allocated using `allocator`.
 The strings and the pointer array must be freed using `allocator`
 `keys` will be set to nullptr if the custom metadata map is empty.
\param[out] num_keys Set to the number of elements in the `keys` array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533494"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2613 · prototype

```
OrtApi::ORT_API2_STATUS(AddFreeDimensionOverrideByName,_Inout_ OrtSessionOptions * options,_In_ const char * dim_name,_In_ int64_t dim_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Override symbolic dimensions (by specific name strings) with actual values
if known at session initialization time to enable optimizations that can
take advantage of fixed values (such as memory planning, etc)
```

<a id="sym-533495"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2632 · prototype

```
OrtApi::ORT_API2_STATUS(GetAvailableProviders,_Outptr_ char *** out_ptr,_Out_ int * provider_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the names of all available providers

\note The providers in the list are not guaranteed to be usable. They may fail to load due to missing system dependencies.
   For example, if the CUDA/cuDNN libraries are not installed, the CUDA provider will report an error when it is added to the session options.

\param[out] out_ptr Set to a pointer to an array of null terminated strings of the available providers. The entries and the
   array itself must be freed using OrtApi::ReleaseAvailableProviders
\param[out] provider_length Set to the number of entries in the `out_ptr` array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533496"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2642 · prototype

```
OrtApi::ORT_API2_STATUS(ReleaseAvailableProviders,_In_ char ** ptr,_In_ int providers_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Release data from OrtApi::GetAvailableProviders. This API will never fail
so you can rely on it in a noexcept code.

\param[in] ptr The `out_ptr` result from OrtApi::GetAvailableProviders.
\param[in] providers_length The `provider_length` result from OrtApi::GetAvailableProviders

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533497"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2657 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorElementLength,_In_ const OrtValue * value,size_t index,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the length of a single string in a string tensor

\param[in] value A string tensor
\param[in] index Index of the string in the tensor
\param[out] out Set to number of bytes of the string element

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533498"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2668 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorElement,_In_ const OrtValue * value,size_t s_len,size_t index,_Out_writes_bytes_all_ (s_len)void * s)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a single string from a string tensor

\param[in] value A string tensor
\param[in] s_len Number of bytes in the `s` buffer. Must match the value returned by OrtApi::GetStringTensorElementLength.
\param[in] index Index of the string in the tensor
\param[out] s The string element contents in UTF-8 encoding. The string is NOT null-terminated.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533499"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2678 · prototype

```
OrtApi::ORT_API2_STATUS(FillStringTensorElement,_Inout_ OrtValue * value,_In_ const char * s,size_t index)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a single string in a string tensor

\param[in] value A string tensor
\param[in] s A null terminated UTF-8 encoded string
\param[in] index Index of the string in the tensor to set

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533500"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2696 · prototype

```
OrtApi::ORT_API2_STATUS(AddSessionConfigEntry,_Inout_ OrtSessionOptions * options,_In_z_ const char * config_key,_In_z_ const char * config_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a session configuration entry as a pair of strings

If a configuration with same key exists, this will overwrite the configuration with the given config_value.

The config_key and the format of config_value are defined in onnxruntime_session_options_config_keys.h

\param[in] options
\param[in] config_key A null terminated string representation of the config key
\param[in] config_value A null terminated string representation of the config value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533501"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2713 · prototype

```
OrtApi::ORT_API2_STATUS(CreateAllocator,_In_ const OrtSession * session,_In_ const OrtMemoryInfo * mem_info,_Outptr_ OrtAllocator ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an allocator for an ::OrtSession following an ::OrtMemoryInfo

The allocator wraps the internal allocator from the OrtSession and becomes invalid when the session does.

\param[in] session
\param[in] mem_info valid ::OrtMemoryInfo instance
\param[out] out Newly created ::OrtAllocator. Must be freed with OrtApi::ReleaseAllocator

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533502"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2718 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Allocator)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an ::OrtAllocator obtained from OrtApi::CreateAllocator
```

<a id="sym-533503"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2734 · prototype

```
OrtApi::ORT_API2_STATUS(RunWithBinding,_Inout_ OrtSession * session,_In_ const OrtRunOptions * run_options,_In_ const OrtIoBinding * binding_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Run a model using Io Bindings for the inputs & outputs

\see OrtApi::Run

\param[in] session
\param[in] run_options
\param[in] binding_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533504"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2747 · prototype

```
OrtApi::ORT_API2_STATUS(CreateIoBinding,_Inout_ OrtSession * session,_Outptr_ OrtIoBinding ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtIoBinding instance

An IoBinding object allows one to bind pre-allocated ::OrtValue%s to input names.
Thus if you want to use a raw on device buffer as input or output you can avoid
extra copy during runtime.

\param[in] session
\param[out] out Newly created ::OrtIoBinding. Must be freed with OrtApi::ReleaseIoBinding

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533505"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2755 · prototype

```
OrtApi::ORT_CLASS_RELEASE(IoBinding)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an ::OrtIoBinding obtained from OrtApi::CreateIoBinding
```

<a id="sym-533506"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2767 · prototype

```
OrtApi::ORT_API2_STATUS(BindInput,_Inout_ OrtIoBinding * binding_ptr,_In_ const char * name,_In_ const OrtValue * val_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Bind an ::OrtValue to an ::OrtIoBinding input

When using OrtApi::RunWithBinding this value is used for the named input

\param[in] binding_ptr
\param[in] name Name for the model input
\param[in] val_ptr ::OrtValue of Tensor type.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533507"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2779 · prototype

```
OrtApi::ORT_API2_STATUS(BindOutput,_Inout_ OrtIoBinding * binding_ptr,_In_ const char * name,_In_ const OrtValue * val_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Bind an ::OrtValue to an ::OrtIoBinding output

When using OrtApi::RunWithBinding this value is used for the named output

\param[in] binding_ptr
\param[in] name Null terminated string of the model output name
\param[in] val_ptr ::OrtValue of Tensor type.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533508"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2796 · prototype

```
OrtApi::ORT_API2_STATUS(BindOutputToDevice,_Inout_ OrtIoBinding * binding_ptr,_In_ const char * name,_In_ const OrtMemoryInfo * mem_info_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Bind an ::OrtIoBinding output to a device

Binds the ::OrtValue to a device which is specified by ::OrtMemoryInfo.
You can either create an instance of ::OrtMemoryInfo with a device id or obtain one from the allocator that you have created/are using
This is useful when one or more outputs have dynamic shapes and, it is hard to pre-allocate and bind a chunk of
memory within ::OrtValue ahead of time.

\see OrtApi::RunWithBinding

\param[in] binding_ptr
\param[in] name Null terminated string of the device name
\param[in] mem_info_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533509"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2815 · prototype

```
OrtApi::ORT_API2_STATUS(GetBoundOutputNames,_In_ const OrtIoBinding * binding_ptr,_In_ OrtAllocator * allocator,_Out_ char ** buffer,_Out_writes_all_ (count)size_t ** lengths,_Out_ size_t * count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the names of an ::OrtIoBinding's outputs

Returns the names of the outputs in the order they were bound. This is useful after running the model
with bound outputs because the returned names are in order in which output ::OrtValue are returned. This is useful if
the order of outputs and their names is not known.

\param[in] binding_ptr
\param[in] allocator Allocator used to allocate continuous buffers for output strings and lengths.
\param[out] buffer Returns an array of non-null terminated UTF-8 strings. The number of strings stored is returned in the count parameter.
  This buffer is allocated using `allocator` and must be freed using it.
\param[out] lengths Returns an array of `count` lengths of the strings returned in `buffer`
  This buffer is allocated using `allocator` and must be freed using it.
\param[out] count Number of strings returned. If `binding_ptr` has no bound outputs, zero is returned,
             no memory allocation is performed and buffer and lengths are set to nullptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533510"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2835 · prototype

```
OrtApi::ORT_API2_STATUS(GetBoundOutputValues,_In_ const OrtIoBinding * binding_ptr,_In_ OrtAllocator * allocator,_Out_writes_all_ (output_count)OrtValue *** output,_Out_ size_t * output_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the output ::OrtValue objects from an ::OrtIoBinding

Returns an array of pointers to individually allocated ::OrtValue%s that contain results of a model execution with OrtApi::RunWithBinding
The array contains the same number of ::OrtValue%s and they are in the same order as they were bound with OrtApi::BindOutput
or OrtApi::BindOutputToDevice.

The returned ::OrtValue%s must be released using OrtApi::ReleaseValue after they are no longer needed.
The array is allocated using the specified instance of the allocator and must be freed using the same allocator after
all the ::OrtValue%s contained therein are individually released.

\param[in] binding_ptr
\param[in] allocator Allocator used to allocate output array
\param[out] output Set to the allocated array of allocated ::OrtValue outputs. Set to nullptr if there are 0 outputs.
\param[out] output_count Set to number of ::OrtValue%s returned

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533511"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2864 · prototype

```
OrtApi::ORT_API2_STATUS(TensorAt,_Inout_ OrtValue * value,const int64_t * location_values,size_t location_values_count,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Direct memory access to a specified tensor element

For example, given a tensor with shape of [3,224,224], a pointer to the element at location [2,150,128] can be retrieved

This function only works for numeric type tensors (No strings, etc).
This is a no-copy method whose returned pointer is valid until the passed in ::OrtValue is free'd.

\param[in] value
\param[in] location_values Pointer to an array of index values that specify an element's location relative to its shape
\param[in] location_values_count Number of elements in location_values. Must match the number of elements in the tensor's shape.
\param[out] out Set to a pointer to the element specified

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533512"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2884 · prototype

```
OrtApi::ORT_API2_STATUS(CreateAndRegisterAllocator,_Inout_ OrtEnv * env,_In_ const OrtMemoryInfo * mem_info,_In_ const OrtArenaCfg * arena_cfg)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an allocator and register it with the ::OrtEnv

Enables sharing the allocator between multiple sessions that use the same env instance.
Lifetime of the created allocator will be valid for the duration of the environment.
Returns an error if an allocator with the same ::OrtMemoryInfo is already registered.

See https://onnxruntime.ai/docs/get-started/with-c.html for details.

\param[in] env ::OrtEnv instance
\param[in] mem_info
\param[in] arena_cfg Pass nullptr for defaults

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533513"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2898 · prototype

```
OrtApi::ORT_API2_STATUS(SetLanguageProjection,_In_ const OrtEnv * ort_env,_In_ OrtLanguageProjection projection)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set language projection

Set the language projection for collecting telemetry data when Env is created.

The default is ORT_PROJECTION_C, which means it will classify the language not in the list to C also.

\param[in] ort_env
\param[in] projection

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533514"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2913 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetProfilingStartTimeNs,_In_ const OrtSession * session,_Outptr_ uint64_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Return the time that profiling was started

\note The timer precision varies per platform. On Windows and MacOS, the precision will be ~100ns

\param[in] session
\param[out] out nanoseconds of profiling's start time

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533515"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2930 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalIntraOpNumThreads,_Inout_ OrtThreadingOptions * tp_options,int intra_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set global intra-op thread count

This configures the global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools

\param[in] tp_options
\param[in] intra_op_num_threads Number of threads, special values:<br>
   0 = Use default thread count<br>
   1 = The invoking thread will be used; no threads will be created in the thread pool.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533516"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2943 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalInterOpNumThreads,_Inout_ OrtThreadingOptions * tp_options,int inter_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set global inter-op thread count

This configures the global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools

\param[in] tp_options
\param[in] inter_op_num_threads Number of threads, special values:<br>
   0 = Use default thread count<br>
   1 = The invoking thread will be used; no threads will be created in the thread pool.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533517"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2958 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalSpinControl,_Inout_ OrtThreadingOptions * tp_options,int allow_spinning)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set global spin control options

This will configure the global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools.
Allow spinning of thread pools when their queues are empty. This will set the value for both
inter_op and intra_op threadpools.

\param[in] tp_options
\param[in] allow_spinning Valid values are 0 or 1.<br>
  0 = It won't spin (recommended if CPU usage is high)<br>
  1 = Threadpool will spin to wait for queue to become non-empty

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533518"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 2978 · prototype

```
OrtApi::ORT_API2_STATUS(AddInitializer,_Inout_ OrtSessionOptions * options,_In_z_ const char * name,_In_ const OrtValue * val)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add a pre-allocated initializer to a session

If a model contains an initializer with a name that is same as the name passed to this call,
ORT will use this initializer instance instead of deserializing one from the model file. This
is useful when you want to share the same initializer across sessions.

\param[in] options
\param[in] name Null terminated string of the initializer name
\param[in] val ::OrtValue containing the initializer. Its lifetime and the underlying initializer buffer must be
  managed by the user (created using the OrtApi::CreateTensorWithDataAsOrtValue) and it must outlive the session object
  to which it is added.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533519"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3000 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithCustomLoggerAndGlobalThreadPools,OrtLoggingFunction logging_function,_In_opt_ void * logger_param,OrtLoggingLevel log_severity_level,_In_ const char * logid,_In_ const struct OrtThreadingOptions * tp_options,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Create a custom environment with global threadpools and logger that will be shared across sessions.
Use this in conjunction with OrtApi::DisablePerSessionThreads or else the session will use
its own thread pools.

\param[in] logging_function A pointer to a logging function.
\param[in] logger_param A pointer to arbitrary data passed as the ::OrtLoggingFunction `param` parameter to
                        `logging_function`.
\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[in] tp_options
\param[out] out Newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533520"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3016 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_CUDA,_In_ OrtSessionOptions * options,_In_ const OrtCUDAProviderOptions * cuda_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append CUDA provider to session options

If CUDA is not available (due to a non CUDA enabled build, or if CUDA is not installed on the system), this function will return failure.

\param[in] options
\param[in] cuda_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533521"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3028 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_ROCM,_In_ OrtSessionOptions * options,_In_ const OrtROCMProviderOptions * rocm_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append ROCM execution provider to the session options

If ROCM is not available (due to a non ROCM enabled build, or if ROCM is not installed on the system), this function will return failure.

\param[in] options
\param[in] rocm_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533522"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3040 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_OpenVINO,_In_ OrtSessionOptions * options,_In_ const OrtOpenVINOProviderOptions * provider_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append OpenVINO execution provider to the session options

If OpenVINO is not available (due to a non OpenVINO enabled build, or if OpenVINO is not installed on the system), this function will fail.

\param[in] options
\param[in] provider_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533523"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3057 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalDenormalAsZero,_Inout_ OrtThreadingOptions * tp_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set threading flush-to-zero and denormal-as-zero

Sets global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools.
Flush-to-zero and denormal-as-zero are applied to threads in both intra and inter global thread pool.
\note This option is not needed if the models used have no denormals. Having no denormals is recommended as this option may hurt model accuracy.

\param[in] tp_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533524"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3075 · prototype

```
OrtApi::ORT_API2_STATUS(CreateArenaCfg,_In_ size_t max_mem,int arena_extend_strategy,int initial_chunk_size_bytes,int max_dead_bytes_per_chunk,_Outptr_ OrtArenaCfg ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\deprecated Use OrtApi::CreateArenaCfgV2

This will create the configuration of an arena that can eventually be used to define an arena based allocator's behavior

\param[in] max_mem Use 0 to allow ORT to choose the default
\param[in] arena_extend_strategy Use -1 to allow ORT to choose the default, 0 = kNextPowerOfTwo, 1 = kSameAsRequested
\param[in] initial_chunk_size_bytes Use -1 to allow ORT to choose the default
\param[in] max_dead_bytes_per_chunk Use -1 to allow ORT to choose the default
\param[in] out A pointer to an OrtArenaCfg instance

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533525"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3078 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ArenaCfg)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-533526"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3095 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetGraphDescription,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Use this to obtain the description of the graph present in the model
(doc_string field of the GraphProto message within the ModelProto message).
If it doesn't exist, an empty string will be returned.

\param[in] model_metadata An instance of ::OrtModelMetadata
\param[in] allocator Allocator used to allocate the string that will be returned back
\param[out] value Set to a null terminated string allocated using `allocator`.  The caller is responsible for freeing it using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533527"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3111 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_TensorRT,_In_ OrtSessionOptions * options,_In_ const OrtTensorRTProviderOptions * tensorrt_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append TensorRT provider to session options

If TensorRT is not available (due to a non TensorRT enabled build, or if TensorRT is not installed on the system), this function will return failure.

\param[in] options
\param[in] tensorrt_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533528"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3128 · prototype

```
OrtApi::ORT_API2_STATUS(SetCurrentGpuDeviceId,_In_ int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set current GPU device ID

Set the current device id of the GPU execution provider (CUDA/tensorrt/rocm). The device id should be less
than the total number of devices available. This is only useful when multiple-GPUs are installed and it is
required to restrict execution to a single GPU.

\param[in] device_id

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533529"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3140 · prototype

```
OrtApi::ORT_API2_STATUS(GetCurrentGpuDeviceId,_In_ int * device_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get current GPU device ID

Get the current device id of the GPU execution provider (CUDA/tensorrt/rocm).

\see OrtApi::SetCurrentGpuDeviceId

\param[out] device_id

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533530"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3169 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttributeArray_float,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ float * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch an array of int64_t values stored as an attribute in the graph node


If `out` is nullptr, the value of `size` is set to the true size of the attribute
array's size, and a success status is returned.

If the `size` parameter is greater than or equal to the actual attribute array's size,
the value of `size` is set to the true size of the attribute array's size,
the provided memory is filled with the attribute's contents,
and a success status is returned.

If the `size` parameter is less than the actual attribute array's size and `out`
is not nullptr, the value of `size` is set to the true size of the attribute array's size
and a failure status is returned.)

\param[in] info instance
\param[in] name name of the attribute to be parsed
\param[out] out pointer to memory where the attribute's contents are to be stored
\param[in, out] size actual size of attribute array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533531"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3193 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttributeArray_int64,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ int64_t * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch an array of int64_t values stored as an attribute in the graph node

If `out` is nullptr, the value of `size` is set to the true size of the attribute
array's size, and a success status is returned.

If the `size` parameter is greater than or equal to the actual attribute array's size,
the value of `size` is set to the true size of the attribute array's size,
the provided memory is filled with the attribute's contents,
and a success status is returned.

If the `size` parameter is less than the actual attribute array's size and `out`
is not nullptr, the value of `size` is set to the true size of the attribute array's size
and a failure status is returned.)

\param[in] info instance
\param[in] name name of the attribute to be parsed
\param[out] out pointer to memory where the attribute's contents are to be stored
\param[in, out] size actual size of attribute array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533532"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3231 · prototype

```
OrtApi::ORT_API2_STATUS(CreateArenaCfgV2,_In_reads_ (num_keys)const char * const * arena_config_keys,_In_reads_ (num_keys)const size_t * arena_config_values,_In_ size_t num_keys,_Outptr_ OrtArenaCfg ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtArenaCfg

Create the configuration of an arena that can eventually be used to define an arena based allocator's behavior.

Supported keys are (See https://onnxruntime.ai/docs/get-started/with-c.html for details on what the
following parameters mean and how to choose these values.):
"max_mem": Maximum memory that can be allocated by the arena based allocator.
 Use 0 for ORT to pick the best value. Default is 0.
"arena_extend_strategy": 0 = kNextPowerOfTwo, 1 = kSameAsRequested.
 Use -1 to allow ORT to choose the default.
"initial_chunk_size_bytes": (Possible) Size of the first allocation in the arena.
 Only relevant if arena strategy is `kNextPowerOfTwo`. Use -1 to allow ORT to choose the default.
 Ultimately, the first allocation size is determined by the allocation memory request.
"max_dead_bytes_per_chunk": Threshold of unused memory in an allocated chunk of arena memory after
 crossing which the current chunk is chunked into 2.
"initial_growth_chunk_size_bytes": (Possible) Size of the second allocation in the arena.
 Only relevant if arena strategy is `kNextPowerOfTwo`. Use -1 to allow ORT to choose the default.
"max_power_of_two_extend_bytes": The maximum extend size if arena strategy is `kNextPowerOfTwo`.
 It is not an allocation limit, it is only a limit for extension when requested byte is less than the limit.
 When requested bytes is more than the limit, allocator will still return as requested.
 Use -1 to allow ORT to choose the default 1GB for max_power_of_two_extend_bytes.
 Ultimately, the allocation size is determined by the allocation memory request.
 Further allocation sizes are governed by the arena extend strategy.

\param[in] arena_config_keys Keys to configure the arena
\param[in] arena_config_values Values to configure the arena
\param[in] num_keys Number of keys in `arena_config_keys` and `arena_config_values`
\param[out] out Newly created ::OrtArenaCfg. Must be freed with OrtApi::ReleaseArenaCfg

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533533"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3251 · prototype

```
OrtApi::ORT_API2_STATUS(AddRunConfigEntry,_Inout_ OrtRunOptions * options,_In_z_ const char * config_key,_In_z_ const char * config_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a single run configuration entry as a pair of strings

If a configuration with same key exists, this will overwrite the configuration with the given config_value

The config_key and the format of config_value are defined in onnxruntime_run_options_config_keys.h

\param[in] options
\param[in] config_key A null terminated string representation of the config key
\param[in] config_value  A null terminated string representation of the config value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533534"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3270 · prototype

```
OrtApi::ORT_API2_STATUS(CreatePrepackedWeightsContainer,_Outptr_ OrtPrepackedWeightsContainer ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtPrepackedWeightsContainer

This container will hold pre-packed buffers of shared initializers for sharing between sessions
(i.e.) if there are shared initializers that can be shared between sessions, the pre-packed buffers
of these (if any) may possibly be shared to provide memory footprint savings. Pass this container
to sessions that you would like to share pre-packed buffers of shared initializers at session
creation time.

 \param[out] out Newly created ::OrtPrepackedWeightsContainer. Must be freed with OrtApi::ReleasePrepackedWeightsContainer

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533535"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3276 · prototype

```
OrtApi::ORT_CLASS_RELEASE(PrepackedWeightsContainer)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release OrtPrepackedWeightsContainer instance

\note instance must not be released until the sessions using it are released
```

<a id="sym-533536"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3299 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionWithPrepackedWeightsContainer,_In_ const OrtEnv * env,_In_ const ORTCHAR_T * model_path,_In_ const OrtSessionOptions * options,_Inout_ OrtPrepackedWeightsContainer * prepacked_weights_container,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create session with prepacked weights container

Same functionality offered by OrtApi::CreateSession except that a container that contains
pre-packed weights' buffers is written into/read from by the created session.
This is useful when used in conjunction with OrtApi::AddInitializer which injects
shared initializer info into sessions. Wherever possible, the pre-packed versions of these
shared initializers are cached in this container so that multiple sessions can just re-use
these instead of duplicating these in memory.

\param[in] env OrtEnv instance instance
\param[in] model_path Null terminated string of the path (wchar on Windows, char otherwise)
\param[in] options
\param[in] prepacked_weights_container
\param[out] out Newly created ::OrtSession. Must be freed with OrtApi::ReleaseSession

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533537"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3322 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionFromArrayWithPrepackedWeightsContainer,_In_ const OrtEnv * env,_In_ const void * model_data,size_t model_data_length,_In_ const OrtSessionOptions * options,_Inout_ OrtPrepackedWeightsContainer * prepacked_weights_container,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create session from memory with prepacked weights container

Same functionality offered by OrtApi::CreateSessionFromArray except that a container that contains
pre-packed weights' buffers is written into/read from by the created session.
This is useful when used in conjunction with OrtApi::AddInitializer which injects
shared initializer info into sessions. Wherever possible, the pre-packed versions of these
shared initializers are cached in this container so that multiple sessions can just re-use
these instead of duplicating these in memory.

\param[in] env
\param[in] model_data Array of bytes holding the model
\param[in] model_data_length Number of bytes in `model_data_model`
\param[in] options
\param[in] prepacked_weights_container
\param[out] out Newly created ::OrtSession. Must be freed with OrtApi::ReleaseSession

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533538"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3349 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_TensorRT_V2,_In_ OrtSessionOptions * options,_In_ const OrtTensorRTProviderOptionsV2 * tensorrt_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append TensorRT execution provider to the session options

If TensorRT is not available (due to a non TensorRT enabled build), this function will return failure.

This is slightly different from OrtApi::SessionOptionsAppendExecutionProvider_TensorRT, it takes an
::OrtTensorRTProviderOptions which is publicly defined. This takes an opaque ::OrtTensorRTProviderOptionsV2
which must be created with OrtApi::CreateTensorRTProviderOptions.

For OrtApi::SessionOptionsAppendExecutionProvider_TensorRT, the user needs to instantiate ::OrtTensorRTProviderOptions
as well as allocate/release buffers for some members of ::OrtTensorRTProviderOptions.
Here, OrtApi::CreateTensorRTProviderOptions and Ortapi::ReleaseTensorRTProviderOptions will do the memory management for you.

\param[in] options
\param[in] tensorrt_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533539"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3362 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorRTProviderOptions,_Outptr_ OrtTensorRTProviderOptionsV2 ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtTensorRTProviderOptionsV2

\param[out] out Newly created ::OrtTensorRTProviderOptionsV2. Must be released with OrtApi::ReleaseTensorRTProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533540"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3379 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateTensorRTProviderOptions,_Inout_ OrtTensorRTProviderOptionsV2 * tensorrt_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a TensorRT Execution Provider.

Please refer to https://onnxruntime.ai/docs/execution-providers/TensorRT-ExecutionProvider.html#cc
to know the available keys and values. Key should be in null terminated string format of the member of ::OrtTensorRTProviderOptionsV2
and value should be its related range. Recreates the options and only sets the supplied values.

For example, key="trt_max_workspace_size" and value="2147483648"

\param[in] tensorrt_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533541"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3395 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorRTProviderOptionsAsString,_In_ const OrtTensorRTProviderOptionsV2 * tensorrt_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get serialized TensorRT provider options string.

For example, "trt_max_workspace_size=2147483648;trt_max_partition_iterations=10;trt_int8_enable=1;......"

\param tensorrt_options - OrtTensorRTProviderOptionsV2 instance
\param allocator - a ptr to an instance of OrtAllocator obtained with OrtApi::CreateAllocator or OrtApi::GetAllocatorWithDefaultOptions
                     the specified allocator will be used to allocate continuous buffers for output strings and lengths.
\param ptr - is a UTF-8 null terminated string allocated using 'allocator'. The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533542"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3413 · prototype

```
OrtApi::ORT_API2_STATUS(EnableOrtCustomOps,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable custom operators

See onnxruntime-extensions: https://github.com/microsoft/onnxruntime-extensions.git

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533543"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3434 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterAllocator,_Inout_ OrtEnv * env,_In_ OrtAllocator * allocator)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register a custom allocator

Enables sharing between multiple sessions that use the same env instance.
Returns an error if an allocator with the same ::OrtMemoryInfo is already registered.

The behavior of this is exactly the same as OrtApi::CreateAndRegisterAllocator except
instead of ORT creating an allocator based on provided info, in this case
ORT uses the user-provided custom allocator.
See https://onnxruntime.ai/docs/get-started/with-c.html for details.

\param[in] env
\param[in] allocator User provided allocator

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533544"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3446 · prototype

```
OrtApi::ORT_API2_STATUS(UnregisterAllocator,_Inout_ OrtEnv * env,_In_ const OrtMemoryInfo * mem_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Unregister a custom allocator

It is an error if you provide an ::OrtMemoryInfo not corresponding to any
registered allocators for sharing.

\param[in] env
\param[in] mem_info

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533545"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3461 · prototype

```
OrtApi::ORT_API2_STATUS(IsSparseTensor,_In_ const OrtValue * value,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets *out to 1 iff an ::OrtValue is a SparseTensor, and 0 otherwise

\param[in] value existing ::OrtValue
\param[out] out unless an error occurs, contains 1 iff the value contains an instance
 of sparse tensor or 0 otherwise.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533546"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3479 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSparseTensorAsOrtValue,_Inout_ OrtAllocator * allocator,_In_ const int64_t * dense_shape,size_t dense_shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtValue with a sparse tensor that is empty.

Use FillSparseTensor<Format>() functions to populate sparse tensor with non-zero values and
format specific indices data.
Use ReleaseValue to destroy the sparse tensor, this will also release the buffer inside the output value
if any was allocated.
\param[in,out] allocator allocator to use when performing an allocation. Allocation will be performed
  by FillSparseTensor<Format>() APIs. The lifespan of the allocator instance must eclipse the lifespan
  this sparse tensor instance as the same allocator will be used to free memory.
\param[in] dense_shape shape of the original dense tensor
\param[in] dense_shape_len number of shape dimensions being passed
\param[in] type must be one of TENSOR_ELEMENT_DATA_TYPE_xxxx
\param[out] out Should be freed by calling ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533547"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3499 · prototype

```
OrtApi::ORT_API2_STATUS(FillSparseTensorCoo,_Inout_ OrtValue * ort_value,_In_ const OrtMemoryInfo * data_mem_info,_In_ const int64_t * values_shape,size_t values_shape_len,_In_ const void * values,_In_ const int64_t * indices_data,size_t indices_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This fills populates an empty tensor that was created using OrtApi::CreateSparseTensorAsOrtValue.
This will allocate required memory and copy the supplied NNZ values and COO indices into that memory allocation.
Memory allocation is performed using the allocator that was specified with OrtApi::CreateSparseTensorAsOrtValue.

\param[in,out] ort_value ::OrtValue to populate with data
\param[in] data_mem_info serves to identify the location of the data to be copied. If the allocator specified
 at the creation time has memory info that is not the same as mem_info argument to this function a X-device copy will be performed.
 String data is assumed to be on CPU and will only be copied into a CPU allocated buffer.
\param[in] values_shape pointer to values shape array
\param[in] values_shape_len length of the values_shape
\param[in] values pointer to an array of values. For strings, pass const char**.
\param[in] indices_data pointer to a location of COO indices
\param[in] indices_num number of COO indices

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533548"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3522 · prototype

```
OrtApi::ORT_API2_STATUS(FillSparseTensorCsr,_Inout_ OrtValue * ort_value,_In_ const OrtMemoryInfo * data_mem_info,_In_ const int64_t * values_shape,size_t values_shape_len,_In_ const void * values,_In_ const int64_t * inner_indices_data,size_t inner_indices_num,_In_ const int64_t * outer_indices_data,size_t outer_indices_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This fills populates an empty tensor that was created using OrtApi::CreateSparseTensorAsOrtValue.
This will allocate required memory and copy the supplied NNZ values and CSR indices into that memory allocation.
Memory allocation is performed using the allocator that was specified with OrtApi::CreateSparseTensorAsOrtValue.

\param[in,out] ort_value ::OrtValue to populate with data
\param[in] data_mem_info serves to identify the location of the data to be copied. If the allocator specified
 at the creation time has memory info that is not the same as mem_info argument to this function a X-device copy will be performed.
 String data is assumed to be on CPU and will only be copied into a CPU allocated buffer.
\param[in] values_shape pointer to values shape array
\param[in] values_shape_len length of the values_shape
\param[in] values - pointer to an array of values. For strings, pass const char**.
\param[in] inner_indices_data pointer to a location of CSR inner indices
\param[in] inner_indices_num number of CSR inner indices
\param[in] outer_indices_data pointer to a location of CSR outer indices
\param[in] outer_indices_num number of CSR outer indices

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533549"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3545 · prototype

```
OrtApi::ORT_API2_STATUS(FillSparseTensorBlockSparse,_Inout_ OrtValue * ort_value,_In_ const OrtMemoryInfo * data_mem_info,_In_ const int64_t * values_shape,size_t values_shape_len,_In_ const void * values,_In_ const int64_t * indices_shape_data,size_t indices_shape_len,_In_ const int32_t * indices_data)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This fills populates an empty tensor that was created using OrtApi::CreateSparseTensorAsOrtValue.
This will allocate required memory and copy the supplied NNZ values and BlockSparse indices into that memory allocation.
Memory allocation is performed using the allocator that was specified with OrtApi::CreateSparseTensorAsOrtValue.

\param[in,out] ort_value ::OrtValue to populate with data
\param[in] data_mem_info serves to identify the location of the data to be copied. If the allocator specified
 at the creation time has memory info that is not the same as mem_info argument to this function a X-device copy will be performed.
 String data is assumed to be on CPU and will only be copied into a CPU allocated buffer.
\param[in] values_shape
\param[in] values_shape_len
\param[in] values structure with values information
\param[in] indices_shape_data pointer to a location of indices shape
\param[in] indices_shape_len length of the block sparse indices shape
\param[in] indices_data pointer to a location of indices data. Shape will determine the length of the indices data.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533550"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3574 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSparseTensorWithValuesAsOrtValue,_In_ const OrtMemoryInfo * info,_Inout_ void * p_data,_In_ const int64_t * dense_shape,size_t dense_shape_len,_In_ const int64_t * values_shape,size_t values_shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Create an ::OrtValue with a sparse tensor. This is the first step.
Next, use Use<Format>Indices() functions to supply sparse tensor with
format specific indices data and set its sparse format to a specific enum value.
This will not perform memory allocations. It will
use supplied user buffer which should outlive the created sparse tensor.
Use OrtApi::ReleaseValue to destroy the sparse tensor. It would not release the supplied values buffer.
This function can not be used to map strings from the user allocated memory. Strings must always be copied
and have UTF-8 encoding. Therefore, use OrtApi::CreateSparseTensorAsOrtValue above and then fill it with data
using appropriate Make*() function.

\param[in] info memory info where sparse values reside.
\param[in,out] p_data pointer to a user allocated buffer with values. To create a full sparse tensor with no non-zero
  values, pass nullptr
\param[in] dense_shape shape of the original dense tensor
\param[in] dense_shape_len number of shape dimensions being passed
\param[in] values_shape shape of the values data. To create a fully sparse tensor with no non-zero values,
  pass {0} shape.
\param[in] values_shape_len number of values shape dimensions
\param[in] type must be one of TENSOR_ELEMENT_DATA_TYPE_xxxx
\param[out] out Should be freed by calling ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533551"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3593 · prototype

```
OrtApi::ORT_API2_STATUS(UseCooIndices,_Inout_ OrtValue * ort_value,_Inout_ int64_t * indices_data,size_t indices_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This assigns Coo format indices to the SparseTensor that was created by
OrtApi::CreateSparseTensorWithValuesAsOrtValue above. It also sets OrtSparseFormat to
ORT_SPARSE_COO. This will not allocate any additional memory for data. The life span of
indices_data buffer should eclipse the life span of this ::OrtValue.

\param[in,out] ort_value ::OrtValue instance constructed with OrtApi::CreateSparseTensorWithValuesAsOrtValue
\param[in,out] indices_data pointer to a user pre-allocated buffer or nullptr for fully sparse tensors.
\param[in] indices_num  number of COO indices. Should either be 0 for fully sparse tensors, be equal
 to the number of nnz values specified to OrtApi::CreateSparseTensorWithValuesAsOrtValue for 1-D {nnz} indices or
 be twice as number of nnz values for a  2-D indices {nnz, 2}

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533552"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3611 · prototype

```
OrtApi::ORT_API2_STATUS(UseCsrIndices,_Inout_ OrtValue * ort_value,_Inout_ int64_t * inner_data,size_t inner_num,_Inout_ int64_t * outer_data,size_t outer_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
The assigns CSR format indices to the SparseTensor that was created by
OrtApi::CreateSparseTensorWithValuesAsOrtValue above. It also sets OrtSparseFormat to
ORT_SPARSE_CSRC. This will not allocate any additional memory for data. The life spans of
inner_data and outer_data buffers should eclipse the life span of this ::OrtValue.

\param[in,out] ort_value ::OrtValue instance constructed with OrtApi::CreateSparseTensorWithValuesAsOrtValue
\param[in,out] inner_data pointer to a user pre-allocated buffer or nullptr for fully sparse tensors.
\param[in] inner_num  number of inner CSR indices. Should either be 0 for fully sparse tensors or be equal
to the number of nnz values specified to OrtApi::CreateSparseTensorWithValuesAsOrtValue.
\param[in,out] outer_data pointer to user pre-allocated buffer or nullptr for fully sparse tensors.
\param[in] outer_num number of CSR outer indices. Should either be 0 for fully sparse tensors or
equal to rows + 1 of the dense shape.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533553"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3627 · prototype

```
OrtApi::ORT_API2_STATUS(UseBlockSparseIndices,_Inout_ OrtValue * ort_value,const int64_t * indices_shape,size_t indices_shape_len,_Inout_ int32_t * indices_data)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
The assigns BlockSparse format indices to the SparseTensor that was created by
OrtApi::CreateSparseTensorWithValuesAsOrtValue above. It also sets OrtSparseFormat to
ORT_SPARSE_BLOCK_SPARSE. This will not allocate any additional memory for data. The life span of
indices_data buffer must eclipse the lifespan of this ::OrtValue.

\param[in,out] ort_value OrtValue instance constructed with OrtApi::CreateSparseTensorWithValuesAsOrtValue
\param[in] indices_shape pointer to indices shape. Use {0} for fully sparse tensors
\param[in] indices_shape_len length of the indices shape
\param[in,out] indices_data pointer to user pre-allocated buffer or nullptr for fully sparse tensors.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533554"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3636 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorFormat,_In_ const OrtValue * ort_value,_Out_ enum OrtSparseFormat * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns sparse tensor format enum iff a given ort value contains an instance of sparse tensor.

\param[in] ort_value ::OrtValue that contains an instance of sparse tensor
\param[out] out pointer to out parameter

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533555"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3645 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorValuesTypeAndShape,_In_ const OrtValue * ort_value,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns data type and shape of sparse tensor values (nnz) iff ::OrtValue contains a SparseTensor.

\param[in] ort_value An ::OrtValue that contains a fully constructed sparse tensor
\param[out] out Must be freed by OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533556"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3654 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorValues,_In_ const OrtValue * ort_value,_Outptr_ const void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns numeric data for sparse tensor values (nnz). For string values use GetStringTensor*().

\param[in] ort_value an instance of ::OrtValue containing sparse tensor
\param[out] out returns a pointer to values data.  Do not attempt to free this ptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533557"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3665 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorIndicesTypeShape,_In_ const OrtValue * ort_value,enum OrtSparseIndicesFormat indices_format,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns data type, shape for the type of indices specified by indices_format.

\param[in] ort_value ::OrtValue containing sparse tensor.
\param[in] indices_format One of the indices formats. It is an error to request a format that the sparse
tensor does not contain.
\param[out] out an instance of ::OrtTensorTypeAndShapeInfo. Must be freed by OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533558"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3676 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorIndices,_In_ const OrtValue * ort_value,enum OrtSparseIndicesFormat indices_format,_Out_ size_t * num_indices,_Outptr_ const void ** indices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns indices data for the type of the indices specified by indices_format

\param[in] ort_value ::OrtValue containing sparse tensor.
\param[in] indices_format One of the indices formats. It is an error to request a format that the sparse tensor does not contain.
\param[out] num_indices Pointer to where the number of indices entries is returned
\param[out] indices Returned pointer to the indices data. Do not free the returned pointer as it refers to internal data owned by the ::OrtValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533559"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3693 · prototype

```
OrtApi::ORT_API2_STATUS(HasValue,_In_ const OrtValue * value,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets out to 1 iff an optional type OrtValue has an element, 0 otherwise (OrtValue is None)
Use this API to find if the optional type OrtValue is None or not.
If the optional type OrtValue is not None, use the OrtValue just like any other OrtValue.
For example, if you get an OrtValue that corresponds to Optional(tensor) and
if HasValue() returns true, use it as tensor and so on.

\param[in] value Input OrtValue.
\param[out] out indicating if the input OrtValue contains data (1) or if it is a None (0)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533560"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3711 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetGPUComputeStream,_In_ const OrtKernelContext * context,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, gets the GPU compute stream to use to launch the custom a GPU kernel
  \see ::OrtCustomOp
\param[in]  context OrtKernelContext instance
\param[out] out Returns pointer to a GPU compute stream that can be used to launch the custom GPU kernel.
            If retrieving the GPU compute stream is not relevant (GPU not enabled in the build, kernel partitioned to
            some other EP), then a nullptr is returned as the output param.
            Do not free or mutate the returned pointer as it refers to internal data owned by the underlying session.
            Only use it for custom kernel launching.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533561"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3722 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorMemoryInfo,_In_ const OrtValue * value,_Out_ const OrtMemoryInfo ** mem_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a pointer to the ::OrtMemoryInfo of a Tensor
\param[in] value ::OrtValue containing tensor.
\param[out] mem_info ::OrtMemoryInfo of the tensor. Do NOT free the returned pointer. It is valid for the lifetime of the ::OrtValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533562"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3737 · prototype

```
OrtApi::ORT_API2_STATUS(GetExecutionProviderApi,_In_ const char * provider_name,_In_ uint32_t version,_Outptr_ const void ** provider_api)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a pointer to the requested version of the Execution Provider specific
API extensions to the OrtApi
\param[in] provider_name The name of the execution provider name. Currently only the following
values are supported: "DML".
\param[in] version Must be ::ORT_API_VERSION.
\param[out] provider_api A void pointer containing a reference to the execution provider versioned api structure.
For example, the provider_api pointer can be cast to the OrtDmlApi* when the provider_name is "DML".

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533563"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3750 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetCustomCreateThreadFn,_Inout_ OrtSessionOptions * options,_In_ OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread creation function

\param[in] options Session options
\param[in] ort_custom_create_thread_fn Custom thread creation function

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533564"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3759 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetCustomThreadCreationOptions,_Inout_ OrtSessionOptions * options,_In_ void * ort_custom_thread_creation_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set creation options for custom thread

\param[in] options Session options
\param[in] ort_custom_thread_creation_options Custom thread creation options (can be nullptr)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533565"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3768 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetCustomJoinThreadFn,_Inout_ OrtSessionOptions * options,_In_ OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread join function

\param[in] options Session options
\param[in] ort_custom_join_thread_fn Custom join thread function, must not be nullptr when ort_custom_create_thread_fn is set

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533566"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3780 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalCustomCreateThreadFn,_Inout_ OrtThreadingOptions * tp_options,_In_ OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread creation function for global thread pools

\param[inout] tp_options
\param[in] ort_custom_create_thread_fn Custom thread creation function

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533567"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3789 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalCustomThreadCreationOptions,_Inout_ OrtThreadingOptions * tp_options,_In_ void * ort_custom_thread_creation_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread creation options for global thread pools

\param[inout] tp_options
\param[in] ort_custom_thread_creation_options Custom thread creation options (can be nullptr)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533568"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3798 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalCustomJoinThreadFn,_Inout_ OrtThreadingOptions * tp_options,_In_ OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread join function for global thread pools

\param[inout] tp_options
\param[in] ort_custom_join_thread_fn Custom thread join function, must not be nullptr when global ort_custom_create_thread_fn is set

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533569"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3809 · prototype

```
OrtApi::ORT_API2_STATUS(SynchronizeBoundInputs,_Inout_ OrtIoBinding * binding_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Synchronize bound inputs. The call may be necessary for some providers, such as cuda,
  in case the system that allocated bound memory operated on a different stream. However, the
  operation is provider specific and could be a no-op.

\param[inout] binding_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533570"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3819 · prototype

```
OrtApi::ORT_API2_STATUS(SynchronizeBoundOutputs,_Inout_ OrtIoBinding * binding_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Synchronize bound outputs. The call may be necessary for some providers, such as cuda,
  in case the system that allocated bound memory operated on a different stream. However, the
  operation is provider specific and could be a no-op.

\param[inout] binding_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533571"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3843 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_CUDA_V2,_In_ OrtSessionOptions * options,_In_ const OrtCUDAProviderOptionsV2 * cuda_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append CUDA execution provider to the session options

If CUDA is not available (due to a non CUDA enabled build), this function will return failure.

This is slightly different from OrtApi::SessionOptionsAppendExecutionProvider_CUDA, it takes an
::OrtCUDAProviderOptions which is publicly defined. This takes an opaque ::OrtCUDAProviderOptionsV2
which must be created with OrtApi::CreateCUDAProviderOptions.

For OrtApi::SessionOptionsAppendExecutionProvider_CUDA, the user needs to instantiate ::OrtCUDAProviderOptions
as well as allocate/release buffers for some members of ::OrtCUDAProviderOptions.
Here, OrtApi::CreateCUDAProviderOptions and Ortapi::ReleaseCUDAProviderOptions will do the memory management for you.

\param[in] options
\param[in] cuda_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-533572"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3858 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCUDAProviderOptions,_Outptr_ OrtCUDAProviderOptionsV2 ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtCUDAProviderOptionsV2

\param[out] out Newly created ::OrtCUDAProviderOptionsV2. Must be released with OrtApi::ReleaseCudaProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-533573"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3877 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateCUDAProviderOptions,_Inout_ OrtCUDAProviderOptionsV2 * cuda_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a CUDA Execution Provider.

Please refer to https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html#configuration-options
to know the available keys and values. Key should be in null terminated string format of the member of ::OrtCUDAProviderOptionsV2
and value should be its related range. Recreates the options and only sets the supplied values.

For example, key="device_id" and value="0"

\param[in] cuda_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-533574"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3896 · prototype

```
OrtApi::ORT_API2_STATUS(GetCUDAProviderOptionsAsString,_In_ const OrtCUDAProviderOptionsV2 * cuda_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get serialized CUDA provider options string.

For example, "device_id=0;arena_extend_strategy=0;......"

\param cuda_options - OrtCUDAProviderOptionsV2 instance
\param allocator - a ptr to an instance of OrtAllocator obtained with CreateAllocator() or GetAllocatorWithDefaultOptions()
                     the specified allocator will be used to allocate continuous buffers for output strings and lengths.
\param ptr - is a UTF-8 null terminated string allocated using 'allocator'. The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-533575"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3919 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_MIGraphX,_In_ OrtSessionOptions * options,_In_ const OrtMIGraphXProviderOptions * migraphx_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append MIGraphX provider to session options

If MIGraphX is not available (due to a non MIGraphX enabled build, or if MIGraphX is not installed on the system), this function will return failure.

\param[in] options
\param[in] migraphx_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-533576"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3943 · prototype

```
OrtApi::ORT_API2_STATUS(AddExternalInitializers,_In_ OrtSessionOptions * options,_In_reads_ (num_initializers)const char * const * initializer_names,_In_reads_ (num_initializers)const OrtValue * const * initializers,size_t num_initializers)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Replace initialized Tensors with external data with the data provided in initializers.

The function will find the initialized TensorProtos with external data in the graph with the provided names and
replace them with the provided tensors. The API verifies that the TensorProto being replaced
has an external data reference and has the same name, dimensions and data type as its replacement. The replacement
will occur before any of the optimizations take place. The data will be copied into the graph
since TensorProto can't refer to the user provided buffers.

Once the model has been loaded, the OrtValue(s) added to SessionOptions instance will be removed
from the internal SessionOptions copy to save memory, the user provided buffers can then be deallocated
and the SessionOptions instance that refers to them can be destroyed.

\param[in] options
\param[in] initializer_names Array of null terminated UTF-8 encoded strings of the initializers names.
\param[in] initializers Array of ::OrtValue type
\param[in] num_initializers Number of elements in the initializer_names and initializers

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.12.
```

<a id="sym-533577"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3958 · prototype

```
OrtApi::ORT_API2_STATUS(CreateOpAttr,_In_ const char * name,_In_ const void * data,_In_ int len,_In_ OrtOpAttrType type,_Outptr_ OrtOpAttr ** op_attr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Create attribute of onnxruntime operator

\param[in] name Name of the attribute
\param[in] data Data content of the attribute
\param[in] len Number of bytes stored in data for ORT_OP_ATTR_STRING.
Number of elements if data represents an array (e.g., ORT_OP_ATTR_INTS). Otherwise, set to 1.
\param[in] type Data type
\param[out] op_attr Attribute that has been created, which must be released by OrtApi::ReleaseOpAttr

\since Version 1.12.
```

<a id="sym-533578"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3971 · prototype

```
OrtApi::ORT_CLASS_RELEASE(OpAttr)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief: Release op attribute

\param[in] opAttr Attribute created by OrtApi::CreateOpAttr

\since Version 1.12.
```

<a id="sym-533579"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 3990 · prototype

```
OrtApi::ORT_API2_STATUS(CreateOp,_In_ const OrtKernelInfo * info,_In_z_ const char * op_name,_In_z_ const char * domain,int version,_In_reads_ (type_constraint_count)const char ** type_constraint_names,_In_reads_ (type_constraint_count)const ONNXTensorElementDataType * type_constraint_values,int type_constraint_count,_In_reads_ (attr_count)const OrtOpAttr * const * attr_values,int attr_count,int input_count,int output_count,_Outptr_ OrtOp ** ort_op)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Create onnxruntime native operator

\param[in] info Kernel info
\param[in] op_name Operator name
\param[in] domain Operator domain
\param[in] version Operator opset version
\param[in] type_constraint_names Name of the type constraints, such as "T" or "T1"
\param[in] type_constraint_values Type of each constraints
\param[in] type_constraint_count Number of constraints
\param[in] attr_values Attributes used to initialize the operator
\param[in] attr_count Number of the attributes
\param[in] input_count Number of inputs
\param[in] output_count Number of outputs
\param[out] ort_op Operator that has been created

\since Version 1.12.
```

<a id="sym-533580"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4016 · prototype

```
OrtApi::ORT_API2_STATUS(InvokeOp,_In_ const OrtKernelContext * context,_In_ const OrtOp * ort_op,_In_ const OrtValue * const * input_values,_In_ int input_count,_Inout_ OrtValue * const * output_values,_In_ int output_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Invoke the operator created by OrtApi::CreateOp
The inputs must follow the order as specified in onnx specification

\param[in] context Kernel context
\param[in] ort_op Operator that has been created
\param[in] input_values Array of inputs
\param[in] input_count Number of inputs
\param[in] output_values Array of outputs
\param[in] output_count Number of outputs

\since Version 1.12.
```

<a id="sym-533581"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4030 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Op)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief: Release an onnxruntime operator

\param[in] Op Operator created by OrtApi::CreateOp

\since Version 1.12.
```

<a id="sym-533582"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4154 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider,_In_ OrtSessionOptions * options,_In_ const char * provider_name,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Append execution provider to the session options.
\param[in] options
\param[in] provider_name - provider to add.
\param[in] provider_options_keys - keys to configure the provider options
\param[in] provider_options_values - values to configure the provider options
\param[in] num_keys - number of keys passed in

Currently supported provider names:
  QNNExecutionProvider (or QNN)
  OpenVINOExecutionProvider (or OpenVINO)
  XnnpackExecutionProvider (or XNNPACK)
  WebNNExecutionProvider (or WEBNN)
  WebGpuExecutionProvider (or WebGPU)
  AzureExecutionProvider (or AZURE)
  JsExecutionProvider (or JS)
  VitisAIExecutionProvider (or VitisAI)
  CoreMLExecutionProvider (or CoreML)

Note: If an execution provider has a dedicated SessionOptionsAppendExecutionProvider_<provider name> function
      that should be used to add it.

QNN supported keys:
  "backend_type": Type of QNN backend. Specifies a backend path that is the associated QNN backend library file
     name. E.g., given backend type "htp", on Windows, the backend path would be "QnnHtp.dll", and on other
     platforms, it would be "libQnnHtp.so". Mutually exclusive with "backend_path".
     Available options:
     -# "cpu"
     -# "gpu"
     -# "htp": Default.
     -# "saver"
     -# "ir"
  "backend_path": File path to QNN backend library. Mutually exclusive with "backend_type".
  "profiling_level": QNN profiling level.
     Available options:
     -# "off": Default.
     -# "basic"
     -# "detailed"
  "profiling_file_path": QNN profiling file path if ETW not enabled.
  "rpc_control_latency": QNN RPC control latency.
  "vtcm_mb": QNN VTCM size in MB. default to 0(not set).
  "htp_performance_mode": QNN performance mode.
     Available options:
     -# "burst"
     -# "balanced"
     -# "default": Default.
     -# "high_performance"
     -# "high_power_saver"
     -# "low_balanced"
     -# "extreme_power_saver"
     -# "low_power_saver"
     -# "power_saver"
     -# "sustained_high_performance"
  "dump_qnn_ir_dlc": Use the QnnIr backend library to write .dlc files for each subgraph dispatched to QNN. When
      enabled, inference results will be incorrect. Use only for debugging.
     -# "0": Default: disabled
     -# "1": enabled
  "dump_qnn_ir_dlc_dir": Set the directory into which QnnIr will be configured to write QNN graphs as .dlc files.
     Default is current working directory.
  "qnn_ir_backend_path": File path to the QnnIr backend library. If "dump_qnn_ir_dlc" is enabled, use this path
     instead of looking for the Ir backend in the standard location.
  "qnn_saver_path": File path to the QNN Saver backend library. If specified, QNN Saver will be enabled and will
     dump QNN API calls to disk for replay/debugging. QNN Saver produces incorrect model inference results and
     may alter model/EP partitioning. Use only for debugging.
  "qnn_context_priority": QNN context priority.
     Available options:
     -# "low"
     -# "normal": Default.
     -# "normal_high"
     -# "high"
  "htp_graph_finalization_optimization_mode": Set the optimization mode for graph finalization on the HTP backend.
     Available options:
     -# "0": Default.
     -# "1": Faster preparation time, less optimal graph.
     -# "2": Longer preparation time, more optimal graph.
     -# "3": Longest preparation time, most likely even more optimal graph. See QNN SDK documentation for specific
       details.
  "soc_model": The SoC model number. Refer to the QNN SDK documentation for valid values.
     Defaults to "0" (unknown).
  "htp_arch": The minimum HTP architecture the driver will use to select compatible QNN operators.
     Available options:
     -# "0": Default (none).
     -# "68"
     -# "69"
     -# "73"
     -# "75"
     -# "81"
  "device_id": The ID of the device to use when setting 'htp_arch'. Defaults to "0" (for single device).
  "enable_htp_fp16_precision": Used for float32 model for HTP backend.
     Enable the float32 model to be inferenced with fp16 precision. Otherwise, it will be fp32 precision.
     -# "0": With fp32 precision.
     -# "1": Default. With fp16 precision.
  "offload_graph_io_quantization": Offload graph input quantization and graph output dequantization to another
     execution provider (typically CPU EP).
     -# "0": Disabled. QNN EP will handle quantization and dequantization of graph I/O.
     -# "1": Enabled. This is the default value.
  "enable_htp_spill_fill_buffer": Enable HTP spill fill buffer setting. The flag is used while generating context
     binary.
     -# "0": Default. Disabled.
     -# "1": Enabled.
  "enable_htp_shared_memory_allocator": Enable the QNN HTP shared memory allocator. Requires libcdsprpc.so/dll to
     be available.
     -# "0": Default. Disabled.
     -# "1": Enabled.
  "dump_json_qnn_graph": Set to "1" to dump QNN graphs generated by QNN EP as JSON files. Each graph partition
     assigned to QNN EP is dumped to a separate file.
  "json_qnn_graph_dir": Directory in which to dump QNN JSON graphs. If not specified, QNN graphs are dumped in the
     program's current working directory. Ignored if "dump_json_qnn_graph" is not set.
  "op_packages": QNN UDO op_package for QNN EP, allowed format:
    "<op_type>:<op_package_path>:<interface>[:<target>],<op_type2>:<op_package_path2>:<interface2>[:<target>]",
    where op_type is the name of the operation, op_package_path is the path to the op package shared library,
    interface is the symbol name to register the op life cycle functions, and target is the backend type. For more
    details, refer to: https://docs.qualcomm.com/bundle/publicresource/topics/80-63442-50/op_packages.html
    [Advanced] "skip_qnn_version_check": Set to "1" to allow a different version of QNN to be used than what was compiled
    into ONNX Runtime. Differences in operator support, accuracy, performance, and QNN's ABI may lead to crashes, inaccurate
    results, and poor performance. Use with caution and test thoroughly.

XNNPACK supported keys:
  "intra_op_num_threads": number of thread-pool size to use for XNNPACK execution provider.
     default value is 0, which means to use the session thread-pool size.

\since Version 1.12.
```

<a id="sym-533583"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4167 · prototype

```
OrtApi::ORT_API2_STATUS(CopyKernelInfo,_In_ const OrtKernelInfo * info,_Outptr_ OrtKernelInfo ** info_copy)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Get a copy of kernel info

\param[in] info Kernel info
\param[out] info_copy Copy of kernel info

\since Version 1.12.
```

<a id="sym-533584"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4177 · prototype

```
OrtApi::ORT_CLASS_RELEASE(KernelInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief: Release kernel info

\param[in] KernelInfo A copy of kernel info returned by CopyKernelInfo

\since Version 1.12.
```

<a id="sym-533585"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4210 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_CANN,_In_ OrtSessionOptions * options,_In_ const OrtCANNProviderOptions * cann_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append CANN provider to session options

If CANN is not available (due to a non CANN enabled build, or if CANN is not installed on the system), this function will return failure.

\param[in] options
\param[in] cann_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-533586"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4221 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCANNProviderOptions,_Outptr_ OrtCANNProviderOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtCANNProviderOptions

\param[out] out created ::OrtCANNProviderOptions. Must be released with OrtApi::ReleaseCANNProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-533587"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4234 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateCANNProviderOptions,_Inout_ OrtCANNProviderOptions * cann_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a CANN Execution Provider.

\param[in] cann_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-533588"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4252 · prototype

```
OrtApi::ORT_API2_STATUS(GetCANNProviderOptionsAsString,_In_ const OrtCANNProviderOptions * cann_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get serialized CANN provider options string.

\param[in] cann_options OrtCANNProviderOptions instance
\param[in] allocator a ptr to an instance of OrtAllocator obtained with CreateAllocator()
                     or GetAllocatorWithDefaultOptions(), the specified allocator will be used to allocate
                     continuous buffers for output strings and lengths.
\param[out] ptr is a UTF-8 null terminated string allocated using 'allocator'.
                The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-533589"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4276 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateEnvWithCustomLogLevel,_In_ OrtEnv * ort_env,OrtLoggingLevel log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Update the OrtEnv instance with custom log severity level

\param[in] ort_env The OrtEnv instance being used
\param[in] log_severity_level The log severity level.

\since Version 1.14.
```

<a id="sym-533590"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4297 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalIntraOpThreadAffinity,_Inout_ OrtThreadingOptions * tp_options,const char * affinity_string)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set affinities for intra op threads

Affinity string follows format:
logical_processor_id,logical_processor_id;logical_processor_id,logical_processor_id
Semicolon isolates configurations among threads, while comma split processors where ith thread expected to attach to.
e.g. 1,2,3;4,5
specifies affinities for two threads, with the 1st thread attach to the 1st, 2nd, and 3rd processor, and 2nd thread to the 4th and 5th.
To ease the configuration, an "interval" is also allowed:
e.g. 1-8;8-16;17-24
orders that the 1st thread runs on first eight processors, 2nd thread runs on next eight processors, and so forth.
Note:
1. Once set, the number of thread affinities must equal to intra_op_num_threads - 1,
   ort does not set affinity on the main thread which is started and managed by the calling app;
2. For windows, ort will infer the group id from a logical processor id, for example, assuming there are two groups with each has 64 logical processors,
   an id of 64 will be inferred as the last processor of the 1st group, while 65 will be interpreted as the 1st processor of the second group.
   Hence 64-65 is an invalid configuration, because a windows thread cannot be attached to processors across group boundary.

 \since Version 1.14
```

<a id="sym-533591"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4317 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterCustomOpsLibrary_V2,_Inout_ OrtSessionOptions * options,_In_ const ORTCHAR_T * library_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register custom ops from a shared library.

Loads a shared library (.dll on windows, .so on linux, etc) named 'library_name' and looks for this entry point:
	OrtStatus* RegisterCustomOps(OrtSessionOptions * options, const OrtApiBase* api);
It then passes in the provided session options to this function along with the api base.

The handle to the loaded library is automatically released by ORT when the last OrtSession that references the
library handle is released. If no OrtSession is created, then the library handle is released when the provided
OrtSessionOptions is released.

\param[in] options The session options.
\param[in] library_name The name of the shared library to load and register. Refer to OS-specific dynamic library
                        loading utilities (e.g., LoadLibraryEx on Windows or dlopen on Linux/MacOS) for information
                        on the format of library names and search paths.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533592"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4343 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterCustomOpsUsingFunction,_Inout_ OrtSessionOptions * options,_In_ const char * registration_func_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register custom ops by calling a RegisterCustomOpsFn function.

Searches for registration_func_name and if found calls it.

The library containing the function must either be linked against or previously loaded by the executable.

If you want ONNX Runtime to load the library and manage its lifetime, use RegisterCustomOpsLibrary_V2.

RegisterCustomOpsUsingFunction can be used in scenarios where it may not be possible for ONNX Runtime to load
the library from a path. e.g. mobile platforms where the library must be linked into the app.

The registration function must have the signature of RegisterCustomOpsFn:
   OrtStatus* (*fn)(OrtSessionOptions* options, const OrtApiBase* api);

See https://onnxruntime.ai/docs/reference/operators/add-custom-op.html for details on how the registration
function should be implemented.

\param[in] options OrtSessionOptions that is passed through as the first argument in the call to the
                   registration function.
\param[in] registration_func_name Name of registration function to use.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533593"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4361 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetInputCount,_In_ const OrtKernelInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the number of inputs from ::OrtKernelInfo.

Used in the CreateKernel callback of an OrtCustomOp to query the number of inputs
during kernel/session creation.

\param[in] info Instance of ::OrtKernelInfo.
\param[out] out Pointer to variable assigned with the result on success.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533594"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4374 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOutputCount,_In_ const OrtKernelInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the number of outputs from ::OrtKernelInfo.

Used in the CreateKernel callback of an OrtCustomOp to query the number of outputs
during kernel/session creation.

\param[in] info Instance of ::OrtKernelInfo.
\param[out] out Pointer to variable assigned with the result on success.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533595"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4400 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetInputName,_In_ const OrtKernelInfo * info,size_t index,_Out_opt_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the name of a ::OrtKernelInfo's input.

Used in the CreateKernel callback of an OrtCustomOp to query an input's name
during kernel/session creation.

If `out` is nullptr, the value of `size` is set to the size of the name
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the name string's size and `out` is not nullptr,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status is returned.

\param[in] info An instance of ::OrtKernelInfo.
\param[in] index The index of the input name to get. Returns a failure status if out-of-bounds.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the input's name.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533596"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4428 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOutputName,_In_ const OrtKernelInfo * info,size_t index,_Out_opt_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the name of a ::OrtKernelInfo's output.

Used in the CreateKernel callback of an OrtCustomOp to query an output's name
during kernel/session creation.

If `out` is nullptr, the value of `size` is set to the size of the name
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the name string's size and `out` is not nullptr,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status is returned.

\param[in] info An instance of ::OrtKernelInfo.
\param[in] index The index of the output name to get. Returns a failure status if out-of-bounds.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the output's
                name.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533597"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4443 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetInputTypeInfo,_In_ const OrtKernelInfo * info,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the type information for a ::OrtKernelInfo's input.

Used in the CreateKernel callback of an OrtCustomOp to query the shape and type information
of an input during kernel/session creation.

\param[in] info An instance of ::OrtKernelInfo.
\param[in] index Which input to get the type information for
\param[out] type_info Pointer set to the resulting ::OrtTypeInfo. Must be freed with OrtApi::ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533598"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4458 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOutputTypeInfo,_In_ const OrtKernelInfo * info,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the type information for a ::OrtKernelInfo's output.

Used in the CreateKernel callback of an OrtCustomOp to query the shape and type information
of an output during kernel/session creation.

\param[in] info An instance of ::OrtKernelInfo.
\param[in] index Which input to get the type information for
\param[out] type_info Pointer set to the resulting ::OrtTypeInfo. Must be freed with OrtApi::ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533599"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4473 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_tensor,_In_ const OrtKernelInfo * info,_In_z_ const char * name,_Inout_ OrtAllocator * allocator,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a ::OrtValue tensor stored as an attribute in the graph node.

Used in the CreateKernel callback of an OrtCustomOp to get a tensor attribute.

\param[in] info ::OrtKernelInfo instance.
\param[in] name UTF-8 null-terminated string representing the attribute's name.
\param[in] allocator Allocator used to allocate the internal tensor state.
\param[out] out Returns newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue,
                which will also free internal tensor state allocated with the provided allocator.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533600"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4496 · prototype

```
OrtApi::ORT_API2_STATUS(HasSessionConfigEntry,_In_ const OrtSessionOptions * options,_In_z_ const char * config_key,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Checks if the given session configuration entry exists.

The config_key formats are defined in onnxruntime_session_options_config_keys.h

Can be used in a custom operator library to check for session configuration entries
that target one or more custom operators in the library. Example: The config entry
custom_op.myop.some_key targets a custom op named "myop".

\param[in] options The ::OrtSessionOptions instance.
\param[in] config_key A null-terminated UTF-8 string representation of the configuration key.
\param[out] out Pointer set to 1 if the entry exists and 0 otherwise.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533601"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4527 · prototype

```
OrtApi::ORT_API2_STATUS(GetSessionConfigEntry,_In_ const OrtSessionOptions * options,_In_z_ const char * config_key,_Out_ char * config_value,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a session configuration value.

Returns a failure status if the configuration key does not exist.
The config_key and the format of config_value are defined in onnxruntime_session_options_config_keys.h

If `config_value` is nullptr, the value of `size` is set to the true size of the string
value (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the actual string value's size,
the value of `size` is set to the true size of the string value, the provided memory
is filled with the value's contents, and a success status is returned.

If the `size` parameter is less than the actual string value's size and `config_value`
is not nullptr, the value of `size` is set to the true size of the string value
and a failure status is returned.

Can be used in a custom operator library to get session configuration entries
that target one or more custom operators in the library. Example: The config entry
custom_op.myop.some_key targets a custom op named "myop".

\param[in] options The session options.
\param[in] config_key A null-terminated UTF-8 string representation of the config key.
\param[in] config_value Pointer to memory where the null-terminated UTF-8 string value will be stored.
\param[in,out] size Pointer to the size of the `config_value` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-533602"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4543 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_Dnnl,_In_ OrtSessionOptions * options,_In_ const OrtDnnlProviderOptions * dnnl_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append dnnl provider to session options

If oneDNN is not available, this function will return failure.

\param[in] options
\param[in] dnnl_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533603"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4554 · prototype

```
OrtApi::ORT_API2_STATUS(CreateDnnlProviderOptions,_Outptr_ OrtDnnlProviderOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtDnnlProviderOptions

\param[out] out Newly created ::OrtDnnlProviderOptions. Must be released with OrtApi::ReleaseDnnlProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533604"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4572 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateDnnlProviderOptions,_Inout_ OrtDnnlProviderOptions * dnnl_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a oneDNN Execution Provider.

Key should be in null terminated string format of the member of ::OrtDnnlProviderOptions
and value should be its related range.

For example, key="use_arena" and value="1"

\param[in] dnnl_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533605"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4591 · prototype

```
OrtApi::ORT_API2_STATUS(GetDnnlProviderOptionsAsString,_In_ const OrtDnnlProviderOptions * dnnl_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get serialized oneDNN provider options string.

For example, "use_arena=1;......"

\param dnnl_options - OrtDnnlProviderOptions instance
\param allocator - a ptr to an instance of OrtAllocator obtained with CreateAllocator() or GetAllocatorWithDefaultOptions()
                     the specified allocator will be used to allocate continuous buffers for output strings and lengths.
\param ptr - is a UTF-8 null terminated string allocated using 'allocator'. The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533606"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4625 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetNodeName,_In_ const OrtKernelInfo * info,_Out_opt_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the graph node name from ::OrtKernelInfo.

If `out` is nullptr, the value of `size` is set to the size of the name
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the name string's size and `out` is not nullptr,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status is returned.

Can be used in a custom operator's CreateKernel callback to get the name of the operator's node name in the graph.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the name.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.15
```

<a id="sym-533607"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4638 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetLogger,_In_ const OrtKernelInfo * info,_Outptr_ const OrtLogger ** logger)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the session logger from ::OrtKernelInfo.

Used in the CreateKernel callback of an OrtCustomOp to get a logger that can be used to log
messages.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] logger Pointer set to the session's ::OrtLogger. Owned by ONNX Runtime, so do not free.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.15
```

<a id="sym-533608"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4656 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetLogger,_In_ const OrtKernelContext * context,_Outptr_ const OrtLogger ** logger)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the runtime logger from ::OrtKernelContext.

Used in the KernelCompute callback of an OrtCustomOp to get a logger that can be used to log
messages during inference.

\param[in] context An instance of ::OrtKernelContext.
\param[out] logger Pointer set to the kernel context's ::OrtLogger. Owned by ONNX Runtime, so do not free.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.15
```

<a id="sym-533609"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4681 · prototype

```
OrtApi::ORT_API2_STATUS(Logger_LogMessage,_In_ const OrtLogger * logger,OrtLoggingLevel log_severity_level,_In_z_ const char * message,_In_z_ const ORTCHAR_T * file_path,int line_number,_In_z_ const char * func_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Logs a message at the given severity level using the provided ::OrtLogger.

Only messages with a severity level equal or greater than the ::OrtLogger's logging severity level
are logged. Use OrtApi::Logger_GetLoggingSeverityLevel to get the ::OrtLogger's logging severity
level.

Can be used in custom operators to log messages with the logger retrieved via OrtApi::KernelInfo_GetLogger.

\param[in] logger The ::OrtLogger instance.
\param[in] log_severity_level The message's severity level.
\param[in] message The message to log.
\param[in] file_path The filepath of the file in which the message is logged. Usually the value of ORT_FILE.
\param[in] line_number The file line number in which the message is logged. Usually the value of __LINE__.
\param[in] func_name The name of the function in which the message is logged. Usually the value of __FUNCTION__.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.15
```

<a id="sym-533610"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4696 · prototype

```
OrtApi::ORT_API2_STATUS(Logger_GetLoggingSeverityLevel,_In_ const OrtLogger * logger,_Out_ OrtLoggingLevel * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the logging severity level of the ::OrtLogger.

Can be used in a custom operator to get the logging severity level of the ::OrtLogger associated with
the ::OrtKernelInfo.

\param[in] logger The ::OrtLogger instance.
\param[out] out Pointer to variable assigned with the logging severity level on success.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.15
```

<a id="sym-533611"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4713 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetConstantInput_tensor,_In_ const OrtKernelInfo * info,size_t index,_Out_ int * is_constant,_Outptr_ const OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a ::OrtValue tensor stored as a constant initializer in the graph node.

Used in the CreateKernel callback of an OrtCustomOp to get a tensor value.

\param[in] info ::OrtKernelInfo instance.
\param[in] index The node index.
\param[out] is_constant Is it a constant node input or not.
\param[out] out The OrtValue tensor value.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533612"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4735 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToOptionalTypeInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtOptionalTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get Optional Type information from an ::OrtTypeInfo

This augments ::OrtTypeInfo to return an ::OrtOptionalTypeInfo when the type is optional.
The OrtOptionalTypeInfo also has a nested ::OrtTypeInfo that describes the type of the optional value.
::OrtOptionalTypeInfo type can only appear within model metadata to describe inputs/outputs.
The actual OrtValues that are supplied in place of optional type inputs should contain
specific type that is described by ::OrtOptionalTypeInfo.

So the picture: ::OrtTypeInfo -> ::OrtOptionalTypeInfo -> ::OrtTypeInfo (describes the type that can be supplied
in place of the optional type when creating the actual ::OrtValue).

\param[in] type_info
\param[out] out A pointer to the ::OrtOptionalTypeInfo. Do not free this value,
                it is owned by OrtTypeInfo instance. When the type_info does not represent
                optional type, nullptr is returned in out.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533613"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4754 · prototype

```
OrtApi::ORT_API2_STATUS(GetOptionalContainedTypeInfo,_In_ const OrtOptionalTypeInfo * optional_type_info,_Outptr_ OrtTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get OrtTypeInfo for the allowed contained type from an ::OrtOptionalTypeInfo.

This augments ::OrtOptionalTypeInfo to return an ::OrtTypeInfo for the contained type.
The OrtOptionalTypeInfo has a nested ::OrtTypeInfo that describes the type of the optional value.
::OrtOptionalTypeInfo type can only appear within model metadata to describe inputs/outputs.
The actual OrtValues that are supplied in place of optional type inputs should contain
specific type that is described by the returned ::OrtTypeInfo.

\param[in] optional_type_info
\param[out] out A copy of ::OrtTypeInfo for what the optional value could be.
                The user must free this value with ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533614"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4767 · prototype

```
OrtApi::ORT_API2_STATUS(GetResizedStringTensorElementBuffer,_Inout_ OrtValue * value,_In_ size_t index,_In_ size_t length_in_bytes,_Inout_ char ** buffer)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a single string in a string tensor
 Do not zero terminate the string data.

\param[in] value A string tensor
\param[in] index - flat index of the element
\param[in] length_in_bytes length of the buffer in utf-8 bytes (without the null terminator)
\param[inout] buffer - address of return value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-533615"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4779 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetAllocator,_In_ const OrtKernelContext * context,_In_ const OrtMemoryInfo * mem_info,_Outptr_ OrtAllocator ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get Allocator from KernelContext for a specific memoryInfo. Please use C API ReleaseAllocator to release out object

\param[in] context OrtKernelContext instance
\param[in] mem_info OrtMemoryInfo instance
\param[out] out A pointer to OrtAllocator. Must be released with OrtApi::ReleaseAllocator.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.15.
```

<a id="sym-533616"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4800 · prototype

```
OrtApi::ORT_API2_STATUS(CreateROCMProviderOptions,_Outptr_ OrtROCMProviderOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtROCMProviderOptions

\param[out] out Newly created ::OrtROCMProviderOptions. Must be released with OrtApi::ReleaseROCMProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.16.
```

<a id="sym-533617"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4819 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateROCMProviderOptions,_Inout_ OrtROCMProviderOptions * rocm_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a ROCm Execution Provider.

Please refer to https://onnxruntime.ai/docs/execution-providers/ROCm-ExecutionProvider.html
to know the available keys and values. Key should be in null terminated string format of the member of
::OrtROCMProviderOptions and value should be its related range.

For example, key="device_id" and value="0"

\param[in] rocm_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.16.
```

<a id="sym-533618"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4838 · prototype

```
OrtApi::ORT_API2_STATUS(GetROCMProviderOptionsAsString,_In_ const OrtROCMProviderOptions * rocm_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get serialized ROCm provider options string.

For example, "device_id=0;arena_extend_strategy=0;......"

\param rocm_options - OrtROCMProviderOptions instance
\param allocator - a ptr to an instance of OrtAllocator obtained with CreateAllocator() or GetAllocatorWithDefaultOptions()
                     the specified allocator will be used to allocate continuous buffers for output strings and lengths.
\param ptr - is a UTF-8 null terminated string allocated using 'allocator'. The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.16.
```

<a id="sym-533619"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4861 · prototype

```
OrtApi::ORT_API2_STATUS(CreateAndRegisterAllocatorV2,_Inout_ OrtEnv * env,_In_ const char * provider_type,_In_ const OrtMemoryInfo * mem_info,_In_ const OrtArenaCfg * arena_cfg,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an allocator with specific type and register it with the ::OrtEnv
 This API enhance CreateAndRegisterAllocator that it can create an allocator with specific type, not just CPU allocator
 Enables sharing the allocator between multiple sessions that use the same env instance.
 Lifetime of the created allocator will be valid for the duration of the environment.
 Returns an error if an allocator with the same ::OrtMemoryInfo is already registered.
 \param[in] env OrtEnv instance
 \param[in] provider_type ExecutionProvider type
 \param[in] mem_info OrtMemoryInfo instance
 \param[in] arena_cfg Arena configuration
 \param[in] provider_options_keys key of the provider options map
 \param[in] provider_options_values value of the provider options map
 \param[in] num_keys Length of the provider options map
```

<a id="sym-533620"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4883 · prototype

```
OrtApi::ORT_API2_STATUS(RunAsync,_Inout_ OrtSession * session,_In_opt_ const OrtRunOptions * run_options,_In_reads_ (input_len)const char * const * input_names,_In_reads_ (input_len)const OrtValue * const * input,size_t input_len,_In_reads_ (output_names_len)const char * const * output_names,size_t output_names_len,_Inout_updates_all_ (output_names_len)OrtValue ** output,_In_ RunAsyncCallbackFn run_async_callback,_In_opt_ void * user_data)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Run the model asynchronously in a thread owned by intra op thread pool

\param[in] session
\param[in] run_options If nullptr, will use a default ::OrtRunOptions
\param[in] input_names Array of null terminated UTF8 encoded strings of the input names
\param[in] input Array of ::OrtValue%s of the input values
\param[in] input_len Number of elements in the input_names and inputs arrays
\param[in] output_names Array of null terminated UTF8 encoded strings of the output names
\param[in] output_names_len Number of elements in the output_names and outputs array
\param[out] output OrtValue* array of size output_names_len.
            On calling RunAsync, output[i] could either be a null or a pointer to a preallocated OrtValue.
            Later, the output array will be passed to run_async_callback with all null(s) filled with valid
            OrtValue pointer(s) allocated by onnxruntime.
            NOTE: it is customer's duty to finally release the output array and each of its member,
            regardless of whether the member (OrtValue*) is allocated by onnxruntime or preallocated by the customer.
\param[in] run_async_callback Callback function on model run completion
\param[in] user_data User data that pass back to run_async_callback
```

<a id="sym-533621"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4902 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateTensorRTProviderOptionsWithValue,_Inout_ OrtTensorRTProviderOptionsV2 * tensorrt_options,_In_ const char * key,_In_ void * value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Update TensorRT EP provider option where its data type is pointer, for example 'user_compute_stream'.
If the data type of the provider option can be represented by string please use UpdateTensorRTProviderOptions.

Note: It's caller's responsibility to properly manage the lifetime of the instance pointed by this pointer.

\param tensorrt_options - OrtTensorRTProviderOptionsV2 instance
\param key - Name of the provider option
\param value - A pointer to the instance that will be assigned to this provider option

\since Version 1.16.
```

<a id="sym-533622"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4914 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorRTProviderOptionsByName,_In_ const OrtTensorRTProviderOptionsV2 * tensorrt_options,_In_ const char * key,_Outptr_ void ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get TensorRT EP provider option where its data type is pointer.
If the data type of the provider option can be represented by string please use GetTensorRTProviderOptionsAsString.

\param tensorrt_options - OrtTensorRTProviderOptionsV2 instance
\param key - Name of the provider option
\param ptr - A pointer to the instance that is kept by the provider option

\since Version 1.16.
```

<a id="sym-533623"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4928 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateCUDAProviderOptionsWithValue,_Inout_ OrtCUDAProviderOptionsV2 * cuda_options,_In_ const char * key,_In_ void * value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Update CUDA EP provider option where its data type is pointer, for example 'user_compute_stream'.
If the data type of the provider option can be represented by string please use UpdateCUDAProviderOptions.

Note: It's caller's responsibility to properly manage the lifetime of the instance pointed by this pointer.

\param cuda_options - OrtCUDAProviderOptionsV2 instance
\param key - Name of the provider option
\param value - A pointer to the instance that will be assigned to this provider option

\since Version 1.16.
```

<a id="sym-533624"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4940 · prototype

```
OrtApi::ORT_API2_STATUS(GetCUDAProviderOptionsByName,_In_ const OrtCUDAProviderOptionsV2 * cuda_options,_In_ const char * key,_Outptr_ void ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get CUDA EP provider option where its data type is pointer.
If the data type of the provider option can be represented by string please use GetCUDAProviderOptionsAsString.

\param cuda_options - OrtCUDAProviderOptionsV2 instance
\param key - Name of the provider option
\param ptr - A pointer to the instance that is kept by the provider option

\since Version 1.16.
```

<a id="sym-533625"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4953 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetResource,_In_ const OrtKernelContext * context,_In_ int resource_version,_In_ int resource_id,_Outptr_ void ** resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get a EP resource.
E.g. a cuda stream or a cublas handle

\param context - Kernel context
\param resource_version - Version of the resource
\param resource_id - Type of resource
\param resource - A pointer to returned resource

\since Version 1.16.
```

<a id="sym-533626"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4973 · prototype

```
OrtApi::ORT_API2_STATUS(SetUserLoggingFunction,_Inout_ OrtSessionOptions * options,_In_ OrtLoggingFunction user_logging_function,_In_opt_ void * user_logging_param)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set user logging function

 By default the logger created by the CreateEnv* functions is used to create the session logger as well.
 This function allows a user to override this default session logger with a logger of their own choosing. This way
 the user doesn't have to create a separate environment with a custom logger. This addresses the problem when
 the user already created an env but now wants to use a different logger for a specific session (for debugging or
 other reasons).

\param[in] options
\param[in] user_logging_function A pointer to a logging function.
\param[in] user_logging_param A pointer to arbitrary data passed as the ::OrtLoggingFunction `param` parameter to
                        `user_logging_function`. This parameter is optional.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.17.
```

<a id="sym-533627"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4984 · prototype

```
OrtApi::ORT_API2_STATUS(ShapeInferContext_GetInputCount,_In_ const OrtShapeInferContext * context,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get number of input from OrtShapeInferContext

\param[in] context
\param[out] out The number of inputs

\since Version 1.17.
```

<a id="sym-533628"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 4995 · prototype

```
OrtApi::ORT_API2_STATUS(ShapeInferContext_GetInputTypeShape,_In_ const OrtShapeInferContext * context,_In_ size_t index,_Outptr_ OrtTensorTypeAndShapeInfo ** info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get type and shape info of an input

\param[in] context
\param[in] index The index of the input
\param[out] info Type shape info of the input

\since Version 1.17.
```

<a id="sym-533629"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5006 · prototype

```
OrtApi::ORT_API2_STATUS(ShapeInferContext_GetAttribute,_In_ const OrtShapeInferContext * context,_In_ const char * attr_name,_Outptr_ const OrtOpAttr ** attr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get attribute from OrtShapeInferContext. Note that OrtShapeInferContext is a per-node context, one could only read attribute from current node.

\param[in] context
\param[in] attr_name Name of the attribute
\param[out] attr Handle of the attribute fetched

\since Version 1.17.
```

<a id="sym-533630"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5017 · prototype

```
OrtApi::ORT_API2_STATUS(ShapeInferContext_SetOutputTypeShape,_In_ const OrtShapeInferContext * context,_In_ size_t index,_In_ const OrtTensorTypeAndShapeInfo * info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Set type and shape info of an output

\param[in] context
\param[in] index The index of the output
\param[out] info Type shape info of the output

\since Version 1.17.
```

<a id="sym-533631"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5028 · prototype

```
OrtApi::ORT_API2_STATUS(SetSymbolicDimensions,_In_ OrtTensorTypeAndShapeInfo * info,_In_ const char * dim_params[],_In_ size_t dim_params_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Set symbolic shape to type shape info

\param[in] info Type shape info
\param[in] dim_params Symbolic strings
\param[in] dim_params_length Number of strings

\since Version 1.17.
```

<a id="sym-533632"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5043 · prototype

```
OrtApi::ORT_API2_STATUS(ReadOpAttr,_In_ const OrtOpAttr * op_attr,_In_ OrtOpAttrType type,_Inout_ void * data,_In_ size_t len,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Read contents of an attribute to data

\param[in] op_attr
\param[in] type Attribute type
\param[out] data Memory address to save raw content of the attribute
\param[in] len Number of bytes allowed to store in data
\param[out] out Number of bytes required to save the data when the call failed, or the real number of bytes saved to data on success

\note Does not support reading graph attributes. Refer to Node_GetSubgraphs.

\since Version 1.17.
```

<a id="sym-533633"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5055 · prototype

```
OrtApi::ORT_API2_STATUS(SetDeterministicCompute,_Inout_ OrtSessionOptions * options,bool value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set whether to use deterministic compute.

Default is false. If set to true, this will enable deterministic compute for GPU kernels where possible.
Note that this most likely will have a performance cost.

\param[in] options
\param[in] value

\since Version 1.17.
```

<a id="sym-533634"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5068 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_ParallelFor,_In_ const OrtKernelContext * context,_In_ void (* fn)(void *,size_t),_In_ size_t total,_In_ size_t num_batch,_In_ void * usr_data)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Run fn in parallel

\param[in] context
\param[in] fn Function accepting usr_data and an integer as iterator
\param[in] total The number of times fn is to be invoked
\param[in] num_batch Number of batches by which the "total" is to be divided in maximum. When zero, there is no limit
\param[in] usr_data User data to be passed back to fn

\since Version 1.17.
```

<a id="sym-533635"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5083 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_OpenVINO_V2,_In_ OrtSessionOptions * options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append OpenVINO execution provider to the session options

If OpenVINO is not available (due to a non OpenVINO enabled build, or if OpenVINO is not installed on the system), this function will fail.

\param[in] options
\param[in] provider_options_keys
\param[in] provider_options_values
\param[in] num_keys

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.17.
```

<a id="sym-533636"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5102 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_VitisAI,_In_ OrtSessionOptions * options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append VitisAI provider to session options

If VitisAI is not available (due to a non VitisAI enabled build, or if VitisAI is not installed on the system), this function will return failure.

\param[in] options
\param[in] provider_options_keys
\param[in] provider_options_values
\param[in] num_keys

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.18.
```

<a id="sym-533637"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5119 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetScratchBuffer,_In_ const OrtKernelContext * context,_In_ const OrtMemoryInfo * mem_info,_In_ size_t count_or_bytes,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get scratch buffer from the corresponding allocator under the specific OrtMemoryInfo object.
        NOTE: callers are responsible to release this scratch buffer from the corresponding allocator
 \param[in] context OrtKernelContext instance
 \param[in] mem_info OrtMemoryInfo instance
 \param[in] count_or_bytes How many bytes is this scratch buffer
 \param[out] out A pointer to the scratch buffer

 \snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.18.
```

<a id="sym-533638"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5131 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAllocator,_In_ const OrtKernelInfo * info,_In_ OrtMemType mem_type,_Outptr_ OrtAllocator ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get allocator from KernelInfo for a specific memory type. Please use C API ReleaseAllocator to release out object

\param[in] info OrtKernelInfo instance
\param[in] mem_type OrtMemType object
\param[out] out A pointer to OrtAllocator

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.18.
```

<a id="sym-533639"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5154 · prototype

```
OrtApi::ORT_API2_STATUS(AddExternalInitializersFromFilesInMemory,_In_ OrtSessionOptions * options,_In_reads_ (num_external_initializer_files)const ORTCHAR_T * const * external_initializer_file_names,_In_reads_ (num_external_initializer_files)char * const * external_initializer_file_buffer_array,_In_reads_ (num_external_initializer_files)const size_t * external_initializer_file_lengths,size_t num_external_initializer_files)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Replace initialized Tensors with external data with the provided files in memory

The function will find the initialized TensorProtos with external data in the graph with the provided
external file names and the file content in memory. The API gets the external file name, offset, data length
from TensorProto, and locate the tensor data from the file in memory buffer.
It creates a Tensor to replace the existing Tensor in graph. The replacement
will occur before any of the optimizations take place. The data will be copied into the graph
since TensorProto can't refer to the user provided buffers.

\param[in] options
\param[in] external_initializer_file_names Array of null terminated UTF-8 encoded strings of the file names
           which holds the external initializers.
\param[in] external_initializer_file_buffer_array Array of pointers to the buffer of the file content.
           The buffer can be freed after session creation.
\param[in] external_initializer_file_lengths Array of size_t to indicate the length of file content
\param[in] num_external_initializer_files Number of external files

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.18.
```

<a id="sym-533640"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5178 · prototype

```
OrtApi::ORT_API2_STATUS(CreateLoraAdapter,const ORTCHAR_T * adapter_file_path,_In_ OrtAllocator * allocator,_Outptr_ OrtLoraAdapter ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtLoraAdapter

The function attempts to locate file specified by adapter_file_path, read it and create an OrtLoraAdapter
instance. The adapter_file_path should be a valid path to a file that contains a valid Lora Adapter
format. The function attempts to validate the format at load time. The file will always be memory mapped, unless
the platform does not support memory mapping, in which case the file will be read into memory.

\param[in] adapter_file_path adapter file path.
\param[in] allocator optional pointer to a device allocator. If specified
           data is copied to the device at some point before Run() is invoked. If nullptr, data stays on CPU.
           The data would still be copied to device if required by the model at inference time.
\param[out] out A pointer to a newly created OrtLoraAdapter instance. Must be released with
                 OrtApi::ReleaseLoraAdapter.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.20.
```

<a id="sym-533641"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5198 · prototype

```
OrtApi::ORT_API2_STATUS(CreateLoraAdapterFromArray,_In_ const void * bytes,size_t num_bytes,_In_ OrtAllocator * allocator,_Outptr_ OrtLoraAdapter ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtLoraAdapter

The function copies the bytes from the array and creates an OrtLoraAdapter instance.


\param[in] bytes pointer to a valid Lora Adapter format buffer.
\param[in] num_bytes length of bytes buffer.
\param[in] allocator optional pointer to a device allocator. If specified
           data is copied to the device at some point before Run() is invoked. If nullptr, data stays on CPU.
           The data would still be copied to device if required by the model at inference time.
\param[out] out A pointer to a newly created OrtLoraAdapter instance. Must be released with
                 OrtApi::ReleaseLoraAdapter.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.20.
```

<a id="sym-533642"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5203 · prototype

```
OrtApi::ORT_CLASS_RELEASE(LoraAdapter)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an ::OrtLoraAdapter obtained from OrtApi::CreateLoraAdapter
```

<a id="sym-533643"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5221 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsAddActiveLoraAdapter,_Inout_ OrtRunOptions * options,_In_ const OrtLoraAdapter * adapter)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add the Lora Adapter to the list of active adapters.

The function adds the Lora Adapter to the list of active adapters. The Lora Adapter must be created with
OrtApi::CreateLoraAdapter or FromArray. The Lora Adapter will be used by the session to run the model.
The instance of the OrtRunOptions can then be used to customize the Run() calls.
More than one OrtLoraAdapter can be active at the same time. Lora Parameters that belong to different
Lora adapters that will be active at the same time must not overlap.
This setting does not affect RunWithBinding.

\param[in] options OrtRunOptions instance
\param[in] adapter OrtLoraAdapter instance

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.20.
```

<a id="sym-533644"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5241 · prototype

```
OrtApi::ORT_API2_STATUS(SetEpDynamicOptions,_Inout_ OrtSession * sess,_In_reads_ (kv_len)const char * const * keys,_In_reads_ (kv_len)const char * const * values,_In_ size_t kv_len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set DynamicOptions for EPs (Execution Providers)

Valid options can be found in `include\onnxruntime\core\session\onnxruntime_session_options_config_keys.h`
Look for `kOrtEpDynamicOptions`

\param[in] sess OrtSession
\param[in] keys Array of null terminated UTF8 encoded strings of EP dynamic option keys
\param[in] values Array of null terminated UTF8 encoded string of EP dynamic option values
\param[in] kv_len Number of elements in the keys and values arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.20.
```

<a id="sym-533645"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5249 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ValueInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtValueInfo instance if it was not added to an OrtGraph.
\since Version 1.22.
```

<a id="sym-533646"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5254 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Node)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtNode if it was not added to an OrtGraph.
\since Version 1.22.
```

<a id="sym-533647"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5260 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Graph)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtGraph.
\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.22.
```

<a id="sym-533648"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5266 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Model)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtModel.
\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.22.
```

<a id="sym-533649"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5274 · prototype

```
OrtApi::ORT_API2_STATUS(GetValueInfoName,_In_ const OrtValueInfo * value_info,_Out_ const char ** name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the value name from an OrtValueInfo instance.
\param[in] value_info The OrtValueInfo instance.
\param[out] name The name of the OrtValueInfo
\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.22.
```

<a id="sym-533650"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5282 · prototype

```
OrtApi::ORT_API2_STATUS(GetValueInfoTypeInfo,_In_ const OrtValueInfo * value_info,_Outptr_ const OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the type information from an OrtValueInfo instance.
\param[in] value_info The OrtValueInfo instance.
\param[out] type_info The type info of the OrtValueInfo
\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.22.
```

<a id="sym-533651"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5312 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorWithDataAndDeleterAsOrtValue,_In_ OrtAllocator * deleter,_In_ void * p_data,size_t p_data_len,_In_ const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtValue for a Tensor that uses pre-existing memory.

ORT will take ownership of the memory and free it using the provided deleter when no longer in use.

\param[in] deleter OrtAllocator instance that will be used to free the memory.
                   Only the OrtAllocator:Info and OrtAllocator::Release functions are required.
                   The OrtMemoryInfo returned by OrtAllocator::Info must match the location of p_data.
\param[in] p_data Pointer to the memory that will be used by the Tensor. ORT will take ownership of the memory.
\param[in] p_data_len Length of the memory in bytes.
\param[in] shape Dimensions of the Tensor. All values should be > 0.
\param[in] shape_len Number of dimensions in the shape array.
\param[in] type Data type of the Tensor.
\param[out] out Newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533652"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5334 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetLoadCancellationFlag,_Inout_ OrtSessionOptions * options,_In_ bool cancel)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief sets load cancellation flag to abort session loading process.

\param[in] options instance that was passed to the session at creation time.
\param[in] cancel setting this to true after model loading process was initiated will
           attempt to cancel the loading process. If cancellation is successful, CreateSession()
           CreateSessionFromArray() or any other session creation API that take session options as an
           argument will return an OrtStatus indicating that session loading was canceled at user request,
           error code ORT_MODEL_LOAD_CANCELED.
           The APIs above would not return any valid Session instance. This is the best case effort and the result
           is not guaranteed. The session may have already been created and initialized
           before the cancellation request was issued.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533653"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5420 · prototype

```
OrtApi::ORT_CLASS_RELEASE(KeyValuePairs)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtKeyValuePairs instance.

\param[in] input OrtKeyValuePairs instance to be released.

\since Version 1.22.
```

<a id="sym-533654"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5435 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterExecutionProviderLibrary,_In_ OrtEnv * env,_In_ const char * registration_name,_In_ const ORTCHAR_T * path)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register an execution provider library with ORT.

The library must export 'CreateEpFactories' and 'ReleaseEpFactory' functions.
See OrtEpApi for more details.

\param[in] env The OrtEnv instance to register the library in.
\param[in] registration_name The name to register the execution provider library under.
\param[in] path The path to the execution provider library.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533655"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5452 · prototype

```
OrtApi::ORT_API2_STATUS(UnregisterExecutionProviderLibrary,_In_ OrtEnv * env,_In_ const char * registration_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Unregister an execution provider library with ORT.

ORT will call ReleaseEpFactory for all factories created by the library, and unload the library.

You <b>MUST</b> ensure there are no Session instances using execution providers created by the library
before calling this function.

\param[in] env The OrtEnv instance to unregister the library from.
\param[in] registration_name The name the execution provider library was registered under.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533656"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5466 · prototype

```
OrtApi::ORT_API2_STATUS(GetEpDevices,_In_ const OrtEnv * env,_Outptr_ const OrtEpDevice * const ** ep_devices,_Out_ size_t * num_ep_devices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the list of available OrtEpDevice instances.

Each OrtEpDevice instance contains details of the execution provider and the device it will use.

\param[in] env The OrtEnv instance to query.
\param[out] ep_devices The OrtEpDevice instances that the execution provider will use.
\param[out] num_ep_devices The number of OrtEpDevice instances returned.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533657"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5488 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_V2,_In_ OrtSessionOptions * session_options,_In_ OrtEnv * env,_In_reads_ (num_ep_devices)const OrtEpDevice * const * ep_devices,_In_ size_t num_ep_devices,_In_reads_ (num_op_options)const char * const * ep_option_keys,_In_reads_ (num_op_options)const char * const * ep_option_vals,size_t num_ep_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append the execution provider that is responsible for the selected OrtEpDevice instances
        to the session options.

\param[in] session_options Session options to add execution provider to.
\param[in] env Environment that execution providers were registered with.
\param[in] ep_devices One or more OrtEpDevice instances to create an execution provider for.
                      Obtain from GetEpDevices. All OrtEpDevice instances must be from the same execution
                      provider. It is only necessary to provide multiple OrtEpDevices if you want to use the
                      same execution provider for multiple devices.
                      e.g. the EP is capable of running on GPU and NPU.
\param[in] num_ep_devices Number of OrtEpDevice instances.
\param[in] ep_option_keys Optional keys to configure the execution provider.
\param[in] ep_option_vals Optional values to configure the execution provider.
\param[in] num_ep_options Number of execution provide options to add.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533658"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5505 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetEpSelectionPolicy,_In_ OrtSessionOptions * session_options,_In_ OrtExecutionProviderDevicePolicy policy)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set the execution provider selection policy for the session.

Allows users to specify a device selection policy for automatic execution provider (EP) selection.
If custom selection is required please use SessionOptionsSetEpSelectionPolicyDelegate instead.

\param[in] session_options The OrtSessionOptions instance.
\param[in] policy The device selection policy to use (see OrtExecutionProviderDevicePolicy).

\since Version 1.22
```

<a id="sym-533659"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5518 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetEpSelectionPolicyDelegate,_In_ OrtSessionOptions * session_options,_In_ EpSelectionDelegate delegate,_In_opt_ void * delegate_state)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set the execution provider selection policy delegate for the session.

Allows users to provide a custom device selection policy for automatic execution provider (EP) selection.

\param[in] session_options The OrtSessionOptions instance.
\param[in] delegate Delegate callback for custom selection.
\param[in] delegate_state Optional state that will be passed to the delegate callback. nullptr if not required.

\since Version 1.22
```

<a id="sym-533660"></a>

## OrtApi::OrtHardwareDeviceType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5529 · prototype

```
OrtApi::OrtHardwareDeviceType(ORT_API_CALL * HardwareDevice_Type)
```

Комментарий исходника

```
\brief Get the hardware device type.

\param[in] device The OrtHardwareDevice instance to query.
\return The hardware device type.

\since Version 1.22.
```

<a id="sym-533661"></a>

## OrtApi::uint32_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5538 · prototype

```
OrtApi::uint32_t(ORT_API_CALL * HardwareDevice_VendorId)
```

Комментарий исходника

```
\brief Get the hardware device's vendor identifier.

\param[in] device The OrtHardwareDevice instance to query.
\return The hardware device vendor identifier.

\since Version 1.22.
```

<a id="sym-533662"></a>

## OrtApi::uint32_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5557 · prototype

```
OrtApi::uint32_t(ORT_API_CALL * HardwareDevice_DeviceId)
```

Комментарий исходника

```
\brief Get the hardware device's unique identifier.

\param[in] device The OrtHardwareDevice instance to query.
\return The device id.

\note This is not a unique identifier. It identifies the hardware type when combined with vendor id.
\since Version 1.22.
```

<a id="sym-533663"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5633 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorSizeInBytes,_In_ const OrtValue * ort_value,_Out_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Compute total size in bytes of the tensor data contained in an OrtValue.

Returns the total number of bytes used to store the tensor data. For numeric tensors,
this is sizeof(element_type) * total_element_count. OrtValues that are not tensors or
that are tensors that contain strings will cause an error to be returned.

\param[in] ort_value OrtValue instance containing a tensor
\param[out] size The total size of the tensor data in bytes

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533664"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5649 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorGetStats,_In_ const OrtAllocator * ort_allocator,_Outptr_ OrtKeyValuePairs ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::GetStats function

Return a pointer to the OrtKeyValuePairs structure that contains the statistics of the allocator
and the user should call OrtApi::ReleaseKeyValuePairs.

NOTE: If the allocator does not implement this function, the OrtKeyValuePairs instance will be empty.

\param[in] ort_allocator The allocator to get stats from
\param[out] out A pointer to the OrtKeyValuePairs instance that contains the stats

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533665"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5671 · prototype

```
OrtApi::ORT_API2_STATUS(CreateMemoryInfo_V2,_In_ const char * name,_In_ enum OrtMemoryInfoDeviceType device_type,_In_ uint32_t vendor_id,_In_ int32_t device_id,_In_ enum OrtDeviceMemoryType mem_type,_In_ size_t alignment,enum OrtAllocatorType allocator_type,_Outptr_ OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtMemoryInfo

\param[in] name Arbitrary name.
\param[in] device_type Device type.
\param[in] vendor_id PCI Vendor ID. Use 0 for a generic allocator (e.g. WebGPU).
\param[in] device_id Device ID if there are multiple devices of the same type. e.g. 2 GPU devices.
\param[in] mem_type Memory type. Use OrtDeviceMemoryType_DEFAULT for device memory, and
                    OrtDeviceMemoryType_HOST_ACCESSIBLE (if applicable) for memory used to transfer between the
                    device and the CPU. Use the device_type and device_id of the GPU/NPU that the memory is also
                    accessible to.
\param[in] alignment Alignment of the memory if required. Pass 0 for default alignment.
\param[in] allocator_type Allocator type. If OrtAllocatorType::OrtArenaAllocator, the ORT arena will be used.
                          Caveat: Support for OrtArenaAllocator is currently limited to usage of internal ORT
                          allocators via CreateAllocator/CreateAndRegisterAllocator/CreateAndRegisterAllocatorV2.
\param[out] out Newly created ::OrtMemoryInfo. Must be freed with OrtApi::ReleaseMemoryInfo

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533666"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5683 · prototype

```
OrtApi::ORT_API_T(OrtDeviceMemoryType,MemoryInfoGetDeviceMemType,_In_ const OrtMemoryInfo * ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the device memory type from ::OrtMemoryInfo

\param[in] ptr The OrtMemoryInfo instance to query.
\return The device memory type.

\since Version 1.23
```

<a id="sym-533667"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5692 · prototype

```
OrtApi::ORT_API_T(uint32_t,MemoryInfoGetVendorId,_In_ const OrtMemoryInfo * ptr)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the vendor id from ::OrtMemoryInfo

\param[in] ptr The OrtMemoryInfo instance to query.
\return The vendor id.

\since Version 1.23
```

<a id="sym-533668"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5707 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_GetValueProducer,_In_ const OrtValueInfo * value_info,_Outptr_ const OrtNode ** producer_node,_Out_opt_ size_t * producer_output_index)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the OrtNode that produces the value represented by the given OrtValueInfo.
Optionally returns the associated output index.

\param[in] value_info The OrtValueInfo instance.
\param[out] producer_node Output parameter set to the OrtNode that produces the OrtValueInfo.
\param[out] producer_output_index Optional output parameter set to the OrtNode instance's output index
                                  that produces the value. Ignored if set to NULL.
\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.23.
```

<a id="sym-533669"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5725 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_GetValueNumConsumers,_In_ const OrtValueInfo * value_info,_Out_ size_t * num_consumers)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the number of consumers of a value as a node input.

Only nodes are considered "consumers" by this function. To check if an OrtValueInfo is a graph output,
call ValueInfo_IsGraphOutput().

A single OrtNode may use a single value for more than one input (e.g., Mul(x, x)), so the returned
`num_consumers` may be larger than the number of unique OrtNode instances that consume the value.

\param[in] value_info The OrtValueInfo instance.
\param[out] num_consumers Output parameter set to the number of consumers of the value.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533670"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5753 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_GetValueConsumers,_In_ const OrtValueInfo * value_info,_Out_writes_all_ (num_consumers)const OrtNode ** nodes,_Out_writes_all_ (num_consumers)int64_t * input_indices,_In_ size_t num_consumers)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns information (OrtNode and input index) for all consumer nodes that use the value as an input.

Only nodes are considered "consumers" by this function.

Caller provides 2 pre-allocated arrays that will be filled with the OrtNode and input index values.
Use ValueInfo_GetValueNumConsumers() to get the number of consumers of the value.

An OrtNode instance may appear multiple times if it uses the given value more than once.
Example: For a node MulNode(x, x) that consumes the value 'x' twice, the following is returned:
  - nodes: [MulNode, MulNode]
  - input_indices: [0, 1]

\param[in] value_info The OrtValueInfo instance.
\param[out] nodes Pre-allocated array of size `num_consumers` that is filled with OrtNode instances.
\param[out] input_indices Pre-allocated array of `num_consumers` elements that is filled
                          with input indices. Index is set to -1 for an "implicit" input to a consumer node
                          that contains a subgraph (e.g., If, Loop) with nodes that use the value internally.
\param[in] num_consumers The size of the `consumer_nodes` and `consumer_input_indices` arrays.
                         Typical usage sets this to the value of ValueInfo_GetValueNumConsumers().
                         An error status is returned if `num_consumers` is less than the number of actual
                         consumers.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533671"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5777 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_GetInitializerValue,_In_ const OrtValueInfo * value_info,_Outptr_ const OrtValue ** initializer_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the underlying initializer value, as an OrtValue, from the given OrtValueInfo.

Sets the output parameter to NULL if the given OrtValueInfo does not represent an initializer.
Does not return an error status in this case.

Supports initializers defined in an outer scope (i.e., a parent graph).

Supports initializers stored in an external file. For external initializers, ORT memory maps
the initializer data on the first call to this function. If caller needs custom memory mapping,
use ValueInfo_GetExternalInitializerInfo to get the location of the initializer data.

\param[in] value_info The OrtValueInfo instance.
\param[out] initializer_value Output parameter set to the initializer value or NULL. Do not cache the OrtValue
                              as it is released when the owning OrtGraph is released.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533672"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5795 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_GetExternalInitializerInfo,_In_ const OrtValueInfo * value_info,_Outptr_result_maybenull_ OrtExternalInitializerInfo ** info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get information about an external initializer (e.g., filepath, file offset, byte size).

Sets the output parameter `info` to NULL if the given OrtValueInfo does not represent an initializer
with external data. In this case, a NULL status (non-error) is returned.

\param[in] value_info The OrtValueInfo instance.
\param[out] info Output parameter set to an OrtExternalInitializerInfo instance that can be used to query
                 file path, file offset, etc. ORT sets this to NULL if the OrtValueInfo does not represent
                 an external initializer.
                 Must release with ReleaseExternalInitializerInfo.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533673"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5812 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_IsRequiredGraphInput,_In_ const OrtValueInfo * value_info,_Out_ bool * is_required_graph_input)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a boolean indicating if the given value is a required graph input.

For ONNX IR version < 4, all graph inputs without a matching initializer are required.

For ONNX IR version >=4, a graph input with a matching initializer is an optional graph input
with the initializer serving as the default value.

\param[in] value_info The OrtValueInfo instance representing the graph value.
\param[out] is_required_graph_input Output parameter set to true if the graph value is a required graph input.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533674"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5828 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_IsOptionalGraphInput,_In_ const OrtValueInfo * value_info,_Out_ bool * is_optional_graph_input)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a boolean indicating if the given value is an optional graph input.

Optional graph inputs were introduced in ONNX IR version 4. For ONNX IR version >=4, a graph input with a
matching initializer is an optional graph input with the initializer serving as the default value.
The matching initializer is also known as a non-constant initializer.

\param[in] value_info The OrtValueInfo instance representing the graph value.
\param[out] is_optional_graph_input Output parameter set to true if the graph value is an optional graph input.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533675"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5840 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_IsGraphOutput,_In_ const OrtValueInfo * value_info,_Out_ bool * is_graph_output)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a boolean indicating if the given value is a graph output.

\param[in] value_info The OrtValueInfo instance representing the graph value.
\param[out] is_graph_output Output parameter set to true if the graph value is a graph output.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533676"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5856 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_IsConstantInitializer,_In_ const OrtValueInfo * value_info,_Out_ bool * is_constant_initializer)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a boolean indicating if the given value is a constant initializer.

For ONNX IR version < 4, all initializers are constant.

For ONNX IR version >=4, an initializer that serves as the default value for a matching graph input is not a
constant initializer.

\param[in] value_info The OrtValueInfo instance representing the graph value.
\param[out] is_constant_initializer Output parameter set to true if the graph value is a constant initializer.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533677"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5872 · prototype

```
OrtApi::ORT_API2_STATUS(ValueInfo_IsFromOuterScope,_In_ const OrtValueInfo * value_info,_Out_ bool * is_from_outer_scope)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a boolean indicating if the given value is defined in an outer scope.

Certain operator types (e.g., If and Loop) contain nested subgraphs. This function enables
determining whether a value is defined in a parent node's graph.

\param[in] value_info The OrtValueInfo instance representing the graph value.
\param[out] is_from_outer_scope Output parameter set to true if the value is defined in an outer
                                scope (i.e., a parent graph).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533678"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5889 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetName,_In_ const OrtGraph * graph,_Outptr_ const char ** graph_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a graph's name.

\param[in] graph The OrtGraph instance.
\param[out] graph_name Output parameter set to the graph's name.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533679"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5904 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetModelPath,_In_ const OrtGraph * graph,_Outptr_ const ORTCHAR_T ** model_path)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the filepath to the model from which an OrtGraph is constructed.

\note The model's filepath is empty if the filepath is unknown, such as when the model is loaded from bytes
via CreateSessionFromArray.

\param[in] graph The OrtGraph instance.
\param[out] model_path Output parameter set to the model's null-terminated filepath.
                       Set to an empty path string if unknown.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533680"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5915 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetOnnxIRVersion,_In_ const OrtGraph * graph,_Out_ int64_t * onnx_ir_version)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the ONNX IR version.

\param[in] graph The OrtGraph instance.
\param[out] onnx_ir_version Output parameter set to the ONNX IR version.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533681"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5930 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetNumOperatorSets,_In_ const OrtGraph * graph,_Out_ size_t * num_operator_sets)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of operator sets that the graph's model uses.

\note An operator set is uniquely identified by the (domain, opset_version) pair. All models must have at
least one entry that specifies which entry of the ONNX operator set is used. The ONNX domain is represented by
an empty string.

\param[in] graph The OrtGraph instance.
\param[out] num_operator_sets Output parameter set to the number of operator sets that the graph's model uses.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533682"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5952 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetOperatorSets,_In_ const OrtGraph * graph,_Out_writes_ (num_operator_sets)const char ** domains,_Out_writes_ (num_operator_sets)int64_t * opset_versions,_In_ size_t num_operator_sets)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the operator sets that the graph's model uses.

\note An operator set is uniquely identified by the (domain, opset_version) pair. All models must have at
least one entry that specifies which entry of the ONNX operator set is used. The ONNX domain is represented by
an empty string.

\param[in] graph The OrtGraph instance.
\param[out] domains Pre-allocated array of `num_operator_sets` elements that is filled with
                    null-terminated domain names.
\param[out] opset_versions Pre-allocated array of `num_operator_sets` elements that is filled with
                           the opset version of the corresponding domain in the `domains` array.
\param[in] num_operator_sets The size of the `domains` and `opset_versions` arrays.
                             Typical usage sets this to the result of Graph_GetNumOperatorSets().
                             An error status is returned if `num_operator_sets` is less than the actual number
                             of operator sets.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533683"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5967 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetNumInputs,_In_ const OrtGraph * graph,_Out_ size_t * num_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of graph inputs.

\note The count includes initializers that are included in the list of graph inputs.

\param[in] graph The OrtGraph instance.
\param[out] num_inputs Output parameter set to the number of graph inputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533684"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5983 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetInputs,_In_ const OrtGraph * graph,_Out_writes_ (num_inputs)const OrtValueInfo ** inputs,_In_ size_t num_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the graph's inputs as OrtValueInfo instances.

\note The result includes initializers that are included in the list of graph inputs.

\param[in] graph The OrtGraph instance.
\param[out] inputs Pre-allocated array of `num_inputs` elements that is filled with the graph's inputs.
\param[in] num_inputs The size of the `inputs` array.
                      Typical usage sets this to the result of Graph_GetNumInputs(). An error status is
                      returned if `num_inputs` is less than the number of graph inputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533685"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 5995 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetNumOutputs,_In_ const OrtGraph * graph,_Out_ size_t * num_outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of graph outputs.

\param[in] graph The OrtGraph instance.
\param[out] num_outputs Output parameter set to the number of graph outputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533686"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6009 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetOutputs,_In_ const OrtGraph * graph,_Out_writes_ (num_outputs)const OrtValueInfo ** outputs,_In_ size_t num_outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the graph's outputs as OrtValueInfo instances.

\param[in] graph The OrtGraph instance.
\param[out] outputs Pre-allocated array of `num_outputs` elements that is filled with the graph's outputs.
\param[in] num_outputs The size of the `outputs` array.
                       Typical usage sets this to the result of Graph_GetNumOutputs(). An error status is
                       returned if `num_outputs` is less than the number of graph outputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533687"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6023 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetNumInitializers,_In_ const OrtGraph * graph,_Out_ size_t * num_initializers)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of graph initializers.

Counts constant and non-constant initializers.

\param[in] graph The OrtGraph instance.
\param[out] num_initializers Output parameter set to the number of graph initializers.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533688"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6046 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetInitializers,_In_ const OrtGraph * graph,_Out_writes_ (num_initializers)const OrtValueInfo ** initializers,_In_ size_t num_initializers)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the graph's initializers as OrtValueInfo instances.

Includes constant and non-constant initializers.

For ONNX IR version < 4, all initializers are constant.

For ONNX IR version >= 4, an initializer with a name that matches a graph input is considered a
non-constant initializer.

Call ValueInfo_GetInitializerValue to get the initializer's data.

\param[in] graph The OrtGraph instance.
\param[out] initializers Pre-allocated array of `num_outputs` elements that is filled with the initializers.
\param[in] num_initializers The size of the `initializers` array. Typical usage sets this to the
                            result of Graph_GetNumInitializers(). An error status is returned if
                           `num_initializers` is less than the number of graph initializers.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533689"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6059 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetNumNodes,_In_ const OrtGraph * graph,_Out_ size_t * num_nodes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of graph nodes.

\param[in] graph The OrtGraph instance.
\param[out] num_nodes Output parameter set to the number of graph nodes.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533690"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6076 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetNodes,_In_ const OrtGraph * graph,_Out_writes_ (num_nodes)const OrtNode ** nodes,_In_ size_t num_nodes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the graph's nodes as OrtNode instances.

The nodes are sorted using a stable topological ordering. Callers are responsible for maintaining their
own node ordering if a different order is required.

\param[in] graph The OrtGraph instance.
\param[out] nodes Pre-allocated array of `num_nodes` elements that is filled with the graph's nodes.
\param[in] num_nodes The size of the `nodes` array. Typical usage sets this to the
                     result of Graph_GetNumNodes(). An error status is returned if
                     `num_nodes` is less than the number of graph nodes.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533691"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6092 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetParentNode,_In_ const OrtGraph * graph,_Outptr_result_maybenull_ const OrtNode ** node)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the parent node for the given graph, if any exists.

Certain operator types (e.g., If and Loop) contain nested subgraphs. This function enables
access to the parent node (e.g., the If and Loop node) from a nested subgraph.

\param[in] graph The OrtGraph instance.
\param[out] node Output parameter that is set to the graph's parent node.
                 Set to NULL if a parent node does not exist (e.g., for a top-level graph).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533692"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6109 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetGraphView,_In_ const OrtGraph * src_graph,_In_ const OrtNode ** nodes,_In_ size_t num_nodes,_Outptr_ OrtGraph ** dst_graph)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns an OrtGraph that contains a subset of nodes in the source OrtGraph.

\note The lifetime of "dst_graph" is tied to that of "src_graph", as they both internally reference
the same underlying graph. "dst_graph" preserves the input order of "src_graph", and
its output order corresponds to the outputs produced by the nodes in "nodes" with the given order.

\param[in] src_graph The source OrtGraph instance.
\param[in] nodes A subset of the nodes/OrtNodes in 'graph'.
\param[in] num_nodes Number of nodes.
\param[out] dst_graph An OrtGraph created from a given set of nodes. Must be released by calling ReleaseGraph.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533693"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6129 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetId,_In_ const OrtNode * node,_Out_ size_t * node_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a node's identifier.

The node's identifier is only unique in the node's parent graph. Different nested subgraphs
(e.g., subgraphs contained by If and Loop nodes) may reuse identifiers.

\param[in] node The OrtNode instance.
\param[out] node_id Output parameter set to the node's identifier.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533694"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6140 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetName,_In_ const OrtNode * node,_Outptr_ const char ** node_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a node's name. Can be an empty string.

\param[in] node The OrtNode instance.
\param[out] node_name Output parameter set to the node's name.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533695"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6151 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetOperatorType,_In_ const OrtNode * node,_Outptr_ const char ** operator_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a node's operator type (e.g., "Conv").

\param[in] node The OrtNode instance.
\param[out] operator_type Output parameter set to the name of the node's operator type.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533696"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6162 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetDomain,_In_ const OrtNode * node,_Outptr_ const char ** domain_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a node's domain name.

\param[in] node The OrtNode instance.
\param[out] domain_name Output parameter set to the node's domain name.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533697"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6173 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetSinceVersion,_In_ const OrtNode * node,_Out_ int * since_version)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the opset version in which the given node's operator type was first defined.

\param[in] node The OrtNode instance.
\param[out] since_version The opset version in which the node's operator type was first defined.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533698"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6184 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetNumInputs,_In_ const OrtNode * node,_Out_ size_t * num_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of node inputs.

\param[in] node The OrtNode instance.
\param[out] num_inputs Output parameter set to the number of node inputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533699"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6198 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetInputs,_In_ const OrtNode * node,_Out_writes_ (num_inputs)const OrtValueInfo ** inputs,_In_ size_t num_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the node's inputs as OrtValueInfo instances.

\param[in] node The OrtNode instance.
\param[out] inputs Pre-allocated array of `num_inputs` elements that is filled with the node's inputs.
\param[in] num_inputs The size of the `inputs` array.
                      Typical usage sets this to the result of Node_GetNumInputs(). An error status is
                      returned if `num_inputs` is less than the number of node inputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533700"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6210 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetNumOutputs,_In_ const OrtNode * node,_Out_ size_t * num_outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of node outputs.

\param[in] node The OrtNode instance.
\param[out] num_outputs Output parameter set to the number of node outputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533701"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6224 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetOutputs,_In_ const OrtNode * node,_Out_writes_ (num_outputs)const OrtValueInfo ** outputs,_In_ size_t num_outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the node's outputs as OrtValueInfo instances.

\param[in] node The OrtNode instance.
\param[out] outputs Pre-allocated array of `num_outputs` elements that is filled with the node's outputs.
\param[in] num_outputs The size of the `outputs` array.
                       Typical usage sets this to the result of Node_GetNumOutputs(). An error status is
                       returned if `num_outputs` is less than the number of node outputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533702"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6240 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetNumImplicitInputs,_In_ const OrtNode * node,_Out_ size_t * num_implicit_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of node implicit inputs.

Certain operator types (e.g., If and Loop) contain nested subgraphs. The internal nodes within the nested subgraphs
may use values from the outer scope. Those "outer scope" values are considered implicit inputs to the node that
contains the subgraphs (e.g., the If or Loop node).

\param[in] node The OrtNode instance.
\param[out] num_implicit_inputs Output parameter set to the number of node implicit inputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533703"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6259 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetImplicitInputs,_In_ const OrtNode * node,_Out_writes_ (num_implicit_inputs)const OrtValueInfo ** implicit_inputs,_In_ size_t num_implicit_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the implicit inputs, as OrtValueInfo instances, that are used within the given node's subgraphs.

\note Only certain operator types (e.g., If and Loop) contain nested subgraphs.
The internal nodes within the nested subgraphs may use values from the outer scope. Those "outer scope" values
are considered implicit inputs to the node that contains the subgraphs (e.g., the If or Loop node).

\param[in] node The OrtNode instance.
\param[out] implicit_inputs Pre-allocated array of `num_implicit_inputs` elements that is filled the node's
                            implicit inputs.
\param[in] num_implicit_inputs The size of the `implicit_inputs` array. Typical usage sets this to the result
                               of Node_GetNumImplicitInputs(). An error status is returned if
                               `num_implicit_inputs` is less than the number of node implicit inputs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533704"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6272 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetNumAttributes,_In_ const OrtNode * node,_Out_ size_t * num_attributes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of node attributes.

\param[in] node The OrtNode instance.
\param[out] num_attributes Output parameter set to the number of node attributes.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533705"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6291 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetAttributes,_In_ const OrtNode * node,_Out_writes_ (num_attributes)const OrtOpAttr ** attributes,_In_ size_t num_attributes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a node's attributes as OrtOpAttr instances.

\param[in] node The OrtNode instance.
\param[out] attributes Pre-allocated array of `num_attributes` elements that is filled with the node's attributes.
\param[in] num_attributes The size of the `num_attributes` array.
                          Typical usage sets this to the result of Node_GetNumAttributes(). An error status is
                          returned if `num_attributes` is less than the number of node attributes.

\note ONNX Runtime automatically sets optional (unset) attributes to their default values if the default value
is a constant expression that does not depend on other tensor/model characteristics. Conv's 'kernel_shape'
attribute is an example of an optional attribute that does not have a constant default value. This function
does not provide any unset optional attributes without a constant default value.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533706"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6312 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetAttributeByName,_In_ const OrtNode * node,_In_ const char * attribute_name,_Outptr_result_maybenull_ const OrtOpAttr ** attribute)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Gets the OrtNode's attribute as OrtOpAttr by name.

\param[in] node The OrtNode instance.
\param[in] attribute_name The name of the attribute
\param[out] attribute Output parameter set to the OrtOpAttr instance if an attribute by the given name exists.
                      For an unset optional attribute, `attribute` is set to NULL and a non-error status is
                      returned. For an invalid attribute name, `attribute` is set to NULL and an error status with
                      code ORT_NOT_FOUND is returned.

\note ONNX Runtime automatically sets optional (unset) attributes to their default values if the default value
is a constant expression that does not depend on other tensor/model characteristics. Conv's 'kernel_shape'
attribute is an example of an optional attribute that does not have a constant default value. This function
does not provide any unset optional attributes without a constant default value.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533707"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6325 · prototype

```
OrtApi::ORT_API2_STATUS(OpAttr_GetTensorAttributeAsOrtValue,_In_ const OrtOpAttr * attribute,_Outptr_result_maybenull_ OrtValue ** attr_tensor)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the OrtNode's 'TENSOR' attribute as an OrtValue.

\param[in] attribute The OrtOpAttr instance.
\param[out] attr_tensor If successful, contains the 'TENSOR' attribute as a newly created OrtValue.
Must be freed with OrtApi::ReleaseValue.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533708"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6337 · prototype

```
OrtApi::ORT_API2_STATUS(OpAttr_GetType,_In_ const OrtOpAttr * attribute,_Out_ OrtOpAttrType * type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the attribute type as OrtOpAttrType from an OrtOpAttr.

\param[in] attribute The OrtOpAttr instance.
\param[out] type Output the attribute type as OrtOpAttrType.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533709"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6348 · prototype

```
OrtApi::ORT_API2_STATUS(OpAttr_GetName,_In_ const OrtOpAttr * attribute,_Outptr_ const char ** name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the attribute name from an OrtOpAttr.

\param[in] attribute The OrtOpAttr instance.
\param[out] name Output parameter set to the attribute's name. The name is a null-terminated string.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533710"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6361 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetNumSubgraphs,_In_ const OrtNode * node,_Out_ size_t * num_subgraphs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the number of subgraphs contained by the given node.

\note Only certain operator types (e.g., If and Loop) contain nested subgraphs.

\param[in] node The OrtNode instance.
\param[out] num_subgraphs Output parameter set to the number of node subgraphs.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533711"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6380 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetSubgraphs,_In_ const OrtNode * node,_Out_writes_ (num_subgraphs)const OrtGraph ** subgraphs,_In_ size_t num_subgraphs,_Out_writes_opt_ (num_subgraphs)const char ** attribute_names)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the subgraphs, as OrtGraph instances, contained by the given node.

\note Only certain operator types (e.g., If and Loop) contain nested subgraphs. ONNX nodes store subgraphs in
their attributes, however, this function must be used to obtain subgraphs from an OrtNode.

\param[in] node The OrtNode instance.
\param[out] subgraphs Pre-allocated array of `num_subgraphs` elements that is filled with the node's subgraphs.
\param[in] num_subgraphs The size of the `num_subgraphs` array.
                         Typical usage sets this to the result of Node_GetNumSubgraphs(). An error status is
                         returned if `num_subgraphs` is less than the number of node subgraphs.
\param[out] attribute_names Optional pre-allocated array of `num_subgraphs` elements that is filled with the
                            attribute names that correspond to the subgraphs. Ignored if set to NULL.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533712"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6399 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetGraph,_In_ const OrtNode * node,_Outptr_result_maybenull_ const OrtGraph ** graph)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the node's parent OrtGraph instance.

Can return NULL if the OrtNode was created without an owning graph.
In another case, this API may also return NULL if `node` is obtained by calling Graph_GetParentNode()
on an OrtGraph that is a subgraph of a control-flow op, and the parent graph has not been created yet,
for example during ORT's GetCapability() when processing the innermost subgraph.

\param[in] node The OrtNode instance.
\param[out] graph Output parameter set to the node's OrtGraph. Can be set to NULL
                  if the node is not currently contained by a graph.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533713"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6412 · prototype

```
OrtApi::ORT_API2_STATUS(Node_GetEpName,_In_ const OrtNode * node,_Outptr_result_maybenull_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns the execution provider name that this node is assigned to run on.
        Returns NULL if the node has not been assigned to any execution provider yet.
        For plugin execution providers, the name is the one returned by OrtEp::GetName.

\param[in] node The OrtNode instance.
\param[out] out Output execution provider type and can be NULL if node has not been assigned.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533714"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6425 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ExternalInitializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtExternalInitializerInfo instance.

\param[in] input OrtExternalInitializerInfo instance to be released.

\since Version 1.23.
```

<a id="sym-533715"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6438 · prototype

```
OrtApi::ORT_API_T(const ORTCHAR_T *,ExternalInitializerInfo_GetFilePath,_In_ const OrtExternalInitializerInfo * info)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the relative path to the file that stores the initializer's data.

\note The path is relative to the filesystem directory where the ONNX model was stored.
Caller can use Graph_GetModelPath to get the model's full path and construct the absolute path to the
external initializer file if necessary.

\param[in] info The OrtExternalInitializerInfo instance.
\return The relative path to the file that stores the initializer's data. Do NOT free this pointer.

\since Version 1.23.
```

<a id="sym-533716"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6447 · prototype

```
OrtApi::ORT_API_T(int64_t,ExternalInitializerInfo_GetFileOffset,_In_ const OrtExternalInitializerInfo * info)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the byte offset within the file where the initializer's data is stored.

\param[in] info The OrtExternalInitializerInfo instance.
\return The byte offset where the initializer's data is stored within the file.

\since Version 1.23.
```

<a id="sym-533717"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6456 · prototype

```
OrtApi::ORT_API_T(size_t,ExternalInitializerInfo_GetByteSize,_In_ const OrtExternalInitializerInfo * info)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the size in bytes of the initializer's data within the file.

\param[in] info The OrtExternalInitializerInfo instance.
\return The size in bytes of the initializer's data within the file.

\since Version 1.23.
```

<a id="sym-533718"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6477 · prototype

```
OrtApi::ORT_API_T(const char *,GetRunConfigEntry,_In_ const OrtRunOptions * options,_In_z_ const char * config_key)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get a run configuration entry.

If a run configuration entry with key `config_key` doesn't exist, `config_value` will be set to NULL.

`config_key`s are defined in onnxruntime_run_options_config_keys.h.

\param[in] options The OrtRunOptions instance.
\param[in] config_key The configuration entry key. A null-terminated string.
\return The configuration entry value. Either a null-terminated string if the entry was found. nullptr otherwise.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533719"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6491 · prototype

```
OrtApi::ORT_API_T(const OrtMemoryInfo *,EpDevice_MemoryInfo,_In_ const OrtEpDevice * ep_device,_In_ OrtDeviceMemoryType memory_type)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the OrtMemoryInfo for the device.

\param[in] ep_device The OrtEpDevice instance to query.
\param[in] memory_type The memory type to return.
\return A pointer to the OrtMemoryInfo for the device. This may be nullptr if not set.
        If memory_type is OrtDeviceMemoryType_DEFAULT and nullptr is returned the EP uses CPU memory.

\since Version 1.23
```

<a id="sym-533720"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6517 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSharedAllocator,_In_ OrtEnv * env,_In_ const OrtEpDevice * ep_device,_In_ OrtDeviceMemoryType mem_type,_In_ OrtAllocatorType allocator_type,_In_opt_ const OrtKeyValuePairs * allocator_options,_Outptr_opt_ OrtAllocator ** allocator)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create/replace a shared allocator for the OrtEpDevice in the OrtEnv.

OrtEpDevice maps to the EP factory, and the factory provides the allocator implementation.

Both OrtDeviceMemoryType_DEFAULT and OrtDeviceMemoryType_HOST_ACCESSIBLE are optional for an EP to provide.
It is EP implementation dependent as to what is available.

If a shared allocator already exists for the OrtEpDevice and OrtDeviceMemoryType, it is replaced. This allows
changing the shared allocator configuration from the default. e.g. adding an arena.

\param[in] env The OrtEnv instance to create the shared allocator in.
\param[in] ep_device The OrtEpDevice instance to create the shared allocator for.
\param[in] mem_type The memory type to use for the shared allocator.
\param[in] allocator_type The type of allocator to create. Only OrtDeviceAllocator is valid currently.
\param[in] allocator_options Optional key-value pairs to configure the allocator. If arena based, see
                             include/onnxruntime/core/framework/allocator.h for the keys and values that can be
                             used.
\param[out] allocator A pointer to the created shared allocator. Owned by the OrtEnv instance.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533721"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6540 · prototype

```
OrtApi::ORT_API2_STATUS(GetSharedAllocator,_In_ OrtEnv * env,_In_ const OrtMemoryInfo * mem_info,_Outptr_result_maybenull_ OrtAllocator ** allocator)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a shared allocator from the OrtEnv.

By default there is a shared allocator created for all OrtEpDevice instances, so if you get the OrtMemoryInfo
from the OrtEpDevice using EpDevice_MemoryInfo a shared allocator is guaranteed to exist.

This will also match and return custom allocators added with RegisterAllocator.

It is not an error to not find a matching allocator.

\param[in] env The OrtEnv instance to get the shared allocator from.
\param[in] mem_info The OrtMemoryInfo instance to get the shared allocator for.
\param[out] allocator A pointer to the shared allocator, or nullptr if no shared allocator exists for
                      the given memory info.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533722"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6556 · prototype

```
OrtApi::ORT_API2_STATUS(ReleaseSharedAllocator,_In_ OrtEnv * env,_In_ const OrtEpDevice * ep_device,_In_ OrtDeviceMemoryType mem_type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Release a shared allocator from the OrtEnv for the OrtEpDevice and memory type.

This will release the shared allocator for the given OrtEpDevice and memory type.
If no shared allocator exists, this is a no-op.

\param[in] env The OrtEnv instance to release the shared allocator from.
\param[in] ep_device The OrtEpDevice instance to release the shared allocator for.
\param[in] mem_type The memory type of the shared allocator to release.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533723"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6571 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorData,_In_ const OrtValue * value,_Outptr_ const void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a const pointer to the raw data inside a tensor

Used to read the internal tensor data directly.
\note The returned pointer is valid until the OrtValue is destroyed.

\param[in] value A tensor type (string tensors are not supported)
\param[out] out Filled in with a pointer to the internal storage

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533724"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6583 · prototype

```
OrtApi::ORT_API2_STATUS(GetSessionOptionsConfigEntries,_In_ const OrtSessionOptions * options,_Outptr_ OrtKeyValuePairs ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get Session configuration entries.

\param[in] options The session options.
\param[out] out A pointer to a newly created OrtKeyValuePairs instance.

 An OrtKeyValuePairs instance containing all session configuration entries.
 Note: the user should call OrtApi::ReleaseKeyValuePairs.

\since Version 1.23.
```

<a id="sym-533725"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6602 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetMemoryInfoForInputs,_In_ const OrtSession * session,_Out_writes_ (num_inputs)const OrtMemoryInfo ** inputs_memory_info,_In_ size_t num_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the OrtMemoryInfo for each input of the session.

The memory info can be used to determine where the input tensors are required.

The session must be fully initialized before calling this function as the input locations are not known until
this has occurred.

\param[in] session The OrtSession instance.
\param[out] inputs_memory_info Pre-allocated array of size `num_inputs` that will be filled with the
                               OrtMemoryInfo* value for each input.
                               The order is the same as returned by SessionGetInputName.
\param[in] num_inputs The number of inputs in the session. Must match SessionGetInputCount.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533726"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6625 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetMemoryInfoForOutputs,_In_ const OrtSession * session,_Out_writes_ (num_outputs)const OrtMemoryInfo ** outputs_memory_info,_In_ size_t num_outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the OrtMemoryInfo for each output of the session.

The memory info can be used to determine the device the output tensors are produced on.
The user can pre-allocate an OrtValue using this information or use IOBinding to keep the data on the device.
ORT will copy the output to CPU otherwise.

The session must be fully initialized before calling this function as the output locations are not known until
this has occurred.

\param[in] session The OrtSession instance.
\param[out] outputs_memory_info Pre-allocated array of size `num_outputs` that will be filled with
                                OrtMemoryInfo* values for each output.
                                The order is the same as returned by SessionGetOutputName.
\param[in] num_outputs The number of outputs in the session. Must match SessionGetOutputCount.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533727"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6653 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetEpDeviceForInputs,_In_ const OrtSession * session,_Out_writes_ (num_inputs)const OrtEpDevice ** inputs_ep_devices,_In_ size_t num_inputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the OrtEpDevice (if available) for each input of the session.

An OrtEpDevice will be available if auto EP selection is enabled by calling
SessionOptionsSetEpSelectionPolicy or SessionOptionsSetEpSelectionPolicyDelegate,
or if the OrtEpDevice was manually added to the session using SessionOptionsAppendExecutionProvider_V2.

If an OrtEpDevice is not available for the input a nullptr is returned.

The returned OrtEpDevice can be used to create an OrtSyncStream via CreateSyncStreamForEpDevice to asynchronously
provide input to the inference session Run.

The session must be fully initialized before calling this function as the assigned EPs are not known until
this has occurred.

\param[in] session The OrtSession instance.
\param[out] inputs_ep_devices Pre-allocated array of size `num_inputs` that will be filled with
                              OrtEpDevice* values for each input.
                              The order is the same as returned by SessionGetInputName.
\param[in] num_inputs The number of inputs in the session. Must match SessionGetInputCount.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533728"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6672 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSyncStreamForEpDevice,_In_ const OrtEpDevice * ep_device,_In_opt_ const OrtKeyValuePairs * stream_options,_Outptr_ OrtSyncStream ** stream)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtSyncStream for the given OrtEpDevice.

The OrtSyncStream can be used to enable asynchronous operations.
e.g. async usage of CopyTensors to provide input to an OrtSession Run call.

An error code of ORT_NOT_IMPLEMENTED will be returned if the EP does not support OrtSyncStream.

\param[in] ep_device The OrtEpDevice instance to create the sync stream for.
\param[in] stream_options Options for OrtSyncStream creation. May be nullptr.
\param[out] stream Output parameter set to the created OrtSyncStream instance.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533729"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6686 · prototype

```
OrtApi::ORT_API_T(void *,SyncStream_GetHandle,_In_ OrtSyncStream * stream)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Get the native handle of the sync stream.

This returns the native handle for the stream. e.g. cudaStream_t for CUDA streams.

\param[in] stream The OrtSyncStream instance to get the handle from.

\returns The native handle of the stream.

\since Version 1.23
```

<a id="sym-533730"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6688 · prototype

```
OrtApi::ORT_CLASS_RELEASE(SyncStream)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-533731"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6714 · prototype

```
OrtApi::ORT_API2_STATUS(CopyTensors,_In_ const OrtEnv * env,_In_reads_ (num_tensors)const OrtValue * const * src_tensors,_In_reads_ (num_tensors)OrtValue * const * dst_tensors,_In_opt_ OrtSyncStream * stream,_In_ size_t num_tensors)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Copy OrtValue instances containing Tensors between devices.

The overall copy must be between a single source device and a single destination device. i.e.
  - all src_tensors must have matching OrtMemoryInfo,
  - all dst_tensors must have matching OrtMemoryInfo.

OrtValue instances can be created by:
  - Use GetSharedAllocator to get the shared allocator for the OrtMemoryInfo if you need to allocate memory
    on the device.
  - Use CreateTensorAsOrtValue, CreateTensorWithDataAsOrtValue or CreateTensorWithDataAndDeleterAsOrtValue
    to create an OrtValue containing a tensor depending on whether you have existing data or not, and whether
    you want ORT to free the existing data once it is done with the OrtValue.

\param[in] env The OrtEnv instance to use. The data transfer implementation is provided by an execution provider
               that is registered in this OrtEnv.
\param[in] src_tensors Array of OrtValue instances containing the source tensors to copy.
\param[in] dst_tensors Array of OrtValue instances to copy the source tensors to.
\param[in] stream Optional OrtSyncStream that can be used to perform the copy asynchronously. May be nullptr.
\param[in] num_tensors The number of tensors to copy. The size of `src_tensors` and `dst_tensors` must match.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23
```

<a id="sym-533732"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6729 · prototype

```
OrtApi::ORT_API2_STATUS(Graph_GetModelMetadata,_In_ const OrtGraph * graph,_Outptr_ OrtModelMetadata ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::OrtModelMetadata from an ::OrtGraph

\param[in] graph The OrtGraph instance.
\param[out] out Newly created ::OrtModelMetadata. Must be freed using OrtApi::ReleaseModelMetadata.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533733"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6743 · prototype

```
OrtApi::ORT_API2_STATUS(GetModelCompatibilityForEpDevices,_In_reads_ (num_ep_devices)const OrtEpDevice * const * ep_devices,_In_ size_t num_ep_devices,_In_ const char * compatibility_info,_Out_ OrtCompiledModelCompatibility * out_status)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Validate a compiled model's compatibility information for one or more EP devices.

\param[in] ep_devices The EP devices to validate against (e.g., from GetEpDevices).
                       All devices must belong to the same execution provider.
\param[in] num_ep_devices The number of EP devices provided.
\param[in] compatibility_info The compatibility info string produced when the model was compiled.
\param[out] out_status The resulting compatibility status for the EP devices.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533734"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6764 · prototype

```
OrtApi::ORT_API2_STATUS(CreateExternalInitializerInfo,_In_ const ORTCHAR_T * filepath,_In_ int64_t file_offset,_In_ size_t byte_size,_Outptr_ OrtExternalInitializerInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates an OrtExternalInitializerInfo instance.

\param[in] filepath The relative path to the file that stores the initializer's data. ORT copies this path string.
\param[in] file_offset The byte offset where the initializer's data is stored within the file.
\param[in] byte_size The size in bytes of the initializer's data within the file.
\param[out] out Output parameter set to the new OrtExternalInitializerInfo instance.
                Must be released by calling ReleaseExternalInitializerInfo().

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533735"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6774 · prototype

```
OrtApi::ORT_API_T(bool,TensorTypeAndShape_HasShape,_In_ const OrtTensorTypeAndShapeInfo * info)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Fetch whether the tensor has shape information.
\param[in] info The OrtTensorTypeAndShapeInfo instance.
\return true if the tensor has shape information, false otherwise.

\since Version 1.24
```

<a id="sym-533736"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6791 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetConfigEntries,_In_ const OrtKernelInfo * info,_Outptr_ OrtKeyValuePairs ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get all config entries from ::OrtKernelInfo.

Gets all configuration entries from the ::OrtKernelInfo object as key-value pairs.
Config entries are set on the ::OrtSessionOptions and are accessible in custom operator kernels.

Used in the CreateKernel callback of an OrtCustomOp to access all session configuration entries
during kernel construction.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] out A pointer to a newly created OrtKeyValuePairs instance containing all config entries.
                Note: the user should call OrtApi::ReleaseKeyValuePairs.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-533737"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6814 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOperatorDomain,_In_ const OrtKernelInfo * info,_Out_opt_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the graph node's operator domain from ::OrtKernelInfo.

If `out` is nullptr, the value of `size` is set to the size of the operator domain
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the string's size and `out` is not nullptr,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status with error code ORT_INVALID_ARGUMENT is returned.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the
                operator domain.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-533738"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6838 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOperatorType,_In_ const OrtKernelInfo * info,_Out_opt_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the graph node's operator type from ::OrtKernelInfo.

If `out` is nullptr, the value of `size` is set to the size of the operator type
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the string's size and `out` is not nullptr,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status with error code ORT_INVALID_ARGUMENT is returned.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the
                operator type.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-533739"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6849 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOperatorSinceVersion,_In_ const OrtKernelInfo * info,_Out_ int * since_version)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the opset version in which the given node's operator type was first defined from ::OrtKernelInfo.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] since_version The opset version in which the node's operator type was first defined.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.24
```

<a id="sym-533740"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6885 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetEpDeviceForOutputs,_In_ const OrtSession * session,_Out_writes_ (num_outputs)const OrtEpDevice ** outputs_ep_devices,_In_ size_t num_outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the EP device assigned to each session output.

Returns the OrtEpDevice assigned to each output of the session after graph partitioning.
This allows validation that outputs are placed on the expected device for external resource sharing.

The EP device for each output is determined by which execution provider will produce that output
during inferencing. This information is useful for:
- Validating that outputs will be placed on the expected device for external resource sharing
- Deciding whether to use external memory handles for outputs

\param[in] session The OrtSession instance to query.
\param[out] outputs_ep_devices An array to be filled with the EP device for each output.
                               The array must be allocated by the caller with space for
                               OrtEpDevice* values for each output.
                               The order is the same as returned by SessionGetOutputName.
\param[in] num_outputs The number of outputs in the session. Must match SessionGetOutputCount.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24
```

<a id="sym-533741"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6900 · prototype

```
OrtApi::ORT_API2_STATUS(GetNumHardwareDevices,_In_ const OrtEnv * env,_Out_ size_t * num_devices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the number of available hardware devices.

Returns the count of hardware devices discovered on the system.
Use this to allocate an array before calling GetHardwareDevices().

\param[in] env The OrtEnv instance where device discovery results are stored.
\param[out] num_devices The number of OrtHardwareDevice instances available.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533742"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6921 · prototype

```
OrtApi::ORT_API2_STATUS(GetHardwareDevices,_In_ const OrtEnv * env,_Out_writes_ (num_devices)const OrtHardwareDevice ** devices,_In_ size_t num_devices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the list of available hardware devices.

Enumerates hardware devices available on the system.
Populates a user-provided array with pointers to OrtHardwareDevice instances. The caller is responsible
for allocating the array with sufficient space (use GetNumHardwareDevices() to get the count).

The returned pointers reference internal ORT data structures that are discovered once at process
startup and remain valid for the lifetime of the OrtEnv. The caller does not need to release these
pointers, but should not use them after calling ReleaseEnv().

\param[in] env The OrtEnv instance where device discovery results are stored.
\param[out] devices User-allocated array to receive pointers to OrtHardwareDevice instances.
                    The array must have space for at least num_devices elements.
\param[in] num_devices The size of the user-allocated devices array.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533743"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6946 · prototype

```
OrtApi::ORT_API2_STATUS(GetHardwareDeviceEpIncompatibilityDetails,_In_ const OrtEnv * env,_In_ const char * ep_name,_In_ const OrtHardwareDevice * hw,_Outptr_ OrtDeviceEpIncompatibilityDetails ** details)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Check for known incompatibility issues between hardware device and a specific execution provider.

This function checks for known incompatibility issues between the specified hardware device
and a specific execution provider.
If returned incompatibility details have non-zero reasons, it indicates the device is not compatible.
However, if returned detail have reason == 0, it doesn't guarantee 100% compatibility for all models,
as models may have specific requirements.

Note: This method should only be called when the OrtEnv has been initialized with execution
providers (after RegisterExecutionProviderLibrary is called).

\param[in] env The OrtEnv instance with registered execution providers.
\param[in] ep_name The name of the execution provider to check. Required and cannot be null or empty.
\param[in] hw The hardware device to check for incompatibility.
\param[out] details Compatibility details including reasons for incompatibility if any.
                    Must be freed with OrtApi::ReleaseDeviceEpIncompatibilityDetails.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533744"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6964 · prototype

```
OrtApi::ORT_API2_STATUS(DeviceEpIncompatibilityDetails_GetReasonsBitmask,_In_ const OrtDeviceEpIncompatibilityDetails * details,_Out_ uint32_t * reasons_bitmask)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the incompatibility reasons bitmask from OrtDeviceEpIncompatibilityDetails.

\param[in] details The OrtDeviceEpIncompatibilityDetails instance to query.
\param[out] reasons_bitmask Pointer to store the bitmask of incompatibility reasons.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533745"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6978 · prototype

```
OrtApi::ORT_API2_STATUS(DeviceEpIncompatibilityDetails_GetNotes,_In_ const OrtDeviceEpIncompatibilityDetails * details,_Outptr_result_maybenull_ const char ** notes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the notes from OrtDeviceEpIncompatibilityDetails.

\param[in] details The OrtDeviceEpIncompatibilityDetails instance to query.
\param[out] notes Pointer to the notes string. May be nullptr if no notes are available.
                  The returned string is owned by the details object and should not be freed.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533746"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 6994 · prototype

```
OrtApi::ORT_API2_STATUS(DeviceEpIncompatibilityDetails_GetErrorCode,_In_ const OrtDeviceEpIncompatibilityDetails * details,_Out_ int32_t * error_code)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the execution provider error code from OrtDeviceEpIncompatibilityDetails.

This allows Independent Hardware Vendors (IHVs) to define their own error codes
to provide additional details about device incompatibility.

\param[in] details The OrtDeviceEpIncompatibilityDetails instance to query.
\param[out] error_code Pointer to store the EP-specific error code. A value of 0 indicates no error code was set.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533747"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7002 · prototype

```
OrtApi::ORT_CLASS_RELEASE(DeviceEpIncompatibilityDetails)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtDeviceEpIncompatibilityDetails instance.

\since Version 1.24.
```

<a id="sym-533748"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7040 · prototype

```
OrtApi::ORT_API2_STATUS(GetCompatibilityInfoFromModel,_In_ const ORTCHAR_T * model_path,_In_ const char * ep_type,_Inout_ OrtAllocator * allocator,_Outptr_result_maybenull_ char ** compatibility_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Extract EP compatibility info from a precompiled model file.

Parses the model file to extract the compatibility info string for a specific execution provider
from the model's metadata properties. This is only applicable to models that have been precompiled
for an EP (e.g., via OrtCompileApi). Standard ONNX models do not contain this information.

The compatibility info string must be valid UTF-8 without embedded NUL characters.

\note This API performs standalone model parsing, separate from session creation. This means
the protobuf parsing cost is incurred here and again during session creation. It is intended
for scenarios where applications need to check compatibility before deciding whether to proceed
with session creation, such as providing early user feedback.

\note This operation parses the full ONNX ModelProto from disk. For very large models, consider
using GetCompatibilityInfoFromModelBytes with a pre-loaded buffer if the model is already in memory.

The compatibility info can then be passed to GetModelCompatibilityForEpDevices to check if a
precompiled model is compatible with the current system.

\param[in] model_path Path to the ONNX model file.
\param[in] ep_type The execution provider type string. Must be non-empty.
                   Use OrtApi::EpDevice_EpName to get this value from an OrtEpDevice.
\param[in] allocator Allocator to use for the output string. Use OrtApi::GetAllocatorWithDefaultOptions.
\param[out] compatibility_info Output pointer to the compatibility info string.
                               Returns nullptr if no compatibility info exists for the specified EP.
                               Caller must free with OrtApi::AllocatorFree when non-null.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533749"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7068 · prototype

```
OrtApi::ORT_API2_STATUS(GetCompatibilityInfoFromModelBytes,_In_reads_ (model_data_length)const void * model_data,_In_ size_t model_data_length,_In_ const char * ep_type,_Inout_ OrtAllocator * allocator,_Outptr_result_maybenull_ char ** compatibility_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Extract EP compatibility info from precompiled model bytes in memory.

Same as GetCompatibilityInfoFromModel but reads from a memory buffer instead of a file.
Useful when precompiled models are loaded from encrypted storage, network, or other non-file sources.

\note This API performs standalone model parsing, separate from session creation. This means
the protobuf parsing cost is incurred here and again during session creation. It is intended
for scenarios where applications need to check compatibility before deciding whether to proceed
with session creation, such as providing early user feedback.

\param[in] model_data Pointer to the model data in memory.
\param[in] model_data_length Size of the model data in bytes.
\param[in] ep_type The execution provider type string. Must be non-empty.
\param[in] allocator Allocator to use for the output string. Use OrtApi::GetAllocatorWithDefaultOptions.
\param[out] compatibility_info Output pointer to the compatibility info string.
                               Returns nullptr if no compatibility info exists for the specified EP.
                               Caller must free with OrtApi::AllocatorFree when non-null.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533750"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7089 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithOptions,_In_ const OrtEnvCreationOptions * options,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv instance with the given options.

\note Invoking this function will return the same instance of the environment as that returned by a previous call
      to another env creation function; all arguments to this function will be ignored.

\param[in] options The OrtEnvCreationOptions instance that contains creation options.
\param[out] out Output parameter set to the new OrtEnv instance. Must be freed with OrtApi::ReleaseEnv.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24
```

<a id="sym-533751"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7120 · prototype

```
OrtApi::ORT_API2_STATUS(Session_GetEpGraphAssignmentInfo,_In_ const OrtSession * session,_Outptr_ const OrtEpAssignedSubgraph * const ** ep_subgraphs,_Out_ size_t * num_ep_subgraphs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get information about the subgraphs assigned to each execution provider (EP) and the nodes within.

Each returned OrtEpAssignedSubgraph instance contains details of the subgraph/nodes assigned to an execution
provider, including the execution provider's name, and the name, domain, and operator type for every node.

For compiling execution providers, a single OrtEpAssignedSubgraph instance contains information about the
nodes that are fused and compiled within a single subgraph assigned to the execution provider.

For execution providers that use kernel registration (e.g., CPU EP), each node with a registered kernel is
contained in its own OrtEpAssignedSubgraph instance.

\note The caller must enable the collection of this information by enabling the session
      configuration entry "session.record_ep_graph_assignment_info" during session creation.
      Refer to onnxruntime_session_options_config_keys.h. Otherwise, if not enabled, this function returns a
      status with error code ORT_FAIL.

\note The information reported by this function is obtained immediately after running basic optimizations on the
      original graph if the session optimization level is set to ORT_ENABLE_BASIC or higher. If the session
      optimization level is set to ORT_DISABLE_ALL, only minimal/required optimizations are run before
      the information is collected.

\param[in] session The OrtSession instance.
\param[out] ep_subgraphs Output parameter set to the array of OrtEpAssignedSubgraph instances.
\param[out] num_ep_subgraphs Output parameter set to the number of elements in the `ep_subgraphs` array.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533752"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7134 · prototype

```
OrtApi::ORT_API2_STATUS(EpAssignedSubgraph_GetEpName,_In_ const OrtEpAssignedSubgraph * ep_subgraph,_Outptr_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the name of the execution provider to which the subgraph was assigned.

\param[in] ep_subgraph The OrtEpAssignedSubgraph instance.
\param[out] out Output parameter set to the execution provider's name as a UTF-8 null-terminated string.
                Owned by the OrtEpAssignedSubgraph instance (do not free).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533753"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7147 · prototype

```
OrtApi::ORT_API2_STATUS(EpAssignedSubgraph_GetNodes,_In_ const OrtEpAssignedSubgraph * ep_subgraph,_Outptr_ const OrtEpAssignedNode * const ** ep_nodes,_Out_ size_t * num_ep_nodes)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the nodes in a subgraph assigned to a specific execution provider.

\param[in] ep_subgraph The OrtEpAssignedSubgraph instance.
\param[out] ep_nodes Output parameter set to the array of OrtEpAssignedNode instances.
\param[out] num_ep_nodes Output parameter set to the number of OrtEpAssignedNode instance returned.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533754"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7160 · prototype

```
OrtApi::ORT_API2_STATUS(EpAssignedNode_GetName,_In_ const OrtEpAssignedNode * ep_node,_Outptr_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the name of the node assigned to an execution provider.

\param[in] ep_node The OrtEpAssignedNode instance.
\param[out] out Output parameter set to the node's name as a UTF-8 null-terminated string.
                Owned by the OrtEpAssignedNode instance (do not free).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533755"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7172 · prototype

```
OrtApi::ORT_API2_STATUS(EpAssignedNode_GetDomain,_In_ const OrtEpAssignedNode * ep_node,_Outptr_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the domain of the node assigned to an execution provider.

\param[in] ep_node The OrtEpAssignedNode instance.
\param[out] out Output parameter set to the node's domain as a UTF-8 null-terminated string.
                Owned by the OrtEpAssignedNode instance (do not free).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533756"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7184 · prototype

```
OrtApi::ORT_API2_STATUS(EpAssignedNode_GetOperatorType,_In_ const OrtEpAssignedNode * ep_node,_Outptr_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the operator type of the node assigned to an execution provider.

\param[in] ep_node The OrtEpAssignedNode instance.
\param[out] out Output parameter set to the node's operator type as a UTF-8 null-terminated string.
                Owned by the OrtEpAssignedNode instance (do not free).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533757"></a>

## OrtApi::ORT_API_T

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7197 · prototype

```
OrtApi::ORT_API_T(void,RunOptionsSetSyncStream,_Inout_ OrtRunOptions * options,_In_ OrtSyncStream * sync_stream)
```

[Одноимённые определения макроса](macros.md#macro-1614)

Комментарий исходника

```
\brief Sets OrtSyncStream for the run options

OrtSyncStream is used to synchronize the execution of the model run for the device
of the stream. It overrides the existing stream for the duration of the Run().
The stream instance must be alive for the duration of the Run() call.

\param[in] options
\param[in] sync_stream The synchronization stream. Pass nullptr to clear previous setting.

\since 1.24
```

<a id="sym-533758"></a>

## OrtApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7219 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorElementTypeAndShapeDataReference,_In_ const OrtValue * value,_Out_ ONNXTensorElementDataType * elem_type,_Outptr_result_maybenull_ const int64_t ** shape_data,_Out_ size_t * shape_data_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the element data type and shape for an OrtValue that represents a Tensor (scalar, dense, or sparse).

\note This function is an alternative to ::GetTensorTypeAndShape() that does not allocate a new array for
      the shape data. The OrtValue instance's internal shape data is returned directly.

\note Returns an error if the underlying OrtValue is not a Tensor.

\param[in] value The OrtValue instance.
\param[out] elem_type Output parameter set to the tensor element data type.
\param[out] shape_data Output parameter set to the OrtValue instance's internal shape data array.
                       For a scalar, `shape_data` is NULL and `shape_data_count` is 0.
                       Must not be released as it is owned by the OrtValue instance. This pointer becomes invalid
                       when the OrtValue is released or if the underlying shape data is updated or reallocated.
\param[out] shape_data_count Output parameter set to the number of elements in `shape_data`.
                             `shape_data_count` is 0 for a scalar.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533759"></a>

## OrtCustomOp::ONNXTensorElementDataType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7267 · prototype

```
OrtCustomOp::ONNXTensorElementDataType(ORT_API_CALL * GetInputType)
```

Комментарий исходника

```
Returns the count and types of the input & output tensors
```

<a id="sym-533760"></a>

## OrtCustomOp::size_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7268 · prototype

```
OrtCustomOp::size_t(ORT_API_CALL * GetInputTypeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-533761"></a>

## OrtCustomOp::ONNXTensorElementDataType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7269 · prototype

```
OrtCustomOp::ONNXTensorElementDataType(ORT_API_CALL * GetOutputType)
```

Реализация для этой записи пока не установлена.

<a id="sym-533762"></a>

## OrtCustomOp::size_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7270 · prototype

```
OrtCustomOp::size_t(ORT_API_CALL * GetOutputTypeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-533763"></a>

## OrtCustomOp::OrtCustomOpInputOutputCharacteristic

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7279 · prototype

```
OrtCustomOp::OrtCustomOpInputOutputCharacteristic(ORT_API_CALL * GetInputCharacteristic)
```

Комментарий исходника

```
Returns the characteristics of the input & output tensors
```

<a id="sym-533764"></a>

## OrtCustomOp::OrtCustomOpInputOutputCharacteristic

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7280 · prototype

```
OrtCustomOp::OrtCustomOpInputOutputCharacteristic(ORT_API_CALL * GetOutputCharacteristic)
```

Реализация для этой записи пока не установлена.

<a id="sym-533765"></a>

## OrtCustomOp::OrtMemType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7287 · prototype

```
OrtCustomOp::OrtMemType(ORT_API_CALL * GetInputMemoryType)
```

Комментарий исходника

```
Returns the memory type of the input tensors. This API allows the custom op
to place the inputs on specific devices. By default, it returns
OrtMemTypeDefault, which means the input is placed on the default device for
the execution provider. If the inputs need to be with different memory types,
this function can be overridden to return the specific memory types.
```

<a id="sym-533766"></a>

## OrtCustomOp::OrtStatusPtr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7308 · prototype

```
OrtCustomOp::OrtStatusPtr(ORT_API_CALL * CreateKernelV2)
```

Комментарий исходника

```
Create the kernel state which is passed to each compute call.
```

<a id="sym-533767"></a>

## OrtCustomOp::OrtStatusPtr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7313 · prototype

```
OrtCustomOp::OrtStatusPtr(ORT_API_CALL * KernelComputeV2)
```

Комментарий исходника

```
Perform the computation step.
```

<a id="sym-533768"></a>

## OrtCustomOp::OrtStatusPtr

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7315 · prototype

```
OrtCustomOp::OrtStatusPtr(ORT_API_CALL * InferOutputShapeFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-533769"></a>

## OrtCustomOp::size_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7326 · prototype

```
OrtCustomOp::size_t(ORT_API_CALL * GetMayInplace)
```

Комментарий исходника

```
Get the inplace_map that defines which output can reuse which input
Callers will provide 2 raw int* and pass in their address, this function will fill these 2 arrays
when return, output (*output_index)[i] may reuse the input (*input_index[i]).
The return value is the size of these 2 arrays.
Callers are responsible to delete these 2 arrays after use by calling OrtCustomOp::ReleaseMayInplace().
```

<a id="sym-533770"></a>

## OrtCustomOp::size_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7333 · prototype

```
OrtCustomOp::size_t(ORT_API_CALL * GetAliasMap)
```

Комментарий исходника

```
Same as GetMayInplace() and ReleaseMayInplace()
```

<a id="sym-533771"></a>

## OrtCompileApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7780 · prototype

```
OrtCompileApi::ORT_CLASS_RELEASE(ModelCompilationOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\name OrtModelCompilationOptions
@{
```

<a id="sym-533772"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7800 · prototype

```
OrtCompileApi::ORT_API2_STATUS(CreateModelCompilationOptionsFromSessionOptions,_In_ const OrtEnv * env,_In_ const OrtSessionOptions * session_options,_Outptr_ OrtModelCompilationOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Creates an OrtModelCompilationOptions object from an existing OrtSessionOptions object.

An OrtModelCompilationOptions object contains the settings used to generate a compiled ONNX model.
The OrtSessionOptions object has the execution providers with which the model will be compiled.

ReleaseOrtModelCompilationsOptions must be called to free the OrtModelCompilationOptions after calling
CompileModel.

\note By default, the GraphOptimizationLevel is set to ORT_DISABLE_ALL. Use
ModelCompilationOptions_SetGraphOptimizationLevel to enable graph optimizations.

\param[in] env OrtEnv object.
\param[in] session_options The OrtSessionOptions instance from which to create the OrtModelCompilationOptions.
\param[out] out The created OrtModelCompilationOptions instance.
\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533773"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7815 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetInputModelPath,_In_ OrtModelCompilationOptions * model_compile_options,_In_ const ORTCHAR_T * input_model_path)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the file path to the input ONNX model to compile.

The input model's location (e.g., file path or memory buffer) must be set with either
ModelCompilationOptions_SetInputModelPath or ModelCompilationOptions_SetInputModelFromBuffer.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] input_model_path Null terminated string of the path (wchar on Windows, char otherwise).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533774"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7831 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetInputModelFromBuffer,_In_ OrtModelCompilationOptions * model_compile_options,_In_ const void * input_model_data,size_t input_model_data_size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the buffer that stores the bytes of the loaded ONNX model to compile.

The input model's location (e.g., file path or memory buffer) must be set with either
ModelCompilationOptions_SetInputModelPath or ModelCompilationOptions_SetInputModelFromBuffer.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] input_model_data Buffer containing the loaded ONNX model bytes.
\param[in] input_model_data_size The number of bytes in the `input_model_data` buffer.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533775"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7853 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetOutputModelPath,_In_ OrtModelCompilationOptions * model_compile_options,_In_ const ORTCHAR_T * output_model_path)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the file path for the output ONNX model generated by CompileModel.

The output model's location (e.g., file path or memory buffer) can be set with either
ModelCompilationOptions_SetOutputModelPath or ModelCompilationOptions_SetOutputModelBuffer.

If the output model's location is not set, ONNX Runtime will generate an output file with a path based on
the input model's file path. Examples:
  /Path/my_model.onnx -> /Path/my_model_ctx.onnx
  /Path/my_model -> /Path/my_model_ctx.onnx

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] output_model_path Null terminated string of the path (wchar on Windows, char otherwise).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533776"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7871 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetOutputModelExternalInitializersFile,_In_ OrtModelCompilationOptions * model_compile_options,_In_ const ORTCHAR_T * external_initializers_file_path,size_t external_initializers_size_threshold)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Optionally sets the file that should store external initializers for the compiled ONNX model.
If not set, initializers are stored within the model.

Only initializers for nodes that were not compiled are stored in the external initializers file.
Compiled nodes contain their initializer data within the `ep_cache_context` attribute of EPContext nodes.
Refer to ModelCompilationOptions_SetEpContextEmbedMode.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] external_initializers_file_path Null terminated string of the path to the file.
\param[in] external_initializers_size_threshold Initializers larger than this threshold are stored in the file.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533777"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7897 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetOutputModelBuffer,_In_ OrtModelCompilationOptions * model_compile_options,_Inout_ OrtAllocator * allocator,_Outptr_ void ** output_model_buffer_ptr,_Out_ size_t * output_model_buffer_size_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Configures model compilation to store the output compiled ONNX model in a buffer.

The caller passes an OrtAllocator that ONNX Runtime uses to allocate memory for the buffer.

The output model's location (e.g., file path or memory buffer) can be set with either
ModelCompilationOptions_SetOutputModelPath or ModelCompilationOptions_SetOutputModelBuffer.

If the output model's location is not set, ONNX Runtime will generate an output file with a path based on
the input model's file path. Examples:
  /Path/my_model.onnx -> /Path/my_model_ctx.onnx
  /Path/my_model -> /Path/my_model_ctx.onnx

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] allocator The allocator used to allocate the buffer for the compiled model.
\param[out] output_model_buffer_ptr Pointer to the buffer that stores the compiled model.
\param[out] output_model_buffer_size_ptr Pointer set to the size of output model in bytes.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533778"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7925 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetEpContextEmbedMode,_In_ OrtModelCompilationOptions * model_compile_options,bool embed_ep_context_in_model)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enables or disables the embedding of EPContext binary data into the `ep_cache_context` attribute
of EPContext nodes. Defaults to false.

If enabled, the `ep_cache_context` attribute of EPContext nodes will store the context binary data, which may
include weights for compiled subgraphs.

If disabled, the `ep_cache_context` attribute of EPContext nodes will contain the path to the file containing the
context binary data. The path is set by the execution provider creating the EPContext node.

More details relate to EPContext design refers to:
 \htmlonly
 <a href="https://onnxruntime.ai/docs/execution-providers/EP-Context-Design.html">EPContext design document.</a>
 \endhtmlonly

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] embed_ep_context_in_model True to embed EPContext binary data into the EPContext node
                                     `ep_cache_context` attributes.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533779"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7937 · prototype

```
OrtCompileApi::ORT_API2_STATUS(CompileModel,_In_ const OrtEnv * env,_In_ const OrtModelCompilationOptions * model_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Compiles an input ONNX model with the given compilation options.

\param[in] env OrtEnv object.
\param[in] model_options The compilation options that defines compilation options for a model.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.22.
```

<a id="sym-533780"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7948 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetFlags,_In_ OrtModelCompilationOptions * model_compile_options,uint32_t flags)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets flags from OrtCompileApiFlags that represent one or more boolean options to enable.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] flags bitwise OR of flags in OrtCompileApiFlags to enable.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533781"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7964 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetEpContextBinaryInformation,_In_ OrtModelCompilationOptions * model_compile_options,_In_ const ORTCHAR_T * output_directory,_In_ const ORTCHAR_T * model_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Sets information related to EP context binary file.

EP uses this information to decide the location and context binary file name.
Used while compiling model with input and output in memory buffer

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] output_directory Null terminated string of the path (wchar on Windows, char otherwise).
\param[in] model_name Null terminated string of the model name (wchar on Windows, char otherwise).

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533782"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7978 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetGraphOptimizationLevel,_In_ OrtModelCompilationOptions * model_compile_options,_In_ GraphOptimizationLevel graph_optimization_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Set the graph optimization level.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] graph_optimization_level The graph optimization level.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533783"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 7999 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetOutputModelWriteFunc,_In_ OrtModelCompilationOptions * model_compile_options,_In_ OrtWriteBufferFunc write_func,_In_ void * state)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets a OrtWriteBufferFunc function that is called by ORT to write out the output model's serialized
ONNX bytes.

The provided write function may be called repeatedly until then entire output model has been written out. Each call
to the write function is expected to consume the entire input buffer.

The output model's destination (e.g., file path, memory buffer, or stream) can be set with any of the functions
that begin with ModelCompilationOptions_SetOutputModel____.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] write_func The OrtWriteBufferFunc function called by ORT when writing out the model.
\param[in] state Opaque state passed as the first argument to OrtWriteBufferFunc. Can be NULL.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533784"></a>

## OrtCompileApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8015 · prototype

```
OrtCompileApi::ORT_API2_STATUS(ModelCompilationOptions_SetOutputModelGetInitializerLocationFunc,_In_ OrtModelCompilationOptions * model_compile_options,_In_ OrtGetInitializerLocationFunc get_initializer_location_func,_In_ void * state)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets a OrtGetInitializerLocationFunc function that is called by ORT for every initializer in the generated
model. Allows implementer to specify whether initializers should be stored within the model or externally.

\param[in] model_compile_options The OrtModelCompilationOptions instance.
\param[in] get_initializer_location_func The OrtGetInitializerLocationFunc function called by ORT when
                                         to determine the location of the initializer.
\param[in] state Opaque state passed as the first argument to OrtGetInitializerLocationFunc. Can be NULL.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.23.
```

<a id="sym-533785"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8072 · prototype

```
OrtInteropApi::ORT_API2_STATUS(CreateExternalResourceImporterForDevice,_In_ const OrtEpDevice * ep_device,_Outptr_result_maybenull_ OrtExternalResourceImporter ** out_importer)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an external resource importer for a specific EP device.

The external resource importer is a capability object that provides methods for importing
external GPU memory and semaphores for zero-copy import with an execution provider.

This is an optional EP capability. If the EP does not support external resource import,
out_importer is set to nullptr and the function returns success (nullptr status).
This allows callers to use the simple "if (status != nullptr) handle_error()" pattern
and check out_importer separately for capability detection.

\param[in] ep_device The OrtEpDevice instance to create the importer for.
\param[out] out_importer Output parameter set to the created OrtExternalResourceImporter instance,
                         or nullptr if the EP does not support external resource import.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533786"></a>

## OrtInteropApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8082 · prototype

```
OrtInteropApi::ORT_CLASS_RELEASE(ExternalResourceImporter)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtExternalResourceImporter instance.

\param[in] input The OrtExternalResourceImporter instance to release. May be nullptr.

\since Version 1.24.
```

<a id="sym-533787"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8098 · prototype

```
OrtInteropApi::ORT_API2_STATUS(CanImportMemory,_In_ const OrtExternalResourceImporter * importer,_In_ OrtExternalMemoryHandleType handle_type,_Out_ bool * out_supported)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Check if the external resource importer can import a specific memory handle type.

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] handle_type The type of external memory handle to check.
\param[out] out_supported Set to true if the handle type is supported.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533788"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8114 · prototype

```
OrtInteropApi::ORT_API2_STATUS(ImportMemory,_In_ OrtExternalResourceImporter * importer,_In_ const OrtExternalMemoryDescriptor * desc,_Outptr_ OrtExternalMemoryHandle ** out_handle)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Import external memory into the execution provider.

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] desc Descriptor containing the external memory handle and properties.
\param[out] out_handle Output parameter set to the created OrtExternalMemoryHandle.
                       The caller owns the returned handle and must call ReleaseExternalMemoryHandle to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533789"></a>

## OrtInteropApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8125 · prototype

```
OrtInteropApi::ORT_CLASS_RELEASE(ExternalMemoryHandle)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtExternalMemoryHandle instance.

\param[in] input The OrtExternalMemoryHandle instance to release. May be nullptr.

\since Version 1.24.
```

<a id="sym-533790"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8142 · prototype

```
OrtInteropApi::ORT_API2_STATUS(CreateTensorFromMemory,_In_ OrtExternalResourceImporter * importer,_In_ const OrtExternalMemoryHandle * mem_handle,_In_ const OrtExternalTensorDescriptor * tensor_desc,_Outptr_ OrtValue ** out_tensor)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a tensor backed by imported external memory.

The created tensor is a view over the imported memory and does not copy data.
The OrtExternalMemoryHandle must remain valid for the lifetime of the tensor.

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] mem_handle The imported external memory handle.
\param[in] tensor_desc Descriptor specifying tensor element type, shape, and optional offset.
\param[out] out_tensor Output parameter set to the created OrtValue containing the tensor.
                       The caller owns the returned tensor and must call ReleaseValue to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533791"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8162 · prototype

```
OrtInteropApi::ORT_API2_STATUS(CanImportSemaphore,_In_ const OrtExternalResourceImporter * importer,_In_ OrtExternalSemaphoreType type,_Out_ bool * out_supported)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Check if the external resource importer can import a specific semaphore type.

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] type The type of external semaphore to check.
\param[out] out_supported Set to true if the semaphore type is supported.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533792"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8180 · prototype

```
OrtInteropApi::ORT_API2_STATUS(ImportSemaphore,_In_ OrtExternalResourceImporter * importer,_In_ const OrtExternalSemaphoreDescriptor * desc,_Outptr_ OrtExternalSemaphoreHandle ** out_handle)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Import an external semaphore into the execution provider.

The returned OrtExternalSemaphoreHandle can be used with WaitSemaphore and an OrtSyncStream
to synchronize execution with external operations.

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] desc Descriptor containing the external semaphore handle and type.
\param[out] out_handle Output parameter set to the created OrtExternalSemaphoreHandle.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533793"></a>

## OrtInteropApi::ORT_CLASS_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8191 · prototype

```
OrtInteropApi::ORT_CLASS_RELEASE(ExternalSemaphoreHandle)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an OrtExternalSemaphoreHandle instance.

\param[in] input The OrtExternalSemaphoreHandle instance to release. May be nullptr.

\since Version 1.24.
```

<a id="sym-533794"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8208 · prototype

```
OrtInteropApi::ORT_API2_STATUS(WaitSemaphore,_In_ OrtExternalResourceImporter * importer,_In_ OrtExternalSemaphoreHandle * semaphore_handle,_In_ OrtSyncStream * stream,_In_ uint64_t value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Wait on an external semaphore on the EP's stream.

Inserts a wait operation into the EP's stream that blocks until the semaphore
reaches the specified value. This is used to synchronize with external GPU work
(e.g., D3D12 timeline fence).

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] semaphore_handle The imported external semaphore.
\param[in] stream The OrtSyncStream to wait on.
\param[in] value The fence/semaphore value to wait for.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533795"></a>

## OrtInteropApi::ORT_API2_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8229 · prototype

```
OrtInteropApi::ORT_API2_STATUS(SignalSemaphore,_In_ OrtExternalResourceImporter * importer,_In_ OrtExternalSemaphoreHandle * semaphore_handle,_In_ OrtSyncStream * stream,_In_ uint64_t value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Signal an external semaphore from the EP's stream.

Inserts a signal operation into the EP's stream that sets the semaphore
to the specified value when reached. This is used to notify external GPU work
(e.g., D3D12 timeline fence) that ORT inference is complete.

\param[in] importer The OrtExternalResourceImporter instance.
\param[in] semaphore_handle The imported external semaphore.
\param[in] stream The OrtSyncStream to signal from.
\param[in] value The fence/semaphore value to signal.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.24.
```

<a id="sym-533796"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8244 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_CUDA,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the CUDA provider to the session, please use SessionOptionsAppendExecutionProvider_CUDA above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with CUDA support and the CUDA provider shared library exists

\param device_id CUDA device id, starts from zero.
```

<a id="sym-533797"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8254 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_ROCM,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the ROCm provider to the session, please use
SessionOptionsAppendExecutionProvider_ROCM above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with
HIP support and the ROCm provider shared library exists

\param device_id HIP device id, starts from zero.
```

<a id="sym-533798"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8264 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_MIGraphX,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the MIGraphX provider to the session, please use
SessionOptionsAppendExecutionProvider_MIGraphX above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with
HIP support and the MIGraphX provider shared library exists

\param device_id HIP device id, starts from zero.
```

<a id="sym-533799"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8274 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_Dnnl,_In_ OrtSessionOptions * options,int use_arena)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the oneDNN provider to the session, please use
SessionOptionsAppendExecutionProvider_oneDNN above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with
oneDNN support and the oneDNN provider shared library exists

\param use_arena zero: false. non-zero: true.
```

<a id="sym-533800"></a>

## ORT_API_STATUS

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_c_api.h, строка 8282 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_Tensorrt,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the TensorRT provider to the session, please use SessionOptionsAppendExecutionProvider_TensorRT_V2 above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with TensorRT support and the TensorRT provider shared library exists

\param device_id CUDA device id, starts from zero.
```

<a id="sym-533801"></a>

## Ort::Exception::Exception

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 55 · function

```
Ort::Exception::Exception(const std::string & string,OrtErrorCode code)
```

AST · строки 55–55

```
55 Инициализирует — : message_{string}, code_{code}
55 Пустое тело функции.
```

<a id="sym-533802"></a>

## Ort::Exception::Exception

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 56 · function

```
Ort::Exception::Exception(std::string && string,OrtErrorCode code)
```

AST · строки 56–56

```
56 Инициализирует — : message_{std::move(string)}, code_{code}
56 Пустое тело функции.
```

<a id="sym-533803"></a>

## Ort::Exception::GetOrtErrorCode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 58 · function

```
OrtErrorCode Ort::Exception::GetOrtErrorCode() const
```

AST · строки 58–58

```
58 Возвращает code_
```

<a id="sym-533804"></a>

## Ort::Exception::what

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 59 · function

```
const char * Ort::Exception::what() const
```

Возвращает результат message_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает message_.c_str()
```

<a id="sym-533805"></a>

## Ort::InitApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 91 · prototype

```
void Ort::InitApi()
```

[Разбор связанной реализации](symbols-0534.md#sym-533810)

Комментарий исходника

```
If the macro ORT_API_MANUAL_INIT is defined, no static initialization
will be performed. Instead, users must call InitApi() before using the
ORT C++ APIs..

InitApi() sets the global API object using the default initialization
logic. Users call this to initialize the ORT C++ APIs at a time that
makes sense in their program.
```

<a id="sym-533806"></a>

## Ort::InitApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 108 · prototype

```
void Ort::InitApi(const OrtApi * api)
```

[Разбор связанной реализации](symbols-0534.md#sym-533809)

Комментарий исходника

```
InitApi(const OrtApi*) is used by custom operator libraries that are not
linked to onnxruntime. It sets the global API object, which is required
by the ORT C++ APIs.

Example mycustomop.cc:

#define ORT_API_MANUAL_INIT
#include <onnxruntime_cxx_api.h>
#undef ORT_API_MANUAL_INIT

OrtStatus* ORT_API_CALL RegisterCustomOps(OrtSessionOptions* options, const OrtApiBase* api_base) {
Ort::InitApi(api_base->GetApi(ORT_API_VERSION));
// ...
}
```

<a id="sym-533807"></a>

## Ort::detail::Global::Api

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 115 · function

```
const OrtApi * Ort::detail::Global::Api(const OrtApi * newValue=nullptr)
```

AST · строки 115–139

```
132 Объявляет — static const OrtApi* api = DefaultInit();
134 Если (newValue)
135   Записывает в api значение newValue
138 Возвращает api
```

<a id="sym-533808"></a>

## Ort::detail::Global::DefaultInit

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 143 · prototype

```
const OrtApi * Ort::detail::Global::DefaultInit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0534.md#sym-533811) · [вариант 2](symbols-0534.md#sym-533812)

Комментарий исходника

```
Has different definitions based on ORT_API_MANUAL_INIT
```

<a id="sym-533809"></a>

## Ort::InitApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 156 · function

```
void Ort::InitApi(const OrtApi * api)
```

Передаёт управление detail::Global::Api с аргументами api. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает detail::Global::Api(api)
```

<a id="sym-533810"></a>

## Ort::InitApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 157 · function

```
void Ort::InitApi()
```

AST · строки 157–157

```
157 Вызывает InitApi(OrtGetApiBase()->GetApi(ORT_API_VERSION))
```

<a id="sym-533811"></a>

## Ort::detail::Global::DefaultInit

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 167 · function

```
const OrtApi * Ort::detail::Global::DefaultInit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef ORT_API_MANUAL_INIT
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 167–171

```
170 Возвращает nullptr
```

<a id="sym-533812"></a>

## Ort::detail::Global::DefaultInit

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 183 · function

```
const OrtApi * Ort::detail::Global::DefaultInit()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef ORT_API_MANUAL_INIT → #else // ORT_API_MANUAL_INIT
```

Границы Ctags · строки 183–185

```
184 Возвращает OrtGetApiBase()->GetApi(ORT_API_VERSION)
```

<a id="sym-533813"></a>

## Ort::GetApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 189 · function

```
const OrtApi & Ort::GetApi()
```

Границы Ctags · строки 189–189

```
189 Возвращает *detail::Global::Api()
```

<a id="sym-533814"></a>

## Ort::GetVersionString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 195 · prototype

```
std::string Ort::GetVersionString()
```

[Разбор связанной реализации](symbols-0535.md#sym-534886)

Комментарий исходника

```
<summary>
This function returns the onnxruntime version string
</summary>
<returns>version string major.minor.rev</returns>
```

<a id="sym-533815"></a>

## Ort::GetBuildInfoString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 202 · prototype

```
std::string Ort::GetBuildInfoString()
```

[Разбор связанной реализации](symbols-0535.md#sym-534887)

Комментарий исходника

```
<summary>
This function returns the onnxruntime build information: including git branch,
git commit id, build type(Debug/Release/RelWithDebInfo) and cmake cpp flags.
</summary>
<returns>string</returns>
```

<a id="sym-533816"></a>

## Ort::GetAvailableProviders

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 209 · prototype

```
std::vector<std::string> Ort::GetAvailableProviders()
```

[Разбор связанной реализации](symbols-0535.md#sym-534888)

Комментарий исходника

```
<summary>
This is a C++ wrapper for OrtApi::GetAvailableProviders() and
returns a vector of strings representing the available execution providers.
</summary>
<returns>vector of strings</returns>
```

<a id="sym-533817"></a>

## Ort::GetModelEditorApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 215 · function

```
const OrtModelEditorApi & Ort::GetModelEditorApi()
```

Границы Ctags · строки 215–223

```
216 Объявляет — auto* api = GetApi().GetModelEditorApi();
217 Если (api == nullptr)
219   Вызывает ORT_CXX_API_THROW("Model Editor API is not available in this build", ORT_FAIL)
222 Возвращает *api
```

<a id="sym-533818"></a>

## Ort::GetCompileApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 229 · function

```
const OrtCompileApi & Ort::GetCompileApi()
```

Границы Ctags · строки 229–237

```
230 Объявляет — auto* api = GetApi().GetCompileApi();
231 Если (api == nullptr)
233   Вызывает ORT_CXX_API_THROW("Compile API is not available in this build", ORT_FAIL)
236 Возвращает *api
```

<a id="sym-533819"></a>

## Ort::GetInteropApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 243 · function

```
const OrtInteropApi & Ort::GetInteropApi()
```

Границы Ctags · строки 243–251

```
244 Объявляет — auto* api = GetApi().GetInteropApi();
245 Если (api == nullptr)
247   Вызывает ORT_CXX_API_THROW("Interop API is not available in this build", ORT_FAIL)
250 Возвращает *api
```

<a id="sym-533820"></a>

## Ort::GetEpApi

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 257 · function

```
const OrtEpApi & Ort::GetEpApi()
```

Границы Ctags · строки 257–265

```
258 Объявляет — auto* api = GetApi().GetEpApi();
259 Если (api == nullptr)
261   Вызывает ORT_CXX_API_THROW("EP API is not available in this build", ORT_FAIL)
264 Возвращает *api
```

<a id="sym-533821"></a>

## Ort::Float16_t::Float16_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 292 · function

```
Ort::Float16_t::Float16_t(uint16_t v)
```

Выполняет присваивание val из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–292

```
292 Записывает в val значение v
```

<a id="sym-533822"></a>

## Ort::Float16_t::Float16_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 300 · prototype

```
Ort::Float16_t::Float16_t()
```

Явное объявление · строки 300–300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533823"></a>

## Ort::Float16_t::FromBits

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 307 · function

```
Float16_t Ort::Float16_t::FromBits(uint16_t v)
```

Возвращает результат Float16_t с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает Float16_t(v)
```

<a id="sym-533824"></a>

## Ort::Float16_t::Float16_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 313 · function

```
Ort::Float16_t::Float16_t(float v)
```

AST · строки 313–313

```
313 Записывает в val значение Base::ToUint16Impl(v)
```

<a id="sym-533825"></a>

## Ort::Float16_t::ToFloat

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 319 · function

```
float Ort::Float16_t::ToFloat() const
```

Возвращает результат Base::ToFloatImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает Base::ToFloatImpl()
```

<a id="sym-533826"></a>

## Ort::Float16_t::operator float

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 400 · function

```
Ort::Float16_t::operator float() const
```

Возвращает результат ToFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 400–400

```
400 Возвращает ToFloat()
```

<a id="sym-533827"></a>

## Ort::BFloat16_t::BFloat16_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 436 · function

```
Ort::BFloat16_t::BFloat16_t(uint16_t v)
```

Выполняет присваивание val из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–436

```
436 Записывает в val значение v
```

<a id="sym-533828"></a>

## Ort::BFloat16_t::BFloat16_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 441 · prototype

```
Ort::BFloat16_t::BFloat16_t()
```

Явное объявление · строки 441–441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533829"></a>

## Ort::BFloat16_t::FromBits

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 448 · function

```
BFloat16_t Ort::BFloat16_t::FromBits(uint16_t v)
```

Возвращает результат BFloat16_t с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает BFloat16_t(v)
```

<a id="sym-533830"></a>

## Ort::BFloat16_t::BFloat16_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 454 · function

```
Ort::BFloat16_t::BFloat16_t(float v)
```

AST · строки 454–454

```
454 Записывает в val значение Base::ToUint16Impl(v)
```

<a id="sym-533831"></a>

## Ort::BFloat16_t::ToFloat

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 460 · function

```
float Ort::BFloat16_t::ToFloat() const
```

Возвращает результат Base::ToFloatImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает Base::ToFloatImpl()
```

<a id="sym-533832"></a>

## Ort::BFloat16_t::operator float

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 541 · function

```
Ort::BFloat16_t::operator float() const
```

Возвращает результат ToFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 541–541

```
541 Возвращает ToFloat()
```

<a id="sym-533833"></a>

## Ort::BFloat16_t::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 545 · prototype

```
bool Ort::BFloat16_t::operator ==(const BFloat16_t & rhs) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534512)

Комментарий исходника

```
We do not have an inherited impl for the below operators
as the internal class implements them a little differently
```

<a id="sym-533834"></a>

## Ort::BFloat16_t::operator !=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 546 · function

```
bool Ort::BFloat16_t::operator !=(const BFloat16_t & rhs) const
```

AST · строки 546–546

```
546 Возвращает !(*this == rhs)
```

<a id="sym-533835"></a>

## Ort::BFloat16_t::operator <

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 547 · prototype

```
bool Ort::BFloat16_t::operator <(const BFloat16_t & rhs) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534513)

<a id="sym-533836"></a>

## Ort::Float8E4M3FN_t::Float8E4M3FN_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 559 · function

```
Ort::Float8E4M3FN_t::Float8E4M3FN_t()
```

AST · строки 559–559

```
559 Инициализирует — : value(0)
559 Пустое тело функции.
```

<a id="sym-533837"></a>

## Ort::Float8E4M3FN_t::Float8E4M3FN_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 560 · function

```
Ort::Float8E4M3FN_t::Float8E4M3FN_t(uint8_t v)
```

AST · строки 560–560

```
560 Инициализирует — : value(v)
560 Пустое тело функции.
```

<a id="sym-533838"></a>

## Ort::Float8E4M3FN_t::operator uint8_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 561 · function

```
Ort::Float8E4M3FN_t::operator uint8_t() const
```

Границы Ctags · строки 561–561

```
561 Возвращает value
```

<a id="sym-533839"></a>

## Ort::Float8E4M3FN_t::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 563 · function

```
bool Ort::Float8E4M3FN_t::operator ==(const Float8E4M3FN_t & rhs) const
```

Результат определяет оператор == для левого операнда value и правого операнда rhs.value.

AST · строки 563–563

```
563 Возвращает value == rhs.value
```

<a id="sym-533840"></a>

## Ort::Float8E4M3FN_t::operator !=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 564 · function

```
bool Ort::Float8E4M3FN_t::operator !=(const Float8E4M3FN_t & rhs) const
```

Результат определяет оператор != для левого операнда value и правого операнда rhs.value.

AST · строки 564–564

```
564 Возвращает value != rhs.value
```

<a id="sym-533841"></a>

## Ort::Float8E4M3FNUZ_t::Float8E4M3FNUZ_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 576 · function

```
Ort::Float8E4M3FNUZ_t::Float8E4M3FNUZ_t()
```

AST · строки 576–576

```
576 Инициализирует — : value(0)
576 Пустое тело функции.
```

<a id="sym-533842"></a>

## Ort::Float8E4M3FNUZ_t::Float8E4M3FNUZ_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 577 · function

```
Ort::Float8E4M3FNUZ_t::Float8E4M3FNUZ_t(uint8_t v)
```

AST · строки 577–577

```
577 Инициализирует — : value(v)
577 Пустое тело функции.
```

<a id="sym-533843"></a>

## Ort::Float8E4M3FNUZ_t::operator uint8_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 578 · function

```
Ort::Float8E4M3FNUZ_t::operator uint8_t() const
```

Границы Ctags · строки 578–578

```
578 Возвращает value
```

<a id="sym-533844"></a>

## Ort::Float8E4M3FNUZ_t::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 580 · function

```
bool Ort::Float8E4M3FNUZ_t::operator ==(const Float8E4M3FNUZ_t & rhs) const
```

Результат определяет оператор == для левого операнда value и правого операнда rhs.value.

AST · строки 580–580

```
580 Возвращает value == rhs.value
```

<a id="sym-533845"></a>

## Ort::Float8E4M3FNUZ_t::operator !=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 581 · function

```
bool Ort::Float8E4M3FNUZ_t::operator !=(const Float8E4M3FNUZ_t & rhs) const
```

Результат определяет оператор != для левого операнда value и правого операнда rhs.value.

AST · строки 581–581

```
581 Возвращает value != rhs.value
```

<a id="sym-533846"></a>

## Ort::Float8E5M2_t::Float8E5M2_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 593 · function

```
Ort::Float8E5M2_t::Float8E5M2_t()
```

AST · строки 593–593

```
593 Инициализирует — : value(0)
593 Пустое тело функции.
```

<a id="sym-533847"></a>

## Ort::Float8E5M2_t::Float8E5M2_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 594 · function

```
Ort::Float8E5M2_t::Float8E5M2_t(uint8_t v)
```

AST · строки 594–594

```
594 Инициализирует — : value(v)
594 Пустое тело функции.
```

<a id="sym-533848"></a>

## Ort::Float8E5M2_t::operator uint8_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 595 · function

```
Ort::Float8E5M2_t::operator uint8_t() const
```

Границы Ctags · строки 595–595

```
595 Возвращает value
```

<a id="sym-533849"></a>

## Ort::Float8E5M2_t::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 597 · function

```
bool Ort::Float8E5M2_t::operator ==(const Float8E5M2_t & rhs) const
```

Результат определяет оператор == для левого операнда value и правого операнда rhs.value.

AST · строки 597–597

```
597 Возвращает value == rhs.value
```

<a id="sym-533850"></a>

## Ort::Float8E5M2_t::operator !=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 598 · function

```
bool Ort::Float8E5M2_t::operator !=(const Float8E5M2_t & rhs) const
```

Результат определяет оператор != для левого операнда value и правого операнда rhs.value.

AST · строки 598–598

```
598 Возвращает value != rhs.value
```

<a id="sym-533851"></a>

## Ort::Float8E5M2FNUZ_t::Float8E5M2FNUZ_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 610 · function

```
Ort::Float8E5M2FNUZ_t::Float8E5M2FNUZ_t()
```

AST · строки 610–610

```
610 Инициализирует — : value(0)
610 Пустое тело функции.
```

<a id="sym-533852"></a>

## Ort::Float8E5M2FNUZ_t::Float8E5M2FNUZ_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 611 · function

```
Ort::Float8E5M2FNUZ_t::Float8E5M2FNUZ_t(uint8_t v)
```

AST · строки 611–611

```
611 Инициализирует — : value(v)
611 Пустое тело функции.
```

<a id="sym-533853"></a>

## Ort::Float8E5M2FNUZ_t::operator uint8_t

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 612 · function

```
Ort::Float8E5M2FNUZ_t::operator uint8_t() const
```

Границы Ctags · строки 612–612

```
612 Возвращает value
```

<a id="sym-533854"></a>

## Ort::Float8E5M2FNUZ_t::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 614 · function

```
bool Ort::Float8E5M2FNUZ_t::operator ==(const Float8E5M2FNUZ_t & rhs) const
```

Результат определяет оператор == для левого операнда value и правого операнда rhs.value.

AST · строки 614–614

```
614 Возвращает value == rhs.value
```

<a id="sym-533855"></a>

## Ort::Float8E5M2FNUZ_t::operator !=

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 615 · function

```
bool Ort::Float8E5M2FNUZ_t::operator !=(const Float8E5M2FNUZ_t & rhs) const
```

Результат определяет оператор != для левого операнда value и правого операнда rhs.value.

AST · строки 615–615

```
615 Возвращает value != rhs.value
```

<a id="sym-533856"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 629 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Allocator)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533857"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 630 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(ArenaCfg)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533858"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 631 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(CustomOpDomain)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533859"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 632 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Env)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533860"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 633 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(ExternalInitializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533861"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 634 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Graph)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533862"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 635 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(IoBinding)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533863"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 636 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(KernelInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533864"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 637 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(KeyValuePairs)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533865"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 638 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(LoraAdapter)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533866"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 639 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(MemoryInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533867"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 640 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(MapTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533868"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 641 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Model)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533869"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 642 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(ModelMetadata)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533870"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 643 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Node)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533871"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 644 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Op)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533872"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 645 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(OpAttr)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533873"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 646 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(PrepackedWeightsContainer)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533874"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 647 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(RunOptions)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533875"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 648 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Session)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533876"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 649 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(SessionOptions)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533877"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 650 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(SequenceTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533878"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 651 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Status)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533879"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 652 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(SyncStream)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533880"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 653 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(TensorTypeAndShapeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533881"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 654 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(ThreadingOptions)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533882"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 655 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(TypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533883"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 656 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(Value)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533884"></a>

## Ort::detail::ORT_DEFINE_RELEASE

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 657 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE(ValueInfo)
```

[Одноимённые определения макроса](macros.md#macro-1616)

<a id="sym-533885"></a>

## Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 659 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT(ModelCompilationOptions,GetCompileApi)
```

[Одноимённые определения макроса](macros.md#macro-1617)

<a id="sym-533886"></a>

## Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 660 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT(EpDevice,GetEpApi)
```

[Одноимённые определения макроса](macros.md#macro-1617)

<a id="sym-533887"></a>

## Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 661 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT(KernelDef,GetEpApi)
```

[Одноимённые определения макроса](macros.md#macro-1617)

<a id="sym-533888"></a>

## Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 662 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT(KernelDefBuilder,GetEpApi)
```

[Одноимённые определения макроса](macros.md#macro-1617)

<a id="sym-533889"></a>

## Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 663 · prototype

```
Ort::detail::ORT_DEFINE_RELEASE_FROM_API_STRUCT(KernelRegistry,GetEpApi)
```

[Одноимённые определения макроса](macros.md#macro-1617)

<a id="sym-533890"></a>

## Ort::detail::OrtRelease

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 667 · function

```
void Ort::detail::OrtRelease(OrtTensorRTProviderOptionsV2 * ptr)
```

AST · строки 667–667

```
667 Вызывает GetApi().ReleaseTensorRTProviderOptions(ptr)
```

<a id="sym-533891"></a>

## Ort::detail::OrtRelease

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 668 · function

```
void Ort::detail::OrtRelease(OrtCUDAProviderOptionsV2 * ptr)
```

AST · строки 668–668

```
668 Вызывает GetApi().ReleaseCUDAProviderOptions(ptr)
```

<a id="sym-533892"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 704 · prototype

```
Ort::detail::Base::Base()
```

Явное объявление · строки 704–704

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533893"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 705 · function

```
Ort::detail::Base::Base(contained_type * p)
```

AST · строки 705–705

```
705 Инициализирует — : p_{p}
705 Пустое тело функции.
```

<a id="sym-533894"></a>

## Ort::detail::Base::~Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 706 · function

```
Ort::detail::Base::~Base()
```

Передаёт управление OrtRelease с аргументами p_. Сам вызов записан как отдельная инструкция.

AST · строки 706–708

```
707 Вызывает OrtRelease(p_)
```

<a id="sym-533895"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 710 · prototype

```
Ort::detail::Base::Base(const Base &)
```

Явное объявление · строки 710–710

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-533896"></a>

## Ort::detail::Base::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 711 · prototype

```
Base & Ort::detail::Base::operator =(const Base &)
```

Явное объявление · строки 711–711

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-533897"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 713 · function

```
Ort::detail::Base::Base(Base && v)
```

AST · строки 713–713

```
713 Инициализирует — : p_{v.p_}
713 Записывает в v.p_ значение nullptr
```

<a id="sym-533898"></a>

## Ort::detail::Base::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 714 · function

```
Base & Ort::detail::Base::operator =(Base && v)
```

Границы Ctags · строки 714–718

```
715 Вызывает OrtRelease(p_)
716 Записывает в p_ значение v.release()
717 Возвращает *this
```

<a id="sym-533899"></a>

## Ort::detail::Base::operator contained_type*

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 720 · function

```
Ort::detail::Base::operator contained_type*() const
```

Границы Ctags · строки 720–720

```
720 Возвращает p_
```

<a id="sym-533900"></a>

## Ort::detail::Base::operator *

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 721 · function

```
contained_type & Ort::detail::Base::operator *() const
```

Границы Ctags · строки 721–721

```
721 Возвращает *p_
```

<a id="sym-533901"></a>

## Ort::detail::Base::release

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 725 · function

```
contained_type * Ort::detail::Base::release()
```

AST · строки 725–729

```
726 Объявляет — T* p = p_;
727 Записывает в p_ значение nullptr
728 Возвращает p
```

<a id="sym-533902"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 750 · prototype

```
Ort::detail::Base::Base()
```

Явное объявление · строки 750–750

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533903"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 751 · function

```
Ort::detail::Base::Base(contained_type * p)
```

AST · строки 751–751

```
751 Инициализирует — : p_{p}
751 Пустое тело функции.
```

<a id="sym-533904"></a>

## Ort::detail::Base::~Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 753 · prototype

```
Ort::detail::Base::~Base()
```

[Разбор связанной реализации](symbols-0534.md#sym-533894)

<a id="sym-533905"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 755 · prototype

```
Ort::detail::Base::Base(const Base &)
```

Явное объявление · строки 755–755

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533906"></a>

## Ort::detail::Base::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 756 · prototype

```
Base & Ort::detail::Base::operator =(const Base &)
```

Явное объявление · строки 756–756

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-533907"></a>

## Ort::detail::Base::Base

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 758 · function

```
Ort::detail::Base::Base(Base && v)
```

AST · строки 758–758

```
758 Инициализирует — : p_{v.p_}
758 Записывает в v.p_ значение nullptr
```

<a id="sym-533908"></a>

## Ort::detail::Base::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 759 · function

```
Base & Ort::detail::Base::operator =(Base && v)
```

Границы Ctags · строки 759–763

```
760 Записывает в p_ значение nullptr
761 Вызывает std::swap(p_, v.p_)
762 Возвращает *this
```

<a id="sym-533909"></a>

## Ort::detail::Base::operator contained_type*

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 765 · function

```
Ort::detail::Base::operator contained_type*() const
```

Границы Ctags · строки 765–765

```
765 Возвращает p_
```

<a id="sym-533910"></a>

## Ort::detail::Base::operator *

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 766 · function

```
contained_type & Ort::detail::Base::operator *() const
```

Границы Ctags · строки 766–766

```
766 Возвращает *p_
```

<a id="sym-533911"></a>

## Ort::detail::AllocatedFree::AllocatedFree

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 775 · function

```
Ort::detail::AllocatedFree::AllocatedFree(OrtAllocator * allocator)
```

AST · строки 775–776

```
776 Инициализирует — : allocator_(allocator)
776 Пустое тело функции.
```

<a id="sym-533912"></a>

## Ort::detail::AllocatedFree::operator ()

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 777 · function

```
void Ort::detail::AllocatedFree::operator ()(void * ptr) const
```

AST · строки 777–779

```
778 Если (ptr)
778   Вызывает allocator_->Free(allocator_, ptr)
```

<a id="sym-533913"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 812 · prototype

```
Ort::Status::Status()
```

Явное объявление · строки 812–812

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-533914"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 813 · function

```
Ort::Status::Status(std::nullptr_t)
```

AST · строки 813–813

```
813 Пустое тело функции.
```

<a id="sym-533915"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 814 · prototype

```
Ort::Status::Status(OrtStatus * status)
```

[Разбор связанной реализации](symbols-0535.md#sym-534505)

<a id="sym-533916"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 815 · prototype

```
Ort::Status::Status(const Exception &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534507)

<a id="sym-533917"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 816 · prototype

```
Ort::Status::Status(const std::exception &)
```

[Разбор связанной реализации](symbols-0535.md#sym-534506)

<a id="sym-533918"></a>

## Ort::Status::Status

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 817 · prototype

```
Ort::Status::Status(const char * message,OrtErrorCode code)
```

[Разбор связанной реализации](symbols-0535.md#sym-534508)

<a id="sym-533919"></a>

## Ort::Status::GetErrorMessage

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 818 · prototype

```
std::string Ort::Status::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534509)

<a id="sym-533920"></a>

## Ort::Status::GetErrorCode

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 819 · prototype

```
OrtErrorCode Ort::Status::GetErrorCode() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534510)

<a id="sym-533921"></a>

## Ort::Status::IsOK

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 820 · prototype

```
bool Ort::Status::IsOK() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534511)

<a id="sym-533922"></a>

## Ort::ThreadingOptions::ThreadingOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 829 · prototype

```
Ort::ThreadingOptions::ThreadingOptions()
```

[Разбор связанной реализации](symbols-0535.md#sym-534552)

Комментарий исходника

```
\brief Wraps OrtApi::CreateThreadingOptions
```

<a id="sym-533923"></a>

## Ort::ThreadingOptions::SetGlobalIntraOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 832 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalIntraOpNumThreads(int intra_op_num_threads)
```

[Разбор связанной реализации](symbols-0535.md#sym-534553)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalIntraOpNumThreads
```

<a id="sym-533924"></a>

## Ort::ThreadingOptions::SetGlobalInterOpNumThreads

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 835 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalInterOpNumThreads(int inter_op_num_threads)
```

[Разбор связанной реализации](symbols-0535.md#sym-534554)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalInterOpNumThreads
```

<a id="sym-533925"></a>

## Ort::ThreadingOptions::SetGlobalSpinControl

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 838 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalSpinControl(int allow_spinning)
```

[Разбор связанной реализации](symbols-0535.md#sym-534555)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalSpinControl
```

<a id="sym-533926"></a>

## Ort::ThreadingOptions::SetGlobalDenormalAsZero

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 841 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalDenormalAsZero()
```

[Разбор связанной реализации](symbols-0535.md#sym-534556)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalDenormalAsZero
```

<a id="sym-533927"></a>

## Ort::ThreadingOptions::SetGlobalCustomCreateThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 844 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalCustomCreateThreadFn(OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

[Разбор связанной реализации](symbols-0535.md#sym-534557)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalCustomCreateThreadFn
```

<a id="sym-533928"></a>

## Ort::ThreadingOptions::SetGlobalCustomThreadCreationOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 847 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalCustomThreadCreationOptions(void * ort_custom_thread_creation_options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534558)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalCustomThreadCreationOptions
```

<a id="sym-533929"></a>

## Ort::ThreadingOptions::SetGlobalCustomJoinThreadFn

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 850 · prototype

```
ThreadingOptions & Ort::ThreadingOptions::SetGlobalCustomJoinThreadFn(OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

[Разбор связанной реализации](symbols-0535.md#sym-534559)

Комментарий исходника

```
\brief Wraps OrtApi::SetGlobalCustomJoinThreadFn
```

<a id="sym-533930"></a>

## Ort::TensorRTProviderOptions::TensorRTProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 858 · function

```
Ort::TensorRTProviderOptions::TensorRTProviderOptions(std::nullptr_t)
```

AST · строки 858–858

```
858 Пустое тело функции.
```

<a id="sym-533931"></a>

## Ort::TensorRTProviderOptions::TensorRTProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 860 · prototype

```
Ort::TensorRTProviderOptions::TensorRTProviderOptions()
```

[Разбор связанной реализации](symbols-0535.md#sym-534560)

Комментарий исходника

```
\brief Wraps OrtApi::CreateTensorRTProviderOptionsV2
```

<a id="sym-533932"></a>

## Ort::TensorRTProviderOptions::Update

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 862 · prototype

```
void Ort::TensorRTProviderOptions::Update(const std::unordered_map<std::string,std::string> & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534561)

Комментарий исходника

```
< Wrapper around OrtApi::UpdateTensorRTProviderOptions
```

<a id="sym-533933"></a>

## Ort::TensorRTProviderOptions::UpdateWithValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 864 · prototype

```
void Ort::TensorRTProviderOptions::UpdateWithValue(const char * key,void * value)
```

[Разбор связанной реализации](symbols-0535.md#sym-534562)

Комментарий исходника

```
< Wrapper around OrtApi::UpdateTensorRTProviderOptions
```

<a id="sym-533934"></a>

## Ort::TensorRTProviderOptions::GetOptionByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 867 · prototype

```
void * Ort::TensorRTProviderOptions::GetOptionByName(const char * name) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534563)

Комментарий исходника

```
< Wrapper around  OrtApi::GetTensorRTProviderOptionsByName
```

<a id="sym-533935"></a>

## Ort::TensorRTProviderOptions::GetTensorRTProviderOptionsAsString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 869 · prototype

```
std::string Ort::TensorRTProviderOptions::GetTensorRTProviderOptionsAsString() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534564)

Комментарий исходника

```
< Wrapper around  OrtApi::GetTensorRTProviderOptionsAsString
```

<a id="sym-533936"></a>

## Ort::CUDAProviderOptions::CUDAProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 877 · function

```
Ort::CUDAProviderOptions::CUDAProviderOptions(std::nullptr_t)
```

AST · строки 877–877

```
877 Пустое тело функции.
```

<a id="sym-533937"></a>

## Ort::CUDAProviderOptions::CUDAProviderOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 879 · prototype

```
Ort::CUDAProviderOptions::CUDAProviderOptions()
```

[Разбор связанной реализации](symbols-0535.md#sym-534565)

Комментарий исходника

```
\brief Wraps OrtApi::CreateCUDAProviderOptions
```

<a id="sym-533938"></a>

## Ort::CUDAProviderOptions::Update

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 881 · prototype

```
void Ort::CUDAProviderOptions::Update(const std::unordered_map<std::string,std::string> & options)
```

[Разбор связанной реализации](symbols-0535.md#sym-534566)

Комментарий исходника

```
< Wrapper around OrtApi::UpdateCUDAProviderOptions
```

<a id="sym-533939"></a>

## Ort::CUDAProviderOptions::GetCUDAProviderOptionsAsString

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 883 · prototype

```
std::string Ort::CUDAProviderOptions::GetCUDAProviderOptionsAsString() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534567)

Комментарий исходника

```
< Wrapper around OrtApi::GetCUDAProviderOptionsAsString
```

<a id="sym-533940"></a>

## Ort::CUDAProviderOptions::UpdateWithValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 885 · prototype

```
void Ort::CUDAProviderOptions::UpdateWithValue(const char * key,void * value)
```

[Разбор связанной реализации](symbols-0535.md#sym-534568)

Комментарий исходника

```
< Wrapper around OrtApi::UpdateCUDAProviderOptionsWithValue
```

<a id="sym-533941"></a>

## Ort::CUDAProviderOptions::GetOptionByName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 887 · prototype

```
void * Ort::CUDAProviderOptions::GetOptionByName(const char * name) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534569)

Комментарий исходника

```
< Wrapper around OrtApi::GetCUDAProviderOptionsByName
```

<a id="sym-533942"></a>

## Ort::PrepackedWeightsContainer::PrepackedWeightsContainer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 898 · function

```
Ort::PrepackedWeightsContainer::PrepackedWeightsContainer(std::nullptr_t)
```

AST · строки 898–898

```
898 Пустое тело функции.
```

<a id="sym-533943"></a>

## Ort::PrepackedWeightsContainer::PrepackedWeightsContainer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 900 · function

```
Ort::PrepackedWeightsContainer::PrepackedWeightsContainer(OrtPrepackedWeightsContainer * p)
```

AST · строки 900–900

```
900 Инициализирует — : Base{p}
900 Пустое тело функции.
```

<a id="sym-533944"></a>

## Ort::PrepackedWeightsContainer::PrepackedWeightsContainer

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 902 · prototype

```
Ort::PrepackedWeightsContainer::PrepackedWeightsContainer()
```

[Разбор связанной реализации](symbols-0535.md#sym-534570)

Комментарий исходника

```
\brief Wraps OrtApi::CreatePrepackedWeightsContainer
```

<a id="sym-533945"></a>

## Ort::detail::ConstExternalInitializerInfoImpl::GetFilePath

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 912 · prototype

```
const std::basic_string<ORTCHAR_T> Ort::detail::ConstExternalInitializerInfoImpl::GetFilePath() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534571)

Комментарий исходника

```
Wraps OrtApi::ExternalInitializerInfo_GetFilePath
```

<a id="sym-533946"></a>

## Ort::detail::ConstExternalInitializerInfoImpl::GetFileOffset

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 914 · prototype

```
int64_t Ort::detail::ConstExternalInitializerInfoImpl::GetFileOffset() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534572)

Комментарий исходника

```
Wraps OrtApi::ExternalInitializerInfo_GetFileOffset
```

<a id="sym-533947"></a>

## Ort::detail::ConstExternalInitializerInfoImpl::GetByteSize

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 916 · prototype

```
size_t Ort::detail::ConstExternalInitializerInfoImpl::GetByteSize() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534573)

Комментарий исходника

```
Wraps OrtApi::ExternalInitializerInfo_GetByteSize
```

<a id="sym-533948"></a>

## Ort::ExternalInitializerInfo::ExternalInitializerInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 931 · function

```
Ort::ExternalInitializerInfo::ExternalInitializerInfo(std::nullptr_t)
```

AST · строки 931–931

```
931 Пустое тело функции.
```

<a id="sym-533949"></a>

## Ort::ExternalInitializerInfo::ExternalInitializerInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 932 · function

```
Ort::ExternalInitializerInfo::ExternalInitializerInfo(OrtExternalInitializerInfo * p)
```

AST · строки 932–933

```
933 Инициализирует — : detail::ConstExternalInitializerInfoImpl<OrtExternalInitializerInfo>{p}
933 Пустое тело функции.
```

<a id="sym-533950"></a>

## Ort::ExternalInitializerInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 935 · function

```
ConstExternalInitializerInfo Ort::ExternalInitializerInfo::GetConst() const
```

AST · строки 935–935

```
935 Возвращает ConstExternalInitializerInfo{this->p_}
```

<a id="sym-533951"></a>

## Ort::ExternalInitializerInfo::ExternalInitializerInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 938 · prototype

```
Ort::ExternalInitializerInfo::ExternalInitializerInfo(const ORTCHAR_T * filepath,int64_t file_offset,size_t byte_size)
```

[Разбор связанной реализации](symbols-0535.md#sym-534574)

Комментарий исходника

```
< Wraps OrtApi::CreateExternalInitializerInfo
```

<a id="sym-533952"></a>

## Ort::ExternalInitializerInfo::Create

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 941 · prototype

```
Status Ort::ExternalInitializerInfo::Create(const ORTCHAR_T * filepath,int64_t file_offset,size_t byte_size,ExternalInitializerInfo & out)
```

[Разбор связанной реализации](symbols-0535.md#sym-534575)

Комментарий исходника

```
< Wrapper around CreateExternalInitializerInfo that does not throw an exception.
```

<a id="sym-533953"></a>

## Ort::detail::KeyValuePairsImpl::GetValue

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 951 · prototype

```
const char * Ort::detail::KeyValuePairsImpl::GetValue(const char * key) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534576)

<a id="sym-533954"></a>

## Ort::detail::KeyValuePairsImpl::GetKeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 954 · prototype

```
std::unordered_map<std::string,std::string> Ort::detail::KeyValuePairsImpl::GetKeyValuePairs() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534577)

Комментарий исходника

```
get the pairs in unordered_map. needs to copy to std::string so the hash works as expected
```

<a id="sym-533955"></a>

## Ort::detail::KeyValuePairsImpl::GetKeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 956 · prototype

```
void Ort::detail::KeyValuePairsImpl::GetKeyValuePairs(std::vector<const char * > & keys,std::vector<const char * > & values) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534578)

Комментарий исходника

```
get the pairs in two vectors. entries will be 1:1 between keys and values. avoids copying to std::string
```

<a id="sym-533956"></a>

## Ort::KeyValuePairs::KeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 965 · function

```
Ort::KeyValuePairs::KeyValuePairs(std::nullptr_t)
```

AST · строки 965–965

```
965 Пустое тело функции.
```

<a id="sym-533957"></a>

## Ort::KeyValuePairs::KeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 967 · function

```
Ort::KeyValuePairs::KeyValuePairs(OrtKeyValuePairs * p)
```

AST · строки 967–967

```
967 Инициализирует — : KeyValuePairsImpl<OrtKeyValuePairs>{p}
967 Пустое тело функции.
```

<a id="sym-533958"></a>

## Ort::KeyValuePairs::KeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 970 · prototype

```
Ort::KeyValuePairs::KeyValuePairs()
```

[Разбор связанной реализации](symbols-0535.md#sym-534579)

Комментарий исходника

```
\brief Wraps OrtApi::CreateKeyValuePairs
```

<a id="sym-533959"></a>

## Ort::KeyValuePairs::KeyValuePairs

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 973 · prototype

```
Ort::KeyValuePairs::KeyValuePairs(const std::unordered_map<std::string,std::string> & kv_pairs)
```

[Разбор связанной реализации](symbols-0535.md#sym-534580)

Комментарий исходника

```
\brief Wraps OrtApi::CreateKeyValuePairs and OrtApi::AddKeyValuePair
```

<a id="sym-533960"></a>

## Ort::KeyValuePairs::Add

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 976 · prototype

```
void Ort::KeyValuePairs::Add(const char * key,const char * value)
```

[Разбор связанной реализации](symbols-0535.md#sym-534581)

Комментарий исходника

```
\brief Wraps OrtApi::AddKeyValuePair
```

<a id="sym-533961"></a>

## Ort::KeyValuePairs::Remove

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 979 · prototype

```
void Ort::KeyValuePairs::Remove(const char * key)
```

[Разбор связанной реализации](symbols-0535.md#sym-534582)

Комментарий исходника

```
\brief Wraps OrtApi::RemoveKeyValuePair
```

<a id="sym-533962"></a>

## Ort::KeyValuePairs::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 981 · function

```
ConstKeyValuePairs Ort::KeyValuePairs::GetConst() const
```

AST · строки 981–981

```
981 Возвращает ConstKeyValuePairs{this->p_}
```

<a id="sym-533963"></a>

## Ort::detail::MemoryInfoImpl::GetAllocatorName

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 990 · prototype

```
std::string Ort::detail::MemoryInfoImpl::GetAllocatorName() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534525)

<a id="sym-533964"></a>

## Ort::detail::MemoryInfoImpl::GetAllocatorType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 991 · prototype

```
OrtAllocatorType Ort::detail::MemoryInfoImpl::GetAllocatorType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534526)

<a id="sym-533965"></a>

## Ort::detail::MemoryInfoImpl::GetDeviceId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 992 · prototype

```
int Ort::detail::MemoryInfoImpl::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534527)

<a id="sym-533966"></a>

## Ort::detail::MemoryInfoImpl::GetDeviceType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 993 · prototype

```
OrtMemoryInfoDeviceType Ort::detail::MemoryInfoImpl::GetDeviceType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534528)

<a id="sym-533967"></a>

## Ort::detail::MemoryInfoImpl::GetMemoryType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 994 · prototype

```
OrtMemType Ort::detail::MemoryInfoImpl::GetMemoryType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534529)

<a id="sym-533968"></a>

## Ort::detail::MemoryInfoImpl::GetDeviceMemoryType

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 995 · prototype

```
OrtDeviceMemoryType Ort::detail::MemoryInfoImpl::GetDeviceMemoryType() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534530)

<a id="sym-533969"></a>

## Ort::detail::MemoryInfoImpl::GetVendorId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 996 · prototype

```
uint32_t Ort::detail::MemoryInfoImpl::GetVendorId() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534531)

<a id="sym-533970"></a>

## Ort::detail::MemoryInfoImpl::operator ==

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 999 · prototype

```
bool Ort::detail::MemoryInfoImpl::operator ==(const MemoryInfoImpl<U> & o) const
```

[Разбор связанной реализации](symbols-0535.md#sym-534532)

<a id="sym-533971"></a>

## Ort::MemoryInfo::CreateCpu

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1010 · prototype

```
MemoryInfo Ort::MemoryInfo::CreateCpu(OrtAllocatorType type,OrtMemType mem_type1)
```

[Разбор связанной реализации](symbols-0535.md#sym-534533)

<a id="sym-533972"></a>

## Ort::MemoryInfo::MemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1011 · function

```
Ort::MemoryInfo::MemoryInfo(std::nullptr_t)
```

AST · строки 1011–1011

```
1011 Пустое тело функции.
```

<a id="sym-533973"></a>

## Ort::MemoryInfo::MemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1012 · function

```
Ort::MemoryInfo::MemoryInfo(OrtMemoryInfo * p)
```

AST · строки 1012–1012

```
1012 Инициализирует — : MemoryInfoImpl<OrtMemoryInfo>{p}
1012 Пустое тело функции.
```

<a id="sym-533974"></a>

## Ort::MemoryInfo::MemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1013 · prototype

```
Ort::MemoryInfo::MemoryInfo(const char * name,OrtAllocatorType type,int id,OrtMemType mem_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534534)

<a id="sym-533975"></a>

## Ort::MemoryInfo::MemoryInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1014 · prototype

```
Ort::MemoryInfo::MemoryInfo(const char * name,OrtMemoryInfoDeviceType device_type,uint32_t vendor_id,uint32_t device_id,OrtDeviceMemoryType mem_type,size_t alignment,OrtAllocatorType allocator_type)
```

[Разбор связанной реализации](symbols-0535.md#sym-534535)

<a id="sym-533976"></a>

## Ort::MemoryInfo::GetConst

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1016 · function

```
ConstMemoryInfo Ort::MemoryInfo::GetConst() const
```

AST · строки 1016–1016

```
1016 Возвращает ConstMemoryInfo{this->p_}
```

<a id="sym-533977"></a>

## Ort::MemoryAllocation::MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1026 · prototype

```
Ort::MemoryAllocation::MemoryAllocation(OrtAllocator * allocator,void * p,size_t size)
```

[Разбор связанной реализации](symbols-0535.md#sym-534514)

<a id="sym-533978"></a>

## Ort::MemoryAllocation::~MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1027 · prototype

```
Ort::MemoryAllocation::~MemoryAllocation()
```

[Разбор связанной реализации](symbols-0535.md#sym-534515)

<a id="sym-533979"></a>

## Ort::MemoryAllocation::MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1028 · prototype

```
Ort::MemoryAllocation::MemoryAllocation(const MemoryAllocation &)
```

Явное объявление · строки 1028–1028

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-533980"></a>

## Ort::MemoryAllocation::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1029 · prototype

```
MemoryAllocation & Ort::MemoryAllocation::operator =(const MemoryAllocation &)
```

Явное объявление · строки 1029–1029

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-533981"></a>

## Ort::MemoryAllocation::MemoryAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1030 · prototype

```
Ort::MemoryAllocation::MemoryAllocation(MemoryAllocation &&)
```

[Разбор связанной реализации](symbols-0535.md#sym-534516)

<a id="sym-533982"></a>

## Ort::MemoryAllocation::operator =

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1031 · prototype

```
MemoryAllocation & Ort::MemoryAllocation::operator =(MemoryAllocation &&)
```

[Разбор связанной реализации](symbols-0535.md#sym-534517)

<a id="sym-533983"></a>

## Ort::MemoryAllocation::get

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1033 · function

```
void * Ort::MemoryAllocation::get()
```

AST · строки 1033–1033

```
1033 Возвращает p_
```

<a id="sym-533984"></a>

## Ort::MemoryAllocation::size

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1034 · function

```
size_t Ort::MemoryAllocation::size() const
```

AST · строки 1034–1034

```
1034 Возвращает size_
```

<a id="sym-533985"></a>

## Ort::detail::AllocatorImpl::Alloc

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1048 · prototype

```
void * Ort::detail::AllocatorImpl::Alloc(size_t size)
```

[Разбор связанной реализации](symbols-0535.md#sym-534518)

<a id="sym-533986"></a>

## Ort::detail::AllocatorImpl::GetAllocation

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1049 · prototype

```
MemoryAllocation Ort::detail::AllocatorImpl::GetAllocation(size_t size)
```

[Разбор связанной реализации](symbols-0535.md#sym-534519)

<a id="sym-533987"></a>

## Ort::detail::AllocatorImpl::Free

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1050 · prototype

```
void Ort::detail::AllocatorImpl::Free(void * p)
```

[Разбор связанной реализации](symbols-0535.md#sym-534520)

<a id="sym-533988"></a>

## Ort::detail::AllocatorImpl::GetInfo

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1051 · prototype

```
ConstMemoryInfo Ort::detail::AllocatorImpl::GetInfo() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534521)

<a id="sym-533989"></a>

## Ort::detail::AllocatorImpl::GetStats

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1057 · prototype

```
KeyValuePairs Ort::detail::AllocatorImpl::GetStats() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534522)

Комментарий исходника

```
\brief Function that returns the statistics of the allocator.

\return A pointer to a KeyValuePairs object that will be filled with the allocator statistics.
```

<a id="sym-533990"></a>

## Ort::AllocatorWithDefaultOptions::AllocatorWithDefaultOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1065 · function

```
Ort::AllocatorWithDefaultOptions::AllocatorWithDefaultOptions(std::nullptr_t)
```

AST · строки 1065–1065

```
1065 Пустое тело функции.
```

<a id="sym-533991"></a>

## Ort::AllocatorWithDefaultOptions::AllocatorWithDefaultOptions

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1066 · prototype

```
Ort::AllocatorWithDefaultOptions::AllocatorWithDefaultOptions()
```

[Разбор связанной реализации](symbols-0535.md#sym-534523)

<a id="sym-533992"></a>

## Ort::Allocator::Allocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1074 · function

```
Ort::Allocator::Allocator(std::nullptr_t)
```

AST · строки 1074–1074

```
1074 Пустое тело функции.
```

<a id="sym-533993"></a>

## Ort::Allocator::Allocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1075 · prototype

```
Ort::Allocator::Allocator(const Session & session,const OrtMemoryInfo *)
```

[Разбор связанной реализации](symbols-0535.md#sym-534524)

<a id="sym-533994"></a>

## Ort::Allocator::Allocator

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1078 · function

```
Ort::Allocator::Allocator(OrtAllocator * p)
```

AST · строки 1078–1078

```
1078 Инициализирует — : AllocatorImpl<OrtAllocator>{p}
1078 Пустое тело функции.
```

<a id="sym-533995"></a>

## Ort::detail::SyncStreamImpl::GetHandle

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1093 · prototype

```
void * Ort::detail::SyncStreamImpl::GetHandle()
```

[Разбор связанной реализации](symbols-0535.md#sym-534583)

Комментарий исходника

```
For some reason this is not a const method on the stream
```

<a id="sym-533996"></a>

## Ort::SyncStream::SyncStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1099 · function

```
Ort::SyncStream::SyncStream(std::nullptr_t)
```

AST · строки 1099–1099

```
1099 Пустое тело функции.
```

<a id="sym-533997"></a>

## Ort::SyncStream::SyncStream

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1101 · function

```
Ort::SyncStream::SyncStream(OrtSyncStream * p)
```

AST · строки 1101–1101

```
1101 Инициализирует — : SyncStreamImpl<OrtSyncStream>{p}
1101 Пустое тело функции.
```

<a id="sym-533998"></a>

## Ort::detail::HardwareDeviceImpl::Type

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1112 · prototype

```
OrtHardwareDeviceType Ort::detail::HardwareDeviceImpl::Type() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534584)

<a id="sym-533999"></a>

## Ort::detail::HardwareDeviceImpl::VendorId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1113 · prototype

```
uint32_t Ort::detail::HardwareDeviceImpl::VendorId() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534585)

<a id="sym-534000"></a>

## Ort::detail::HardwareDeviceImpl::DeviceId

Plugins/NNE/NNERuntimeORT/Source/ThirdParty/Onnxruntime/Internal/onnxruntime_cxx_api.h, строка 1114 · prototype

```
uint32_t Ort::detail::HardwareDeviceImpl::DeviceId() const
```

[Разбор связанной реализации](symbols-0535.md#sym-534586)

