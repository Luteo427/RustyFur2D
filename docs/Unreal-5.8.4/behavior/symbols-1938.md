# Записи 1937001–1938000

[По модулям](README.md) · [Предыдущий том](symbols-1937.md) · [Следующий том](symbols-1939.md)

<a id="sym-1937001"></a>

## spv::RayQueryIntersectionToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4213 · function

```
const char * spv::RayQueryIntersectionToString(RayQueryIntersection value)
```

AST · строки 4213–4219

```
4214 Выбор ветви — switch (value)
4215   Ветка RayQueryIntersectionRayQueryCandidateIntersectionKHR
4215     Возвращает "RayQueryCandidateIntersectionKHR"
4216   Ветка RayQueryIntersectionRayQueryCommittedIntersectionKHR
4216     Возвращает "RayQueryCommittedIntersectionKHR"
4217   Ветка default
4217     Возвращает "Unknown"
```

<a id="sym-1937002"></a>

## spv::RayQueryCommittedIntersectionTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4221 · function

```
const char * spv::RayQueryCommittedIntersectionTypeToString(RayQueryCommittedIntersectionType value)
```

AST · строки 4221–4228

```
4222 Выбор ветви — switch (value)
4223   Ветка RayQueryCommittedIntersectionTypeRayQueryCommittedIntersectionNoneKHR
4223     Возвращает "RayQueryCommittedIntersectionNoneKHR"
4224   Ветка RayQueryCommittedIntersectionTypeRayQueryCommittedIntersectionTriangleKHR
4224     Возвращает "RayQueryCommittedIntersectionTriangleKHR"
4225   Ветка RayQueryCommittedIntersectionTypeRayQueryCommittedIntersectionGeneratedKHR
4225     Возвращает "RayQueryCommittedIntersectionGeneratedKHR"
4226   Ветка default
4226     Возвращает "Unknown"
```

<a id="sym-1937003"></a>

## spv::RayQueryCandidateIntersectionTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4230 · function

```
const char * spv::RayQueryCandidateIntersectionTypeToString(RayQueryCandidateIntersectionType value)
```

AST · строки 4230–4236

```
4231 Выбор ветви — switch (value)
4232   Ветка RayQueryCandidateIntersectionTypeRayQueryCandidateIntersectionTriangleKHR
4232     Возвращает "RayQueryCandidateIntersectionTriangleKHR"
4233   Ветка RayQueryCandidateIntersectionTypeRayQueryCandidateIntersectionAABBKHR
4233     Возвращает "RayQueryCandidateIntersectionAABBKHR"
4234   Ветка default
4234     Возвращает "Unknown"
```

<a id="sym-1937004"></a>

## spv::FPDenormModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4238 · function

```
const char * spv::FPDenormModeToString(FPDenormMode value)
```

AST · строки 4238–4244

```
4239 Выбор ветви — switch (value)
4240   Ветка FPDenormModePreserve
4240     Возвращает "Preserve"
4241   Ветка FPDenormModeFlushToZero
4241     Возвращает "FlushToZero"
4242   Ветка default
4242     Возвращает "Unknown"
```

<a id="sym-1937005"></a>

## spv::FPOperationModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4246 · function

```
const char * spv::FPOperationModeToString(FPOperationMode value)
```

AST · строки 4246–4252

```
4247 Выбор ветви — switch (value)
4248   Ветка FPOperationModeIEEE
4248     Возвращает "IEEE"
4249   Ветка FPOperationModeALT
4249     Возвращает "ALT"
4250   Ветка default
4250     Возвращает "Unknown"
```

<a id="sym-1937006"></a>

## spv::QuantizationModesToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4254 · function

```
const char * spv::QuantizationModesToString(QuantizationModes value)
```

AST · строки 4254–4266

```
4255 Выбор ветви — switch (value)
4256   Ветка QuantizationModesTRN
4256     Возвращает "TRN"
4257   Ветка QuantizationModesTRN_ZERO
4257     Возвращает "TRN_ZERO"
4258   Ветка QuantizationModesRND
4258     Возвращает "RND"
4259   Ветка QuantizationModesRND_ZERO
4259     Возвращает "RND_ZERO"
4260   Ветка QuantizationModesRND_INF
4260     Возвращает "RND_INF"
4261   Ветка QuantizationModesRND_MIN_INF
4261     Возвращает "RND_MIN_INF"
4262   Ветка QuantizationModesRND_CONV
4262     Возвращает "RND_CONV"
4263   Ветка QuantizationModesRND_CONV_ODD
4263     Возвращает "RND_CONV_ODD"
4264   Ветка default
4264     Возвращает "Unknown"
```

<a id="sym-1937007"></a>

## spv::OverflowModesToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4268 · function

```
const char * spv::OverflowModesToString(OverflowModes value)
```

AST · строки 4268–4276

```
4269 Выбор ветви — switch (value)
4270   Ветка OverflowModesWRAP
4270     Возвращает "WRAP"
4271   Ветка OverflowModesSAT
4271     Возвращает "SAT"
4272   Ветка OverflowModesSAT_ZERO
4272     Возвращает "SAT_ZERO"
4273   Ветка OverflowModesSAT_SYM
4273     Возвращает "SAT_SYM"
4274   Ветка default
4274     Возвращает "Unknown"
```

<a id="sym-1937008"></a>

## spv::PackedVectorFormatToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4278 · function

```
const char * spv::PackedVectorFormatToString(PackedVectorFormat value)
```

AST · строки 4278–4283

```
4279 Выбор ветви — switch (value)
4280   Ветка PackedVectorFormatPackedVectorFormat4x8Bit
4280     Возвращает "PackedVectorFormat4x8Bit"
4281   Ветка default
4281     Возвращает "Unknown"
```

<a id="sym-1937009"></a>

## spv::CooperativeMatrixLayoutToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4285 · function

```
const char * spv::CooperativeMatrixLayoutToString(CooperativeMatrixLayout value)
```

AST · строки 4285–4293

```
4286 Выбор ветви — switch (value)
4287   Ветка CooperativeMatrixLayoutRowMajorKHR
4287     Возвращает "RowMajorKHR"
4288   Ветка CooperativeMatrixLayoutColumnMajorKHR
4288     Возвращает "ColumnMajorKHR"
4289   Ветка CooperativeMatrixLayoutRowBlockedInterleavedARM
4289     Возвращает "RowBlockedInterleavedARM"
4290   Ветка CooperativeMatrixLayoutColumnBlockedInterleavedARM
4290     Возвращает "ColumnBlockedInterleavedARM"
4291   Ветка default
4291     Возвращает "Unknown"
```

<a id="sym-1937010"></a>

## spv::CooperativeMatrixUseToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4295 · function

```
const char * spv::CooperativeMatrixUseToString(CooperativeMatrixUse value)
```

AST · строки 4295–4302

```
4296 Выбор ветви — switch (value)
4297   Ветка CooperativeMatrixUseMatrixAKHR
4297     Возвращает "MatrixAKHR"
4298   Ветка CooperativeMatrixUseMatrixBKHR
4298     Возвращает "MatrixBKHR"
4299   Ветка CooperativeMatrixUseMatrixAccumulatorKHR
4299     Возвращает "MatrixAccumulatorKHR"
4300   Ветка default
4300     Возвращает "Unknown"
```

<a id="sym-1937011"></a>

## spv::TensorClampModeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4304 · function

```
const char * spv::TensorClampModeToString(TensorClampMode value)
```

AST · строки 4304–4313

```
4305 Выбор ветви — switch (value)
4306   Ветка TensorClampModeUndefined
4306     Возвращает "Undefined"
4307   Ветка TensorClampModeConstant
4307     Возвращает "Constant"
4308   Ветка TensorClampModeClampToEdge
4308     Возвращает "ClampToEdge"
4309   Ветка TensorClampModeRepeat
4309     Возвращает "Repeat"
4310   Ветка TensorClampModeRepeatMirrored
4310     Возвращает "RepeatMirrored"
4311   Ветка default
4311     Возвращает "Unknown"
```

<a id="sym-1937012"></a>

## spv::InitializationModeQualifierToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4315 · function

```
const char * spv::InitializationModeQualifierToString(InitializationModeQualifier value)
```

AST · строки 4315–4321

```
4316 Выбор ветви — switch (value)
4317   Ветка InitializationModeQualifierInitOnDeviceReprogramINTEL
4317     Возвращает "InitOnDeviceReprogramINTEL"
4318   Ветка InitializationModeQualifierInitOnDeviceResetINTEL
4318     Возвращает "InitOnDeviceResetINTEL"
4319   Ветка default
4319     Возвращает "Unknown"
```

<a id="sym-1937013"></a>

## spv::HostAccessQualifierToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4323 · function

```
const char * spv::HostAccessQualifierToString(HostAccessQualifier value)
```

AST · строки 4323–4331

```
4324 Выбор ветви — switch (value)
4325   Ветка HostAccessQualifierNoneINTEL
4325     Возвращает "NoneINTEL"
4326   Ветка HostAccessQualifierReadINTEL
4326     Возвращает "ReadINTEL"
4327   Ветка HostAccessQualifierWriteINTEL
4327     Возвращает "WriteINTEL"
4328   Ветка HostAccessQualifierReadWriteINTEL
4328     Возвращает "ReadWriteINTEL"
4329   Ветка default
4329     Возвращает "Unknown"
```

<a id="sym-1937014"></a>

## spv::LoadCacheControlToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4333 · function

```
const char * spv::LoadCacheControlToString(LoadCacheControl value)
```

AST · строки 4333–4342

```
4334 Выбор ветви — switch (value)
4335   Ветка LoadCacheControlUncachedINTEL
4335     Возвращает "UncachedINTEL"
4336   Ветка LoadCacheControlCachedINTEL
4336     Возвращает "CachedINTEL"
4337   Ветка LoadCacheControlStreamingINTEL
4337     Возвращает "StreamingINTEL"
4338   Ветка LoadCacheControlInvalidateAfterReadINTEL
4338     Возвращает "InvalidateAfterReadINTEL"
4339   Ветка LoadCacheControlConstCachedINTEL
4339     Возвращает "ConstCachedINTEL"
4340   Ветка default
4340     Возвращает "Unknown"
```

<a id="sym-1937015"></a>

## spv::StoreCacheControlToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4344 · function

```
const char * spv::StoreCacheControlToString(StoreCacheControl value)
```

AST · строки 4344–4352

```
4345 Выбор ветви — switch (value)
4346   Ветка StoreCacheControlUncachedINTEL
4346     Возвращает "UncachedINTEL"
4347   Ветка StoreCacheControlWriteThroughINTEL
4347     Возвращает "WriteThroughINTEL"
4348   Ветка StoreCacheControlWriteBackINTEL
4348     Возвращает "WriteBackINTEL"
4349   Ветка StoreCacheControlStreamingINTEL
4349     Возвращает "StreamingINTEL"
4350   Ветка default
4350     Возвращает "Unknown"
```

<a id="sym-1937016"></a>

## spv::NamedMaximumNumberOfRegistersToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4354 · function

```
const char * spv::NamedMaximumNumberOfRegistersToString(NamedMaximumNumberOfRegisters value)
```

AST · строки 4354–4359

```
4355 Выбор ветви — switch (value)
4356   Ветка NamedMaximumNumberOfRegistersAutoINTEL
4356     Возвращает "AutoINTEL"
4357   Ветка default
4357     Возвращает "Unknown"
```

<a id="sym-1937017"></a>

## spv::FPEncodingToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4361 · function

```
const char * spv::FPEncodingToString(FPEncoding value)
```

AST · строки 4361–4368

```
4362 Выбор ветви — switch (value)
4363   Ветка FPEncodingBFloat16KHR
4363     Возвращает "BFloat16KHR"
4364   Ветка FPEncodingFloat8E4M3EXT
4364     Возвращает "Float8E4M3EXT"
4365   Ветка FPEncodingFloat8E5M2EXT
4365     Возвращает "Float8E5M2EXT"
4366   Ветка default
4366     Возвращает "Unknown"
```

<a id="sym-1937018"></a>

## spv::CooperativeVectorMatrixLayoutToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4370 · function

```
const char * spv::CooperativeVectorMatrixLayoutToString(CooperativeVectorMatrixLayout value)
```

AST · строки 4370–4378

```
4371 Выбор ветви — switch (value)
4372   Ветка CooperativeVectorMatrixLayoutRowMajorNV
4372     Возвращает "RowMajorNV"
4373   Ветка CooperativeVectorMatrixLayoutColumnMajorNV
4373     Возвращает "ColumnMajorNV"
4374   Ветка CooperativeVectorMatrixLayoutInferencingOptimalNV
4374     Возвращает "InferencingOptimalNV"
4375   Ветка CooperativeVectorMatrixLayoutTrainingOptimalNV
4375     Возвращает "TrainingOptimalNV"
4376   Ветка default
4376     Возвращает "Unknown"
```

<a id="sym-1937019"></a>

## spv::ComponentTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4380 · function

```
const char * spv::ComponentTypeToString(ComponentType value)
```

AST · строки 4380–4399

```
4381 Выбор ветви — switch (value)
4382   Ветка ComponentTypeFloat16NV
4382     Возвращает "Float16NV"
4383   Ветка ComponentTypeFloat32NV
4383     Возвращает "Float32NV"
4384   Ветка ComponentTypeFloat64NV
4384     Возвращает "Float64NV"
4385   Ветка ComponentTypeSignedInt8NV
4385     Возвращает "SignedInt8NV"
4386   Ветка ComponentTypeSignedInt16NV
4386     Возвращает "SignedInt16NV"
4387   Ветка ComponentTypeSignedInt32NV
4387     Возвращает "SignedInt32NV"
4388   Ветка ComponentTypeSignedInt64NV
4388     Возвращает "SignedInt64NV"
4389   Ветка ComponentTypeUnsignedInt8NV
4389     Возвращает "UnsignedInt8NV"
4390   Ветка ComponentTypeUnsignedInt16NV
4390     Возвращает "UnsignedInt16NV"
4391   Ветка ComponentTypeUnsignedInt32NV
4391     Возвращает "UnsignedInt32NV"
4392   Ветка ComponentTypeUnsignedInt64NV
4392     Возвращает "UnsignedInt64NV"
4393   Ветка ComponentTypeSignedInt8PackedNV
4393     Возвращает "SignedInt8PackedNV"
4394   Ветка ComponentTypeUnsignedInt8PackedNV
4394     Возвращает "UnsignedInt8PackedNV"
4395   Ветка ComponentTypeFloatE4M3NV
4395     Возвращает "FloatE4M3NV"
4396   Ветка ComponentTypeFloatE5M2NV
4396     Возвращает "FloatE5M2NV"
4397   Ветка default
4397     Возвращает "Unknown"
```

<a id="sym-1937020"></a>

## spv::OpToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 4401 · function

```
const char * spv::OpToString(Op value)
```

AST · строки 4401–5213

```
4402 Выбор ветви — switch (value)
4403   Ветка OpNop
4403     Возвращает "OpNop"
4404   Ветка OpUndef
4404     Возвращает "OpUndef"
4405   Ветка OpSourceContinued
4405     Возвращает "OpSourceContinued"
4406   Ветка OpSource
4406     Возвращает "OpSource"
4407   Ветка OpSourceExtension
4407     Возвращает "OpSourceExtension"
4408   Ветка OpName
4408     Возвращает "OpName"
4409   Ветка OpMemberName
4409     Возвращает "OpMemberName"
4410   Ветка OpString
4410     Возвращает "OpString"
4411   Ветка OpLine
4411     Возвращает "OpLine"
4412   Ветка OpExtension
4412     Возвращает "OpExtension"
4413   Ветка OpExtInstImport
4413     Возвращает "OpExtInstImport"
4414   Ветка OpExtInst
4414     Возвращает "OpExtInst"
4415   Ветка OpMemoryModel
4415     Возвращает "OpMemoryModel"
4416   Ветка OpEntryPoint
4416     Возвращает "OpEntryPoint"
4417   Ветка OpExecutionMode
4417     Возвращает "OpExecutionMode"
4418   Ветка OpCapability
4418     Возвращает "OpCapability"
4419   Ветка OpTypeVoid
4419     Возвращает "OpTypeVoid"
4420   Ветка OpTypeBool
4420     Возвращает "OpTypeBool"
4421   Ветка OpTypeInt
4421     Возвращает "OpTypeInt"
4422   Ветка OpTypeFloat
4422     Возвращает "OpTypeFloat"
4423   Ветка OpTypeVector
4423     Возвращает "OpTypeVector"
4424   Ветка OpTypeMatrix
4424     Возвращает "OpTypeMatrix"
4425   Ветка OpTypeImage
4425     Возвращает "OpTypeImage"
4426   Ветка OpTypeSampler
4426     Возвращает "OpTypeSampler"
4427   Ветка OpTypeSampledImage
4427     Возвращает "OpTypeSampledImage"
4428   Ветка OpTypeArray
4428     Возвращает "OpTypeArray"
4429   Ветка OpTypeRuntimeArray
4429     Возвращает "OpTypeRuntimeArray"
4430   Ветка OpTypeStruct
4430     Возвращает "OpTypeStruct"
4431   Ветка OpTypeOpaque
4431     Возвращает "OpTypeOpaque"
4432   Ветка OpTypePointer
4432     Возвращает "OpTypePointer"
4433   Ветка OpTypeFunction
4433     Возвращает "OpTypeFunction"
4434   Ветка OpTypeEvent
4434     Возвращает "OpTypeEvent"
4435   Ветка OpTypeDeviceEvent
4435     Возвращает "OpTypeDeviceEvent"
4436   Ветка OpTypeReserveId
4436     Возвращает "OpTypeReserveId"
4437   Ветка OpTypeQueue
4437     Возвращает "OpTypeQueue"
4438   Ветка OpTypePipe
4438     Возвращает "OpTypePipe"
4439   Ветка OpTypeForwardPointer
4439     Возвращает "OpTypeForwardPointer"
4440   Ветка OpConstantTrue
4440     Возвращает "OpConstantTrue"
4441   Ветка OpConstantFalse
4441     Возвращает "OpConstantFalse"
4442   Ветка OpConstant
4442     Возвращает "OpConstant"
4443   Ветка OpConstantComposite
4443     Возвращает "OpConstantComposite"
4444   Ветка OpConstantSampler
4444     Возвращает "OpConstantSampler"
4445   Ветка OpConstantNull
4445     Возвращает "OpConstantNull"
4446   Ветка OpSpecConstantTrue
4446     Возвращает "OpSpecConstantTrue"
4447   Ветка OpSpecConstantFalse
4447     Возвращает "OpSpecConstantFalse"
4448   Ветка OpSpecConstant
4448     Возвращает "OpSpecConstant"
4449   Ветка OpSpecConstantComposite
4449     Возвращает "OpSpecConstantComposite"
4450   Ветка OpSpecConstantOp
4450     Возвращает "OpSpecConstantOp"
4451   Ветка OpFunction
4451     Возвращает "OpFunction"
4452   Ветка OpFunctionParameter
4452     Возвращает "OpFunctionParameter"
4453   Ветка OpFunctionEnd
4453     Возвращает "OpFunctionEnd"
4454   Ветка OpFunctionCall
4454     Возвращает "OpFunctionCall"
4455   Ветка OpVariable
4455     Возвращает "OpVariable"
4456   Ветка OpImageTexelPointer
4456     Возвращает "OpImageTexelPointer"
4457   Ветка OpLoad
4457     Возвращает "OpLoad"
4458   Ветка OpStore
4458     Возвращает "OpStore"
4459   Ветка OpCopyMemory
4459     Возвращает "OpCopyMemory"
4460   Ветка OpCopyMemorySized
4460     Возвращает "OpCopyMemorySized"
4461   Ветка OpAccessChain
4461     Возвращает "OpAccessChain"
4462   Ветка OpInBoundsAccessChain
4462     Возвращает "OpInBoundsAccessChain"
4463   Ветка OpPtrAccessChain
4463     Возвращает "OpPtrAccessChain"
4464   Ветка OpArrayLength
4464     Возвращает "OpArrayLength"
4465   Ветка OpGenericPtrMemSemantics
4465     Возвращает "OpGenericPtrMemSemantics"
4466   Ветка OpInBoundsPtrAccessChain
4466     Возвращает "OpInBoundsPtrAccessChain"
4467   Ветка OpDecorate
4467     Возвращает "OpDecorate"
4468   Ветка OpMemberDecorate
4468     Возвращает "OpMemberDecorate"
4469   Ветка OpDecorationGroup
4469     Возвращает "OpDecorationGroup"
4470   Ветка OpGroupDecorate
4470     Возвращает "OpGroupDecorate"
4471   Ветка OpGroupMemberDecorate
4471     Возвращает "OpGroupMemberDecorate"
4472   Ветка OpVectorExtractDynamic
4472     Возвращает "OpVectorExtractDynamic"
4473   Ветка OpVectorInsertDynamic
4473     Возвращает "OpVectorInsertDynamic"
4474   Ветка OpVectorShuffle
4474     Возвращает "OpVectorShuffle"
4475   Ветка OpCompositeConstruct
4475     Возвращает "OpCompositeConstruct"
4476   Ветка OpCompositeExtract
4476     Возвращает "OpCompositeExtract"
4477   Ветка OpCompositeInsert
4477     Возвращает "OpCompositeInsert"
4478   Ветка OpCopyObject
4478     Возвращает "OpCopyObject"
4479   Ветка OpTranspose
4479     Возвращает "OpTranspose"
4480   Ветка OpSampledImage
4480     Возвращает "OpSampledImage"
4481   Ветка OpImageSampleImplicitLod
4481     Возвращает "OpImageSampleImplicitLod"
4482   Ветка OpImageSampleExplicitLod
4482     Возвращает "OpImageSampleExplicitLod"
4483   Ветка OpImageSampleDrefImplicitLod
4483     Возвращает "OpImageSampleDrefImplicitLod"
4484   Ветка OpImageSampleDrefExplicitLod
4484     Возвращает "OpImageSampleDrefExplicitLod"
4485   Ветка OpImageSampleProjImplicitLod
4485     Возвращает "OpImageSampleProjImplicitLod"
4486   Ветка OpImageSampleProjExplicitLod
4486     Возвращает "OpImageSampleProjExplicitLod"
4487   Ветка OpImageSampleProjDrefImplicitLod
4487     Возвращает "OpImageSampleProjDrefImplicitLod"
4488   Ветка OpImageSampleProjDrefExplicitLod
4488     Возвращает "OpImageSampleProjDrefExplicitLod"
4489   Ветка OpImageFetch
4489     Возвращает "OpImageFetch"
4490   Ветка OpImageGather
4490     Возвращает "OpImageGather"
4491   Ветка OpImageDrefGather
4491     Возвращает "OpImageDrefGather"
4492   Ветка OpImageRead
4492     Возвращает "OpImageRead"
4493   Ветка OpImageWrite
4493     Возвращает "OpImageWrite"
4494   Ветка OpImage
4494     Возвращает "OpImage"
4495   Ветка OpImageQueryFormat
4495     Возвращает "OpImageQueryFormat"
4496   Ветка OpImageQueryOrder
4496     Возвращает "OpImageQueryOrder"
4497   Ветка OpImageQuerySizeLod
4497     Возвращает "OpImageQuerySizeLod"
4498   Ветка OpImageQuerySize
4498     Возвращает "OpImageQuerySize"
4499   Ветка OpImageQueryLod
4499     Возвращает "OpImageQueryLod"
4500   Ветка OpImageQueryLevels
4500     Возвращает "OpImageQueryLevels"
4501   Ветка OpImageQuerySamples
4501     Возвращает "OpImageQuerySamples"
4502   Ветка OpConvertFToU
4502     Возвращает "OpConvertFToU"
4503   Ветка OpConvertFToS
4503     Возвращает "OpConvertFToS"
4504   Ветка OpConvertSToF
4504     Возвращает "OpConvertSToF"
4505   Ветка OpConvertUToF
4505     Возвращает "OpConvertUToF"
4506   Ветка OpUConvert
4506     Возвращает "OpUConvert"
4507   Ветка OpSConvert
4507     Возвращает "OpSConvert"
4508   Ветка OpFConvert
4508     Возвращает "OpFConvert"
4509   Ветка OpQuantizeToF16
4509     Возвращает "OpQuantizeToF16"
4510   Ветка OpConvertPtrToU
4510     Возвращает "OpConvertPtrToU"
4511   Ветка OpSatConvertSToU
4511     Возвращает "OpSatConvertSToU"
4512   Ветка OpSatConvertUToS
4512     Возвращает "OpSatConvertUToS"
4513   Ветка OpConvertUToPtr
4513     Возвращает "OpConvertUToPtr"
4514   Ветка OpPtrCastToGeneric
4514     Возвращает "OpPtrCastToGeneric"
4515   Ветка OpGenericCastToPtr
4515     Возвращает "OpGenericCastToPtr"
4516   Ветка OpGenericCastToPtrExplicit
4516     Возвращает "OpGenericCastToPtrExplicit"
4517   Ветка OpBitcast
4517     Возвращает "OpBitcast"
4518   Ветка OpSNegate
4518     Возвращает "OpSNegate"
4519   Ветка OpFNegate
4519     Возвращает "OpFNegate"
4520   Ветка OpIAdd
4520     Возвращает "OpIAdd"
4521   Ветка OpFAdd
4521     Возвращает "OpFAdd"
4522   Ветка OpISub
4522     Возвращает "OpISub"
4523   Ветка OpFSub
4523     Возвращает "OpFSub"
4524   Ветка OpIMul
4524     Возвращает "OpIMul"
4525   Ветка OpFMul
4525     Возвращает "OpFMul"
4526   Ветка OpUDiv
4526     Возвращает "OpUDiv"
4527   Ветка OpSDiv
4527     Возвращает "OpSDiv"
4528   Ветка OpFDiv
4528     Возвращает "OpFDiv"
4529   Ветка OpUMod
4529     Возвращает "OpUMod"
4530   Ветка OpSRem
4530     Возвращает "OpSRem"
4531   Ветка OpSMod
4531     Возвращает "OpSMod"
4532   Ветка OpFRem
4532     Возвращает "OpFRem"
4533   Ветка OpFMod
4533     Возвращает "OpFMod"
4534   Ветка OpVectorTimesScalar
4534     Возвращает "OpVectorTimesScalar"
4535   Ветка OpMatrixTimesScalar
4535     Возвращает "OpMatrixTimesScalar"
4536   Ветка OpVectorTimesMatrix
4536     Возвращает "OpVectorTimesMatrix"
4537   Ветка OpMatrixTimesVector
4537     Возвращает "OpMatrixTimesVector"
4538   Ветка OpMatrixTimesMatrix
4538     Возвращает "OpMatrixTimesMatrix"
4539   Ветка OpOuterProduct
4539     Возвращает "OpOuterProduct"
4540   Ветка OpDot
4540     Возвращает "OpDot"
4541   Ветка OpIAddCarry
4541     Возвращает "OpIAddCarry"
4542   Ветка OpISubBorrow
4542     Возвращает "OpISubBorrow"
4543   Ветка OpUMulExtended
4543     Возвращает "OpUMulExtended"
4544   Ветка OpSMulExtended
4544     Возвращает "OpSMulExtended"
4545   Ветка OpAny
4545     Возвращает "OpAny"
4546   Ветка OpAll
4546     Возвращает "OpAll"
4547   Ветка OpIsNan
4547     Возвращает "OpIsNan"
4548   Ветка OpIsInf
4548     Возвращает "OpIsInf"
4549   Ветка OpIsFinite
4549     Возвращает "OpIsFinite"
4550   Ветка OpIsNormal
4550     Возвращает "OpIsNormal"
4551   Ветка OpSignBitSet
4551     Возвращает "OpSignBitSet"
4552   Ветка OpLessOrGreater
4552     Возвращает "OpLessOrGreater"
4553   Ветка OpOrdered
4553     Возвращает "OpOrdered"
4554   Ветка OpUnordered
4554     Возвращает "OpUnordered"
4555   Ветка OpLogicalEqual
4555     Возвращает "OpLogicalEqual"
4556   Ветка OpLogicalNotEqual
4556     Возвращает "OpLogicalNotEqual"
4557   Ветка OpLogicalOr
4557     Возвращает "OpLogicalOr"
4558   Ветка OpLogicalAnd
4558     Возвращает "OpLogicalAnd"
4559   Ветка OpLogicalNot
4559     Возвращает "OpLogicalNot"
4560   Ветка OpSelect
4560     Возвращает "OpSelect"
4561   Ветка OpIEqual
4561     Возвращает "OpIEqual"
4562   Ветка OpINotEqual
4562     Возвращает "OpINotEqual"
4563   Ветка OpUGreaterThan
4563     Возвращает "OpUGreaterThan"
4564   Ветка OpSGreaterThan
4564     Возвращает "OpSGreaterThan"
4565   Ветка OpUGreaterThanEqual
4565     Возвращает "OpUGreaterThanEqual"
4566   Ветка OpSGreaterThanEqual
4566     Возвращает "OpSGreaterThanEqual"
4567   Ветка OpULessThan
4567     Возвращает "OpULessThan"
4568   Ветка OpSLessThan
4568     Возвращает "OpSLessThan"
4569   Ветка OpULessThanEqual
4569     Возвращает "OpULessThanEqual"
4570   Ветка OpSLessThanEqual
4570     Возвращает "OpSLessThanEqual"
4571   Ветка OpFOrdEqual
4571     Возвращает "OpFOrdEqual"
4572   Ветка OpFUnordEqual
4572     Возвращает "OpFUnordEqual"
4573   Ветка OpFOrdNotEqual
4573     Возвращает "OpFOrdNotEqual"
4574   Ветка OpFUnordNotEqual
4574     Возвращает "OpFUnordNotEqual"
4575   Ветка OpFOrdLessThan
4575     Возвращает "OpFOrdLessThan"
4576   Ветка OpFUnordLessThan
4576     Возвращает "OpFUnordLessThan"
4577   Ветка OpFOrdGreaterThan
4577     Возвращает "OpFOrdGreaterThan"
4578   Ветка OpFUnordGreaterThan
4578     Возвращает "OpFUnordGreaterThan"
4579   Ветка OpFOrdLessThanEqual
4579     Возвращает "OpFOrdLessThanEqual"
4580   Ветка OpFUnordLessThanEqual
4580     Возвращает "OpFUnordLessThanEqual"
4581   Ветка OpFOrdGreaterThanEqual
4581     Возвращает "OpFOrdGreaterThanEqual"
4582   Ветка OpFUnordGreaterThanEqual
4582     Возвращает "OpFUnordGreaterThanEqual"
4583   Ветка OpShiftRightLogical
4583     Возвращает "OpShiftRightLogical"
4584   Ветка OpShiftRightArithmetic
4584     Возвращает "OpShiftRightArithmetic"
4585   Ветка OpShiftLeftLogical
4585     Возвращает "OpShiftLeftLogical"
4586   Ветка OpBitwiseOr
4586     Возвращает "OpBitwiseOr"
4587   Ветка OpBitwiseXor
4587     Возвращает "OpBitwiseXor"
4588   Ветка OpBitwiseAnd
4588     Возвращает "OpBitwiseAnd"
4589   Ветка OpNot
4589     Возвращает "OpNot"
4590   Ветка OpBitFieldInsert
4590     Возвращает "OpBitFieldInsert"
4591   Ветка OpBitFieldSExtract
4591     Возвращает "OpBitFieldSExtract"
4592   Ветка OpBitFieldUExtract
4592     Возвращает "OpBitFieldUExtract"
4593   Ветка OpBitReverse
4593     Возвращает "OpBitReverse"
4594   Ветка OpBitCount
4594     Возвращает "OpBitCount"
4595   Ветка OpDPdx
4595     Возвращает "OpDPdx"
4596   Ветка OpDPdy
4596     Возвращает "OpDPdy"
4597   Ветка OpFwidth
4597     Возвращает "OpFwidth"
4598   Ветка OpDPdxFine
4598     Возвращает "OpDPdxFine"
4599   Ветка OpDPdyFine
4599     Возвращает "OpDPdyFine"
4600   Ветка OpFwidthFine
4600     Возвращает "OpFwidthFine"
4601   Ветка OpDPdxCoarse
4601     Возвращает "OpDPdxCoarse"
4602   Ветка OpDPdyCoarse
4602     Возвращает "OpDPdyCoarse"
4603   Ветка OpFwidthCoarse
4603     Возвращает "OpFwidthCoarse"
4604   Ветка OpEmitVertex
4604     Возвращает "OpEmitVertex"
4605   Ветка OpEndPrimitive
4605     Возвращает "OpEndPrimitive"
4606   Ветка OpEmitStreamVertex
4606     Возвращает "OpEmitStreamVertex"
4607   Ветка OpEndStreamPrimitive
4607     Возвращает "OpEndStreamPrimitive"
4608   Ветка OpControlBarrier
4608     Возвращает "OpControlBarrier"
4609   Ветка OpMemoryBarrier
4609     Возвращает "OpMemoryBarrier"
4610   Ветка OpAtomicLoad
4610     Возвращает "OpAtomicLoad"
4611   Ветка OpAtomicStore
4611     Возвращает "OpAtomicStore"
4612   Ветка OpAtomicExchange
4612     Возвращает "OpAtomicExchange"
4613   Ветка OpAtomicCompareExchange
4613     Возвращает "OpAtomicCompareExchange"
4614   Ветка OpAtomicCompareExchangeWeak
4614     Возвращает "OpAtomicCompareExchangeWeak"
4615   Ветка OpAtomicIIncrement
4615     Возвращает "OpAtomicIIncrement"
4616   Ветка OpAtomicIDecrement
4616     Возвращает "OpAtomicIDecrement"
4617   Ветка OpAtomicIAdd
4617     Возвращает "OpAtomicIAdd"
4618   Ветка OpAtomicISub
4618     Возвращает "OpAtomicISub"
4619   Ветка OpAtomicSMin
4619     Возвращает "OpAtomicSMin"
4620   Ветка OpAtomicUMin
4620     Возвращает "OpAtomicUMin"
4621   Ветка OpAtomicSMax
4621     Возвращает "OpAtomicSMax"
4622   Ветка OpAtomicUMax
4622     Возвращает "OpAtomicUMax"
4623   Ветка OpAtomicAnd
4623     Возвращает "OpAtomicAnd"
4624   Ветка OpAtomicOr
4624     Возвращает "OpAtomicOr"
4625   Ветка OpAtomicXor
4625     Возвращает "OpAtomicXor"
4626   Ветка OpPhi
4626     Возвращает "OpPhi"
4627   Ветка OpLoopMerge
4627     Возвращает "OpLoopMerge"
4628   Ветка OpSelectionMerge
4628     Возвращает "OpSelectionMerge"
4629   Ветка OpLabel
4629     Возвращает "OpLabel"
4630   Ветка OpBranch
4630     Возвращает "OpBranch"
4631   Ветка OpBranchConditional
4631     Возвращает "OpBranchConditional"
4632   Ветка OpSwitch
4632     Возвращает "OpSwitch"
4633   Ветка OpKill
4633     Возвращает "OpKill"
4634   Ветка OpReturn
4634     Возвращает "OpReturn"
4635   Ветка OpReturnValue
4635     Возвращает "OpReturnValue"
4636   Ветка OpUnreachable
4636     Возвращает "OpUnreachable"
4637   Ветка OpLifetimeStart
4637     Возвращает "OpLifetimeStart"
4638   Ветка OpLifetimeStop
4638     Возвращает "OpLifetimeStop"
4639   Ветка OpGroupAsyncCopy
4639     Возвращает "OpGroupAsyncCopy"
4640   Ветка OpGroupWaitEvents
4640     Возвращает "OpGroupWaitEvents"
4641   Ветка OpGroupAll
4641     Возвращает "OpGroupAll"
4642   Ветка OpGroupAny
4642     Возвращает "OpGroupAny"
4643   Ветка OpGroupBroadcast
4643     Возвращает "OpGroupBroadcast"
4644   Ветка OpGroupIAdd
4644     Возвращает "OpGroupIAdd"
4645   Ветка OpGroupFAdd
4645     Возвращает "OpGroupFAdd"
4646   Ветка OpGroupFMin
4646     Возвращает "OpGroupFMin"
4647   Ветка OpGroupUMin
4647     Возвращает "OpGroupUMin"
4648   Ветка OpGroupSMin
4648     Возвращает "OpGroupSMin"
4649   Ветка OpGroupFMax
4649     Возвращает "OpGroupFMax"
4650   Ветка OpGroupUMax
4650     Возвращает "OpGroupUMax"
4651   Ветка OpGroupSMax
4651     Возвращает "OpGroupSMax"
4652   Ветка OpReadPipe
4652     Возвращает "OpReadPipe"
4653   Ветка OpWritePipe
4653     Возвращает "OpWritePipe"
4654   Ветка OpReservedReadPipe
4654     Возвращает "OpReservedReadPipe"
4655   Ветка OpReservedWritePipe
4655     Возвращает "OpReservedWritePipe"
4656   Ветка OpReserveReadPipePackets
4656     Возвращает "OpReserveReadPipePackets"
4657   Ветка OpReserveWritePipePackets
4657     Возвращает "OpReserveWritePipePackets"
4658   Ветка OpCommitReadPipe
4658     Возвращает "OpCommitReadPipe"
4659   Ветка OpCommitWritePipe
4659     Возвращает "OpCommitWritePipe"
4660   Ветка OpIsValidReserveId
4660     Возвращает "OpIsValidReserveId"
4661   Ветка OpGetNumPipePackets
4661     Возвращает "OpGetNumPipePackets"
4662   Ветка OpGetMaxPipePackets
4662     Возвращает "OpGetMaxPipePackets"
4663   Ветка OpGroupReserveReadPipePackets
4663     Возвращает "OpGroupReserveReadPipePackets"
4664   Ветка OpGroupReserveWritePipePackets
4664     Возвращает "OpGroupReserveWritePipePackets"
4665   Ветка OpGroupCommitReadPipe
4665     Возвращает "OpGroupCommitReadPipe"
4666   Ветка OpGroupCommitWritePipe
4666     Возвращает "OpGroupCommitWritePipe"
4667   Ветка OpEnqueueMarker
4667     Возвращает "OpEnqueueMarker"
4668   Ветка OpEnqueueKernel
4668     Возвращает "OpEnqueueKernel"
4669   Ветка OpGetKernelNDrangeSubGroupCount
4669     Возвращает "OpGetKernelNDrangeSubGroupCount"
4670   Ветка OpGetKernelNDrangeMaxSubGroupSize
4670     Возвращает "OpGetKernelNDrangeMaxSubGroupSize"
4671   Ветка OpGetKernelWorkGroupSize
4671     Возвращает "OpGetKernelWorkGroupSize"
4672   Ветка OpGetKernelPreferredWorkGroupSizeMultiple
4672     Возвращает "OpGetKernelPreferredWorkGroupSizeMultiple"
4673   Ветка OpRetainEvent
4673     Возвращает "OpRetainEvent"
4674   Ветка OpReleaseEvent
4674     Возвращает "OpReleaseEvent"
4675   Ветка OpCreateUserEvent
4675     Возвращает "OpCreateUserEvent"
4676   Ветка OpIsValidEvent
4676     Возвращает "OpIsValidEvent"
4677   Ветка OpSetUserEventStatus
4677     Возвращает "OpSetUserEventStatus"
4678   Ветка OpCaptureEventProfilingInfo
4678     Возвращает "OpCaptureEventProfilingInfo"
4679   Ветка OpGetDefaultQueue
4679     Возвращает "OpGetDefaultQueue"
4680   Ветка OpBuildNDRange
4680     Возвращает "OpBuildNDRange"
4681   Ветка OpImageSparseSampleImplicitLod
4681     Возвращает "OpImageSparseSampleImplicitLod"
4682   Ветка OpImageSparseSampleExplicitLod
4682     Возвращает "OpImageSparseSampleExplicitLod"
4683   Ветка OpImageSparseSampleDrefImplicitLod
4683     Возвращает "OpImageSparseSampleDrefImplicitLod"
4684   Ветка OpImageSparseSampleDrefExplicitLod
4684     Возвращает "OpImageSparseSampleDrefExplicitLod"
4685   Ветка OpImageSparseSampleProjImplicitLod
4685     Возвращает "OpImageSparseSampleProjImplicitLod"
4686   Ветка OpImageSparseSampleProjExplicitLod
4686     Возвращает "OpImageSparseSampleProjExplicitLod"
4687   Ветка OpImageSparseSampleProjDrefImplicitLod
4687     Возвращает "OpImageSparseSampleProjDrefImplicitLod"
4688   Ветка OpImageSparseSampleProjDrefExplicitLod
4688     Возвращает "OpImageSparseSampleProjDrefExplicitLod"
4689   Ветка OpImageSparseFetch
4689     Возвращает "OpImageSparseFetch"
4690   Ветка OpImageSparseGather
4690     Возвращает "OpImageSparseGather"
4691   Ветка OpImageSparseDrefGather
4691     Возвращает "OpImageSparseDrefGather"
4692   Ветка OpImageSparseTexelsResident
4692     Возвращает "OpImageSparseTexelsResident"
4693   Ветка OpNoLine
4693     Возвращает "OpNoLine"
4694   Ветка OpAtomicFlagTestAndSet
4694     Возвращает "OpAtomicFlagTestAndSet"
4695   Ветка OpAtomicFlagClear
4695     Возвращает "OpAtomicFlagClear"
4696   Ветка OpImageSparseRead
4696     Возвращает "OpImageSparseRead"
4697   Ветка OpSizeOf
4697     Возвращает "OpSizeOf"
4698   Ветка OpTypePipeStorage
4698     Возвращает "OpTypePipeStorage"
4699   Ветка OpConstantPipeStorage
4699     Возвращает "OpConstantPipeStorage"
4700   Ветка OpCreatePipeFromPipeStorage
4700     Возвращает "OpCreatePipeFromPipeStorage"
4701   Ветка OpGetKernelLocalSizeForSubgroupCount
4701     Возвращает "OpGetKernelLocalSizeForSubgroupCount"
4702   Ветка OpGetKernelMaxNumSubgroups
4702     Возвращает "OpGetKernelMaxNumSubgroups"
4703   Ветка OpTypeNamedBarrier
4703     Возвращает "OpTypeNamedBarrier"
4704   Ветка OpNamedBarrierInitialize
4704     Возвращает "OpNamedBarrierInitialize"
4705   Ветка OpMemoryNamedBarrier
4705     Возвращает "OpMemoryNamedBarrier"
4706   Ветка OpModuleProcessed
4706     Возвращает "OpModuleProcessed"
4707   Ветка OpExecutionModeId
4707     Возвращает "OpExecutionModeId"
4708   Ветка OpDecorateId
4708     Возвращает "OpDecorateId"
4709   Ветка OpGroupNonUniformElect
4709     Возвращает "OpGroupNonUniformElect"
4710   Ветка OpGroupNonUniformAll
4710     Возвращает "OpGroupNonUniformAll"
4711   Ветка OpGroupNonUniformAny
4711     Возвращает "OpGroupNonUniformAny"
4712   Ветка OpGroupNonUniformAllEqual
4712     Возвращает "OpGroupNonUniformAllEqual"
4713   Ветка OpGroupNonUniformBroadcast
4713     Возвращает "OpGroupNonUniformBroadcast"
4714   Ветка OpGroupNonUniformBroadcastFirst
4714     Возвращает "OpGroupNonUniformBroadcastFirst"
4715   Ветка OpGroupNonUniformBallot
4715     Возвращает "OpGroupNonUniformBallot"
4716   Ветка OpGroupNonUniformInverseBallot
4716     Возвращает "OpGroupNonUniformInverseBallot"
4717   Ветка OpGroupNonUniformBallotBitExtract
4717     Возвращает "OpGroupNonUniformBallotBitExtract"
4718   Ветка OpGroupNonUniformBallotBitCount
4718     Возвращает "OpGroupNonUniformBallotBitCount"
4719   Ветка OpGroupNonUniformBallotFindLSB
4719     Возвращает "OpGroupNonUniformBallotFindLSB"
4720   Ветка OpGroupNonUniformBallotFindMSB
4720     Возвращает "OpGroupNonUniformBallotFindMSB"
4721   Ветка OpGroupNonUniformShuffle
4721     Возвращает "OpGroupNonUniformShuffle"
4722   Ветка OpGroupNonUniformShuffleXor
4722     Возвращает "OpGroupNonUniformShuffleXor"
4723   Ветка OpGroupNonUniformShuffleUp
4723     Возвращает "OpGroupNonUniformShuffleUp"
4724   Ветка OpGroupNonUniformShuffleDown
4724     Возвращает "OpGroupNonUniformShuffleDown"
4725   Ветка OpGroupNonUniformIAdd
4725     Возвращает "OpGroupNonUniformIAdd"
4726   Ветка OpGroupNonUniformFAdd
4726     Возвращает "OpGroupNonUniformFAdd"
4727   Ветка OpGroupNonUniformIMul
4727     Возвращает "OpGroupNonUniformIMul"
4728   Ветка OpGroupNonUniformFMul
4728     Возвращает "OpGroupNonUniformFMul"
4729   Ветка OpGroupNonUniformSMin
4729     Возвращает "OpGroupNonUniformSMin"
4730   Ветка OpGroupNonUniformUMin
4730     Возвращает "OpGroupNonUniformUMin"
4731   Ветка OpGroupNonUniformFMin
4731     Возвращает "OpGroupNonUniformFMin"
4732   Ветка OpGroupNonUniformSMax
4732     Возвращает "OpGroupNonUniformSMax"
4733   Ветка OpGroupNonUniformUMax
4733     Возвращает "OpGroupNonUniformUMax"
4734   Ветка OpGroupNonUniformFMax
4734     Возвращает "OpGroupNonUniformFMax"
4735   Ветка OpGroupNonUniformBitwiseAnd
4735     Возвращает "OpGroupNonUniformBitwiseAnd"
4736   Ветка OpGroupNonUniformBitwiseOr
4736     Возвращает "OpGroupNonUniformBitwiseOr"
4737   Ветка OpGroupNonUniformBitwiseXor
4737     Возвращает "OpGroupNonUniformBitwiseXor"
4738   Ветка OpGroupNonUniformLogicalAnd
4738     Возвращает "OpGroupNonUniformLogicalAnd"
4739   Ветка OpGroupNonUniformLogicalOr
4739     Возвращает "OpGroupNonUniformLogicalOr"
4740   Ветка OpGroupNonUniformLogicalXor
4740     Возвращает "OpGroupNonUniformLogicalXor"
4741   Ветка OpGroupNonUniformQuadBroadcast
4741     Возвращает "OpGroupNonUniformQuadBroadcast"
4742   Ветка OpGroupNonUniformQuadSwap
4742     Возвращает "OpGroupNonUniformQuadSwap"
4743   Ветка OpCopyLogical
4743     Возвращает "OpCopyLogical"
4744   Ветка OpPtrEqual
4744     Возвращает "OpPtrEqual"
4745   Ветка OpPtrNotEqual
4745     Возвращает "OpPtrNotEqual"
4746   Ветка OpPtrDiff
4746     Возвращает "OpPtrDiff"
4747   Ветка OpColorAttachmentReadEXT
4747     Возвращает "OpColorAttachmentReadEXT"
4748   Ветка OpDepthAttachmentReadEXT
4748     Возвращает "OpDepthAttachmentReadEXT"
4749   Ветка OpStencilAttachmentReadEXT
4749     Возвращает "OpStencilAttachmentReadEXT"
4750   Ветка OpTypeTensorARM
4750     Возвращает "OpTypeTensorARM"
4751   Ветка OpTensorReadARM
4751     Возвращает "OpTensorReadARM"
4752   Ветка OpTensorWriteARM
4752     Возвращает "OpTensorWriteARM"
4753   Ветка OpTensorQuerySizeARM
4753     Возвращает "OpTensorQuerySizeARM"
4754   Ветка OpGraphConstantARM
4754     Возвращает "OpGraphConstantARM"
4755   Ветка OpGraphEntryPointARM
4755     Возвращает "OpGraphEntryPointARM"
4756   Ветка OpGraphARM
4756     Возвращает "OpGraphARM"
4757   Ветка OpGraphInputARM
4757     Возвращает "OpGraphInputARM"
4758   Ветка OpGraphSetOutputARM
4758     Возвращает "OpGraphSetOutputARM"
4759   Ветка OpGraphEndARM
4759     Возвращает "OpGraphEndARM"
4760   Ветка OpTypeGraphARM
4760     Возвращает "OpTypeGraphARM"
4761   Ветка OpTerminateInvocation
4761     Возвращает "OpTerminateInvocation"
4762   Ветка OpTypeUntypedPointerKHR
4762     Возвращает "OpTypeUntypedPointerKHR"
4763   Ветка OpUntypedVariableKHR
4763     Возвращает "OpUntypedVariableKHR"
4764   Ветка OpUntypedAccessChainKHR
4764     Возвращает "OpUntypedAccessChainKHR"
4765   Ветка OpUntypedInBoundsAccessChainKHR
4765     Возвращает "OpUntypedInBoundsAccessChainKHR"
4766   Ветка OpSubgroupBallotKHR
4766     Возвращает "OpSubgroupBallotKHR"
4767   Ветка OpSubgroupFirstInvocationKHR
4767     Возвращает "OpSubgroupFirstInvocationKHR"
4768   Ветка OpUntypedPtrAccessChainKHR
4768     Возвращает "OpUntypedPtrAccessChainKHR"
4769   Ветка OpUntypedInBoundsPtrAccessChainKHR
4769     Возвращает "OpUntypedInBoundsPtrAccessChainKHR"
4770   Ветка OpUntypedArrayLengthKHR
4770     Возвращает "OpUntypedArrayLengthKHR"
4771   Ветка OpUntypedPrefetchKHR
4771     Возвращает "OpUntypedPrefetchKHR"
4772   Ветка OpSubgroupAllKHR
4772     Возвращает "OpSubgroupAllKHR"
4773   Ветка OpSubgroupAnyKHR
4773     Возвращает "OpSubgroupAnyKHR"
4774   Ветка OpSubgroupAllEqualKHR
4774     Возвращает "OpSubgroupAllEqualKHR"
4775   Ветка OpGroupNonUniformRotateKHR
4775     Возвращает "OpGroupNonUniformRotateKHR"
4776   Ветка OpSubgroupReadInvocationKHR
4776     Возвращает "OpSubgroupReadInvocationKHR"
4777   Ветка OpExtInstWithForwardRefsKHR
4777     Возвращает "OpExtInstWithForwardRefsKHR"
4778   Ветка OpTraceRayKHR
4778     Возвращает "OpTraceRayKHR"
4779   Ветка OpExecuteCallableKHR
4779     Возвращает "OpExecuteCallableKHR"
4780   Ветка OpConvertUToAccelerationStructureKHR
4780     Возвращает "OpConvertUToAccelerationStructureKHR"
4781   Ветка OpIgnoreIntersectionKHR
4781     Возвращает "OpIgnoreIntersectionKHR"
4782   Ветка OpTerminateRayKHR
4782     Возвращает "OpTerminateRayKHR"
4783   Ветка OpSDot
4783     Возвращает "OpSDot"
4784   Ветка OpUDot
4784     Возвращает "OpUDot"
4785   Ветка OpSUDot
4785     Возвращает "OpSUDot"
4786   Ветка OpSDotAccSat
4786     Возвращает "OpSDotAccSat"
4787   Ветка OpUDotAccSat
4787     Возвращает "OpUDotAccSat"
4788   Ветка OpSUDotAccSat
4788     Возвращает "OpSUDotAccSat"
4789   Ветка OpTypeCooperativeMatrixKHR
4789     Возвращает "OpTypeCooperativeMatrixKHR"
4790   Ветка OpCooperativeMatrixLoadKHR
4790     Возвращает "OpCooperativeMatrixLoadKHR"
4791   Ветка OpCooperativeMatrixStoreKHR
4791     Возвращает "OpCooperativeMatrixStoreKHR"
4792   Ветка OpCooperativeMatrixMulAddKHR
4792     Возвращает "OpCooperativeMatrixMulAddKHR"
4793   Ветка OpCooperativeMatrixLengthKHR
4793     Возвращает "OpCooperativeMatrixLengthKHR"
4794   Ветка OpConstantCompositeReplicateEXT
4794     Возвращает "OpConstantCompositeReplicateEXT"
4795   Ветка OpSpecConstantCompositeReplicateEXT
4795     Возвращает "OpSpecConstantCompositeReplicateEXT"
4796   Ветка OpCompositeConstructReplicateEXT
4796     Возвращает "OpCompositeConstructReplicateEXT"
4797   Ветка OpTypeRayQueryKHR
4797     Возвращает "OpTypeRayQueryKHR"
4798   Ветка OpRayQueryInitializeKHR
4798     Возвращает "OpRayQueryInitializeKHR"
4799   Ветка OpRayQueryTerminateKHR
4799     Возвращает "OpRayQueryTerminateKHR"
4800   Ветка OpRayQueryGenerateIntersectionKHR
4800     Возвращает "OpRayQueryGenerateIntersectionKHR"
4801   Ветка OpRayQueryConfirmIntersectionKHR
4801     Возвращает "OpRayQueryConfirmIntersectionKHR"
4802   Ветка OpRayQueryProceedKHR
4802     Возвращает "OpRayQueryProceedKHR"
4803   Ветка OpRayQueryGetIntersectionTypeKHR
4803     Возвращает "OpRayQueryGetIntersectionTypeKHR"
4804   Ветка OpImageSampleWeightedQCOM
4804     Возвращает "OpImageSampleWeightedQCOM"
4805   Ветка OpImageBoxFilterQCOM
4805     Возвращает "OpImageBoxFilterQCOM"
4806   Ветка OpImageBlockMatchSSDQCOM
4806     Возвращает "OpImageBlockMatchSSDQCOM"
4807   Ветка OpImageBlockMatchSADQCOM
4807     Возвращает "OpImageBlockMatchSADQCOM"
4808   Ветка OpImageBlockMatchWindowSSDQCOM
4808     Возвращает "OpImageBlockMatchWindowSSDQCOM"
4809   Ветка OpImageBlockMatchWindowSADQCOM
4809     Возвращает "OpImageBlockMatchWindowSADQCOM"
4810   Ветка OpImageBlockMatchGatherSSDQCOM
4810     Возвращает "OpImageBlockMatchGatherSSDQCOM"
4811   Ветка OpImageBlockMatchGatherSADQCOM
4811     Возвращает "OpImageBlockMatchGatherSADQCOM"
4812   Ветка OpGroupIAddNonUniformAMD
4812     Возвращает "OpGroupIAddNonUniformAMD"
4813   Ветка OpGroupFAddNonUniformAMD
4813     Возвращает "OpGroupFAddNonUniformAMD"
4814   Ветка OpGroupFMinNonUniformAMD
4814     Возвращает "OpGroupFMinNonUniformAMD"
4815   Ветка OpGroupUMinNonUniformAMD
4815     Возвращает "OpGroupUMinNonUniformAMD"
4816   Ветка OpGroupSMinNonUniformAMD
4816     Возвращает "OpGroupSMinNonUniformAMD"
4817   Ветка OpGroupFMaxNonUniformAMD
4817     Возвращает "OpGroupFMaxNonUniformAMD"
4818   Ветка OpGroupUMaxNonUniformAMD
4818     Возвращает "OpGroupUMaxNonUniformAMD"
4819   Ветка OpGroupSMaxNonUniformAMD
4819     Возвращает "OpGroupSMaxNonUniformAMD"
4820   Ветка OpFragmentMaskFetchAMD
4820     Возвращает "OpFragmentMaskFetchAMD"
4821   Ветка OpFragmentFetchAMD
4821     Возвращает "OpFragmentFetchAMD"
4822   Ветка OpReadClockKHR
4822     Возвращает "OpReadClockKHR"
4823   Ветка OpAllocateNodePayloadsAMDX
4823     Возвращает "OpAllocateNodePayloadsAMDX"
4824   Ветка OpEnqueueNodePayloadsAMDX
4824     Возвращает "OpEnqueueNodePayloadsAMDX"
4825   Ветка OpTypeNodePayloadArrayAMDX
4825     Возвращает "OpTypeNodePayloadArrayAMDX"
4826   Ветка OpFinishWritingNodePayloadAMDX
4826     Возвращает "OpFinishWritingNodePayloadAMDX"
4827   Ветка OpNodePayloadArrayLengthAMDX
4827     Возвращает "OpNodePayloadArrayLengthAMDX"
4828   Ветка OpIsNodePayloadValidAMDX
4828     Возвращает "OpIsNodePayloadValidAMDX"
4829   Ветка OpConstantStringAMDX
4829     Возвращает "OpConstantStringAMDX"
4830   Ветка OpSpecConstantStringAMDX
4830     Возвращает "OpSpecConstantStringAMDX"
4831   Ветка OpGroupNonUniformQuadAllKHR
4831     Возвращает "OpGroupNonUniformQuadAllKHR"
4832   Ветка OpGroupNonUniformQuadAnyKHR
4832     Возвращает "OpGroupNonUniformQuadAnyKHR"
4833   Ветка OpHitObjectRecordHitMotionNV
4833     Возвращает "OpHitObjectRecordHitMotionNV"
4834   Ветка OpHitObjectRecordHitWithIndexMotionNV
4834     Возвращает "OpHitObjectRecordHitWithIndexMotionNV"
4835   Ветка OpHitObjectRecordMissMotionNV
4835     Возвращает "OpHitObjectRecordMissMotionNV"
4836   Ветка OpHitObjectGetWorldToObjectNV
4836     Возвращает "OpHitObjectGetWorldToObjectNV"
4837   Ветка OpHitObjectGetObjectToWorldNV
4837     Возвращает "OpHitObjectGetObjectToWorldNV"
4838   Ветка OpHitObjectGetObjectRayDirectionNV
4838     Возвращает "OpHitObjectGetObjectRayDirectionNV"
4839   Ветка OpHitObjectGetObjectRayOriginNV
4839     Возвращает "OpHitObjectGetObjectRayOriginNV"
4840   Ветка OpHitObjectTraceRayMotionNV
4840     Возвращает "OpHitObjectTraceRayMotionNV"
4841   Ветка OpHitObjectGetShaderRecordBufferHandleNV
4841     Возвращает "OpHitObjectGetShaderRecordBufferHandleNV"
4842   Ветка OpHitObjectGetShaderBindingTableRecordIndexNV
4842     Возвращает "OpHitObjectGetShaderBindingTableRecordIndexNV"
4843   Ветка OpHitObjectRecordEmptyNV
4843     Возвращает "OpHitObjectRecordEmptyNV"
4844   Ветка OpHitObjectTraceRayNV
4844     Возвращает "OpHitObjectTraceRayNV"
4845   Ветка OpHitObjectRecordHitNV
4845     Возвращает "OpHitObjectRecordHitNV"
4846   Ветка OpHitObjectRecordHitWithIndexNV
4846     Возвращает "OpHitObjectRecordHitWithIndexNV"
4847   Ветка OpHitObjectRecordMissNV
4847     Возвращает "OpHitObjectRecordMissNV"
4848   Ветка OpHitObjectExecuteShaderNV
4848     Возвращает "OpHitObjectExecuteShaderNV"
4849   Ветка OpHitObjectGetCurrentTimeNV
4849     Возвращает "OpHitObjectGetCurrentTimeNV"
4850   Ветка OpHitObjectGetAttributesNV
4850     Возвращает "OpHitObjectGetAttributesNV"
4851   Ветка OpHitObjectGetHitKindNV
4851     Возвращает "OpHitObjectGetHitKindNV"
4852   Ветка OpHitObjectGetPrimitiveIndexNV
4852     Возвращает "OpHitObjectGetPrimitiveIndexNV"
4853   Ветка OpHitObjectGetGeometryIndexNV
4853     Возвращает "OpHitObjectGetGeometryIndexNV"
4854   Ветка OpHitObjectGetInstanceIdNV
4854     Возвращает "OpHitObjectGetInstanceIdNV"
4855   Ветка OpHitObjectGetInstanceCustomIndexNV
4855     Возвращает "OpHitObjectGetInstanceCustomIndexNV"
4856   Ветка OpHitObjectGetWorldRayDirectionNV
4856     Возвращает "OpHitObjectGetWorldRayDirectionNV"
4857   Ветка OpHitObjectGetWorldRayOriginNV
4857     Возвращает "OpHitObjectGetWorldRayOriginNV"
4858   Ветка OpHitObjectGetRayTMaxNV
4858     Возвращает "OpHitObjectGetRayTMaxNV"
4859   Ветка OpHitObjectGetRayTMinNV
4859     Возвращает "OpHitObjectGetRayTMinNV"
4860   Ветка OpHitObjectIsEmptyNV
4860     Возвращает "OpHitObjectIsEmptyNV"
4861   Ветка OpHitObjectIsHitNV
4861     Возвращает "OpHitObjectIsHitNV"
4862   Ветка OpHitObjectIsMissNV
4862     Возвращает "OpHitObjectIsMissNV"
4863   Ветка OpReorderThreadWithHitObjectNV
4863     Возвращает "OpReorderThreadWithHitObjectNV"
4864   Ветка OpReorderThreadWithHintNV
4864     Возвращает "OpReorderThreadWithHintNV"
4865   Ветка OpTypeHitObjectNV
4865     Возвращает "OpTypeHitObjectNV"
4866   Ветка OpImageSampleFootprintNV
4866     Возвращает "OpImageSampleFootprintNV"
4867   Ветка OpTypeCooperativeVectorNV
4867     Возвращает "OpTypeCooperativeVectorNV"
4868   Ветка OpCooperativeVectorMatrixMulNV
4868     Возвращает "OpCooperativeVectorMatrixMulNV"
4869   Ветка OpCooperativeVectorOuterProductAccumulateNV
4869     Возвращает "OpCooperativeVectorOuterProductAccumulateNV"
4870   Ветка OpCooperativeVectorReduceSumAccumulateNV
4870     Возвращает "OpCooperativeVectorReduceSumAccumulateNV"
4871   Ветка OpCooperativeVectorMatrixMulAddNV
4871     Возвращает "OpCooperativeVectorMatrixMulAddNV"
4872   Ветка OpCooperativeMatrixConvertNV
4872     Возвращает "OpCooperativeMatrixConvertNV"
4873   Ветка OpEmitMeshTasksEXT
4873     Возвращает "OpEmitMeshTasksEXT"
4874   Ветка OpSetMeshOutputsEXT
4874     Возвращает "OpSetMeshOutputsEXT"
4875   Ветка OpGroupNonUniformPartitionNV
4875     Возвращает "OpGroupNonUniformPartitionNV"
4876   Ветка OpWritePackedPrimitiveIndices4x8NV
4876     Возвращает "OpWritePackedPrimitiveIndices4x8NV"
4877   Ветка OpFetchMicroTriangleVertexPositionNV
4877     Возвращает "OpFetchMicroTriangleVertexPositionNV"
4878   Ветка OpFetchMicroTriangleVertexBarycentricNV
4878     Возвращает "OpFetchMicroTriangleVertexBarycentricNV"
4879   Ветка OpCooperativeVectorLoadNV
4879     Возвращает "OpCooperativeVectorLoadNV"
4880   Ветка OpCooperativeVectorStoreNV
4880     Возвращает "OpCooperativeVectorStoreNV"
4881   Ветка OpReportIntersectionKHR
4881     Возвращает "OpReportIntersectionKHR"
4882   Ветка OpIgnoreIntersectionNV
4882     Возвращает "OpIgnoreIntersectionNV"
4883   Ветка OpTerminateRayNV
4883     Возвращает "OpTerminateRayNV"
4884   Ветка OpTraceNV
4884     Возвращает "OpTraceNV"
4885   Ветка OpTraceMotionNV
4885     Возвращает "OpTraceMotionNV"
4886   Ветка OpTraceRayMotionNV
4886     Возвращает "OpTraceRayMotionNV"
4887   Ветка OpRayQueryGetIntersectionTriangleVertexPositionsKHR
4887     Возвращает "OpRayQueryGetIntersectionTriangleVertexPositionsKHR"
4888   Ветка OpTypeAccelerationStructureKHR
4888     Возвращает "OpTypeAccelerationStructureKHR"
4889   Ветка OpExecuteCallableNV
4889     Возвращает "OpExecuteCallableNV"
4890   Ветка OpRayQueryGetClusterIdNV
4890     Возвращает "OpRayQueryGetClusterIdNV"
4891   Ветка OpHitObjectGetClusterIdNV
4891     Возвращает "OpHitObjectGetClusterIdNV"
4892   Ветка OpTypeCooperativeMatrixNV
4892     Возвращает "OpTypeCooperativeMatrixNV"
4893   Ветка OpCooperativeMatrixLoadNV
4893     Возвращает "OpCooperativeMatrixLoadNV"
4894   Ветка OpCooperativeMatrixStoreNV
4894     Возвращает "OpCooperativeMatrixStoreNV"
4895   Ветка OpCooperativeMatrixMulAddNV
4895     Возвращает "OpCooperativeMatrixMulAddNV"
4896   Ветка OpCooperativeMatrixLengthNV
4896     Возвращает "OpCooperativeMatrixLengthNV"
4897   Ветка OpBeginInvocationInterlockEXT
4897     Возвращает "OpBeginInvocationInterlockEXT"
4898   Ветка OpEndInvocationInterlockEXT
4898     Возвращает "OpEndInvocationInterlockEXT"
4899   Ветка OpCooperativeMatrixReduceNV
4899     Возвращает "OpCooperativeMatrixReduceNV"
4900   Ветка OpCooperativeMatrixLoadTensorNV
4900     Возвращает "OpCooperativeMatrixLoadTensorNV"
4901   Ветка OpCooperativeMatrixStoreTensorNV
4901     Возвращает "OpCooperativeMatrixStoreTensorNV"
4902   Ветка OpCooperativeMatrixPerElementOpNV
4902     Возвращает "OpCooperativeMatrixPerElementOpNV"
4903   Ветка OpTypeTensorLayoutNV
4903     Возвращает "OpTypeTensorLayoutNV"
4904   Ветка OpTypeTensorViewNV
4904     Возвращает "OpTypeTensorViewNV"
4905   Ветка OpCreateTensorLayoutNV
4905     Возвращает "OpCreateTensorLayoutNV"
4906   Ветка OpTensorLayoutSetDimensionNV
4906     Возвращает "OpTensorLayoutSetDimensionNV"
4907   Ветка OpTensorLayoutSetStrideNV
4907     Возвращает "OpTensorLayoutSetStrideNV"
4908   Ветка OpTensorLayoutSliceNV
4908     Возвращает "OpTensorLayoutSliceNV"
4909   Ветка OpTensorLayoutSetClampValueNV
4909     Возвращает "OpTensorLayoutSetClampValueNV"
4910   Ветка OpCreateTensorViewNV
4910     Возвращает "OpCreateTensorViewNV"
4911   Ветка OpTensorViewSetDimensionNV
4911     Возвращает "OpTensorViewSetDimensionNV"
4912   Ветка OpTensorViewSetStrideNV
4912     Возвращает "OpTensorViewSetStrideNV"
4913   Ветка OpDemoteToHelperInvocation
4913     Возвращает "OpDemoteToHelperInvocation"
4914   Ветка OpIsHelperInvocationEXT
4914     Возвращает "OpIsHelperInvocationEXT"
4915   Ветка OpTensorViewSetClipNV
4915     Возвращает "OpTensorViewSetClipNV"
4916   Ветка OpTensorLayoutSetBlockSizeNV
4916     Возвращает "OpTensorLayoutSetBlockSizeNV"
4917   Ветка OpCooperativeMatrixTransposeNV
4917     Возвращает "OpCooperativeMatrixTransposeNV"
4918   Ветка OpConvertUToImageNV
4918     Возвращает "OpConvertUToImageNV"
4919   Ветка OpConvertUToSamplerNV
4919     Возвращает "OpConvertUToSamplerNV"
4920   Ветка OpConvertImageToUNV
4920     Возвращает "OpConvertImageToUNV"
4921   Ветка OpConvertSamplerToUNV
4921     Возвращает "OpConvertSamplerToUNV"
4922   Ветка OpConvertUToSampledImageNV
4922     Возвращает "OpConvertUToSampledImageNV"
4923   Ветка OpConvertSampledImageToUNV
4923     Возвращает "OpConvertSampledImageToUNV"
4924   Ветка OpSamplerImageAddressingModeNV
4924     Возвращает "OpSamplerImageAddressingModeNV"
4925   Ветка OpRawAccessChainNV
4925     Возвращает "OpRawAccessChainNV"
4926   Ветка OpRayQueryGetIntersectionSpherePositionNV
4926     Возвращает "OpRayQueryGetIntersectionSpherePositionNV"
4927   Ветка OpRayQueryGetIntersectionSphereRadiusNV
4927     Возвращает "OpRayQueryGetIntersectionSphereRadiusNV"
4928   Ветка OpRayQueryGetIntersectionLSSPositionsNV
4928     Возвращает "OpRayQueryGetIntersectionLSSPositionsNV"
4929   Ветка OpRayQueryGetIntersectionLSSRadiiNV
4929     Возвращает "OpRayQueryGetIntersectionLSSRadiiNV"
4930   Ветка OpRayQueryGetIntersectionLSSHitValueNV
4930     Возвращает "OpRayQueryGetIntersectionLSSHitValueNV"
4931   Ветка OpHitObjectGetSpherePositionNV
4931     Возвращает "OpHitObjectGetSpherePositionNV"
4932   Ветка OpHitObjectGetSphereRadiusNV
4932     Возвращает "OpHitObjectGetSphereRadiusNV"
4933   Ветка OpHitObjectGetLSSPositionsNV
4933     Возвращает "OpHitObjectGetLSSPositionsNV"
4934   Ветка OpHitObjectGetLSSRadiiNV
4934     Возвращает "OpHitObjectGetLSSRadiiNV"
4935   Ветка OpHitObjectIsSphereHitNV
4935     Возвращает "OpHitObjectIsSphereHitNV"
4936   Ветка OpHitObjectIsLSSHitNV
4936     Возвращает "OpHitObjectIsLSSHitNV"
4937   Ветка OpRayQueryIsSphereHitNV
4937     Возвращает "OpRayQueryIsSphereHitNV"
4938   Ветка OpRayQueryIsLSSHitNV
4938     Возвращает "OpRayQueryIsLSSHitNV"
4939   Ветка OpSubgroupShuffleINTEL
4939     Возвращает "OpSubgroupShuffleINTEL"
4940   Ветка OpSubgroupShuffleDownINTEL
4940     Возвращает "OpSubgroupShuffleDownINTEL"
4941   Ветка OpSubgroupShuffleUpINTEL
4941     Возвращает "OpSubgroupShuffleUpINTEL"
4942   Ветка OpSubgroupShuffleXorINTEL
4942     Возвращает "OpSubgroupShuffleXorINTEL"
4943   Ветка OpSubgroupBlockReadINTEL
4943     Возвращает "OpSubgroupBlockReadINTEL"
4944   Ветка OpSubgroupBlockWriteINTEL
4944     Возвращает "OpSubgroupBlockWriteINTEL"
4945   Ветка OpSubgroupImageBlockReadINTEL
4945     Возвращает "OpSubgroupImageBlockReadINTEL"
4946   Ветка OpSubgroupImageBlockWriteINTEL
4946     Возвращает "OpSubgroupImageBlockWriteINTEL"
4947   Ветка OpSubgroupImageMediaBlockReadINTEL
4947     Возвращает "OpSubgroupImageMediaBlockReadINTEL"
4948   Ветка OpSubgroupImageMediaBlockWriteINTEL
4948     Возвращает "OpSubgroupImageMediaBlockWriteINTEL"
4949   Ветка OpUCountLeadingZerosINTEL
4949     Возвращает "OpUCountLeadingZerosINTEL"
4950   Ветка OpUCountTrailingZerosINTEL
4950     Возвращает "OpUCountTrailingZerosINTEL"
4951   Ветка OpAbsISubINTEL
4951     Возвращает "OpAbsISubINTEL"
4952   Ветка OpAbsUSubINTEL
4952     Возвращает "OpAbsUSubINTEL"
4953   Ветка OpIAddSatINTEL
4953     Возвращает "OpIAddSatINTEL"
4954   Ветка OpUAddSatINTEL
4954     Возвращает "OpUAddSatINTEL"
4955   Ветка OpIAverageINTEL
4955     Возвращает "OpIAverageINTEL"
4956   Ветка OpUAverageINTEL
4956     Возвращает "OpUAverageINTEL"
4957   Ветка OpIAverageRoundedINTEL
4957     Возвращает "OpIAverageRoundedINTEL"
4958   Ветка OpUAverageRoundedINTEL
4958     Возвращает "OpUAverageRoundedINTEL"
4959   Ветка OpISubSatINTEL
4959     Возвращает "OpISubSatINTEL"
4960   Ветка OpUSubSatINTEL
4960     Возвращает "OpUSubSatINTEL"
4961   Ветка OpIMul32x16INTEL
4961     Возвращает "OpIMul32x16INTEL"
4962   Ветка OpUMul32x16INTEL
4962     Возвращает "OpUMul32x16INTEL"
4963   Ветка OpConstantFunctionPointerINTEL
4963     Возвращает "OpConstantFunctionPointerINTEL"
4964   Ветка OpFunctionPointerCallINTEL
4964     Возвращает "OpFunctionPointerCallINTEL"
4965   Ветка OpAsmTargetINTEL
4965     Возвращает "OpAsmTargetINTEL"
4966   Ветка OpAsmINTEL
4966     Возвращает "OpAsmINTEL"
4967   Ветка OpAsmCallINTEL
4967     Возвращает "OpAsmCallINTEL"
4968   Ветка OpAtomicFMinEXT
4968     Возвращает "OpAtomicFMinEXT"
4969   Ветка OpAtomicFMaxEXT
4969     Возвращает "OpAtomicFMaxEXT"
4970   Ветка OpAssumeTrueKHR
4970     Возвращает "OpAssumeTrueKHR"
4971   Ветка OpExpectKHR
4971     Возвращает "OpExpectKHR"
4972   Ветка OpDecorateString
4972     Возвращает "OpDecorateString"
4973   Ветка OpMemberDecorateString
4973     Возвращает "OpMemberDecorateString"
4974   Ветка OpVmeImageINTEL
4974     Возвращает "OpVmeImageINTEL"
4975   Ветка OpTypeVmeImageINTEL
4975     Возвращает "OpTypeVmeImageINTEL"
4976   Ветка OpTypeAvcImePayloadINTEL
4976     Возвращает "OpTypeAvcImePayloadINTEL"
4977   Ветка OpTypeAvcRefPayloadINTEL
4977     Возвращает "OpTypeAvcRefPayloadINTEL"
4978   Ветка OpTypeAvcSicPayloadINTEL
4978     Возвращает "OpTypeAvcSicPayloadINTEL"
4979   Ветка OpTypeAvcMcePayloadINTEL
4979     Возвращает "OpTypeAvcMcePayloadINTEL"
4980   Ветка OpTypeAvcMceResultINTEL
4980     Возвращает "OpTypeAvcMceResultINTEL"
4981   Ветка OpTypeAvcImeResultINTEL
4981     Возвращает "OpTypeAvcImeResultINTEL"
4982   Ветка OpTypeAvcImeResultSingleReferenceStreamoutINTEL
4982     Возвращает "OpTypeAvcImeResultSingleReferenceStreamoutINTEL"
4983   Ветка OpTypeAvcImeResultDualReferenceStreamoutINTEL
4983     Возвращает "OpTypeAvcImeResultDualReferenceStreamoutINTEL"
4984   Ветка OpTypeAvcImeSingleReferenceStreaminINTEL
4984     Возвращает "OpTypeAvcImeSingleReferenceStreaminINTEL"
4985   Ветка OpTypeAvcImeDualReferenceStreaminINTEL
4985     Возвращает "OpTypeAvcImeDualReferenceStreaminINTEL"
4986   Ветка OpTypeAvcRefResultINTEL
4986     Возвращает "OpTypeAvcRefResultINTEL"
4987   Ветка OpTypeAvcSicResultINTEL
4987     Возвращает "OpTypeAvcSicResultINTEL"
4988   Ветка OpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL
4988     Возвращает "OpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL"
4989   Ветка OpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL
4989     Возвращает "OpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL"
4990   Ветка OpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL
4990     Возвращает "OpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL"
4991   Ветка OpSubgroupAvcMceSetInterShapePenaltyINTEL
4991     Возвращает "OpSubgroupAvcMceSetInterShapePenaltyINTEL"
4992   Ветка OpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL
4992     Возвращает "OpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL"
4993   Ветка OpSubgroupAvcMceSetInterDirectionPenaltyINTEL
4993     Возвращает "OpSubgroupAvcMceSetInterDirectionPenaltyINTEL"
4994   Ветка OpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL
4994     Возвращает "OpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL"
4995   Ветка OpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL
4995     Возвращает "OpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL"
4996   Ветка OpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL
4996     Возвращает "OpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL"
4997   Ветка OpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL
4997     Возвращает "OpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL"
4998   Ветка OpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL
4998     Возвращает "OpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL"
4999   Ветка OpSubgroupAvcMceSetMotionVectorCostFunctionINTEL
4999     Возвращает "OpSubgroupAvcMceSetMotionVectorCostFunctionINTEL"
5000   Ветка OpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL
5000     Возвращает "OpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL"
5001   Ветка OpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL
5001     Возвращает "OpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL"
5002   Ветка OpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL
5002     Возвращает "OpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL"
5003   Ветка OpSubgroupAvcMceSetAcOnlyHaarINTEL
5003     Возвращает "OpSubgroupAvcMceSetAcOnlyHaarINTEL"
5004   Ветка OpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL
5004     Возвращает "OpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL"
5005   Ветка OpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL
5005     Возвращает "OpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL"
5006   Ветка OpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL
5006     Возвращает "OpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL"
5007   Ветка OpSubgroupAvcMceConvertToImePayloadINTEL
5007     Возвращает "OpSubgroupAvcMceConvertToImePayloadINTEL"
5008   Ветка OpSubgroupAvcMceConvertToImeResultINTEL
5008     Возвращает "OpSubgroupAvcMceConvertToImeResultINTEL"
5009   Ветка OpSubgroupAvcMceConvertToRefPayloadINTEL
5009     Возвращает "OpSubgroupAvcMceConvertToRefPayloadINTEL"
5010   Ветка OpSubgroupAvcMceConvertToRefResultINTEL
5010     Возвращает "OpSubgroupAvcMceConvertToRefResultINTEL"
5011   Ветка OpSubgroupAvcMceConvertToSicPayloadINTEL
5011     Возвращает "OpSubgroupAvcMceConvertToSicPayloadINTEL"
5012   Ветка OpSubgroupAvcMceConvertToSicResultINTEL
5012     Возвращает "OpSubgroupAvcMceConvertToSicResultINTEL"
5013   Ветка OpSubgroupAvcMceGetMotionVectorsINTEL
5013     Возвращает "OpSubgroupAvcMceGetMotionVectorsINTEL"
5014   Ветка OpSubgroupAvcMceGetInterDistortionsINTEL
5014     Возвращает "OpSubgroupAvcMceGetInterDistortionsINTEL"
5015   Ветка OpSubgroupAvcMceGetBestInterDistortionsINTEL
5015     Возвращает "OpSubgroupAvcMceGetBestInterDistortionsINTEL"
5016   Ветка OpSubgroupAvcMceGetInterMajorShapeINTEL
5016     Возвращает "OpSubgroupAvcMceGetInterMajorShapeINTEL"
5017   Ветка OpSubgroupAvcMceGetInterMinorShapeINTEL
5017     Возвращает "OpSubgroupAvcMceGetInterMinorShapeINTEL"
5018   Ветка OpSubgroupAvcMceGetInterDirectionsINTEL
5018     Возвращает "OpSubgroupAvcMceGetInterDirectionsINTEL"
5019   Ветка OpSubgroupAvcMceGetInterMotionVectorCountINTEL
5019     Возвращает "OpSubgroupAvcMceGetInterMotionVectorCountINTEL"
5020   Ветка OpSubgroupAvcMceGetInterReferenceIdsINTEL
5020     Возвращает "OpSubgroupAvcMceGetInterReferenceIdsINTEL"
5021   Ветка OpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL
5021     Возвращает "OpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL"
5022   Ветка OpSubgroupAvcImeInitializeINTEL
5022     Возвращает "OpSubgroupAvcImeInitializeINTEL"
5023   Ветка OpSubgroupAvcImeSetSingleReferenceINTEL
5023     Возвращает "OpSubgroupAvcImeSetSingleReferenceINTEL"
5024   Ветка OpSubgroupAvcImeSetDualReferenceINTEL
5024     Возвращает "OpSubgroupAvcImeSetDualReferenceINTEL"
5025   Ветка OpSubgroupAvcImeRefWindowSizeINTEL
5025     Возвращает "OpSubgroupAvcImeRefWindowSizeINTEL"
5026   Ветка OpSubgroupAvcImeAdjustRefOffsetINTEL
5026     Возвращает "OpSubgroupAvcImeAdjustRefOffsetINTEL"
5027   Ветка OpSubgroupAvcImeConvertToMcePayloadINTEL
5027     Возвращает "OpSubgroupAvcImeConvertToMcePayloadINTEL"
5028   Ветка OpSubgroupAvcImeSetMaxMotionVectorCountINTEL
5028     Возвращает "OpSubgroupAvcImeSetMaxMotionVectorCountINTEL"
5029   Ветка OpSubgroupAvcImeSetUnidirectionalMixDisableINTEL
5029     Возвращает "OpSubgroupAvcImeSetUnidirectionalMixDisableINTEL"
5030   Ветка OpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL
5030     Возвращает "OpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL"
5031   Ветка OpSubgroupAvcImeSetWeightedSadINTEL
5031     Возвращает "OpSubgroupAvcImeSetWeightedSadINTEL"
5032   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceINTEL
5032     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceINTEL"
5033   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceINTEL
5033     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceINTEL"
5034   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL
5034     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL"
5035   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL
5035     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL"
5036   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL
5036     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL"
5037   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL
5037     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL"
5038   Ветка OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL
5038     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL"
5039   Ветка OpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL
5039     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL"
5040   Ветка OpSubgroupAvcImeConvertToMceResultINTEL
5040     Возвращает "OpSubgroupAvcImeConvertToMceResultINTEL"
5041   Ветка OpSubgroupAvcImeGetSingleReferenceStreaminINTEL
5041     Возвращает "OpSubgroupAvcImeGetSingleReferenceStreaminINTEL"
5042   Ветка OpSubgroupAvcImeGetDualReferenceStreaminINTEL
5042     Возвращает "OpSubgroupAvcImeGetDualReferenceStreaminINTEL"
5043   Ветка OpSubgroupAvcImeStripSingleReferenceStreamoutINTEL
5043     Возвращает "OpSubgroupAvcImeStripSingleReferenceStreamoutINTEL"
5044   Ветка OpSubgroupAvcImeStripDualReferenceStreamoutINTEL
5044     Возвращает "OpSubgroupAvcImeStripDualReferenceStreamoutINTEL"
5045   Ветка OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL
5045     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL"
5046   Ветка OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL
5046     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL"
5047   Ветка OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL
5047     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL"
5048   Ветка OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL
5048     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL"
5049   Ветка OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL
5049     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL"
5050   Ветка OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL
5050     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL"
5051   Ветка OpSubgroupAvcImeGetBorderReachedINTEL
5051     Возвращает "OpSubgroupAvcImeGetBorderReachedINTEL"
5052   Ветка OpSubgroupAvcImeGetTruncatedSearchIndicationINTEL
5052     Возвращает "OpSubgroupAvcImeGetTruncatedSearchIndicationINTEL"
5053   Ветка OpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL
5053     Возвращает "OpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL"
5054   Ветка OpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL
5054     Возвращает "OpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL"
5055   Ветка OpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL
5055     Возвращает "OpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL"
5056   Ветка OpSubgroupAvcFmeInitializeINTEL
5056     Возвращает "OpSubgroupAvcFmeInitializeINTEL"
5057   Ветка OpSubgroupAvcBmeInitializeINTEL
5057     Возвращает "OpSubgroupAvcBmeInitializeINTEL"
5058   Ветка OpSubgroupAvcRefConvertToMcePayloadINTEL
5058     Возвращает "OpSubgroupAvcRefConvertToMcePayloadINTEL"
5059   Ветка OpSubgroupAvcRefSetBidirectionalMixDisableINTEL
5059     Возвращает "OpSubgroupAvcRefSetBidirectionalMixDisableINTEL"
5060   Ветка OpSubgroupAvcRefSetBilinearFilterEnableINTEL
5060     Возвращает "OpSubgroupAvcRefSetBilinearFilterEnableINTEL"
5061   Ветка OpSubgroupAvcRefEvaluateWithSingleReferenceINTEL
5061     Возвращает "OpSubgroupAvcRefEvaluateWithSingleReferenceINTEL"
5062   Ветка OpSubgroupAvcRefEvaluateWithDualReferenceINTEL
5062     Возвращает "OpSubgroupAvcRefEvaluateWithDualReferenceINTEL"
5063   Ветка OpSubgroupAvcRefEvaluateWithMultiReferenceINTEL
5063     Возвращает "OpSubgroupAvcRefEvaluateWithMultiReferenceINTEL"
5064   Ветка OpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL
5064     Возвращает "OpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL"
5065   Ветка OpSubgroupAvcRefConvertToMceResultINTEL
5065     Возвращает "OpSubgroupAvcRefConvertToMceResultINTEL"
5066   Ветка OpSubgroupAvcSicInitializeINTEL
5066     Возвращает "OpSubgroupAvcSicInitializeINTEL"
5067   Ветка OpSubgroupAvcSicConfigureSkcINTEL
5067     Возвращает "OpSubgroupAvcSicConfigureSkcINTEL"
5068   Ветка OpSubgroupAvcSicConfigureIpeLumaINTEL
5068     Возвращает "OpSubgroupAvcSicConfigureIpeLumaINTEL"
5069   Ветка OpSubgroupAvcSicConfigureIpeLumaChromaINTEL
5069     Возвращает "OpSubgroupAvcSicConfigureIpeLumaChromaINTEL"
5070   Ветка OpSubgroupAvcSicGetMotionVectorMaskINTEL
5070     Возвращает "OpSubgroupAvcSicGetMotionVectorMaskINTEL"
5071   Ветка OpSubgroupAvcSicConvertToMcePayloadINTEL
5071     Возвращает "OpSubgroupAvcSicConvertToMcePayloadINTEL"
5072   Ветка OpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL
5072     Возвращает "OpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL"
5073   Ветка OpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL
5073     Возвращает "OpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL"
5074   Ветка OpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL
5074     Возвращает "OpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL"
5075   Ветка OpSubgroupAvcSicSetBilinearFilterEnableINTEL
5075     Возвращает "OpSubgroupAvcSicSetBilinearFilterEnableINTEL"
5076   Ветка OpSubgroupAvcSicSetSkcForwardTransformEnableINTEL
5076     Возвращает "OpSubgroupAvcSicSetSkcForwardTransformEnableINTEL"
5077   Ветка OpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL
5077     Возвращает "OpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL"
5078   Ветка OpSubgroupAvcSicEvaluateIpeINTEL
5078     Возвращает "OpSubgroupAvcSicEvaluateIpeINTEL"
5079   Ветка OpSubgroupAvcSicEvaluateWithSingleReferenceINTEL
5079     Возвращает "OpSubgroupAvcSicEvaluateWithSingleReferenceINTEL"
5080   Ветка OpSubgroupAvcSicEvaluateWithDualReferenceINTEL
5080     Возвращает "OpSubgroupAvcSicEvaluateWithDualReferenceINTEL"
5081   Ветка OpSubgroupAvcSicEvaluateWithMultiReferenceINTEL
5081     Возвращает "OpSubgroupAvcSicEvaluateWithMultiReferenceINTEL"
5082   Ветка OpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL
5082     Возвращает "OpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL"
5083   Ветка OpSubgroupAvcSicConvertToMceResultINTEL
5083     Возвращает "OpSubgroupAvcSicConvertToMceResultINTEL"
5084   Ветка OpSubgroupAvcSicGetIpeLumaShapeINTEL
5084     Возвращает "OpSubgroupAvcSicGetIpeLumaShapeINTEL"
5085   Ветка OpSubgroupAvcSicGetBestIpeLumaDistortionINTEL
5085     Возвращает "OpSubgroupAvcSicGetBestIpeLumaDistortionINTEL"
5086   Ветка OpSubgroupAvcSicGetBestIpeChromaDistortionINTEL
5086     Возвращает "OpSubgroupAvcSicGetBestIpeChromaDistortionINTEL"
5087   Ветка OpSubgroupAvcSicGetPackedIpeLumaModesINTEL
5087     Возвращает "OpSubgroupAvcSicGetPackedIpeLumaModesINTEL"
5088   Ветка OpSubgroupAvcSicGetIpeChromaModeINTEL
5088     Возвращает "OpSubgroupAvcSicGetIpeChromaModeINTEL"
5089   Ветка OpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL
5089     Возвращает "OpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL"
5090   Ветка OpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL
5090     Возвращает "OpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL"
5091   Ветка OpSubgroupAvcSicGetInterRawSadsINTEL
5091     Возвращает "OpSubgroupAvcSicGetInterRawSadsINTEL"
5092   Ветка OpVariableLengthArrayINTEL
5092     Возвращает "OpVariableLengthArrayINTEL"
5093   Ветка OpSaveMemoryINTEL
5093     Возвращает "OpSaveMemoryINTEL"
5094   Ветка OpRestoreMemoryINTEL
5094     Возвращает "OpRestoreMemoryINTEL"
5095   Ветка OpArbitraryFloatSinCosPiINTEL
5095     Возвращает "OpArbitraryFloatSinCosPiINTEL"
5096   Ветка OpArbitraryFloatCastINTEL
5096     Возвращает "OpArbitraryFloatCastINTEL"
5097   Ветка OpArbitraryFloatCastFromIntINTEL
5097     Возвращает "OpArbitraryFloatCastFromIntINTEL"
5098   Ветка OpArbitraryFloatCastToIntINTEL
5098     Возвращает "OpArbitraryFloatCastToIntINTEL"
5099   Ветка OpArbitraryFloatAddINTEL
5099     Возвращает "OpArbitraryFloatAddINTEL"
5100   Ветка OpArbitraryFloatSubINTEL
5100     Возвращает "OpArbitraryFloatSubINTEL"
5101   Ветка OpArbitraryFloatMulINTEL
5101     Возвращает "OpArbitraryFloatMulINTEL"
5102   Ветка OpArbitraryFloatDivINTEL
5102     Возвращает "OpArbitraryFloatDivINTEL"
5103   Ветка OpArbitraryFloatGTINTEL
5103     Возвращает "OpArbitraryFloatGTINTEL"
5104   Ветка OpArbitraryFloatGEINTEL
5104     Возвращает "OpArbitraryFloatGEINTEL"
5105   Ветка OpArbitraryFloatLTINTEL
5105     Возвращает "OpArbitraryFloatLTINTEL"
5106   Ветка OpArbitraryFloatLEINTEL
5106     Возвращает "OpArbitraryFloatLEINTEL"
5107   Ветка OpArbitraryFloatEQINTEL
5107     Возвращает "OpArbitraryFloatEQINTEL"
5108   Ветка OpArbitraryFloatRecipINTEL
5108     Возвращает "OpArbitraryFloatRecipINTEL"
5109   Ветка OpArbitraryFloatRSqrtINTEL
5109     Возвращает "OpArbitraryFloatRSqrtINTEL"
5110   Ветка OpArbitraryFloatCbrtINTEL
5110     Возвращает "OpArbitraryFloatCbrtINTEL"
5111   Ветка OpArbitraryFloatHypotINTEL
5111     Возвращает "OpArbitraryFloatHypotINTEL"
5112   Ветка OpArbitraryFloatSqrtINTEL
5112     Возвращает "OpArbitraryFloatSqrtINTEL"
5113   Ветка OpArbitraryFloatLogINTEL
5113     Возвращает "OpArbitraryFloatLogINTEL"
5114   Ветка OpArbitraryFloatLog2INTEL
5114     Возвращает "OpArbitraryFloatLog2INTEL"
5115   Ветка OpArbitraryFloatLog10INTEL
5115     Возвращает "OpArbitraryFloatLog10INTEL"
5116   Ветка OpArbitraryFloatLog1pINTEL
5116     Возвращает "OpArbitraryFloatLog1pINTEL"
5117   Ветка OpArbitraryFloatExpINTEL
5117     Возвращает "OpArbitraryFloatExpINTEL"
5118   Ветка OpArbitraryFloatExp2INTEL
5118     Возвращает "OpArbitraryFloatExp2INTEL"
5119   Ветка OpArbitraryFloatExp10INTEL
5119     Возвращает "OpArbitraryFloatExp10INTEL"
5120   Ветка OpArbitraryFloatExpm1INTEL
5120     Возвращает "OpArbitraryFloatExpm1INTEL"
5121   Ветка OpArbitraryFloatSinINTEL
5121     Возвращает "OpArbitraryFloatSinINTEL"
5122   Ветка OpArbitraryFloatCosINTEL
5122     Возвращает "OpArbitraryFloatCosINTEL"
5123   Ветка OpArbitraryFloatSinCosINTEL
5123     Возвращает "OpArbitraryFloatSinCosINTEL"
5124   Ветка OpArbitraryFloatSinPiINTEL
5124     Возвращает "OpArbitraryFloatSinPiINTEL"
5125   Ветка OpArbitraryFloatCosPiINTEL
5125     Возвращает "OpArbitraryFloatCosPiINTEL"
5126   Ветка OpArbitraryFloatASinINTEL
5126     Возвращает "OpArbitraryFloatASinINTEL"
5127   Ветка OpArbitraryFloatASinPiINTEL
5127     Возвращает "OpArbitraryFloatASinPiINTEL"
5128   Ветка OpArbitraryFloatACosINTEL
5128     Возвращает "OpArbitraryFloatACosINTEL"
5129   Ветка OpArbitraryFloatACosPiINTEL
5129     Возвращает "OpArbitraryFloatACosPiINTEL"
5130   Ветка OpArbitraryFloatATanINTEL
5130     Возвращает "OpArbitraryFloatATanINTEL"
5131   Ветка OpArbitraryFloatATanPiINTEL
5131     Возвращает "OpArbitraryFloatATanPiINTEL"
5132   Ветка OpArbitraryFloatATan2INTEL
5132     Возвращает "OpArbitraryFloatATan2INTEL"
5133   Ветка OpArbitraryFloatPowINTEL
5133     Возвращает "OpArbitraryFloatPowINTEL"
5134   Ветка OpArbitraryFloatPowRINTEL
5134     Возвращает "OpArbitraryFloatPowRINTEL"
5135   Ветка OpArbitraryFloatPowNINTEL
5135     Возвращает "OpArbitraryFloatPowNINTEL"
5136   Ветка OpLoopControlINTEL
5136     Возвращает "OpLoopControlINTEL"
5137   Ветка OpAliasDomainDeclINTEL
5137     Возвращает "OpAliasDomainDeclINTEL"
5138   Ветка OpAliasScopeDeclINTEL
5138     Возвращает "OpAliasScopeDeclINTEL"
5139   Ветка OpAliasScopeListDeclINTEL
5139     Возвращает "OpAliasScopeListDeclINTEL"
5140   Ветка OpFixedSqrtINTEL
5140     Возвращает "OpFixedSqrtINTEL"
5141   Ветка OpFixedRecipINTEL
5141     Возвращает "OpFixedRecipINTEL"
5142   Ветка OpFixedRsqrtINTEL
5142     Возвращает "OpFixedRsqrtINTEL"
5143   Ветка OpFixedSinINTEL
5143     Возвращает "OpFixedSinINTEL"
5144   Ветка OpFixedCosINTEL
5144     Возвращает "OpFixedCosINTEL"
5145   Ветка OpFixedSinCosINTEL
5145     Возвращает "OpFixedSinCosINTEL"
5146   Ветка OpFixedSinPiINTEL
5146     Возвращает "OpFixedSinPiINTEL"
5147   Ветка OpFixedCosPiINTEL
5147     Возвращает "OpFixedCosPiINTEL"
5148   Ветка OpFixedSinCosPiINTEL
5148     Возвращает "OpFixedSinCosPiINTEL"
5149   Ветка OpFixedLogINTEL
5149     Возвращает "OpFixedLogINTEL"
5150   Ветка OpFixedExpINTEL
5150     Возвращает "OpFixedExpINTEL"
5151   Ветка OpPtrCastToCrossWorkgroupINTEL
5151     Возвращает "OpPtrCastToCrossWorkgroupINTEL"
5152   Ветка OpCrossWorkgroupCastToPtrINTEL
5152     Возвращает "OpCrossWorkgroupCastToPtrINTEL"
5153   Ветка OpReadPipeBlockingINTEL
5153     Возвращает "OpReadPipeBlockingINTEL"
5154   Ветка OpWritePipeBlockingINTEL
5154     Возвращает "OpWritePipeBlockingINTEL"
5155   Ветка OpFPGARegINTEL
5155     Возвращает "OpFPGARegINTEL"
5156   Ветка OpRayQueryGetRayTMinKHR
5156     Возвращает "OpRayQueryGetRayTMinKHR"
5157   Ветка OpRayQueryGetRayFlagsKHR
5157     Возвращает "OpRayQueryGetRayFlagsKHR"
5158   Ветка OpRayQueryGetIntersectionTKHR
5158     Возвращает "OpRayQueryGetIntersectionTKHR"
5159   Ветка OpRayQueryGetIntersectionInstanceCustomIndexKHR
5159     Возвращает "OpRayQueryGetIntersectionInstanceCustomIndexKHR"
5160   Ветка OpRayQueryGetIntersectionInstanceIdKHR
5160     Возвращает "OpRayQueryGetIntersectionInstanceIdKHR"
5161   Ветка OpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR
5161     Возвращает "OpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR"
5162   Ветка OpRayQueryGetIntersectionGeometryIndexKHR
5162     Возвращает "OpRayQueryGetIntersectionGeometryIndexKHR"
5163   Ветка OpRayQueryGetIntersectionPrimitiveIndexKHR
5163     Возвращает "OpRayQueryGetIntersectionPrimitiveIndexKHR"
5164   Ветка OpRayQueryGetIntersectionBarycentricsKHR
5164     Возвращает "OpRayQueryGetIntersectionBarycentricsKHR"
5165   Ветка OpRayQueryGetIntersectionFrontFaceKHR
5165     Возвращает "OpRayQueryGetIntersectionFrontFaceKHR"
5166   Ветка OpRayQueryGetIntersectionCandidateAABBOpaqueKHR
5166     Возвращает "OpRayQueryGetIntersectionCandidateAABBOpaqueKHR"
5167   Ветка OpRayQueryGetIntersectionObjectRayDirectionKHR
5167     Возвращает "OpRayQueryGetIntersectionObjectRayDirectionKHR"
5168   Ветка OpRayQueryGetIntersectionObjectRayOriginKHR
5168     Возвращает "OpRayQueryGetIntersectionObjectRayOriginKHR"
5169   Ветка OpRayQueryGetWorldRayDirectionKHR
5169     Возвращает "OpRayQueryGetWorldRayDirectionKHR"
5170   Ветка OpRayQueryGetWorldRayOriginKHR
5170     Возвращает "OpRayQueryGetWorldRayOriginKHR"
5171   Ветка OpRayQueryGetIntersectionObjectToWorldKHR
5171     Возвращает "OpRayQueryGetIntersectionObjectToWorldKHR"
5172   Ветка OpRayQueryGetIntersectionWorldToObjectKHR
5172     Возвращает "OpRayQueryGetIntersectionWorldToObjectKHR"
5173   Ветка OpAtomicFAddEXT
5173     Возвращает "OpAtomicFAddEXT"
5174   Ветка OpTypeBufferSurfaceINTEL
5174     Возвращает "OpTypeBufferSurfaceINTEL"
5175   Ветка OpTypeStructContinuedINTEL
5175     Возвращает "OpTypeStructContinuedINTEL"
5176   Ветка OpConstantCompositeContinuedINTEL
5176     Возвращает "OpConstantCompositeContinuedINTEL"
5177   Ветка OpSpecConstantCompositeContinuedINTEL
5177     Возвращает "OpSpecConstantCompositeContinuedINTEL"
5178   Ветка OpCompositeConstructContinuedINTEL
5178     Возвращает "OpCompositeConstructContinuedINTEL"
5179   Ветка OpConvertFToBF16INTEL
5179     Возвращает "OpConvertFToBF16INTEL"
5180   Ветка OpConvertBF16ToFINTEL
5180     Возвращает "OpConvertBF16ToFINTEL"
5181   Ветка OpControlBarrierArriveINTEL
5181     Возвращает "OpControlBarrierArriveINTEL"
5182   Ветка OpControlBarrierWaitINTEL
5182     Возвращает "OpControlBarrierWaitINTEL"
5183   Ветка OpArithmeticFenceEXT
5183     Возвращает "OpArithmeticFenceEXT"
5184   Ветка OpTaskSequenceCreateINTEL
5184     Возвращает "OpTaskSequenceCreateINTEL"
5185   Ветка OpTaskSequenceAsyncINTEL
5185     Возвращает "OpTaskSequenceAsyncINTEL"
5186   Ветка OpTaskSequenceGetINTEL
5186     Возвращает "OpTaskSequenceGetINTEL"
5187   Ветка OpTaskSequenceReleaseINTEL
5187     Возвращает "OpTaskSequenceReleaseINTEL"
5188   Ветка OpTypeTaskSequenceINTEL
5188     Возвращает "OpTypeTaskSequenceINTEL"
5189   Ветка OpSubgroupBlockPrefetchINTEL
5189     Возвращает "OpSubgroupBlockPrefetchINTEL"
5190   Ветка OpSubgroup2DBlockLoadINTEL
5190     Возвращает "OpSubgroup2DBlockLoadINTEL"
5191   Ветка OpSubgroup2DBlockLoadTransformINTEL
5191     Возвращает "OpSubgroup2DBlockLoadTransformINTEL"
5192   Ветка OpSubgroup2DBlockLoadTransposeINTEL
5192     Возвращает "OpSubgroup2DBlockLoadTransposeINTEL"
5193   Ветка OpSubgroup2DBlockPrefetchINTEL
5193     Возвращает "OpSubgroup2DBlockPrefetchINTEL"
5194   Ветка OpSubgroup2DBlockStoreINTEL
5194     Возвращает "OpSubgroup2DBlockStoreINTEL"
5195   Ветка OpSubgroupMatrixMultiplyAccumulateINTEL
5195     Возвращает "OpSubgroupMatrixMultiplyAccumulateINTEL"
5196   Ветка OpBitwiseFunctionINTEL
5196     Возвращает "OpBitwiseFunctionINTEL"
5197   Ветка OpGroupIMulKHR
5197     Возвращает "OpGroupIMulKHR"
5198   Ветка OpGroupFMulKHR
5198     Возвращает "OpGroupFMulKHR"
5199   Ветка OpGroupBitwiseAndKHR
5199     Возвращает "OpGroupBitwiseAndKHR"
5200   Ветка OpGroupBitwiseOrKHR
5200     Возвращает "OpGroupBitwiseOrKHR"
5201   Ветка OpGroupBitwiseXorKHR
5201     Возвращает "OpGroupBitwiseXorKHR"
5202   Ветка OpGroupLogicalAndKHR
5202     Возвращает "OpGroupLogicalAndKHR"
5203   Ветка OpGroupLogicalOrKHR
5203     Возвращает "OpGroupLogicalOrKHR"
5204   Ветка OpGroupLogicalXorKHR
5204     Возвращает "OpGroupLogicalXorKHR"
5205   Ветка OpRoundFToTF32INTEL
5205     Возвращает "OpRoundFToTF32INTEL"
5206   Ветка OpMaskedGatherINTEL
5206     Возвращает "OpMaskedGatherINTEL"
5207   Ветка OpMaskedScatterINTEL
5207     Возвращает "OpMaskedScatterINTEL"
5208   Ветка OpConvertHandleToImageINTEL
5208     Возвращает "OpConvertHandleToImageINTEL"
5209   Ветка OpConvertHandleToSamplerINTEL
5209     Возвращает "OpConvertHandleToSamplerINTEL"
5210   Ветка OpConvertHandleToSampledImageINTEL
5210     Возвращает "OpConvertHandleToSampledImageINTEL"
5211   Ветка default
5211     Возвращает "Unknown"
```

<a id="sym-1937021"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5219 · function

```
ImageOperandsMask spv::operator |(ImageOperandsMask a,ImageOperandsMask b)
```

AST · строки 5219–5219

```
5219 Возвращает ImageOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937022"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5220 · function

```
ImageOperandsMask spv::operator &(ImageOperandsMask a,ImageOperandsMask b)
```

AST · строки 5220–5220

```
5220 Возвращает ImageOperandsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937023"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5221 · function

```
ImageOperandsMask spv::operator ^(ImageOperandsMask a,ImageOperandsMask b)
```

AST · строки 5221–5221

```
5221 Возвращает ImageOperandsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937024"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5222 · function

```
ImageOperandsMask spv::operator ~(ImageOperandsMask a)
```

AST · строки 5222–5222

```
5222 Возвращает ImageOperandsMask(~unsigned(a))
```

<a id="sym-1937025"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5223 · function

```
FPFastMathModeMask spv::operator |(FPFastMathModeMask a,FPFastMathModeMask b)
```

AST · строки 5223–5223

```
5223 Возвращает FPFastMathModeMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937026"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5224 · function

```
FPFastMathModeMask spv::operator &(FPFastMathModeMask a,FPFastMathModeMask b)
```

AST · строки 5224–5224

```
5224 Возвращает FPFastMathModeMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937027"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5225 · function

```
FPFastMathModeMask spv::operator ^(FPFastMathModeMask a,FPFastMathModeMask b)
```

AST · строки 5225–5225

```
5225 Возвращает FPFastMathModeMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937028"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5226 · function

```
FPFastMathModeMask spv::operator ~(FPFastMathModeMask a)
```

AST · строки 5226–5226

```
5226 Возвращает FPFastMathModeMask(~unsigned(a))
```

<a id="sym-1937029"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5227 · function

```
SelectionControlMask spv::operator |(SelectionControlMask a,SelectionControlMask b)
```

AST · строки 5227–5227

```
5227 Возвращает SelectionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937030"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5228 · function

```
SelectionControlMask spv::operator &(SelectionControlMask a,SelectionControlMask b)
```

AST · строки 5228–5228

```
5228 Возвращает SelectionControlMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937031"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5229 · function

```
SelectionControlMask spv::operator ^(SelectionControlMask a,SelectionControlMask b)
```

AST · строки 5229–5229

```
5229 Возвращает SelectionControlMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937032"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5230 · function

```
SelectionControlMask spv::operator ~(SelectionControlMask a)
```

AST · строки 5230–5230

```
5230 Возвращает SelectionControlMask(~unsigned(a))
```

<a id="sym-1937033"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5231 · function

```
LoopControlMask spv::operator |(LoopControlMask a,LoopControlMask b)
```

AST · строки 5231–5231

```
5231 Возвращает LoopControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937034"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5232 · function

```
LoopControlMask spv::operator &(LoopControlMask a,LoopControlMask b)
```

AST · строки 5232–5232

```
5232 Возвращает LoopControlMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937035"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5233 · function

```
LoopControlMask spv::operator ^(LoopControlMask a,LoopControlMask b)
```

AST · строки 5233–5233

```
5233 Возвращает LoopControlMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937036"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5234 · function

```
LoopControlMask spv::operator ~(LoopControlMask a)
```

AST · строки 5234–5234

```
5234 Возвращает LoopControlMask(~unsigned(a))
```

<a id="sym-1937037"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5235 · function

```
FunctionControlMask spv::operator |(FunctionControlMask a,FunctionControlMask b)
```

AST · строки 5235–5235

```
5235 Возвращает FunctionControlMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937038"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5236 · function

```
FunctionControlMask spv::operator &(FunctionControlMask a,FunctionControlMask b)
```

AST · строки 5236–5236

```
5236 Возвращает FunctionControlMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937039"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5237 · function

```
FunctionControlMask spv::operator ^(FunctionControlMask a,FunctionControlMask b)
```

AST · строки 5237–5237

```
5237 Возвращает FunctionControlMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937040"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5238 · function

```
FunctionControlMask spv::operator ~(FunctionControlMask a)
```

AST · строки 5238–5238

```
5238 Возвращает FunctionControlMask(~unsigned(a))
```

<a id="sym-1937041"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5239 · function

```
MemorySemanticsMask spv::operator |(MemorySemanticsMask a,MemorySemanticsMask b)
```

AST · строки 5239–5239

```
5239 Возвращает MemorySemanticsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937042"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5240 · function

```
MemorySemanticsMask spv::operator &(MemorySemanticsMask a,MemorySemanticsMask b)
```

AST · строки 5240–5240

```
5240 Возвращает MemorySemanticsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937043"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5241 · function

```
MemorySemanticsMask spv::operator ^(MemorySemanticsMask a,MemorySemanticsMask b)
```

AST · строки 5241–5241

```
5241 Возвращает MemorySemanticsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937044"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5242 · function

```
MemorySemanticsMask spv::operator ~(MemorySemanticsMask a)
```

AST · строки 5242–5242

```
5242 Возвращает MemorySemanticsMask(~unsigned(a))
```

<a id="sym-1937045"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5243 · function

```
MemoryAccessMask spv::operator |(MemoryAccessMask a,MemoryAccessMask b)
```

AST · строки 5243–5243

```
5243 Возвращает MemoryAccessMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937046"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5244 · function

```
MemoryAccessMask spv::operator &(MemoryAccessMask a,MemoryAccessMask b)
```

AST · строки 5244–5244

```
5244 Возвращает MemoryAccessMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937047"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5245 · function

```
MemoryAccessMask spv::operator ^(MemoryAccessMask a,MemoryAccessMask b)
```

AST · строки 5245–5245

```
5245 Возвращает MemoryAccessMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937048"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5246 · function

```
MemoryAccessMask spv::operator ~(MemoryAccessMask a)
```

AST · строки 5246–5246

```
5246 Возвращает MemoryAccessMask(~unsigned(a))
```

<a id="sym-1937049"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5247 · function

```
KernelProfilingInfoMask spv::operator |(KernelProfilingInfoMask a,KernelProfilingInfoMask b)
```

AST · строки 5247–5247

```
5247 Возвращает KernelProfilingInfoMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937050"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5248 · function

```
KernelProfilingInfoMask spv::operator &(KernelProfilingInfoMask a,KernelProfilingInfoMask b)
```

AST · строки 5248–5248

```
5248 Возвращает KernelProfilingInfoMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937051"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5249 · function

```
KernelProfilingInfoMask spv::operator ^(KernelProfilingInfoMask a,KernelProfilingInfoMask b)
```

AST · строки 5249–5249

```
5249 Возвращает KernelProfilingInfoMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937052"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5250 · function

```
KernelProfilingInfoMask spv::operator ~(KernelProfilingInfoMask a)
```

AST · строки 5250–5250

```
5250 Возвращает KernelProfilingInfoMask(~unsigned(a))
```

<a id="sym-1937053"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5251 · function

```
RayFlagsMask spv::operator |(RayFlagsMask a,RayFlagsMask b)
```

AST · строки 5251–5251

```
5251 Возвращает RayFlagsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937054"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5252 · function

```
RayFlagsMask spv::operator &(RayFlagsMask a,RayFlagsMask b)
```

AST · строки 5252–5252

```
5252 Возвращает RayFlagsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937055"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5253 · function

```
RayFlagsMask spv::operator ^(RayFlagsMask a,RayFlagsMask b)
```

AST · строки 5253–5253

```
5253 Возвращает RayFlagsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937056"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5254 · function

```
RayFlagsMask spv::operator ~(RayFlagsMask a)
```

AST · строки 5254–5254

```
5254 Возвращает RayFlagsMask(~unsigned(a))
```

<a id="sym-1937057"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5255 · function

```
FragmentShadingRateMask spv::operator |(FragmentShadingRateMask a,FragmentShadingRateMask b)
```

AST · строки 5255–5255

```
5255 Возвращает FragmentShadingRateMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937058"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5256 · function

```
FragmentShadingRateMask spv::operator &(FragmentShadingRateMask a,FragmentShadingRateMask b)
```

AST · строки 5256–5256

```
5256 Возвращает FragmentShadingRateMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937059"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5257 · function

```
FragmentShadingRateMask spv::operator ^(FragmentShadingRateMask a,FragmentShadingRateMask b)
```

AST · строки 5257–5257

```
5257 Возвращает FragmentShadingRateMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937060"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5258 · function

```
FragmentShadingRateMask spv::operator ~(FragmentShadingRateMask a)
```

AST · строки 5258–5258

```
5258 Возвращает FragmentShadingRateMask(~unsigned(a))
```

<a id="sym-1937061"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5259 · function

```
CooperativeMatrixOperandsMask spv::operator |(CooperativeMatrixOperandsMask a,CooperativeMatrixOperandsMask b)
```

AST · строки 5259–5259

```
5259 Возвращает CooperativeMatrixOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937062"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5260 · function

```
CooperativeMatrixOperandsMask spv::operator &(CooperativeMatrixOperandsMask a,CooperativeMatrixOperandsMask b)
```

AST · строки 5260–5260

```
5260 Возвращает CooperativeMatrixOperandsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937063"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5261 · function

```
CooperativeMatrixOperandsMask spv::operator ^(CooperativeMatrixOperandsMask a,CooperativeMatrixOperandsMask b)
```

AST · строки 5261–5261

```
5261 Возвращает CooperativeMatrixOperandsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937064"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5262 · function

```
CooperativeMatrixOperandsMask spv::operator ~(CooperativeMatrixOperandsMask a)
```

AST · строки 5262–5262

```
5262 Возвращает CooperativeMatrixOperandsMask(~unsigned(a))
```

<a id="sym-1937065"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5263 · function

```
CooperativeMatrixReduceMask spv::operator |(CooperativeMatrixReduceMask a,CooperativeMatrixReduceMask b)
```

AST · строки 5263–5263

```
5263 Возвращает CooperativeMatrixReduceMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937066"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5264 · function

```
CooperativeMatrixReduceMask spv::operator &(CooperativeMatrixReduceMask a,CooperativeMatrixReduceMask b)
```

AST · строки 5264–5264

```
5264 Возвращает CooperativeMatrixReduceMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937067"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5265 · function

```
CooperativeMatrixReduceMask spv::operator ^(CooperativeMatrixReduceMask a,CooperativeMatrixReduceMask b)
```

AST · строки 5265–5265

```
5265 Возвращает CooperativeMatrixReduceMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937068"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5266 · function

```
CooperativeMatrixReduceMask spv::operator ~(CooperativeMatrixReduceMask a)
```

AST · строки 5266–5266

```
5266 Возвращает CooperativeMatrixReduceMask(~unsigned(a))
```

<a id="sym-1937069"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5267 · function

```
TensorAddressingOperandsMask spv::operator |(TensorAddressingOperandsMask a,TensorAddressingOperandsMask b)
```

AST · строки 5267–5267

```
5267 Возвращает TensorAddressingOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937070"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5268 · function

```
TensorAddressingOperandsMask spv::operator &(TensorAddressingOperandsMask a,TensorAddressingOperandsMask b)
```

AST · строки 5268–5268

```
5268 Возвращает TensorAddressingOperandsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937071"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5269 · function

```
TensorAddressingOperandsMask spv::operator ^(TensorAddressingOperandsMask a,TensorAddressingOperandsMask b)
```

AST · строки 5269–5269

```
5269 Возвращает TensorAddressingOperandsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937072"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5270 · function

```
TensorAddressingOperandsMask spv::operator ~(TensorAddressingOperandsMask a)
```

AST · строки 5270–5270

```
5270 Возвращает TensorAddressingOperandsMask(~unsigned(a))
```

<a id="sym-1937073"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5271 · function

```
TensorOperandsMask spv::operator |(TensorOperandsMask a,TensorOperandsMask b)
```

AST · строки 5271–5271

```
5271 Возвращает TensorOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937074"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5272 · function

```
TensorOperandsMask spv::operator &(TensorOperandsMask a,TensorOperandsMask b)
```

AST · строки 5272–5272

```
5272 Возвращает TensorOperandsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937075"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5273 · function

```
TensorOperandsMask spv::operator ^(TensorOperandsMask a,TensorOperandsMask b)
```

AST · строки 5273–5273

```
5273 Возвращает TensorOperandsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937076"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5274 · function

```
TensorOperandsMask spv::operator ~(TensorOperandsMask a)
```

AST · строки 5274–5274

```
5274 Возвращает TensorOperandsMask(~unsigned(a))
```

<a id="sym-1937077"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5275 · function

```
MatrixMultiplyAccumulateOperandsMask spv::operator |(MatrixMultiplyAccumulateOperandsMask a,MatrixMultiplyAccumulateOperandsMask b)
```

AST · строки 5275–5275

```
5275 Возвращает MatrixMultiplyAccumulateOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937078"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5276 · function

```
MatrixMultiplyAccumulateOperandsMask spv::operator &(MatrixMultiplyAccumulateOperandsMask a,MatrixMultiplyAccumulateOperandsMask b)
```

AST · строки 5276–5276

```
5276 Возвращает MatrixMultiplyAccumulateOperandsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937079"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5277 · function

```
MatrixMultiplyAccumulateOperandsMask spv::operator ^(MatrixMultiplyAccumulateOperandsMask a,MatrixMultiplyAccumulateOperandsMask b)
```

AST · строки 5277–5277

```
5277 Возвращает MatrixMultiplyAccumulateOperandsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937080"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5278 · function

```
MatrixMultiplyAccumulateOperandsMask spv::operator ~(MatrixMultiplyAccumulateOperandsMask a)
```

AST · строки 5278–5278

```
5278 Возвращает MatrixMultiplyAccumulateOperandsMask(~unsigned(a))
```

<a id="sym-1937081"></a>

## spv::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5279 · function

```
RawAccessChainOperandsMask spv::operator |(RawAccessChainOperandsMask a,RawAccessChainOperandsMask b)
```

AST · строки 5279–5279

```
5279 Возвращает RawAccessChainOperandsMask(unsigned(a) | unsigned(b))
```

<a id="sym-1937082"></a>

## spv::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5280 · function

```
RawAccessChainOperandsMask spv::operator &(RawAccessChainOperandsMask a,RawAccessChainOperandsMask b)
```

AST · строки 5280–5280

```
5280 Возвращает RawAccessChainOperandsMask(unsigned(a) & unsigned(b))
```

<a id="sym-1937083"></a>

## spv::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5281 · function

```
RawAccessChainOperandsMask spv::operator ^(RawAccessChainOperandsMask a,RawAccessChainOperandsMask b)
```

AST · строки 5281–5281

```
5281 Возвращает RawAccessChainOperandsMask(unsigned(a) ^ unsigned(b))
```

<a id="sym-1937084"></a>

## spv::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/SPIRV-Headers/include/spirv/unified1/spirv.hpp, строка 5282 · function

```
RawAccessChainOperandsMask spv::operator ~(RawAccessChainOperandsMask a)
```

AST · строки 5282–5282

```
5282 Возвращает RawAccessChainOperandsMask(~unsigned(a))
```

<a id="sym-1937085"></a>

## ShaderConductor::Blob::Blob

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 127 · prototype

```
ShaderConductor::Blob::Blob()
```

Вхождение вызова · строки 127–127

```
127 В теле другой функции вызывается Blob(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937086"></a>

## ShaderConductor::Blob::Blob

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 128 · prototype

```
ShaderConductor::Blob::Blob(const void * data,uint32_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937087"></a>

## ShaderConductor::Blob::Blob

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 129 · prototype

```
ShaderConductor::Blob::Blob(const Blob & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937088"></a>

## ShaderConductor::Blob::Blob

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 130 · prototype

```
ShaderConductor::Blob::Blob(Blob && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937089"></a>

## ShaderConductor::Blob::~Blob

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 131 · prototype

```
ShaderConductor::Blob::~Blob()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937090"></a>

## ShaderConductor::Blob::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 133 · prototype

```
Blob & ShaderConductor::Blob::operator =(const Blob & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937091"></a>

## ShaderConductor::Blob::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 134 · prototype

```
Blob & ShaderConductor::Blob::operator =(Blob && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937092"></a>

## ShaderConductor::Blob::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 136 · prototype

```
void ShaderConductor::Blob::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937093"></a>

## ShaderConductor::Blob::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 137 · prototype

```
void ShaderConductor::Blob::Reset(const void * data,uint32_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937094"></a>

## ShaderConductor::Blob::Data

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 139 · prototype

```
const void * ShaderConductor::Blob::Data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937095"></a>

## ShaderConductor::Blob::Size

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 140 · prototype

```
uint32_t ShaderConductor::Blob::Size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937096"></a>

## ShaderConductor::Compiler::ShaderModel::FullVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 156 · function

```
uint32_t ShaderConductor::Compiler::ShaderModel::FullVersion() const
```

AST · строки 156–159

```
158 Возвращает (major_ver << 4) | minor_ver
```

<a id="sym-1937097"></a>

## ShaderConductor::Compiler::ShaderModel::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 162 · function

```
bool ShaderConductor::Compiler::ShaderModel::operator <(const ShaderModel & other) const
```

AST · строки 162–165

```
164 Возвращает this->FullVersion() < other.FullVersion()
```

<a id="sym-1937098"></a>

## ShaderConductor::Compiler::ShaderModel::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 166 · function

```
bool ShaderConductor::Compiler::ShaderModel::operator ==(const ShaderModel & other) const
```

AST · строки 166–169

```
168 Возвращает this->FullVersion() == other.FullVersion()
```

<a id="sym-1937099"></a>

## ShaderConductor::Compiler::ShaderModel::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 170 · function

```
bool ShaderConductor::Compiler::ShaderModel::operator >(const ShaderModel & other) const
```

AST · строки 170–173

```
172 Возвращает other < *this
```

<a id="sym-1937100"></a>

## ShaderConductor::Compiler::ShaderModel::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 174 · function

```
bool ShaderConductor::Compiler::ShaderModel::operator <=(const ShaderModel & other) const
```

AST · строки 174–177

```
176 Возвращает (*this < other) || (*this == other)
```

<a id="sym-1937101"></a>

## ShaderConductor::Compiler::ShaderModel::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 178 · function

```
bool ShaderConductor::Compiler::ShaderModel::operator >=(const ShaderModel & other) const
```

AST · строки 178–181

```
180 Возвращает (*this > other) || (*this == other)
```

<a id="sym-1937102"></a>

## ShaderConductor::Compiler::Compile

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 291 · prototype

```
ResultDesc ShaderConductor::Compiler::Compile(const SourceDesc & source,const Options & options,const TargetDesc & target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937103"></a>

## ShaderConductor::Compiler::Compile

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 292 · prototype

```
void ShaderConductor::Compiler::Compile(const SourceDesc & source,const Options & options,const TargetDesc * targets,uint32_t numTargets,ResultDesc * results)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937104"></a>

## ShaderConductor::Compiler::Disassemble

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 294 · prototype

```
ResultDesc ShaderConductor::Compiler::Disassemble(const DisassembleDesc & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937105"></a>

## ShaderConductor::Compiler::ConvertBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 297 · prototype

```
ResultDesc ShaderConductor::Compiler::ConvertBinary(const ResultDesc & binaryResult,const SourceDesc & source,const Compiler::Options & options,const TargetDesc & target)
```

Комментарий исходника

```
UE Change Begin: Two stage compilation is preferable for UE4 as it avoids polluting SC with SPIRV->MSL complexities.
```

<a id="sym-1937106"></a>

## ShaderConductor::Compiler::Rewrite

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 301 · prototype

```
ResultDesc ShaderConductor::Compiler::Rewrite(SourceDesc source,const Compiler::Options & options)
```

Комментарий исходника

```
UE Change End: Two stage compilation is preferable for UE4 as it avoids polluting SC with SPIRV->MSL complexities.
UE Change Begin: Add functionality to rewrite HLSL to remove unused code and globals.
```

<a id="sym-1937107"></a>

## ShaderConductor::Compiler::Optimize

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 304 · prototype

```
ResultDesc ShaderConductor::Compiler::Optimize(const ResultDesc & binaryResult,const char * const * optConfigs,uint32_t numOptConfigs)
```

Комментарий исходника

```
UE Change End: Add functionality to rewrite HLSL to remove unused code and globals.
UE Change Begin: Allow optimization after source-to-spirv conversion and before spirv-to-source cross-compilation
```

<a id="sym-1937108"></a>

## ShaderConductor::Compiler::LinkSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 308 · prototype

```
bool ShaderConductor::Compiler::LinkSupport()
```

Комментарий исходника

```
Currently only Dxil on Windows supports linking
```

<a id="sym-1937109"></a>

## ShaderConductor::Compiler::Link

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 309 · prototype

```
ResultDesc ShaderConductor::Compiler::Link(const LinkDesc & modules,const Options & options,const TargetDesc & target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937110"></a>

## ShaderConductor::Compiler::Shutdown

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 312 · prototype

```
void ShaderConductor::Compiler::Shutdown()
```

Комментарий исходника

```
UE Change Begin: Allow to manually shutdown compiler to avoid dangling mutex on Linux.
```

<a id="sym-1937111"></a>

## ShaderConductor::Compiler::OverrideAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/Include/ShaderConductor/ShaderConductor.hpp, строка 316 · prototype

```
void ShaderConductor::Compiler::OverrideAllocator(IMalloc * Allocator)
```

Комментарий исходника

```
UE Change Begin: Override allocator
```

<a id="sym-1937112"></a>

## FSoundTouch::FSoundTouch

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 10 · prototype

```
FSoundTouch::FSoundTouch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937113"></a>

## FSoundTouch::FSoundTouch

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 11 · prototype

```
FSoundTouch::FSoundTouch(const FSoundTouch &)
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1937114"></a>

## FSoundTouch::operator =

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 12 · prototype

```
FSoundTouch & FSoundTouch::operator =(const FSoundTouch &)
```

Явное объявление · строки 12–12

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1937115"></a>

## FSoundTouch::~FSoundTouch

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 13 · prototype

```
FSoundTouch::~FSoundTouch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937116"></a>

## FSoundTouch::GetVersionString

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 28 · prototype

```
const char * FSoundTouch::GetVersionString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937117"></a>

## FSoundTouch::GetVersionId

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 29 · prototype

```
uint32_t FSoundTouch::GetVersionId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937118"></a>

## FSoundTouch::GetMaximumSupportedChannels

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 30 · prototype

```
uint32_t FSoundTouch::GetMaximumSupportedChannels()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937119"></a>

## FSoundTouch::SetRate

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 31 · prototype

```
void FSoundTouch::SetRate(double newRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937120"></a>

## FSoundTouch::SetTempo

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 32 · prototype

```
void FSoundTouch::SetTempo(double newTempo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937121"></a>

## FSoundTouch::SetRateChange

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 33 · prototype

```
void FSoundTouch::SetRateChange(double newRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937122"></a>

## FSoundTouch::SetTempoChange

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 34 · prototype

```
void FSoundTouch::SetTempoChange(double newTempo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937123"></a>

## FSoundTouch::SetPitch

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 35 · prototype

```
void FSoundTouch::SetPitch(double newPitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937124"></a>

## FSoundTouch::SetPitchOctaves

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 36 · prototype

```
void FSoundTouch::SetPitchOctaves(double newPitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937125"></a>

## FSoundTouch::SetPitchSemiTones

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 37 · prototype

```
void FSoundTouch::SetPitchSemiTones(int32_t newPitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937126"></a>

## FSoundTouch::SetPitchSemiTones

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 38 · prototype

```
void FSoundTouch::SetPitchSemiTones(double newPitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937127"></a>

## FSoundTouch::SetChannels

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 39 · prototype

```
void FSoundTouch::SetChannels(uint32_t numChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937128"></a>

## FSoundTouch::SetSampleRate

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 40 · prototype

```
void FSoundTouch::SetSampleRate(uint32_t srate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937129"></a>

## FSoundTouch::GetInputOutputSampleRatio

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 41 · prototype

```
double FSoundTouch::GetInputOutputSampleRatio()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937130"></a>

## FSoundTouch::Flush

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 42 · prototype

```
void FSoundTouch::Flush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937131"></a>

## FSoundTouch::PutSamples

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 43 · prototype

```
void FSoundTouch::PutSamples(const float * samples,uint32_t numSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937132"></a>

## FSoundTouch::ReceiveSamples

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 44 · prototype

```
uint32_t FSoundTouch::ReceiveSamples(float * output,uint32_t maxSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937133"></a>

## FSoundTouch::ReceiveSamples

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 45 · prototype

```
uint32_t FSoundTouch::ReceiveSamples(uint32_t maxSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937134"></a>

## FSoundTouch::Clear

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 46 · prototype

```
void FSoundTouch::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937135"></a>

## FSoundTouch::SetSetting

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 47 · prototype

```
bool FSoundTouch::SetSetting(ESetting settingId,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937136"></a>

## FSoundTouch::GetSetting

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 48 · prototype

```
int32_t FSoundTouch::GetSetting(ESetting settingId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937137"></a>

## FSoundTouch::NumUnprocessedSamples

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 49 · prototype

```
uint32_t FSoundTouch::NumUnprocessedSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937138"></a>

## FSoundTouch::NumChannels

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 50 · prototype

```
uint32_t FSoundTouch::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937139"></a>

## FSoundTouch::NumSamples

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 51 · prototype

```
uint32_t FSoundTouch::NumSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937140"></a>

## FSoundTouch::IsEmpty

Source/ThirdParty/SoundTouchZ/include/SoundTouchZ.h, строка 52 · prototype

```
bool FSoundTouch::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937141"></a>

## SpeedTreeDataBuffer::CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 44 · prototype

```
SpeedTreeDataBuffer::CArray::CArray(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937142"></a>

## SpeedTreeDataBuffer::CArray::IsEmpty

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 46 · prototype

```
st_bool SpeedTreeDataBuffer::CArray::IsEmpty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937143"></a>

## SpeedTreeDataBuffer::CArray::Count

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 47 · prototype

```
st_uint32 SpeedTreeDataBuffer::CArray::Count(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937144"></a>

## SpeedTreeDataBuffer::CArray::Data

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 48 · prototype

```
const T * SpeedTreeDataBuffer::CArray::Data(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937145"></a>

## SpeedTreeDataBuffer::CArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 49 · prototype

```
const T & SpeedTreeDataBuffer::CArray::operator [] (st_uint32 uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937146"></a>

## SpeedTreeDataBuffer::CUntypedArray::CUntypedArray

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 63 · prototype

```
SpeedTreeDataBuffer::CUntypedArray::CUntypedArray(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937147"></a>

## SpeedTreeDataBuffer::CUntypedArray::IsEmpty

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 65 · prototype

```
st_bool SpeedTreeDataBuffer::CUntypedArray::IsEmpty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937148"></a>

## SpeedTreeDataBuffer::CUntypedArray::Count

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 66 · prototype

```
st_uint32 SpeedTreeDataBuffer::CUntypedArray::Count(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937149"></a>

## SpeedTreeDataBuffer::CUntypedArray::ElementSize

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 67 · prototype

```
st_uint32 SpeedTreeDataBuffer::CUntypedArray::ElementSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937150"></a>

## SpeedTreeDataBuffer::CUntypedArray::Data

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 68 · prototype

```
const st_byte * SpeedTreeDataBuffer::CUntypedArray::Data(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937151"></a>

## SpeedTreeDataBuffer::CUntypedArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 69 · prototype

```
const st_byte * SpeedTreeDataBuffer::CUntypedArray::operator [] (st_uint32 uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937152"></a>

## SpeedTreeDataBuffer::CString::IsEmpty

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 82 · prototype

```
st_bool SpeedTreeDataBuffer::CString::IsEmpty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937153"></a>

## SpeedTreeDataBuffer::CString::Length

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 83 · prototype

```
st_uint32 SpeedTreeDataBuffer::CString::Length(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937154"></a>

## SpeedTreeDataBuffer::CTable::CTable

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 93 · prototype

```
SpeedTreeDataBuffer::CTable::CTable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937155"></a>

## SpeedTreeDataBuffer::CTable::Count

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 95 · prototype

```
st_uint32 SpeedTreeDataBuffer::CTable::Count(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937156"></a>

## SpeedTreeDataBuffer::CTable::GetValue

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 99 · prototype

```
const T & SpeedTreeDataBuffer::CTable::GetValue(st_uint32 uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937157"></a>

## SpeedTreeDataBuffer::CTable::GetContainer

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 102 · prototype

```
T SpeedTreeDataBuffer::CTable::GetContainer(st_uint32 uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937158"></a>

## SpeedTreeDataBuffer::CTableArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 116 · prototype

```
T SpeedTreeDataBuffer::CTableArray::operator [] (st_uint32 uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937159"></a>

## SpeedTreeDataBuffer::CReader::CReader

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 126 · prototype

```
SpeedTreeDataBuffer::CReader::CReader(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937160"></a>

## SpeedTreeDataBuffer::CReader::~CReader

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 127 · prototype

```
SpeedTreeDataBuffer::CReader::~CReader(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937161"></a>

## SpeedTreeDataBuffer::CReader::Valid

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 129 · prototype

```
st_bool SpeedTreeDataBuffer::CReader::Valid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937162"></a>

## SpeedTreeDataBuffer::CReader::Clear

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 130 · prototype

```
void SpeedTreeDataBuffer::CReader::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937163"></a>

## SpeedTreeDataBuffer::CReader::LoadFile

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 132 · prototype

```
st_bool SpeedTreeDataBuffer::CReader::LoadFile(const st_char * pFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937164"></a>

## SpeedTreeDataBuffer::CReader::LoadFileU

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 134 · prototype

```
st_bool SpeedTreeDataBuffer::CReader::LoadFileU(const st_wchar * pFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937165"></a>

## SpeedTreeDataBuffer::CReader::LoadFromData

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 137 · prototype

```
st_bool SpeedTreeDataBuffer::CReader::LoadFromData(const st_byte * pData,st_int32 iSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937166"></a>

## SpeedTreeDataBuffer::CReader::ClearAfter

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 139 · prototype

```
st_bool SpeedTreeDataBuffer::CReader::ClearAfter(st_uint32 uiIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937167"></a>

## SpeedTreeDataBuffer::CReader::FileToken

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer.h, строка 143 · prototype

```
const st_char * SpeedTreeDataBuffer::CReader::FileToken(void) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937168"></a>

## CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 21 · function

```
ST_INLINE CArray::CArray(void)
```

Границы Ctags · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-1937169"></a>

## CArray::IsEmpty

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 31 · function

```
ST_INLINE st_bool CArray::IsEmpty(void) const
```

AST · строки 31–35

```
33 Вызывает st_assert(m_pData != NULL, "Data is NULL")
34 Возвращает (*(reinterpret_cast<st_uint32*>(m_pData)) > 0)
```

<a id="sym-1937170"></a>

## CArray::Count

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 42 · function

```
ST_INLINE st_uint32 CArray::Count(void) const
```

AST · строки 42–46

```
44 Вызывает st_assert(m_pData != NULL, "Data is NULL")
45 Возвращает *(reinterpret_cast<st_uint32*>(m_pData))
```

<a id="sym-1937171"></a>

## CArray::Data

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 53 · function

```
ST_INLINE const T * CArray::Data(void) const
```

AST · строки 53–57

```
55 Вызывает st_assert(m_pData != NULL, "Data is NULL")
56 Возвращает reinterpret_cast<T*>(m_pData + sizeof(st_uint32))
```

<a id="sym-1937172"></a>

## CArray::operator []

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 64 · function

```
ST_INLINE const T & CArray::operator [](st_uint32 uiIndex) const
```

Границы Ctags · строки 64–69

```
66 Вызывает st_assert(m_pData != NULL, "Data is NULL")
67 Вызывает st_assert(uiIndex < Count( ), "Index out of range")
68 Возвращает (Data( )[uiIndex])
```

<a id="sym-1937173"></a>

## CUntypedArray::CUntypedArray

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 75 · function

```
ST_INLINE CUntypedArray::CUntypedArray(void)
```

Границы Ctags · строки 75–78

```
77 Пустое тело функции.
```

<a id="sym-1937174"></a>

## CUntypedArray::IsEmpty

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 84 · function

```
ST_INLINE st_bool CUntypedArray::IsEmpty(void) const
```

AST · строки 84–88

```
86 Вызывает st_assert(m_pData != NULL, "Data is NULL")
87 Возвращает (reinterpret_cast<st_uint32*>(m_pData)[0] > 0)
```

<a id="sym-1937175"></a>

## CUntypedArray::Count

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 94 · function

```
ST_INLINE st_uint32 CUntypedArray::Count(void) const
```

AST · строки 94–98

```
96 Вызывает st_assert(m_pData != NULL, "Data is NULL")
97 Возвращает reinterpret_cast<st_uint32*>(m_pData)[0]
```

<a id="sym-1937176"></a>

## CUntypedArray::ElementSize

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 104 · function

```
ST_INLINE st_uint32 CUntypedArray::ElementSize(void) const
```

AST · строки 104–108

```
106 Вызывает st_assert(m_pData != NULL, "Data is NULL")
107 Возвращает reinterpret_cast<st_uint32*>(m_pData)[1]
```

<a id="sym-1937177"></a>

## CUntypedArray::Data

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 114 · function

```
ST_INLINE const st_byte * CUntypedArray::Data(void) const
```

AST · строки 114–118

```
116 Вызывает st_assert(m_pData != NULL, "Data is NULL")
117 Возвращает (m_pData + 2 * sizeof(st_uint32))
```

<a id="sym-1937178"></a>

## CUntypedArray::operator []

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 124 · function

```
ST_INLINE const st_byte * CUntypedArray::operator [](st_uint32 uiIndex) const
```

AST · строки 124–129

```
126 Вызывает st_assert(m_pData != NULL, "Data is NULL")
127 Вызывает st_assert(uiIndex < Count( ), "Index out of range")
128 Возвращает (Data( ) + uiIndex * ElementSize( ))
```

<a id="sym-1937179"></a>

## CString::IsEmpty

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 135 · function

```
ST_INLINE st_bool CString::IsEmpty(void) const
```

AST · строки 135–138

```
137 Возвращает (Count( ) < 2)
```

<a id="sym-1937180"></a>

## CString::Length

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 144 · function

```
ST_INLINE st_uint32 CString::Length(void) const
```

AST · строки 144–147

```
146 Возвращает (Count( ) - 1)
```

<a id="sym-1937181"></a>

## CTable::CTable

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 153 · function

```
ST_INLINE CTable::CTable(void)
```

Границы Ctags · строки 153–156

```
155 Пустое тело функции.
```

<a id="sym-1937182"></a>

## CTable::Count

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 162 · function

```
ST_INLINE st_uint32 CTable::Count(void) const
```

AST · строки 162–166

```
164 Вызывает st_assert(m_pData != NULL, "Data is NULL")
165 Возвращает *(reinterpret_cast<st_uint32*>(m_pData))
```

<a id="sym-1937183"></a>

## CTable::GetValue

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 173 · function

```
ST_INLINE const T & CTable::GetValue(st_uint32 uiIndex) const
```

Границы Ctags · строки 173–179

```
175 Вызывает st_assert(m_pData != NULL, "Data is NULL")
176 Вызывает st_assert(uiIndex < Count( ), "Index out of range")
177 Объявляет — st_uint32 uiDataIndex = *(reinterpret_cast<st_uint32*>(m_pData) + uiIndex + 1);
178 Возвращает *(reinterpret_cast<T*>(m_pData + uiDataIndex))
```

<a id="sym-1937184"></a>

## CTable::GetContainer

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 186 · function

```
ST_INLINE T CTable::GetContainer(st_uint32 uiIndex) const
```

AST · строки 186–194

```
188 Вызывает st_assert(m_pData != NULL, "Data is NULL")
189 Вызывает st_assert(uiIndex < Count( ), "Index out of range")
190 Объявляет — st_uint32 uiDataIndex = *(reinterpret_cast<st_uint32*>(m_pData) + uiIndex + 1);
191 Объявляет — T tReturn;
192 Записывает в tReturn.m_pData значение m_pData + uiDataIndex
193 Возвращает tReturn
```

<a id="sym-1937185"></a>

## CTableArray::operator []

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 201 · function

```
ST_INLINE T CTableArray::operator [](st_uint32 uiIndex) const
```

AST · строки 201–204

```
203 Возвращает GetContainer<T>(uiIndex)
```

<a id="sym-1937186"></a>

## CReader::CReader

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 210 · function

```
ST_INLINE CReader::CReader(void)
```

Границы Ctags · строки 210–214

```
213 Пустое тело функции.
```

<a id="sym-1937187"></a>

## CReader::~CReader

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 220 · function

```
ST_INLINE CReader::~CReader(void)
```

Передаёт управление Clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает Clear( )
```

<a id="sym-1937188"></a>

## CReader::Valid

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 229 · function

```
ST_INLINE st_bool CReader::Valid(void)
```

AST · строки 229–232

```
231 Возвращает (m_pData != NULL)
```

<a id="sym-1937189"></a>

## CReader::Clear

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 238 · function

```
ST_INLINE void CReader::Clear(void)
```

AST · строки 238–248

```
240 Если (m_bOwnsData && m_pFileData != NULL)
242   Операция — delete [] m_pFileData
245 Записывает в m_pFileData значение NULL
246 Записывает в m_bOwnsData значение false
247 Записывает в m_pData значение NULL
```

<a id="sym-1937190"></a>

## CReader::LoadFile

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 254 · function

```
ST_INLINE st_bool CReader::LoadFile(const st_char * pFilename)
```

AST · строки 254–313

```
256 Объявляет — st_bool bReturn = false;
257 Вызывает Clear( )
259 Объявляет — FILE* pFile = NULL;
260 Ветка препроцессора — #if defined(MultiByteToWideChar)
261   Вызывает fopen_s(&pFile, pFilename, "rb")
262   Если (pFile == NULL)
265     Объявляет — int iLength = MultiByteToWideChar(CP_UTF8, 0, pFilename, -1, NULL , 0);
266     Объявляет — wchar_t* pWideString = new wchar_t[iLength];
267     Вызывает MultiByteToWideChar(CP_UTF8, 0 , pFilename, -1, pWideString, iLength)
268     Записывает в pFile значение _wfopen(pWideString, L"rb")
269     Операция — delete[] pWideString
271   Ветка препроцессора — #else
272     Записывает в pFile значение fopen(pFilename, "rb")
275 Если (pFile != NULL)
277   Вызывает fseek(pFile, 0L, SEEK_END)
278   Объявляет — st_int32 iNumBytes = ftell(pFile);
279   Объявляет — st_int32 iErrorCode = fseek(pFile, 0L, SEEK_SET);
280   Если (iNumBytes > 0 && iErrorCode >= 0)
282     Записывает в m_pFileData значение new st_byte[iNumBytes]
283     Записывает в m_bOwnsData значение true
284     Объявляет — st_int32 iNumBytesRead = st_int32(fread(m_pFileData, 1, iNumBytes, pFile));
285     Если (iNumBytesRead == iNumBytes)
287       Объявляет — const st_char* pToken = FileToken( );
288       Объявляет — st_int32 iTokenLength = st_int32(strlen(pToken));
289       Если (iTokenLength < iNumBytesRead)
291         Записывает в m_pData значение m_pFileData + iTokenLength
292         Записывает в bReturn значение true
293         Цикл — for (st_int32 i = 0; (i < iTokenLength) && bReturn; ++i)
295           Если (pToken[i] != m_pFileData[i])
297             Записывает в bReturn значение false
304   Вызывает fclose(pFile)
307 Если (!bReturn)
309   Вызывает Clear( )
312 Возвращает bReturn
```

<a id="sym-1937191"></a>

## CReader::LoadFromData

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 319 · function

```
ST_INLINE st_bool CReader::LoadFromData(const st_byte * pData,st_int32 iSize)
```

AST · строки 319–348

```
321 Объявляет — bool bReturn = false;
322 Вызывает Clear( )
324 Записывает в m_pFileData значение const_cast<st_byte*>(pData)
325 Записывает в m_bOwnsData значение false
327 Объявляет — const st_char* pToken = FileToken( );
328 Объявляет — st_int32 iTokenLength = st_int32(strlen(pToken));
329 Если (iTokenLength < iSize)
331   Записывает в m_pData значение m_pFileData + iTokenLength
332   Записывает в bReturn значение true
333   Цикл — for (st_int32 i = 0; (i < iTokenLength) && bReturn; ++i)
335     Если (pToken[i] != m_pFileData[i])
337       Записывает в bReturn значение false
342 Если (!bReturn)
344   Вызывает Clear( )
347 Возвращает bReturn
```

<a id="sym-1937192"></a>

## CReader::ClearAfter

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/DataBuffer_inl.h, строка 354 · function

```
ST_INLINE st_bool CReader::ClearAfter(st_uint32 uiIndex)
```

AST · строки 354–386

```
356 Если (!m_bOwnsData)
358   Возвращает false
362 Объявляет — const st_uint32 uiZeroPadding = 10;
363 Объявляет — st_uint32 uiDataIndex = *(reinterpret_cast<st_uint32*>(m_pData) + uiIndex + 2);
364 Объявляет — st_byte* pEnd = reinterpret_cast<st_byte*>(m_pData + uiDataIndex);
365 Объявляет — st_uint32 uiDataSize = static_cast<st_uint32>(pEnd - m_pFileData) + uiZeroPadding;
366 Объявляет — st_byte* pNewData = new st_byte[uiDataSize];
367 Вызывает memcpy(pNewData, m_pFileData, uiDataSize)
368 Вызывает memset(pNewData + uiDataSize - uiZeroPadding, 0, uiZeroPadding)
371 Операция — delete [] m_pFileData
372 Записывает в m_pFileData значение pNewData
373 Объявляет — const st_char* pToken = FileToken( );
374 Объявляет — st_int32 iTokenLength = st_int32(strlen(pToken));
375 Записывает в m_pData значение m_pFileData + iTokenLength
378 Объявляет — st_uint32 uiCount = Count( );
379 Объявляет — st_uint32 uiLastDataIndex = uiDataSize - uiZeroPadding;
380 Цикл — for (st_uint32 i = uiIndex + 1; i < uiCount; ++i)
382   Записывает в *(reinterpret_cast<st_uint32*>(m_pData) + i + 1) значение uiLastDataIndex
385 Возвращает true
```

<a id="sym-1937193"></a>

## SpeedTreeDataBuffer::st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform.h, строка 107 · prototype

```
SpeedTreeDataBuffer::st_float16::st_float16()
```

Вхождение вызова · строки 107–107

```
107 В теле другой функции вызывается st_float16( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937194"></a>

## SpeedTreeDataBuffer::st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform.h, строка 108 · prototype

```
SpeedTreeDataBuffer::st_float16::st_float16(st_float32 fSinglePrecision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937195"></a>

## SpeedTreeDataBuffer::st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform.h, строка 109 · prototype

```
SpeedTreeDataBuffer::st_float16::st_float16(const st_float16 & hfCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937196"></a>

## SpeedTreeDataBuffer::st_float16::operator st_float32

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform.h, строка 111 · prototype

```
SpeedTreeDataBuffer::st_float16::operator st_float32(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937197"></a>

## st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform_inl.h, строка 63 · function

```
st_float16::st_float16()
```

AST · строки 63–66

```
65 Записывает в *this значение st_float16(0.0f)
```

<a id="sym-1937198"></a>

## st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform_inl.h, строка 72 · function

```
st_float16::st_float16(st_float32 fSinglePrecision)
```

AST · строки 72–121

```
74 Операция — union { st_float32 f; st_uint32 x; }
80 Записывает в f значение fSinglePrecision
81 Объявляет — st_uint32 sign = (st_uint16) (x >> 31);
82 Объявляет — st_uint32 mantissa;
83 Объявляет — st_uint32 exp;
86 Записывает в mantissa значение x & ((1 << 23) - 1)
89 Записывает в exp значение x & FLOAT_MAX_BIASED_EXP
91 Если (exp >= HALF_FLOAT_MAX_BIASED_EXP_AS_SINGLE_FP_EXP)
94   Если (mantissa && (exp == FLOAT_MAX_BIASED_EXP))
97     Записывает в mantissa значение (1 << 23) - 1
99   Иначе
102     Записывает в mantissa значение 0
104   Записывает в m_uiValue значение (((st_uint16)sign) << 15) | (st_uint16)(HALF_FLOAT_MAX_BIASED_EXP) | (st_uint16)(mantissa >> 13)
108 Иначе
108   Если (exp <= HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP)
111     Записывает в exp значение (HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP - exp) >> 23
112     Обновляет mantissa операцией >>= с (14 + exp)
113     Записывает в m_uiValue значение (((st_uint16)sign) << 15) | (st_uint16)(mantissa)
115   Иначе
117     Записывает в m_uiValue значение (((st_uint16)sign) << 15) | (st_uint16)((exp - HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP) >> 13) | (st_uint16)(mantissa >> 13)
```

<a id="sym-1937199"></a>

## st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform_inl.h, строка 127 · function

```
st_float16::st_float16(const st_float16 & hfCopy)
```

Выполняет присваивание m_uiValue из hfCopy.m_uiValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в m_uiValue значение hfCopy.m_uiValue
```

<a id="sym-1937200"></a>

## st_float16::operator st_float32

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/Platform_inl.h, строка 136 · function

```
st_float16::operator st_float32(void) const
```

Границы Ctags · строки 136–193

```
138 Объявляет — st_uint32 sign = (st_uint32) (m_uiValue >> 15);
139 Объявляет — st_uint32 mantissa = (st_uint32) (m_uiValue & ((1 << 10) - 1));
140 Объявляет — st_uint32 exp = (st_uint32) (m_uiValue & HALF_FLOAT_MAX_BIASED_EXP);
141 Операция — union { st_float32 f; st_uint32 x; }
147 Если (exp == HALF_FLOAT_MAX_BIASED_EXP)
152   Записывает в exp значение FLOAT_MAX_BIASED_EXP
154   Если (mantissa)
155     Записывает в mantissa значение (1 << 23) - 1
157 Иначе
157   Если (exp == 0x0)
160     Если (mantissa)
162       Обновляет mantissa операцией <<= с 1
163       Записывает в exp значение HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP
166       Цикл с условием — while ((mantissa & (1 << 10)) == 0)
170         Обновляет mantissa операцией <<= с 1
171         Обновляет exp операцией -= с (1 << 23)
175       Обновляет mantissa операцией &= с ((1 << 10) - 1)
178       Обновляет mantissa операцией <<= с 13
181   Иначе
184     Обновляет mantissa операцией <<= с 13
187     Записывает в exp значение (exp << 13) + HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP
190 Записывает в x значение (sign << 31) | exp | mantissa
192 Возвращает f
```

<a id="sym-1937201"></a>

## SpeedTreeDataBuffer::GameEngine8::CLod::Vertices

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 242 · function

```
ST_INLINE CArray<SVertex> SpeedTreeDataBuffer::GameEngine8::CLod::Vertices(void)
```

AST · строки 242–242

```
242 Возвращает GetContainer<CArray<SVertex> >(0)
```

<a id="sym-1937202"></a>

## SpeedTreeDataBuffer::GameEngine8::CLod::Indices

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 243 · function

```
ST_INLINE CArray<st_uint32> SpeedTreeDataBuffer::GameEngine8::CLod::Indices(void)
```

AST · строки 243–243

```
243 Возвращает GetContainer<CArray<st_uint32> >(1)
```

<a id="sym-1937203"></a>

## SpeedTreeDataBuffer::GameEngine8::CLod::DrawCalls

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 244 · function

```
ST_INLINE CArray<SDrawCall> SpeedTreeDataBuffer::GameEngine8::CLod::DrawCalls(void)
```

AST · строки 244–244

```
244 Возвращает GetContainer<CArray<SDrawCall> >(2)
```

<a id="sym-1937204"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterialMap::Used

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 250 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine8::CMaterialMap::Used(void)
```

AST · строки 250–250

```
250 Возвращает GetValue<st_bool>(0)
```

<a id="sym-1937205"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterialMap::Path

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 251 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine8::CMaterialMap::Path(void)
```

AST · строки 251–251

```
251 Возвращает GetContainer<CString>(1)
```

<a id="sym-1937206"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterialMap::Color

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 252 · function

```
ST_INLINE Vec4 SpeedTreeDataBuffer::GameEngine8::CMaterialMap::Color(void)
```

AST · строки 252–252

```
252 Возвращает GetValue<Vec4>(2)
```

<a id="sym-1937207"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterial::Name

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 258 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine8::CMaterial::Name(void)
```

AST · строки 258–258

```
258 Возвращает GetContainer<CString>(0)
```

<a id="sym-1937208"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterial::TwoSided

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 259 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine8::CMaterial::TwoSided(void)
```

AST · строки 259–259

```
259 Возвращает GetValue<st_bool>(1)
```

<a id="sym-1937209"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterial::Billboard

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 260 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine8::CMaterial::Billboard(void)
```

AST · строки 260–260

```
260 Возвращает GetValue<st_bool>(2)
```

<a id="sym-1937210"></a>

## SpeedTreeDataBuffer::GameEngine8::CMaterial::Maps

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 261 · function

```
ST_INLINE CTableArray<CMaterialMap> SpeedTreeDataBuffer::GameEngine8::CMaterial::Maps(void)
```

AST · строки 261–261

```
261 Возвращает GetContainer<CTableArray<CMaterialMap> >(3)
```

<a id="sym-1937211"></a>

## SpeedTreeDataBuffer::GameEngine8::CCollisionObject::Position

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 267 · function

```
ST_INLINE Vec3 SpeedTreeDataBuffer::GameEngine8::CCollisionObject::Position(void)
```

AST · строки 267–267

```
267 Возвращает GetValue<Vec3>(0)
```

<a id="sym-1937212"></a>

## SpeedTreeDataBuffer::GameEngine8::CCollisionObject::Position2

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 268 · function

```
ST_INLINE Vec3 SpeedTreeDataBuffer::GameEngine8::CCollisionObject::Position2(void)
```

AST · строки 268–268

```
268 Возвращает GetValue<Vec3>(1)
```

<a id="sym-1937213"></a>

## SpeedTreeDataBuffer::GameEngine8::CCollisionObject::Radius

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 269 · function

```
ST_INLINE float SpeedTreeDataBuffer::GameEngine8::CCollisionObject::Radius(void)
```

AST · строки 269–269

```
269 Возвращает GetValue<float>(2)
```

<a id="sym-1937214"></a>

## SpeedTreeDataBuffer::GameEngine8::CCollisionObject::UserData

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 270 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine8::CCollisionObject::UserData(void)
```

AST · строки 270–270

```
270 Возвращает GetContainer<CString>(3)
```

<a id="sym-1937215"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::VersionMajor

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 282 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine8::CTree::VersionMajor(void)
```

AST · строки 282–282

```
282 Возвращает GetValue<st_uint32>(0)
```

<a id="sym-1937216"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::VersionMinor

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 283 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine8::CTree::VersionMinor(void)
```

AST · строки 283–283

```
283 Возвращает GetValue<st_uint32>(1)
```

<a id="sym-1937217"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::LastLodIsBillboard

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 286 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine8::CTree::LastLodIsBillboard(void)
```

AST · строки 286–286

```
286 Возвращает GetValue<st_bool>(2)
```

<a id="sym-1937218"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::Lods

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 287 · function

```
ST_INLINE CTableArray<CLod> SpeedTreeDataBuffer::GameEngine8::CTree::Lods(void)
```

AST · строки 287–287

```
287 Возвращает GetContainer<CTableArray<CLod> >(3)
```

<a id="sym-1937219"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::CollisionObjects

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 288 · function

```
ST_INLINE CTableArray<CCollisionObject> SpeedTreeDataBuffer::GameEngine8::CTree::CollisionObjects(void)
```

AST · строки 288–288

```
288 Возвращает GetContainer<CTableArray<CCollisionObject> >(4)
```

<a id="sym-1937220"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::Materials

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 291 · function

```
ST_INLINE CTableArray<CMaterial> SpeedTreeDataBuffer::GameEngine8::CTree::Materials(void)
```

AST · строки 291–291

```
291 Возвращает GetContainer<CTableArray<CMaterial> >(5)
```

<a id="sym-1937221"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::LightmapSize

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 292 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine8::CTree::LightmapSize(void)
```

AST · строки 292–292

```
292 Возвращает GetValue<st_uint32>(6)
```

<a id="sym-1937222"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::Wind

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 295 · function

```
ST_INLINE const SWindConfig & SpeedTreeDataBuffer::GameEngine8::CTree::Wind(void)
```

Границы Ctags · строки 295–295

```
295 Возвращает GetValue<SWindConfig>(7)
```

<a id="sym-1937223"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::Bones

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 298 · function

```
ST_INLINE const CArray<SBone> SpeedTreeDataBuffer::GameEngine8::CTree::Bones(void)
```

AST · строки 298–298

```
298 Возвращает GetContainer<CArray<SBone> >(8)
```

<a id="sym-1937224"></a>

## SpeedTreeDataBuffer::GameEngine8::CTree::FileToken

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader8.h, строка 301 · function

```
ST_INLINE const st_char * SpeedTreeDataBuffer::GameEngine8::CTree::FileToken(void) const
```

AST · строки 301–301

```
301 Возвращает "SpeedTree___"
```

<a id="sym-1937225"></a>

## SpeedTreeDataBuffer::GameEngine9::CLod::Vertices

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 106 · function

```
ST_INLINE CArray<SVertex> SpeedTreeDataBuffer::GameEngine9::CLod::Vertices(void)
```

AST · строки 106–106

```
106 Возвращает GetContainer<CArray<SVertex> >(0)
```

<a id="sym-1937226"></a>

## SpeedTreeDataBuffer::GameEngine9::CLod::Indices

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 107 · function

```
ST_INLINE CArray<st_uint32> SpeedTreeDataBuffer::GameEngine9::CLod::Indices(void)
```

AST · строки 107–107

```
107 Возвращает GetContainer<CArray<st_uint32> >(1)
```

<a id="sym-1937227"></a>

## SpeedTreeDataBuffer::GameEngine9::CLod::DrawCalls

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 108 · function

```
ST_INLINE CArray<SDrawCall> SpeedTreeDataBuffer::GameEngine9::CLod::DrawCalls(void)
```

AST · строки 108–108

```
108 Возвращает GetContainer<CArray<SDrawCall> >(2)
```

<a id="sym-1937228"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterialMap::Used

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 114 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CMaterialMap::Used(void)
```

AST · строки 114–114

```
114 Возвращает GetValue<st_bool>(0)
```

<a id="sym-1937229"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterialMap::Path

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 115 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine9::CMaterialMap::Path(void)
```

AST · строки 115–115

```
115 Возвращает GetContainer<CString>(1)
```

<a id="sym-1937230"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterialMap::Color

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 116 · function

```
ST_INLINE Vec4 SpeedTreeDataBuffer::GameEngine9::CMaterialMap::Color(void)
```

AST · строки 116–116

```
116 Возвращает GetValue<Vec4>(2)
```

<a id="sym-1937231"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterial::Name

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 122 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine9::CMaterial::Name(void)
```

AST · строки 122–122

```
122 Возвращает GetContainer<CString>(0)
```

<a id="sym-1937232"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterial::TwoSided

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 123 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CMaterial::TwoSided(void)
```

AST · строки 123–123

```
123 Возвращает GetValue<st_bool>(1)
```

<a id="sym-1937233"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterial::FlipNormalsOnBackside

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 124 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CMaterial::FlipNormalsOnBackside(void)
```

AST · строки 124–124

```
124 Возвращает GetValue<st_bool>(2)
```

<a id="sym-1937234"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterial::Billboard

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 125 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CMaterial::Billboard(void)
```

AST · строки 125–125

```
125 Возвращает GetValue<st_bool>(3)
```

<a id="sym-1937235"></a>

## SpeedTreeDataBuffer::GameEngine9::CMaterial::Maps

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 126 · function

```
ST_INLINE CTableArray<CMaterialMap> SpeedTreeDataBuffer::GameEngine9::CMaterial::Maps(void)
```

AST · строки 126–126

```
126 Возвращает GetContainer<CTableArray<CMaterialMap> >(4)
```

<a id="sym-1937236"></a>

## SpeedTreeDataBuffer::GameEngine9::CBillboardInfo::LastLodIsBillboard

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 132 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CBillboardInfo::LastLodIsBillboard(void)
```

AST · строки 132–132

```
132 Возвращает GetValue<st_bool>(0)
```

<a id="sym-1937237"></a>

## SpeedTreeDataBuffer::GameEngine9::CBillboardInfo::IncludesTopDown

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 133 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CBillboardInfo::IncludesTopDown(void)
```

AST · строки 133–133

```
133 Возвращает GetValue<st_bool>(1)
```

<a id="sym-1937238"></a>

## SpeedTreeDataBuffer::GameEngine9::CBillboardInfo::SideViewCount

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 134 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine9::CBillboardInfo::SideViewCount(void)
```

AST · строки 134–134

```
134 Возвращает GetValue<st_uint32>(2)
```

<a id="sym-1937239"></a>

## SpeedTreeDataBuffer::GameEngine9::CCollisionObject::Position

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 140 · function

```
ST_INLINE Vec3 SpeedTreeDataBuffer::GameEngine9::CCollisionObject::Position(void)
```

AST · строки 140–140

```
140 Возвращает GetValue<Vec3>(0)
```

<a id="sym-1937240"></a>

## SpeedTreeDataBuffer::GameEngine9::CCollisionObject::Position2

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 141 · function

```
ST_INLINE Vec3 SpeedTreeDataBuffer::GameEngine9::CCollisionObject::Position2(void)
```

AST · строки 141–141

```
141 Возвращает GetValue<Vec3>(1)
```

<a id="sym-1937241"></a>

## SpeedTreeDataBuffer::GameEngine9::CCollisionObject::Radius

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 142 · function

```
ST_INLINE float SpeedTreeDataBuffer::GameEngine9::CCollisionObject::Radius(void)
```

AST · строки 142–142

```
142 Возвращает GetValue<float>(2)
```

<a id="sym-1937242"></a>

## SpeedTreeDataBuffer::GameEngine9::CCollisionObject::UserData

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 143 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine9::CCollisionObject::UserData(void)
```

AST · строки 143–143

```
143 Возвращает GetContainer<CString>(3)
```

<a id="sym-1937243"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::StrengthResponse

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 153 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::StrengthResponse(void)
```

AST · строки 153–153

```
153 Возвращает GetValue<st_float32>(0)
```

<a id="sym-1937244"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::DirectionResponse

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 154 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::DirectionResponse(void)
```

AST · строки 154–154

```
154 Возвращает GetValue<st_float32>(1)
```

<a id="sym-1937245"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustFrequency

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 156 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustFrequency(void)
```

AST · строки 156–156

```
156 Возвращает GetValue<st_float32>(5)
```

<a id="sym-1937246"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustStrengthMin

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 157 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustStrengthMin(void)
```

AST · строки 157–157

```
157 Возвращает GetValue<st_float32>(6)
```

<a id="sym-1937247"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustStrengthMax

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 158 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustStrengthMax(void)
```

AST · строки 158–158

```
158 Возвращает GetValue<st_float32>(7)
```

<a id="sym-1937248"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustDurationMin

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 159 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustDurationMin(void)
```

AST · строки 159–159

```
159 Возвращает GetValue<st_float32>(8)
```

<a id="sym-1937249"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustDurationMax

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 160 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustDurationMax(void)
```

AST · строки 160–160

```
160 Возвращает GetValue<st_float32>(9)
```

<a id="sym-1937250"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustRiseScalar

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 161 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustRiseScalar(void)
```

AST · строки 161–161

```
161 Возвращает GetValue<st_float32>(10)
```

<a id="sym-1937251"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustFallScalar

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 162 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::GustFallScalar(void)
```

AST · строки 162–162

```
162 Возвращает GetValue<st_float32>(11)
```

<a id="sym-1937252"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::CurrentStrength

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 164 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigCommon::CurrentStrength(void)
```

AST · строки 164–164

```
164 Возвращает GetValue<st_float32>(15)
```

<a id="sym-1937253"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Bend

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 173 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Bend(void)
```

AST · строки 173–173

```
173 Возвращает GetContainer<CArray<st_float32> >(0)
```

<a id="sym-1937254"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Oscillation

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 174 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Oscillation(void)
```

AST · строки 174–174

```
174 Возвращает GetContainer<CArray<st_float32> >(1)
```

<a id="sym-1937255"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Speed

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 175 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Speed(void)
```

AST · строки 175–175

```
175 Возвращает GetContainer<CArray<st_float32> >(2)
```

<a id="sym-1937256"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Turbulence

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 176 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Turbulence(void)
```

AST · строки 176–176

```
176 Возвращает GetContainer<CArray<st_float32> >(3)
```

<a id="sym-1937257"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Flexibility

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 177 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Flexibility(void)
```

AST · строки 177–177

```
177 Возвращает GetContainer<CArray<st_float32> >(4)
```

<a id="sym-1937258"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Independence

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 178 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CBranch::Independence(void)
```

AST · строки 178–178

```
178 Возвращает GetValue<st_float32>(5)
```

<a id="sym-1937259"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Planar

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 184 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Planar(void)
```

AST · строки 184–184

```
184 Возвращает GetContainer<CArray<st_float32> >(0)
```

<a id="sym-1937260"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Directional

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 185 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Directional(void)
```

AST · строки 185–185

```
185 Возвращает GetContainer<CArray<st_float32> >(1)
```

<a id="sym-1937261"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Speed

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 186 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Speed(void)
```

AST · строки 186–186

```
186 Возвращает GetContainer<CArray<st_float32> >(2)
```

<a id="sym-1937262"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Flexibility

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 187 · function

```
ST_INLINE CArray<st_float32> SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Flexibility(void)
```

AST · строки 187–187

```
187 Возвращает GetContainer<CArray<st_float32> >(3)
```

<a id="sym-1937263"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Shimmer

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 188 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Shimmer(void)
```

AST · строки 188–188

```
188 Возвращает GetValue<st_float32>(4)
```

<a id="sym-1937264"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Independence

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 189 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::CRipple::Independence(void)
```

AST · строки 189–189

```
189 Возвращает GetValue<st_float32>(5)
```

<a id="sym-1937265"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Common

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 192 · function

```
ST_INLINE CWindConfigCommon SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Common(void)
```

AST · строки 192–192

```
192 Возвращает GetContainer<CWindConfigCommon>(0)
```

<a id="sym-1937266"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Shared

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 193 · function

```
ST_INLINE CBranch SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Shared(void)
```

AST · строки 193–193

```
193 Возвращает GetContainer<CBranch>(1)
```

<a id="sym-1937267"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch1

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 194 · function

```
ST_INLINE CBranch SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch1(void)
```

AST · строки 194–194

```
194 Возвращает GetContainer<CBranch>(2)
```

<a id="sym-1937268"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch2

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 195 · function

```
ST_INLINE CBranch SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch2(void)
```

AST · строки 195–195

```
195 Возвращает GetContainer<CBranch>(3)
```

<a id="sym-1937269"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Ripple

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 196 · function

```
ST_INLINE CRipple SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Ripple(void)
```

AST · строки 196–196

```
196 Возвращает GetContainer<CRipple>(4)
```

<a id="sym-1937270"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::SharedStartHeight

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 198 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::SharedStartHeight(void)
```

AST · строки 198–198

```
198 Возвращает GetValue<st_float32>(10)
```

<a id="sym-1937271"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch1StretchLimit

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 199 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch1StretchLimit(void)
```

AST · строки 199–199

```
199 Возвращает GetValue<st_float32>(11)
```

<a id="sym-1937272"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch2StretchLimit

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 200 · function

```
ST_INLINE st_float32 SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::Branch2StretchLimit(void)
```

AST · строки 200–200

```
200 Возвращает GetValue<st_float32>(12)
```

<a id="sym-1937273"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoShared

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 202 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoShared(void)
```

AST · строки 202–202

```
202 Возвращает GetValue<st_bool>(15)
```

<a id="sym-1937274"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoBranch1

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 203 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoBranch1(void)
```

AST · строки 203–203

```
203 Возвращает GetValue<st_bool>(16)
```

<a id="sym-1937275"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoBranch2

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 204 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoBranch2(void)
```

AST · строки 204–204

```
204 Возвращает GetValue<st_bool>(17)
```

<a id="sym-1937276"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoRipple

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 205 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoRipple(void)
```

AST · строки 205–205

```
205 Возвращает GetValue<st_bool>(18)
```

<a id="sym-1937277"></a>

## SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoShimmer

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 206 · function

```
ST_INLINE st_bool SpeedTreeDataBuffer::GameEngine9::CWindConfigSDK::DoShimmer(void)
```

AST · строки 206–206

```
206 Возвращает GetValue<st_bool>(19)
```

<a id="sym-1937278"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::VersionMajor

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 218 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine9::CTree::VersionMajor(void)
```

AST · строки 218–218

```
218 Возвращает GetValue<st_uint32>(0)
```

<a id="sym-1937279"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::VersionMinor

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 219 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine9::CTree::VersionMinor(void)
```

AST · строки 219–219

```
219 Возвращает GetValue<st_uint32>(1)
```

<a id="sym-1937280"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::Lods

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 222 · function

```
ST_INLINE CTableArray<CLod> SpeedTreeDataBuffer::GameEngine9::CTree::Lods(void)
```

AST · строки 222–222

```
222 Возвращает GetContainer<CTableArray<CLod> >(5)
```

<a id="sym-1937281"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::BillboardInfo

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 223 · function

```
ST_INLINE CBillboardInfo SpeedTreeDataBuffer::GameEngine9::CTree::BillboardInfo(void)
```

AST · строки 223–223

```
223 Возвращает GetContainer<CBillboardInfo>(6)
```

<a id="sym-1937282"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::CollisionObjects

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 224 · function

```
ST_INLINE CTableArray<CCollisionObject> SpeedTreeDataBuffer::GameEngine9::CTree::CollisionObjects(void)
```

AST · строки 224–224

```
224 Возвращает GetContainer<CTableArray<CCollisionObject> >(7)
```

<a id="sym-1937283"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::Materials

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 227 · function

```
ST_INLINE CTableArray<CMaterial> SpeedTreeDataBuffer::GameEngine9::CTree::Materials(void)
```

AST · строки 227–227

```
227 Возвращает GetContainer<CTableArray<CMaterial> >(10)
```

<a id="sym-1937284"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::LightmapSize

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 228 · function

```
ST_INLINE st_uint32 SpeedTreeDataBuffer::GameEngine9::CTree::LightmapSize(void)
```

AST · строки 228–228

```
228 Возвращает GetValue<st_uint32>(11)
```

<a id="sym-1937285"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::TexturePacker

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 229 · function

```
ST_INLINE CString SpeedTreeDataBuffer::GameEngine9::CTree::TexturePacker(void)
```

AST · строки 229–229

```
229 Возвращает GetContainer<CString>(12)
```

<a id="sym-1937286"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::Wind

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 232 · function

```
ST_INLINE CWindConfigSDK SpeedTreeDataBuffer::GameEngine9::CTree::Wind(void)
```

AST · строки 232–232

```
232 Возвращает GetContainer<CWindConfigSDK>(15)
```

<a id="sym-1937287"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::Bones

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 235 · function

```
ST_INLINE CArray<SBone> SpeedTreeDataBuffer::GameEngine9::CTree::Bones(void)
```

AST · строки 235–235

```
235 Возвращает GetContainer<CArray<SBone> >(20)
```

<a id="sym-1937288"></a>

## SpeedTreeDataBuffer::GameEngine9::CTree::FileToken

Source/ThirdParty/SpeedTree/SpeedTreeDataBuffer/TreeReader9.h, строка 238 · function

```
ST_INLINE const st_char * SpeedTreeDataBuffer::GameEngine9::CTree::FileToken(void) const
```

AST · строки 238–238

```
238 Возвращает "SpeedTree9______"
```

<a id="sym-1937289"></a>

## SpeedTree::CAllocator::~CAllocator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Allocator.h, строка 67 · function

```
SpeedTree::CAllocator::~CAllocator()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1937290"></a>

## SpeedTree::CAllocator::Alloc

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Allocator.h, строка 69 · prototype

```
void * SpeedTree::CAllocator::Alloc(size_t BlockSize,EAllocationType eType)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937291"></a>

## SpeedTree::CAllocator::Free

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Allocator.h, строка 70 · prototype

```
void SpeedTree::CAllocator::Free(void * pBlock)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937292"></a>

## SpeedTree::CAllocator::TrackAlloc

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Allocator.h, строка 72 · prototype

```
void ST_CALL_CONV SpeedTree::CAllocator::TrackAlloc(const char * pDescription,void * pBlock,size_t sAmount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1939.md#sym-1938220) · [строка 148](symbols-1939.md#sym-1938221)

<a id="sym-1937293"></a>

## SpeedTree::CAllocator::TrackFree

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Allocator.h, строка 73 · prototype

```
void ST_CALL_CONV SpeedTree::CAllocator::TrackFree(void * pBlock,size_t sAmount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-1939.md#sym-1938222) · [строка 212](symbols-1939.md#sym-1938223)

<a id="sym-1937294"></a>

## SpeedTree::CAllocator::Report

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Allocator.h, строка 74 · prototype

```
bool ST_CALL_CONV SpeedTree::CAllocator::Report(const char * pFilename=0,bool bFreeTrackingData=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937295"></a>

## SpeedTree::CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 67 · prototype

```
SpeedTree::CArray::CArray()
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается CArray( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937296"></a>

## SpeedTree::CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 68 · prototype

```
SpeedTree::CArray::CArray(size_t uiSize,const T & tDefault=T ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1937297"></a>

## SpeedTree::CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 69 · prototype

```
SpeedTree::CArray::CArray(const CArray & cCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937298"></a>

## SpeedTree::CArray::~CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 70 · prototype

```
SpeedTree::CArray::~CArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937299"></a>

## SpeedTree::CArray::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 73 · prototype

```
void SpeedTree::CArray::clear(void)
```

Комментарий исходника

```
standard functions
```

<a id="sym-1937300"></a>

## SpeedTree::CArray::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 74 · prototype

```
bool SpeedTree::CArray::empty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937301"></a>

## SpeedTree::CArray::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 75 · prototype

```
size_t SpeedTree::CArray::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937302"></a>

## SpeedTree::CArray::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 76 · prototype

```
size_t SpeedTree::CArray::capacity(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937303"></a>

## SpeedTree::CArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 77 · prototype

```
bool SpeedTree::CArray::resize(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937304"></a>

## SpeedTree::CArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 78 · prototype

```
bool SpeedTree::CArray::resize(size_t uiSize,const T & tDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937305"></a>

## SpeedTree::CArray::reserve

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 79 · prototype

```
bool SpeedTree::CArray::reserve(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937306"></a>

## SpeedTree::CArray::push_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 80 · prototype

```
bool SpeedTree::CArray::push_back(const T & tNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937307"></a>

## SpeedTree::CArray::pop_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 81 · prototype

```
void SpeedTree::CArray::pop_back(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937308"></a>

## SpeedTree::CArray::clip

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 82 · prototype

```
void SpeedTree::CArray::clip(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937309"></a>

## SpeedTree::CArray::erase_all

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 83 · prototype

```
void SpeedTree::CArray::erase_all(const T & tErase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937310"></a>

## SpeedTree::CArray::front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 84 · prototype

```
T & SpeedTree::CArray::front(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937311"></a>

## SpeedTree::CArray::back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 85 · prototype

```
T & SpeedTree::CArray::back(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937312"></a>

## SpeedTree::CArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 86 · prototype

```
T & SpeedTree::CArray::at(size_t uiIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937313"></a>

## SpeedTree::CArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 87 · prototype

```
const T & SpeedTree::CArray::at(size_t uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937314"></a>

## SpeedTree::CArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 88 · prototype

```
T & SpeedTree::CArray::operator [] (size_t uiIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937315"></a>

## SpeedTree::CArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 89 · prototype

```
const T & SpeedTree::CArray::operator [] (size_t uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937316"></a>

## SpeedTree::CArray::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 90 · prototype

```
CArray & SpeedTree::CArray::operator =(const CArray & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937317"></a>

## SpeedTree::CArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 94 · prototype

```
void SpeedTree::CArray::sort(const CompareFunctor & Compare,bool bMemorySwap=false)
```

Комментарий исходника

```
sorting
```

<a id="sym-1937318"></a>

## SpeedTree::CArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 95 · prototype

```
void SpeedTree::CArray::sort(bool bMemorySwap=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937319"></a>

## SpeedTree::CArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 100 · prototype

```
iterator SpeedTree::CArray::begin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937320"></a>

## SpeedTree::CArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 101 · prototype

```
iterator SpeedTree::CArray::end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937321"></a>

## SpeedTree::CArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 102 · prototype

```
const_iterator SpeedTree::CArray::begin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937322"></a>

## SpeedTree::CArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 103 · prototype

```
const_iterator SpeedTree::CArray::end(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937323"></a>

## SpeedTree::CArray::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 104 · prototype

```
iterator SpeedTree::CArray::erase(iterator iterWhere)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937324"></a>

## SpeedTree::CArray::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 105 · prototype

```
iterator SpeedTree::CArray::insert(iterator iterWhere,const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937325"></a>

## SpeedTree::CArray::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 108 · prototype

```
iterator SpeedTree::CArray::lower(const T & tData)
```

Комментарий исходника

```
these only work correctly on a sorted array
```

<a id="sym-1937326"></a>

## SpeedTree::CArray::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 109 · prototype

```
iterator SpeedTree::CArray::higher(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937327"></a>

## SpeedTree::CArray::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 110 · prototype

```
void SpeedTree::CArray::lower_and_higher(const T & tData,iterator & iterLower,iterator & iterHigher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937328"></a>

## SpeedTree::CArray::insert_sorted

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 111 · prototype

```
iterator SpeedTree::CArray::insert_sorted(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937329"></a>

## SpeedTree::CArray::insert_sorted_unique

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 112 · prototype

```
iterator SpeedTree::CArray::insert_sorted_unique(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937330"></a>

## SpeedTree::CArray::SetExternalMemory

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 115 · prototype

```
void SpeedTree::CArray::SetExternalMemory(unsigned char * pMemory,size_t uiSize)
```

Комментарий исходника

```
in-place usage
```

<a id="sym-1937331"></a>

## SpeedTree::CArray::SetHeapDescription

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 118 · prototype

```
void SpeedTree::CArray::SetHeapDescription(const char * pDesc)
```

Комментарий исходника

```
internal
```

<a id="sym-1937332"></a>

## SpeedTree::CArray::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 121 · prototype

```
T * SpeedTree::CArray::Allocate(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937333"></a>

## SpeedTree::CArray::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 122 · prototype

```
void SpeedTree::CArray::Deallocate(T * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937334"></a>

## SpeedTree::CDefaultArraySort::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 140 · function

```
bool SpeedTree::CDefaultArraySort::operator () (const T & tLeft,const T & tRight) const
```

AST · строки 140–140

```
140 Возвращает (tLeft < tRight)
```

<a id="sym-1937335"></a>

## SpeedTree::CReverseArraySort::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array.h, строка 146 · function

```
bool SpeedTree::CReverseArraySort::operator () (const T & tLeft,const T & tRight) const
```

AST · строки 146–146

```
146 Возвращает (tRight < tLeft)
```

<a id="sym-1937336"></a>

## CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 30 · function

```
ST_INLINE CArray::CArray()
```

Границы Ctags · строки 30–37

```
36 Пустое тело функции.
```

<a id="sym-1937337"></a>

## CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 44 · function

```
ST_INLINE CArray::CArray(size_t uiSize,const T & tDefault)
```

Передаёт управление resize с аргументами uiSize, tDefault. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 44–52

```
51 Вызывает resize(uiSize, tDefault)
```

<a id="sym-1937338"></a>

## CArray::CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 59 · function

```
ST_INLINE CArray::CArray(const CArray<T,bUseCustomAllocator> & cCopy)
```

Границы Ctags · строки 59–66

```
65 Записывает в *this значение cCopy
```

<a id="sym-1937339"></a>

## CArray::~CArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 73 · function

```
ST_INLINE CArray::~CArray()
```

AST · строки 73–78

```
75 Если (m_bExternalMemory)
76   Вызывает SetExternalMemory(NULL, 0)
77 Вызывает clear( )
```

<a id="sym-1937340"></a>

## CArray::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 85 · function

```
ST_INLINE void CArray::clear(void)
```

AST · строки 85–97

```
87 Если (m_bExternalMemory)
89   Записывает в m_uiSize значение 0
91 Иначе
93   Вызывает Deallocate(m_pData)
94   Записывает в m_pData значение NULL
95   Записывает в m_uiSize значение m_uiDataSize = 0
```

<a id="sym-1937341"></a>

## CArray::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 104 · function

```
ST_INLINE bool CArray::empty(void) const
```

Возвращает результат применения оператора ! к m_uiSize.

AST · строки 104–107

```
106 Возвращает !m_uiSize
```

<a id="sym-1937342"></a>

## CArray::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 114 · function

```
ST_INLINE size_t CArray::size(void) const
```

AST · строки 114–117

```
116 Возвращает m_uiSize
```

<a id="sym-1937343"></a>

## CArray::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 124 · function

```
ST_INLINE size_t CArray::capacity(void) const
```

AST · строки 124–127

```
126 Возвращает m_uiDataSize
```

<a id="sym-1937344"></a>

## CArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 134 · function

```
ST_INLINE bool CArray::resize(size_t uiSize)
```

AST · строки 134–145

```
136 Если (reserve(uiSize))
138   Записывает в m_uiSize значение uiSize
139   Возвращает true
142 Записывает в m_uiSize значение m_uiDataSize
144 Возвращает false
```

<a id="sym-1937345"></a>

## CArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 152 · function

```
ST_INLINE bool CArray::resize(size_t uiSize,const T & tDefault)
```

AST · строки 152–167

```
154 Объявляет — bool bReturn = false;
155 Объявляет — size_t uiEnd = m_uiDataSize;
156 Если (reserve(uiSize))
158   Записывает в uiEnd значение uiSize
159   Записывает в bReturn значение true
162 Цикл — for (size_t i = m_uiSize; i < uiEnd; ++i)
163   Записывает в m_pData[i] значение tDefault
164 Записывает в m_uiSize значение uiEnd
166 Возвращает bReturn
```

<a id="sym-1937346"></a>

## CArray::reserve

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 174 · function

```
ST_INLINE bool CArray::reserve(size_t uiSize)
```

AST · строки 174–198

```
176 Если (m_bExternalMemory)
178   Возвращает (uiSize <= m_uiDataSize)
181 Если (uiSize > m_uiDataSize)
183   Объявляет — T* pNewData = Allocate(uiSize);
184   Если (m_uiSize > 0)
186     Объявляет — T* pNew = pNewData;
187     Объявляет — T* pOld = m_pData;
188     Цикл — for (size_t i = 0; i < m_uiSize; ++pNew, ++pOld, ++i)
189       Записывает в *pNew значение *pOld
192   Вызывает Deallocate(m_pData)
193   Записывает в m_pData значение pNewData
194   Записывает в m_uiDataSize значение uiSize
197 Возвращает true
```

<a id="sym-1937347"></a>

## CArray::push_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 205 · function

```
ST_INLINE bool CArray::push_back(const T & tNew)
```

AST · строки 205–228

```
207 Объявляет — bool bReturn = true;
209 Если (m_bExternalMemory)
211   Если (m_uiSize < m_uiDataSize)
212     Записывает в m_pData[m_uiSize++] значение tNew
213   Иначе
214     Записывает в bReturn значение false
216 Иначе
218   Если (m_uiSize == m_uiDataSize)
220     Если (m_uiDataSize < 8)
221       Записывает в m_uiDataSize значение 8
222     Вызывает reserve(m_uiDataSize * 2 + 1)
224   Записывает в m_pData[m_uiSize++] значение tNew
227 Возвращает bReturn
```

<a id="sym-1937348"></a>

## CArray::pop_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 235 · function

```
ST_INLINE void CArray::pop_back(void)
```

AST · строки 235–239

```
237 Если (m_uiSize > 0)
238   Операция — --m_uiSize
```

<a id="sym-1937349"></a>

## CArray::clip

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 246 · function

```
ST_INLINE void CArray::clip(void)
```

AST · строки 246–264

```
248 Если (!m_bExternalMemory && m_uiDataSize > m_uiSize)
250   Если (m_uiSize > 0)
252     Объявляет — T* pNewData = Allocate(m_uiSize);
253     Объявляет — T* pNew = pNewData;
254     Объявляет — T* pOld = m_pData;
255     Цикл — for (size_t i = 0; i < m_uiSize; ++pNew, ++pOld, ++i)
256       Записывает в *pNew значение *pOld
257     Вызывает Deallocate(m_pData)
258     Записывает в m_pData значение pNewData
259     Записывает в m_uiDataSize значение m_uiSize
261   Иначе
262     Вызывает clear( )
```

<a id="sym-1937350"></a>

## CArray::erase_all

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 271 · function

```
ST_INLINE void CArray::erase_all(const T & tErase)
```

AST · строки 271–282

```
273 Если (m_uiSize > 0)
275   Объявляет — iterator iterTest = m_pData + m_uiSize;
276   Цикл с условием — while (--iterTest >= m_pData)
278     Если (*iterTest == tErase)
279       Вызывает erase(iterTest)
```

<a id="sym-1937351"></a>

## CArray::front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 289 · function

```
ST_INLINE T & CArray::front(void)
```

Возвращает результат индексирования m_pData значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_pData.

Границы Ctags · строки 289–292

```
291 Возвращает m_pData[0]
```

<a id="sym-1937352"></a>

## CArray::back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 299 · function

```
ST_INLINE T & CArray::back(void)
```

Границы Ctags · строки 299–302

```
301 Возвращает m_pData[m_uiSize - 1]
```

<a id="sym-1937353"></a>

## CArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 309 · function

```
ST_INLINE T & CArray::operator [] (size_t uiIndex)
```

Границы Ctags · строки 309–314

```
311 Вызывает st_assert(uiIndex < m_uiSize, "CArray index out of range")
313 Возвращает m_pData[uiIndex]
```

<a id="sym-1937354"></a>

## CArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 321 · function

```
ST_INLINE const T & CArray::operator [] (size_t uiIndex) const
```

Границы Ctags · строки 321–326

```
323 Вызывает st_assert(uiIndex < m_uiSize, "CArray index out of range")
325 Возвращает m_pData[uiIndex]
```

<a id="sym-1937355"></a>

## CArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 333 · function

```
ST_INLINE T & CArray::at(size_t uiIndex)
```

Границы Ctags · строки 333–338

```
335 Вызывает st_assert(uiIndex < m_uiSize, "CArray index out of range")
337 Возвращает m_pData[uiIndex]
```

<a id="sym-1937356"></a>

## CArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 345 · function

```
ST_INLINE const T & CArray::at(size_t uiIndex) const
```

Границы Ctags · строки 345–350

```
347 Вызывает st_assert(uiIndex < m_uiSize, "CArray index out of range")
349 Возвращает m_pData[uiIndex]
```

<a id="sym-1937357"></a>

## CArray::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 357 · function

```
ST_INLINE CArray<T,bUseCustomAllocator> & CArray::operator =(const CArray<T,bUseCustomAllocator> & cRight)
```

Границы Ctags · строки 357–389

```
359 Если (!m_pHeapDesc)
360   Записывает в m_pHeapDesc значение cRight.m_pHeapDesc
362 Если (m_bExternalMemory)
364   Записывает в m_uiSize значение cRight.m_uiSize
365   Если (m_uiSize > m_uiDataSize)
366     Записывает в m_uiSize значение m_uiDataSize
368 Иначе
370   Если (cRight.m_uiSize > m_uiDataSize)
372     Объявляет — T* pNewData = Allocate(cRight.m_uiSize);
373     Вызывает Deallocate(m_pData)
374     Записывает в m_pData значение pNewData
375     Записывает в m_uiDataSize значение cRight.m_uiSize
377   Записывает в m_uiSize значение cRight.m_uiSize
380 Если (m_uiSize > 0)
382   Объявляет — T* pNew = m_pData;
383   Объявляет — T* pOld = cRight.m_pData;
384   Цикл — for (size_t i = 0; i < size_t(m_uiSize); ++pNew, ++pOld, ++i)
385     Записывает в *pNew значение *pOld
388 Возвращает *this
```

<a id="sym-1937358"></a>

## CArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 396 · function

```
ST_INLINE T * CArray::begin(void)
```

AST · строки 396–399

```
398 Возвращает m_pData
```

<a id="sym-1937359"></a>

## CArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 406 · function

```
ST_INLINE T * CArray::end(void)
```

AST · строки 406–409

```
408 Возвращает (m_pData + m_uiSize)
```

<a id="sym-1937360"></a>

## CArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 416 · function

```
ST_INLINE T const * CArray::begin(void) const
```

AST · строки 416–419

```
418 Возвращает m_pData
```

<a id="sym-1937361"></a>

## CArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 426 · function

```
ST_INLINE T const * CArray::end(void) const
```

AST · строки 426–429

```
428 Возвращает (m_pData + m_uiSize)
```

<a id="sym-1937362"></a>

## CArray::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 436 · function

```
ST_INLINE typename CArray<T,bUseCustomAllocator>::iterator CArray::erase(iterator iterWhere)
```

Границы Ctags · строки 436–458

```
439 Вызывает st_assert(m_pData != NULL, "CArray::erase() called before CArray was propertly initialized")
440 Вызывает st_assert(iterWhere >= m_pData && iterWhere < m_pData + m_uiSize, "CArray iterator out of bounds")
442 Если (iterWhere == m_pData + m_uiSize - 1)
445   Операция — --m_uiSize
447 Иначе
450   Объявляет — char achTemp[sizeof(T)];
451   Вызывает memmove(achTemp, iterWhere, sizeof(T))
452   Вызывает memmove(iterWhere, iterWhere + 1, (m_uiSize - (iterWhere - m_pData) - 1) * sizeof(T))
453   Операция — --m_uiSize
454   Вызывает memmove(m_pData + m_uiSize, achTemp, sizeof(T))
457 Возвращает iterWhere
```

<a id="sym-1937363"></a>

## CArray::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 465 · function

```
ST_INLINE typename CArray<T,bUseCustomAllocator>::iterator CArray::insert(iterator iterWhere,const T & tData)
```

Границы Ctags · строки 465–496

```
468 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
469   Вызывает assert((m_pData != NULL && iterWhere != NULL) || (m_pData == NULL && iterWhere == NULL))
470   Если (m_pData != NULL)
472     Вызывает assert(iterWhere >= m_pData)
473     Вызывает assert(iterWhere < m_pData + m_uiSize + 1)
478 Объявляет — size_t uiIndex = iterWhere - m_pData;
481 Если (push_back(tData))
483   Если (m_uiSize > 1)
486     Объявляет — char achTemp[sizeof(T)];
487     Вызывает memmove(achTemp, static_cast<void*>(m_pData + m_uiSize - 1), sizeof(T))
488     Вызывает memmove(static_cast<void*>(m_pData + uiIndex + 1), static_cast<void*>(m_pData + uiIndex), (m_uiSize - uiIndex - 1) * sizeof(T))
489     Вызывает memmove(static_cast<void*>(m_pData + uiIndex), achTemp, sizeof(T))
492   Возвращает (m_pData + uiIndex)
495 Возвращает NULL
```

<a id="sym-1937364"></a>

## CArray::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 503 · function

```
ST_INLINE typename CArray<T,bUseCustomAllocator>::iterator CArray::lower(const T & tData)
```

Границы Ctags · строки 503–523

```
505 Если (m_uiSize == 0 || tData < m_pData[0])
506   Возвращает m_pData + m_uiSize
508 Объявляет — size_t uiWidth = m_uiSize / 2;
509 Объявляет — iterator iterStart = m_pData;
510 Объявляет — iterator iterEnd = m_pData + m_uiSize;
512 Цикл с условием — while (uiWidth > 0)
514   Объявляет — iterator iterMiddle = iterStart + uiWidth;
515   Если (tData < *iterMiddle)
516     Записывает в iterEnd значение iterMiddle
517   Иначе
518     Записывает в iterStart значение iterMiddle
519   Записывает в uiWidth значение (iterEnd - iterStart) / 2
522 Возвращает iterStart
```

<a id="sym-1937365"></a>

## CArray::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 530 · function

```
ST_INLINE typename CArray<T,bUseCustomAllocator>::iterator CArray::higher(const T & tData)
```

Границы Ctags · строки 530–541

```
532 Объявляет — iterator iterBound = lower(tData);
533 Если (iterBound == end( ))
535   Если (m_uiSize > 0 && tData < *m_pData)
536     Записывает в iterBound значение m_pData
538 Иначе
538   Если (*iterBound < tData)
539     Операция — iterBound++
540 Возвращает iterBound
```

<a id="sym-1937366"></a>

## CArray::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 548 · function

```
void CArray::lower_and_higher(const T & tData,iterator & iterLower,iterator & iterHigher)
```

AST · строки 548–559

```
550 Записывает в iterLower значение lower(tData)
551 Записывает в iterHigher значение iterLower
552 Если (iterHigher == end( ))
554   Если (m_uiSize > 0 && tData < *m_pData)
555     Записывает в iterHigher значение m_pData
557 Иначе
557   Если (*iterHigher < tData)
558     Операция — iterHigher++
```

<a id="sym-1937367"></a>

## CArray::insert_sorted

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 566 · function

```
ST_INLINE typename CArray<T,bUseCustomAllocator>::iterator CArray::insert_sorted(const T & tData)
```

Границы Ctags · строки 566–569

```
568 Возвращает insert(higher(tData), tData)
```

<a id="sym-1937368"></a>

## CArray::insert_sorted_unique

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 576 · function

```
ST_INLINE typename CArray<T,bUseCustomAllocator>::iterator CArray::insert_sorted_unique(const T & tData)
```

Границы Ctags · строки 576–585

```
578 Объявляет — iterator iterLower;
579 Объявляет — iterator iterHigher;
580 Вызывает lower_and_higher(tData, iterLower, iterHigher)
582 Если (iterLower == end( ) || iterLower != iterHigher)
583   Возвращает insert(iterHigher, tData)
584 Возвращает iterLower
```

<a id="sym-1937369"></a>

## CArrayPointerSwap::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 594 · function

```
void CArrayPointerSwap::operator () (T * pOne,T * pTwo,T * pTemp) const
```

AST · строки 594–599

```
596 Записывает в *pTemp значение *pOne
597 Записывает в *pOne значение *pTwo
598 Записывает в *pTwo значение *pTemp
```

<a id="sym-1937370"></a>

## CArrayPointerMemorySwap::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 605 · function

```
void CArrayPointerMemorySwap::operator () (T * pOne,T * pTwo,T * pTemp) const
```

AST · строки 605–610

```
607 Вызывает memmove(pTemp, pOne, sizeof(T))
608 Вызывает memmove(pOne, pTwo, sizeof(T))
609 Вызывает memmove(pTwo, pTemp, sizeof(T))
```

<a id="sym-1937371"></a>

## CArrayPointerCopy::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 616 · function

```
void CArrayPointerCopy::operator () (T * pDest,T * pSrc) const
```

AST · строки 616–616

```
616 Записывает в *pDest значение *pSrc
```

<a id="sym-1937372"></a>

## CArrayPointerMemoryCopy::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 622 · function

```
void CArrayPointerMemoryCopy::operator () (T * pDest,T * pSrc) const
```

AST · строки 622–622

```
622 Вызывает memmove(pDest, pSrc, sizeof(T))
```

<a id="sym-1937373"></a>

## ArrayQuickSort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 630 · function

```
void ArrayQuickSort(T * pBegin,T * pEnd,const CompareFunctor & Compare,const SwapFunctor & Swap,const CopyFunctor & Copy,T * pTemp)
```

AST · строки 630–681

```
632 Объявляет — size_t uiSize = pEnd - pBegin + 1;
634 Если (pEnd - pBegin < 16)
637   Цикл — for (size_t i = 1; i < uiSize; ++i)
639     Вызывает Copy(pTemp, &pBegin[i])
640     Объявляет — size_t j = i;
641     Цикл — for ( ; j > 0 && Compare(*pTemp, pBegin[j - 1]); --j)
642       Вызывает Copy(&pBegin[j], &pBegin[j - 1])
643     Вызывает Copy(&pBegin[j], pTemp)
646 Иначе
649   Объявляет — T* pMiddle = pBegin + uiSize / 2;
650   Если (Compare(*pMiddle, *pBegin))
651     Вызывает Swap(pMiddle, pBegin, pTemp)
652   Если (Compare(*pEnd, *pBegin))
653     Вызывает Swap(pEnd, pBegin, pTemp)
654   Если (Compare(*pEnd, *pMiddle))
655     Вызывает Swap(pEnd, pMiddle, pTemp)
658   Объявляет — T* pPivot = pEnd - 1;
659   Вызывает Swap(pMiddle, pPivot, pTemp)
662   Объявляет — T* pLow(pBegin);
663   Объявляет — T* pHigh(pPivot);
664   Цикл — for ( ; ; )
666     Цикл с условием — while (Compare(*(++pLow), *pPivot))
666       Операция — ;
667     Цикл с условием — while (Compare(*pPivot, *(--pHigh)))
667       Операция — ;
668     Если (pLow < pHigh)
669       Вызывает Swap(pLow, pHigh, pTemp)
670     Иначе
671       Выходит из ближайшего цикла или switch — break;
675   Вызывает Swap(pLow, pPivot, pTemp)
678   Вызывает ArrayQuickSort(pBegin, pLow - 1, Compare, Swap, Copy, pTemp)
679   Вызывает ArrayQuickSort(pLow + 1, pEnd, Compare, Swap, Copy, pTemp)
```

<a id="sym-1937374"></a>

## CArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 689 · function

```
ST_INLINE void CArray::sort(const CompareFunctor & Compare,bool bMemorySwap)
```

AST · строки 689–704

```
691 Если (m_uiSize < 2)
692   Завершает вызов без значения
694 Если (bMemorySwap)
696   Объявляет — char achTemp[sizeof(T)];
697   Вызывает ArrayQuickSort(m_pData, m_pData + m_uiSize - 1, Compare, CArrayPointerMemorySwap( ), CArrayPointerMemoryCopy( ), (T*)achTemp)
699 Иначе
701   Объявляет — T tTemp;
702   Вызывает ArrayQuickSort(m_pData, m_pData + m_uiSize - 1, Compare, CArrayPointerSwap( ), CArrayPointerCopy( ), &tTemp)
```

<a id="sym-1937375"></a>

## CArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 711 · function

```
ST_INLINE void CArray::sort(bool bMemorySwap)
```

AST · строки 711–726

```
713 Если (m_uiSize < 2)
714   Завершает вызов без значения
716 Если (bMemorySwap)
718   Объявляет — char achTemp[sizeof(T)];
719   Вызывает ArrayQuickSort(m_pData, m_pData + m_uiSize - 1, CDefaultArraySort( ), CArrayPointerMemorySwap( ), CArrayPointerMemoryCopy( ), (T*)achTemp)
721 Иначе
723   Объявляет — T tTemp;
724   Вызывает ArrayQuickSort(m_pData, m_pData + m_uiSize - 1, CDefaultArraySort( ), CArrayPointerSwap( ), CArrayPointerCopy( ), &tTemp)
```

<a id="sym-1937376"></a>

## CArray::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 733 · function

```
ST_INLINE T * CArray::Allocate(size_t uiSize)
```

AST с фрагментами · строки 733–742

```
735 Вызывает assert(!m_bExternalMemory)
737 Завершает вызов без значения
738 Ветка препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
739   Операция — bUseCustomAllocator ? st_new_array<T>(uiSize, m_pHeapDesc ? m_pHeapDesc : "CArray") : #endif new T[uiSize]
```

<a id="sym-1937377"></a>

## CArray::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 749 · function

```
ST_INLINE void CArray::Deallocate(T * pData)
```

AST с фрагментами · строки 749–756

```
751 Вызывает assert(!m_bExternalMemory)
752 Ветка препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
753   Операция — bUseCustomAllocator ? st_delete_array<T>(pData) : #endif delete[] pData
```

<a id="sym-1937378"></a>

## CArray::SetExternalMemory

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 763 · function

```
ST_INLINE void CArray::SetExternalMemory(unsigned char * pMemory,size_t uiSize)
```

AST · строки 763–791

```
765 Вызывает clear( )
767 Если (m_bExternalMemory)
770   Цикл — for (size_t i = 0; i < m_uiDataSize; ++i)
771     Вызывает m_pData[i].~T( )
773   Записывает в m_uiDataSize значение 0
774   Записывает в m_pData значение NULL
777 Если (pMemory == NULL)
779   Записывает в m_bExternalMemory значение false
781 Иначе
783   Записывает в m_uiDataSize значение uiSize / sizeof(T)
784   Записывает в m_pData значение (T*) pMemory
786   Цикл — for (size_t i = 0; i < m_uiDataSize; ++i)
787     Операция — (void) new (static_cast<void*>(m_pData + i)) T
789   Записывает в m_bExternalMemory значение true
```

<a id="sym-1937379"></a>

## CArray::SetHeapDescription

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Array_inl.h, строка 798 · function

```
ST_INLINE void CArray::SetHeapDescription(const char * pDesc)
```

Выполняет присваивание m_pHeapDesc из pDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 798–801

```
800 Записывает в m_pHeapDesc значение pDesc
```

<a id="sym-1937380"></a>

## SpeedTree::CBlockPool::CBlockPool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 55 · prototype

```
SpeedTree::CBlockPool::CBlockPool(size_t uiBlockSize,size_t uiNum=10)
```

Вхождение вызова · строки 55–55

```
55 В теле другой функции вызывается CBlockPool(size_t uiBlockSize, size_t uiNum = 10). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937381"></a>

## SpeedTree::CBlockPool::~CBlockPool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 56 · prototype

```
SpeedTree::CBlockPool::~CBlockPool(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937382"></a>

## SpeedTree::CBlockPool::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 58 · prototype

```
size_t SpeedTree::CBlockPool::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937383"></a>

## SpeedTree::CBlockPool::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 59 · prototype

```
void SpeedTree::CBlockPool::resize(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937384"></a>

## SpeedTree::CBlockPool::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 60 · prototype

```
void SpeedTree::CBlockPool::clear(bool bForce=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937385"></a>

## SpeedTree::CBlockPool::GrabBlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 64 · prototype

```
CReference SpeedTree::CBlockPool::GrabBlock(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937386"></a>

## SpeedTree::CBlockPool::ReleaseBlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 65 · prototype

```
void SpeedTree::CBlockPool::ReleaseBlock(CReference & cRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937387"></a>

## SpeedTree::CBlockPool::ResolveBlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 66 · prototype

```
void * SpeedTree::CBlockPool::ResolveBlock(const CReference & cRef) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937388"></a>

## SpeedTree::CBlockPool::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool.h, строка 69 · function

```
CBlockPool & SpeedTree::CBlockPool::operator =(const CBlockPool & cR)
```

Границы Ctags · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1937389"></a>

## CBlockPool::CBlockPool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 30 · function

```
ST_INLINE CBlockPool::CBlockPool(size_t uiBlockSize,size_t uiNum)
```

Передаёт управление resize с аргументами uiNum. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 30–38

```
37 Вызывает resize(uiNum)
```

<a id="sym-1937390"></a>

## CBlockPool::~CBlockPool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 45 · function

```
ST_INLINE CBlockPool::~CBlockPool(void)
```

Передаёт управление clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает clear( )
```

<a id="sym-1937391"></a>

## CBlockPool::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 55 · function

```
ST_INLINE void CBlockPool::clear(bool bForce)
```

AST с фрагментами · строки 55–74

```
57 Если (!bForce)
58   Вызывает assert(m_uiCurrent == m_uiSize)
60 Фрагмент с неоднозначным синтаксисом — #ifndef SPEEDTREE_NO_ALLOCATORS bUseCustomAllocator ? st_delete_array<char>(m_pData) : #endif delete[] m_pData; #ifndef SPEEDTREE_NO_ALLOCATORS bUseCustomAllocator ? st_delete_array<size_t>(m_pFreeLocations) : #endif delete[] m_pFreeLocations; m_pData = NULL; m_pFreeLocations = NULL; m_uiSize = 0; m_uiCurrent = 0;
```

<a id="sym-1937392"></a>

## CBlockPool::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 81 · function

```
ST_INLINE size_t CBlockPool::size(void) const
```

AST · строки 81–84

```
83 Возвращает m_uiSize
```

<a id="sym-1937393"></a>

## CBlockPool::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 91 · function

```
ST_INLINE void CBlockPool::resize(size_t uiSize)
```

Текст тела в диапазоне Ctags · строки 91–135

```
93 Условие в исходнике — if (uiSize <= m_uiSize)
94 Возвращает — return;
96 Строка реализации — assert(uiSize > m_uiSize);
98 Строка реализации — char* pNewData =
99 Директива препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
100 Строка реализации — bUseCustomAllocator ? st_new_array<char>(uiSize * m_uiBlockSize + 4, "CBlockPool") :
101 Директива препроцессора — #endif
102 Строка реализации — new char[uiSize * m_uiBlockSize + 4];
104 Строка реализации — size_t* pNewFreeLocations =
105 Директива препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
106 Строка реализации — bUseCustomAllocator ? st_new_array<size_t>(uiSize, "CBlockPool") :
107 Директива препроцессора — #endif
108 Строка реализации — new size_t[uiSize];
110 Условие в исходнике — if (m_pData != NULL)
112 Строка реализации — memcpy(pNewData, m_pData, m_uiSize * m_uiBlockSize);
113 Директива препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
114 Строка реализации — bUseCustomAllocator ? st_delete_array<char>(m_pData) :
115 Директива препроцессора — #endif
116 Строка реализации — delete[] m_pData;
119 Условие в исходнике — if (m_pFreeLocations != NULL)
121 Условие в исходнике — if (m_uiCurrent > 0)
122 Строка реализации — memcpy(pNewFreeLocations, m_pFreeLocations, m_uiCurrent * sizeof(size_t));
123 Директива препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
124 Строка реализации — bUseCustomAllocator ? st_delete_array<size_t>(m_pFreeLocations) :
125 Директива препроцессора — #endif
126 Строка реализации — delete[] m_pFreeLocations;
129 Цикл — for (size_t i = m_uiSize; i < uiSize; ++i)
130 Строка реализации — pNewFreeLocations[m_uiCurrent++] = i * m_uiBlockSize + 4; // +4 is so we can still check to NULL
132 Строка реализации — m_pData = pNewData;
133 Строка реализации — m_pFreeLocations = pNewFreeLocations;
134 Строка реализации — m_uiSize = uiSize;
```

<a id="sym-1937394"></a>

## CBlockPool::GrabBlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 142 · function

```
ST_INLINE typename CBlockPool<bUseCustomAllocator>::CReference CBlockPool::GrabBlock(void)
```

AST · строки 142–148

```
144 Если (m_uiCurrent == 0)
145   Вызывает resize(m_uiSize * 2 + 1)
147 Возвращает (CReference)m_pFreeLocations[--m_uiCurrent]
```

<a id="sym-1937395"></a>

## CBlockPool::ReleaseBlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 155 · function

```
ST_INLINE void CBlockPool::ReleaseBlock(CReference & cRef)
```

AST · строки 155–159

```
157 Записывает в m_pFreeLocations[m_uiCurrent++] значение (size_t)cRef
158 Записывает в cRef значение NULL
```

<a id="sym-1937396"></a>

## CBlockPool::ResolveBlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/BlockPool_inl.h, строка 166 · function

```
ST_INLINE void * CBlockPool::ResolveBlock(const CReference & cRef) const
```

AST · строки 166–170

```
168 Вызывает assert((size_t)cRef < (m_uiSize * m_uiBlockSize + 4))
169 Возвращает (cRef ? m_pData + (size_t)cRef : NULL)
```

<a id="sym-1937397"></a>

## SpeedTree::CLess::operator ( )

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Comparators.h, строка 54 · function

```
bool SpeedTree::CLess::operator ( )(const T & cL,const T & cR)
```

Границы Ctags · строки 54–57

```
56 Возвращает (cL < cR)
```

<a id="sym-1937398"></a>

## SpeedTree::CGreater::operator ( )

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Comparators.h, строка 68 · function

```
bool SpeedTree::CGreater::operator ( )(const T & cL,const T & cR)
```

Границы Ctags · строки 68–71

```
70 Возвращает (cL > cR)
```

<a id="sym-1937399"></a>

## SpeedTree::CCoordSysBase::~CCoordSysBase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 46 · function

```
SpeedTree::CCoordSysBase::~CCoordSysBase()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1937400"></a>

## SpeedTree::CCoordSysBase::IsLeftHanded

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 48 · prototype

```
st_bool SpeedTree::CCoordSysBase::IsLeftHanded(void) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937401"></a>

## SpeedTree::CCoordSysBase::IsYAxisUp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 49 · prototype

```
st_bool SpeedTree::CCoordSysBase::IsYAxisUp(void) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937402"></a>

## SpeedTree::CCoordSysBase::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 51 · prototype

```
Vec3 SpeedTree::CCoordSysBase::ConvertToStd(st_float32 x,st_float32 y,st_float32 z) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937403"></a>

## SpeedTree::CCoordSysBase::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 52 · function

```
Vec3 SpeedTree::CCoordSysBase::ConvertToStd(const st_float32 afCoord[3]) const
```

Возвращает результат ConvertToStd с аргументами afCoord[0], afCoord[1], afCoord[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ConvertToStd(afCoord[0], afCoord[1], afCoord[2])
```

<a id="sym-1937404"></a>

## SpeedTree::CCoordSysBase::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 53 · prototype

```
Vec3 SpeedTree::CCoordSysBase::ConvertFromStd(st_float32 x,st_float32 y,st_float32 z) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937405"></a>

## SpeedTree::CCoordSysBase::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 54 · function

```
Vec3 SpeedTree::CCoordSysBase::ConvertFromStd(const st_float32 afCoord[3]) const
```

Возвращает результат ConvertFromStd с аргументами afCoord[0], afCoord[1], afCoord[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает ConvertFromStd(afCoord[0], afCoord[1], afCoord[2])
```

<a id="sym-1937406"></a>

## SpeedTree::CCoordSysBase::OutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 56 · prototype

```
const Vec3 & SpeedTree::CCoordSysBase::OutAxis(void) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937407"></a>

## SpeedTree::CCoordSysBase::RightAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 57 · prototype

```
const Vec3 & SpeedTree::CCoordSysBase::RightAxis(void) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937408"></a>

## SpeedTree::CCoordSysBase::UpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 58 · prototype

```
const Vec3 & SpeedTree::CCoordSysBase::UpAxis(void) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937409"></a>

## SpeedTree::CCoordSysBase::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 60 · prototype

```
st_float32 SpeedTree::CCoordSysBase::OutComponent(st_float32 x,st_float32 y,st_float32 z) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937410"></a>

## SpeedTree::CCoordSysBase::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 61 · prototype

```
st_float32 SpeedTree::CCoordSysBase::RightComponent(st_float32 x,st_float32 y,st_float32 z) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937411"></a>

## SpeedTree::CCoordSysBase::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 62 · prototype

```
st_float32 SpeedTree::CCoordSysBase::UpComponent(st_float32 x,st_float32 y,st_float32 z) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937412"></a>

## SpeedTree::CCoordSysBase::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 64 · prototype

```
void SpeedTree::CCoordSysBase::RotateUpAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937413"></a>

## SpeedTree::CCoordSysBase::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 65 · prototype

```
void SpeedTree::CCoordSysBase::RotateUpAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937414"></a>

## SpeedTree::CCoordSysBase::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 66 · prototype

```
void SpeedTree::CCoordSysBase::RotateOutAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937415"></a>

## SpeedTree::CCoordSysBase::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 67 · prototype

```
void SpeedTree::CCoordSysBase::RotateOutAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1937416"></a>

## SpeedTree::CCoordSys::SetCoordSys

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 86 · prototype

```
void ST_CALL_CONV SpeedTree::CCoordSys::SetCoordSys(ECoordSysType eType,const CCoordSysBase * pCustomConverter=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937417"></a>

## SpeedTree::CCoordSys::CoordSysName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 87 · prototype

```
const char * ST_CALL_CONV SpeedTree::CCoordSys::CoordSysName(ECoordSysType eType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937418"></a>

## SpeedTree::CCoordSys::GetCoordSysType

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 88 · prototype

```
ECoordSysType ST_CALL_CONV SpeedTree::CCoordSys::GetCoordSysType(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937419"></a>

## SpeedTree::CCoordSys::IsDefaultCoordSys

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 89 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCoordSys::IsDefaultCoordSys(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937420"></a>

## SpeedTree::CCoordSys::GetBuiltInConverter

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 90 · prototype

```
const CCoordSysBase * ST_CALL_CONV SpeedTree::CCoordSys::GetBuiltInConverter(ECoordSysType eType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937421"></a>

## SpeedTree::CCoordSys::IsLeftHanded

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 92 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCoordSys::IsLeftHanded(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937422"></a>

## SpeedTree::CCoordSys::IsYAxisUp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 93 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCoordSys::IsYAxisUp(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937423"></a>

## SpeedTree::CCoordSys::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 95 · prototype

```
Vec3 ST_CALL_CONV SpeedTree::CCoordSys::ConvertToStd(const st_float32 afCoord[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937424"></a>

## SpeedTree::CCoordSys::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 96 · prototype

```
Vec3 ST_CALL_CONV SpeedTree::CCoordSys::ConvertToStd(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937425"></a>

## SpeedTree::CCoordSys::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 97 · prototype

```
Vec3 ST_CALL_CONV SpeedTree::CCoordSys::ConvertFromStd(const st_float32 afCoord[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937426"></a>

## SpeedTree::CCoordSys::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 98 · prototype

```
Vec3 ST_CALL_CONV SpeedTree::CCoordSys::ConvertFromStd(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937427"></a>

## SpeedTree::CCoordSys::OutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 100 · prototype

```
const Vec3 & ST_CALL_CONV SpeedTree::CCoordSys::OutAxis(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937428"></a>

## SpeedTree::CCoordSys::RightAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 101 · prototype

```
const Vec3 & ST_CALL_CONV SpeedTree::CCoordSys::RightAxis(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937429"></a>

## SpeedTree::CCoordSys::UpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 102 · prototype

```
const Vec3 & ST_CALL_CONV SpeedTree::CCoordSys::UpAxis(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937430"></a>

## SpeedTree::CCoordSys::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 104 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCoordSys::OutComponent(const st_float32 afCoord[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937431"></a>

## SpeedTree::CCoordSys::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 105 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCoordSys::OutComponent(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937432"></a>

## SpeedTree::CCoordSys::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 106 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCoordSys::RightComponent(const st_float32 afCoord[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937433"></a>

## SpeedTree::CCoordSys::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 107 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCoordSys::RightComponent(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937434"></a>

## SpeedTree::CCoordSys::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 108 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCoordSys::UpComponent(const st_float32 afCoord[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937435"></a>

## SpeedTree::CCoordSys::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 109 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCoordSys::UpComponent(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937436"></a>

## SpeedTree::CCoordSys::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 111 · prototype

```
void ST_CALL_CONV SpeedTree::CCoordSys::RotateUpAxis(Mat3x3 & mMatrix,st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937437"></a>

## SpeedTree::CCoordSys::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 112 · prototype

```
void ST_CALL_CONV SpeedTree::CCoordSys::RotateUpAxis(Mat4x4 & mMatrix,st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937438"></a>

## SpeedTree::CCoordSys::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 113 · prototype

```
void ST_CALL_CONV SpeedTree::CCoordSys::RotateOutAxis(Mat3x3 & mMatrix,st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937439"></a>

## SpeedTree::CCoordSys::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 114 · prototype

```
void ST_CALL_CONV SpeedTree::CCoordSys::RotateOutAxis(Mat4x4 & mMatrix,st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937440"></a>

## SpeedTree::CDefaultCoordinateSystem::~CDefaultCoordinateSystem

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 131 · function

```
SpeedTree::CDefaultCoordinateSystem::~CDefaultCoordinateSystem()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1937441"></a>

## SpeedTree::CDefaultCoordinateSystem::IsLeftHanded

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 133 · function

```
st_bool SpeedTree::CDefaultCoordinateSystem::IsLeftHanded(void) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1937442"></a>

## SpeedTree::CDefaultCoordinateSystem::IsYAxisUp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 134 · function

```
st_bool SpeedTree::CDefaultCoordinateSystem::IsYAxisUp(void) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-1937443"></a>

## SpeedTree::CDefaultCoordinateSystem::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 137 · function

```
Vec3 SpeedTree::CDefaultCoordinateSystem::ConvertToStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат Vec3 с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает Vec3(x, y, z)
```

<a id="sym-1937444"></a>

## SpeedTree::CDefaultCoordinateSystem::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 138 · function

```
Vec3 SpeedTree::CDefaultCoordinateSystem::ConvertFromStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат ConvertToStd с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает ConvertToStd(x, y, z)
```

<a id="sym-1937445"></a>

## SpeedTree::CDefaultCoordinateSystem::OutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 140 · function

```
const Vec3 & SpeedTree::CDefaultCoordinateSystem::OutAxis(void) const
```

Границы Ctags · строки 140–140

```
140 Возвращает m_vOut
```

<a id="sym-1937446"></a>

## SpeedTree::CDefaultCoordinateSystem::RightAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 141 · function

```
const Vec3 & SpeedTree::CDefaultCoordinateSystem::RightAxis(void) const
```

Границы Ctags · строки 141–141

```
141 Возвращает m_vRight
```

<a id="sym-1937447"></a>

## SpeedTree::CDefaultCoordinateSystem::UpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 142 · function

```
const Vec3 & SpeedTree::CDefaultCoordinateSystem::UpAxis(void) const
```

Границы Ctags · строки 142–142

```
142 Возвращает m_vUp
```

<a id="sym-1937448"></a>

## SpeedTree::CDefaultCoordinateSystem::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 145 · function

```
st_float32 SpeedTree::CDefaultCoordinateSystem::OutComponent(st_float32,st_float32 y,st_float32) const
```

AST · строки 145–145

```
145 Возвращает y
```

<a id="sym-1937449"></a>

## SpeedTree::CDefaultCoordinateSystem::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 146 · function

```
st_float32 SpeedTree::CDefaultCoordinateSystem::RightComponent(st_float32 x,st_float32,st_float32) const
```

AST · строки 146–146

```
146 Возвращает x
```

<a id="sym-1937450"></a>

## SpeedTree::CDefaultCoordinateSystem::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 147 · function

```
st_float32 SpeedTree::CDefaultCoordinateSystem::UpComponent(st_float32,st_float32,st_float32 z) const
```

AST · строки 147–147

```
147 Возвращает z
```

<a id="sym-1937451"></a>

## SpeedTree::CDefaultCoordinateSystem::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 149 · function

```
void SpeedTree::CDefaultCoordinateSystem::RotateUpAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937452"></a>

## SpeedTree::CDefaultCoordinateSystem::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 150 · function

```
void SpeedTree::CDefaultCoordinateSystem::RotateUpAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937453"></a>

## SpeedTree::CDefaultCoordinateSystem::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 151 · function

```
void SpeedTree::CDefaultCoordinateSystem::RotateOutAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937454"></a>

## SpeedTree::CDefaultCoordinateSystem::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 152 · function

```
void SpeedTree::CDefaultCoordinateSystem::RotateOutAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937455"></a>

## SpeedTree::CRHCS_Yup::CRHCS_Yup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 173 · function

```
SpeedTree::CRHCS_Yup::CRHCS_Yup()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1937456"></a>

## SpeedTree::CRHCS_Yup::~CRHCS_Yup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 174 · function

```
SpeedTree::CRHCS_Yup::~CRHCS_Yup()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1937457"></a>

## SpeedTree::CRHCS_Yup::IsLeftHanded

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 176 · function

```
st_bool SpeedTree::CRHCS_Yup::IsLeftHanded(void) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–176

```
176 Возвращает false
```

<a id="sym-1937458"></a>

## SpeedTree::CRHCS_Yup::IsYAxisUp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 177 · function

```
st_bool SpeedTree::CRHCS_Yup::IsYAxisUp(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-1937459"></a>

## SpeedTree::CRHCS_Yup::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 180 · function

```
Vec3 SpeedTree::CRHCS_Yup::ConvertToStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат Vec3 с аргументами x, -z, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает Vec3(x, -z, y)
```

<a id="sym-1937460"></a>

## SpeedTree::CRHCS_Yup::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 181 · function

```
Vec3 SpeedTree::CRHCS_Yup::ConvertFromStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат Vec3 с аргументами x, z, -y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает Vec3(x, z, -y)
```

<a id="sym-1937461"></a>

## SpeedTree::CRHCS_Yup::OutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 183 · function

```
const Vec3 & SpeedTree::CRHCS_Yup::OutAxis(void) const
```

Границы Ctags · строки 183–183

```
183 Возвращает c_vRHCS_Yup_Out
```

<a id="sym-1937462"></a>

## SpeedTree::CRHCS_Yup::RightAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 184 · function

```
const Vec3 & SpeedTree::CRHCS_Yup::RightAxis(void) const
```

Границы Ctags · строки 184–184

```
184 Возвращает c_vRHCS_Yup_Right
```

<a id="sym-1937463"></a>

## SpeedTree::CRHCS_Yup::UpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 185 · function

```
const Vec3 & SpeedTree::CRHCS_Yup::UpAxis(void) const
```

Границы Ctags · строки 185–185

```
185 Возвращает c_vRHCS_Yup_Up
```

<a id="sym-1937464"></a>

## SpeedTree::CRHCS_Yup::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 187 · function

```
float SpeedTree::CRHCS_Yup::OutComponent(st_float32,st_float32,st_float32 z) const
```

AST · строки 187–187

```
187 Возвращает -z
```

<a id="sym-1937465"></a>

## SpeedTree::CRHCS_Yup::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 188 · function

```
float SpeedTree::CRHCS_Yup::RightComponent(st_float32 x,st_float32,st_float32) const
```

AST · строки 188–188

```
188 Возвращает x
```

<a id="sym-1937466"></a>

## SpeedTree::CRHCS_Yup::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 189 · function

```
float SpeedTree::CRHCS_Yup::UpComponent(st_float32,st_float32 y,st_float32) const
```

AST · строки 189–189

```
189 Возвращает y
```

<a id="sym-1937467"></a>

## SpeedTree::CRHCS_Yup::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 191 · function

```
void SpeedTree::CRHCS_Yup::RotateUpAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937468"></a>

## SpeedTree::CRHCS_Yup::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 192 · function

```
void SpeedTree::CRHCS_Yup::RotateUpAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937469"></a>

## SpeedTree::CRHCS_Yup::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 193 · function

```
void SpeedTree::CRHCS_Yup::RotateOutAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937470"></a>

## SpeedTree::CRHCS_Yup::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 194 · function

```
void SpeedTree::CRHCS_Yup::RotateOutAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 194–194

```
194 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937471"></a>

## SpeedTree::CLHCS_Yup::CLHCS_Yup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 210 · function

```
SpeedTree::CLHCS_Yup::CLHCS_Yup()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1937472"></a>

## SpeedTree::CLHCS_Yup::~CLHCS_Yup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 211 · function

```
SpeedTree::CLHCS_Yup::~CLHCS_Yup()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1937473"></a>

## SpeedTree::CLHCS_Yup::IsLeftHanded

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 213 · function

```
st_bool SpeedTree::CLHCS_Yup::IsLeftHanded(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 213–213

```
213 Возвращает true
```

<a id="sym-1937474"></a>

## SpeedTree::CLHCS_Yup::IsYAxisUp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 214 · function

```
st_bool SpeedTree::CLHCS_Yup::IsYAxisUp(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–214

```
214 Возвращает true
```

<a id="sym-1937475"></a>

## SpeedTree::CLHCS_Yup::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 217 · function

```
Vec3 SpeedTree::CLHCS_Yup::ConvertToStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат Vec3 с аргументами x, z, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает Vec3(x, z, y)
```

<a id="sym-1937476"></a>

## SpeedTree::CLHCS_Yup::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 218 · function

```
Vec3 SpeedTree::CLHCS_Yup::ConvertFromStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат ConvertToStd с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает ConvertToStd(x, y, z)
```

<a id="sym-1937477"></a>

## SpeedTree::CLHCS_Yup::OutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 220 · function

```
const Vec3 & SpeedTree::CLHCS_Yup::OutAxis(void) const
```

Границы Ctags · строки 220–220

```
220 Возвращает c_vLHCS_Yup_Out
```

<a id="sym-1937478"></a>

## SpeedTree::CLHCS_Yup::RightAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 221 · function

```
const Vec3 & SpeedTree::CLHCS_Yup::RightAxis(void) const
```

Границы Ctags · строки 221–221

```
221 Возвращает c_vLHCS_Yup_Right
```

<a id="sym-1937479"></a>

## SpeedTree::CLHCS_Yup::UpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 222 · function

```
const Vec3 & SpeedTree::CLHCS_Yup::UpAxis(void) const
```

Границы Ctags · строки 222–222

```
222 Возвращает c_vLHCS_Yup_Up
```

<a id="sym-1937480"></a>

## SpeedTree::CLHCS_Yup::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 224 · function

```
st_float32 SpeedTree::CLHCS_Yup::OutComponent(st_float32,st_float32,st_float32 z) const
```

AST · строки 224–224

```
224 Возвращает z
```

<a id="sym-1937481"></a>

## SpeedTree::CLHCS_Yup::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 225 · function

```
st_float32 SpeedTree::CLHCS_Yup::RightComponent(st_float32 x,st_float32,st_float32) const
```

AST · строки 225–225

```
225 Возвращает x
```

<a id="sym-1937482"></a>

## SpeedTree::CLHCS_Yup::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 226 · function

```
st_float32 SpeedTree::CLHCS_Yup::UpComponent(st_float32,st_float32 y,st_float32) const
```

AST · строки 226–226

```
226 Возвращает y
```

<a id="sym-1937483"></a>

## SpeedTree::CLHCS_Yup::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 228 · function

```
void SpeedTree::CLHCS_Yup::RotateUpAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937484"></a>

## SpeedTree::CLHCS_Yup::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 229 · function

```
void SpeedTree::CLHCS_Yup::RotateUpAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937485"></a>

## SpeedTree::CLHCS_Yup::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 230 · function

```
void SpeedTree::CLHCS_Yup::RotateOutAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 230–230

```
230 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937486"></a>

## SpeedTree::CLHCS_Yup::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 231 · function

```
void SpeedTree::CLHCS_Yup::RotateOutAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 231–231

```
231 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937487"></a>

## SpeedTree::CLHCS_Zup::CLHCS_Zup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 247 · function

```
SpeedTree::CLHCS_Zup::CLHCS_Zup()
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1937488"></a>

## SpeedTree::CLHCS_Zup::~CLHCS_Zup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 248 · function

```
SpeedTree::CLHCS_Zup::~CLHCS_Zup()
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-1937489"></a>

## SpeedTree::CLHCS_Zup::IsLeftHanded

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 250 · function

```
st_bool SpeedTree::CLHCS_Zup::IsLeftHanded(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-1937490"></a>

## SpeedTree::CLHCS_Zup::IsYAxisUp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 251 · function

```
st_bool SpeedTree::CLHCS_Zup::IsYAxisUp(void) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–251

```
251 Возвращает false
```

<a id="sym-1937491"></a>

## SpeedTree::CLHCS_Zup::ConvertToStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 254 · function

```
Vec3 SpeedTree::CLHCS_Zup::ConvertToStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат Vec3 с аргументами x, -y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает Vec3(x, -y, z)
```

<a id="sym-1937492"></a>

## SpeedTree::CLHCS_Zup::ConvertFromStd

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 255 · function

```
Vec3 SpeedTree::CLHCS_Zup::ConvertFromStd(st_float32 x,st_float32 y,st_float32 z) const
```

Возвращает результат ConvertToStd с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает ConvertToStd(x, y, z)
```

<a id="sym-1937493"></a>

## SpeedTree::CLHCS_Zup::OutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 257 · function

```
const Vec3 & SpeedTree::CLHCS_Zup::OutAxis(void) const
```

Границы Ctags · строки 257–257

```
257 Возвращает c_vLHCS_Zup_Out
```

<a id="sym-1937494"></a>

## SpeedTree::CLHCS_Zup::RightAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 258 · function

```
const Vec3 & SpeedTree::CLHCS_Zup::RightAxis(void) const
```

Границы Ctags · строки 258–258

```
258 Возвращает c_vLHCS_Zup_Right
```

<a id="sym-1937495"></a>

## SpeedTree::CLHCS_Zup::UpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 259 · function

```
const Vec3 & SpeedTree::CLHCS_Zup::UpAxis(void) const
```

Границы Ctags · строки 259–259

```
259 Возвращает c_vLHCS_Zup_Up
```

<a id="sym-1937496"></a>

## SpeedTree::CLHCS_Zup::OutComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 261 · function

```
st_float32 SpeedTree::CLHCS_Zup::OutComponent(st_float32,st_float32 y,st_float32) const
```

AST · строки 261–261

```
261 Возвращает -y
```

<a id="sym-1937497"></a>

## SpeedTree::CLHCS_Zup::RightComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 262 · function

```
st_float32 SpeedTree::CLHCS_Zup::RightComponent(st_float32 x,st_float32,st_float32) const
```

AST · строки 262–262

```
262 Возвращает x
```

<a id="sym-1937498"></a>

## SpeedTree::CLHCS_Zup::UpComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 263 · function

```
st_float32 SpeedTree::CLHCS_Zup::UpComponent(st_float32,st_float32,st_float32 z) const
```

AST · строки 263–263

```
263 Возвращает z
```

<a id="sym-1937499"></a>

## SpeedTree::CLHCS_Zup::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 265 · function

```
void SpeedTree::CLHCS_Zup::RotateUpAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 265–265

```
265 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937500"></a>

## SpeedTree::CLHCS_Zup::RotateUpAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 266 · function

```
void SpeedTree::CLHCS_Zup::RotateUpAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateZ с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 266–266

```
266 Вызывает mMatrix.RotateZ(fRadians)
```

<a id="sym-1937501"></a>

## SpeedTree::CLHCS_Zup::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 267 · function

```
void SpeedTree::CLHCS_Zup::RotateOutAxis(Mat3x3 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 267–267

```
267 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937502"></a>

## SpeedTree::CLHCS_Zup::RotateOutAxis

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/CoordSys.h, строка 268 · function

```
void SpeedTree::CLHCS_Zup::RotateOutAxis(Mat4x4 & mMatrix,st_float32 fRadians) const
```

Передаёт управление mMatrix.RotateY с аргументами fRadians. Сам вызов записан как отдельная инструкция.

AST · строки 268–268

```
268 Вызывает mMatrix.RotateY(fRadians)
```

<a id="sym-1937503"></a>

## SpeedTree::SVertexDecl::SAttribute::SAttribute

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 380 · prototype

```
SpeedTree::SVertexDecl::SAttribute::SAttribute()
```

Вхождение вызова · строки 380–380

```
380 В теле другой функции вызывается SAttribute( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937504"></a>

## SpeedTree::SVertexDecl::SAttribute::IsUsed

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 382 · prototype

```
st_bool SpeedTree::SVertexDecl::SAttribute::IsUsed(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937505"></a>

## SpeedTree::SVertexDecl::SAttribute::NumEmptyComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 383 · prototype

```
st_int32 SpeedTree::SVertexDecl::SAttribute::NumEmptyComponents(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937506"></a>

## SpeedTree::SVertexDecl::SAttribute::NumUsedComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 384 · prototype

```
st_int32 SpeedTree::SVertexDecl::SAttribute::NumUsedComponents(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937507"></a>

## SpeedTree::SVertexDecl::SAttribute::Size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 385 · prototype

```
st_int32 SpeedTree::SVertexDecl::SAttribute::Size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937508"></a>

## SpeedTree::SVertexDecl::SAttribute::Clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 386 · prototype

```
void SpeedTree::SVertexDecl::SAttribute::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937509"></a>

## SpeedTree::SVertexDecl::SAttribute::FirstFreeComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 387 · prototype

```
EVertexComponent SpeedTree::SVertexDecl::SAttribute::FirstFreeComponent(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937510"></a>

## SpeedTree::SVertexDecl::SProperty::SProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 398 · prototype

```
SpeedTree::SVertexDecl::SProperty::SProperty()
```

Вхождение вызова · строки 398–398

```
398 В теле другой функции вызывается SProperty( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937511"></a>

## SpeedTree::SVertexDecl::SProperty::IsPresent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 400 · prototype

```
st_bool SpeedTree::SVertexDecl::SProperty::IsPresent(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937512"></a>

## SpeedTree::SVertexDecl::SProperty::IsContiguous

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 401 · prototype

```
st_bool SpeedTree::SVertexDecl::SProperty::IsContiguous(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937513"></a>

## SpeedTree::SVertexDecl::SProperty::NumComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 402 · prototype

```
st_int32 SpeedTree::SVertexDecl::SProperty::NumComponents(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937514"></a>

## SpeedTree::SVertexDecl::SVertexDecl

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 410 · prototype

```
SpeedTree::SVertexDecl::SVertexDecl()
```

Вхождение вызова · строки 410–410

```
410 В теле другой функции вызывается SVertexDecl( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937515"></a>

## SpeedTree::SVertexDecl::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 412 · prototype

```
st_bool SpeedTree::SVertexDecl::operator !=(const SVertexDecl & sRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937516"></a>

## SpeedTree::SVertexDecl::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 413 · prototype

```
st_bool SpeedTree::SVertexDecl::operator <(const SVertexDecl & sRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937517"></a>

## SpeedTree::SVertexDecl::FormatName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 415 · prototype

```
const char * ST_CALL_CONV SpeedTree::SVertexDecl::FormatName(EVertexFormat eFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937518"></a>

## SpeedTree::SVertexDecl::FormatSize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 416 · prototype

```
st_int32 ST_CALL_CONV SpeedTree::SVertexDecl::FormatSize(EVertexFormat eFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937519"></a>

## SpeedTree::SVertexDecl::AttributeName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 417 · prototype

```
const char * ST_CALL_CONV SpeedTree::SVertexDecl::AttributeName(EVertexAttribute eAttrib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937520"></a>

## SpeedTree::SVertexDecl::GetDescription

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 418 · prototype

```
void SpeedTree::SVertexDecl::GetDescription(CString & strDesc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937521"></a>

## SpeedTree::SVertexDecl::GetInstanceVertexDecl

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 429 · prototype

```
void SpeedTree::SVertexDecl::GetInstanceVertexDecl(SVertexDecl & sInstanceDecl,EInstanceType eInstanceType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937522"></a>

## SpeedTree::SVertexDecl::MergeObjectAndInstanceVertexDecls

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 430 · prototype

```
st_bool SpeedTree::SVertexDecl::MergeObjectAndInstanceVertexDecls(SVertexDecl & sMergedDecl,const SVertexDecl & sObjectDecl,EInstanceType eInstanceType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937523"></a>

## SpeedTree::SVertexDecl::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 453 · prototype

```
st_bool SpeedTree::SVertexDecl::Set(const SAttribDesc * pAttribDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937524"></a>

## SpeedTree::SRenderState::SRenderState

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 593 · prototype

```
SpeedTree::SRenderState::SRenderState()
```

Вхождение вызова · строки 593–593

```
593 В теле другой функции вызывается SRenderState( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937525"></a>

## SpeedTree::SRenderState::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 595 · prototype

```
st_bool SpeedTree::SRenderState::operator ==(const SRenderState & sRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937526"></a>

## SpeedTree::SRenderState::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 596 · prototype

```
st_bool SpeedTree::SRenderState::operator !=(const SRenderState & sRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937527"></a>

## SpeedTree::SRenderState::IsPerPixelModelActive

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 599 · prototype

```
st_bool SpeedTree::SRenderState::IsPerPixelModelActive(void) const
```

Комментарий исходника

```
utility queries
```

<a id="sym-1937528"></a>

## SpeedTree::SRenderState::IsLightingModelInTransition

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 600 · prototype

```
st_bool SpeedTree::SRenderState::IsLightingModelInTransition(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937529"></a>

## SpeedTree::SRenderState::VertexShaderHashName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 601 · prototype

```
CFixedString SpeedTree::SRenderState::VertexShaderHashName(const CWind & cWind,EShadowConfig eShadowConfig) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937530"></a>

## SpeedTree::SRenderState::PixelShaderHashName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 602 · prototype

```
CFixedString SpeedTree::SRenderState::PixelShaderHashName(EShadowConfig eShadowConfig) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937531"></a>

## SpeedTree::SRenderState::GetPixelProperties

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 603 · prototype

```
void SpeedTree::SRenderState::GetPixelProperties(st_bool abPixelProperties[PIXEL_PROPERTY_COUNT]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937532"></a>

## SpeedTree::SRenderState::GetInstanceType

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 604 · prototype

```
SVertexDecl::EInstanceType SpeedTree::SRenderState::GetInstanceType(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937533"></a>

## SpeedTree::SRenderState::ShaderGenHasFixedDecls

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 605 · prototype

```
st_bool SpeedTree::SRenderState::ShaderGenHasFixedDecls(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937534"></a>

## SpeedTree::SRenderState::ShaderGenerationMode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 608 · prototype

```
EShaderGenerationMode SpeedTree::SRenderState::ShaderGenerationMode(void) const
```

Комментарий исходника

```
5.x compatibility options
```

<a id="sym-1937535"></a>

## SpeedTree::SRenderState::IsTextureLayerPresent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 611 · prototype

```
st_bool SpeedTree::SRenderState::IsTextureLayerPresent(ETextureLayer eLayer) const
```

Комментарий исходника

```
textures
```

<a id="sym-1937536"></a>

## SpeedTree::SRenderState::IsBranchWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 673 · prototype

```
st_bool SpeedTree::SRenderState::IsBranchWindEnabled(void) const
```

Комментарий исходника

```
wind
```

<a id="sym-1937537"></a>

## SpeedTree::SRenderState::IsGlobalWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 674 · prototype

```
st_bool SpeedTree::SRenderState::IsGlobalWindEnabled(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937538"></a>

## SpeedTree::SRenderState::IsFullWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 675 · prototype

```
st_bool SpeedTree::SRenderState::IsFullWindEnabled(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937539"></a>

## SpeedTree::SRenderState::MakeDepthOnly

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 679 · prototype

```
void SpeedTree::SRenderState::MakeDepthOnly(void)
```

Комментарий исходника

```
non-lighting shaders
```

<a id="sym-1937540"></a>

## SpeedTree::SRenderState::MakeShadowCast

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 680 · prototype

```
void SpeedTree::SRenderState::MakeShadowCast(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937541"></a>

## SpeedTree::SRenderState::HasOnlyBranches

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 684 · prototype

```
st_bool SpeedTree::SRenderState::HasOnlyBranches(void) const
```

Комментарий исходника

```
geometry types
```

<a id="sym-1937542"></a>

## SpeedTree::SRenderState::HasOnlyFronds

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 685 · prototype

```
st_bool SpeedTree::SRenderState::HasOnlyFronds(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937543"></a>

## SpeedTree::SRenderState::HasOnlyLeaves

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 686 · prototype

```
st_bool SpeedTree::SRenderState::HasOnlyLeaves(st_bool bFacing=true,st_bool bNonFacing=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937544"></a>

## SpeedTree::SRenderState::HasOnlyRigidMeshes

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 687 · prototype

```
st_bool SpeedTree::SRenderState::HasOnlyRigidMeshes(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937545"></a>

## SpeedTree::SRenderState::VertexDeclHash

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 702 · prototype

```
CFixedString SpeedTree::SRenderState::VertexDeclHash(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937546"></a>

## SpeedTree::SRenderState::PixelDeclHash

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 703 · prototype

```
CFixedString SpeedTree::SRenderState::PixelDeclHash(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937547"></a>

## SpeedTree::SVerticalBillboards::SVerticalBillboards

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 715 · prototype

```
SpeedTree::SVerticalBillboards::SVerticalBillboards()
```

Вхождение вызова · строки 715–715

```
715 В теле другой функции вызывается SVerticalBillboards( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937548"></a>

## SpeedTree::SVerticalBillboards::~SVerticalBillboards

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 716 · prototype

```
SpeedTree::SVerticalBillboards::~SVerticalBillboards()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937549"></a>

## SpeedTree::SHorizontalBillboard::SHorizontalBillboard

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 745 · prototype

```
SpeedTree::SHorizontalBillboard::SHorizontalBillboard()
```

Вхождение вызова · строки 745–745

```
745 В теле другой функции вызывается SHorizontalBillboard( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937550"></a>

## SpeedTree::SHorizontalBillboard::~SHorizontalBillboard

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 746 · prototype

```
SpeedTree::SHorizontalBillboard::~SHorizontalBillboard()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937551"></a>

## SpeedTree::SCollisionObject::SCollisionObject

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 762 · prototype

```
SpeedTree::SCollisionObject::SCollisionObject()
```

Вхождение вызова · строки 762–762

```
762 В теле другой функции вызывается SCollisionObject( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937552"></a>

## SpeedTree::SCollisionObject::~SCollisionObject

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 763 · prototype

```
SpeedTree::SCollisionObject::~SCollisionObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937553"></a>

## SpeedTree::SDrawCall::SDrawCall

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 781 · prototype

```
SpeedTree::SDrawCall::SDrawCall()
```

Вхождение вызова · строки 781–781

```
781 В теле другой функции вызывается SDrawCall( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937554"></a>

## SpeedTree::SDrawCall::~SDrawCall

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 782 · prototype

```
SpeedTree::SDrawCall::~SDrawCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937555"></a>

## SpeedTree::SDrawCall::GetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 794 · prototype

```
st_bool SpeedTree::SDrawCall::GetProperty(EVertexProperty eProperty,st_int32 nVertex,st_float32 afValues[4]) const
```

Комментарий исходника

```
vertex data access helper functions; if you know exacly how the vertex attributes are
packed in m_pVertexData, you can skip using these functions and access m_pVertexData directly.
```

<a id="sym-1937556"></a>

## SpeedTree::SDrawCall::GetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 795 · prototype

```
st_bool SpeedTree::SDrawCall::GetProperty(EVertexProperty eProperty,st_int32 nVertex,st_float16 ahfValues[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937557"></a>

## SpeedTree::SDrawCall::GetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 796 · prototype

```
st_bool SpeedTree::SDrawCall::GetProperty(EVertexProperty eProperty,st_int32 nVertex,st_byte abValues[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937558"></a>

## SpeedTree::SDrawCall::SetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 799 · prototype

```
st_bool SpeedTree::SDrawCall::SetProperty(EVertexProperty eProperty,st_int32 nVertex,const st_float32 afValues[4])
```

Комментарий исходника

```
internal use
```

<a id="sym-1937559"></a>

## SpeedTree::SDrawCall::SetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 800 · prototype

```
st_bool SpeedTree::SDrawCall::SetProperty(EVertexProperty eProperty,st_int32 nVertex,const st_float16 ahfValues[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937560"></a>

## SpeedTree::SDrawCall::SetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 801 · prototype

```
st_bool SpeedTree::SDrawCall::SetProperty(EVertexProperty eProperty,st_int32 nVertex,const st_byte abValues[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937561"></a>

## SpeedTree::SBone::SBone

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 816 · prototype

```
SpeedTree::SBone::SBone()
```

Вхождение вызова · строки 816–816

```
816 В теле другой функции вызывается SBone( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937562"></a>

## SpeedTree::SLod::SLod

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 837 · prototype

```
SpeedTree::SLod::SLod()
```

Вхождение вызова · строки 837–837

```
837 В теле другой функции вызывается SLod( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937563"></a>

## SpeedTree::SLod::~SLod

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 838 · prototype

```
SpeedTree::SLod::~SLod()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937564"></a>

## SpeedTree::SGeometry::SGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 855 · prototype

```
SpeedTree::SGeometry::SGeometry()
```

Вхождение вызова · строки 855–855

```
855 В теле другой функции вызывается SGeometry( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937565"></a>

## SpeedTree::SGeometry::~SGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 856 · prototype

```
SpeedTree::SGeometry::~SGeometry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937566"></a>

## SpeedTree::SLodProfile::SLodProfile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 881 · prototype

```
SpeedTree::SLodProfile::SLodProfile()
```

Вхождение вызова · строки 881–881

```
881 В теле другой функции вызывается SLodProfile( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937567"></a>

## SpeedTree::SLodProfile::IsValid

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 883 · prototype

```
st_bool SpeedTree::SLodProfile::IsValid(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937568"></a>

## SpeedTree::SLodProfile::ComputeDerived

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 884 · prototype

```
void SpeedTree::SLodProfile::ComputeDerived(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937569"></a>

## SpeedTree::SLodProfile::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 885 · prototype

```
void SpeedTree::SLodProfile::Scale(st_float32 fScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937570"></a>

## SpeedTree::SLodProfile::Square

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 886 · prototype

```
void SpeedTree::SLodProfile::Square(SLodProfile & sSquaredProfile) const
```

[Одноимённые определения макроса](macros.md#macro-1853)

<a id="sym-1937571"></a>

## SpeedTree::SLodProfile::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 889 · prototype

```
SpeedTree::SLodProfile::operator const st_float32*(void) const
```

Комментарий исходника

```
useful for shader 4fv upload
```

<a id="sym-1937572"></a>

## SpeedTree::CAllocatorInterface::CAllocatorInterface

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 941 · prototype

```
SpeedTree::CAllocatorInterface::CAllocatorInterface(CAllocator * pAllocator)
```

Вхождение вызова · строки 941–941

```
941 В теле другой функции вызывается CAllocatorInterface(CAllocator* pAllocator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937573"></a>

## SpeedTree::CFileSystemInterface::CFileSystemInterface

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 955 · prototype

```
SpeedTree::CFileSystemInterface::CFileSystemInterface(CFileSystem * pFileSystem)
```

Вхождение вызова · строки 955–955

```
955 В теле другой функции вызывается CFileSystemInterface(CFileSystem* pFileSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937574"></a>

## SpeedTree::CFileSystemInterface::Get

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 957 · prototype

```
SpeedTree::CFileSystem * ST_CALL_CONV SpeedTree::CFileSystemInterface::Get(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937575"></a>

## SpeedTree::CCore::CCore

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 969 · prototype

```
SpeedTree::CCore::CCore()
```

Вхождение вызова · строки 969–969

```
969 В теле другой функции вызывается CCore( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937576"></a>

## SpeedTree::CCore::~CCore

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 970 · prototype

```
SpeedTree::CCore::~CCore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937577"></a>

## SpeedTree::CCore::LoadTree

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 973 · prototype

```
st_bool SpeedTree::CCore::LoadTree(const st_char * pFilename,st_bool bGrassModel=false,st_float32 fScalar=1.0f)
```

Комментарий исходника

```
loading
```

<a id="sym-1937578"></a>

## SpeedTree::CCore::LoadTree

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 974 · prototype

```
st_bool SpeedTree::CCore::LoadTree(const st_byte * pMemBlock,st_uint32 uiNumBytes,st_bool bCopyBuffer,st_bool bGrassModel=false,st_float32 fScalar=1.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937579"></a>

## SpeedTree::CCore::GetFilename

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 979 · prototype

```
const st_char * SpeedTree::CCore::GetFilename(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937580"></a>

## SpeedTree::CCore::FileSizeInBytes

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 980 · prototype

```
size_t ST_CALL_CONV SpeedTree::CCore::FileSizeInBytes(const st_char * pFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937581"></a>

## SpeedTree::CCore::LoadFileIntoBuffer

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 981 · prototype

```
st_byte * ST_CALL_CONV SpeedTree::CCore::LoadFileIntoBuffer(const st_char * pFilename,size_t & siBufferSize,st_byte * pClientSideBuffer=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937582"></a>

## SpeedTree::CCore::IsCompiledForDeferred

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 984 · prototype

```
st_bool SpeedTree::CCore::IsCompiledForDeferred(void) const
```

Комментарий исходника

```
convenience queries
```

<a id="sym-1937583"></a>

## SpeedTree::CCore::IsCompiledAsGrass

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 985 · prototype

```
st_bool SpeedTree::CCore::IsCompiledAsGrass(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937584"></a>

## SpeedTree::CCore::GetGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 988 · prototype

```
const SGeometry * SpeedTree::CCore::GetGeometry(void) const
```

Комментарий исходника

```
geometry
```

<a id="sym-1937585"></a>

## SpeedTree::CCore::GetExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 989 · prototype

```
const CExtents & SpeedTree::CCore::GetExtents(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937586"></a>

## SpeedTree::CCore::IsGrassModel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 990 · prototype

```
st_bool SpeedTree::CCore::IsGrassModel(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937587"></a>

## SpeedTree::CCore::AreTexCoordsFlipped

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 991 · prototype

```
st_bool SpeedTree::CCore::AreTexCoordsFlipped(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937588"></a>

## SpeedTree::CCore::GetLodProfile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 994 · prototype

```
const SLodProfile & SpeedTree::CCore::GetLodProfile(void) const
```

Комментарий исходника

```
LOD
```

<a id="sym-1937589"></a>

## SpeedTree::CCore::GetLodProfileSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 995 · prototype

```
const SLodProfile & SpeedTree::CCore::GetLodProfileSquared(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937590"></a>

## SpeedTree::CCore::SetLodProfile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 996 · prototype

```
st_bool SpeedTree::CCore::SetLodProfile(const SLodProfile & sLodProfile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937591"></a>

## SpeedTree::CCore::ComputeLodSnapshot

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 997 · prototype

```
st_int32 SpeedTree::CCore::ComputeLodSnapshot(st_float32 fLod) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937592"></a>

## SpeedTree::CCore::ComputeLodByDistance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 998 · prototype

```
st_float32 SpeedTree::CCore::ComputeLodByDistance(st_float32 fDistance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937593"></a>

## SpeedTree::CCore::ComputeLodByDistanceSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 999 · prototype

```
st_float32 SpeedTree::CCore::ComputeLodByDistanceSquared(st_float32 fDistanceSquared) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937594"></a>

## SpeedTree::CCore::ComputeLodTransition

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1000 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCore::ComputeLodTransition(st_float32 fLod,st_int32 nNumDiscreteLevels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937595"></a>

## SpeedTree::CCore::SetClipSpaceDepthRange

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1003 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::SetClipSpaceDepthRange(st_float32 fNear,st_float32 fFar)
```

Комментарий исходника

```
clip-space settings (part of the culling system)
```

<a id="sym-1937596"></a>

## SpeedTree::CCore::GetClipSpaceDepthRange

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1004 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::GetClipSpaceDepthRange(st_float32 & fNear,st_float32 & fFar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937597"></a>

## SpeedTree::CCore::GetWind

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1007 · prototype

```
CWind & SpeedTree::CCore::GetWind(void)
```

Комментарий исходника

```
wind
```

<a id="sym-1937598"></a>

## SpeedTree::CCore::GetWind

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1008 · prototype

```
const CWind & SpeedTree::CCore::GetWind(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937599"></a>

## SpeedTree::CCore::GetWindShaderTable

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1009 · prototype

```
const st_float32 * SpeedTree::CCore::GetWindShaderTable(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937600"></a>

## SpeedTree::CCore::GetCollisionObjects

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1012 · prototype

```
const SCollisionObject * SpeedTree::CCore::GetCollisionObjects(st_int32 & nNumObjects) const
```

Комментарий исходника

```
collision
```

<a id="sym-1937601"></a>

## SpeedTree::CCore::SHueVariationParams::SHueVariationParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1017 · function

```
SpeedTree::CCore::SHueVariationParams::SHueVariationParams()
```

AST · строки 1017–1021

```
1017 Инициализирует — : m_fByPos(0.0f), m_fByVertex(0.0f)
1020 Пустое тело функции.
```

<a id="sym-1937602"></a>

## SpeedTree::CCore::SetHueVariationParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1028 · prototype

```
void SpeedTree::CCore::SetHueVariationParams(const SHueVariationParams & sParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937603"></a>

## SpeedTree::CCore::GetHueVariationParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1029 · prototype

```
const SHueVariationParams & SpeedTree::CCore::GetHueVariationParams(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937604"></a>

## SpeedTree::CCore::SetAmbientImageScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1032 · prototype

```
void SpeedTree::CCore::SetAmbientImageScalar(st_float32 fScalar)
```

Комментарий исходника

```
image-based ambient lighting
```

<a id="sym-1937605"></a>

## SpeedTree::CCore::GetAmbientImageScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1033 · prototype

```
st_float32 SpeedTree::CCore::GetAmbientImageScalar(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937606"></a>

## SpeedTree::CCore::GetUserString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1045 · prototype

```
const char * SpeedTree::CCore::GetUserString(EUserStringOrdinal eOrdinal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937607"></a>

## SpeedTree::CCore::GetUserData

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1046 · prototype

```
void * SpeedTree::CCore::GetUserData(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937608"></a>

## SpeedTree::CCore::SetUserData

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1047 · prototype

```
void SpeedTree::CCore::SetUserData(void * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937609"></a>

## SpeedTree::CCore::SResourceStats::SResourceStats

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1052 · prototype

```
SpeedTree::CCore::SResourceStats::SResourceStats()
```

Вхождение вызова · строки 1052–1052

```
1052 В теле другой функции вызывается SResourceStats( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937610"></a>

## SpeedTree::CCore::GetSdkResourceUsage

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1066 · prototype

```
const SResourceSummary & ST_CALL_CONV SpeedTree::CCore::GetSdkResourceUsage(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937611"></a>

## SpeedTree::CCore::ShutDown

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1067 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::ShutDown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937612"></a>

## SpeedTree::CCore::DeleteGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1068 · prototype

```
void SpeedTree::CCore::DeleteGeometry(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937613"></a>

## SpeedTree::CCore::SetError

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1071 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::SetError(const st_char * pError,...)
```

Комментарий исходника

```
error system
```

<a id="sym-1937614"></a>

## SpeedTree::CCore::GetError

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1072 · prototype

```
const st_char * ST_CALL_CONV SpeedTree::CCore::GetError(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937615"></a>

## SpeedTree::CCore::IsRunTimeBigEndian

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1073 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCore::IsRunTimeBigEndian(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937616"></a>

## SpeedTree::CCore::Authorize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1076 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCore::Authorize(const st_char * pKey)
```

Комментарий исходника

```
licensing/evaluation system
```

<a id="sym-1937617"></a>

## SpeedTree::CCore::IsAuthorized

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1077 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCore::IsAuthorized(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937618"></a>

## SpeedTree::CCore::Version

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1078 · prototype

```
const st_char * ST_CALL_CONV SpeedTree::CCore::Version(st_bool bShort=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937619"></a>

## SpeedTree::CCore::UncompressVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1081 · prototype

```
Vec3 ST_CALL_CONV SpeedTree::CCore::UncompressVec3(const st_uint8 * pCompressedVector)
```

Комментарий исходника

```
utility
```

<a id="sym-1937620"></a>

## SpeedTree::CCore::UncompressScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1082 · prototype

```
st_float32 ST_CALL_CONV SpeedTree::CCore::UncompressScalar(st_uint8 uiCompressedScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937621"></a>

## SpeedTree::CCore::CompressVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1083 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::CompressVec3(st_uint8 auiCompressedValue[3],const Vec3 & vVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937622"></a>

## SpeedTree::CCore::CompressScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1084 · prototype

```
st_uint8 ST_CALL_CONV SpeedTree::CCore::CompressScalar(st_float32 fUncompressedScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937623"></a>

## SpeedTree::CCore::ComponentName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1085 · prototype

```
const st_char * ST_CALL_CONV SpeedTree::CCore::ComponentName(st_int32 nComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937624"></a>

## SpeedTree::CCore::GetVertexPropertyDesc

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1086 · prototype

```
const SVertexPropertyDesc & ST_CALL_CONV SpeedTree::CCore::GetVertexPropertyDesc(EVertexProperty eProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937625"></a>

## SpeedTree::CCore::GetPixelPropertyDesc

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1087 · prototype

```
const SPixelPropertyDesc & ST_CALL_CONV SpeedTree::CCore::GetPixelPropertyDesc(EPixelProperty eProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937626"></a>

## SpeedTree::CCore::TmpHeapBlockLock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1090 · prototype

```
st_byte * ST_CALL_CONV SpeedTree::CCore::TmpHeapBlockLock(size_t siSizeInBytes,const char * pOwner,st_int32 & nHandle)
```

Комментарий исходника

```
mostly internal functions used by the whole SDK to keep heap allocation count low
```

<a id="sym-1937627"></a>

## SpeedTree::CCore::TmpHeapBlockUnlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1091 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCore::TmpHeapBlockUnlock(st_int32 nHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937628"></a>

## SpeedTree::CCore::TmpHeapBlockFindHandle

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1092 · prototype

```
st_int32 ST_CALL_CONV SpeedTree::CCore::TmpHeapBlockFindHandle(const st_byte * pBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937629"></a>

## SpeedTree::CCore::TmpHeapBlockDelete

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1093 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCore::TmpHeapBlockDelete(st_int32 nHandle,size_t siSizeThreshold=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937630"></a>

## SpeedTree::CCore::TmpHeapBlockDeleteAll

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1094 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CCore::TmpHeapBlockDeleteAll(size_t siSizeThreshold=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937631"></a>

## SpeedTree::CCore::ResourceAllocated

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1097 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::ResourceAllocated(EGfxResourceType eType,const CFixedString & strResourceKey,size_t siSize)
```

Комментарий исходника

```
internal functions used to track memory usage throughout the SDK
```

<a id="sym-1937632"></a>

## SpeedTree::CCore::ResourceReleased

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1098 · prototype

```
void ST_CALL_CONV SpeedTree::CCore::ResourceReleased(const CFixedString & strResourceKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937633"></a>

## SpeedTree::CCore::CCore

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1101 · prototype

```
SpeedTree::CCore::CCore(const CCore & cRight)
```

Вхождение вызова · строки 1101–1101

```
1101 В теле другой функции вызывается CCore(const CCore& cRight). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937634"></a>

## SpeedTree::CCore::SrtBuffer

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1104 · prototype

```
const st_byte * SpeedTree::CCore::SrtBuffer(void) const
```

Комментарий исходника

```
internal utilities
```

<a id="sym-1937635"></a>

## SpeedTree::CCore::ReassignPointer

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1105 · prototype

```
void SpeedTree::CCore::ReassignPointer(st_byte * & pPointer,const st_byte * pRefBlock) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937636"></a>

## SpeedTree::CCore::ReassignRenderState

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1106 · prototype

```
void SpeedTree::CCore::ReassignRenderState(SRenderState & sRenderState,const st_byte * pOriginalSrtBuffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937637"></a>

## SpeedTree::CCore::ApplyScale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core.h, строка 1107 · prototype

```
void SpeedTree::CCore::ApplyScale(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937638"></a>

## SLodProfile::SLodProfile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 21 · function

```
SLodProfile::SLodProfile()
```

AST · строки 21–30

```
21 Инициализирует — : m_fHighDetail3dDistance(300.0f), m_fBillboardStartDistance(1300.0f), m_fLowDetail3dDistance(1200.0f), m_fBillboardFinalDistance(1500.0f), m_bLodIsPresent(true)
28 Вызывает ComputeDerived( )
29 Вызывает assert(IsValid( ))
```

<a id="sym-1937639"></a>

## SLodProfile::IsValid

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 36 · function

```
st_bool SLodProfile::IsValid(void) const
```

AST · строки 36–43

```
38 Возвращает (m_fHighDetail3dDistance < m_fLowDetail3dDistance) && (m_fBillboardStartDistance < m_fBillboardFinalDistance) && (m_fLowDetail3dDistance < m_fBillboardStartDistance) && (m_f3dRange >= 0.0f) && (m_fBillboardRange >= 0.0f)
```

<a id="sym-1937640"></a>

## SLodProfile::ComputeDerived

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 49 · function

```
void SLodProfile::ComputeDerived(void)
```

AST · строки 49–53

```
51 Записывает в m_f3dRange значение m_fLowDetail3dDistance - m_fHighDetail3dDistance
52 Записывает в m_fBillboardRange значение m_fBillboardFinalDistance - m_fBillboardStartDistance
```

<a id="sym-1937641"></a>

## SLodProfile::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 59 · function

```
void SLodProfile::Scale(st_float32 fScalar)
```

AST · строки 59–67

```
61 Обновляет m_fHighDetail3dDistance операцией *= с fScalar
62 Обновляет m_fLowDetail3dDistance операцией *= с fScalar
63 Обновляет m_fBillboardStartDistance операцией *= с fScalar
64 Обновляет m_fBillboardFinalDistance операцией *= с fScalar
66 Вызывает ComputeDerived( )
```

<a id="sym-1937642"></a>

## SLodProfile::Square

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 73 · function

```
void SLodProfile::Square(SLodProfile & sSquaredProfile) const
```

AST · строки 73–83

```
75 Записывает в sSquaredProfile.m_fHighDetail3dDistance значение m_fHighDetail3dDistance * m_fHighDetail3dDistance
76 Записывает в sSquaredProfile.m_fLowDetail3dDistance значение m_fLowDetail3dDistance * m_fLowDetail3dDistance
77 Записывает в sSquaredProfile.m_fBillboardStartDistance значение m_fBillboardStartDistance * m_fBillboardStartDistance
78 Записывает в sSquaredProfile.m_fBillboardFinalDistance значение m_fBillboardFinalDistance * m_fBillboardFinalDistance
80 Вызывает sSquaredProfile.ComputeDerived( )
82 Записывает в sSquaredProfile.m_bLodIsPresent значение m_bLodIsPresent
```

<a id="sym-1937643"></a>

## SLodProfile::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 89 · function

```
SLodProfile::operator const st_float32*(void) const
```

Применяет унарный оператор & к m_fHighDetail3dDistance и возвращает результат.

Границы Ctags · строки 89–92

```
91 Возвращает &m_fHighDetail3dDistance
```

<a id="sym-1937644"></a>

## CCore::GetFilename

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 98 · function

```
const st_char * CCore::GetFilename(void) const
```

Возвращает результат m_strFilename.c_str с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает m_strFilename.c_str( )
```

<a id="sym-1937645"></a>

## CCore::GetGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 107 · function

```
const SGeometry * CCore::GetGeometry(void) const
```

Применяет унарный оператор & к m_sGeometry и возвращает результат.

AST · строки 107–110

```
109 Возвращает &m_sGeometry
```

<a id="sym-1937646"></a>

## CCore::GetExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 116 · function

```
const CExtents & CCore::GetExtents(void) const
```

Границы Ctags · строки 116–119

```
118 Возвращает m_cExtents
```

<a id="sym-1937647"></a>

## CCore::IsGrassModel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 125 · function

```
st_bool CCore::IsGrassModel(void) const
```

AST · строки 125–128

```
127 Возвращает m_bGrassModel
```

<a id="sym-1937648"></a>

## CCore::AreTexCoordsFlipped

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 134 · function

```
st_bool CCore::AreTexCoordsFlipped(void) const
```

AST · строки 134–137

```
136 Возвращает m_bTexCoordsFlipped
```

<a id="sym-1937649"></a>

## CCore::GetLodProfile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 143 · function

```
const SLodProfile & CCore::GetLodProfile(void) const
```

Границы Ctags · строки 143–146

```
145 Возвращает m_sLodProfile
```

<a id="sym-1937650"></a>

## CCore::GetLodProfileSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 152 · function

```
const SLodProfile & CCore::GetLodProfileSquared(void) const
```

Границы Ctags · строки 152–155

```
154 Возвращает m_sLodProfileSquared
```

<a id="sym-1937651"></a>

## CCore::SetLodProfile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 161 · function

```
st_bool CCore::SetLodProfile(const SLodProfile & sLodProfile)
```

AST · строки 161–180

```
163 Объявляет — st_bool bSuccess = false;
165 Если (sLodProfile.IsValid( ))
168   Записывает в m_sLodProfile значение sLodProfile
169   Вызывает m_sLodProfile.ComputeDerived( )
172   Вызывает sLodProfile.Square(m_sLodProfileSquared)
174   Записывает в bSuccess значение true
176 Иначе
177   Вызывает CCore::SetError("CCore::SetLodRange, one of the near/start values exceeds its corresponding far/end value")
179 Возвращает bSuccess
```

<a id="sym-1937652"></a>

## CCore::ComputeLodSnapshot

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 186 · function

```
st_int32 CCore::ComputeLodSnapshot(st_float32 fLod) const
```

AST · строки 186–205

```
188 Объявляет — st_int32 nLodLevel = -1;
190 Если (fLod <= 0.0f)
192   Записывает в nLodLevel значение st_int8(m_sGeometry.m_nNumLods > 0 ? m_sGeometry.m_nNumLods - 1 : -1)
194 Иначе
194   Если (fLod >= 1.0f)
196     Записывает в nLodLevel значение (m_sGeometry.m_nNumLods > 0) ? 0 : -1
198   Иначе
200     Объявляет — const st_float32 c_fMirrorLodValue = 1.0f - fLod;
201     Записывает в nLodLevel значение st_int8(c_fMirrorLodValue * m_sGeometry.m_nNumLods)
204 Возвращает nLodLevel
```

<a id="sym-1937653"></a>

## CCore::ComputeLodByDistance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 211 · function

```
st_float32 CCore::ComputeLodByDistance(st_float32 fDistance) const
```

AST · строки 211–225

```
213 Объявляет — st_float32 fLod = -1.0f;
215 Если (fDistance < m_sLodProfile.m_fHighDetail3dDistance)
216   Записывает в fLod значение 1.0f
217 Иначе
217   Если (fDistance < m_sLodProfile.m_fLowDetail3dDistance)
218     Записывает в fLod значение 1.0f - (fDistance - m_sLodProfile.m_fHighDetail3dDistance) / m_sLodProfile.m_f3dRange
219   Иначе
219     Если (fDistance < m_sLodProfile.m_fBillboardStartDistance)
220       Записывает в fLod значение 0.0f
221     Иначе
221       Если (fDistance < m_sLodProfile.m_fBillboardFinalDistance)
222         Записывает в fLod значение -(fDistance - m_sLodProfile.m_fBillboardStartDistance) / m_sLodProfile.m_fBillboardRange
224 Возвращает fLod
```

<a id="sym-1937654"></a>

## CCore::ComputeLodByDistanceSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 231 · function

```
st_float32 CCore::ComputeLodByDistanceSquared(st_float32 fDistanceSquared) const
```

AST · строки 231–245

```
233 Объявляет — st_float32 fLod = -1.0f;
235 Если (fDistanceSquared < m_sLodProfileSquared.m_fHighDetail3dDistance)
236   Записывает в fLod значение 1.0f
237 Иначе
237   Если (fDistanceSquared < m_sLodProfileSquared.m_fLowDetail3dDistance)
238     Записывает в fLod значение 1.0f - (fDistanceSquared - m_sLodProfileSquared.m_fHighDetail3dDistance) / m_sLodProfileSquared.m_f3dRange
239   Иначе
239     Если (fDistanceSquared < m_sLodProfileSquared.m_fBillboardStartDistance)
240       Записывает в fLod значение 0.0f
241     Иначе
241       Если (fDistanceSquared < m_sLodProfileSquared.m_fBillboardFinalDistance)
242         Записывает в fLod значение -(fDistanceSquared - m_sLodProfileSquared.m_fBillboardStartDistance) / m_sLodProfileSquared.m_fBillboardRange
244 Возвращает fLod
```

<a id="sym-1937655"></a>

## CCore::ComputeLodTransition

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 259 · function

```
st_float32 CCore::ComputeLodTransition(st_float32 fLod,st_int32 nNumDiscreteLevels)
```

AST · строки 259–273

```
261 Если (nNumDiscreteLevels == 0)
262   Возвращает 1.0f
264 Объявляет — st_float32 fLodClamped = st_max(0.0f, fLod);
265 Объявляет — st_float32 fSpacing = 1.0f / st_float32(nNumDiscreteLevels);
267 Объявляет — st_float32 fMod = fLodClamped - st_int32(fLodClamped / fSpacing) * fSpacing;
269 Если (fLod <= 0.0f)
270   Возвращает 0.0f
271 Иначе
272   Возвращает (fMod == 0.0f) ? 1.0f : fMod / fSpacing
```

<a id="sym-1937656"></a>

## CCore::GetWind

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 283 · function

```
CWind & CCore::GetWind(void)
```

Границы Ctags · строки 283–286

```
285 Возвращает m_cWind
```

<a id="sym-1937657"></a>

## CCore::GetWind

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 292 · function

```
const CWind & CCore::GetWind(void) const
```

Границы Ctags · строки 292–295

```
294 Возвращает m_cWind
```

<a id="sym-1937658"></a>

## CCore::GetWindShaderTable

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 301 · function

```
const st_float32 * CCore::GetWindShaderTable(void) const
```

Возвращает результат m_cWind.GetShaderTable с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает m_cWind.GetShaderTable( )
```

<a id="sym-1937659"></a>

## CCore::GetCollisionObjects

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 310 · function

```
const SCollisionObject * CCore::GetCollisionObjects(st_int32 & nNumObjects) const
```

AST · строки 310–315

```
312 Записывает в nNumObjects значение m_nNumCollisionObjects
314 Возвращает m_pCollisionObjects
```

<a id="sym-1937660"></a>

## CCore::SetHueVariationParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 321 · function

```
void CCore::SetHueVariationParams(const SHueVariationParams & sParams)
```

Выполняет присваивание m_sHueVariationParams из sParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в m_sHueVariationParams значение sParams
```

<a id="sym-1937661"></a>

## CCore::GetHueVariationParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 330 · function

```
const CCore::SHueVariationParams & CCore::GetHueVariationParams(void) const
```

Границы Ctags · строки 330–333

```
332 Возвращает m_sHueVariationParams
```

<a id="sym-1937662"></a>

## CCore::SetAmbientImageScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 339 · function

```
void CCore::SetAmbientImageScalar(st_float32 fScalar)
```

Выполняет присваивание m_fAmbientImageScalar из fScalar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в m_fAmbientImageScalar значение fScalar
```

<a id="sym-1937663"></a>

## CCore::GetAmbientImageScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 348 · function

```
st_float32 CCore::GetAmbientImageScalar(void) const
```

AST · строки 348–351

```
350 Возвращает m_fAmbientImageScalar
```

<a id="sym-1937664"></a>

## CCore::GetUserString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 357 · function

```
const char * CCore::GetUserString(EUserStringOrdinal eOrdinal) const
```

Возвращает результат индексирования m_pUserStrings значением eOrdinal. Проверка допустимости индекса внутри оператора [] зависит от типа m_pUserStrings.

AST · строки 357–360

```
359 Возвращает m_pUserStrings[eOrdinal]
```

<a id="sym-1937665"></a>

## CCore::GetUserData

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 366 · function

```
void * CCore::GetUserData(void) const
```

AST · строки 366–369

```
368 Возвращает m_pUserData
```

<a id="sym-1937666"></a>

## CCore::SetUserData

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 375 · function

```
void CCore::SetUserData(void * pUserData)
```

Выполняет присваивание m_pUserData из pUserData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–378

```
377 Записывает в m_pUserData значение pUserData
```

<a id="sym-1937667"></a>

## CCore::UncompressVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 384 · function

```
Vec3 CCore::UncompressVec3(const st_uint8 * pCompressedVector)
```

AST · строки 384–387

```
386 Возвращает Vec3(UncompressScalar(pCompressedVector[0]), UncompressScalar(pCompressedVector[1]), UncompressScalar(pCompressedVector[2]))
```

<a id="sym-1937668"></a>

## CCore::UncompressScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 393 · function

```
st_float32 CCore::UncompressScalar(st_uint8 uiCompressedScalar)
```

AST · строки 393–396

```
395 Возвращает 2.0f * ((st_float32(uiCompressedScalar) - 0.5f) / 255.0f - 0.5f)
```

<a id="sym-1937669"></a>

## CCore::CompressScalar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 402 · function

```
st_uint8 CCore::CompressScalar(st_float32 fUncompressedScalar)
```

AST · строки 402–405

```
404 Возвращает st_uint8((255 * (fUncompressedScalar * 0.5f + 0.5f)) + 0.5f)
```

<a id="sym-1937670"></a>

## CCore::CompressVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 411 · function

```
void CCore::CompressVec3(st_uint8 auiCompressedValue[3],const Vec3 & vVector)
```

AST · строки 411–416

```
413 Записывает в auiCompressedValue[0] значение CompressScalar(vVector.x)
414 Записывает в auiCompressedValue[1] значение CompressScalar(vVector.y)
415 Записывает в auiCompressedValue[2] значение CompressScalar(vVector.z)
```

<a id="sym-1937671"></a>

## CCore::GetVertexPropertyDesc

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 422 · function

```
const SVertexPropertyDesc & CCore::GetVertexPropertyDesc(EVertexProperty eProperty)
```

Границы Ctags · строки 422–450

```
424 Объявляет — static const SVertexPropertyDesc asDescs[VERTEX_PROPERTY_COUNT + 2] = // +1 for UNASSIGNED, +1 for PAD { { 1, "UNASSIGNED", "UASS" }, { 3, "Position", "posi" } , { 2, "DiffuseTexCoords", "texd" }, { 3, "Normal", "norm" }, { 3, "LodPosition", "lodp" }, { 1, "GeometryTypeHint", "hint" }, { 3, "LeafCardCorner", "lfcc" }, { 1, "LeafCardLodScalar", "lfls" }, { 1, "LeafCardSelfShadowOffset", "lfso" }, { 4, "WindBranchData", "wbrn" }, { 3, "WindExtraData", "wext" }, { 1, "WindFlags", "wflg" }, { 3, "LeafAnchorPoint", "lanc" }, { 1, "BoneID", "bnid" }, { 3, "BranchSeamDiffuse", "bsdf" }, { 2, "BranchSeamDetail", "bsdt" }, { 2, "DetailTexCoords", "texl" }, { 3, "Tangent", "tang" }, { 2, "LightMapTexCoords", "lmap" }, { 1, "AmbientOcclusion", "aocc" }, { 1, "Pad", "pad" } };
449 Возвращает asDescs[eProperty + 1]
```

<a id="sym-1937672"></a>

## CCore::GetPixelPropertyDesc

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 456 · function

```
const SPixelPropertyDesc & CCore::GetPixelPropertyDesc(EPixelProperty eProperty)
```

Границы Ctags · строки 456–488

```
458 Объявляет — static const SPixelPropertyDesc asDescs[PIXEL_PROPERTY_COUNT + 1] = { { 4, "Projection", "proj" }, { 1, "FogScalar", "fogs" }, { 3, "FogColor", "fogc" }, { 2, "DiffuseTexCoords", "texd" }, { 2, "DetailTexCoords", "texl" }, { 3, "PerVertexLightingColor", "pvlc" }, { 3, "NormalInTangentSpace", "nmts" }, { 3, "Normal", "norm" }, { 3, "Binormal", "bnrm" }, { 3, "Tangent", "tang" }, { 3, "SpecularHalfVector", "shvc" }, { 1, "PerVertexSpecularDot", "pvsd" }, { 1, "PerVertexAmbientContrast", "pvac" }, { 1, "FadeToBillboard", "f2bb" }, { 1, "TransmissionFactor", "tran" }, { 1, "RenderEffectsFade", "efad" }, { 1, "AmbientOcclusion", "  ao" }, { 3, "BranchSeamDiffuse", "bsdt" }, { 2, "BranchSeamDetail", "bslt" }, { 1, "ShadowDepth", "sdep" }, { 4, "ShadowMapProjection0", "smp0" }, { 4, "ShadowMapProjection1", "smp1" }, { 4, "ShadowMapProjection2", "smp2" }, { 4, "ShadowMapProjection3", "smp3" }, { 3, "HueVariation", "huev" } };
487 Возвращает asDescs[eProperty]
```

<a id="sym-1937673"></a>

## CCore::ComponentName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 494 · function

```
const st_char * CCore::ComponentName(st_int32 nComponent)
```

AST · строки 494–503

```
496 Если (nComponent > -1 && nComponent < 4)
498   Объявляет — static const char* asNames[4] = { "x", "y", "z", "w" };
499   Возвращает asNames[nComponent]
501 Иначе
502   Возвращает "unknown"
```

<a id="sym-1937674"></a>

## CCore::SrtBuffer

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Core_inl.h, строка 509 · function

```
const st_byte * CCore::SrtBuffer(void) const
```

AST · строки 509–512

```
511 Возвращает (m_pSrtBufferExternal ? m_pSrtBufferExternal : m_pSrtBufferOwned)
```

<a id="sym-1937675"></a>

## SpeedTree::CExtents::CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 51 · prototype

```
SpeedTree::CExtents::CExtents()
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается CExtents( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937676"></a>

## SpeedTree::CExtents::CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 52 · prototype

```
SpeedTree::CExtents::CExtents(const st_float32 afExtents[6])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937677"></a>

## SpeedTree::CExtents::CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 53 · prototype

```
SpeedTree::CExtents::CExtents(const Vec3 & cMin,const Vec3 & cMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937678"></a>

## SpeedTree::CExtents::~CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 54 · prototype

```
SpeedTree::CExtents::~CExtents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937679"></a>

## SpeedTree::CExtents::Reset

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 56 · prototype

```
void SpeedTree::CExtents::Reset(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937680"></a>

## SpeedTree::CExtents::SetToZeros

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 57 · prototype

```
void SpeedTree::CExtents::SetToZeros(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937681"></a>

## SpeedTree::CExtents::Order

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 58 · prototype

```
void SpeedTree::CExtents::Order(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937682"></a>

## SpeedTree::CExtents::Valid

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 59 · prototype

```
bool SpeedTree::CExtents::Valid(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937683"></a>

## SpeedTree::CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 61 · prototype

```
void SpeedTree::CExtents::ExpandAround(const st_float32 afPoint[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937684"></a>

## SpeedTree::CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 62 · prototype

```
void SpeedTree::CExtents::ExpandAround(const Vec3 & vPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937685"></a>

## SpeedTree::CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 63 · prototype

```
void SpeedTree::CExtents::ExpandAround(const Vec3 & vPoint,st_float32 fRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937686"></a>

## SpeedTree::CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 64 · prototype

```
void SpeedTree::CExtents::ExpandAround(const CExtents & cOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937687"></a>

## SpeedTree::CExtents::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 65 · prototype

```
void SpeedTree::CExtents::Scale(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937688"></a>

## SpeedTree::CExtents::Translate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 66 · prototype

```
void SpeedTree::CExtents::Translate(const Vec3 & vTranslation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937689"></a>

## SpeedTree::CExtents::Orient

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 67 · prototype

```
void SpeedTree::CExtents::Orient(const Vec3 & vUp,const Vec3 & vRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937690"></a>

## SpeedTree::CExtents::Rotate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 68 · prototype

```
void SpeedTree::CExtents::Rotate(st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937691"></a>

## SpeedTree::CExtents::ComputeRadiusFromCenter3D

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 70 · prototype

```
st_float32 SpeedTree::CExtents::ComputeRadiusFromCenter3D(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937692"></a>

## SpeedTree::CExtents::ComputeRadiusSquaredFromCenter3D

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 71 · prototype

```
st_float32 SpeedTree::CExtents::ComputeRadiusSquaredFromCenter3D(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937693"></a>

## SpeedTree::CExtents::ComputeRadiusFromCenter2D

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 72 · prototype

```
st_float32 SpeedTree::CExtents::ComputeRadiusFromCenter2D(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937694"></a>

## SpeedTree::CExtents::Min

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 74 · prototype

```
const Vec3 & SpeedTree::CExtents::Min(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937695"></a>

## SpeedTree::CExtents::Max

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 75 · prototype

```
const Vec3 & SpeedTree::CExtents::Max(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937696"></a>

## SpeedTree::CExtents::Midpoint

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 76 · prototype

```
st_float32 SpeedTree::CExtents::Midpoint(st_uint32 uiAxis) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937697"></a>

## SpeedTree::CExtents::GetCenter

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 77 · prototype

```
Vec3 SpeedTree::CExtents::GetCenter(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937698"></a>

## SpeedTree::CExtents::GetDiagonal

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 78 · prototype

```
Vec3 SpeedTree::CExtents::GetDiagonal(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937699"></a>

## SpeedTree::CExtents::GetHeight

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 80 · prototype

```
st_float32 SpeedTree::CExtents::GetHeight(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937700"></a>

## SpeedTree::CExtents::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 82 · prototype

```
SpeedTree::CExtents::operator st_float32*(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937701"></a>

## SpeedTree::CExtents::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents.h, строка 83 · prototype

```
SpeedTree::CExtents::operator const st_float32*(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937702"></a>

## CExtents::CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 21 · function

```
ST_INLINE CExtents::CExtents()
```

Передаёт управление Reset с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Reset( )
```

<a id="sym-1937703"></a>

## CExtents::CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 30 · function

```
ST_INLINE CExtents::CExtents(const st_float32 afExtents[6])
```

Границы Ctags · строки 30–34

```
33 Пустое тело функции.
```

<a id="sym-1937704"></a>

## CExtents::CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 40 · function

```
ST_INLINE CExtents::CExtents(const Vec3 & cMin,const Vec3 & cMax)
```

Границы Ctags · строки 40–44

```
43 Пустое тело функции.
```

<a id="sym-1937705"></a>

## CExtents::~CExtents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 50 · function

```
ST_INLINE CExtents::~CExtents()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1937706"></a>

## CExtents::Reset

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 58 · function

```
ST_INLINE void CExtents::Reset(void)
```

AST · строки 58–62

```
60 Вызывает m_vMin.Set(FLT_MAX, FLT_MAX, FLT_MAX)
61 Вызывает m_vMax.Set(-FLT_MAX, -FLT_MAX, -FLT_MAX)
```

<a id="sym-1937707"></a>

## CExtents::SetToZeros

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 68 · function

```
ST_INLINE void CExtents::SetToZeros(void)
```

AST · строки 68–72

```
70 Вызывает m_vMin.Set(0.0f, 0.0f, 0.0f)
71 Вызывает m_vMax.Set(0.0f, 0.0f, 0.0f)
```

<a id="sym-1937708"></a>

## CExtents::Order

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 80 · function

```
ST_INLINE void CExtents::Order(void)
```

AST · строки 80–104

```
82 Объявляет — st_float32 fTmp;
84 Если (m_vMin.x > m_vMax.x)
86   Записывает в fTmp значение m_vMin.x
87   Записывает в m_vMin.x значение m_vMax.x
88   Записывает в m_vMax.x значение fTmp
91 Если (m_vMin.y > m_vMax.y)
93   Записывает в fTmp значение m_vMin.y
94   Записывает в m_vMin.y значение m_vMax.y
95   Записывает в m_vMax.y значение fTmp
98 Если (m_vMin.z > m_vMax.z)
100   Записывает в fTmp значение m_vMin.z
101   Записывает в m_vMin.z значение m_vMax.z
102   Записывает в m_vMax.z значение fTmp
```

<a id="sym-1937709"></a>

## CExtents::Valid

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 110 · function

```
ST_INLINE bool CExtents::Valid(void) const
```

AST · строки 110–118

```
112 Возвращает (m_vMin.x != FLT_MAX || m_vMin.y != FLT_MAX || m_vMin.z != FLT_MAX || m_vMax.x != -FLT_MAX || m_vMax.y != -FLT_MAX || m_vMax.z != -FLT_MAX)
```

<a id="sym-1937710"></a>

## CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 124 · function

```
ST_INLINE void CExtents::ExpandAround(const st_float32 afPoint[3])
```

AST · строки 124–133

```
126 Записывает в m_vMin.x значение (afPoint[0] < m_vMin.x) ? afPoint[0] : m_vMin.x
127 Записывает в m_vMin.y значение (afPoint[1] < m_vMin.y) ? afPoint[1] : m_vMin.y
128 Записывает в m_vMin.z значение (afPoint[2] < m_vMin.z) ? afPoint[2] : m_vMin.z
130 Записывает в m_vMax.x значение (afPoint[0] > m_vMax.x) ? afPoint[0] : m_vMax.x
131 Записывает в m_vMax.y значение (afPoint[1] > m_vMax.y) ? afPoint[1] : m_vMax.y
132 Записывает в m_vMax.z значение (afPoint[2] > m_vMax.z) ? afPoint[2] : m_vMax.z
```

<a id="sym-1937711"></a>

## CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 139 · function

```
ST_INLINE void CExtents::ExpandAround(const Vec3 & vPoint)
```

AST · строки 139–148

```
141 Записывает в m_vMin.x значение (vPoint.x < m_vMin.x) ? vPoint.x : m_vMin.x
142 Записывает в m_vMin.y значение (vPoint.y < m_vMin.y) ? vPoint.y : m_vMin.y
143 Записывает в m_vMin.z значение (vPoint.z < m_vMin.z) ? vPoint.z : m_vMin.z
145 Записывает в m_vMax.x значение (vPoint.x > m_vMax.x) ? vPoint.x : m_vMax.x
146 Записывает в m_vMax.y значение (vPoint.y > m_vMax.y) ? vPoint.y : m_vMax.y
147 Записывает в m_vMax.z значение (vPoint.z > m_vMax.z) ? vPoint.z : m_vMax.z
```

<a id="sym-1937712"></a>

## CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 154 · function

```
ST_INLINE void CExtents::ExpandAround(const Vec3 & vPoint,float fRadius)
```

AST · строки 154–166

```
156 Объявляет — Vec3 vPointMin(vPoint.x - fRadius, vPoint.y - fRadius, vPoint.z - fRadius);
157 Объявляет — Vec3 vPointMax(vPoint.x + fRadius, vPoint.y + fRadius, vPoint.z + fRadius);
159 Записывает в m_vMin[0] значение (vPointMin.x < m_vMin[0]) ? vPointMin.x : m_vMin[0]
160 Записывает в m_vMin[1] значение (vPointMin.y < m_vMin[1]) ? vPointMin.y : m_vMin[1]
161 Записывает в m_vMin[2] значение (vPointMin.z < m_vMin[2]) ? vPointMin.z : m_vMin[2]
163 Записывает в m_vMax[0] значение (vPointMax.x > m_vMax[0]) ? vPointMax.x : m_vMax[0]
164 Записывает в m_vMax[1] значение (vPointMax.y > m_vMax[1]) ? vPointMax.y : m_vMax[1]
165 Записывает в m_vMax[2] значение (vPointMax.z > m_vMax[2]) ? vPointMax.z : m_vMax[2]
```

<a id="sym-1937713"></a>

## CExtents::ExpandAround

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 172 · function

```
ST_INLINE void CExtents::ExpandAround(const CExtents & cOther)
```

AST · строки 172–181

```
174 Записывает в m_vMin[0] значение (cOther.m_vMin[0] < m_vMin[0]) ? cOther.m_vMin[0] : m_vMin[0]
175 Записывает в m_vMin[1] значение (cOther.m_vMin[1] < m_vMin[1]) ? cOther.m_vMin[1] : m_vMin[1]
176 Записывает в m_vMin[2] значение (cOther.m_vMin[2] < m_vMin[2]) ? cOther.m_vMin[2] : m_vMin[2]
178 Записывает в m_vMax[0] значение (cOther.m_vMax[0] > m_vMax[0]) ? cOther.m_vMax[0] : m_vMax[0]
179 Записывает в m_vMax[1] значение (cOther.m_vMax[1] > m_vMax[1]) ? cOther.m_vMax[1] : m_vMax[1]
180 Записывает в m_vMax[2] значение (cOther.m_vMax[2] > m_vMax[2]) ? cOther.m_vMax[2] : m_vMax[2]
```

<a id="sym-1937714"></a>

## CExtents::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 187 · function

```
ST_INLINE void CExtents::Scale(st_float32 fScalar)
```

AST · строки 187–191

```
189 Обновляет m_vMin операцией *= с fScalar
190 Обновляет m_vMax операцией *= с fScalar
```

<a id="sym-1937715"></a>

## CExtents::Translate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 197 · function

```
ST_INLINE void CExtents::Translate(const Vec3 & vTranslation)
```

AST · строки 197–201

```
199 Обновляет m_vMin операцией += с vTranslation
200 Обновляет m_vMax операцией += с vTranslation
```

<a id="sym-1937716"></a>

## CExtents::Orient

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 207 · function

```
ST_INLINE void CExtents::Orient(const Vec3 & vUp,const Vec3 & vRight)
```

AST · строки 207–235

```
210 Объявляет — Vec3 aVertices[8] = { Vec3(m_vMin.x, m_vMin.y, m_vMin.z), Vec3(m_vMax.x, m_vMin.y, m_vMin.z), Vec3(m_vMin.x, m_vMax.y, m_vMin.z), Vec3(m_vMax.x, m_vMax.y, m_vMin.z), Vec3(m_vMin.x, m_vMin.y, m_vMax.z), Vec3(m_vMax.x, m_vMin.y, m_vMax.z), Vec3(m_vMin.x, m_vMax.y, m_vMax.z), Vec3(m_vMax.x, m_vMax.y, m_vMax.z) };
223 Объявляет — Vec3 vOut = vUp.Cross(vRight).Normalize( );
224 Если (!CCoordSys::IsLeftHanded( ) && CCoordSys::IsYAxisUp( ))
225   Обновляет vOut операцией *= с -1.0f
228 Объявляет — Mat3x3 mOrient(vRight, vOut, vUp);
231 Вызывает m_vMin.Set(FLT_MAX, FLT_MAX, FLT_MAX)
232 Вызывает m_vMax.Set(-FLT_MAX, -FLT_MAX, -FLT_MAX)
233 Цикл — for (st_int32 i = 0; i < 8; ++i)
234   Вызывает ExpandAround(mOrient * aVertices[i])
```

<a id="sym-1937717"></a>

## CExtents::Rotate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 241 · function

```
ST_INLINE void CExtents::Rotate(st_float32 fRadians)
```

AST · строки 241–256

```
243 Объявляет — Mat3x3 mRot;
244 Вызывает CCoordSys::RotateUpAxis(mRot, fRadians)
246 Объявляет — Vec3 vCorner1 = mRot * m_vMin;
247 Объявляет — Vec3 vCorner2 = mRot * m_vMax;
248 Объявляет — Vec3 vCorner3 = mRot * Vec3(m_vMin.x, m_vMax.y, m_vMin.z);
249 Объявляет — Vec3 vCorner4 = mRot * Vec3(m_vMax.x, m_vMin.y, m_vMin.z);
251 Вызывает Reset( )
252 Вызывает ExpandAround(vCorner1)
253 Вызывает ExpandAround(vCorner2)
254 Вызывает ExpandAround(vCorner3)
255 Вызывает ExpandAround(vCorner4)
```

<a id="sym-1937718"></a>

## CExtents::ComputeRadiusFromCenter3D

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 262 · function

```
ST_INLINE st_float32 CExtents::ComputeRadiusFromCenter3D(void) const
```

AST · строки 262–265

```
264 Возвращает GetCenter( ).Distance(m_vMin)
```

<a id="sym-1937719"></a>

## CExtents::ComputeRadiusSquaredFromCenter3D

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 271 · function

```
ST_INLINE st_float32 CExtents::ComputeRadiusSquaredFromCenter3D(void) const
```

AST · строки 271–274

```
273 Возвращает GetCenter( ).DistanceSquared(m_vMin)
```

<a id="sym-1937720"></a>

## CExtents::ComputeRadiusFromCenter2D

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 280 · function

```
ST_INLINE st_float32 CExtents::ComputeRadiusFromCenter2D(void) const
```

AST · строки 280–288

```
282 Объявляет — Vec3 vCenter2D = CCoordSys::ConvertToStd(GetCenter( ));
283 Записывает в vCenter2D.z значение 0.0f
284 Объявляет — Vec3 vMin2D = CCoordSys::ConvertToStd(Min( ));
285 Записывает в vMin2D.z значение 0.0f
287 Возвращает vCenter2D.Distance(vMin2D)
```

<a id="sym-1937721"></a>

## CExtents::Min

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 294 · function

```
ST_INLINE const Vec3 & CExtents::Min(void) const
```

Границы Ctags · строки 294–297

```
296 Возвращает m_vMin
```

<a id="sym-1937722"></a>

## CExtents::Max

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 303 · function

```
ST_INLINE const Vec3 & CExtents::Max(void) const
```

Границы Ctags · строки 303–306

```
305 Возвращает m_vMax
```

<a id="sym-1937723"></a>

## CExtents::Midpoint

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 312 · function

```
ST_INLINE st_float32 CExtents::Midpoint(st_uint32 uiAxis) const
```

AST · строки 312–317

```
314 Вызывает assert(uiAxis < 3)
316 Возвращает 0.5f * (m_vMin[uiAxis] + m_vMax[uiAxis])
```

<a id="sym-1937724"></a>

## CExtents::GetCenter

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 323 · function

```
ST_INLINE Vec3 CExtents::GetCenter(void) const
```

AST · строки 323–326

```
325 Возвращает (m_vMin + m_vMax) * 0.5f
```

<a id="sym-1937725"></a>

## CExtents::GetDiagonal

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 332 · function

```
ST_INLINE Vec3 CExtents::GetDiagonal(void) const
```

AST · строки 332–335

```
334 Возвращает m_vMax - GetCenter( )
```

<a id="sym-1937726"></a>

## CExtents::GetHeight

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 341 · function

```
ST_INLINE st_float32 CExtents::GetHeight(void) const
```

Возвращает результат CCoordSys::UpComponent с аргументами m_vMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает CCoordSys::UpComponent(m_vMax)
```

<a id="sym-1937727"></a>

## CExtents::operator float*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 350 · function

```
ST_INLINE CExtents::operator float*(void)
```

AST · строки 350–353

```
352 Возвращает &(m_vMin.x)
```

<a id="sym-1937728"></a>

## CExtents::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Extents_inl.h, строка 359 · function

```
ST_INLINE CExtents::operator const st_float32*(void) const
```

Границы Ctags · строки 359–362

```
361 Возвращает &(m_vMin.x)
```

<a id="sym-1937729"></a>

## SpeedTree::CFileSystem::~CFileSystem

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 62 · function

```
SpeedTree::CFileSystem::~CFileSystem()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1937730"></a>

## SpeedTree::CFileSystem::FileExists

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 64 · prototype

```
st_bool SpeedTree::CFileSystem::FileExists(const st_char * pFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937731"></a>

## SpeedTree::CFileSystem::FileSize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 65 · prototype

```
size_t SpeedTree::CFileSystem::FileSize(const st_char * pFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937732"></a>

## SpeedTree::CFileSystem::LoadFile

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 66 · prototype

```
st_byte * SpeedTree::CFileSystem::LoadFile(const st_char * pFilename,ETermHint eTermHint=SHORT_TERM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937733"></a>

## SpeedTree::CFileSystem::Release

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 67 · prototype

```
void SpeedTree::CFileSystem::Release(st_byte * pBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937734"></a>

## SpeedTree::CFileSystem::CleanPlatformFilename

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 69 · prototype

```
CFixedString SpeedTree::CFileSystem::CleanPlatformFilename(const st_char * pFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937735"></a>

## SpeedTree::CFileSystem::CleanPlatformFilename

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 70 · function

```
CFixedString SpeedTree::CFileSystem::CleanPlatformFilename(const CFixedString & strFilename)
```

AST · строки 70–70

```
70 Возвращает CleanPlatformFilename(strFilename.c_str( ))
```

<a id="sym-1937736"></a>

## SpeedTree::CFileSystem::CompareFileTimes

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FileSystem.h, строка 72 · prototype

```
ETimeCompare SpeedTree::CFileSystem::CompareFileTimes(const st_char * pFilenameOne,const st_char * pFilenameTwo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937737"></a>

## SpeedTree::CFixedNumber::CFixedNumber

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 39 · prototype

```
SpeedTree::CFixedNumber::CFixedNumber()
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается CFixedNumber( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937738"></a>

## SpeedTree::CFixedNumber::CFixedNumber

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 40 · prototype

```
SpeedTree::CFixedNumber::CFixedNumber(const CFixedNumber & cOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937739"></a>

## SpeedTree::CFixedNumber::CFixedNumber

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 41 · prototype

```
SpeedTree::CFixedNumber::CFixedNumber(st_float32 fValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937740"></a>

## SpeedTree::CFixedNumber::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 43 · prototype

```
CFixedNumber & SpeedTree::CFixedNumber::operator =(const CFixedNumber & cOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937741"></a>

## SpeedTree::CFixedNumber::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 44 · prototype

```
CFixedNumber & SpeedTree::CFixedNumber::operator =(float fValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937742"></a>

## SpeedTree::CFixedNumber::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 46 · prototype

```
bool SpeedTree::CFixedNumber::operator <(const CFixedNumber & cOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937743"></a>

## SpeedTree::CFixedNumber::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 47 · prototype

```
bool SpeedTree::CFixedNumber::operator ==(const CFixedNumber & cOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937744"></a>

## SpeedTree::CFixedNumber::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 48 · prototype

```
bool SpeedTree::CFixedNumber::operator !=(const CFixedNumber & cOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937745"></a>

## SpeedTree::CFixedNumber::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 49 · prototype

```
CFixedNumber SpeedTree::CFixedNumber::operator +(const CFixedNumber & cOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937746"></a>

## SpeedTree::CFixedNumber::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 50 · prototype

```
CFixedNumber SpeedTree::CFixedNumber::operator -(const CFixedNumber & cOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937747"></a>

## SpeedTree::CFixedNumber::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 51 · prototype

```
CFixedNumber SpeedTree::CFixedNumber::operator -(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937748"></a>

## SpeedTree::CFixedNumber::ToFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 53 · prototype

```
st_float32 SpeedTree::CFixedNumber::ToFloat(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937749"></a>

## SpeedTree::CFixedNumber::SetBitsUsedForFraction

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 56 · prototype

```
void SpeedTree::CFixedNumber::SetBitsUsedForFraction(st_uint32 uiDigits)
```

Комментарий исходника

```
call this function once before using CFixedNumber and never change it afterwards (default = 8)
```

<a id="sym-1937750"></a>

## SpeedTree::CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 73 · prototype

```
SpeedTree::CFixedVec3::CFixedVec3()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается CFixedVec3( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937751"></a>

## SpeedTree::CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 74 · prototype

```
SpeedTree::CFixedVec3::CFixedVec3(st_float32 _x,st_float32 _y,st_float32 _z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937752"></a>

## SpeedTree::CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 75 · prototype

```
SpeedTree::CFixedVec3::CFixedVec3(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937753"></a>

## SpeedTree::CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 76 · prototype

```
SpeedTree::CFixedVec3::CFixedVec3(const st_float32 afPos[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937754"></a>

## SpeedTree::CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 77 · prototype

```
SpeedTree::CFixedVec3::CFixedVec3(CFixedNumber _x,CFixedNumber _y,CFixedNumber _z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937755"></a>

## SpeedTree::CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 78 · prototype

```
SpeedTree::CFixedVec3::CFixedVec3(CFixedNumber _x,CFixedNumber _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937756"></a>

## SpeedTree::CFixedVec3::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 81 · prototype

```
CFixedNumber & SpeedTree::CFixedVec3::operator [](int nIndex)
```

Комментарий исходника

```
operators
```

<a id="sym-1937757"></a>

## SpeedTree::CFixedVec3::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 82 · prototype

```
bool SpeedTree::CFixedVec3::operator <(const CFixedVec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937758"></a>

## SpeedTree::CFixedVec3::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 83 · prototype

```
bool SpeedTree::CFixedVec3::operator ==(const CFixedVec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937759"></a>

## SpeedTree::CFixedVec3::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 84 · prototype

```
bool SpeedTree::CFixedVec3::operator !=(const CFixedVec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937760"></a>

## SpeedTree::CFixedVec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 85 · prototype

```
CFixedVec3 SpeedTree::CFixedVec3::operator -(const CFixedVec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937761"></a>

## SpeedTree::CFixedVec3::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 86 · prototype

```
CFixedVec3 SpeedTree::CFixedVec3::operator +(const CFixedVec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937762"></a>

## SpeedTree::CFixedVec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 87 · prototype

```
CFixedVec3 SpeedTree::CFixedVec3::operator -(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937763"></a>

## SpeedTree::CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 90 · prototype

```
void SpeedTree::CFixedVec3::Set(st_float32 _x,st_float32 _y,st_float32 _z)
```

Комментарий исходника

```
utility
```

<a id="sym-1937764"></a>

## SpeedTree::CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 91 · prototype

```
void SpeedTree::CFixedVec3::Set(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937765"></a>

## SpeedTree::CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 92 · prototype

```
void SpeedTree::CFixedVec3::Set(const st_float32 afPos[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1937766"></a>

## SpeedTree::CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 93 · prototype

```
void SpeedTree::CFixedVec3::Set(CFixedNumber _x,CFixedNumber _y,CFixedNumber _z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937767"></a>

## SpeedTree::CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 94 · prototype

```
void SpeedTree::CFixedVec3::Set(CFixedNumber _x,CFixedNumber _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937768"></a>

## SpeedTree::CFixedVec3::ToVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed.h, строка 97 · prototype

```
Vec3 SpeedTree::CFixedVec3::ToVec3(void)
```

Комментарий исходника

```
conversion
```

<a id="sym-1937769"></a>

## SpeedTree::CFixedArray::CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 55 · prototype

```
SpeedTree::CFixedArray::CFixedArray(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937770"></a>

## SpeedTree::CFixedArray::CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 56 · prototype

```
SpeedTree::CFixedArray::CFixedArray(size_t uiSize,const T & tDefault=T ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1937771"></a>

## SpeedTree::CFixedArray::CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 57 · prototype

```
SpeedTree::CFixedArray::CFixedArray(const CFixedArray & cCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937772"></a>

## SpeedTree::CFixedArray::~CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 58 · prototype

```
SpeedTree::CFixedArray::~CFixedArray(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937773"></a>

## SpeedTree::CFixedArray::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 61 · prototype

```
void SpeedTree::CFixedArray::clear(void)
```

Комментарий исходника

```
standard functions
```

<a id="sym-1937774"></a>

## SpeedTree::CFixedArray::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 62 · prototype

```
bool SpeedTree::CFixedArray::empty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937775"></a>

## SpeedTree::CFixedArray::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 63 · prototype

```
size_t SpeedTree::CFixedArray::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937776"></a>

## SpeedTree::CFixedArray::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 64 · prototype

```
size_t SpeedTree::CFixedArray::capacity(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937777"></a>

## SpeedTree::CFixedArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 65 · prototype

```
bool SpeedTree::CFixedArray::resize(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937778"></a>

## SpeedTree::CFixedArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 66 · prototype

```
bool SpeedTree::CFixedArray::resize(size_t uiSize,const T & tDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937779"></a>

## SpeedTree::CFixedArray::reserve

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 67 · prototype

```
bool SpeedTree::CFixedArray::reserve(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937780"></a>

## SpeedTree::CFixedArray::push_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 68 · prototype

```
bool SpeedTree::CFixedArray::push_back(const T & tNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937781"></a>

## SpeedTree::CFixedArray::pop_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 69 · prototype

```
void SpeedTree::CFixedArray::pop_back(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937782"></a>

## SpeedTree::CFixedArray::erase_all

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 70 · prototype

```
void SpeedTree::CFixedArray::erase_all(const T & tErase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937783"></a>

## SpeedTree::CFixedArray::front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 71 · prototype

```
T & SpeedTree::CFixedArray::front(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937784"></a>

## SpeedTree::CFixedArray::back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 72 · prototype

```
T & SpeedTree::CFixedArray::back(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937785"></a>

## SpeedTree::CFixedArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 73 · prototype

```
T & SpeedTree::CFixedArray::at(size_t uiIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937786"></a>

## SpeedTree::CFixedArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 74 · prototype

```
const T & SpeedTree::CFixedArray::at(size_t uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937787"></a>

## SpeedTree::CFixedArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 75 · prototype

```
T & SpeedTree::CFixedArray::operator [] (size_t uiIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937788"></a>

## SpeedTree::CFixedArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 76 · prototype

```
const T & SpeedTree::CFixedArray::operator [] (size_t uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937789"></a>

## SpeedTree::CFixedArray::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 77 · prototype

```
CFixedArray & SpeedTree::CFixedArray::operator =(const CFixedArray & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937790"></a>

## SpeedTree::CFixedArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 81 · prototype

```
void SpeedTree::CFixedArray::sort(const CompareFunctor & Compare,bool bMemorySwap=false)
```

Комментарий исходника

```
sorting
```

<a id="sym-1937791"></a>

## SpeedTree::CFixedArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 82 · prototype

```
void SpeedTree::CFixedArray::sort(bool bMemorySwap=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937792"></a>

## SpeedTree::CFixedArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 87 · prototype

```
iterator SpeedTree::CFixedArray::begin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937793"></a>

## SpeedTree::CFixedArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 88 · prototype

```
iterator SpeedTree::CFixedArray::end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937794"></a>

## SpeedTree::CFixedArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 89 · prototype

```
const_iterator SpeedTree::CFixedArray::begin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937795"></a>

## SpeedTree::CFixedArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 90 · prototype

```
const_iterator SpeedTree::CFixedArray::end(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937796"></a>

## SpeedTree::CFixedArray::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 91 · prototype

```
iterator SpeedTree::CFixedArray::erase(iterator iterWhere)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937797"></a>

## SpeedTree::CFixedArray::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 92 · prototype

```
iterator SpeedTree::CFixedArray::insert(iterator iterWhere,const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937798"></a>

## SpeedTree::CFixedArray::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 95 · prototype

```
iterator SpeedTree::CFixedArray::lower(const T & tData)
```

Комментарий исходника

```
these only work correctly on a sorted array
```

<a id="sym-1937799"></a>

## SpeedTree::CFixedArray::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 96 · prototype

```
iterator SpeedTree::CFixedArray::higher(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937800"></a>

## SpeedTree::CFixedArray::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 97 · prototype

```
void SpeedTree::CFixedArray::lower_and_higher(const T & tData,iterator & iterLower,iterator & iterHigher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937801"></a>

## SpeedTree::CFixedArray::insert_sorted

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 98 · prototype

```
iterator SpeedTree::CFixedArray::insert_sorted(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937802"></a>

## SpeedTree::CFixedArray::insert_sorted_unique

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray.h, строка 99 · prototype

```
iterator SpeedTree::CFixedArray::insert_sorted_unique(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937803"></a>

## CFixedArray::CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 30 · function

```
ST_INLINE CFixedArray::CFixedArray(void)
```

Границы Ctags · строки 30–33

```
32 Пустое тело функции.
```

<a id="sym-1937804"></a>

## CFixedArray::CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 40 · function

```
ST_INLINE CFixedArray::CFixedArray(size_t uiSize,const T & tDefault)
```

Границы Ctags · строки 40–45

```
43 Вызывает assert(uiSize < uiDataSize)
44 Вызывает resize(uiSize, tDefault)
```

<a id="sym-1937805"></a>

## CFixedArray::CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 52 · function

```
ST_INLINE CFixedArray::CFixedArray(const CFixedArray<T,uiDataSize> & cCopy)
```

Границы Ctags · строки 52–56

```
55 Записывает в *this значение cCopy
```

<a id="sym-1937806"></a>

## CFixedArray::~CFixedArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 63 · function

```
ST_INLINE CFixedArray::~CFixedArray(void)
```

Передаёт управление clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает clear( )
```

<a id="sym-1937807"></a>

## CFixedArray::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 73 · function

```
ST_INLINE void CFixedArray::clear(void)
```

Выполняет присваивание m_uiSize из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в m_uiSize значение 0
```

<a id="sym-1937808"></a>

## CFixedArray::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 83 · function

```
ST_INLINE bool CFixedArray::empty(void) const
```

Возвращает результат применения оператора ! к m_uiSize.

AST · строки 83–86

```
85 Возвращает !m_uiSize
```

<a id="sym-1937809"></a>

## CFixedArray::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 93 · function

```
ST_INLINE size_t CFixedArray::size(void) const
```

AST · строки 93–96

```
95 Возвращает m_uiSize
```

<a id="sym-1937810"></a>

## CFixedArray::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 103 · function

```
ST_INLINE size_t CFixedArray::capacity(void) const
```

AST · строки 103–106

```
105 Возвращает uiDataSize
```

<a id="sym-1937811"></a>

## CFixedArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 113 · function

```
ST_INLINE bool CFixedArray::resize(size_t uiSize)
```

AST · строки 113–123

```
115 Если (reserve(uiSize))
117   Записывает в m_uiSize значение uiSize
118   Возвращает true
121 Записывает в m_uiSize значение uiDataSize
122 Возвращает false
```

<a id="sym-1937812"></a>

## CFixedArray::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 130 · function

```
ST_INLINE bool CFixedArray::resize(size_t uiSize,const T & tDefault)
```

AST · строки 130–145

```
132 Объявляет — bool bReturn = false;
133 Объявляет — size_t uiEnd = uiDataSize;
134 Если (reserve(uiSize))
136   Записывает в uiEnd значение uiSize
137   Записывает в bReturn значение true
140 Цикл — for (size_t i = m_uiSize; i < uiEnd; ++i)
141   Записывает в m_aData[i] значение tDefault
142 Записывает в m_uiSize значение uiEnd
144 Возвращает bReturn
```

<a id="sym-1937813"></a>

## CFixedArray::reserve

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 152 · function

```
ST_INLINE bool CFixedArray::reserve(size_t uiSize)
```

AST · строки 152–155

```
154 Возвращает (uiSize <= uiDataSize)
```

<a id="sym-1937814"></a>

## CFixedArray::push_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 162 · function

```
ST_INLINE bool CFixedArray::push_back(const T & tNew)
```

AST · строки 162–171

```
164 Если (m_uiSize < uiDataSize)
166   Записывает в m_aData[m_uiSize++] значение tNew
167   Возвращает true
170 Возвращает false
```

<a id="sym-1937815"></a>

## CFixedArray::pop_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 178 · function

```
ST_INLINE void CFixedArray::pop_back(void)
```

AST · строки 178–182

```
180 Если (m_uiSize > 0)
181   Операция — --m_uiSize
```

<a id="sym-1937816"></a>

## CFixedArray::erase_all

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 189 · function

```
ST_INLINE void CFixedArray::erase_all(const T & tErase)
```

AST · строки 189–200

```
191 Если (m_uiSize > 0)
193   Объявляет — iterator iterTest = m_aData + m_uiSize;
194   Цикл с условием — while (--iterTest >= m_aData)
196     Если (*iterTest == tErase)
197       Вызывает erase(iterTest)
```

<a id="sym-1937817"></a>

## CFixedArray::front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 207 · function

```
ST_INLINE T & CFixedArray::front(void)
```

Возвращает результат индексирования m_aData значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_aData.

Границы Ctags · строки 207–210

```
209 Возвращает m_aData[0]
```

<a id="sym-1937818"></a>

## CFixedArray::back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 217 · function

```
ST_INLINE T & CFixedArray::back(void)
```

Границы Ctags · строки 217–220

```
219 Возвращает m_aData[m_uiSize - 1]
```

<a id="sym-1937819"></a>

## CFixedArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 227 · function

```
ST_INLINE T & CFixedArray::operator [] (size_t uiIndex)
```

Границы Ctags · строки 227–232

```
229 Вызывает assert(uiIndex < m_uiSize)
231 Возвращает m_aData[uiIndex]
```

<a id="sym-1937820"></a>

## CFixedArray::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 239 · function

```
ST_INLINE const T & CFixedArray::operator [] (size_t uiIndex) const
```

Границы Ctags · строки 239–244

```
241 Вызывает assert(uiIndex < m_uiSize)
243 Возвращает m_aData[uiIndex]
```

<a id="sym-1937821"></a>

## CFixedArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 251 · function

```
ST_INLINE T & CFixedArray::at(size_t uiIndex)
```

Границы Ctags · строки 251–256

```
253 Вызывает assert(uiIndex < m_uiSize)
255 Возвращает m_aData[uiIndex]
```

<a id="sym-1937822"></a>

## CFixedArray::at

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 263 · function

```
ST_INLINE const T & CFixedArray::at(size_t uiIndex) const
```

Границы Ctags · строки 263–268

```
265 Вызывает assert(uiIndex < m_uiSize)
267 Возвращает m_aData[uiIndex]
```

<a id="sym-1937823"></a>

## CFixedArray::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 275 · function

```
ST_INLINE CFixedArray<T,uiDataSize> & CFixedArray::operator =(const CFixedArray<T,uiDataSize> & cRight)
```

Границы Ctags · строки 275–287

```
277 Записывает в m_uiSize значение cRight.m_uiSize
278 Если (cRight.m_uiSize > 0)
280   Объявляет — T* pNew = m_aData;
281   Объявляет — const T* pOld = cRight.m_aData;
282   Цикл — for (size_t i = 0; i < size_t(m_uiSize); ++pNew, ++pOld, ++i)
283     Записывает в *pNew значение *pOld
286 Возвращает *this
```

<a id="sym-1937824"></a>

## CFixedArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 294 · function

```
ST_INLINE T * CFixedArray::begin(void)
```

AST · строки 294–297

```
296 Возвращает m_aData
```

<a id="sym-1937825"></a>

## CFixedArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 304 · function

```
ST_INLINE T * CFixedArray::end(void)
```

AST · строки 304–307

```
306 Возвращает (m_aData + m_uiSize)
```

<a id="sym-1937826"></a>

## CFixedArray::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 314 · function

```
ST_INLINE T const * CFixedArray::begin(void) const
```

AST · строки 314–317

```
316 Возвращает m_aData
```

<a id="sym-1937827"></a>

## CFixedArray::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 324 · function

```
ST_INLINE T const * CFixedArray::end(void) const
```

AST · строки 324–327

```
326 Возвращает (m_aData + m_uiSize)
```

<a id="sym-1937828"></a>

## CFixedArray::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 334 · function

```
ST_INLINE typename CFixedArray<T,uiDataSize>::iterator CFixedArray::erase(iterator iterWhere)
```

AST · строки 334–358

```
336 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
338   Вызывает assert(iterWhere >= m_aData)
339   Вызывает assert(iterWhere < m_aData + m_uiSize)
342 Если (iterWhere == m_aData + m_uiSize - 1)
345   Операция — --m_uiSize
347 Иначе
350   Объявляет — char achTemp[sizeof(T)];
351   Вызывает memmove(achTemp, iterWhere, sizeof(T))
352   Вызывает memmove(iterWhere, iterWhere + 1, (m_uiSize - (iterWhere - m_aData) - 1) * sizeof(T))
353   Операция — --m_uiSize
354   Вызывает memmove(m_aData + m_uiSize, achTemp, sizeof(T))
357 Возвращает iterWhere
```

<a id="sym-1937829"></a>

## CFixedArray::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 365 · function

```
ST_INLINE typename CFixedArray<T,uiDataSize>::iterator CFixedArray::insert(iterator iterWhere,const T & tData)
```

AST · строки 365–395

```
367 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
369   Вызывает assert((m_aData != NULL && iterWhere != NULL) || (m_aData == NULL && iterWhere == NULL))
370   Если (m_aData != NULL)
372     Вызывает assert(iterWhere >= m_aData)
373     Вызывает assert(iterWhere < m_aData + m_uiSize + 1)
378 Объявляет — size_t uiIndex = iterWhere - m_aData;
381 Если (push_back(tData))
383   Если (m_uiSize > 1)
386     Объявляет — char achTemp[sizeof(T)];
387     Вызывает memmove(achTemp, m_aData + m_uiSize - 1, sizeof(T))
388     Вызывает memmove(m_aData + uiIndex + 1, m_aData + uiIndex, (m_uiSize - uiIndex - 1) * sizeof(T))
389     Вызывает memmove(m_aData + uiIndex, achTemp, sizeof(T))
391   Возвращает (m_aData + uiIndex)
394 Возвращает NULL
```

<a id="sym-1937830"></a>

## CFixedArray::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 402 · function

```
ST_INLINE typename CFixedArray<T,uiDataSize>::iterator CFixedArray::lower(const T & tData)
```

AST · строки 402–422

```
404 Если (m_uiSize == 0 || tData < m_aData[0])
405   Возвращает m_aData + m_uiSize
407 Объявляет — size_t uiWidth = m_uiSize / 2;
408 Объявляет — iterator iterStart = m_aData;
409 Объявляет — iterator iterEnd = m_aData + m_uiSize;
411 Цикл с условием — while (uiWidth > 0)
413   Объявляет — iterator iterMiddle = iterStart + uiWidth;
414   Если (tData < *iterMiddle)
415     Записывает в iterEnd значение iterMiddle
416   Иначе
417     Записывает в iterStart значение iterMiddle
418   Записывает в uiWidth значение (iterEnd - iterStart) / 2
421 Возвращает iterStart
```

<a id="sym-1937831"></a>

## CFixedArray::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 429 · function

```
ST_INLINE typename CFixedArray<T,uiDataSize>::iterator CFixedArray::higher(const T & tData)
```

AST · строки 429–440

```
431 Объявляет — iterator iterBound = lower(tData);
432 Если (iterBound == end( ))
434   Если (m_uiSize > 0 && tData < *m_aData)
435     Записывает в iterBound значение m_aData
437 Иначе
437   Если (*iterBound < tData)
438     Операция — iterBound++
439 Возвращает iterBound
```

<a id="sym-1937832"></a>

## CFixedArray::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 447 · function

```
void CFixedArray::lower_and_higher(const T & tData,iterator & iterLower,iterator & iterHigher)
```

AST · строки 447–458

```
449 Записывает в iterLower значение lower(tData)
450 Записывает в iterHigher значение iterLower
451 Если (iterHigher == end( ))
453   Если (m_uiSize > 0 && tData < *m_aData)
454     Записывает в iterHigher значение m_aData
456 Иначе
456   Если (*iterHigher < tData)
457     Операция — iterHigher++
```

<a id="sym-1937833"></a>

## CFixedArray::insert_sorted

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 465 · function

```
ST_INLINE typename CFixedArray<T,uiDataSize>::iterator CFixedArray::insert_sorted(const T & tData)
```

AST · строки 465–468

```
467 Возвращает insert(higher(tData), tData)
```

<a id="sym-1937834"></a>

## CFixedArray::insert_sorted_unique

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 475 · function

```
ST_INLINE typename CFixedArray<T,uiDataSize>::iterator CFixedArray::insert_sorted_unique(const T & tData)
```

AST · строки 475–484

```
477 Объявляет — iterator iterLower;
478 Объявляет — iterator iterHigher;
479 Вызывает lower_and_higher(tData, iterLower, iterHigher)
481 Если (iterLower == end( ) || iterLower != iterHigher)
482   Возвращает insert(iterHigher, tData)
483 Возвращает iterLower
```

<a id="sym-1937835"></a>

## CFixedArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 492 · function

```
ST_INLINE void CFixedArray::sort(const CompareFunctor & Compare,bool bMemorySwap)
```

AST · строки 492–507

```
494 Если (m_uiSize < 2)
495   Завершает вызов без значения
497 Если (bMemorySwap)
499   Объявляет — char achTemp[sizeof(T)];
500   Вызывает ArrayQuickSort(m_aData, m_aData + m_uiSize - 1, Compare, CArrayPointerMemorySwap( ), CArrayPointerMemoryCopy( ), (T*)achTemp)
502 Иначе
504   Объявляет — T tTemp;
505   Вызывает ArrayQuickSort(m_aData, m_aData + m_uiSize - 1, Compare, CArrayPointerSwap( ), CArrayPointerCopy( ), &tTemp)
```

<a id="sym-1937836"></a>

## CFixedArray::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedArray_inl.h, строка 514 · function

```
ST_INLINE void CFixedArray::sort(bool bMemorySwap)
```

AST · строки 514–530

```
516 Если (m_uiSize < 2)
517   Завершает вызов без значения
520 Если (bMemorySwap)
522   Объявляет — char achTemp[sizeof(T)];
523   Вызывает ArrayQuickSort(m_aData, m_aData + m_uiSize - 1, CDefaultArraySort( ), CArrayPointerMemorySwap( ), CArrayPointerMemoryCopy( ), (T*)achTemp)
525 Иначе
527   Объявляет — T tTemp;
528   Вызывает ArrayQuickSort(m_aData, m_aData + m_uiSize - 1, CDefaultArraySort( ), CArrayPointerSwap( ), CArrayPointerCopy( ), &tTemp)
```

<a id="sym-1937837"></a>

## SpeedTree::CBasicFixedString::CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 63 · prototype

```
SpeedTree::CBasicFixedString::CBasicFixedString(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937838"></a>

## SpeedTree::CBasicFixedString::CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 64 · prototype

```
SpeedTree::CBasicFixedString::CBasicFixedString(const CBasicFixedString & cCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937839"></a>

## SpeedTree::CBasicFixedString::CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 65 · prototype

```
SpeedTree::CBasicFixedString::CBasicFixedString(const char * pchData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937840"></a>

## SpeedTree::CBasicFixedString::~CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 66 · prototype

```
SpeedTree::CBasicFixedString::~CBasicFixedString(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937841"></a>

## SpeedTree::CBasicFixedString::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 69 · prototype

```
void SpeedTree::CBasicFixedString::clear(void)
```

Комментарий исходника

```
typical functions
```

<a id="sym-1937842"></a>

## SpeedTree::CBasicFixedString::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 70 · prototype

```
bool SpeedTree::CBasicFixedString::empty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937843"></a>

## SpeedTree::CBasicFixedString::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 71 · prototype

```
bool SpeedTree::CBasicFixedString::resize(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937844"></a>

## SpeedTree::CBasicFixedString::c_str

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 72 · prototype

```
const char * SpeedTree::CBasicFixedString::c_str(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937845"></a>

## SpeedTree::CBasicFixedString::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 73 · prototype

```
size_t SpeedTree::CBasicFixedString::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937846"></a>

## SpeedTree::CBasicFixedString::length

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 74 · prototype

```
size_t SpeedTree::CBasicFixedString::length(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937847"></a>

## SpeedTree::CBasicFixedString::substr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 75 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::substr(size_t uiStart,size_t uiCount=npos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937848"></a>

## SpeedTree::CBasicFixedString::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 76 · prototype

```
size_t SpeedTree::CBasicFixedString::find(char chFind,size_t uiStart=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937849"></a>

## SpeedTree::CBasicFixedString::erase_all

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 77 · prototype

```
void SpeedTree::CBasicFixedString::erase_all(const char chErase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937850"></a>

## SpeedTree::CBasicFixedString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 80 · prototype

```
void SpeedTree::CBasicFixedString::operator +=(const char * pchData)
```

Комментарий исходника

```
operator overloads
```

<a id="sym-1937851"></a>

## SpeedTree::CBasicFixedString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 81 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::operator +(const char * pchData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937852"></a>

## SpeedTree::CBasicFixedString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 82 · prototype

```
void SpeedTree::CBasicFixedString::operator +=(const CBasicFixedString & strRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937853"></a>

## SpeedTree::CBasicFixedString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 83 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::operator +(const CBasicFixedString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937854"></a>

## SpeedTree::CBasicFixedString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 84 · prototype

```
void SpeedTree::CBasicFixedString::operator +=(const char & chRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937855"></a>

## SpeedTree::CBasicFixedString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 85 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::operator +(const char & chRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937856"></a>

## SpeedTree::CBasicFixedString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 86 · prototype

```
CBasicFixedString & SpeedTree::CBasicFixedString::operator =(const CBasicFixedString & strRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937857"></a>

## SpeedTree::CBasicFixedString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 87 · prototype

```
CBasicFixedString & SpeedTree::CBasicFixedString::operator =(const char * pchData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937858"></a>

## SpeedTree::CBasicFixedString::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 88 · prototype

```
bool SpeedTree::CBasicFixedString::operator ==(const CBasicFixedString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937859"></a>

## SpeedTree::CBasicFixedString::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 89 · prototype

```
bool SpeedTree::CBasicFixedString::operator !=(const CBasicFixedString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937860"></a>

## SpeedTree::CBasicFixedString::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 90 · prototype

```
bool SpeedTree::CBasicFixedString::operator <(const CBasicFixedString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937861"></a>

## SpeedTree::CBasicFixedString::operator >

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 91 · prototype

```
bool SpeedTree::CBasicFixedString::operator >(const CBasicFixedString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937862"></a>

## SpeedTree::CBasicFixedString::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 92 · prototype

```
char & SpeedTree::CBasicFixedString::operator [] (size_t uiIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937863"></a>

## SpeedTree::CBasicFixedString::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 93 · prototype

```
const char & SpeedTree::CBasicFixedString::operator [] (size_t uiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937864"></a>

## SpeedTree::CBasicFixedString::Format

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 96 · prototype

```
CBasicFixedString ST_CALL_CONV SpeedTree::CBasicFixedString::Format(const char * pchFormat,...)
```

Комментарий исходника

```
formatting
```

<a id="sym-1937865"></a>

## SpeedTree::CBasicFixedString::Extension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 97 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::Extension(char chExtensionChar='.') const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937866"></a>

## SpeedTree::CBasicFixedString::NoExtension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 98 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::NoExtension(char chExtensionChar='.') const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937867"></a>

## SpeedTree::CBasicFixedString::Path

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 99 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::Path(CBasicFixedString strDelimiters="/\\") const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937868"></a>

## SpeedTree::CBasicFixedString::NoPath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 100 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::NoPath(CBasicFixedString strDelimiters="/\\") const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937869"></a>

## SpeedTree::CBasicFixedString::MakePlatformCompliantPath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString.h, строка 101 · prototype

```
CBasicFixedString SpeedTree::CBasicFixedString::MakePlatformCompliantPath(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937870"></a>

## CBasicFixedString::CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 36 · function

```
CBasicFixedString::CBasicFixedString(void)
```

AST · строки 36–40

```
38 Вызывает assert(uiDataSize > 0)
39 Записывает в *this значение ""
```

<a id="sym-1937871"></a>

## CBasicFixedString::CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 47 · function

```
CBasicFixedString::CBasicFixedString(const CBasicFixedString & cCopy)
```

AST · строки 47–51

```
49 Вызывает assert(uiDataSize > 0)
50 Записывает в *this значение cCopy
```

<a id="sym-1937872"></a>

## CBasicFixedString::CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 58 · function

```
CBasicFixedString::CBasicFixedString(const char * pchData)
```

AST · строки 58–62

```
60 Вызывает assert(uiDataSize > 0)
61 Записывает в *this значение pchData
```

<a id="sym-1937873"></a>

## CBasicFixedString::~CBasicFixedString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 69 · function

```
CBasicFixedString::~CBasicFixedString(void)
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1937874"></a>

## CBasicFixedString::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 78 · function

```
void CBasicFixedString::clear(void)
```

AST · строки 78–82

```
80 Записывает в m_uiSize значение 0
81 Записывает в m_aData[0] значение 0
```

<a id="sym-1937875"></a>

## CBasicFixedString::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 89 · function

```
bool CBasicFixedString::empty(void) const
```

AST · строки 89–92

```
91 Возвращает (m_uiSize == 0)
```

<a id="sym-1937876"></a>

## CBasicFixedString::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 99 · function

```
bool CBasicFixedString::resize(size_t uiSize)
```

AST · строки 99–111

```
101 Если (uiSize < uiDataSize - 1)
103   Записывает в m_uiSize значение uiSize
104   Записывает в m_aData[m_uiSize] значение 0
105   Возвращает true
108 Записывает в m_uiSize значение uiDataSize - 1
109 Записывает в m_aData[m_uiSize] значение 0
110 Возвращает false
```

<a id="sym-1937877"></a>

## CBasicFixedString::c_str

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 118 · function

```
const char * CBasicFixedString::c_str(void) const
```

AST · строки 118–121

```
120 Возвращает m_aData
```

<a id="sym-1937878"></a>

## CBasicFixedString::length

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 128 · function

```
size_t CBasicFixedString::length(void) const
```

AST · строки 128–131

```
130 Возвращает m_uiSize
```

<a id="sym-1937879"></a>

## CBasicFixedString::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 138 · function

```
size_t CBasicFixedString::size(void) const
```

AST · строки 138–141

```
140 Возвращает m_uiSize
```

<a id="sym-1937880"></a>

## CBasicFixedString::substr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 148 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::substr(size_t uiStart,size_t uiCount)
```

AST · строки 148–163

```
150 Объявляет — CBasicFixedString strReturn;
152 Если (m_uiSize > 0 && uiStart < m_uiSize)
154   Если (uiCount == (size_t)-1)
155     Записывает в uiCount значение m_uiSize - uiStart
156   Иначе
156     Если (uiStart + uiCount > m_uiSize)
157       Записывает в uiCount значение m_uiSize - uiStart
158   Вызывает strReturn.resize(uiCount)
159   Вызывает memmove(strReturn.m_aData, m_aData + uiStart, uiCount * sizeof(char))
162 Возвращает strReturn
```

<a id="sym-1937881"></a>

## CBasicFixedString::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 170 · function

```
size_t CBasicFixedString::find(char chFind,size_t uiStart) const
```

AST · строки 170–183

```
172 Объявляет — size_t uiReturn = size_t(npos);
173 Цикл — for (size_t i = uiStart; i < m_uiSize; ++i)
175   Если (m_aData[i] == chFind)
177     Записывает в uiReturn значение i
178     Выходит из ближайшего цикла или switch — break;
182 Возвращает uiReturn
```

<a id="sym-1937882"></a>

## CBasicFixedString::erase_all

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 190 · function

```
void CBasicFixedString::erase_all(const char chErase)
```

AST · строки 190–203

```
192 Цикл — for (size_t i = 0; i < m_uiSize; )
194   Объявляет — size_t uiCheck = m_uiSize - i - 1;
195   Если (m_aData[uiCheck] == chErase)
197     Вызывает memmove(&(m_aData[uiCheck]), &(m_aData[uiCheck + 1]), (m_uiSize - uiCheck) * sizeof(char))
198     Операция — --m_uiSize
200   Иначе
201     Операция — ++i
```

<a id="sym-1937883"></a>

## CBasicFixedString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 210 · function

```
void CBasicFixedString::operator +=(const char * pchData)
```

AST · строки 210–222

```
212 Объявляет — size_t uiSize = 0;
213 Если (pchData != NULL)
214   Записывает в uiSize значение strlen(pchData)
215 Если (uiSize > 0)
217   Вызывает assert(m_uiSize + uiSize < uiDataSize - 1)
218   Вызывает memmove(&(m_aData[m_uiSize]), pchData, uiSize * sizeof(char))
219   Обновляет m_uiSize операцией += с uiSize
220   Записывает в m_aData[m_uiSize] значение 0
```

<a id="sym-1937884"></a>

## CBasicFixedString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 229 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::operator +(const char * pchData) const
```

AST · строки 229–235

```
231 Объявляет — CBasicFixedString strReturn(*this);
232 Обновляет strReturn операцией += с pchData
234 Возвращает strReturn
```

<a id="sym-1937885"></a>

## CBasicFixedString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 242 · function

```
void CBasicFixedString::operator +=(const CBasicFixedString & strRight)
```

AST · строки 242–251

```
244 Если (strRight.m_uiSize > 0)
246   Вызывает assert(m_uiSize + strRight.m_uiSize < uiDataSize - 1)
247   Вызывает memmove(&(m_aData[m_uiSize]), strRight.m_aData, strRight.m_uiSize * sizeof(char))
248   Обновляет m_uiSize операцией += с strRight.m_uiSize
249   Записывает в m_aData[m_uiSize] значение 0
```

<a id="sym-1937886"></a>

## CBasicFixedString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 258 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::operator +(const CBasicFixedString & strRight) const
```

AST · строки 258–264

```
260 Объявляет — CBasicFixedString strReturn(*this);
261 Обновляет strReturn операцией += с strRight
263 Возвращает strReturn
```

<a id="sym-1937887"></a>

## CBasicFixedString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 271 · function

```
void CBasicFixedString::operator +=(const char & chRight)
```

AST · строки 271–276

```
273 Вызывает assert(m_uiSize + 1 < uiDataSize - 1)
274 Записывает в m_aData[m_uiSize] значение chRight
275 Записывает в m_aData[++m_uiSize] значение 0
```

<a id="sym-1937888"></a>

## CBasicFixedString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 283 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::operator +(const char & chRight) const
```

AST · строки 283–289

```
285 Объявляет — CBasicFixedString strReturn(*this);
286 Обновляет strReturn операцией += с chRight
288 Возвращает strReturn
```

<a id="sym-1937889"></a>

## CBasicFixedString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 296 · function

```
CBasicFixedString<uiDataSize> & CBasicFixedString::operator =(const CBasicFixedString & strRight)
```

Границы Ctags · строки 296–304

```
298 Записывает в m_uiSize значение strRight.m_uiSize
299 Если (strRight.m_uiSize > 0)
300   Вызывает memmove(m_aData, strRight.m_aData, m_uiSize * sizeof(char))
301 Записывает в m_aData[m_uiSize] значение 0
303 Возвращает *this
```

<a id="sym-1937890"></a>

## CBasicFixedString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 311 · function

```
CBasicFixedString<uiDataSize> & CBasicFixedString::operator =(const char * pchData)
```

Границы Ctags · строки 311–329

```
313 Если (pchData == NULL)
315   Записывает в m_uiSize значение 0
316   Записывает в m_aData[0] значение 0
318 Иначе
320   Объявляет — size_t uiSize = strlen(pchData);
321   Вызывает assert(uiSize < uiDataSize - 1)
322   Если (uiSize > 0)
323     Вызывает memmove(m_aData, pchData, uiSize * sizeof(char))
324   Записывает в m_uiSize значение uiSize
325   Записывает в m_aData[m_uiSize] значение 0
328 Возвращает *this
```

<a id="sym-1937891"></a>

## CBasicFixedString::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 336 · function

```
bool CBasicFixedString::operator ==(const CBasicFixedString & strRight) const
```

AST · строки 336–345

```
338 Объявляет — char* pThis = (char*)m_aData;
339 Объявляет — char* pRight = (char*)strRight.m_aData;
340 Цикл — for ( ; *pThis == *pRight; ++pThis, ++pRight)
341   Если (*pThis == 0)
342     Возвращает true
344 Возвращает false
```

<a id="sym-1937892"></a>

## CBasicFixedString::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 352 · function

```
bool CBasicFixedString::operator !=(const CBasicFixedString & strRight) const
```

AST · строки 352–355

```
354 Возвращает !(*this == strRight)
```

<a id="sym-1937893"></a>

## CBasicFixedString::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 362 · function

```
bool CBasicFixedString::operator <(const CBasicFixedString & strRight) const
```

AST · строки 362–370

```
364 Объявляет — char* pThis = (char*)m_aData;
365 Объявляет — char* pRight = (char*)strRight.m_aData;
366 Цикл — for ( ; *pThis == *pRight; ++pThis, ++pRight)
367   Если (*pThis == 0)
368     Возвращает false
369 Возвращает *pThis < *pRight
```

<a id="sym-1937894"></a>

## CBasicFixedString::operator >

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 377 · function

```
bool CBasicFixedString::operator >(const CBasicFixedString & strRight) const
```

AST · строки 377–385

```
379 Объявляет — char* pThis = m_aData;
380 Объявляет — char* pRight = strRight.m_aData;
381 Цикл — for ( ; *pThis == *pRight; ++pThis, ++pRight)
382   Если (*pThis == 0)
383     Возвращает false
384 Возвращает *pThis > *pRight
```

<a id="sym-1937895"></a>

## CBasicFixedString::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 392 · function

```
char & CBasicFixedString::operator [] (size_t uiIndex)
```

Границы Ctags · строки 392–396

```
394 Вызывает assert(uiIndex < m_uiSize)
395 Возвращает m_aData[uiIndex]
```

<a id="sym-1937896"></a>

## CBasicFixedString::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 403 · function

```
const char & CBasicFixedString::operator [] (size_t uiIndex) const
```

Границы Ctags · строки 403–407

```
405 Вызывает assert(uiIndex < m_uiSize)
406 Возвращает m_aData[uiIndex]
```

<a id="sym-1937897"></a>

## CBasicFixedString::Format

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 414 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::Format(const char * pchFormat,...)
```

AST · строки 414–431

```
416 Объявляет — CBasicFixedString strReturn;
418 Если (pchFormat != NULL)
420   Объявляет — va_list vlArgs;
421   Вызывает va_start(vlArgs, pchFormat)
423   Объявляет — st_int32 nCharsWritten = st_vsnprintf(strReturn.m_aData, uiDataSize - 1, pchFormat, vlArgs);
424   Вызывает assert(nCharsWritten < st_int32(uiDataSize) - 1)
425   Записывает в strReturn.m_uiSize значение nCharsWritten
427   Вызывает va_end(vlArgs)
430 Возвращает strReturn
```

<a id="sym-1937898"></a>

## CBasicFixedString::Extension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 438 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::Extension(char chExtensionChar) const
```

AST · строки 438–457

```
440 Объявляет — CBasicFixedString strReturn;
442 Объявляет — const char* pCurrent = m_aData + m_uiSize - 1;
443 Цикл с условием — while (pCurrent >= m_aData)
445   Если (*pCurrent == chExtensionChar)
447     Операция — ++pCurrent
448     Объявляет — size_t uiSize = (m_aData + m_uiSize - pCurrent);
449     Вызывает strReturn.resize(uiSize)
450     Вызывает memmove(strReturn.m_aData, pCurrent, uiSize * sizeof(char))
451     Выходит из ближайшего цикла или switch — break;
453   Операция — --pCurrent
456 Возвращает strReturn
```

<a id="sym-1937899"></a>

## CBasicFixedString::NoExtension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 464 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::NoExtension(char chExtensionChar) const
```

AST · строки 464–482

```
466 Объявляет — CBasicFixedString strReturn = *this;
468 Объявляет — const char* pCurrent = m_aData + m_uiSize - 1;
469 Цикл с условием — while (pCurrent >= m_aData)
471   Если (*pCurrent == chExtensionChar)
473     Объявляет — size_t uiSize = (pCurrent - m_aData);
474     Вызывает strReturn.resize(uiSize)
475     Вызывает memmove(strReturn.m_aData, m_aData, uiSize * sizeof(char))
476     Выходит из ближайшего цикла или switch — break;
478   Операция — --pCurrent
481 Возвращает strReturn
```

<a id="sym-1937900"></a>

## CBasicFixedString::Path

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 489 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::Path(CBasicFixedString strDelimiters) const
```

AST · строки 489–512

```
491 Объявляет — CBasicFixedString strReturn;
493 Объявляет — const char* pCurrent = m_aData + m_uiSize - 1;
494 Цикл с условием — while (pCurrent >= m_aData)
496   Цикл — for (const char* pDelim = strDelimiters.m_aData; *pDelim != '\0'; ++pDelim)
498     Если (*pCurrent == *pDelim)
500       Операция — ++pCurrent
501       Объявляет — size_t uiSize = (pCurrent - m_aData);
502       Вызывает strReturn.resize(uiSize)
503       Вызывает memmove(strReturn.m_aData, m_aData, uiSize * sizeof(char))
504       Записывает в pCurrent значение m_aData
505       Выходит из ближайшего цикла или switch — break;
508   Операция — --pCurrent
511 Возвращает strReturn
```

<a id="sym-1937901"></a>

## CBasicFixedString::NoPath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 519 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::NoPath(CBasicFixedString strDelimiters) const
```

AST · строки 519–542

```
521 Объявляет — CBasicFixedString strReturn = *this;
523 Объявляет — const char* pCurrent = m_aData + m_uiSize - 1;
524 Цикл с условием — while (pCurrent >= m_aData)
526   Цикл — for (const char* pDelim = strDelimiters.m_aData; *pDelim != '\0'; ++pDelim)
528     Если (*pCurrent == *pDelim)
530       Операция — ++pCurrent
531       Объявляет — size_t uiSize = (m_aData + m_uiSize - pCurrent);
532       Вызывает strReturn.resize(uiSize)
533       Вызывает memmove(strReturn.m_aData, pCurrent, uiSize * sizeof(char))
534       Записывает в pCurrent значение m_aData
535       Выходит из ближайшего цикла или switch — break;
538   Операция — --pCurrent
541 Возвращает strReturn
```

<a id="sym-1937902"></a>

## CBasicFixedString::MakePlatformCompliantPath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/FixedString_inl.h, строка 549 · function

```
CBasicFixedString<uiDataSize> CBasicFixedString::MakePlatformCompliantPath(void) const
```

AST · строки 549–565

```
551 Объявляет — CBasicFixedString strCompliantPath = *this;
553 Объявляет — const size_t c_siLength = strCompliantPath.length( );
554 Ветка препроцессора — #ifdef _XBOX
555   Цикл — for (size_t i = 0; i < c_siLength; ++i)
556     Если (strCompliantPath[i] == '/')
557       Записывает в strCompliantPath[i] значение '\\'
558   Ветка препроцессора — #else
559     Цикл — for (size_t i = 0; i < c_siLength; ++i)
560       Если (strCompliantPath[i] == '\\')
561         Записывает в strCompliantPath[i] значение '/'
564 Возвращает strCompliantPath
```

<a id="sym-1937903"></a>

## CFixedNumber::CFixedNumber

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 21 · function

```
CFixedNumber::CFixedNumber()
```

AST · строки 21–24

```
21 Инициализирует — : m_iValue(0)
23 Пустое тело функции.
```

<a id="sym-1937904"></a>

## CFixedNumber::CFixedNumber

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 30 · function

```
CFixedNumber::CFixedNumber(const CFixedNumber & cOther)
```

AST · строки 30–33

```
30 Инициализирует — : m_iValue(cOther.m_iValue)
32 Пустое тело функции.
```

<a id="sym-1937905"></a>

## CFixedNumber::CFixedNumber

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 39 · function

```
CFixedNumber::CFixedNumber(st_float32 fValue)
```

AST · строки 39–42

```
39 Инициализирует — : m_iValue(st_int32(fValue * m_fOneOverStep))
41 Пустое тело функции.
```

<a id="sym-1937906"></a>

## CFixedNumber::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 48 · function

```
CFixedNumber & CFixedNumber::operator =(const CFixedNumber & cOther)
```

Границы Ctags · строки 48–52

```
50 Записывает в m_iValue значение cOther.m_iValue
51 Возвращает *this
```

<a id="sym-1937907"></a>

## CFixedNumber::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 58 · function

```
CFixedNumber & CFixedNumber::operator =(float fValue)
```

Границы Ctags · строки 58–62

```
60 Записывает в m_iValue значение st_int32(fValue * m_fOneOverStep)
61 Возвращает *this
```

<a id="sym-1937908"></a>

## CFixedNumber::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 68 · function

```
bool CFixedNumber::operator <(const CFixedNumber & cOther) const
```

AST · строки 68–71

```
70 Возвращает (m_iValue < cOther.m_iValue)
```

<a id="sym-1937909"></a>

## CFixedNumber::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 77 · function

```
bool CFixedNumber::operator ==(const CFixedNumber & cOther) const
```

AST · строки 77–80

```
79 Возвращает (m_iValue == cOther.m_iValue)
```

<a id="sym-1937910"></a>

## CFixedNumber::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 86 · function

```
bool CFixedNumber::operator !=(const CFixedNumber & cOther) const
```

AST · строки 86–89

```
88 Возвращает (m_iValue != cOther.m_iValue)
```

<a id="sym-1937911"></a>

## CFixedNumber::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 95 · function

```
CFixedNumber CFixedNumber::operator +(const CFixedNumber & cOther) const
```

AST · строки 95–100

```
97 Объявляет — CFixedNumber cReturn;
98 Записывает в cReturn.m_iValue значение m_iValue + cOther.m_iValue
99 Возвращает cReturn
```

<a id="sym-1937912"></a>

## CFixedNumber::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 106 · function

```
CFixedNumber CFixedNumber::operator -(const CFixedNumber & cOther) const
```

AST · строки 106–111

```
108 Объявляет — CFixedNumber cReturn;
109 Записывает в cReturn.m_iValue значение m_iValue - cOther.m_iValue
110 Возвращает cReturn
```

<a id="sym-1937913"></a>

## CFixedNumber::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 117 · function

```
CFixedNumber CFixedNumber::operator -(void) const
```

AST · строки 117–122

```
119 Объявляет — CFixedNumber cReturn;
120 Записывает в cReturn.m_iValue значение -m_iValue
121 Возвращает cReturn
```

<a id="sym-1937914"></a>

## CFixedNumber::ToFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 128 · function

```
st_float32 CFixedNumber::ToFloat(void)
```

AST · строки 128–131

```
130 Возвращает (m_iValue * m_fStep)
```

<a id="sym-1937915"></a>

## CFixedNumber::SetBitsUsedForFraction

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 137 · function

```
void CFixedNumber::SetBitsUsedForFraction(st_uint32 uiDigits)
```

AST · строки 137–142

```
139 Записывает в m_uiBitsUsedForFraction значение uiDigits
140 Записывает в m_fOneOverStep значение st_float32(1 << m_uiBitsUsedForFraction)
141 Записывает в m_fStep значение (1.0f / m_fOneOverStep)
```

<a id="sym-1937916"></a>

## CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 148 · function

```
CFixedVec3::CFixedVec3()
```

AST · строки 148–153

```
148 Инициализирует — : x(0.0f), y(0.0f), z(0.0f)
152 Пустое тело функции.
```

<a id="sym-1937917"></a>

## CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 159 · function

```
CFixedVec3::CFixedVec3(st_float32 _x,st_float32 _y,st_float32 _z)
```

AST · строки 159–164

```
159 Инициализирует — : x(_x), y(_y), z(_z)
163 Пустое тело функции.
```

<a id="sym-1937918"></a>

## CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 170 · function

```
CFixedVec3::CFixedVec3(st_float32 _x,st_float32 _y)
```

AST · строки 170–175

```
170 Инициализирует — : x(_x), y(_y), z(0.0f)
174 Пустое тело функции.
```

<a id="sym-1937919"></a>

## CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 181 · function

```
CFixedVec3::CFixedVec3(const st_float32 afPos[3])
```

AST · строки 181–186

```
181 Инициализирует — : x(afPos[0]), y(afPos[1]), z(afPos[2])
185 Пустое тело функции.
```

<a id="sym-1937920"></a>

## CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 192 · function

```
CFixedVec3::CFixedVec3(CFixedNumber _x,CFixedNumber _y,CFixedNumber _z)
```

AST · строки 192–197

```
192 Инициализирует — : x(_x), y(_y), z(_z)
196 Пустое тело функции.
```

<a id="sym-1937921"></a>

## CFixedVec3::CFixedVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 203 · function

```
CFixedVec3::CFixedVec3(CFixedNumber _x,CFixedNumber _y)
```

AST · строки 203–208

```
203 Инициализирует — : x(_x), y(_y), z(0.0f)
207 Пустое тело функции.
```

<a id="sym-1937922"></a>

## CFixedVec3::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 214 · function

```
CFixedNumber & CFixedVec3::operator [](int nIndex)
```

Границы Ctags · строки 214–217

```
216 Возвращает *(&x + nIndex)
```

<a id="sym-1937923"></a>

## CFixedVec3::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 223 · function

```
bool CFixedVec3::operator <(const CFixedVec3 & vIn) const
```

AST · строки 223–234

```
225 Если (x == vIn.x)
227   Если (y == vIn.y)
228     Возвращает z < vIn.z
229   Иначе
230     Возвращает y < vIn.y
232 Иначе
233   Возвращает x < vIn.x
```

<a id="sym-1937924"></a>

## CFixedVec3::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 240 · function

```
bool CFixedVec3::operator ==(const CFixedVec3 & vIn) const
```

AST · строки 240–243

```
242 Возвращает (x == vIn.x && y == vIn.y && z == vIn.z)
```

<a id="sym-1937925"></a>

## CFixedVec3::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 249 · function

```
bool CFixedVec3::operator !=(const CFixedVec3 & vIn) const
```

AST · строки 249–252

```
251 Возвращает (x != vIn.x || y != vIn.y || z != vIn.z)
```

<a id="sym-1937926"></a>

## CFixedVec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 258 · function

```
CFixedVec3 CFixedVec3::operator -(const CFixedVec3 & vIn) const
```

Возвращает результат CFixedVec3 с аргументами x - vIn.x, y - vIn.y, z - vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает CFixedVec3(x - vIn.x, y - vIn.y, z - vIn.z)
```

<a id="sym-1937927"></a>

## CFixedVec3::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 267 · function

```
CFixedVec3 CFixedVec3::operator +(const CFixedVec3 & vIn) const
```

Возвращает результат CFixedVec3 с аргументами x + vIn.x, y + vIn.y, z + vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает CFixedVec3(x + vIn.x, y + vIn.y, z + vIn.z)
```

<a id="sym-1937928"></a>

## CFixedVec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 276 · function

```
CFixedVec3 CFixedVec3::operator -(void) const
```

Возвращает результат CFixedVec3 с аргументами -x, -y, -z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает CFixedVec3(-x, -y, -z)
```

<a id="sym-1937929"></a>

## CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 285 · function

```
void CFixedVec3::Set(st_float32 _x,st_float32 _y,st_float32 _z)
```

AST · строки 285–290

```
287 Записывает в x значение _x
288 Записывает в y значение _y
289 Записывает в z значение _z
```

<a id="sym-1937930"></a>

## CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 296 · function

```
void CFixedVec3::Set(st_float32 _x,st_float32 _y)
```

AST · строки 296–301

```
298 Записывает в x значение _x
299 Записывает в y значение _y
300 Записывает в z значение 0.0f
```

<a id="sym-1937931"></a>

## CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 307 · function

```
void CFixedVec3::Set(const st_float32 afPos[3])
```

AST · строки 307–312

```
309 Записывает в x значение afPos[0]
310 Записывает в y значение afPos[1]
311 Записывает в z значение afPos[2]
```

<a id="sym-1937932"></a>

## CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 318 · function

```
void CFixedVec3::Set(CFixedNumber _x,CFixedNumber _y,CFixedNumber _z)
```

AST · строки 318–323

```
320 Записывает в x значение _x
321 Записывает в y значение _y
322 Записывает в z значение _z
```

<a id="sym-1937933"></a>

## CFixedVec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 329 · function

```
void CFixedVec3::Set(CFixedNumber _x,CFixedNumber _y)
```

AST · строки 329–334

```
331 Записывает в x значение _x
332 Записывает в y значение _y
333 Записывает в z значение 0.0f
```

<a id="sym-1937934"></a>

## CFixedVec3::ToVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Fixed_inl.h, строка 340 · function

```
Vec3 CFixedVec3::ToVec3(void)
```

AST · строки 340–343

```
342 Возвращает Vec3(x.ToFloat( ), y.ToFloat( ), z.ToFloat( ))
```

<a id="sym-1937935"></a>

## SVerticalBillboards::SVerticalBillboards

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 20 · function

```
ST_INLINE SVerticalBillboards::SVerticalBillboards()
```

Границы Ctags · строки 20–30

```
29 Записывает в m_fWidth значение m_fTopPos = m_fBottomPos = -1.0f
```

<a id="sym-1937936"></a>

## SVerticalBillboards::~SVerticalBillboards

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 36 · function

```
ST_INLINE SVerticalBillboards::~SVerticalBillboards()
```

AST · строки 36–44

```
38 Ветка препроцессора — #ifndef NDEBUG
39   Записывает в m_pRotated значение NULL
40   Записывает в m_pTexCoords значение NULL
41   Записывает в m_fWidth значение m_fTopPos = m_fBottomPos = -1.0f
42   Записывает в m_nNumBillboards значение 0
```

<a id="sym-1937937"></a>

## SHorizontalBillboard::SHorizontalBillboard

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 50 · function

```
ST_INLINE SHorizontalBillboard::SHorizontalBillboard()
```

Границы Ctags · строки 50–56

```
53 Объявляет — st_int16 i = 0;
54 Цикл — for (i = 0; i < 4; ++i)
55   Вызывает m_avPositions[i].Set(-1.0f, -1.0f, -1.0f)
```

<a id="sym-1937938"></a>

## SHorizontalBillboard::~SHorizontalBillboard

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 62 · function

```
ST_INLINE SHorizontalBillboard::~SHorizontalBillboard()
```

AST · строки 62–70

```
64 Ветка препроцессора — #ifndef NDEBUG
65   Записывает в m_bPresent значение false
66   Объявляет — st_int16 i = 0;
67   Цикл — for (i = 0; i < 4; ++i)
68     Вызывает m_avPositions[i].Set(-1.0f, -1.0f, -1.0f)
```

<a id="sym-1937939"></a>

## SCollisionObject::SCollisionObject

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 76 · function

```
ST_INLINE SCollisionObject::SCollisionObject()
```

Границы Ctags · строки 76–80

```
79 Пустое тело функции.
```

<a id="sym-1937940"></a>

## SCollisionObject::~SCollisionObject

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 86 · function

```
ST_INLINE SCollisionObject::~SCollisionObject()
```

AST · строки 86–93

```
88 Ветка препроцессора — #ifndef NDEBUG
89   Записывает в m_vCenter1 значение Vec3( )
90   Записывает в m_vCenter2 значение Vec3( )
91   Записывает в m_fRadius значение -1.0f
```

<a id="sym-1937941"></a>

## SDrawCall::SDrawCall

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 99 · function

```
ST_INLINE SDrawCall::SDrawCall()
```

Границы Ctags · строки 99–108

```
107 Пустое тело функции.
```

<a id="sym-1937942"></a>

## SDrawCall::~SDrawCall

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 114 · function

```
ST_INLINE SDrawCall::~SDrawCall()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-1937943"></a>

## SBone::SBone

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 122 · function

```
ST_INLINE SBone::SBone()
```

Границы Ctags · строки 122–130

```
129 Пустое тело функции.
```

<a id="sym-1937944"></a>

## SLod::SLod

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 136 · function

```
ST_INLINE SLod::SLod()
```

Границы Ctags · строки 136–142

```
141 Пустое тело функции.
```

<a id="sym-1937945"></a>

## SLod::~SLod

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 148 · function

```
ST_INLINE SLod::~SLod()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-1937946"></a>

## SGeometry::SGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 156 · function

```
ST_INLINE SGeometry::SGeometry()
```

Границы Ctags · строки 156–163

```
162 Вызывает memset(m_p3dRenderStates, 0, sizeof(m_p3dRenderStates))
```

<a id="sym-1937947"></a>

## SGeometry::~SGeometry

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 169 · function

```
ST_INLINE SGeometry::~SGeometry()
```

AST · строки 169–172

```
170 Пустое тело функции.
```

<a id="sym-1937948"></a>

## SDrawCall::GetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 178 · function

```
ST_INLINE st_bool SDrawCall::GetProperty(EVertexProperty eProperty,st_int32 nVertex,st_float32 afValues[4]) const
```

AST · строки 178–216

```
180 Объявляет — st_bool bSuccess = false;
182 Вызывает assert(static_cast<const st_byte*>(m_pVertexData))
183 Вызывает assert(static_cast<const SRenderState*>(m_pRenderState))
184 Вызывает assert(m_pRenderState->m_sVertexDecl.m_uiVertexSize > 0)
185 Вызывает assert(nVertex > -1 && nVertex < m_nNumVertices)
187 Объявляет — const SVertexDecl::SProperty& sProperty = m_pRenderState->m_sVertexDecl.m_asProperties[eProperty];
188 Объявляет — const st_int32 c_nNumComponents = sProperty.NumComponents( );
189 Если (c_nNumComponents > 0)
191   Записывает в bSuccess значение true
194   Если (sProperty.m_eFormat == VERTEX_FORMAT_FULL_FLOAT)
196     Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
197       Записывает в afValues[i] значение st_float32(*reinterpret_cast<const st_float32*>(m_pVertexData + nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]))
200   Иначе
200     Если (sProperty.m_eFormat == VERTEX_FORMAT_HALF_FLOAT)
202       Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
203         Записывает в afValues[i] значение st_float32(st_float16(*reinterpret_cast<const st_float16*>(m_pVertexData + nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i])))
206     Иначе
206       Если (sProperty.m_eFormat == VERTEX_FORMAT_BYTE)
208         Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
209           Записывает в afValues[i] значение CCore::UncompressScalar(m_pVertexData[nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]])
211       Иначе
212         Записывает в bSuccess значение false
215 Возвращает bSuccess
```

<a id="sym-1937949"></a>

## SDrawCall::GetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 222 · function

```
ST_INLINE st_bool SDrawCall::GetProperty(EVertexProperty eProperty,st_int32 nVertex,st_float16 ahfValues[4]) const
```

AST · строки 222–261

```
224 Объявляет — st_bool bSuccess = false;
226 Вызывает assert(static_cast<const st_byte*>(m_pVertexData))
227 Вызывает assert(static_cast<const SRenderState*>(m_pRenderState))
228 Вызывает assert(m_pRenderState->m_sVertexDecl.m_uiVertexSize > 0)
229 Вызывает assert(nVertex > -1 && nVertex < m_nNumVertices)
231 Объявляет — const SVertexDecl::SProperty& sProperty = m_pRenderState->m_sVertexDecl.m_asProperties[eProperty];
232 Объявляет — const st_int32 c_nNumComponents = sProperty.NumComponents( );
233 Вызывает assert(c_nNumComponents <= VERTEX_COMPONENT_COUNT)
234 Если (c_nNumComponents > 0)
236   Записывает в bSuccess значение true
239   Если (sProperty.m_eFormat == VERTEX_FORMAT_HALF_FLOAT)
241     Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
242       Записывает в ahfValues[i] значение st_float16(*reinterpret_cast<const st_float16*>(m_pVertexData + nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]))
245   Иначе
245     Если (sProperty.m_eFormat == VERTEX_FORMAT_FULL_FLOAT)
247       Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
248         Записывает в ahfValues[i] значение st_float16(st_float32(*reinterpret_cast<const st_float32*>(m_pVertexData + nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i])))
251     Иначе
251       Если (sProperty.m_eFormat == VERTEX_FORMAT_BYTE)
253         Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
254           Записывает в ahfValues[i] значение st_float16(CCore::UncompressScalar(m_pVertexData[nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]]))
256       Иначе
257         Записывает в bSuccess значение false
260 Возвращает bSuccess
```

<a id="sym-1937950"></a>

## SDrawCall::GetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 267 · function

```
ST_INLINE st_bool SDrawCall::GetProperty(EVertexProperty eProperty,st_int32 nVertex,st_byte abValues[4]) const
```

AST · строки 267–288

```
269 Объявляет — st_bool bSuccess = false;
271 Вызывает assert(static_cast<const st_byte*>(m_pVertexData))
272 Вызывает assert(static_cast<const SRenderState*>(m_pRenderState))
273 Вызывает assert(m_pRenderState->m_sVertexDecl.m_uiVertexSize > 0)
274 Вызывает assert(nVertex > -1 && nVertex < m_nNumVertices)
276 Объявляет — const SVertexDecl::SProperty& sProperty = m_pRenderState->m_sVertexDecl.m_asProperties[eProperty];
277 Объявляет — const st_int32 c_nNumComponents = sProperty.NumComponents( );
278 Вызывает assert(c_nNumComponents <= VERTEX_COMPONENT_COUNT)
279 Если (c_nNumComponents > 0 && sProperty.m_eFormat == VERTEX_FORMAT_BYTE)
281   Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
282     Записывает в abValues[i] значение m_pVertexData[nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]]
284   Записывает в bSuccess значение true
287 Возвращает bSuccess
```

<a id="sym-1937951"></a>

## SDrawCall::SetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 294 · function

```
ST_INLINE st_bool SDrawCall::SetProperty(EVertexProperty eProperty,st_int32 nVertex,const st_float32 afValues[4])
```

AST · строки 294–315

```
296 Объявляет — st_bool bSuccess = false;
298 Вызывает assert(static_cast<const st_byte*>(m_pVertexData))
299 Вызывает assert(static_cast<const SRenderState*>(m_pRenderState))
300 Вызывает assert(m_pRenderState->m_sVertexDecl.m_uiVertexSize > 0)
301 Вызывает assert(nVertex > -1 && nVertex < m_nNumVertices)
303 Объявляет — const SVertexDecl::SProperty& sProperty = m_pRenderState->m_sVertexDecl.m_asProperties[eProperty];
304 Объявляет — const st_int32 c_nNumComponents = sProperty.NumComponents( );
305 Вызывает assert(c_nNumComponents <= VERTEX_COMPONENT_COUNT)
306 Если (c_nNumComponents > 0 && sProperty.m_eFormat == VERTEX_FORMAT_FULL_FLOAT)
308   Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
309     Записывает в *reinterpret_cast<st_float32*>((st_byte*) m_pVertexData + nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]) значение afValues[i]
311   Записывает в bSuccess значение true
314 Возвращает bSuccess
```

<a id="sym-1937952"></a>

## SDrawCall::SetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 321 · function

```
ST_INLINE st_bool SDrawCall::SetProperty(EVertexProperty eProperty,st_int32 nVertex,const st_float16 ahfValues[4])
```

AST · строки 321–342

```
323 Объявляет — st_bool bSuccess = false;
325 Вызывает assert(static_cast<const st_byte*>(m_pVertexData))
326 Вызывает assert(static_cast<const SRenderState*>(m_pRenderState))
327 Вызывает assert(m_pRenderState->m_sVertexDecl.m_uiVertexSize > 0)
328 Вызывает assert(nVertex > -1 && nVertex < m_nNumVertices)
330 Объявляет — const SVertexDecl::SProperty& sProperty = m_pRenderState->m_sVertexDecl.m_asProperties[eProperty];
331 Объявляет — const st_int32 c_nNumComponents = sProperty.NumComponents( );
332 Вызывает assert(c_nNumComponents <= VERTEX_COMPONENT_COUNT)
333 Если (c_nNumComponents > 0 && sProperty.m_eFormat == VERTEX_FORMAT_HALF_FLOAT)
335   Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
336     Записывает в *reinterpret_cast<st_float16*>((st_byte*) m_pVertexData + nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]) значение ahfValues[i]
338   Записывает в bSuccess значение true
341 Возвращает bSuccess
```

<a id="sym-1937953"></a>

## SDrawCall::SetProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Geometry_inl.h, строка 348 · function

```
ST_INLINE st_bool SDrawCall::SetProperty(EVertexProperty eProperty,st_int32 nVertex,const st_byte abValues[4])
```

AST · строки 348–369

```
350 Объявляет — st_bool bSuccess = false;
352 Вызывает assert(static_cast<const st_byte*>(m_pVertexData))
353 Вызывает assert(static_cast<const SRenderState*>(m_pRenderState))
354 Вызывает assert(m_pRenderState->m_sVertexDecl.m_uiVertexSize > 0)
355 Вызывает assert(nVertex > -1 && nVertex < m_nNumVertices)
357 Объявляет — const SVertexDecl::SProperty& sProperty = m_pRenderState->m_sVertexDecl.m_asProperties[eProperty];
358 Объявляет — const st_int32 c_nNumComponents = sProperty.NumComponents( );
359 Вызывает assert(c_nNumComponents <= VERTEX_COMPONENT_COUNT)
360 Если (c_nNumComponents > 0 && sProperty.m_eFormat == VERTEX_FORMAT_BYTE)
362   Цикл — for (st_int32 i = 0; i < c_nNumComponents; ++i)
363     Записывает в ((st_byte*) m_pVertexData)[nVertex * m_pRenderState->m_sVertexDecl.m_uiVertexSize + sProperty.m_auiOffsets[i]] значение abValues[i]
365   Записывает в bSuccess значение true
368 Возвращает bSuccess
```

<a id="sym-1937954"></a>

## SpeedTree::CHeapAllocCheck::CHeapAllocCheck

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/HeapAllocCheck.h, строка 68 · prototype

```
SpeedTree::CHeapAllocCheck::CHeapAllocCheck(const T & tContainer,ESdkLimit eLimit,const char * pSourceFilename,st_int32 nSourceLineNum)
```

Вхождение вызова · строки 68–68

```
68 В теле другой функции вызывается CHeapAllocCheck(const T& tContainer, ESdkLimit eLimit, const char* pSourceFilename, st_int32 nSourceLineNum). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1937955"></a>

## SpeedTree::CHeapAllocCheck::~CHeapAllocCheck

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/HeapAllocCheck.h, строка 69 · prototype

```
SpeedTree::CHeapAllocCheck::~CHeapAllocCheck()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937956"></a>

## CHeapAllocCheck::CHeapAllocCheck

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/HeapAllocCheck_inl.h, строка 24 · function

```
ST_INLINE CHeapAllocCheck::CHeapAllocCheck(const T & tContainer,ESdkLimit eLimit,const char * pSourceFilename,st_int32 nSourceLineNum)
```

Границы Ctags · строки 24–31

```
30 Записывает в m_siInitCapacity значение m_pContainer->capacity( )
```

<a id="sym-1937957"></a>

## CHeapAllocCheck::~CHeapAllocCheck

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/HeapAllocCheck_inl.h, строка 38 · function

```
ST_INLINE CHeapAllocCheck::~CHeapAllocCheck()
```

AST · строки 38–56

```
40 Вызывает assert(m_pContainer)
42 Объявляет — const char* c_apLimitNames[SDK_LIMIT_COUNT] = { "m_nMaxBaseTrees", "m_nMaxVisibleTreeCells", "m_nMaxVisibleGrassCells", "m_nMaxVisibleTerrainCells", "m_nMaxTreeInstancesInAnyCell", "m_nMaxPerBaseGrassInstancesInAnyCell" };
52 Объявляет — size_t siCurrentCapacity = m_pContainer->capacity( );
53 Если (siCurrentCapacity > m_siInitCapacity)
54   Вызывает CCore::SetError("Heap allocation @ %s:%d, increasing SHeapReserves::%s should prevent this; capacity (not size) went from %d to %d\n", m_pSourceFilename, m_nSourceLineNum, c_apLimitNames[m_eLimit], m_siInitCapacity, siCurrentCapacity)
```

<a id="sym-1937958"></a>

## SpeedTree::CList::CList

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 55 · prototype

```
SpeedTree::CList::CList(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937959"></a>

## SpeedTree::CList::CList

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 56 · prototype

```
SpeedTree::CList::CList(const CList & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937960"></a>

## SpeedTree::CList::~CList

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 57 · prototype

```
SpeedTree::CList::~CList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1937961"></a>

## SpeedTree::CList::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 60 · prototype

```
void SpeedTree::CList::clear(void)
```

Комментарий исходника

```
standard functions
```

<a id="sym-1937962"></a>

## SpeedTree::CList::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 61 · prototype

```
bool SpeedTree::CList::empty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937963"></a>

## SpeedTree::CList::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 62 · prototype

```
size_t SpeedTree::CList::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937964"></a>

## SpeedTree::CList::push_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 63 · prototype

```
void SpeedTree::CList::push_back(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937965"></a>

## SpeedTree::CList::push_front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 64 · prototype

```
void SpeedTree::CList::push_front(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937966"></a>

## SpeedTree::CList::pop_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 65 · prototype

```
void SpeedTree::CList::pop_back(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937967"></a>

## SpeedTree::CList::pop_front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 66 · prototype

```
void SpeedTree::CList::pop_front(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937968"></a>

## SpeedTree::CList::front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 67 · prototype

```
T & SpeedTree::CList::front(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937969"></a>

## SpeedTree::CList::back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 68 · prototype

```
T & SpeedTree::CList::back(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937970"></a>

## SpeedTree::CList::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 69 · prototype

```
CList & SpeedTree::CList::operator =(const CList & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937971"></a>

## SpeedTree::CList::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 72 · prototype

```
void SpeedTree::CList::sort(void)
```

Комментарий исходника

```
sorting
```

<a id="sym-1937972"></a>

## SpeedTree::CList::iterator_base::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 79 · prototype

```
bool SpeedTree::CList::iterator_base::operator ==(const iterator_base & cRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937973"></a>

## SpeedTree::CList::iterator_base::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 80 · prototype

```
bool SpeedTree::CList::iterator_base::operator !=(const iterator_base & cRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937974"></a>

## SpeedTree::CList::iterator_base::operator ++

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 81 · prototype

```
iterator_base & SpeedTree::CList::iterator_base::operator ++(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937975"></a>

## SpeedTree::CList::iterator_base::operator --

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 82 · prototype

```
iterator_base & SpeedTree::CList::iterator_base::operator --(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937976"></a>

## SpeedTree::CList::iterator_base::iterator_base

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 85 · prototype

```
SpeedTree::CList::iterator_base::iterator_base(CNode * pNode=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937977"></a>

## SpeedTree::CList::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 92 · function

```
SpeedTree::CList::iterator::iterator(CNode * pNode=NULL)
```

AST · строки 92–92

```
92 Инициализирует — : iterator_base(pNode)
92 Пустое тело функции.
```

<a id="sym-1937978"></a>

## SpeedTree::CList::iterator::operator T*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 93 · prototype

```
SpeedTree::CList::iterator::operator T*(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937979"></a>

## SpeedTree::CList::iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 94 · prototype

```
T * SpeedTree::CList::iterator::operator ->(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937980"></a>

## SpeedTree::CList::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 100 · function

```
SpeedTree::CList::const_iterator::const_iterator(CNode * pNode=NULL)
```

AST · строки 100–100

```
100 Инициализирует — : iterator_base(pNode)
100 Пустое тело функции.
```

<a id="sym-1937981"></a>

## SpeedTree::CList::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 101 · function

```
SpeedTree::CList::const_iterator::const_iterator(const iterator & cRight)
```

AST · строки 101–101

```
101 Инициализирует — : iterator_base(cRight.m_pNode)
101 Пустое тело функции.
```

<a id="sym-1937982"></a>

## SpeedTree::CList::const_iterator::operator T const*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 102 · prototype

```
SpeedTree::CList::const_iterator::operator T const*(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937983"></a>

## SpeedTree::CList::const_iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 103 · prototype

```
T const * SpeedTree::CList::const_iterator::operator ->(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937984"></a>

## SpeedTree::CList::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 106 · prototype

```
iterator SpeedTree::CList::begin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937985"></a>

## SpeedTree::CList::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 107 · prototype

```
iterator SpeedTree::CList::end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937986"></a>

## SpeedTree::CList::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 108 · prototype

```
const_iterator SpeedTree::CList::begin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937987"></a>

## SpeedTree::CList::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 109 · prototype

```
const_iterator SpeedTree::CList::end(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1937988"></a>

## SpeedTree::CList::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 110 · prototype

```
iterator SpeedTree::CList::erase(iterator iterWhere)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937989"></a>

## SpeedTree::CList::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 111 · prototype

```
iterator SpeedTree::CList::insert(iterator iterWhere,const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937990"></a>

## SpeedTree::CList::insert_sorted

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 114 · prototype

```
iterator SpeedTree::CList::insert_sorted(const T & tData)
```

Комментарий исходника

```
only works correctly on a sorted list
```

<a id="sym-1937991"></a>

## SpeedTree::CList::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 117 · prototype

```
CNode * SpeedTree::CList::Allocate(const T & tData,CNode * pNext,CNode * pPrevious)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937992"></a>

## SpeedTree::CList::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 118 · prototype

```
void SpeedTree::CList::Deallocate(CNode * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937993"></a>

## SpeedTree::CList::CNode::CNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List.h, строка 123 · prototype

```
SpeedTree::CList::CNode::CNode(const T & tData,CNode * pNext,CNode * pPrevious)
```

Реализация для этой записи пока не установлена.

<a id="sym-1937994"></a>

## CList::CList

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 30 · function

```
CList::CList(void)
```

AST · строки 30–35

```
30 Инициализирует — : m_pStart(NULL), m_pEnd(NULL), m_uiSize(0)
34 Пустое тело функции.
```

<a id="sym-1937995"></a>

## CList::CList

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 42 · function

```
CList::CList(const CList & cRight)
```

AST · строки 42–48

```
42 Инициализирует — : m_pStart(NULL), m_pEnd(NULL), m_uiSize(0)
47 Записывает в *this значение cRight
```

<a id="sym-1937996"></a>

## CList::~CList

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 55 · function

```
CList::~CList(void)
```

Передаёт управление clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает clear( )
```

<a id="sym-1937997"></a>

## CList::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 65 · function

```
void CList::clear(void)
```

AST · строки 65–77

```
67 Объявляет — CNode* pCurrent = m_pStart;
68 Цикл с условием — while (pCurrent != NULL)
70   Объявляет — CNode* pToDelete = pCurrent;
71   Записывает в pCurrent значение pCurrent->m_pNext
72   Вызывает Deallocate(pToDelete)
75 Записывает в m_pStart значение m_pEnd = NULL
76 Записывает в m_uiSize значение 0
```

<a id="sym-1937998"></a>

## CList::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 84 · function

```
bool CList::empty(void) const
```

Возвращает результат применения оператора ! к m_uiSize.

AST · строки 84–87

```
86 Возвращает !m_uiSize
```

<a id="sym-1937999"></a>

## CList::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 94 · function

```
size_t CList::size(void) const
```

AST · строки 94–97

```
96 Возвращает m_uiSize
```

<a id="sym-1938000"></a>

## CList::push_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 104 · function

```
void CList::push_back(const T & tData)
```

AST · строки 104–117

```
106 Если (m_pStart == NULL)
108   Записывает в m_pStart значение Allocate(tData, NULL, NULL)
109   Записывает в m_pEnd значение m_pStart
111 Иначе
113   Записывает в m_pEnd->m_pNext значение Allocate(tData, NULL, m_pEnd)
114   Записывает в m_pEnd значение m_pEnd->m_pNext
116 Операция — ++m_uiSize
```

